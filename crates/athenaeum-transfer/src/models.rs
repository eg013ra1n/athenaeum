//! Persisted row types for the sync engine and their text encodings.
//!
//! These structs mirror the `sync_outbound` / `sync_history` tables (DDL in
//! [`super::store`]). The engine and store map them to/from SQLite columns; the
//! serde derives (camelCase) exist for the later IPC surface (task M3) — the DB
//! encoding goes through the explicit [`OutboundState::as_str`] /
//! [`OutboundState::from_db`] helpers, not serde.

use anyhow::{anyhow, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use athenaeum_net::sharing::types::{NodeId, PackageLayout};

/// Sender-side lifecycle of one outbound package.
///
/// Collapsed for v1 (see the [module docs](super)): `Delivered` is retained in
/// the enum — keeping the DDL `state TEXT` value space stable for later tasks —
/// but is never written by the engine, which learns completion from the peer's
/// ack. Terminal states are [`Confirmed`](Self::Confirmed),
/// [`Failed`](Self::Failed) and [`Cancelled`](Self::Cancelled); everything else
/// is non-terminal and re-driven on crash-resume — except
/// [`Preparing`](Self::Preparing), whose in-progress staging a restart cannot
/// resume, so the startup heal fails it instead of re-driving it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum OutboundState {
    /// Row inserted, payload not yet staged: the preparation worker is copying +
    /// hashing into `package_ref` (transfer-prepare spec §3). Cancellable; a
    /// restart heals it to [`Failed`](Self::Failed) — a half-staged package dir
    /// is never handed to the engine.
    Preparing,
    /// Persisted, not yet advertised to the peer.
    Queued,
    /// Announced to the peer; awaiting pull.
    Announced,
    /// Peer is (or should be) pulling the package; awaiting the ack.
    Transferring,
    /// Reserved (v1-unused): a distinct "peer finished pulling, not yet acked"
    /// signal that loopback/iroh do not surface to the sender.
    Delivered,
    /// Peer acked receipt — terminal success. **Requires every frame's receipt
    /// to be non-`Rejected`** (task A7 fix-review): `Confirmed` means "all
    /// frames ingested-or-duplicate". An ack carrying any `Rejected` receipt is
    /// a partial delivery — the engine does NOT confirm; the package stays in
    /// flight so the normal ack-timeout/retry path re-announces (redelivery)
    /// forever until the peer accepts every frame. Pending states never expire
    /// from a timeout (delivery-forever cycle, Tasks 1–2).
    Confirmed,
    /// Terminal failure reserved for a **local, unrecoverable** payload problem
    /// (e.g. the package dir is gone — see the missing-payload guard) or a
    /// legacy row written before the delivery-forever cycle. It is NOT reached
    /// from ack timeouts or from partial/rejected acks: those re-deliver forever
    /// (`Confirmed` doc) rather than exhausting to `Failed`.
    Failed,
    /// User cancel — terminal. Reached when the sender explicitly cancels an
    /// in-flight package, or (a later task) when the receiver acks every frame
    /// as cancelled. Distinct from [`Failed`](Self::Failed) so the UI and retry
    /// eligibility can tell "user gave up" apart from "payload broke".
    Cancelled,
}

impl OutboundState {
    /// Stable lowercase text stored in the `state` column.
    pub fn as_str(&self) -> &'static str {
        match self {
            OutboundState::Preparing => "preparing",
            OutboundState::Queued => "queued",
            OutboundState::Announced => "announced",
            OutboundState::Transferring => "transferring",
            OutboundState::Delivered => "delivered",
            OutboundState::Confirmed => "confirmed",
            OutboundState::Failed => "failed",
            OutboundState::Cancelled => "cancelled",
        }
    }

    /// Parse the `state` column text. Errors on an unknown value rather than
    /// silently coercing.
    pub fn from_db(s: &str) -> Result<Self> {
        Ok(match s {
            "preparing" => OutboundState::Preparing,
            "queued" => OutboundState::Queued,
            "announced" => OutboundState::Announced,
            "transferring" => OutboundState::Transferring,
            "delivered" => OutboundState::Delivered,
            "confirmed" => OutboundState::Confirmed,
            "failed" => OutboundState::Failed,
            "cancelled" => OutboundState::Cancelled,
            other => return Err(anyhow!("unknown outbound state: {other}")),
        })
    }

    /// True for the three terminal states ([`Confirmed`](Self::Confirmed),
    /// [`Failed`](Self::Failed), [`Cancelled`](Self::Cancelled)) that
    /// crash-resume must *not* re-drive.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            OutboundState::Confirmed | OutboundState::Failed | OutboundState::Cancelled
        )
    }
}

/// Receiver-side lifecycle of one inbound package (`sync_inbound`, Task 11).
///
/// Mirrors [`OutboundState`]'s `as_str`/`from_db`/`is_terminal` shape. The
/// receiver walks a package `Announced → Fetching → Ingesting → Done`. An attempt
/// that ends short of that splits two ways (D2 §3.2): [`Waiting`](Self::Waiting)
/// when the SENDING DEVICE went away — non-terminal, because delivery-forever
/// obliges the sender to redeliver — and [`Failed`](Self::Failed) when WE cannot
/// accept the package (every frame rejected, a local fault, an ack we could not
/// hand back). Both carry the reason in `last_error`.
/// [`Cancelled`](Self::Cancelled) is the **attempt-level** cancelled terminal — a
/// receiver decline OR a sender revoke (`last_error = "by sender"`). Whether the
/// TRANSFER is final lives on the separate `declined_at` axis
/// ([`InboundRow::declined_at`], Decline Finality Axis §D3): a declined row
/// refuses every re-announce; a merely revoke-cancelled row resets on the
/// sender's resend like any other attempt terminal. Terminal states
/// ([`Done`](Self::Done), [`Failed`](Self::Failed), [`Cancelled`](Self::Cancelled))
/// are excluded from [`inbound_active`](super::store::inbound_active).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum InboundState {
    /// Advertised to us; not yet fetched.
    Announced,
    /// Pulling the package blobs (live `bytes_done` updates during this stage).
    Fetching,
    /// Fetched; landing + cataloguing the frames.
    Ingesting,
    /// NON-TERMINAL: an attempt ended because the sending device went away, and
    /// under delivery-forever the sender owes us another (D2 §3.1). Distinct from
    /// [`Failed`](Self::Failed), which means "we cannot accept this". The reason
    /// lives in `last_error`; the row stays in
    /// [`inbound_active`](super::store::inbound_active) so the status poll keeps it
    /// on screen without needing an event, and
    /// [`upsert_inbound_attempt`](super::store::upsert_inbound_attempt) revives it
    /// on the next announce like any other non-declined row.
    Waiting,
    /// Terminal success: all frames ingested (or a partial ingest with some
    /// rejections), or re-acked from the receipt log.
    Done,
    /// Terminal failure: the fetch failed, or every frame was rejected.
    Failed,
    /// Attempt cancelled — by the receiving user (decline) or by a sender revoke
    /// (`"by sender"`). NOT the finality signal by itself: transfer-level decline
    /// finality is `declined_at` (Decline Finality Axis §D3).
    Cancelled,
}

/// The `last_error` detail `handle_revoke` stamps on a sender-cancelled inbound
/// row. LOAD-BEARING STRING, single Rust source: the `declined_at` migration
/// backfill excludes exactly this detail so sender revokes never become receiver
/// declines (Decline Finality Axis §D1), and the frontend maps it to "Cancelled
/// by the sending device" (`src/components/transfers/presentation.ts` — keep the
/// TS literal in sync by hand, it cannot share a Rust const).
pub const REVOKED_BY_SENDER_DETAIL: &str = "by sender";

impl InboundState {
    /// Stable lowercase text stored in the `state` column.
    pub fn as_str(&self) -> &'static str {
        match self {
            InboundState::Announced => "announced",
            InboundState::Fetching => "fetching",
            InboundState::Ingesting => "ingesting",
            InboundState::Waiting => "waiting",
            InboundState::Done => "done",
            InboundState::Failed => "failed",
            InboundState::Cancelled => "cancelled",
        }
    }

    /// Parse the `state` column text. Errors on an unknown value rather than
    /// silently coercing.
    pub fn from_db(s: &str) -> Result<Self> {
        Ok(match s {
            "announced" => InboundState::Announced,
            "fetching" => InboundState::Fetching,
            "ingesting" => InboundState::Ingesting,
            "waiting" => InboundState::Waiting,
            "done" => InboundState::Done,
            "failed" => InboundState::Failed,
            "cancelled" => InboundState::Cancelled,
            other => return Err(anyhow!("unknown inbound state: {other}")),
        })
    }

    /// True for the three terminal states ([`Done`](Self::Done),
    /// [`Failed`](Self::Failed), [`Cancelled`](Self::Cancelled)) that
    /// [`inbound_active`](super::store::inbound_active) excludes and that
    /// [`set_inbound_state`](super::store::set_inbound_state) stamps `finished_at`
    /// for.
    ///
    /// [`Waiting`](Self::Waiting) is deliberately NOT among them (D2 §3.1): an
    /// attempt that ended because the peer vanished leaves the TRANSFER
    /// outstanding, so the row must stay active, keep its landing-dir claim, and
    /// revive on the sender's next announce.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            InboundState::Done | InboundState::Failed | InboundState::Cancelled
        )
    }
}

/// One row of `sync_inbound`: the durable state of a package we are receiving
/// (Task 11). Keyed uniquely on `(peer, package_id)`; `peer` is the sending
/// node id (hex). `bytes_done` is refreshed live during the fetch stage from the
/// transport's [`FetchEvent::Batch`](athenaeum_net::sharing::types::FetchEvent) ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundRow {
    pub id: i64,
    /// Sending peer's node id, hex-encoded.
    pub peer: String,
    pub package_id: String,
    pub state: InboundState,
    pub frame_count: u32,
    pub byte_size: u64,
    /// Cumulative bytes fetched so far (0 until the fetch stage reports progress).
    pub bytes_done: u64,
    /// The failure reason when `state` is [`Failed`](InboundState::Failed), else
    /// `None`.
    pub last_error: Option<String>,
    pub created_at: String,
    /// Stamped when the row reaches a terminal state, else `None`.
    pub finished_at: Option<String>,
    /// Human batch name carried in the v2 announce manifest (Transfers Status
    /// Model v2, §D1). `None` for a v1 announce (no name on the wire) or a legacy
    /// row created before this column. The receiver shows this instead of the raw
    /// `package_id`; written by the receiver at announce time.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The resolved on-disk landing directory for this package's files (Transfers
    /// Status Model v2, §D2): `<incoming_root>/<sender_slug>/<batch_slug>` for a
    /// named (v2) batch, collision-suffixed `_2`/`_3`… A v1/unnamed batch never
    /// resolves one (the receiver lands under `<incoming_root>/<sender_slug>`
    /// directly, computed at ingest time), so it stays `None`. Resolved ONCE per
    /// package at first landing and reused on resume so a restart lands into the
    /// same tree; written by the receiver.
    #[serde(default)]
    pub landing_dir: Option<String>,
    /// The durable per-transfer batch identity (Transfers Batch Model, §D1). The
    /// receiver's row is keyed `(peer, batch_uuid)` — ONE long-lived row across
    /// every attempt of one transfer — enforced by the `idx_sync_inbound_batch`
    /// unique index. Carried in a v3 announce; a v1/v2 (legacy) announce has no
    /// batch identity on the wire, so the receiver falls back to `batch_uuid :=`
    /// wire package id (B4), and a row created before this column stays `None`.
    /// New rows always set it via
    /// [`upsert_inbound_attempt`](super::store::upsert_inbound_attempt).
    #[serde(default)]
    pub batch_uuid: Option<String>,
    /// Collab forward-compat key (Transfers Batch Model, §D6): the `project_id`
    /// this transfer moves for, distinguishing a collab-swarm transfer from a
    /// personal one and giving the future planner its key. `None` for a personal
    /// sync (no project dimension).
    #[serde(default)]
    pub project_id: Option<String>,
    /// User-facing transfer generation counter (Transfers Batch Model §D5): the
    /// "attempt N" the UI shows. Starts at `1` on the first announce and is bumped
    /// ONLY by a receiver re-attempt ([`upsert_inbound_attempt`](super::store::upsert_inbound_attempt)'s
    /// existing-row reset branch) — NOT by the engine's internal announce-retries
    /// (which bump the noisy `attempts` column). Distinct from `attempts` so the UI
    /// has a clean "attempt N" that ignores announce churn.
    #[serde(default)]
    pub generation: u32,
    /// Transfer-level receiver-decline marker (Decline Finality Axis §D1):
    /// non-NULL ⇔ the receiving user declined this transfer and it is FINAL — every
    /// re-announce is re-acked all-cancelled without fetching, regardless of what
    /// the attempt-level [`state`](Self::state) says by now (a restart reconcile
    /// may overwrite it to `failed`; a sender revoke writes `cancelled` without
    /// touching this). Stamped first-write-wins by
    /// [`set_inbound_declined_at`](super::store::set_inbound_declined_at); never
    /// written by `handle_revoke`.
    #[serde(default)]
    pub declined_at: Option<String>,
    /// The announcing peer's device capability (`"athenaeum"` / `"perseus"`),
    /// stamped at announce time from the cached account-device capability map
    /// (Perseus UI v2, Task 9). Lets the Transfers UI show whether a received
    /// transfer came from a full Athenaeum peer or a send-only Perseus agent.
    /// Persisted onto the row (not looked up live) so it survives a later device
    /// revocation that empties the cache. `None` when the announcing peer was not
    /// in the cached capability map at announce time (or a row created before this
    /// column). Informational only — never gates a transfer.
    #[serde(default)]
    pub peer_capability: Option<String>,
}

/// Direction of a transfer recorded in [`HistoryRow`]. This sender-side task
/// only ever writes [`Sent`](Self::Sent); [`Received`](Self::Received) is for
/// the receiver task (A7) writing into the same table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Direction {
    Sent,
    Received,
}

impl Direction {
    /// Stable lowercase text stored in the `direction` column.
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Sent => "sent",
            Direction::Received => "received",
        }
    }

    /// Parse the `direction` column text.
    pub fn from_db(s: &str) -> Result<Self> {
        Ok(match s {
            "sent" => Direction::Sent,
            "received" => Direction::Received,
            other => return Err(anyhow!("unknown direction: {other}")),
        })
    }
}

/// One row of `sync_outbound`: the durable state of a package we are sending.
///
/// `package_ref` is the on-disk package directory (task A3 layout); the engine
/// re-reads its manifest to (re-)advertise and to build history. `peer` is the
/// destination node id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutboundRow {
    pub id: i64,
    /// Package directory path.
    pub package_ref: String,
    pub peer: NodeId,
    pub state: OutboundState,
    pub attempts: u32,
    pub created_at: String,
    pub confirmed_at: Option<String>,
    /// The most recent failed-attempt reason (Task 9), or `None` when the package
    /// has never failed / was cleared on success or confirm. Written by the engine
    /// on each failed serve/announce attempt and each ack-timeout, cleared when the
    /// package announces successfully or reaches [`Confirmed`](OutboundState::Confirmed);
    /// surfaced beside `attempts` on the Perseus status page so an operator sees
    /// *why* a package is stuck or failed, not just that it retried.
    #[serde(default)]
    pub last_error: Option<String>,
    /// The wall-clock deadline (RFC3339 UTC, formatted like `created_at`) of the
    /// next scheduled retry attempt (Task 2), or `None` when the package is not
    /// currently waiting out a backoff window — it is awaiting an ack or terminal.
    /// Written by the engine every time it arms a `Retry` deadline and cleared on
    /// a successful announce / terminal transition, so the Transfers UI can render
    /// a live countdown and a restart re-arms honestly. Read by tasks 9/14.
    #[serde(default)]
    pub next_retry_at: Option<String>,
    /// The stable wire `package_id` (a v4 UUID string) minted for this row's
    /// announce (zombie-inbound fix). `None` until the engine's first successful
    /// announce build persists it; from then on every crash-resume re-announce
    /// reuses it, so the wire id is stable across sender restarts and the
    /// receiver's `sync_inbound` row (keyed on the wire id) is reused rather than
    /// orphaned. A re-enqueue (retry) is a fresh row that starts `None` and mints
    /// a new id — deliberate, so a resend transfers anew instead of replay-acking
    /// from stale receiver receipts.
    #[serde(default)]
    pub wire_package_id: Option<String>,
    /// Human batch name for this send (Transfers Status Model v2, §D1) — an
    /// auto-derived-then-editable label (frame-set name / common root dir / `N
    /// files — <ts>`) that travels in the v2 announce manifest so both sides show
    /// the same name. `None` for a legacy row created before this column; the send
    /// path fills it. The raw UUIDs appear only in the Details tab.
    #[serde(default)]
    pub display_name: Option<String>,
    /// User-facing transfer generation counter (Transfers Batch Model §D5): the
    /// "attempt N" the UI shows. Starts at `1` at enqueue and is bumped ONLY by
    /// [`reset_outbound_for_resend`](super::store::reset_outbound_for_resend) (a
    /// user-driven resend) — NOT by the engine's internal announce-retries (which
    /// bump the noisy `attempts` column). Distinct from `attempts` so the UI has a
    /// clean "attempt N" that ignores announce churn.
    #[serde(default)]
    pub generation: u32,
    /// Receiver landing layout for this transfer (Perseus mirror-hierarchy, spec
    /// 2026-07-27): [`Batch`](PackageLayout::Batch) — the per-transfer
    /// `<sender_slug>/<batch_slug>/` folder — or [`Mirror`](PackageLayout::Mirror),
    /// the stable `<sender_slug>/<rel_path>` capture-mirror tree. Stamped once at
    /// enqueue and constant for the transfer's life, so a resend lands where the
    /// first attempt did. `Batch` for every legacy row (the column's DB default).
    #[serde(default)]
    pub layout: PackageLayout,
}

/// One row of `sync_history`: an append-only audit entry for a per-frame
/// transfer event (transfer started, confirmed, failed, or cancelled).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct HistoryRow {
    pub frame_uuid: String,
    pub filename: String,
    pub object: Option<String>,
    /// Peer node id, hex-encoded.
    pub peer_device: String,
    pub direction: Direction,
    pub bytes: u64,
    pub started_at: String,
    pub finished_at: Option<String>,
    /// Short outcome tag: `sent`, `ingested`, `duplicate`, `rejected`, `failed`
    /// (or the composite `failed: rejected frame(s) <uuids>`), or `cancelled`.
    /// Retention / manual-deletion audit rows reuse this column too:
    /// `retention_deleted` (an automatic retention pass) and `deleted_manual`
    /// (the web "Delete selected" action).
    pub outcome: String,
    /// Stage-II collab provenance: the `project_id` this frame moved for, taken
    /// from the manifest record's [`ProjectStamp`](crate::package::ProjectStamp).
    /// `None` for a personal-sync transfer (no project dimension) — the Transfers
    /// UI shows a project chip only for the collab rows.
    // The field docs are the generated TypeScript's comments, which stay byte-identical across the crate split; this
    // intra-doc link names a path in `athenaeum-net`, so rustdoc cannot resolve it from here.
    #[allow(rustdoc::broken_intra_doc_links)]
    #[serde(default)]
    pub project: Option<String>,
    /// The per-package batch key this frame-transfer belonged to (Task 14) — the
    /// durable handle each side already knows: the SENDER stamps its package
    /// dir's basename (== the last component of `sync_outbound.package_ref`), the
    /// RECEIVER stamps the wire announce `package_id` (== `sync_inbound.package_id`).
    /// [`list_transfer_files`](crate::api::sync::list_transfer_files) recovers the
    /// same key from the outbound / inbound row to join a package's per-frame
    /// verdicts back to its manifest. Legacy rows written before this column stay
    /// `None`.
    // Same intra-doc-link note as on `project`: the link names a path in `athenaeum-core`.
    #[allow(rustdoc::broken_intra_doc_links)]
    #[serde(default)]
    pub package_id: Option<String>,
    /// The human batch name this transfer belonged to (Transfers Status Model v2,
    /// §D1) — mirrors [`OutboundRow::display_name`] / [`InboundRow::display_name`]
    /// so the transfer log can show the named batch without re-joining the live
    /// row. `None` for legacy rows and for callers that do not yet supply it
    /// (later tasks fill it).
    #[serde(default)]
    pub batch_name: Option<String>,
}

/// Minimal query surface for [`SyncStore::search_history`](super::store::SyncStore::search_history).
///
/// Exact-match filters on `filename`, `object`, `direction`, and/or `peer_device`
/// (all optional; `None` = unfiltered), newest-first, capped at `limit`. Every
/// filter is applied SQL-side in [`search_history_rows`](super::store::search_history_rows)
/// (task M3 added `direction`/`peer` so the Transfers UI can split the log by
/// send/receive and by peer without post-filtering in the client).
#[derive(Debug, Clone, Default)]
pub struct HistoryQuery {
    pub filename: Option<String>,
    pub object: Option<String>,
    /// Restrict to one transfer direction (`Sent` / `Received`).
    pub direction: Option<Direction>,
    /// Exact peer node id (hex) to restrict to.
    pub peer: Option<String>,
    /// Exact `project_id` filter (unfiltered when absent) — the Transfers UI's
    /// project-dimension passthrough (Stage II collab, Task 11).
    pub project: Option<String>,
    /// Exact per-package batch-key filter (unfiltered when absent) — Task 14's
    /// per-batch detail read (`list_transfer_files`)
    /// scopes a package's per-frame rows by [`HistoryRow::package_id`].
    pub package_id: Option<String>,
    /// When `true`, drop per-frame collab landing rows (`project IS NOT NULL
    /// AND package_id IS NULL`) — `list_history`'s
    /// Transfers-page read sets this so collab traffic shows up as receive
    /// sessions (Task 13), not as one row per landed frame crowding out
    /// personal transfers. Every other caller (per-batch detail reads,
    /// direct [`SyncStore::search_history`](super::store::SyncStore::search_history)
    /// callers) leaves this `false` (the `Default`) to keep today's behaviour.
    pub exclude_collab_landings: bool,
    pub limit: u32,
}

// ── Transfers Status Model v2: per-file rows + event-log rows ────────────────
//
// The DB-side cousins of the wire manifest ([`AnnounceFileEntry`](athenaeum_net::sharing::types::AnnounceFileEntry)):
// one persisted row per file per batch on each side, so per-file status survives
// restart/resume (spec §D4), plus a capped per-batch event journal (§D7). DDL +
// CRUD live in [`super::store`]; text encodings go through the explicit
// `as_str`/`from_db` helpers, not serde.

/// Sender-side lifecycle of one file within an outbound batch (`sync_outbound_files`,
/// §D4). Mirrors [`OutboundState`]'s `as_str`/`from_db` shape: a file walks
/// `Pending → Sending → Uploaded → Done`. `Uploaded` means "the sender finished
/// serving this file's bytes"; `Done` means the batch ack recorded the receiver's
/// per-frame verdict for it. [`Failed`](Self::Failed) is the one rung off that
/// walk — terminal, and the only ERROR state: the file whose staging broke a
/// preparation that never reached the engine (transfer-prepare spec §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum OutboundFileState {
    /// Persisted at build time; not yet served.
    Pending,
    /// Bytes are being served to the peer (live `bytes_done` updates here).
    Sending,
    /// The sender finished serving this file's bytes; awaiting the batch ack.
    Uploaded,
    /// The batch ack recorded this file's per-frame receipt — terminal.
    Done,
    /// This file broke its transfer — terminal, and an ERROR (unlike
    /// [`Done`](Self::Done), which covers cancelled/duplicate verdicts too).
    /// Written only by the API-layer settle
    /// ([`settle_outbound_files_terminal`](super::store::settle_outbound_files_terminal)),
    /// for the one file whose staging failed before the batch ever reached the
    /// engine (transfer-prepare spec §3); the engine itself never produces it.
    /// The grouped-counts SQL
    /// ([`outbound_file_counts`](super::store::outbound_file_counts)) has always
    /// classified `state = 'failed'` as failed on both directions — this variant
    /// makes the value writable and readable rather than a parse error.
    Failed,
}

impl OutboundFileState {
    /// Stable lowercase text stored in the `state` column.
    pub fn as_str(&self) -> &'static str {
        match self {
            OutboundFileState::Pending => "pending",
            OutboundFileState::Sending => "sending",
            OutboundFileState::Uploaded => "uploaded",
            OutboundFileState::Done => "done",
            OutboundFileState::Failed => "failed",
        }
    }

    /// Parse the `state` column text. Errors on an unknown value rather than
    /// silently coercing.
    pub fn from_db(s: &str) -> Result<Self> {
        Ok(match s {
            "pending" => OutboundFileState::Pending,
            "sending" => OutboundFileState::Sending,
            "uploaded" => OutboundFileState::Uploaded,
            "done" => OutboundFileState::Done,
            "failed" => OutboundFileState::Failed,
            other => return Err(anyhow!("unknown outbound file state: {other}")),
        })
    }
}

/// Receiver-side lifecycle of one file within an inbound batch (`sync_inbound_files`,
/// §D4). Mirrors [`InboundState`]'s `as_str`/`from_db` shape: a file walks
/// `Announced → Fetching → Fetched → Done`, or lands `Failed` when its fetch/ingest
/// fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum InboundFileState {
    /// Advertised in the announce manifest; not yet fetched.
    Announced,
    /// Pulling this file's bytes (live `bytes_done` updates here).
    Fetching,
    /// Bytes complete, verdict pending — the receive-side twin of
    /// [`OutboundFileState::Uploaded`] (D2 §3.4). Counted as done by
    /// [`grouped_file_counts`](super::store::grouped_file_counts) through the same
    /// predicate, which is what makes the receiver's file counter climb DURING a
    /// transfer instead of sitting at zero until the whole batch is ingested.
    Fetched,
    /// Fetched + ingested — terminal success.
    Done,
    /// The fetch or ingest of this file failed — terminal failure (the batch as a
    /// whole never fails; a per-file failure is recorded here).
    Failed,
}

impl InboundFileState {
    /// Stable lowercase text stored in the `state` column.
    pub fn as_str(&self) -> &'static str {
        match self {
            InboundFileState::Announced => "announced",
            InboundFileState::Fetching => "fetching",
            InboundFileState::Fetched => "fetched",
            InboundFileState::Done => "done",
            InboundFileState::Failed => "failed",
        }
    }

    /// Parse the `state` column text. Errors on an unknown value rather than
    /// silently coercing.
    pub fn from_db(s: &str) -> Result<Self> {
        Ok(match s {
            "announced" => InboundFileState::Announced,
            "fetching" => InboundFileState::Fetching,
            "fetched" => InboundFileState::Fetched,
            "done" => InboundFileState::Done,
            "failed" => InboundFileState::Failed,
            other => return Err(anyhow!("unknown inbound file state: {other}")),
        })
    }
}

/// One row of `sync_outbound_files`: the durable per-file state of a file within
/// an outbound batch (§D4). Keyed uniquely on `(outbound_id, rel_path)`.
/// `bytes_done` is checkpointed on state transitions and serve ticks; `outcome`
/// carries the receiver's per-frame verdict text (same encoding as
/// [`sync_receipts`](super::store::DDL_RECEIPTS)) once the ack lands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutboundFileRow {
    /// Parent `sync_outbound.id`.
    pub outbound_id: i64,
    /// Path of this file relative to the batch root (structured per §D2).
    pub rel_path: String,
    pub byte_size: u64,
    pub frame_uuid: String,
    pub state: OutboundFileState,
    /// Cumulative bytes served so far (0 until the serve stage reports progress).
    pub bytes_done: u64,
    /// The receiver's per-frame verdict text once the ack lands, else `None`.
    pub outcome: Option<String>,
    /// A per-file error detail when this file's send fails, else `None`.
    pub error: Option<String>,
    pub updated_at: String,
}

/// One row of `sync_inbound_files`: the durable per-file state of a file within
/// an inbound batch (§D4). Keyed uniquely on `(inbound_id, rel_path)`; created at
/// announce time from the v2 manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundFileRow {
    /// Parent `sync_inbound.id`.
    pub inbound_id: i64,
    /// Path of this file relative to the batch root (from the announce manifest).
    pub rel_path: String,
    pub byte_size: u64,
    pub frame_uuid: String,
    pub state: InboundFileState,
    /// Cumulative bytes fetched so far (0 until the fetch stage reports progress).
    pub bytes_done: u64,
    /// The local ingest verdict text once known, else `None`.
    pub outcome: Option<String>,
    /// A per-file error detail when this file's fetch/ingest fails, else `None`.
    pub error: Option<String>,
    pub updated_at: String,
}

/// One row of `sync_events`: a single timestamped entry in a batch's event
/// journal (§D7 — the detail pane's **Log** tab). The `(direction, batch_key)`
/// pair scopes a journal to one batch on one side; the table keeps only the
/// newest ~200 rows per pair (see [`append_sync_event`](super::store::append_sync_event)).
/// `batch_key` is not carried on the struct — it is the query scope, not per-row
/// data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncEventRow {
    pub id: i64,
    /// Which half of the transfer this journal belongs to
    /// ([`Sent`](Direction::Sent) / [`Received`](Direction::Received)).
    pub direction: Direction,
    /// RFC3339 UTC timestamp (rendered like the other sync columns).
    pub ts: String,
    /// Short snake_case event kind (`announce_sent`, `dial_failed`,
    /// `retry_scheduled`, `serve_start`, `uploaded`, `ack_received`,
    /// `fetch_start`, `fetch_done`, `ingest_done`, `cancel`, `reject`, …).
    pub kind: String,
    /// Optional human detail (e.g. a class-tagged error). `None` for a bare event.
    pub detail: Option<String>,
}

/// Per-file rollup for one transfer batch (Transfers Status Model v2 §D5),
/// aggregated from the per-file tables (`sync_outbound_files` /
/// `sync_inbound_files`) with ONE grouped query per direction per status poll.
///
/// `done` and `failed` are mutually exclusive; the remainder (`total - done -
/// failed`) is still in flight. See
/// [`crate::store::outbound_file_counts`] for the exact SQL and the
/// precise definitions:
/// - **failed** — a file whose per-file `state` is `failed` OR whose `outcome`
///   starts with `rejected` (the receiver refused it).
/// - **done** — a file that reached `done`/`uploaded` AND was not rejected
///   (a user-cancelled file counts as `done`: terminal, not an error).
/// - **duplicate** — a file the peer already held (`outcome = 'duplicate'`), a
///   SUBSET of `done` (and of `total`), never a sibling. On the send side these
///   are the §D4 want-subset exclusions: settled `done` at negotiate, never
///   transferred — so a raw "done of total" over the full manifest reads
///   346 of 562 while the receiver, whose announce carries only the want
///   subset, reads 84 of 300. The sender's progress line subtracts them (files
///   AND bytes) and says where the rest went ("84 of 300 · 262 already on
///   peer"). A receiver-ingest duplicate (travelled, then found in the catalog)
///   lands here too once the ack settles it; inbound rows carry only that kind,
///   and the receive-side UI ignores the field.
/// - **total_bytes** — the `byte_size` sum of EVERY row, whatever its state.
///   Not a progress figure: it is the batch's declared size, known from the
///   per-file rows alone, which is what a `preparing` row's summary falls back
///   to while its payload dir (and therefore its manifest) does not exist yet
///   (transfer-prepare spec §3.8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TransferFileCounts {
    /// Total per-file rows for the batch (0 for a legacy pre-v2 batch with no
    /// per-file rows — the summary's `file_count` is the manifest fallback).
    pub total: u32,
    /// Files that finished transferring and were not rejected.
    pub done: u32,
    /// Files that failed or were rejected by the peer.
    pub failed: u32,
    /// Files the peer already held (`outcome = 'duplicate'`) — counted INSIDE
    /// `total` and `done`; see the struct doc for the send-side split.
    pub duplicate: u32,
    /// `byte_size` sum of the `duplicate` rows — subtract from the summary's
    /// manifest-total `byte_size` to get the bytes that actually travel.
    pub duplicate_bytes: u64,
    /// `byte_size` sum of every row — the manifest-free total a `preparing`
    /// row's summary falls back to (spec §3.8).
    pub total_bytes: u64,
}

/// Threshold (ms) above which a completed sync store write is logged as slow
/// (Task 4.1, candidate (b) — SQLite write contention between the sender's and
/// receiver's separate rusqlite connections). Applied to the two heaviest writes:
/// the receiver's per-frame ingest transaction (`ingest`) and the sender's
/// `confirm` ([`store`](super::store)). Well under the 5000ms `busy_timeout` ceiling, so a
/// contended-but-successful write still surfaces. Instrumentation only — no
/// behavior change.
#[doc(hidden)]
pub const SLOW_STORE_WRITE_MS: u128 = 500;

/// Canonical timestamp rendering for the sync tables: RFC3339 UTC, millisecond
/// precision, `Z` suffix. Sortable as text, unambiguous across time zones.
#[doc(hidden)]
pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Transfer-prepare spec §3: the async-preparation state is a real,
    /// round-trippable `sync_outbound.state` value and is NOT terminal — the row
    /// is live work a restart has to heal, not a finished verdict.
    #[test]
    fn preparing_roundtrips_and_is_not_terminal() {
        assert_eq!(OutboundState::Preparing.as_str(), "preparing");
        assert_eq!(
            OutboundState::from_db("preparing").unwrap(),
            OutboundState::Preparing
        );
        assert!(!OutboundState::Preparing.is_terminal());
    }
}
