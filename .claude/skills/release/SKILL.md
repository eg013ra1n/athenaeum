---
name: release
description: Cut an Athenaeum release (stable or beta) — notes, version bump, the green-check rule, tag, the pipeline's gate/publish/verify/announce stages and what to do when one goes red. Use when the owner says "release", "cut vX.Y.Z", "tag", or asks what the pipeline is doing.
---

# Release

One procedure for every Athenaeum release. The tag pipeline does the publishing,
the docs site and the announcements; this skill's job is to hand it a commit
that can be released and to read its verdicts.

## Before you start

- You are in the main checkout on `main`, clean, and `main` == `origin/main` on
  both remotes (`git fetch all && git status -sb`). A worktree session cannot
  release — see memory `reference_worktree_session_release`.
- The commit you will tag has a green `test/<version>` pipeline on GitLab:
  `test:linux` on the Linux VM and `test:windows` on EVO-X2, the tests of
  `.github/workflows/ci.yml` on our own runners (GitHub runs nothing by
  itself since 2026-11-23). Both test runners are online: GitLab runner
  `ubuntu24-linux` (tags `linux`, `linux-test`) and EVO-X2 (`windows-test`,
  `windows-release`). The tag pipeline runs both tests again and `deploy`
  needs them, with `check:headless-core`. A push to `main` alone is tested by
  nothing: a change pushed without a `test/*` branch is untested until the
  next `test/*` run or tag.
- Keep the dev Mac idle while `build:macos` and `build:perseus:macos` run — the
  macOS runner is this machine and a saturated box times the job out.
- `root/artfrom-space` `main` must carry the three `download.md` markers
  (`<!-- latest-build:start -->`, `<!-- latest-build:end -->`,
  `<!-- version-history:rows -->`) — `docs:publish` fails naming the missing
  one otherwise.
- The tag pattern `v*` must be a **Protected tag** in the GitLab project
  (Settings → Repository → Protected tags, Maintainers). The signing
  variables are Protected, and a Protected variable reaches only a
  protected ref's pipeline: without the rule every build job dies on
  "is the tag a Protected tag?" (v0.6.4's first attempt). A protected tag
  cannot be deleted by `git push :refs/tags/…` — use the API
  (`DELETE /projects/root%2Fathenaeum/repository/tags/<tag>` with the PAT).
- Four CI/CD variables the pipeline needs: `DOCS_REPO_TOKEN` (required:
  artfrom-space project access token, Maintainer, write_repository),
  `GITHUB_API_TOKEN` (unused since 2026-11-23, when the gate that polled
  GitHub went; the owner removes it when convenient), `SSH_KNOWN_HOSTS`
  (optional, MUST be the `[host]:40022` form that `ssh-keyscan -p 40022 <host>`
  prints, else `StrictHostKeyChecking=yes` refuses the upload), `RELEASE_ALLOW_AMD64_ONLY`
  (only while the arm64 Docker runner is down; unset afterwards).

## Procedure

1. **Notes.** Rewrite `RELEASE_NOTES.md` (fully replaced each release): an
   italic tagline line (`*Athenaeum vX.Y.Z: …*` — it becomes the blog excerpt,
   the Version History row and the chat teaser), then `## What's New` /
   `## Changes` / `## Bug Fixes` in user-facing English. This file IS the blog
   post: write it at that quality, there is no second text. The Telegram and
   Discord posts are short (owner, 2026-11-29): `release_teaser.sh` sends the
   tagline and the `### ` headings under What's New, with the links, so write
   those headings as the release's highlights.
2. **Bump.** `scripts/release/bump.sh X.Y.Z[-beta.N]` — rewrites the seven version
   files, refreshes `Cargo.lock`, asserts they agree.
3. **The release commit contains ONLY** `RELEASE_NOTES.md`, the seven version files
   and `Cargo.lock`. A code fix goes in its own commit BEFORE this one and gets
   its own green `test/*` pipeline first. `git status --short` must list exactly those
   nine paths. Commit: `chore(release): vX.Y.Z — <tagline without the product name>`.
4. **Test the commit, push main, tag.**
   `git push origin <sha>:refs/heads/test/vX.Y.Z` → wait for that pipeline
   (API `…/pipelines?ref=test/vX.Y.Z`; both jobs green; warm about 10 min
   Linux, 5 min Windows) → `git push all main` → `git tag vX.Y.Z && git push all vX.Y.Z`.
   A red test means fix-then-retag, never force. The tag pipeline runs the
   two tests again on the same commit; on the one Linux runner `test:linux`
   queues with the Linux release builds. Delete the `test/vX.Y.Z` branch
   after the release.
5. **Read the pipeline** (`http://192.168.31.208:9080/root/athenaeum/-/pipelines`, or
   the API with the PAT in `~/.config/athenaeum-ci/gitlab-pat`):
   - `gate` — `check:versions` (the only job in stage `gate`) red: a version file disagrees with the tag → fix,
     delete the tag on both remotes, retag.
   - `build` — three kinds of jobs run here. The seven platform-build jobs (`build:windows`,
     `build:linux`, `build:macos`, `build:perseus:*`) usually fail on runner problems (memory
     `reference_macos_runner_wedge` for Mac, `reference_linux_ci_runner` for Linux); a plain
     retry of the one job is the first move. `check:headless-core` red: a feature-gated compile
     break — a module reaching into `plate_solve`/`registration`/`catalog` without the matching
     `#[cfg]` (every `--workspace` command builds with `default = ["render", "solver"]`, so it
     compiles locally and fails only here and in Perseus jobs; this is exactly what happened to
     v0.5.5) → fix the code on `main`, get green, delete the tag on both remotes, retag; never
     retry the job. `test:linux` / `test:windows` red: read the failing test in the job log (both
     runners keep 64 MB of log, `output_limit`). A known flake (open-items "Known flaky test") →
     retry that one job, which re-creates the downstream jobs it held. A real failure → fix on
     `main`, a green `test/*` run, delete the tag on both remotes, retag. Never `allow_failure`
     or `optional: true` on the test jobs; there is no bypass variable (`GATE_REQUIRED_CHECKS`
     went with the GitHub gate).
   - `deploy` red with NO error in the script section, only a
     `…athenaeum.tmp/DEPLOY_SSH_KEY: Permission denied` line in a later
     runner stage: `DEPLOY_SSH_KEY` is a file-type variable the runner
     rewrites before every stage script, so it must stay writable (600 —
     the `.ssh_deploy_setup` anchor does this since v0.6.4; never chmod it
     400 again).
   - `publish` — `docs:publish` red without `DOCS_REPO_TOKEN`: create the token
     (artfrom-space, Maintainer, write_repository), set the variable, retry the
     job. Docker jobs are yellow-on-failure by design; the verify stage decides.
     `publish:updater-manifest` writes the frozen `updates/<tag>.json` from the
     signed `.sig` files `deploy` uploaded and asserts it names all 5 platforms;
     red because a `.sig` is missing from a build artifact means the build job
     did not sign — check that `TAURI_SIGNING_PRIVATE_KEY` (+ `_PASSWORD`)
     actually reached that job, fix, delete the tag on both remotes, retag.
   - `verify` — `verify:release` red names exactly what is missing (an installer
     URL, a Docker arch, the blog URL) — including, since the in-app updater,
     a manifest URL or a signature that failed to verify. Two cases:
     - **A signature or the manifest** (`verify:release` names a signature or the
       manifest itself, e.g. "does not verify" or a missing/mismatched platform
       entry): the published file is not the one the build signed (a stale
       `TAURI_SIGNING_PRIVATE_KEY`, a re-uploaded artifact) — do NOT announce, fix
       the cause, delete the tag on both remotes, retag.
     - **An installer URL, a Docker arch or the blog** (nothing signature-related):
       fix the cause, retry the failed publish job, then retry `verify:release`;
       the announce jobs re-run by themselves.
     A 404 on `updates/<tag>.json` alone means the docs-site deploy's
     `rsync --delete` wiped it: `artfrom-space/.gitlab-ci.yml` must exclude
     `/updates/` (it does since 2026-09-17); retry `publish:updater-manifest`,
     then `verify:release`.
     `RELEASE_ALLOW_AMD64_ONLY=1` (project variable) accepts an amd64-only image
     while the arm64 runner is down — unset it afterwards.
     `verify:macos-gatekeeper` red: the published DMG is not accepted — do NOT
     announce; the notarization step is the suspect.
   - `announce` — `release` (GitLab Release), `publish:updater-channel`
     (copies the frozen per-tag manifest to `latest.json` / `latest-beta.json`
     — the same "only after both verify jobs" rule as the channel link, so a
     rejected build never becomes what the app offers), `publish_version`
     (`version.json`, kept until v0.7.0 for pre-updater installs),
     `publish:channel-link` (version-less `builds/latest` or `builds/beta` links
     move ONLY here, after both verify jobs — a rejected build never becomes
     `latest`), `notify:discord`, `notify:telegram`. Only these are user-visible;
     nothing before them is.
6. **Done when** the pipeline is green. Nothing else to do by hand: the blog post,
   the download page and the Version History row were written by `docs:publish`.

## Signing key

The updater's minisign key pair is generated once (`tauri signer generate`).
The private key and its password live in 1Password AND in the GitLab project
variables `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
(protected + masked, so only a tag pipeline sees them). **The key cannot be
rotated**: a new public key reaches an installed copy only inside an update
signed by the OLD key, so losing the private key means every installed copy
updates by hand from the download page, forever. The public half is
committed in `crates/athenaeum-tauri/tauri.conf.json`
(`plugins.updater.pubkey`) — before any tag, confirm that committed pubkey
is the RELEASE key, not a throwaway one from a local rehearsal (§7.2 of the
spec). Locally, `npm run tauri build` (`bundle.createUpdaterArtifacts:
true`) refuses to bundle without both variables exported in the shell —
`npm run tauri dev` does not need them. A local bundle has no `athenaeum-mcp` bridge unless
`node scripts/release/build-mcp-bridge.mjs` runs first and the build gets
`--config crates/athenaeum-tauri/tauri.mcp-bridge.json` (use `npx tauri build`; see `docs/release/README.md`).

## Re-tagging

`git tag -d vX.Y.Z && git push all :refs/tags/vX.Y.Z && git tag vX.Y.Z && git push all vX.Y.Z`.
Every stage re-runs; the docs commit is idempotent (same post, same row).
NEVER retry a build job of a FINISHED release pipeline — it re-fires the announcements.

## Where things are

- Pipeline: `.gitlab-ci.yml`; scripts + their tests: `.gitlab/ci/scripts/`,
  `.gitlab/ci/scripts/test/run_tests.sh` (run it after touching any of them).
  `run_tests.sh` also carries a `.gitlab-ci.yml` shape lint (every `script`/
  `before_script`/`after_script` entry must be a plain string or a list of
  strings, never a YAML mapping — the class of bug that silently breaks the
  whole config) — run it after touching `.gitlab-ci.yml` itself, not only the
  scripts.
- Updater manifest generator: `.gitlab/ci/scripts/gen_updater_manifest.sh`
  (tested inside `run_tests.sh`, not a separate file), invoked by
  `publish:updater-manifest`; `verify_release.sh`'s manifest checks
  (§1b, `rsign verify`) are the other half, run by `verify:release`.
- Artifact names: `.gitlab/ci/scripts/artifact_names.sh` — the only place a
  filename is spelled. Scheme `<product>-<version>-<os>-<arch>[-variant].<ext>`,
  arch ∈ {x64, arm64}.
- Docs site: `../artfrom-space` — generated files only; hand-edit guides, never
  the blog post of a release or the marked blocks of `download.md`.
- Runner smoke jobs `smoke:{macos,linux,windows}` (manual, on main) are the
  ten-second check that a runner takes work after a restart — play one instead
  of a build.
- Review that shaped this: `docs/superpowers/research/2026-09-15-release-cycle-review.md`.
