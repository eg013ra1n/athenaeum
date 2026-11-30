//! Transport tests that need the app's collab fixtures (`api::collab_live::test_support`, `db::collab_frames`).
//!
//! They moved here from `athenaeum-net` (`sharing/iroh/tests.rs`, `sharing/iroh/collab_pool.rs`) because the
//! fixtures are core's and need its `render` and `solver` features; left in `athenaeum-net` they would compile out and
//! never run. They reach the transport through its public and `test-support` surface.

#[cfg(all(test, feature = "render", feature = "solver"))]
mod collab_pool_tests {
    use std::time::Duration;

    use athenaeum_net::sharing::iroh::collab_pool::*;

    use crate::api::collab_live::test_support as ts;

    /// The next close event, skipping the `Dialed` events before it.
    async fn next_closed(
        rx: &mut tokio::sync::mpsc::UnboundedReceiver<PoolEvent>,
        within: Duration,
    ) -> PoolEvent {
        tokio::time::timeout(within, async {
            loop {
                match rx.recv().await.expect("the pool is alive") {
                    PoolEvent::Dialed { .. } => continue,
                    closed => return closed,
                }
            }
        })
        .await
        .expect("a close is reported")
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn one_connection_per_provider_reused_and_a_close_is_reported_at_once() {
        let rig = ts::landed_rig(1).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let pool = CollabPool::new(me.endpoint(), tx);
        let a = pool.get(rig.node.endpoint_addr()).await.unwrap();
        let b = pool.get(rig.node.endpoint_addr()).await.unwrap();
        assert_eq!(a.conn.stable_id(), b.conn.stable_id());
        assert_eq!(pool.dials(), 1);
        drop((a, b));
        rig.node.shutdown().await;
        let ev = next_closed(&mut rx, Duration::from_secs(40)).await;
        assert!(
            matches!(ev, PoolEvent::Closed { node, idle: false, .. } if node == rig.node.endpoint_addr().id),
            "a remote close is not an idle close: {ev:?}"
        );
    }

    #[tokio::test]
    async fn an_unreachable_provider_times_out() {
        let me = ts::bare_node().await;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let pool = CollabPool::with_connect_timeout(me.endpoint(), tx, Duration::from_millis(500));
        let nobody = iroh::EndpointAddr::new(iroh::SecretKey::from_bytes(&[42u8; 32]).public());
        assert!(matches!(
            pool.get(nobody).await,
            Err(DialError::Timeout) | Err(DialError::Connect(_))
        ));
    }

    /// Fix round 1 (Minor 3): concurrent gets for one unreachable provider
    /// share ONE dial and its failure — none waits for the others' dials.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn concurrent_gets_for_an_unreachable_provider_share_one_dial() {
        let me = ts::bare_node().await;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let pool = CollabPool::with_connect_timeout(me.endpoint(), tx, Duration::from_millis(500));
        let nobody = iroh::EndpointAddr::new(iroh::SecretKey::from_bytes(&[43u8; 32]).public());
        let started = std::time::Instant::now();
        let (a, b, c) = tokio::join!(
            pool.get(nobody.clone()),
            pool.get(nobody.clone()),
            pool.get(nobody)
        );
        let elapsed = started.elapsed();
        for r in [&a, &b, &c] {
            assert!(r.is_err(), "an unreachable provider yields no connection");
        }
        assert!(
            elapsed < Duration::from_millis(1200),
            "one shared dial, not three in turn: {elapsed:?}"
        );
        assert_eq!(pool.dials(), 1, "the three gets shared one dial");
    }

    /// An explicit close evicts at once (the next get re-dials) and is
    /// reported exactly once; `close_where` counts what it closed.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_explicit_close_is_reported_once_and_the_next_get_redials() {
        let rig = ts::landed_rig(1).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let pool = CollabPool::new(me.endpoint(), tx);
        let provider = rig.node.endpoint_addr().id;

        let first = pool.get(rig.node.endpoint_addr()).await.unwrap();
        let first_id = first.conn.stable_id();
        drop(first);
        assert_eq!(pool.current_conn_id(&provider), Some(first_id));
        pool.close(&provider, b"test");
        assert_eq!(pool.current_conn_id(&provider), None, "evicted at once");
        let ev = next_closed(&mut rx, Duration::from_secs(10)).await;
        assert!(
            matches!(ev, PoolEvent::Closed { node, conn_id, idle: false, .. } if node == provider && conn_id == first_id),
            "{ev:?}"
        );

        let second = pool.get(rig.node.endpoint_addr()).await.unwrap();
        assert_ne!(second.conn.stable_id(), first_id, "a fresh connection");
        assert_eq!(pool.dials(), 2);
        drop(second);

        assert_eq!(pool.close_where(|id| *id != provider), 0);
        assert_eq!(pool.close_where(|id| *id == provider), 1);
        let ev = next_closed(&mut rx, Duration::from_secs(10)).await;
        assert!(matches!(ev, PoolEvent::Closed { node, .. } if node == provider));
        assert!(
            tokio::time::timeout(Duration::from_millis(500), rx.recv())
                .await
                .is_err(),
            "one event per closed connection, never two"
        );
    }

    /// Task 15 R7: every real dial is reported (`Dialed`, the scheduler's
    /// `DialOk`) with the pooled connection's id — a reuse is not — and a
    /// close by the pool's own idle reaper says so (`idle: true`, the
    /// scheduler's `ConnectionIdle`: no strike).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_dial_is_reported_and_an_idle_close_says_it_was_idle() {
        let rig = ts::landed_rig(1).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let pool = CollabPool::with_keep_open(me.endpoint(), tx, Duration::from_millis(300));
        let provider = rig.node.endpoint_addr().id;
        let c = pool.get(rig.node.endpoint_addr()).await.unwrap();
        let id = c.conn.stable_id();
        let reused = pool.get(rig.node.endpoint_addr()).await.unwrap();
        drop((c, reused));
        let ev = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("the dial is reported")
            .unwrap();
        assert_eq!(
            ev,
            PoolEvent::Dialed {
                node: provider,
                conn_id: id
            }
        );
        let ev = tokio::time::timeout(Duration::from_secs(10), rx.recv())
            .await
            .expect("the idle close is reported")
            .unwrap();
        assert!(
            matches!(ev, PoolEvent::Closed { node, conn_id, idle: true, .. } if node == provider && conn_id == id),
            "one Dialed for two gets, then the idle close: {ev:?}"
        );
        assert_eq!(pool.current_conn_id(&provider), None);
    }
}


// ─── collab v3 wave 3, Task 12: the live assignment run ───────────────────
//
// `run_live` over the collab pool against signed-in providers with serve
// oracles (the landed rigs). Gated like the fixtures they use (P1 headless
// rule): `api::collab_live::test_support` needs `render` + `solver`.

#[cfg(all(feature = "render", feature = "solver"))]
mod live_run {
    use std::sync::Arc;
    use std::time::Duration;

    use iroh_blobs::api::proto::BlobStatus;

    use crate::api::collab_live::test_support as ts;
    use crate::db::collab_frames::LocalState;
    use athenaeum_net::sharing::iroh::assign::{
        is_refused_by_every_provider, Dialer, ItemOutcome, LiveVerdict, ProviderSet,
    };

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_live_item_waits_for_its_first_provider_then_completes() {
        let rig = ts::landed_rig(1).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let provider = rig.node.endpoint_addr().id;
        let (prov_tx, prov_rx) =
            tokio::sync::watch::channel(Arc::new(Vec::<iroh::EndpointId>::new()));
        let (out, report) = ts::run_one_live(
            &me,
            &store,
            &rig,
            0,
            ProviderSet::Live(prov_rx),
            async move {
                tokio::time::sleep(Duration::from_millis(300)).await;
                prov_tx.send(Arc::new(vec![provider])).unwrap(); // a provider appears
            },
        )
        .await;
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
        assert!(report.total_bytes() > 0);
        assert!(store.blobs().has(rig.hash_of(0)).await.unwrap());
    }

    /// Task 10: `LiveRunOptions.delivered` is forwarded into every child
    /// [`athenaeum_net::sharing::iroh::assign::AssignmentOptions`] `run_live` builds,
    /// and `transfer_once` feeds it the exact bytes each provider delivered —
    /// their sum equals what the report records for the run.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn delivered_deltas_sum_to_the_reported_payload_bytes() {
        let rig = ts::landed_rig(2).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let provider = rig.node.endpoint_addr().id;
        let seen: Arc<std::sync::Mutex<Vec<(String, [u8; 32], u64)>>> = Default::default();
        let sink: athenaeum_net::sharing::iroh::assign::DeliveredSink = {
            let seen = Arc::clone(&seen);
            Arc::new(move |k: &str, p: [u8; 32], d: u64| {
                seen.lock().unwrap().push((k.to_string(), p, d))
            })
        };
        let mut opts = ts::live_opts(2, crate::sharing::noop_provider_telemetry());
        opts.delivered = Some(sink);
        let (item0, _c0) = ts::rig_item(&rig, 0, ProviderSet::Fixed(Arc::new(vec![provider])));
        let (item1, _c1) = ts::rig_item(&rig, 1, ProviderSet::Fixed(Arc::new(vec![provider])));
        let run = ts::drive_live(
            &store,
            ts::live_dialer(&me, &[&rig.node]),
            vec![item0, item1],
            opts,
            async {},
        )
        .await;
        let seen = seen.lock().unwrap();
        let total: u64 = seen.iter().map(|(_, _, d)| d).sum();
        assert_eq!(total, run.report.total_bytes());
        assert!(seen.iter().all(|(_, p, _)| *p == *provider.as_bytes()));
        let keys: std::collections::BTreeSet<&str> =
            seen.iter().map(|(k, _, _)| k.as_str()).collect();
        assert_eq!(keys.len(), 2, "both items reported under their own keys");
    }

    /// Task 15 (T12 carry): raising the stream limit takes a queued item at
    /// once — the run wakes on the limit's watch instead of waiting for its
    /// next join, item or yield.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn raising_the_stream_limit_takes_a_queued_item_at_once() {
        let rig = ts::landed_rig(2).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let provider = rig.node.endpoint_addr().id;
        // item 0 waits forever on an empty live set; item 1 could run
        let (_empty_tx, empty_rx) =
            tokio::sync::watch::channel(Arc::new(Vec::<iroh::EndpointId>::new()));
        let (waiting, _c0) = ts::rig_item(&rig, 0, ProviderSet::Live(empty_rx));
        let (ready, _c1) = ts::rig_item(&rig, 1, ProviderSet::Fixed(Arc::new(vec![provider])));
        let (item_tx, item_rx) = tokio::sync::mpsc::channel(4);
        item_tx.send(waiting).await.unwrap();
        item_tx.send(ready).await.unwrap();
        let mut opts = ts::live_opts(1, crate::sharing::noop_provider_telemetry());
        let limit = Arc::clone(&opts.max_in_flight);
        let (limit_tx, limit_rx) = tokio::sync::watch::channel(1usize);
        opts.limit_changed = Some(limit_rx);
        let (done_tx, mut done_rx) = tokio::sync::mpsc::unbounded_channel();
        let (verdict_tx, _verdicts) = tokio::sync::mpsc::unbounded_channel();
        let (_yield_tx, yield_rx) = tokio::sync::watch::channel(false);
        let dialer = ts::live_dialer(&me, &[&rig.node]);
        let run = tokio::spawn({
            let store = store.clone();
            async move {
                athenaeum_net::sharing::iroh::assign::run_live(
                    &store, dialer, item_rx, opts, done_tx, verdict_tx, yield_rx,
                )
                .await
            }
        });
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(
            done_rx.try_recv().is_err(),
            "one slot, held by the waiting item"
        );
        limit.store(2, std::sync::atomic::Ordering::Relaxed);
        limit_tx.send(2).unwrap();
        let (key, out) = tokio::time::timeout(Duration::from_secs(10), done_rx.recv())
            .await
            .expect("the raised limit took the queued item at once")
            .unwrap();
        assert_eq!(key, "f01");
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
        run.abort();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_refusing_provider_is_excluded_for_the_hash_without_a_strike() {
        // provider A edited its file (serve check refuses: ERR_PERMISSION), B serves
        let (a, b) = ts::two_landed_providers().await;
        ts::overwrite_same_size(&a.frames[0].2);
        let me = ts::bare_node().await;
        ts::pair(&me, &a.node).await;
        ts::pair(&me, &b.node).await;
        let store = ts::scratch_store();
        let (out, verdicts) =
            ts::run_one_live_fixed(&me, &store, a.hash_of(0), a.frames[0].1.clone(), &[&a, &b])
                .await;
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
        let a_id = a.node.endpoint_addr().id;
        assert!(
            verdicts
                .iter()
                .any(|v| matches!(v, LiveVerdict::Refused { provider, .. } if *provider == a_id)),
            "{verdicts:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_busy_provider_is_retried_later_and_another_one_serves_now() {
        let (a, b) = ts::two_landed_providers().await;
        a.node.set_collab_upload_limit(1);
        let _busy = a.node.collab_stream_gauge_for_test().try_acquire().unwrap();
        let me = ts::bare_node().await;
        ts::pair(&me, &a.node).await;
        ts::pair(&me, &b.node).await;
        let store = ts::scratch_store();
        let (out, verdicts) =
            ts::run_one_live_fixed(&me, &store, a.hash_of(0), a.frames[0].1.clone(), &[&a, &b])
                .await;
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
        let a_id = a.node.endpoint_addr().id;
        assert!(
            verdicts
                .iter()
                .any(|v| matches!(v, LiveVerdict::Busy { provider } if *provider == a_id)),
            "{verdicts:?}"
        );
    }

    /// With only a busy provider, the item waits for a free stream — no
    /// strike, no exhausted ladder — and is served once one frees up.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_lone_busy_provider_serves_once_a_stream_frees_up() {
        let rig = ts::landed_rig(1).await;
        rig.node.set_collab_upload_limit(1);
        let busy = rig
            .node
            .collab_stream_gauge_for_test()
            .try_acquire()
            .unwrap();
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let (out, _report) = ts::run_one_live(
            &me,
            &store,
            &rig,
            0,
            ProviderSet::Fixed(Arc::new(vec![rig.node.endpoint_addr().id])),
            async move {
                // Longer than the whole failure ladder would allow for
                // six busy refusals if each spent a round.
                tokio::time::sleep(Duration::from_secs(5)).await;
                drop(busy);
            },
        )
        .await;
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_stops_one_item_and_keeps_its_partial_bytes() {
        let rig = ts::landed_rig_big(1, 64 * 1024 * 1024).await; // one 64 MiB frame
        rig.node.set_upload_limit(8 * 1024 * 1024); // slow it down: 8 MB/s
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let out = ts::run_one_live_cancel_once_moving(&me, &store, &rig, 0).await;
        assert!(matches!(out, ItemOutcome::Cancelled), "{out:?}");
        assert!(matches!(
            store.blobs().status(rig.hash_of(0)).await.unwrap(),
            BlobStatus::Partial { .. }
        ));
    }

    /// T12 ruling R4 (replaces the retired wave-2 resume test): a fetch cut
    /// off mid-transfer — cancelled, then its provider gone — resumes from
    /// its verified ranges on a second run against another provider holding
    /// the same bytes, moving fewer bytes than the whole frame.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_live_fetch_resumes_from_partial_bytes_after_the_provider_drops() {
        const SIZE: usize = 64 * 1024 * 1024;
        let a = ts::landed_rig_big(1, SIZE).await;
        let b = ts::landed_rig_big(1, SIZE).await;
        let hash = a.hash_of(0);
        assert_eq!(hash, b.hash_of(0), "the same frame on both providers");
        a.node.set_upload_limit(8 * 1024 * 1024);
        let me = ts::bare_node().await;
        ts::pair(&me, &a.node).await;
        ts::pair(&me, &b.node).await;
        let store = ts::scratch_store();

        let out = ts::run_one_live_cancel_once_moving(&me, &store, &a, 0).await;
        assert!(matches!(out, ItemOutcome::Cancelled), "{out:?}");
        assert!(matches!(
            store.blobs().status(hash).await.unwrap(),
            BlobStatus::Partial { .. }
        ));
        a.node.shutdown().await; // the provider drops

        let (out, report) = ts::run_one_live(
            &me,
            &store,
            &b,
            0,
            ProviderSet::Fixed(Arc::new(vec![b.node.endpoint_addr().id])),
            async {},
        )
        .await;
        assert!(matches!(out, ItemOutcome::Done), "{out:?}");
        assert!(matches!(
            store.blobs().status(hash).await.unwrap(),
            BlobStatus::Complete { .. }
        ));
        let moved = report.total_bytes();
        assert!(
            moved > 0 && moved < SIZE as u64,
            "the second run moved only the missing ranges: {moved} of {SIZE} ({report:?})"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_stream_cap_bounds_concurrent_items_and_yield_stops_taking_new_ones() {
        let rig = ts::landed_rig(4).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let stats = ts::run_many_live(
            &me, &store, &rig, /*max_in_flight*/ 1, /*yield after first*/ true,
        )
        .await;
        assert_eq!(stats.max_concurrent, 1);
        assert_eq!(
            stats.completed, 1,
            "yield: the in-flight item finished, the queued ones were not taken"
        );
        assert!(stats.returned_early);
    }

    /// Without a yield the cap still holds and every queued item completes;
    /// the run returns once the closed channel is drained.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_stream_cap_holds_across_a_whole_queue() {
        let rig = ts::landed_rig(4).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let stats = ts::run_many_live(&me, &store, &rig, 2, false).await;
        assert!(stats.max_concurrent <= 2, "{}", stats.max_concurrent);
        assert_eq!(stats.completed, 4);
        assert!(!stats.returned_early);
    }

    // ─── fix round 1 ─────────────────────────────────────────────────────

    /// I1: an item waiting on an empty live set is not transferring, so a
    /// yield cuts it at once — it does not hold its slot until a provider
    /// appears.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_waiting_item_is_cut_at_once_by_a_yield() {
        let me = ts::bare_node().await;
        let store = ts::scratch_store();
        let (_prov_tx, prov_rx) =
            tokio::sync::watch::channel(Arc::new(Vec::<iroh::EndpointId>::new()));
        let hash = iroh_blobs::Hash::new(b"a frame nobody holds yet");
        let (item, _cancel) = ts::live_item("f00", hash, 1024, ProviderSet::Live(prov_rx));
        let (outcomes, after_yield) = ts::run_live_then_yield(
            &store,
            ts::live_dialer(&me, &[]),
            vec![item],
            Duration::from_millis(300),
        )
        .await;
        assert!(
            after_yield < Duration::from_secs(2),
            "the run returned {after_yield:?} after the yield"
        );
        assert_eq!(outcomes.len(), 1);
        assert!(
            matches!(outcomes[0].1, ItemOutcome::Cancelled),
            "{outcomes:?}"
        );
    }

    /// I2 (a): a provider that refused, left the live set and came back is
    /// asked again — its exclusion ended when it was seen absent.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_provider_that_leaves_and_returns_is_asked_again() {
        let (a, b) = ts::two_landed_providers().await;
        // A refuses (its row is not held); B is busy, so the item waits.
        ts::set_frame_state_raw(&a, 0, LocalState::Idle);
        b.node.set_collab_upload_limit(1);
        let busy = b.node.collab_stream_gauge_for_test().try_acquire().unwrap();
        let me = ts::bare_node().await;
        ts::pair(&me, &a.node).await;
        ts::pair(&me, &b.node).await;
        let store = ts::scratch_store();
        let (a_id, b_id) = (a.node.endpoint_addr().id, b.node.endpoint_addr().id);
        let (prov_tx, prov_rx) = tokio::sync::watch::channel(Arc::new(vec![a_id, b_id]));
        let (item, _cancel) =
            ts::live_item(&a.frames[0].1, a.hash_of(0), 0, ProviderSet::Live(prov_rx));
        let run = ts::drive_live(
            &store,
            ts::live_dialer(&me, &[&a.node, &b.node]),
            vec![item],
            ts::live_opts(8, crate::sharing::noop_provider_telemetry()),
            async {
                tokio::time::sleep(Duration::from_millis(800)).await;
                prov_tx.send_replace(Arc::new(vec![b_id])); // A leaves
                tokio::time::sleep(Duration::from_millis(300)).await;
                ts::set_frame_state_raw(&a, 0, LocalState::Held);
                prov_tx.send_replace(Arc::new(vec![a_id, b_id])); // A comes back
            },
        )
        .await;
        drop(busy);
        assert_eq!(run.outcomes.len(), 1);
        assert!(
            matches!(run.outcomes[0].1, ItemOutcome::Done),
            "{:?}",
            run.outcomes
        );
        assert!(
            run.verdicts
                .iter()
                .any(|v| matches!(v, LiveVerdict::Refused { provider, .. } if *provider == a_id)),
            "{:?}",
            run.verdicts
        );
        assert!(
            run.report
                .per_provider
                .get(&a_id)
                .is_some_and(|s| s.bytes > 0),
            "A served it after coming back: {:?}",
            run.report
        );
    }

    /// I2 (b): a live item whose every provider refused it fails at once,
    /// with a cause the scheduler recognises.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_live_item_every_provider_refused_fails_to_the_scheduler() {
        let rig = ts::landed_rig(1).await;
        ts::set_frame_state_raw(&rig, 0, LocalState::Idle);
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let (_prov_tx, prov_rx) =
            tokio::sync::watch::channel(Arc::new(vec![rig.node.endpoint_addr().id]));
        let started = std::time::Instant::now();
        let (out, _report) =
            ts::run_one_live(&me, &store, &rig, 0, ProviderSet::Live(prov_rx), async {}).await;
        assert!(started.elapsed() < Duration::from_secs(5));
        let ItemOutcome::Failed(e) = out else {
            panic!("expected Failed, got {out:?}");
        };
        assert!(is_refused_by_every_provider(&e), "{e:#}");
        assert!(
            format!("{e:#}").starts_with("refused by every provider"),
            "{e:#}"
        );
    }

    /// I3: set changes that wake an item early from a failure backoff spend
    /// no round — ten of them, more than the whole ladder, do not fail it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn set_changes_during_a_backoff_spend_no_round() {
        let rig = ts::landed_rig(1).await;
        let me = ts::bare_node().await;
        ts::pair(&me, &rig.node).await;
        let store = ts::scratch_store();
        let provider = rig.node.endpoint_addr().id;
        // No address at first: every dial fails, the provider is struck into
        // backoff after three.
        let book: Arc<std::sync::Mutex<Option<iroh::EndpointAddr>>> =
            Arc::new(std::sync::Mutex::new(None));
        let dialer = {
            let book = Arc::clone(&book);
            let (events, _) = tokio::sync::mpsc::unbounded_channel();
            Dialer {
                pool: athenaeum_net::sharing::iroh::collab_pool::CollabPool::new(me.endpoint(), events),
                addrs: Arc::new(move |_| book.lock().unwrap().clone()),
            }
        };
        let (prov_tx, prov_rx) = tokio::sync::watch::channel(Arc::new(vec![provider]));
        let (item, _cancel) = ts::live_item(
            &rig.frames[0].1,
            rig.hash_of(0),
            0,
            ProviderSet::Live(prov_rx),
        );
        let addr = rig.node.endpoint_addr();
        let run = ts::drive_live(
            &store,
            dialer,
            vec![item],
            ts::live_opts(8, crate::sharing::noop_provider_telemetry()),
            async {
                tokio::time::sleep(Duration::from_millis(100)).await;
                for _ in 0..10 {
                    prov_tx.send_replace(Arc::new(vec![provider]));
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
                *book.lock().unwrap() = Some(addr);
            },
        )
        .await;
        assert_eq!(run.outcomes.len(), 1);
        assert!(
            matches!(run.outcomes[0].1, ItemOutcome::Done),
            "{:?}",
            run.outcomes
        );
        assert!(
            run.verdicts
                .iter()
                .filter(|v| matches!(v, LiveVerdict::DialFailed { .. }))
                .count()
                >= 3,
            "the provider was struck into backoff first: {:?}",
            run.verdicts
        );
    }
}
