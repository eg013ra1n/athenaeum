# One yardstick for star measurement: a design from published methods

Research R3 for starloom issues #4 and #5, 2026-12-07. Research and design only: no code was written, nothing was built
or run. The handoff is `.superpowers/sdd/2026-12-06-starloom-issues-4-5/task-R3-handoff-r1.md`; the owner's rulings of
2026-12-07 in it are binding and are not re-argued here. It builds on OA, D1, W1, P1 r2/r3, REF, CMP and CMP2 (same
folder) and on `2026-12-07-star-width-model-of-record.md` (R2), whose model this design replaces.

How to read it: a number with a file name is a measurement of this job. *estimate* and *inferred* mark my own reasoning,
which nothing has measured yet. Code facts were read on rustafits `main` 456fa4d and the starloom working tree 2d2823d
(two read-only mapping passes plus spot checks; not every line was read by me). PixInsight, Siril and ASTAP appear as
comparisons; their methods are described, no code is reproduced.

## Decisions

| # | Question | Decision | Status |
| ---- | ---- | ---- | ---- |
| A | Detection | ONE fixed-kernel matched filter (today's pass 1: 3 px Gaussian on the 3×3-median plane, threshold on the filter response, the neighbour rule). The width reads, the field width, pass 2 and the knot tests are deleted. | Design; recall on 14–25 px stars to be measured |
| B | Window | Per star, from its own half-flux radius read on its growth curve; half-size 2.75 × that scale, 5 to 64 px. No peak pixel, no frame width. | Design; window-invariance test decides the factor |
| C | Profile | Expected winner: elliptical Moffat with β FREE per star, pixel-integrated, noise-weighted, residuals clipped inside the fit. Not decided blind: experiment C1–C3 below. | Experiment |
| C | Frame figure | Median of √(FWHM major × FWHM minor) over the voting stars; under 10 voting stars the frame is "not measured". | Design; trimmed means run as arms |
| D | Selection | Yes/no only: seed tests before the fit, fit-outcome tests after it, an integrated-SNR gate for voting. No clump, no population-relative test. | Design |
| E | OSC | Detection on the G1+G2 sum (real samples), the fit on the native mosaic's green sites only, as `green.rs` does today; coordinates are native pixels. One list per frame. | Design; mostly reuse |
| F | Consumers | Analysis, Measure, registration (mono and OSC), LN and the zero point read the one list. Five conflicts named, each with a minimal resolution. | Owner questions |
| G | Cost | 1 fit per star instead of 2 (+64); pass 2 goes. *Estimate*: within B6 at ≥ 3 px, at risk on dense undersampled frames. | Measured first (phase P0) |
| H | Versions | `MEASURE_VERSION` 9, `ZP_VERSION` 4, `LN_MODEL_VERSION` 6, `MEASURE_STAGE_VERSION` 2, `FITS_ARTIFACT_VERSION` 4; `ALIGN_VERSION` 2 covers #4 and this. | Design |

## A. Detection without a field width

**What must go.** Today `seeds::detect_on` runs pass 1, then reads a half-maximum width per candidate starting at the
brightest RAW pixel within ±2 px (`halfmax_read`), gates the reads at peak SNR ≥ 10, takes their half-sample mode
clamped to [1.5, 24] px as the field width F, runs pass 2 with a kernel of width F, and judges knots against F and its
envelope. D1 showed the failure: about 1 600 single-pixel outliers per Mpx sit on soft stars' peaks, the peak gate
selects exactly those stars, and the mode takes their narrow reads.

**The three options weighed.**

| Option | Source | For | Against |
| ---- | ---- | ---- | ---- |
| Multi-scale, à trous wavelets | Starck & Murtagh 1994; Bijaoui & Rué 1995 | No kernel assumption; a scale per object for free; constant cost per scale | A coarse scale seeds nebula. Measured out twice here: M2a dropped the pyramid ("nebula wins wide rungs"), M3's bank read `neb3` 20.7 px of 3.0. A lone bright pixel is still significant at scale 2 (*estimate*: 11 % of its height leaks there), so it does not replace a neighbour rule. |
| Scale-normalised LoG | Lindeberg 1998 | The textbook per-blob scale | It is R2's ladder under its own name, which the ruling removed. Gaussian kernels grow with scale: *estimate* 5–8 × the cost of one pass on 26 Mpx. Same nebula behaviour. |
| Fixed smoothing, then each star's own size | Stetson 1987 (one matched kernel); Siril's design (OA §Siril 2) | One pass; a single pixel is diluted by the kernel; Siril reads all 10 failing B7 frames within 2 % of ref2 this way (CMP) | Not matched to very soft stars: recall falls with width |

**Chosen: the fixed kernel, which is today's pass 1 unchanged.** Reasons:

1. It is already truth-tested on the corpus and the lab, and it is where today's seeds come from.
2. The threshold is on the filter response, an integrated quantity. A lone pixel of height h answers with
   h / (2√π·σ_k) = h / 4.5 at a 3 px kernel (*estimate* from the kernel norm): a 7 σ outlier gives 1.5 σ against K = 6.
   On sensor planes the 3×3 median removes it before the filter, and `has_neighbours` (two cross-neighbours above
   0.15 of the peak) refuses the bright ones.
3. An outlier on a star cannot promote that star: the seed is found on the median plane and nothing reads the raw peak.
4. Recall on soft stars is enough where it was measured: on the failing frames pass 1 held about 570 (O _0049), 117
   (S _0016) and 50 (H _0110) real stars (D1 Q1), against 183 / 53 / 32 stars in PixInsight and 417 / 67 / 28 in Siril.

The known limit: the filter loses SNR as 2ab/(a²+b²) for kernel a and star b (Gaussian widths; *estimate*): 0.69 at
1.2 px, 0.60 at 9 px, 0.32 at 18 px, 0.24 at 25 px. Pass 2 recovered that loss today; without it, frames of 14–25 px
stars keep fewer stars. Real 14–18 px frames pass pass 1 now (m101 defocus, M82/M51 Hα), so this is a count question,
judged in phase P2 on M2b's wide scenes (F 14/18/22) and those frames. If it fails a bar, the one alternative arm is a
second FIXED octave run unconditionally (the same kernel on 4×4 sums), judged on nebula first; it is not a retry and
not part of the base design.

**Kept:** the 128 px background mesh and its noise map (Bertin & Arnouts 1996), the MRS noise, the saturation plane,
`sort_and_merge`. On mixed planes (masters, warped frames) there is no median, as today.

## B. The per-star window

The window may depend only on the star's own pixels, and never on its peak pixel (D1) or on a frame width (ruling 1).

1. **Sky edge.** On the star's stamp of the 3×3-median plane, ring means are read outward from the seed (the growth
   curve; Stetson 1990, Howell 1989). The edge r_e is the first radius where the ring mean stays within 1 σ of the
   outer level for two rings, or half the distance to the nearest brighter seed, or 64 px.
2. **Scale.** s = the half-flux radius inside r_e. It is a flux quantity: one outlier moves it by its share of the
   star's flux, not by its height.
3. **Window.** Half-size h = clamp(⌈2.75 · 2s⌉, 5, 64) px, clipped at the border. 2.75 is ref2's stamp factor, the
   only one calibrated on truth (REF). Siril uses about 1.6 FWHM with a 5 px floor, production 1.5–6 F by growth.
4. **Start values.** Centre = seed; FWHM = 2s; axis ratio and angle from the stamp's second moments (`start_shape`
   stays); β = 3 (`BETA_START`). The background is a free constant.

The scale is a start and a size. It is never pooled, reported or compared with anything. The acceptance test is
**window invariance**: a star's fitted FWHM must not move by more than a stated amount when h is scaled 0.7× to 1.5×.
W1's wide reads on Horse C11 looked like a window effect; CMP2 shows they were not (section C), but the test stays,
because P1 r3 inferred a 1–2 % narrow bias from a 2.4 F region on β 2 stars.

A window that turns out smaller than 2 × the fitted FWHM is a refusal (`RegionTooSmall`), never a refit. Refusing the
widest stars biases the median low (D1 Q3 is that failure), so the share of such refusals among voting stars is
reported per frame and held under 2 % by the choice of the factor.

## C. The profile and the frame statistic

### What is known

| Fact | Source |
| ---- | ---- |
| ref2 (free β per star, pixel-integrated, outlier cleaning, clipping inside the fit) is within 1.2 % of truth on 24 cells × 3 seeds with 1 600 outliers/Mpx, peak SNR 25–400. Cleaning alone missed (−3.2 %); the clipping carries the robustness. | REF, `pref-synth.txt` |
| On a non-Moffat star (Gaussian core + 7 % halo) the same fit reads 2–4 % under the core width and 5.5–7.5 % under the true half maximum. | REF |
| A single star's free β reads high as SNR falls: true 3 → 3.14 (SNR ≥ 40), 3.40 (20–40), 3.86 (10–20). The width follows β at about 0.9 % per 10 %. | P1 r3 |
| Fits under SNR 10 read 1–3 % narrow on synthetic truth and 10 % narrow on H _0110; fits at SNR ≥ 20 read within −1.5 / +2 %. | P1 r2 |
| A frame β from 64 stars is wrong by up to ±25 % and re-shapes every fit: stuck at 1.5 on OSC R/B planes (production reads narrow), run to 50–98 in the R2 model (reads wide by up to 35 %). | P1 r3, W1, `progress.md` |
| Horse C11, L 2024-09-08: PixInsight Moffat 4, Siril free β and ref2 read 8.1–8.5 px; production 6 % under PixInsight, the R2 model 15 % over. Both Gaussian runs land on the R2 model. ref2's own β there is 3.6–5.3. On the other 94 planes everything agrees within 1 %. | CMP2 |
| Gaussian reads about 5–9 % above Moffat on the same stars (medians 7.4–7.9 %). | CMP, CMP2 |

Reading: the 20 % spread on real frames is the profile family, not nebula and not the window. A β shared by a frame is
the mechanism that moved every fit at once in both failing systems. A β per star cannot do that: its error is noise
per star and the median averages it.

### The fit (expected winner)

- **Model.** Elliptical Moffat (Moffat 1969), parameters: background, amplitude, centre, FWHM major, FWHM minor, angle,
  β. The width parameter is the FWHM itself (FWHM = 2α√(2^{1/β} − 1)), so the β–width correlation acts on a
  parameter that is nearly orthogonal to β (Trujillo et al. 2001 for the family).
- **Pixel integration.** The model is the mean over k × k sub-samples of each pixel (`Sampling::Integrated` exists),
  k from the star's own start scale; the effective PSF is what a pixel holds (Anderson & King 2000; Lauer 1999). A
  point-sampled fit reads an undersampled star wide (*estimate*: +5.6 % at 2 px, +1.4 % at 4 px).
- **Weights.** σ_i² = sky variance + model/gain (Howell 1989). Today the fit is unweighted.
- **Clipping inside the fit.** After convergence, pixels with |residual| > 3.5 σ_i are dropped and the fit restarts
  from its solution, at most 3 times (iteratively reweighted least squares with a hard cut: Holland & Welsch 1977;
  ref2 measured the 3.5 and the 3). This is ONE fit of one star: the clip changes which pixels count.
- **Bounds.** β in [1.5, 10], FWHM in [0.8, 64] px. Siril bounds β at 1.5–10, PixInsight at 1–4 or a fixed set.
- **Solver.** The existing Levenberg–Marquardt (Marquardt 1963) with its analytic Jacobian and `fit_moffat_2d_bounded`.

### The statistic

Frame FWHM = the MEDIAN of √(major × minor) over the voting stars; eccentricity and β are medians over the same
stars. Voting = accepted, unsaturated, integrated SNR ν ≥ ν₀ (expected 20: PSFEx `SAMPLE_MINSN`, Pan-STARRS; LSST uses
50). Fewer than N_min = 10 voting stars: no figure, with the reason. There is no fallback to a lower ν: it would
change the bias regime from frame to frame inside one group. A median needs no clump: it holds to just under half of
its sample, and section D keeps contaminants far below that. Trimmed means (15 %, 25 %, Siril's) are arms.

### The decision experiment (not decided blind)

| Arm | Profile | Why it runs |
| ---- | ---- | ---- |
| P-free (expected) | β free, clamped at the bounds and kept, flagged | ref2's method; no shared β |
| P-free-reject | as above, a fit at a β bound is refused | Siril refuses β < 1.5; refusal may bias the median |
| P-4 | β fixed at 4 for every star of every frame | PixInsight's default; no degeneracy; *estimate* +7–9 % on β 2 stars |
| P-set | best of β 2.5, 4, 6, 10 and Gaussian by residual | PixInsight "Auto"; 5 fits per star, reference only |
| P-gauss | Gaussian | reference only (+7–9 %) |

Crossed with ν₀ ∈ {10, 20, 40}, the statistic ∈ {median, trimmed 15 %, trimmed 25 %} and the window factor ∈ {2,
2.75, 3.5}, evaluated offline on one dump of fits per arm.

- **C1, synthetic truth (the referee).** B1's scenes (β 2 / 3 / 4.5, dawn, broad, sparse, sweeps, P6; 10 seeds), ref2's
  24 cells with outliers, ref2's Gaussian-plus-halo scenes, lab v2 (444). Bar: B1 as written (±5 %, contaminants
  ≤ 2 %, P6 right or "not measured").
- **C2, a model-free check on real frames.** For each frame an oversampled empirical PSF is built from its bright,
  isolated, unsaturated stars (Anderson & King 2000), and its half-maximum width is read directly, with no profile
  family. Each arm's fitted model is put through the same pixel convolution and compared. Frames: Horse C11 L
  2024-09-08 (10), G _0004, CMP2's 6 normal planes, the B7 frames with enough stars, Markarian's green sites. This is
  the only test that can say which family is right at high β, where PixInsight, Siril and ref2 share one family.
- **C3, comparisons.** PixInsight, Siril and ref2 columns from CMP / CMP2 beside each arm. Reported, never judged.

Expected winner: P-free, median, ν₀ 20, factor 2.75. Reasons: the only arm whose bias is measured (≤ 1.2 %); P-4 should
fail B1 on β 2 scenes; P-set costs five fits and is discretised P-free. What could overturn it: β is not identifiable
on stars under about 2 px (W1's β 50–98 was on such planes), so P-free may scatter there and P-4 may win the
undersampled cells. If the winners differ by sampling, that is an owner question, not a silent switch.

## D. Selection filters, yes/no only

| Stage | Filter | Rule (each uses the star's own pixels or its own fit) | Source |
| ---- | ---- | ---- | ---- |
| Seed | Hot pixel | `has_neighbours`: two cross-neighbours above min(K σ, 0.15 × peak) | the narrowest admissible star, pixel-integrated; Siril's and PixInsight's pixel-count rules |
| Seed | Border, duplicate | window inside the frame; seeds within 1 px merged | — |
| Pixels | Saturation | pixels at the clip level are left out of the fit; the star is flagged, kept for registration, out of the statistic and the flux sums | Siril (OA) |
| Fit | No star | not converged; amplitude ≤ 0; FWHM minor < 0.8 px (`NarrowerThanPixel`: what a hot pixel or a cosmic ray fits to) | today's rule |
| Fit | Placement | centre left the half-maximum ellipse of the seed, or sits at the window rim; `RegionTooSmall` | today's rules; PixInsight |
| Fit | Quality | reduced χ² with a 3 % model-error floor above a limit; more than max(2, 5 %) of core pixels clipped | PSFEx clips on √χ²; ref2 |
| Fit | Sky not flat | outer-ring residual: slope × size or scatter above 1.5 / 1.3 σ | ref2's rule (REF) |
| Fit | Blend | another seed inside the fit's own half-maximum ellipse | R-PC-10, with the fit's own width in place of 0.5 F |
| Fit | Line | axis ratio under 0.3 | cosmic-ray tracks; Siril uses 0.5 |
| Vote | Faint | ν < ν₀ does not vote; the star stays in the list | noise bias (Refregier et al. 2012; P1 r2) |

Elongated stars vote: a trailed frame must show its eccentricity. The plane verdicts `Trailed` and `Defocused` stay.

**D1's contaminants, without a clump.** (1) Bare outliers, 40 000 per frame: never seeds (median plane, response
threshold, neighbour rule). (2) Soft stars with an outlier on the peak, 40 % of the old pool: they are stars; the
outlier is clipped inside the fit, and the gate is on ν from the fit, which an outlier cannot raise. (3) Multi-pixel
specks that seed: `NarrowerThanPixel`, quality or ν. (4) Faint narrow-reading fits: the ν₀ gate. Nothing is compared
with a frame width, so a wrong width can no longer mark every real star extended.

**Nebula knots and galaxies.** The knot tests go with F. What replaces them is weaker and is the main open risk: a
knot is not a Moffat (quality), sits on sloped sky (flat-sky) and tends to the low β bound. B4 (M42, LDN 1272, Horse
C11, `neb3`, Bubble) is the judge; CMP2 found 7–9 % of a nebula frame's stars on raised sky in every program, with no
effect on the figure.

## E. OSC on the green sites

**Today (`green.rs`, Analysis only).** Detection runs on the half-resolution G1 + G2 sum of each 2×2 cell: real
samples, white noise, no interpolation. Seeds map back by x → 2x + 0.5. The fit runs on the native mosaic with a
checkerboard mask, so the model is evaluated only at real green pixels, in native coordinates. Sky and noise come
from one green phase. The stacking path does none of this: it debayers (VNG) and measures R, G and B as three planes.

**Design.** Keep that structure and make it the one OSC path:

1. Detection on the G1 + G2 sum with the fixed kernel (3 px there is 6 native px; section A's limits apply at half
   scale). The field-width doubling and the handed knot flags go.
2. Window and scale (section B) from the green pixels of the native stamp.
3. The one fit on green sites only, pixel-integrated. Each green sample is a 1 × 1 px integral at a known position;
   the fit does not care that the lattice is a quincunx (Anderson & King 2000 fit samples at arbitrary pixel phases).
   Today's green fit is point-sampled, the weak point at 1.3–2 px.
4. Coordinates: the fitted centre is already in native mosaic pixels, which are the debayered image's pixels. The
   registration of an OSC frame reads these positions directly.
5. Flux: a green-site sum is scaled by the star's own model, all sites over green sites (`CFA_APERTURE_VERSION` 2).

**Limits.** The green lattice has pitch √2 px: a 1.4 px star is one pitch wide, and a star centred on a red or blue
site has no sample at its peak. β is unlikely to be identifiable there (section C). Truth: the lab `osc`, `osc_pairs`,
`under` and `f1.2` families re-rendered as mosaics. Real data has no truth; Markarian and the singles are compared with
Siril's CFA findstar (which interpolates the non-green sites) and with the model-free check on green samples.

**Reuse.** `green_sum`, `green_phase`, `green_mask`, `native_seed`, the phase-matched growth: all stay. New: the
mosaic reaches starloom's Measure before debayering.

## F. Each consumer's migration

| Consumer | Today | Under one yardstick |
| ---- | ---- | ---- |
| Analysis (`FrameSummary`) | `Mode::Budget` 500, Moffat 4, yet a free-β verdict fit per candidate; `median_fwhm` is a residual-weighted MEAN | Same list; true medians over voting stars; `median_beta` always present; "not measured" under 10 |
| starloom Measure | mono: `measure_plane`; OSC: three debayered planes, group β in two passes (`.athm`), `Mode::All` | One list per frame (OSC: green sites on the calibrated mosaic); no β pass, no `.athm`; `.athf` gains ν and the clip count |
| PSF signal weight, common set (R-OSP-18) | Σ `signal` and `signal/area`; common set per plane, isolation 6 × plane FWHM | Same formula on the one list; ONE set per OSC frame (ruling 3); the noise term stays per channel |
| Registration | mono reuses the fits (C-6); OSC and fallback run `detect_fast_data` on luminance | Mono and OSC read the list; `detect_stars` and its luminance go; C-6's "OSC keeps luminance detection" is replaced |
| LN by star flux | seeds from `.athf`, refit on the warped plane with `fit_stars_at` at the GROUP β; flux by common aperture 2 F | Seeds from the list; the refit is the same one fit; apertures as today |
| Zero point | plain apertures at forced positions; the position map's stars are fitted twice at `Fixed(pm.beta)` with `pm.field_width` | Apertures unchanged; map stars take their fit from the list |
| Masters, SNR-gain crops | `measure_planes` on 3-plane images | The same one fit; an RGB master has no mosaic |

Derived frame quantities stay legal: the aperture correction c, the ring sky at 10–12 F, HFR and the zero point's
aperture radius use the frame figure AFTER the fits. They re-shape no fit and return nothing to the list.

**Conflicts, with the minimal resolution (each an owner question, Q1–Q5):**

1. **Zero point.** The forced list is chosen before any pixel is read, so a faint list star is not in the star list
   and cannot carry a profile. It does not need one: its flux is a plain aperture. Only the position map fits stars.
   Resolution: a map star matched to a list star uses that fit; an unmatched one is fitted once by the same routine
   at its catalogue position. No frame β, no field width. `ZP_VERSION` 4. (Q1)
2. **Dense frames and `Mode::All`** (owner, 2026-10-17: stacking fits every seed). If phase P0 shows more than +10 %,
   the only lever that keeps one profile is a cap on fits, stratified over the frame (`budget.rs`), a yes/no choice
   made before the fit. (Q2)
3. **Images without a mosaic**: an RGB master, an externally debayered file. Resolution: the G plane with the same
   fit, as Analysis does now. LN's per-channel fluxes use the list's positions and apertures on each plane. (Q3)
4. **User options that are a second yardstick**: the PSF model setting (Auto / Moffat 4 / Moffat β), Measure's seed
   sources (Peak, Full, Structure), `fitStars`. Resolution: removed. (Q4)
5. **The bars' referee.** B2 and B4 judge against "the reference program", and ruling 4 says a program is never the
   referee. With a 20 % profile spread this matters. Resolution: experiment C2's model-free width. (Q5)

Outside the ruling's list and left alone: plate solving's own detector inside `solvemyastro`.

## G. Cost

| Item | Today | New |
| ---- | ---- | ---- |
| Filter passes | pass 1 + pass 2 at F (super-pixels from 6 px) + knot metrics at F and 2F | pass 1 |
| Per-candidate reads | half-maximum read in a 31 px box, for every candidate | growth curve to the sky edge |
| Fits per star | 2: a free-β point fit (verdict) + a fixed-β fit; 64 stars a third, integrated | 1, plus at most 3 warm restarts after a clip |
| Fits on a dense frame (cocoon 8 818, ghost 8 850 stars) | about 17 700 | about 8 850 |
| Per-pixel work | point-sampled, unweighted | integrated near the core, weighted |

Measured anchors: production takes 507–664 ms per plane on these frames (W1); R2's pilot (about 1 000 self-sized fits
plus ladder reads) took 13–20 ms. *Estimate*: fits are near a fifth of today's wall time. One integrated free-β fit
should cost 1–2 × today's two point fits from 3 px up (k ≤ 3, applied within 1.5 FWHM of the centre), and 2–4 × on
undersampled frames (k 5–9). Detection gets cheaper. Net *estimate*: −5 to +10 % on dense frames at ≥ 3 px; up to
+25 % on dense undersampled OSC frames, which is over B6. So cost is phase P0, measured before any accuracy work, on
B6's frames. Levers in order: sub-sample only the core; the clip restarts warm; a fit cap (Q2).

## H. Versions and releases

| Where | Change |
| ---- | ---- |
| rustafits (PR, then a release; R-OSP-19) | `MEASURE_VERSION` 8 → 9, one bump for the plan. `CFA_APERTURE_VERSION` kept unless the green growth changes. The public `FieldWidth`, `frame_beta`, `BetaSource`, `PsfModel` options and `MeasureOptions::{field_width, detect_width_hint, given_extended}` are removed: a breaking release. |
| starloom (one release with #4) | `MEASURE_STAGE_VERSION` 1 → 2, `FITS_ARTIFACT_VERSION` 3 → 4, `PASS1_ARTIFACT_VERSION` retired, `LN_MODEL_VERSION` 5 → 6, `SNR_GAIN_VERSION` 2 → 3. `ALIGN_VERSION` 2 is #4's and is unreleased, so it covers this change too. Stage goldens re-pinned. |
| Athenaeum | pointer bumps; `tests/starloom_versions.rs` re-pinned (it pins `ALIGN_VERSION` 1 against a working tree at 2 today); `ZP_VERSION` 3 → 4; `AnalysisConfig::config_hash` moves with `MEASURE_VERSION`. |

What re-runs for users, once: every Analysis row (and with it every zero point; transparency reads only rows at the
current `MEASURE_VERSION`), and every stacking set from Measure on: registration, LN, weights, integration. The hub's
`transparency_loss` gate reads values made by two yardsticks while members update: a note for the release plan.

## I. Reuse audit

**Stays:** `background.rs` mesh and noise map; `domain` noise and sky; `median3` and its SIMD kernels; `run_pass`
(pass 1), `has_neighbours`, `sort_and_merge`; the saturation plane and plateau test; the LM solver, its Jacobian,
`fit_moffat_2d_bounded`, `Sampling::Integrated`; `start_shape`, `is_donut`, `placement`, `dedupe`, `refuse_blends`
(own width); `robust.rs` (median, `rcr`, `winsorize`); `photometry` (`star_snr`, `hfr`, `ring_skies`,
`aperture_correction`, `model_flux_in_fwtm`); `budget.rs`; `trail.rs`; the plane verdicts; all of `green.rs`'s
helpers; starloom's `common_set`, `psf_signal`, `align`.

**New:** per-pixel weights in `PixelSample`; the clip-and-restart loop; the FWHM parametrisation; the growth-curve
window; the filters of section D; the median statistic; the mosaic path into starloom's Measure.

**Deleted:** `halfmax_read`, `own_halfmax_read`, `readable_widths`, `half_sample_mode`, `FieldWidth`, `WidthEnvelope`,
`at_floor`, the width hint; pass 2 and its super-pixel grid; `knot_metrics` / `knot_bounds` / `knot_verdict` and the
`EXTENDED` flag; `beta.rs` (`verdict_beta`, `sample_fits`, `plane_beta`) and the group β; the verdict pass's separate
fit; `width_start`; `frame_shape`'s residual weights; `population.rs`; the cross-plane flags and sibling seeds on
subs; `list.rs`'s β and width inputs; starloom's `detect_stars`, the luminance plane and the Peak / Full / Structure
seed sources; the two-pass Measure; the whole `diag/model-of-record` branch.

**Copy ledger.** No line comes from another program. ref2 (`~/.athenaeum-acc/bubble/ref/ref2.py`) is our own
prototype; its rules are rewritten in Rust from its header. Taken as METHODS only: per-star free β and a window from
the star's own size (Siril, PixInsight); saturated stars kept for alignment, green sites for a mosaic, one list for
every consumer (Siril). Each numeric rule above cites a paper or one of this job's measurements.

## J. The prototype and experiment plan

Probe code on a rustafits diag branch behind a feature, as M1–W1 were; nothing in production paths until the owner
sees the bars.

| Phase | What | Data | Bars |
| ---- | ---- | ---- | ---- |
| P0 | The one path end to end; cost first | cocoon, ghost, m42, m101, 3 reporter frames, 2 Markarian frames | B6, median of 3 |
| P1 | Experiment C1 (arms × ν₀ × statistic × window) and window invariance | B1 scenes × 10 seeds, ref2's cells, halo scenes | B1 |
| P2 | Experiment C2, the model-free width | C11 (17 planes), B7 frames, Markarian green | reported; Q5 |
| P3 | The winner, wide | lab v2 (444), corpus (145), Horse C11 (106), reporter's frames (B7 list), M42, LDN 1272, `neb3`, wide scenes | B2, B3, B4, B7 with the tie amendment |
| P4 | OSC green sites | lab OSC families as mosaics (truth); Markarian (33) and the singles against Siril's CFA findstar; registration residuals from the green list against today's on one Markarian group | B3 on the families; the rest reported |
| P5 | Consumers at master level | one mono narrowband group (the reporter's SII), Horse C11, Markarian | B5 |

Stop rules: P0 over B6 with every lever used stops for Q2. P1 without an arm inside B1 stops for the owner. A phase is
judged on its bars as written; only the owner changes a bar.

Memory rules on this 16 GB Mac: one heavy process at a time, each under `memrun.sh` with a limit; no background jobs
and no polling; PixInsight and Siril are not run again (CMP and CMP2 hold their columns), and never beside a probe;
job data under `~/.athenaeum-acc/` with a `REGISTRY.tsv` row; a fresh agent per phase.

## Owner questions

1. **Zero point.** Map stars take their fit from the star list, an unmatched one is fitted once at its catalogue
   position by the same routine, and the forced apertures stay. Agreed?
2. **Fit cap.** If the one fit costs more than +10 % on dense frames, may stacking Measure fit a stratified cap of
   stars (for example 3 000) in place of every seed? This reverses the 2026-10-17 "All" decision.
3. **No mosaic.** An RGB master and an externally debayered file are measured on their G plane with the same fit.
   Agreed?
4. **Settings.** The PSF model choice, the alternative seed sources and `fitStars` are removed. Agreed?
5. **Referee on real frames.** B2 and B4 name the reference program. May the model-free width of experiment C2 be the
   referee there, with the programs beside it?
6. **If the winner differs by sampling** (free β above about 2 px, fixed β below): is one profile with a rule on the
   star's own size still "one yardstick", or must one arm win everywhere?

## References

Checked on Crossref (api.crossref.org) on 2026-12-07 in this pass or in R2 (`2026-12-07-star-width-model-of-record.md`
§11, which lists how far each was read). In this pass I re-read none of the papers; they are cited for the method
named beside them.

- Anderson, J., & King, I. R. (2000). Toward High-Precision Astrometry with WFPC2. I. Deriving an Accurate Point-Spread
  Function. *Publications of the Astronomical Society of the Pacific*, 112, 1360. doi:10.1086/316632
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement
  Series*, 117, 393. doi:10.1051/aas:1996164
- Bijaoui, A., & Rué, F. (1995). A multiscale vision model adapted to the astronomical images. *Signal Processing*, 46,
  345. doi:10.1016/0165-1684(95)00093-4
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., et al. (2018). The Hyper Suprime-Cam software pipeline.
  *Publications of the Astronomical Society of Japan*, 70, S5. doi:10.1093/pasj/psx080
- Holland, P. W., & Welsch, R. E. (1977). Robust regression using iteratively reweighted least-squares.
  *Communications in Statistics - Theory and Methods*, 6, 813. doi:10.1080/03610927708827533
- Howell, S. B. (1989). Two-dimensional aperture photometry: signal-to-noise ratio of point-source observations and
  optimal data-extraction techniques. *Publications of the Astronomical Society of the Pacific*, 101, 616.
  doi:10.1086/132477
- Lauer, T. R. (1999). The Photometry of Undersampled Point-Spread Functions. *Publications of the Astronomical Society
  of the Pacific*, 111, 1434. doi:10.1086/316460
- Lindeberg, T. (1998). Feature Detection with Automatic Scale Selection. *International Journal of Computer Vision*,
  30, 79. doi:10.1023/A:1008045108935
- Magnier, E. A., Sweeney, W. E., Chambers, K. C., Flewelling, H. A., et al. (2020). Pan-STARRS Pixel Analysis: Source
  Detection and Characterization. *The Astrophysical Journal Supplement Series*, 251, 5. doi:10.3847/1538-4365/abb82c
- Marquardt, D. W. (1963). An Algorithm for Least-Squares Estimation of Nonlinear Parameters. *Journal of the Society
  for Industrial and Applied Mathematics*, 11, 431. doi:10.1137/0111030
- Refregier, A., Kacprzak, T., Amara, A., Bridle, S., & Rowe, B. (2012). Noise bias in weak lensing shape measurements.
  *Monthly Notices of the Royal Astronomical Society*, 425, 1951. doi:10.1111/j.1365-2966.2012.21483.x
- Stetson, P. B. (1987). DAOPHOT: A computer program for crowded-field stellar photometry. *Publications of the
  Astronomical Society of the Pacific*, 99, 191. doi:10.1086/131977
- Stetson, P. B. (1990). On the growth-curve method for calibrating stellar photometry with CCDs. *Publications of the
  Astronomical Society of the Pacific*, 102, 932. doi:10.1086/132719
- Trujillo, I., Aguerri, J. A. L., Cepa, J., & Gutiérrez, C. M. (2001). The effects of seeing on Sérsic profiles - II.
  The Moffat PSF. *Monthly Notices of the Royal Astronomical Society*, 328, 977. doi:10.1046/j.1365-8711.2001.04937.x

No DOI, so not checked on Crossref; given from memory and to be verified before the spec cites them:

- Moffat, A. F. J. (1969). A Theoretical Investigation of Focal Stellar Images in the Photographic Emulsion and
  Application to Photographic Photometry. *Astronomy and Astrophysics*, 3, 455.
- Starck, J.-L., & Murtagh, F. (1994). Image restoration with noise suppression using the wavelet transform.
  *Astronomy and Astrophysics*, 288, 342.
- Bertin, E. (2011). Automated Morphometry with SExtractor and PSFEx. *Astronomical Data Analysis Software and Systems
  XX*, ASP Conference Series 442, 435 (through the PSFEx documentation, as in R2).

Programs, methods only, through this job's OA, CMP and CMP2 reports: PixInsight 1.9.5 (PCL sources and
SubframeSelector runs), Siril 1.4.4 (sources and `findstar` runs), ASTAP (sources).
