# CLAUDE.md

Guidance for Claude Code working in the Athenaeum repo.

## Project Overview

Athenaeum is a desktop + web app for astrophotographers to manage FITS/XISF image files and their metadata catalog (frame-set clustering by sky coordinates, calibration matching, ZIP archive, plate-solving, export templates). Tauri 2 desktop shell, Axum/SSE web server, shared `athenaeum-core` library, SQLite catalog, React/TS frontend.
Code from a book's code listing is never copied. Another program's source is read freely (owner, 2026-12-08); its code is taken only when its licence allows it inside our Apache-2.0 crates, always rewritten in Rust (never vendored C or Python, never linked through FFI or bindings) (MIT, BSD, Apache-2.0, or MPL-2.0 kept in its own file), with the original licence header, a line naming the program, file and commit, and the crate's `license` field updated. GPL and LGPL code (Siril, SExtractor, sep's core) is read, never copied: we write our own code from what we learned and cite the program and file beside the paper (owner, 2026-12-08). Every algorithm cites its published method (authors, full title, journal) under a References section, and another program is never the truth our numbers are judged by. Other programs may be named (owner, 2026-11-25); older text calls the comparison program "the ERP" and is not renamed.

## How we work

Tasks live in GitLab issues on the home GitLab (`root/athenaeum`): a milestone per job, an issue per task, the status on the board. Take a task in a fresh session and read its issue and what its Inputs name, nothing older. The author commits, Codex reviews by command, and the task's state goes in its issue, never in ledger files or agent memory. `scripts/dev/issue.py` reads and writes issues. Roles, the task flow, the checks, the machines and the documentation layers: `docs/process.md`.

## Workspace Layout

Cargo workspace + git submodule:

- `crates/athenaeum-core/` — shared library; all non-IPC logic (DB, FITS parsing, calibration, scanner, archive, file_op, analysis, plate_solve, services, …).
- `crates/athenaeum-fits/` — the catalog's FITS/XISF header reader: `fits_parser`, `header_fallbacks` (rule types, defaults, validation, resolver), `coordinates`, and the `Frame` / `ImageType` / `FileFormat` models; no database, no settings. Feature `ts`. Core and Perseus depend on it.
- `crates/athenaeum-net/` — personal-sync transport: `sharing` (the iroh node, wire types, blobs, pacer, golden pins), `package` (the on-disk package format), `account` (hub client, device key, token store), `pairing`. Features `collab`, `keychain`, `ts`, `test-support` (the test doubles). Core and Perseus depend on it.
- `crates/athenaeum-transfer/` — the send side on top of `athenaeum-net`: `engine`, `store` (`SyncStore`, `StandaloneSyncStore`, the DDL), `models`, `retention`, `cleanup_coord`, `diagnostics`, `progress_events`, `content_hash`, `display_state`, and `events` (the app-wide `ProgressEmitter`). Features `ts`, `test-support`. Core and Perseus depend on it.
- `crates/perseus/` — the headless sync agent; depends on `athenaeum-fits`, `-net` and `-transfer`, never on `athenaeum-core` (guard: `.gitlab/ci/scripts/check_perseus_tree.sh` in `check:headless-core`). Core enables `fits/ts`, `net/{collab,keychain,ts}`, `transfer/ts` and re-exports every moved item at its old path. The three crates carry the release version (`scripts/release/bump.sh`).
- `crates/athenaeum-tauri/` — desktop shell. `commands/` modules thinly wrap `athenaeum-core`.
- `crates/athenaeum-web/` — Axum HTTP/SSE server for the Docker/web build. `routes/` modules mirror Tauri commands one-for-one.
- `rustafits/` — git submodule (FITS image rendering); path dep of `core` + `tauri`; its public `header` module (`astroimage::header`) holds the catalog's default header rules, held to core's own reader by `crates/athenaeum-core/tests/rustafits_header.rs`.
- `solvemyastro/` — git submodule (`github.com/eg013ra1n/solvemyastro`, its own repository and releases): the plate solver, which also owns the catalog layout, manifests, HEALPix helpers and the acceptance gate (`accept`); layers base / `catalog` (Gaia ingest, tiers, packs) / `cli` (the `solvemyastro` command); Athenaeum enables only the base layer, and star catalogs are built with the CLI (its `README.md`), never in this repo.
- `starloom/` — git submodule (`github.com/eg013ra1n/starloom`, its own repository and releases, skill `starloom-release`): the stacking kernel (geometry, resampling, integration engine, light-calibration math, FITS/XISF writer core, registration, measurement, rejection, drizzle, weighting); developed in place, a change is a starloom commit merged into its `main` with a merge commit, a release, then a pointer bump here; a standalone crate (own `CLAUDE.md`; writes and reads no `ATH_*` card of its own; the only Athenaeum card names left, outside test fixtures, are in three `light_cal` debug messages) with features base / `engine` / `stack` / `pipeline` / `cli` / `ts` / `test-support`; `pipeline` (the working-folder stages) and `cli` (the `starloom` command, a manual mode that checks nothing between stages) are in no default and Athenaeum enables neither; `pipeline` hand-copies `run/`'s pixel path, so a change to `run/` or `pipeline/` re-runs `athenaeum-lab`'s `p2-chain.sh` (P2-R16). Core re-exports the kernel at the old paths.
- `src/` — React/TS frontend. `src/api/` abstracts Tauri IPC vs HTTP/SSE behind a single `api` object selected by `VITE_TARGET`.

## Critical Rules

- **Two backends in sync.** Adding/modifying a Tauri command (`crates/athenaeum-tauri/src/commands/<domain>.rs`) requires the matching Axum route (`crates/athenaeum-web/src/routes/<domain>.rs`) in the same change. Put real logic in `athenaeum-core`; the Tauri/Axum layer is a thin wrapper.
- **No `@tauri-apps/*` imports outside `src/api/`.** Frontend always goes through the `api` object.
- **Serde boundary: snake_case ↔ camelCase.** Use `#[serde(rename_all = "camelCase")]` and verify TS interfaces in `src/types/models.ts` match.
- **Never swallow errors.** Always log to console/stderr before returning; silent failures have repeatedly cost hours.
- **Minimal scope.** Don't over-engineer or build adjacent dependency trees unprompted. Ask if scope is unclear.
- **Real data first when debugging.** Synthetic tests can mask real-world bugs — switch to a real FITS file early.
- **Clarify domain terms.** Don't substitute (`equipment ID` ≠ `calibration set ID`, `filter` ≠ `sort`).
- **Design tokens, not raw colors.** Use `bg-surface`, `text-content-muted`, `bg-accent`, `text-error`, … so dark/light themes both work.
- **Multi-file edits in complete passes.** Avoid many small partial edits to large files.
- **`anyhow::Result`** inside core; convert with `.map_err(|e| e.to_string())` at the command boundary.
- **No SQL statement binds one `?` per data item unbounded.** SQLite refuses a statement over 32 766 bound parameters (#29: frame sets of a 160 000-frame catalog). A plain list is chunked at `db::MAX_BIND_PARAMS` (`query_in_chunks`, `exec_in_chunks`); a list whose chunked merge would change the SQL (`NOT IN`, `COUNT DISTINCT`, `GROUP BY … LIMIT`, `MIN/MAX` per key) is one JSON parameter, `IN (SELECT value FROM json_each(?))` (`db::json_list`); tests prove it under `db::test_support::lower_variable_limit` (999). `docs/catalog/README.md`.
- **Disk: every byte a job writes has a home, an owner and an end date.** Test runs, catalog copies, ERP folders and throwaway worktrees go under `~/.athenaeum-acc/` with a row in its `REGISTRY.tsv` — never `~/Pictures`, a scan root, `~/Documents/Projects` or the NAS as overflow; three cargo targets only (`target`, `target-agent`, `.superpowers/target-acc`); a merged worktree is removed. Rule, budgets and `disk-report`: the `lean-execution` skill, section 7.
- **Keep this file a map.** Subsystem detail, rulings and acceptance history live in the per-subsystem reference under `docs/` (see **Docs map**); a cycle updates that reference and touches the summary here only when a rule, a command surface or a path changed.

## Commands

```bash
# Desktop
npm run tauri dev          # Hot-reload desktop app
npm run tauri build        # Full desktop build

# Web / Docker
npm run dev:web            # Vite frontend, VITE_TARGET=web
cargo run -p athenaeum-web # Axum server locally

# Tests
cargo test --workspace     # All Rust crates (the full run)
cargo test -p athenaeum-core  # core only: the 517 tests moved to athenaeum-net/-transfer/-fits are not in it
# athenaeum-net's 78 collab tests need: cargo test -p athenaeum-net --features collab,test-support
```

DB lives in OS app-data dir for desktop; `/data` (or `$ATHENAEUM_DB_PATH`) in Docker. Schema in `crates/athenaeum-core/src/db/schema.rs`.

## Docs map

`CLAUDE.md` is a map: rules, workspace, one block per subsystem. The references are the source of truth for how each part works now — read the one for the subsystem you are about to change; rulings and acceptance history move to a `history.md` beside each as it is split (`docs/process.md`). Text moved out of this file sits under "Detail moved from CLAUDE.md" in each reference.

| Subsystem | Reference |
| ---- | ---- |
| How we work: tracker, task flow, checks, machines, documentation layers | `docs/process.md` |
| Architecture: module map, Tauri command count, adding a command | `docs/architecture/commands.md` |
| Frontend conventions · Settings page contract | `docs/frontend/conventions.md` · `docs/settings/README.md` |
| Notifications · listener pattern | `docs/frontend/notifications.md` |
| Logging (how-to, log-mcp queries, test patterns) | `docs/logging/README.md` |
| Catalog: database, settings, coordinates, FITS, duplicates | `docs/catalog/README.md` |
| Calibration matching | `docs/calibration/matching.md` |
| Frame sets | `docs/frame_sets/README.md` |
| Export (WBPP) · calibrated-lights mode | `docs/export/README.md` · `docs/export/calibrated-lights.md` |
| Master calibration library | `docs/masters/README.md` |
| Archive | `docs/archive/README.md` |
| Dual-pane file browser | `docs/file-browser/README.md` |
| Sky Chart (persistent chart host, view model, d3-celestial patches) | `docs/skychart/README.md` |
| Transfers / personal sync / Perseus / collab | `docs/transfers/README.md` |
| Plate solving · input and acceptance gates | `docs/platesolving/README.md` · `docs/platesolving/input-and-acceptance-gates.md` |
| Stacking (M1–M4d, perf tiers, every ruling and acceptance run) | `docs/stacking/README.md` |
| In-app updates | `docs/updates/README.md` |
| MCP (assistant access) | `docs/mcp/README.md` |
| Release (pipeline, branching) · procedure | `docs/release/README.md` · `.claude/skills/release/SKILL.md` |
| Designs | `docs/design/`; the archive of specs, plans and research written until 2026-12 in `docs/superpowers/` (open a file only through a link); unverified smokes and do-not-re-flag decisions in `docs/superpowers/open-items.md` until they move to `owed` issues |

## Module Map

`athenaeum-core` (`crates/athenaeum-core/src/`, canonical list in `lib.rs`): `models`, `coordinates`, `paths`, `disk`, `fingerprint`, `db`, `fits_parser` (a re-export of `athenaeum-fits` plus `calibrated_light`), `fits_writer`, `clustering`, `settings`, `sessions`, `scanner`, `monitor`, `duplicates`, `calibration`, `calibration_library`, `archive`, `file_op`, `export`, `analysis`, `plate_solve` (the app half of solving: hints, config, persistence, the gate's config), `registration`, `catalog` (the app's downloads of ready tiers and index packs), `scope` (one filter over the catalog), `catalog_query` (read-side questions over a scope), `mcp` (the MCP server: host, answers, tools), `services` (`ServiceContext`), `events` (a re-export of `athenaeum-transfer`'s `ProgressEmitter`), `logging`, `rustafits_processor`, `integration`, `star_measure` (a re-export of rustafits' `astroimage::star_measure`, R-OSP-19), `stacking`, `sync` (receiver, ingest, `CatalogSyncStore`, `CatalogDedupResponder`, the sender runtime and status display; the engine, store, models and retention re-export `athenaeum-transfer`, `pairing` re-exports `athenaeum-net`), `sharing` / `package` / `account` (re-exports of `athenaeum-net`), `header_fallbacks` (rule storage, Apply and the rescans; the rules and resolver re-export `athenaeum-fits`), `collab`, `updates`, `ts_export`, `zip_store`, `api/` (command-facing layer both hosts call), and more. Kernel modules live in `starloom/src/` (`geometry`, `resample`, `integration`, `storage_class`, the pixel math of `calibration_library` and the writer core of `fits_writer`, and the kernel half of `stacking`: `measure`, `register`, `ln`, `drizzle`, `integrate`, `rej`, `weights`, `config`, …); core re-exports them at the old paths and keeps the Athenaeum half (catalog, `ATH_*` cards, Settings, the run). `integration`, `star_measure` (`render`) and `stacking` (`render + solver`) are feature-gated: `cargo check --no-default-features` does not compile them.

Tauri commands: 337 in 27 modules under `crates/athenaeum-tauri/src/commands/`, each mirrored in `crates/athenaeum-web/src/routes/`; count history and recount command in `docs/architecture/commands.md`. Frontend pages: `src/pages/`; routing `src/App.tsx` (React Router v7, `/` → `/files`).

## Adding a Tauri Command

1. Logic in `athenaeum-core/src/api/<module>.rs` (handler takes `&ServiceContext`, typed args, `&PathPolicy` for user paths, `&dyn ProgressEmitter` for progress); new model types go in the `ts_export.rs` registry.
2. Tauri wrapper in `commands/<domain>.rs` (re-exported by `commands/mod.rs`) with `#[tracing::instrument(skip_all, err)]` directly under `#[tauri::command]` (`level = "debug"` for per-frame/per-index and polled commands); register in `invoke_handler![]` (`tauri/src/lib.rs`).
3. Axum mirror in `routes/<same_domain>.rs` with the same attribute (`err(Debug)` for `(StatusCode, String)`), registered in `build_router` (`web/src/routes/mod.rs`); progress via `SseProgressEmitter::new(state.event_tx.clone())`.
4. React calls `api.invoke('command_name', { args })`. Code sample: `docs/architecture/commands.md`.

## Frontend Conventions

- Backend access only via the `api` object (`src/api/`; desktop bits in `src/api/desktop.ts`). Tailwind + design tokens; icons `lucide-react`; charts `recharts`.
- Hooks `use…`; pages presentational, logic in hooks. `src/types/models.ts` mirrors Rust models; `src/types/calibration-config.ts` the calibration config.
- Shared primitives in `src/components/ui/` (`Button`, `Chip`, `Card`, `KV`, `DialogShell`, `SidePanel`, …); a new or reworked modal uses `DialogShell`. `npm run ui:harness` renders the project page for side-by-side checks.
- **Settings page**: never a Save button, never a banner; `notify()` on failure only; `src/settings/registry.ts` is the one description of the page. Read `docs/settings/README.md` before adding a setting.
- **Notifications**: one global system, `notify()` from `useNotifications()`; on discrete outcomes only, never `*-progress`; never ad-hoc toasts. `docs/frontend/notifications.md`.
- **Tauri/SSE listener pattern (required, StrictMode-safe).** `api.listen` is async and StrictMode double-mounts; awaiting the unlisten into a variable leaks a second listener. Always:

```ts
useEffect(() => {
  let cancelled = false;
  let unlisten: (() => void) | undefined;
  api.listen<T>('event', (p) => { if (cancelled) return; handle(p); })
    .then((fn) => { if (cancelled) fn(); else unlisten = fn; })
    .catch((err) => console.error('[X] listen failed:', err));
  return () => { cancelled = true; unlisten?.(); };
}, []);
```

## Subsystems (rules that bite; detail in the reference)

**Logging** — `tracing` only; message = short stable phrase, data in snake_case fields (new field names need a spec update); every command boundary wears `#[tracing::instrument(skip_all, err)]`; zero `println!`/`eprintln!` in production code; `ProgressEmitter` events are UI data, not logs; use the `athenaeum-logs` MCP to inspect behavior. `docs/logging/README.md`.

**Catalog** — schema in `db/schema.rs::init_db()`; header fields are read through the catalog's FITS keyword rules (`header_fallbacks`, in `athenaeum-fits`; storage and Apply stay in core), passed explicitly to every parser and applied to stored frames only by an explicit Apply, which never writes `override`; frame sets are global; a night is the grouping unit and nights are derived, never stitched; scanner re-parse is non-destructive and `frames.override = 1` is never undone by it; FITS parsing is hand-rolled (`athenaeum-fits`); the three duplicate hashes are not interchangeable. `docs/catalog/README.md`.

**Calibration matching** — one `CalibrationMatchingConfig` JSON (`calibration.matching_config`) drives matching via `calibration/configurable_matcher.rs`; per-pair parameters are `Exact`/`Warning`/`Ignore`; frame size is a hard rule, never a parameter; another sub-frame origin is never auto-linked, a manual link only warns (`calibration::geometry`). `docs/calibration/matching.md`.

**Archive** — WIP → soft-archived → zipped; the planner ZIPs only `is_archived = 1 AND archived_at IS NULL`; restore never overwrites. `docs/archive/README.md`.

**File browser** — user-facing Delete is the Black Hole flow; never add `canonicalize` on the executor's path spelling; directory rename is a separator-strict SUBSTR prefix swap, never `REPLACE`. `docs/file-browser/README.md`.

**Master library** — a built master gets rows identical to scanner ingestion by construction; relink/supersede in one transaction; raw-master-dark, no dark scaling. `docs/masters/README.md`.

**Calibrated lights / export** — one readiness gate for export AND send (`check_mode_ready`); the scanner never catalogs a file carrying `CALSTAT` + `ATH_CSRC`. `docs/export/calibrated-lights.md`, `docs/export/README.md`.

**Transfers / collab** — row = transfer, attempt = counter; the wire is frozen and append-only (golden pins); `failed` = local-fatal only; the collab runtime loop never awaits hub HTTP or a catalog write, and every read-then-write catalog transaction is `BEGIN IMMEDIATE`; retention is Perseus-only; the send engine and store live in `athenaeum-transfer`, the node, wire and package in `athenaeum-net`, and a wire or golden-pin change is made there. `docs/transfers/README.md`.

**Plate solving** — `solvemyastro` is the sole solver and owns the catalog layout and the acceptance gate's thresholds (`solvemyastro::accept`; a change to them bumps `config::SOLVE_RECIPE_VERSION`); the solver decides chance-or-real by a Bayes factor at 10⁹ (`verify::ACCEPT_LOG10_ODDS`), and the gate holds backstops and re-reads it; catalogs are built with its CLI, not here; the input gate has a Settings section (Plate Solving → Input Gate), the acceptance gate has none. `docs/platesolving/README.md`, `docs/platesolving/input-and-acceptance-gates.md`.

**Stacking** — read `docs/stacking/README.md` before touching `stacking/`; the kernel (measure, register, LN, drizzle, integrate, rejection, weights, config) is in `starloom` (read its `CLAUDE.md`; a change to a stage's output bits bumps that stage's version and the core tripwires in `crates/athenaeum-core/tests/starloom_versions.rs`; `starloom/tests/stage_goldens.rs` enforces it), core's `stacking/` is the run, the plan and the catalog side; an artifact kind is a `db::stacking::ArtifactKind`, never a string, and a frame's own artifacts (`ArtifactKind::is_frame_level`) are keyed on the frame, `group_key = ''`, by `find_artifact` / `upsert_artifact` themselves, never on the group, and a hash folds what a result was made from, not how the frames were grouped; a cached file is judged by its key, its size and a modification time within 2 s of its row's, and a light or master by its size and sampled `content_hash`, never by a modification time, and a writer deletes every row that names a file before it replaces it; the plan gate reuses the calibrated-export readiness gate; config precedence is whole-config; the default rejection normalization is `local`, by star flux (R-SC-1: the global pair cuts the sharpest frames' cores), and LN computed for rejection only never drives drizzle output; a numeric change is judged on the whole group at master level; the PSF-family weight follows the frame-common star set's flux term (`starloom/src/stacking/common_set.rs`, R-OSP-18), never clipped stars, and the set is built in every weight mode; Measure keeps `c` per plane (`MEASURE_VERSION` 8); `star_measure` lives in rustafits, so a change to it is a rustafits PR and a submodule bump here (R-OSP-19); registration's quad seed is a deterministic RANSAC + least squares over the quad matches, and a map must cover the overlap (`ALIGN_VERSION`, RQ-1 / RQ-10); measured-out ideas are not re-proposed; lab tools live in `athenaeum-lab`, never here.

**Zip archives** — a `.zip` is a catalog file type: the scanner reads a zip's directory and entry headers only, zip-resident rows (`files.archive_zip_path`) are read through `zip_store::materialize`, never by `files.path`; no code writes into a zip, only an explicit Send to Void of the whole zip deletes one; a missing zip makes rows missing, never deleted; a zip in the Black Hole is present but not used. `docs/archive/README.md`, `docs/catalog/README.md`, `docs/file-browser/README.md`.

**Transparency** — a zero point is the forced list's (a ratio of sums over catalogue stars chosen before any pixel is read, the same in every frame of a pointing), current only for `ZP_VERSION` 3 and its catalogue identity, and written by Analysis and by the pass after a solve batch (auto-publish waits for that pass), never at launch, after a tier install or at the gate; a failed measurement is stored as `internal` / `catalogue_unreadable` and counted apart, never "to update"; a write is compare-and-set and a new analysis or solve clears it; the loss reads the zero points reduced on read per rig, frame set and exposure (`transparency.rs` is the one place, stored values are never rewritten); `transparency_for_frames` is asked once per table, never per row; the gate metric is `transparency_loss` and its three registry copies (hub, portal, app) change together; an externally debayered colour file is not measured (a mosaic is); nothing in `stacking/` reads it. `docs/catalog/README.md`, `docs/transfers/README.md`.

**MCP** — off by default (`mcp.enabled`); questions change nothing and read through the host's one read-only connection (except `file_details`, calibration and duplicate-group reads, which reuse app functions that only read; the reader guard is never held across one); no tool applies a plan (changes are plans the user applies in Athenaeum's window); every answer starts with its build and catalog and has a text and a structured half that each read on their own, files named by file name and folder (a frame set by its handle `set:<id>`, shown in the text too); every question and plan is filtered by one `Scope`. `docs/mcp/README.md`.

**In-app updates** — core owns the check, `tauri-plugin-updater` owns install (Rust-side only); `install_update`'s `version_comparator` is the one place that normalizes the three version forms. `docs/updates/README.md`.

**Release** — the `release` skill is the procedure; `main` is the trunk and releases are tags on it; nothing is done by hand after the tag. `docs/release/README.md`.

## Reference


- [Tauri 2.0](https://tauri.app/start/) · [FITS Standard](https://heasarc.gsfc.nasa.gov/docs/fcg/standard_dict.html) · the XISF 1.0 specification · [xxHash](https://xxhash.com/)
