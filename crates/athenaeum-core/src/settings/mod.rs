// Settings management with precedence: runtime > DB > defaults

use crate::db::{get_setting, set_setting as db_set_setting};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

/// Application defaults for grouping settings
pub mod defaults {
    // Frame set clustering (for grouping LIGHT frames by sky coordinates)
    pub const GROUPING_THRESHOLD_VALUE: &str = "3.0";
    pub const GROUPING_THRESHOLD_UNIT: &str = "deg";
    pub const SESSION_GAP_THRESHOLD_HOURS: &str = "6.0";

    // Duplicate detection
    pub const DUPLICATES_USE_CONTENT_HASH: &str = "false";
    // Used by frontend via get_setting/set_setting as a UI flag (not directly in Rust)
    #[allow(dead_code)]
    pub const DUPLICATES_CONTENT_HASH_RESCANNED: &str = "false";

    // Blink viewer
    pub const BLINK_THREADS: &str = "0"; // 0 = auto (half of available cores)
    pub const BLINK_MEMORY_CACHE_SIZE: &str = "200";
    /// Megabytes of rendered JPEG the preview cache may hold. Entry count alone
    /// is not a memory bound — a preview JPEG is ~300 KB and a full-resolution
    /// one-shot-colour JPEG ~17 MB.
    pub const BLINK_MEMORY_CACHE_MAX_MB: &str = "512";
    pub const BLINK_MEMORY_RETENTION_MINUTES: &str = "30";
    /// Preview quality Blink opens a frame at: `"thumbnail" | "preview" | "full"`.
    pub const BLINK_RESOLUTION: &str = "preview";
    /// The star-annotation overlay config, as JSON. Empty = the frontend's
    /// built-in `DEFAULT_ANNOTATION_SETTINGS` (Settings redesign spec §6's one
    /// documented exception to "defaults never restated in TypeScript").
    pub const BLINK_ANNOTATION_CONFIG: &str = "";

    // Rustafits JPEG render quality (0-100), one per resolution tier.
    /// JPEG quality for `blink.resolution = "thumbnail"`.
    pub const RUSTAFITS_QUALITY_THUMBNAIL: &str = "70";
    /// JPEG quality for `blink.resolution = "preview"`.
    pub const RUSTAFITS_QUALITY_PREVIEW: &str = "85";
    /// JPEG quality for `blink.resolution = "full"`.
    pub const RUSTAFITS_QUALITY_FULL: &str = "95";

    // Blink flat-contour overlay (flat-frame QA).
    /// Percent of native resolution the contour map is computed at.
    pub const FLAT_CONTOUR_RESOLUTION_PCT: &str = "50";
    /// Gaussian blur sigma (px) applied before contouring.
    pub const FLAT_CONTOUR_SIGMA_PX: &str = "1.0";
    /// Number of contour lines drawn.
    pub const FLAT_CONTOUR_CONTOURS: &str = "15";
    /// Percent threshold for the gradient/vignetting overlay.
    pub const FLAT_CONTOUR_GRADIENT_PCT: &str = "50";

    // In-app updates (Settings → General → Updates).
    /// Check for a new release on startup.
    pub const UPDATES_AUTO_CHECK: &str = "true";
    /// Include beta releases when checking.
    pub const UPDATES_CHECK_BETA: &str = "false";

    // Frontend-only UI layout preferences, promoted to Rust keys so
    // `get_settings_defaults` (Settings redesign) has one default for them too.
    /// Frame-set tree grouping: `"by-night" | "by-camera"`. Shared by the
    /// Coverage tab (`CalibrationHierarchyView`) and the Lights tab
    /// (`LightsAnalysisView`), which today fall back to different per-component
    /// defaults (`"by-night"` / `"by-camera"`) when this key is unset — this is
    /// the older of the two call sites' own default.
    pub const UI_TREE_VIEW_MODE: &str = "by-camera";
    /// Blink sidebar width, px.
    pub const UI_BLINK_SIDEBAR_PX: &str = "320";

    // Background scan monitoring
    pub const MONITORING_INTERVAL_MINUTES: &str = "1";
    pub const MONITORING_ENABLED_GLOBAL: &str = "true";
    // Used by frontend via get_setting/set_setting as a UI flag (not directly in Rust)
    #[allow(dead_code)]
    pub const AUTO_MERGE_ON_BUTTON_CLICK: &str = "false";
    pub const AUTO_MERGE_ON_MONITOR_DETECT: &str = "false";

    // Archive feature
    pub const ARCHIVE_COMPRESSION: &str = "store"; // "store" | "deflate"
    // Size limit of the zip extraction cache, GB (see zip_store::cache).
    pub const ARCHIVE_ZIP_CACHE_LIMIT_GB: &str = "32";

    // Compute queue (global FIFO admission for heavy CPU jobs)
    pub const COMPUTE_MAX_CONCURRENT: &str = "1";

    // Banded integration working-memory budget, MB. 0 = auto (a quarter of
    // physical RAM, clamped) — see integration::band_budget.
    pub const INTEGRATION_BAND_BUDGET_MB: &str = "0";

    // Memory budget the stacking fan-out admission divides by, MB. 0 = auto
    // (a quarter of the memory this process may use) — see services::machine.
    pub const COMPUTE_MEMORY_BUDGET_MB: &str = "0";

    // The container a NEW calibration master is written in. A rebuild
    // ignores this — it keeps the container its file already has.
    pub const CALIBRATION_MASTER_FORMAT: &str = "fits";

    // Reads kept in flight per integration. 0 = auto (from the storage class:
    // the CPU pool size locally, more on a network mount, which is
    // latency-bound). See integration::storage_class.
    pub const INTEGRATION_READ_CONCURRENCY: &str = "0";

    // Personal sync (Stage I). Dev-only ticket pairing gate — the primary-side
    // receiver + iroh transport only start when this is explicitly enabled.
    pub const SYNC_DEV_TICKET_PAIRING: &str = "false";

    // Sky Chart background (HiPS, issue #18): fetch missing tiles from the
    // survey's master while browsing. "false" shows cached tiles only.
    pub const SKYCHART_HIPS_ONLINE: &str = "true";
    // Size limit of the sky tiles fetched while browsing, all surveys
    // together, GB (see hips::cache). Offline-pack tiles are kept whatever it is.
    pub const SKYCHART_HIPS_CACHE_LIMIT_GB: &str = "10";

    /// Assistant access (the MCP local channel, plan 2026-11-19): off until the owner turns it on. Written only by
    /// `api::mcp::set_mcp_enabled`; the generic `set_setting` refuses the key.
    pub const MCP_ENABLED: &str = "false";

    // Device-wide sync UPLOAD throttle (W1). Bytes/sec across every peer and
    // every concurrent GET. `0` = unlimited, and that is the default — a fresh
    // install never throttles; the pacer only engages once the operator sets a
    // cap. A nonzero value is floored at 100 KB/s on read (see
    // `SettingsManager::get_sync_max_upload_bytes_per_sec`).
    pub const SYNC_MAX_UPLOAD_BYTES_PER_SEC: &str = "0";

    // Cap on simultaneous INCOMING transfers (W2). Mirrors
    // `sync::DEFAULT_MAX_CONCURRENT_RECEIVES` — the fetch+ingest phase is bound
    // by disk and the shared connection, not by the network, so two lanes keep a
    // small transfer from queueing behind a large one without buying seek thrash.
    // Clamped to 1..=8 on read (see
    // `SettingsManager::get_sync_max_concurrent_receives`).
    pub const SYNC_MAX_CONCURRENT_RECEIVES: &str = "2";

    /// PROVISIONAL — collab v3 wave 3 plan P21; re-set from the relay
    /// measurement. Simultaneous collab upload streams this device serves
    /// (L11), clamped to [`COLLAB_UPLOAD_STREAMS_RANGE`](super::COLLAB_UPLOAD_STREAMS_RANGE).
    pub use crate::sharing::iroh::collab_serve::COLLAB_MAX_UPLOAD_STREAMS;
    /// PROVISIONAL — collab v3 wave 3 plan P21; re-set from the relay
    /// measurement. Simultaneous collab receive streams per fetch (L11),
    /// clamped to [`COLLAB_RECEIVE_STREAMS_RANGE`](super::COLLAB_RECEIVE_STREAMS_RANGE).
    pub const COLLAB_MAX_RECEIVE_STREAMS: &str = "8";

    // Account layer (task B4). Base URL of the athenaeum-hub. The device token
    // lives in the OS keychain (never here), keyed per hub host — so the prod
    // and test sign-ins coexist and switching is safe.
    //
    // Debug (dev) builds default to the TEST hub so day-to-day development
    // never touches the production account registry; release builds (prod +
    // betas) default to the production hub. The `account.hub_url` setting
    // overrides either way (Settings → Account hub selector).
    #[cfg(debug_assertions)]
    pub const ACCOUNT_HUB_URL: &str = "https://test-hub.artfrom.space";
    #[cfg(not(debug_assertions))]
    pub const ACCOUNT_HUB_URL: &str = "https://projects.artfrom.space";

    /// Every key with a default, for `api::settings::get_settings_defaults`.
    /// Adding a key to `keys` without listing it here fails
    /// `every_key_with_a_default_is_listed`.
    pub fn all() -> &'static [(&'static str, &'static str)] {
        &[
            (
                super::keys::GROUPING_THRESHOLD_VALUE,
                GROUPING_THRESHOLD_VALUE,
            ),
            (
                super::keys::GROUPING_THRESHOLD_UNIT,
                GROUPING_THRESHOLD_UNIT,
            ),
            (
                super::keys::SESSION_GAP_THRESHOLD_HOURS,
                SESSION_GAP_THRESHOLD_HOURS,
            ),
            (
                super::keys::DUPLICATES_USE_CONTENT_HASH,
                DUPLICATES_USE_CONTENT_HASH,
            ),
            (super::keys::BLINK_THREADS, BLINK_THREADS),
            (
                super::keys::BLINK_MEMORY_CACHE_SIZE,
                BLINK_MEMORY_CACHE_SIZE,
            ),
            (super::keys::SKYCHART_HIPS_ONLINE, SKYCHART_HIPS_ONLINE),
            (
                super::keys::SKYCHART_HIPS_CACHE_LIMIT_GB,
                SKYCHART_HIPS_CACHE_LIMIT_GB,
            ),
            (
                super::keys::BLINK_MEMORY_CACHE_MAX_MB,
                BLINK_MEMORY_CACHE_MAX_MB,
            ),
            (
                super::keys::BLINK_MEMORY_RETENTION_MINUTES,
                BLINK_MEMORY_RETENTION_MINUTES,
            ),
            (
                super::keys::MONITORING_INTERVAL_MINUTES,
                MONITORING_INTERVAL_MINUTES,
            ),
            (
                super::keys::MONITORING_ENABLED_GLOBAL,
                MONITORING_ENABLED_GLOBAL,
            ),
            (
                super::keys::AUTO_MERGE_ON_BUTTON_CLICK,
                AUTO_MERGE_ON_BUTTON_CLICK,
            ),
            (
                super::keys::AUTO_MERGE_ON_MONITOR_DETECT,
                AUTO_MERGE_ON_MONITOR_DETECT,
            ),
            (super::keys::ARCHIVE_COMPRESSION, ARCHIVE_COMPRESSION),
            (
                super::keys::ARCHIVE_ZIP_CACHE_LIMIT_GB,
                ARCHIVE_ZIP_CACHE_LIMIT_GB,
            ),
            (
                super::keys::CALIBRATION_MASTER_FORMAT,
                CALIBRATION_MASTER_FORMAT,
            ),
            (super::keys::COMPUTE_MAX_CONCURRENT, COMPUTE_MAX_CONCURRENT),
            (
                super::keys::INTEGRATION_BAND_BUDGET_MB,
                INTEGRATION_BAND_BUDGET_MB,
            ),
            (
                super::keys::COMPUTE_MEMORY_BUDGET_MB,
                COMPUTE_MEMORY_BUDGET_MB,
            ),
            (
                super::keys::INTEGRATION_READ_CONCURRENCY,
                INTEGRATION_READ_CONCURRENCY,
            ),
            (
                super::keys::SYNC_MAX_UPLOAD_BYTES_PER_SEC,
                SYNC_MAX_UPLOAD_BYTES_PER_SEC,
            ),
            (
                super::keys::SYNC_MAX_CONCURRENT_RECEIVES,
                SYNC_MAX_CONCURRENT_RECEIVES,
            ),
            (
                super::keys::COLLAB_MAX_UPLOAD_STREAMS,
                COLLAB_MAX_UPLOAD_STREAMS,
            ),
            (
                super::keys::COLLAB_MAX_RECEIVE_STREAMS,
                COLLAB_MAX_RECEIVE_STREAMS,
            ),
            (super::keys::BLINK_RESOLUTION, BLINK_RESOLUTION),
            (
                super::keys::RUSTAFITS_QUALITY_THUMBNAIL,
                RUSTAFITS_QUALITY_THUMBNAIL,
            ),
            (
                super::keys::RUSTAFITS_QUALITY_PREVIEW,
                RUSTAFITS_QUALITY_PREVIEW,
            ),
            (super::keys::RUSTAFITS_QUALITY_FULL, RUSTAFITS_QUALITY_FULL),
            (
                super::keys::FLAT_CONTOUR_RESOLUTION_PCT,
                FLAT_CONTOUR_RESOLUTION_PCT,
            ),
            (super::keys::FLAT_CONTOUR_SIGMA_PX, FLAT_CONTOUR_SIGMA_PX),
            (super::keys::FLAT_CONTOUR_CONTOURS, FLAT_CONTOUR_CONTOURS),
            (
                super::keys::FLAT_CONTOUR_GRADIENT_PCT,
                FLAT_CONTOUR_GRADIENT_PCT,
            ),
            (super::keys::UPDATES_AUTO_CHECK, UPDATES_AUTO_CHECK),
            (super::keys::UPDATES_CHECK_BETA, UPDATES_CHECK_BETA),
            (
                super::keys::BLINK_ANNOTATION_CONFIG,
                BLINK_ANNOTATION_CONFIG,
            ),
            (super::keys::UI_TREE_VIEW_MODE, UI_TREE_VIEW_MODE),
            (super::keys::UI_BLINK_SIDEBAR_PX, UI_BLINK_SIDEBAR_PX),
            (super::keys::MCP_ENABLED, MCP_ENABLED),
        ]
    }
}

/// Setting keys used throughout the application
pub mod keys {
    /// Assistant access on/off (`"true"` / `"false"`); only `api::mcp::set_mcp_enabled` writes it.
    pub const MCP_ENABLED: &str = "mcp.enabled";

    // Frame set clustering
    pub const GROUPING_THRESHOLD_VALUE: &str = "grouping.threshold.value";
    pub const GROUPING_THRESHOLD_UNIT: &str = "grouping.threshold.unit";
    pub const SESSION_GAP_THRESHOLD_HOURS: &str = "session_gap_threshold_hours";

    // Duplicate detection
    pub const DUPLICATES_USE_CONTENT_HASH: &str = "duplicates.use_content_hash";

    // Blink viewer
    pub const BLINK_THREADS: &str = "blink.threads";
    pub const BLINK_MEMORY_CACHE_SIZE: &str = "blink.memory_cache_size";
    pub const BLINK_MEMORY_CACHE_MAX_MB: &str = "blink.memory_cache_max_mb";
    pub const BLINK_MEMORY_RETENTION_MINUTES: &str = "blink.memory_retention_minutes";
    /// Preview quality Blink opens a frame at: `"thumbnail" | "preview" | "full"`.
    pub const BLINK_RESOLUTION: &str = "blink.resolution";
    /// The star-annotation overlay config, as JSON. Empty = the frontend's
    /// built-in default.
    pub const BLINK_ANNOTATION_CONFIG: &str = "blink.annotation_config";

    // Rustafits JPEG render quality (0-100), one per resolution tier.
    /// JPEG quality for `blink.resolution = "thumbnail"`.
    pub const RUSTAFITS_QUALITY_THUMBNAIL: &str = "rustafits.quality.thumbnail";
    /// JPEG quality for `blink.resolution = "preview"`.
    pub const RUSTAFITS_QUALITY_PREVIEW: &str = "rustafits.quality.preview";
    /// JPEG quality for `blink.resolution = "full"`.
    pub const RUSTAFITS_QUALITY_FULL: &str = "rustafits.quality.full";

    // Blink flat-contour overlay (flat-frame QA).
    /// Percent of native resolution the contour map is computed at.
    pub const FLAT_CONTOUR_RESOLUTION_PCT: &str = "flat_contour.resolution_pct";
    /// Gaussian blur sigma (px) applied before contouring.
    pub const FLAT_CONTOUR_SIGMA_PX: &str = "flat_contour.sigma_px";
    /// Number of contour lines drawn.
    pub const FLAT_CONTOUR_CONTOURS: &str = "flat_contour.contours";
    /// Percent threshold for the gradient/vignetting overlay.
    pub const FLAT_CONTOUR_GRADIENT_PCT: &str = "flat_contour.gradient_pct";

    // In-app updates (Settings → General → Updates).
    /// Check for a new release on startup.
    pub const UPDATES_AUTO_CHECK: &str = "updates.auto_check";
    /// Include beta releases when checking.
    pub const UPDATES_CHECK_BETA: &str = "updates.check_beta";

    // Frontend-only UI layout preferences, promoted to Rust keys so
    // `get_settings_defaults` (Settings redesign) has one default for them too.
    /// Frame-set tree grouping: `"by-night" | "by-camera"` (`CalibrationHierarchyView`,
    /// `LightsAnalysisView`).
    pub const UI_TREE_VIEW_MODE: &str = "ui.tree_view_mode";
    /// Blink sidebar width, px.
    pub const UI_BLINK_SIDEBAR_PX: &str = "ui.blink_sidebar_px";

    // Background scan monitoring (see docs spec 2026-04-23 auto-scanning)
    pub const MONITORING_INTERVAL_MINUTES: &str = "monitoring.interval_minutes";
    pub const MONITORING_ENABLED_GLOBAL: &str = "monitoring.enabled_global";
    // Used by frontend via get_setting/set_setting as a UI flag (not directly in Rust)
    #[allow(dead_code)]
    pub const AUTO_MERGE_ON_BUTTON_CLICK: &str = "auto_merge.on_button_click";
    pub const AUTO_MERGE_ON_MONITOR_DETECT: &str = "auto_merge.on_monitor_detect";

    // Archive feature
    pub const ARCHIVE_ROOT_PATH: &str = "archive.root_path";
    pub const ARCHIVE_COMPRESSION: &str = "archive.compression";
    pub const ARCHIVE_ZIP_CACHE_LIMIT_GB: &str = "archive.zip_cache_limit_gb";

    // Calibration library — master-frame write destination. Set when the
    // operator picks a folder INSIDE an existing monitored directory (no
    // second scan root is created there; the parent root already provides
    // scan coverage). Present-but-empty means "explicitly cleared" (blocks
    // the legacy calibration_library-root fallback); absent means "never
    // set" (legacy root fallback applies). See
    // `api::scan_roots::resolve_calibration_library_dir`.
    pub const CALIBRATION_LIBRARY_DIR: &str = "calibration.library_dir";

    /// The container a built calibration master is written in: `fits`
    /// (default) or `xisf`. Read once per build for a NEW target; a rebuild
    /// keeps the container its file already has.
    pub const CALIBRATION_MASTER_FORMAT: &str = "calibration.master_format";

    /// The user's ordered header keywords for the twelve catalog fields (typed document,
    /// `header_fallbacks::HeaderFallbackConfig`, compact form). Absent = every default chain.
    /// Not in `defaults::all()`: read and written only by `api::header_fallbacks`.
    pub const CATALOG_HEADER_FALLBACKS: &str = "catalog.header_fallbacks";

    // Compute queue (global FIFO admission for heavy CPU jobs)
    pub const COMPUTE_MAX_CONCURRENT: &str = "compute.max_concurrent";

    /// Banded-integration working-memory budget, MB. `0` = auto (a quarter of
    /// physical RAM, clamped by `integration::band_budget`).
    pub const INTEGRATION_BAND_BUDGET_MB: &str = "integration.band_budget_mb";
    pub const COMPUTE_MEMORY_BUDGET_MB: &str = "compute.memory_budget_mb";

    /// Reads kept in flight per integration. `0` = auto (from the storage
    /// class — see `integration::storage_class`).
    pub const INTEGRATION_READ_CONCURRENCY: &str = "integration.read_concurrency";

    /// Dev-only gate for personal-sync ticket pairing (task A7). When `"true"`,
    /// `get_sync_pairing_ticket` lazily starts the receiver + iroh transport.
    pub const SYNC_DEV_TICKET_PAIRING: &str = "sync.dev_ticket_pairing";

    /// Sky Chart background (HiPS): `"true"` fetches missing tiles from the
    /// survey's master while browsing; `"false"` draws cached tiles only.
    pub const SKYCHART_HIPS_ONLINE: &str = "skychart.hips_online";
    /// Sky Chart background: size limit of the browsing tile cache, GB.
    pub const SKYCHART_HIPS_CACHE_LIMIT_GB: &str = "skychart.hips_cache_limit_gb";

    /// Device-wide sync UPLOAD throttle in bytes/sec (W1). `0` = unlimited.
    /// One budget for the whole device — applied to the shared iroh node's
    /// upload pacer at bind (`api::sync::ensure_iroh_node`) and live on every
    /// `api::sync::set_sync_upload_limit`.
    pub const SYNC_MAX_UPLOAD_BYTES_PER_SEC: &str = "sync.max_upload_bytes_per_sec";

    /// Cap on simultaneous INCOMING transfers (W2), 1..=8. Applied to the
    /// receiver's [`ReceiveGate`](crate::sync::ReceiveGate) at receiver start
    /// (`api::sync::receiver_hooks` → `SyncRuntime::ensure_started`) and live on
    /// every `api::sync::set_sync_max_concurrent_receives` — a change never
    /// interrupts a transfer already in flight.
    pub const SYNC_MAX_CONCURRENT_RECEIVES: &str = "sync.max_concurrent_receives";

    /// Simultaneous collab upload streams this device serves (L11); a get
    /// past the limit is refused with `ERR_LIMIT` and the fetcher moves on.
    pub const COLLAB_MAX_UPLOAD_STREAMS: &str = "collab.max_upload_streams";
    /// Simultaneous collab receive streams per fetch (L11): the assignment
    /// engine's in-flight cap for collab.
    pub const COLLAB_MAX_RECEIVE_STREAMS: &str = "collab.max_receive_streams";

    /// Absolute path of the folder that holds prepared outgoing packages
    /// (`<dir>/<uuid>/…`). Empty/unset = `<identity_dir>/packages`
    /// (transfer-prepare spec §6.1). Applies to the next preparation.
    pub const SYNC_OUTGOING_STAGING_DIR: &str = "sync.outgoing_staging_dir";
    /// Absolute path of the folder that holds the iroh blob store (`blobs/`),
    /// receive staging (`staging/`), the incoming fallback and collab dirs.
    /// Empty/unset = `<identity_dir>`. Applies at the next transport start
    /// (spec §6.4).
    pub const SYNC_INCOMING_WORKING_DIR: &str = "sync.incoming_working_dir";
    /// The previous custom working dir, recorded by `set_transfer_paths` when
    /// the working dir changes, so the storage report can count its leftovers
    /// (spec §6.5). Cleared when nothing is left there.
    pub const SYNC_INCOMING_WORKING_DIR_PREVIOUS: &str = "sync.incoming_working_dir_previous";

    // Account layer (task B4). Non-secret account state persisted so
    // `account_status` works offline. The device TOKEN is never here — it lives
    // in the OS keychain (`account::token_store`). Cleared on sign-out.
    /// Base URL of the athenaeum-hub the app authenticates against.
    pub const ACCOUNT_HUB_URL: &str = "account.hub_url";
    /// Email of the signed-in account (display only).
    pub const ACCOUNT_EMAIL: &str = "account.email";
    /// This device's hub-assigned device id.
    pub const ACCOUNT_DEVICE_ID: &str = "account.device_id";

    // Personal sync pairing caches (task M1). Best-effort offline fallbacks that
    // let the capture-role sender / Perseus start when the hub is briefly
    // unreachable. Neither is a secret. Both are refreshed on the next successful
    // hub resolution (staleness: a role/peer change on the hub takes effect on
    // the next successful refresh, not instantly on the cached start).
    /// Last successfully resolved peer node id (64-char lowercase hex).
    pub const SYNC_CACHED_PEER: &str = "sync.cached_peer_node_id";
    /// Last successfully fetched relay map (newline-separated relay URLs).
    pub const SYNC_CACHED_RELAYS: &str = "sync.cached_relay_map";
    /// Authorized inbound-sync peers for a primary receiver (finding H1):
    /// newline-separated 64-char lowercase hex node ids of the capture devices
    /// paired to THIS primary, refreshed from the hub device list. The receiver
    /// only ingests announces from a peer on this list. Empty = accept nobody
    /// (fail closed) until the first successful hub refresh.
    pub const SYNC_AUTHORIZED_PEERS: &str = "sync.authorized_peer_ids";
    /// Cached node-id-hex → current device name map (JSON object), refreshed
    /// alongside [`SYNC_AUTHORIZED_PEERS`] from the hub device list. Lets the
    /// receiver name an incoming sender's landing folder by that sender's CURRENT
    /// friendly device name WITHOUT a per-package hub round-trip (it reads this
    /// cache only). Absent / a hex not in the map / a name that sanitizes to empty
    /// ⇒ the receiver falls back to the hex-derived slug. Purely cosmetic (folder
    /// naming); never gates a transfer.
    pub const SYNC_DEVICE_NAMES: &str = "sync.device_names";
    /// Cached node-id-hex → device capability map (JSON object, values
    /// `"athenaeum"` / `"perseus"`), refreshed alongside [`SYNC_AUTHORIZED_PEERS`]
    /// from the hub device list. The receiver reads this at announce time to stamp
    /// the announcing peer's capability onto its `sync_inbound` row (so the
    /// Transfers UI can show whether a received transfer came from a full
    /// Athenaeum peer or a send-only Perseus agent). Persisting the stamp onto the
    /// row means it survives a later device revocation that empties this cache.
    /// Absent / a hex not in the map ⇒ no stamp (the row's `peer_capability` stays
    /// `NULL`); purely informational, never gates a transfer.
    pub const SYNC_PEER_CAPABILITIES: &str = "sync.peer_capabilities";

    // Stacking pipeline (M1 Plan 5a) — orchestration-layer configuration.
    /// The user's saved default `StackingConfig` JSON, applied to a new run
    /// before any per-frame-set override (`stacking_set_config`). Empty/unset
    /// = the built-in defaults.
    pub const STACKING_DEFAULTS: &str = "stacking.defaults";
    /// Absolute path of the scratch folder a stacking run stages its
    /// intermediate files (calibrated/registered frames, per-group rejection
    /// maps) into. Empty/unset = no folder; the Stacking tab blocks Run.
    pub const STACKING_WORKING_DIR: &str = "stacking.working_dir";
    /// Absolute path of the folder a stacking run writes its final masters
    /// (and drizzle outputs) into. Empty/unset = no folder; the Stacking tab
    /// blocks Run.
    pub const STACKING_OUTPUT_DIR: &str = "stacking.output_dir";
    /// The user's own saved stacking presets (M4d Task 4, ruling R-M4d-6) —
    /// a JSON ARRAY of `{ "name": …, "config": StackingConfig }`, at most
    /// [`crate::api::stacking::PRESETS_MAX`] entries, names unique
    /// case-insensitively and 1-[`crate::api::stacking::PRESET_NAME_MAX`]
    /// characters. `config.paths` is stripped before the row is written — a
    /// preset is a recipe, never a pair of folders. Empty/unset = the user
    /// has none; the three BUILT-IN presets are code
    /// ([`crate::stacking::config::preset`]), not this row, and
    /// `get_stacking_presets` never reads it.
    pub const STACKING_PRESETS: &str = "stacking.presets";
}

/// Bounds for `blink.memory_cache_max_mb`. The Settings page validates the
/// same 64..=16384 window; this is the backend's own copy, so a value that
/// reached the row another way (a script, an older client, a hand edit)
/// degrades instead of turning the preview cache into a single entry (`0`)
/// or an unbounded one.
pub const BLINK_MEMORY_CACHE_MAX_MB_MIN: usize = 64;
pub const BLINK_MEMORY_CACHE_MAX_MB_MAX: usize = 16384;

/// Bounds of `collab.max_upload_streams` (L11).
pub use crate::sharing::iroh::collab_serve::COLLAB_UPLOAD_STREAMS_RANGE;
/// Bounds of `collab.max_receive_streams` (L11).
pub const COLLAB_RECEIVE_STREAMS_RANGE: std::ops::RangeInclusive<usize> = 1..=32;

/// Resolve `blink.memory_cache_max_mb` from its raw stored text: absent or
/// unparseable falls back to the default (logged when a value was present),
/// then clamps. One function for the four sites that apply it — the two
/// startup readers and the two `set_setting` handlers — so they cannot drift
/// (review 2026-09-06 F5).
pub fn resolve_blink_memory_cache_max_mb(raw: Option<&str>) -> usize {
    let mb = match raw.and_then(|s| s.trim().parse::<usize>().ok()) {
        Some(v) => v,
        None => {
            if let Some(raw) = raw {
                tracing::warn!(
                    key = keys::BLINK_MEMORY_CACHE_MAX_MB,
                    value = %raw,
                    "unparseable setting value — using the default"
                );
            }
            defaults::BLINK_MEMORY_CACHE_MAX_MB
                .parse()
                .expect("BLINK_MEMORY_CACHE_MAX_MB default is numeric")
        }
    };
    mb.clamp(BLINK_MEMORY_CACHE_MAX_MB_MIN, BLINK_MEMORY_CACHE_MAX_MB_MAX)
}

/// Runtime overrides for settings (session-specific)
pub struct SettingsManager {
    runtime_overrides: Mutex<HashMap<String, String>>,
}

impl SettingsManager {
    pub fn new() -> Self {
        Self {
            runtime_overrides: Mutex::new(HashMap::new()),
        }
    }

    /// Get a setting with precedence: runtime > DB > default
    pub fn get_with_precedence(
        &self,
        conn: &Connection,
        key: &str,
        default: &str,
    ) -> Result<String> {
        // Check runtime override first
        if let Ok(overrides) = self.runtime_overrides.lock() {
            if let Some(value) = overrides.get(key) {
                return Ok(value.clone());
            }
        }

        // Check database
        if let Some(value) = get_setting(conn, key)? {
            return Ok(value);
        }

        // Return default
        Ok(default.to_string())
    }

    /// Set a runtime override (session-specific, not persisted)
    #[allow(dead_code)]
    pub fn set_runtime_override(&self, key: String, value: String) {
        if let Ok(mut overrides) = self.runtime_overrides.lock() {
            overrides.insert(key, value);
        }
    }

    /// Persist a setting to the database (bypasses runtime override)
    pub fn persist_setting(&self, conn: &Connection, key: &str, value: &str) -> Result<()> {
        db_set_setting(conn, key, value)?;
        Ok(())
    }
}

impl Default for SettingsManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper functions for common grouping settings
impl SettingsManager {
    /// Get the grouping threshold value (e.g., "5.0")
    pub fn get_grouping_threshold_value(&self, conn: &Connection) -> Result<String> {
        self.get_with_precedence(
            conn,
            keys::GROUPING_THRESHOLD_VALUE,
            defaults::GROUPING_THRESHOLD_VALUE,
        )
    }

    /// Get the grouping threshold unit (e.g., "arcmin")
    pub fn get_grouping_threshold_unit(&self, conn: &Connection) -> Result<String> {
        self.get_with_precedence(
            conn,
            keys::GROUPING_THRESHOLD_UNIT,
            defaults::GROUPING_THRESHOLD_UNIT,
        )
    }

    /// Get the grouping threshold in arcseconds (converted from configured unit)
    pub fn get_grouping_threshold_arcsec(&self, conn: &Connection) -> Result<f64> {
        let value: f64 = self.get_grouping_threshold_value(conn)?.parse()?;
        let unit = self.get_grouping_threshold_unit(conn)?;

        let arcsec = match unit.as_str() {
            "arcsec" => value,
            "arcmin" => value * 60.0,
            "deg" => value * 3600.0,
            _ => return Err(anyhow::anyhow!("Invalid threshold unit: {}", unit)),
        };

        Ok(arcsec)
    }

    /// Get the grouping threshold in degrees (converted from configured unit)
    pub fn get_grouping_threshold_deg(&self, conn: &Connection) -> Result<f64> {
        let arcsec = self.get_grouping_threshold_arcsec(conn)?;
        Ok(arcsec / 3600.0)
    }

    /// Get the session gap threshold in hours (for imaging night detection)
    pub fn get_session_gap_threshold_hours(&self, conn: &Connection) -> Result<f64> {
        let value = self.get_with_precedence(
            conn,
            keys::SESSION_GAP_THRESHOLD_HOURS,
            defaults::SESSION_GAP_THRESHOLD_HOURS,
        )?;
        Ok(value.parse()?)
    }

    /// Get whether to use content hash (xxhash) for duplicate detection
    pub fn get_duplicates_use_content_hash(&self, conn: &Connection) -> Result<bool> {
        let value = self.get_with_precedence(
            conn,
            keys::DUPLICATES_USE_CONTENT_HASH,
            defaults::DUPLICATES_USE_CONTENT_HASH,
        )?;
        Ok(value.to_lowercase() == "true")
    }

    /// Get the configured archive root path (or None if unset).
    pub fn get_archive_root_path(&self, conn: &Connection) -> Result<Option<String>> {
        let value = self.get_with_precedence(conn, keys::ARCHIVE_ROOT_PATH, "")?;
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(value))
        }
    }

    /// Get the archive compression mode ("store" or "deflate").
    pub fn get_archive_compression(&self, conn: &Connection) -> Result<String> {
        self.get_with_precedence(
            conn,
            keys::ARCHIVE_COMPRESSION,
            defaults::ARCHIVE_COMPRESSION,
        )
    }

    /// Size limit of the zip extraction cache, in bytes. An unparsable stored value falls back to
    /// the default (logged), so a bad row never turns the cache off.
    pub fn get_archive_zip_cache_limit_bytes(&self, conn: &Connection) -> Result<u64> {
        let raw = self.get_with_precedence(
            conn,
            keys::ARCHIVE_ZIP_CACHE_LIMIT_GB,
            defaults::ARCHIVE_ZIP_CACHE_LIMIT_GB,
        )?;
        let gb = match raw.trim().parse::<u64>() {
            Ok(gb) => gb,
            Err(e) => {
                tracing::warn!(value = %raw, error = %e, "archive.zip_cache_limit_gb is not a whole number; using the default");
                defaults::ARCHIVE_ZIP_CACHE_LIMIT_GB.parse().unwrap_or(32)
            }
        };
        Ok(gb.saturating_mul(1024 * 1024 * 1024))
    }

    /// Size limit of the Sky Chart's browsing tile cache, in bytes. An
    /// unparsable or zero stored value falls back to the default (logged), so
    /// a bad row never lets the cache grow unbounded or empties it.
    pub fn get_hips_cache_limit_bytes(&self, conn: &Connection) -> Result<u64> {
        let raw = self.get_with_precedence(
            conn,
            keys::SKYCHART_HIPS_CACHE_LIMIT_GB,
            defaults::SKYCHART_HIPS_CACHE_LIMIT_GB,
        )?;
        let gb = match raw.trim().parse::<u64>() {
            Ok(gb) if gb > 0 => gb,
            _ => {
                tracing::warn!(value = %raw, "skychart.hips_cache_limit_gb is not a positive whole number; using the default");
                defaults::SKYCHART_HIPS_CACHE_LIMIT_GB.parse().unwrap_or(10)
            }
        };
        Ok(gb.saturating_mul(1024 * 1024 * 1024))
    }

    /// Get the configured concurrency ceiling for the global compute queue
    /// (heavy CPU jobs: analysis, master build, light calibration). Clamped
    /// to the same 1..=8 range `api::compute::set_compute_max_concurrent`
    /// enforces on write — defense in depth against a value that reached the
    /// `compute.max_concurrent` row some other way (direct DB edit, a future
    /// settings import, a botched migration), so a stray `0` can never
    /// permanently stall the admission queue and a stray huge value can
    /// never defeat the point of having one.
    pub fn get_compute_max_concurrent(&self, conn: &Connection) -> Result<usize> {
        let value = self.get_with_precedence(
            conn,
            keys::COMPUTE_MAX_CONCURRENT,
            defaults::COMPUTE_MAX_CONCURRENT,
        )?;
        let n: usize = value.parse()?;
        Ok(n.clamp(1, 8))
    }

    /// Configured banded-integration memory budget in MB. `0` is the auto
    /// sentinel and passes through untouched; any other value is clamped by
    /// `band_budget::clamp_configured_mb`. Defense-in-depth against a value
    /// that reached the row by a direct DB edit, a settings import or a
    /// botched migration — but unlike `get_compute_max_concurrent` (which
    /// does `value.parse()?` and propagates a parse error, degrading only
    /// the out-of-range case), an unparseable value here degrades straight
    /// to the auto sentinel rather than failing the whole integration job.
    /// The unparseable case is logged before degrading.
    pub fn get_integration_band_budget_mb(&self, conn: &Connection) -> Result<usize> {
        let value = self.get_with_precedence(
            conn,
            keys::INTEGRATION_BAND_BUDGET_MB,
            defaults::INTEGRATION_BAND_BUDGET_MB,
        )?;
        Ok(value.parse().unwrap_or_else(|_| {
            tracing::warn!(
                key = keys::INTEGRATION_BAND_BUDGET_MB,
                value = %value,
                "unparseable setting value — falling back to auto"
            );
            0
        }))
    }

    /// Configured stacking memory budget in MB (`compute.memory_budget_mb`).
    /// `0` is the auto sentinel. Unparseable degrades to auto, logged first
    /// — same stance as `get_integration_band_budget_mb`.
    pub fn get_compute_memory_budget_mb(&self, conn: &Connection) -> Result<u64> {
        let value = self.get_with_precedence(
            conn,
            keys::COMPUTE_MEMORY_BUDGET_MB,
            defaults::COMPUTE_MEMORY_BUDGET_MB,
        )?;
        Ok(value.parse().unwrap_or_else(|_| {
            // The admission gate and every `fan_budget` read this setting, so
            // warn once per distinct bad value, not once per read.
            static LAST_BAD: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
            let mut last = LAST_BAD.lock().unwrap_or_else(|p| p.into_inner());
            if last.as_deref() != Some(value.as_str()) {
                tracing::warn!(
                    key = keys::COMPUTE_MEMORY_BUDGET_MB,
                    value = %value,
                    "unparseable setting value — falling back to auto"
                );
                *last = Some(value.clone());
            }
            0
        }))
    }

    /// The container a NEW calibration master is written in — `fits` or
    /// `xisf`, read once per build (`api::masters::run_build`). A rebuild
    /// never calls this: it keeps the container its own file already has
    /// (`fits_writer::OutputFormat::from_path`), so the setting can change
    /// underneath an existing master without touching it. An unrecognized
    /// value falls back to FITS rather than failing the build outright.
    pub fn get_master_format(&self, conn: &Connection) -> Result<crate::fits_writer::OutputFormat> {
        use crate::fits_writer::OutputFormat;
        let value = self.get_with_precedence(
            conn,
            keys::CALIBRATION_MASTER_FORMAT,
            defaults::CALIBRATION_MASTER_FORMAT,
        )?;
        Ok(match value.trim().to_ascii_lowercase().as_str() {
            "fits" => OutputFormat::Fits,
            "xisf" => OutputFormat::Xisf,
            _ => {
                tracing::warn!(
                    key = keys::CALIBRATION_MASTER_FORMAT,
                    value = %value,
                    "unknown master format — falling back to fits"
                );
                OutputFormat::Fits
            }
        })
    }

    /// Configured reads-in-flight per integration. `0` is the auto sentinel;
    /// `storage_class::read_concurrency` applies the bounds. An unparseable
    /// value degrades to auto rather than failing a build — same stance as
    /// `get_integration_band_budget_mb` above (NOT `get_compute_max_concurrent`,
    /// which does `value.parse()?` and propagates instead of degrading). This
    /// setting has no Settings UI, so a hand-edited or imported typo is the
    /// only way it goes bad — logged before degrading, same as the sibling.
    pub fn get_integration_read_concurrency(&self, conn: &Connection) -> Result<usize> {
        let value = self.get_with_precedence(
            conn,
            keys::INTEGRATION_READ_CONCURRENCY,
            defaults::INTEGRATION_READ_CONCURRENCY,
        )?;
        Ok(value.parse().unwrap_or_else(|_| {
            tracing::warn!(
                key = keys::INTEGRATION_READ_CONCURRENCY,
                value = %value,
                "unparseable setting value — falling back to auto"
            );
            0
        }))
    }

    /// Get the device-wide sync UPLOAD limit in bytes/sec. `0` means
    /// **unlimited** (the default — a fresh install never throttles), and is
    /// passed through untouched: it is the unlimited sentinel, not a very
    /// small cap.
    ///
    /// Any nonzero value is floored at 100 KB/s — the same floor
    /// `api::sync::validate_upload_limit` enforces on write, applied again
    /// here as defense in depth against a value that reached the
    /// `sync.max_upload_bytes_per_sec` row some other way (direct DB edit, a
    /// future settings import, a botched migration). Below that floor a
    /// transfer stops looking slow and starts looking dead: every progress bar
    /// would read as stalled and a single frame would take hours, so a stray
    /// tiny value can never strand the device's sync.
    pub fn get_sync_max_upload_bytes_per_sec(&self, conn: &Connection) -> Result<u64> {
        let value = self.get_with_precedence(
            conn,
            keys::SYNC_MAX_UPLOAD_BYTES_PER_SEC,
            defaults::SYNC_MAX_UPLOAD_BYTES_PER_SEC,
        )?;
        let n: u64 = value.parse()?;
        Ok(if n == 0 { 0 } else { n.max(100_000) })
    }

    /// Get the cap on simultaneous INCOMING transfers (W2), clamped to `1..=8`.
    ///
    /// The clamp is defense in depth against a value that reached the
    /// `sync.max_concurrent_receives` row some other way than
    /// `api::sync::set_sync_max_concurrent_receives` (direct DB edit, a future
    /// settings import, a botched migration): an out-of-range value must degrade
    /// to a sane cap rather than panic or run unbounded. `0` in particular is not
    /// "no limit" — it is "admit nobody", which would park every inbound transfer
    /// forever, so it clamps UP to 1; anything above 8 clamps down, since beyond
    /// that the lanes only fight over the same disk. Same 1..=8 window the gate
    /// itself enforces ([`ReceiveGate::set_limit`](crate::sync::ReceiveGate::set_limit)),
    /// so the two can never disagree.
    pub fn get_sync_max_concurrent_receives(&self, conn: &Connection) -> Result<usize> {
        let value = self.get_with_precedence(
            conn,
            keys::SYNC_MAX_CONCURRENT_RECEIVES,
            defaults::SYNC_MAX_CONCURRENT_RECEIVES,
        )?;
        let n: usize = value.parse()?;
        Ok(n.clamp(1, 8))
    }

    /// `collab.max_upload_streams` (L11), clamped to
    /// [`COLLAB_UPLOAD_STREAMS_RANGE`]; a non-numeric value falls back to
    /// the default with a warning.
    pub fn get_collab_max_upload_streams(&self, conn: &Connection) -> Result<usize> {
        self.get_clamped_count(
            conn,
            keys::COLLAB_MAX_UPLOAD_STREAMS,
            defaults::COLLAB_MAX_UPLOAD_STREAMS,
            COLLAB_UPLOAD_STREAMS_RANGE,
        )
    }

    /// `collab.max_receive_streams` (L11), clamped to
    /// [`COLLAB_RECEIVE_STREAMS_RANGE`]; a non-numeric value falls back to
    /// the default with a warning.
    pub fn get_collab_max_receive_streams(&self, conn: &Connection) -> Result<usize> {
        self.get_clamped_count(
            conn,
            keys::COLLAB_MAX_RECEIVE_STREAMS,
            defaults::COLLAB_MAX_RECEIVE_STREAMS,
            COLLAB_RECEIVE_STREAMS_RANGE,
        )
    }

    fn get_clamped_count(
        &self,
        conn: &Connection,
        key: &str,
        default: &str,
        range: std::ops::RangeInclusive<usize>,
    ) -> Result<usize> {
        let value = self.get_with_precedence(conn, key, default)?;
        let n = match value.trim().parse::<usize>() {
            Ok(n) => n,
            Err(e) => {
                tracing::warn!(key, value = %value, error = %e, "unparseable setting value — using the default");
                default.parse()?
            }
        };
        Ok(n.clamp(*range.start(), *range.end()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::schema::init_db;

    #[test]
    fn every_key_with_a_default_is_listed() {
        let listed: std::collections::BTreeSet<&str> =
            defaults::all().iter().map(|(k, _)| *k).collect();
        for key in [
            keys::GROUPING_THRESHOLD_VALUE,
            keys::SESSION_GAP_THRESHOLD_HOURS,
            keys::BLINK_THREADS,
            keys::MONITORING_INTERVAL_MINUTES,
            keys::ARCHIVE_COMPRESSION,
            keys::ARCHIVE_ZIP_CACHE_LIMIT_GB,
            keys::CALIBRATION_MASTER_FORMAT,
            keys::COMPUTE_MAX_CONCURRENT,
            keys::INTEGRATION_BAND_BUDGET_MB,
            keys::COMPUTE_MEMORY_BUDGET_MB,
            keys::SYNC_MAX_CONCURRENT_RECEIVES,
            keys::UPDATES_AUTO_CHECK,
            keys::FLAT_CONTOUR_CONTOURS,
            keys::BLINK_RESOLUTION,
            keys::COLLAB_MAX_UPLOAD_STREAMS,
            keys::COLLAB_MAX_RECEIVE_STREAMS,
            keys::SKYCHART_HIPS_ONLINE,
            keys::SKYCHART_HIPS_CACHE_LIMIT_GB,
            keys::MCP_ENABLED,
        ] {
            assert!(
                listed.contains(key),
                "{key} has a default but is not in defaults::all()"
            );
        }
        assert_eq!(
            listed.len(),
            defaults::all().len(),
            "duplicate key in defaults::all()"
        );
    }

    /// P33: the retired loss guard's settings rows are deleted at init,
    /// idempotently.
    #[test]
    fn the_retired_loss_guard_rows_are_deleted_at_init() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        for key in ["collab.loss_guard_fraction", "collab.loss_guard_bytes"] {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, '1')",
                rusqlite::params![key],
            )
            .unwrap();
        }
        init_db(&conn).unwrap();
        init_db(&conn).unwrap();
        let left: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM settings WHERE key LIKE 'collab.loss_guard_%'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(left, 0);
    }

    /// L11 (P21): the two collab stream limits read their provisional
    /// defaults, honour a stored value, clamp out-of-range ones and fall
    /// back to the default on a non-numeric one.
    #[test]
    fn collab_stream_limit_getters_default_and_clamp() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();
        assert_eq!(manager.get_collab_max_upload_streams(&conn).unwrap(), 8);
        assert_eq!(manager.get_collab_max_receive_streams(&conn).unwrap(), 8);
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_UPLOAD_STREAMS, "16")
            .unwrap();
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_RECEIVE_STREAMS, "4")
            .unwrap();
        assert_eq!(manager.get_collab_max_upload_streams(&conn).unwrap(), 16);
        assert_eq!(manager.get_collab_max_receive_streams(&conn).unwrap(), 4);
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_UPLOAD_STREAMS, "1000")
            .unwrap();
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_RECEIVE_STREAMS, "0")
            .unwrap();
        assert_eq!(manager.get_collab_max_upload_streams(&conn).unwrap(), 64);
        assert_eq!(manager.get_collab_max_receive_streams(&conn).unwrap(), 1);
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_RECEIVE_STREAMS, "1000")
            .unwrap();
        assert_eq!(manager.get_collab_max_receive_streams(&conn).unwrap(), 32);
        manager
            .persist_setting(&conn, keys::COLLAB_MAX_UPLOAD_STREAMS, "lots")
            .unwrap();
        assert_eq!(manager.get_collab_max_upload_streams(&conn).unwrap(), 8);
    }

    #[test]
    fn test_precedence_defaults() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // Should return default when nothing is set
        let value = manager
            .get_with_precedence(
                &conn,
                keys::GROUPING_THRESHOLD_VALUE,
                defaults::GROUPING_THRESHOLD_VALUE,
            )
            .unwrap();
        assert_eq!(value, "3.0");
    }

    #[test]
    fn test_precedence_database() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // Set in database
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_VALUE, "10.0").unwrap();

        // Should return DB value
        let value = manager
            .get_with_precedence(
                &conn,
                keys::GROUPING_THRESHOLD_VALUE,
                defaults::GROUPING_THRESHOLD_VALUE,
            )
            .unwrap();
        assert_eq!(value, "10.0");
    }

    #[test]
    fn test_precedence_runtime() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // Set in database
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_VALUE, "10.0").unwrap();

        // Set runtime override
        manager.set_runtime_override(
            keys::GROUPING_THRESHOLD_VALUE.to_string(),
            "15.0".to_string(),
        );

        // Should return runtime value
        let value = manager
            .get_with_precedence(
                &conn,
                keys::GROUPING_THRESHOLD_VALUE,
                defaults::GROUPING_THRESHOLD_VALUE,
            )
            .unwrap();
        assert_eq!(value, "15.0");
    }

    #[test]
    fn test_threshold_unit_conversion() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // Test arcmin to arcsec
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_VALUE, "5.0").unwrap();
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_UNIT, "arcmin").unwrap();
        let arcsec = manager.get_grouping_threshold_arcsec(&conn).unwrap();
        assert_eq!(arcsec, 300.0);

        // Test degrees to arcsec
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_VALUE, "1.0").unwrap();
        db_set_setting(&conn, keys::GROUPING_THRESHOLD_UNIT, "deg").unwrap();
        let arcsec = manager.get_grouping_threshold_arcsec(&conn).unwrap();
        assert_eq!(arcsec, 3600.0);
    }

    #[test]
    fn test_archive_root_path_unset_returns_none() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        let value = manager.get_archive_root_path(&conn).unwrap();
        assert_eq!(value, None);
    }

    #[test]
    fn test_archive_root_path_set_returns_some() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        manager
            .persist_setting(&conn, keys::ARCHIVE_ROOT_PATH, "/tmp/archive")
            .unwrap();
        assert_eq!(
            manager.get_archive_root_path(&conn).unwrap(),
            Some("/tmp/archive".to_string())
        );
    }

    #[test]
    fn hips_cache_limit_defaults_to_10_gb_and_falls_back_on_garbage() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();
        let gb = 1024u64 * 1024 * 1024;
        assert_eq!(manager.get_hips_cache_limit_bytes(&conn).unwrap(), 10 * gb);
        manager.persist_setting(&conn, keys::SKYCHART_HIPS_CACHE_LIMIT_GB, "3").unwrap();
        assert_eq!(manager.get_hips_cache_limit_bytes(&conn).unwrap(), 3 * gb);
        for bad in ["0", "lots", "-2"] {
            manager.persist_setting(&conn, keys::SKYCHART_HIPS_CACHE_LIMIT_GB, bad).unwrap();
            assert_eq!(manager.get_hips_cache_limit_bytes(&conn).unwrap(), 10 * gb, "{bad}");
        }
    }

    #[test]
    fn zip_cache_limit_defaults_to_32_gb_and_falls_back_on_garbage() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();
        let gb = 1024u64 * 1024 * 1024;
        assert_eq!(manager.get_archive_zip_cache_limit_bytes(&conn).unwrap(), 32 * gb);
        manager.persist_setting(&conn, keys::ARCHIVE_ZIP_CACHE_LIMIT_GB, "8").unwrap();
        assert_eq!(manager.get_archive_zip_cache_limit_bytes(&conn).unwrap(), 8 * gb);
        manager.persist_setting(&conn, keys::ARCHIVE_ZIP_CACHE_LIMIT_GB, "lots").unwrap();
        assert_eq!(manager.get_archive_zip_cache_limit_bytes(&conn).unwrap(), 32 * gb);
    }

    #[test]
    fn test_archive_compression_default_is_store() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        assert_eq!(manager.get_archive_compression(&conn).unwrap(), "store");
    }

    #[test]
    fn test_compute_max_concurrent_default_is_one() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        assert_eq!(defaults::COMPUTE_MAX_CONCURRENT, "1");
        assert_eq!(manager.get_compute_max_concurrent(&conn).unwrap(), 1);
    }

    #[test]
    fn test_compute_max_concurrent_reads_persisted_value() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        manager
            .persist_setting(&conn, keys::COMPUTE_MAX_CONCURRENT, "4")
            .unwrap();
        assert_eq!(manager.get_compute_max_concurrent(&conn).unwrap(), 4);
    }

    #[test]
    fn test_compute_max_concurrent_clamps_out_of_range_values() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // A `0` or huge value can only reach the DB via something other
        // than `api::compute::set_compute_max_concurrent` (which itself
        // rejects 0 and >8) — a direct DB edit, a future settings
        // import/export, or a botched migration. The getter clamps
        // defensively so such a value can never permanently stall the
        // queue (0) or defeat the point of having one (huge).
        manager
            .persist_setting(&conn, keys::COMPUTE_MAX_CONCURRENT, "0")
            .unwrap();
        assert_eq!(manager.get_compute_max_concurrent(&conn).unwrap(), 1);

        manager
            .persist_setting(&conn, keys::COMPUTE_MAX_CONCURRENT, "999")
            .unwrap();
        assert_eq!(manager.get_compute_max_concurrent(&conn).unwrap(), 8);
    }

    #[test]
    fn default_upload_limit_is_unlimited() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // A fresh install throttles nothing — the pacer only engages once the
        // operator sets a cap.
        assert_eq!(defaults::SYNC_MAX_UPLOAD_BYTES_PER_SEC, "0");
        assert_eq!(manager.get_sync_max_upload_bytes_per_sec(&conn).unwrap(), 0);
    }

    #[test]
    fn upload_limit_getter_passes_zero_through() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // 0 is not "a very small cap" — it is the unlimited sentinel, so the
        // 100 KB/s floor must NOT lift it.
        manager
            .persist_setting(&conn, keys::SYNC_MAX_UPLOAD_BYTES_PER_SEC, "0")
            .unwrap();
        assert_eq!(manager.get_sync_max_upload_bytes_per_sec(&conn).unwrap(), 0);
    }

    #[test]
    fn default_max_concurrent_receives_is_two() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // The shipped cap has exactly one definition
        // (`sync::DEFAULT_MAX_CONCURRENT_RECEIVES`); this default string is its
        // settings-layer twin and must agree with it.
        assert_eq!(defaults::SYNC_MAX_CONCURRENT_RECEIVES, "2");
        assert_eq!(
            manager.get_sync_max_concurrent_receives(&conn).unwrap(),
            crate::sync::DEFAULT_MAX_CONCURRENT_RECEIVES
        );
    }

    #[test]
    fn max_concurrent_receives_getter_clamps_out_of_range() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // Out-of-range values can only reach the row via something other than
        // `api::sync::set_sync_max_concurrent_receives` (direct DB edit, a
        // future settings import, a botched migration). `0` would mean "admit
        // nobody" — every inbound transfer parks forever; a huge value would
        // defeat the point of having a gate. Clamp both, never panic.
        manager
            .persist_setting(&conn, keys::SYNC_MAX_CONCURRENT_RECEIVES, "0")
            .unwrap();
        assert_eq!(manager.get_sync_max_concurrent_receives(&conn).unwrap(), 1);

        manager
            .persist_setting(&conn, keys::SYNC_MAX_CONCURRENT_RECEIVES, "99")
            .unwrap();
        assert_eq!(manager.get_sync_max_concurrent_receives(&conn).unwrap(), 8);
    }

    #[test]
    fn upload_limit_getter_clamps_tiny_nonzero_values() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        // A sub-floor cap can only reach the row via something other than
        // `api::sync::set_sync_upload_limit` (direct DB edit, settings import,
        // botched migration). Clamp defensively: at 5 KB/s a transfer looks
        // dead rather than slow.
        manager
            .persist_setting(&conn, keys::SYNC_MAX_UPLOAD_BYTES_PER_SEC, "5000")
            .unwrap();
        assert_eq!(
            manager.get_sync_max_upload_bytes_per_sec(&conn).unwrap(),
            100_000
        );
    }

    /// Review 2026-09-06 F5: the byte budget had no backend clamp — a `0`
    /// from a script or a hand edit turned the cache into a single entry with
    /// no error and no log. One resolver, used at all four apply sites.
    #[test]
    fn blink_cache_max_mb_resolves_default_and_clamps() {
        assert_eq!(
            resolve_blink_memory_cache_max_mb(None),
            512,
            "absent → default"
        );
        assert_eq!(
            resolve_blink_memory_cache_max_mb(Some("abc")),
            512,
            "unparseable → default"
        );
        assert_eq!(
            resolve_blink_memory_cache_max_mb(Some("0")),
            BLINK_MEMORY_CACHE_MAX_MB_MIN,
            "0 must not mean one entry"
        );
        assert_eq!(
            resolve_blink_memory_cache_max_mb(Some("999999")),
            BLINK_MEMORY_CACHE_MAX_MB_MAX
        );
        assert_eq!(
            resolve_blink_memory_cache_max_mb(Some(" 1024 ")),
            1024,
            "whitespace tolerated"
        );
    }

    #[test]
    fn master_format_defaults_to_fits_and_tolerates_garbage() {
        use crate::fits_writer::OutputFormat;

        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let manager = SettingsManager::new();

        assert_eq!(
            manager.get_master_format(&conn).unwrap(),
            OutputFormat::Fits
        );

        manager
            .persist_setting(&conn, keys::CALIBRATION_MASTER_FORMAT, "xisf")
            .unwrap();
        assert_eq!(
            manager.get_master_format(&conn).unwrap(),
            OutputFormat::Xisf
        );

        manager
            .persist_setting(&conn, keys::CALIBRATION_MASTER_FORMAT, "tiff")
            .unwrap();
        assert_eq!(
            manager.get_master_format(&conn).unwrap(),
            OutputFormat::Fits,
            "unknown value falls back, with a warn!"
        );
    }
}
