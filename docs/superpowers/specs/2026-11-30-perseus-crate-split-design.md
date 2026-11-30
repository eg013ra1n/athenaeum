# Perseus crate split — design

Date: 2026-11-30. Status: draft for the owner's review.

## Intent

Perseus is the agent on the capture rig. Today it is a crate in the workspace (`crates/perseus/`, ~33 k lines) that
depends on all of `athenaeum-core` with `default-features = false`. That switch removes only rustafits and the solver,
so Perseus compiles `api` (110 k lines), `collab`, `mcp`/rmcp, `db`, the scanner, the archive, ts-rs, keyring, trash
and zip: about 415 crates in its tree, on every target including the Raspberry Pi. Since August almost every Perseus
commit has been a release bump or an adjustment to a core change.

The owner wants the code that both Athenaeum and Perseus need moved into separate crates, so that Perseus sees only
what it uses, is simpler to maintain, and has room for the work planned around it.

**What Perseus is and will be (owner, 2026-11-30).** A sender of frames from the rig. At most it grows into: several
ways to deploy it, tunnels, and forwarding web traffic from the rig into Athenaeum (for example to drive NINA or other
capture tools). All three are future tasks, not this cycle. Perseus never becomes a receiver, a catalog, an analysis
or a stacking host.

## Goals

- Three new workspace crates, layered: `athenaeum-net`, `athenaeum-transfer`, `athenaeum-fits` (working names).
- Perseus depends on these three crates and on no part of `athenaeum-core`, in normal and dev dependencies.
- `athenaeum-core` depends on the three crates and re-exports their items at the old paths, so code in the Tauri and
  web hosts and in core's other modules keeps its paths.
- The cycles between sync, sharing, collab, account and the app layer are broken, so each crate has one direction of
  dependency: `fits` (no Athenaeum deps) · `net` → nothing Athenaeum · `transfer` → `net` · core → all three ·
  Perseus → all three.

## Non-goals

- No behaviour change anywhere: no wire byte, no event payload, no catalog row, no Perseus page changes. The one
  visible difference allowed is the `target` of log lines from moved code (see "Logging targets").
- No change to Perseus's own code beyond its imports and test fixtures (its HTTP API, `web.rs`, the batcher, the
  watcher stay as they are).
- No tunnel, no deployment work, no protocol mount point for new protocols (see "Calls made in this design").
- No unification of the two FITS header readers (core's and rustafits' `astroimage::header`): a later cycle.
- No fix for the three copies of a frame on a Perseus rig during a transfer (source, package copy, blob store copy
  under `ImportMode::Copy`). Noted for a later cycle; the split must not make it harder.
- No separate repository, no crates.io publication, no independent Perseus version.

## Anti-goals

- A wire change. The control protocol and its golden bytes are frozen; an old Perseus and a new Athenaeum (and the
  reverse) must keep talking. Any edit to a golden file fails the cycle.
- A big-bang move. Every step leaves the workspace compiling with its tests green.
- A second copy of any moved code. Code moves (`git mv` where a file moves whole); core re-exports, never duplicates.

## Constraints

- One version per shared external crate across the workspace (`Cargo.lock` unifies; the new crates pin the versions
  core pins today: `iroh =1.2.0`, `iroh-blobs =0.103.0`, `iroh-tickets =1.0.0`, `rusqlite 0.40`, …).
- The TypeScript contract (`crates/athenaeum-core/tests/ts_contract.rs`) generates byte-identical output.
- `check:headless-core` (core with `--no-default-features`, no native tools) stays green: `athenaeum-mcp` still
  builds core that way.
- Every test passes on macOS, Linux and Windows (path spelling, no bare path vs log text).
- The dev Mac runs one implementer at a time (16 GB); cargo targets are the three named in `CLAUDE.md`.
- Logging rules hold: `tracing` only, stable messages, snake_case fields; no new `println!`.

## Approaches considered

| Approach | Trade-off | Verdict |
| ---- | ---- | ---- |
| 1. Two crates: `link` (network + sending + history) and `fits` | One boundary; tunnel and NINA forwarding would later live in the same crate as the send engine, so network edits rebuild and retest sending | Not picked |
| **2. Three layered crates: `net` / `transfer` / `fits`, in this workspace** | One more boundary than 1 (`transfer` sees only `net`); the untangling work is the same; a future tunnel crate sits on `net` and never touches sending; smallest tree for deployment | **Picked by the owner, 2026-11-30** |
| 3. As 2, in a separate repository (submodule, own releases) | Pointer bumps, two lock files, wire compatibility checked across repositories; only worth it if Perseus needs its own release rhythm; reachable from 2 later without rework | Not now |
| Cargo features inside core | Cycles stay, `cfg` spreads through core, every core change still rebuilds Perseus | Dropped |

FITS header reading (owner, 2026-11-30, option A): core's reader moves into `athenaeum-fits` unchanged; rustafits keeps
its port (`astroimage::header`, ruling P2-R1); `crates/athenaeum-core/tests/rustafits_header.rs` keeps holding the
two together.

## Crate map

```
athenaeum-fits      FITS/XISF header → Frame by the catalog's rules (defaults + caller-given config)
athenaeum-net       iroh node, wire types + control protocol (golden tests), package format, blob store,
                    upload pacer, device key, hub client + token store, pairing / address reporting / relay refresh
                    features: collab (off), keychain (off), ts (off), test-support (off)
athenaeum-transfer  send engine, SyncStore trait + StandaloneSyncStore + shared sync SQL,
                    retention, outbound models, cleanup coordination           → net
                    features: ts (off), test-support (off; enables net/test-support)
──────────
perseus             fits + net + transfer   (+ rustafits for preview, as today)
athenaeum-core      fits + net[collab, keychain, ts] + transfer[ts]
                    + receiver, ingest, CatalogSyncStore, CatalogDedupResponder, sender runtime,
                      status display, api::sync, collab logic, header-rule storage and Apply
```

## What moves where

Paths are relative to `crates/athenaeum-core/src/`. "Split" means the file's contents go to two places.

### `athenaeum-fits`

| From | To | Notes |
| ---- | ---- | ---- |
| `fits_parser/mod.rs`, `fits_header_reader.rs`, `header_keys.rs`, `stored_header.rs`, `parity_tests.rs` | fits | The pure reader. Its tests that build zips or compare fingerprints (`archive::zip_writer`, `fingerprint`) stay in core as core tests. |
| `fits_parser/calibrated_light.rs` | stays in core | Depends on `calibration_library::light_headers`; export concern. |
| `header_fallbacks/mod.rs` | split | Rule types (`HeaderField`, `FieldRule`, `HeaderFallbackConfig`, defaults, `validate`, …) → fits. `load` / `load_for_scan` / `store` (settings table) → core. |
| `header_fallbacks/resolve.rs` | fits | |
| `header_fallbacks/apply.rs`, `calibration.rs`, `transfer.rs` | stay in core | Catalog Apply, calibration rescans, Settings import/export of rules. |
| `coordinates/` | fits | Pure RA/Dec parsing and normalisation. |
| `models.rs`: `Frame`, `ImageType`, `FileFormat` (and what they need) | fits | Core's `models` re-exports them. `ts_rs::TS` derives go behind fits' `ts` feature (starloom's `ts` feature is the precedent). |

### `athenaeum-net`

| From | To | Notes |
| ---- | ---- | ---- |
| `sharing/mod.rs`, `sharing/types.rs`, `sharing/wire_golden_tests.rs`, `sharing/tests.rs` | net | `SharingTransport`, `ImportProgressSink`, wire types, goldens. |
| `package/` (all of it) | net | The package format is part of the protocol: the node reads manifests when it imports a fetched collection (`sharing/iroh/blobs.rs:28`, `node.rs`), the loopback reads them, and the writer names wire types (`PackageAnnounce`, `PackageId`). In `transfer` it would make a cycle; split across the two it would be one 1.1 k-line module in two places. |
| `sharing/iroh/{node,mod,proto,blobs,pacer,telemetry}.rs` | net | The node. Collab parts behind the `collab` feature (below). |
| `sharing/iroh/{assign,collab_pool}.rs` | net, feature `collab` | The live collab fetch engine and connection pool. |
| `sharing/iroh/tests.rs` | split | Transport tests → net. Tests that use `api::collab_live::test_support` or `db::collab_frames` stay in core. |
| `sharing/loopback.rs`, legacy `IrohTransport` | net, feature `test-support` | As today behind core's `test-support`. |
| `account/` | net | Hub client, device key and lock, naming, token store. The OS keychain path behind feature `keychain`; `TokenStore::file_only` always. |
| `sync/pairing.rs` | net | Peer addresses, endpoint address reporter, relay resolution. |
| `sync/status.rs`: `TransportHealth` (and `diagnostics::ConnectClass` if it needs it) | net | The display derivation (`outbound_display_state`, …) does not move here. |
| `sync/responder.rs`: the `DedupResponder` trait and the types its signature names | net | `CatalogDedupResponder` stays in core. |
| `collab/serve.rs`: `ServeOracle`, `ServeRecord`, `decide` | net, feature `collab` | Core's `collab::serve` re-exports. |
| `collab/live/meter.rs`: `ExchangeMeter` | net, feature `collab` | Core re-exports. |
| `collab/storage/sweep.rs`: `Stamp` only | net, feature `collab` | The sweep stays in core. |
| `settings` constants the node reads (`COLLAB_MAX_UPLOAD_STREAMS`, `COLLAB_UPLOAD_STREAMS_RANGE`) | net, feature `collab` | Core's settings re-export them. |
| `logging::expect_blob_gc_exit` call in the node | inverted | Net must not call core's logging: the counter and `expect_blob_gc_exit` move into net, core's `ExpectedGcExit` layer reads net's counter. What the layer swallows does not change; its `blob store gc closing` debug line takes the new target like every moved event. |

### `athenaeum-transfer`

| From | To | Notes |
| ---- | ---- | ---- |
| `sync/engine.rs`, `sync/engine_tests.rs` | transfer | Event names and JSON payloads unchanged (the frontend listens to them). Engine tests that use the app's sender runtime or `CatalogSyncStore` stay in core. |
| `events.rs` (`ProgressEmitter`, `emit_event`, `NullEmitter`; 23 lines) | transfer | Moves whole; core re-exports it as `crate::events`, so every emitter in the app and the engine share one trait and payloads stay identical by construction (plan review, 2026-11-30: replaces an adapter between two traits). |
| `sync/store.rs` | split | DDL, column migrations, shared SQL helpers, the `SyncStore` trait and `StandaloneSyncStore` → transfer. `CatalogSyncStore` (its `db::find_files_by_content_hashes` / `db::bank_strong_hash` calls) → core. If a trait method names a catalog type, that method leaves the trait for `CatalogSyncStore`, or the type moves down. |
| `sync/models.rs` | transfer | Outbound and history rows. |
| `sync/retention.rs`, `sync/retention_tests.rs`, `sync/cleanup_coord.rs` | transfer | |
| `sync/status.rs`: what the engine uses (`outbound_display_state`, …) | transfer | The rest of the status module stays in core. |
| `sync/diagnostics.rs` | transfer (or net, if `TransportHealth` needs it) | |
| `duplicates::compute_xxhash` | transfer | The sampling content hash (`files.content_hash`). Byte-identical; core's `duplicates` re-exports. |

### Stays in `athenaeum-core`

`sync/receiver.rs`, `sync/ingest.rs` (+ tests), `sync/responder.rs` (`CatalogDedupResponder`), `sync/dedup.rs`,
`sync/refusal.rs`, `sync/sender.rs` (the app's sender runtime), the rest of `sync/status.rs`, `CatalogSyncStore`,
`api/sync.rs`, `api/sync_prepare.rs`, `api/frame_set_send.rs`, all of `collab/` except the three items above, header
rule storage and Apply, `calibrated_light`.

Core's `sync`, `sharing`, `package`, `account`, `fits_parser`, `header_fallbacks`, `coordinates` and `models` modules
keep their names and re-export the moved items, so `crate::sync::engine::…` and `athenaeum_core::sync::…` still
resolve.

## Perseus after the split

- `[dependencies]`: `athenaeum-net`, `athenaeum-transfer`, `athenaeum-fits` (no features beyond defaults), plus what
  it has today (rustafits for `preview`, axum, notify, …). No `athenaeum-core`.
- `[dev-dependencies]`: the three crates with `test-support`, and `starloom` (base layer) for its FITS writer. No
  `athenaeum-core`. The ~22 fixture call sites that write FITS files through core's `fits_writer::keywords::
  HeaderBuilder` / `write_fits_f32` (`run.rs`, `batcher.rs`, `web.rs`, `preview.rs`, `tests/e2e_loopback.rs`) write
  their cards through starloom's writer directly (`HeaderBuilder` is core's, built on starloom). No new FITS writer.
- Imports change from `athenaeum_core::…` to the new crates. Nothing else in Perseus changes.
- `perseus.db` and its tables are unchanged; `StandaloneSyncStore` moves as is.

## Guards

- New CI check (in the job that already runs the headless guard), for the desktop (`--features tray`) and headless
  (`--no-default-features --features preview`) builds: `cargo tree -p perseus -e normal` lists no `athenaeum-core`,
  `rmcp`, `ts-rs`, `zip`, `trash`, `r2d2`, `keyring` or `starloom`; `cargo tree -p perseus -e normal,dev` lists no
  `athenaeum-core`.
- `check:headless-core` stays as is.
- The wire golden tests move with `athenaeum-net` and pass with their golden data untouched.
- Generated TypeScript is byte-identical (`ts_contract.rs`).

## Logging targets

About 365 `tracing` call sites and `#[tracing::instrument]` attributes move. Their default target changes from
`athenaeum_core::sharing::…`, `athenaeum_core::sync::…`, `athenaeum_core::fits_parser::…` (and the other moved paths) to
`athenaeum_net::…`, `athenaeum_transfer::…`, `athenaeum_fits::…`. The new targets are accepted, as with starloom
(`logging/config.rs:42`: "both spellings ride the switch"):

- The Settings "transport" log switch (`logging/config.rs`, today `athenaeum_core::sharing::iroh`) and any other
  category naming a moved module lists both spellings; `transport_module_covers_every_quieted_target` and its
  siblings are updated to hold that.
- Messages and fields do not change; only the target's crate prefix does.
- `docs/logging/README.md`, the `log-mcp` query notes and the `bug-triage` skill learn the new prefixes, so a query or
  a grep over a user's log by target finds both old and new builds.

Pinning `target: "athenaeum_core::…"` on every moved call site was considered and dropped: large, error-prone, and it
would make the new crates lie about where an event comes from.

## Docs to update

`docs/logging/README.md`, `.claude/skills/bug-triage/` (log targets, see above), `CLAUDE.md` (workspace layout,
module map, the Transfers line: paths changed), `docs/transfers/README.md` (module
paths, the crate map, the `test-support` paragraph), `docs/catalog/README.md` (where the header reader lives),
`crates/perseus/README.md` and the comments in `crates/perseus/Cargo.toml` (its dependencies),
`crates/athenaeum-core/Cargo.toml` comments that say "Perseus needs it" on dependencies that move.

## Acceptance

1. `cargo tree` guards above pass for both Perseus builds.
2. `cargo test --workspace` green on macOS; total test count equal before and after (tests move, none dropped; any
   test split in two is listed in the handoff).
3. Wire goldens and the TS contract pass with no change to their data.
4. `cargo build -p perseus --release --features tray` and `--no-default-features --features preview` build; the
   arm64 Linux script (`packaging/linux/build_arm64.sh`) builds.
5. A Windows run on a `wintest/<name>` branch is green (pushed on the owner's word).
6. Smoke: a dev Perseus sends a small set of real frames to the dev Athenaeum over iroh; the frames land and are
   catalogued as before; Perseus's page shows them delivered.
7. Informational in the handoff: Perseus's crate count and release binary size before and after.

## Calls made in this design (for the owner to check)

1. **Crate names** `athenaeum-net`, `athenaeum-transfer`, `athenaeum-fits` are working names; renaming is cheap until
   the plan is written.
2. **Collab stays inside `athenaeum-net` behind a `collab` feature (off by default, core turns it on)** instead of
   moving onto a general "mount a protocol from outside" point this cycle. Why: the node carries collab deeply
   (`node.rs` ~270 references, the 3.8 k-line live fetch engine, the pool, the store slot, the serve check); taking it
   out of the node is a large job with risk to collab in production, and a feature gives Perseus the same result: it
   compiles none of it. The general mount point gets designed in the tunnel cycle, when it has a real user. This
   changes what I said in the conversation ("collab becomes a plug-in protocol"). If gating `node.rs` proves too
   invasive, the fallback (collab transport compiled into net unconditionally) needs the owner's yes.
3. **OS keychain behind a `keychain` feature in net** (Perseus already stores its token in a file).
4. **"Remove the excess from its API"** read as the Rust surface Perseus sees; Perseus's own HTTP API (26 routes)
   is unchanged.
5. **No `athenaeum-core` in Perseus's dev-dependencies either**, so a core change cannot break Perseus's tests.
6. The new crates take the workspace's version (0.7.2), `publish = false`, licence Apache-2.0 like core.
7. **The package format goes into `athenaeum-net`, not `transfer`** (found by the builder check: the node reads
   manifests, so `package` in `transfer` would be a cycle). A future tunnel crate on `net` carries this 1.1 k-line
   format; that is accepted.
8. **Log lines from moved code get new targets** (`athenaeum_net::…`, …); the Settings switch and the log tools learn
   both spellings, as with starloom.
9. **starloom may appear in Perseus's dev-dependencies** (its FITS writer for test fixtures), never in its normal
   ones; `athenaeum-core` appears in neither.
10. **The app-wide `ProgressEmitter` trait lives in `athenaeum-transfer`** (`events.rs` moves whole; core re-exports
    it), instead of a second sink trait plus an adapter. One trait, identical payloads, no glue code; the cost is that
    the scanner's and the archive's progress trait is defined in a crate named "transfer".

## Left to the builder

- The order of the moves (a sensible one: fits first, then break the cycles in place inside core, then move net, then
  transfer, then switch Perseus, then guards and docs), as long as every step is green.
- Where `diagnostics::ConnectClass` lands.
- Which `models.rs` items beyond `Frame`, `ImageType`, `FileFormat` must move with them.
- How tests that straddle a boundary are split.
- Coordination with open branches that touch `sync/`, `sharing/` or `collab/` (today: `fix/xisf-escapes`,
  `open-sources`; check before starting).

## As built (2026-11-30)

What differs from the tables above. The approved sections are left as written.

| Item | As built |
| ---- | ---- |
| `ServeDecision`, `MTIME_TOLERANCE_SECS` | Moved to `athenaeum-net` with `decide` and `Stamp`: `decide` returns the first and `Stamp::matches` reads the second. |
| `diagnostics` (and `ConnectClass`) | Went to `athenaeum-transfer`: `TransportHealth` does not name `ConnectClass`, so net does not need it. |
| Tests that straddle a boundary | Engine-driven transport tests and engine/store tests that need the catalog stay in core: `sync/transport_engine_tests.rs`, `sync/sender_tests.rs`, the `catalog_store.rs` tests and `collab/transport_tests.rs`. |
| `test_gc` (blob stores never collect unless armed) | Runs under `cfg(any(test, feature = "test-support"))`. No shipped graph can enable `test-support`; `check_perseus_tree.sh` is the tripwire. |
| `iroh` in `athenaeum-transfer` | Depends on `iroh =1.2.0` directly (`AddrRefresher` names `EndpointAddr`), the same pin as net. |
| `HistoryRow` doc links | Its two intra-doc links stay verbatim, under an `allow(rustdoc::broken_intra_doc_links)`: ts-rs copies them into `models.ts`. Turning them into code spans is deferred (open-items). |
| `regex-syntax`, `flate2` | Perseus re-declares `regex-syntax` (the `unicode` umbrella, i.e. its default features, not `unicode-perl`) and `flate2` (`zlib-rs`) in its own manifest, to keep what it used to get through core; the guard checks both. |
| `athenaeum/collab-blobs/1` ALPN | Without `collab` the Perseus node no longer registers it (`sharing/iroh/mod.rs` ~630-634, `node.rs` ~1329), so a peer dialling that ALPN fails the handshake instead of being accepted and closed with `collab store not mounted`. No Athenaeum peer dials a Perseus on that ALPN. |
| `unseed_project` | Stays ungated by the `collab` feature. |
| Version files | The three new crates track the release version: `scripts/release/bump.sh` and `check_versions.sh` list ten files now (was seven), and the fixture tree of `run_tests.sh` has the three crates. |
