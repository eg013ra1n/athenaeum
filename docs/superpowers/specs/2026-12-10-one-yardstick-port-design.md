# One yardstick for star measurement: the port to production (starloom #4 and #5) — design

Date: 2026-12-10, revised 2026-12-13. Status: r4.5 (`task-SPEC7-handoff-r1.md`) writes in what Phase 1 (Tasks 3 to 7y) ruled and found: the contract of the per-star identity (7a-IDENTITY) and the list of ruled departures from the record (None not 0, the domain rule) (§8.2), how a host decides raw or calibrated (§4.3), the residual's pixel set (§5.3), and the references the port's code cites (§13); each marked "(controller, 2026-12-13, ...)". r4.4 (`task-SPEC6-handoff-r1.md`) writes in Task V2's numbers of record (chi-z's peers, the bright-sky bar, the low-in-the-sky altitude, the focus reference; §5.9, §8.3, §12.2, §12.3, §13) and turns the night note into the night figure on the owner's answer of 2026-12-13 (§2, §3, §5.8, §5.9, §12.1, §12.3), each marked "(controller, 2026-12-12, V2)" or "(owner, 2026-12-13)". r4.3 with the R6 revert (`task-SPEC5-handoff-r1.md`): extended seeds vote again, as the record had them, and the flags of record gain `--v1-ext-vote 1` (§3, §4.5, §8.1, §8.2, §10, §12.2, Appendix A) (controller, 2026-12-12, R6-REVERT). r4.3 (`task-PLAN3-handoff-r3.md`) writes in the owner's three answers of 2026-12-12: B2's lost plane confirmed (§8.3, §12.1), a Defocused frame shows its figures and stays unusable (§3, §5.8, §5.9, §12.1), and the collab gate reads `snr_weight` with median SNR shown as information only (§12.1); each marked "(owner, 2026-12-12)". The one question left for the owner is whether the release waits for the verdicts (§12.4). r4.2 (`task-SPEC4-handoff-r3.md`) names the head of record, rustafits `diag/one-yardstick` 3aaab3a, and rewrites
every place that left it open (header, §1, §2, §3, §8.1, §8.2, §11, §12.2, Appendix A); holds the HFR bar to the record (§3, §8.3); makes the
SNR figures one item (§12.4); and cites the verdict code's methods (§13); each marked "(controller, 2026-12-12, SPEC r4.2)". r4.1 (`task-SPEC4-handoff-r2.md`) writes in the controller's
ruling on chi-z's peers, marked "(controller, 2026-12-12, SPEC r4)" (§3, §5.9, §8.3), and the ledger's rulings and
outcomes after r3.1 that r4 did not carry, each with its own mark: S6's outcome (§8.1, §8.3), V1a's R5–R8 (the trail
evidence, extended seeds, the SNR family; §3, §4.5, §5.1, §5.8, §5.9; R6 was reverted later, §4.5), V1b's R7a and R7b and V1b r2's ruling (the star
SNR's gain, the limit bar on the voter figures; §4.3, §5.1, §8.3), and what they change in §7, §9, §11, §12 and
Appendix A. The head of record is 3aaab3a (below; §12.2). r4 wrote in the
owner's V1c labels and the rulings on them (`task-SPEC4-handoff-r1.md`), each marked "(owner, 2026-12-12)" or
"(controller, 2026-12-12, V1c)": the bad-frame verdicts' design (§5.9), and where it touches the goals (§2), the
rulings table (§3), the consumers (§5, §5.8), the bars (§8.3), the open limits (§10) and the questions (§12). Next:
the plan revision, whose verdict task sets the numbers §5.9 leaves to it; then the owner with the plan. r3 wrote in
every ruling since 2026-12-10
(`task-SPEC3-handoff-r1.md`): one path and one depth (§4.6), the star limit that counts voters (rule D, §4.6), the
shape figures (§4.5), the `.athf` weight and block bit (§5.2–5.4), the consumers whose numbers move (§5.8), the
Analysis cost (§8.1) and the bad-frame verdicts as requirements (§5.9). r3.1 writes in the controller's rulings on the
Fable review F2 (`task-F2-report-r1.md`; `task-SPEC3-handoff-r2.md`), each marked "(controller, 2026-12-11, F2 #n)":
not measured is explicit and absent (§5.2, §5.8), the figures S6 defines and measures (§5.1, §8.1), counts and sums
under the limit (§5.2), the stored `whole` flag (§4.6), `star_metrics.flags` (§5.1), σ_d as coded (§4.5), the
registration cuts (§5.3), the binding-limit run (§8.3) and the owner's questions (§12.4). r3.1 named S6 (§8.1) the
last measurement before any port code. r2 changes stay marked "SPEC r2 controller decision N";
where a later ruling replaces one, the text says so.
Code of record: rustafits `diag/one-yardstick` at `3aaab3a`, run with the flags of record (Appendix A); probe pin
`~/.athenaeum-acc/detect-bench/bin/oy_probe-3aaab3a` (controller, 2026-12-12, SPEC r4.2). The reason: 3aaab3a carries every measurement ruling the port
adopts (R5 |⟨χ⟩|, R7a the one path's gain, `TRAIL_CHI_Z` 5.6, the own sky median; R6, extended seeds do not vote, was adopted there and is reverted by `--v1-ext-vote 1`, §4.5) and V1c ran on it; a1833ad
holds none of them. The local `refs/archive/diag-one-yardstick` ref points at 3aaab3a (moved by the controller, 2026-12-12); a1833ad,
d3cfc10, 66fa35a and ef1c1fd are its ancestors, so all stay reachable until the port's release (SPEC r2 controller decision 6).
What led here: a1833ad (ledger 1732) was the last head the ledger named; S6 ran on d3cfc10 (on a1833ad) and stopped, and the controller then held
its voter definitions back for V1 (ledger 1777–1796). V1b built the V1 rulings on 66fa35a and V1b r2 on 3aaab3a (on 66fa35a; not pushed), and V1c
ran `oy_probe-3aaab3a` with `--v1 1` (ledger 1869, 1910, 1925). The reference outputs and the identity of §8.2 are re-made at 3aaab3a with the
flags of record before any port code (a plan task); the record's numbers in §4.5, §4.6 and the Limit and Shape truth bars, measured before R6, stand as written: with R6 off, 3aaab3a equals a1833ad and d3cfc10 on every figure (76 of 76 comparisons, 0 cells; Task 0f, `task-0f-report-r1.md`, `task-0f-report-r2.md`) (controller, 2026-12-12, R6-REVERT). Where a1833ad is cited below, it is the place a past measurement was made. Released Measure:
rustafits `main` 456fa4d (1.10.0) under starloom 0.3.0. Releases: nothing is published before the acceptance on the
branch heads and one owner gate; then rustafits 2.0.0 with a solvemyastro patch release, starloom with #4, then
Athenaeum (§9; SPEC r2 controller decision 1).

Citations: "ledger N" is a line of `.superpowers/sdd/2026-12-06-starloom-issues-4-5/progress.md` (the entry is named
beside it); "R3" is `docs/superpowers/research/2026-12-07-one-yardstick-star-measurement.md`; "R5" is
`2026-12-09-star-detection-references.md` in the same folder; "bars" is `bars-r3.md` in the ledger's folder. Papers
are in §13 and cited by author and year.

## 1. Problem and intent

Issue #5: on soft-star frames Measure and Analysis read a star FWHM at the 1.5 px floor. The cause, measured on the
reporter's own frames: the frame's field width was decided by single raw pixels (warm pixels, cosmic rays on soft
stars' peaks), and that width then re-shaped every fit (ledger 241, D1; ledger 729, SA (a)). Issue #4: the quad seed of
registration fails on a sparse subject (fixed on starloom `fix/sparse-subject-quad-seed`, 2d2823d, ALIGN_VERSION 2).

The owner's answer is one yardstick, as PixInsight and Siril do it: detect stars, fit each star once with one profile,
and take the frame figure as the median of those fits (ledger 353). One star list per frame serves every consumer
(ledger 368). The E phase found and validated that path on truth and real data and closed with a code of record
(ledger 1541). This spec ports it to production. #4 ships in the same starloom release (ledger 6; memory ruling
2026-12-06), so users re-measure and re-register once.

After the close the owner ruled on what the port carries (2026-12-10 and 2026-12-11):
- one yardstick means one path and one mechanism in both hosts, not equal numbers (ledger 1643);
- each host keeps a star limit the user can set to any value, by default 1000 in Analysis and 9000 in stacking
  (ledger 1643);
- one depth everywhere: the prescreen runs in Analysis and in stacking, and there is no "Star fitting" setting
  («Один способ», ledger 1711);
- β and eccentricity are read from the brightest voters, and each star's eccentricity loses its noise bias
  («Исправлять», ledger 1710);
- the app must find stars well, know which frames are bad and why, and never force star figures from a trailed frame
  (ledger 1638, 1643).

Tasks S1–S5 and F1 built and measured the limit and the shape figures on the diag branch. The code of record is
3aaab3a (header (controller, 2026-12-12, SPEC r4.2)). a1833ad (ledger 1732) held the limit and the shape figures; S6 then measured the other voter figures
and V1 the bad-frame verdicts (§8.1, §5.9), on later heads that 3aaab3a descends from.

## 2. Goals, non-goals, anti-goals

Goals
- The record's measurement in rustafits `star_measure`, written fresh from the diag code, bit-identical to the probe on
  every judged set (§8.2), with no process-wide switch.
- One star list per frame for Analysis, stacking weights and rejection (common set included), registration (mono and
  OSC), LN and the transparency zero point (ledger 368).
- The second yardsticks removed from Settings and configs (ledger 391), and no depth setting added (ledger 1711).
- One star limit mechanism in both hosts, each host's limit a Settings value (§4.6, §6; ledger 1643).
- Every owner bar re-met on release-profile code at the branch heads, before anything is published: B1–B7, B6 at ×1.15
  against the released Measure (ledger 1437), the limit and shape bars, and the consumer bars of §8.3 (SPEC r2
  controller decisions 1 and 5).
- A bad frame carries its verdicts and their reasons (Trailed, Defocused, Bright sky, Not measured); a trailed or
  not-measured frame carries no star figures, and a bright-sky frame keeps them (§5.9).

Non-goals
- New methods. The E phase and Tasks S1–S6 are closed and the port carries 3aaab3a's record (V1 rulings included, controller, 2026-12-12, SPEC r4.2)
  as written here (the voter figures, the trail evidence; §3; extended seeds vote, R6 reverted, §4.5); open limits (§10) stay open, with no arm.
- A verdict for field-dependent shape (optics: tilt, coma) (§5.9, §10).
- A verdict or a note for a whole night of mildly oval stars equal to the object's other nights: the user judges
  nights on the Analysis chart (§5.9).
- A verdict, a mark or a note for a whole night of soft stars: a night shows its FWHM figure beside the setup's best nights' figure and
  nothing is judged; the owner reads the figure (§5.9) (owner, 2026-12-13).
- solvemyastro's own detector (R3 §F, "left alone"); `ImageAnalyzer::detect_fast_data` stays in rustafits for it.
- Re-judging values already published to the hub.

Anti-goals
- A global switch, an environment variable or a feature flag that selects a method (E5k decision 3, ledger 1349).
- A frame width or frame β that reaches a fit (ledger 353).
- A copied line from Siril, SExtractor, sep's core (GPL/LGPL) or any other program (CLAUDE.md).

## 3. Rulings and decisions this design rests on

| What | Decision | Source |
| ---- | ---- | ---- |
| One yardstick | detect → one fit of one profile per star → frame = median of those fits; selection is yes/no only Rule D's weights (R / visited) are sampling weights: they make the kept voters stand for all of the frame's voters (Horvitz & Thompson 1952). They select nothing and re-measure nothing, so selection stays yes/no (controller, 2026-12-11). | owner, ledger 353 |
| Scope | one list per frame: Analysis, weights + rejection, registration mono AND OSC (`detect_fast_data` path goes), zero point; every set re-measured and re-registered once | owner, ledger 368 |
| OSC | measured once on the mosaic's green sites; star weights one set for all channels, noise weight may stay per channel; the 2026-12-07 "same number in Analysis and stacking" is replaced by Q4 and the 2026-12-11 ruling (one path, each host its own pixels; below) | owner, ledger 369–372; ledger 1600, 1643 |
| Settings | remove the PSF model choice, the Peak/Full/Structure seed sources and `fitStars` | owner, ledger 391 |
| Referee | B2/B4 keep PixInsight; a per-star size rule is one yardstick, a rule that reads the frame is not | owner, ledger 391; bars amendment 2026-12-07 |
| Zero point | map stars take their fit from the list; an unmatched one is fitted once by the same routine; apertures stay; ZP_VERSION 4 | controller, ledger 387 (R3 Q1) |
| No mosaic | an RGB master or externally debayered file is measured on its G plane | controller, ledger 388 (R3 Q3) |
| Figure | the effective (pixel-convolved) FWHM; the frame's FWHM is the median over the kept voters, weighted by rule D's weights (all 1 when the limit does not bind) | OY1 decision 1, ledger 484; S3 decision, ledger 1691 |
| One yardstick, two hosts | one path and one mechanism, not equal numbers; each host keeps a star limit the user sets to any value, default 1000 in Analysis and 9000 in stacking; replaces SPEC r2 decision 2 ("one constant both hosts pass") and Q3's removal of "Max stars" | owner 2026-12-11, ledger 1643 |
| Star limit (rule D) | the limit counts voters: the brightest candidates first until ⌈N/2⌉ voters at weight 1, then a van der Corput order over the rest until N voters at weight R / visited; a frame whose candidates are all visited is measured whole and stores the `whole` flag (§4.6; controller, 2026-12-11, F2 #8); the detection list is never cut | controller S3 decision, ledger 1677, 1691; kept after S4 and F1, ledger 1708 |
| No seed cap | a cut of the detection list at N seeds is not harmless at any N below 9000 and makes a good frame not measured (the cocoon single at 1000) | controller, ledger 1615, 1647 |
| One depth | the prescreen (pre-fit SNR ≥ 0.6 ν₀, no saturated pixel in the start window) runs in Analysis and stacking; no "Star fitting" setting; stacking no longer fits stars too faint to vote; reverses Q2's two depths and the 2026-12-09 amendment | owner «Один способ» 2026-12-11, ledger 1711 |
| Shape figures | frame β and eccentricity from the shape voters (vote SNR ≥ 90, else the 10 highest), a plain median over the kept ones; each star's eccentricity Rice-debiased by its own fit's σ | owner «Исправлять» 2026-12-11, ledger 1710; plain median: controller S5 decision, ledger 1724; adopted S5 r2, ledger 1729 |
| Extended seeds | extended seeds vote, as the record had them; the extended share is reported per frame as a verdict signal (`ext_share`), not as a vote rule (§4.5). V1a's R6 ("an extended seed does not vote") was adopted (ledger 1853; accepted V1b, ledger 1903–1906) and is reverted after Task 0f: it raised B1's error from 2.05 % to 19.05 % and T3 wide's from 1.35 % to 4.51 % against truth and left B7's two frames without a figure, and its benefit was judged only by agreement with production's statistic (`port/rec3/trace/out/ident-xv.txt`, `task-0f-report-r2.md`) (controller, 2026-12-12, R6-REVERT) |
| Voter figures | HFR, star SNR, SNR weight and PSF signal are D-weighted medians over the voters as S6 built them, `snr_weight` in one unit system; today's scale is not kept (§5.1) | controller 2026-12-12, V1a R7, ledger 1854–1856 |
| Star SNR gain | the one path's gain, the one the star's own fit uses (header, else the cell estimate), its source recorded per frame; reverts R7's "domain's gain" fix (§4.3, §5.1) | controller 2026-12-12, V1b R7a, ledger 1883–1887; its reach to `c`: V1b r2, ledger 1918–1920 |
| Limit bar, voter figures | the limit moves a frame figure by less than half its within-night spread: `snr_weight` 10.2 %, `psf_signal` 7.2 % at p90; median SNR fails on every version and is no frame-quality figure (§8.3, §12.1) | controller 2026-12-12, V1b R7b, ledger 1888–1899 |
| HFR limit bar | held to the record: at N 1000 and N 2000 against uncapped, on binding real frames (trailed apart), no frame past 1.5 % in `median_hfr` beyond the record's own two (1.599 % and 1.580 %), which the port may not make worse; S6's miss was accepted as an own bar mis-set, and HFR feeds no cull and no gate (§8.3) (controller, 2026-12-12, SPEC r4.2) | controller 2026-12-11, S6, ledger 1783–1784; the restatement: SPEC r4.2 |
| Stored weights | `.athf` keeps each fit's weight and a block bit, and the frame's `whole` flag; "binds" means not whole; registration reads every fit of a whole list and the block's fits of a list that is not whole; when a member binds, the common set compares the anchor's block; no consumer tests a weight for == 1 | controller S3 decision, ledger 1691; `whole`: controller, 2026-12-11, F2 #8 |
| Blink overlay | the 500 brightest voters, display only | owner 2026-12-11, ledger 1631 |
| Bad frames | find stars well, know which frames are bad and why; a trailed frame carries a verdict and a reason, never forced star figures | owner 2026-12-11, ledger 1638, 1643; controller (V), ledger 1650 |
| Trailed verdict | reads every seed the line test classified, not only the voters; the order Trailed, Defocused, No stars is replaced by several verdicts per frame (next row) | controller 2026-12-11, ledger 1636; controller 2026-12-12, V1c |
| Verdicts | Trailed, Defocused, Bright sky (twilight, moonlight, low in the sky, unknown), Not measured; a frame may carry more than one, and withholds the union of what each withholds; Not measured and Trailed withhold their figures; Defocused and Bright sky keep theirs, and a Defocused frame stays unusable (owner, 2026-12-12) (§5.9, §12.1) | controller 2026-12-12, V1c; Bright sky and Defocused: owner 2026-12-12 |
| Peers | the frame set (the pointing, never OBJECT) on the same setup (camera + telescope); the relative Trailed rule over all its nights; chi-z, the background rule and Defocused's frame rule on the frame's own night with the same filter and exposure; no frame set → today's group key; at least 5 frames (§5.9) | all nights for the relative rule: owner 2026-12-12; chi-z on the own night: controller 2026-12-12, SPEC r4 (ledger 2035–2036); the rest: controller 2026-12-12, V1c |
| Trailed, relative | frame eccentricity minus its all-nights peers' median ≥ 0.10 → Trailed, "more oval than its peers"; ecc ≥ 0.88 and chi-z ≥ 5.6 (among own-night peers) stay (§5.9) | controller 2026-12-12, V1c; chi-z's peers: controller 2026-12-12, SPEC r4; 5.6 as R2's text says: V1b, ledger 1901 |
| Trail evidence | \|⟨χ⟩\| over the shape voters (Bernstein & Jarvis 2002) replaces trail R² (§5.1, §5.9) | controller 2026-12-12, V1a R5, ledger 1852 |
| Whole nights | a night of mildly oval stars equal to the object's other nights: no verdict, the user's call on the Analysis chart; a night of soft stars: no note, no mark, no verdict; the night shows its figure (median FWHM) beside the setup's best nights' figure, and the user judges (§5.9) | owner 2026-12-12; the figure instead of a note: owner 2026-12-13 |
| Defocused, Bright sky, optics | Defocused only on a normal sky; "low in the sky" is a Bright sky reason; optics gets no verdict in this port; no dew verdict (§5.9, §10); Bright sky reads the measurement's own sky median | controller 2026-12-12, V1c; no dew: V1a R1, ledger 1836; own sky: V1b, ledger 1902 |
| Two hosts' pixels | each host measures its own pixels (Analysis the raw light, stacking the calibrated light); the OSC calibrated mosaic is kept, one recalibration | owner 2026-12-10 (Q4), ledger 1600 |
| Public texts | no PixInsight figures in release notes or issues; compare against truth and the previous version | owner 2026-12-10, ledger 1600 |
| Release order | acceptance on the branch heads and Linux + Windows runs first, then one owner gate, then the release chain; a failed owner bar stops every publish | SPEC r2 controller decision 1 (F1) |
| Version route | rustafits 2.0.0 + a solvemyastro patch release widening to `>=1.9.1, <3`; publishes owner-gated | SPEC r2 controller decision 7 (Q5) |
| Registration bar | no frame lost that registered before; B5's master FWHM the arbiter; the 0.02 px residual tie and the corner displacement reported | SPEC r2 controller decision 7 (Q6) |
| Detector | P (pass 1 → field width → pass 2 → knot tests) at k 6 | SA decision 1, ledger 780 |
| Gain | header EGAIN in the data's units, else the frame's estimate, never sky only | SA decision 3, ledger 789 |
| Screen | release screen m = 0.6, the one depth's (above) | E4h decision, ledger 1028 |
| Event mask | arm M accepted, mono White planes; the mask is the one path for every frame, no dark map | E5c decision 1, ledger 1102; owner «Только маска», ledger 1089 |
| OSC detection | plane 2 (R + G1 + G2 + B super-pixel sum at pitch 2) + the native mask | owner ruling, ledger 1229; E5i decision 1, ledger 1278 |
| W | a width pool under 5 readable reads takes the no-read path, both planes | E5j decision 1, ledger 1309 |
| Detection of record | 7e5363c flags + the fit of record | E5k decision 1, ledger 1342 |
| P1 | the active-set bound fix is a bug fix, taken | E6a decision 1, ledger 1377; E6b decision 1, ledger 1408 |
| Exact finish + bar | fit of record = P1 + exact finish (arm X); B6 owner bar ×1.15, re-measured on release code | owner «Точный финиш, ×1.15», ledger 1437 |
| R | the per-seed own-scale rescue is taken | E8a decision, ledger 1492 |
| Prep speed | number-preserving; the bar's denominator is the released Measure | E8a decision, ledger 1493; E6c next step, ledger 1440 |
| One path of record | X + R + E8c (9cfad12, = ef1c1fd at default); with the limit, the screen in both hosts and the shape figures: rustafits `diag/one-yardstick` 3aaab3a with `--cap-rule voters --s3-screen 1 --shape 1 --s6 1 --v1 1 --v1-ext-vote 1 --depth voters --screen-m 0.6` (Appendix A; controller, 2026-12-12, F3), plus `--v1-ext-vote 1` (controller, 2026-12-12, R6-REVERT); a1833ad held the limit and shape figures, and the V1 rulings above came after it, on d3cfc10, 66fa35a and 3aaab3a (header, §12.2) (controller, 2026-12-12, SPEC r4.2) | E8c decision, ledger 1510; E-phase close, ledger 1541; S5 r2, ledger 1732; head: controller, 2026-12-12, SPEC r4.2 |
| β lower bound | stays 1.5 | E8d decision, ledger 1538 |
| #4 | ships with #5 in one starloom release | owner 2026-12-06, ledger 6 |

## 4. The measurement (rustafits `star_measure`)

The port is a fresh implementation of the record's path at its record values. Each number below is the record's; the
port keeps it as a named constant, not an option, unless §4.9 lists it as a parameter.

### 4.1 Preparation

Background mesh, noise model (multiresolution support), sky median and mesh interpolation are computed as production
computes them, with the E8c speedups (ledger 1498; `task-E8c-report-r1.md`): banded layer smoothing, a significance
mask judged where read, exact histogram order statistics in place of sampled medians, gathered samples, per-tap weights
in the mesh interpolation. The speedups become the implementation behind `star_measure::domain`'s functions
(`background_mesh`, `noise_model`, `noise_mrs`, `sky_level`), which today call `analysis::background`'s
`estimate_background_mesh` and `estimate_noise_mrs`. One implementation then serves the mono path, the green path and
every other `star_measure` caller (starloom's channel noise, `m_star`, `n_star`); `analysis::background` stays as it is
for `ImageAnalyzer` (solvemyastro's detector). Their output bits do not
change (`E8C_CHECK`: 0 differing bits, ledger 1499–1501; the E8c report counts 760+ frames). E6c's next step put the speed task into the port
plan, judged against 456fa4d's production time because these functions are shared (ledger 1440). The mesh cell
statistics keep the quickselect whose order the final mean depends on (E8c report, table).

The green path did not use the copies in the record ("`green_oy` still uses production's prep: the same copies can
serve it in the port", ledger 1509), so bit identity on masked (green-phase) inputs is proven by the port (§8.2), not
inherited.

### 4.2 Detection of record

P, production's whole detection at threshold 6 (SA decision 1, ledger 780): pass 1 on the 3×3 median plane, the field
width from half-maximum reads, pass 2 at that width on super-pixel sums, the knot tests (`knot_metrics`, `knot_bounds`,
`knot_verdict`) and the extended flag (R5 decision table; the R3 "pass 1 only" design was reopened by R4 and replaced by
P, ledger 427, ledger 780). The field width stays inside detection: it sets pass 2's scale and the knot bounds and
reaches no fit, no window and no consumer.

On top of P, four rules of record:

1. **M, the event mask** (E5b/E5c; van Dokkum 2001; Bosch et al. 2018). On a plane stated White and measured as a mono
   plane, a pixel is an event when (a) it stands Z = 5 local σ above the median of its 8 neighbours, the local σ being
   the larger of the noise map at the pixel and 1.4826 × the neighbours' MAD, after a pre-test d > Zσ; and (b) its 8
   neighbours without their largest, above the median of the 5×5 rim, hold less than θ = 0.5 × 0.510729 of the pixel
   above that rim (0.510729 is the least share a pixel-integrated Gaussian of FWHM 1.0 px puts there at any sub-pixel
   phase, R5). Events are in-painted with the median of their 8 neighbours, read on the plane as it was, on the planes
   that pass 2, the width reads, the centroids and the knot tests use. Pass 1, the saturation test and the fit read the
   original plane. The mask is the one path for every frame; no dark map (owner «Только маска», ledger 1089).
2. **O, OSC detection** (E5f–E5i). Detection runs on plane 2, the R + G1 + G2 + B super-pixel sum at pitch 2 (owner,
   ledger 1229). The event mask runs on the native mosaic (E5g, ledger 1209): a per-colour sky and noise grid (cell 256,
   stride 8), each colour divided by its own noise, M's two tests on the native 5×5, in-painting from the same-colour
   neighbours. Seeds map back to native pixels as 2x + offset with peak / 4 (E5f). `local` (E5h) is not taken
   (ledger 1255).
3. **W, the small-pool rule** (E5j decision 1, ledger 1309). A width pool with fewer than N_min = 5 readable reads
   takes the detector's no-read path (`FieldWidth::unmeasured`, 3 px, and `WidthEnvelope::at`). Both planes.
4. **R, the own-scale rescue** (E8a, ledger 1475; Lindeberg 1998; Bertin & Arnouts 1996). For each seed the knot tests
   call structure: (1) its own scale is the first maximum of the plain matched-filter response along the field width
   × √2^k, read from the top, up to F_TOP = 64 px, refined by a parabola in log width, on 2^L block sums from a kernel
   σ of 2 px (at least 2 blocks per σ, L ≤ 3); (2) its own centre is the iterated Gaussian-windowed centroid at that
   scale (σ = scale / 2.355, at least 4 blocks per σ, at most 16 iterations, stop at 0.01 px; a centroid that walks
   beyond half the scale keeps the record's verdict); (3) the knot test at its own scale and bounds, with the response
   at or above the threshold, keeps a star or an extended source at its own centre; (4) one star, one seed: structure
   seeds within half the own scale are its fragments, and a rescue that lands on a compact source the record kept is
   withdrawn. The seeds' order and every other seed are untouched.

Not taken, code left on the diag branch: arm C, window centroids (E5d decision 1, ledger 1133), arm S, the saddle rule
(E5e decision 1, ledger 1161), the bank arms A1–A5, N, Z (SA decision 1, ledger 780).

### 4.3 The window and the gain

The window follows the star (OY2 / E4): the growth curve from the seed to its sky edge (Stetson 1990), at most 64 px,
brighter neighbours' cells masked (`nb_mask`, `nb_all`) rather than the window shrunk; half-size =
ceil(2 × 2 × s_half) clamped to 5…64 px (factor 2, OY1 flags); a window that grows refits once (`grow_bound 1.5`,
`grow_snr 5`); a seed whose window crosses the frame edge is refused `Border`.

The gain rule is Cells (E4; SA decision 3, ledger 789): the domain's stated gain (header EGAIN in the data's units);
else on a raw frame the photon-transfer slope over 64 px background cells, 32 level bins, weighted least squares with
one 4-standard-error drop round (Janesick 2007); else on a calibrated frame, or when the cell estimate fails, the sky
ratio sky / σ² (Howell 1989; Merline & Howell 1995); else the fallback (16 000 calibrated, 1.0 raw). Never sky only.

The star SNR's shot term and the aperture correction read this same gain, the one the star's own fit uses, and its
source is recorded per frame (controller, 2026-12-12, V1b R7a; ledger 1883, 1918). Production's rule, no gain in the
header and so no shot term, is not kept. The reason: it makes the figure depend on whether the capture software
writes EGAIN, ×1.62 (median) on the 517 frames without it, so two identical cameras would read 1.6× apart; that
breaks the collab gate across members and any comparison across rigs (ledger 1884).

**Raw or calibrated: the host does not guess** (controller, 2026-12-13, DOMAIN RULING r2, refining r1). The gain rule picks the
cell estimate only on a raw frame, so the domain a host passes decides the gain. One rustafits function decides a file's domain
by its sample format: integer samples (FITS BITPIX 8 / 16 / 32; XISF UInt8 / UInt16 / UInt32) are `RawAdu`; float samples
(FITS -32 / -64; XISF Float32 / Float64) are `Calibrated`; the header gain is the stated gain. `star_dump` and Analysis (Task 18)
call it. starloom passes `Calibrated` with the host's gain for a plane it calibrated (any master applied: the cell estimate is not
valid on flat-divided data; DOMAIN RULING r1, host part), and the file's domain from the same function for a plane it did not
calibrate (Task 11a). The probe decides by its reader's output kind, not by the file: FITS BITPIX 8 / 16 read as raw, BITPIX 32,
-32 and -64 as calibrated, and every XISF as calibrated, because the XISF reader returns Float32 for every sample format. That
is wrong for an integer XISF and a BITPIX 32 FITS. Evidence: the corpus file `test.xisf` is a N.I.N.A. raw light (ATR2600C, GAIN
101, OFFSET 200, RGGB, UInt16, no EGAIN); the probe measured it as calibrated with the sky-ratio gain 2.1363 e/ADU, and the sky
ratio on raw data counts the bias pedestal as signal (an IMX571 at gain 101 is near 0.25 e/ADU in 16-bit units). V2's 8 959
verdict frames are all FITS read as raw, no XISF, so the rule touches no verdict frame. It is a ruled departure from the record
(§8.2). Cost if wrong: an integer-sample file that was in fact calibrated gets the cell estimate instead of the sky ratio (the
sky ratio only if the estimate fails); the gain source is recorded per frame, and Task 24's gain gate (the host's gain against
the probe's gain column) stays the backstop.

### 4.4 The fit of record

One elliptical Moffat per star (Moffat 1969), parametrised by the FWHM along two axes, β free in [1.5, 10] (ln β
bounds; E8d keeps 1.5, ledger 1538), noise-weighted (per-pixel variance from the noise map and the gain's shot term,
Howell 1989), with one clip round (Holland & Welsch 1977; `clip_t 3.5`, floors 0.03). The solver is
Levenberg–Marquardt (Marquardt 1963) with Nielsen's damping update (Madsen, Nielsen & Tingleff 2004 §3.2) and the
projected active set (Kanzow, Yamashita & Fukushima 2004) applied to finite bounds only: P1, the fix of a bug where an
infinite span froze the amplitude (E6a decision 1, ledger 1377). Engine 7's start (the amplitude from the 3 × 3 block).

Pixel integration (Anderson & King 2000; Lauer 1999): Gauss–Legendre n × n per pixel (Abramowitz & Stegun 1964,
table 25.4), n = 4 / 3 / 2 for a sampling scale under 1.8 / 2.6 px / above, inside `integ_radius` 1.0 × the start
FWHM, point samples outside, for the loose stages. The exact finish (E6c, owner ruling ledger 1437): the tight polish
(voters, SNR ≥ 20), the Gaussian-limit refit and its Δχ², and a grown window's polish rebuild their samples with every
pixel integrated at the star's order.

The Gaussian limit (E4f/E4g; Trujillo et al. 2001: the Gaussian is the Moffat's β → ∞ limit): a fit at β = 10 is refit
as a Gaussian. It votes only if its reduced Pearson χ² is within 3σ, Δχ² ≥ 2.706 against the bound Moffat (the 50:50
χ²₀/χ²₁ mixture of a boundary test: Chernoff 1954; Self & Liang 1987; Wilks 1938 for the interior case), and its SNR
≥ 37.

The full parameter set of the record is in Appendix A.

### 4.5 Acceptance, the vote and the frame figure

A fit is refused for exactly one reason (record's order): NoConverge; amplitude ≤ 0; NarrowerThanPixel (minor axis
under `narrow_min` 0.6); Line (axis ratio under 0.3, tested early); CentreAtRim; CentreMoved (the seed outside the
half-maximum ellipse with `centre_floor` 1.0); Runaway (half-window under 2 × the fitted FWHM); Quality (χ²/dof > 3
with `q_floor`, `peak_floor`); Clipped (core clips above max(2, n/20)); SkyNotFlat (ring scatter above 1.3 × the
expected σ, or slope × length above 1.5 σ); Blend (another seed inside the half-maximum ellipse); WideFaint; plus the
pre-fit reasons Border, NoFlux, TooFewPixels and Unfitted (a seed the screen skipped, or one the limit did not visit,
§4.6).

An accepted fit votes when its aperture SNR (Howell 1989) over r = max(1.5 × the geometric FWHM, 3) px is ≥ ν₀ = 20,
and it carries none of saturated, faint, β fixed, Gaussian-limit refused, Gaussian-limit weak, β at the upper bound
(`vote_bhi` 0).

**Extended seeds vote; R6 is reverted** (controller, 2026-12-12, R6-REVERT). V1a's R6 (ledger 1853) withdrew the vote of a fit whose seed the detection flagged
extended (§4.2). V1b accepted it (ledger 1903–1906) and 3aaab3a carries it; Task 0f then reverted it, and an extended seed votes as it did in
the record (a1833ad, d3cfc10). The reason: R6 raised B1's error against synthetic truth from 2.05 % to 19.05 % and T3 wide's from 1.35 % to
4.51 %, and B7's two frames (10-12:S:0016 and 10-12:H:0110) lost their figure; its benefit (dense fields reading 4–18 % lower in FWHM) was judged
only by agreement with production's statistic, which is no referee. The evidence: `port/rec3/trace/out/ident-xv.txt` and
`task-0f-report-r2.md`. The extended seeds' share is still reported per frame as a verdict signal (`ext_share`); it is a signal, not a vote rule.
The detection's flag is the root of the harm, not the vote (§10, E). The record's numbers in this section and in §4.6 stand as written:
with R6 off, 3aaab3a equals the record on every figure (76 of 76 comparisons, 0 cells; Task 0f), so nothing here is re-measured (controller, 2026-12-12, R6-REVERT).

**FWHM.** The frame figure is the median over the kept voters of each voter's effective FWHM: the fitted profile
convolved with the 1 × 1 px box (Gauss–Legendre 4 × 4 on each of 2 × 2 quarters), the half maximum found by bisection
along the major and minor axes, the geometric mean of the two (Anderson & King 2000; OY1 decision 1, ledger 484). The
median is weighted by each voter's weight under the star limit (§4.6; Horvitz & Thompson 1952; Kuk 1988). When the
limit does not bind every weight is 1, and the weighted median is the plain median bit for bit (S3 identity: 0 cells
on 949 frames, ledger 1686).

**β and eccentricity: the shape voters** (owner «Исправлять» 2026-12-11, ledger 1710; S5 r2, ledger 1729).
- The shape voters are the kept voters whose vote SNR is ≥ ν_shape = 90. If fewer than 10 pass, they are the 10 kept
  voters with the highest vote SNR (a tie goes to the earlier voter, as in the diag code).
- The frame β is the plain median of the shape voters' finite β; Gaussian-limit voters count toward the 10 but have no
  β. A measured frame whose shape voters are all Gaussian-limit voters therefore has no β (diag `oy/shape.rs`
  `figure`: no finite β gives `None`), so `median_beta` may be NULL on a measured frame and every β reader handles
  that (§5.1, §5.2) (controller, 2026-12-11, F2 #10). The reason: the diag code returns no β there, and the port
  reproduces it bit for bit.
- Each star's eccentricity is Rice-debiased. With d = 1 − f_min / f_maj, d²′ = max(0, d² − 2σ_d²) and the star's
  eccentricity is √(1 − (1 − √d²′)²). 2σ_d² is the mean excess of a Rice-distributed modulus's square over the true
  square, E[d̂²] = d² + 2σ_d² (Rice 1944–45); the same correction is the polarization literature's (Wardle & Kronberg 1974; Simmons & Stewart 1985)
  and the noise bias of the weak-lensing shape literature (Refregier et al. 2012; Melchior & Viola 2012).
- σ_d is the noise of one component of χ = d·e^{2iθ}, from the fit's own covariance, exactly as diag `oy/shape.rs`
  computes it (`chi_variance`, `sigma_of_matrix`, `star_ecc`) (controller, 2026-12-11, F2 #7). The reason: r3's
  "carried to d by the delta method" read as σ_d² = Var(d), whose debias 2·Var(d) is about twice the coded one on a
  round star.
  - A = JᵀWJ is the normal matrix of the final fit at its solution, over every valid pixel of its last evaluation,
    with W = 1 / σ²_pixel the fit's own weights (the sky and the model's shot term). There is no rescale by the
    reduced χ².
  - The inverse is taken on the unit-diagonal scaling of A: s_q = √A_qq and U_ij = A_ij / (s_i s_j); the columns of
    U⁻¹ for f_x, f_y and θ are solved by Cholesky over all the fit's parameters (8 with β free, else 7), and
    C_ik = (U⁻¹)_ik / (s_i s_k). Correlations with the centre, the amplitude, the background and β are therefore in C.
    A diagonal entry that is not finite or not positive, or a failed Cholesky pivot, gives no σ_d.
  - Var(d) is the delta method on the (f_x, f_y) block of C: with f_x ≥ f_y, d = 1 − f_y / f_x and its gradient is
    (f_y / f_x², −1 / f_x), mirrored when f_y > f_x. Var(θ) is C_θθ.
  - v = Var(d) + 4d²·Var(θ) is the variance of χ's two components together (dχ = e^{2iθ}(dd + 2i·d·dθ), two
    orthogonal parts). σ_d² = v / 2, so the debias d² − 2σ_d² is d² − v.
  - Where v is not finite or not positive, σ_d = C_D / snr with C_D = 1.5 and snr the vote's aperture SNR.
  - C_D = 1.5 differs from F1's 1.25 / snr on purpose. F1's 1.25 was the lab's measured scatter, a stand-in for the
    per-star covariance its offline analysis did not have. C_D is the Cramér–Rao bound of a Moffat of FWHM 2–6 px and
    β 2.5–4 at the vote's aperture SNR (F1's `fisher_f1.py`), because the S5 handoff took the constant from the bound,
    never from a bar. The larger constant errs on the side §11 calls harmless (a σ_d too large), not on the side that
    leaves bias. On the lab's clean round voters the robust scatter is 0.74–0.91 of the constant's σ_d (S5 r1 gate),
    so the constant is the larger, and no lab voter needed it.
- The frame eccentricity is the plain median of the shape voters' debiased eccentricities.
- Under a binding limit both shape figures stay plain medians over the kept shape voters; only the FWHM is weighted
  (controller S5 decision, ledger 1720–1724). The shape voters are the brightest stars and the block keeps them first,
  so the thinly sampled rest adds variance, not information: with weights, one real frame at N 1000 rested on about 27
  rest shape voters of weight about 37 and read 0.045 off in eccentricity; with the plain median, 0 frames past 0.02.

Why (F1, ledger 1703–1707; S4, ledger 1699; `task-F1-report-r1.md`):
- A round star's ellipticity modulus reads about 1.7–1.9 / √snr. The two components are unbiased; only the modulus is
  biased, and its scatter is the Cramér–Rao noise: 0.295 / 0.180 / 0.089 measured at snr 25–40 / 70–120 / 250–600
  against the bound's 0.299 / 0.178 / 0.092 (43 044 clean round Moffat voters of the lab).
- The bias matters below a true eccentricity of about 0.35. Uniform synthetic frames at 0.3 / 0.5 / 0.7 read
  +0.003 / 0.000 / 0.000 with the old estimator. Round synthetic frames read +0.16.
- β on faint voters is pulled down mostly by the vote's own SNR threshold (a selection: −2.4 % by the fit's SNR at
  25–40), and on real frames about half of the β trend with brightness is real (F1 §1; the Moffat profile's β as in
  Trujillo et al. 2001).
- σ gate (S5 r1, `s5-gate.txt`, fixed before the run): on the lab's clean round voters at SNR ≥ 90, the robust
  component scatter (1.4826 × MAD) over the median σ_d per SNR bin 90–120 / 120–250 / 250–600 / ≥ 600 is
  1.019 / 1.048 / 0.969 / 0.864 for the covariance, all ≤ 1.10, so the covariance ships (0 lab voters needed the
  fallback). The owner's ruling was to ship without the debias if the fit underestimated its own noise (round frames
  would then read about 0.11); the gate passed. The rms ratios are 1.24–1.70 (heavy tails; §10, §11).

Truth and real frames (F1 table; S5 r1 and r2; frame figure minus truth):
- round frames (177): the record +0.160 median, p90 0.251, max 0.278; the shape figure p90 0.075, max 0.144 (S5
  probe; F1's own estimate 0.000 median, p90 0.063);
- uniform 0.3 / 0.5 / 0.7 frames: within 0.001;
- the field-varying frame (truth 0.09): the record +0.060, the shape figure within 0.004;
- coma: the shape figure 0.614 against the record's 0.617; both read about 0.06 under truth, because a comatic PSF is
  not elliptical (controller, ledger 1718);
- β, shape voters: the worst FWHM × β class 0.44 % at the median; faint frames (median voter SNR < 66) −1.19 % against
  the record's −4.38 %;
- real frames: eccentricity reads 0.015 lower than the record (median; 0.041 lower at p90, 0.103 at most; real groups
  read 0.42–0.63 by their bright stars), and round frames fall from 0.12–0.28 to about 0; β reads +3 to +9 % higher on
  faint-star frames (§5.8);
- culling: the three trailed frames keep their rank; eccentricity Spearman against the record ≥ 0.927 in 13 groups.

Fewer than 10 voters: the frame is **not measured** (no FWHM, no β, no eccentricity, and none of the other figures read
from the voters, §5.1). Its figures are absent, never 0.0 (§5.8; controller, 2026-12-11, F2 #2). Under a limit N ≥ 10
the kept voters fall under 10 only when the frame's own voters do. The pre-pixel median stays a diagnostic only.

### 4.6 One depth and the star limit

**One depth** (owner «Один способ» 2026-12-11, ledger 1711). This reverses Q2's two depths (owner 2026-12-10, ledger
1600) and the bars amendment of 2026-12-09. Every seed stays in the list. A seed is fitted only if all of these hold:
- the limit visits it (below);
- it is not saturated in its start window;
- its pre-fit SNR is ≥ m × ν₀ with m = 0.6 (E4h decision, ledger 1028). The pre-fit SNR is the vote's formula on the
  data's own aperture flux: the maximum over r = 3, 3.5, … up to 4 × the start half, capped at 64, with the lowest of
  the candidate skies.

A skipped seed stays in the list with reason Unfitted (saturated ones flagged). The screen runs in Analysis and in
stacking alike. Stacking no longer fits stars too faint to vote, and Analysis has no "Star fitting" setting (§6).

Evidence:
- The frame figures are equal with and without the screen, 0 cells. On B6 every figure column matched on all 31 frames
  and only `oy_accepted` differed (ledger 1689). The probe's Full depth with the screen matched its Voters depth on 949
  frames (S5 r1 (h)).
- No voter is lost to the screen. The minimum voter pre-fit SNR is 0.846 ν₀ over 902 357 voters (S4, `s4-f.txt`).
- B6 costs ×1.013 against production's Measure with the screen and ×1.224 without it (ledger 1689). The owner's bar is
  ×1.15.
- Price: registration and LN get about 13 % fewer of the faintest fits. On B6 the median count of accepted fits is
  7 348 against today's 8 482 (minimum 860 against 1 716; ledger 1689). This is checked at master level in the
  stacking acceptance (§8.3).

**The star limit** (rule D; controller S3 decision, ledger 1677 and 1691; owner 2026-12-11, ledger 1643). The limit N
counts VOTERS: "at most N stars measured". Each host passes its own N from Settings (Analysis default 1000, stacking
default 9000; §6). The detection list is never cut. Neighbour masks and class tests read the whole list. Windows,
the screen and fits run only on the seeds the limit visits.
- **Candidates.** A seed is a candidate when its centre is at least 5 px from every edge and no pixel of its 3 × 3
  block is at or above saturation. These are detection data only. On the record no uncapped voter fails this gate
  (S2 gate (i), ledger 1673).
- **Block.** The candidates are visited brightest first by detection flux until ⌈N/2⌉ voters are found. Their weight
  is 1.
- **Rest.** The remaining R candidates are visited in a van der Corput (bit-reversal) order over their flux rank (van
  der Corput 1935), so every prefix spreads evenly over brightness. Visiting stops at N voters. Each fit visited here
  has the weight R / visited.
- **Determinism.** Fits run in parallel in fixed chunks of 256 seeds in visit order. A scan in visit order then cuts
  at the N-th voter, and fits after the cut are dropped. The kept set depends on neither the chunk size nor the thread
  count (S3 unit test; 3 against 10 threads, 0 cells).
- **Whole.** When every candidate is visited, every weight is 1 and the frame gets its uncapped figures, bit for bit.
  The result stores this as the frame's `whole` flag (diag `oy/s3cap.rs` `run`: `whole` is visits == candidates),
  and `.athf` keeps it (§5.2). A frame with fewer than N voters is always whole. A frame with exactly N voters is whole
  only when its N-th voter is the last candidate; otherwise the visit stops there, the rest's fits weigh R / visited,
  not 1, and its FWHM may differ from the uncapped figure. "Binds" means not whole, everywhere in this spec (§5.3,
  §5.4, §8.3), and no consumer tests a weight for == 1 (controller, 2026-12-11, F2 #8). The reason: the port never
  knows a frame's uncapped voter count, so whether it binds must be a fact the visit records. On the record, not whole
  means the frames with more than N voters plus any with exactly N whose N-th voter is not the last candidate.
- Unvisited seeds and non-candidates stay in the list as Unfitted.
- Stopping at the N-th voter is inverse sampling (Haldane 1945, as the diag code cites it). Its small bias on the
  rest's weights is not measured on its own; the bars read the figures (§10).

What each part buys (S4, an exact offline replay of one uncapped run, gate passed: rule D replayed at N 1000–9000
equals S3's outputs, 0 cells; ledger 1695–1698):
- **The block buys coherence across frames and 21 % fewer visits** than the rule without it (VC). VC keeps a
  different subset per frame, so the common-set proxy fails where members bind (20 of 20 groups at N 250, 2 of 5 at
  N 1000). Registration reads fits brightest first (`register/detect.rs` `stars_from_fits`) and the common set needs
  the same stars in ≥ 90 % of the members (`common_set.rs`), so a per-frame stride would pick different stars per frame
  (ledger 1668 (3)).
- **The rest buys representativeness, because bright stars are really wider.** Against the frame median, FWHM above
  SNR 400 reads +2.6 % on hc11 and +5.9 % on B6; the synthetic frames are flat from SNR 70, so the effect is real
  (controller re-gate, ledger 1707). The N brightest voters alone (BV, Siril-like) leave FWHM biased: at N 250, 49 real
  frames are past 1.5 %, the worst 18.3 % (F1, ledger 1707).
- **The weights are free.** They cost no visit. Without them (Dw), at N 1000 β moves past 3 % on 70 of 236 binding
  frames and eccentricity past 0.02 on 67 (rule D: 10 and 0, before the shape fix).
- **Simpler rules measured and rejected:** BV (the N brightest voters; FWHM biased, above), VC (no block; fails
  coherence and costs 12–31 % more visits), Dw (no weights; above) and F, the old cut at the first N seeds (it loses
  the figure of 71 / 52 / 2 binding frames at N 250 / 500 / 1000). Under F at N 1000 the cocoon single lost its
  figure: 986 of its first 1000 seeds are saturated, so it kept 3 voters of 6 897 (ledger 1647; S1, ledger 1667).

Results of rule D on the record (S3, ledger 1684–1691; S5 r2, ledger 1729–1732):
- The owner bars hold at N 1000 / 2000 / 4000 / 9000. FWHM against uncapped has a median |Δ| of 0.000, every group's
  FWHM ρ is ≥ 0.996, there are 0 worst-20 % swaps and 0 flips, and no good frame loses its figure.
- With the shape figures, on binding real frames (the three trailed frames apart), against uncapped: N 2000, 101
  frames, 0 past 0.02 in eccentricity and 5 past 3 % in β; N 1000, 134 frames, 0 and 5; N 500, 226 frames, 1 and 17;
  N 250, 306 frames, 9 and 40. FWHM_eff: 0 frames past 1.5 % at N 1000 and 2000.

### 4.7 OSC and colour images

A mosaic is measured once on its green sites (ruling, ledger 369): detection per §4.2 O; window, sky and noise from
the green phase; the one fit evaluated at the real green pixels in native coordinates (a quincunx of 1 × 1 px integrals,
R3 §E); the flux convention `CFA_APERTURE_VERSION` 2 (all sites over green sites) unchanged. An image with three
planes and no mosaic (an RGB master, an externally debayered file) is measured on its G plane with the same path
(controller, ledger 388).

### 4.8 The list entry (zero point)

The forced list's position map (`list.rs`) no longer refits stars at a frame β and field width. A map star within the
match radius of an accepted list star takes that star's fit; an unmatched one is fitted once at its catalogue position
by the same routine (§4.3–4.5, window from its own growth curve). Apertures, the forced list itself, the anchor and
the placement keep their rules; `F` in the aperture radius is the new frame figure (a derived quantity after the fits,
R3 §F). `ZP_VERSION` 3 → 4 (ledger 387).

### 4.9 Public surface: what goes, what stays, what is a parameter

Parameters a caller sets: the domain (raw ADU, calibrated, stated gain), the plane kind (White mono, Mixed, mosaic with
its Bayer pattern), the detection threshold (default 6), the star limit `max_stars` (counted in voters, rule D, §4.6),
the given positions (list entry, LN refits). There is no depth parameter and no `complete_unfitted` (r2's completion of
a Voters list into a Full one): the screen always runs (§4.6). Nothing else needs the completion. A lab tool that wants every seed fitted uses the diag branch, not the library (controller, 2026-12-11). Each host
passes its own limit from its Settings (Analysis default 1000, stacking default 9000; owner 2026-12-11, ledger 1643);
this replaces SPEC r2 decision 2's one public constant `DEFAULT_MAX_STARS = 9000` that both hosts passed.
`analysis_mode::FrameOptions` defaults to Analysis's limit, 1000, so the rustafits CLI keeps printing Athenaeum's Analysis numbers. The stacking adapter has no default: its caller passes the limit (controller, 2026-12-11). The detection list is never cut: the old `kept.truncate(max_stars)`, which kept the first
`max_stars` seeds in detection order before any window, neighbour mask or class test read the list, goes. Task 0ab
showed why a seed cut is wrong: it moves a figure through the crowd (the kept seeds' windows and masks), not only
through dropped voters, up to +2.06 % on a star-poor nebula frame (controller, Task 0ab). Under rule D the neighbour
masks and the class tests read the whole list. Given positions are fitted as given, outside the screen and the limit.
The screen applies to detected candidates only. A given position (a zero-point map star, LN's refit at a mapped position) is fitted as asked (controller, 2026-12-11).

Removed (breaking, R3 §H): `PsfModel` as an option, `BetaSource`, `frame_beta`, `beta.rs`, `plane_beta`, the two-pass
helpers (`prepare_plane`, `finish_plane`, `cross_plane_flags`, `sibling_seeds`, `point_like_sibling_seeds`),
`MeasureOptions::{psf_model, field_width, detect_width_hint, given_extended, mode}`, `Mode` (All, Budget, Brightest,
Population), `budget.rs`, `population.rs`, the residual-weighted `frame_shape`, `FieldWidth` from the public surface,
the `adapter` inventory items that serve the removed seed sources. Stays: `photometry` (SNR, HFR, ring skies, aperture
correction, `model_flux_in_fwtm`), `robust`, `signal_totals`, `trail`, `raw`, `substeps`, `green`'s helpers, the
saturation plane.

### 4.10 No global switches

The diag code holds its choices in process-wide statics (E5k decision 3: the likely cause of the `diag-oy` test flake,
ledger 1349). Each one's fate in the port:

| Diag global | Port |
| ---- | ---- |
| `oy::{PASS1_ONLY, FOUND, FULL_DETECT, DET_CFG, DET_OUT}` | gone (probe plumbing); the seed count is a field of the result |
| `oy::s1cap::SAMPLE`, `oy::s2cap::{BLOCK, GATE}` | gone (rules measured and not taken: S1, S2) |
| `oy::s3cap::{VOTERS, SCREEN, LOG}` | gone; rule D and the screen are the only path, the chunk of 256 a constant |
| `oy::shape::{ON, SIGMA}` | gone; the shape figures are the only path, σ_d from the covariance with the C_D / snr fallback |
| `e6a::FINITE` | gone: the active set on finite bounds is the only solver |
| `e6b::{SIGMA, MODE, COUNT_ON, EVALS, SAMPLES}` | gone; evaluation counts are fields of the diagnostics |
| `e6c::ON` | gone: the exact finish is the only finish |
| `e8b::LO_BITS` | constant β_lo = 1.5 |
| `e8c` `E8C_T`, `E8C_CHECK` env | gone; identity is a test (§8.2) |
| `seeds::e5a`, `e5d`, `e5e`, `e5h`, `e5i` statics | gone (arms not taken, traces) |
| `seeds::e5b::{ON, MONO, KEEP, LOG}` | gone; the mask runs when the plane kind is White mono (a parameter of the call) |
| `seeds::e5f::{PLANE, NATIVE, LOCAL, DERIVED}` | gone; a mosaic always takes plane 2 + the native mask |
| `seeds::e5j::{ON, N_MIN, LOG}` | constant N_min = 5, always on |
| `seeds::e8a::{MODE, LOG}` | gone; R always runs |
| `oy_bank` arms | gone |
| `OY_GAIN_DEBUG` env | gone; the gain and its source are fields of the result |

## 5. One star list per frame: the consumers

| Consumer | Today | After the port |
| ---- | ---- | ---- |
| Analysis (`FrameSummary`) | raw lights; `Mode::Budget` 500; Moffat 4 default; residual-weighted mean FWHM | raw lights; the Analysis star limit (voters, default 1000, a setting; §4.6, §6); the one screened depth; FWHM the median over the kept voters (weighted when the limit binds); β and eccentricity from the shape voters (§4.5); `median_beta` may be NULL on a measured frame (§4.5; F2 #10); fewer than 10 voters → `NoStars`; every figure a verdict withholds is stored and published absent (NULL / `null`), never 0 (§5.8; SPEC r2 controller decision 5; F2 #2) |
| Stacking Measure | calibrated lights; mono plane; OSC as three debayered planes; Auto = two passes with a group β (`.athm`) | calibrated lights (Calibrate path) or prepared lights (Prepare path); one list per frame at the screened depth and the stacking star limit (voters, default 9000, a setting); OSC on the mosaic's green sites (a `cfa__` mosaic kept as a mosaic too); RGB without mosaic (`osc__` three-plane files) on G; no β pass, no `.athm`; `.athf` keeps each fit's weight and block bit (§5.2; SPEC r2 controller decision 4) |
| Registration | mono: Measure's fits (`stars_from_fits`, `passes_register_cuts`); OSC and fallback: `detect_stars` on luminance | mono and OSC: the list's accepted weight-1 fits (every fit of a whole list, the block's of a list that is not whole; F2 #8) with the same cuts and `registration.max_stars` (§5.3); `detect_stars` and `luminance` go |
| Weights + common set (R-OSP-18) | per (group, plane); isolation 6 × plane FWHM; 3 planes read `ap_sum` | one set per frame from the list's weight-1 voters (by the stored flags, F2 #8); when any member binds (is not whole), the candidates and the warning share use the anchor's block (§5.4); PSF-family weights one per frame, the same value on every channel of an OSC frame; noise-family weights per channel |
| LN by star flux | seeds from `.p<plane>.athf`; refit at the group β; detection fallback | seeds from the list's kept fits on every plane (about 13 % fewer of the faintest, §4.6); the refit is the one fit at the warped position; apertures as today; no detection fallback |
| Masters, drizzle, SNR gain | `measure_planes_diagnosed`, own β under Auto; width hints for the best sub | the one path at the screened depth; G plane for a colour image; no width hints |
| Zero point | position-map stars refit at `Fixed(pm.beta)` with `pm.field_width` | map stars from the list (§4.8) |
| Frame verdicts | trailed, defocused from production's statistic | the verdicts of §5.9: Trailed, Defocused, Bright sky with its reason, Not measured, read against peers from the frame set on the same setup; a frame may carry more than one and withholds the union (controller, 2026-12-12, V1c); Trailed reads every seed the line test classified, not only the voters (a trailed frame has few voters because its stars are lines; controller, 2026-12-11, ledger 1636: M42 `_0054`, a trailed frame, has 53 voters; under the old seed cut it kept 2 at 2000, so a voters-only test would have called it No stars); a trailed frame carries no star figures (owner, ledger 1638; §5.9); judged on the corpus and on the owner's labels (§8.3; SPEC r2 controller decision 5) |
| Published figures (collab gate, frame meta, MCP, `file_details`) | `median_fwhm × scale` with no verdict check: a `NoStars` frame reads FWHM 0 | a figure a withholding verdict (Not measured, Trailed) withholds is `null` / "not measured" everywhere; a Defocused frame shows its figures (owner, 2026-12-12) (§5.8; SPEC r2 controller decision 5; F2 #2); the eccentricity, β, SNR and star-count figures move (§5.8) |

### 5.1 Analysis (core)

Analysis keeps reading raw lights (ledger 733: "the app never analyses calibrated lights"). `AnalysisConfig` loses
`psf_model`; `FrameSummary::from_measurement` reads the one path: `median_fwhm` = the frame figure, `median_beta` and
`median_eccentricity` = the shape figures (§4.5), and `median_snr`, `median_hfr`, `snr_weight`, `psf_signal` and
`trail_r_squared` over the voters (`trail_r_squared`: see "As ruled after S6" below). A frame with fewer than 10
voters takes the verdict `NoStars`, whose meaning widens from "no fit in the statistic" to "fewer than 10 voters", and
stores the figures it withholds as NULL (§5.8).
`star_metrics.fit_method` is `moffat` or `gaussian` (the Gaussian limit), `beta` is NULL for a Gaussian.
`AnalysisConfig::config_hash` moves with `MEASURE_VERSION` 9, the removed field and the star limit (a changed limit
changes a binding frame's figures), so every row is stale once (`row_is_stale`, `api/analysis.rs:261`).

**The figures read from the voters** (controller, 2026-12-11, F2 #3). Each per-star quantity is computed from the
star as today's code computes it: its HFR (`photometry::hfr`), its aperture SNR (`photometry::star_snr`), its flux
(`signal`, the model's flux inside the FWTM ellipse times the aperture correction) and its peak (the fitted
amplitude). Each frame figure is then the D-weighted median over the kept VOTERS (§4.6), non-finite values skipped
as today's `finite_median` skips them: `median_hfr` of the HFRs, `median_snr` of the SNRs, `snr_weight` =
(median flux)² / (noise² · background) and `psf_signal` = median peak / noise, both formulas as
`rf/analysis_mode.rs` writes them today. With no binding limit every weight is 1, and each is the plain median over
the voters. The reason: every figure reads one population, the voters, with one weighting, rule D's, because a plain
median over block + rest leans bright. β and eccentricity are the only plain medians, taken over the shape voters
(§4.5; S5 r2). S6 built them so on d3cfc10 (ledger 1778): each star goes through production's own post-fit steps
(`fit::correct_at_ring`), with no second fit.

**As ruled after S6** (V1a R7, ledger 1854–1856; V1b R7a, ledger 1883–1887). S6's jump against today reopened the
definitions (ledger 1786–1796); V1 settled them:
- The voter definitions stand. Today's scale is not kept: against today the star SNR reads ×3.3, `snr_weight` ×19 and
  `psf_signal` ×5.2; no definition keeps it, and stored rows already differ 2.9× from main (V1a R7, ledger 1855).
- The star SNR's gain is the one path's gain (§4.3; controller, 2026-12-12, V1b R7a). R7 had ruled the domain's
  gain; R7a reverts that fix. The gain feeds the aperture correction too, so the revert moves `c`, and the HFR and
  flux read through it, on frames whose gain came from the cell estimate (controller, 2026-12-12, V1b r2; ledger
  1918–1920).
- `snr_weight` is computed in one unit system; today's mixes the native-unit sky with working-unit flux and noise. This
  changes no number on an all-raw set (ledger 1795, 1887).
- The voters include extended seeds, as the record had them (§4.5; V1a's R6 withdrew their vote and was reverted, controller, 2026-12-12, R6-REVERT).
- Trail R² is no longer the trail evidence: |⟨χ⟩| over the shape voters replaces it (controller, 2026-12-12, V1a R5;
  ledger 1852). Under the limit |⟨χ⟩|'s p90 drifts 0.0097, against 26 % for trail R². What the `trail_r_squared`
  column holds after the port is left to the plan, with the verdicts' storage (§5.9).

`stars_detected` is the detection of record's list (§4.2; the knot tests and R have already dropped the Structure
seeds) minus the seeds flagged extended: today's rule `seeds − extended_seeds` (`point_like_seeds`,
`rf/analysis_mode.rs:533–534`, the same lines at a1833ad) applied to the new list (controller, 2026-12-11,
F2 #3). The reason: the count keeps its meaning while the list it counts changes. On a1833ad the detection drops
Structure seeds and flags extended ones (`seeds.rs`, `DetectionReport.extended`), but the diag path keeps only the
seeds (`detect_with(…).0`) and prints no such count.

These weighted medians and `stars_detected` are not in a1833ad, whose only weighted medians are FWHM's (diag `oy.rs`
3641–3667). S6 added them to the probe (d3cfc10, `--s6 1`) and measured them before the port (§8.1, §8.3).

**Schema: two changes**, where r3 said none (controller, 2026-12-11, F2 #2 and #9).
- `frame_analysis`: the figures a verdict withholds become nullable. `median_fwhm`, `median_eccentricity`,
  `median_snr`, `median_hfr`, `snr_weight`, `psf_signal` and `trail_r_squared` are `NOT NULL` today
  (`db/schema.rs:2003–2040`). SQLite cannot drop `NOT NULL`, so the plan adds a rebuild in one transaction, as PC-8
  rebuilt `star_metrics` (`db/schema.rs:2153`). `median_beta` is already nullable and `frame_verdict` is text;
  `stars_detected`, `frame_snr`, `background` and `noise` are not read from the voters and stay `NOT NULL`. The
  rebuild writes NULL over the 0.0 figures of stored `NoStars` rows, so today's defect is fixed in old rows too; old
  `Trailed` rows keep their figures until re-analysed (they are stale under `MEASURE_VERSION` 9), and `Defocused` rows keep theirs for good: a Defocused frame shows its figures (owner, 2026-12-12; §5.8). The
  reason: a figure that is absent must be absent in storage, or every reader has to re-learn the verdict to know that
  a 0.0 is not a value.
- `star_metrics` gains one additive, nullable column, `flags`, with each kept fit's vote and block bits (`VOTER`,
  `BLOCK`, as `.athf` carries them, §5.2). Old rows read NULL until re-analysed. The reason: the rows are every kept
  fit, and the Blink overlay and the zero-point anchor must know which of them are voters.

Analysis's star limit is its own Settings value, default 1000 (owner 2026-12-11, ledger 1643), counted in voters
(rule D, §4.6). It replaces today's 500-star budget, which counts fits. This replaces SPEC r2 decisions 2 and 6, which
gave Analysis stacking's one constant 9000. The owner's reason: Analysis serves culling, not exact values (ledger
1617).

`star_metrics` holds the kept fits only. The seeds the screen skipped and those the limit did not visit are not
stored. The readers of those rows are listed in §11. The Blink overlay draws the 500 brightest voters of a frame's
rows (owner 2026-12-11, ledger 1631: «500 ярких голосующих»). This is display only; no figure reads it.
Brightest means by the fit's flux. The collab Blink takes the same 500 under one display rule (controller, 2026-12-11).
The overlay and the zero-point anchor's row selection tell voters by the vote bit in `star_metrics.flags` (above;
controller, 2026-12-11, F2 #9).

Analysis cost at the default 1000 is ×1.22 of today's on S3's 66 raw lights, and ×1.46 at 9000 (§8.1). The owner was
told: quality over speed.

### 5.2 Stacking Measure (starloom, mirrored in core's run)

One measurement per frame, at the screened depth and the stacking star limit (default 9000, a setting; §4.6, §6):
- a mono calibrated light: the plane, White;
- an OSC light: its calibrated mosaic through the green path. Core's calibrate stage keeps the calibrated mosaic for
  every OSC light (today only for Bayer drizzle, `run/calibrate.rs:434`; starloom's `pipeline/calibrate.rs` likewise),
  and Measure reads it; the debayered copy still feeds registration's warp and integration. With `debayer_osc` off the
  calibrated light is the mosaic itself and takes the same path (the disk cost is Q4's, confirmed by the owner 2026-12-10, ledger 1600);
- a three-plane image without a mosaic: its G plane.

Stage 1 has two paths, and both are covered (SPEC r2 controller decision 4, F3):
- **Calibrate** (a frame set): `run/calibrate.rs:434`, as above.
- **Prepare** (a project or an attested set): `run/prepare.rs:165–235` sets `keep_mosaic` from `wants_cfa_mosaic`
  (`plan.rs:1334`, which calls starloom `stacking/run_helpers.rs:38`: drizzle AND bayer AND `debayer_osc` AND osc)
  and only for a frame Prepare debayers (`PrepareAction::Write { debayer: Some(_) }`). After the port Prepare keeps the
  mosaic for every OSC frame it debayers. Its cases:
  - an in-place light (`PrepareRead::InPlaceFits`): the mosaic row names the user's own file (`expected_mosaic`), so it
    costs no disk;
  - an `osc__` group with the debayer off (three-plane files used as they are, `stage_one_planes`): measured on its G
    plane, as an RGB image;
  - a `cfa__` group with the debayer off (mosaics kept as mosaics): the green path with its Bayer pattern, never a
    White mono plane with the event mask;
  - a zip frame: extracted and detached into `prepared/` (an own file, `detach_zip_source`), so its mosaic costs disk
    like a written frame's.
- `wants_cfa_mosaic` is "THE one place" three readers share (the plan's cache gate, stage 1, and drizzle's deposit,
  starloom `pipeline/drizzle.rs:134`). Widening it would also switch drizzle to the CFA deposit. The port therefore adds
  a second predicate beside it in `run_helpers` ("an OSC frame being debayered keeps its mosaic for Measure"), read by
  the cache gate, Calibrate, Prepare and the pipeline's `run.rs::keep_mosaic`; `wants_cfa_mosaic` keeps its meaning for
  drizzle. The new predicate is the one place for its own condition. (The controller accepted this split after r2:
  drizzle keeps its CFA rule untouched; ledger 1569.)
- **A one-time recalibration, user-visible.** With the mosaic required, a cached calibrated light without a mosaic row
  is not fresh (`mosaic_fresh`, in both paths): every cached OSC set is recalibrated once after the update, not only
  re-measured. The release notes say so (§9).

`ChannelMeasurement` keeps its shape for the consumers, except the explicit measured state below. The star-derived fields (`stars_*`, `refused_by_reason`, `beta`,
`fwhm_px`, `eccentricity`, `tflux`, `tmean_flux`, the aperture correction, `psf_signal_weight`, `psf_snr`, the common
fields) come from the frame's one list and are equal on every channel of an OSC frame. The noise-family fields (`noise`,
`noise_source`, `median`, `mad`, `median_mean_dev`, `snr_weight`, `noise_scale_*`, `location`, `scale`, `m_star`,
`n_star`) stay per plane. `fwhm_px` is the frame figure. Gone: `beta_own`,
`beta_own_at_cap`, `field_width_at_floor` (and `SummaryFrame.field_width_at_floor` in core's provenance), the pass-1
artifact and `PASS1_ARTIFACT_VERSION`, `group_beta`, `measure_planes_pass1/2`, the cross-plane wiring, `structure.rs`,
`prefilter.rs`, `MeasureOptions::{psf_model, seed_prefilter, seed_source, seed_threshold, structure, population,
fit_stars}`. Old payloads still decode (`#[serde(default)]`; the removed fields are ignored). The pipeline's
`measure.json` loses `group_beta`, so its bytes change: `MEASURE_REPORT_VERSION` 1 → 2 (`measure_report.rs:25`,
"another version is refused"), and a 0.3.0 working folder re-measures (SPEC r2 controller decision 6, F7).

**Not measured is explicit** (controller, 2026-12-11, F2 #1). `ChannelMeasurement` carries the measured state itself:
`fwhm_px` and `eccentricity` (and `beta`, which may be absent on a measured frame, §4.5) become `Option`, or a
`measured` field is added; the plan picks the form. A frame is not measured when it has fewer than 10 voters, or a
verdict that withholds figures (§5.9). Such a frame takes exactly the path today's `stars_unsaturated == 0` takes, and
reads the explicit state instead of a 0.0:
- `psf_measured` (`sl/stacking/weights.rs:168`) is false;
- `formula_weight` gives its FWHM and eccentricity terms no credit and leaves it out of the group's `fwhm` and `ecc`
  ranges (`weights.rs:154`, `:181–194`, review M-3);
- selection's `max_fwhm_px` and `max_eccentricity` (`weights.rs:384–396`): a set cap never passes a frame whose
  figure is absent; the frame is left out with the reason "not measured" in provenance (controller, 2026-12-11, on
  SPEC r3.1's reading 1). §5.8's rule holds in stacking too. Today a trailed frame carries a forced, high eccentricity
  that `max_eccentricity` drops. A cap that passed an absent figure would let that frame into the stack once its
  figures are withheld. A frame under 10 voters also fails registration's `COMMON_MIN_STARS` 20. With no cap set,
  nothing changes;
- provenance (`SummaryFrame.fwhm_px`, `eccentricity`, already `Option`, core `run/output.rs:199–200`) shows no figure,
  not today's `Some(0.0)` (§5.8).
A unit test pins each of the four, and §8.3 has the row. The reason: after the port such a frame still has accepted
fits, so `stars_unsaturated > 0` and today's test no longer sees it; its 0.0 would take full credit and stretch the
group range down to 0, the bug M-3 fixed. The new path mirrors the proven one.

**Counts and sums under the limit are Horvitz–Thompson sums** (controller, 2026-12-11, F2 #4). Every frame-level
count or flux sum stacking reads is the sum of the stored weight (§4.6) over the kept fits it counts:
`stars_fitted` = Σ w over the accepted kept fits, `stars_unsaturated` = Σ w over those not saturated, and `tflux` =
Σ w · signal. `tmean_flux`, the other flux sum `psf_signal_weight` multiplies with `tflux`, follows the same rule: each
kept fit's winsorized mean flux times its weight, the winsorization found over the kept fits as today. The readers:
- the formula's ΔStars (`sl/stacking/weights.rs:159`, `:192`);
- `selection.minStars` (`weights.rs:397–401`, `config.rs:800`, through `min_stars()`);
- the reference choice by `min_stars` (core `stacking/run/reference.rs:50`, `run/normalize.rs:327`,
  `sl/stacking/integrate.rs:1865`);
- `pick_anchor`'s median-count gate on `stars_unsaturated` (`sl/stacking/common_set.rs:161–164`);
- `psf_signal_weight` and `psf_snr` as Measure computes them (`sl/stacking/measure.rs:1531–1537`). After Register,
  core `run/reweigh.rs:353–355` recomputes them from the common set's own sums, which read only weight-1 fits (§5.4)
  and are unchanged.
With no binding limit every weight is 1.0, so each sum equals today's plain count or sum bit for bit. The counts
become real numbers; the plan picks their type. The reason: on a frame that binds, a plain count or sum over the kept
fits depends on N and on the sampled rest, while the weighted sum estimates the whole frame's (Horvitz & Thompson
1952). The screen alone lowers the fitted count by about 13 % (B6 median 7 348 against 8 482, §4.6), so a stored
`minStars` meets smaller numbers; the release notes say so (§9). The binding-limit run checks the reference frame and
the anchor (§8.3).

The `.athf` file holds the frame's list as plane 0 for every frame (`fits.0`; the pipeline's `.p0.athf`).
`FITS_ARTIFACT_VERSION` 4 adds per record the vote SNR (f32), the fit's weight under the star limit (f32: 1 for a
block fit or when the limit does not bind, R / visited for a rest fit), a `VOTER` flag bit (bit 5) and a `BLOCK` flag
bit (bit 6, set on fits the block visited); the other fields and bits keep their places (`SIBLING_POINT` is no longer
set). Per frame it adds the `whole` flag (§4.6), which every consumer reads to know whether the frame binds
(controller, 2026-12-11, F2 #8). The weight and the block bit are the controller's S3 port rule (ledger 1691): registration and the common set
read them (§5.3, §5.4). `MEASURE_VERSION` 9 covers the weight in rustafits' result (§7). R3 §F also named the clip
count; no consumer in the map reads it, so it is not added. BLOCK is a `StarFlags` bit (bit 6); the weight is its own f32 field (controller, 2026-12-11).

The frame β and eccentricity in `ChannelMeasurement` (`beta`, `eccentricity`) are the shape figures (§4.5); `fwhm_px`
is the weighted FWHM.

### 5.3 Registration

`stars_from_fits` and `passes_register_cuts` (`register/detect.rs:190–260`) read the list's weight-1 fits for mono and
OSC frames (controller S3 decision, ledger 1691), chosen by the stored flags and never by testing a weight (F2 #8).
When the list is whole, every weight is 1 and registration reads every accepted fit. When it binds (is not whole),
registration reads the block, the fits with the `BLOCK` bit: the fits visited until the ⌈N/2⌉ brightest voters, the
same stars in every frame of a group. A rest fit is a per-frame sample and would match poorly across
frames (ledger 1668 (3)). With the screen, registration gets about 13 % fewer of the faintest fits than today (§4.6);
it reads brightest first. An OSC list's positions are native mosaic pixels, which are the debayered image's pixels
(R3 §E). `detect_stars`,
`luminance` and `read_planes`' luminance use go with the `detect_fast_data` path (ruling, ledger 369). A frame whose
list gives fewer usable stars than registration needs takes today's too-few-stars outcome (what happens now when
detection finds too few). #4's retry on the brightest stars (2d2823d) is unchanged. `ALIGN_VERSION` 2 (#4's, unreleased)
covers the new inputs (R3 §H).

**The cuts read `residual`, defined for the new fit** (controller, 2026-12-11, F2 #11). The record's fit carries no
`residual`: diag `OyStar` has `chi2`, the reduced χ² with a model-error floor, which is another quantity. The port
defines it by today's formula: `residual` = √(Σ_j (d_j − m_j)² / n) / A over the n pixels with a non-zero weight in
the final fit (diag `oy.rs`: a clipped pixel weighs 0), with d the data, m the model at the solution (the values the
diag Quality step reads) and A the fitted amplitude. It is unweighted, as today's `sqrt(cost / n) / amplitude`
(`rf/fit.rs:310`; `analysis/fitting.rs:977`, whose `PixelSample` carries no weight). `passes_register_cuts`
(`sl/stacking/register/detect.rs:190–207`) then reads it unchanged: the SNR cut 1 / residual ≥ 10
(`DetectionConfig::min_snr`) and the eccentricity cut on the raw per-star `StarFit::eccentricity()` ≤ 0.8
(`max_eccentricity`), never the debiased one. The reason: the definition and the cut's meaning, the fit's RMS residual
as a fraction of its amplitude, stay the same. Only the pixels behind it move: the new window runs to the star's sky
edge (up to 64 px), so on a given star 1 / residual can read differently from today's. The n is the complement of the post-fit
clip: the pixels Quality's step keeps, within 3.5 sigma_c of the polished model, not the pixels the final fit weighed. They differ
at the margin: a pixel clipped in the clip round (weight 0 in the polish) that lies within 3.5 sigma_c of the polished model enters
n, and one at 3.4 sigma_c before the polish and 3.6 after leaves it (the clip also moves with A). This is what "the values the
diag Quality step reads" meant (controller, 2026-12-13, Task 6c review finding 3; `task-6c-review-r1.md`). The registration bar judges the
population the cut keeps (§8.3). No change of meaning is proposed.

### 5.4 Weights, rejection and the common set

`common_set` builds one set per frame of a group (for an OSC group the frame's list, not three planes) from the list's
weight-1 voters (every voter of a whole list, the block's of a list that is not whole; by the stored flags, F2 #8);
the anchor rule, the isolation radius (6 × the frame figure), the SNR screen (20) and the match radius
keep their rules.

When any member of the group binds (its list is not whole, §4.6; F2 #8), the common set's candidates and its
warning share (`COMMON_WARN_SHARE` 0.6, `common_set.rs:53`) use the anchor's block, so like is compared with like
(controller S3 decision, ledger 1691). The reason: an unbound anchor counts all its voters, while a bound member holds
only its ⌈N/2⌉ block voters at weight 1, so the share falls by construction. In S3's proxy, at N 1000 with a fixed
anchor, hc11 2024-09-29 L read 35.3 % and failed; with the anchor taken among the bound frames every group passed at
N 1000 and 2000 (S3 (f), ledger 1688). `COMMON_MIN_STARS` (20) and `COMMON_MIN_PRESENCE` (0.9) are unchanged. A
stacking acceptance run at a binding limit checks this at master level (§8.3).

A PSF-family
weight (PSF signal weight, PSF SNR) is computed once per frame from the list, with the green-site noise for an OSC frame,
and written to every channel (ruling, ledger 369–372: star weights one set for all channels). Noise-family weights stay
per channel. Formula weights read the frame figure and eccentricity (the eccentricity scale moves, §5.8). `rej.rs`
reads no star field and is unchanged.

### 5.5 Local normalization

Seeds come from the frame's list on every plane (`LnScaleSeeds::Measured`), the refit on the warped plane is the one fit
at the mapped position (R3 §F: "the refit is the same one fit"), the reference channel is built with the same fit, and
the common aperture (2 F or 3 F), the annuli and LN's selection keep their rules. `normalization.local.psf_model` and
`reference_psf` go. The detection fallback (`relative_scale_against_core` with `detect_seeds`) goes; a frame under
`MIN_MATCHES` list stars takes LN's existing too-few outcome. `LN_MODEL_VERSION` 5 → 6.
LN's seeds are every kept fit, sorted by flux, as today. Only registration and the common set read the block. LN keeps its proven rule, and the binding-limit run judges it at master level (controller, 2026-12-11).

With the screen in stacking, LN gets about 13 % fewer of the faintest seeds than today (§4.6; owner «Один способ»,
ledger 1711). LN sorts by flux and reads the brightest. This is judged at master level in the stacking acceptance run
at a binding limit (§8.3).

The controller's S5 ruling (ledger 1719) named LN's group β under `psfModel` auto (`core stacking/run/normalize.rs:479`,
`group_beta_recorded`) as a consumer of the frame β, to be checked in the port's stacking acceptance. This spec removes
that consumer: no `group_beta` and no `.athm` (§5.2), and no `normalization.local.psf_model` (above). After the port no
stacking stage reads the frame β. The acceptance confirms it: a code search finds no reader, and the LN hash folds no β
(§8.3). Confirmed. The one-yardstick ruling (owner 2026-12-07) dropped the frame β that re-shapes fits, and r2 removed this reader with it. The S5 note named it before r2 was re-read (controller, 2026-12-11).

### 5.6 Masters, drizzle and the SNR gain

A master (integrated or drizzled) is measured by the one path at the screened depth, Mixed noise (so no event mask), on
its G plane when it has three. A master and the SNR gain's crops take the stacking limit, so each host has one setting (controller, 2026-12-11). The SNR gain measures the master crop and the warped best sub the same way, with no width hint
(`gain_width_hints`, `best_sub_width_hints` go). `SNR_GAIN_VERSION` 2 → 3.

### 5.7 The pipeline layer

starloom's `pipeline/` hand-copies core's `run/` pixel path; every change in §5.2–5.6 is mirrored there, the `--psf`
CLI sugar goes, `versions.rs` drops `PASS1_ARTIFACT_VERSION`, and athenaeum-lab's `p2-chain.sh` is re-run (P2-R16).

### 5.8 Readers of the published figures

Transparency reads only rows at the current `MEASURE_VERSION` (`transparency.rs:532`); the plate-solve input gate, the
MCP quality summaries and `file_details` already treat older rows as not current. Collab frame meta carries
`measureVersion` and is frozen once published; the hub's `fwhm_arcsec` and `transparency_loss` gates read values from
both yardsticks while members update (R3 §H): a release-notes item, no code change.

**A not-measured figure is absent, never 0** (SPEC r2 controller decision 5, F4; controller, 2026-12-11, F2 #2).
Today `collab/gate.rs:252` and `collab/frame_meta.rs:142` compute `median_fwhm * scale` with no verdict check, so a
`NoStars` frame is published as `fwhmArcsec` 0 and passes any maximum-FWHM rule; the Analysis cull, the group means
and the Blink sorts read the same 0.0. Rare today, ordinary after the port on sparse fields ("fewer than 10 voters",
#4's population). Today's `NoStars` 0.0 is this defect, and it is fixed with it.

The rule covers the verdicts that withhold figures (§5.9): Not measured (`NoStars`, fewer than 10 voters) and Trailed.
Defocused withholds nothing: the frame shows its FWHM, its eccentricity and every voter figure, and stays unusable
(owner, 2026-12-12). Bright sky withholds nothing either: the frame keeps its figures and carries its reason (owner,
2026-12-12). Unusable and withheld are two questions: a frame is unusable under any of Not measured, Trailed and
Defocused, and the "Reject unusable frames" cull drops it as today; Bright sky alone leaves it usable (owner,
2026-12-12). The stored verdict that readers test for presence (the plan's `frame_verdict`) names the most severe
verdict that makes a frame unusable (not measured, then trailed, then defocused); the figures withheld are the union
over Not measured and Trailed only. A frame with more than one verdict withholds the union of
what each withholds, so a bright-sky frame that is also trailed has no figures (controller, 2026-12-12, V1c). The
reason: each verdict says what it withholds, and a second verdict must not restore figures the first withheld. The
night figure of §5.9 is not a frame verdict and withholds nothing (owner, 2026-12-13: a figure, no note). Such a frame's withheld figures, every figure read
from the voters (§5.1), are stored as NULL.
The one exception is the trail verdict's evidence, kept whenever it could be computed: it is not a star figure
(controller, 2026-12-11). r3.1 named `trail_r_squared` here; since V1a R5 the evidence is |⟨χ⟩| (§5.1; ledger 1852).
Absent figures are carried as `None` (`FrameAnalysis` in core `models.rs`, and its mirror in `src/types/models.ts`);
`stars_detected`, `frame_snr`, `background` and `noise` stay. The `NOT NULL` columns and their migration are in §5.1.
Three rules hold for every reader: a cull never passes a frame on a missing figure; a sort puts absent last, in
either direction; a mean skips absent. The reason: a stored 0.0 reads as the best value to every comparison and every
mean, and only an absent value cannot. Each reader F2 names, with what it does on absent; each has its own test:

| Reader | On an absent figure |
| ---- | ---- |
| `src/components/analysis/rejection.ts:28–29`, `:32` (the Analysis cull: FWHM, eccentricity and SNR-weight thresholds) | a set threshold whose figure is absent rejects the frame |
| `src/components/calibration/LightsAnalysisTable.tsx:207–212` (group means of the figures; `stars_detected` at `:206` stays) | each mean is over the frames that have the figure; with none, no value |
| `src/components/calibration/CalibrationTableView.tsx:417–418` (group FWHM and eccentricity means) | the same |
| The Blink sorts (`src/components/BlinkViewer.tsx:920`, `src/components/blink/FrameList.tsx:104`) | absent last, ascending and descending |
| The Blink list's figure cells (`src/components/blink/FrameList.tsx:235–236`, `.toFixed` on the figures) | "—" for an absent figure; `.toFixed` on `null` would throw (controller, 2026-12-11) |
| The charts (`src/components/analysis/chartDataTransform.ts`, `LightsAnalysisChartView.tsx`) | no point (the accessors already return `null` for a frame without a row) |
| `collab/gate.rs:251–256`, `:280–287`, the missing-metric branch at `:335` (FWHM, eccentricity, `median_snr`, `snr_weight`) | the rule fails with the reason "not measured", a failure line so the frame does not pass; not r3's `pass: None` with nothing blocking, and never a value of 0 |
| `collab/frame_meta.rs:142–147` | the key omitted (never `null`, `frame_meta.rs:1–5`'s own rule; controller, 2026-12-12, Task 0g) |
| `collab/grid_geometry.rs:72` (`snr_weight` as the mosaic grid weight) | no weight, so the frame is not the best-weighted one (it already filters a missing weight) |
| `catalog_query/quality.rs` (`value_of`, `:123–135`) | counted as not measured, out of the minimum, median and maximum |
| MCP (`mcp/tools/catalog.rs:784`, `:825`) and `file_details` (`catalog_query/details.rs`) | "not measured" in the text half, `null` in the structured half |

Other readers a code search finds follow the same three rules; the plan lists them.

The hub and the portal were checked read only (plan Task 0g, `port-0g-hub.txt`, 2026-12-12): the hub stores `meta` as an opaque
object, neither reads a figure from it, and no golden pin covers it, so an omitted figure breaks no reader. This plan changes nothing in the hub. The corpus count of
frames production measured and the port does not is reported with the bars (§8.3).

**Numbers that move** (F1, ledger 1703–1711; consumer found by the controller, ledger 1725). These go into the
release notes and the hub-gate note (§9):
- **Eccentricity reads lower.** On real frames it is about 0.015 lower (median; 0.04 for the roundest), and round
  frames fall from 0.12–0.28 to about 0 (§4.5). The collab gate thresholds eccentricity (`collab/gate.rs:83`, `lte` and
  `gte` in `METRIC_REGISTRY`), so a frame near a member's threshold can pass or fail differently after the update. The
  hub and the portal see eccentricities on both scales while members update. Formula weights that read eccentricity
  (§5.4) move with it.
- **β reads higher on faint-star frames**, by +3 to +9 %. The figure now means the β of the bright stars, which on real
  frames is higher for real reasons (F1 risk 3). Frame β is not a culling input (controller, ledger 1719). Its readers
  are the Analysis and Blink displays; the stacking reader goes with the port (§5.5).
- **The Blink overlay** shows the 500 brightest voters, display only (§5.1).
- **HFR, star SNR, SNR weight, PSF signal and the detected-star count move** (controller, 2026-12-11, F2 #3). They
  now read the voters, D-weighted, and `stars_detected` counts the new list (§5.1). S6 measured them (ledger 1785),
  old (456fa4d's Analysis) against new uncapped, on real frames: star SNR +259 %, SNR weight +2177 %, PSF signal
  +338 %, HFR 50 % and `stars_detected` 44 % at p90, trail R² +0.31 absolute at the median (350 frames). V1a put the
  scale against today at ×3.3 / ×19 / ×5.2 for star SNR, SNR weight and PSF signal (R7, ledger 1855). These go into
  the release notes (§9). The jump changes the meaning of (S6, ledger 1786–1790; the map V1a R7 asks of the spec
  revision, ledger 1856):
  - a user's stored Analysis cull threshold on `snr_weight`, which is absolute (`rejection.ts:32`);
  - the collab gate's thresholds: `median_snr`, `snr_weight` and `stars_detected` are gate metrics (`gate.rs:84–86`);
  - the mosaic grid weight across app versions (`snr_weight`, `grid_geometry.rs:72`);
  - the trail verdict's own threshold, which goes with trail R² (V1a R5; §5.1).
  The map went to the owner with the plan, and the owner ruled on the gate (§12.1). HFR feeds no cull and no gate, only displays, MCP and the quality
  query (S6, ledger 1784). Median SNR hardly varies within a night (3.7 %), moves under the limit by more than half
  that, and does not follow transparency, because it sits near the detection threshold, so it cannot serve as a
  frame-quality figure (V1b R7b, ledger 1898; §12.1).
- **Stacking's star counts read lower** (controller, 2026-12-11, F2 #4). The screen alone lowers the fitted count by
  about 13 % (B6 median 7 348 against 8 482; §4.6), so a stored `selection.minStars` meets smaller numbers. Under a
  binding limit the counts are weighted sums (§5.2), equal to today's plain counts when the limit does not bind.
- FWHM does not move with the shape figures, and barely with the limit: a whole frame (§4.6) gets its uncapped
  figure, and on binding frames the median |Δ| is 0.000 with 0 frames past 1.5 % at N 1000 and 2000 (§4.6).

### 5.9 Bad-frame verdicts with a reason (Task V)

The owner, 2026-12-11 (ledger 1638, 1643):
- find stars well;
- know which frames and stars are bad, and why;
- never force figures from a trailed frame. The goal is not stars at any cost.

The controller's decision (V, ledger 1650) is to judge the verdicts on real bad frames from the owner's catalog,
chosen by eye and shown to the owner before any algorithm work.

Requirements:
- A bad frame carries its verdicts and their reasons. A frame whose verdict withholds figures has no star figures (no
  FWHM, β or eccentricity): in Analysis, in stacking's provenance and everywhere §5.8 publishes; the figures are
  stored absent (§5.8, F2 #2). V1 settled what r3 called "failed": haze and cloud are not a verdict (transparency is
  the zero point's job; V1a R1, ledger 1835–1839), a bright sky is a verdict that keeps its figures (owner,
  2026-12-12), and a Defocused frame shows its figures and stays unusable (owner, 2026-12-12; §12.1).
- Where the voters cannot show the cause, the verdict reads the whole detection list. A trailed frame has few voters
  because its stars are lines (§5, Frame verdicts; ledger 1636).
- The star limit never makes a good frame not measured. Rule D keeps every good frame's figure at N ≥ 1000 (S3 (b);
  the cocoon single, ledger 1647, 1650).

Known cases. Each must carry its verdict and reason, and no figures:
- **M42 `_0054`** (corpus): trailed, every star a streak, its neighbours round (rendered by the controller and shown to
  the owner, ledger 1631; confirmed in V0). The
  record at 9000 reads 53 voters, FWHM 3.59, β 5.36 and eccentricity 0.927; production has no figure. It must read
  Trailed (ledger 1636).
- **hc11 2024-10-06 `L_0010`**: fully trailed, with star trails and satellites (seen by eye, ledger 1668). It has
  10 334 Line refusals and 336 fragment "voters". Today's path gives it FWHM 8.47 from trail fragments.
- **hc11 2024-10-06 `L_0011`**: eccentricity 0.93, 10 708 Line refusals, 457 "voters" (ledger 1668).
V1a's re-gate: all three read Trailed, uncapped and at N 1000 (ledger 1820).

Evidence set (V0, ledger 1655–1662; `task-V0-report-r1.md`; `~/.athenaeum-acc/detect-bench/verdicts/`):
- The catalog stores no verdict today. `frame_analysis.frame_verdict` is NULL in all 1 273 Analysis rows of 21 170
  lights; 62 rows carry `possibly_trailed`.
- There are 82 candidates, each shown beside its group's median frame. Guesses by eye:
  - defocused 20;
  - trailed 19;
  - clouds or haze 10;
  - dew halo 3;
  - other 1;
  - looks fine 27, mostly `possibly_trailed` flags on round stars (M4 OSC 2025-06-28: 39 of 47 frames flagged);
  - unreadable 2.
- No doubled-star (wind) case and no sparse-field case was found.
- The controller confirmed on the full view: defocused 27–29 and 31–32; haze 1, 2 and 4; heavy cloud or fog 5 and 6.
  Crops alone do not show haze (ledger 1661).
- The owner corrected the montage on 2026-12-11 (ledger 1799–1813; `verdicts/owner-labels.tsv`: trailed 28,
  defocused 21, clouds or haze 10, dew halo 1, fine 20). V1a and V1b built the signals and the judge on it (ledger
  1815–1922).

**The design** (owner and controller, 2026-12-12; ledger 1991–2026). The signals, the judge and the ephemeris are
V1a's and V1b's, on the diag branch (rustafits `diag/one-yardstick` 3aaab3a, `--v1 1`; ledger 1909–1922). On
3aaab3a the judge gives the V1 labelled set 14/28 trailed, 12/21 defocused and 10/10 bright sky, with 0 fine fires
and 0 cross-class; 0 of 906 verdicts change at N 1000, and the controller's own judge differs on 0 of 906 (V1b r2,
ledger 1913–1916). The ephemeris matches astropy within 0.012° (sun), 0.156° (moon) and 0.0014 in illuminated
fraction, with 0 reason differences (V1b, ledger 1878). This section writes in the rulings on the owner's V1c labels
and invents no method beyond them. Where a number was left to the plan, the plan's verdict task (Task V2, done) set it on the
owner's labels and a catalog copy before the port's acceptance run, and the numbers of record are written below (controller,
2026-12-12, V2).

**The verdicts** (controller, 2026-12-12, V1c, unless marked).
- **Trailed.** Withholds every figure read from the voters (§5.8).
- **Defocused.** Keeps its figures (FWHM, eccentricity and every voter figure) and stays unusable (owner, 2026-12-12;
  §12.1). The controller had recommended that it withhold them as Trailed does (V1a R3, ledger 1848); the owner ruled
  otherwise.
- **Bright sky**, with its reason: twilight (the sun above −18°), moonlight (the moon above the horizon), low in the
  sky (below), or unknown when none of these can be named. It keeps its figures (owner, 2026-12-12, ledger 1865:
  «Светлое небо + причина»).
- **Not measured**: fewer than 10 voters (§4.5; `NoStars` today). Its figures are absent.
- No dew verdict: one labelled frame, and no separating signal (V1a R1, ledger 1836).
- A frame may carry more than one verdict, and the figures withheld are the union of what each withholds (§5.8). The
  reason: the owner gave two defects to 14 of the 105 entries (10 bright sky and trailed, 4 bright sky and defocused),
  so one verdict per frame would drop a defect the owner sees. This replaces the single verdict chosen by an order
  (V1a R1, ledger 1835; §3's "Trailed, Defocused, No stars"). M42 `_0054` still reads Trailed, because Trailed reads
  every seed the line test classified (ledger 1636). The plan picks how a frame's verdicts and reasons are stored;
  `frame_analysis.frame_verdict` is one text column today (§5.1).

**Peers, the comparison group.**
- A frame's peers are frames of its frame set (the pointing) on the same setup (camera + telescope), never of its
  OBJECT (controller, 2026-12-12, V1c). The reason: objectless groups mixed targets up to 86° apart (V1c r1: 7 of 69
  groups span more than 2°; ledger 1938–1939), and in 6 bright-sky fires from such groups (entries 3, 15, 27, 37, 38,
  88) the owner saw trailing or optics, not a bright sky.
- **All-nights peers**, read by the relative Trailed rule ("more oval than its peers"): the frame set's frames on that
  setup over all its nights (owner, 2026-12-12, ledger 2020–2022). An object with one night takes that night. The
  owner was told, and chose, that a night worse than the object's other nights then gets Trailed on every frame; a
  night equal to them (entries 1, 73) gets nothing. This replaces V1a R4 ("a verdict is relative to its night", ledger
  1849) for that rule.
- **Own-night peers**: the frame set, setup, filter and exposure, on the frame's own night. They are read by:
  - chi-z (controller, 2026-12-12, SPEC r4; ledger 2035–2036). The reason: its 5.6 was set on own-night groups and is
    validated only there, and the relative rule over all nights already catches a night worse than the object's
    others. Settled by Task V2: the all-nights variant adds no owner-trailed entry and drops entry 88, so chi-z's
    peers are its own night (controller, 2026-12-12, V2). Cost if wrong: none on the labels; the relative rule
    covers it.
  - Bright sky (controller, 2026-12-12, V1c). The reason: an all-nights base added 5 false fires on the labels (a
    LDN 1272 night brighter than its other night: entries 30, 42, 53, 80, 96), and the sky changes from night to
    night.
  - Defocused's frame rule, because it compares a frame with its own night (below).
- A frame with no frame set (no coordinates, no solve) takes today's group key, OBJECT | night | filter | exposure |
  camera, for every rule (controller, 2026-12-12, V1c).
- A peer group has at least 5 frames, the frame itself among them, as V1a R2 set it for every group rule (ledger
  1840). A rule whose group has fewer does not run for that frame. When the own-night group has fewer than 5,
  Trailed takes V1a R2's lone-frame rules in chi-z's place (eccentricity ≥ 0.88, or the axis ratio of the 200
  brightest seeds ≤ 0.47; ledger 1842), as V1b's judge does on its group.

**Trailed** (controller, 2026-12-12, V1c). A frame is Trailed when any of these holds, and each names its reason:
- its eccentricity (§4.5) is ≥ 0.88;
- chi-z ≥ 5.6: the robust z of its |⟨χ⟩| over the shape voters (Bernstein & Jarvis 2002) among its own-night peers,
  with a MAD floor of 0.01 (V1a R2 and R5, ledger 1841, 1852; 5.6 as R2's text says, V1b, ledger 1901; own-night
  peers: controller, 2026-12-12, SPEC r4);
- **more oval than its peers**: its eccentricity minus the median eccentricity of its all-nights peers is ≥ 0.10.
The reasons:
- The two rules of V1a stay at their values. Lowering the eccentricity bar to 0.84 would add 2 owner-trailed entries
  (14, 83) and 1 optics entry (2). chi-z from 5.0 to 6.1 is noise against the eye: 25, 28 and 77 at 5.0–5.5 are
  owner-trailed, 11 and 69 at 5.6–6.05 are not.
- The relative rule adds 11 owner-trailed frames (14, 25, 28, 30, 42, 44, 66, 74, 78, 80, 84). It adds no fire on a
  frame the owner calls normal: entry 69, owner normal, already fires on chi-z, and its other fires are frames the
  owner calls bright or defocused. Task V2 confirms it: 69 fires on chi-z (z 6.25; V1c's known chi-z false fire, z 6.05
  there), so the relative rule adds none. The relative rule has **no absolute floor** (controller, 2026-12-12, V2): below
  eccentricity 0.6 it fires on 69, 51 and 41 (not trailed to the owner), but owner-trailed 42 reads 0.596 (a lone axis), so
  a floor would be fitted on 2–3 points. A watch item for the owner's smoke (Task 24's owner check): 197 of the 1 232
  relative-rule fires in V2 are on stars rounder than 0.6.
- The eccentricity bar alone catches whole-night trails, which no peer rule sees when every peer trails (V1c r1: 68
  of 104 held-out Trailed frames lie in four whole nights, median eccentricity 0.92–0.94, an axis ratio of 0.39 or
  less; ledger 1928).
- Precision of today's Trailed against the owner: 95 %, weighted to frames.

**Whole-night shape is the user's call** (owner, 2026-12-12, ledger 2013–2016: «астрофотографы копят данные и могут
сами решить на основе данных»). A night of mildly oval stars equal to the object's other nights gets no verdict and no
note (entries 1 and 73 read +0.03 and −0.04 against the object's other nights; ledger 2019). The user judges nights
on the Analysis chart, and today's chart shows them: it plots the frames of one frame set, every frame across every
night when no tree group is checked (`LightsAnalysisView.tsx`, `displayedFrames`), with FWHM and eccentricity among
its default metrics, one series per camera and filter, and a night boundary at every gap over 4 h
(`LightsAnalysisChartView.tsx`, `chartDataTransform.ts`). No UI work in this port. The series do not tell two
telescopes on one camera apart (§10).

**Defocused** (controller, 2026-12-12, V1c, unless marked).
- A frame is Defocused only on a normal sky, its background ratio under the bright-sky bar; otherwise it reads Bright
  sky. The reason: 5 of the 8 defocus fires were the owner's bright sky; the rule's precision is 22 % for the same
  defect and 89 % for any defect (ledger 1994–1999).
- A frame softer than its own night keeps today's rule: FWHM ≥ 1.34 × its own-night peers' median and a star count
  ≤ 0.70 × theirs (V1a R2, ledger 1843).
- **A night's figure beside the setup's best nights' figure** (owner, 2026-12-13: «Только цифра, без пометки»; it replaces
  the "soft stars all night (focus or seeing)" note of r4.3, which the owner asked for on 2026-12-12, ledger 2015). No
  note, no mark, no frame verdict, nothing judged: a night shows its figure, the median FWHM of its frames that carry
  no Trailed and no Not measured verdict, beside the reference, the figure of the setup's best nights, per setup,
  filter and binning over the catalog; the user judges, as with the Defocused figures. The reference is the 20th
  percentile (nearest rank) of the night figures of that setup, filter and binning, shown only when the key has at
  least 5 nights, so `FOCUS_BEST_PERCENTILE` is 20 and there is no margin (`FOCUS_MARGIN` is deleted) (controller,
  2026-12-12, V2). The reason it is a figure and not a note: on the owner's labels a night's FWHM does not tell focus from
  seeing (entry 2's night reads 1.67 px against owner-normal 12's 1.61 px, and owner-normal 100 at 2.55 px is softer
  than the defocused 3, 29 and 95), so a note would mislabel a night. The owner's whole-night soft entries 60, 29, 2,
  3, 95 and 24 have a FWHM of 0.92–1.21 of their own night's, so no own-night rule sees them (ledger 1999–2000); their
  nights, and the owner-normal entries 12 and 100, are the cases that show the figure and the reference. A frame with
  no frame set has no night figure. The figure withholds nothing (§5.8); the plan names where it is computed and shown.

**Bright sky** (controller, 2026-12-12, V1c, unless marked).
- The test reads the frame's background, the measurement's own sky median (V1b, ledger 1902), against its background
  peers' median. Today's bar is 1.38 (V1a R2, ledger 1844). An own-night ratio ≥ 1.20 catches 31 of the 33
  owner-bright entries, with 11 others, all from mixed-pointing groups (which the frame-set peers remove) or frames
  the owner gave another defect, plus entry 12 (owner normal, ratio 2.34). Precision today: 64 % for the same defect,
  88 % for any. **The bar of record is `BRIGHT_SKY` 1.20** (controller, 2026-12-12, V2), not the rule's 1.15: the catches are
  flat at 30 and 33 from 1.15 to 1.20 with the same label fires (12 normal; 3, 28 and 49 another defect), so the 142 extra
  fires at 1.15 (630 against 488) have no label behind them, and a tie goes to fewer fires. Cost if wrong: none on the labels.
- **Low in the sky is a reason**, not its own verdict and not "no verdict". The owner called the altitude-gradient
  frames bright (entries 81, 98, 72, 92, 24; M 45 2023-10-20 and 2023-10-21, 2024-05-06 Slot 0): their background
  tracks the target's altitude through the session, on 2023-10-20 with the moon below −14° (V1c r1, ledger
  1935–1937). The test reads the target's altitude from its RA/Dec and the site (V1c r1, `v1c/ctl/alt_bs.py`). **The
  altitude of record is `LOW_ALT_DEG` 30** (airmass 2.0), a label only: it fires nothing, and the precedence of the
  reasons is twilight, then moonlight, then low in the sky, then unknown (controller, 2026-12-12, V2). The reason: it is a
  convention from physics, not fitted. By Krisciunas & Schaefer 1991 the dark-sky term B_zen·10^(−0.4k(X−1))·X (k 0.172)
  puts the sky at X = 2 near 1.7 times the zenith's and 1.47 times a night centred at 55°, past the bar. The data: Slot 0
  2024-05-06's 10 fires (20.1–27.8°) read "low in the sky" and its quiet frames start at 28.6°; M 45 2023-10-20's 15 fires
  (47.7–54.5°, quiet frames interleaved at the same altitudes) stay "unknown", rightly; 29 of the 138 unknown fires with an
  altitude are renamed, and entries 24 (20.1°) and 97 (22.2°) read low.
- With no site the reason is unknown, since twilight, moonlight and altitude all need the site; 39 % of the
  held-out frames carry none (§10).

**Optics stays apart** (controller, 2026-12-12, V1c). The owner marked 8 entries "optics", edge elongation "like a
small smear" (2, 3, 4, 15, 16, 27, 28, 46; on 15 only the edges). No verdict in this port; field-dependent shape (tilt,
coma) is future work (§10). The owner had already read an optics frame as fine against its group (V0 #20, ledger
1801).

**Evidence: the owner's V1c labels** (ledger 1973–2026; `~/.athenaeum-acc/detect-bench/verdicts/view2/`, key
`view2-key.tsv`; answer and join `detect-bench/v1c/labels/owner-answer-r3.txt`, `joined.tsv`).
- The owner's labels on a held-out set are the truth for false alarms (controller, 2026-12-12, V1a R8; ledger 1857).
- 105 entries: 64 fires, 2 not measured, 12 blind controls and 9 near misses from the held-out run (2 089 frames in
  69 groups and 40 lone frames, 11 cameras, 2021–2026; probe `oy_probe-3aaab3a`, N 1000; V1c r1), and 18 frames bad
  by eye from the V1 groups. Each is shown beside a control of the same pointing, proven by its stars (80) or its
  header (2); 23 entries have none (V1c r3, ledger 1973–1984).
- The owner: 92 entries bad, 5 optics only, 8 normal; 14 carry two defects.
- Precision per verdict, weighted back to frames: Trailed 95 % same defect; Bright sky 64 % same, 88 % any;
  Defocused 22 % same, 89 % any.
- The blind controls (no verdict): 6 of 12 bad to the owner. Entries 1, 6 and 73 are whole nights of mildly oval
  stars, 23 is arcs, 43 is bright, and 60 is a whole night of soft stars.
- The controls the owner flagged: the Trifid night's control (entries 8, 23, 71) is defocused and trailed, its FWHM
  equal to its night's median, so the whole night is bad; the controls of 16, 52, 61 and 67 are brighter. A control
  chosen against its own night's median fails on a bad night.

The controller recommends that the port's release carry these verdicts (§12.4): the release that changes the numbers
also gives the reasons (owner 2026-12-11: «нам надо знать причину плохого кадра»).

## 6. Settings and configs

Removed (ruling, ledger 391): Analysis "PSF model" (`analysis.measurement` / `psfModel`, `AnalysisPsfModel`); stacking
Measure "PSF model" (`PsfModelSelect`), "Seed source" with its Peak-only and matched-only dials, the legacy
`seedDetector` mirror, `fitStars` (no UI today); LN "PSF model" (`NormalizePanel.tsx:252`). `PsfModelSelect.tsx` is
deleted. Stored configs and presets keep decoding; their stage hashes move once.

Kept: the detection threshold (Analysis 2–20; stacking `detection_sigma`).

The star limit, one setting in each host (owner 2026-12-11, ledger 1643: «Нужно иметь возможность ставить любой лимит
через настройки, дефолт analysis 1000 стекинг 9000»). Analysis's "Max stars" (today a budget of fits, 10–2000,
default 500) and stacking's "Max stars" (today the detection cap, default 9000) both become the star limit of §4.6:
at most N measured stars (voters) per frame, settable to any value. The defaults are 1000 in Analysis and 9000 in
stacking. It is one mechanism; the numbers may differ by host. The help text says what it counts, for example "at most
this many measured stars per frame; a frame with fewer is measured whole". The limit folds into
`AnalysisConfig::config_hash` and into the Measure stage hash (§7). This replaces r2's proposal to remove both and fix
one constant (SPEC r2 controller decisions 2 and 9; Q3).
The range is 10 to 1 000 000. 10 is today's floor, 1 000 000 is in effect no limit, and 0 has no special meaning. The label is "Star limit". Analysis's setting takes a new key, so every user starts at 1000: a stored 500 counted fits, not voters. Stacking keeps `measure.max_stars` so that stored configs decode; its default 9000 now counts voters, and the release notes say so (controller, 2026-12-11).

Registration's "Max stars" (`RegisterPanel.tsx:192`) and LN's star selection (`NormalizePanel.tsx:231`) pick stars from
the list for their own use; they are not the star limit and stay.

Not exposed: a depth. r2 proposed one Analysis entry, "Star fitting: Stars that vote (faster) / Every star" (Q2;
answered "one Analysis setting" on 2026-12-10, ledger 1600). The owner's «Один способ» of 2026-12-11 removed it
(ledger 1711): the screen runs in both hosts (§4.6), and the setting is not built. The Settings page contract holds
(`docs/settings/README.md`): no Save button, registry entry, `SettingsDefaults` field, defaults never restated in
TypeScript.

## 7. Versions and caches

| Where | Change | What re-runs |
| ---- | ---- | ---- |
| rustafits | `MEASURE_VERSION` 8 → 9 (one bump for the whole port: the one path, rule D and its weights, the screen in both hosts, the shape figures, and the V1 rulings of §4.3, §4.5 and §5.1); `CFA_APERTURE_VERSION` stays 2; breaking API (§4.9) → 2.0.0 (decided, SPEC r2 controller decision 7) | every Analysis row, every zero point |
| solvemyastro | a patch release whose only change widens `rustafits = "1.9.1"` to `>=1.9.1, <3` (decided, SPEC r2 controller decision 7) | nothing |
| starloom (one release with #4, 0.3.0 → 0.4.0) | `MEASURE_STAGE_VERSION` 1 → 2; `FITS_ARTIFACT_VERSION` 3 → 4 (vote SNR, weight, `VOTER` and `BLOCK` bits, the frame's `whole` flag, §5.2); the stacking star limit in the Measure stage hash; `MEASURE_REPORT_VERSION` 1 → 2; `PASS1_ARTIFACT_VERSION` retired; `LN_MODEL_VERSION` 5 → 6; `SNR_GAIN_VERSION` 2 → 3; `ALIGN_VERSION` 2 (#4) covers registration; stage goldens re-pinned per platform; requirements `rustafits` 2.0.0 and `solvemyastro` its patch release (`Cargo.toml:23`, `:25`, `:88`; SPEC r2 controller decision 6, F7) | every stacking set from Calibrate on for OSC (§5.2), from Measure on for mono |
| Athenaeum | pointer bumps; `tests/starloom_versions.rs` re-pinned (ALIGN 2, LN_MODEL 6, SNR_GAIN 3, FITS_ARTIFACT 4, MEASURE_STAGE 2; the PASS1 pin and its import removed); `ZP_VERSION` 3 → 4; `AnalysisConfig::config_hash` golden (with the Analysis star limit); stacking stage-hash goldens (`plan.rs:9027`, `config.rs` pins); the schema: nullable withheld figures in `frame_analysis` (a rebuild) and `star_metrics.flags` (§5.1; F2 #2, #9) | — |

`MEASURE_VERSION`'s own policy (one bump per merged plan, 6 burnt) allows 9. Text in `CLAUDE.md` that names
`MEASURE_VERSION` 8 ("Measure keeps `c` per plane") and `ZP_VERSION` 3 is updated with the change.

## 8. Acceptance

### 8.1 Before any port code: the record re-judged (Tasks 0a–0d, S1–S6, F1, V0–V1c; done)

Every judged bar of the E phase ran uncapped (`--max-stars 0`). Before any port code the record was re-judged with the
limit, and that work changed the design. In order:
- **Task 0ab** re-judged the record at production's cap, the first 9000 seeds in detection order (SPEC r2 controller
  decisions 2, 3 and 6). A seed cut moves a figure through the crowd, up to +2.06 % on a star-poor nebula frame (§4.9).
- **Task 0d** found no smaller seed cap harmless (ledger 1606–1615). At N 1000 / 2000 / 4000 against 9000: 13 / 6 / 3
  frames past 1.5 % in FWHM and 217 / 88 / 51 rows past 3 % in β or 0.02 in eccentricity. A seed cap of 1000 also made
  a good frame not measured: the cocoon single has 6 897 voters at 9000 and 3 at 1000 (ledger 1647).
- **The owner ruled** the limit settable in both hosts, with defaults 1000 and 9000 (ledger 1643). The controller asked
  for one rule, the same in both hosts at any N, that keeps every good frame measured (S, ledger 1650).
- **S1** (`sample`, a stride over the flux rank of the seeds that can vote) missed B6 (×1.30), and a per-frame stride
  would break coherence across frames (ledger 1668). **S2**
  (`block`, counting fits) missed below 9000 (ledger 1672–1676). **S3** (`voters`, rule D) held every accuracy bar at
  N 1000–9000 (ledger 1684–1691).
- **S4** replayed the simpler rules exactly (§4.6). **F1** checked the shape-bias finding and proposed the fix (§4.5).
  **S5 r1/r2** built and judged the shape figures (§4.5; ledger 1714–1732).
- **S6** (controller, 2026-12-11, F2 #3 and #12; ledger 1777–1797) added the D-weighted medians of HFR, SNR, flux
  and peak, `stars_detected` and the voters' trail R² (§5.1), which a1833ad does not hold, to the probe: rustafits
  d3cfc10 on a1833ad, `--s6 1` (`--s6-old 1` prints main's figures beside, `--haze T` runs the haze test). Each star
  goes through production's own post-fit steps (`fit::correct_at_ring`), with no second fit. Its bars are in §8.3. It
  stopped on HFR:
  - identity: 0 cells at N 1 000 000 / 1000 / 2000 / 9000, threads 3 against 10, default flags (ledger 1780);
  - haze on the shape estimator: −0.0017 / −0.0058 / −0.0055 per tier, inside ±0.01; F1's finer 0.65+ tier, −0.0127,
    reported only (ledger 1781);
  - Analysis ×1.012 against a1833ad at N 1000 (ledger 1782);
  - HFR under the limit: 2 of 125 binding real frames past 1.5 % at N 1000 (1.599 % and 1.580 %, opposite signs),
    0 of 98 at N 2000, p90 0.86 %. Accepted: the bar was set by analogy with FWHM_eff and not checked on data first,
    and HFR feeds no cull and no gate, only displays, MCP and the quality query (controller, 2026-12-11, S6; ledger
    1783–1784);
  - old against new and limit against uncapped: reported in §5.8 (ledger 1785).
  The controller then held the voter definitions back (ledger 1786–1796): the jump changes the meaning of stored
  thresholds, the mosaic weight and the trail verdict's threshold (§5.8), so the figures were defined in V1 with the
  verdicts they serve. r3.1 wrote that S6's head becomes the head of record (F2 #3); the head of record is 3aaab3a instead, which carries S6's
  figures as V1 ruled them (header (controller, 2026-12-12, SPEC r4.2)).
- **V0–V1c** (ledger 1655–2036; §5.9). V0 chose bad frames by eye and the owner corrected them. V1a measured the
  verdict signals on those labels, and the controller ruled R1–R8 (2026-12-12). For the figures: |⟨χ⟩| replaces trail
  R² as the trail evidence (R5), extended seeds do not vote (R6; reverted after Task 0f, §4.5), and the SNR family keeps S6's voter
  definitions in one unit system (R7, §5.1). V1b built the signals, the judge and the ephemeris on 66fa35a; the
  controller reverted R7's gain fix (R7a, §4.3) and re-based the limit bar on the within-night spread (R7b, §8.3). V1b
  r2 (3aaab3a) carries R7a, `TRAIL_CHI_Z` 5.6 and the own sky. With `--v1 0` the probe gives d3cfc10's cells (0 of
  57 706 differ); Analysis time ×1.015 at N 1000 against d3cfc10 (V1b ×1.009; ledger 1877–1879, 1913–1914). V1c
  ran 3aaab3a on 2 089 held-out frames, and the owner labelled its blind folder (§5.9).
  The reason for both: a figure that is published or gated needs a definition and a record before the port
  reproduces it.

Cost, B6 (31 dense frames; the ratio of summed times against production's Measure, one quiet session, interleaved):
- the record at production's 9000-seed cap: ×0.961 (e8e, ledger 1566); uncapped: ×1.261;
- rule D at 9000 with the screen: ×1.013 (controller re-gate, `detect-bench/s3/regate/`, 19.75 s against 19.50 s);
  without the screen: ×1.224 (24.02 s against 19.63 s; ledger 1689);
- the shape figures add ×1.005 (S5 (m), interleaved, pair jitter ±1 %; ledger 1726).

Analysis time (S3, Task 0c's method: 66 raw lights, 3 rotated passes, the sum of per-frame medians; the timed span is
the measurement of a frame in memory; `detect-bench/s3/cost-summary.txt`). The owner was told: quality over speed.
- Today: 26.6 s.
- Limit 1000: 32.4 s, ×1.22. Per frame the median is ×1.04, the p90 ×2.15 and the maximum ×2.71. Dense nebula fields
  are the slow ones (Bubble median ×1.59), because a frame with few voters among many seeds is searched whole.
- Limit 9000: 38.8 s, ×1.46.
- After S3, at N 1000: S6's figures ×1.012 against a1833ad (ledger 1782); V1b r2 ×1.015 against d3cfc10 (ledger
  1914). Each is measured against its base, not against today.
- Task 0c's ×1.30 measured the old seed cap at 9000 and is replaced.
- Catalog re-analysis: Task 0c's times (2.1 h today for the dev catalog's 21 170 lights, 16 h for 160 000 frames)
  scale to about 2.6 h and 19.5 h at the default 1000. This is an estimate. The port re-times Analysis on its own build (§8.3) (controller, 2026-12-11).

References for §8.2. Task 0's capped runs of `ef1c1fd` are replaced by fresh runs of the pinned probe
`oy_probe-3aaab3a`, with the flags of record plus `--cap-rule voters --s3-screen 1 --shape 1 --s6 1 --v1 1 --v1-ext-vote 1 --depth voters --screen-m 0.6` (Appendix A; controller, 2026-12-12, F3; `--v1-ext-vote 1`: controller, 2026-12-12, R6-REVERT), made again at 3aaab3a before any
port code, a plan task (controller, 2026-12-12, SPEC r4.2); the numbers measured on a1833ad before R6 (§4.5, §4.6, the Limit and Shape truth rows of §8.3), and the Haze row of §8.3, measured by S6 on d3cfc10 before R6 (controller, 2026-12-12, F3), stand as written: with R6 off (`--v1-ext-vote 1`), 3aaab3a equals them on every figure (76 of 76 comparisons, 0 cells; Task 0f) (controller, 2026-12-12, R6-REVERT). They run
on every set: lab v2 (440), B1 (45), corpus (142), Horse C11 (106), Bubble (49), B6 (31), T5 (22), T3 nebula (12),
T3 wide (90), and the OSC sets (Markarian T5, singles OSC, lab OSC families). They run at N = 1000 and N = 9000 (the
hosts' defaults) and uncapped (N = 1 000 000, every weight 1). The references cover N 1000 and 9000 (the two defaults) and N 1 000 000, where no limit binds (controller, 2026-12-11).

Two checks of the record (SPEC r2 controller decision 6, F9), carried over:
- **The dump lists every seed.** In S4 (step 1, `s4-step1.txt`) the dump rows were the whole detection list in
  flux-rank order. A non-candidate and an unvisited seed both show Unfitted with NaN `s_half` and `pre_snr`; a
  screened seed is Unfitted with a finite `s_half`. `--dump-exact 1` adds the candidate flag and full-precision axes,
  β and effective FWHM. Confirmed: c302663 is an ancestor of a1833ad (controller, 2026-12-11).
- **The head of record stays reachable** under a local archive ref until the port's release (header).

### 8.2 Identity with the record (the port's own proof)

The port, at the record's parameters, reproduces `oy_probe-3aaab3a` (controller, 2026-12-12, SPEC r4.2) run with the
flags of record (Appendix A: the E-phase flags plus V1c's `--cap-rule voters --s3-screen 1 --shape 1 --s6 1 --v1 1
--depth voters --screen-m 0.6`; controller, 2026-12-12, F3; plus `--v1-ext-vote 1`, controller, 2026-12-12, R6-REVERT) bit for bit, against §8.1's references, on every set of §8.1 and at each N there. It covers every non-timing
output column: the frame figure, the pre-pixel figure, β, eccentricity, the shape voter count and covariance flag
(`oy_shape_n`, `oy_shape_cov`), voting, accepted, fitted, seeds, found, LM iterations and evaluations, gain and its
source. It also covers every per-star dump record (`--dump-exact 1`), by the contract below (controller, 2026-12-13, 7a-IDENTITY). The probe's Full depth with `--s3-screen 1` and
its Voters depth give the same cells (S5 r1 (h)), so one depth is proven. This replaces r2's three arms (Full, Voters,
Voters + completion) at the old cap of 9000 seeds. The port's weights are proven by rule D's unit tests (determinism, R / visited, the cut at the N-th voter) and by the identity of the weighted FWHM column (controller, 2026-12-11).
The identity covers only what the probe of record holds. 3aaab3a holds the columns above, the D-weighted HFR,
SNR, flux and peak medians and `stars_detected` as V1 ruled them (§5.1; §8.1; controller, 2026-12-11, F2 #3), and the verdict signals with
`--v1 1`. The verdict signals enter the identity: the per-frame signal columns `--v1 1` prints (|⟨χ⟩| over the shape voters, the 200 brightest seeds' axis ratio, the extended seeds' share, the sky median, the frame's time and site) and the judge's verdicts on a fixed signal table (`--judge`), because the port's verdicts read exactly these (§5.9) (controller, 2026-12-12, SPEC r4.2). The `BLOCK` bit is in no identity column (`Outcome` has no block field); `whole` is, because the probe's TSV at 3aaab3a prints it
(`oy_whole`, as it prints the refusal columns `r_RegionTooSmall` and `r_BetaBound`) (controller, 2026-12-12, F3 fold). Each still gets its own unit test: `BLOCK` set on exactly the
fits the block visited; `whole` set exactly when every candidate was visited, including a frame with exactly N voters
whose N-th voter is not the last candidate (§4.6; controller, 2026-12-11, F2 #8). The reason: a bit no identity
column carries can only be proven by a test of its own.
Equality is byte equality of the probe's TSV cells and dump files at the
probe's own print precision, the standard every E-phase identity used (E8c S1: "29 716 cells, 0 differ"). The
reference outputs are fresh runs of the pinned probe. A difference is a defect of the port unless the controller rules
it a fix; a fix re-runs the bars it touches.

**The contract of the per-star identity** (controller, 2026-12-13, 7a-IDENTITY; Task 6b review). The port's contract is the
measurement, not the probe's diagnostics. `cmp_port.py --contract` compares, on every row, `seed_x`, `seed_y`, `reason` and
`cand`. On accepted rows it also compares `x y fwhm_maj fwhm_min theta beta amp bg snr feff pre_snr weight`, `SAT`, and the voter,
block and Gaussian status (the probe's flag bits mapped to `VOTER`, `BLOCK`, `GAUSSIAN`); on accepted voter rows, also `sig_cov`,
the per-star sigma_d (Task 7y). The figure columns of every frame are bit-compared, in Tasks 7s, 7v and 7c. Not in the contract: a
refused row's parameter columns, and the probe's diagnostic bits `F_SCATTER`, `F_SLOPE`, `F_BFIX` and `F_GREW`. The port's
`StarOutcome` cannot reproduce them (Task 6b review findings 1 and 2: the probe's scatter and slope bits, `F_BFIX` on early refusals
and `F_GREW` are its dump's own; a refused row's `theta` and `beta` have another NaN spelling). An unmeasured `fwhm_eff` or `pre_snr`
is `None`, which the dump writer prints as NaN.
Cost if wrong: a fit-path divergence that ends in the same refusal reason goes unseen on a refused row. Every accepted row and every
reason are still compared, and the frame figures are bit-compared, so a divergence that reaches a number is caught. At a binding
star limit the tool takes `--max-stars N`: the reference block is the candidates up to the ceil(N/2)-th voter (rule D's definition; a
`weight` of 1 also marks a whole frame's rest fits). A missing full-precision column on either side fails the run, and so does an
empty folder. The expected fixture files of Task 7c stay the probe's (`port/ref3/fixtures/`: the record is the truth) and are
compared by the same contract plus every figure column.

**Ruled departures from the record** (controller, 2026-12-13). Where the port differs from the probe by a ruling, the identity
expects the difference, and each ruling carries its evidence and its cost:

1. **None, not 0** (Task 7s + 7v review, ruling 5). A measured frame whose HFR, SNR, flux or peak has no finite value, or whose
   noise or sky median is at most 0 (`snr_weight`, `psf_signal`), reads `None`, where the probe printed 0. Evidence: a value that
   cannot be computed is not measured (§5.2, "not measured is explicit"), and a 0 would read as the worst frame and weigh it out
   silently. Cost if wrong: hosts see `None` where the probe saw 0; Tasks 11a, 18 and 19 handle `None` as not measured.
2. **The domain by sample format** (DOMAIN RULING r2; §4.3). Integer-sample XISF and BITPIX 32 FITS files are measured as raw, where
   the probe read them as calibrated. Evidence: the `test.xisf` case of §4.3. Cost if wrong: a calibrated integer file takes the cell
   estimate. Task 7c's full identity expects exactly these files to differ, and no others.

Platforms (SPEC r2 controller decision 6, F8). The proof against the probe runs on the dev Mac (aarch64-macos) only.
In the repository, the port's unit tests pin the output on small committed fixture files by `f64::to_bits`, recorded
per platform the way `starloom/tests/stage_goldens.rs` keeps its rows: one row per `<arch>-<os>`
(`std::env::consts`); a platform with no row of its own checks determinism only (two runs agree) and prints the row it
would record; Linux and Windows rows are copied from CI logs. Never one platform's digest for all: the fit calls
`exp`, `powf` and `ln`, whose last bit may differ between libms. Task 1's preparation digests follow the same rule. A
test runs the plane driver on a 1-thread and a 4-thread pool and asserts the same bits, so no result depends on the
pool's order; at a binding limit the same test asserts the same kept set and weights (rule D's cut, §4.6).

Identity carries no bar by itself: every bar of §8.3 is scored on the port's own output (SPEC r2 controller decision
2).

### 8.3 Bars, all met before anything is published

The bars are set now, before any run (SPEC r2 controller decision 5). "Branch heads" means the Athenaeum branch with
rustafits, solvemyastro and starloom at their branch heads through the workspace's path patches (root `Cargo.toml`),
built with the release profile (SPEC r2 controller decision 1).

| Bar | As ruled | Run on |
| ---- | ---- | ---- |
| B1 | every measurable scene within ±5 % of truth; contaminants ≤ 2 %; P6 right or not measured | §8.1's references (held by the record: S3 (a) at N 1000–9000, S5 (n) with the shape figures, both before R6, and equal to 3aaab3a with R6 off); re-scored on the port's output in Task 24, extended seeds voting (R6 reverted, §4.5) (controller, 2026-12-12, R6-REVERT) |
| B2 | per set not worse than production against PixInsight, tie < 1.5 pts; no lost plane | as B1. The bar text is the owner's (2026-12-09) and stays. The port is scored as "no plane lost that the record keeps": the record itself loses the hairline plane `…0010`, an artefact of that reference, reported to the owner at E7 (ledger 1469–1470), and that one plane is named as the exception; the owner confirmed it (owner, 2026-12-12; §12.1) (controller, 2026-12-11, F2 #6). The reason: the record does not meet "no lost plane" as written (S3 report (a): "B2 LOST 1 (all as the uncapped record)"). |
| B3 | per lab family median and p90 vs the pixel-recorded truth not worse than production, tie < 1.5 pts | as B1, re-scored with the extended seeds voting (R6 reverted, §4.5) (controller, 2026-12-12, R6-REVERT) |
| B4 | nebula: no runaway widths | as B1 |
| B7 | the reporter's frames: the 11 within ±10 % of the reference or not measured; the rest not worse, tie < 1.5 pts | as B1 |
| T3 wide | against its truth CSVs: frames not measured and the worst error, not worse than the uncapped record (E8a: 90 of 90 measured, worst 1.35 %) | as B1 |
| Screen (one depth) | the screen drops no voter: the record's figure columns with and without the screen are equal, 0 cells (B6 31 frames, ledger 1689; S5 r1 (h), 949 frames), and the minimum voter pre-fit SNR is 0.846 ν₀ over 902 357 voters (S4) | the record (done); the port has no unscreened path, so nothing re-runs This is proven on the record and by identity (§8.2) (controller, 2026-12-11). |
| Limit (rule D) | on binding real frames (not whole, §4.6; F2 #8: the record's counts below took uncapped voters > N, which differs only on a frame with exactly N voters), the three trailed frames apart (§5.9), against the same build uncapped: at N 1000 and N 2000, 0 frames past 0.02 in eccentricity and ≤ 8 past 3 % in β (S5 (l)); FWHM_eff 0 frames past 1.5 %, every group's FWHM ρ ≥ 0.95, 0 worst-20 % swaps, 0 flips past 1.15 × the group median (S3 (c), (d)); no good frame loses its figure (S3 (b)); N 250 and N 500 reported. Record: N 1000 0 / 5 and N 2000 0 / 5 (134 and 101 frames); N 500 1 / 17, N 250 9 / 40; FWHM 0 past 1.5 % (measured on a1833ad before R6; equal at 3aaab3a with R6 off, Task 0f, so these values stand (controller, 2026-12-12, R6-REVERT)). These are the absolute results the record met; the port must meet them (controller, 2026-12-11). | §8.1's references; the port's output (Task 24) |
| HFR under the limit (S6) | on binding real frames (not whole), the three trailed frames apart, at N 1000 and N 2000 against uncapped: no frame past 1.5 % in `median_hfr` beyond the record's own two (1.599 % and 1.580 %, ledger 1783–1784), each of which the port may not make worse (controller, 2026-12-12, SPEC r4.2) (held to the record, as B2's lost plane is; it replaces "0 frames past 1.5 %", F2 #3). S6: 2 of 125 past 1.5 % at N 1000 (1.599 %, 1.580 %, opposite signs), 0 of 98 at N 2000, p90 0.86 %; accepted as an own bar mis-set by analogy with FWHM_eff; HFR feeds no cull and no gate (controller, 2026-12-11, S6; ledger 1783–1784) | S6's probe (done); the port by identity (§8.2) |
| Moving figures (S6) | `median_snr`, `snr_weight`, `psf_signal`, `stars_detected` and `trail_r_squared`: old (main 456fa4d's Analysis) against new, and limit against uncapped; per-frame \|Δ\| median / p90 / max reported, no bar; each into §5.8 and §9 (controller, 2026-12-11, F2 #3). S6, old against new uncapped on real frames: star SNR +259 %, SNR weight +2177 %, PSF signal +338 %, HFR 50 % and `stars_detected` 44 % at p90, trail R² +0.31 absolute at the median; limit against uncapped small (`snr_weight` p90 7.3 % at N 1000) (ledger 1785) | S6's probe (done); the port by identity (§8.2) |
| Voter figures under the limit (R7b) | at N 1000 against uncapped, the limit moves a frame figure by less than half that figure's within-night spread (a robust estimate over 28 groups of at least 5 frames): `snr_weight` p90 ≤ 10.2 % (spread 20.4 %), `psf_signal` p90 ≤ 7.2 % (spread 14.5 %); median SNR reported, no bar (spread 3.7 %, half 1.9 %; it moves 2.9 % even on d3cfc10, so it fails on every version and is no frame-quality figure, §12.1); `snr_weight`'s slope against the zero point reported (controller, 2026-12-12, V1b R7b; ledger 1888–1898). It replaces V1a's 3 %, which was its own measurement (2.92 %) plus 0.08, not a principle (ledger 1889). \|⟨χ⟩\| under the limit: p90 0.0097 (V1a R5, ledger 1852). Record (3aaab3a): `snr_weight` 9.571 %, `psf_signal` 4.660 %, slope +1.765, median SNR 3.30 % (V1b r2, ledger 1914) | the probe (done); the port by identity (§8.2) |
| Haze (S6) | every real frame's stars dimmed by 0.75 mag, F1 §5's method: the median change of the frame eccentricity within ±0.01 in every eccentricity tier (F1 §2's: under 0.35, 0.35–0.5, above 0.5), on the shape estimator. F1 proposed this bar and r3 left it out; this row answers F2 #12 (controller, 2026-12-11, F2 #3 and #12). S6: −0.0017 / −0.0058 / −0.0055, pass; F1's finer 0.65+ tier −0.0127, reported only (ledger 1781) | S6's probe on the real frames (done) |
| Not measured in stacking | a frame with fewer than 10 voters, and one with a verdict that withholds figures, takes the `stars_unsaturated == 0` path in `psf_measured`, `formula_weight`, selection's caps and provenance (§5.2); one unit test each (controller, 2026-12-11, F2 #1) | the port's unit tests |
| Shape truth | synthetic eccentricity (F1's truth classes and matching): round frames ≤ 0.10 at p90 and ≤ 0.15 at most; uniform 0.3 / 0.5 / 0.7 frames within ±0.01; the field-varying frame within ±0.02; coma no further from truth than the record by more than 0.01 (restated from "not below the record", ledger 1718). Synthetic β: the shape voters within ±1 % of truth in every FWHM × β class; faint frames (median voter SNR < 66) within ±1.5 % at the median (S5 handoff r1 §Bars). Record (measured before R6; equal at 3aaab3a with R6 off, Task 0f, so these values stand (controller, 2026-12-12, R6-REVERT)): round p90 0.075, max 0.144; uniform 0.001; field-varying 0.004; coma 0.614 against the record's 0.617, both about 0.06 under truth; β worst class 0.44 %, faint frames −1.19 % | lab v2 synthetic frames; the port's output (Task 24) |
| Shape culling | against the record, per group: the three trailed frames keep their rank; eccentricity Spearman ≥ 0.90; every worst-fifth change listed with its values; β Spearman reported, not barred (frame β is not a culling input; controller, ledger 1719; record 0.733 and 0.879 in two hc11 groups). Record at N 1000: ranks kept, eccentricity ρ ≥ 0.927 in 13 groups | the port at N 1000 (Task 24) |
| B5 | master FWHM and SNR on whole groups not worse than production (P5: the reporter's SII group, Horse C11, Markarian), at the default config (LN `local`, PSF weight, the stacking default limit 9000) | branch heads (Task 24) |
| B6 | Measure wall time ≤ ×1.15 of the released Measure on B6's 31 dense frames, median of 3, two quiet sessions (load < 2.5, idle ≥ 92 %), interleaved. Measured: the port at the stacking default 9000 (rule D, the screen, the shape figures). Denominator: a build of the released rustafits 456fa4d (`measure_plane`, `Mode::All`, Auto, 9000), named with its commit; not the probe's `prod_*` columns, which are reported beside (SPEC r2 controller decision 8). Record: ×1.013, and the shape figures ×1.005 on top (§8.1) | the port built `--release` at the branch head (Task 9; re-run in Task 24 if rustafits moved after Task 9) |
| Stacking at a binding limit | a dense group at a low stacking limit, so members bind (controller S3 decision, ledger 1691; owner «Один способ», ledger 1711). Checked at master level: the common-set share under the anchor's block (≥ `COMMON_MIN_STARS` 20 and ≥ `COMMON_WARN_SHARE` 0.6, §5.4); registration (no frame lost against the same group unbound); LN with fewer faint seeds; LN's group β under `psfModel` auto (`core stacking/run/normalize.rs:479`): no reader remains (§5.5). The master's FWHM and SNR are not worse than the same group unbound beyond B5's tie. The run covers two groups (controller, 2026-12-11, F2 #5): (a) hc11 2024-09-29 L at N = 1000, whose anchor does not bind while its members do, the case that failed on the record (S3 (f), 35.3 %); (b) by the existing rule, among the stacking groups whose raw lights we hold read-only, the one with the most members binding at N = 1000 whose anchor also binds (controller, 2026-12-11). The reason for (a): a bound anchor's weight-1 voters are already its block, so (b) alone picks the case where §5.4's rule changes nothing. Each master is compared with the same build's master at N = 1 000 000 by the master-level checks in `docs/stacking/README.md`. Also barred: the reference frame and the anchor picked are the same as at N = 1 000 000; if not, the change is reported (controller, 2026-12-11, F2 #4; the counts they read are weighted sums, §5.2). "Binding" means not whole (§4.6). | branch heads (Task 24) |
| Registration (decided, Q6) | against starloom 0.3.0 + #4 on the same groups (Markarian OSC, the reporter's SII, Horse C11), at the stacking default limit: no frame lost that registered before (each one traced; OSC judged apart, its detector is replaced whole); B5's master FWHM on the same groups is the arbiter; reported: the median residual against a 0.02 px tie, and per frame the corner displacement between the old and the new transform (SPEC r2 controller decision 7); the screen leaves about 13 % fewer of the faintest fits (§4.6) | branch heads (Task 24) |
| Zero point (`ZP_VERSION` 4) | ZP 4 against ZP 3 on the same solved nights: per night \|median ΔZP\| ≤ 0.02 mag and MAD(ΔZP) ≤ 0.01 mag; any night beyond either is traced | branch heads (Task 24) |
| LN | per-frame scale, old against new, reported, with about 13 % fewer of the faintest seeds (§5.5); judged by B5 at master level | branch heads (Task 24) |
| Masters | the master figure (the screened depth, Mixed, G plane) on the lab's master scenes against the ePSF (pixel-recorded) truth, not worse than production beyond the B3 tie (1.5 pts) | branch heads (Task 24) |
| Frame verdicts (corpus) | verdict changes counted on the corpus against production; every changed frame looked at (stretched JPG); a round, in-focus frame that becomes Trailed or Defocused = FAIL; M42 `_0054` and hc11 2024-10-06 `L_0010` and `L_0011` read Trailed (ledger 1636; V1a re-gate, ledger 1820); the design is §5.9's | branch heads (Task 24) |
| Frame verdicts (the owner's labels) | on the owner's 105 labelled entries (`v1c/labels/joined.tsv`), with §5.9's peers: the relative rule ("more oval than its peers") *adds* no fire on an entry the owner calls normal: entry 69 fires on chi-z (V1c's known chi-z false fire), so the relative rule adds none (Task V2: met; no absolute floor, owner-trailed 42 reads eccentricity 0.596; a watch item for the owner's smoke: the relative rule fires on stars rounder than 0.6, 197 of 1 232 in V2) (controller, 2026-12-12, V2); chi-z's peers are its own night, the all-nights variant having added nothing in V2 (controller, 2026-12-12, V2); per verdict, the precision weighted to frames is reported beside V1c's (Trailed 95 %; Bright sky 64 % same defect, 88 % any; Defocused 22 % and 89 %), and so are the catches of each owner defect. The numbers §5.9 left to the plan are set by Task V2 and fixed before this run: `BRIGHT_SKY` 1.20, `LOW_ALT_DEG` 30 (a label only), `FOCUS_BEST_PERCENTILE` 20 (nearest rank, shown at 5 or more nights; no margin, the night shows a figure, not a note) (controller, 2026-12-12, V2; owner, 2026-12-13) | the plan's verdict task on the diag branch, then branch heads (Task 24) |
| Not-measured frames | no figure a verdict withholds is stored or published as 0, for any withholding verdict; a frame with more than one verdict withholds the union, and a bright-sky frame with no other verdict keeps its figures (§5.8, §5.9; controller, 2026-12-12, V1c); every reader in §5.8's table passes its absent-figure test (a cull never passes, a sort puts absent last, a mean skips absent) (controller, 2026-12-11, F2 #2); reported: the corpus count of frames production measured and the port does not | branch heads (Task 24); the readers' tests |
| Gain | the host's gain against the probe's `gain` column on every calibrated corpus, Horse C11 and Bubble file; any difference traced before B5 | branch heads (Task 24) |
| Analysis time | Analysis on raw lights at the default limit 1000 and at 9000 against today's Analysis (budget 500), and a whole catalog's re-analysis time; reported, no bar (S3: ×1.22 and ×1.46, told to the owner, §8.1) | S3 (done); re-timed at the branch heads and reported Ruled: re-timed and reported, with no bar (controller, 2026-12-11). |

B6's stage-level number (the new one-pass Measure stage against 0.3.0's two-pass stage) is reported beside, not judged.
A numeric change is judged on the whole group at master level (CLAUDE.md, stacking).

**Stop rule** (SPEC r2 controller decision 1). Any owner bar failed: nothing is published. The failure is traced once
and brought to the owner; never "fix forward after the tag".

### 8.4 Platform and suite

Before anything is published (SPEC r2 controller decision 1): `cargo test --workspace`, `cargo test -p athenaeum-net
--features collab,test-support`, npm tests; the new rustafits and starloom tests on Linux and Windows on pushed
branches; the starloom stage goldens on aarch64-macos, x86_64-linux and x86_64-windows (rows from CI logs); a
`wintest/one-yardstick` run on GitLab (EVO-X2 `test:windows`) for Athenaeum, with the submodule branch heads pushed so
CI can fetch them; and a launch of the app on a catalog copy (Analysis of a raw OSC and a mono set; a stacking run of
one OSC and one mono group, one of them on the Prepare path).

The crates' own CI needs the unpublished rustafits. Two routes; the controller prefers the first (ledger 1569: a
`>=1.9.1, <3` requirement does not admit a pre-release), and the owner decides at the gate:
- a CI-only commit on each pushed crate branch carrying a `[patch.crates-io]` with the git revisions of the rustafits
  and solvemyastro branch heads, dropped before the merge (never in `main`);
- an `-rc.1` pre-release tag. This publishes a pre-release to crates.io, and a `>=1.9.1, <3` requirement does not admit
  `2.0.0-rc.1`, so solvemyastro would need its own pre-release too.

## 9. Releases and the owner's gate

SPEC r2 controller decision 1 (F1). Two publishes are irrevocable, so nothing is published before every bar is met.
1. **All code on branches.** The branches keep their published version numbers in `Cargo.toml` (rustafits 1.10.0,
   solvemyastro 0.4.1, starloom 0.3.0), so Athenaeum's root path `[patch]` serves one copy of each throughout; the
   versions and requirements move only in the chain.
2. **Acceptance on the branch heads** (§8.3: B5, registration, gain, ZP, LN, masters, frame verdicts, the limit and
   shape bars, the stacking run at a binding limit, P2-R16, the app smoke, B6 on release-profile code) and the platform
   runs (§8.4). A dry run of the chain's versions on throwaway local
   commits, never pushed: `cargo tree -p athenaeum-core -i rustafits` shows one copy.
3. **One owner gate**: every table, the cross-platform route, the release-notes draft. A failed bar takes the stop
   rule (§8.3).
4. **The release chain**, on that word: rustafits 2.0.0 (merge commit into `main`, release) with the solvemyastro patch
   release → starloom 0.4.0 (requirements `rustafits` 2.0.0 and the solvemyastro patch release; #4 and #5 merged into
   `main` with merge commits; one release) → Athenaeum: pointers at the released tags, the tripwire, `cargo test
   --workspace`, merged to `main`. Each publish is verified by fact (crates.io `max_version`) before the next; a failed
   step stops the chain and goes back to the owner.

#4 never ships alone (ledger 6). Each submodule is pinned to a released tag before the superproject merges. Release
notes say:
- every frame needs re-analysis once, and nothing re-analyses at launch; Analysis takes about a fifth longer at the
  default limit (×1.22, §8.1, §11);
- every stacking set is re-measured and re-registered once, and every cached OSC set recalibrated once (§5.2);
- Settings lose the PSF model and seed source choices; both "Max stars" settings now count measured stars, by default
  1000 in Analysis (today a budget of 500 fits) and 9000 in stacking (§6);
- eccentricity reads lower (about 0.015 on real frames; round frames from 0.12–0.28 to about 0), so a collab gate
  threshold on eccentricity may need a look; β reads higher on frames with faint stars (+3 to +9 %) (§5.8);
- HFR, star SNR, SNR weight, PSF signal and the detected-star count move, by S6's numbers (§5.8; F2 #3), and three of
  them are collab gate metrics; star SNR, SNR weight and PSF signal take a new scale (about ×3.3, ×19 and ×5.2
  today's; V1a R7), so a stored Analysis cull threshold on SNR weight and a collab gate threshold on these figures
  change meaning once, and the mosaic grid weight differs across app versions (§5.8);
- stacking's fitted star counts are about 13 % lower (B6: 7 348 against 8 482 at the median), so a stored minimum
  star count meets smaller numbers (§5.2, §5.8; F2 #4);
- Blink shows the 500 brightest measured stars;
- a frame with fewer than 10 usable stars, or a trailed one, reads "not measured" for its star figures, never 0; a
  defocused frame shows its figures and is still unusable (§5.8; F2 #2; owner, 2026-12-12);
- the hub sees both yardsticks while members update.

The hub-gate note carries the eccentricity, β, SNR and star-count items and the null figures of §5.8. Public texts carry no PixInsight
figures; they compare against truth and the previous version only (owner 2026-12-10, ledger 1600).

## 10. Open limits (recorded, no arm; E-phase close, ledger 1541)

- OSC nebula f3.0: the knot bound of a spread-less envelope (E5j decision 3, ledger 1317).
- Markarian DAY 2 halo frames: one Moffat with β ≥ 1.5 reads core+halo stars wide; the model-free width's own bias
  leaves the size undecided (E8b, ledger 1525; E8d, ledger 1538).
- The WideFaint gate, chosen under the hold, refuses some honest faint fits (E6b decision 1, ledger 1408).
- Close pairs at ~1.4 FWHM on raw lights (E5b decision 1, ledger 1078).
- Stars wider than ~45 px FWHM get no own scale (the 64 px ladder top; E8a report concerns).
- Spike-line seeds: no arm (E5e decision 2, ledger 1165).
- The `diag-oy` test flake (shared statics; diag only, E5k decision 3) — removed by §4.10, to be confirmed by running
  the port's tests in parallel.

Recorded after the close (S3–S5, F1), no arm:
- The limit below 1000 is reported, not barred: on binding real frames at N 500, 1 frame past 0.02 in eccentricity and
  17 past 3 % in β; at N 250, 9 and 40 (S5 r2). The setting allows such values (§6).
- Stopping at the N-th voter is inverse sampling (Haldane 1945). Its small bias on the rest's weights is not measured
  on its own (S3, S4 concerns).
- σ_d's component scatter has heavy tails: the rms ratio to the median σ_d is 1.24–1.70 from SNR 90 up, while the
  robust ratio passes (S5 r1). Told to the owner.
- The vote threshold also selects on FWHM: the record against stars at SNR ≥ 70 reads −0.25 % at the median, −1.6 % at
  p10 (F1 risk 5).
- On real frames, stars at SNR ≥ 170 scatter in shape 1.3–15 times the Cramér–Rao bound: star-to-star shape, not
  photon noise (F1 §2). Corners read 3–5 % wider than the centre on corpus and B6 (F1 §2).
- β of two estimators is weakly rank-correlated in tight groups (Spearman 0.733 and 0.879 in two hc11 groups), because
  the frame-to-frame spread there is estimator noise around a nearly constant β (S5 r1; controller, ledger 1719).

Recorded after the R6 revert (controller, 2026-12-12, R6-REVERT), no arm:
- **E, the root defect: the detection's field width.** On soft or contaminated frames the field width is wrong: the mode of the half-maximum
  reads lands on single-pixel contaminants at about 2 px; a 3.0 px fallback applies when no read is readable; the envelope spread is zero on T3 wide.
  The knot test, sized from that width, then flags bright, isolated true stars as extended. This feeds `ext_share` and the Structure test behind
  `stars_detected`; production probably meets it too (not measured). Not in this port (`task-0f-report-r2.md`, option E).

Recorded with the verdicts (V1c, 2026-12-12), no arm:
- Field-dependent shape (tilt, coma) gets no verdict in this port. The owner marked 8 entries "optics", stars drawn out
  at the edges "like a small smear" (2, 3, 4, 15, 16, 27, 28, 46; on 15 only the edges), and keeps them apart from
  trailing; a verdict for them is future work (§5.9; controller, 2026-12-12, V1c).
- A frame without a site gets the bright-sky reason "unknown": twilight, moonlight and the target's altitude all need
  the site, and 39 % of the held-out frames carry none (V1c r1, ledger 1947). "Unknown" stays common unless the host
  supplies a site (§5.9).
- The Analysis chart, where the user judges whole nights (§5.9), draws one series per camera and filter, so two
  telescopes on one camera share a series (`chartDataTransform.ts`). No UI work in this port.

## 11. Risks and what was not verified here

- **Every Analysis row and every zero point goes stale at once, and nothing re-analyses at launch** (SPEC r2 controller
  decision 8). `MEASURE_VERSION` 9 and `ZP_VERSION` 4 make every stored figure "not current" (transparency reads only
  current rows; the plate-solve input gate, the MCP summaries and `file_details` treat older rows as not current), and
  the hub sees both yardsticks until members re-analyse. Re-analysing a whole catalog once takes frames × per-frame
  time (measurement only, one frame after another on all cores, no file reads or DB writes; Task 0c's times scaled by
  S3's ×1.22 at the default 1000, §8.1): the dev catalog (21 170 lights) about 2.6 h (today's Analysis 2.1 h), a
  160 000-frame catalog about 19.5 h (today 16 h). Per frame the median is ×1.04, but dense nebula fields reach ×2.7.
  The release notes carry the number.
- **B6's denominator is a build of the released rustafits (456fa4d), not the probe's production columns** (SPEC r2
  controller decision 8). The same production code read 0.37 s lower inside another binary (19.68 against 20.06 s,
  ledger 1508), so the port's B6 times both binaries in one interleaved session and names each by its commit.
- **Readers of `star_metrics` see the kept fits only** (SPEC r2 controller decision 8). Seeds under the screen and
  seeds the limit did not visit are not stored (§5.1). The overlay and the zero-point anchor tell voters by the new
  `flags` column, NULL on rows written before the port (§5.1; F2 #9). The readers:
  - the Blink viewer's star overlay (`src/components/BlinkViewer.tsx`, `src/components/blink/StarOverlay.ts`,
    `src/hooks/useStarMetricsCache.ts`, through `get_frame_star_metrics` in `api/analysis.rs`), which draws the 500
    brightest voters (owner, ledger 1631);
  - the collab Blink (`api/collab_blink.rs`, through `get_collab_frame_star_metrics`);
  - not a screen: the zero point's anchor and map match (`analysis/zero_point.rs`, `anchor_zero_point` over the stored
    `StarMetric` rows, today the 500-star budget's fits, after the port the kept fits at the Analysis limit), judged by
    the zero-point bar (§8.3).
  The other hits of a code search (`api/frame_sets.rs:2398`, `analysis/transparency.rs:1013`) are test inserts.
- **Every cached OSC stacking set is recalibrated once** (§5.2; SPEC r2 controller decision 4), and the calibrated
  mosaic costs about +1/3 disk per calibrated OSC light (Q4, confirmed by the owner).
- **A binding limit in stacking.** Frames with more than 9000 voters (the ghost and cocoon singles of B6), or any frame
  under a lower user limit, give registration and the common set their block only (§5.3, §5.4). S3's proxy failed in
  one group at N 1000 with an unbound anchor, which is why the anchor's block is used. The stacking run at a binding
  limit judges this at master level (§8.3).
- **Registration and LN get about 13 % fewer of the faintest fits** (B6 median accepted fits 7 348 against today's
  8 482; minimum 860 against 1 716; ledger 1689). Both read brightest first. Judged at master level (B5, registration,
  LN, §8.3).
- **Few shape voters on some frames.** 5 of 332 real frames have under 10 shape voters, so the floor takes their 10
  voters of highest SNR, and 16 have under 30; the median is 294, 30 % of the voters (F1 risk 2).
- **The σ_d source.** With σ_d 20 % too small, round frames would read about +0.06; too large is harmless. Only frames
  under a true eccentricity of about 0.2 are exposed (F1 risk 1). The covariance passed the robust gate; its rms ratio
  has heavy tails (§10).
- **Eccentricity thresholds written for the old scale** (the collab gate, a member's rules, docs) need a look (§5.8).
- **Stored "Max stars" values** change meaning, from fits or seeds to voters: Analysis takes a new key and starts at 1000; stacking keeps `measure.max_stars` and says so in the release notes (§6).
- **Analysis cost on dense fields.** A frame with few voters among many seeds is searched whole: per frame up to ×2.7 at
  1000 (§8.1).
- The hosts' gain: the probe built a calibrated file's gain as EGAIN × 65535 e⁻ per unit (`--egain-cal 1`); the hosts
  pass `gain_e_per_unit` from EGAIN × `ATH_CSCL` (rustafits `domain.rs`). They agree when `ATH_CSCL` is 65535; not
  checked for every camera of the corpus. §8.2's harness reproduces the probe's domain; a starloom test pins what the
  host hands in on the corpus files, and any difference is traced before B5 (§8.3, Gain).
- The OSC prep's bit identity under the shared speedups (§4.1) is unproven until §8.2 runs on the OSC sets.
- LN's refit becomes a free-β integrated fit per star and plane: its cost is not measured; reported with B5.
- Registration and LN lose their detection fallback; frames that registered only through it are counted and traced
  under the registration bar (§8.3).
- **S6 ran, and V1 ruled the voter figures** (§8.1; F2 #3). S6 measured the D-weighted HFR, SNR, flux and peak
  medians and `stars_detected` on d3cfc10; V1a R7, V1b R7a and R7b set their definitions and their limit bar (§5.1,
  §8.3). They live on diag heads past a1833ad, and the head of record, 3aaab3a, holds them (header (controller, 2026-12-12, SPEC r4.2));
  §8.2's identity runs on it. TFlux and the star counts are weighted sums (§5.2), judged in
  the binding-limit run; the aperture correction is judged through B5 and the consumers' tests. The frame verdicts
  have their own bars (§8.3; SPEC r2 controller decision 5).
- **Extended seeds vote again** (V1a's R6, reverted after Task 0f; §4.5). V1a's R6 would have moved FWHM by up to 18 % on dense fields
  (IC 5146: −14 to −18 %); it is reverted, so the record's bars stand as measured, and B1 and B3 are re-scored at Task 24 with the extended seeds
  voting (controller, 2026-12-12, R6-REVERT).
- **The star SNR's gain on frames without a header gain** (V1b R7a; §4.3). It carries a shot term from the cell
  estimate, so its error is the estimate's error; the fit's weights already rely on that estimate (ledger 1886).
- **Registration's SNR cut on the new window** (§5.3; F2 #11). `residual` keeps today's formula, but over the new
  fit's pixels, so 1 / residual can read differently on a given star; judged by the registration bar.
- **Selection's caps and a not-measured frame** (§5.2; F2 #1). Mirroring today's `stars_unsaturated == 0` path, no cap
  judges a frame without a figure; the weight gate and `min_stars` still do.
- The masters bar's scenes (controller edit after r2, ledger 1571): 20 lab frames of one B3 cell sharing a star
  field, independent noise, averaged without registration (5 seeds per cell, mono cells + the lab OSC cell); truth =
  the cell's pixel-recorded width.
- The hub and the portal and an absent figure: checked read only (plan Task 0g, 2026-12-12); no reader breaks (§5.8).
- The papers were not re-read for this spec; titles are as the research docs and the diag code cite them (§13). Of
  the r3 additions S5 checked five against Crossref, and F2 checked the rest it could reach (§13). Simmons & Stewart
  1985 is verified from the bibliographic record (controller, 2026-12-11); van der Corput 1935 and Rao 1945's volume
  and pages stay unverified (F2 #13).

## 12. Questions

### 12.1 Answered by the owner

- **The release order**: the release waits for the bad-frame verdicts (Path A), 2026-12-12 (ledger, OWNER 2026-12-12 on the plan's questions; §5.9). The field shape map (the "optics" verdict) is the next plan, not this one.
- **Q2, where the depth is chosen.** Answered 2026-12-10 "one setting in Analysis" (ledger 1600). Reversed 2026-12-11
  by «Один способ» (ledger 1711): one depth everywhere and no setting (§4.6, §6).
- **Q3, the two "Max stars" settings.** On 2026-12-10 the owner asked to measure a smaller limit first (ledger 1600).
  Task 0d found no smaller seed cap harmless (ledger 1615). On 2026-12-11 the owner said that Analysis serves culling,
  not exact values (ledger 1617), and then ruled (ledger 1643): each host keeps a limit the user sets to any value,
  1000 in Analysis and 9000 in stacking by default; one yardstick means one path and mechanism, not equal numbers. The
  rule under the limit is D (§4.6).
- **Q4, each host's own pixels and the OSC mosaic.** Both parts confirmed 2026-12-10 (ledger 1600; §5.2).
- **The shape figures**: «Исправлять», 2026-12-11 (ledger 1710; §4.5).
- **The Blink overlay**: the 500 brightest voters, 2026-12-11 (ledger 1631; §5.1).
- **Public texts**: no PixInsight figures, 2026-12-10 (ledger 1600; §9).
- **Bad frames**: find stars well, know which are bad and why, never force figures from a trailed frame, 2026-12-11
  (ledger 1638, 1643; §5.9).
- **The verdict name**: "Bright sky" with its reason, and the frame keeps its figures, 2026-12-12 (ledger 1863–1866;
  §5.9).
- **The labels**: the owner labelled the 105 entries of the blind folder, 2026-12-12 (ledger 1991–1993; §5.9).
- **Whole nights**: a whole night of mildly oval stars is the user's call on the Analysis chart; a whole night of soft
  stars shows its figure beside the setup's best nights' figure, with no note and no mark, and the owner judges from the figure
  (owner, 2026-12-13: «Только цифра, без пометки»; it replaces the night note of 2026-12-12); the "more oval than its peers"
  rule compares a frame with all nights of its object on the setup, 2026-12-12 (ledger 2013–2022; §5.9).
- **B2's one lost plane** (owner, 2026-12-12): confirmed. The bar's words stay as the owner set them; the port is scored
  "no plane lost that the record keeps", and the hairline plane `…0010`, an artefact of the PixInsight reference
  (reported at E7, ledger 1469–1470), is the one named exception (§8.3).
- **What a Defocused frame withholds** (owner, 2026-12-12): nothing. A Defocused frame shows its FWHM, its eccentricity
  and every voter figure, and stays unusable. A trailed or not-measured frame shows no star figures (2026-12-11), and a
  bright-sky frame keeps its figures and shows why the sky was bright (2026-12-12). The controller had recommended "not
  measured" for Defocused (V1a R3, ledger 1848); the owner ruled otherwise (§3, §5.8, §5.9).
- **The SNR figures** (owner, 2026-12-12): the collab gate reads `snr_weight`, and median star SNR is shown as
  information only (the Analysis table and chart, MCP, the quality query). The gate rule on `median_snr`
  (`collab/gate.rs:85`, `:284`) moves to `snr_weight`: a follow-up outside this port, because it touches the gate
  metric's three registry copies (hub, portal, app), which the port does not change (open-items, 2026-12-12). The
  scale is the second part and stands as written in §5.8: star SNR, SNR weight and PSF signal read the measured stars,
  about ×3.3, ×19 and ×5.2 today's values, no definition keeps today's scale, and a stored Analysis cull threshold on
  SNR weight, a collab member's rule on star SNR, SNR weight or the star count, and the mosaic grid weight across app
  versions change meaning once. The release notes say so (§9). Basis: median star SNR hardly varies within a night
  (3.7 % spread over 28 groups), the star limit moves it by 3.30 % (p90, on 3aaab3a; ledger 1914), and it does not follow
  transparency, because it sits near the detection threshold (V1b R7b, ledger 1888–1898; V1a R7, ledger 1854–1856).

### 12.2 Decided by the controller

- **Q1, the detection cap: superseded.** SPEC r2's decision (9000 seeds, one constant both hosts pass) is replaced by
  the owner's ruling of 2026-12-11 (Q3 above) and by rule D (S3 decision, ledger 1691). Its evidence stays in §8.1.
- **Q5, the version: rustafits 2.0.0 plus a solvemyastro patch release** widening its requirement to `>=1.9.1, <3`.
  A 1.11.0 would keep the second yardsticks callable, against ledger 391. solvemyastro uses only `ImageAnalyzer` and
  `FastStar` (review r1, verified), and the root path `[patch]` cannot satisfy `"1.9.1"` with 2.0.0, so without the
  patch release two copies would build. starloom's requirements move with it (§7). Publishes are owner-gated (§9).
- **Q6, the registration bar:** no frame lost that registered before (each one traced; OSC judged apart, its detector
  is replaced whole); B5's master FWHM on the same groups is the arbiter; the median-residual change is reported
  against a 0.02 px tie (residuals over two different star lists are not like for like); the corner displacement
  between the old and the new transform is reported per frame (§8.3).
- **The limit rule D, the `.athf` weight and block bit, and the anchor's block** (S3 decision, ledger 1691; kept after
  S4 and F1, ledger 1708). The plain median for the shape figures (S5 decision, ledger 1724). The coma and β-Spearman
  misses of S5 r1 accepted (ledger 1718–1719).
- **The second mosaic predicate beside `wants_cfa_mosaic`**: accepted (ledger 1569; §5.2).
- **The crates' CI route**: the controller prefers the CI-only `[patch]` commit to `-rc.1` (ledger 1569); the owner
  decides at the gate (§8.4).
- **The Fable review F2** (2026-12-11; `task-F2-report-r1.md`): 13 findings, every one ruled
  (`task-SPEC3-handoff-r2.md`) and written in where it belongs with the mark "(controller, 2026-12-11, F2 #n)". S6
  (§8.1) is the last measurement before any port code; its head becomes the head of record. (S6 has run; the head of
  record is 3aaab3a instead, see the item below; controller, 2026-12-12, SPEC r4.2.)
- **S6** (2026-12-11): the HFR limit bar's miss accepted as an own bar mis-set; the voter definitions held back for V1
  (ledger 1783–1796; §8.1, §8.3).
- **V1a R5–R8** (2026-12-12): |⟨χ⟩| replaces trail R² as the trail evidence; extended seeds do not vote (R6, reverted after Task 0f, below); the SNR
  family keeps S6's voter definitions in one unit system; the owner's held-out labels are the truth for false alarms
  (ledger 1852–1857; §4.5, §5.1, §5.9).
- **V1b and V1b r2** (2026-12-12): the star SNR uses the one path's gain (R7a); the limit bar on the voter figures is
  half their within-night spread (R7b); `TRAIL_CHI_Z` 5.6; the background is the measurement's own sky median; R6
  accepted (then reverted after Task 0f, below); V1b's letter misses on its bars 2 and 3 accepted; V1b r2's bar 2 accepted, the gain moving `c` on
  cells-gain frames (ledger 1880–1906, 1918–1920; §4.3, §4.5, §5.1, §8.3).
- **The V1c rulings** (2026-12-12): several verdicts per frame, the frame-set peers, the background on the frame's
  own night, the relative Trailed rule at 0.10, Defocused only on a normal sky, "low in the sky" as a Bright sky
  reason, optics apart (§5.9). chi-z reads its own-night peers (controller, 2026-12-12, SPEC r4; ledger 2035–2036).
- **The head of record** (controller, 2026-12-12, SPEC r4.2): rustafits `diag/one-yardstick` 3aaab3a, binary
  `~/.athenaeum-acc/detect-bench/bin/oy_probe-3aaab3a`. The ledger's last naming was a1833ad (ledger 1732), and r3.1's "S6's head becomes
  the head of record" (F2 #3) came before S6 stopped. 3aaab3a carries every measurement ruling the port adopts (R5, R7a,
  `TRAIL_CHI_Z` 5.6, the own sky median) and R6, which is switched off by `--v1-ext-vote 1`, and V1c ran on it. The references and the identity of §8.2 are re-made at 3aaab3a before any
  port code (a plan task).
- **R6 reverted** (controller, 2026-12-12, R6-REVERT): after Task 0f the extended seeds vote again, as the record had them, and the flags of record gain
  `--v1-ext-vote 1`. R6 raised B1 from 2.05 % to 19.05 % and T3 wide from 1.35 % to 4.51 % against truth, and B7's two frames lost their figure;
  its benefit was judged only by agreement with production's statistic. With R6 off, 3aaab3a equals the record on every figure (76 of 76
  comparisons, 0 cells; `port/rec3/trace/out/ident-xv.txt`, `task-0f-report-r1.md`, `task-0f-report-r2.md`), so the record's values stand. The
  detection's field width is the root defect (§10, E); it is not in this port. The ruling: ledger, `progress.md`, "R6-REVERT".
- **The HFR bar** is held to the record: no frame past 1.5 % beyond the record's own two, which the port may not make worse (§3, §8.3) (controller, 2026-12-12, SPEC r4.2).
- **Task V2's numbers of record** (controller, 2026-12-12, V2; owner, 2026-12-13; §5.9, §8.3): chi-z's peers are its own night; `BRIGHT_SKY`
  1.20 (not the rule's 1.15); `LOW_ALT_DEG` 30, airmass 2.0, a label only, with the precedence twilight, moonlight, low, unknown;
  `FOCUS_BEST_PERCENTILE` 20 (nearest rank), the reference shown only when the setup, filter and binning have at least 5 nights;
  `FOCUS_MARGIN` is deleted. The Step 6 bar reads as §8.3 does: the relative rule adds no fire on an owner-normal entry, with no
  absolute floor. The night note is a night figure (owner, 2026-12-13). Evidence: `task-V2-report-r1.md`.

### 12.3 Still open

- **What `trail_r_squared` holds** once |⟨χ⟩| is the trail evidence (V1a R5): left to the plan, with the verdicts'
  storage (§5.1, §5.9).
- **chi-z over all nights** and **the numbers §5.9 left to the plan's verdict task** (the bright-sky bar, the altitude
  behind "low in the sky", the focus reference's percentile): closed by Task V2, no longer open (§5.9, §12.2; controller,
  2026-12-12, V2). One watch item stays for the owner's smoke: the relative Trailed rule fires on stars rounder than
  eccentricity 0.6 (197 of 1 232 fires in V2; §5.9).

### 12.4 For the owner with the plan

Every question of r4.2 was answered on 2026-12-12 and moved to §12.1: the release waits for the verdicts of §5.9 (owner, 2026-12-12), so the
release which changes the numbers also says why a frame is bad. The other three questions of r4.2 (B2's lost plane, what a Defocused frame withholds, the SNR figures) were answered on 2026-12-12 and moved to §12.1 (owner, 2026-12-12).

## 13. References

Checked on Crossref in R2/R3/R5 unless marked; not re-read in this pass. The r3 additions (the limit's sampling and the
shape figures) carry their own marks: S5 checked Rice, Wardle & Kronberg, Trujillo et al., Refregier et al. and Melchior
& Viola against Crossref. The Cramér–Rao bound and the delta method now cite Rao 1945, Cramér 1946 and Oehlert 1992.
The Fable review F2 (2026-12-11) verified on Crossref Oehlert, Cramér, Horvitz & Thompson, Kuk, Haldane, Chernoff,
Self & Liang, Wilks, Kanzow et al. and Merline & Howell as cited, and Rao's title through its reprint; the older "not
checked" marks below predate it. Simmons & Stewart, van der Corput and Rao carry the marks of F2 #13 (controller,
2026-12-11, F2 #13). The reason: every entry states how far it was verified.
Keys, Hoare, Starck & Murtagh, Holschneider et al., Nielsen and Mardia & Jupp are added in r4.5, as the port's own code cites them
(`rustafits/src/star_measure`, Tasks 4 to 7y); the Rao, Cramér, Rice and Refregier et al. entries below are the ones `shape.rs` and
`fit/one.rs` cite, with the titles they give (controller, 2026-12-13, SPEC7).

- Abramowitz, M., & Stegun, I. A. (1964). *Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical
  Tables*. National Bureau of Standards, Applied Mathematics Series 55. (Table 25.4; as cited by the diag code.)
- Anderson, J., & King, I. R. (2000). Toward High-Precision Astrometry with WFPC2. I. Deriving an Accurate
  Point-Spread Function. *Publications of the Astronomical Society of the Pacific*, 112, 1360. doi:10.1086/316632
- Aoki, S., Guinot, B., Kaplan, G. H., Kinoshita, H., McCarthy, D. D., & Seidelmann, P. K. (1982). The new definition of universal
  time. *Astronomy & Astrophysics*, 105, 359–361. (The verdict code's ephemeris; as rustafits 3aaab3a
  `src/star_measure/verdict/ephemeris.rs` cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- *The Astronomical Almanac* (annually). U.S. Naval Observatory and H.M. Nautical Almanac Office: section C, Low precision formulas
  for the Sun; section D, Low-precision formulae for geocentric coordinates of the Moon, and topocentric coordinates; section K,
  geocentric coordinates of an observer. (The verdict code's ephemeris; as the same file cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- Bernstein, G. M., & Jarvis, M. (2002). Shapes and Shears, Stars and Smears: Optimal Measurements for Weak Lensing.
  *The Astronomical Journal*, 123, 583. (The trail evidence |⟨χ⟩| of §5.9; as V1a's report cites it; not checked in
  this pass.)
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement
  Series*, 117, 393. doi:10.1051/aas:1996164
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., et al. (2018). The Hyper Suprime-Cam software pipeline.
  *Publications of the Astronomical Society of Japan*, 70, S5. doi:10.1093/pasj/psx080
- Chapront-Touzé, M., & Chapront, J. (1983). The lunar ephemeris ELP 2000. *Astronomy & Astrophysics*, 124, 50–62. (The verdict
  code's ephemeris; as the same file cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- Chernoff, H. (1954). On the Distribution of the Likelihood Ratio. *Annals of Mathematical Statistics*, 25, 573. (As
  cited by the diag code; not checked on Crossref.)
- Cramér, H. (1946). *Mathematical Methods of Statistics*. Princeton University Press. (The information bound, ch. 32;
  not re-checked in this pass.)
- Fliegel, H. F., & Van Flandern, T. C. (1968). A machine algorithm for processing calendar dates. *Communications of the ACM*,
  11(10), 657. (The verdict code's ephemeris; as the same file cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- Haldane, J. B. S. (1945). On a method of estimating frequencies. *Biometrika*, 33, 222–225. (Sampling until a fixed
  number of successes; as cited by the diag code `oy/s3cap.rs`; not checked.)
- Hoare, C. A. R. (1961). Algorithm 65: Find. *Communications of the ACM*, 4(7), 321. (The selection of a median and of an order
  statistic, as `domain/mesh.rs` and `domain/mrs.rs` cite it; title as the code gives it, not checked on Crossref in this pass
  (controller, 2026-12-13, SPEC7).)
- Holland, P. W., & Welsch, R. E. (1977). Robust regression using iteratively reweighted least-squares.
  *Communications in Statistics - Theory and Methods*, 6, 813. doi:10.1080/03610927708827533
- Holschneider, M., Kronland-Martinet, R., Morlet, J., & Tchamitchian, P. (1989). A real-time algorithm for signal analysis with the
  help of the wavelet transform. In J.-M. Combes, A. Grossmann, & P. Tchamitchian (Eds.), *Wavelets: Time-Frequency Methods and Phase
  Space* (pp. 286–297). Springer. (The a trous transform and its B3-spline kernel in `domain/mrs.rs`; not checked on Crossref in this
  pass (controller, 2026-12-13, SPEC7).)
- Horvitz, D. G., & Thompson, D. J. (1952). A generalization of sampling without replacement from a finite universe.
  *Journal of the American Statistical Association*, 47, 663–685. (As cited by the S2 handoff and `oy/s2cap.rs`; not
  checked.)
- Howell, S. B. (1989). Two-dimensional aperture photometry: signal-to-noise ratio of point-source observations and
  optimal data-extraction techniques. *Publications of the Astronomical Society of the Pacific*, 101, 616.
  doi:10.1086/132477
- Iglewicz, B., & Hoaglin, D. C. (1993). *How to Detect and Handle Outliers*. ASQC Quality Press. (The robust z on the median and
  the MAD in the verdicts; as rustafits 3aaab3a `src/star_measure/verdict.rs` cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- Janesick, J. R. (2007). *Photon Transfer: DN → λ*. SPIE Press. (As cited by the diag code; not checked.)
- Kanzow, C., Yamashita, N., & Fukushima, M. (2004). Levenberg–Marquardt methods with strong local convergence
  properties for solving nonlinear equations with convex constraints. *Journal of Computational and Applied
  Mathematics*, 172, 375. (Not checked on Crossref.)
- Keys, R. G. (1981). Cubic convolution interpolation for digital image processing. *IEEE Transactions on Acoustics, Speech, and
  Signal Processing*, 29(6), 1153–1160. (The cubic kernel, Catmull-Rom for a = -1/2, which `domain/mesh.rs` interpolates the grid
  with; not checked on Crossref in this pass (controller, 2026-12-13, SPEC7).)
- Krisciunas, K., & Schaefer, B. E. (1991). A model of the brightness of moonlight. *Publications of the Astronomical
  Society of the Pacific*, 103, 1033–1039. (The dark-sky term B_zen·10^(−0.4k(X−1))·X behind `LOW_ALT_DEG` in §5.9; not checked on
  Crossref (controller, 2026-12-12, V2).)
- Kuk, A. Y. C. (1988). Estimation of distribution functions and medians under sampling with unequal probabilities.
  *Biometrika*, 75, 97–103. (As cited by the S2 handoff and `oy/s2cap.rs`; not checked.)
- Lauer, T. R. (1999). The Photometry of Undersampled Point-Spread Functions. *Publications of the Astronomical Society
  of the Pacific*, 111, 1434. doi:10.1086/316460
- Lieske, J. H., Lederle, T., Fricke, W., & Morando, B. (1977). Expressions for the precession quantities based upon the IAU (1976)
  system of astronomical constants. *Astronomy & Astrophysics*, 58, 1–16. (The precession of the target's J2000 RA/Dec to the date in
  the verdict code's `target_altitude_deg`; not checked on Crossref (controller, 2026-12-12, V2).)
- Lindeberg, T. (1998). Feature Detection with Automatic Scale Selection. *International Journal of Computer Vision*,
  30, 79. doi:10.1023/A:1008045108935
- Madsen, K., Nielsen, H. B., & Tingleff, O. (2004). *Methods for Non-Linear Least Squares Problems* (2nd ed.).
  Informatics and Mathematical Modelling, Technical University of Denmark. (§3.2; not checked.)
- Mardia, K. V., & Jupp, P. E. (2000). *Directional Statistics*. Wiley. (Axial data and the doubled angle: why the mean of
  exp(2 theta) is the right average of orientations, in `signals.rs`, which cites its section 6.3; the book and the section are as the
  code gives them, not checked in this pass (controller, 2026-12-13, SPEC7).)
- Marquardt, D. W. (1963). An Algorithm for Least-Squares Estimation of Nonlinear Parameters. *Journal of the Society
  for Industrial and Applied Mathematics*, 11, 431. doi:10.1137/0111030
- Melchior, P., & Viola, M. (2012). Means of confusion: how pixel noise affects shear estimates for weak gravitational
  lensing. *Monthly Notices of the Royal Astronomical Society*, 424, 2757. (Checked on Crossref in S5.)
- Merline, W. J., & Howell, S. B. (1995). A realistic model for point-sources imaged on array detectors: The model and
  initial results. *Experimental Astronomy*, 6, 163. (Not checked on Crossref.)
- Moffat, A. F. J. (1969). A Theoretical Investigation of Focal Stellar Images in the Photographic Emulsion and
  Application to Photographic Photometry. *Astronomy and Astrophysics*, 3, 455. (No DOI; R3 lists it as to be verified.)
- National Imagery and Mapping Agency (2000). *Department of Defense World Geodetic System 1984*. NIMA TR8350.2, 3rd edition. (The
  ellipsoid of the verdict code's ephemeris; as rustafits 3aaab3a `src/star_measure/verdict/ephemeris.rs` cites it; not checked in this
  pass (controller, 2026-12-12, SPEC r4.2).)
- Nielsen, H. B. (1999). *Damping Parameter in Marquardt's Method*. Technical Report IMM-REP-1999-05, Technical University
  of Denmark. (The update of the damping from the gain ratio, in `fit/lm.rs`; not checked in this pass
  (controller, 2026-12-13, SPEC7).)
- Oehlert, G. W. (1992). A note on the delta method. *The American Statistician*, 46(1), 27–29.
  doi:10.1080/00031305.1992.10475842 (not re-checked in this pass)
- Rao, C. R. (1945). Information and the accuracy attainable in the estimation of statistical parameters. *Bulletin of the
  Calcutta Mathematical Society*, 37, 81–91. (Volume and pages unverified: the original is not in Crossref. The title
  is verified through the 1992 reprint in *Breakthroughs in Statistics*, 235–247, doi:10.1007/978-1-4612-0919-5_16;
  controller, 2026-12-11, F2 #13.)
- Refregier, A., Kacprzak, T., Amara, A., Bridle, S., & Rowe, B. (2012). Noise bias in weak lensing shape
  measurements. *Monthly Notices of the Royal Astronomical Society*, 425, 1951. (Checked on Crossref in S5.)
- Rice, S. O. (1944–45). Mathematical Analysis of Random Noise. *Bell System Technical Journal*, 23, 282 and 24, 46.
  (Checked on Crossref in S5.)
- Rousseeuw, P. J., & Croux, C. (1993). Alternatives to the Median Absolute Deviation. *Journal of the American Statistical
  Association*, 88, 1273–1283. (The MAD and its consistency factor 1.4826 in the verdicts; as rustafits 3aaab3a
  `src/star_measure/verdict.rs` cites it; not checked in this pass (controller, 2026-12-12, SPEC r4.2).)
- Self, S. G., & Liang, K.-Y. (1987). Asymptotic Properties of Maximum Likelihood Estimators and Likelihood Ratio Tests
  Under Nonstandard Conditions. *Journal of the American Statistical Association*, 82, 605. (Not checked.)
- Simmons, J. F. L., & Stewart, B. G. (1985). Point and interval estimation of the true unbiased degree of linear
  polarization in the presence of low signal-to-noise ratios. *Astronomy and Astrophysics*, 142(1), 100–106. (Verified
  from the bibliographic record (controller, 2026-12-11); F2 #13.) They recommend the maximum-likelihood estimator at
  low SNR and the "maximum" estimator at high SNR; shape voters sit at SNR ≥ 90, where the estimators converge.
- Starck, J.-L., & Murtagh, F. (1998). Automatic Noise Estimation from the Multiresolution Support. *Publications of the
  Astronomical Society of the Pacific*, 110, 193–199. (The iterated noise estimate from the finest layer outside the significance
  mask, in `domain/mrs.rs`; not checked on Crossref in this pass (controller, 2026-12-13, SPEC7).)
- Stetson, P. B. (1990). On the growth-curve method for calibrating stellar photometry with CCDs. *Publications of the
  Astronomical Society of the Pacific*, 102, 932. doi:10.1086/132719
- Trujillo, I., Aguerri, J. A. L., Cepa, J., & Gutiérrez, C. M. (2001). The effects of seeing on Sérsic profiles - II.
  The Moffat PSF. *Monthly Notices of the Royal Astronomical Society*, 328, 977. doi:10.1046/j.1365-8711.2001.04937.x
- van der Corput, J. G. (1935). Verteilungsfunktionen. *Proceedings of the Koninklijke Akademie van Wetenschappen te
  Amsterdam* (*Proc. Akad. Wet. Amsterdam*), 38, 813–821. (Pages as the diag header `oy/s3cap.rs` gives them;
  unverified, not in Crossref; controller, 2026-12-11, F2 #13.)
- van Dokkum, P. G. (2001). Cosmic-Ray Rejection by Laplacian Edge Detection. *Publications of the Astronomical Society
  of the Pacific*, 113, 1420. doi:10.1086/323894
- Wardle, J. F. C., & Kronberg, P. P. (1974). The linear polarization of quasi-stellar radio sources at 3.71 and 11.1
  centimeters. *The Astrophysical Journal*, 194, 249. (Checked on Crossref in S5.)
- Wilks, S. S. (1938). The Large-Sample Distribution of the Likelihood Ratio for Testing Composite Hypotheses. *Annals
  of Mathematical Statistics*, 9, 60. (Not checked.)

Copy ledger: no line comes from another program. Siril, SExtractor, sep, PixInsight, PHD2 and ASTAP were read for
methods only (R5; the diag modules' headers); the port is written from our own diag code and these papers. The limit
rule and the shape figures come from our own diag modules `oy/s2cap.rs`, `oy/s3cap.rs` and `oy/shape.rs` (the last
ported from F1's own Python, `detect-bench/f1/tools/f1lib.py`); no other program's code was read for them (F1 report
§7).

## Appendix A. The record's parameters

Probe flags of record (`e4g/flags-final.txt`, OY1's setting, E6a/E6c/E8a levers, detection flags; ledger 1541):
`--eng 7 --integ gl:99:4 --arm free --factor 2 --clip-rounds 1 --oy2 1 --nb-mask 1 --nb-all 1 --gain cells --eff 1
--clip-floor 0.03 --q-floor 0.03 --sky-floor 0.03 --fix-runaway 1 --peak-floor 0.10 --lo-exit 0.5 --narrow-min 0.6
--sat-fix 1 --centre-floor 1.0 --integ-radius 1.0 --active-set 1 --threshold 6 --sky-clip 1 --pre-clip 6 --vote-bhi 0
--grow-bound 1.5 --grow-snr 5 --edge-flat 1 --edge-glow 2 --line-early 1 --polish-snr 20 --bhi-gauss 3 --glim-lrt 2.706
--glim-snr 37 --e6a-active 1 --e6c-finish 1 --e8a-rescue 1 --det-arm prod --egain-cal 1 --det-mask 1 --det-osc-plane 2
--det-osc-mask native --det-pool-rule 1 --det-pool-nmin 5`; the Voters depth adds `--depth voters --screen-m 0.6`.

Head of record (rustafits `diag/one-yardstick` 3aaab3a; the controller named it, 2026-12-12, SPEC r4.2, §12.2; a1833ad, ledger 1732, was the
last head the ledger named): the flags above plus V1c's `--cap-rule voters --s3-screen 1 --shape 1 --s6 1 --v1 1
--depth voters --screen-m 0.6` (controller, 2026-12-12, F3) and `--v1-ext-vote 1`, which turns R6 off so that extended seeds vote as in the record (controller, 2026-12-12, R6-REVERT). This is the set V1c ran plus that one flag, checked against
`detect-bench/v1c/tools/run_v1c.sh` with `run_both.sh`'s `--v1 1`: no other measurement flag differs. Those runs also carry
`--no-prod`, which leaves out the production columns and changes no measurement, and the references of §8.1 add
`--dump-exact 1` for the dumps.
`--max-stars N` is the star limit, counted in voters (the references run N 1000, 9000 and 1 000 000, §8.1). Without
`--cap-rule voters` the probe keeps the old `first` cut, the E-phase record's bytes. `--s3-screen 1` makes the
probe's Full depth screen as its Voters depth does; the two give the same cells (S5 r1 (h)). `--shape-sigma cov` is
the default: σ_d from the fit's covariance, C_D / snr where that is not finite or not positive. `--dump-exact 1` adds
the candidate flag and full-precision f_maj, f_min, β and f_eff to `--dump-stars` rows.

The heads before 3aaab3a add the flags 3aaab3a carries (all of them are in the record at 3aaab3a, §12.2): d3cfc10 `--s6 1`, the voter
figures, with `--s6-old 1` and `--haze T` for S6's comparisons (ledger 1778); 66fa35a and 3aaab3a `--v1 1`, the V1
signals and judge (ledger 1925; R6 and the SNR family as ruled run under it, `task-V1b-report-r1.md`; R6 is off under `--v1-ext-vote 1`, (controller, 2026-12-12, R6-REVERT)), and
`--judge`, which reads the own sky (ledger 1911).

Parameters added after the E phase (named constants in the port, not options):
- the screen: m = 0.6, so pre-fit SNR ≥ 0.6 ν₀ = 12, and no saturated pixel in the start window (E4h; one depth, §4.6);
- the limit's candidates: centre at least 5 px from every edge (`s2cap::MIN_HALF` 5), no 3 × 3 pixel at or above
  saturation;
- the block: ⌈N/2⌉ voters at weight 1; the rest: van der Corput order over flux rank, weight R / visited;
- the visit chunk: 256 seeds (`s3cap::CHUNK`);
- ν_shape = 90 (`shape::NU_SHAPE`), the vote's own aperture SNR;
- the shape floor: 10 voters (`shape::MIN_SHAPE`);
- C_D = 1.5 (`shape::C_D`), the σ_d fallback's Cramér–Rao constant;
- the hosts' default limits, Settings values and not library constants: Analysis 1000, stacking 9000 (§6).

`OyParams` defaults the record does not override: ν₀ 20, min_vote 10, max_iter 40, max_iter_warm 40, half_cap 64,
clip_t 3.5, k_cap 9, gain fallbacks 16 000 (calibrated) / 1.0 (raw), max_stars 9000 (seeds under `first`,
voters under `--cap-rule voters`), grow 3.0, sky_len 0, sky_scat 1.3, fit_bound 0.5, win_cap 0, grow_snr1 0,
grow_faint 0, faint_snr 0; β_lo 1.5 (`e8b` default).
`tol` (1e-6) is not in this list and is not a const of the port: the record's path never reads it (the probe reads `tol` only in its
Oy0 convergence rule), so the port keeps `MAX_ITER` alone (controller, 2026-12-13, Task 5 review finding 4).
