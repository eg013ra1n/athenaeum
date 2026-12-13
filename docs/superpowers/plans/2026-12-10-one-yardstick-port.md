# One Yardstick Port Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. In this repo the `lean-execution` skill overrides subagent-driven-development where they conflict. Steps use checkbox (`- [ ]`) syntax for tracking. Rust tasks go to `rust-engineer`; UI tasks to `frontend-dev`.

**Goal:** Ship the record's one path (rustafits diag `diag/one-yardstick` 3aaab3a) as production star measurement, with one star list per frame for every consumer and bad-frame verdicts with reasons, in one rustafits release, one starloom release (with #4) and one Athenaeum change.

**Architecture:** The measurement is rewritten fresh in rustafits `star_measure` at the record's constants (one screened depth, the star limit rule D, the shape figures, the voter figures, the verdict signals) and proven byte-identical to the pinned probe `oy_probe-3aaab3a`. The judge lives in rustafits `star_measure::verdict` and takes a peer group; core builds the peer groups from the catalog's frame sets, stores several verdicts per frame, computes the night note on read, and withholds the figures a verdict withholds. starloom's Measure stage measures one list per frame (mono plane, OSC mosaic, or the G plane of a colour image) that registration, weights, the common set, LN and the master measurements read. Core wires Analysis, the zero point and the run to it and removes the second yardsticks from Settings.

**Tech Stack:** Rust (rayon, serde, ts-rs, tracing), rustafits / starloom / solvemyastro submodules, Tauri 2 + Axum (one new command, `get_night_figures`), React/TS (vitest), Python lab tools under `~/.athenaeum-acc/detect-bench/port/tools/`.

**Spec:** `docs/superpowers/specs/2026-12-10-one-yardstick-port-design.md` r4.5 (§1–§13, Appendix A). Ledger: `.superpowers/sdd/2026-12-06-starloom-issues-4-5/progress.md` (never read whole: `grep -n "^## "`, then `sed -n`).

**Revision r3** (2026-12-12, `task-PLAN3-handoff-r1.md`): the plan follows SPEC r4.2. The head of record is 3aaab3a; Phase 0 is re-made there (Tasks 0e, 0f); the star limit (rule D), one depth, the shape figures, the voter figures and the verdict signals replace r2's seed cap 9000, two depths and completion; the verdicts get their own lab task (V2) and code tasks (8v, 19v, 20b); the schema task 19a is new. r2's task numbers are kept where the task survives; new tasks take letters. r2's controller-decision marks ("SPEC r2 controller decision N") stay where their text stands.

**Revision r3.1** (2026-12-12, `task-PLAN3-handoff-r2.md`): Fable review F3's 18 findings (`task-F3-report-r1.md`, all accepted with the reviewer's fixes and the controller's refinements) and the PLAN r3 rulings not yet in r3 are folded; each change is marked "(F3 #N)" or "(controller, 2026-12-12)". Every commit compiles (Global Constraints); Tasks 6, 19b, 19v and 20b are split, and 21c is split with its catalog half after the verdict pass; Phase 3 runs the stacking run first; the verdicts are stored as two columns (`frame_verdict` the most severe verdict that makes a frame unusable, `frame_verdicts` the list); the night note is computed on read; one dirty mark per frame set; the hub check is Phase 0's Task 0g.

**Revision r3.2** (2026-12-12, `task-PLAN3-handoff-r3.md`): the owner's three answers are placed, each marked "(owner, 2026-12-12)". B2's lost plane is confirmed (owner list item 2). A Defocused frame shows its figures and stays unusable (item 3): `Verdict::withholds` is true for Not measured and Trailed only, `frame_verdict` names the most severe verdict that makes a frame unusable, and stacking measures a defocused frame. The collab gate reads `snr_weight` and median SNR is information only (item 4): a follow-up outside this plan (see "Follow-ups after this plan" at the end). Item 1 (does the release wait) is still open. **R6 reverted** (controller, 2026-12-12, R6-REVERT) (`task-SPEC5-handoff-r1.md`): extended seeds vote again, as the record had them; the flags of record gain `--v1-ext-vote 1` (R-d, Task 0e); Task 0f is done, the record re-met by identity with R6 off; Task 6c loses R6's vote withdrawal. The spec is r4.3 with the same revert.

**Revision r3.3** (2026-12-13, `task-SPEC6-handoff-r1.md`): follows SPEC r4.4; Task V2 is done and its numbers of record are written into Task 8v (the judge), the Record values and the verdict tasks (chi-z's peers are its own night; `BRIGHT_SKY` 1.20; `LOW_ALT_DEG` 30; `FOCUS_BEST_PERCENTILE` 20; `FOCUS_MARGIN` deleted) (controller, 2026-12-12, V2), and the night note becomes the night figure, with `get_night_notes` renamed `get_night_figures` (owner, 2026-12-13).

**Revision r3.4** (2026-12-13, `task-SPEC7-handoff-r1.md`): follows SPEC r4.5; Phase 1 has run through Task 7y, and what it ruled and found is written in. Tasks 7a to 7v are marked DONE with their commits and identity results; the per-star identity compares by the contract (7a-IDENTITY), `cmp_port.py --contract`, in Tasks 7a, 7b and 7c; `TOL` is gone (the record never reads it); the signatures of Tasks 3, 5, 6a and 6b are the built ones; Task 7c gains Step 0 (DOMAIN RULING r2); Tasks 8, 9, 11a, 18 and 19 gain the notes the Phase 1 reviews left for them. Each change is marked "(controller, 2026-12-13, ...)".

## For the owner with this plan (spec §12.4)

Asked in plain words when the plan goes to the owner. Each names the default this plan builds and the task that changes if the answer differs. Items 2, 3 and 4 were answered on 2026-12-12 and stay listed with their answers; item 1 is the one question still open (owner, 2026-12-12).

1. **Does the release wait for the bad-frame verdicts? Answered (owner, 2026-12-12): it waits — Path A.** Path B below is kept only as the record of the option not taken. The port's code can start now in either case. The controller recommends that the release wait (Path A below), so the release that changes the numbers also says why a frame is bad. If it does not wait (Path B): the release carries "not measured" (fewer than 10 measured stars) as its only verdict, so a trailed frame such as M42 `_0054` shows star figures again until the verdict release, against your ruling of 2026-12-11 (a trailed frame carries no star figures); Tasks V2, 8v and 19v's judge move to a follow-up release (rustafits 2.1.0 and a second Athenaeum release).
2. **B2's one lost plane. Answered (owner, 2026-12-12): confirmed.** The record itself loses one B2 plane, the hairline plane `…0010`, an artefact of the PixInsight reference (reported at E7). The bar's words stay; the port is scored as "no plane lost that the record keeps", with that plane named as the exception (Task 24a, Step 1). Nothing waits on it.
3. **What a Defocused frame withholds. Answered (owner, 2026-12-12): nothing.** A Defocused frame shows its FWHM, its eccentricity and every voter figure, and stays unusable. A trailed or not-measured frame shows no star figures; a bright-sky frame keeps its figures and shows why the sky was bright. Built: `Verdict::withholds` is true for Not measured and Trailed only (Task 8v), the figures withheld are the union over those two, `frame_verdict` names the most severe verdict that makes a frame unusable (so the "Reject unusable frames" cull drops a defocused frame as today; R-a, R-e), and stacking measures a defocused frame (R-b, Task 21c2). The controller had recommended "not measured"; the owner ruled otherwise. Nothing waits on it.
4. **The SNR figures. Answered (owner, 2026-12-12): the collab gate reads `snr_weight`, and median SNR is information only.** Median star SNR hardly varies within a night (3.7 % spread over 28 groups), the star limit moves it by 3.30 % (p90, 3aaab3a), and it does not follow transparency; the one rule that decides on it is the collab gate's `median_snr` rule (`collab/gate.rs:85`, `:284`). Moving that rule to `snr_weight` touches the gate metric's three registry copies (hub, portal, app), which this plan does not change: it is a follow-up outside this plan (see "Follow-ups after this plan"; spec §12.1). This plan builds the gate as it reads today, with an absent figure failing its rule (Task 19b1). The scale is the second part and stands: star SNR, SNR weight and PSF signal now read the measured stars, about ×3.3, ×19 and ×5.2 today's values; a stored Analysis cull threshold on SNR weight, a member's collab rule on star SNR, SNR weight or the star count, and the mosaic grid weight across app versions change meaning once. The release notes say so (Task 24c).
5. **Older Athenaeum receivers** (for your information; a release-notes line). A personal-sync summary from this version whose figures are absent (a not-measured or trailed frame) does not decode on an older receiver: it drops the analysis summary with a warning and keeps the frame, which reads as not analysed there until that receiver updates (R-g). The release notes say so (Task 24c) (controller, 2026-12-12).
6. **The hub and an absent figure** (for your information; settled). An absent figure is left out of frame meta, as the app already does for every absent value (Task 19b1). Task 0g read the hub and the portal (`port-0g-hub.txt`): the hub stores `meta` as an opaque object and reads none of its figures, the portal reads none, no golden pin covers it, and older Athenaeum members read meta with `.get(..).and_then(as_f64)`, so a missing figure reads as absent everywhere. No hub change, no question.

## Where the spec is silent: this plan's readings

Each is decided here so its task can be written; the controller confirms or overrules it before the owning task.

- **R-a, withheld figures and lifted verdicts** (Task 19a). A verdict depends on peers, and peers change as a frame set grows or its nights are re-derived, so a verdict can lift. Withheld figures are stored NULL in `frame_analysis` (spec §5.1, §5.8); the measured values live in a new table `frame_measurements`, read only by the verdict pass, which rewrites `frame_analysis`'s figures from it after every judgement, and by `get_night_figures`, which computes the night figure on read (no stored figure; F3 #5; owner, 2026-12-13: a figure, not a note). A frame set whose measurements or nights change carries one dirty mark until the pass judges it (F3 #4; Tasks 19a, 19v1, 19v2). The verdicts are stored twice (controller, 2026-12-12, F3 #7; it supersedes the PLAN r3 storage ruling): `frame_analysis.frame_verdict` keeps one text, the most severe verdict that makes the frame unusable (not measured > trailed > defocused; NULL when the frame's only verdict is Bright sky, or it has none), so every reader that asks "is there a verdict" still reads "is the frame unusable", a defocused frame included (owner, 2026-12-12). Which figures are withheld is a separate question: the union over Not measured and Trailed only, so a defocused frame keeps its figures; `frame_analysis.frame_verdicts` holds the full list with its reasons as JSON.
- **R-b, where stacking's not-measured verdict comes from** (Task 21c2). starloom alone knows only "fewer than 10 voters". Core's run also treats a frame as not measured when its current catalog Analysis row (same `MEASURE_VERSION`) carries a verdict that withholds figures: its `frame_verdict` is `no_stars` or `trailed`. A frame whose `frame_verdict` is `defocused` is measured in the run, and the user's selection keeps or drops it as today (owner, 2026-12-12). The set of the not-measured frames folds into the weights stage hash. The pipeline CLI (no catalog) has only the voter rule.
- **R-c, the judge's identity** (Tasks 0e, 8v). §8.2 puts "the judge's verdicts on a fixed table (`--judge`)" into the identity, but §5.9 changes the judge (several verdicts per frame, two peer sets, the relative rule, Defocused only on a normal sky, "low in the sky"). The port's judge is held bit for bit to 3aaab3a's `--judge` on its evidence columns (group statistics, ratios, z, ephemeris), and its verdict sets to Task V2's reference judge on the same table.
- **R-d, the record's full flag set** (Task 0e). §8.2 and Appendix A name `--cap-rule voters --s3-screen 1 --shape 1`; R6 and the voter figures run only under `--s6 1 --v1 1`, which V1c passed (`v1c/tools/run_v1c.sh`). The references use the flags V1c ran plus `--v1-ext-vote 1`, which turns R6 off so that extended seeds vote as in the record (controller, 2026-12-12, R6-REVERT): Appendix A + `--depth voters --screen-m 0.6 --cap-rule voters --shape 1 --s3-screen 1 --s6 1 --v1 1 --v1-ext-vote 1`.
- **R-e, "Reject unusable frames"** (Task 20b2). Today it drops any verdict. After the port it drops a frame with a verdict that makes it unusable (Not measured, Trailed, Defocused: a defocused frame shows its figures and is still dropped, as today; owner, 2026-12-12); a bright-sky-only frame keeps its figures and is shown with its reason, not dropped. The reader still tests `frame_verdict`'s presence, which now means exactly that (R-a; F3 #7).
- **R-f, `trail_r_squared`** (Task 19a; spec §12.3). The column keeps the voters' trail R² (S6's figure), a voter figure withheld like the others. The trail evidence |⟨χ⟩| is stored in `frame_measurements.chi` and in the verdict's evidence, kept whenever it could be computed.
- **R-g, the sync package's analysis summary** (Task 19a). The personal-sync manifest carries `FrameAnalysis` as JSON (`athenaeum-net` `package/manifest.rs:68`); the spec does not name it. The summary's figures become nullable; it writes both keys (F3 #7): `frame_verdict`, the most severe verdict that makes the frame unusable, as stored (never `bright_sky`, which an older receiver's enum lacks), and the list with reasons under a new key `verdicts`. A receiver of an old sender's summary builds the list from `frame_verdict`. An older receiver drops a summary with a null figure (its decode fails with a `warn!`, `sync/ingest.rs:949`) and keeps the frame (owner list, item 5).

## Execution order

One implementer at a time on the dev Mac (16 GB). One phase per agent, each with a handoff `task-<id>-handoff-rK.md` and a report `task-<id>-report-rK.md` (≤ 80 lines) in the ledger folder. Each task gets its review before the next; the final whole-branch review goes to the most capable model.

1. **Phase 0 — the record at 3aaab3a** (Tasks 0e, 0f, 0g; no port code). Tasks 0a–0d are done (ledger 1577–1650). Port code starts only after 0e's references and 0f's re-measure are in (or 0f's stop is ruled) and V2's Steps 1–4 are done. Task 0g (read only) runs before the plan goes to the owner (F3 #16).
2. **Phase V — the verdict numbers** (Task V2, lab only), after Task 0e. Steps 1–4 (the catalog copy, the peers, the count, the probe) run alone on the dev Mac before Task 1; only Steps 5–12 (stdlib Python over V2's outputs) may run beside Phase 1 (one implementer at a time; F3 #8). Its numbers are ruled before Task 8v.
3. **Phase 1 — rustafits** (Tasks 1–5, 6a, 6b, 6c, 7a, 7b, 7s, 7v, 7c, 8, 8v, 9). No publish.
4. **Phase 2 — starloom** (Tasks 11a, 11b, 11c, 12–16). No publish.
5. **Phase 3 — Athenaeum**, the stacking run first (F3 #1): Tasks 18 → 21a → 21b → 21c1 → 21d → 21e → 19a → the controller's ruling on `star_metrics` storage from Task 0f's counts (F3 #12) → 19 → 19b1 → 19b2 → 19v1 → 19v2 → 21c2 → 20 → 20b1 → 20b2 → 22 → 23. Tasks 21a and 21b, which F3's chain does not name, come before 21c1 because 21c1 reads their mosaics. The sections below are in this order.
6. **Phase 4 — acceptance on the branch heads** (Tasks 24a, 24b, 24c), then ONE owner gate at the end of Task 24c. Stop rule: any owner bar failed → nothing is published; the failure is traced once and brought to the owner.
7. **Phase 5 — the release chain**, on the owner's word at Task 24c: Task 10 (rustafits 2.0.0 + the solvemyastro patch release) → Task 17 (starloom 0.4.0) → Task 25 (Athenaeum).

**The two paths' gates** (question 1):

| Gate | Path A: the release waits (recommended) | Path B: the release does not wait |
| ---- | ---- | ---- |
| Before Task 8v | V2 done, its numbers ruled by the controller (the owner's answer on Defocused is in: it keeps its figures, 2026-12-12) | Task 8v leaves this release |
| Tasks 19v1, 19v2 | the full verdict pass (Trailed, Defocused, Bright sky with its reason, Not measured) and the night figure computed on read | the pass writes Not measured only; peers, the judge, the night figure and `get_night_figures` leave this release |
| Task 20b2 | the verdict list with reasons and the night-figure line | the verdict list shows Not measured only; the night-figure line leaves |
| Task 24a | every row, the two verdict rows included | the verdict rows leave; reported: the corpus frames production judged trailed that now show figures |
| Owner gate (24c) | every table; the release notes say a trailed frame reads "not measured" and a defocused frame shows its figures | the release notes say trailed frames show figures until the verdict release |
| After | — | a follow-up plan carries V2, 8v (rustafits 2.1.0), 19v1's judge, 19v2's night figure and command, and their bars |

Task 19a's schema (`frame_verdicts`, `frame_measurements`, the dirty mark) is built in both paths, so the follow-up needs no second table rebuild.

## Global Constraints

- **Branches.**
  - rustafits `feat/one-yardstick` from `main` 456fa4d.
  - starloom `feat/one-yardstick` from `fix/sparse-subject-quad-seed` (2d2823d, #4).
  - solvemyastro `chore/rustafits-2` (Task 10 only, in the release chain; Task 24c's dry run uses throwaway local commits).
  - Athenaeum `feat/one-yardstick` from `main`.
  - Every submodule is developed in place (`athenaeum/rustafits`, `athenaeum/starloom`). Never `git checkout main` inside a submodule without comparing `main` with `origin/main` first.
  - Every branch keeps its published version number in `Cargo.toml` until the release chain (rustafits 1.10.0, solvemyastro 0.4.1, starloom 0.3.0), so the root path `[patch]` (`Cargo.toml:20`) serves one copy of each through Task 24c (SPEC r2 controller decision 1).
- **The head of record** is rustafits `diag/one-yardstick` 3aaab3a, probe `~/.athenaeum-acc/detect-bench/bin/oy_probe-3aaab3a`. The local ref `refs/archive/diag-one-yardstick` names it (moved by the controller 2026-12-12); a1833ad, d3cfc10, 66fa35a and ef1c1fd are its ancestors. It stays until the port's release. The port is written from `git -C rustafits show 3aaab3a:<path>` and the papers.
- **Commits.** Author eg013ra1n. rustafits commits carry NO trailer (its own rule). starloom, solvemyastro and Athenaeum commits end with the session's `Co-Authored-By` / `Claude-Session` trailers. athenaeum-lab is read only (run, never written).
- **Every commit compiles and its crate's suite runs** (F3 #1).
  - A new module lands beside the old path; the task that switches the last caller to it deletes the old one. No task deletes what a later task still calls.
  - A crate meets its dependency's new head once, in one commit that carries the smallest repair at every site the compiler names (the one fit where a `PsfModel` or a β was passed; a removed hint, field or seed source dropped; a new `Option` mapped to today's stored meaning). Each site is named in the commit body with the task that finishes it. These commits are Task 11a (starloom on rustafits after Task 8) and Task 18 (Athenaeum's pointers).
  - A test that fails because a later task owns it is listed by name in the commit body with that task. "Expected: FAIL" in a task means its own new tests, never the crate failing to build.
  - TypeScript counts: a task that regenerates `src/types/` keeps `npx tsc --noEmit` green by the same smallest repair.
- **Owner gates** (SPEC r2 controller decision 1). Nothing is published before Tasks 24a–24c's bars are met and the ONE owner gate at the end of Task 24c. #4 never ships without #5 (ledger 6).
  - Before that gate: no merge into a submodule's `main`, no tag, no crates.io publish (an `-rc.1` only if the owner picks that route, spec §8.4). Branch pushes for CI with the owner's word.
  - The owner's word at Task 24c covers the chain of Phase 5; anything outside the chain asks again.
  - A submodule is pinned to a released tag before Athenaeum merges. Each merge into a submodule's `main` is a merge commit, never a squash.
- **Models** (lean-execution §1): each task names its model. Mechanical or scripted → `sonnet`; judgment numerics → `opus`; a proof run with gates fixed in advance → `haiku`, with exact commands, a hard STOP on any gate not as fixed, and no destructive step (the controller deletes). A judgment run (Tasks 0f, 24a, 24b) is two agents: the scoring by `sonnet`, then the judgment of the traces by `opus` on sonnet's tables (F3 #17).
- **Lab runs** (lean-execution §4): one command per cycle, which writes everything to files and prints a verdict of at most 30 lines. Fix rounds go to a fresh agent with a handoff.
- **No global switches.** No `static` holding a method choice, no environment variable, no cargo feature that selects a method; every diag global of spec §4.10 goes. Every constant of spec Appendix A that the record reads is a named `const` at its record value (`tol` is not read: no const; Task 5 review finding 4 (controller, 2026-12-13, SPEC7)).
- **Own code only.** No line from Siril, SExtractor, sep, PixInsight, PHD2, ASTAP or any other program. Every new module carries a `References` doc section with the papers of spec §13 it uses (the judge and its ephemeris cite Bernstein & Jarvis 2002, Rousseeuw & Croux 1993, Iglewicz & Hoaglin 1993, Fliegel & Van Flandern 1968, Aoki et al. 1982, the Astronomical Almanac, Chapront-Touzé & Chapront 1983, NIMA TR8350.2).
- **Build discipline.** `CARGO_TARGET_DIR=target-agent` for every cargo command. rust-analyzer off during builds; heavy runs under `~/.athenaeum-acc/bubble/memrun.sh <MB>`. Timing only on a quiet machine: load < 2.5 and CPU idle ≥ 92 % over 6 s (ledger 1104).
- **Disk** (lean-execution §7).
  - Job data goes under `~/.athenaeum-acc/detect-bench/port/` (REGISTRY row to 2027-01-31). Task V2's catalog copy lives in `~/.athenaeum-acc/port-v2/` with its own row (`job`, expires the job's end + 7 days).
  - `df` before every build and run; `python3 -I ~/.claude/skills/lean-execution/disk-report.py` at the job's start and close.
  - Per-star dumps are deleted once their comparison is recorded; the controller deletes the r2 references `port/ref/` (ef1c1fd, seed cap 9000) once Task 0e passes.
  - Nothing under `~/Pictures`, a scan root, `~/Documents/Projects` or the NAS.
- **Two backends in sync.** The one new command, `get_night_figures` (Path A; owner, 2026-12-13: a figure, not a note), has its Tauri wrapper and Axum route in the same commit; the frontend calls it through `api.invoke` only. No other command changes its signature.
- **SQL bind limit.** Every per-frame list the verdict pass, the night figures and the run's verdict read bind is one `db::json_list` parameter (`IN (SELECT value FROM json_each(?))`) or `query_in_chunks`; each such query has a test under `db::test_support::lower_variable_limit` (999).
- **Serde.** New types are `#[serde(rename_all = "camelCase")]` and mirrored through `ts_export.rs`, except where they nest in `FrameAnalysis`, which stays snake_case as today (`src/types/models.ts:570`); every changed type is regenerated, never edited by hand.
- **Errors.** Every error is logged (`tracing`) before it is returned; no `println!`/`eprintln!` outside examples.
- **Tests.** Every test passes on macOS, Linux and Windows; names use letters, digits and `_`; no bare path is compared with log text. Float pins are per platform: a pinned `to_bits` or digest is a row keyed `<arch>-<os>` (`std::env::consts`), as `starloom/tests/stage_goldens.rs` keeps its rows; a platform with no row checks determinism (two runs agree) and prints its row; Linux and Windows rows come from CI logs. The bit-identity proof against the probe (`cmp_port.py`) runs on the dev Mac only.
- **Stage versions.** A stage whose output bits move bumps its version in the same change; `stage_goldens.rs` rows are pasted by hand from `--nocapture` output.
- **Settings page contract** (`docs/settings/README.md`). No Save button and no banner; `notify()` on failure only; every field has a registry entry; defaults are never restated in TypeScript. Regenerate TS with `TS_RS_WRITE=1 CARGO_TARGET_DIR=target-agent cargo test -p athenaeum-core --test ts_contract`.
- **Record values** (spec Appendix A).
  - Detection: threshold 6; event mask Z 5.0, θ 0.5 × 0.510729, MAD 1.4826; OSC native mask cell 256, stride 8; pool N_min 5, no-read width 3 px; R: F_TOP 64 px.
  - Fit: ν₀ 20; β ∈ [1.5, 10]; window factor 2, half-cap 64; clip_t 3.5, floors 0.03; integration radius 1.0 × the start FWHM; Gaussian limit Δχ² 2.706, SNR 37; max_iter 40 (no `tol`: the record's path never reads it; Task 5 review finding 4 (controller, 2026-12-13, SPEC7)).
  - One depth: the screen m 0.6 (pre-fit SNR ≥ 12), no saturated pixel in the start window.
  - Star limit (rule D): candidates ≥ 5 px from every edge, no 3 × 3 pixel at or above saturation; block ⌈N/2⌉ voters at weight 1; rest in van der Corput order over flux rank at weight R / visited; chunk 256. Host defaults (Settings values, not library constants): Analysis 1000, stacking 9000; range 10 to 1 000 000.
  - Frame figures: min voters 10; ν_shape 90; shape floor 10; C_D 1.5.
  - Verdicts: a peer group's rule runs on ≥ 5 measured frames carrying its signal (F3 #14); MAD floor 0.01; Trailed ecc ≥ 0.88, chi-z ≥ 5.6, relative ecc excess ≥ 0.10, lone axis ratio ≤ 0.47 over the 200 brightest seeds; Defocused FWHM ≥ 1.34 × and stars ≤ 0.70 × the own-night median; twilight sun > −18°, moonlight moon > 0°. Set by Task V2 (done; controller, 2026-12-12, V2; owner, 2026-12-13): chi-z's peers are its own night (the all-nights variant adds nothing and drops entry 88); `BRIGHT_SKY` 1.20 (not the rule's 1.15: the catches are flat at 30 and 33 from 1.15 to 1.20 with the same label fires, so the 142 extra fires at 1.15 have no label behind them); `LOW_ALT_DEG` 30 (airmass 2.0; a label only, it fires nothing; precedence twilight > moonlight > low in the sky > unknown, the sky at X = 2 being past the dark-sky bar of Krisciunas & Schaefer 1991; Slot 0 2024-05-06's 10 fires at 20.1–27.8° read low, M 45 2023-10-20's 15 fires at 47.7–54.5° stay unknown); `FOCUS_BEST_PERCENTILE` 20 (nearest rank), the reference shown only when its setup, filter and binning have at least 5 nights; `FOCUS_MARGIN` is deleted (the night shows a figure, not a note).

## Review Focus

- **A star-poor frame (fewer than 10 voters).** Analysis stores `no_stars` with every voter figure NULL, never 0.0; stacking never ranks it sharpest; no cull passes it. Tests: Task 13 `a_not_measured_frame_is_not_ranked_sharpest`; Task 19 `a_frame_with_nine_voters_is_stored_with_null_figures`; Task 20b1 `a_threshold_on_an_absent_figure_rejects_the_frame`.
- **A trailed frame with few voters** (M42 `_0054`: 53 voters, its stars lines). It reads Trailed, never Not measured, and shows no figures. Tests: Task 8v `a_trailed_frame_with_few_voters_reads_trailed_not_not_measured`; Task 19v1 `a_trailed_frame_shows_no_figures`.
- **A verdict that lifts.** A frame judged Trailed on a thin first night gets its figures back when more nights change its peers. Test: Task 19v1 `a_lifted_verdict_restores_the_figures`.
- **A night with fewer than 5 frames.** The group rules do not run; Trailed takes the lone-frame rules; Bright sky and Defocused stay silent. Test: Task 8v `a_night_of_four_frames_takes_the_lone_frame_rules`.
- **An OSC set with `debayer_osc` off, and the Prepare path.** The calibrated light is the mosaic, measured on its green sites, never as a White mono plane with the event mask; a `cfa__` mosaic takes the green path; an `osc__` three-plane file is measured on G. Tests: Task 21c1 `an_osc_light_with_debayer_off_is_measured_on_its_mosaic`, `a_cfa_group_mosaic_is_measured_on_its_green_sites`; Task 21b's four cases.
- **A frame with exactly N voters whose N-th voter is not the last candidate.** It is not whole: registration and the common set read its block. Test: Task 7b `exactly_n_voters_with_candidates_left_is_not_whole`.
- **Stored configs, presets and caches from 0.3.0** (removed fields, `.athf` v3, `.athm`, `measure.json` v1, a cached OSC light without a mosaic row). They decode, run, and are never read as current. Tests: Task 11b `a_stored_config_with_removed_fields_decodes`, `an_athf_v3_file_is_not_read_as_v4`; Task 11c `a_measure_report_v1_is_refused`; Task 19 `an_old_stored_analysis_config_with_psf_model_decodes`; Task 21a `a_cached_osc_light_without_a_mosaic_row_is_recalibrated`; Task 21e `a_saved_preset_from_0_3_0_runs`.
- **A sync summary from an older or newer sender** (R-g). Tests: Task 19a `an_old_no_stars_summary_ingests_with_null_figures`, `a_summary_with_null_figures_and_a_verdict_list_ingests`, `the_summary_serializes_both_keys`.
- **A bright-sky-only frame and the readers that ask whether a verdict exists** (F3 #7). Its `frame_verdict` is NULL and `frame_verdicts` lists Bright sky: it is not unusable, is served with its stars, keeps its value in the quality query and keeps its zero point. Tests: Task 20b2 `a_bright_sky_only_frame_is_not_unusable`; Task 19 `a_bright_sky_only_row_is_served_by_its_stars`, `a_bright_sky_frame_keeps_its_zero_point`; Task 19b2 `quality_keeps_a_bright_sky_only_frames_value`.
- **A defocused frame** (owner, 2026-12-12). It shows its figures and is unusable: `frame_verdict` is `defocused`, `frame_verdicts` lists Defocused, its seven figures are the measured values. Tests: Task 19v1 `a_defocused_frame_keeps_its_figures_and_its_frame_verdict`; Task 20b2 `a_defocused_frame_is_unusable_and_shows_its_figures`; Task 21c2 `a_defocused_frame_is_measured_in_the_run`.
- **A frame set whose peers change** (F3 #4, #10, #13). One dirty mark per set; it is judged after commit, at app start or before its rows are read, inside one `BEGIN IMMEDIATE`; a frame whose withholding changes loses its zero point and is queued for the pass. Tests: Task 19v2 `every_frame_set_workflow_marks_its_sets`, `reading_a_dirty_set_judges_it_first`; Task 19v1 `a_frame_that_becomes_trailed_loses_its_zero_point`, `a_frame_without_a_measurement_row_is_left_as_ingested`.

---

## Phase 0 — the record at 3aaab3a (no port code)

Tasks 0a, 0b (as 0ab), 0c and 0d are done on the earlier heads (ledger 1577–1650; `task-0ab-report-r1.md`, `task-0c-report-r1.md`, `task-0d-report-r1.md`). Their tools stay in `port/tools/` (`cmp_port.py` and its tests, `run_ref.sh`, `make_fixtures.py`, `rejudge_9000.sh`, `analysis_cost*.sh`, `cap_delta.py`, `seed_dump_check.py`) and Task 0c's `src-456fa4d/` and `bin/time_today-456fa4d` stay for Tasks 9 and 24a. Their references (`port/ref/`, ef1c1fd at the seed cap 9000) are replaced by Task 0e's.

### Task 0e: References, the comparison tool and the fixed judge table at 3aaab3a

Model: sonnet. Spec §8.1 ("References for §8.2"), §8.2, Appendix A; readings R-c, R-d.

**Files:**
- Create: `~/.athenaeum-acc/detect-bench/port/tools/run_ref3.sh` (every set × arm below, one set at a time under `memrun.sh 7000`).
- Create: `~/.athenaeum-acc/detect-bench/port/flags-of-record-3aaab3a.txt` (the exact flag string, R-d).
- Modify: `~/.athenaeum-acc/detect-bench/port/tools/cmp_port.py` and `tools/tests/test_cmp_port.py` (the `v1_*` columns, the judge tables, the named-column mode Tasks 7s and 7v use).
- Create: `~/.athenaeum-acc/detect-bench/port/tools/mk_judge_table.py` (the fixed judge table from V1c's signals).
- Data: `port/ref3/{nor,N1000,N9000,N1000000,fixtures,judge}/`, `port/seed-dump-format-3aaab3a.txt`.

**Interfaces:**
- Produces: `cmp_port.py REF NEW [--dumps REFDIR NEWDIR] [--judge] [--cols C1,C2,…]`. Keys rows on `(config, label, plane)` (with `--judge`, on `label`). Ignores `prod_*`, `*_ms`, `ms_*`, `ratio`; compares every other column, the `v1_*` columns included. With `--judge` it compares the evidence columns `group_frames lone chi chi_median chi_scale chi_z ecc top_axis fwhm fwhm_median fwhm_ratio stars stars_median stars_ratio bg bg_median bg_ratio jd_mid sun_alt moon_alt moon_illum` and reports `verdict` / `reason` apart (R-c). With `--cols` it compares only the named columns, and a named column missing on either side is a difference (Tasks 7s and 7v prove their own columns before Task 7c; F3 #2); with REF and NEW given as `-` and `--dumps`, it compares the dumps alone (Tasks 7a and 7b). Prints `cells N differ M`, `dumps N differ M`; exits 1 when M > 0.
- Produces: `port/ref3/N<n>/<set>.tsv` and `port/ref3/N<n>/dumps/<set>/` for N ∈ {1000, 9000, 1000000}; `port/ref3/nor/<set>.tsv` + dumps (R off, N 1000000; Tasks 2–3's seed reference); `port/ref3/fixtures/{mono_lab_512,osc_lab_512}-N{1000000,20}.tsv` + dumps; `port/ref3/judge/{in.tsv,out.tsv}`.

- [ ] **Step 1: Confirm the head.** `git -C rustafits rev-parse refs/archive/diag-one-yardstick` prints `3aaab3a…`; `bin/oy_probe-3aaab3a` exists; `git -C rustafits log --oneline -1 main` is 456fa4d and the checkout is clean.
- [ ] **Step 2: Write the flags of record** (R-d) to `flags-of-record-3aaab3a.txt`: `--no-prod --eng 7 --integ gl:99:4 --arm free --factor 2 --clip-rounds 1 --det-arm prod --egain-cal 1 $(cat port/lists/flags-final.txt) --det-mask 1 --det-osc-plane 2 --det-osc-mask native --det-pool-rule 1 --det-pool-nmin 5 --e6a-active 1 --e6c-finish 1 --e8a-rescue 1 --depth voters --screen-m 0.6 --cap-rule voters --shape 1 --s3-screen 1 --s6 1 --v1 1 --v1-ext-vote 1 --dump-exact 1`. Check it against `v1c/tools/run_v1c.sh` plus `--v1 1` (`run_both.sh`): the same flags, order aside, and the one added `--v1-ext-vote 1` (controller, 2026-12-12, R6-REVERT).
- [ ] **Step 3: Write the comparison tests.** Keep r2's four; add `test_a_changed_v1_column_is_reported` (`v1_chi` 0.0312 → 0.0313 → `differ 1`, exit 1), `test_judge_mode_compares_evidence_not_verdict` (a changed `verdict` cell gives `differ 0` and one `verdict-diff` line; a changed `chi_z` gives `differ 1`), `test_cols_mode_compares_only_the_named_columns` (a NEW file holding only `oy_shape_n`: `--cols oy_shape_n` gives `differ 0`; `--cols oy_shape_n,oy_shape_cov` gives `differ` > 0).
- [ ] **Step 4: Run** `python -I -m pytest ~/.athenaeum-acc/detect-bench/port/tools/tests -q`. Expected: the three new tests FAIL.
- [ ] **Step 5: Implement** the three modes in `cmp_port.py` (stdlib `csv`, tab dialect, cells compared as strings). Run the tests: 7 passed.
- [ ] **Step 6: Write and run `run_ref3.sh`.** `df` first (the r2 references took 1.1 GB for four arms; expect about the same). Arms: `nor` = the flags minus `--e8a-rescue 1`, N 1000000, every set; `rec` at `--max-stars` 1000, 9000 and 1000000, every set; `fixtures` = `rec` on the two Task 0a crops at N 1000000 and N 20, with `--s3-log 1` so the log shows N 20 binds. Sets: `port/lists/*.txt` (lab v2 440, B1 45, corpus 142, Horse C11 106, Bubble 49, B6 31, T5 22, T3 nebula 12, T3 wide 90, t3o, the OSC families as Task 0ab listed them).
- [ ] **Step 7: The dump format at 3aaab3a.** Re-run `seed_dump_check.py` over `ref3/N1000/` and `ref3/N1000000/`: every seed is one row (rows == `oy_seeds`), in the order the dump writes (flux rank under `--cap-rule voters`, S4 step 1); non-candidates and unvisited seeds read `Unfitted` with NaN `s_half` and `pre_snr`, screened seeds `Unfitted` with a finite `s_half`. Write `port/seed-dump-format-3aaab3a.txt`.
- [ ] **Step 8: Cross-check against the V1 runs.** For every frame both hold, `ref3/N1000` against `v1c/n1000.tsv` and `v1b/r2/n1000.tsv` on every shared column: `differ 0`. A difference means the flag string is wrong: stop and report.
- [ ] **Step 9: The fixed judge table.** `mk_judge_table.py` builds `ref3/judge/in.tsv` from `v1c/n1000.tsv` with V1c's groups and `bg` = `v1_bg` (as `v1b/r2/tools/mk_judge_in.py bg=own` does), then `oy_probe-3aaab3a --judge ref3/judge/in.tsv > ref3/judge/out.tsv`. Check: its verdict counts equal V1c r1's (trailed 104, bright sky 73, defocused 9, not measured 20).
- [ ] **Step 10: Self-checks.** `cmp_port.py ref3/N9000/b6.tsv ref3/N9000/b6.tsv` prints `differ 0`; `ref3/N1000000` and `ref3/N9000` agree on every frame whose log says `whole` at 9000.
- [ ] **Step 11: Register** `port/ref3/` in `REGISTRY.tsv` (the `port/` row's purpose gains "ref3 = 3aaab3a references"). Tell the controller `port/ref/` can go.

**Acceptance:**
- Every set has `nor`, N 1000 / 9000 / 1000000 TSVs and dumps; the fixtures exist at N 1000000 and N 20 (binding).
- The V1 cross-check reads `differ 0`; the judge table reproduces V1c's counts.
- `cmp_port.py`'s seven tests pass.

### Task 0f: The record's numbers re-measured at 3aaab3a — DONE (controller, 2026-12-12, R6-REVERT)

**Outcome** (controller, 2026-12-12, R6-REVERT): With R6 off (`--v1-ext-vote 1`, the other flags of record), 3aaab3a equals the record's own tables (a1833ad, S5 r2; d3cfc10, S6) on every figure and S6 column, every set, at N 1000 / 2000 / 9000 / uncapped and on haze: 0 differing cells in 76 comparisons (`port/rec3/trace/out/ident-xv.txt`; `oy_snr_weight` is left out because R7 fix 2 changes its unit). The record is re-met by identity, so the spec's record values stand as written; the Steps below are kept as the method and need no re-run. With R6 on, B1, T3 wide and B7 failed the absolute bars, which led to the revert (spec §4.5). The fit counts of Step 2 stand: real p50 / p90 / max 1 370 / 1 864 / 7 876 accepted visited fits per frame. Reports: `task-0f-report-r1.md`, `task-0f-report-r2.md`.

Models (F3 #17): the scoring (Steps 1–2: the runs, the scorers, the table) by sonnet; the judgment of the traces (binding frames, classes, every changed number, Step 3's stop) by opus, a separate agent reading sonnet's tables. Spec §4.5, §4.6, §8.1, §8.3 (the rows "measured on a1833ad before R6", and the Haze row). Bars fixed now; the spec's values stand (Task 0f is done, the record re-met by identity with R6 off).

**Files:**
- Create: `~/.athenaeum-acc/detect-bench/port/tools/record3.sh`. One command: the extra probe runs (N 250, 500, 2000, flags of record, the real sets S3–S5 used; S6's haze runs, `--haze T` with the stars dimmed by 0.75 mag, at the N and on the frames S6 used), then every scorer below, then the fit counts of Step 2, then `port/record-3aaab3a.txt` and a verdict of at most 30 lines.
- Scorers, unchanged and named by path: Task 0ab's `rejudge_9000.sh` scorers (`e4g/tools/b1score.py`, `b3epsf.py`, `an.py b7 b2 b4`, E8a's T3-wide check); S5 r2's limit and culling scorer (`detect-bench/s5/r2/` tools, its frame classes and the three trailed frames apart); S5 r1's shape-truth scorer (F1's truth classes and matching); S6's HFR and haze scorers (`detect-bench/s6/`; the haze tiers are F1 §2's).

- [ ] **Step 1: Run `record3.sh`.**
- [ ] **Step 2: Fill `port/record-3aaab3a.txt`**, one row per bar: the spec's record value (pre-R6), the value at 3aaab3a (R6 off), the bar, the verdict.
  - B1, B2, B3, B4, B7, T3 wide at N 1000, 9000 and 1000000 (R6 off, `--v1-ext-vote 1`).
  - Limit (rule D) at N 250 / 500 / 1000 / 2000 against N 1000000, on binding real frames (not whole): frames past 0.02 in eccentricity and past 3 % in β; FWHM_eff frames past 1.5 %; every group's FWHM ρ; worst-20 % swaps; flips past 1.15 × the group median; good frames that lose their figure.
  - HFR under the limit at N 1000 and 2000: the frames past 1.5 % in `median_hfr`, each named with its value (the record's "own two" at 3aaab3a).
  - Shape truth: round frames p90 and max; uniform 0.3 / 0.5 / 0.7; the field-varying frame; coma against truth; β worst FWHM × β class; faint frames at the median.
  - Shape culling at N 1000: the three trailed frames' ranks, eccentricity Spearman per group, β Spearman reported.
  - Voter figures under the limit: cite V1b r2's 3aaab3a values (ledger 1914), no re-run.
  - Haze (S6), as S6 ran it (`--haze 0.5`, 0.75 mag, uncapped; `detect-bench/s6/tools/chain_s6.sh`), R6 off: the median change of the frame eccentricity per tier (under 0.35, 0.35–0.5, above 0.5) within ±0.01; F1's 0.65+ tier reported (PLAN r3 ruling, controller 2026-12-12).
  - Fits per frame (F3 #12): from the `ref3/N1000` dumps, the accepted visited fits per frame (the rows a frame's `star_metrics` would hold after the port), p50 / p90 / max per set and over every set, and the rows a 160 000-frame catalog would store at that rate beside today's 500 per frame.
- [ ] **Step 3: STOP rule.** If the record at 3aaab3a fails an absolute owner bar (B1, B3, B4, B7, T3 wide, the Limit row's absolute counts, Shape truth, Haze), stop: write the failing cells and at most 10 lines of evidence. A changed record value that still meets its bar is reported for the spec's next revision.
- [ ] **Step 4: Report** to the controller, who rules the values Tasks 24a's bars compare against, and, from the fit counts, rules on `star_metrics` storage before Task 19 is dispatched (F3 #12).

**Acceptance:** `record-3aaab3a.txt` holds every row, the fit counts included; every changed number is named; a failed absolute bar is a reported stop.

### Task 0g: The hub and an absent figure (read only) — DONE 2026-12-12 (`port-0g-hub.txt`; ruling: omit, never null)

Model: sonnet. Spec §5.8 (the hub check), §11 (hub null). Moved here from Task 19b so that a refusal reaches the owner with the plan (F3 #16). Nothing is edited in either repository.

**Files:**
- Read only: the local `athenaeum-hub` repository (the sibling `../athenaeum-hub`): `src/` and `portal/src/` (frame meta's `metrics.fwhmArcsec`, `tests/frames.rs:39`; the rule registry `src/collab_rules.rs`; the portal's `metrics.ts`). Athenaeum: `crates/athenaeum-core/src/collab/frame_meta.rs` (:142–147) and the golden pins of `athenaeum-net` (whether one covers frame meta).
- Create: `.superpowers/sdd/2026-12-06-starloom-issues-4-5/port-0g-hub.txt` (≤ 30 lines).

- [ ] **Step 1: The hub's readers.** For each figure the port can publish absent (FWHM, eccentricity, `median_snr`, `median_hfr`, `snr_weight`, `psf_signal`, `trail_r_squared`), name where the hub and the portal read it (file:line) and whether a `null` there is accepted as absent, refused, or read as 0.
- [ ] **Step 2: The pins.** Record whether a golden pin covers frame meta; if one does, a `null` is a wire change.
- [ ] **Step 3: Write** `port-0g-hub.txt`: one line per reader, then the answer in one line. The app side is already read (F3 #16): `api/collab_exchange.rs:885, :900` read meta with `.get(..).and_then(as_f64)`, so older members take `null` as absent.

**Acceptance:** every hub and portal reader of a published figure is named with its answer; the controller writes the one-line answer into the owner list (item 6) before the plan goes to the owner; a refusal, a read as 0 or a golden pin becomes an owner question there, answered before Task 19b1.

---

## Phase V — the verdict numbers (lab only)

### Task V2: The verdict numbers on the owner's labels and a catalog copy — DONE (controller, 2026-12-12, V2)

**Outcome** (controller, 2026-12-12, V2; the night figure: owner, 2026-12-13; evidence `task-V2-report-r1.md`): 105 of 105 entries mapped to catalog frames (100 by path, the 5 M 42 star-test entries by file name and identical bytes); 8 959 frames probed with `oy_probe-3aaab3a` at the flags of record with R6 off (`--v1-ext-vote 1`), N 1000, a re-run of 20 V1c frames and all 77 M 42 frames equal (`differ 0`). Precision weighted to frames, same defect / any defect, beside V1c's (at the bar 1.15; at 1.20 the catches and the label fires are the same): Trailed 84 % / 96 % (V1c 95 %), Bright sky 86 % / 99 % (64 % / 88 %), Defocused 50 % / 100 % (22 % / 89 %). Catches: trailed 46 of 62, defocused 3 of 11, bright sky 30 of 33. The known cases (M42 `_0054`, hc11 2024-10-06 `L_0010` and `L_0011`) read Trailed. The numbers of record are in the Record values (Global Constraints) and Task 8v: chi-z's peers own night; `BRIGHT_SKY` 1.20; `LOW_ALT_DEG` 30; `FOCUS_BEST_PERCENTILE` 20 at 5 or more nights, no margin; the focus note became a night figure (owner, 2026-12-13). Paths under `~/.athenaeum-acc/detect-bench/port/v2/`: `v2-numbers.txt`, `labels-score.txt`, `judge-final.tsv`, with the scans `scan-chi.tsv`, `scan-bright.tsv`, `scan-lowalt.tsv`, `scan-focus.tsv`. Watch item for the owner's smoke (Task 24's owner check): the relative Trailed rule fires on stars rounder than eccentricity 0.6 (197 of 1 232 fires in V2).

Model: opus (judgment numerics). Spec §5.9, §8.3 ("Frame verdicts (the owner's labels)"), §12.3. On the diag branch's signals (`oy_probe-3aaab3a --v1 1`), no port code. Its numbers are fixed before Task 8v and before Task 24a. Steps 1–4 run alone on the dev Mac before Task 1; Steps 5–12 may run beside Phase 1 (F3 #8).

**Files:**
- Create: `~/.athenaeum-acc/port-v2/` with a `REGISTRY.tsv` row (`job`, owner "plan one-yardstick / V2", expires the job's end + 7 days); the catalog copy `~/.athenaeum-acc/port-v2/catalog/athenaeum.db` by `athenaeum-lab/harness/acceptance/prepare-catalog.sh ~/.athenaeum-acc/port-v2/catalog` (read only after the copy: every query is a `SELECT`).
- Create: `~/.athenaeum-acc/detect-bench/port/tools/v2/peers.py` (the peer groups from the copy), `judge_ref.py` (the reference judge of §5.9 in Python, stdlib only), `v2.sh` (one command: probe the missing peers, build the peers, judge, scan the numbers, score, print ≤ 30 lines), `tests/test_judge_ref.py`.
- Outputs: `port/v2/peers.tsv`, `port/v2/signals.tsv`, `port/v2/scan-*.tsv`, `port/v2/v2-numbers.txt` (one page), `port/v2/labels-score.txt`.
- Inputs: the owner's labels `~/.athenaeum-acc/detect-bench/v1c/labels/joined.tsv` (105 entries) and `owner-answer-r3.txt`; the key `verdicts/view2-key.tsv`; V1c's signals `v1c/n1000.tsv` and list `v1c/lists/heldout.tsv`; V1b r2's `v1b/r2/n1000.tsv` for the V1 eye-bad entries; the ephemeris check `v1c/ctl/alt_bs.py`.

**Interfaces:**
- Produces `peers.tsv`: per frame `frame_id path frames_set_id imaging_night_id instrume telescop filter exptime xbinning own_group shape_group fallback` (`fallback` 1 when the frame has no frame set and takes OBJECT | night | filter | exposure | camera, the night by `sessions::detect_sessions`' gap rule at the catalog's `session_gap_threshold_hours`).
- Produces `signals.tsv`: per frame V1c's `v1_*` signal columns and the judge table's columns, plus `ra dec` (degrees; `frames.ra`/`dec`, else the latest plate solve's centre, as Step 9 reads them), which 3aaab3a's judge table lacks, so that the "low in the sky" reason can be reproduced (F3 #9).
- Produces `judge_ref.py`: `judge_night(own_night: list[Signals], shape: list[Signals], params) -> list[Judgement]`, the §5.9 rules exactly as Task 8v's Interfaces state them (a group's rule runs on its measured frames carrying the signal, F3 #14); it reads `ra dec` when present, else the target is unknown; Task 8v's verdict sets are held to it (R-c).
- Produces `v2-numbers.txt`: `BRIGHT_SKY`, the "low in the sky" rule (`LOW_ALT_DEG` and its precedence among the reasons), `FOCUS_BEST_PERCENTILE` (no margin; owner, 2026-12-13), the night figure's definition (the night is an `imaging_nights` row, as the app derives it; F3 #5), and chi-z's peer set — each with its scan table's path.

- [ ] **Step 1: The catalog copy.** `df`, then `prepare-catalog.sh`. Map the 105 entries to catalog frames by path (`view2-key.tsv` → `heldout.tsv` → `files.path`); report entries not found.
- [ ] **Step 2: The peers.** `peers.py` reads the copy: frame set (`session_members` → `sessions` → `imaging_nights.frames_set_id`), setup (`frames.instrume`, `frames.telescop`), filter, exposure, night. Shape peers: the frame set's frames on the setup over all nights. Own-night peers: the frame set, setup, filter and exposure on the frame's night. No frame set → the fallback key for every rule. A group's rule runs when at least 5 of its frames are measured and carry that rule's signal, the frame among them (F3 #14).
- [ ] **Step 3: Count before probing.** The frames to measure: every frame of every shape group holding an entry, plus every light of the setups and filters of entries 60, 29, 2, 3, 95 and 24 over all nights (the focus reference), minus the frames `v1c/n1000.tsv` and `v1b/r2/n1000.tsv` already hold. If more than 6 000 frames remain (≈ 50 min at N 1000), stop and ask the controller (the stop stands under the results-only disk rule; controller, 2026-12-12).
- [ ] **Step 4: Probe the missing frames** with Task 0e's flag string at `--max-stars 1000`, under `memrun.sh 7000`, into `port/v2/probe/`. Check on 20 frames that a re-run of a frame V1c holds gives V1c's row (`cmp_port.py`: `differ 0`). Merge into `signals.tsv`.
- [ ] **Step 5: The reference judge, test first.** `test_judge_ref.py`: `test_lone_rules_below_five`, `test_relative_rule_reads_all_nights` (a frame 0.10 above its all-nights median fires "more oval than its peers"; 0.099 does not), `test_defocused_needs_a_normal_sky` (a soft frame at bg ratio ≥ the bar reads Bright sky, not Defocused), `test_two_verdicts_on_one_frame` (bright sky and trailed), `test_with_one_group_the_evidence_equals_3aaab3a` (on `ref3/judge/in.tsv` with own-night = shape = the table's group, the evidence columns equal `ref3/judge/out.tsv`). Run: FAIL, then implement `judge_ref.py`, then PASS.
- [ ] **Step 6: Score today's numbers with the new peers.** On the 105 entries: per verdict, the precision weighted to frames (cell size / picks, as V1c's join did) beside V1c's (Trailed 95 %; Bright sky 64 % same defect, 88 % any; Defocused 22 % and 89 %), and the catches of each owner defect. Bar (controller, 2026-12-12, V2; the spec's §8.3 words): the relative rule *adds* no fire on an entry the owner calls normal. Record: entry 69 fires on chi-z (z 6.25; V1c's known chi-z false fire, z 6.05 there) and the relative rule adds none; no absolute floor on the relative rule (owner-trailed 42 reads eccentricity 0.596, so a floor would be fitted on 2–3 points); watch item for the owner's smoke: relative-rule fires on stars rounder than 0.6 (197 of 1 232 in V2).
- [ ] **Step 7: chi-z over all nights.** Score the variant with shape peers in place of own-night peers. Rule fixed now: it replaces the own-night peers only if it adds at least one owner-trailed entry and fires on no owner-normal entry. Write the counts and the choice. Ruled: own night (the variant adds no owner-trailed entry and drops 88) (controller, 2026-12-12, V2).
- [ ] **Step 8: The bright-sky bar** (after the peer change). Count the fires on owner-normal entries at 1.38, then scan 1.15 to 1.38 by 0.01 on own-night ratios. Rule (controller, 2026-12-12; Bright sky keeps its figures, so a false fire costs a label and a miss costs the same): the lowest bar in [1.15, 1.38] that adds no fire on an owner-normal entry over the count at 1.38. Report per bar the owner-bright catches and the fires on normal and optics-only entries; report entry 12 (owner normal, ratio 2.34 under V1c's groups) and the 3 not-bright at 1.35–1.38 (28, 32, 4) by name. Ruled: 1.20, not 1.15 (the highest bar reaching the lowest bar's catches; a tie goes to fewer fires: catches are flat at 30 / 33 from 1.15 to 1.20 with the same label fires, 630 against 488 fires over all probed frames) (controller, 2026-12-12, V2).
- [ ] **Step 9: The "low in the sky" rule.** The target's altitude at mid-exposure from its RA/Dec (`frames.ra`/`dec`, else the latest plate solve's centre) and the site, checked against `alt_bs.py` within 0.05°. The app passes the site with height 0 m: `Site` holds `height_m` (3aaab3a `verdict/ephemeris.rs:36`), but the catalog stores no elevation (`frames` has `sitelat`/`lat_obs` and `sitelong`/`long_obs` only, `db/schema.rs:915–918`); compute each altitude with the header's elevation and with 0 m and report the largest difference (F3 #9). Rule form fixed now: a bright-sky fire whose sun is at or below −18° and whose moon is down reads "low in the sky" when the altitude is below `LOW_ALT_DEG`, else "unknown". `LOW_ALT_DEG` = the smallest whole degree above every such fire's altitude in the owner's altitude sessions (entries 81, 98, 72, 92, 24; M 45 2023-10-20 and 2023-10-21; 2024-05-06 Slot 0). Report how many other "unknown" fires it renames. If those sessions' fires are not separated by one altitude, stop and report (the form is the controller's). Ruled: they are not separated by one altitude (fires at 20.1–54.5°), so `LOW_ALT_DEG` 30 is a convention from physics (airmass 2.0, Krisciunas & Schaefer 1991), a label only; precedence twilight > moonlight > low in the sky > unknown (controller, 2026-12-12, V2).
- [ ] **Step 10: The focus reference** (rewritten: the owner, 2026-12-13, replaced the note by a figure, so there is no margin and nothing is scanned for one). A night is an `imaging_nights` row, one frame set's night as the app derives it (two sets on one calendar night are two nights); `v2-numbers.txt` says so (F3 #5). Per setup and filter (binning included), each night's figure is the median FWHM over the night's frames with no Trailed and no Not measured verdict; the reference is the `FOCUS_BEST_PERCENTILE` 20th percentile (nearest rank) of those night figures over the catalog copy, shown only when the key has at least 5 nights; frames with no frame set have no night figure. Result (controller, 2026-12-12, V2; owner, 2026-12-13): on the owner's labels a night's FWHM does not tell focus from seeing (entry 2's night 1.67 px against owner-normal 12's 1.61 px; owner-normal 100 at 2.55 px is softer than defocused 3 and 29/95), so no note and no mark: the owner reads the figure, as with the Defocused figures.
- [ ] **Step 11: Write `v2-numbers.txt` and `labels-score.txt`**, then the final score with every chosen number: precision per verdict beside V1c's, catches per owner defect, fires on owner-normal entries (bar: none from the relative rule), M42 `_0054` and hc11 2024-10-06 `L_0010`, `L_0011` read Trailed.
- [ ] **Step 12: Report.** The controller re-gates (re-runs `judge_ref.py` on `signals.tsv`) and rules the numbers; the ruling is written into this plan's Record values before Task 8v.

**Acceptance:**
- Every number §5.9 leaves to the plan has a value, its scan, and the rule it was picked by.
- The relative rule adds no fire on an owner-normal entry (spec §8.3: 69 already fires on chi-z); the chi-z choice follows its rule; the known cases read Trailed.
- The catalog copy and every output have REGISTRY rows; the copy is untouched after the copy step.

---

## Phase 1 — rustafits `star_measure` (branch `feat/one-yardstick`)

Shared test command: `CARGO_TARGET_DIR=target-agent cargo test -p rustafits --lib star_measure::<module>`. Every diag source below is `3aaab3a:<path>`. Every commit compiles rustafits and runs its suite (Global Constraints; F3 #1): Tasks 5, 6a–6c, 7b, 7s and 7v land beside the released path, Task 7a switches `measure_plane` to the new driver, and Task 8 switches the list entry and `fit_stars_at` and deletes the old fit path. The port's identity is proven as it is built (F3 #2): per-star dumps from Task 7a, N 1000 and the N 20 fixture from 7b, each task's own columns from 7s and 7v, every set and column in 7c.

### Task 1: Preparation on the record's fast, bit-identical implementation

Model: sonnet. Spec §4.1.

**Files:**
- Create: `rustafits/src/star_measure/domain/mesh.rs` (the background mesh and its interpolation, from `3aaab3a:src/star_measure/oy/e8c.rs`, with an optional mask) and `domain/mrs.rs` (banded B3 smoothing, the significance judged where read, exact histogram order statistics, the residual).
- Modify: `rustafits/src/star_measure/domain.rs` → `domain/mod.rs`; `background_mesh` (:115) and `noise_mrs` (:213) stop calling `crate::analysis::background` (:143, :214); `sky_level` (:355) reads the exact histogram median.
- Untouched: `rustafits/src/analysis/background.rs` (ImageAnalyzer, solvemyastro).

**Interfaces:**
- Produces the same public signatures as 456fa4d: `background_mesh`, `noise_model`, `noise_model_with`, `noise_mrs`, `sky_level`. No caller changes.

- [ ] **Step 1: Capture the released bits.** On the branch's first commit add `prep_bits_are_pinned`: the 456fa4d functions on a 1024² mono White noise-plus-stars field (`test_support::moffat_field`, seed 7), the same field with a 64 px saturated block, a 1024² RGGB mosaic masked to one green phase, and a 512² Mixed plane; the FNV-1a 64 digest of every output plane and scalar, in rows keyed `<arch>-<os>`. Paste the aarch64-macos row; Linux and Windows rows come from CI in Task 9.
- [ ] **Step 2: Add the E8c tests, rewritten:** `histogram_median_equals_quickselect_on_random_samples` (+0.0, −0.0 and repeats; `to_bits` after E8c's sign rule), `banded_smoothing_equals_the_whole_plane_smoothing`, `mesh_interpolation_equals_the_per_pixel_form`, `the_masked_mesh_equals_the_released_bits`.
- [ ] **Step 3: Run them.** Expected: the pin passes on 456fa4d code; the four fail on missing functions.
- [ ] **Step 4: Implement** `mesh.rs` and `mrs.rs` and route `domain`'s functions through them. The mesh cell statistics keep `find_median`'s quickselect (the final mean's order depends on it); the masked path reads only unmasked samples in the released order.
- [ ] **Step 5: Run** the pin and the four tests: all pass with Step 1's literals unchanged.
- [ ] **Step 6: Identity checks.** `cargo test -p rustafits --lib star_measure` (same counts as 456fa4d, 0 failed) and `cargo test -p starloom --lib stacking::star_measure_identity` (the channel noise bits do not move).
- [ ] **Step 7: Commit** `perf(star_measure): the record's preparation, bit-identical (E8c)`.

**Acceptance:** the pinned digests are unchanged; the `star_measure` suite is green; no public signature changed.

### Task 2: Detection — the event mask and the small-pool rule (mono)

Model: sonnet. Spec §4.2 M, W.

**Files:**
- Create: `rustafits/src/star_measure/seeds/event_mask.rs`: `Z: f32 = 5.0`, `BOUND_FWHM_1: f32 = 0.510_729`, `THETA: f32 = 0.5 * BOUND_FWHM_1`, `MAD_SIGMA: f32 = 1.4826`, `EventOverlay` (a bit per pixel and a sparse list).
- Modify: `rustafits/src/star_measure/seeds.rs`. Pass 2, the width reads, the centroids, the neighbour test and the knot tests read through the overlay; pass 1, `near_clip` and the fit read the original plane. `const POOL_N_MIN: usize = 5`: under it, `FieldWidth::unmeasured()` (3 px) and `WidthEnvelope::at`.
- Modify: `rustafits/src/star_measure/mod.rs`. `measure_plane` builds the overlay when `opts.pixel_noise == PixelNoise::White`; the green path never does.

**Interfaces:**
- Produces: `pub(crate) fn event_overlay(plane: &[f32], w: usize, h: usize, noise_map: &[f32]) -> EventOverlay`; `impl EventOverlay { pub(crate) fn value(&self, plane: &[f32], i: usize) -> f32; pub(crate) fn len(&self) -> usize }`.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn an_isolated_hot_pixel_is_an_event() { /* flat sky σ 10, one pixel +200 → overlay.len() == 1, value == median of 8 */ }
#[test] fn both_pixels_of_a_hot_pair_are_events() { /* two adjacent +200 → len 2 */ }
#[test] fn no_star_of_fwhm_1_px_is_an_event_at_any_phase() { /* 41 x 41 sub-pixel phases, SNR 200 → len 0 */ }
#[test] fn the_mask_runs_only_on_white_planes() { /* Mixed plane with a hot pixel → seeds equal the unmasked detection */ }
#[test] fn a_pool_of_four_reads_takes_the_no_read_path() { /* 4 readable stars → field_width().fwhm_px == 3.0 */ }
#[test] fn a_pool_of_five_reads_keeps_its_width() { /* 5 stars at FWHM 4.0 → the width comes from the pool */ }
```

- [ ] **Step 2: Run** `... star_measure::seeds`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/seeds/e5b.rs` and `e5j.rs`: E5c's find order (a branch-free 16-pixel scan, then the 3×3 count, then the 5×5); in-paint from the plane as it was, one pass.
- [ ] **Step 4: Run the tests.** Expected: pass. `the_white_plane_detector_digest_is_pinned` fails by design: re-pin it in this commit and name the reason in the message.
- [ ] **Step 5: Detection identity.** A test-only dump (`#[cfg(test)]`) of the detected seeds on the mono sets, as `seed_x seed_y` in the dump's order, against `port/ref3/nor` dumps through `cmp_port.py` (Task 0e's dump format). Expected: 0 differ.
- [ ] **Step 6: Commit** `feat(star_measure): the event mask and the small-pool rule (E5b/E5c/E5j)`.

**Acceptance:** the unit tests pass; the mono seed lists are byte-equal to `ref3/nor`.

### Task 3: Detection — OSC plane 2 and the native mask

Model: sonnet. Spec §4.2 O, §4.7.

**Files:**
- Create: `rustafits/src/star_measure/seeds/osc_plane.rs`: `super_sum` (R + G1 + G2 + B per 2 × 2 cell at pitch 2); `native_events` with `const CELL: usize = 256; const STRIDE: usize = 8` (per-colour sky and noise grid, each colour over its own noise, M's tests on the native 5 × 5, in-painting from same-colour neighbours); the seed map back.
- Modify: `rustafits/src/star_measure/green.rs`. `measure_green_sites` detects on plane 2 with the native overlay, replacing the G1 + G2 sum; `green_phase`, `green_mask` and the phase-matched growth stay.

**Interfaces:**
- Produces: `pub(crate) fn super_sum(mosaic: &[f32], w: usize, h: usize) -> (Vec<f32>, usize, usize)`; `pub(crate) fn native_events(mosaic: &[f32], w: usize, h: usize) -> EventOverlay` (no pattern argument: the overlay reads the mosaic's own cells, as built; (controller, 2026-12-13, SPEC7)); `pub(crate) fn to_native(s: &Seed) -> Seed` (x → 2x + the record's offset, peak → peak / 4).

- [ ] **Step 1: Write the failing tests:** `the_super_sum_adds_the_four_sites_of_each_cell`, `a_seed_maps_back_to_native_pixels` (x 10.0 → 20.0 + offset; peak 400 → 100), `a_single_site_event_on_the_mosaic_is_masked`, `a_star_of_fwhm_1_7_px_on_the_mosaic_is_not_masked`, `a_green_site_star_is_detected_once`.
- [ ] **Step 2: Run** `... star_measure::green`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/seeds/e5f.rs` (plane 2 only; the sliding plane and `local` are not ported) and `e5g.rs`.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: OSC seed identity** against `ref3/nor` on the OSC sets. Expected: 0 differ.
- [ ] **Step 6: Commit** `feat(star_measure): OSC detection on the super-pixel sum with the native mask (E5f/E5g)`.

**Acceptance:** the OSC seed lists are byte-equal to `ref3/nor`.

### Task 4: Detection — R, the own-scale rescue

Model: sonnet. Spec §4.2 R.

**Files:**
- Create: `rustafits/src/star_measure/seeds/rescue.rs`: `FIT_MAX_FWHM_PX 32.0`, `F_TOP_PX = 2.0 * FIT_MAX_FWHM_PX`, `BLOCKS_PER_SIGMA 2.0`, `MAX_LEVEL 3`, `CENTROID_BLOCKS_PER_SIGMA 4.0`, `CENTROID_MAX_ITER 16`, `CENTROID_STOP_PX 0.01`, `KEPT_CELL_PX 64.0`.
- Modify: `rustafits/src/star_measure/seeds.rs`. After the knot verdicts, `rescue` runs on the structure seeds, on both planes. The extended flag (`DetectionReport.extended`) is set as at 3aaab3a.

**Interfaces:**
- Consumes: `knot_metrics`, `knot_bounds`, `knot_verdict`.
- Produces: `pub(crate) fn rescue(work: &[f32], w: usize, h: usize, seeds: &mut Vec<Seed>, verdicts: &[KnotVerdict], field_fwhm: f64, noise: &NoiseModel, threshold: f64)`.

- [ ] **Step 1: Write the failing tests:** `a_wide_star_split_by_pass_2_is_rescued_as_one_seed` (Moffat FWHM 20 px, field width 1.5 px → exactly 1 seed within 1 px of truth), `a_wing_knot_that_walks_onto_a_kept_star_is_withdrawn`, `a_response_still_rising_at_the_ladder_top_keeps_the_record_verdict`, `the_rescue_leaves_every_other_seed_and_their_order`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/seeds/e8a.rs`. Steps 1, 2 and the compact test run in parallel over the structure seeds; the fragments and step 3 follow the seeds' order.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Full seed identity** against `ref3/N1000000` dumps' seed columns on every set. Expected: 0 differ.
- [ ] **Step 6: Commit** `feat(star_measure): the own-scale rescue of structure seeds (E8a)`.

**Acceptance:** every set's seed list is byte-equal to `ref3/N1000000`'s.

### Task 5: The fit's numerical core

Model: sonnet. Spec §4.4.

**Files:**
- Create: `rustafits/src/star_measure/fit/samples.rs` (Gauss–Legendre nodes and weights on one pixel, orders 1–4, Abramowitz & Stegun 1964 table 25.4; `order_for`; the loose builder: GL inside `INTEG_RADIUS = 1.0` × fwhm0, point samples outside; the exact builder: every pixel at the star's order).
- Create: `rustafits/src/star_measure/fit/lm.rs` (Levenberg–Marquardt with Nielsen's damping update; the projected active set on finite bounds only; `MAX_ITER 40`; no `TOL`: the record's path never reads `tol`, so a dead const is not added, Task 5 review finding 4 (controller, 2026-12-13, SPEC7)). It returns the normal matrix `A = JᵀWJ` at the solution over every valid pixel of the last evaluation.
- Create: `rustafits/src/star_measure/fit/eff.rs` (`eff_fwhm_at`: GL 4 × 4 on 2 × 2 quarters of the 1 × 1 px box, bisection on both axes, the geometric mean).
- Modify: `rustafits/src/star_measure/fit.rs` → `fit/mod.rs`, a move only. Nothing is deleted here (F3 #1): the old `fit_one` (today `fit.rs:1154`), `Sampling` and the frame-β paths stay while `measure_plane`, `list.rs` and `beta.rs` call them, and Task 8 deletes them. `fit_moffat_2d_bounded` is not in `fit.rs`: it lives in `rustafits/src/analysis/fitting.rs`, which `photometry.rs:468, :582` calls, and it stays.

**Interfaces:**
- Produces: `pub(crate) fn gl(order: usize) -> &'static [(f64, f64)]`; `pub(crate) fn order_for(fwhm0: f64) -> usize`; `pub(crate) struct Samples`, `pub(crate) fn loose(..) -> Samples`, `pub(crate) fn exact(..) -> Samples`; `pub(crate) fn lm(p: &mut [f64; 8], lo: &[f64; 8], hi: &[f64; 8], s: &Samples, model: Kind) -> LmResult { iters, evals, chi2, converged, normal: [[f64; 8]; 8], np: usize }`; `pub(crate) fn eff_fwhm_at(fx: f64, fy: f64, theta: f64, beta: Option<f64>) -> f64` (`None` = a Gaussian). `fx`, `fy` and `theta` are `par[4]`, `par[5]` and `par[6]` as fitted, unsorted: the record passes them so, and sorted widths with `theta + π/2` agree only to rounding. The theta-0 `eff_fwhm(fx, fy, beta)` is `#[cfg(test)]` only (Task 5 review finding 2 (controller, 2026-12-13, SPEC7)); Task 7a calls `eff_fwhm_at`.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn gauss_legendre_weights_sum_to_one_for_orders_1_to_4() { for n in 1..=4 { assert!((gl(n).iter().map(|w| w.1).sum::<f64>() - 1.0).abs() < 1e-15) } }
#[test] fn an_n_point_rule_integrates_degree_2n_minus_1_exactly() { /* ∫ x^(2n-1) and x^(2n-2) over [-1/2, 1/2] */ }
#[test] fn order_is_4_3_2_by_sampling_scale() { assert_eq!((order_for(1.79), order_for(1.8), order_for(2.59), order_for(2.6)), (4, 3, 3, 2)) }
#[test] fn an_infinite_span_never_freezes_the_amplitude() { /* the P1 case: start amp 3x truth, beta at bound → amp within 1 % of truth */ }
#[test] fn a_fit_pinned_at_the_beta_bound_converges() { /* Gaussian star → converged, ln beta == ln 10 */ }
#[test] fn the_effective_width_adds_the_pixel_box() { /* eff_fwhm_at(1.0, 1.0, 0.0, None) > 1.0; eff_fwhm_at(20, 20, 0.0, Some(4.0)) within 0.2 % of 20 */ }
#[test] fn the_normal_matrix_is_returned_at_the_solution() { /* np == 8 with beta free, 7 fixed; A symmetric, diagonal > 0 */ }
```

- [ ] **Step 2: Run** `... star_measure::fit`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/oy.rs` (`lm`, the GL table, `eff_width`), `oy/e6a.rs` and `oy/e6c.rs`, with the finite-bounds rule and the exact finish as the only behaviour.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(star_measure): the fit's integration, solver and effective width (OY1, E6a, E6c)`.

**Acceptance:** the tests pass; `grep -n 'static\|env::var' src/star_measure/fit` lists only `const` tables.

### Task 6a: The window and the frame gain

Model: sonnet. Spec §4.3. Split from r3's Task 6 (F3 #3).

**Files:**
- Create: `rustafits/src/star_measure/fit/window.rs`: `growth` (Stetson 1990) and `window_of` (half = ceil(2 · 2 · s_half), clamped to 5…64), `brighter_nb` with the neighbour cells masked (`nb_all`), edge flat 1, edge glow 2.
- Create: `rustafits/src/star_measure/gain.rs`: `GainSource { Stated, Cells, SkyRatio, Fallback }`; `cell_gain` (64 px cells, 32 level bins, weighted least squares, one 4-standard-error drop round; Janesick 2007); `sky_ratio_gain` (Howell 1989; Merline & Howell 1995); fallbacks 16 000 (calibrated) and 1.0 (raw); never sky only.
- Both land beside the released path; nothing calls them until Task 6b (Global Constraints).

**Interfaces:**
- Produces: `pub enum GainSource`; `pub(crate) fn frame_gain(working: &[f32], w: usize, h: usize, mask: Option<&[bool]>, sat_level: f64, domain: &Domain, sky: &SkyLevel, noise: &NoiseModel, pool: Option<&Arc<rayon::ThreadPool>>) -> (f64, GainSource)` (nine arguments as built: the mask of the cells the photon-transfer slope skips, the saturation level and the pool; (controller, 2026-12-13, SPEC7)); `pub(crate) fn window_of(..)` and `growth(..)` as at `3aaab3a:src/star_measure/oy.rs`.

- [ ] **Step 1: Write the failing tests:** `the_window_half_size_is_ceil_4_s_half_clamped_5_to_64`, `a_window_crossing_the_edge_is_refused_border`, `the_stated_gain_wins`, `a_raw_frame_without_egain_reads_the_photon_transfer_slope` (Poisson field, gain 2.0 e⁻/ADU, sky 500 → 5000 ADU; within 5 %), `a_calibrated_frame_without_egain_takes_the_sky_ratio`, `the_gain_is_never_sky_only`.
- [ ] **Step 2: Run** `... star_measure::fit::window` and `... star_measure::gain`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/oy.rs` (`window_of`, `growth`, `cell_gain`, the gain rules), with the record's flags as constants.
- [ ] **Step 4: Run them.** Expected: pass; the rest of the `star_measure` suite unchanged.
- [ ] **Step 5: Commit** `feat(star_measure): the record's window and frame gain`.

**Acceptance:** the tests pass; no released function changed.

### Task 6b: One star's fit — the fit, the refusals, the Gaussian limit, the vote

Model: sonnet. Spec §4.4, §4.5 (refusals, the vote). Split from r3's Task 6 (F3 #3).

**Files:**
- Create: `rustafits/src/star_measure/fit/one.rs`: `fit_one` (bounds ln β ∈ [ln 1.5, ln 10], widths [0.5, 0.5 × hw]; engine 7's start; one clip round, `CLIP_T 3.5`, floors 0.03; grow-and-refit once, 1.5 and SNR 5), the refusals in the record's order (spec §4.5), the Gaussian-limit refit (`GLIM_LRT 2.706`, `GLIM_SNR 37.0`, χ² within 3σ), the vote (aperture SNR over r = max(1.5 × FWHM_geo, 3) ≥ `NU0 20.0`; no vote on saturated, faint, β fixed, Gaussian-limit refused or weak, or β at the upper bound). It lands beside the released `fit::fit_one` (today `fit.rs:1154`), which `measure_plane` and `list.rs` keep calling until Tasks 7a and 8 (F3 #1).
- Modify: `rustafits/src/star_measure/diagnostics.rs`. `RefusalReason`: NoConverge, Amp, NarrowerThanPixel, Line, CentreAtRim, CentreMoved, Runaway, Quality, Clipped, SkyNotFlat, Blend, WideFaint, Border, NoFlux, TooFewPixels, RegionTooSmall, BetaBound, Unfitted (camelCase names; the last three as 3aaab3a's probe TSV prints them, `r_RegionTooSmall` col 40 and `r_BetaBound` col 45; controller, 2026-12-12); every released `match` takes the smallest repair.
- Modify: `rustafits/src/star_measure/fit/mod.rs`. `StarFlags` gains `VOTER = StarFlags(32)` (bit 5), `BLOCK = StarFlags(64)` (bit 6), `GAUSSIAN = StarFlags(128)` (bit 7); `SIBLING_POINT` (8) is no longer set by the new path. `StarFit` gains `fwhm_eff: f64`, `pre_snr: f64`, `weight: f64` (1.0 until Task 7b); on the new path `snr` is the vote's aperture SNR. Released constructors fill the new fields by the smallest repair.

**Interfaces:**
- Produces: `pub(crate) fn fit_one(plane: &[f32], mask: Option<&[bool]>, w: usize, h: usize, seeds: &[Seed], grid: &SeedGrid, i: usize, win: &Window, noise: &NoiseModel, gain: f64, sat_level: f64, sc: &mut RingScratch) -> StarOutcome` (in `fit::one`; as built: the window is the caller's, built once per fitted seed, `sat_level` is the saturation level, and `sc` is the caller's scratch, so a pool thread allocates once; Task 6b review and Task 6x (controller, 2026-12-13, SPEC7)).
- The star SNR's shot term and the aperture correction read the one path's gain, the one the star's own fit uses (V1b R7a).

- [ ] **Step 1: Write the failing tests:** `the_star_snr_reads_the_fits_own_gain` (a frame without EGAIN: the SNR's shot term uses the cell gain, `GainSource::Cells`), `a_moffat_star_at_snr_50_votes`, `a_gaussian_star_is_refit_as_gaussian_and_votes` (flag `GAUSSIAN`), `a_weak_gaussian_limit_does_not_vote` (Δχ² < 2.706), `each_refusal_reason_has_a_scene` (one synthetic stamp per reason; `Unfitted` is Task 7a's), `beta_is_bounded_to_1_5_and_10`.
- [ ] **Step 2: Run** `... star_measure::fit`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/oy.rs` (`fit_one`, the refusals, the Gaussian limit, the vote), with the record's flags as constants. No `Arm`, no `eng`, no `Kind` other than `MoffatFree`, `MoffatFixed(f64)` and `Gauss`: `MoffatFixed(4)` is the record's β-fixed refit (`--sat-fix 1 --fix-runaway 1`; (controller, 2026-12-13, SPEC7)).
- [ ] **Step 4: Run them.** Expected: pass; the released suite unchanged.
- [ ] **Step 5: Commit** `feat(star_measure): one star's fit of record — acceptance, Gaussian limit, vote`.

**Acceptance:** the tests pass; every refusal reason has a scene; the released `fit_one` is untouched.

### Task 6c: One star's fit — the residual and σ_d

Model: sonnet. Spec §4.5 (voters; R6 reverted, controller, 2026-12-12, R6-REVERT), §5.3 (`residual`), §4.5 (σ_d for the shape figures). Split from r3's Task 6 (F3 #3).

**Files:**
- Modify: `rustafits/src/star_measure/fit/one.rs`: the residual and σ_d at the solution. No R6: the fit carries no vote withdrawal for an extended seed, which votes by the ordinary rule (spec §4.5) (controller, 2026-12-12, R6-REVERT); the extended flag stays only as the detection's report, which the `ext_share` verdict signal and `stars_detected` read.
- Modify: `rustafits/src/star_measure/fit/mod.rs`. `StarFit` gains `residual: f64`, `sigma_d: Option<f64>`; released constructors by the smallest repair.

**Interfaces:**
- `residual` = √(Σ_j (d_j − m_j)² / n) / A over the n pixels with non-zero weight in the final fit (a clipped pixel weighs 0), d the data, m the model at the solution, A the fitted amplitude, unweighted (spec §5.3).
- `sigma_d`: from Task 5's normal matrix as `3aaab3a:src/star_measure/oy/shape.rs` computes it (`chi_variance`, `sigma_of_matrix`): the unit-diagonal scaling, Cholesky over all the fit's parameters, the delta method on (f_x, f_y), v = Var(d) + 4d²·Var(θ), σ_d = √(v / 2); `None` when v is not finite or not positive, a diagonal is not finite or not positive, or a pivot fails.

- [ ] **Step 1: Write the failing tests:** `an_extended_seed_votes_by_the_ordinary_rule` (an accepted fit whose seed is flagged extended carries `VOTER` when it passes the ν₀ and reason checks; no vote withdrawal), `residual_is_the_unweighted_rms_over_the_amplitude` (a hand-built 5 × 5 stamp, one clipped pixel left out), `sigma_d_is_none_when_the_matrix_is_singular`.
- [ ] **Step 2: Run** `... star_measure::fit`. Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/oy/shape.rs` (σ_d); `oy/v1.rs`'s R6 is not ported.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(star_measure): the fit's residual and sigma_d`.

**Acceptance:** the tests pass.

### Task 7a: The plane driver at one depth, uncapped — DONE (controller, 2026-12-13, rustafits 4e44eca; accepted with fix round 7x, 6185c28)

**Outcome** (controller, 2026-12-13, 7a-IDENTITY): per-star identity by the contract (spec §8.2) at N 1e6: B6 506 629 rows (228 210 accepted, 124 140 voters) differ 0; `t3o` 3 892 rows (2 609 accepted) differ 0 (`port/identity-task7a.txt`); the stricter tool of 7x re-run, differ 0 (`port/identity-task7x.txt`). `cmp_port.py --contract` and its 22 tool tests are the comparison. Transitional names: the released items are `Released*` / `*_released` until Task 8. `SeedOutcome::theta_solved` carries the solver's unfolded θ (the probe's dump θ). `FitDiagnostics` is not filled on the new path, and the `lm_iters` / `lm_evals` this task added were deleted in 7x (the counts live on `SeedOutcome`). `PlaneMeasurement.detected` is gone (7x): callers read `stars[i].seed`. An unvisited or non-candidate seed carries `fit.weight` 0, as the record. `MeasureOptions` has no `noise` and no `sky`: the plane computes its own.

Model: sonnet. Spec §4.5 (frame FWHM, not measured), §4.6 (one depth).

**Files:**
- Create: `rustafits/src/star_measure/plane.rs`: prep → detection → candidates → windows → the screen → gain → fits in parallel → aggregation. The screen: pre-fit SNR = the vote's formula on the data's aperture flux, the maximum over r = 3, 3.5, … up to 4 × the start half (capped at 64), with the lowest of the candidate skies; a seed is fitted only if not saturated in its start window and pre-fit SNR ≥ `SCREEN_M (0.6)` × ν₀. A skipped seed stays with reason `Unfitted` (saturated ones flagged). Given positions (`fit_stars_at`) bypass the screen. Every candidate is visited here; Task 7b adds the limit.
- Create: `rustafits/src/star_measure/limit.rs` with rule D's candidates only, from `3aaab3a:src/star_measure/oy/s2cap.rs`: `pub(crate) const MIN_HALF_PX: i64 = 5;` and `candidates(..)` (centre ≥ 5 px from every edge, no 3 × 3 pixel at or above saturation; detection data only); a non-candidate stays `Unfitted`. They are this task's because the probe leaves a non-candidate `Unfitted` at every N under `--cap-rule voters`, so the dumps of Step 5 need them (F3 #2); Task 7b adds the block, the rest and the weights.
- Create: `rustafits/examples/star_dump.rs`, the minimal form (F3 #2): it reads a list file and writes the `--dump-stars` files only, in the probe's format, precision and row order (flux rank; Task 0e's `seed-dump-format-3aaab3a.txt`); `--max-stars N` is required (no default). Tasks 7s and 7v add their TSV columns, Task 7c the rest.
- Modify: `rustafits/src/star_measure/mod.rs`. `MeasureOptions` gains `detection_threshold: f64` and `max_stars: usize` (counted in voters; Task 7b uses it); it loses `psf_model`, `seeds`, `field_width`, `detect_width_hint`, `given_extended` and `mode`; `impl Default` goes and `MeasureOptions::with_limit(max_stars: usize) -> MeasureOptions` sets the record's values (the stacking adapter has no default limit, spec §4.9). `measure_plane` switches to `plane.rs`; the released driver's functions stay while `fit_stars_with_model`, `list.rs` or `analysis_mode.rs` call them, and Task 8 deletes them (F3 #1). `PlaneMeasurement` loses `beta`, `beta_source`, `field_width`; gains `found: usize`, `candidates: usize`, `visited: usize`, `whole: bool`, `gain: f64`, `gain_source: GainSource`, `frame: FrameAggregates`. The old `kept.truncate(max_stars)` goes.
- Modify: `rustafits/src/star_measure/frame.rs`. `FrameAggregates { voters: usize, fwhm_px: Option<f64>, fwhm_prepixel_px: Option<f64>, beta: Option<f64>, eccentricity: Option<f64>, shape_n: usize, shape_cov: usize, hfr_median: Option<f64>, snr_median: Option<f64>, flux_median: Option<f64>, peak_median: Option<f64>, extended_seeds: usize, extended_share: f64, chi: Option<f64>, chi_n: usize, top_axis: Option<f64>, top_n: usize }`; every `Option` is `None` under `MIN_VOTERS`. This task fills `voters`, `fwhm_px` (the median of the voters' `fwhm_eff`), `fwhm_prepixel_px`, `extended_seeds`, `extended_share`; Tasks 7s and 7v fill the rest. The residual-weighted `frame_shape` goes; `signal_totals` and `RCR_LIMIT` stay.
- Modify: `rustafits/src/star_measure/green.rs`. `measure_green_sites` runs the same driver on the green sites.
- Modify: `rustafits/src/star_measure/diagnostics.rs`. `FitDiagnostics` gains `lm_iters` / `lm_evals` (deleted again in Task 7x, ruling 4: dead; the counts live on `SeedOutcome`).

**Interfaces:**
- Produces: `pub const MIN_VOTERS: usize = 10;`, `pub(crate) const SCREEN_M: f64 = 0.6;`, `impl FrameAggregates { pub fn measured(&self) -> bool }` (voters ≥ `MIN_VOTERS`).

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn the_frame_figure_is_the_median_of_the_voters_effective_widths() { /* 31 voters → fwhm_px == median of fwhm_eff */ }
#[test] fn nine_voters_leave_the_frame_not_measured() { assert!(!pm.frame.measured()); assert_eq!(pm.frame.voters, 9); assert!(pm.frame.fwhm_px.is_none()) }
#[test] fn the_screen_leaves_seeds_below_0_6_nu0_unfitted() { /* their reason is Unfitted, s_half finite */ }
#[test] fn the_screen_drops_no_voter() { /* a field with voters at pre-fit SNR 0.85 nu0 → all fitted and voting */ }
#[test] fn a_saturated_start_window_is_unfitted_and_flagged() {}
#[test] fn the_detection_list_is_never_cut() { /* 12 000 seeds, max_stars 9000 → pm.stars.len() == 12 000 */ }
#[test] fn the_extended_share_is_reported() { /* 3 extended of 30 seeds → 0.1 */ }
#[test] fn measure_options_with_limit_sets_the_record_values() {}
#[test] fn a_non_candidate_is_unfitted_and_never_visited() {}
```

  Add a `compile_fail` doctest on `MeasureOptions`: `let _ = rustafits::star_measure::MeasureOptions::default();`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement** from `3aaab3a:src/star_measure/oy.rs` (`plane_oy`, `measure_green_oy`, `prescreen`, the aggregation). Fix the compile breakage in `analysis_mode.rs` and `list.rs` by the smallest change that keeps their tests' meaning; Task 8 finishes them.
- [ ] **Step 4: Run them.** Expected: pass; the rest of the rustafits suite runs.
- [ ] **Step 5: Dump identity** (F3 #2). Build `star_dump --release`; run B6 (`port/lists/b6.txt`) and the OSC set `t3o` (`port/lists/t3o.txt`) at `--max-stars 1000000` with `--dump-stars`, then `cmp_port.py - - --contract port/ref3/N1000000/dumps/<set> port/out/N1000000/dumps/<set>` on each (the contract of spec §8.2, 7a-IDENTITY; the tool fails on a missing column or an empty folder). Expected: `differ 0`. Save `port/identity-task7a.txt`. A difference is traced here, not in Task 7c.
- [ ] **Step 6: Commit** `feat(star_measure): the one path's plane driver at one screened depth`.

**Acceptance:** the tests pass; the per-star dumps of B6 and `t3o` at N 1 000 000 equal the record's by the contract.

### Task 7b: The star limit, rule D — DONE (controller, 2026-12-13, rustafits 96cbf75; accepted with fix round 7x, 6185c28)

**Outcome** (controller, 2026-12-13): rule D as built (block, van der Corput rest, weights, whole; chunks of 256; 1 and 4 threads bit-equal at N 1e6, 50 and 20). Identity at a binding limit by the contract (`port/identity-task7b.txt`): B6 N 1000, 506 629 rows (47 218 accepted; 21 of 31 frames bind), differ 0; `t3o` N 1000 (none binds) differ 0; mono and OSC `lab_512` at N 20 (both bind) differ 0; frame `fwhm_px` and `whole` against `oy_frame_eff` and `oy_whole` on 45 frames (23 binding) differ 0. New public `SeedOutcome::fitted`. `cmp_port.py --contract --max-stars N` derives the reference block as the candidates up to the ⌈N/2⌉-th voter (rule D's definition; a `weight` of 1 also marks a whole frame's rest fits). The Task 7b review found `run_limit` / `visit` and `weighted_median` the record's step for step; its test gaps (a scene proving `BLOCK` only on fits that ran, a plane test that ends whole after the rest ran, an odd N ≥ 3) were closed in 7x, mutation-proven.

Model: sonnet. Spec §4.6 (the star limit), §5.2 (the weight and `BLOCK`), §8.2 (the `BLOCK` and `whole` tests; threads at a binding limit).

**Files:**
- Modify: `rustafits/src/star_measure/limit.rs` (Task 7a's candidates) from `3aaab3a:src/star_measure/oy/s3cap.rs` and `oy/s2cap.rs`: `pub(crate) const CHUNK: usize = 256;` the block (brightest candidates by detection flux until ⌈N/2⌉ voters, weight 1, `BLOCK` set on every fit it visited); the rest (R remaining candidates in van der Corput order over their flux rank, weight R / visited, until N voters); fits in fixed chunks of 256 in visit order, a scan in visit order cuts at the N-th voter, fits after the cut are dropped; `whole` = every candidate visited (all weights then 1). Unvisited seeds and non-candidates stay as `Unfitted`.
- Modify: `rustafits/src/star_measure/plane.rs` (visits through `limit.rs`; neighbour masks and class tests read the whole list) and `frame.rs` (`fwhm_px` = the weighted median of `fwhm_eff` over the kept voters, Horvitz & Thompson 1952, Kuk 1988; plain when every weight is 1).

**Interfaces:**
- Produces: `pub(crate) fn vdc_order(r: usize) -> Vec<usize>`; `pub(crate) fn visit<T: Send>(order: &[usize], need: usize, run: impl Fn(&[usize]) -> Vec<T> + Sync, is_vote: impl Fn(&T) -> bool) -> (Vec<T>, usize /* visited */)`; `pub(crate) fn weighted_median(v: &mut [(f64, f64)]) -> Option<f64>`; `StarFit::weight` set (1.0 block, R / visited rest); `PlaneMeasurement::{whole, visited, candidates}` set.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn vdc_order_spreads_every_prefix_over_the_rank() { assert_eq!(vdc_order(8), vec![0, 4, 2, 6, 1, 5, 3, 7]) }
#[test] fn the_block_holds_the_first_half_voters_at_weight_1_with_the_block_bit() {}
#[test] fn a_rest_fit_weighs_r_over_visited() {}
#[test] fn the_visit_stops_at_the_nth_voter() {}
#[test] fn a_frame_with_fewer_voters_than_n_is_whole_and_bit_identical_to_uncapped() { /* every StarFit field by to_bits vs max_stars 1_000_000 */ }
#[test] fn exactly_n_voters_with_candidates_left_is_not_whole() { /* N-th voter not the last candidate → whole false, rest weights != 1 */ }
#[test] fn exactly_n_voters_on_the_last_candidate_is_whole() {}
#[test] fn the_block_bit_is_set_on_exactly_the_fits_the_block_visited() {}
#[test] fn the_weighted_median_with_unit_weights_is_the_plain_median_bit_for_bit() {}
#[test] fn the_driver_gives_the_same_bits_on_one_and_four_threads() { /* uncapped and at N 50 (binding): every StarFit field, weights and the kept set by to_bits */ }
```

- [ ] **Step 2: Run** `... star_measure::limit` and `... star_measure::plane`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Dump identity at a binding limit** (F3 #2). `star_dump` on B6 and `t3o` at `--max-stars 1000` against `port/ref3/N1000/dumps/`, and on the two fixtures at `--max-stars 20` against `port/ref3/fixtures/` (`mono_lab_512-N20`, `osc_lab_512-N20` dumps), with `cmp_port.py - - --contract --max-stars N` (N as run; spec §8.2). Expected: `differ 0`. Save `port/identity-task7b.txt`.
- [ ] **Step 6: Commit** `feat(star_measure): the star limit counts voters (rule D: block, van der Corput rest, weights, whole)`.

**Acceptance:** the tests pass; the kept set depends on neither the chunk size nor the thread count; the dumps at N 1000 and the N 20 fixtures equal the record's.

### Task 7s: The shape figures — DONE (controller, 2026-12-13, rustafits 159630b; accepted with fix round 7y, c2f758d)

**Outcome** (controller, 2026-12-13): shape voters by the `VOTER` bit, plain medians, Rice debias with σ_d or `C_D` / snr. Column identity `oy_beta oy_ecc oy_shape_n oy_shape_cov`: B6 and `t3o` at N 1000 and 1e6 differ 0 (`port/identity-task7s.txt`). `star_dump --figures FILE` writes the frame figures as a TSV. The unmeasured spelling (`none`, 0, 0) is covered by a unit test, not by these sets. 7y: `shape.rs` cites Rao 1945 and Cramér 1946 (spec §13).

Model: sonnet. Spec §4.5 (β and eccentricity: the shape voters).

**Files:**
- Create: `rustafits/src/star_measure/shape.rs` from `3aaab3a:src/star_measure/oy/shape.rs`: `pub(crate) const NU_SHAPE: f64 = 90.0;`, `pub(crate) const MIN_SHAPE: usize = 10;`, `pub(crate) const C_D: f64 = 1.5;` the shape voters (kept voters with vote SNR ≥ 90, else the 10 kept voters of highest vote SNR, a tie to the earlier voter); the frame β = the plain median of their finite β (Gaussian-limit voters count toward the 10, carry no β; `None` when none is finite); each star's eccentricity debiased: d = 1 − f_min / f_maj, d²′ = max(0, d² − 2σ_d²), e = √(1 − (1 − √d²′)²), σ_d from `StarFit::sigma_d`, else `C_D / snr`; the frame eccentricity = the plain median of the debiased values; both plain medians also under a binding limit.
- Modify: `rustafits/src/star_measure/frame.rs`: fills `beta`, `eccentricity`, `shape_n`, `shape_cov` (shape voters whose σ_d came from the covariance).
- Modify: `rustafits/examples/star_dump.rs`: writes the TSV's key columns (`config label plane`) and this task's columns `oy_beta oy_ecc oy_shape_n oy_shape_cov` (F3 #2).

**Interfaces:**
- Produces: `pub(crate) fn shape_voters(voters: &[&StarFit]) -> Vec<usize>`; `pub(crate) fn star_ecc(f: &StarFit) -> (f64, bool /* covariance */)`; `pub(crate) struct ShapeFigure { beta: Option<f64>, eccentricity: Option<f64>, n: usize, cov: usize }`; `pub(crate) fn figure(voters: &[&StarFit]) -> ShapeFigure`.

- [ ] **Step 1: Write the failing tests:** `shape_voters_are_the_voters_at_snr_90_or_more`, `fewer_than_10_take_the_10_of_highest_snr_ties_to_the_earlier`, `a_frame_whose_shape_voters_are_all_gaussian_has_no_beta`, `a_round_star_at_snr_40_debiases_toward_zero` (d² − 2σ_d² < 0 → e = 0), `the_debias_reads_the_covariance_sigma_and_falls_back_to_c_d_over_snr`, `shape_figures_are_plain_medians_under_a_binding_limit` (rest weights ≠ 1 do not move β or eccentricity).
- [ ] **Step 2: Run** `... star_measure::shape`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Column identity** (F3 #2). `star_dump` on B6 and `t3o` at `--max-stars 1000` and `1000000`, then `cmp_port.py ref3/N<n>/<set>.tsv port/out/N<n>/<set>.tsv --cols oy_beta,oy_ecc,oy_shape_n,oy_shape_cov`. Expected: `differ 0`. Save `port/identity-task7s.txt`.
- [ ] **Step 6: Commit** `feat(star_measure): beta and eccentricity from the shape voters, Rice-debiased (S5)`.

**Acceptance:** the tests pass; the four shape columns equal the record's on B6 and `t3o` at both N.

### Task 7v: The voter figures and the verdict signals — DONE (controller, 2026-12-13, rustafits 479e608; accepted with fix round 7y, c2f758d)

**Outcome** (controller, 2026-12-13): voter figures, `chi`, `top_axis`, extended share. Column identity: B6 465 cells and `t3o` 180 cells at N 1000 and 1e6 differ 0; the 7s columns unmoved; Task 7a's contract on `t3o` unchanged (`port/identity-task7v.txt`). Two fixes the identity found: `chi` sums over the solver's unfolded θ (`theta_solved`), as the record; `star_dump` reads float Bayer files as `Calibrated`, as the probe. `FrameAggregates` gains `snr_weight` and `psf_signal`. **None, not 0** (ruled departure, spec §8.2): a measured frame with no finite HFR, SNR, flux or peak, or whose noise or sky median is ≤ 0, reads `None` where the probe printed 0. 7y: the mosaic's field width is `2.0 * width.fwhm_px` as the record (it reaches only the reported mosaic `c`); `sig_cov` (σ_d per star) enters the contract on voter rows; `PlaneMeasurement` exposes the aperture correction it computes for the flux (`aperture_correction`, `aperture_se`, `aperture_stars`, and the mosaic's `reported_aperture_*`); `read_measurement_frame` decides a file's domain as the probe does (DOMAIN RULING r1; r2 refines it in Task 7c Step 0 and spec §4.3). Hosts: Tasks 11a and 18.

Model: sonnet. Spec §5.1 (the figures read from the voters, as ruled after S6), §4.5 (extended share), §5.9 (the signals).

**Files:**
- Create: `rustafits/src/star_measure/figures.rs` from `3aaab3a:src/star_measure/oy/s6.rs` (the per-star steps are production's own, `fit::correct_at_ring`, no second fit): each voter's HFR (`photometry::hfr`), aperture SNR (`photometry::star_snr`, the one path's gain), flux (`signal`: the model's flux inside the FWTM ellipse × the aperture correction) and peak (the fitted amplitude); each frame figure the D-weighted median over the kept voters, non-finite values skipped; `snr_weight` = (median flux)² / (noise² · background) in one unit system (working units throughout); `psf_signal` = median peak / noise.
- Create: `rustafits/src/star_measure/signals.rs` from `3aaab3a:src/star_measure/oy/v1.rs`: `chi` = |⟨χ⟩|, χ = e·exp(2iθ), e = (a² − b²) / (a² + b²) from the fitted FWHMs, over the shape voters (none under 3; Bernstein & Jarvis 2002); `pub(crate) const TOP_SEEDS: usize = 200;` `top_axis` = the median f_min / f_maj over the fits of the 200 seeds of highest pre-fit SNR among those the screen read (a tie keeps the seed order; a seed with no fitted widths drops out); `extended_share` = extended seeds over all seeds.
- Modify: `rustafits/src/star_measure/frame.rs`: fills `hfr_median`, `snr_median`, `flux_median`, `peak_median`, `chi`, `chi_n`, `top_axis`, `top_n`.
- Modify: `rustafits/examples/star_dump.rs`: adds the voter-figure columns (`oy_hfr`, `oy_snr`, `oy_snr_weight`, `oy_psf_signal`) and the `v1_*` columns this task fills (`v1_chi`, `v1_chi_n`, `v1_top_axis`, `v1_top_n`, `v1_ext_seeds`, `v1_ext_share`; the time and site columns from the header) (F3 #2).

**Interfaces:**
- Produces: `pub(crate) struct VoterFigures { hfr: Option<f64>, snr: Option<f64>, flux: Option<f64>, peak: Option<f64> }`; `pub(crate) fn voter_figures(kept: &[&StarFit], ...) -> VoterFigures`; `pub(crate) fn mean_chi(shape: &[&StarFit]) -> (Option<f64>, usize)`; `pub(crate) fn top_axis(stars: &[StarFit]) -> (Option<f64>, usize)`.

- [ ] **Step 1: Write the failing tests:** `voter_medians_are_d_weighted` (two rest fits of weight 3 move the HFR median as three copies would), `snr_weight_is_in_one_unit_system` (a calibrated frame: flux, noise and background all in working units), `the_star_snr_shot_term_reads_the_fits_gain`, `extended_voters_are_in_the_voter_figures` (a voter whose seed is flagged extended moves the FWHM, HFR, β and shape medians as any voter does; the record's `oy/s6.rs` counts extended voters in, `n_ext_voters`; spec §5.1; the released `in_statistic()` / `in_common_set()` drop EXTENDED, so the new path selects by the VOTER bit, never by those — controller, 2026-12-13, Task 6c review finding 1, R6-REVERT), `chi_of_a_trailed_field_is_large_and_of_a_round_field_small` (synthetic streaks at one angle → chi > 0.3; round stars → chi < 0.05), `chi_needs_three_shape_voters`, `top_axis_reads_the_200_highest_pre_fit_snr_seeds`.
- [ ] **Step 2: Run** `... star_measure::figures` and `... star_measure::signals`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Column identity** (F3 #2). `star_dump` on B6 and `t3o` at `--max-stars 1000` and `1000000`, then `cmp_port.py … --cols` naming the columns `star_dump` gained in this task. Expected: `differ 0`. Save `port/identity-task7v.txt`.
- [ ] **Step 6: Commit** `feat(star_measure): the voter figures and the verdict signals (S6, V1a R5-R7a)`.

**Acceptance:** the tests pass; this task's columns equal the record's on B6 and `t3o` at both N.

### Task 7c: `star_dump`, the fixtures and the full identity

Model: sonnet (a run whose differences must be read). Spec §8.2.

**Step 0 (controller, 2026-12-13, DOMAIN RULING r2; spec §4.3, §8.2).** `read_measurement_frame` decides a file's domain by its sample format: integer samples (FITS BITPIX 8 / 16 / 32, XISF UInt8 / UInt16 / UInt32) are `RawAdu`, float samples (FITS -32 / -64, XISF Float32 / Float64) are `Calibrated`; the header gain is the stated gain. A test per format. The probe read BITPIX 32 and every XISF as calibrated, so Step 4 expects exactly `test.xisf` and any BITPIX 32 FITS to differ, and no other file.

**Files:**
- Modify: `rustafits/examples/star_dump.rs` (Task 7a's, with the columns of 7s and 7v): every remaining TSV column of the probe (`oy_whole`, `r_RegionTooSmall` and `r_BetaBound` among them; without `prod_*` and timings unless `--runs N`), the remaining `v1_*` columns (time and site from the header), and `--dump-stars` files in the probe's format and precision; `--max-stars N` stays required (no default).
- Create: `rustafits/tests/fixtures/one_path/{mono_lab_512.fits, osc_lab_512.fits, expected-N1000000.tsv, expected-N20.tsv, expected_dumps/}` from `port/ref3/fixtures/`. Extend `Cargo.toml` `exclude` with `tests/fixtures/one_path/*`.
- Create: `rustafits/tests/one_path_fixtures.rs`:
  - `the_one_path_reproduces_the_record_on_the_fixtures`: the expected files stay the probe's (`port/ref3/fixtures/`: the record is the truth), and the test compares by the contract (every row's seed and reason; an accepted row's fit columns and status; spec §8.2) plus every figure column, in Rust, for both fixtures at N 1000000 and N 20; aarch64-macos only, skipped elsewhere with a printed line (controller, 2026-12-13, 7a-IDENTITY).
  - `the_fixture_bits_are_pinned_per_platform`: an FNV-1a 64 digest of every `StarFit` field's and every aggregate's `to_bits` (weights and flags included), at both N, in rows keyed `<arch>-<os>`; the aarch64-macos row pasted here, Linux and Windows rows from CI in Task 9.

- [ ] **Step 1: Write the two fixture tests.** Expected: FAIL.
- [ ] **Step 2: Finish** `star_dump` and copy the fixtures.
- [ ] **Step 3: Run them.** Expected: pass on the dev Mac.
- [ ] **Step 4: Full identity on every set** (spec §8.2): build `star_dump --release`; run every set at N 1000, 9000 and 1000000, each followed by `cmp_port.py ref3/N<n>/<set>.tsv port/out/N<n>/<set>.tsv --contract …` (the contract of spec §8.2; the figure columns compare whole). Every non-timing column is compared: the frame figure, the pre-pixel figure, β, eccentricity, `oy_shape_n`, `oy_shape_cov`, voting, accepted, fitted, seeds, found, LM iterations and evaluations, gain and its source, the D-weighted HFR / SNR / flux / peak medians, `stars_detected`, and every `v1_*` column; and every dump record by the contract. Expected: `differ 0` on every line, except the files Step 0 moves. Save the transcript as `port/identity-task7c.txt`. The OSC sets prove the green path's prep identity (spec §11).
- [ ] **Step 5: Commit** `test(star_measure): the one path is identical to the record; per-platform fixture pins`.

**Acceptance:** 0 differing cells and contract rows on every set of Task 0e at N 1000, 9000 and 1000000, except the files of Step 0, each named with its gain source; the fixture tests are green on the dev Mac; the Linux and Windows rows are owed to Task 9.

### Task 8: The list entry, the Analysis layer, the API removal, `MEASURE_VERSION` 9

Model: sonnet. Spec §4.8, §4.9, §5.1 (FrameSummary), §7.

**Files:**
- Modify: `rustafits/src/star_measure/list.rs`. `PassContext::fit` (:238) stops using `pm.field_width` (:299, :326) and `PsfModel::Fixed(pm.beta)` (:352): a map star within `max_centre_offset_px` of an accepted list fit takes that fit; an unmatched one runs `fit_one` once at its position with its own window; the near-clip class, the ring sky and `aperture_sums` are unchanged; `F` in the aperture radius is the new frame figure.
- Modify: `rustafits/src/star_measure/mod.rs`. `fit_stars_at(plane, w, h, seeds, opts, pool)` drops its `beta` argument and runs `fit_one` per seed, outside the screen and the limit. `fit_stars_with_model`, `prepare_plane`, `finish_plane`, `plane_beta`, `cross_plane_flags`, `sibling_seeds` and `point_like_sibling_seeds` are deleted. `MEASURE_VERSION = 9`.
- Modify: `rustafits/src/star_measure/analysis_mode.rs`.
  - `FrameOptions { detection_threshold: f64, max_stars: usize }`; `psf_model` goes; `pub const DEFAULT_STAR_LIMIT: usize = 1000;` is `FrameOptions::default().max_stars` (Analysis's default, so the CLI prints Athenaeum's Analysis numbers).
  - `base_options` drops `Mode::Budget`.
  - `FrameSummary`: `median_fwhm`, `median_eccentricity`, `median_snr`, `median_hfr`, `snr_weight`, `psf_signal`, `trail_r_squared` become `Option<f64>` (`None` when not measured; `median_beta` already `Option`); it gains `measured: bool`, `voters: usize`, `whole: bool`, `chi: Option<f64>`, `chi_n: usize`, `top_axis: Option<f64>`, `top_n: usize`, `extended_share: f64`, `gain_source: GainSource`; `verdict` goes (the judge is Task 8v, run by core over peers). `stars_detected` = seeds − extended seeds (`point_like_seeds`) on the new list; `background` is the measurement's own sky median (`pm.sky.median`), as today.
  - `trail_r_squared` = the voters' trail R² (`trail::trail_r_squared` over the voters; reading R-f).
- Delete: `rustafits/src/star_measure/{beta.rs, budget.rs, population.rs}`, the `adapter` items for the removed seed sources, `FieldWidth`'s public re-export (`seeds::FieldWidth` becomes `pub(crate)`), `PsfModel` as an option, `BetaSource`, `frame_beta`; the released fit path Task 5 kept (the old `fit_one` from `fit.rs:1154`, `Sampling`, the frame-β paths) and the released driver's functions Task 7a kept, now that this task switches their last callers (F3 #1). `analysis/fitting.rs`'s `fit_moffat_2d_bounded` stays (`photometry.rs` calls it).
- Modify, the transitional names (Task 7a review ruling 6; controller, 2026-12-13, SPEC7): Task 7a renamed the released items `ReleasedOptions`, `ReleasedMeasurement`, `ReleasedFrame`, `measure_plane_released` and `measure_green_released` so that the one path took the plain names, and `frame_shape` (the residual-weighted shape, exported beside them) is still there. This task deletes them with the released driver and switches their last callers, which include `rustafits/src/annotate.rs`, the CLI's `rustafits/src/bin/rustafits/measure.rs`, `rustafits/examples/seed_dump.rs` and `rustafits/tests/cli.rs`. `PlaneMeasurement.detected` is already gone (Task 7x): a caller reads `stars[i].seed`.
- Modify: `rustafits/README.md` (References: the papers of spec §13; the star-measurement section rewritten) and `rustafits/CHANGELOG.md` (an unreleased section: every commit since 1.10.0, the breaking removals, `MEASURE_VERSION` 9; among them `green::native_seed` removed, `seed_extended` added, `MeasureOptions` without `noise` and `sky`, `FitDiagnostics.lm_iters` / `lm_evals` gone, `PlaneMeasurement.detected` gone).

**Interfaces:**
- Produces: `pub fn fit_stars_at(plane: &[f32], w: usize, h: usize, seeds: &[Seed], opts: &FitStarsOptions, pool: Option<&Arc<rayon::ThreadPool>>) -> FitOutcome`; `FrameOptions { detection_threshold: f64, max_stars: usize }`; `FrameSummary` as above.

- [ ] **Step 1: Write the failing tests:** `a_map_star_on_a_list_star_takes_its_fit`, `an_unmatched_map_star_is_fitted_once_at_its_position`, `fit_stars_at_runs_the_one_fit` (equal to `fit_one` for the same seed), `fit_stars_at_bypasses_the_screen_and_the_limit`, `frame_summary_median_fwhm_is_the_effective_figure`, `frame_summary_of_nine_voters_has_no_figures` (every withheld `Option` is `None`, `measured` false), `median_beta_may_be_none_on_a_measured_frame`, `an_rgb_file_is_measured_on_plane_1`, `measure_version_is_9`, `frame_options_default_to_the_analysis_limit_1000`.
- [ ] **Step 2: Run** `... star_measure::list` and `... star_measure::analysis_mode`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the whole suite, `cargo check -p rustafits --no-default-features` and `cargo doc -p rustafits --no-deps`. Expected: green, no new warning.
- [ ] **Step 5: Re-run Task 7c Step 4 on B6 and the OSC sets.** Expected: 0 differ.
- [ ] **Step 6: Commit** `feat(star_measure)!: one yardstick — list entry, Analysis layer, removals, MEASURE_VERSION 9`.

**Acceptance:** the suite is green; identity holds; `grep -rn 'PsfModel\|BetaSource\|Mode::Budget\|detect_width_hint\|DEFAULT_MAX_STARS\|ReleasedOptions\|ReleasedMeasurement\|ReleasedFrame\|measure_plane_released\|measure_green_released\|frame_shape' src examples tests` finds nothing public.

### Task 8v: The judge, `star_measure::verdict`

Model: sonnet. Spec §5.9, §8.2 (the judge in the identity; reading R-c). Path A only. Needs Task V2's ruled numbers. The owner ruled that a Defocused frame keeps its figures and stays unusable (question 3, answered 2026-12-12).

**Files:**
- Create: `rustafits/src/star_measure/verdict.rs` and `verdict/ephemeris.rs`, written fresh from `3aaab3a:src/star_measure/verdict.rs` and `verdict/ephemeris.rs`, rewritten to §5.9 (several verdicts, two peer sets, the relative rule, Defocused only on a normal sky, the "low in the sky" reason, the night figure's reference function). A pure function of signals: no pixels, no catalog.
- Modify: `rustafits/examples/star_dump.rs`: `--judge IN.tsv` reads 3aaab3a's judge table format (columns by name; optional `shape_group`, default = `group`; optional `ra` and `dec` in degrees, which 3aaab3a's table lacks, so that V2's `signals.tsv` can carry the "low in the sky" reason; absent → the target is unknown; F3 #9) and prints 3aaab3a's columns plus `verdicts` and `ecc_peers_median`.

**Interfaces:**
- Produces:
  - Constants: `MIN_GROUP 5`, `MAD_SIGMA 1.4826`, `MAD_FLOOR 0.01`, `TRAIL_CHI_Z 5.6`, `TRAIL_ECC 0.88`, `RELATIVE_ECC 0.10`, `LONE_TRAIL_AXIS 0.47`, `DEFOCUS_FWHM 1.34`, `DEFOCUS_STARS 0.70`, `TWILIGHT_SUN_ALT -18.0`, `MOON_UP_ALT 0.0`, and V2's numbers of record: `BRIGHT_SKY 1.20` (not the rule's 1.15: the catches are flat from 1.15 to 1.20 with the same label fires, so the 142 extra fires have no label behind them; a tie goes to fewer fires), `LOW_ALT_DEG 30` (airmass 2.0; a label only, it fires nothing; precedence twilight > moonlight > low in the sky > unknown, because the sky at X = 2 is past the dark-sky bar of Krisciunas & Schaefer 1991; the data: Slot 0 2024-05-06's 10 fires at 20.1–27.8° read low, M 45 2023-10-20's 15 fires at 47.7–54.5° stay unknown), `FOCUS_BEST_PERCENTILE 20` (nearest rank; the reference is shown only when the key has at least 5 nights); no `FOCUS_MARGIN` (deleted; owner, 2026-12-13) (controller, 2026-12-12, V2; each with V2's file and the ruling in its doc).
  - `pub struct FrameSignals { measured: bool, chi: Option<f64>, ecc: Option<f64>, top_axis: Option<f64>, fwhm: Option<f64>, stars: Option<f64>, background: Option<f64>, mid_exposure_jd: Option<f64>, site: Option<Site>, target: Option<RaDec> }`. `Site { lat_deg, lon_deg, height_m }` as at 3aaab3a (`verdict/ephemeris.rs:36`); the catalog stores no elevation, so core passes `height_m` 0.0 (Task 19v1, `signals_of`; V2 Step 9 reports the difference it makes) (F3 #9).
  - `pub enum Verdict { NotMeasured, Trailed, Defocused, BrightSky }` with `pub fn withholds(self) -> bool` (NotMeasured, Trailed → true; Defocused, BrightSky → false; owner, 2026-12-12) and `pub fn makes_unusable(self) -> bool` (NotMeasured, Trailed, Defocused → true; BrightSky → false). `withholds` decides which figures a frame loses (the union over its verdicts); `makes_unusable` decides `frame_verdict`.
  - `pub enum Reason { FewerThanTenVoters, Eccentricity, ChiZ, MoreOvalThanPeers, LoneEccentricity, LoneAxis, SofterThanNight, Twilight, Moonlight, LowInTheSky, Unknown }`, each with `as_str` (`snake_case`).
  - `pub struct Judgement { pub verdicts: Vec<(Verdict, Vec<Reason>)>, pub evidence: Evidence }`; `Evidence` keeps 3aaab3a's fields and adds `ecc_peers_median: Option<f64>`, `ecc_excess: Option<f64>`, `shape_frames: usize`, `target_alt_deg: Option<f64>`.
  - `pub fn judge_night(own_night: &[FrameSignals], shape: &[FrameSignals]) -> Vec<Judgement>` (one per `own_night` frame, in order; `shape` holds the frame's all-nights shape peers, the own night's frames among them).
  - `pub fn target_altitude_deg(jd_utc: f64, site: &Site, target: &RaDec) -> f64`.
  - `pub fn focus_reference(night_figures: &[f64]) -> Option<f64>` (the `FOCUS_BEST_PERCENTILE` 20th percentile of the values by nearest rank; `None` under `MIN_GROUP` nights). There is no `night_is_soft` and no margin: a night is never judged soft (owner, 2026-12-13).
- **Port notes** (controller, 2026-12-12, V2): `target_altitude_deg` precesses the J2000 RA/Dec to the date by the IAU 1976 precession (Lieske, J. H., Lederle, T., Fricke, W. & Morando, B. 1977, "Expressions for the precession quantities based upon the IAU (1976) system of astronomical constants", A&A 58, 1–16; cited in the module's `References`), else it reads up to 0.3° off. The ephemeris equals 3aaab3a to the last bit on macOS only (the release build fuses the sin/cos pairs), so its tests compare with a tolerance of 1e-9 degrees, never bit-equality. A missing background ratio blocks Defocused (V2: 0 frames).
- The rules (spec §5.9; statistics over the group's measured frames that carry the signal, the frame included; a group with fewer than `MIN_GROUP` measured frames carrying that rule's signal does not run its rule, for the own-night and the shape peers alike, F3 #14):
  - Not measured: `!measured` → `(NotMeasured, [FewerThanTenVoters])`, and nothing else.
  - Trailed, any of: ecc ≥ 0.88 (`Eccentricity`); with ≥ 5 own-night measured frames carrying chi, chi's robust z among them ≥ 5.6 (`ChiZ`; own-night peers, V2); with fewer, ecc ≥ 0.88 (`LoneEccentricity`) or top_axis ≤ 0.47 (`LoneAxis`) in chi-z's place; with ≥ 5 shape peers measured and carrying ecc, ecc − their median ecc ≥ 0.10 (`MoreOvalThanPeers`; no absolute floor, V2).
  - Bright sky: with ≥ 5 own-night measured frames carrying a background, background / their median ≥ `BRIGHT_SKY`; reason twilight (sun > −18°), else moonlight (moon > 0°), else low in the sky (altitude < `LOW_ALT_DEG`, a label only), else unknown (also with no time or site).
  - Defocused: with ≥ 5 own-night measured frames carrying FWHM and stars, and a background ratio under `BRIGHT_SKY`, FWHM ≥ 1.34 × and stars ≤ 0.70 × their medians (`SofterThanNight`).
  - Several verdicts may stand; their order in the list is NotMeasured, Trailed, Defocused, BrightSky.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn a_trailed_frame_with_few_voters_reads_trailed_not_not_measured() { /* measured with 53 voters, ecc 0.927 → Trailed only */ }
#[test] fn a_frame_under_ten_voters_reads_not_measured_only() {}
#[test] fn a_night_of_four_frames_takes_the_lone_frame_rules() { /* no ChiZ, no BrightSky, no Defocused; top_axis 0.45 → LoneAxis */ }
#[test] fn the_relative_rule_reads_the_shape_peers_at_0_10() { /* excess 0.10 fires, 0.099 does not */ }
#[test] fn chi_z_reads_the_own_night_peers() {}
#[test] fn a_soft_frame_on_a_bright_sky_is_bright_sky_not_defocused() {}
#[test] fn a_bright_and_trailed_frame_carries_both() {}
#[test] fn only_not_measured_and_trailed_withhold() { /* Defocused and BrightSky do not (owner, 2026-12-12) */ }
#[test] fn a_defocused_frame_is_unusable_and_a_bright_sky_frame_is_not() {}
#[test] fn the_sky_reason_order_is_twilight_moonlight_low_unknown() {}
#[test] fn no_site_gives_unknown() {}
#[test] fn target_altitude_matches_the_reference_table() { /* V2's alt_bs.py rows within 0.05 deg */ }
#[test] fn the_ephemeris_matches_astropy_on_v1b_rows() { /* sun 0.012, moon 0.156 deg, illumination 0.0014 (V1b's table); equal to 3aaab3a within 1e-9 deg, never bit-equal */ }
#[test] fn target_altitude_precesses_to_the_date() { /* a row at 0.3 deg off without the precession */ }
#[test] fn a_missing_background_ratio_blocks_defocused() {}
#[test] fn the_focus_reference_is_the_20th_percentile_nearest_rank_and_none_under_five_nights() {}
```

- [ ] **Step 2: Run** `... star_measure::verdict`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: The judge's identity** (R-c). `star_dump --judge port/ref3/judge/in.tsv > port/out/judge.tsv`, then `cmp_port.py --judge port/ref3/judge/out.tsv port/out/judge.tsv`: the evidence columns `differ 0`. Then `judge_ref.py` on the same table: the `verdicts` column equal on every row. Then on V2's `signals.tsv` with its peers and its `ra dec` columns: equal on every row, the "low in the sky" reasons included (the ephemeris-dependent floats compare within 1e-9 degrees, never bit-equal: 3aaab3a's bits hold on macOS only). Save `port/identity-judge.txt`.
- [ ] **Step 6: Commit** `feat(star_measure): bad-frame verdicts with reasons against peer groups (starloom #5)`.

**Acceptance:** the tests pass; the evidence equals 3aaab3a's; the verdict sets equal V2's reference judge.

### Task 9: rustafits gates on release-profile code (no publish)

Model: sonnet; Step 1 (B6) is dispatched apart as a `haiku` proof run with the fixed gate ×1.15. Spec §8.3 B6, §10 (the flake), §4.10.

**Files:**
- Create: `~/.athenaeum-acc/detect-bench/port/tools/b6_cost.sh`. It interleaves `star_dump --runs 3 --max-stars 9000` (the branch head, `--release`) with `b6_ref-456fa4d --runs 3`, as r n r n, in two sessions, after the quiet check (SPEC r2 controller decision 8). Its exit rule is the spec's statistic (§8.3 B6; F3 #18): per session, each binary's time is the median of its 3 runs of the summed 31 frames, and the ratio is the port's median over `b6_ref-456fa4d`'s; it exits 0 when the ratio is ≤ 1.15 in both sessions, else 1, and prints the table either way.
- Create: `b6_ref-456fa4d`, a timing example built `--release` on Task 0c's `src-456fa4d/` tree: the released `measure_plane`, `Mode::All`, Auto, cap 9000, with `star_dump`'s frame loading; the binary named by its commit. The probe's production columns (`oy_probe-3aaab3a`'s `prod_*`) are run in the same session and reported beside, not judged.

- **Timing notes from Phase 1** (controller, 2026-12-13; Tasks 6x, 7b): the record's fused `build_d` was not ported; `lm` allocates per call; `lm` makes one extra normal-matrix pass (`lm.rs`); one pool install runs per 256-seed chunk. The chunk size changes no output (the cut is a scan in visit order), so an adaptive or smaller last chunk is a pure time change: this task may take it on timing evidence, with the 1-vs-4-thread test and the identity re-run as its proof (Appendix A's 256 stays the default until then).

- [ ] **Step 1: Run B6.** Expected: `b6_cost.sh` exits 0 (the median-of-3 ratio ≤ 1.15 in each of the two sessions; a single noisy run does not stop the task). Table, each binary named, to `port/b6-release.txt`. Exit 1: STOP, report the table.
- [ ] **Step 2: Flake check.** `cargo test -p rustafits --lib star_measure` 5 times with default test threads: 0 failures each run (the `diag-oy` flake is gone with the statics, spec §10).
- [ ] **Step 3: No global switch.** `grep -rn 'static .*Atomic\|env::var' src/star_measure` finds nothing.
- [ ] **Step 4: rustafits gate.** `cargo test -p rustafits` with and without `--features debug-pipeline`; `cargo publish -p rustafits --dry-run --allow-dirty` (nothing published); no new default-build warning.
- [ ] **Step 5: Linux and Windows rows.** With the owner's word, push `feat/one-yardstick` to the rustafits remote (a branch, never `main`, never a tag). Paste the Linux and Windows rows of `prep_bits_are_pinned` and `the_fixture_bits_are_pinned_per_platform` from the CI logs; push that commit.
- [ ] **Step 6: Keep** the scripts and results under `detect-bench/port/` (no commit).

**Acceptance:** B6 ≤ ×1.15 (median of 3) in both sessions against a 456fa4d build; the gates are green on macOS, Linux and Windows; nothing is published.

---

## Phase 2 — starloom (branch `feat/one-yardstick` on #4)

Model for every Phase 2 task: sonnet. Shared commands: `CARGO_TARGET_DIR=target-agent cargo test -p starloom --features cli,test-support`; the layer runs of the README (`--no-default-features`, `engine`, `stack`, `ts`). Through Task 24c the workspace patches rustafits and solvemyastro to their submodule heads by path; starloom's requirements change only in Task 17. Every commit builds starloom with `--features cli,test-support` and runs its suite (Global Constraints; F3 #1). starloom meets rustafits' Task 8 head in Task 11a, whose commit carries the smallest repair at every starloom site that calls a removed rustafits item or an item 11a deletes; Tasks 11b, 11c and 12–16 then make each site right with their own tests.

### Task 11a: The Measure stage — one list per frame

> **Size guard (controller, 2026-12-12).** 11a stays one task: after Task 8 every starloom caller of the old rustafits paths switches in one compiling commit. Its handoff lists every caller. If the implementer's context passes ~200k, it stops at a caller boundary and reports; the controller then splits the rest behind a temporary starloom shim that the last part deletes.

Spec §5.2 (the measurement, not measured is explicit, Horvitz–Thompson sums), §5.4 (PSF-family weight per frame), §11 (the host's gain).

**Files:**
- Modify: `starloom/src/stacking/measure.rs`.
  - `MeasureOptions` (:39–94) keeps `max_stars` (the stacking limit, from the config; no default here) and `detection_sigma`; loses `psf_model`, `seed_prefilter`, `seed_source`, `seed_threshold`, `structure`, `population`, `fit_stars`.
  - `measure_frame_full` (:1695) takes `mosaic: Option<MosaicInput<'_>>`, drops `seed_source`, and returns `(FrameMeasurement, Vec<StarFit>)`. Mono: `sm::measure_plane` (White) with `MeasureOptions::with_limit(opts.max_stars)`; OSC: `sm::green::measure_green_sites` on the mosaic; a 3-plane frame without a mosaic: plane 1.
  - `ChannelMeasurement`: `fwhm_px`, `eccentricity` and `beta` become `Option<f64>` (`None` = not measured; `beta` may be `None` on a measured frame); `stars_fitted`, `stars_unsaturated`, `tflux`, `tmean_flux` become `f64` Horvitz–Thompson sums (Σ w over the accepted kept fits; Σ w over those not saturated; Σ w · signal; each kept fit's winsorized mean flux × its weight, the winsorization over the kept fits as today); it gains `whole: bool` and `pub fn withhold(&mut self)` (sets `fwhm_px`, `eccentricity`, `beta` to `None`). Old payloads decode (`#[serde(default)]`; removed fields ignored).
  - The star-derived fields come from the one list and are equal on every channel of an OSC frame; the noise-family fields stay per plane; `psf_signal_weight` and `psf_snr` (:1531–1537) once per frame (green-site noise for OSC) on every channel.
  - Delete `measure_planes_pass1/2`, `PlanesPass1`, `FramePass1`, `measure_frame_pass1_gain`, `measure_frame_pass2`, `check_pass1_head`, the pass-1 test hooks (:1918–1978), `SeedOverride`, `Detector` / `resolve_detector`, `adapter_head`'s seed sources (:1249–1426), `beta_own`, `beta_own_at_cap`, `field_width_at_floor`. `MEASURE_STAGE_VERSION = 2`.
- Delete: `starloom/src/stacking/{pass1_artifact.rs, structure.rs, prefilter.rs}`.
- Modify, the smallest repair in the same commit (F3 #1): every other starloom caller of a removed rustafits item or of an item deleted above, so that nothing is left calling what is gone. At least `pipeline/measure.rs` (the one pass in place of the two-pass call), `pipeline/normalize.rs` and `ln/` (the one fit, no β), `integrate.rs` and `drizzle/mod.rs` (no width hint), `config.rs` and `cli/args.rs` (a removed field is no longer set), `pipeline/formats/measure_report.rs`, `pipeline/versions.rs` (`PASS1_ARTIFACT_VERSION`'s entry) and `register/frame.rs`. Each is named in the commit body with the task that finishes it (11b, 11c, 12, 14, 15, 16).
- Modify: `starloom/src/stacking/psf_signal.rs`. Delete `group_beta` (:91), `fit_stars_with_beta` (:64), `PsfModelTs` (:30) and the `PsfModel`, `AUTO_BETAS`, `AUTO_SAMPLE`, `frame_shape` re-exports.
- Modify: `starloom/src/stacking/star_measure_identity.rs`. Reduced to `module_measure_equals_the_adapter_bit_for_bit` on the one path.
- **Notes from Phase 1** (controller, 2026-12-13; Tasks 7x and 7y, DOMAIN RULINGS r1 and r2, R6-REVERT):
  - rustafits' `MeasureOptions` has no `noise` and no `sky`: the plane computes its own. The adapter's `MeasureOptions` drops them too, and the Median3 arm's precomputed noise model goes (cost if wrong: time, not numbers).
  - `adapter_tail`, `fixture_star` and core's `examples/star_probe.rs` read `SeedOutcome`: `FitDiagnostics.lm_iters` / `lm_evals` are gone (the counts live on `SeedOutcome`).
  - `aperture_correction`, `aperture_se` and `aperture_stars` come from the new `PlaneMeasurement` (the applied values; an OSC mosaic reads its `reported_aperture_*`). They are `None` under 10 voters (no ring read): `None` there is not "floor".
  - `mean_flux_rejected` comes from `signal_totals` (kept) when this task builds the Horvitz–Thompson sums. `timings` are Task 9's phase timings: filled here, or left 0 until Task 9.
  - **The domain of a plane** (DOMAIN RULING r1, host part; r2, the function; spec §4.3). A plane starloom calibrated (any master applied) is passed `Calibrated` with the host's gain: the cell estimate is not valid on flat-divided data. A plane it did not calibrate takes the file's domain from rustafits' one function (integer samples `RawAdu`, float samples `Calibrated`). A float Bayer file is measured as `Calibrated`, as the probe does.
  - **None, not 0** (spec §8.2): `snr_weight`, `psf_signal` and the HFR, SNR, flux and peak medians may be `None` on a measured frame. starloom reads `None` as not measured for that figure, never as 0.
  - **R6-REVERT check.** The record has extended voters vote and sit in every frame figure (spec §4.5). The released `StarFlags::in_common_set()` leaves an extended star out unless `SIBLING_POINT`, and `in_statistic()` leaves it out always. Check what `common_set.rs` does with an extended voter on the new list, and pin it by a test (`an_extended_voter_in_the_common_set_is_decided_by_a_test`); a change of the common set's rule is the controller's ruling, never a silent repair.

**Interfaces:**
- Consumes: Tasks 7a–8's `measure_plane`, `green::measure_green_sites`, `FrameAggregates`, `StarFlags::{VOTER, BLOCK}`, `StarFit::weight`, `PlaneMeasurement::whole`, `MeasureOptions::with_limit`.
- Produces: `pub struct MosaicInput<'a> { pub path: &'a Path, pub pattern: BayerPattern }`; `pub fn measure_frame_full(path: &Path, mosaic: Option<MosaicInput<'_>>, opts: &MeasureOptions, pool: Option<&Arc<rayon::ThreadPool>>, cancel: &AtomicBool, gain: Option<f64>) -> Result<(FrameMeasurement, Vec<StarFit>), IntegrationError>`; `pub const MEASURE_STAGE_VERSION: u32 = 2`; `ChannelMeasurement::withhold`.

- [ ] **Step 1: Write the failing tests:** `a_mono_frame_is_measured_as_one_white_plane`, `an_osc_frame_is_measured_on_its_mosaic_green_sites`, `a_three_plane_frame_without_mosaic_is_measured_on_plane_1`, `osc_channels_carry_the_same_star_fields_and_their_own_noise`, `a_frame_under_ten_voters_has_no_fwhm_eccentricity_or_beta`, `counts_and_sums_are_weight_sums_and_equal_plain_counts_when_whole` (whole: `to_bits` equal to the plain count; binding at N 50: Σ w), `the_host_gain_equals_the_record_gain_on_a_calibrated_file` (EGAIN 0.25 and `ATH_CSCL` 65535 give the probe's `--egain-cal` gain; spec §11), `the_host_gain_is_pinned_on_the_corpus_files` (the `gain_e_per_unit` the host hands in on the calibrated corpus files equals `port/ref3/N9000/corpus.tsv`'s `gain`; dev Mac only, skipped elsewhere).
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the shared command, the whole suite. Expected: it builds; this task's tests pass; every other failing test is listed in the commit body with its task (11b, 11c, 12–16).
- [ ] **Step 5: Commit** `feat(measure)!: one star list per frame (#5)`.

**Acceptance:** the tests pass; `grep -rn 'group_beta\|pass1_artifact\|SeedSource' src/stacking/measure.rs src/stacking/psf_signal.rs` is empty.

### Task 11b: The stacking config and the `.athf` file

Spec §5.2 (`.athf` v4), §6 (the stacking limit), §7.

**Files:**
- Modify: `starloom/src/stacking/config.rs`.
  - `MeasurementConfig` (:27) keeps the detection threshold and `max_stars` (key `maxStars`, the stacking star limit counted in voters, default 9000; a value outside 10..=1 000 000 is refused with its error, logged).
  - `MeasurementConfigWire` (:121) still accepts `psfModel`, `seedSource`, `seedDetector`, `seedThreshold`, `seedPrefilter` and `fitStars`, and drops them.
  - Delete `MIN_FIT_STARS`, `resolve_fit_stars`, `SeedSource`, `legacy_seed_source`.
  - `measurement_subtree` and `fold_measure_stage_version` fold version 2 and the star limit.
- Modify: `starloom/src/stacking/fits_artifact.rs`. `FITS_ARTIFACT_VERSION = 4`; `FIELDS_PER_RECORD = 16` (adds the vote SNR and the weight, both f32); flag bits `VOTER = 32` (bit 5), `BLOCK = 64` (bit 6), `GAUSSIAN = 128` (bit 7); the other fields and bits keep their places; the file header gains the frame's `whole` flag. `read_fits` refuses any other version with its error.

**Interfaces:**
- Produces: `pub const FITS_ARTIFACT_VERSION: u16 = 4`; `pub struct FitsArtifact { pub whole: bool, pub fits: Vec<StarFit> }` (or the existing reader's return gains `whole`).

- [ ] **Step 1: Write the failing tests:** `athf_v4_round_trips_the_vote_snr_the_weight_the_bits_and_whole`, `an_athf_v3_file_is_not_read_as_v4`, `a_stored_config_with_removed_fields_decodes` (all six names; the measurement hash moves once), `the_star_limit_folds_into_the_measure_stage_hash`, `a_star_limit_of_9_is_refused`, `the_stacking_star_limit_defaults_to_9000`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(config)!: the stacking star limit and .athf v4 (weight, block bit, whole)`.

**Acceptance:** the tests pass; `grep -rn 'SeedSource\|resolve_fit_stars' src` is empty.

### Task 11c: The pipeline layer, the mosaic predicate and the CLI

Spec §5.2 (the second predicate), §5.7.

**Files:**
- Modify: `starloom/src/stacking/run_helpers.rs`. Add `pub fn keeps_mosaic_for_measure(osc: bool, debayer_osc: bool) -> bool` ("an OSC frame being debayered keeps its calibrated mosaic for Measure") beside `wants_cfa_mosaic` (:38), with its own doc as the one place for its condition. `wants_cfa_mosaic` keeps its meaning (drizzle's CFA deposit, `pipeline/drizzle.rs:134`).
- Modify: `starloom/src/pipeline/run.rs` (`keep_mosaic` :59 reads the new predicate) and `starloom/src/pipeline/calibrate.rs` (an OSC light being debayered always keeps `c_<stem>.fits`).
- Modify: `starloom/src/pipeline/measure.rs`. One pass only: delete what Task 11a's repair left of `run_pass1_and_spill` and :341–700's two-pass; Measure reads the mosaic for an OSC frame; the limit comes from the config.
- Modify: `starloom/src/pipeline/formats/measure_report.rs`. `group_beta` (:106) and `resolved_group_beta` (:152) go; `MEASURE_REPORT_VERSION = 2` (:25).
- Modify: `starloom/src/cli/args.rs`. The `--psf` sugar at :340–375 and :503–515 goes.

- [ ] **Step 1: Write the failing tests:** `the_pipeline_keeps_the_mosaic_of_every_debayered_osc_light`, `wants_cfa_mosaic_is_unchanged_for_drizzle` (bayer off → no CFA deposit), `a_measure_report_v1_is_refused`, `measure_report_v2_has_no_group_beta`, `the_psf_flag_is_gone`, `a_pipeline_frame_under_ten_voters_is_not_measured`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the shared commands. Expected: green, except the stage golden rows `measure`, `register`, `ln_model`, `integrate`, `snr_gain`, `pipeline` (Task 16's).
- [ ] **Step 5: Commit** `feat(pipeline)!: one-pass Measure, the mosaic kept for Measure, measure.json v2`.

**Acceptance:** the tests pass; `grep -rn 'group_beta\|pass1_artifact\|SeedSource' src` is empty.

### Task 12: Registration from the list

Spec §5.3.

**Files:**
- Modify: `starloom/src/stacking/register/detect.rs`. Delete `luminance` (:51) and `detect_stars` (:80). `stars_from_fits` (:239) reads the list's weight-1 fits chosen by the stored flags: every accepted fit when `whole`, the fits with `BLOCK` otherwise; never a test of a weight. `passes_register_cuts` (:190) is unchanged: 1 / `residual` ≥ 10 and the raw `StarFit::eccentricity()` ≤ 0.8, never the debiased one.
- Modify: `starloom/src/stacking/register/frame.rs`. `reference_stars` (:152) and `detect_frame_stars` (:229) read the list for every frame; drop `read_planes`' luminance path (:181–186, :266–271).
- Modify: `starloom/src/pipeline/register.rs`. `frame_fits` (:141) reads `.p0.athf` for every frame, with no detection fallback (:152–155, :403, :586).

**Interfaces:**
- Consumes: Task 11b's `.athf` v4 (`whole`, `BLOCK`).
- Produces: `pub fn stars_from_fits(fits: &[StarFit], whole: bool, cfg: &DetectionConfig) -> Vec<RegStar>`; unchanged `register` entry points. A frame under `MIN_INLIERS` usable list stars returns today's too-few-stars error.

- [ ] **Step 1: Write the failing tests:** `osc_registration_reads_the_list_in_native_pixels` (a known 3.25 px shift on a mosaic pair recovered within 0.05 px), `a_binding_list_gives_registration_its_block_only`, `a_whole_list_gives_registration_every_accepted_fit`, `registration_cuts_read_the_raw_eccentricity`, `a_frame_with_too_few_list_stars_takes_the_too_few_outcome`, `the_sparse_subject_retry_of_4_still_registers` (#4's `tests/fixtures/sparse-subject-seed/`).
- [ ] **Step 2: Run** `cargo test -p starloom --features cli,test-support register`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(register)!: registration reads the frame's star list, mono and OSC`.

**Acceptance:** no `detect_fast_data` call remains in starloom; #4's tests are green.

### Task 13: Weights and the common set — one set per frame; not measured

Spec §5.2 (not measured is explicit: four paths), §5.4.

**Files:**
- Modify: `starloom/src/stacking/common_set.rs`. One member per frame (`MemberPlane` :62 → `MemberFrame`); `APERTURE_SUM_PLANES` (:200) goes, the flux is the list's `signal`; candidates are the weight-1 voters by the stored flags (every voter when whole, the `BLOCK` voters otherwise); when any member is not whole, the candidates and the warning share (`COMMON_WARN_SHARE` 0.6, :53) use the anchor's block; the isolation is 6 × the frame figure; the SNR screen (20), `match_member` (:316), `COMMON_MIN_STARS` 20 and `COMMON_MIN_PRESENCE` 0.9 unchanged; `pick_anchor`'s median-count gate (:161–164) reads the weighted `stars_unsaturated`.
- Modify: `starloom/src/stacking/weights.rs`. `psf_measured` (:168) = `fwhm_px.is_some()`; `formula_weight` (:154, :180–194) gives an absent FWHM or eccentricity no credit and leaves the frame out of the group's ranges; selection's `max_fwhm_px` and `max_eccentricity` (:384–396) never pass an absent figure (the frame is left out with the reason "not measured"); `min_stars()` (:397–401) reads the weighted count.
- Modify: `starloom/src/pipeline/weights.rs`. `read_member_fits` (:103) reads plane 0 and `whole`; `reweigh` (:300) computes the PSF-family weight once per frame (green-site noise for OSC) and writes it to every channel.

- [ ] **Step 1: Write the failing tests:** `an_osc_group_builds_one_common_set_per_frame`, `psf_signal_weight_is_equal_on_every_channel_of_an_osc_frame`, `noise_weights_stay_per_channel`, `a_bound_member_makes_the_common_set_use_the_anchors_block`, `a_not_measured_frame_is_not_psf_measured`, `a_not_measured_frame_gets_no_fwhm_or_ecc_credit_and_stays_out_of_the_ranges`, `a_set_fwhm_cap_never_passes_an_absent_figure` (and the eccentricity cap; reason "not measured"), `a_not_measured_frame_is_not_ranked_sharpest`, `min_stars_reads_the_weighted_count`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(weights): one common star set and one PSF weight per frame; not measured is explicit`.

**Acceptance:** the tests pass; `rej.rs` is unchanged.

### Task 14: Local normalization from the list

Spec §5.5.

**Files:**
- Modify: `starloom/src/stacking/ln/mod.rs`. `LnScaleSeeds::Measured` (:112) reads the frame's list (every kept fit, sorted by flux) for every plane; the detection fallback `relative_scale_against(_masked)` (:1239–1262) goes, and under `MIN_MATCHES` (20) LN takes its existing too-few outcome; `LN_MODEL_VERSION = 6` (:98).
- Modify: `starloom/src/stacking/ln/scale.rs`. `relative_scale_from_seeds_core` (:1910) calls `sm::fit_stars_at` without β (:1990); `PreparedReferenceChannel::build_with` (:1215) uses the same fit; delete `relative_scale_against_core` (:1435), `detect_seeds` (:410), `to_seed` (:437).
- Modify: `starloom/src/stacking/integrate.rs`. `LocalNormalizationConfig.psf_model` (:301) is accepted on decode and dropped.
- Modify: `starloom/src/pipeline/normalize.rs`. `reference_psf` (:102) and the group-β plumbing (:399, :556–560) go; `load_fits` (:165) reads `.p0.athf`.

- [ ] **Step 1: Write the failing tests:** `ln_seeds_come_from_the_frame_list_on_every_plane`, `ln_refits_with_the_one_fit`, `a_config_with_local_psf_model_decodes`, `a_frame_under_min_matches_takes_the_too_few_outcome`, `ln_model_version_is_6`, `the_ln_hash_folds_no_beta`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass. `grep -rn 'beta' src/stacking/ln src/pipeline/normalize.rs` finds no reader of a frame β.
- [ ] **Step 5: Commit** `feat(ln)!: LN seeds and refits from the one list (LN_MODEL_VERSION 6)`.

**Acceptance:** the tests pass; no `PsfModel` remains in `ln/`.

### Task 15: Masters, drizzle and the SNR gain

Spec §5.6.

**Files:**
- Modify: `starloom/src/stacking/integrate.rs`. The master measure (:2264–2311) runs the one path (Mixed, no event mask) at the stacking limit, on plane 1 for a colour master; `paired_snr_gain` (:1211–1264) measures the crop and the warped best sub the same way, with no hints; `gain_width_hints` (:1099) and `best_sub_width_hints` (:1068) go; `SNR_GAIN_VERSION = 3` (:626).
- Modify: `starloom/src/stacking/drizzle/mod.rs:1337` (the drizzled master likewise) and `starloom/src/pipeline/{stack.rs:453, drizzle.rs:383}`.

- [ ] **Step 1: Write the failing tests:** `an_rgb_master_is_measured_on_its_g_plane`, `a_master_takes_the_stacking_limit`, `the_snr_gain_passes_no_width_hint`, `snr_gain_version_is_3`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(integrate): masters and the SNR gain on the one path (SNR_GAIN_VERSION 3)`.

**Acceptance:** the tests pass.

### Task 16: Goldens, versions, docs, CI rows

Spec §7, §8.4.

**Files:**
- Modify: `starloom/tests/stage_goldens.rs` (`GOLDENS` :89–158, `PIPELINE_VERSIONS` :1193): the `pass1_artifact` row goes; `measure`, `register`, `ln_model`, `integrate`, `snr_gain`, `pipeline` re-keyed to MEASURE 9 and MEASURE_STAGE 2, LN_MODEL 6, SNR_GAIN 3, FITS_ARTIFACT 4; `fits_artifact_format` version 4.
- Modify: `starloom/src/pipeline/versions.rs`. `all_versions` (:26–47) drops `PASS1_ARTIFACT_VERSION`; `MEASURE_REPORT_VERSION` (:38) reads 2; its test (:72–99, :83) follows.
- Modify: `starloom/tests/{pipeline_e2e.rs, pipeline_pool.rs}`. The two-pass and group-β assertions (pipeline_e2e :1135, :1263, :1393, :1610, :2112, :2437; pool :136) go.
- Modify: `starloom/README.md`, `starloom/CHANGELOG.md` (one unreleased section for #4 and #5), `starloom/CLAUDE.md` (the versions paragraph: `PASS1_ARTIFACT_VERSION` retired, `MEASURE_REPORT_VERSION` 2).

- [ ] **Step 1: Run** `cargo test -p starloom --features cli --test stage_goldens -- --nocapture`. Paste the aarch64-macos rows.
- [ ] **Step 2: Linux and Windows rows.** The controller's route (spec §8.4): a CI-only commit on the pushed branch carrying `[patch.crates-io] rustafits = { git = "<rustafits remote>", rev = "<feat/one-yardstick head>" }` (the branch is still 1.10.0, so one copy resolves); it is dropped before Task 17's merge and never reaches `main`. The `-rc.1` route only if the owner asks for it. Push with the owner's word; copy the rows from CI's "Stage golden rows of this platform" step.
- [ ] **Step 3: Run** every layer as the README lists. Expected: green on the three platforms.
- [ ] **Step 4: Commit** `test: stage goldens for the one yardstick; docs (#4, #5)`.

**Acceptance:** CI is green on Linux, macOS and Windows; nothing is merged into starloom's `main`, tagged or published.

---

## Phase 3 — Athenaeum (branch `feat/one-yardstick`)

Shared commands: `CARGO_TARGET_DIR=target-agent cargo test -p athenaeum-core <filter>`; `npm test -- <file>`. Models: Rust tasks sonnet (`rust-engineer`); UI tasks sonnet (`frontend-dev`). Order (F3 #1): the stacking run first (Tasks 18, 21a, 21b, 21c1, 21d, 21e), then the catalog (19a, the `star_metrics` ruling, 19, 19b1, 19b2, 19v1, 19v2), stacking's catalog verdicts (21c2), the frontend (20, 20b1, 20b2, 22) and the docs (23). Task 18's commit makes the workspace build against the branch heads, so every later task's tests run (Global Constraints).

### Task 18: Pointers, the tripwire and the compile repair

> **Size guard (controller, 2026-12-12).** As Task 11a's: one compiling commit, every caller listed in the handoff, a stop at ~200k context with the rest split by the controller.

Model: sonnet (`rust-engineer`; compiler-driven). Athenaeum meets both branch heads here, once (Global Constraints; F3 #1).

**Files:**
- Modify: the submodule pointers `rustafits`, `starloom`, `solvemyastro` (branch heads during development; released tags from Task 25).
- Modify: `crates/athenaeum-core/tests/starloom_versions.rs`: `ALIGN_VERSION` 2, `LN_MODEL_VERSION` 6, `SNR_GAIN_VERSION` 3, `FITS_ARTIFACT_VERSION` 4, `MEASURE_STAGE_VERSION` 2; the `PASS1_ARTIFACT_VERSION` import and assertion go; the `MEASURE_STAGE_VERSION` message drops its pass-1 sentence.
- Modify: `crates/athenaeum-core/src/stacking/measure.rs:14–29`. The re-exports of removed starloom items go.
- Modify, the smallest repair at every site `cargo check --workspace`, `cargo check -p athenaeum-core --examples` and `cargo test -p athenaeum-core --no-run` name (F3 #1), each named in the commit body with the task that finishes it:
  - the run: code whose starloom callee is gone is deleted (the two-pass branches of `run/measure.rs`, `run/two_pass.rs` and `two_pass_tests.rs`, `Fixed(group_beta)` in `run/normalize.rs`, `pass1_hash_for`, `pass1_own_betas`, `gate_measure_betas`, `field_width_at_floor`, the seed-source and fitStars tests); the one pass is called with today's arguments; a weighted count is read where a `usize` was. Tasks 21c1, 21d and 21e make the run right.
  - Analysis: `frame_options()` drops `psf_model`; `map_measurement()` maps the new `FrameSummary` onto today's columns (an absent figure stored as today's `no_stars` 0.0, `frame_verdict` `no_stars` when not measured) until Tasks 19a and 19.
  - **The domain of an Analysis file** (DOMAIN RULING r2; spec §4.3; controller, 2026-12-13, SPEC7). Analysis stops passing every file as `RawAdu`: it takes each file's domain from rustafits' one function (integer samples `RawAdu`, float samples `Calibrated`; the header gain is the stated gain), the function `star_dump` uses. A float Bayer file is `Calibrated`.
  - **None, not 0** (spec §8.2): a measured frame's `FrameSummary` may carry `None` for `snr_weight`, `psf_signal` or an HFR, SNR, flux or peak median. The interim mapping writes such a figure as absent, never as a computed 0; today's `no_stars` 0.0 belongs to a frame that is not measured. Task 19a and Task 19 store the NULL.
  - The examples (`crates/athenaeum-core/examples/`) until Task 21e.

- [ ] **Step 1: Re-pin** the tripwire; run `cargo test -p athenaeum-core --test starloom_versions`. Expected: FAIL until the pointers move, then PASS.
- [ ] **Step 2: Repair.** `cargo check --workspace` and `cargo check -p athenaeum-core --examples`; the smallest change at each site above until both build.
- [ ] **Step 3: Run** `cargo test -p athenaeum-core`. Expected: it builds and runs; every failing test is listed by name in the commit body with its task (21c1, 21d, 21e, 19a, 19; the TS contract with Tasks 20 and 22).
- [ ] **Step 4: Commit** `chore: point rustafits, starloom, solvemyastro at the one-yardstick branches; re-pin the tripwire; the smallest repair`.

**Acceptance:** the tripwire is green against the branch heads; the workspace and core's examples build; core's suite runs, every failing test named with its owner.

### Task 21a: Calibrate keeps every OSC mosaic

Spec §5.2.

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/run/calibrate.rs`. `calibration_opts.keep_mosaic` (:434) reads `keeps_mosaic_for_measure`; the `calibrated_mosaic` artifact row is written for each OSC light being debayered; the Bayer-drizzle notice (:943) is unchanged.
- Modify: `crates/athenaeum-core/src/stacking/plan.rs`. The cache gate's mosaic freshness reads the new predicate beside `wants_cfa_mosaic` (:1334), which keeps deciding drizzle's deposit.

- [ ] **Step 1: Write the failing tests:** `every_osc_light_keeps_its_calibrated_mosaic`, `a_cached_osc_light_without_a_mosaic_row_is_recalibrated`, `drizzle_without_bayer_still_deposits_from_the_debayered_frame`, `a_mono_light_keeps_no_mosaic`.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking::run::calibrate stacking::plan`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(stacking): Calibrate keeps the calibrated mosaic of every OSC light`.

**Acceptance:** the tests pass; drizzle's behaviour is unchanged.

### Task 21b: The Prepare path

Spec §5.2 (SPEC r2 controller decision 4, F3).

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/run/prepare.rs` (:165–235). `keep_mosaic` reads the new predicate for a frame Prepare debayers (`PrepareAction::Write { debayer: Some(_) }`); `mosaic_fresh` and `expected_mosaic` keep their rules.
- Add to the same file one function that tells Measure what a prepared frame is (used by Task 21c1): mono → one White plane; an OSC frame Prepare debayered → its kept mosaic with its Bayer pattern; a `cfa__` group with the debayer off (`plan.rs:1347`) → the mosaic with its Bayer pattern, never a White mono plane; an `osc__` group with the debayer off → an RGB image, measured on G. An in-place light (`PrepareRead::InPlaceFits`): the mosaic row names the user's own file, no copy; a zip frame: extracted and detached into `prepared/` (`detach_zip_source`), its mosaic an own file.

- [ ] **Step 1: Write the failing tests:** `a_cfa_group_frame_is_handed_to_measure_as_a_mosaic`, `an_osc_group_three_plane_file_is_handed_to_measure_as_rgb`, `an_in_place_osc_light_keeps_no_extra_mosaic`, `a_zip_osc_frame_keeps_its_mosaic_in_prepared`, `a_prepared_osc_light_without_a_mosaic_row_is_prepared_again`.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking::run::prepare`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(stacking): Prepare keeps the mosaic for Measure; cfa__ and osc__ groups named for Measure`.

**Acceptance:** the tests pass; no Prepare case hands a mosaic to Measure as a White mono plane.

### Task 21c1: The Measure stage of the run — one pass

Spec §5.2. Split from r3's Task 21c, its one-pass half; the catalog-verdict half is Task 21c2, after the verdict pass (F3 #1).

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/run/measure.rs`. `stage_measure_with` (:132) runs one pass: what Task 18's repair has not already deleted of the `auto` branches (:158, :654), `measure_two_pass_prepare` (:1303), `measure_frame_pass1` (:1232), `measure_two_pass_rest` (:1591) and `measure_frame_pass2` (:1821) goes; pass the frame's `MosaicInput` when it has one (Calibrate: the kept mosaic, or the light itself with `debayer_osc` off; Prepare: Task 21b's answer) and the config's star limit; write `fits.0` only.
- Delete: `crates/athenaeum-core/src/stacking/run/two_pass.rs` and `two_pass_tests.rs`, unless Task 18's repair has.

- [ ] **Step 1: Write the failing tests:** `an_osc_light_with_debayer_off_is_measured_on_its_mosaic`, `a_cfa_group_mosaic_is_measured_on_its_green_sites`, `a_cached_measure_from_stage_version_1_is_recomputed`, `the_run_passes_the_stacking_star_limit`.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking::run::measure`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(stacking)!: the run measures one list per frame; OSC on the mosaic`.

**Acceptance:** the tests pass; no `group_beta` or `pass1` remains in `run/measure.rs`.

### Task 21d: Registration and normalization in the run

Spec §5.3, §5.5.

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/run/register.rs:357–530`. The list for every frame (mono and OSC read `fits.0` and its `whole` flag).
- Modify: `crates/athenaeum-core/src/stacking/run/normalize.rs` (:479, :675). No `Fixed(group_beta)`, no `group_beta_recorded`.
- Modify, core's readers of the weighted counts (spec §5.2's Horvitz–Thompson sums; F3 #15): `stacking/run/reference.rs:50` and `run/normalize.rs:327` (`min_stars()` as a reference-pick and LN-reference input) and `run/reweigh.rs:353` (what it copies from the common set). Rule: every comparison, ranking or tie-break reads the weighted value unrounded (`f64`); a count shown to the user (provenance, `run/output.rs`, the UI) is rounded to the nearest whole star (`f64::round`).

- [ ] **Step 1: Write the failing tests:** `an_osc_frame_registers_from_its_fits_0_list`, `a_run_with_one_starless_frame_finishes_and_names_it`, `no_stage_of_the_run_reads_a_frame_beta`, `the_reference_pick_reads_the_unrounded_weighted_count`, `provenance_shows_a_weighted_count_rounded`.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking::run`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(stacking): registration and LN in the run read the one list`.

**Acceptance:** the tests pass.

### Task 21e: Plan hashes, config pins, provenance, examples

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/plan.rs`. `measurement_hash_for` (:737) drops `measure_beta` and folds the star limit; what Task 18's repair left of `pass1_hash_for`, `pass1_own_betas` (:775) and `gate_measure_betas` (:804) goes; the stage-hash goldens (:9027–9110) re-pinned; the `fit_stars_*` tests (:9135, :9190) go.
- Modify: `crates/athenaeum-core/src/stacking/config.rs`. Re-pin the tests at :679, :1476, :1849, :1904, :2221, :2236, :2313; the fitStars tests (:2079–2190) and seed-source tests (:1791, :1849) go.
- Modify: `crates/athenaeum-core/src/stacking/provenance.rs:165–168` and `run/output.rs:199–200, :231`. `field_width_at_floor` goes (old summaries decode); `SummaryFrame.fwhm_px` / `eccentricity` show `None` for a not-measured frame, never `Some(0.0)`.
- Modify: `crates/athenaeum-core/examples/{ln_probe,measure_probe,ln_scale_probe,star_probe,weight_audit,zp_probe}.rs`. Finished from Task 18's repair.

- [ ] **Step 1: Write the failing tests:** `a_saved_preset_from_0_3_0_runs`, `provenance_shows_no_figure_for_a_not_measured_frame`.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking`. Expected: FAIL.
- [ ] **Step 3: Implement.** Re-pin the goldens and name each moved literal's cause in the commit body.
- [ ] **Step 4: Run** `cargo test -p athenaeum-core` and `cargo check -p athenaeum-core --examples`. Expected: green.
- [ ] **Step 5: Commit** `chore(stacking): re-pin plan and config hashes for the one list; provenance and examples`.

**Acceptance:** the core suite is green; no `group_beta` or `pass1` remains in `crates/athenaeum-core/src`.

### Task 19a: The schema, the model and the sync summary

Spec §5.1 (schema: two changes), §5.8 (absent, never 0), §5.9 (the plan picks the verdicts' storage); readings R-a, R-f, R-g; F3 #4, #5, #7.

**Files:**
- Modify: `crates/athenaeum-core/src/db/schema.rs`.
  - `rebuild_frame_analysis_for_absent_figures(conn)`: the 12-step rebuild in one transaction, as PC-8 rebuilt `star_metrics` (`db/schema.rs:2153`; the same pattern as `rebuild_stacking_tables_for_subjects` :418) (foreign keys off, copy, `foreign_key_check`, on; refused with an `error!` on violations). Runs when `pragma_table_info('frame_analysis')` shows `median_fwhm` `NOT NULL`; idempotent. New shape: `median_fwhm`, `median_eccentricity`, `median_snr`, `median_hfr`, `snr_weight`, `psf_signal`, `trail_r_squared` nullable (no default); a new column `frame_verdicts TEXT` (the JSON list with reasons, NULL when empty); `frame_verdict` keeps its type and its texts and now holds only the most severe verdict that makes a frame unusable (R-a; F3 #7); every other column, its name and `UNIQUE(frame_id)` as today. Copy rule: a row whose `frame_verdict` is `no_stars` gets NULL in those seven, keeps `frame_verdict` `no_stars` and gets `frame_verdicts` `[{"verdict":"no_stars","reasons":["legacy"]}]`; `trailed` / `defocused` rows keep their figures and their `frame_verdict` and get `frame_verdicts` `[{"verdict":"<v>","reasons":["legacy"]}]`; NULL stays NULL in both.
  - `star_metrics` gains `flags INTEGER` (nullable; old rows NULL).
  - New `frame_measurements` (R-a): `frame_id INTEGER PRIMARY KEY REFERENCES frames(id) ON DELETE CASCADE, measure_version INTEGER NOT NULL, measured INTEGER NOT NULL, voters INTEGER NOT NULL, median_fwhm REAL, median_eccentricity REAL, median_beta REAL, median_snr REAL, median_hfr REAL, snr_weight REAL, psf_signal REAL, trail_r_squared REAL, chi REAL, chi_n INTEGER NOT NULL, top_axis REAL, top_n INTEGER NOT NULL, extended_share REAL NOT NULL`.
  - New `verdict_dirty (frames_set_id INTEGER PRIMARY KEY)`: one row per frame set waiting for the verdict pass, `0` standing for the frames with no frame set (the fallback key). No foreign key (0 is no set); the pass drops a row whose set is gone (F3 #4). The rebuild seeds none: a pre-port row has no measurement, so nothing waits (F3 #11).
  - No `night_figures` table: the night figure is computed on read (Task 19v2; F3 #5; owner, 2026-12-13).
- Modify: `crates/athenaeum-core/src/models.rs`.
  - `FrameAnalysis` (:956): the seven figures become `Option<f64>`; `frame_verdict: Option<FrameVerdict>` stays, serialized under its key, and means the most severe verdict that makes a frame unusable; new `verdicts: Vec<FrameVerdictEntry>` (serde key `verdicts`, `#[serde(default)]`), the full list. `pub fn normalize_legacy(&mut self)`: when `verdicts` is empty and `frame_verdict` is set (an old sender or an old row), `verdicts` = `[{frame_verdict, [legacy]}]` and, for `no_stars`, the seven figures become `None`; when `verdicts` is not empty, `frame_verdict` is set from it.
  - `FrameVerdict { Trailed, Defocused, BrightSky, NoStars }` (`bright_sky` new, found only in the list; stored texts unchanged); `pub fn withholds(self) -> bool` mirrors rustafits' `Verdict::withholds` (no_stars, trailed) and `pub fn makes_unusable(self) -> bool` mirrors `Verdict::makes_unusable` (no_stars, trailed, defocused); `pub fn most_severe_unusable(entries: &[FrameVerdictEntry]) -> Option<FrameVerdict>` (no_stars > trailed > defocused, each counted only when it makes the frame unusable; `None` for bright sky alone).
  - New `#[serde(rename_all = "snake_case")] pub enum VerdictReason { FewerThanTenVoters, Eccentricity, ChiZ, MoreOvalThanPeers, LoneEccentricity, LoneAxis, SofterThanNight, Twilight, Moonlight, LowInTheSky, Unknown, Legacy }` and `pub struct FrameVerdictEntry { pub verdict: FrameVerdict, pub reasons: Vec<VerdictReason> }`.
  - New `#[serde(rename_all = "camelCase")] pub struct NightFigure { pub imaging_night_id: i64, pub night_start: String /* imaging_nights.start_time, so the line names its night (controller, 2026-12-13) */, pub filter: Option<String>, pub xbinning: Option<i64>, pub fwhm_median: f64, pub frames: i64, pub reference: Option<f64>, pub reference_nights: i64 }` (the return type of Task 19v2's command; never stored; `reference` is `None` under 5 nights; owner, 2026-12-13).
  - `StarMetric` gains `flags: Option<u8>`.
- Modify: `crates/athenaeum-core/src/db/analysis.rs`. Reads and writes the nullable figures, `frame_verdict` (one text) and `frame_verdicts` (the JSON list, NULL when empty), both from the same `verdicts` through `most_severe_unusable`; an unreadable list reads empty with a `warn!` (as `verdict_of` :402 does today).
- Create: `crates/athenaeum-core/src/db/verdicts.rs`: `upsert_frame_measurement`, `get_frame_measurements(conn, frame_ids: &[i64])` (one `db::json_list` parameter), `write_judgements(tx, &[(i64, Vec<FrameVerdictEntry>)])` (both columns), `mark_verdicts_dirty(conn, frames_set_id: Option<i64>)`, `dirty_sets(conn) -> Result<Vec<i64>>`, `clear_verdicts_dirty(tx, frames_set_id)`.
- Modify: `crates/athenaeum-core/src/sync/ingest.rs` (:939). After decoding the summary, call `normalize_legacy()`.
- Modify: `crates/athenaeum-core/src/ts_export.rs`: register `FrameVerdictEntry`, `VerdictReason`, `NightFigure`; regenerate `src/types/models.ts`.

- [ ] **Step 1: Write the failing tests:** `the_rebuild_makes_the_seven_figures_nullable`, `the_rebuild_writes_null_over_old_no_stars_zeroes`, `the_rebuild_keeps_old_trailed_figures_and_converts_the_verdict` (both columns), `the_rebuild_runs_once`, `the_rebuild_refuses_on_a_foreign_key_violation`, `a_frame_analysis_round_trips_null_figures_and_a_verdict_list`, `frame_verdict_holds_the_most_severe_unusable_verdict` (trailed + bright sky → `trailed`; not measured → `no_stars`; defocused + bright sky → `defocused`; trailed + defocused → `trailed`), `a_bright_sky_only_row_stores_no_frame_verdict`, `star_metrics_flags_round_trip_and_old_rows_read_none`, `deleting_a_frame_deletes_its_measurement`, `a_set_marked_twice_has_one_dirty_mark`, `get_frame_measurements_binds_one_parameter` (under `lower_variable_limit` with 1 500 ids), `an_old_no_stars_summary_ingests_with_null_figures`, `a_summary_with_null_figures_and_a_verdict_list_ingests`, `a_legacy_single_verdict_summary_reads_as_one_entry`, `the_summary_serializes_both_keys` (`frame_verdict` the most severe unusable verdict, `verdicts` the list; a bright-sky-only summary carries `frame_verdict` null).
- [ ] **Step 2: Run** `cargo test -p athenaeum-core db::` and `cargo test -p athenaeum-core sync::`. Expected: FAIL.
- [ ] **Step 3: Implement.** Fix the compile errors this causes in readers by the smallest change that keeps today's meaning, in Rust and in TypeScript (`npx tsc --noEmit` stays green; Global Constraints); Tasks 19, 19b1, 19b2 and 20b1 finish them.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(catalog)!: absent figures are NULL; the verdict list beside the frame verdict; measurements, the dirty mark, star flags`.

**Acceptance:** the tests pass; the rebuild is one transaction; no NOT NULL remains on the seven figures; `frame_verdict` never holds `bright_sky`.

### Task 19: Analysis and the zero point

Spec §5.1, §4.8 (ZP), §6 (the Analysis limit), §7, §11 (`star_metrics` readers).

**Gate:** dispatched only after the controller has ruled on `star_metrics` storage from Task 0f's fit counts (F3 #12); a ruling that changes what is stored is written into this task first.

**Files:**
- Modify: `crates/athenaeum-core/src/analysis/config.rs`. `AnalysisPsfModel` and `psf_model` (:22–42) go; `max_stars` (the 500 budget) goes and a stored value is decoded and ignored; new `star_limit: u32` (key `star_limit`, default 1000, valid 10..=1 000 000; out of range is refused with a logged error at `set_analysis_config`); `config_hash` folds `MEASURE_VERSION` 9, the removed field and the star limit; the golden (:199) is re-pinned.
- Modify: `crates/athenaeum-core/src/analysis/analyzer.rs`. `frame_options()` (:29–38) maps `detection_threshold` and `star_limit`; `map_measurement()` (:105–153) reads the new `FrameSummary`, writes `frame_analysis` (figures `None` when not measured, `verdicts` = `[{no_stars, [fewer_than_ten_voters]}]` and `frame_verdict` `no_stars` then) and `frame_measurements` (every measured value and signal) in one transaction, which also marks the frame's set dirty (`mark_verdicts_dirty`; `0` for a frame with no set; F3 #4); `star_metrics()` (:74) writes `fit_method` `moffat` or `gaussian` (`StarFlags::GAUSSIAN`), `beta` NULL for a Gaussian, and `flags`.
- Modify: `crates/athenaeum-core/src/api/analysis.rs`. `get_frame_star_metrics` (:1332) and `get_collab_frame_star_metrics` (:1465) return the 500 brightest voters by fit flux (`flags & 32 != 0`, ordered by `flux` desc); a frame whose rows have NULL flags returns them as today. The servable-row check (:1376, `existing.frame_verdict.is_some()`) keeps testing `frame_verdict`'s presence, which now means an unusable verdict, a defocused frame included (F3 #7; owner, 2026-12-12).
- Modify: `crates/athenaeum-core/src/analysis/zero_point.rs`. `ZP_VERSION = 4` (:36); `anchor_zero_point` selects voters by the vote bit (NULL flags: today's rule); a frame whose `frame_verdict` is set (an unusable verdict: not measured, trailed or defocused, as a defocused frame is refused today) is refused `ForcedRefusal::FrameVerdict`; a bright-sky-only frame is not.
- Modify: `crates/athenaeum-core/src/analysis/raw_seam.rs:89–106` (no `psf_model`), `crates/athenaeum-core/src/ts_export.rs:406` (`AnalysisConfig`'s new shape).
- **Notes from Phase 1** (controller, 2026-12-13; Task 3 review finding 1, Task 7y):
  - `snr_weight` (and `psf_signal` and the HFR, SNR, flux and peak medians) may be `None` on a measured frame (spec §8.2, None not 0): `map_measurement()` writes NULL, `frame_measurements.measured` stays 1, and the readers of Tasks 19b1 and 19b2 take it as absent.
  - **The OSC seed-peak scale.** Since Task 3 the peak of an OSC seed is a quarter of the four-site sum (about 0.56 of the brightest green site's value; it was about 0.8, a green-sum peak halved) and its flux the all-site sum. The zero point's neighbour rule reads `pm.detected` (`analyzer.rs:508`; the field is gone since Task 7x: read `stars[i].seed`) and floors the peak at `detected_neighbour_min_peak_sigma` (10) times `pm.noise.sigma` (`zero_point.rs:489`, `:1055`), the green sites' sigma: on an OSC frame that floor now stands at about 14 to 18 sigma of a green site, so fewer neighbour seeds count. Put peak and sigma in one unit on OSC (the peak of the same quantity as the sigma it is compared with), or name the OSC scale at the constant, and add `an_osc_seed_peak_and_sigma_are_in_one_unit`; the ZP_VERSION 4 bar covers the effect, and a trace should look here first.

- [ ] **Step 1: Write the failing tests:** `an_old_stored_analysis_config_with_psf_model_decodes`, `an_old_stored_max_stars_is_ignored_and_the_limit_starts_at_1000`, `a_star_limit_of_9_is_refused`, `the_star_limit_folds_into_the_config_hash`, `config_hash_folds_measure_version_and_ignores_batch_concurrency` (the new literal), `a_frame_with_nine_voters_is_stored_with_null_figures` (verdict `no_stars` / `fewer_than_ten_voters`, `median_beta` NULL, `frame_measurements.measured` 0), `a_measured_frame_stores_its_measurement_row`, `a_gaussian_voter_is_stored_with_fit_method_gaussian_and_null_beta`, `star_metrics_rows_carry_their_flags`, `the_blink_overlay_gets_the_500_brightest_voters`, `an_old_frames_overlay_is_unchanged`, `a_not_measured_or_trailed_row_without_stars_is_served_as_it_is` and `a_bright_sky_only_row_is_served_by_its_stars` (the presence reader :1376), `an_analysis_write_marks_its_set_dirty`, `the_zero_point_anchor_reads_voters_by_the_vote_bit`, `a_bright_sky_frame_keeps_its_zero_point`, `zp_version_is_4`, `a_version_8_row_is_stale` (`row_is_stale`, `api/analysis.rs:261`).
- [ ] **Step 2: Run** `cargo test -p athenaeum-core analysis`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p athenaeum-core analysis` and `cargo test -p athenaeum-core zero_point transparency`. Expected: pass.
- [ ] **Step 5: Commit** `feat(analysis)!: one yardstick in Analysis; the Analysis star limit; ZP_VERSION 4`.

**Acceptance:** the tests pass; every pre-port row reads stale.

### Task 19b1: The collab readers of an absent figure

Spec §5.8 (the reader table). Split from r3's Task 19b (F3 #3). Needs Task 0g's answer on the hub and a `null` (F3 #16), and the owner's word where Task 0g raised a question.

**Files** (each reader with its own test; the three rules: a cull never passes a frame on a missing figure, a sort puts absent last, a mean skips absent):
- Modify: `crates/athenaeum-core/src/collab/gate.rs` (:240–262, :251–256, :280–287, the missing-metric branch :335). FWHM, eccentricity, `median_snr` and `snr_weight` absent → the rule fails with the reason "not measured" (a failure line; never r3's `pass: None`, never a value of 0).
- Modify: `crates/athenaeum-core/src/collab/frame_meta.rs` (:142–147). Each absent key is omitted (never `null`, `frame_meta.rs:1–5`'s own rule; controller, 2026-12-12, Task 0g); Task 0g found no reader and no pin that it would break.
- Modify: `crates/athenaeum-core/src/collab/grid_geometry.rs` (:72). An absent `snr_weight` is no weight.
- Modify, the other collab readers the search found (`grep -rn 'median_fwhm\|median_eccentricity\|median_snr\|median_hfr\|snr_weight\|psf_signal\|trail_r_squared\|frame_verdict' crates/athenaeum-core/src/collab crates/athenaeum-core/src/api/collab*`, every non-test hit, and every collab site the compiler named after Task 19a):
  - `api/collab.rs` (:1966 the collab frame list's `median_snr`, already `Option`): passes `None` through; test.
  - `api/collab_live/surface.rs` (:796, the members' median FWHM): skips absent; test.
  - `api/collab_exchange.rs` (:800, `median_snr` parsed from meta): an omitted key parses as `None`; test.

- [ ] **Step 1: Write the failing tests:** `a_not_measured_frame_fails_a_fwhm_rule_as_not_measured`, `a_not_measured_frame_fails_an_eccentricity_rule`, `an_absent_snr_weight_fails_its_rule`, `frame_meta_omits_absent_figures`, `an_absent_snr_weight_is_no_grid_weight`, plus one test per other reader above.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core collab`. Expected: FAIL.
- [ ] **Step 3: Implement.** Log at each boundary where a withheld figure becomes `None` (`tracing`, one stable phrase).
- [ ] **Step 4: Run them**, and `cargo test -p athenaeum-net --features collab,test-support`. Expected: pass; the existing collab suites stay green.
- [ ] **Step 5: Commit** `fix(collab): an absent figure is left out of frame meta and never passes a rule`.

**Acceptance:** no collab reader publishes, gates or averages a withheld figure as 0.

### Task 19b2: The catalog, MCP and other core readers of an absent figure

Spec §5.8 (the reader table and "other readers a code search finds"). Split from r3's Task 19b (F3 #3).

**Files** (each reader with its own test; the same three rules):
- Modify: `crates/athenaeum-core/src/catalog_query/quality.rs` (`value_of` :123–135). The presence readers :267 (the older-version branch) and :278 keep testing `frame_verdict`, which now means an unusable verdict: a refused frame (a defocused one included) is counted once, under that verdict, and a bright-sky-only frame keeps its value (F3 #7).
- Modify: `crates/athenaeum-core/src/mcp/tools/catalog.rs` (:784, :825; `frameVerdict` :834 keeps the most severe unusable verdict and `verdicts` is added with the reasons) and `crates/athenaeum-core/src/catalog_query/details.rs`: "not measured" in the text half, `null` in the structured half, the verdicts with their reasons.
- Modify, the other readers the search found (`grep -rn 'median_fwhm\|median_eccentricity\|median_snr\|median_hfr\|snr_weight\|psf_signal\|trail_r_squared\|frame_verdict' crates/athenaeum-core/src`, every non-test hit outside Task 19b1's files, and every site the compiler named after Task 19a):
  - `analysis/zero_point.rs` (`median_fwhm_px` :106, :721): reached only for a frame no unusable verdict names (Task 19's refusal); test that a NULL never reaches it.
  - `analysis/transparency.rs` (:65, :93, :1975): the `frame_verdict` refusal reads its presence, now an unusable verdict; test that a bright-sky-only frame is not refused.
  - `plate_solve/service.rs` (:539): the input gate reads "the list holds Trailed"; test.
  - `zip_store/scan.rs` (:1360) and the test inserts in `api/collab.rs`, `api/frame_sets.rs`, `api/analysis.rs`: compile with the new types (no reader).

- [ ] **Step 1: Write the failing tests:** `quality_counts_an_absent_figure_as_not_measured`, `quality_refuses_a_frame_by_its_unusable_verdict` (:278, and the older-version branch :267), `quality_keeps_a_bright_sky_only_frames_value`, `mcp_names_a_not_measured_frame`, `file_details_names_a_not_measured_frame`, plus one test per other reader above.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core mcp catalog_query plate_solve transparency zero_point`. Expected: FAIL.
- [ ] **Step 3: Implement.** Log at each boundary where a withheld figure becomes `None` (`tracing`, one stable phrase).
- [ ] **Step 4: Run them.** Expected: pass; the existing MCP suite stays green.
- [ ] **Step 5: Commit** `fix(catalog): an absent figure reads as not measured in the quality query, MCP and the other readers`.

**Acceptance:** no core reader of this task publishes, gates or averages a withheld figure as 0; each presence reader has its test.

### Task 19v1: The verdict pass — peer groups, the judge, withholding

Spec §5.9 (peers, verdicts), §5.8 (the union withholds); reading R-a. Split from r3's Task 19v (F3 #3). Path A; under Path B the pass writes Not measured only (Step 3).

**Files:**
- Create: `crates/athenaeum-core/src/analysis/verdicts.rs`.
  - `peer_groups(conn, frames_set_id) -> Result<Vec<NightGroup>>`: per frame of the set with a current `frame_measurements` row, its setup (`frames.instrume`, `frames.telescop`), filter, exposure, binning and night (`session_members` → `sessions` → `imaging_nights`). **Setups are the literal `instrume` + `telescop` strings, so `94edph` and `EDPH94` are two setups** (V2 found `Duo|94edph` and `Duo|EDPH94`, `QHY268M|ts352` and `QHY268M|TS 352`); the implementer checks whether the catalog already holds a rig or equipment identity and uses it if so, else the literal strings, and says which in the report (controller, 2026-12-12, V2). `NightGroup { night_id, setup, filter, exptime, own_night: Vec<i64>, shape: Vec<i64> }`: own night = same set, setup, filter, exposure and night; shape = same set and setup over all nights.
  - `fallback_groups(conn, frame_ids)`: frames with no set take OBJECT | night | filter | exposure | camera, the night by `sessions::detect_sessions` at the catalog's `session_gap_threshold_hours`, for every rule.
  - `signals_of(frame, measurement, analysis) -> FrameSignals`: `measured`, `chi`, `ecc` and `fwhm` from `frame_measurements` (never from the withheld `frame_analysis` figures), `stars` = `stars_detected`, `background` = `frame_analysis.background`, mid-exposure = `date_obs` + `exptime` / 2, site = `sitelat`/`lat_obs`, `sitelong`/`long_obs` with `height_m` 0.0 (the catalog stores no elevation; F3 #9), target = `frames.ra`/`dec`, else the frame's latest plate solve's centre.
  - `judge_frame_set(conn, frames_set_id) -> Result<JudgeSummary>` (`frames_set_id` 0 = the frames with no set, by the fallback key). In one `BEGIN IMMEDIATE` transaction (F3 #13): read the set's frames, their `frame_measurements` rows and their groups; call `star_measure::verdict::judge_night` per own-night group; write each frame's `frame_verdicts` and `frame_verdict` (`write_judgements`); rewrite its seven figures and `median_beta` in `frame_analysis` from `frame_measurements` (NULL when a verdict that withholds stands, Not measured or Trailed, the union; the measured value otherwise, a defocused frame's included); `possibly_trailed` = the list holds Trailed; for every frame whose withholding changed (withheld ↔ shown) or whose `frame_verdict` presence changed (usable ↔ unusable; the zero point refuses an unusable frame), `db::analysis::clear_zero_point` (`db/analysis.rs:187`), the frame returned in `zp_cleared` (F3 #10); clear the set's dirty mark; commit.
  - A frame with a `frame_analysis` row and no current `frame_measurements` row (a sync-ingested summary, a row the rebuild copied, a pre-port row) is left as it is: its figures and verdicts unchanged, in no peer group and no peer statistic (F3 #11).
  - The pass computes nothing catalog-wide: the night figure is computed on read (Task 19v2; F3 #5).
  - `judge_dirty_sets(conn) -> Result<JudgeSummary>`: every marked set, one `judge_frame_set` (one transaction) each; a mark whose set is gone is dropped. It is the one judging place; Task 19v2 calls it at each judging time (F3 #4).
  - Every frame-id list is bound with `db::json_list`.

**Interfaces:**
- Consumes: Task 8v's `judge_night`, `Verdict::withholds`; Task 19a's tables and `db::verdicts`.
- Produces: `pub fn judge_frame_set(conn: &Connection, frames_set_id: i64) -> Result<JudgeSummary>`; `pub fn judge_dirty_sets(conn: &Connection) -> Result<JudgeSummary>`; `pub struct JudgeSummary { frames: usize, with_verdict: usize, zp_cleared: Vec<i64> }`. The caller queues `zp_cleared` for the zero-point pass (Task 19v2).

- [ ] **Step 1: Write the failing tests** (a synthetic catalog in `db::test_support`):
  - `peers_are_the_frame_set_on_the_setup_never_the_object` (two sets with one OBJECT, 86° apart → separate groups);
  - `own_night_peers_share_filter_and_exposure`;
  - `a_frame_without_a_set_takes_the_fallback_key`;
  - `a_trailed_frame_shows_no_figures` (all seven NULL, `frame_measurements` intact, `frame_verdict` `trailed`);
  - `a_bright_sky_frame_keeps_its_figures` (`frame_verdict` NULL, `frame_verdicts` lists `bright_sky` with its reason);
  - `a_defocused_frame_keeps_its_figures_and_its_frame_verdict` (`frame_verdict` `defocused`, the seven figures the measured values, `frame_verdicts` lists Defocused; owner, 2026-12-12);
  - `a_bright_and_trailed_frame_shows_no_figures` (the union);
  - `a_lifted_verdict_restores_the_figures` (a frame Trailed against a thin night; a second night joins; the relative rule no longer fires → figures back);
  - `a_frame_without_a_measurement_row_is_left_as_ingested` (F3 #11);
  - `a_frame_that_becomes_trailed_loses_its_zero_point` and `a_lifted_verdict_clears_its_verdict_refusal` (both in `zp_cleared`; F3 #10);
  - `the_judge_reads_inside_its_immediate_transaction` (a second connection's Analysis write during the judgement is not overwritten by older figures; F3 #13);
  - `judging_clears_the_dirty_mark` (and a mark whose set is gone is dropped);
  - `judge_frame_set_binds_one_parameter_per_list` (under `lower_variable_limit`, 1 500 frames).
- [ ] **Step 2: Run** `cargo test -p athenaeum-core analysis::verdicts`. Expected: FAIL.
- [ ] **Step 3: Implement.**
  - Path B: `judge_frame_set` writes `no_stars` from `measured` and the figures from `frame_measurements`; no judge.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(analysis): bad-frame verdicts against the frame set's peers`.

**Acceptance:** the tests pass; a withheld figure is NULL in `frame_analysis` and kept in `frame_measurements`; the measurements are read inside the write transaction.

### Task 19v2: The judging times, the dirty mark's hooks and `get_night_figures`

Spec §5.9 (the night figure, where it is shown); F3 #4, #5, #10; owner, 2026-12-13 (a figure, not a note). Split from r3's Task 19v (F3 #3). Path A; under Path B the hooks stay, and the night figure and the command are not built (the count stays 337).

**Files:**
- Modify: `crates/athenaeum-core/src/sessions/mod.rs`. `rederive_for_frame_set` (:67) marks its set dirty inside its caller's transaction (F3 #4); that reaches `auto_merge/mod.rs:164` (the scanner and ingest), `header_fallbacks/apply.rs:546`, `api/frame_sets.rs:164, :279` and `sessions/mod.rs:291`. A mark set inside the scanner's or Apply's transaction waits for the next judging time below.
- Modify: `crates/athenaeum-core/src/api/frame_sets.rs`.
  - The three workflows that write a set's nights without `rederive_for_frame_set` (`auto_generate_frame_sets` :446, `split_frame_set` :703, `create_frame_set_from_selection` :866) mark every set they write, in the same transaction, so no set escapes the mark.
  - After its own transaction commits, each workflow (`auto_generate_frame_sets`, `merge_frame_sets`, `split_frame_set`, `create_frame_set_from_selection`, `recalculate_frame_set_nights`, `reconcile_frame_set_nights`) calls `judge_dirty_sets` and queues its `zp_cleared`; an error is logged and does not undo the workflow.
- Modify: `crates/athenaeum-core/src/api/analysis.rs`.
  - `analyze_frame_set_with` (:1022) calls `judge_dirty_sets` at its end, cancelled batches included, before the zero-point trigger, and adds `zp_cleared` to that pass, so the zero point and auto-publish read judged rows.
  - `get_analysis_for_frame_set` (:1259) judges its set first when it is marked, so a read never shows figures a verdict will withhold.
  - Queued frames go to `solve_zero_point_pass` (:802), the pass a solve batch runs, after commit (F3 #10).
- Modify, the app start, both hosts: a start-up job beside the file-op reconcile (`crates/athenaeum-tauri/src/lib.rs:~160`, `crates/athenaeum-web/src/main.rs:~365`) calls `judge_dirty_sets` (a set left marked by a crash or an interrupted batch). It queues no zero-point pass: the frames it clears wait for the next Analysis or solve pass (CLAUDE.md, Transparency: a zero point is never written at launch).
- Modify: `crates/athenaeum-core/src/analysis/verdicts.rs`: `night_figures(conn, frames_set_id) -> Result<Vec<NightFigure>>`, computed on read and never stored (F3 #5). Per setup (`instrume`, `telescop`) + filter + binning of the set: a night is an `imaging_nights` row, as V2 Step 10 defines it; its figure `fwhm_median` is the median FWHM from `frame_measurements` (current `MEASURE_VERSION`) over its frames with no Trailed and no Not measured verdict (`frames` counts them); `reference` is `focus_reference` over the catalog's night figures of that setup, filter and binning, computed once per key per call, `None` (with `reference_nights` < 5) when the key has fewer than 5 nights; a frame with no frame set has no night figure. Nothing is judged and nothing is marked: no soft-night flag, no margin (owner, 2026-12-13).
- Create: the command `get_night_figures(frame_set_id: i64) -> Vec<NightFigure>`: core `api/analysis.rs` (calls `night_figures`); Tauri `crates/athenaeum-tauri/src/commands/analysis.rs` with `#[tracing::instrument(skip_all, err)]`, registered in `invoke_handler![]`; Axum `crates/athenaeum-web/src/routes/analysis.rs` with `#[tracing::instrument(skip_all, err(Debug))]`, registered in `build_router`; `docs/architecture/commands.md`'s count 337 → 338.

**Interfaces:**
- Consumes: Task 19v1's `judge_dirty_sets` and `JudgeSummary`; Task 8v's `focus_reference`.
- Produces: `pub fn night_figures(conn: &Connection, frames_set_id: i64) -> Result<Vec<NightFigure>>`; the command `get_night_figures`.

- [ ] **Step 1: Write the failing tests:**
  - `rederive_for_frame_set_marks_its_set_dirty` (also inside the scanner's transaction, `auto_merge`);
  - `every_frame_set_workflow_marks_its_sets` (auto-generate, merge, split, create from selection, recalculate, reconcile, header-fallback Apply);
  - `merging_two_sets_rejudges_the_merged_set`;
  - `a_cancelled_batch_still_judges_the_frames_it_wrote`;
  - `the_zero_point_pass_runs_after_the_judgement` (and takes the frames the judge cleared);
  - `reading_a_dirty_set_judges_it_first`;
  - `the_app_start_judges_dirty_sets_and_queues_no_zero_point`;
  - `a_night_shows_its_figure_and_gets_no_verdict_and_no_mark`;
  - `a_rederived_night_gets_its_figure_again`;
  - `a_key_under_five_nights_has_no_reference`;
  - `two_sets_on_one_calendar_night_are_two_nights` (F3 #5);
  - `get_night_figures_binds_one_parameter_per_list` (under `lower_variable_limit`);
  - `get_night_figures_returns_the_sets_figures` (core), and the Tauri/Axum pair compiles with the same argument names.
- [ ] **Step 2: Run** `cargo test -p athenaeum-core analysis::verdicts`, `cargo test -p athenaeum-core frame_sets` and `cargo test -p athenaeum-core sessions`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them** and `cargo check -p athenaeum-tauri -p athenaeum-web`. Expected: pass.
- [ ] **Step 5: Commit** `feat(analysis): the verdict pass runs wherever a frame set changes; the night figure on read`.

**Acceptance:** the tests pass; every workflow that changes a set's frames or nights marks it; a marked set is judged after commit, at app start and before its rows are read; nothing stores a figure and nothing judges a night; both hosts carry `get_night_figures`.

### Task 21c2: Catalog verdicts in stacking

Spec §5.2 (not measured includes a verdict that withholds figures: Not measured, Trailed); reading R-b. Split from r3's Task 21c; it runs after Task 19v2, so the verdicts it reads exist (F3 #1). Under Path B the catalog holds Not measured only, read the same way.

**Files:**
- Modify: `crates/athenaeum-core/src/stacking/plan.rs` and the weights stage (`run/reweigh.rs`). At plan time, first judge every frame set of the group that carries the dirty mark (Task 19v's one judging place, controller 2026-12-12: a stack never reads a stale judgement), then read the group's frames' current-version catalog verdicts once (`db::json_list`): a frame is not measured in the run when its `frame_verdict` is `no_stars` or `trailed` (R-a, R-b; F3 #7); a `defocused` frame is measured and the user's selection keeps or drops it as today (owner, 2026-12-12). The sorted ids of the not-measured frames fold into the weights stage hash; the weights stage calls `ChannelMeasurement::withhold()` on those frames before `formula_weight` and selection; provenance names them "not measured (<verdict>)".

- [ ] **Step 1: Write the failing tests:** `a_frame_the_catalog_judged_trailed_is_not_measured_in_the_run`, `a_defocused_frame_is_measured_in_the_run` (its figures and weight kept; owner, 2026-12-12), `a_bright_sky_frame_keeps_its_figures_in_the_run`, `a_changed_verdict_moves_the_weights_stage_hash`, `the_verdict_read_binds_one_parameter` (under `lower_variable_limit`).
- [ ] **Step 2: Run** `cargo test -p athenaeum-core stacking::plan` and `cargo test -p athenaeum-core stacking::run::reweigh`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(stacking): catalog verdicts withhold a frame's figures in the run`.

**Acceptance:** the tests pass; a bright-sky-only frame and a defocused frame keep their weight.

### Task 20: Analysis Settings — the star limit

Spec §6.

**Files:**
- Modify: `src/types/analysis-config.ts` (regenerated, never by hand).
- Modify: `src/components/analysis/AnalysisSettingsPanel.tsx`. Delete `PSF_MODEL_LABELS` (:30) and the `analysis.measurement` section (:344–368); the `max_stars` field (:329–338) becomes "Star limit" on `star_limit` (10 to 1 000 000; help "At most this many measured stars per frame; a frame with fewer is measured whole"; autosave, no Save button).
- Modify: `src/settings/registry.ts`. Delete `psfModel` (:495–500); `maxStars` (:482–487) becomes `starLimit` (label "Star limit", keywords `star limit`, `max stars`, `measured stars`); no default restated.
- Modify: `docs/settings/README.md` (the `analysis.*` field list near line 71).
- Test: `src/components/analysis/AnalysisSettingsPanel.test.tsx`, `src/settings/registry-coverage.test.tsx`.

- [ ] **Step 1: Write the failing tests:** `it('has no PSF model control')`, `it('saves the star limit on change')` (autosave), `it('labels the limit Star limit with its help text')`, the registry coverage includes `analysis.starLimit` and not `psfModel`.
- [ ] **Step 2: Run** `npm test -- AnalysisSettingsPanel registry-coverage`. Expected: FAIL.
- [ ] **Step 3: Implement.** Regenerate TS.
- [ ] **Step 4: Run them.** Expected: pass.
- [ ] **Step 5: Commit** `feat(settings): Analysis loses the PSF model choice; Max stars becomes the Star limit`.

**Acceptance:** the tests pass; the Settings contract checks are green.

### Task 20b1: The frontend readers of an absent figure

Spec §5.8 (the frontend rows of the reader table, other readers). Split from r3's Task 20b (F3 #3).

**Files** (each reader with its own test):
- Modify: `src/components/analysis/rejection.ts` (:28–29, :32): a set threshold whose figure is absent rejects the frame.
- Modify: `src/components/calibration/LightsAnalysisTable.tsx` (:206–212 group means over the frames that have the figure, none → no value) and `src/components/calibration/CalibrationTableView.tsx` (:417–418 the same).
- Modify: `src/components/BlinkViewer.tsx` (:920) and `src/components/blink/FrameList.tsx` (:104 absent last in both directions; :235–236 "—" for an absent figure, never `.toFixed` on `null`).
- Modify: `src/components/analysis/chartDataTransform.ts`, `LightsAnalysisChartView.tsx`, `MetricChart.tsx`: no point for an absent figure.
- Modify, the other readers the search found (`grep -rln 'median_fwhm\|median_eccentricity\|median_snr\|median_hfr\|snr_weight\|psf_signal\|trail_r_squared\|frame_verdict' src --include='*.ts' --include='*.tsx'`, non-test, and every site `tsc` names): `src/components/LightsAnalysisView.tsx` (its figures), `src/components/blink/FrameInfoPanel.tsx` ("—" for absent), `src/components/calibration/RejectionThresholdBar.tsx`, `ReassignFramePanel.tsx`, `BlackholedFramesSection.tsx`, `src/components/collab/project/OverviewTab.tsx`.
- Tests: `src/components/analysis/rejection.test.ts`, `src/components/calibration/LightsAnalysisTable.verdict.test.tsx`, `src/components/blink/{FrameList,FrameInfoPanel}.test.tsx`, `src/components/analysis/chartDataTransform.test.ts`.

- [ ] **Step 1: Write the failing tests:** `a_threshold_on_an_absent_figure_rejects_the_frame`, `a_group_mean_skips_absent`, `a_group_with_no_figure_shows_no_mean`, `absent_sorts_last_ascending_and_descending`, `an_absent_figure_renders_a_dash`, `an_absent_figure_draws_no_chart_point`, plus one test per other reader above.
- [ ] **Step 2: Run** `npm test -- rejection LightsAnalysisTable FrameList FrameInfoPanel chartDataTransform`. Expected: FAIL.
- [ ] **Step 3: Implement.** Design tokens only; no `@tauri-apps/*` import.
- [ ] **Step 4: Run** `npm test` and `npx tsc --noEmit`. Expected: green.
- [ ] **Step 5: Commit** `feat(analysis-ui): absent figures read as absent`.

**Acceptance:** every frontend reader of §5.8's table and the search passes its absent-figure test.

### Task 20b2: The verdict list with reasons and the night-figure line

Spec §5.9 (verdicts with reasons; where the night figure is shown); reading R-e. Split from r3's Task 20b (F3 #3).

**Files:**
- Modify: `src/components/analysis/unusable.ts`. `isUnusable(a)` keeps its presence test on `frame_verdict` (:8), which now means an unusable verdict (R-a, R-e; F3 #7): a defocused frame is unusable and shows its figures (owner, 2026-12-12); a bright-sky-only frame is not unusable; a legacy row as today. `verdictLabels(a): string[]` from `a.verdicts` ("Trailed — more oval than its peers", "Bright sky — moonlight", "Not measured — fewer than 10 measured stars", one word per `VerdictReason`); `rowVerdict(a)` joins them with " · ", ranks by the most severe; tooltips per verdict.
- Modify: `src/components/blink/FrameInfoPanel.tsx` (the verdict list with reasons) and `src/components/calibration/LightsAnalysisTable.tsx` (the verdict column reads `rowVerdict`).
- Modify: `src/components/LightsAnalysisView.tsx`: above the chart, one line per night of the set from `api.invoke<NightFigure[]>('get_night_figures', { frameSetId })` (StrictMode-safe load), reading "Night FWHM X px · setup's best nights Y px" ("—" for Y when the key has fewer than 5 nights), in `text-content-muted`, with no warning colour and no mark (owner, 2026-12-13). Path A only.
- Tests: `src/components/analysis/unusable.test.ts`, `src/components/calibration/LightsAnalysisTable.verdict.test.tsx`, `src/components/blink/FrameInfoPanel.test.tsx`, a new `src/components/LightsAnalysisView.nightFigure.test.tsx`.

- [ ] **Step 1: Write the failing tests:** `a_bright_sky_only_frame_is_not_unusable` (`frame_verdict` null, `verdicts` lists `bright_sky`), `a_defocused_frame_is_unusable_and_shows_its_figures` (`frame_verdict` `defocused`; the table shows its FWHM and eccentricity; "Reject unusable frames" drops it), `a_trailed_and_bright_frame_lists_both_with_reasons`, `the_night_figure_line_shows_for_every_night`, `the_reference_reads_a_dash_under_five_nights`, `no_warning_colour_on_a_night`.
- [ ] **Step 2: Run** `npm test -- unusable LightsAnalysisTable FrameInfoPanel LightsAnalysisView`. Expected: FAIL.
- [ ] **Step 3: Implement.** Design tokens only; no `@tauri-apps/*` import.
- [ ] **Step 4: Run** `npm test` and `npx tsc --noEmit`. Expected: green.
- [ ] **Step 5: Commit** `feat(analysis-ui): verdicts with reasons; the night figure`.

**Acceptance:** a bright-sky-only frame is shown with its reason and not dropped; the night-figure line shows each night's figure beside the reference, or a dash, and marks nothing.

### Task 22: Stacking settings UI

Spec §6.

**Files:**
- Modify: `src/components/stacking/panels/MeasurePanel.tsx`. Delete `PsfModelSelect` (:190–203), `SEED_SOURCES` (:29), the seed-source select (:218–240) and the dials (:99–100, :250–287). "Max stars" (:208) becomes "Star limit" on `maxStars` (10 to 1 000 000; help "At most this many measured stars per frame; a frame with fewer is measured whole"; the default shown from `defaults.measurement.maxStars`).
- Modify: `src/components/stacking/panels/NormalizePanel.tsx`. Delete the LN `PsfModelSelect` (:252–257); LN's star selection (:231) stays.
- Delete: `src/components/stacking/PsfModelSelect.tsx`.
- Modify: `src/components/stacking/stageSummary.ts`. Delete `seedSourceLabel` (:191), `psfModelLabel` (:199), `normalizePsfModelLabel` (:209); update the measure row (:336–348) to show the star limit.
- Modify: `src/components/stacking/ProvenanceModal.tsx:104` (no seed source; a not-measured frame shows "—").
- Modify: `src/types/stacking.ts` (regenerated).

- [ ] **Step 1: Write the failing tests:** `it('MeasurePanel has no PSF model or seed source control')`, `it('MeasurePanel labels the limit Star limit')`, `it('NormalizePanel has no PSF model control and keeps its star selection')`, `it('RegisterPanel keeps its Max stars')`, `it('the measure summary row names no PSF model')`.
- [ ] **Step 2: Run** `npm test -- MeasurePanel NormalizePanel RegisterPanel stageSummary`. Expected: FAIL.
- [ ] **Step 3: Implement.** Regenerate TS.
- [ ] **Step 4: Run** `npm test`. Expected: green.
- [ ] **Step 5: Commit** `feat(stacking-ui): remove the PSF model and seed-source choices; the Star limit`.

**Acceptance:** npm is green; `grep -rn 'psfModel\|seedSource\|fitStars' src` finds only generated decode-compat types, or nothing.

### Task 23: Docs

Spec §7 (CLAUDE.md text), §10 (open limits).

**Files:**
- Modify: `docs/stacking/README.md`: Measure (one list, OSC mosaic on both stage-1 paths, the predicate beside `wants_cfa_mosaic`), the star limit, registration (the block of a binding list), weights and the common set (the anchor's block), not measured (the catalog verdicts, R-b), LN, the version table (`MEASURE_REPORT_VERSION` 2), and a ruling block citing the ledger and the spec.
- Modify: `docs/catalog/README.md`: Analysis figures (voters, the shape voters, absent figures NULL), the verdicts (peers, reasons, the union, `frame_verdict` as the most severe verdict that makes a frame unusable (a defocused frame shows its figures) and `frame_verdicts` as the list, the dirty mark and its judging times, the night figure computed on read, `frame_measurements`), `ZP_VERSION` 4, the Analysis star limit.
- Modify: `docs/transfers/README.md`: absent figures are left out of frame meta and fail the gate; the sync summary's two verdict keys and the older receiver's drop (R-g).
- Modify: `docs/settings/README.md` (the stacking fields; Task 20 covered `analysis.*`) and `docs/architecture/commands.md` (338).
- Modify: `CLAUDE.md`: the Stacking block ("Measure keeps `c` per plane (`MEASURE_VERSION` 8)" → 9; the common set per frame) and the Transparency block (`ZP_VERSION` 4).
- Modify: `docs/superpowers/open-items.md`: the owed smokes and the open limits of spec §10.

- [ ] **Step 1: Write** the changes.
- [ ] **Step 2: Check:** `grep -n 'MEASURE_VERSION\` 8\|ZP_VERSION\` 3\|seed source\|PSF model' CLAUDE.md docs/stacking/README.md docs/catalog/README.md docs/settings/README.md` finds only historical rulings.
- [ ] **Step 3: Commit** `docs: one yardstick across stacking, catalog, settings, transfers`.

**Acceptance:** the docs match the code.

---

## Phase 4 — acceptance on the branch heads, then ONE owner gate

Everything below runs on the Athenaeum branch with rustafits, solvemyastro and starloom at their branch heads through the workspace's path patches, built with the release profile (SPEC r2 controller decision 1). The bars were set before any run (spec §8.3); Task 0f's ruled record values are the comparison where a bar reads "not worse than the record". Each task is one command per cycle with a ≤ 30-line verdict.

### Task 24a: The bars of the measurement and the verdicts

Models (F3 #17): the scoring (the scripts, the tables of Steps 1–12) by sonnet; the judgment of the traces (every changed frame and verdict, every number beyond a bar, the stop rule) by opus, a separate agent reading sonnet's tables. Spec §8.3: B1–B4, B7, T3 wide, Limit, HFR, moving figures, voter figures, Shape truth, Shape culling, Gain, Zero point, both verdict rows, Not-measured frames, Analysis time.

**Files:**
- Create: `~/.athenaeum-acc/detect-bench/port/tools/bars_release.sh`. Runs `star_dump` (branch head, `--release`) at N 250, 500, 1000, 2000, 9000 and 1000000 on Task 0e's sets (Task 7c's outputs reused where rustafits has not moved), then Task 0f's scorers.
- Create: `~/.athenaeum-acc/detect-bench/port/tools/zp_compare.sh` (ZP 4, branch head, against ZP 3, `main`'s core, on the same solved nights).
- Create: `~/.athenaeum-acc/detect-bench/port/tools/verdicts_release.sh`. On a fresh catalog copy (`prepare-catalog.sh ~/.athenaeum-acc/port-v2/catalog-24a`, its own REGISTRY row): Analysis through the headless web harness (`reference_headless_web_smoke_harness`) on the same lights V2 Step 3 measured (every frame of every shape group holding an entry, plus every light of the setups and filters of entries 60, 29, 2, 3, 95 and 24 over all nights), and on the frame sets of the known cases, so the app's focus reference is set on V2's population (F3 #6); the verdicts read from the copy's `frame_analysis` (`frame_verdict`, `frame_verdicts`) and the night figures through `get_night_figures`; corpus files outside the catalog judged by `star_dump --judge` on fallback-key groups; production's verdicts from `bin/time_today-456fa4d` on the same frames; a stretched JPG of every changed frame.

- [ ] **Step 1: B1–B4, B7, T3 wide** on the port's output at N 1000, 9000 and 1000000. Expected: equal to Task 0f's record cell for cell, and every bar as ruled; B2 scored "no plane lost that the record keeps", the hairline `…0010` named (owner, 2026-12-12). Output `port/bars-release.txt`.
- [ ] **Step 2: Limit (rule D).** On binding real frames (not whole), the three trailed frames apart, against the same build at N 1000000: at N 1000 and 2000, 0 frames past 0.02 in eccentricity and ≤ 8 past 3 % in β; FWHM_eff 0 frames past 1.5 %; every group's FWHM ρ ≥ 0.95; 0 worst-20 % swaps; 0 flips past 1.15 × the group median; no good frame loses its figure. N 250 and 500 reported. Equal to Task 0f's record values.
- [ ] **Step 3: HFR under the limit.** At N 1000 and 2000: no frame past 1.5 % in `median_hfr` beyond the record's own (Task 0f's list), and none of those worse than in the record.
- [ ] **Step 4: Moving figures and voter figures.** `median_snr`, `snr_weight`, `psf_signal`, `stars_detected`, `trail_r_squared`: old (456fa4d's Analysis, `time_today`) against new, and N 1000 against N 1000000, per-frame |Δ| median / p90 / max, reported for §9. Voter figures at N 1000 against uncapped: `snr_weight` p90 ≤ 10.2 %, `psf_signal` p90 ≤ 7.2 %; median SNR and `snr_weight`'s slope against the zero point reported.
- [ ] **Step 5: Shape truth and culling.** Lab v2 synthetic frames: round ≤ 0.10 at p90 and ≤ 0.15 at most; uniform 0.3 / 0.5 / 0.7 within ±0.01; field-varying within ±0.02; coma no further from truth than the record by more than 0.01; β within ±1 % in every FWHM × β class; faint frames within ±1.5 % at the median. Culling at N 1000 against the record: the three trailed frames keep their rank; eccentricity Spearman ≥ 0.90 per group; every worst-fifth change listed; β Spearman reported.
- [ ] **Step 6: Gain.** For every calibrated corpus, Horse C11 and Bubble file, the gain the starloom host hands in against `ref3/N9000`'s `gain`. Any difference is traced before Task 24b.
- [ ] **Step 7: Zero point.** Per solved night: |median ΔZP| ≤ 0.02 mag and MAD(ΔZP) ≤ 0.01 mag; any night beyond either is traced. Output `port/zp-release.txt`.
- [ ] **Step 8: Frame verdicts (corpus)** (Path A). Verdict changes counted against production; every changed frame's stretched JPG looked at; a round, in-focus frame that becomes Trailed or Defocused = FAIL; M42 `2025-10-26_03-12-51_L_-10.00_300.00s_0054`, hc11 2024-10-06 `L_0010` and `L_0011` read Trailed and show no figures. Output `port/verdicts-release.txt`. Path B: report the corpus frames production judged trailed that now show figures.
- [ ] **Step 9: Frame verdicts (the owner's labels)** (Path A). The shipped path against V2's reference judge, signal by signal (F3 #6):
  - the app's `frame_measurements` against V2's `signals.tsv`, cell for cell, on the 105 entries and their peers (the first time the app's own loader, not `star_dump`, meets the lab's numbers). Expected: `differ 0`; any difference is traced before the verdict rows are judged;
  - the app's peer groups (`analysis::verdicts::peer_groups`, Rust SQL) against V2's `peers.tsv` (`peers.py`): the same own-night and shape groups for every frame;
  - `judge_ref.py` run on rows exported from the copy (its `frame_measurements`, the groups, time, site and target) against the verdicts the app stored: equal on every row;
  - each of the six owner soft nights (entries 60, 29, 2, 3, 95, 24) and the owner-normal 12 and 100 shows its figure and the reference from `get_night_figures`; no bar on separation (a night's FWHM does not tell focus from seeing on the owner's labels; owner, 2026-12-13);
  - then, as before: the relative rule adds no fire on an owner-normal entry (spec §8.3: 69 already fires on chi-z); owner's smoke watch item: relative-rule fires on stars rounder than 0.6 (197 of 1 232 in V2); per verdict, the precision weighted to frames beside V1c's and V2's, and the catches of each owner defect.
- [ ] **Step 10: Not-measured frames.** No withheld figure stored or published as 0 for any withholding verdict; a bright-sky-only frame and a defocused frame keep their figures, the defocused one still unusable (read from the copy; owner, 2026-12-12). Reported: the corpus frames production measured and the port does not, listed.
- [ ] **Step 11: B6** again only if rustafits moved after Task 9 (Task 9's script and denominator).
- [ ] **Step 12: Analysis time.** Task 0c's method (66 raw lights, 3 rotated passes, quiet session): the port at 1000 and at 9000 against `time_today-456fa4d` (budget 500); the dev catalog's and a 160 000-frame catalog's re-analysis time; the catalog copy's database size before and after its Analysis, and its `star_metrics` rows per frame (p50, p90, max) beside Task 0f's count (F3 #12). Reported, no bar.
- [ ] **Step 13: Report** the tables to the controller.

**Acceptance:** every bar of this task holds, or the stop rule is applied.

### Task 24b: The bars of the stacking run

Models (F3 #17): the scoring (the runs and tables) by sonnet; the judgment of the traces (every lost or changed frame, every master beyond its tie, the stop rule) by opus, a separate agent reading sonnet's tables. Spec §8.3: B5, Registration, LN, Masters, Stacking at a binding limit, P2-R16; §11 (LN cost, frames that registered only through the fallback).

**Files:**
- Create: `~/.athenaeum-acc/detect-bench/port/tools/one_yardstick_groups.sh`. The app's stacking (headless web harness, a catalog copy with its own REGISTRY row) on P5's groups: the reporter's SII, Horse C11 and Markarian OSC, at the default config (LN `local`, PSF weight, star limit 9000). Each runs once on starloom 0.3.0 + #4 (Athenaeum `main` with #4's pointer) and once on the branch heads.
- Create: `~/.athenaeum-acc/detect-bench/port/tools/binding_groups.sh`. Group (a) hc11 2024-09-29 L at N 1000 (an unbound anchor, bound members); group (b) by the rule: among the stacking groups whose raw lights we hold read-only, the one with the most members binding at N 1000 whose anchor also binds; each at N 1000 and N 1 000 000 on the branch heads.

- [ ] **Step 1: B5 / P5.** Master FWHM and SNR per group against production's. Expected: not worse.
- [ ] **Step 2: Registration.** Per group: no frame lost that registered before (each one traced; OSC judged apart); frames that registered only through the old detection fallback counted and traced; the median residual reported against the 0.02 px tie; per frame the corner displacement between the old and the new transform. B5's master FWHM is the arbiter.
- [ ] **Step 3: LN.** Per-frame scale, old against new, per group, with about 13 % fewer of the faintest seeds; the refit's cost reported; judged by Step 1. A code search finds no frame-β reader in the run, and the LN hash folds no β.
- [ ] **Step 4: Stacking at a binding limit.** For (a) and (b): the common-set share under the anchor's block ≥ `COMMON_MIN_STARS` 20 and ≥ `COMMON_WARN_SHARE` 0.6; no frame lost against the same group unbound; the master's FWHM and SNR not worse than at N 1 000 000 beyond B5's tie, by the master-level checks of `docs/stacking/README.md`; the reference frame and the anchor the same as at N 1 000 000 (else reported).
- [ ] **Step 5: Masters.** The master figure (Mixed, G plane) on the lab's master scenes against the ePSF truth, not worse than production beyond the B3 tie (1.5 pts). Scenes (controller, SPEC r3): rendered with the lab's renderer, read only: per B3 mono cell (Moffat β 2.5 / 4 × FWHM 1.6 / 2.2 / 3.0) and the lab OSC cell, 20 frames sharing one star field with independent noise, averaged without registration into one master per seed (5 seeds); truth = the cell's pixel-recorded width.
- [ ] **Step 6: P2-R16.** Run `athenaeum-lab/harness/acceptance/starloom/p2-chain.sh`. Expected: pass.
- [ ] **Step 7: Report** the tables to the controller.

**Acceptance:** B5 holds, no registered frame is lost, the binding-limit masters hold, P2-R16 passes, or the stop rule is applied.

### Task 24c: Suites, platforms, the chain's dry run, the app smoke, and the owner gate

Model: sonnet; Step 6 is the controller's.

- [ ] **Step 1: Suites.** `cargo test --workspace`; `cargo test -p athenaeum-net --features collab,test-support`; `npm test`.
- [ ] **Step 2: Linux and Windows.** With the owner's word, push the submodule branch heads (so CI can fetch them) and `wintest/one-yardstick` to GitLab; EVO-X2 `test:windows` green. rustafits' rows came from Task 9, starloom's from Task 16.
- [ ] **Step 3: The chain's dry run.** On throwaway local commits, never pushed: rustafits 2.0.0; solvemyastro `>=1.9.1, <3` and 0.4.2; starloom `rustafits` 2.0.0 and `solvemyastro` 0.4.2, version 0.4.0. Expected: `cargo tree -p athenaeum-core -i rustafits` shows one copy, and `cargo test --workspace` is green. Then drop the commits.
- [ ] **Step 4: App smoke** (verify by launching the app). `npm run tauri dev` on a catalog copy (`ATHENAEUM_APP_DATA_DIR`, its REGISTRY row). Analyse one raw mono set and one raw OSC set: the figures, β, the verdicts with reasons, "—" (not 0) on a not-measured frame, a night-figure line for every night of the set. Stack one mono and one OSC group, one on the Prepare path: provenance shows no seed source; registration is OK. Settings show "Star limit" in both places and no PSF model.
- [ ] **Step 5: The release-notes draft** (spec §9), each item with its measured number from Tasks 24a–24b: re-analysis once, nothing at launch, the time at 1000; every stacking set re-measured and re-registered once, every cached OSC set recalibrated once; Settings lose the PSF model and seed source; both star limits count measured stars (1000 Analysis, a fresh key; 9000 stacking, its stored value now counts voters); eccentricity lower (round frames to about 0), β higher on faint-star frames; HFR, star SNR, SNR weight, PSF signal and the star count move (about ×3.3 / ×19 / ×5.2), so stored thresholds change meaning once; stacking's fitted counts about 13 % lower; Blink shows the 500 brightest measured stars; a frame with fewer than 10 measured stars, or a trailed one reads "not measured" (a defocused frame shows its figures and stays unusable; owner, 2026-12-12); a bright-sky frame keeps its figures and says why; each night shows its FWHM figure beside the setup's best nights' figure, with no note and no mark; the hub sees both yardsticks; an older Athenaeum receiving a personal-sync summary from this version drops the summary when its figures are absent and keeps the frame (owner list, item 5). No PixInsight figures.
- [ ] **Step 6: The one owner gate.** The controller brings the owner every table of Phase 0, V2 and Tasks 24a–24c, the path taken (A or B), the cross-platform route taken, and the release-notes draft.
- [ ] **Stop rule.** Any owner bar failed: nothing is published. The failure is traced once and brought to the owner; never "fix forward after the tag".

**Acceptance:** every owner bar holds on the branch heads; the suites are green on three platforms; the smoke passes; the owner's word for the chain is recorded in the ledger.

---

## Phase 5 — the release chain (on the owner's word at Task 24c)

Each publish is verified by fact before the next; a failed step stops the chain and goes back to the owner.

### Task 10: rustafits 2.0.0 and the solvemyastro patch release

- [ ] **Step 1: Release rustafits** with the `rustafits-release` skill: version 2.0.0 (SPEC r2 controller decision 7); merge `feat/one-yardstick` into `main` with a merge commit; CHANGELOG and tag; verify by fact (crates.io `max_version`, the GitHub release assets, the tap commit).
- [ ] **Step 2: solvemyastro.** On `chore/rustafits-2`, `rustafits = "1.9.1"` → `rustafits = ">=1.9.1, <3"` (`solvemyastro/Cargo.toml:55`); `cargo test -p solvemyastro` and the `corpus_bench` gate; CHANGELOG, the patch release 0.4.2; verify by fact.

**Acceptance:** both crates are published; `cargo tree -p athenaeum-core -i rustafits` shows one copy.

### Task 17: starloom 0.4.0

- [ ] **Step 1: Requirements.** `rustafits` 2.0.0 at `Cargo.toml:23` and `:88`, `solvemyastro` 0.4.2 at `Cargo.toml:25`; refresh `Cargo.lock`; drop the CI-only `[patch]` commit (Task 16).
- [ ] **Step 2: Run the `starloom-release` skill.** Merge `fix/sparse-subject-quad-seed` and `feat/one-yardstick` into `main` with merge commits; version 0.4.0, CHANGELOG, tag, release workflow; the skill's tripwire and lab checkpoint (P2-R16 ran in Task 24b; re-run only if starloom's code moved since).

**Acceptance:** starloom 0.4.0 is on crates.io and GitHub, #4 and #5 in one release.

### Task 25: Athenaeum

- [ ] **Step 1:** Point the submodules at the released tags (rustafits 2.0.0, solvemyastro 0.4.2, starloom 0.4.0), refresh `Cargo.lock`, re-run the tripwire and `cargo test --workspace`.
- [ ] **Step 2:** Merge `feat/one-yardstick` into `main` and push it to GitLab and GitHub (covered by the gate's word). The app release follows the `release` skill, separately.
- [ ] **Step 3:** After the release `refs/archive/diag-one-yardstick` is no longer required; it stays with the other `refs/archive/*` refs unless the owner says otherwise. The job's close: `disk-report`, the `port/`, `port-v2/` rows deleted or cut to what is kept, a `Disk:` line in the ledger.

**Acceptance:** `main` pins released tags; every step of the chain is in the ledger.

---

## Appendix: spec coverage

| Spec | Task |
| ---- | ---- |
| §4.1 preparation, E8c speedups, judged against 456fa4d | 1; B6 in 9 |
| §4.2 detection M, O, W, R | 2, 3, 4 |
| §4.3 window, gain, the star SNR's gain and its source | 6a, 6b |
| §4.4 fit of record | 5, 6b |
| §4.5 refusals, vote (extended seeds vote; R6 reverted), FWHM, shape figures, not measured | 6b, 6c, 7a, 7s |
| §4.6 one depth, rule D, whole, determinism | 7a, 7b |
| §4.7 OSC and colour images | 3, 8, 11a |
| §4.8 list entry, ZP 4 | 8, 19 |
| §4.9 public surface, `FrameOptions` 1000, no stacking default | 7a, 8, 11a |
| §4.10 no global switches | Global Constraints; 9 Step 3 |
| §5.1 Analysis figures, voter figures, `stars_detected`, schema, `star_metrics.flags`, Blink 500, cost | 7v, 8, 19a, 19, 24a |
| §5.1 / §12.3 what `trail_r_squared` holds | R-f; 8, 19a |
| §5.2 Measure, both stage-1 paths, second predicate, recalibration, not measured explicit (the plan's form), HT sums (the plan's type), `.athf` v4, `measure.json` v2 | 11a, 11b, 11c, 13, 21a, 21b, 21c1, 21c2, 21d |
| §5.3 registration, `residual` | 6c, 12, 21d |
| §5.4 common set, anchor's block, PSF weight per frame | 13 |
| §5.5 LN, no β reader | 14, 21d, 24b |
| §5.6 masters, SNR gain, stacking limit | 15 |
| §5.7 pipeline, P2-R16 | 11c, 24b |
| §5.8 absent never 0, the reader table, other readers (listed), hub check, corpus count | 0g, 18, 19b1, 19b2, 20b1, 24a |
| §5.9 verdicts, peers, Trailed, Defocused, Bright sky, low in the sky, optics apart, union, storage (the plan's form: R-a), the night figure (computed on read and shown) | V2, 8v, 19a, 19v1, 19v2, 20b2, 21c2 |
| §6 settings, star limits, contract | 11b, 19, 20, 22 |
| §7 versions and caches | 8, 11a, 11b, 11c, 14, 15, 16, 18, 19, 21e, 23 |
| §8.1 references and the record re-made at 3aaab3a (the Haze bar among them) | 0e, 0f |
| §8.2 identity (columns, dumps, `v1_*`, the judge), `BLOCK` / `whole` tests, threads, per-platform pins | 0e, 7a, 7b, 7s, 7v, 7c, 8v, 9 |
| §8.3 bars | 0f, V2, 9, 13, 24a, 24b |
| §8.4 platforms, suites, CI route, app smoke | 9, 16, 24c |
| §9 release chain and notes | 24c, 10, 17, 25 |
| §10 open limits, the flake | 9, 23 |
| §11 risks: gain pin, OSC prep identity, LN cost, fallback-only frames, hub null | 11a, 7c, 24b, 0g |
| §12.4 the owner's question that is left (does the release wait); §12.1 the three answered 2026-12-12 | top of this plan; 8v, 21c2, 24a, 24c |

## Follow-ups after this plan

- **The field shape map, the "optics" verdict** (owner, 2026-12-12: the next plan, not this one). Ellipticity and its direction per zone (3 × 3) over the field, so that a frame whose centre is round and whose corners stretch (tilt, coma, field curvature) reads "optics", apart from a trail, which stretches every zone one way. Its own spec and review; its input is the owner's 8 optics entries (2, 3, 4, 15, 16, 27, 28, 46; spec §5.9, §10). The owner's question of a small neural model for the verdicts was answered: not for the decision now; a classifier on the same signals later, only if it beats the rules on held-out labels the app collects.
- **The collab gate reads `snr_weight`** (owner, 2026-12-12; spec §12.1). The gate's `median_snr` rule (`collab/gate.rs:85`, `:284`) moves to `snr_weight`, and median star SNR is shown as information only. It touches the gate metric's three registry copies (hub, portal, app), which change together, so it is its own task after this plan; the port builds the gate as it reads today. Recorded in `docs/superpowers/open-items.md`.
