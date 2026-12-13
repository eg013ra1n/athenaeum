# Logging — developer guide

How to use Athenaeum's structured logging to debug, trace, and write
log-asserting tests. The binding rules (levels, schema, zero-print) live in
`CLAUDE.md → Logging` and the design spec
(`docs/superpowers/specs/2026-07-03-logging-overhaul-design.md`); this is the
practical how-to.

## Where the logs are

| Deployment | Location |
| ---- | ---- |
| Desktop (macOS) | `~/Library/Application Support/com.vsharifov.athenaeum/logs/athenaeum-desktop.<date>.jsonl` |
| Desktop (Linux) | `<XDG data dir>/com.vsharifov.athenaeum/logs/…` |
| Docker / web | `/data/logs/athenaeum-web.<date>.jsonl` + JSON on stdout (`docker logs`) |
| Anywhere | Settings → "Open log folder", or the `get_log_path` command |

Daily rotation, 14 files kept, one JSON object per line. Test/dev override:
`ATHENAEUM_LOG_DIR=<dir>` redirects everything.

## Turning verbosity up

**In the app**: Settings → Logging — global level (error/warn/info/debug) plus
per-module overrides (`scanner`, `solver`, `calibration`, `archive`, `transport`). Applies
live, persists in the DB. `trace` is deliberately not offered here.

**Environment** (wins over the UI while set; full
[`EnvFilter`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
syntax):

```bash
ATHENAEUM_LOG=debug                                    # everything at debug
ATHENAEUM_LOG=info,athenaeum_core::scanner=trace       # per-item scanner detail
ATHENAEUM_LOG=warn,solvemyastro=debug                  # quiet app, chatty solver
ATHENAEUM_LOG=info,athenaeum_core::stacking=debug,starloom::stacking=debug   # the stacking kernel, before and after its move
ATHENAEUM_LOG=info,athenaeum_core::calibration_library=debug,starloom::calibration_library=debug
```

Code that moves to the starloom crate logs under `starloom::<module path>` (for
example `starloom::stacking::run`, `starloom::integration`,
`starloom::calibration_library`), so a filter or a log-MCP target query for
`stacking`, `integration` or `calibration_library` names both prefixes; the UI's
`calibration` category switches `athenaeum_core::calibration` and
`starloom::calibration_library` together, and the `archive` category also switches
`starloom::fs_util` (the `sync_best_effort` fallback lines, which every durable write calls).

Code that moved out of `athenaeum-core` into the Perseus crates (2026-11-30) logs
under its new crate name. Logs from older builds keep the old spelling, so a grep
or a log-MCP target query over mixed logs names both:

| Before | Now |
| ---- | ---- |
| `athenaeum_core::sharing::…` | `athenaeum_net::sharing::…` |
| `athenaeum_core::package` | `athenaeum_net::package` |
| `athenaeum_core::account` | `athenaeum_net::account` |
| `athenaeum_core::sync::pairing` | `athenaeum_net::pairing` |
| `athenaeum_core::sync::{engine,store,models,retention,cleanup_coord,diagnostics,display_state,progress_events,content_hash}` | `athenaeum_transfer::{engine,store,models,retention,cleanup_coord,diagnostics,display_state,progress_events,content_hash}` (flat, no `sync::`) |
| `athenaeum_core::events` | `athenaeum_transfer::events` |
| `athenaeum_core::{fits_parser,header_fallbacks,coordinates}` (the reader half) | `athenaeum_fits::{fits_parser,header_fallbacks,coordinates}` |

Still `athenaeum_core::sync::…`: the receiver, ingest, `catalog_store`, `dedup`,
the sender runtime and the status display. The UI's `transport` module switches
both spellings of the iroh node (`athenaeum_core::sharing::iroh`,
`athenaeum_net::sharing::iroh`); the test
`moved_targets_have_both_spellings` in `logging/config.rs` keeps every category
entry paired. A filter written for the old spelling alone, such as
`ATHENAEUM_LOG=info,athenaeum_core::sharing=debug`, no longer reaches the moved
code; write `…,athenaeum_net::sharing=debug` beside it.

The UI shows a banner ("Log level is overridden by ATHENAEUM_LOG on this
server") while `ATHENAEUM_LOG` is set; UI changes still persist but stay
inactive.

## Reading an event

```json
{"timestamp":"2026-07-03T17:19:36Z","level":"DEBUG",
 "fields":{"message":"building existing files map from DB","root_id":1},
 "target":"athenaeum_core::scanner",
 "span":{"root_id":1,"name":"scan"},
 "spans":[{"name":"start_scan"},{"root_id":1,"name":"scan"}]}
```

- `target` = module that emitted it; `fields` = the structured data
  (message is a stable phrase — grep fields, not prose).
- `spans` = the enclosing context chain: here a `start_scan` command invoked a
  `scan` operation. **Every event inside a long-running operation carries that
  operation's span**, which is how you pull "everything about scan X".
- Command boundary spans close with `fields.message = "close"` +
  `time.busy`/`time.idle` — that's the per-command duration record; a failed
  command additionally emits an error-level event inside its span.

Operation kinds and their id fields: `scan` (`root_id`), `archive_op`
(`operation_id`), `file_op` (`operation_id`), `solve` (`frame_id`), `export`
(`frame_set_id`), `registration` (`frame_set_id`), `zero_point_solve_pass`
(`catalog`, the installed star catalogue's identity; the pass after a solve batch, `api::analysis`), `mcp_plan_apply`
(`plan_id`; the apply of an assistant's plan, `mcp::plans`).

## Querying with log-mcp

The repo's `.mcp.json` registers `athenaeum-logs` (crate `crates/log-mcp`) in
every Claude Code session automatically. Tools:

- `query_logs(level?, module?, contains?, since?, until?, limit?)` — filtered
  events, last-N semantics (default 200, cap 1000).
- `tail_logs(n)` — last n events (default 50).
- `list_operations(kind?, since?)` — completed operations with durations.
- `get_operation(operation_id)` — every event of one operation, cross-module.

By default the server scans BOTH flavor trees — production
(`com.vsharifov.athenaeum`) and the debug `.dev` sibling — merging events
chronologically, so a dev session sees the production app's logs alongside
its own; `ATHENAEUM_LOG_DIR` / `ATHENAEUM_DB_PATH` / `ATHENAEUM_APP_DATA_DIR`
narrow it to one tree. Operation ids can collide across the two trees — the dev
DB is a snapshot of the production one, so both apps mint ids from the same
sequence — so disambiguate a merged `get_operation` result with `since`, or pin
one tree via `ATHENAEUM_LOG_DIR`.

Manual use without MCP: it's a stdio JSON-RPC binary —
`cargo run -q -p log-mcp -- <log-dir>` — or just grep the JSONL
(`grep '"root_id":3' …/logs/*.jsonl`).

## Debugging recipes

- **"Why did this scan do X?"** — Settings → Logging → scanner=debug (or
  `ATHENAEUM_LOG=info,athenaeum_core::scanner=debug`), rescan, then
  `get_operation` / grep the `scan` span's `root_id`. Per-file decisions are
  debug; per-item detail is trace.
- **"Why didn't this frame get calibration?"** — calibration=debug; the
  matcher logs per-set scores and per-frame skip reasons under
  `find_calibration_for_frame_set` spans (warn = a fallback/assumption you
  should read).
- **Solver internals** — `solvemyastro=debug` gives per-stage timings
  (`stage` + `duration_ms`); `=trace` adds per-candidate detail. Solve outcome
  events carry `outcome`, `inliers`, `rms_px`, `scale_arcsec_px`. The solver's
  `solve decision` debug event (a candidate's verification) carries `log10_odds`,
  `reference_stars`, `test_stars`, `peak_rank`, `scan_matched`, `hypotheses` and
  `required_log10_odds`, and `store_result`'s refusal warn carries `log10_odds`
  beside `inliers`; six of these names are new dictionary extensions in the logging spec (`reference_stars` already existed).
- **A user's support bundle** — it's the same JSONL: point log-mcp at the
  unzipped folder (`cargo run -q -p log-mcp -- /path/to/their/logs`).

## Writing tests that assert on logs

The pattern used by the suite (see `logging/mod.rs`'s integration test and the
T13 live smokes):

1. Point the app/server at scratch dirs: `ATHENAEUM_LOG_DIR=$(mktemp -d)`,
   `ATHENAEUM_DB_PATH=/tmp/x.db`.
2. Drive the real flow (curl against `athenaeum-web`, or call the core fn).
3. Assert on the JSONL: parse each line with `serde_json`, filter by
   `target`/`fields`/`span.name`. Field names are stable API — that's the
   point of the dictionary.

In-process unit tests that need a subscriber: only ONE global subscriber can
exist per test binary (`try_init`), and env-var mutation must hold the test
module's `ENV_LOCK` — see `logging/mod.rs::tests` for both patterns.

## Rules when adding code (short form — CLAUDE.md governs)

- New command/route → `#[tracing::instrument(skip_all, err)]` (+ web mirror;
  `level = "debug"` if UI-loop-hot).
- New long-running operation → `info_span!("<kind>", <id_field>)` at the entry
  point + add the kind to `log-mcp`'s `OPERATION_KINDS` + the spec's Spans list.
- Events: level per the rubric (lifecycle=info, stage=debug, per-item=trace,
  fallback=warn, user-visible failure=error); message = stable phrase; data in
  snake_case dictionary fields; new field names go through the spec.
- Never `println!`/`eprintln!` in production code (grep-gated); never log
  secrets or full header dumps.

## Zip archive events

Zip work logs under `athenaeum_core::zip_store` (scan, extraction, cache, catalog moves) and `athenaeum_core::archive`; turn the `scanner` and `archive` module levels up to `debug` to see per-entry decisions. Every event about one entry carries `zip_path` + `zip_entry`. The stable phrases to grep:

| Phrase | Level | Fields | Use |
| ---- | ---- | ---- | ---- |
| `zip scanned` | info | `root_id`, `zip_path`, `count` (frames cataloged), `new`, `updated`, `bytes_read` | The metadata-scan budget check: `bytes_read` is at most 64 KiB per entry plus the directory and under 0.5% of the zip. A rescan of an unchanged zip logs nothing (one `stat`). |
| `zip entry materialized` | debug | `zip_path`, `zip_entry`, `cache_hit`, `bytes_read` | One extraction request; `cache_hit = true` means no read from the zip. |
| `zip entry extraction failed` / `extracted zip entry does not match the hash recorded when it was archived` | warn | `zip_path`, `zip_entry`, `error` / `expected_hash`, `actual_hash` | A frame that cannot be read ("inside X.zip, which is not reachable"). |
| `zip cache evicted` / `zip cache cleared` | debug / info | `bytes`, `limit_bytes` | The cache shrinking back to its limit after an operation released its pins. |
| `zip frames unpacked` | info | `unpacked`, `adopted`, `conflicts` | A permanent unpack. |
| `frames already in zip files left out of the archive plan` | info | `frames_set_id`, `skipped`, `remaining` | Move and ZIP skipping zip-resident members. |
| `rollback refused: ...` / `keeping the zip after restore: ...` | error / warn | `operation_id`, `lost`, `first` / `zip_path`, `count` | The archive safety refusals. |
| `zip renamed in the catalog` / `zip sent to void` / `relink zips` | info | `src`, `dest`, `rows`, `virtual_paths` / `zip_path`, `rows` / `moved`, `present`, `missing` | Whole-zip rename, Void and relink. |

The new field names (`zip_path`, `zip_entry`, `zip_id`, `zip_cache_key`, `cache_hit`, `bytes_read`, `limit_bytes`, `unpacked`, `adopted`, `conflicts`, `zips`, `moved`, `present`, `missing`, `virtual_paths`, `rows`, `cataloged_frames`, `frames_set_id`, `calibration_set_id`, `skipped`, `remaining`, `expected_hash`, `actual_hash`, `owner_file_id`, `stored_size`, `actual`, `lost`, `first`, `swept`, `old_path`, `offline_root`, `prefix`, `file_a`, `file_b`) are defined in the logging spec's "Dictionary extension (zip archives in the catalog)" paragraph; `bytes_read` keeps its integration meaning (band reads) elsewhere. Query with `athenaeum-logs` `query_logs(contains="zip_path")`, or `get_operation` on an `archive_op` id for a Move and ZIP / Unarchive.

## Memory diagnostics (stacking, dev only)

Every stacking stage start logs a debug `memory relief` line (footprint before / after the allocator's free-page release) and the run logs debug `memory checkpoint` lines at named points. `ATH_VMMAP_DIAG=1` (macOS only, default off) additionally writes `vmmap --summary <own pid>` at each stage start to `<log dir>/vmmap/<run_id>-<stage>-<group>.txt`; a spawn failure logs a `warn!` and the stage carries on.

## Other environment switches you will see in the logs

| Variable | Effect | Logged as |
| ---- | ---- | ---- |
| `RAYON_NUM_THREADS=<n>` | Sizes the image pool on both hosts (and rayon's global pool) and overrides machine discovery. Read once at start. | `pool_threads`, `pool_why = "env"` on `compute budget resolved`; a value that is not a positive integer `warn!`s and the pool is sized automatically |
| `ATHENAEUM_TOKEN_STORE=file` | A release build keeps the hub token in the 0600 file only, never the OS keychain. Debug builds always do. The lab servers set it, so a rebuilt ad-hoc-signed binary never raises a keychain prompt. | one info `token store: file only` at the first account call; any other value `warn!`s once and is ignored |
| `STARLOOM_SCALAR_SELECTION=1` | Forces the scalar oracle for Integrate's selection kernels (the before arm of a timing or an identity proof on one binary). Anything but "" or "0" counts. | one info `integration selection kernel resolved` with `kind` (`"scalar"` / the vector kernel's name) and `forced` (bool, `true` when this variable forced the scalar kernel) |
| `STARLOOM_REQUIRE_VECTOR_KERNEL=1` | Tests only: the selection stress and identity tests fail instead of passing green when no vector kernel ran (an x86 CPU without AVX2 would otherwise skip silently). | no log line; the failure message names the kernels seen |

The first two are described in `docs/stacking/README.md` R-OSP-13 (Task 13c), the last two in R-OSP-14 (fast-measurement cycle).

## Detail moved from CLAUDE.md (2026-10-20) - Logging rules

### Logging

`tracing` is the sole logging API across all five Rust codebases (core/tauri/web + solvemyastro/rustafits submodules, facade-only in the latter two — no subscriber in library code). Design: `docs/superpowers/specs/2026-07-03-logging-overhaul-design.md`. **Developer how-to (debugging recipes, log-mcp queries, log-asserting test patterns): `docs/logging/README.md`.** The `athenaeum-logs` MCP server (`.mcp.json`) exposes `query_logs`/`tail_logs`/`list_operations`/`get_operation` in every session — use it to inspect app behavior during development instead of asking for terminal relaunches.

- **Five levels**: `error` (failed op, user-visible consequence — every command boundary's `Err` logs here, never swallowed), `warn` (fallback/assumption taken), `info` (operation lifecycle — the level a beta user runs at), `debug` (stage-level internals — per-file/per-set decisions), `trace` (per-item math — **env-only, never exposed in the Settings UI**).
- **Message style**: message = short stable phrase, all data in snake_case fields — `info!(root_id, new = 12, "scan finished")`, never `info!("scan finished — 12 new")`. Canonical field dictionary (`frame_id`, `file_id`, `operation_id`, `command`, `path`, `src`, `dest`, `duration_ms`, `count`, `error`, `outcome`, `stage`, …) lives in the spec's "Unified event schema" section — new field names require a spec update, never invent inline.
- **Files**: rotating JSONL at `<app-data>/logs/` (desktop; debug builds: the `.dev` sibling app-data dir) / `/data/logs/` (Docker/web), daily rotation, max 14 files, per-process filename prefix (`athenaeum-desktop.*`, `athenaeum-web.*`) so both hosts can point at the same dir without racing. `get_log_path` returns the directory (not a single file).
- **Runtime control**: Settings → Logging (global level + per-module overrides for `scanner`/solver/`calibration`/`archive`+`file_op` (+ `starloom::fs_util`)/`transport` (iroh), live via a reload handle, no restart). `ATHENAEUM_LOG` (full `EnvFilter` syntax) overrides settings entirely while set — UI shows an "overridden by environment" banner. Default when nothing is configured: `info`.
- **Command boundary**: every Tauri command / Axum route wears `#[tracing::instrument(skip_all, err)]` (or `err(Debug)` per return type). The span-close event (`FmtSpan::CLOSE`) carries the duration as `time.busy`/`time.idle`; failure shows up as the `err`-emitted error event inside the span (there is no literal `duration_ms`/`outcome` field on boundary spans — those canonical names apply to hand-written events). Hot-path commands (fired per-frame/per-index-change or polled on a timer, e.g. `get_setting`, `get_frame_preview`, `get_frame_star_metrics`, `get_mcp_plan`) are instrumented at `level = "debug"` instead of the default `info` to avoid flooding.
- **Zero-print rule**: `println!`/`eprintln!` = 0 in production code of all five codebases. Exempt: `#[cfg(test)]`/`tests/`/`benches/`/`examples/`/`build.rs`, the CLI binaries of solvemyastro (`src/bin/solvemyastro/`) and rustafits (`src/bin/rustafits.rs`, `src/bin/debug.rs`) — intentional user-facing stdout — and the Perseus capture-agent CLI (`crates/perseus/src/main.rs` — `status` human output — and the interactive login prompts/`println!` sign-in confirmations in `crates/perseus/src/account.rs`; same CLI-binary category).
- **`ProgressEmitter` events stay events** — SSE/Tauri progress payloads are UI data for the frontend, not logs; don't fold one into the other. Rule of thumb: notify on outcomes (via `notify()`, see below), log everything (every level, every stage) to `tracing`.

- **Analysis config decode (Plan C C5)**: `analysis::config::load_config` logs `warn!(key = "analysis.config", error, "stored analysis config does not decode; using the default")` before it takes the default; both fields are already in the dictionary (`key`: the `settings` row key, `error`). No new field names.
- **Analysis input offset (Plan C C5 r2)**: rustafits' `star_measure::raw::read_raw_frame` (target `astroimage::star_measure::raw`; it was `analysis::input` until port phase 4, R-OSP-19) logs `warn!(path, plane_max, "BITPIX 16 / BZERO 0 file read with the 32768 offset")` when the plane maximum exceeds 32767, else a `debug!` with `plane_max` and `full_scale`; `star_measure` logs `warn!(count, given_flags, …)` when `given_extended` does not match the given seeds. `plane_max`, `full_scale`, `given_flags` are dictionary extensions in the logging spec. Since `star_measure` moved to rustafits (R-OSP-19 in `docs/stacking/README.md`), its events carry the target `astroimage::star_measure::…`, not `athenaeum_core::…`. The rest of the Analysis input moved with `raw` and kept its fields: `error!(path, error, "raw frame read failed")` and `warn!(path, finite_max, "float file above 65535 ADU, full scale follows its maximum")` (target `astroimage::star_measure::raw`), and the mosaic's `error!(width, height, "cfa green sites: no noise estimate on the green phase")`, now `star_measure::green`'s (target `astroimage::star_measure::green`; was `analysis::cfa`). `athenaeum_core::analysis` emits nothing of the Analysis input's own (`analysis::config::load_config`'s decode warn above stays) and the filter has no `analysis` module key, so the base level shows these as before.
- **XISF header parse abort (port phase 4, R-OSP-19)**: the ported header rules log `error!(path, position, error, "error parsing XISF XML header; using partial result")` under the target `astroimage::formats::stored_keys` (rustafits `xisf_keyword_text`) when an XISF header's XML stops parsing, then carry on with the partial result; `fits_parser`'s own copy of the loop (target `athenaeum_core::fits_parser`, same message) still fires for the catalog. `path` is on the line only when it comes from `read_xisf_stored_keys`, the header keys `star_measure::raw` reads; the XISF reader's Bayer-offset fold passes none. One `read_raw_frame` of a malformed CFA XISF can therefore log the line up to three times. The fields are those of `fits_parser`'s line; the port adds none.
- **Cached-file identity (frame-level cache, R10 M1; key + size + a time within 2 s, FI-2 amended by FI-11)**: `stacking::plan::file_matches_identity(path, size, modified_at)` compares the file's length with the row's size and its modification time with the row's within 2 s (`stacking::rebase::within_tolerance`). It logs `warn!(path, error, "cached file cannot be stat-ed; counted as changed")` for a stat failure other than not-found, `warn!(path, error, "cached file has no modification time; counted as changed")` when the file's time cannot be read, and `debug!(path, recorded, current, "cached file has the recorded size but another modification time; counted as changed")` when the size matches and the time is outside the 2 s. A missing file is the ordinary stale and logs nothing. `recorded` and `current` are dictionary extensions in the logging spec (2026-11-08); `path` and `error` are existing names. A row that names the frame's input in place is judged by `is_fresh_in_place` (key + size, no time) and logs nothing of its own.
- **Stacking input check (file identity, T4a)**: `stacking::run::calibrate::ensure_source_samples` logs one `info!(run_id, count, sampled, banked, duration_ms, "stacking inputs checked")` per run, before stage 1: `count` is the inputs named (every catalog light of the plan groups, manually excluded ones included, plus every master applied to them), `sampled` those that got an identity (a banked value, a fresh sample or a zip entry's stamp), `banked` the `files.content_hash` rows written. A failed bank is `warn!(run_id, error, "input samples not banked; the run goes on")`; a master that cannot be named for a frame is a `debug!(frame_id, error, "masters of a frame cannot be named for the input check")` (the stage-1 hash reports it). `sampled` and `banked` are dictionary extensions in the logging spec; `count`, `run_id`, `duration_ms`, `frame_id`, `error` are existing names.
- **Stage-1 input not sampled (file identity, T4b)**: `stacking::plan::HashMemo::calibration_hash` (the plan gate) logs `debug!(frame_id, path, reason, "stacking: stage-1 input not sampled; treating as stale")` when an input of a frame (the light, or a master it applies) has no sample in the gate's catalog-only book: the gate never reads a file, so such a frame reads stale quietly and the run samples it (`reason` is one of `source_identity`'s fixed strings: "not sampled yet", "not in the catalog", ...). Any other failure to form the hash keeps the `warn!(frame_id, error, "stacking: could not resolve stage-1 hash; treating as stale")`. A run reaches the same `StageOneError` through `calibration_hash_checked` and excludes the frame with its text ("{path}: {reason}"). `frame_id`, `path`, `reason`, `error` are existing names.
- **Working-folder rebase (file identity, T8b)**: `stacking::run::calibrate::rebase_working_rows` runs once at the top of stage 1, before the input check, and points the subject's cached rows at the current working folder when their files moved with it (`stacking::rebase`). It logs `info!(run_id, old_root, new_root, moved, left, "working folder rows rebased")` once per old root that had candidates (`moved` the rows the rebase transaction changed, `left` the others, a failed commit's rows among them), `debug!(path, kind, reason, "cached file not rebased")` per candidate that did not pass (`reason` is `missing`, `another size`, `another time`, `not a file` or `unreadable`), and `warn!(run_id, error, "working folder rows not read for the rebase; the run goes on")` / `warn!(run_id, count, error, "working folder rows not rebased; the run goes on")` when the catalog read or the commit fails (logged once; a row left where it is costs a recompute). A stat or listing failure other than not-found is a `warn!(path, error, …)` in the run (`"cached file cannot be stat-ed; counted as not moved"`, `"a mapped working folder cannot be listed; its files are stat-ed one by one"`). `old_root`, `new_root` and `left` are dictionary extensions in the logging spec (`moved` keeps its zip-relink meaning: rows pointed elsewhere); `run_id`, `path`, `kind`, `reason`, `error` are existing names. The run adds one progress event (Calibrate, `current = 0`, message `finding the cached files`) and, when rows were nowhere, one run warning (`left_warning`).
- **Rebase view (file identity, T8c)**: the plan gate and Blink read a moved working folder's rows through `stacking::rebase::RebaseView` and write nothing. `build_plan` logs `debug!(new_root, moved, left, "working folder rows read through the rebase view")` once per view that had candidates (the view's own line: `moved` rows read at their mapped place, `left` the others), `debug!("plan read through the rebase view")`, and `warn!(error, "working folder rows not read for the plan's rebase view; rows read as stored")` when the catalog read fails (the rows then read as they are stored, as without a move). Blink logs the same `warn!(run_id, error, "working folder rows not read for the aligned frames' rebase view; rows read as stored")`; the master-light preview logs `warn!(run_id, error, "current working folder not resolved; the run's own folder is used for the preview cache")` when the subject's config cannot be read (the cache is an optimization). The gate has no per-file line (the plan is rebuilt on every edit) and logs at `debug!` only (spec §4.10): a stat or listing failure is the same text at `debug!`. `new_root`, `moved`, `left`, `run_id`, `error`, `count` are existing names; the same plan warning as the run's (`left_warning`) reaches the plan's `warnings`.
- **Forced-list zero point (OSC Task 1-2)**: `analysis::analyzer::measure_with_zero_point` and `analysis::zero_point::forced_zero_point` log only failures of the run (`warn!(error, "forced list: the catalogue cone could not be read")`, `error!(error, …)` for a panic of the cone or of the composition, which the call survives; `warn!(list, …)` / `warn!(list, fits, …)` for a request the fitter refused or fits that do not match the list: invariants, stored as nothing, never as `too_few_stars`); a frame's verdict is data in the returned `ForcedRun`, not a log line. rustafits' list entry logs `debug!(count, kept, refits, apertures, aperture_ms, "list measured")` and `warn!(max_centre_offset_px, …)` / `warn!(radius_px, extra_radii, annulus_start_px, annulus_area_px, peak_radius_px, …)` for a request or placement it cannot honour; the composition logs one `debug!(list, members, detected_neighbours_removed, seed_calibration_pairs, seed_peak_floor_rejected, map_members, map_kept_share, map_residual_px, pedestal, window_slope, zp_reason, "forced list measured")` per frame; the seed rule (`analysis::zero_point::seed_rule_in`, after the map) logs `debug!("forced list: the plane handed no seeds; no isolation from the frame's own detections")` / `debug!("forced list: no seed has a usable flux; …")` and `warn!(pairs, needed, seeds, "forced list: too few star-seed pairs to calibrate the seeds' flux; no isolation from the frame's own detections")` / `warn!(k, pairs, "forced list: the seed flux calibration is unusable; …")` / `warn!(own_r, near_r, floor, "forced list: the seed rule's constants are unusable; the rule is skipped")` when the rule is skipped (never a refusal). `detected_neighbours_removed`, `seed_calibration_pairs`, `seed_peak_floor_rejected`, `pairs`, `needed`, `seeds`, `own_r`, `near_r`, `far_r`, `depth_edge`, `positions`, `stars`, `floor`, `k`, `list`, `fits`, `refits`, `placed`, `map`, `members`, `map_members`, `map_kept_share`, `map_residual_px`, `pedestal`, `window_slope`, `zp_reason`, `apertures`, `aperture_ms`, `radius_px`, `extra_radii`, `annulus_start_px`, `annulus_area_px`, `peak_radius_px`, `max_centre_offset_px` are dictionary extensions in the logging spec (2026-11-16); `error`, `count`, `kept`, `reason` are existing names.
- **Forced-list zero point rides the analysis (plan Task 5b)**: the Analysis run (`api::analysis`) writes the nine `zp_*` columns with the analysis row and logs only `debug!` lines for what it does not store, all with names already in the dictionary: `debug!(frame_id, zp_reason = "no_solve", "zero point not measured: the frame has no plate solve")`, `debug!(zp_reason = "no_catalogue", "zero point not measured: no star catalogue installed")` (once per run), `debug!(frame_id, reason, "zero point not measured: the solve cannot be read")` (the stored refusal `unreadable_solve`), `debug!(frame_id, "zero point superseded")` (a new or deleted solve landed between the read and the write: the nine are dropped, the analysis row is stored), and `warn!(frame_id, error, "analysis row unreadable; the frame is measured again")`. The 6.5 lines `"zero point measured"`, `"zero point refused"`, `"zero point refresh failed"`, `"zero point check failed"`, the trigger, backfill and gate lines (`"zero point trigger panicked"`, `"zero point backfill …"`, `"gate zero points measured"`, `"gate: stale zero point selection failed"`, `"gate zero point measurement panicked"`, `"zero point not read back after the analysis"`) are gone with their code; `zp_matched` is gone; `zp_measured` and `pass` stay for the solve pass below. Final review (8c): `error!(frame_id, path, error, "frame measurement panicked")` and `error!(frame_id, path, error, "frame measurement panicked again without the zero point")` (`api::analysis`, a panic inside one frame's measurement: the batch goes on, the frame is stored with `internal` or fails), and `info!("auto-publish: the zero point pass after a solve batch is running; run held until it ends")` (`api::collab_autopublish`); all fields are already in the dictionary.
- **The pass after a solve batch (plan Task 5c)**: `api::analysis::spawn_solve_zero_point_pass` (thread `zero-point-solve-pass`, one at a time, frames asked for meanwhile queue and are taken before it ends) runs `solve_zero_point_pass` inside the `zero_point_solve_pass` span (`catalog`) and ends with `info!(frames, zp_measured, duration_ms, "zero point solve pass done")`; a frame whose file is offline or unreadable is `debug!(frame_id, path, error, "zero point not measured: the file cannot be read")` and the pass says ONE `warn!(pass = "solve", frames, zp_unreadable, zp_failed, error, "zero point: frames could not be measured and were skipped")`; a write that lost to a re-analysis or a new solve is `debug!(frame_id, "zero point superseded")`. Round failures are `warn!(error, "zero point solve pass failed")` / `"zero point solve pass panicked"` / `"zero point solve pass thread did not start"`. Query it with `list_operations(kind = "zero_point_solve_pass")`.
- **Registration seed refusal (Task RL, R4-33 (3))**: `stacking::register::frame` (`register_detected`) logs `warn!(path, seed = "wcs", coverage, cells, pairs, reason, "plate-solve seed refused; quad seed tried")` when a leading plate-solve seed's map is refused or a hint is rejected at the confirmation radius (`coverage`/`cells` only for a coverage refusal, `pairs` always), before the quad seed's turn and whether or not it then carries the frame, and `warn!(path, error, "plate-solve seed retry failed; quad verdict stands")` when the plate-solve retry after a failed quad seed fails too. Each line precedes its frame's `"frame registration failed"` / `"frame registered"` line and carries the same `path`, so a refusal joins to its frame by `path` under the fan-out. `align` logs nothing: `align_traced` returns the refusal in a `SeedTrail`. `seed`, `cells`, `pairs` are dictionary extensions in the logging spec; `path`, `coverage`, `reason`, `error` are existing names.
- **MCP server (plan Task 5)**: every `mcp::tools::<name>` fn wears `#[tracing::instrument(skip_all, fields(tool = "<name>"), err)]`, so a question that fails (a malformed date, an unknown file, the catalog not open yet) is one `error`-level event under a span carrying `tool`, then the same sentence goes to the assistant as an error result. `McpHost::on_catalog_open` logs `info!(path, "mcp reader opened")`, or `error!(error, path, "mcp reader could not open the catalog")` when the read-only connection cannot open. `tool` is a dictionary extension in the logging spec; `path` and `error` are existing names. Query with `athenaeum-logs` `query_logs(contains="tool")`. Reference: `docs/mcp/README.md`.
- **MCP bridge (plan Task 7)**: `athenaeum-mcp` is a separate program an assistant starts, and its stdout is the MCP protocol, so its `tracing` goes to **stderr only** (the client keeps it; `ATHENAEUM_MCP_LOG` sets the filter, `info` by default). One new field name, `build` (`athenaeum` / `athenaeum-dev`), in the logging spec; it reuses `state` (`not_running` / `off` / `starting` / `token_rejected` / `outdated` / `wrong_build`), `reason`, `error`, `path`, `tool`. The key (the `token` file's content) is never logged. Reference: `docs/mcp/README.md`.
- **Detection rescue (one-yardstick port, Task 4; spec `2026-12-10-one-yardstick-port-design.md` §4.2)**: rustafits' `star_measure::seeds::rescue` (target `astroimage::star_measure::seeds::rescue`) logs one `debug!(structure, rescued, withdrawn, fragments, kept_dropped, "own-scale rescue of structure seeds")` per detection run, the counts of what the own-scale rescue did to the seeds the knot tests called structure: `structure` the seeds called structure, `rescued` those re-found at their own scale and kept, `withdrawn` the rescues withdrawn because they landed on a compact source the record kept, `fragments` the structure seeds left out as fragments of a rescued seed, `kept_dropped` the seeds the record kept and the rescue dropped as fragments. All five are new dictionary extensions: they are owed to the logging spec's "Unified event schema" section (`docs/superpowers/specs/2026-07-03-logging-overhaul-design.md`), which this documentation pass does not edit (controller, 2026-12-13, SPEC7). The OSC native event mask beside it (`seeds::osc_plane`, Task 3) logs `debug!(width, height, pretest, events, duration_ms, "detection native event mask built")` and, when a colour has no readable sky, `warn!(width, height, "native event mask: no readable sky on a colour; no events")`; the mono mask (`seeds::event_mask`, Task 2) logs the same debug fields under "detection event mask built". `pretest` and `events` are new extensions with the five above; `duration_ms` is canonical, and `width` and `height` are already logged by `star_measure::green` (above).
