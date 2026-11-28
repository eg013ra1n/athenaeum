---
name: starloom-release
description: Cut a starloom release (the stacking kernel submodule at starloom/, its own repo github.com/eg013ra1n/starloom) and bump it in Athenaeum — changelog, version, tag, the release workflow, the tripwire and lab checkpoint before the bump merges, Dependabot bump PRs. Use when the owner says "release starloom", "bump starloom", or a starloom bump PR arrives.
---

# Starloom release

Starloom is a git submodule at `starloom/`, developed in place: `cargo check --workspace` sees a change at once. Its
own repository is `https://github.com/eg013ra1n/starloom` (GitHub only, no GitLab mirror), and it is published on
crates.io (since 0.3.0). It names rustafits and solvemyastro by crates.io version; Athenaeum's root `Cargo.toml`
patches both back to the workspace submodules (`[patch.crates-io]`), so a change there needs no starloom release. Spec: `docs/superpowers/specs/2026-11-22-starloom-extraction-design.md` (SL-14, SL-18); plan
`docs/superpowers/plans/2026-11-23-starloom-p3.md`.

## A change in starloom

1. In `starloom/`, compare `main` with `origin/main` first (the submodule sits in detached HEAD; a stale local `main`
   silently moves the tree back), then branch from `origin/main`.
2. A change that moves a stage's output bits bumps that stage's version and records its golden row in the same commit
   (`tests/stage_goldens.rs`, `cargo test --features cli --test stage_goldens -- --nocapture`, copy the printed
   literal; the `cli` feature also computes the `pipeline` row). Rows are recorded at opt-level 2 only (the dev
   profile; never from an opt-level 0 build). A platform's rows come from its own CI log, never from another machine
   (the `Stage golden rows of this platform` step): the x86_64 Linux and Windows rows are copied from CI, never
   computed by hand. A change that moves no number says so in its commit message.
   CI's Windows job builds with the release binary's `RUSTFLAGS` (the hybrid CRT: `+crt-static` with
   `/NODEFAULTLIB:libucrt.lib /DEFAULTLIB:ucrt.lib`, so the Visual C++ runtime is linked in and the Universal CRT
   comes from Windows). `ci.yml` and `release.yml` change together. A fully static CRT moves libm rounding, and the
   Windows rows with it.
3. Merge into starloom `main` with a merge commit (`--no-ff`), never a squash: Athenaeum pins `main` commits only, and
   a squash leaves a pinned SHA unreachable.

## The release

1. `CHANGELOG.md`: a `## [X.Y.Z] — YYYY-MM-DD` section, dated the tag's day, that covers EVERY commit since the last
   tag (`git log vLAST..main --oneline`). The release workflow takes the notes from it and fails without it.
2. `Cargo.toml` `version = "X.Y.Z"`; `Cargo.lock` follows (`cargo metadata --format-version 1 >/dev/null`, inside a
   standalone clone, not the workspace). Commit `release: vX.Y.Z` on `main`.
3. **The mirror's guard (P2-R16).** `pipeline` hand-copies private `run/` logic, so nothing ties it to Athenaeum at
   compile time: on any starloom release, and on any Athenaeum change that touches `run/` or `pipeline/`, re-run
   `athenaeum-lab/harness/acceptance/starloom/p2-chain.sh` (the chain compare, a mono group and an OSC group; usage in
   its header and `README.md` there; build the CLI in the workspace with `cargo build --release -p starloom --features
   cli`) and read its verdict: every stage equal. A difference outside the divergences in starloom's README ("Where it
   differs from Athenaeum") is a STOP, never a tolerance. Only the owner waives it for a release (0.3.0: waived, as
   `run/` had changed in a test file only).
4. Push `main` (or merge the release PR on GitHub with a merge commit), then wait for CI green on `main`:
   - Linux: every layer, `cli` included;
   - macOS and Windows: `--features cli`;
   - `publish-dry-run`: `cargo publish --dry-run --locked`, a real gate.
5. `git tag vX.Y.Z` on that commit (lightweight, like rustafits), push it. The tag must equal the `Cargo.toml`
   version (the workflow checks).
6. The Release workflow (`.github/workflows/release.yml`) runs on the tag. Nothing is done by hand after it.
   1. `create-release`: the tag equals the `Cargo.toml` version, the tagged commit is on `origin/main`, and a draft
      release is made with the changelog section.
   2. `build-binaries`, three targets: `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu` (Ubuntu 22.04, the glibc
      floor) and `x86_64-pc-windows-msvc` (the hybrid CRT). Each built binary's `--version` must equal the tag.
   3. `upload-assets`: an archive and a `.sha256` per target; an existing asset is never overwritten.
   4. `publish-crates-io`: `cargo publish --locked` with the repo secret `CARGO_TOKEN` (the token is in 1Password); a
      version already on crates.io is skipped.
   5. `publish-release`: the draft is published.

   Prebuilt binaries replace P2-R4 (owner, 2026-11-28).
7. Verify by fact:
   - `gh run list -R eg013ra1n/starloom --workflow Release -L 1`: green.
   - `gh release view vX.Y.Z -R eg013ra1n/starloom`: not a draft, the changelog section, six assets.
   - crates.io: `max_version` is X.Y.Z (`https://crates.io/api/v1/crates/starloom`).
   - `cargo install starloom --version X.Y.Z --features cli --locked --root <scratch>`, with `CARGO_TARGET_DIR` set to
     a registered target, prints `starloom X.Y.Z`.
   - The Windows `starloom.exe` imports no `VCRUNTIME*` or `MSVCP*` DLL. Read the PE import table: only
     `api-ms-win-crt-*`, `kernel32`, `ntdll` and `bcryptprimitives` are expected.
8. The owner's word is needed for pushes to starloom `main` and tags, as for rustafits.

## The bump in Athenaeum

1. Release starloom BEFORE the superproject, and push the pin before the superproject merges: a pin on no remote
   breaks every fresh recursive clone.
2. A bump names a starloom `v*` tag. Dependabot (`.github/dependabot.yml`, `gitsubmodule`, `allow: starloom`)
   proposes the branch head: a PR whose SHA is not a tag waits or is closed.
3. Regenerate and commit Athenaeum's `Cargo.lock` with the bump (`cargo metadata --format-version 1 >/dev/null`). CI's
   "One copy of rustafits and solvemyastro" step fails when a `[patch]` stopped applying (for example a starloom that
   needs a rustafits the submodule no longer satisfies).
4. starloom names solvemyastro (and rustafits) by crates.io version; Athenaeum's `[patch.crates-io]` hides it, and
   starloom's own CI checks it. A starloom that needs a newer solvemyastro waits for that version on crates.io, then
   moves both: the version there and the solvemyastro submodule here.
5. Before the owner merges (SL-14): the tripwire `cargo test -p athenaeum-core --test starloom_versions`, a green
   `test/<name>` pipeline on GitLab (Athenaeum's tests run on our runners; GitHub runs nothing for Athenaeum by itself,
   so a Dependabot bump PR carries no check), and the lab checkpoint on real data (the measurement doctrine: a numeric
   change is judged on a whole group at master level). Starloom's own CI on GitHub is unchanged.
6. Merge a bump PR locally and push to `all` (GitLab and GitHub keep the same SHAs; GitHub closes the PR as merged).
   Commit message: `chore: bump starloom submodule to vX.Y.Z`.
7. `rust-toolchain.toml` exists in both repositories with the same channel; change them together.
