//! Service layer — shared business logic callable from both Tauri and Axum.
//!
//! The `ServiceContext` holds all shared state. Each backend creates one at
//! startup and passes it (or references to it) into service functions.

pub mod compute_queue;
pub mod machine;
pub mod operation_queue;

use crate::cache::MemoryImageCache;
use crate::db::Database;
// DsoCatalog lives in the render+solver-gated plate_solve module; the
// `dso_catalog` cache field below is gated to match.
#[cfg(all(feature = "render", feature = "solver"))]
use crate::plate_solve::dso_lookup::DsoCatalog;
use crate::settings::SettingsManager;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
// RwLock is used only by the `dso_catalog` field below, so it carries that
// field's render+solver gate (a `solver`-only build has no RwLock user).
#[cfg(all(feature = "render", feature = "solver"))]
use std::sync::RwLock;

/// The registry of in-flight scans, keyed by scan-root id. Shared with the
/// content-index job, which yields while it is non-empty.
pub type ActiveScans = Arc<Mutex<HashMap<i64, ScanHandle>>>;

/// Handle to track an active scan operation.
pub struct ScanHandle {
    #[allow(dead_code)]
    pub root_id: i64,
    pub cancel_flag: Arc<AtomicBool>,
}

/// Handle to track an active export operation.
pub struct ExportHandle {
    pub cancel_flag: Arc<AtomicBool>,
}

/// Handle to track an active analysis operation.
pub struct AnalysisHandle {
    pub cancel_flag: Arc<AtomicBool>,
}

/// Who started a plate-solve run: the app's own window or the assistant (MCP).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum PlateSolveOrigin {
    Ui,
    Assistant,
}

/// What a running plate-solve batch has done so far, copied from its
/// `plate-solve-progress` events by the run's recorder.
#[derive(Clone, Debug, Default)]
pub struct SolveProgress {
    pub done: usize,
    pub total: usize,
    pub current_file: Option<String>,
    /// `(file name, reason)` of each frame that failed.
    pub failures: Vec<(String, String)>,
}

/// Handle to track an active plate solve batch operation (key 0 of
/// `active_plate_solves` is the one batch slot, key 1 the object autofind).
pub struct PlateSolveHandle {
    pub cancel_flag: Arc<AtomicBool>,
    pub origin: PlateSolveOrigin,
    pub run_id: String,
    pub progress: Arc<Mutex<SolveProgress>>,
}

/// Handle to track an active archive operation (ZIP archive feature).
/// Only one archive operation can run at a time, but the map allows
/// querying state by operation_id.
pub struct ArchiveHandle {
    pub operation_id: i64,
    pub cancel_flag: Arc<AtomicBool>,
}

/// Handle to track an active master-build operation (Task 12). Keyed by the
/// SOURCE calibration_set id (not the resulting master set id — that doesn't
/// exist yet while the build is running).
pub struct MasterBuildHandle {
    pub cancel_flag: Arc<AtomicBool>,
}

/// Handle to track an active stacking run (M1 Plan 5a Task 6), keyed by
/// `stacking_runs.id`. `subject` lets `cancel_stacking` and the per-subject
/// admission check answer without a DB read.
pub struct StackHandle {
    pub cancel_flag: Arc<AtomicBool>,
    pub subject: crate::db::stacking::StackSubject,
}

/// Shared application state accessible from any backend (Tauri, Axum, CLI).
pub struct ServiceContext {
    pub db: OnceLock<Database>,
    pub settings: Arc<SettingsManager>,
    pub memory_cache: Arc<Mutex<MemoryImageCache>>,
    pub active_scans: ActiveScans,
    pub active_exports: Arc<Mutex<HashMap<i64, ExportHandle>>>,
    pub active_analyses: Arc<Mutex<HashMap<i64, AnalysisHandle>>>,
    pub active_plate_solves: Arc<Mutex<HashMap<i64, PlateSolveHandle>>>,
    /// Active archive operations (ZIP archive feature). Capped at one at a
    /// time by `api::archive::try_register` (the busy check and the insert
    /// under one lock); HashMap form keeps the same shape as the other
    /// active-handle maps for consistency.
    pub active_archives: Arc<Mutex<HashMap<i64, ArchiveHandle>>>,
    /// Active master-build operations (Task 12), keyed by SOURCE calibration
    /// set id. Only one build per source set at a time.
    pub active_master_builds: Arc<Mutex<HashMap<i64, MasterBuildHandle>>>,
    /// Active stacking runs (M1 Plan 5a), keyed by `stacking_runs.id`. Gated
    /// to match `stacking`'s own home (`all(render, solver)`) — the module
    /// does not exist at all in a headless build.
    #[cfg(all(feature = "render", feature = "solver"))]
    pub active_stacks: Arc<Mutex<HashMap<i64, StackHandle>>>,
    /// Lazy-loaded deep-sky object catalog, used to auto-label plate-solve
    /// results (e.g. "M 42", "NGC 7000"). Parsed on first use, then cached.
    /// Gated to match `DsoCatalog`'s home in the render+solver plate_solve module.
    #[cfg(all(feature = "render", feature = "solver"))]
    pub dso_catalog: Arc<RwLock<Option<Arc<DsoCatalog>>>>,
    pub image_pool: Arc<rayon::ThreadPool>,
    /// Single serialized worker queue shared by ZIP archive + file ops.
    /// Created at startup; lives for the process lifetime.
    pub operation_queue: operation_queue::OperationQueue,
    /// Global FIFO admission queue for heavy CPU jobs (analysis, master
    /// builds). See compute_queue module docs.
    pub compute_queue: compute_queue::ComputeQueue,
    /// The ONE process-wide iroh node (C1 fix, Д2). Bound lazily on the first
    /// sync/collab need via [`crate::api::sync::ensure_iroh_node`] and shared by
    /// every role (receiver / personal sender / collab sender) as role handles
    /// off a single endpoint + store. `None` until first bind; the host tears it
    /// down at shutdown (`SharedIrohNode::shutdown`). A `tokio::sync::Mutex`
    /// (held across the async first-bind) serializes concurrent first callers;
    /// the `Option` allows a re-bind after shutdown.
    pub iroh_node: Arc<tokio::sync::Mutex<Option<Arc<crate::sharing::iroh::node::SharedIrohNode>>>>,
    /// Where zip entries are extracted for consumers that need local bytes
    /// ([`crate::zip_store::materialize`]). Built from the app data directory at startup.
    pub zip_cache: Arc<crate::zip_store::cache::ZipCache>,
    /// Set while `api::header_fallbacks::apply_header_fallbacks` runs on this context (FITS
    /// keyword fallbacks, D17): a second Apply is refused with a conflict. A field of the context,
    /// not a process static, so two contexts (and the api tests) never see each other's run.
    /// `pub` because the hosts build their own `ServiceContext` literals.
    pub apply_running: Arc<AtomicBool>,
}

impl ServiceContext {
    /// The app-data directory: the folder the catalog database lives in, where the star catalogue
    /// (`catalogs/smac_gaia`) is installed. The same resolution as `api::plate_solve::resolve_layer_caches` (one resolver in core now, for both hosts and the assistant).
    /// `None` before the database is opened, or for a database path with no parent.
    pub fn app_data_dir(&self) -> Option<std::path::PathBuf> {
        self.db.get()?.path().parent().map(std::path::Path::to_path_buf)
    }

    /// Test-support constructor: a minimal, fully real `ServiceContext` backed by
    /// a fresh SQLite catalog at `db_path` (schema initialised by
    /// [`Database::new`]), every active-operation map empty, single-threaded
    /// pools, and default (empty) settings. It mirrors what the desktop/web hosts
    /// build at startup, minus the host-specific wiring (no `AppHandle`, no SSE
    /// channel, no persisted-settings load).
    ///
    /// This is the ONE test-support surface exposed for the two-instance sync
    /// E2E harness (`tests/sync_e2e.rs`, task M5): an out-of-crate integration
    /// test cannot reach the private `#[cfg(test)]` `test_ctx()` helpers, and the
    /// alternative — a hand-written struct literal in the test — would have to
    /// name the feature-gated solver/render cache fields and break on every field
    /// addition. Kept `#[doc(hidden)]` because it is not part of the app's public
    /// API and must never be reached from production host code (both hosts build
    /// their own `ServiceContext` inline).
    #[doc(hidden)]
    pub fn new_for_tests(db_path: std::path::PathBuf) -> Self {
        let database = Database::new(db_path.clone()).expect("open test catalog db");
        Self::for_tests_over(db_path, database)
    }

    /// [`new_for_tests`](Self::new_for_tests) whose every pooled connection runs with the lowered
    /// bound-parameter limit (`db::test_support`, issue #29): a test drives an API function over
    /// ~1 500 rows and a statement that binds more than 999 values fails as it does at 32 766.
    #[cfg(test)]
    pub(crate) fn new_for_tests_with_lowered_variable_limit(db_path: std::path::PathBuf) -> Self {
        let database = Database::new_for_test_with_lowered_variable_limit(db_path.clone())
            .expect("open test catalog db");
        Self::for_tests_over(db_path, database)
    }

    fn for_tests_over(db_path: std::path::PathBuf, database: Database) -> Self {
        // Beside the catalog (not `$ATHENAEUM_ZIP_CACHE`), so each test context has its own cache.
        let zip_cache_dir = db_path.parent().map_or_else(|| std::env::temp_dir(), |p| p.to_path_buf()).join("zip-cache");
        let db = OnceLock::new();
        let _ = db.set(database);
        ServiceContext {
            db,
            settings: Arc::new(SettingsManager::new()),
            memory_cache: Arc::new(Mutex::new(MemoryImageCache::new(10, 5))),
            active_scans: Arc::new(Mutex::new(HashMap::new())),
            active_exports: Arc::new(Mutex::new(HashMap::new())),
            active_analyses: Arc::new(Mutex::new(HashMap::new())),
            active_plate_solves: Arc::new(Mutex::new(HashMap::new())),
            active_archives: Arc::new(Mutex::new(HashMap::new())),
            active_master_builds: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            active_stacks: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            dso_catalog: Arc::new(RwLock::new(None)),
            image_pool: Arc::new(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(1)
                    .build()
                    .expect("build test image pool"),
            ),
            operation_queue: operation_queue::OperationQueue::start(),
            compute_queue: compute_queue::ComputeQueue::new(),
            iroh_node: Arc::new(tokio::sync::Mutex::new(None)),
            zip_cache: Arc::new(crate::zip_store::cache::ZipCache::at(zip_cache_dir)),
            apply_running: Default::default(),
        }
    }
}
