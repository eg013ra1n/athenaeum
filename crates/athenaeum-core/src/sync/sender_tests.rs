//! The sender runtime's engine test: [`SyncSenderRuntime::kick_all`] fans a kick over every started
//! [`SyncEngine`]. It was `engine_tests::runtime_kick_all_wakes_every_started_engine`; it moved here
//! because it names the app-side runtime ([`super::sender`]), which stays in core when the engine
//! moves to `athenaeum-transfer`. The helpers it calls are local copies of the ones in
//! `engine_tests` (private to that module), as `ingest_tests.rs` does.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tempfile::tempdir;
use tokio::time::Instant;

use crate::package::{self, write_package, ManifestRecord, PayloadKind, MANIFEST_VERSION};
use crate::sharing::loopback::{LoopbackNetwork, LoopbackTransport};
use crate::sharing::types::{FrameReceipt, PackageLayout, ReceiptOutcome, TransportEvent};
use crate::sharing::{noop_fetch_sink, SharingTransport};

use super::engine::SyncEngineHandle;
use super::sender::{StartedSender, SyncSenderRuntime};
use super::store::{StandaloneSyncStore, SyncStore};
use super::{OutboundState, SyncConfig, SyncEngine};

/// Build a one-frame package under `src_root`'s parent and return its directory.
///
/// Writes a `size`-byte payload named `filename`, then a package whose manifest
/// carries `frame_uuid` and an `object` in `frame_meta`. Returns the package dir
/// the engine will serve.
fn build_package(
    src_root: &Path,
    frame_uuid: &str,
    filename: &str,
    object: &str,
    size: usize,
) -> PathBuf {
    std::fs::create_dir_all(src_root).unwrap();
    let payload = src_root.join(filename);
    let bytes: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
    std::fs::write(&payload, &bytes).unwrap();

    let byte_size = std::fs::metadata(&payload).unwrap().len();
    let xxh3 = package::xxh3_full_file(&payload).unwrap();
    let record = ManifestRecord {
        v: MANIFEST_VERSION,
        frame_uuid: frame_uuid.to_string(),
        origin_catalog_uuid: "catalog-uuid".to_string(),
        origin_device: "origin-device".to_string(),
        payload_kind: PayloadKind::RawFrame,
        rel_path: filename.to_string(),
        byte_size,
        xxh3,
        frame_meta: serde_json::json!({ "filename": filename, "object": object }),
        analysis: None,
        app_version: "test".to_string(),
        project: None,
    };

    let pkg_dir = src_root.parent().unwrap().join(format!("pkg-{frame_uuid}"));
    write_package(&pkg_dir, vec![(payload, record)]).unwrap();
    pkg_dir
}

/// Local copy of `engine_tests::spawn_receiver` without its counters (private to its own
/// module, so this file needs its own). Spawn a reactive receiver on `endpoint`: for every `AnnounceReceived`, fetch
/// into a fresh dir and (on success) ack every manifest frame as `Ingested`.
/// Fetch faults (e.g. an injected abort) are logged and skip the ack.
fn spawn_receiver(endpoint: Arc<LoopbackTransport>, dest_root: PathBuf) {
    tokio::spawn(async move {
        let mut events = endpoint.events().await;
        let mut n = 0usize;
        while let Some(event) = events.recv().await {
            let TransportEvent::AnnounceReceived { from, announce, .. } = event else {
                continue;
            };
            n += 1;
            let dest = dest_root.join(format!("fetch-{n}"));
            match endpoint
                .fetch(from, &announce, &dest, noop_fetch_sink())
                .await
            {
                Ok(()) => {
                    let records = match package::read_manifest(&dest) {
                        Ok(r) => r,
                        Err(_) => continue,
                    };
                    let receipts: Vec<FrameReceipt> = records
                        .iter()
                        .map(|r| FrameReceipt {
                            frame_uuid: r.frame_uuid.clone(),
                            xxh3: r.xxh3.clone(),
                            outcome: ReceiptOutcome::Ingested,
                        })
                        .collect();
                    let _ = endpoint.ack(from, &announce.package_id, receipts).await;
                }
                Err(e) => tracing::debug!(error = %e, "test receiver fetch failed"),
            }
        }
    });
}

/// Poll `pred` every 10ms until true, panicking after `timeout`.
async fn wait_until<F: FnMut() -> bool>(mut pred: F, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        if pred() {
            return;
        }
        if Instant::now() >= deadline {
            panic!("wait_until timed out after {timeout:?}");
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

const WAIT: Duration = Duration::from_secs(5);

fn state_of(store: &StandaloneSyncStore, id: i64) -> Option<OutboundState> {
    store.get_outbound(id).unwrap().map(|r| r.state)
}

fn attempts_of(store: &StandaloneSyncStore, id: i64) -> u32 {
    store
        .get_outbound(id)
        .unwrap()
        .map(|r| r.attempts)
        .unwrap_or(0)
}

/// Drive an engine into a long backoff window against an OFFLINE peer, returning
/// the store, the engine handle, the receiver endpoint (still offline), and the
/// row id. The peer's mailbox is never registered while offline, so every
/// announce fails ("peer not started") and nothing buffers — once the peer comes
/// online the ONLY way it sees an announce is a fresh re-attempt, which is
/// exactly what a kick triggers. This isolates the kick as the delivering event
/// (no coincidental buffered announce / natural retry can confirm first).
async fn park_in_long_backoff(
    tmp: &tempfile::TempDir,
    net: &LoopbackNetwork,
    label: &str,
) -> (
    Arc<StandaloneSyncStore>,
    SyncEngineHandle,
    Arc<LoopbackTransport>,
    i64,
) {
    // Peer endpoint minted but NOT started → announces fail, engine backs off.
    let receiver = Arc::new(net.endpoint());
    let receiver_id = receiver.node_id();

    let pkg = build_package(
        &tmp.path().join(format!("src_{label}")),
        &format!("uuid-{label}"),
        &format!("frame_{label}.fits"),
        "M101",
        2048,
    );

    let store =
        Arc::new(StandaloneSyncStore::open(tmp.path().join(format!("sync_{label}.db"))).unwrap());
    let engine = SyncEngine::spawn_with_config(
        store.clone() as Arc<dyn SyncStore>,
        Arc::new(net.endpoint()),
        receiver_id,
        SyncConfig {
            // 400 ms base, not 100: an unstarted peer classifies as `not_started`,
            // which D1 puts on the FLAT absent schedule (`base * 4`) instead of the
            // escalating rungs. The window these tests need — one long enough that a
            // fast confirmation can only be the kick's doing — is therefore set by
            // the base, and 400 ms * 4 = 1.6 s clears the >1.2 s bar below. The
            // point of the test is unchanged; only what produces the long window is.
            ack_timeout: Duration::from_millis(400),
        },
    );

    let id = engine
        .enqueue_package(&pkg, None, Vec::new(), PackageLayout::Batch)
        .await
        .unwrap();

    // A couple of failed announce attempts against the absent peer (spec §2).
    wait_until(|| attempts_of(&store, id) >= 2, WAIT).await;

    // Wait until the engine is parked in a LONG backoff window: next_retry_at
    // parses to comfortably (>1.2s) in the future. Without a kick the next natural
    // re-announce is that far off, so a fast confirmation below can only be the
    // kick's doing.
    wait_until(
        || {
            store
                .get_outbound(id)
                .unwrap()
                .and_then(|r| r.next_retry_at)
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|t| {
                    t.with_timezone(&chrono::Utc)
                        > chrono::Utc::now() + chrono::Duration::milliseconds(1200)
                })
                .unwrap_or(false)
        },
        WAIT,
    )
    .await;
    assert_ne!(
        state_of(&store, id),
        Some(OutboundState::Confirmed),
        "the package must not have delivered while the peer was offline"
    );

    (store, engine, receiver, id)
}

/// `kick_all` applies the same immediate-retry reset to every pending slot, and
/// the app-side [`SyncSenderRuntime::kick_all`] fans it out over every started
/// engine (fire-and-forget). Driven through the runtime holder to lock that
/// contract end to end: an engine parked in a long backoff delivers immediately
/// once the runtime kicks it.
// multi_thread runtime: same tight timing bound as the other kick tests; a
// current_thread runtime starves under host load (audit TEST-8).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runtime_kick_all_wakes_every_started_engine() {
    let tmp = tempdir().unwrap();
    let net = LoopbackNetwork::new();

    let (store, engine, receiver, id) = park_in_long_backoff(&tmp, &net, "kickall").await;
    let peer = receiver.node_id();

    // Peer online, acking; empty mailbox (offline announces all failed).
    receiver.start().await.unwrap();
    spawn_receiver(receiver.clone(), tmp.path().join("recv_kickall"));

    // Register the running engine in a fresh sender runtime, then kick every
    // started engine through it.
    let runtime = SyncSenderRuntime::new();
    runtime.lock_inner().await.insert(
        peer,
        StartedSender {
            engine: Arc::new(engine),
            origin_device: "origin-device".to_string(),
            peer,
        },
    );
    runtime.kick_all().await;

    // The runtime's fire-and-forget kick collapses the engine's backoff, so the
    // package delivers well within the >1.2s window it was parked in.
    wait_until(
        || state_of(&store, id) == Some(OutboundState::Confirmed),
        Duration::from_millis(800),
    )
    .await;
    assert_eq!(state_of(&store, id), Some(OutboundState::Confirmed));

    // Drain the runtime and shut the engine down cleanly.
    let started = runtime.lock_inner().await.remove(&peer).unwrap();
    started.engine.shutdown().await;
}
