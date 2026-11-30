# Perseus crate split — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task, under the `lean-execution` skill (it overrides subagent-driven-development where they conflict). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move the code Athenaeum and Perseus share into three layered workspace crates so Perseus depends on no part of `athenaeum-core`.

**Architecture:** `athenaeum-fits` (header reader), `athenaeum-net` (iroh node, wire, package format, hub client, pairing) and `athenaeum-transfer` (send engine, history store, retention) are cut out of `athenaeum-core` by `git mv`; core depends on them and re-exports every moved item at its old path, so no host code changes. Each crate's file set is first made self-contained inside core (cycles broken in place), then moved; every task leaves the workspace green.

**Tech Stack:** Rust 2021 workspace, Cargo features, iroh 1.2 / iroh-blobs 0.103, rusqlite 0.40, ts-rs 12, tracing.

**Spec:** `docs/superpowers/specs/2026-11-30-perseus-crate-split-design.md` (owner-approved 2026-11-30). Read it before any task; its "What moves where" tables are the file-level map this plan executes.

## Global Constraints

- No behaviour change: no wire byte, no event name or payload, no catalog row, no Perseus page. Only the `target` of log lines from moved code changes.
- Wire golden tests move unchanged; any edit to golden data fails the cycle.
- Generated TypeScript is byte-identical (`cargo test -p athenaeum-core --test ts_contract`).
- Moves are `git mv` plus path edits. A moved file keeps ≥ 90 % rename similarity unless the spec splits it (`sync/store.rs`, `sync/status.rs`, `sync/responder.rs`, `header_fallbacks/mod.rs`, `fits_parser/mod.rs`, `models.rs`, `collab/serve.rs`, `collab/live/meter.rs`, `collab/storage/sweep.rs`, `logging/expected_gc_exit.rs`, `duplicates/mod.rs`, `sync/receiver.rs`, `sync/mod.rs`).
- Core re-exports every moved public item at its old path (`crate::sync::engine::…`, `athenaeum_core::sharing::…` keep resolving). Hosts (`athenaeum-tauri`, `athenaeum-web`) get no source edits.
- External crate versions in the new manifests equal core's pins exactly (`iroh = "=1.2.0"`, `iroh-blobs = "=0.103.0"`, `iroh-tickets = "=1.0.0"`, `rusqlite = "0.40"`, `reqwest 0.13` with core's exact feature list, `ts-rs = "12"` with `["chrono-impl", "no-serde-warnings"]`, …). `Cargo.lock` gains no second version of any crate.
- New crates: `version = "0.7.2"`, `edition = "2021"`, `license = "Apache-2.0"`, `publish = false`; each gets `[profile.dev.package.<name>] opt-level = 2` in the workspace `Cargo.toml` (moved code ran at core's opt-level 2 in `tauri dev`).
- Features: `athenaeum-fits`: `ts`. `athenaeum-net`: `collab`, `keychain`, `ts`, `test-support`. `athenaeum-transfer`: `ts`, `test-support` (= `athenaeum-net/test-support`). None in `default`. Core enables `athenaeum-fits/ts`, `athenaeum-net/{collab,keychain,ts}`, `athenaeum-transfer/ts`; core's `test-support` adds `athenaeum-net/test-support` and `athenaeum-transfer/test-support`.
- ts-rs derives in moved code become `#[cfg_attr(feature = "ts", derive(ts_rs::TS))]` (and `#[cfg_attr(feature = "ts", ts(...))]` for `#[ts]` attributes), as starloom does (`starloom/src/calibration_library/params.rs:20`).
- Logging: `tracing` only, messages and fields unchanged. Every category in `crates/athenaeum-core/src/logging/config.rs` that names a moved module lists the new spelling beside the old one ("both spellings ride the switch", `config.rs:42`).
- Every test passes on macOS, Linux and Windows; no bare path compared with log text; test file names use letters, digits, `_` and `-` only.
- Work happens in a worktree at `.claude/worktrees/perseus-crate-split` on branch `refactor/perseus-crate-split`, registered in `~/.athenaeum-acc/REGISTRY.tsv`; cargo runs with `CARGO_TARGET_DIR=/Volumes/BigMac/Users/astrobureau/Documents/Projects/athenaeum/target-agent`. The ledger lives in the main checkout at `.superpowers/sdd/2026-11-30-perseus-crate-split/` (git-ignored). `<base>` below is the commit the worktree is cut from (recorded in the ledger). One implementer at a time (16 GB Mac). The worktree is removed with `git worktree remove --force` only; never `git submodule deinit` inside it.
- Every crate-creating task (1, 3, 6) also updates `docker/Dockerfile`: the manifest `COPY`, the stub `src/lib.rs` in the dependency-cache `RUN`, the source `COPY`, and the `touch` line, exactly as `crates/athenaeum-core` has them there.
- Log targets: moved code's events are targeted by their new module path — `athenaeum_net::sharing::…`, `athenaeum_net::package::…`, `athenaeum_net::account::…`, `athenaeum_net::pairing`, `athenaeum_fits::…`, and (flat layout) `athenaeum_transfer::engine`, `athenaeum_transfer::store`, … (no `::sync::`). Tests that filter captured events by target prefix move to the new prefix (sites named in Tasks 3 and 6).
- Commits carry the session's attribution trailers; the author stays `eg013ra1n`. Nothing is pushed without the owner's word.

## Review Focus

1. **A crate that compiles only inside the workspace.** Feature unification lets core switch on `collab`/`keychain`/`ts`, so a missing `cfg` or dependency hides until a crate is built alone. Every task that creates or changes a crate runs `cargo check -p <crate>` alone with no features, and Perseus alone in both packaged variants.
2. **`tauri dev` slows down.** A new crate without its `opt-level = 2` profile entry builds at opt-level 0 in dev. Task 1, 3 and 6 each check their entry.
3. **The Settings log switch misses moved code.** A category that names `athenaeum_core::sharing::iroh` stops covering events now targeted `athenaeum_net::sharing::iroh`. Task 3 and 6 extend the existing coverage test so every moved spelling has its new one beside it.
4. **A silent logic edit inside a "move".** Task 9 reports rename similarity for every moved file; any file below 90 % that the Global Constraints do not list as split is a finding.
5. **Events the frontend listens to.** The engine's progress events must keep their names and payloads. Task 6 pins the emitted event names of one send in a test if `engine_tests.rs` does not already.

---

### Task 0: Worktree, ledger, baseline

**Files:**
- Create: `.superpowers/sdd/2026-11-30-perseus-crate-split/progress.md` (git-ignored ledger), `.superpowers/sdd/2026-11-30-perseus-crate-split/baseline.md`
- Modify: `~/.athenaeum-acc/REGISTRY.tsv` (one row)

- [ ] **Step 1: Check the open branches**

Run: `for b in fix/xisf-escapes open-sources; do echo "== $b"; git diff --name-only main...$b -- crates/athenaeum-core/src/{sharing,package,account,sync,fits_parser,header_fallbacks,coordinates,collab,events.rs,models.rs,duplicates} crates/perseus docker/Dockerfile; done`
Expected: the list of overlapping files per branch, written to the ledger. An overlap is reported to the controller before Step 2 (merge order is the owner's call).

- [ ] **Step 2: Create the worktree from `main` (which carries this plan) and init submodules**

Run: `git worktree add .claude/worktrees/perseus-crate-split -b refactor/perseus-crate-split main && git -C .claude/worktrees/perseus-crate-split submodule update --init`
Expected: worktree on the new branch; `rustafits`, `starloom`, `solvemyastro` checked out; `<base>` = that commit, written to the ledger.

- [ ] **Step 3: Register it**

Append: `~/Documents/Projects/athenaeum/.claude/worktrees/perseus-crate-split	job	claude	2026-11-30	<planned end + 7 d>	Perseus crate split worktree (plan 2026-11-30-perseus-crate-split)`

- [ ] **Step 4: Record the baseline in `baseline.md`**

Run (in the worktree, with the target dir above):
- `cargo test --workspace --no-fail-fast 2>&1 | tail -40` → pass/fail per binary; any failure is a pre-existing failure to carry, named in the ledger.
- `cargo test --workspace -- --list 2>/dev/null | grep -cE ': test$'` and the same per package (`-p athenaeum-core`, `-p perseus`, `-p athenaeum-web`, `-p athenaeum-tauri`) → test counts.
- `cargo tree -p perseus -e normal --features tray --prefix none | sort -u | wc -l` and `cargo tree -p perseus -e normal --no-default-features --features preview --prefix none | sort -u | wc -l` → crate counts.
- `cargo build --release -p perseus --no-default-features --features preview && stat -f%z $CARGO_TARGET_DIR/release/perseus` → headless binary size.
- `cargo tree -d --workspace --target all --prefix none > .superpowers/sdd/2026-11-30-perseus-crate-split/dupes-before.txt` → duplicate-version list.

Expected: `baseline.md` holds these numbers; the ledger names `<base>`.

---

### Task 1: `athenaeum-fits`

**Files:**
- Create: `crates/athenaeum-fits/Cargo.toml`, `crates/athenaeum-fits/src/lib.rs`, `crates/athenaeum-fits/src/models.rs`
- Move (`git mv`) into `crates/athenaeum-fits/src/`: `fits_parser/{mod,fits_header_reader,header_keys,stored_header,parity_tests}.rs`, `header_fallbacks/{mod,resolve}.rs`, `coordinates/` (all from `crates/athenaeum-core/src/`)
- Create in core: new `crates/athenaeum-core/src/fits_parser/mod.rs` (shim), new `crates/athenaeum-core/src/header_fallbacks/mod.rs` (shim + storage), `crates/athenaeum-core/src/fits_parser/zip_parity_tests.rs` (core-side tests taken out of the moved `mod.rs`)
- Modify: `crates/athenaeum-core/src/models.rs` (`Frame`, `ImageType`, `FileFormat` leave), `crates/athenaeum-core/src/lib.rs`, `crates/athenaeum-core/Cargo.toml`, workspace `Cargo.toml`, `crates/athenaeum-core/src/logging/config.rs` (only if a category names a moved module)

**Interfaces:**
- Produces: `athenaeum_fits::fits_parser::{parse_fits_with_header, parse_xisf, extract_fits_header, extract_xisf_header, parse_date_obs, header_keys, stored_header, FitsHeader, …}` (every item that was `pub` stays `pub`; items core still reaches that were `pub(crate)`, e.g. `fits_header_reader`, `read_xisf_header`, become `pub` with `#[doc(hidden)]`); `athenaeum_fits::header_fallbacks::{HeaderField, FieldRule, HeaderFallbackConfig, FieldKind, RulesError, validate, fill_missing_defaults, clip_echo, resolve_all, resolve_field, resolve_keyword, same_value, FieldValue, ResolvedFields, …}`; `athenaeum_fits::coordinates::*`; `athenaeum_fits::models::{Frame, ImageType, FileFormat}` plus whatever those three need from `models.rs` (list them in the ledger).
- Core keeps at old paths: `athenaeum_core::fits_parser::*` (+ `calibrated_light`), `athenaeum_core::header_fallbacks::*` (+ `load`, `load_for_scan`, `store`, `apply`, `transfer`, `calibration`), `athenaeum_core::coordinates::*`, `athenaeum_core::models::{Frame, ImageType, FileFormat}`.

- [ ] **Step 1: Create the crate and move the files**

`Cargo.toml`: dependencies exactly as the moved imports demand (expected: `anyhow`, `chrono` with `serde`, `serde`, `serde_json`, `quick-xml = "0.41"`, `tracing`; `ts-rs` optional under `ts`); dev-dependencies as the moved tests demand (expected: `starloom` with `default-features = false` for `write_xisf_f32` / `Card`, `tempfile`). `lib.rs`: `pub mod coordinates; pub mod fits_parser; pub mod header_fallbacks; pub mod models;`. Inside moved files, `crate::…` paths keep working because the module names are kept; fix only what the compiler names.

- [ ] **Step 2: Split `header_fallbacks/mod.rs`**

`load`, `load_for_scan`, `store` and their tests (they use `rusqlite::Connection`, `crate::db::{get,set,delete}_setting`, `crate::settings::keys`) go back into the new core `header_fallbacks/mod.rs`, which starts with `pub use athenaeum_fits::header_fallbacks::*;` and keeps `pub mod apply; pub(crate) mod calibration; pub mod transfer;`. `athenaeum-fits` has no `rusqlite`.

- [ ] **Step 3: Split `fits_parser/mod.rs` tests**

Tests in the moved `mod.rs` that use `crate::archive::…`, `crate::zip_store::…` or `crate::fingerprint::…` (from line ~1535) move to `crates/athenaeum-core/src/fits_parser/zip_parity_tests.rs`, declared `#[cfg(test)] mod zip_parity_tests;` in the core shim, which also has `pub use athenaeum_fits::fits_parser::*; pub mod calibrated_light; pub use calibrated_light::{calibrated_light_identity, CalibratedIdentity, MasterRef};` (today's `fits_parser/mod.rs:14`).

- [ ] **Step 4: Move `Frame`, `ImageType`, `FileFormat` and gate their derives**

Into `athenaeum_fits::models`; core's `models.rs` gets `pub use athenaeum_fits::models::{FileFormat, Frame, ImageType};` (plus any helper type moved with them). ts derives → `cfg_attr(feature = "ts", …)`.

- [ ] **Step 5: Wire core and the workspace**

Core `Cargo.toml`: `athenaeum-fits = { path = "../athenaeum-fits", features = ["ts"] }`. Workspace: add `crates/athenaeum-fits` to `members` and `[profile.dev.package.athenaeum-fits] opt-level = 2`. Core `lib.rs`: drop `pub mod coordinates;` for `pub use athenaeum_fits::coordinates;`. `docker/Dockerfile`: the four `athenaeum-fits` lines (Global Constraints).

- [ ] **Step 6: Verify**

Run:
- `cargo check -p athenaeum-fits` and `cargo test -p athenaeum-fits` → PASS, with no features.
- `cargo tree -p athenaeum-fits -e normal --prefix none | grep -E '^(athenaeum-core|rusqlite|iroh|rustafits|starloom) '` → no output.
- `cargo test -p athenaeum-core` → PASS (counts: baseline core count minus the tests that moved to fits; the sum equals the baseline).
- `cargo test -p athenaeum-core --test ts_contract` and `--test rustafits_header` → PASS, `git status` shows no generated TS change.
- `cargo check -p athenaeum-core --no-default-features` and `cargo test -p perseus` → PASS.
- `grep -n 'athenaeum-fits' Cargo.toml` → member line and profile line present.

- [ ] **Step 7: Commit** — `refactor(fits): the catalog's header reader moves into athenaeum-fits; core re-exports it`

---

### Task 2: Close the `net` file set inside core

The set: `sharing/` (all), `package/` (all), `account/` (all), `sync/pairing.rs`. After this task no non-test line in the set names a core module outside the set.

**Files:**
- Create: `crates/athenaeum-core/src/sharing/dedup_responder.rs`, `crates/athenaeum-core/src/sharing/health.rs`, `crates/athenaeum-core/src/sharing/iroh/collab_serve.rs`, `crates/athenaeum-core/src/sharing/iroh/exchange_meter.rs`, `crates/athenaeum-core/src/sharing/iroh/gc_exit.rs`
- Modify: `sync/responder.rs`, `sync/status.rs`, `sync/mod.rs`, `collab/serve.rs`, `collab/live/meter.rs`, `collab/storage/sweep.rs`, `settings` (the two collab constants), `logging/expected_gc_exit.rs`, `sharing/mod.rs`, `sharing/types.rs`, `sharing/iroh/{mod,node}.rs`, `sharing/loopback.rs`

**Interfaces:**
- Produces (all re-exported at their old paths):
  - `crate::sharing::dedup_responder::DedupResponder` (+ every type its signature names that is not already in the set); `crate::sync::DedupResponder` re-exports it. `CatalogDedupResponder` stays in `sync/responder.rs`.
  - `crate::sharing::health::TransportHealth` (+ `impl`); `crate::sync::status::TransportHealth` re-exports it. If its definition names `diagnostics::ConnectClass`, `sync/diagnostics.rs` moves to `crate::sharing::diagnostics` in this task and `crate::sync::diagnostics` re-exports it; otherwise diagnostics waits for Task 5. Record the outcome in the ledger.
  - `crate::sharing::types::{node_id_hex, node_id_from_hex}`; `crate::sync::{node_id_hex, node_id_from_hex}` re-export them.
  - `crate::sharing::iroh::collab_serve::{ServeOracle, ServeRecord, decide, Stamp}` and the two constants the node reads: `settings::defaults::COLLAB_MAX_UPLOAD_STREAMS` (the `"8"` default, `settings/mod.rs:138`, read at `node.rs:922`) and `settings::COLLAB_UPLOAD_STREAMS_RANGE`; `crate::collab::serve`, `crate::collab::storage::sweep::Stamp` and those two settings paths re-export them. The settings *key* `settings::keys::COLLAB_MAX_UPLOAD_STREAMS` (`:408`) stays in core.
  - `crate::sharing::iroh::exchange_meter::{ExchangeMeter, FlowDirection, device_id_of, …}` (the public surface of `collab/live/meter.rs`); `crate::collab::live::meter` re-exports it.
  - `crate::sharing::iroh::gc_exit::{expect_blob_gc_exit(), pending_blob_gc_exits() -> &'static AtomicUsize}`: the `PENDING` counter and the announcing function (with its `tracing::debug!("blob store gc closing")`) move here; `logging/expected_gc_exit.rs` keeps the `Layer` and builds `ExpectedGcExit { pending: pending_blob_gc_exits() }`.

- [ ] **Step 1: Write the closure check (the task's failing test)**

Save as `.superpowers/sdd/2026-11-30-perseus-crate-split/check_net_set.sh`:
`grep -rnE 'crate::(api|db|collab|sync|settings|logging|events|duplicates|models|fits_writer|fits_parser|scanner|services|archive)\b' crates/athenaeum-core/src/{sharing,package,account} crates/athenaeum-core/src/sync/pairing.rs | grep -vE ':\s*(//|///|//!)' | grep -vE '/(tests|wire_golden_tests)\.rs:'` plus `grep -nE '\bsuper::' crates/athenaeum-core/src/sync/pairing.rs`.

- [ ] **Step 2: Run it**

Expected: lines in `node.rs`, `mod.rs`, `loopback.rs` (collab, logging, settings, sync) — the list in the spec.

- [ ] **Step 3: Make the moves listed under Interfaces**

Test modules inside the set that use `crate::api::collab_live::test_support` or `crate::db::collab_frames` (`sharing/iroh/tests.rs` collab section, `collab_pool.rs`'s test module) stay as they are in this task; Task 3 relocates them.

- [ ] **Step 4: Run the closure check again**

Expected: exactly these residual lines, each fixed later: `sharing/iroh/node.rs` `crate::sync::pairing::peer_addr_with_relays` (rewritten to `crate::pairing::` in Task 3), `sharing/iroh/collab_pool.rs` `crate::api::collab_live::test_support` in its inline test module (relocated in Task 3), and `sync/pairing.rs`'s `use super::*` inside its own test module (stays: after the move `super` is `pairing`). Any other line is a miss to fix now.

- [ ] **Step 5: Verify** — `cargo test -p athenaeum-core` and `cargo test -p perseus` → PASS, counts unchanged from the end of Task 1; `cargo check -p athenaeum-core --no-default-features` → PASS.

- [ ] **Step 6: Commit** — `refactor(sync): the transport file set stops reaching into collab, settings, logging and sync`

---

### Task 3: `athenaeum-net` (collab still compiled unconditionally)

**Files:**
- Create: `crates/athenaeum-net/Cargo.toml`, `crates/athenaeum-net/src/lib.rs`, `crates/athenaeum-core/src/collab/transport_tests.rs`
- Move (`git mv`) from `crates/athenaeum-core/src/` into `crates/athenaeum-net/src/`: `sharing/`, `package/`, `account/`, `sync/pairing.rs` → `pairing.rs`
- Modify: core `lib.rs`, core `sync/mod.rs`, core `Cargo.toml`, workspace `Cargo.toml`, `crates/athenaeum-core/src/logging/config.rs` (+ its coverage test)

**Interfaces:**
- Produces: `athenaeum_net::{sharing, package, account, pairing}` with the module trees unchanged; `athenaeum_net::sharing::iroh::{loopback items, IrohTransport, random_secret, BlobStore}` behind `test-support`.
- Core: `lib.rs` replaces `pub mod sharing; pub mod package; pub mod account;` with `pub use athenaeum_net::{account, package, sharing};`; `sync/mod.rs` has `pub use athenaeum_net::pairing;` and its existing `pub use pairing::{…}` lines keep working.

- [ ] **Step 1: Create the crate and move the files**

`Cargo.toml` dependencies exactly as the moved imports demand, at core's versions and features (expected: `iroh`, `iroh-blobs`, `iroh-tickets`, `n0-future`, `fd-lock`, `ed25519-dalek = "3.0.0"`, `postcard` with `use-std`, `async-trait`, `tokio` with core's feature list, `tokio-util`, `reqwest` with core's feature list, `serde`, `serde_json`, `anyhow`, `tracing`, `base64`, `hostname`, `reflink-copy`, `blake3`, `xxhash-rust` with `xxh3`, `uuid`, `chrono`; `libc` under `cfg(unix)`; `keyring` under `cfg(any(target_os = "macos", target_os = "windows"))` as core has it today; `ts-rs` optional). Dev-dependencies as the moved tests demand (expected: `tempfile`, `starloom` base and `athenaeum-fits` for `package/tests.rs`'s FITS fixtures and `Frame`). Rewrite `crate::sync::pairing::` in `node.rs` to `crate::pairing::`.

- [ ] **Step 2: Fix visibility and gates across the new boundary**

Every `pub(crate)` item in the moved files that core uses becomes `pub` with `#[doc(hidden)]`. Test-only accessors (`collab_gc_for_test`, `collab_stream_gauge_for_test`, `resolve_served_hash_for_test`, …) go behind `#[cfg(any(test, feature = "test-support"))]`. `sharing/iroh/mod.rs:90` `#[cfg(any(test, all(feature = "render", feature = "solver")))] pub(crate) mod assign;` becomes an unconditional `pub mod assign;` (Task 4 gates it on `collab`): net has no `render`/`solver`, and core's `api/collab_live/test_support.rs:459` and `api/collab_v3_live_e2e_tests.rs:35` need it. List every visibility and gate change in the ledger.

- [ ] **Step 3: Relocate the collab-dependent tests**

The test blocks gated on core's `render`/`solver` or using `api::collab_live::test_support` / `db::collab_frames` — `collab_pool.rs:523` (its inline test module) and `sharing/iroh/tests.rs:4268` onward — move to `crates/athenaeum-core/src/collab/transport_tests.rs` (`#[cfg(all(test, feature = "render", feature = "solver"))]` where they carried that gate, `#[cfg(test)]` otherwise), reaching net through its public and `test-support` surface. Same test names. Left in net they would compile out and never run.

- [ ] **Step 3b: Move the log-target filters**

`sharing/iroh/node.rs:5842` and `sharing/iroh/tests.rs:1120` filter captured events with `starts_with("athenaeum_core::sharing")`; change both to `"athenaeum_net::sharing"`. Without this, "event present" tests fail and "event absent" tests pass vacuously.

- [ ] **Step 4: Wire core, the workspace and logging**

Core: `athenaeum-net = { path = "../athenaeum-net", features = ["ts"] }`, `test-support = ["starloom/test-support", "athenaeum-net/test-support"]`. Workspace: member + `[profile.dev.package.athenaeum-net] opt-level = 2`. `docker/Dockerfile`: the four `athenaeum-net` lines. `logging/config.rs`: today the only moved spelling in `MODULE_TARGETS` is `athenaeum_core::sharing::iroh` (`config.rs:80`); add `athenaeum_net::sharing::iroh` beside it, and extend `transport_module_covers_every_quieted_target` (or add `moved_targets_have_both_spellings`) so it fails when an `athenaeum_core::sharing…`, `…::package…`, `…::account…` or `…::sync::pairing` entry has no `athenaeum_net::` partner.

- [ ] **Step 5: Verify**

Run:
- `cargo check -p athenaeum-net` (no features) and `cargo test -p athenaeum-net --features test-support` → PASS.
- `cargo tree -p athenaeum-net -e normal --prefix none | grep -E '^(athenaeum-core|rusqlite|rmcp|ts-rs|zip|trash|r2d2|starloom|rustafits) '` → no output.
- Before the commit, with everything staged: `git diff --cached -M90% --name-status HEAD -- crates/athenaeum-core/src/sharing/wire_golden_tests.rs crates/athenaeum-net/src/sharing/wire_golden_tests.rs` → one `R` line (`R100`, or `R09x` whose `git diff --cached -M HEAD -- <both paths>` touches only `use` lines, never a golden byte literal).
- `cargo test -p athenaeum-core` (incl. `ts_contract`, the logging coverage test) and `cargo test -p perseus` → PASS; the sum of core + net + fits test counts equals the Task 1 end count.
- `cargo check -p athenaeum-core --no-default-features` → PASS.

- [ ] **Step 6: Commit** — `refactor(net): the iroh node, wire, package format, hub client and pairing move into athenaeum-net`

---

### Task 4: `collab` and `keychain` features in `athenaeum-net`

**Files:**
- Modify: `crates/athenaeum-net/Cargo.toml`, `crates/athenaeum-net/src/sharing/iroh/{mod,node,blobs,assign,collab_pool,collab_serve,exchange_meter}.rs`, `crates/athenaeum-net/src/account/token_store.rs`, `crates/athenaeum-core/Cargo.toml`
- Test: `crates/athenaeum-net/src/sharing/iroh/tests.rs`

**Interfaces:**
- Produces: `athenaeum-net` features `collab = []`, `keychain = ["dep:keyring"]` (keyring stays target-scoped to macOS/Windows and becomes `optional = true`). Without `collab`: no `assign`, `collab_pool`, `collab_serve`, `exchange_meter` modules, no `COLLAB_BLOBS_ALPN` router branch, no collab fields or methods on `SharedIrohNode` (the list in the spec: `set_collab_serve_oracle`, `replace_collab_serve_oracle_if`, `collab_serve_oracle`, `set_collab_upload_limit`, `collab_streams_in_use`, `exchange_meter`, `close_collab_connections_not_admitted`, `collab_store`, `collab_owned_data_path`, `set_collab_root`, `collab_mount_signal`, `collab_mounted`, `collab_tagged_hashes`, `collab_blob_health`, `collab_store_dir`, and the test accessors). Without `keychain`: `TokenStore` keeps its file path only; `TokenStore::file_only` exists either way.
- Core: `athenaeum-net = { …, features = ["collab", "keychain", "ts"] }`.

- [ ] **Step 1: Write the failing check** — `cargo check -p athenaeum-net` with no features must compile and `cargo tree -p athenaeum-net -e normal --prefix none | grep -E '^keyring '` must print nothing on macOS. Run both. Expected now: compile succeeds but keyring is present (FAIL on the tree check).

- [ ] **Step 2: Gate `keychain`.** `cfg(all(feature = "keychain", any(target_os = "macos", target_os = "windows")))` on the keychain path; the file fallback otherwise, exactly as the Linux build behaves today. Add `pub const KEYCHAIN_COMPILED: bool = cfg!(all(feature = "keychain", any(target_os = "macos", target_os = "windows")));` in `athenaeum_net::account::token_store`, and a core test `desktop_builds_keep_the_os_keychain` asserting it is `true` under `cfg(any(target_os = "macos", target_os = "windows"))` — so a core manifest that drops the feature fails instead of silently moving the desktop's hub token into a file.

- [ ] **Step 3: Gate `collab`.** Module declarations, the router branch, struct fields, their initialisers and the methods above get `#[cfg(feature = "collab")]`. Collab tests in `sharing/iroh/tests.rs` get the same gate.

- [ ] **Step 4: Verify**

Run:
- `cargo check -p athenaeum-net`, `cargo check -p athenaeum-net --features collab`, `cargo check -p athenaeum-net --features keychain` → PASS.
- `cargo test -p athenaeum-net --features test-support` and `--features test-support,collab` → PASS; the second count equals Task 3's.
- `cargo tree -p athenaeum-net -e normal --prefix none | grep -E '^keyring '` → no output.
- `cargo test -p athenaeum-core` and `cargo test -p perseus` → PASS, counts as at Task 3 end (+1 for `desktop_builds_keep_the_os_keychain`).

If gating `node.rs` needs more than declarations, fields, initialisers, methods and the router branch (for example restructuring a method body shared by personal and collab paths), STOP and report: the spec's fallback (collab compiled unconditionally) needs the owner's yes.

- [ ] **Step 5: Commit** — `refactor(net): collab transport and the OS keychain are features of athenaeum-net`

---

### Task 5: Close the `transfer` file set inside core

The set: `sync/{engine,engine_tests,store,models,retention,retention_tests,cleanup_coord}.rs`, `events.rs`, `sync/diagnostics.rs` (unless it went to net in Task 2), plus the files created below. After this task no non-test line in the set names a core module outside the set and outside `sharing`/`package`/`account`/`pairing`.

**Files:**
- Create: `crates/athenaeum-core/src/sync/progress_events.rs`, `crates/athenaeum-core/src/sync/catalog_store.rs`, `crates/athenaeum-core/src/sync/content_hash.rs`, `crates/athenaeum-core/src/sync/display_state.rs`
- Modify: `sync/receiver.rs`, `sync/status.rs`, `sync/store.rs`, `sync/mod.rs`, `duplicates/mod.rs`

**Interfaces:**
- Produces (old paths re-export):
  - `crate::sync::progress_events::{SyncProgressEvent, SyncFileProgressEvent, SyncFinishedEvent}` (moved from `receiver.rs`, serde attributes unchanged).
  - `crate::sync::models::TransferFileCounts` (moved from `status.rs`), `now_iso` and `SLOW_STORE_WRITE_MS` (moved from `sync/mod.rs`; the constant becomes `pub` + `#[doc(hidden)]`; `sync/mod.rs` re-exports both). The engine's `super::node_id_hex` (6 uses) points at `crate::sharing::types::node_id_hex` (moved in Task 2).
  - `crate::sync::display_state::outbound_display_state` and whatever it needs from `status.rs`.
  - `crate::sync::content_hash::compute_xxhash(path: &Path) -> Result<String>` (moved verbatim from `duplicates/mod.rs:15`); `crate::duplicates::compute_xxhash` re-exports it.
  - `crate::sync::catalog_store::CatalogSyncStore` (struct, inherent impl, `impl SyncStore for CatalogSyncStore`, its tests); `sync/store.rs` keeps DDL, migrations, shared SQL helpers, the `SyncStore` trait and `StandaloneSyncStore`, and `crate::sync::store::CatalogSyncStore` still resolves (re-export from the core side; Task 6 moves that line into the core shim).
  - `crate::events::{ProgressEmitter, emit_event, NullEmitter}` unchanged (the whole 23-line `events.rs` moves in Task 6).

- [ ] **Step 1: Write the closure check** — as Task 2 Step 1, over the set: `grep -rnE 'crate::(api|db|collab|settings|logging|duplicates|models|fits_writer|fits_parser|scanner|services|archive|calibration|analysis)\b|crate::sync::(receiver|ingest|responder|dedup|refusal|sender|status|catalog_store|SLOW_STORE_WRITE_MS|now_iso|node_id_hex)\b|super::(receiver|ingest|responder|dedup|refusal|sender|status|catalog_store|SLOW_STORE_WRITE_MS|now_iso|node_id_hex)\b|CatalogSyncStore'`, excluding comment lines.

- [ ] **Step 2: Run it** — Expected: the engine's `receiver`, `status`, `duplicates`, `node_id_hex`, `now_iso` lines; `store.rs`'s `status::TransferFileCounts`, `SLOW_STORE_WRITE_MS` and `CatalogSyncStore` lines (struct, impls, tests at ~4263/4305/4346); `engine_tests.rs:38` (`super::sender::{StartedSender, SyncSenderRuntime}`, used ~4921-4928) and `:3157` (`super::store::CatalogSyncStore::open`).

- [ ] **Step 3: Make the moves listed under Interfaces.**

- [ ] **Step 3b: Take the straddling tests out of the set**

Tests in `engine_tests.rs` that use the sender runtime or `CatalogSyncStore`, and the `CatalogSyncStore` tests in `store.rs`'s test module, move to core: `crates/athenaeum-core/src/sync/sender_tests.rs` (`#[cfg(test)] mod sender_tests;` in `sync/mod.rs`) and the test module of `sync/catalog_store.rs`. The private helpers they call (`spawn_receiver`, `wait_until`, `state_of`, the store fixtures) are copied locally into those modules, as `ingest_tests.rs:2320` already does; the originals stay with the tests left in the set. Same test names; list every moved test in the ledger.

- [ ] **Step 4: Pin the engine's event names (Review Focus 5)** — if no test in `engine_tests.rs` asserts the event names one successful send emits through a recording `ProgressEmitter`, add `engine_emits_the_same_event_names`: one send over the loopback, assert the exact ordered set of distinct names equals the literals `emit_event` is called with in `engine.rs` today (read them with `grep -n 'emit_event(' crates/athenaeum-core/src/sync/engine.rs`).

- [ ] **Step 5: Run the closure check again** — no output.

- [ ] **Step 6: Verify** — `cargo test -p athenaeum-core` and `cargo test -p perseus` → PASS, counts = Task 4 end (+1 if Step 4 added a test); `cargo test -p athenaeum-core --test ts_contract` → no TS change.

- [ ] **Step 7: Commit** — `refactor(sync): the send engine, history store and retention stop reaching into the receiver and the catalog`

---

### Task 6: `athenaeum-transfer`

**Files:**
- Create: `crates/athenaeum-transfer/Cargo.toml`, `crates/athenaeum-transfer/src/lib.rs`
- Move (`git mv`) from `crates/athenaeum-core/src/` into `crates/athenaeum-transfer/src/` (flat, so `super::x` keeps resolving): `sync/{engine,engine_tests,store,models,retention,retention_tests,cleanup_coord,progress_events,content_hash,display_state}.rs`, `sync/diagnostics.rs` (if still in core), `events.rs`
- Create in core: new `crates/athenaeum-core/src/sync/store.rs` shim (`pub use athenaeum_transfer::store::*; pub use super::catalog_store::CatalogSyncStore;`)
- Modify: core `sync/mod.rs`, `sync/status.rs`, `lib.rs`, `duplicates/mod.rs`, core `Cargo.toml`, workspace `Cargo.toml`, `logging/config.rs`

**Interfaces:**
- Produces: `athenaeum_transfer::{engine, store, models, retention, cleanup_coord, progress_events, content_hash, display_state, diagnostics?, events}` and the re-exports `sync/mod.rs` already declares (`SyncEngine`, `SyncEngineHandle`, `SyncStore`, `StandaloneSyncStore`, `OutboundRow`, `OutboundState`, `HistoryQuery`, `Direction`, `RetentionPolicy`, `evaluate_and_apply`, `SharedPackageCleanup`, `PackageCleanupSink`, `CANCELLED_BY_RECEIVER_DETAIL`, `AddrRefresher`, `disk_usage_pct`, …) re-declared at `athenaeum_transfer`'s root.
- Core: `sync/mod.rs` replaces each moved `pub mod x;` with `pub use athenaeum_transfer::x;`; `lib.rs`'s `pub mod events;` becomes `pub use athenaeum_transfer::events;`; `duplicates` re-exports `athenaeum_transfer::content_hash::compute_xxhash`.

- [ ] **Step 1: Create the crate and move the files**

`Cargo.toml`: `athenaeum-net = { path = "../athenaeum-net" }` (no features) and the external dependencies the moved imports demand, at core's versions (expected: `rusqlite = { version = "0.40", features = ["bundled"] }`, `tokio`, `serde`, `serde_json`, `anyhow`, `chrono`, `uuid`, `tracing`, `xxhash-rust`, `async-trait`; `libc` under `cfg(unix)` for the retention probe; `ts-rs` optional). `[dev-dependencies]`: `athenaeum-net = { path = "../athenaeum-net", features = ["test-support"] }` plus what the moved tests demand (expected: `tempfile`), so `cargo test -p athenaeum-transfer` works without workspace feature unification. Features: `ts = ["dep:ts-rs", "athenaeum-net/ts"]`, `test-support = ["athenaeum-net/test-support"]`. Inside moved files: `crate::sharing|package|account` → `athenaeum_net::…`, `crate::sync::pairing` → `athenaeum_net::pairing`, `crate::sync::x` → `crate::x`. `sync/engine_tests.rs:1978` filters captured events with `"athenaeum_core::sync"`; change it to `"athenaeum_transfer"` (flat layout: the engine's target is `athenaeum_transfer::engine`).

- [ ] **Step 2: Wire core, the workspace and logging**

Core: `athenaeum-transfer = { path = "../athenaeum-transfer", features = ["ts"] }`; `test-support` adds `athenaeum-transfer/test-support`. Workspace: member + `[profile.dev.package.athenaeum-transfer] opt-level = 2`. `docker/Dockerfile`: the four `athenaeum-transfer` lines. `logging/config.rs`: today no category names a moved `athenaeum_core::sync::…` or `athenaeum_core::events` path, so nothing changes there; confirm with `grep -n 'athenaeum_core::\(sync\|events\)' crates/athenaeum-core/src/logging/config.rs` and record the result.

- [ ] **Step 3: Verify**

Run:
- `cargo check -p athenaeum-transfer` (no features) and `cargo test -p athenaeum-transfer` → PASS.
- `cargo tree -p athenaeum-transfer -e normal --prefix none | grep -E '^(athenaeum-core|rmcp|ts-rs|zip|trash|r2d2|starloom|rustafits|keyring) '` → no output.
- `cargo test -p athenaeum-core` (incl. `ts_contract`, logging coverage) and `cargo test -p perseus` → PASS; core + fits + net + transfer counts sum to the Task 5 end count.
- `cargo check -p athenaeum-core --no-default-features` → PASS.

- [ ] **Step 4: Commit** — `refactor(transfer): the send engine, history store and retention move into athenaeum-transfer`

---

### Task 7: Perseus off `athenaeum-core`

**Files:**
- Modify: `crates/perseus/Cargo.toml`, every `crates/perseus/src/**/*.rs` and `crates/perseus/tests/e2e_loopback.rs` that names `athenaeum_core`, `crates/perseus/src/lib.rs`
- Create: `crates/perseus/src/fixture_cards.rs`, `.gitlab/ci/scripts/check_perseus_tree.sh`
- Modify: `.gitlab-ci.yml` (`check:headless-core` job script)

**Interfaces:**
- Consumes: Tasks 1, 3, 4, 6 public paths. Import map: `athenaeum_core::{sharing, package, account}` → `athenaeum_net::…`; `athenaeum_core::sync::pairing` → `athenaeum_net::pairing`; `athenaeum_core::sync::{node_id_hex, node_id_from_hex}` → `athenaeum_net::sharing::types::…`; every other `athenaeum_core::sync::…` and `athenaeum_core::events` → `athenaeum_transfer::…`; `athenaeum_core::{fits_parser, header_fallbacks, models::Frame}` → `athenaeum_fits::…`. Doc comments that name `athenaeum_core::…` paths are updated to the new ones (or to "the app" where they describe app behaviour).
- Produces: `crates/perseus/src/fixture_cards.rs::light_fixture_cards(...) -> Vec<starloom::fits_writer::Card>` (signature taken from what the fixture call sites pass to `HeaderBuilder` today) giving the same cards `HeaderBuilder::new(FrameKind::Light)…` produced for them. The file names no `crate::` item, so both the unit tests (`#[cfg(test)] #[path = "fixture_cards.rs"] mod fixture_cards;` in `lib.rs`, or included from `test_support.rs`) and `tests/e2e_loopback.rs` (`#[path = "../src/fixture_cards.rs"] mod fixture_cards;`) compile it; starloom stays a dev-dependency.

- [ ] **Step 1: Write the guard (the task's failing test)**

`check_perseus_tree.sh`: for each of `--features tray` and `--no-default-features --features preview`, always with `--target all` (keyring is target-scoped to macOS/Windows and invisible to a Linux host otherwise): fail if `cargo tree -p perseus -e normal --target all --prefix none <flags>` has a line matching `^(athenaeum-core|rmcp|ts-rs|zip|trash|r2d2|keyring|starloom) v`, or `cargo tree -p perseus -e normal,dev --target all --prefix none <flags>` has one matching `^athenaeum-core v`; print the offending lines. The same script also fails if a shipped graph carries a test-only feature: for perseus (both variants), `athenaeum-web` and `athenaeum-tauri`, `cargo tree -p <pkg> <flags> -e normal,build,features --target all -i athenaeum-net` and `… -i athenaeum-transfer` contain no `test-support` (Task 3 review: net's `test-support` switches fs blob stores to no-GC-unless-armed). Add `- bash .gitlab/ci/scripts/check_perseus_tree.sh` to `check:headless-core`'s `script` (that job runs on `main` and tags, not on `test/*` / `wintest/*`, `.gitlab-ci.yml:185-187`; Task 9 runs it locally).

- [ ] **Step 2: Run it** — Expected: FAIL naming `athenaeum-core` (and others).

- [ ] **Step 3: Switch the manifest** — `[dependencies]`: drop `athenaeum-core`; add `athenaeum-fits`, `athenaeum-net`, `athenaeum-transfer` (path deps, no features). `[dev-dependencies]`: drop `athenaeum-core`; add `athenaeum-net` and `athenaeum-transfer` with `features = ["test-support"]`, `starloom = { path = "../../starloom", default-features = false }`. Update the manifest comments that explain the old core dependency.

- [ ] **Step 4: Switch imports and fixtures** — the import map above; the ~22 fixture call sites (`run.rs`, `batcher.rs`, `web.rs`, `preview.rs`, `tests/e2e_loopback.rs`) call `light_fixture_cards` + starloom's `write_fits_f32`.

- [ ] **Step 5: Verify**

Run:
- `bash .gitlab/ci/scripts/check_perseus_tree.sh` → PASS; then once with `tokio` added to the forbidden list by hand → FAIL naming `tokio` (proves the guard bites); revert.
- `cargo test -p perseus` and `cargo test -p perseus --no-default-features --features preview` → PASS; count equals the baseline Perseus count.
- `cargo build --release -p perseus --features tray` and `cargo build --release -p perseus --no-default-features --features preview` → build.
- `cargo test --workspace` → PASS.

- [ ] **Step 6: Commit** — `refactor(perseus): Perseus builds on athenaeum-fits, -net and -transfer, without athenaeum-core`

---

### Task 8: Docs, log tools, measurements

**Files:**
- Modify: `CLAUDE.md` (workspace layout: the three crates; module map: where `sharing`, `package`, `account`, `sync` engine/store, `fits_parser`, `header_fallbacks`, `events` now live; the Transfers rule line), `docs/transfers/README.md` (crate map; module paths; rewrite the "Transports" paragraph at line 24 for `athenaeum-net`'s `test-support`), `docs/catalog/README.md` (header reader lives in `athenaeum-fits`), `docs/logging/README.md` and `.claude/skills/bug-triage/` (an old → new target table: `athenaeum_core::sharing::…` → `athenaeum_net::sharing::…`, `…::package` / `…::account` → `athenaeum_net::…`, `athenaeum_core::sync::pairing` → `athenaeum_net::pairing`, `athenaeum_core::sync::{engine,store,retention,…}` → `athenaeum_transfer::{engine,store,retention,…}`, `athenaeum_core::{fits_parser,header_fallbacks}` → `athenaeum_fits::…`; logs from older builds keep the old spelling, so a grep looks for both), the `log-mcp` docs that list target prefixes (find with `grep -rn 'athenaeum_core::' crates/log-mcp docs/logging`), `crates/perseus/README.md`, `crates/athenaeum-core/Cargo.toml` comments that justify a dependency by "Perseus needs it" on dependencies that moved
- Modify: `.superpowers/sdd/2026-11-30-perseus-crate-split/baseline.md` (after numbers)

- [ ] **Step 1: Update the docs above.** `CLAUDE.md` stays a map: one workspace bullet per crate, no history.
- [ ] **Step 2: Measure** — repeat Task 0 Step 3's tree counts and headless release binary size; write before/after.
- [ ] **Step 3: Verify** — `grep -rn 'athenaeum_core::sharing\|athenaeum_core::package\|athenaeum_core::account' CLAUDE.md docs/transfers docs/logging .claude/skills/bug-triage crates/perseus` → only lines that deliberately name both spellings.
- [ ] **Step 4: Commit** — `docs: the Perseus crate split — crate map, module paths, log target prefixes`

---

### Task 9: Final gate and handoff

- [ ] **Step 1: Full suite** — `cargo test --workspace --no-fail-fast` → PASS except the baseline's pre-existing failures; `cargo test --workspace -- --list 2>/dev/null | grep -cE ': test$'` = baseline count + tests deliberately added (each named).
- [ ] **Step 2: Builds alone** — `cargo check -p athenaeum-fits`, `-p athenaeum-net`, `-p athenaeum-transfer` (no features), `cargo check -p athenaeum-core --no-default-features`, `bash .gitlab/ci/scripts/check_perseus_tree.sh` → PASS.
- [ ] **Step 2b: One version per crate** — `cargo tree -d --workspace --target all --prefix none | diff .superpowers/sdd/2026-11-30-perseus-crate-split/dupes-before.txt -` → no new line; `git diff <base> -- Cargo.lock` → only the three new packages and dependency-list edits, no new version of an existing crate.
- [ ] **Step 2c: Docker** — `docker build -f docker/Dockerfile .` if Docker runs on this machine; otherwise record it as owed and ask the owner for a `test/perseus-crate-split` push (the image builds on the Linux runner).
- [ ] **Step 3: Rename report (Review Focus 4)** — `git diff --find-renames=90% --name-status <base> HEAD | grep -vE '^R(09[0-9]|100)'` → only the split files listed in Global Constraints, new files and edited files; any other moved file is a finding to fix.
- [ ] **Step 4: arm64** — run `crates/perseus/packaging/linux/build_arm64.sh` where it is meant to run (read the script for its host requirements; if it needs the Linux runner, record it as owed and ask the owner for a `test/perseus-crate-split` push).
- [ ] **Step 5: Live smoke** — dev Athenaeum (`npm run tauri dev` from the worktree) and the worktree's Perseus with a dev-ticket config, capture folder under `~/.athenaeum-acc/perseus-split-smoke/` (registered) holding 3 real lights from the testdata corpus: the frames land, appear in the catalog with their header fields, and Perseus's page shows them delivered. If it cannot be driven from this session, add it to `docs/superpowers/open-items.md` as an owed owner smoke with these steps.
- [ ] **Step 6: Whole-branch review** on the most capable model against the spec and this plan; fix findings; re-run Steps 1–3.
- [ ] **Step 7: Windows** — ask the owner for the `wintest/perseus-crate-split` push; record the result.
- [ ] **Step 8: Merge** — merge `refactor/perseus-crate-split` into local `main` with a merge commit once Steps 1–7 are green; push only on the owner's word. Remove the worktree (`git worktree remove --force`), its registry row and the smoke folder.
