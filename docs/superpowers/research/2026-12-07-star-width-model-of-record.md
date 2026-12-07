# The star-width model of record: latest Siril, the published methods, and one design

Research R2 for starloom issue #5, 2026-12-07. Research and a design proposal only: no code was changed. The handoff is
`.superpowers/sdd/2026-12-06-starloom-issues-4-5/task-R2-handoff-r1.md`. It builds on D1, R1
(`2026-12-07-soft-star-field-width.md`), the Fable review V1 and the measured arms M1 to M3 (`progress.md`, `m*-*.txt` in
the same folder), and does not repeat them.

Sources read in this pass:

- Siril, through `git show` only (the checkout was not touched): `origin/master` 53828abe6 (2026-11-27, the 1.5.0
  development line), tag `1.4.5` (2026-10-26), tags `1.2.0` and `1.4.0`, and the checked-out tree 2a724774d (2026-10-11).
  Files: `src/algos/star_finder.c`, `src/algos/PSF.c`, `src/algos/quantize.c`, `src/algos/statistics.c`,
  `src/registration/global.c`, `src/registration/registration.{c,h}`, `src/stacking/median_and_mean.c`,
  `src/core/settings.c`, `src/core/siril.h`, `ChangeLog`.
- Siril's documentation (siril.readthedocs.io): Dynamic PSF, Stacking, Registration.
- PixInsight PCL (local): `PSFSignalEstimator.cpp`, `PSFEstimator.cpp` (the rest is in R1 and V1).
- LSST `meas_algorithms` `objectSizeStarSelector.py` (GitHub, `main`).
- Papers, each DOI checked on Crossref on 2026-12-07 (§11), read through arXiv where the text was needed.
- rustafits `main` 456fa4d (`star_measure/seeds.rs`, `fit.rs`, `frame.rs`), starloom `stacking/weights.rs`,
  `stacking/common_set.rs`, `docs/stacking/README.md`.

Code was read to learn each method; nothing here reproduces it. *inferred* marks my own reasoning. Everything else is
what the named source says, or a number from this job's own measurement files.

## 1. Summary

1. Siril's star finder has not changed in method since 1.2: one fixed 2 px Gaussian smoothing, local maxima above
   median + 5σ, a block of raw pixels above the same level, a per-candidate width from the second-derivative zero
   crossing, a per-candidate box, a free Levenberg–Marquardt fit, and rejection relative to the candidate's own guess.
   There is no field width anywhere in it.
2. What is new in Siril (4f707b5ae, 2026-11-05, for 1.5.0) is the frame weight: PSF Signal Weight and PSF SNR are built
   from ratios over stars MATCHED with the reference frame, a frame with fewer than 10 matched pairs gets weight 0, and
   the old wFWHM weight became 1/wFWHM². Contaminants never enter because they do not match.
3. Every survey pipeline breaks the "stars need a PSF, the PSF needs stars" loop the same way: sizes come from each
   object's own integrated signal, only high-SNR objects vote (20 to 50σ on integrated flux), the stars are the tight
   ridge at one size across all fluxes, and when the ridge has no support the frame fails closed.
4. Every survey pipeline also assumes well-sampled stars, and uses an absolute size floor to drop cosmic rays and hot
   pixels (LSST width ≥ 0.9 px, PSFEx FWHM ≥ 2 px, Pan-STARRS minor moment ≥ 0.8 px²). None of that carries over to
   stars of 1.3 to 2 px. Only Siril and PixInsight treat that case, with pixel-count rules.
5. No reference weights a frame's width by inverse fit residual, and none reads a width from one brightest pixel (R1).
6. M3's own hint curve holds a fact that was not drawn out: on undersampled OSC planes production's frame FWHM depends
   on the field width it was given, and stops depending on it once that width is about 2.5 px or more (1.26 → 1.62,
   then flat). At the 1.5 px floor the fits are limited by the field width, not by the stars.
7. The proposed model of record is "the locus of self-sized fits": a stratified pilot sample of pass-1 candidates is
   fitted with regions sized from each candidate's own integrated scale, the field width is the supported ridge of
   those fits in the size–flux plane, and the frame figure is the median over selected stars that are also in the
   frame-common set.
8. It replaces the half-maximum pool (PA-17 / A2), the read-error envelope law (A2b), the residual-weighted frame mean,
   and the hint rescue's 0.715 rule. Route E and the 6a rule stay.
9. It reuses two things M1 to M3 built and measured (the per-candidate scale and the SHARP screen), but never as a
   trigger and never as the field width. That is the part of the B→F arm that failed on real data.
10. The reporter's regime as modelled (P6: every star below 3.5σ per pixel) is one that Siril, HSC and Pan-STARRS would
    all refuse to measure. A model of record must be able to say "not measured" there.
11. Top risks: self-sized fits on nebula and halo frames (Horse C11 G 0003 read 14 px when given a 15.7 px hint), the
    support threshold on sparse fields, and the cost of the pilot fits.
12. Verdict: build the pilot-locus model as probe code and judge it on the 943 planes and the fixed bars before any
    production change. Two bars (Q1, Q5) are worded for a rescue and need the owner's restatement for a replacement.

## 2. Siril, latest

### 2.1 Which code is the latest

| Ref | Date | `star_finder.c` | `PSF.c` | Note |
| ---- | ---- | ---- | ---- | ---- |
| `1.2.0` | 2023-09-14 | 1380 lines | 940 | |
| `1.4.0` | 2025-12-03 | 1521 | 1121 | |
| `1.4.5` | 2026-10-26 | 1521 | 1121 | differs from 1.4.0 by 2 lines in each file |
| checkout 2a724774d | 2026-10-11 | 1519 | 1240 | master, before the weight feature |
| `origin/master` 53828abe6 | 2026-11-27 | 1599 | 1249 | 1.5.0 development |

Between `1.4.5` and `origin/master` the detection code of `star_finder.c` changed only in its logging calls and
includes. The 80 added lines are three new functions for the weight feature (`psf_model_flux`, `measure_noise`,
`psf_signal_ratios`). Line numbers below are `origin/master`.

### 2.2 The path, stage by stage

| Stage | What Siril does | Where |
| ---- | ---- | ---- |
| Pre-filter | One Gaussian blur of the whole channel, σ = 2 px (`KERNEL_SIZE`), fixed. The documentation says the size is "arbitrary", chosen to work across conditions, not matched to the image's FWHM. No median filter, no hot-pixel filter. | `star_finder.c` 46, 212; docs Dynamic PSF |
| Background | One number for the frame: the median. No mesh. The documentation says detection is "less efficient" in vignetted corners for that reason. | `star_finder.c` 56–86 (`compute_threshold`), 78 |
| Noise | One number: `bgnoise`, CFITSIO's first-order estimate (per row, the differences of neighbouring pixels, clipped at 5σ three times; the median over rows). | `statistics.c` 326–337; `quantize.c` 37–38, 1201 on |
| Candidates | Pixels of the SMOOTHED plane above median + 5·k·bgnoise (k = "sigma", default 1.0) that are the maximum of a (2r+1)² box, r = "radius", default 5. | 199, 266–307; `settings.c` 73–86; `siril.h` 233 |
| Compactness on raw pixels | Of the 8 raw neighbours, count those ≥ the same threshold. Mono: fewer than 3 is refused. Debayered colour: fewer than 8 is refused (the comment: channels leak into each other). The mean of those neighbours is the candidate's brightness rank. | 310–331 |
| Saturation | If the neighbour mean is over 70 % of (max − background) and the core is flat within 10 %, the plateau's edge is walked and the centre moved to its middle. | 48–49, 344–407 |
| Per-candidate width | Along the row and the column, on the smoothed plane, walk outwards until the second difference changes sign. The crossing gives a width on each of four sides (`srl`, `srr`, `scu`, `scd`); the first difference there × width × √e gives an amplitude. `Sr`, `Sc` are the two-sided means. The smoothing kernel is not removed from the width. | 409–490 |
| Box | Per candidate: R = ⌈√(−2 ln 0.001)·max(Sr, Sc)⌉ = ⌈3.72·S⌉, at least r, at most 200, clipped at the image edge. Adaptive, not fixed. | 47, 50, 273, 492–508 |
| Pre-fit checks | Refused when the two amplitudes differ by more than 2×, when left/right or up/down widths differ by more than 2×, or when the larger amplitude is under 5·k·bgnoise. "Relax" skips all four. | 510–516 |
| Order and count | Candidates sorted by the raw-neighbour mean, brightest first; fitted in rounds until `maxstars` are accepted (2000 for registration). | 613–702; `siril.h` 231 |
| Fit start | The box minus the frame background. Amplitude = the centre pixel (from the peaker; no search). Width = the run of pixels above half that amplitude along the row and the column. If either run is under 3 px that is the start; otherwise the start comes from the moments of the connected region above half amplitude (centroid, widths, angle by SVD). | `PSF.c` 53–75, 104–167, 169 on |
| Fit | Gaussian (7 parameters) or Moffat with free β (8; β starts at 2, bounded above, a "TODO" notes a fixed-β Moffat is not implemented). The model is evaluated at pixel centres, with no pixel integration, and residuals are unweighted. Pixels at or above the saturation level are left out. Levenberg–Marquardt in GSL's trust-region solver; tolerances 1e-3; 20 iterations × "convergence" (1 to 3), ×2 for Moffat, ×3 when pixels are masked. Default profile: Gaussian. | `PSF.c` 39–45, 352 on, 581–712, 638; `settings.c` 81 |
| Rejection after the fit | No FWHM, position or magnitude; colour with FWHM ≤ 1 px; FWHM ≤ 0; roundness fwhm_y/fwhm_x outside [0.5, 1.0]; FWHM > max(Sr, Sc)·2.355·(1 + 0.5·ln(max(Sr, Sc)/2)) (the bound loosens as the guess grows past the kernel); RMSE·k/A > 0.2 unless saturated; A outside [minA, maxA] when set; Moffat β < 1.5. A diverged fit is dropped. "Relax" keeps everything up to and including the RMSE test. A centre-offset test is commented out. | `star_finder.c` 88–132, 574, 652–657 |
| Hot pixels, cosmic rays | No explicit test. They are stopped by the smoothed threshold (a single pixel must hold about 126σ to reach 5σ after a σ = 2 px blur, *inferred* from the kernel's peak 1/(8π)), by the raw-neighbour count, and on colour by FWHM > 1 px. The documentation does not mention hot pixels. | 280, 327, 95; docs |
| Soft or defocused stars | No special path. A star enters if its smoothed peak passes 5σ of the RAW noise and its raw neighbours do. The box follows the inflection width up to 200 px. ChangeLog 1.2.0-beta1: "Fixed star detection for images with very large stars", "Added relaxed mode for star detection for particularly bad images". | 199, 327, 496; `ChangeLog` |
| Frame FWHM | `FWHM_stats`: the plain mean of fwhm_x (and fwhm_y, B) over the non-saturated stars. `filtered_FWHM_average`: the 15 % trimmed mean of fwhm_x. | 832–866, 868–882 |
| Registration statistics | Per frame: `fwhm` = that mean; `roundness` = FWHMy/FWHMx; `weighted_fwhm` = FWHM·(1 + 2·(N_ref − N_inliers)/N_ref); background; number of stars. A frame that does not match the reference is excluded and gets none of them. | `global.c` 483–512 |
| Two-pass reference choice | If any frame reached the star cap, all lists are cut at a common amplitude (the 5 % quantile of the capped frames). The reference minimises FWHM·(1 + 2·(N_max − N)/N_max) among frames with at least half the maximum star count. | `global.c` 45, 1195–1232 |

*inferred*, a consequence of the smoothed threshold: a Gaussian star of width σ* and peak A keeps A·σ*²/(σ*² + 4) of its
peak after the blur, and the threshold is 5σ of the unsmoothed noise. A 9 px star therefore needs about 6.4σ per pixel
to become a candidate, and a 5-pixel cluster at 10σ per pixel reaches about 2σ and does not. Siril loses both the
faint soft stars and the small clusters.

### 2.3 The weights (commit 4f707b5ae "New weight feature", 2026-11-05, ChangeLog 1.5.0)

The ChangeLog line: "Added PSF Signal Weight and PSF SNR stacking weighting, and fixed the existing weighting methods".

| Item | What it does | Where |
| ---- | ---- | ---- |
| Model flux | F = 2π·A·σx·σy (Gaussian) or π·A·αx·αy/(β − 1) (Moffat), from the fitted parameters; "independent of any aperture". | `star_finder.c` 773–782 |
| Paired ratios | Over the star pairs the registration matched between a frame and the reference, saturated stars in either left out: the median of F_i/F_ref and the median of A_i/A_ref. The comment: "These ratios don't depend on which stars are detected in each image, unlike sums." | `star_finder.c` 802–830 |
| Terms | `psf_flux` = median flux ratio / bgnoise; `psf_mean_flux` = median amplitude ratio / bgnoise. Fewer than 10 pairs (`PSF_WEIGHT_MIN_PAIRS`): both are 0. The comment likens the second term to PixInsight's M* and says it is scaled by a dispersion, not a level. | `global.c` 285–324 |
| Two-pass | The terms are computed against the frame with the most stars, BEFORE the amplitude cut, "which would only keep the brightest stars of the worst images and bias the ratios". | `global.c` 901–919 |
| Weights | PSF SNR = `psf_flux`²; PSF Signal Weight = `psf_flux` × `psf_mean_flux`. A zero weight is warned: "not enough stars matched with the reference, weight set to 0". | `registration.h` 226–232; `median_and_mean.c` 1231–1266 |
| wFWHM weight, fixed | Was (1/wFWHM² − 1/wFWHM_max²)/(1/wFWHM_min² − 1/wFWHM_max²), which gave the worst frame exactly 0. Now 1/wFWHM². The documentation's reason: at equal flux and noise a point source's SNR goes as 1/FWHM, and the weight as SNR². | `median_and_mean.c` 1159–1191; docs Stacking |
| Star-count weight, fixed | Was ((N − N_min)/(N_max − N_min))². Now N². | 1194–1226 |
| Noise weight, fixed | Now 1/(bgnoise·pscale·pmul)², the noise of the normalised frame; was missing `pmul`. | 1118 on |

*inferred*: the amplitude ratio is a width measurement in disguise. At equal flux, A goes as 1/FWHM², so the median of
A_i/A_ref over the same stars is transparency × (FWHM_ref/FWHM_i)². Siril's PSF Signal Weight therefore carries the
frame's width through matched pairs and never through a frame FWHM figure.

### 2.4 Changes since 1.2 and since 1.4.0

`git log 1.2.0..origin/master` on `star_finder.c` has 47 commits and on `PSF.c` 36. Most are refactors (keywords, WCS,
registration rework, GUI split, logging, includes, copyright). The ones that change behaviour:

| Commit | Date | In | Change | Reason given |
| ---- | ---- | ---- | ---- | ---- |
| b1a138c84 | 2023-07-25 | after 1.2 (first tag 1.3.3) | "improve star detection": `PSF.c` +259 lines. The fit start became the half-amplitude run, or the moments of the connected half-amplitude region when the star is ≥ 3 px; the centre is the box centre when the box comes from the peaker; the "centre moved by more than the guess" rejection was commented out. | title only |
| 5433ebb05 | 2023-08-07 | after 1.2 | one line in `PSF.c` | "Closes #1160" |
| 9a3487a78 | 2023-12-03 | 1.2.1 | the box is clipped at the frame edge in every case | "fix #1237" (crash near the border) |
| 8cb8569ea | 2025-04-18 | 1.4.0 | threshold, background and noise rescaled when the sequence and the image differ in bit depth | "fixes #1534" |
| 78b72b327 | 2025-05-12 | 1.4.0-beta2 | the background handed to the fit was in 16-bit units | "#1614", poor detection with a 16-bit sequence and 32-bit preference |
| 13055df4a | 2025-08-01 | 1.4.0 | magnitude estimate | "#1739" |
| 0632cc053 | 2025-10-19 | 1.4.0 | `findstar` command fixes | title only |
| (1.4.0 → 1.4.5) | | | 2 lines in each of the two files; `global.c` and `median_and_mean.c` 36 lines each | not read line by line |
| a3029904a | 2026-07-22 | master | "Streak detection for sidereal images": new `streaks.c`, `line_detection.c`; `PSF.c` gains a star radius from the fit and the noise (for masking) | title only |
| 7ae25edeb / 90e4b42b2 | 2026-09-28 | master | a roundness column in the star list, reverted the same day | "#1989" |
| 15b3300e4 | 2026-11-04 | master (ChangeLog 1.4.6) | the Jacobian's width column follows the sign of the width parameter | "Fixed PSF fitting converging on wrong solutions when the width parameter became negative (#2015)" |
| 4f707b5ae | 2026-11-05 | master (1.5.0) | the weight feature, §2.3 | ChangeLog line above |

Older ChangeLog lines that explain today's rules: 1.0.0-RC1 "Improved candidates star detection speed and accuracy with
a new algorithm" (*inferred*: the derivative method); 1.2.0-rc1 "Fixed star detection for undersampled mono images"
(checked: `1.2.0-beta1` refuses every candidate with fewer than 8 raw neighbours, `1.2.0` has the mono rule of 3);
1.2.0-beta1 "Added weighing based on number of stars or wFWHM"; 0.99.4 "New stacking filtering
criterion (weighted FWHM). It can exclude more spurious images".

### 2.5 What the documentation says about the parameters

- Radius: "defines the radius of the initial search box and must be between 3 and 50".
- Threshold: "changes the threshold above the noise for star detection"; lower values "may pick up noise spikes".
- Roundness: the minimum is between 0 and 0.95; the maximum is for showing elongated stars and "should not be changed
  for registration".
- Profile: Moffat is "much better suited to fit objects such as stars"; Gaussian is the default.
- Minimum β: galaxies fit Moffat profiles with β usually "less than around 1.5".
- Relax: "likely to result in a significant increase in false positive star detections, often with wild parameters".
- Saturated stars: "Since version 1.2.0, the saturated part of the star is removed from the fitting process."
- wFWHM: "For the same FWHM measurement, an image with more stars will have a better wFWHM."
- PSF weights: "A frame with fewer than 10 matched stars that are not saturated in either frame gets a null weight."

## 3. Papers

### 3.1 Star selection and the width of the PSF

| Source | What it says | Bearing on our model |
| ---- | ---- | ---- |
| Stetson 1987 (DAOPHOT) | FIND convolves with a lowered Gaussian of a FWHM the user supplies; the threshold is on the fitted height; sharpness and roundness limits reject hot pixels and extended or elongated features (detail in R1). | The width is an input. Sharpness is a one-scale test against that input. |
| Bertin & Arnouts 1996 (SExtractor) | Mesh background, convolution filter, connected pixels above a threshold, deblending. The star classifier needs the seeing as an input. SExtractor's documentation: the accuracy needed "ranges from ±20% for bright sources to about ±5% for the faintest", and the classifier "has been superseded by the SPREAD_MODEL estimator", which uses the PSF model. | A classifier that needs the width cannot find the width. The mesh background is what rustafits already uses. |
| Kaiser, Squires & Broadhurst 1995 | Stars are picked as the locus of constant half-light radius in the radius–magnitude plane. | The origin of the size–flux locus. Cited for the idea; I did not re-read the paper in this pass. |
| Bertin 2011 (PSFEx; ADASS XX, no DOI) and the PSFEx documentation | Stars are a box in the half-light radius against magnitude plane: "automatically framed between a minimum signal-to-noise threshold and the saturation limit", with "some margin around the local mode" of r_h. `SAMPLE_VARIABILITY` 0.2 (relative width), `SAMPLE_FWHMRANGE` 2 to 10 px, `SAMPLE_MINSN` 20 (flux over its error), `SAMPLE_MAXELLIP` 0.3 with ellipticity (A − B)/(A + B), flagged objects out. Then the PSF is fitted and outliers clipped at 4σ of √χ², three more times. The model's FWHM is (W_max + W_min)/2 of a Moffat fitted to the model. About 2 to 2.5 pixels per FWHM are needed "to avoid significant aliasing". The documentation does not say how the mode is computed or what happens with no clear locus. | The integrated-SNR gate, the ±20 % window, and the fixed admissible range. The range is a guessed bound: at its defaults it excludes 1.5 px and 14 px stars alike. |
| Lupton et al. 2001 (SDSS; ASP Conf. Ser. 238, no DOI) | The PSF is built from "reasonably bright, reasonably isolated stars"; stars and galaxies are separated by the ratio of model flux to PSF flux. | The text I could fetch covers only this; the SDSS cosmic-ray test is taken from Bosch et al. 2018 §4.4. |
| Bosch et al. 2018 (HSC) | §3.1: cosmic rays are found with "a circular Gaussian with 1″ FWHM width as a stand-in for the PSF model we have not yet estimated"; detection at 50σ with the same filter; adaptive moments; star selection; PSF; then cosmic rays and measurement again ("semi-iterative"). §4.3: k-means on second-moment sizes of objects brighter than 12 500 counts, four clusters, the first seeded at the 10th percentile, the smallest-mean cluster kept and clipped; 20 % of the stars reserved. The 1″ guess is "too large for the good-seeing visits", which lets galaxies in, and "the PSF modeling becomes much worse as the seeing gets better"; good-seeing visits were rejected in three releases. | The loop is broken by a guessed width plus iteration, and the guess is a recorded source of failure. The stars are taken as the SMALLEST population, which is safe only after cosmic rays are gone. |
| LSST `objectSizeStarSelector` (code, `main`) | Width = √((Ixx + Iyy)/2). Kept: flux/error ≥ 50 (`signalToNoiseMin`), 0.9 ≤ width ≤ 10 px (`widthMin`, `widthMax`), no bad flags. k-means with 4 clusters, seeded at the 10th percentile, spaced 2 × 0.15 × that value; cluster 0 is clipped at 2σ about its median. No good source raises `ObjectSizeNoGoodSourcesError`. | The absolute floor (0.9 px in σ, about 2.1 px FWHM) is the hot-pixel defence. It fails closed by raising. |
| Magnier et al. 2020 (Pan-STARRS `psphot`) | §4.4.3: moments under a Gaussian window of width σ_w; the window is tried at (1, 2, 3, 4.5, 6, 9, 12, 18) px and the one is chosen at which the measured size "is 65% of σw". "For small values of σw, fainter stars are biased to low measured values of the FWHM. For large values of σw, the faint stars are biased to higher values and the scatter increases." §4.5.2: sources above S/N 20 are binned in the (Mxx, Myy) plane; the significant peak is the PSF clump, "Unless the image is extremely sparse, such a peak will be well-defined"; sources within 2 bins of it are the PSF stars; "sources which have second-moments very close to 0 are ignored". Figure 4: "Galaxies tend to have a range of sizes and thus spread out above the stars. Cosmic rays also have a range of sizes, with one dimension smaller than the PSF." §4.6.5: a source with minor moment under 0.8 px² and S/N above 7 is a cosmic ray; a Laplacian edge test follows. | A published scale ladder that needs no seeing input, and a clump in a TWO-dimensional size plane, which keeps trailed stars together. Its hot-pixel defence is again an absolute floor. |
| Jarvis et al. 2021 (DES Y3, PIFF) and Liaudat, Starck & Kilbinger 2023 (review) | The review: "Contaminations can come from the selection of stars", for example "small galaxies or binary stars"; PIFF removes outlier stars by the χ² of the pixel residual and refits; size for validation is R² = M_uu + M_vv from weighted moments; undersampled images need "a super-resolution step". | Outlier rejection by residual AFTER a model exists. No width-free selection is offered. I read the review, not the DES paper. |
| Racine 1996; Trujillo et al. 2001 | Trujillo et al.: a Moffat function fits the PSF predicted by turbulence theory best "when beta=4.765", and contains the Gaussian "as a limiting case beta->infinity". Racine 1996 was not re-read in this pass; it is cited for the telescope PSF's wings. | A Gaussian width estimate on a Moffat star needs a β-dependent factor (M1 found 0.6 in its convention). Only a fit with the frame's β reads the FWHM. |
| Lindeberg 1998 | Scale selection by the maximum over scale of normalised derivative responses (R1). | The mathematical basis of a per-candidate scale. |
| Bernstein & Jarvis 2002; Hirata & Seljak 2003; Refregier et al. 2012 | Adaptive moments match an elliptical Gaussian weight to the object; the noise bias of a fitted size falls as ν⁻² (R1). | An integrated size estimate has no first-order peak bias. |

### 3.2 Cosmic rays and hot pixels in single frames

| Source | What it says | Bearing |
| ---- | ---- | ---- |
| van Dokkum 2001 (L.A.Cosmic) | Laplacian edge detection against a fine-structure image; the contrast limit is about 2 for well-sampled data and about 5 for WFPC2; separates cosmic rays from undersampled stars "by their symmetry" (R1). | The only single-frame method with a stated undersampled setting. |
| Rhoads 2000 | The filter is "the point spread function (approximated by a Gaussian) minus a scaled delta function"; pixels that go strongly negative are flagged. The PSF must be well sampled (about 2 px across the FWHM); below a stated sampling the method "will necessarily fail". The kernel is taken "slightly narrower than our best estimate of the PSF (generally by about 10%)". "features comparable in size to the PSF cannot be rejected". Methods that work on undersampled data are trainable classifiers (Murtagh 1992; Salzberg et al. 1995), which Rhoads names and I did not read. | The test needs the PSF width. A wrong width in the wide direction is the dawn failure in reverse: at 1.5 px nothing is "sharper than a star". |
| Pych 2004 | A local histogram per small sub-frame; pixels above the first gap wider than 3× the local standard deviation are cosmic rays. "Our method does not need any model of the shape of the image features themselves." Built and tested on spectra; bright neighbours hide events. | Width-free, but it finds isolated bright outliers only. It does not separate a 5-pixel cluster from a 1.5 px star. |
| Bosch et al. 2018 §4.4 (the SDSS test) | A pixel is a cosmic-ray candidate when it exceeds the mean of each of four neighbour pairs by 6σ, and for at least one pair exceeds what a star centred there could give: z − c·N(z) > c₂·PSF(d)·(z̄ + c·N(z̄)), c = 2.5, c₂ = 0.6; events must hold more than 150 e⁻; repeated three times. | This is M2a r2's SHARP screen, measured here: on fired frames it brought the contaminant weight under 2 % in 19 of 19 scenes. |
| Ofek et al. 2023 (LAST) | A matched-filter bank whose 0.1 px template "mimics a delta function"; cosmic rays are found by hypothesis testing between templates (R1). | The delta template was M1's event test; M2a r2 found it useless against multi-pixel events. |
| Zhang & Bloom 2020 (deepCR); Xu et al. 2023 (Cosmic-CoNN) | Learned single-frame cosmic-ray masks. Titles and DOIs checked; not read. | Out of scope: a trained model is not a published formula we can write from. |
| Groom 2002 | The physical kinds of events in CCD imagers. Title and DOI checked; not read. | Background only. |

A search for a paper that treats poorly focused or low-SNR soft stars beside sharp contaminants, or that compares
frame-level seeing estimators under defocus, found none. That is a negative result of two searches, not a proof.

### 3.3 Frame weights

| Source | What it says | Bearing |
| ---- | ---- | ---- |
| Zackay & Ofek 2017 (I) | The optimal statistic for point sources is each image filtered by its own PSF, weighted by F_j/σ_j² and summed (their Eq. 27). F_j is "simply its flux-based photometric zero point"; σ_j² is the background variance. Older schemes are w = F^k/(s^m·V^n): Annis et al. 2014 use F/(s²V), Jiang et al. 2014 F/(sV). A PSF width wrong by 1.2× costs about 6 % of survey speed, by 2× about 40 %. The gain over the older weights is "between a few percents to 25%". "the fact that one needs to estimate the PSF in order to run this method should not be viewed as a drawback". | For a background-limited frame and a Gaussian PSF each frame's (S/N)² goes as F²/(s²·B). A frame's width enters the weight squared, so a width wrong by 5× is a weight wrong by 25×. |
| Fischer & Kochanski 1994; Annis et al. 2014 | The earlier optimal-addition and survey-coadd weights. DOIs checked; read only through Zackay & Ofek. | — |
| Siril 1.5 (code, §2.3) | S = median(F_i/F_ref)/σ, M = median(A_i/A_ref)/σ over matched pairs; weights S² and S·M; fewer than 10 pairs → 0. | S·M is F²/(s²·σ²) measured as ratios on the same stars (*inferred*, §2.3). |
| PixInsight (PCL, local) | `PSFSignalEstimator.cpp`: robust background M* and noise N*; an optional rejection of a set fraction of the brightest signal estimates. The SubframeSelector's own FWHM aggregate is not in the sources (R1). | — |

## 4. Circularity

How each mature tool gets a first width without having one:

| Tool | The first width | What stands in for "we do not know the PSF yet" | Where it is known to fail |
| ---- | ---- | ---- | ---- |
| Siril | None for the field. Each candidate's own inflection width on a plane smoothed at a fixed 2 px, then its own box, then a free fit. | A fixed smoothing scale and a fixed search radius (5 px). | Stars too faint per pixel for the fixed kernel are never candidates (§2.2). The frame figure is a plain mean, so whatever passes the tests moves it. |
| PixInsight | None for the field. Each structure of a multiscale map has its own bounding box; the fit region grows from it "until the median stops falling by 1 %" (R1). | Fixed wavelet layers; a population gap in structure area for the smallest objects. | Not established here beyond R1. |
| PSFEx | The local mode of the half-light radius among objects above S/N 20. | A fixed admissible range, FWHM 2 to 10 px. | Outside the range there is no locus. The mode's rule in a contaminated field is undocumented. |
| HSC / LSST | A guess: a 1″ Gaussian. Then cosmic rays, a 50σ detection, the smallest size cluster, a PSF, and the same steps again. | The guess, an absolute width floor of 0.9 px, and one repetition. | The paper's own words: the guess "too large for the good-seeing visits"; best-seeing visits rejected. |
| Pan-STARRS | A ladder of eight window sizes per source, and the window chosen where the measured size is 65 % of it; then the clump in the moment plane above S/N 20. | The ladder (1 to 18 px σ) and an absolute floor on the minor moment. | "Unless the image is extremely sparse". |
| DAOPHOT / SExtractor classifier | The user types it. | — | — |
| rustafits today | The half-sample mode of brightest-pixel half-maximum reads above 10σ peak SNR. | A fixed 3 px first kernel, a fixed 15 px read box, the premise that every contaminant reads wider. | Route E (narrower contaminants), D1 (unreadable stars), issue #5. |

Three things are common to the tools that work:

1. The size that votes is an integrated measurement of each object (a fit, moments, a half-light radius).
2. Only objects with a high integrated SNR vote, and the vote is for a population (a mode, a clump, a cluster), with a
   window of about ±20 % (PSFEx 0.2; LSST 0.15).
3. With no population the tool stops: LSST raises, Siril gives the frame weight 0 or excludes it, PSFEx has no sample.

None of them is free of a scale assumption. Each has one fixed number that plays the part of our 3 px first kernel:
Siril's 2 px, HSC's 1″, PSFEx's 2 to 10 px, Pan-STARRS' ladder ends. The ladder is the only one that does not place
the stars at a particular size in advance.

*inferred*: production's two weak points are not in that list of three. Its size is not integrated (one pixel), and it
has no support rule (a pool of 2 sets a frame). Its statistic, a mode over a population, is the same as PSFEx's.

## 5. Undersampled stars against contaminants

| Tool | How a 1.5 px star differs from a hot pixel or a hit | What "size" means there |
| ---- | ---- | ---- |
| Siril | By counting raw pixels: a mono candidate needs 3 of its 8 neighbours above 5σ, a debayered one all 8, and a colour fit must be wider than 1 px. A lone hot pixel has no bright neighbour. (ChangeLog 1.2.0-rc1: "Fixed star detection for undersampled mono images".) | The FWHM of a Gaussian or Moffat evaluated at pixel centres, with no pixel integration. *inferred*: that reads an undersampled star wide. |
| PixInsight | A 3×3 median before detection; structures one pixel wide or high are dropped; the smallest-area cluster is dropped only when it has fewer members than the next (R1). | The fitted function at pixel coordinates (RS2 note). |
| PSFEx | It does not: the default range starts at 2 px, and the documentation asks for 2 to 2.5 pixels per FWHM. | The PSF model can be oversampled; the "pixel-free" FWHM removes one pixel's top-hat. |
| HSC / LSST | It does not: width ≥ 0.9 px, and the best-seeing visits were rejected. | Adaptive second moments. |
| Pan-STARRS | It does not: minor moment < 0.8 px² is a cosmic ray. | Windowed second moments, which read "∼75% of the truth value" for their PSF. |
| L.A.Cosmic | A higher contrast limit (about 5) and "by their symmetry". | — |
| Anderson & King 2000; Lauer 1999 | For undersampled data the star is described by the effective PSF (the optical PSF convolved with the pixel), and what a pixel holds depends on where in the pixel the star falls. Titles and DOIs checked; cited for the concept, not re-read. | The pixel-integrated profile. |
| rustafits today | The 3×3 median on the first pass (route E), the 6a neighbour rule (a cross-neighbour holds at least 0.15 of the peak, the ratio of a pixel-integrated 1.0 px Gaussian), and `NarrowerThanPixel` under 0.8 px. | A Moffat at the frame's β; the β sample is pixel-integrated, the fits are the point model. |

Findings:

- The professional answer to hot pixels is "our stars are never that small". It is a statement about their sampling,
  and it does not transfer to OSC data at 1.3 to 2 px.
- The two amateur tools use pixel-count geometry instead, and rustafits already has the same two defences (a 3×3 median
  and a neighbour rule). Neither separates a cluster of five or more hot pixels from a star. No source read here does.
- What can separate them without a width (*inferred*, none of it measured here):
  1. Persistence. A star is found at the same sky position in other frames; a cosmic ray is not, and a hot pixel stays
     at the same sensor pixel while a dithered star moves. Siril's weights use exactly this (matched pairs), and every
     cosmic-ray paper above calls multi-frame rejection the stronger method.
  2. Coincidence across colour planes: a star is in R, G and B at one place; an interpolated hot pixel is in one.
     Siril's comment on its 8-neighbour rule names the leak between channels; nobody states the coincidence test.
  3. A population test: stars keep one size at every flux, and a clump in (major, minor) keeps a common elongation.
     Hot pixels also keep one size at every flux, so this separates clusters and tracks, not single pixels.
- A measured fact from M3 that bears on "size" at the floor. On the undersampled OSC planes of the hint curve
  (`m3-osc.txt`), production's frame FWHM with the screens off is:

  | Plane | no hint (F ≈ 1.5–1.9) | hint 2.5 | 3 | 4 | 5 | reference program |
  | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
  | 2026-04-10 vng-R | 1.264 | 1.620 | 1.620 | 1.625 | 1.639 | 1.46 |
  | 2026-04-10 vng-G | 1.320 | 1.516 | 1.527 | 1.535 | 1.544 | 1.46 |
  | Gamma Scuti vng-R | 1.590 | 1.679 | 1.685 | 1.685 | 1.690 | 1.41 |
  | `_VSH8902` R | 1.658 | 2.644 | 2.713 | 2.817 | 2.899 | 2.58 |
  | `_VSH8902` G | 1.908 | 2.304 | 2.330 | 2.378 | 2.423 | 2.58 |

  The number moves by 6 to 60 % between the floor and 2.5 px and then by 1 to 10 % up to 5 px. *inferred*: at the
  floor the fits are limited by the field width (the region cap of 6 × the start width, the knot bounds, or both), and
  above about 2.5 px they read the stars. M3 judged the bank "20–60 % high on undersampled OSC" against the pool, and
  the pool is the thing at the floor. No truth exists for these frames, so neither number is shown right.

## 6. The frame figure

| Tool | The frame's width | How contaminants and nebula are kept out |
| ---- | ---- | ---- |
| Siril ≤ 1.4.5 | The mean FWHM of non-saturated fitted stars; wFWHM multiplies it by 1 + 2·(N_ref − N)/N_ref. | Only by the per-star tests. The star-count penalty then lowers the weight of a frame that lost its stars. A frame that fails to register has no figure. |
| Siril master | The same for the wFWHM weight. For the PSF weights no frame width at all: paired amplitude and flux ratios over matched stars. | Matching. Fewer than 10 pairs → weight 0. |
| PSFEx | The FWHM of the PSF model. | The locus box, S/N 20, ellipticity 0.3, then 4σ clipping of residuals. |
| HSC | The PSF model from the smallest cluster. | Cosmic rays first; 20 % of stars held back to test the model. |
| Pan-STARRS | The PSF model from the clump. | The clump; the minor-moment floor. |
| IRAF psfmeasure | The flux-weighted mean of marked stars (R1). | The user. |
| rustafits today | The residual-weighted mean of accepted fits flagged neither saturated nor extended. | Flags and refusals. D1: at a wrong width 10 hot-cluster fits carried 22 % of the weight; M2a: 36.6 % in one scene. |
| starloom today | PSF Signal Weight reads the frame-common star set's flux (R-OSP-18). The Formula mode reads `fwhm_px`; a channel with no unsaturated fit gets zero FWHM credit (the unmeasured-PSF rule). | The common set for flux. Nothing for `fwhm_px`. |

What the sources agree on: the frame figure is a statistic over SELECTED stars, selection happens before the statistic,
and no one weights by inverse residual. Siril's newest step goes further: the figure that feeds the weight is taken
only over stars that exist in two frames.

## 7. The case map

Columns are our measured cases. "P" = plausibly passes, "F" = plausibly fails, "?" = cannot be said from the source.
Everything in this table is *inferred* from the cited rule unless a measurement file is named.

| Model | Reporter's regime (P6) | D1 dawn | Markarian, undersampled OSC | Nebula (Horse C11, `neb3`) | m101 defocus, Hα 14–18 px | Crowded | Trailed | Halo |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Production (A2) | F, measured: floor, `from_stars` 2–5 (`m2a2-logscene.txt`) | F, measured: 2.013, FWHM 5.98 of 9 | P by M3's standard: 1.27–1.62; depends on F (§5) | P, measured: 7.6; 3.095 of 3.0 | P, measured: 0.95–0.99 of the reference program | P (README: M42, LDN 1272) | part: HSM fragile (route E, E3c) | P (lab `halo` 1.016) |
| Siril | F as a number, safe as an outcome: no star reaches 6.4σ per pixel, the clusters do not pass the blur; no stars → not registered → excluded | part: the brighter stars pass; compact clusters of ≥ 4 raw pixels pass too and enter a plain mean; tracks fail roundness; the low star count lowers wFWHM | part: needs 3 (mono) or 8 (colour) raw neighbours at 5σ, so only bright stars; point-sampled fit | part: one global median and noise; the amplitude and symmetry tests "reject patches in bright nebula" (docs); galaxies can pass (docs) | P for stars bright enough: box follows the inflection width to 200 px; a ring has no central maximum, so a donut is ? | P; close pairs can read as one elongated star (docs) | F: roundness < 0.5 refused, so few stars | ? |
| PixInsight | ? | ? | P in design: hot-pixel median, one-pixel structures dropped | ? | P in design: region grows per star | ? | F at default distortion for long trails | ? |
| PSFEx defaults | P as a number: S/N ≥ 20 keeps the brightest fifth of the stars, the clusters fall under the 2 px bound | P: stars above S/N 20; tracks fail ellipticity; clusters under 2 px | F: under the 2 px bound | P: knots have no common r_h | F: above the 10 px bound | P (crowding flag allowed) | F at 2:1: ellipticity 0.33 > 0.3 | P |
| HSC / LSST | F, safe: nothing at 50σ → raises | F: few stars at 50σ; the smallest cluster is whatever cosmic-ray removal left | F: width floor 0.9 px; the paper rejects such visits | P: built for galaxy fields | P if the 1″ guess is small enough; a guess too small hides nothing | P | ? | P |
| Pan-STARRS clump | P as a number: the clusters fall under the 0.8 px² floor | P | F: the floor removes the stars | P: "spread out above the stars" | P: ladder to 18 px σ | P | P: the clump is in (Mxx, Myy) | P |
| B→F arm (M1–M3) | P, measured 10/10 | P, measured | F, measured: 93 of 132 fire, all end "no width" | F, measured: `neb3` 20.7 of 3.0; C11 G 0003 14.3 | not exercised: no real soft frame fired | P, measured (synthetic) | P, measured (synthetic) | P, measured (synthetic) |
| Proposed (§8) | P expected: the same per-candidate scale and SHARP screen that passed 10/10, and "not measured" when the ridge has under the support count | P expected: at the wrong width the fits already read the stars at 8.87 (298 against 17, `d1-fit.txt`) | P expected: no trigger exists; M3 found the fits' mode at 1.47 against production's 1.39 on the fired planes | ? — the main risk: with regions not capped by a narrow width, do fits on nebula read wide (C11 G 0003: mode 14.1 at a 15.7 px hint) | P expected: production's fits are already right there | ? | P expected: 2-D clump | ? |

Reading the table:

- No existing tool passes every column. Each tool's fixed number (§4) marks the column it fails.
- The reporter's regime, as P6 models it, is refused by Siril, HSC and LSST. PSFEx and Pan-STARRS would return a number
  only because their absolute floor removes every compact object, which is the rule that fails Markarian.
- The B→F arm failed where it compared two estimators (the trigger) and where it took the bank's mode as a field
  width. It did not fail in its per-candidate scale on stars or in its SHARP screen.

## 8. The model of record

One design: **the locus of self-sized fits.** The field width stops being a pre-fit read and becomes the supported
ridge of a pilot sample's fits; each pilot fit sizes its own region; the frame figure is a median over selected stars.

| # | Stage | The rule | Published source | Replaces in rustafits / starloom |
| ---- | ---- | ---- | ---- | ---- |
| 1 | Background and noise | The 128 px mesh background and its per-cell clipped noise map; the propagated σ_f. Unchanged. | Bertin & Arnouts 1996 (mesh). Siril's single median is the weaker choice (its own docs). | Nothing. |
| 2 | Detection, pass 1 | The 3 px matched filter on the 3×3 median plane, K = 6, the 6a neighbour rule. Unchanged. Its width is a kernel, never a measurement. | Stetson 1987 (matched kernel); route E; Siril's and PixInsight's pixel-count rules. | Nothing. |
| 3 | Pilot sample | A deterministic sample of at most about 1 000 pass-1 candidates, stratified over the frame and over flux tiers, never "the brightest". Candidates whose seed pixel sits on a clipped plateau are left out. | PSFEx: the locus is framed "between a minimum signal-to-noise threshold and the saturation limit". The sampler is M2a's (8×8 cells × 4 tiers), measured within ±2 % of the full set on most scenes. | The pool "every readable candidate"; F25's "no saturation test". |
| 4 | Per-candidate scale | Each pilot candidate's own scale and integrated SNR ν from a ladder of zero-sum Gaussian matched filters (M1's capped bank). It sizes that candidate's fit region and start, and gates on ν. It is never pooled into a field width and never compared with one. | Lindeberg 1998; Magnier et al. 2020 §4.4.3 (a ladder of eight windows per source); Siril's per-candidate inflection width and box. | `halfmax_read`'s brightest-pixel peak and the 10σ peak gate, for the field width. |
| 5 | Pilot fit | The production Moffat fit at β 4 with a free width, in a region of radius c × the candidate's own scale (Siril uses 3.72 × its Gaussian width), background free. | Siril (`star_finder.c` 492–508, `PSF.c`); PixInsight's per-star region; Refregier et al. 2012 (fit bias falls as ν⁻²). | The region cap `6·F_start` with `F_start` = the field width, for these fits. |
| 6 | Star selection | Among pilot fits with ν ≥ ν₀ that converged and are not `NarrowerThanPixel`: the densest clump in (ln major, ln minor), required to appear in at least two flux tiers, with a window of ±20 %. Support: at least N_min fits in the window. The field width F is the clump's median FWHM; its spread s is the clump's robust spread less the fits' own error. | PSFEx (`SAMPLE_VARIABILITY` 0.2, `SAMPLE_MINSN`); Magnier et al. 2020 §4.5.2 (clump in the moment plane); Kaiser et al. 1995 (one size at all fluxes); Siril (10 pairs). | `field_width_of_reads` and `half_sample_mode` on reads; `WidthEnvelope`'s lower-half spread and its e(ν) law. |
| 7 | No support | Pass 1 is repeated on the 2×2-mean and 4×4-mean planes (6 and 12 px effective kernels) and stages 3 to 6 run again. Still no support: the plane has NO width. Nothing is fitted at a floor; the frame FWHM is absent. | Ofek et al. 2023 and Magnier et al. 2020 (several scales); LSST (raises); Siril (weight 0). | `FieldWidth::unmeasured()` = 3 px; the clamp floor as an answer; `at_floor` as a warning only. |
| 8 | Contaminant rejection | With F known: a seed is an event when it is sharper than a pixel-integrated star of width F centred on it (the SDSS/HSC test, c 2.5, c₂ 0.6), or its fitted minor axis lies under the clump's lower envelope. Events are not fitted into the statistic. | Bosch et al. 2018 §4.4; Magnier et al. 2020 §4.6.5 and Figure 4. | M2a r2's SHARP and NARROW screens, now on every frame and against a width that has support. |
| 9 | Pass 2, knot tests, fits | As today, at F and at F_env = F + 3.09·s. | — | Nothing but their input. |
| 10 | Closing check | The clump of the final accepted fits (stage 6's rule) must lie within the envelope of F. If not, one re-run from that clump; if it still disagrees, no width. | Bosch et al. 2018 §3.1 (measure again with the real PSF); PSFEx (three more passes); V1 §5. | The D1 r3 hint rescue's 0.715 test. |
| 11 | Per-star width | Each accepted fit's FWHM at the frame's β. Unchanged. | — | Nothing. |
| 12 | Frame width | The MEDIAN FWHM of the selected stars: accepted, unsaturated, not extended, not events, inside the clump's envelope. Reported with their count and spread. Under N_min: absent. | Siril (stars that pass selection; trimmed mean); PSFEx and HSC (selected stars only); no source weights by residual. | `frame_shape`'s residual-weighted mean. |
| 13 | Weight statistic (starloom) | A frame's FWHM for weights and for frame selection is taken over the stars that are in the frame-common set (matched to the anchor), with the same N_min; a frame under it falls to the unmeasured-PSF rule. PSF Signal Weight's formula is untouched. | Siril 4f707b5ae (matched pairs; fewer than 10 → 0); Zackay & Ofek 2017 (the width enters the weight squared). | `psf_measured` = "at least one unsaturated fit". |

Why this shape:

- Stages 4 to 6 are what every working tool does (§4, the three common points): an integrated size, a high-SNR vote
  for a population, and a stop without one.
- The precise number comes from the fit, not from the scale ladder. M3 showed the ladder's mode is not safe as a
  field width (nebula) and that a hint-relative screen with a loop follows a wrong hint. Here the ladder only sizes one
  candidate's region, the fits vote together once, and the loop is a single check.
- Stage 13 is the only defence found in this pass that does not depend on any width or sampling: a contaminant is not
  in two frames.

Risks, by stage:

| Stage | Risk | What would show it |
| ---- | ---- | ---- |
| 4–5 | A region sized from the candidate's own scale lets a fit on nebula or a halo run wide. Horse C11 G 0003 read a fits' mode of 14.1 px when run at a 15.7 px hint, against production's 7.6. | The 106 Horse C11 planes and `neb3_4096` under the pilot. |
| 4 | The ladder's scale is high on undersampled OSC (M3). Here it only makes the region larger. Whether a larger region changes the fitted width is the question §5's table raises. | Lab undersampled truth (`f1.2` twins, `osc` families); the hint-invariance test in §10. |
| 6 | N_min and ν₀. Every real plane had at least 77 readable reads and the lab 17; M2b found a support rule ending "no width" from about 30 stars per 4 Mpx. A real sparse field must not lose its number. | The count of planes that lose a number on the 943. |
| 6 | The clump is the contaminants when they outnumber high-ν stars and share a size (P6 has 23 clusters per star). Stage 8 cannot help, because it needs F. | The P6 scene and sweep A with the pilot; if it fails, the frame must end in stage 7 or be caught by stage 13. |
| 7 | The coarse passes seed nebula. M2a dropped a pyramid from the bank for that reason. Here they run only on a plane that has no support. | `neb3`, M42, LDN 1272 with the retry forced on. |
| 8 | The SHARP screen dropped 1 to 5 clean seeds on F 1.2 scenes (M2a r2, shadow). | Lab `f1.2` completeness. |
| 12 | The median moves every frame against the residual-weighted mean. | Master-level checkpoints on whole groups. |
| 13 | A group whose anchor is itself a bad frame; a frame with few common stars. | The anchor rule (PD-1) and Siril's "frame with the most stars" choice, compared. |
| all | Cost: about 1 000 ladder reads (M2b: under 5 % of `measure_plane`) plus about 1 000 extra fits, not yet timed. | A cost bar from the owner. |

The alternative for stage 4, to be run as a control arm in the same probe: Siril's inflection width, read on the pass-1
filtered plane with the kernel removed in quadrature. *inferred*: the zero crossing of the second derivative does not
move under an added constant or slope, so nebula gradients should not bias it, and it costs four short walks. It is
not measured here in any form.

What the model does not do: it does not make the reporter's P6 stars measurable if nothing separates them from the
clusters. It makes that frame end "not measured" with a reason, which is what Siril, LSST and the issue's third
request all do.

## 9. What it reverses

| Ruling or item | Today | Under the model | Kind |
| ---- | ---- | ---- | ---- |
| PA-17 as revised by A2 (ruling A5) | The field width is the half-sample mode of readable half-maximum reads. | The field width is the supported clump of pilot fits. The premise "every contaminant reads wider" is dropped. | Reversed. |
| A2b (rulings A2-1 to A2-3) | F_env = F + 3.09·s, s from the lower half of the reads less e(ν). | F_env keeps its form and KNOT_Z. s comes from the clump of fits and needs its own error law. | Changed in its inputs; e(ν), κ 0.899 and the 0.715 factor retire. |
| F25 | No saturation test in the field width. | The pilot leaves clipped seeds out. | Reversed, for the pilot only. |
| Route E (R-OSP-15) | A 3×3 median on pass 1; `at_floor` warns. | The median stays. `at_floor` loses its meaning: a low width with support is an undersampled field, and one without support is "no width". Route S is not needed. | Kept; the flag is redefined. |
| D1 r3 hint rescue | A caller's hint replaces a failed pool. | Not needed inside Measure. LN's resampled planes, which the hint was built for, need the owner's ruling: keep the hint for them, or let the pilot run there. | Open. |
| Task 6b R1 | One constant gates the field width's reads and the fit's own width start. | The field width no longer uses it. The fit's own start rule is not changed by this model. | Decoupled. |
| The frame statistic (F-3, Task 10b P3) | Residual-weighted mean. | Median of selected stars. | Reversed. |
| The unmeasured-PSF rule (Task 8, M-3) | No unsaturated fit → no FWHM credit. | Fewer than N_min selected, common stars → no FWHM credit. | Widened. |
| `MEASURE_VERSION` | 8. | Bumped: every frame's bits move. The starloom tripwires and stage goldens follow. | — |

Measured-out items this model does not bring back: the median of the brightest reads; a peak search on d_M; `both`; the
KNOT_Z veto; a box-mean background; 2×2 super-pixel READS (the coarse retry uses binned planes for detection only);
the HSM of ln width; a pass-1 SNR gate on the old reads; the nine frame-β estimators; the HFR/FWHM ratio.

Two items sit close to the line and the owner should rule on them by name:

1. **The scale ladder.** M3's verdict was to stop the B→F arm. This model reuses the ladder as a per-candidate region
   sizer. The reason it is not the same proposal: the arm failed in its trigger (ladder mode against pool) and in
   using the ladder's mode as the hint. Neither exists here. If the owner counts the ladder itself as measured out,
   stage 4 becomes the inflection width, which is unmeasured.
2. **Coarse detection.** M2a dropped the pyramid from the bank ("nebula wins wide rungs"). Stage 7 uses binned planes
   only after a plane has failed to show any support.

## 10. Acceptance measurements

All as probe code on the diag branch first, on the fixed bars of `bars-m2.md` and the 943 planes in
`~/.athenaeum-acc/issue5-m3/`. Only the owner changes a bar. Two bars are worded for an arm that "fires" and cannot be
applied as written to a replacement; they are listed first.

| Bar | As written | What the model needs from the owner |
| ---- | ---- | ---- |
| Q1 | 0 fires on healthy frames. | A replacement has no fire. Proposed reading: on every healthy plane the new field width and frame FWHM stay within a stated tolerance of production's, and no healthy plane loses its number. The tolerance is the owner's. |
| Q5 | Every non-firing plane is bit-identical. | Not applicable after a `MEASURE_VERSION` bump. Proposed replacement: a master-level checkpoint on whole groups (the method rule). |
| C1 | The bank costs ≤ 5 % of `measure_plane`. | Whether the pilot fits fall under the same 5 % or get their own bar. |

Measurements, in the order that kills the design soonest:

| # | Measurement | Data | Passes when |
| ---- | ---- | ---- | ---- |
| 1 | Nebula | lab `background/neb3_4096` (truth 3.0); Horse C11, 106 planes (production 7.6 on G 0003; L 0010 / L 0011 stay refused as trailed); M42; LDN 1272 | The clump lands on the stars: `neb3` within Q2's ±5 % of truth; no C11 plane moves beyond the Q1 tolerance. This is the test the B→F arm failed. |
| 2 | Hint invariance | The hint-curve planes of `m3-osc.txt`, plus three healthy mono planes | With the pilot's region rule, the frame FWHM changes by less than a stated amount when the field width handed to stages 9 to 11 is varied from 0.7× to 2×. Reported; it tells whether §5's plateau is the stars' width. |
| 3 | Undersampled truth | lab `sharp/*/f1.2` twins (12 families), lab `osc` and `osc_pairs`, `under` | Frame FWHM within the same ratio to truth as production (`m3-lab-families.txt`), or closer. No family ends "no width". |
| 4 | Markarian and the other undersampled OSC frames | 132 Markarian planes; ASI533MC; Gamma Scuti; `osc.fits` | No plane ends "no width". The field width is at or near the fits' own mode (M3: 1.47). |
| 5 | The log scene (Q3) and fail closed (Q4) | P6, ≥ 10 seeds; contaminants only; stars too faint | Q3 and Q4 as written: within ±5 % and ≤ 2 % contaminant weight, or "no width" by the support rule, never a number at a floor. |
| 6 | D1 dawn, sweeps A and B, the 9 soft scenes × 10 seeds, sparse 15 to 240 stars, wide F 14–22, halo, β 2 to 4.5, trailed, crowded, debayered (Q2) | The M1 / M2 probe scenes | Q2 as written. The sparse rows fix N_min. |
| 7 | Real soft frames (Q6) | m101 2023 defocused; M82 and M51 Hα; the out-of-focus singles | Within ±10 % of the reference program, and not worse than production's 0.95–0.99. |
| 8 | Support on real data | All 943 planes | Zero planes that have a production number lose it, except those the owner accepts by name. |
| 9 | The frame statistic alone | Lab truth families; `spikes/*`; one real group | The median against the residual-weighted mean at the same fits: the shift per family, and the contaminant share. |
| 10 | Stage 13 | One real group with frames degraded on purpose (the m101 2023 night beside a good night), and a group with a refused cosmetic map | A frame with fewer than N_min common stars gets no FWHM credit; the group's master does not move beyond the checkpoint tolerance when all frames are healthy. |
| 11 | Master level | Whole groups: one mono narrowband, one OSC undersampled, Horse C11 | The project's standing rule: a numeric change is judged on the whole group at master level. |
| 12 | Cost | The C1 frames | Under the bar the owner sets. |

The control arm (the inflection width for stage 4) runs through measurements 1 to 6 beside the ladder, so the choice
between them is made on numbers.

Not possible with the data held: the reporter's own frames. The owner ruled "synthetic only" twice. Measurement 5
stands in for them, and V1's caution holds: P6 reproduces the log line, not necessarily the frames.

## 11. References

Each DOI was checked on Crossref (api.crossref.org) on 2026-12-07; authors, title, journal, volume, first page and year
are as Crossref returned them. "Read" says how far the text was read in this pass.

- Anderson, J., & King, I. R. (2000). Toward High-Precision Astrometry with WFPC2. I. Deriving an Accurate Point-Spread
  Function. *Publications of the Astronomical Society of the Pacific*, 112, 1360. doi:10.1086/316632 (not re-read)
- Annis, J., Soares-Santos, M., Strauss, M. A., Becker, A. C., et al. (2014). The Sloan Digital Sky Survey Coadd: 275
  deg² of Deep Sloan Digital Sky Survey Imaging on Stripe 82. *The Astrophysical Journal*, 794, 120.
  doi:10.1088/0004-637X/794/2/120 (through Zackay & Ofek)
- Bernstein, G. M., & Jarvis, M. (2002). Shapes and Shears, Stars and Smears: Optimal Measurements for Weak Lensing.
  *The Astronomical Journal*, 123, 583. doi:10.1086/338085 (R1)
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement
  Series*, 117, 393. doi:10.1051/aas:1996164 (documentation read)
- Bickel, D. R., & Frühwirth, R. (2006). On a fast, robust estimator of the mode: Comparisons to other robust
  estimators with applications. *Computational Statistics & Data Analysis*, 50, 3500. doi:10.1016/j.csda.2005.07.011
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., et al. (2018). The Hyper Suprime-Cam software pipeline.
  *Publications of the Astronomical Society of Japan*, 70, S5. doi:10.1093/pasj/psx080 (§3.1, §4.3, §4.4 read on arXiv
  1705.06766; Crossref gives the issue year as 2017)
- Fischer, P., & Kochanski, G. P. (1994). Optimal addition of images for detection and photometry. *The Astronomical
  Journal*, 107, 802. doi:10.1086/116898 (not read)
- Groom, D. (2002). Cosmic rays and other nonsense in astronomical CCD imagers. *Experimental Astronomy*, 14, 45.
  doi:10.1023/A:1026196806990 (not read)
- Hirata, C., & Seljak, U. (2003). Shear calibration biases in weak-lensing surveys. *Monthly Notices of the Royal
  Astronomical Society*, 343, 459. doi:10.1046/j.1365-8711.2003.06683.x (R1)
- Jarvis, M., Bernstein, G. M., Amon, A., Davis, C., et al. (2021). Dark Energy Survey year 3 results: point spread
  function modelling. *Monthly Notices of the Royal Astronomical Society*, 501, 1282. doi:10.1093/mnras/staa3679
  (through the Liaudat review; Crossref gives 2020, the online year)
- Kaiser, N., Squires, G., & Broadhurst, T. (1995). A Method for Weak Lensing Observations. *The Astrophysical
  Journal*, 449, 460. doi:10.1086/176071 (not re-read)
- King, I. R. (1983). Accuracy of measurement of star images on a pixel array. *Publications of the Astronomical
  Society of the Pacific*, 95, 163. doi:10.1086/131139 (not read; not relied on)
- Lauer, T. R. (1999). The Photometry of Undersampled Point-Spread Functions. *Publications of the Astronomical Society
  of the Pacific*, 111, 1434. doi:10.1086/316460 (not re-read)
- Liaudat, T., Starck, J.-L., & Kilbinger, M. (2023). Point spread function modelling for astronomical telescopes: a
  review focused on weak gravitational lensing studies. *Frontiers in Astronomy and Space Sciences*, 10, 1158213.
  doi:10.3389/fspas.2023.1158213 (two thirds read on arXiv 2306.07996)
- Lindeberg, T. (1998). Feature Detection with Automatic Scale Selection. *International Journal of Computer Vision*,
  30, 79. doi:10.1023/A:1008045108935 (R1)
- Magnier, E. A., Sweeney, W. E., Chambers, K. C., Flewelling, H. A., et al. (2020). Pan-STARRS Pixel Analysis: Source
  Detection and Characterization. *The Astrophysical Journal Supplement Series*, 251, 5. doi:10.3847/1538-4365/abb82c
  (§4.4 to §4.6 read on arXiv 1612.05244)
- Ofek, E. O., Shvartzvald, Y., Sharon, A., Tishler, C., et al. (2023). The Large Array Survey Telescope—Pipeline. I.
  Basic Image Reduction and Visit Coaddition. *Publications of the Astronomical Society of the Pacific*, 135, 124502.
  doi:10.1088/1538-3873/ad0977 (R1)
- Pych, W. (2004). A Fast Algorithm for Cosmic-Ray Removal from Single Images. *Publications of the Astronomical
  Society of the Pacific*, 116, 148. doi:10.1086/381786 (read on arXiv astro-ph/0311290)
- Racine, R. (1996). The Telescope Point Spread Function. *Publications of the Astronomical Society of the Pacific*,
  108, 699. doi:10.1086/133788 (not re-read)
- Refregier, A., Kacprzak, T., Amara, A., Bridle, S., & Rowe, B. (2012). Noise bias in weak lensing shape measurements.
  *Monthly Notices of the Royal Astronomical Society*, 425, 1951. doi:10.1111/j.1365-2966.2012.21483.x (R1)
- Rhoads, J. E. (2000). Cosmic-Ray Rejection by Linear Filtering of Single Images. *Publications of the Astronomical
  Society of the Pacific*, 112, 703. doi:10.1086/316559 (read on arXiv astro-ph/0002041)
- Stetson, P. B. (1987). DAOPHOT: A computer program for crowded-field stellar photometry. *Publications of the
  Astronomical Society of the Pacific*, 99, 191. doi:10.1086/131977 (R1)
- Trujillo, I., Aguerri, J. A. L., Cepa, J., & Gutiérrez, C. M. (2001). The effects of seeing on Sérsic profiles - II.
  The Moffat PSF. *Monthly Notices of the Royal Astronomical Society*, 328, 977. doi:10.1046/j.1365-8711.2001.04937.x
  (abstract read)
- van Dokkum, P. G. (2001). Cosmic-Ray Rejection by Laplacian Edge Detection. *Publications of the Astronomical Society
  of the Pacific*, 113, 1420. doi:10.1086/323894 (R1)
- Xu, C., McCully, C., Dong, B., Howell, D. A., et al. (2023). Cosmic-CoNN: A Cosmic-Ray Detection Deep-learning
  Framework, Data Set, and Toolkit. *The Astrophysical Journal*, 942, 73. doi:10.3847/1538-4357/ac9d91 (not read)
- Zackay, B., & Ofek, E. O. (2017). How to COAAD Images. I. Optimal Source Detection and Photometry of Point Sources
  Using Ensembles of Images. *The Astrophysical Journal*, 836, 187. doi:10.3847/1538-4357/836/2/187 (read on arXiv
  1512.06872)
- Zhang, K., & Bloom, J. S. (2020). deepCR: Cosmic Ray Rejection with Deep Learning. *The Astrophysical Journal*, 889,
  24. doi:10.3847/1538-4357/ab3fa6 (not read)

Checked on Crossref but not used in the text: Zackay & Ofek 2017 II (doi:10.3847/1538-4357/836/2/188), Zackay, Ofek &
Gal-Yam 2016 (doi:10.3847/0004-637X/830/1/27; a search result says it frames cosmic-ray identification as a hypothesis
test, which I did not verify), Masci et al. 2019 (doi:10.1088/1538-3873/aae8ac), Mighell 2005
(doi:10.1111/j.1365-2966.2005.09208.x), Tokovinin 2002 (doi:10.1086/342683), Naylor 1998
(doi:10.1046/j.1365-8711.1998.01314.x), Howell 1989 (doi:10.1086/132477).

No DOI, so not checked on Crossref:

- Bertin, E. (2011). Automated Morphometry with SExtractor and PSFEx. *Astronomical Data Analysis Software and Systems
  XX*, ASP Conference Series 442, 435. Read through the PSFEx documentation.
- Lupton, R., Gunn, J. E., Ivezić, Z., Knapp, G. R., Kent, S., & Yasuda, N. (2001). The SDSS Imaging Pipelines.
  *Astronomical Data Analysis Software and Systems X*, ASP Conference Series, p. 269 (arXiv astro-ph/0101420, whose
  record gives the authors, the title and "ASP Conf.Ser. 10 (2001) 269"; the series volume, 238 as I recall it, is
  not verified). Only its PSF and star/galaxy sections were in the text I could fetch.
- Murtagh 1992 and Salzberg et al. 1995, named by Rhoads 2000 for undersampled data; not read, not cited in full.

Documentation pages, fetched 2026-12-07:

- Siril: Dynamic PSF, Stacking, Registration (siril.readthedocs.io, `latest`)
- PSFEx: "Working" (psfex.readthedocs.io)
- SExtractor: "Star/galaxy classification" (sextractor.readthedocs.io)

Code read for method only:

- Siril `origin/master` 53828abe6, tags `1.2.0`, `1.4.0`, `1.4.5`, tree 2a724774d (files in the header)
- LSST `meas_algorithms`, `python/lsst/meas/algorithms/objectSizeStarSelector.py`, `main` on 2026-12-07
- PixInsight PCL release 2026-09-27: `PSFSignalEstimator.cpp`, `PSFEstimator.cpp`
- rustafits 456fa4d `src/star_measure/{seeds,fit,frame}.rs`; starloom `src/stacking/{weights,common_set}.rs`
