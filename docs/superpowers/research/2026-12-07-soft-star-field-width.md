# A frame's star width when the stars are soft and the contaminants sharp

Research R1 for starloom issue #5, 2026-12-07. Research only: no code and no fix. The handoff is
`.superpowers/sdd/2026-12-06-starloom-issues-4-5/task-R1-handoff-r1.md`. The diagnosis it builds on is D1: `progress.md`
and `d1-*.txt` in the same folder.

Sources read, local first:

- PixInsight PCL, release 2026-09-27: `src/pcl/StarDetector.cpp`, `include/pcl/StarDetector.h`, `src/pcl/PSFEstimator.cpp`,
  `src/pcl/PSFFit.cpp`, `src/pcl/PSFSignalEstimator.cpp`.
- Siril at 2a724774d: `src/algos/star_finder.c`, `src/core/settings.c`.
- rustafits at 456fa4d: `src/star_measure/seeds.rs` and `fit.rs` (the doc comments).
- `docs/stacking/README.md`.
- Papers and documentation pages, each checked against Crossref (§6).

Code was read only to learn each method; nothing here reproduces it. *inferred* marks my own reasoning; everything else
is what the named source says.

## 1. Summary

1. None of the references takes a frame's width from brightest-pixel half-maximum reads gated on peak SNR. They size
   each candidate from its integrated signal: a fitted or matched-filter amplitude, moments, a half-light radius or a
   fitted profile. Where they gate, they gate on integrated SNR (PSFEx `SAMPLE_MINSN` 20 on flux over its error; HSC a 50σ
   detection plus a flux cut; LAST a PSF from stars at 30 < S/N < 500; DAOFIND and starfind a threshold on the fitted
   Gaussian height).
2. They remove contaminants before any width with explicit tests, most of which need no width: elongation or coverage,
   symmetry, a minimum-size population gap (PixInsight), a Laplacian over fine structure (L.A.Cosmic), "sharper than any
   star" with a guessed PSF (HSC/SDSS), and a delta-function template (LAST). HSC iterates: guessed PSF, then cosmic
   rays, PSF stars, PSF, and cosmic rays again.
3. D1's failure has two causes, and every reference avoids both:
   - The gate: peak SNR selects compact objects. Only 19 % of the dawn stars at integrated SNR 30–60 reach 10σ, while
     every track and cluster does.
   - The read: the brightest pixel stands +1.8–2σ high. Faint stars therefore read about 2 px, on top of the
     contaminants.

   Changing the statistic cannot fix either. D1 F4 measured the HSM of ln(width): 2.013 again.
4. A bank of zero-sum Gaussian matched filters gives each candidate its own width (scale selection, after Lindeberg;
   DAOFIND's kernel at several widths). Its error is σ(ln F) ≈ 1/ν, where ν is the matched-filter SNR (*inferred*,
   §Q3). For a typical dawn star that is 6–9 %. The half-maximum read is biased by −75 % at A/σ < 3.
5. D1's own tables show that the fits already know the answer. At the wrong 2.0 px width, the 298 accepted fits on dawn
   stars read p50 8.87 px, against 17 contaminant fits. An HSC-style second pass would catch the dawn frame. It fails
   where the width is so wrong that the fit regions are too small: the sparse case has 0 fits.
6. Measured out here or in D1, not re-proposed:
   - the median of the brightest reads (the original PA-17);
   - a peak search on d_M (it widens reads 3–7 %), `both`, the KNOT_Z veto and the box-mean background;
   - 2×2 super-pixel reads (control +13 %);
   - a pass-1 SNR gate alone (not monotone);
   - the HSM of ln(width);
   - dropping reads under 1.607 px.
7. Ranked directions:
   1. a per-candidate width from integrated signal, used as a cross-check through the D1 r3 rescue;
   2. an HSC-style second pass from the accepted fits;
   3. an elongation screen for tracks;
   4. an integrated-SNR gate on the existing reads;
   5. a less biased peak in the read;
   6. the frame FWHM statistic.
8. The main risk of direction 1: on nebula (M42, LDN 1272, stars about 2 px), a large-scale response that picks up the
   sky would read wide and fire the rescue on healthy frames. The test is zero-sum kernels and the lab nebula families.
9. Verdict: direction 1, as a rescue only, so healthy pools keep their bits. Measure it on the D1 probe, the lab truth
   families and the real corpus before any production code.

## 2. The questions

### Q1. Stars against cosmic rays and hot pixels; the field statistic; the gate

| Program or paper | What it does | Source |
| ---- | ---- | ---- |
| PixInsight StarDetector: the structure map | A 3×3 median (hot-pixel filter radius 1, the default), then a high-pass by a Gaussian of 1 + 2^5 = 33 px, a 3×3 dilation, binarisation at median + 3·noise (the noise read on the first à trous layer), and a 3×3 erosion. A structure touching the border, or one pixel wide or high, is dropped. | `StarDetector.cpp` (`GetStructureMap`, the scan loop); `StarDetector.h` parameter docs |
| PixInsight StarDetector: per structure | Background and σ come from a ring around the bounding box: the median and 1.4826·MAD, with the ring grown until the median stops falling by 1 %. The "peak" is the MEAN of the top 5 or more significant pixels, not the brightest one. Also measured: the kurtosis of the significant pixels and the number of local maxima (more than 1 is rejected by default). | `StarDetector.cpp` (`GetStarParameters`) |
| PixInsight StarDetector: acceptance | Max ≤ upper limit. Coverage (pixels / d²) ≥ π/4·(1 − maxDistortion), which is 0.31 at the default 0.6, so a long thin track fails. SNR = (peak − bkg)/σ ≥ 0.1 + 4.8·(1 − sensitivity), which is 2.5 at the default. Kurtosis ≥ 0.1 + 9.8·(1 − peakResponse), which is 5.0 at the default, unless the SNR is at least 3× the threshold (the bright-star bypass). Sources within 1 px of another are dropped. | `StarDetector.cpp` (rejection block, the comment list of criteria) |
| PixInsight StarDetector: automatic minimum star size | The structure areas are sorted and split into clusters at gaps of at least a bandwidth (the median of the successively increasing gaps). The smallest-area cluster is dropped only when it has FEWER members than the next one: a population gap, not a fixed size. | `StarDetector.cpp` ("Minimum star size rejection"); `.h` `MinStructureSize` doc ("rejection of cosmic rays") |
| PixInsight PSFEstimator / PSFFit | There is no field width. Each star is fitted in its own region, grown from its detection rectangle until the region's median stops falling by 1 %. The start σ is 0.15 × the region width, and amplitude and width are fitted by LM. A fit is refused if its FWHM exceeds the region, or its centre leaves the inner 70 % or moves beyond the tolerance. Auto mode fits Moffat 2.5 / 4 / 6 / 10 and a Gaussian, and keeps the smallest mean absolute deviation. | `PSFEstimator.cpp`, `PSFFit.cpp` (start parameters; FWHM > region → no convergence) |
| Siril findstar: candidates | Local maxima of a σ = 2 px Gaussian-smoothed plane above median + 5·k·bgnoise (k = the "sigma" setting, 1.0 by default). Compactness on the RAW plane: at least 3 of the 8 neighbours above the threshold on mono (8 of 8 when debayered). | `star_finder.c` (`compute_threshold`, the candidate loop); `settings.c` |
| Siril findstar: per-candidate width | The width is where the second derivative of the smoothed plane crosses zero (the inflection), in four directions. The amplitude is the first derivative there × width × √e. Symmetry tests: amplitude ratio ≤ 2, left/right width ratios ≤ 2, amplitude ≥ 5·k·bgnoise. The per-candidate fit box is ⌈√(−2 ln 0.001)·S⌉, which holds 99.9 % of a Gaussian. | `star_finder.c` |
| Siril findstar: rejection after the fit | Roundness fwhm_y/fwhm_x < 0.5 (the default); FWHM above a bound that grows with the inflection width; RMSE·k/A > 0.2 (saturated stars exempt); A outside [minA, maxA] when set; Moffat β < 1.5. | `star_finder.c` (`reject_star`) |
| DAOFIND (Stetson 1987) / photutils DAOStarFinder | The plane is convolved with a lowered (zero-sum) Gaussian of a FWHM the USER supplies, so each pixel is the best-fit Gaussian height. The threshold applies to that height, not to a pixel. Sharpness compares the central pixel's excess with the fitted height; the default range 0.2–1.0 rejects hot pixels (> 1) and flat features. Roundness is tested in −1…1. `peak` (the central data pixel) is only a reported column and an optional `peak_max` cut. | Stetson 1987; photutils DAOStarFinder page |
| IRAF starfind / photutils IRAFStarFinder | The kernel is a Gaussian, σ = 0.84932·hwhmpsf, truncated and normalised to zero power. The threshold applies to the density enhancement (the fitted Gaussian amplitude). Per object, from second moments of pixels within fradius·hwhmpsf above the local sky: hwhm = √(ln 2·(Mxx + Myy)), sharp = hwhm / hwhmpsf in [0.5, 2.0], roundness in [0, 0.2], and at least 5 pixels (npixmin 5). | IRAF starfind help; photutils IRAFStarFinder page |
| SExtractor + PSFEx | PSFEx selects stars in the half-light radius (`FLUX_RADIUS`, `PHOT_FLUXFRAC` 0.5) against magnitude plane. It keeps a box around the LOCAL MODE of r_h, of relative width `SAMPLE_VARIABILITY` (0.2), inside `SAMPLE_FWHMRANGE` (2–10 px by default), with SNR = flux / its error ≥ `SAMPLE_MINSN` (20), ellipticity ≤ 0.3 and no SExtractor flags except crowding. SExtractor's own `FWHM_IMAGE` is "not the most reliable as an image quality estimator". | PSFEx docs (Working); SExtractor docs (Position) |
| HSC / LSST (Bosch et al. 2018) | The order (§3.1): cosmic rays found with a 1″ Gaussian standing in for the PSF; 50σ detection with the same filter; adaptive moments; star selection (§4.3: four-cluster k-means on second-moment sizes, after a flux cut of 12 500 counts; the smallest-size cluster, then clipping); PSF (PSFEx); cosmic rays again with the real PSF; full measurement. The cosmic-ray test (§4.4, from SDSS): z exceeds the mean of neighbour pairs by 6σ, and the peak is sharper than a star centred on a pixel, z − c·N(z) > c₂·PSF(d)·(z̄ + c·N(z̄)) with c = 2.5 and c₂ = 0.6; an event must hold more than 150 e⁻. A guessed PSF that is too large for good seeing made the selector "behave strangely" (§4.3). | Bosch et al. 2018 |
| L.A.Cosmic (van Dokkum 2001) | A Laplacian of the image normalised by the noise model, with structure smooth on 5 px or more removed by a 5×5 median. Fine structure F = M3(I) − M7(M3(I)). A cosmic ray needs S′ > σ_lim AND L⁺/F > f_lim; f_lim = 2 for critically sampled data or better, ≈ 5 for WFPC2. It separates cosmic rays from undersampled stars "by their symmetry"; the example CR has L⁺/F = 21. | van Dokkum 2001 §3 |
| LAST pipeline (Ofek et al. 2023) | A matched-filter bank with Gaussian σ = 0.1, 1, 1.5, 2.6 and 5 px; the pixelwise maximum of the SNR-normalised maps above 5σ. The 0.1 px template "mimics a delta function" and is used for cosmic-ray detection by hypothesis testing; cosmic rays are removed from the catalogue and flagged. The PSF comes from isolated sources with 30 < S/N < 500. | Ofek et al. 2023 §IV.5–6 |
| IRAF psfmeasure | No gate: every marked star is measured; the overall size is the average weighted by each star's flux (Q4). | IRAF psfmeasure help |

Which statistic gives the field value:

- PSFEx: the local mode of r_h, then a ±20 % window.
- HSC: the smallest k-means size cluster after the cosmic rays are gone, then a PSF model.
- PixInsight: no field statistic for detection; each star is fitted alone.
- Siril: a mean or 15 % trimmed mean of the fits.
- psfmeasure: a flux-weighted mean.

What the gates rest on:

- integrated SNR: PSFEx, HSC, LAST, and DAOFIND / starfind (the fitted height is a matched-filter amplitude);
- a peak averaged over five or more pixels: PixInsight;
- a smoothed, inflection-based amplitude plus a raw neighbour block: Siril.

None gates on a single brightest pixel.

*inferred*: Athenaeum's pass 1 already has three of these defences: the 3×3 median (route E, like PixInsight's hot-pixel
filter), the neighbour rule (6a, related to Siril's block) and a matched filter. It has no width-free test against
tracks or clusters before the width: no coverage or roundness, no size gap, no sharper-than-a-star test. Its
readability gate is the only gate built on one pixel.

### Q2. A width at low SNR without the peak bias

| Estimator | How the reference avoids taking the brightest pixel as the peak | Low-SNR behaviour | Source |
| ---- | ---- | ---- | ---- |
| Half-maximum contour about the brightest pixel (rustafits `halfmax_read`, PA-17) | It does not: the peak is the brightest present pixel within 2 px, and the SNR is that pixel over the rim's 1.4826·MAD. | Biased narrow at first order in 1/ν_peak. D1: the brightest pixel stands +1.8–2σ high; the read is 2.18 px at A/σ 0–3 against a true 9; the true peak lifts it to 8.25. | `seeds.rs` doc comments; `d1-background.txt` (b)–(e) |
| PixInsight detection SNR | Peak = mean of the top 5 or more significant pixels. | The averaging shrinks the lift of one noisy maximum (*inferred*: about √5 smaller for a soft star whose top pixels are all near the true peak). | `StarDetector.cpp` |
| Siril | Amplitude and width both come from derivatives of a σ = 2 px smoothed plane at the inflection, then from an LM fit. | Smoothing integrates the core; the fit's amplitude is a free parameter. | `star_finder.c`; `PSF.c` (prior note) |
| DAOFIND / starfind | The amplitude is the best-fit Gaussian height (the zero-sum matched filter); starfind's width comes from second moments above the local sky. | Linear in the data at a known width, so unbiased in amplitude; the moments' width is noisy but has no selection-of-maximum lift (*inferred*). | Stetson 1987; IRAF starfind |
| Fitted profile (PSFFit, Siril, Athenaeum's fit) | Amplitude, width, background and centre are fitted jointly. | The ML size estimate's noise bias falls as ν⁻² at leading order (Refregier et al. 2012). D1: fits at the right region read the dawn stars at 8.71–8.81 px. | Refregier et al. 2012; `d1-fit.txt` |
| Half-light radius (`FLUX_RADIUS`; psfmeasure `level` 0.5; LAST's FWHM keyword; Athenaeum HFR, R-OSP-8) | No peak at all: it is the radius holding half the total flux. | It needs the total flux, so it is tied to the aperture and the sky. psfmeasure iterates the radius to 3 × the direct FWHM and warns that it "tends to converge to smaller values", so the start must be large. Here, the moment-ratio β estimator (HFR / FWHM) was measured out because the 5F total couples it to the sky. | PSFEx docs; IRAF psfmeasure; README line 3806 |
| Adaptive moments (Bernstein & Jarvis 2002; Hirata & Seljak 2003; HSC uses them for star selection) | An elliptical Gaussian weight matched to the object iteratively; all pixels contribute. | Noise bias of order ν⁻² (Melchior & Viola 2012). It can fail to converge on faint sources (*inferred*). | Bernstein & Jarvis 2002; Hirata & Seljak 2003; Bosch et al. 2018 §3.1 |

*inferred*, checking D1's number: for a Gaussian star at A/σ = 2.4, a +2σ lift reads the peak at 4.4σ. The half level
2.2σ is 0.92 A, which a Gaussian reaches at 0.41σ* instead of 1.18σ*. The width is ×0.35, so 9 px reads 3.1 px; ring
noise takes it lower, to D1's 2.18. The bias is first order in 1/ν_peak, and no integrated estimator above has it.

### Q3. Objects of unknown width: scale selection

| Program or paper | What it does | Source |
| ---- | ---- | ---- |
| Lindeberg 1998 | γ-normalised derivative responses are compared across scales; a local maximum over scale gives the structure's characteristic size. For blobs, the scale-normalised Laplacian selects a scale proportional to the blob size. | Lindeberg 1998 |
| LAST (Ofek et al. 2023) | A bank of five Gaussian widths for DETECTION, plus the 0.1 px delta template that decides "cosmic ray" by hypothesis testing. The seeing (FWHM keyword) is NOT read from the bank; it comes from a half-light radius on coadds. | Ofek et al. 2023 §IV.5, Table 3 |
| wavdetect (Freeman et al. 2002) | For a Gaussian source, Mexican-hat detectability peaks at a wavelet scale ≈ √3 × the source width. wavdetect chooses the scale that matches a KNOWN PSF size and does not estimate seeing from the maximum. | Freeman et al. 2002 |
| DAOFIND / starfind | One width, supplied by the user. Sharpness (hwhm / hwhmpsf) is a one-scale test of "is this object the kernel's width". | Stetson 1987; IRAF starfind |
| Siril | A per-candidate width from the inflection on one fixed smoothing scale (σ = 2 px), which then sizes the fit box: a per-candidate width without a bank. | `star_finder.c` |
| A published use of the maximum over scale to estimate a frame's seeing | Not found in this pass. Damiani et al. 1997 also use a Mexican-hat scale bank for X-ray detection; I did not read past the abstract, so I make no claim about how they size sources. | — |

*inferred* (derivation, not from a source). Take a circular Gaussian star of width σ_s in white noise, with the position
and background known.

- A unit-norm Gaussian template of width σ_k has the expected response ν·sech(u), with u = ln(σ_k / σ_s) and ν the
  optimal matched-filter SNR (the integrated SNR). The 2-D cross-correlation of two unit Gaussians is
  2σ_aσ_b / (σ_a² + σ_b²) = sech(u).
- So the response peaks exactly at σ_k = σ_s, and the matched filter is its own scale selector.
- With the amplitude free, the Fisher information for u is ν²·‖t′‖² = ν², so σ(ln σ̂) ≈ 1/ν. A free local background
  and centroid make it somewhat larger.
- The 3 px pass-1 kernel answers a 9 px star at sech(ln 3) = 0.60 of the optimum. D1's star filter SNR (p10 6.6, p50
  9.9) therefore corresponds to ν ≈ 11 and 16 at the matched scale. This ignores the 3×3 median plane's gain and the
  Moffat wings.
- Each dawn star's scale is then good to about 6–9 %, against −75 % for its half-maximum read at A/σ < 3. About 1 000
  stars stand against about 124 contaminants.

Two cautions, also *inferred*:

1. A Gaussian template's best scale on a Moffat star is not that star's FWHM. The ratio depends on β, so it needs a lab
   table — or let the fits at the chosen scale read the width, which is what a hint does.
2. A plain Gaussian kernel reads the local sky at large scales. DAOFIND's lowered (zero-sum) kernel fits height and a
   local constant together (Stetson 1987; starfind "normalized to zero power"). That is the defence against nebula.

### Q4. The frame's FWHM figure

| Program | The figure | How contaminants are kept out of it | Source |
| ---- | ---- | ---- | ---- |
| Siril | The mean FWHM of non-saturated stars (`FWHM_stats`), or the 15 % trimmed mean of fwhm_x (`filtered_FWHM_average`); colour reports the max over channels. | The `reject_star` tests before the statistic. | `star_finder.c` |
| IRAF psfmeasure | Individual sizes averaged with each star's flux as its weight. | The user marks the stars. | psfmeasure help |
| PSFEx | The FWHM of the PSF MODEL: (W_max + W_min)/2 of elliptical Moffat fits to model snapshots. | The r_h-locus window, the SNR floor and ellipticity ≤ 0.3. | PSFEx docs |
| HSC | The PSF model (PSFEx) fitted to the k-means-selected stars, 20 % reserved for validation. | Cosmic rays removed first, the smallest size cluster, then clipping. | Bosch et al. 2018 §3.1, §4.3 |
| LAST | A FWHM keyword from the 50 % radial cumulative sum (coadds), plus median shape terms. | The delta-template cosmic-ray test; isolated stars at 30 < S/N < 500. | Ofek et al. 2023 Table 3 |
| PixInsight SubframeSelector | A binary. Its class names show FWHM and FWHMMeanDev measurements; the documentation page returned 404, so the statistic is NOT established here. PSFEstimator's optional 1/MAD weighting applies to flux (PSF signal), not width. | — | `SubframeSelector-pxm.dylib` symbols; `PSFEstimator.cpp` |
| SExtractor | A per-object `FWHM_IMAGE`, "not the most reliable as an image quality estimator". | — | SExtractor docs |
| Athenaeum (Measure) | The residual-weighted mean of unflagged, unsaturated fits. | Flags and refusals only. D1: at the wrong width, 10 hot-cluster fits (residual 0.07 against 0.44 for stars) carry 22 % of the weight; at the right width they carry 1.8 %. | `d1-reproduction.txt` |

*inferred*: no reference weights a frame figure by inverse fit residual. They keep contaminants out by selecting before
the statistic. A residual weight favours compact high-SNR objects, the same bias as the peak gate. It is harmless once
the width is right (D1, hint 9), so it is a second-order fix.

### Q5. Athenaeum's own record

The rulings and lists are in §3. The field-width rulings and the doc comments say:

- **PA-17 as revised by A2** (ruling A5; README about line 2632; `field_width_from` / `field_width_of_reads` /
  `half_sample_mode`): the field width is the HSM of the half-maximum reads of every candidate whose own read stands
  ≥ 10 σ_rim, clamped to [1.5, 24]. There is no count, no ranking and no saturation test. The premise: "every
  contaminant of a half-maximum read is WIDER than the PSF". The recorded cost: the SNR 10–20 tier reads narrow, so the
  mode sits 1–8 % low.
- **A2b** (line 2646): the knot tests sit at F_env = F_field + 3.09·s. Here s is the lower-half spread (0.715·F ≤ w ≤ F),
  less the read error e(ν) = √((0.899/ν)² + 0.0208²), fitted on 12 constant-width lab families.
- **F25** (line 2833): the field width runs no saturation test.
- **Route E, R-OSP-15** (line 4262): a 3×3 median on pass 1 of a White plane. `at_floor()` flags a mode under 1.607 px.
  The doc comment names the remaining narrow class: "clusters of ≥ 5 pixels, a dense jump path". Two silent limits:
  debayered planes and thinned mask windows. The dawn frame is a THIRD silent case: a mode of 2.0 px is above the floor.
- **The D1 r3 hint rescue** (`detect_with` doc): the pool's own width stands and stays bit for bit, unless it is at the
  floor, under 0.715 × the hint, or empty. Then the hint runs the knot tests, pass 2 and the report, and a `warn!` says
  so.
- **Task 6b R1**: `WIDTH_START_MIN_PEAK_SNR` = 10 is ALSO the fit's width-start gate. Any change to the field-width
  gate must decouple the two.

### Q6. The findings against D1's numbers

The table rates each approach on the D1 probe. "Measured" = from `d1-*.txt`. A trailing *inferred* covers everything
in that cell from the semicolon on.

| Approach | Dawn F9 (true 9) | Control F5 | Sparse dawn | Crowded nebula (M42, LDN 1272) | Undersampled 1.5 px stars | Debayered / OSC planes |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Production (A2) | 2.013, silent (measured) | 4.991 (measured) | 1.5, at floor (measured) | 1.7–1.95, healthy (README) | at floor, flagged (README) | silent limit 1 (README) |
| Statistic swap (HSM of ln, median) | 2.013 (measured, F4) | 4.991 | 1.219 | — | — | — |
| Pass-1 filter SNR gate 10 / 20 / 40 | 2.31 / 7.89 / 1.97 (measured, F2) | 4.99 / 4.99 / 4.96 | 2.33 / 6.70 / 1.72 | the bright gate admits nebula knots, as the old median-of-brightest did; *inferred* | fine | fine |
| 2×2 super-pixel reads | 3.22 (measured, F1) | 5.64, +13 % (measured) | 8.84 | — | loses the 1.5 px stars; *inferred* | — |
| True peak in the read (V2) | 9.13, but the contaminants left the pool, likely a probe artefact (measured; artefact *inferred*) | 5.05 | — | — | — | — |
| Width hint 9 through the D1 r3 rescue | frame 8.76, contaminants 1.8 % of the weight (measured) | unchanged by construction | 9.0 | depends on the hint's source | — | — |
| Second pass from the accepted fits' mode | fits at 2.0 read stars at p50 8.87, 298 against 17 (measured); a rerun at about 8.9 ≈ the hint-9 row; *inferred* | fits 4.93 = the field width, so no rerun; *inferred* | 0 fits (Trailed 111, RegionTooSmall 148), so it cannot act (measured) | fits run per star, so healthy; *inferred* | agrees, so no rerun; *inferred* | as today |
| Per-candidate scale bank (zero-sum), as a rescue | ≈ 9 (most of the 1 053 detected stars against about 124 contaminants; ±6–9 % per star); *inferred* | ≈ 5, agrees, bits kept; *inferred* | ≈ 9 from the 251 star seeds; *inferred* | the main risk: a large-scale sky response reads wide and fires the rescue (0.715 rule) on healthy 2 px frames; *inferred* | needs scales under 1.5 px and pixel integration; a hot pixel (σ ≈ 0.29 px) against a 1.5 px star (σ ≈ 0.70 px) separates only at high SNR, but route E already removes singles; *inferred* | an interpolated event (≈ 1.86 px) looks like a 1.86 px star: the same silent limit as today, not worse; *inferred* |
| Elongation / coverage screen on pass-1 footprints | removes most of the 86 track reads; 63 stars then face 37 hot reads, close to the ×0.25 row's 54 against 30, which read 8.13; *inferred* | unchanged | ×0.25 at A/σ 1.5–8 still went to the floor (8 stars against 31) (measured) | trails and wind-shaken stars are elongated (Horse C11 E3c); *inferred* | fine | fine |

## 3. What is already measured out here

| Item | Where | Status |
| ---- | ---- | ---- |
| The median of the 100 brightest half-maximum reads (the original PA-17) | README about line 2627 (A2 design run: 1.04–4.43× wide; M42 4.0–4.4, LDN 1272 3.3, L 0000 2.0) | replaced by A2; do not return |
| Near-clip exclusion as the field estimator | the A2 design run (1.02–1.24) | not chosen |
| A saturation test in the field width | F25 (line 2833) | stands: no test |
| `both` (pass 2 on d_M too) | route E, line 4305 | measured out, never re-propose |
| The KNOT_Z veto | route E | measured out |
| A d_M peak search in `halfmax_read` | route E | measured out: widens reads 3–7 % |
| A box-mean background for the median | route E | measured out |
| The synthetic census collapse as the RED proof | route E | the lab `spikes/c*` did not reproduce m101; the proof rests on real m101 |
| Route S (a neighbour-share screen under 1.607 px) | route E | on paper only; engages below the floor, so it would not touch D1's 1.5–3 px contaminants (*inferred*) |
| Nine frame-β estimators: joint, growth, flux, ± floor, band, shoulder, summed profile, moment ratio, Auto ladder, multi-start | line 3793 | never re-propose. Relevant here: the HFR / FWHM moment ratio is sky-coupled through the 5F total, a caution for any half-light-radius width |
| WO-7, the growth-corrected crowded mode | line 4454 | never re-proposed (photometry) |
| The LN background on a 4×4-binned plane (C-29) | lines 1116, 2229 | measured out (binning moved the masters) |
| An exact copy of the ERP's PSF-signal estimator | line 2229 | declined by the owner; the ERP is a comparison only |
| Performance items: cached `b·i`, integer accumulators, `sort_unstable_by`, `with_max_len(4)`, bit-packed `sig_mask`, mosaic cache, warm bracket | lines 1027, 1116 | unrelated to width; listed for completeness |
| D1 arms F1 (2×2 super-pixel reads), F2 (pass-1 filter SNR gate), F3 (drop reads < 1.607), F4 (HSM of ln width) | `d1-fixes.txt` | each fails the dawn frame or moves the control; treat them as measured out |

The rulings a change could reverse:

- **PA-17 / A2 (ruling A5)**: a new field-width estimator replaces it. In rescue form it is untouched on healthy pools.
- **A2b**: the envelope's read-error law e(ν) is fitted to half-maximum reads at peak SNR ν. A width from another
  estimator needs its own spread law, or the envelope must keep reading the old pool.
  - It is OPEN which reads the envelope takes under a hint today: the doc says pass 1's reads still set it.
  - On the dawn frame, the lower-half band 0.715·9…9 holds few readable reads, so s ≈ 0 with a warn (*inferred*).
- **F25**: untouched by every direction below.
- **Route E**: keep it. The scale bank would read the candidates on d with the delta template as the event test, and
  pass 1 still detects on d_M (*inferred*).
- **The D1 r3 hint rescue**: reused, not reversed. Its hint would come from inside the module rather than from a caller
  (it was built for LN's resampled planes). That widening of scope is an owner ruling.
- **Task 6b R1**: if any gate becomes integrated, decouple the field-width gate from the fit's width start.
- **R-OSP-2** (K = 6): untouched unless pass 1's threshold changes. No direction below changes it.
- Any change to output bits moves `MEASURE_VERSION` and the starloom tripwires (`starloom_versions.rs`).

## 4. Fix directions, ranked

### 1. A per-candidate width from integrated signal, as a cross-check that feeds the D1 r3 rescue

What: for each pass-1 candidate, compute a zero-sum (lowered) Gaussian matched-filter response at a ladder of widths
across the clamp range [1.5, 24] px, plus a delta template. The candidate's scale is the arg-max, interpolated in ln σ.
Its SNR is the response there, which is integrated. The delta template's likelihood ratio marks events. The field
estimate is the HSM of the scales of candidates with ν ≥ ν₀ that are not events. When the A2 pool's width falls under
0.715 × that estimate (the existing rescue rule), the estimate stands in as the hint; otherwise the pool stands, bit for
bit.

- Evidence:
  - Every reference sizes candidates from integrated signal (Q1, Q2).
  - LAST uses a bank with a delta template for cosmic rays; DAOFIND's zero-sum kernel resists local sky; Lindeberg's
    scale selection gives the size.
  - σ(ln F) ≈ 1/ν (Q3, *inferred*).
  - D1's hint-9 row shows the outcome of the rescue path at the right width: frame FWHM 8.76, 676 star fits.
- Risk to healthy frames:
  - Nebula fields: a scale estimate that reads wide fires the rescue on 2 px frames (M42 pool 1.7–1.95; any estimate
    above 2.7 fires).
  - Moffat wings bias the best Gaussian scale (a β table, or let the fits read it).
  - Undersampled fields need sub-1.5 px scales with pixel integration.
  - Debayered events stay silent, as today.
  - The rescue changes bits only on frames where it fires, so the real risk is the false-fire rate.
- Reverses: nothing on frames where the pool stands. It widens the D1 r3 rescue's scope (owner ruling) and needs the
  A2b envelope question settled for rescued frames.
- Test:
  - D1 probe: dawn F9, control F5, sparse, sweep A (contaminants ×0 / 0.1 / 0.25 / 1) and sweep B (F 4–11). Report
    the scale estimate by truth class and the rescue's trigger, frame FWHM and contaminant weight share.
  - Lab truth families: the constant-width families of A2b, the 12 `f1.2` sub-floor families, `spikes/a b c0000
    c0010`, `density/d1000`, `doubles/f2.6`, `neb0.5`, `iso/m4w10`, `truthcheck_w10`. Count false fires and the field
    width against truth.
  - Real corpus: M42, LDN 1272 mono and OSC, L 0000 / 0008, raw m101, Horse C11's 106 planes (HSM fragility, E3c),
    the Markarian CFA planes, ASI533MC `…0023`, Gamma Scuti `…_0010`. Count fires; every non-firing frame must be bit
    identical.
  - A fired frame is judged at master level on the whole group (the method rule).

### 2. An HSC-style second pass: the field width from the accepted fits' mode

What: after the fits, if the HSM of the accepted fits' FWHM (flagged extended included, saturated excluded) disagrees
with the field width by more than the envelope, run again with it as the hint, through the same rescue.

- Evidence:
  - HSC iterates (guessed PSF, then PSF, then cosmic rays and measurement again); psfmeasure iterates its radius.
  - D1 measured it directly: fits at the wrong 2.0 px read the stars at p50 8.87 (298 against 17 contaminants).
- Risk: it fails when the width is so wrong that regions are too small (sparse dawn: 0 fits). It costs a second Measure
  on the frames where it fires. Fits on nebula knots could pull the mode (*inferred*).
- Reverses: as direction 1 (rescue scope).
- Test: as direction 1. It needs no new estimator, so it can run as a control arm in the same probe pass.

### 3. An elongation / coverage screen on the pass-1 footprint, before the width

What: drop a candidate whose above-threshold footprint is elongated (a PixInsight-like coverage or a roundness bound).

- Evidence: PixInsight coverage, Siril roundness, starfind roundness ≤ 0.2, PSFEx ellipticity ≤ 0.3. Tracks are 86 of
  the 123 contaminant reads in D1.
- Risk: trailed and wind-shaken frames and doubles (Horse C11 E3c, 837 G 0004). It does nothing against compact hot
  clusters; the sparse ×0.25 row still hits the floor (measured).
- Reverses: A2's "no ranking, no test" premise in spirit, no ruling in letter.
- Test: D1 sweep A with tracks removed; the Horse C11 planes; `doubles/f2.6`.

### 4. An integrated-SNR readability gate on the existing half-maximum reads

- Evidence: PSFEx `SAMPLE_MINSN`, HSC, LAST.
- Risk: it does not cure the read bias. D1 F2 is not monotone (2.31 / 7.89 / 1.97 at 10 / 20 / 40), and cosmic rays
  are the brightest objects, so a high gate admits them first.
- Reverses: Task 6b R1's shared gate (decouple it).
- Test: F2 already measured it. Not recommended alone.

### 5. A less biased peak in the half-maximum read

Options: the mean of the top k pixels (PixInsight), a fitted height at the read's own width (DAOFIND-like), or a
smoothed core with the kernel removed in quadrature.

- Evidence: D1's V2 row shows the read itself is the narrowing.
- Risk: with lower, truer peaks fewer stars pass the 10σ peak gate (D1 S2: 0 % readable below A/σ 7). It is useless
  without direction 4. The d_M peak search is measured out (widens 3–7 %).
- Reverses: PA-17's read definition, A2b's e(ν) law.
- Test: D1 table (d) with each peak variant on real contaminants. The V2 pool lost its contaminants, likely through the
  probe.

### 6. The frame FWHM statistic

What: replace the residual-weighted mean with a median, or with weights by Fisher width variance.

- Evidence: no reference weights by inverse residual (Q4); D1 shows a 22 % contaminant share at the wrong width.
- Risk: it moves every frame's FWHM, so it changes weights group-wide.
- Reverses: the current frame-statistic ruling.
- Test: lab truth families at master level. Second-order: D1 shows 1.8 % once the width is right. Do it only if
  directions 1 or 2 leave a residual.

## 5. Verdict

**Direction 1.** Give each pass-1 candidate a width from its integrated signal: a bank of zero-sum Gaussian matched
filters with a delta template for events, gated on the SNR at the best scale. Use the field estimate it yields only to
rescue a pool that reads under 0.715 × it, through the existing D1 r3 path. Run direction 2 as a free control arm in the
same probe pass.

Why:

- It removes both D1 causes at the source: the one-pixel gate and the one-pixel peak.
- It is how every reference sizes stars.
- It does not depend on the field width being nearly right, as direction 2 does (the sparse case).
- In rescue form, healthy pools keep their bits.

What it must survive before any production code: the false-fire count on the nebula frames (M42, LDN 1272), the
sub-floor `f1.2` families and Horse C11, plus a β table or a fit read for the Moffat scale factor.

## 6. References

Each DOI was checked on Crossref (api.crossref.org) on 2026-12-07; authors, title, journal, volume, first page and year
are as Crossref gives them.

- Bernstein, G. M., & Jarvis, M. (2002). Shapes and Shears, Stars and Smears: Optimal Measurements for Weak Lensing.
  *The Astronomical Journal*, 123, 583. doi:10.1086/338085
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement
  Series*, 117, 393. doi:10.1051/aas:1996164
- Bickel, D. R., & Frühwirth, R. (2006). On a fast, robust estimator of the mode: Comparisons to other robust
  estimators with applications. *Computational Statistics & Data Analysis*, 50, 3500. doi:10.1016/j.csda.2005.07.011
  (the half-sample mode that `half_sample_mode` implements)
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., Ikeda, H., Koike, M., Lupton, R., Mineo, S., et al. (2018). The
  Hyper Suprime-Cam software pipeline. *Publications of the Astronomical Society of Japan*, 70, S5 (article number;
  Crossref lists no page). doi:10.1093/pasj/psx080
- Freeman, P. E., Kashyap, V., Rosner, R., & Lamb, D. Q. (2002). A Wavelet-Based Algorithm for the Spatial Analysis of
  Poisson Data. *The Astrophysical Journal Supplement Series*, 138, 185. doi:10.1086/324017
- Hirata, C., & Seljak, U. (2003). Shear calibration biases in weak-lensing surveys. *Monthly Notices of the Royal
  Astronomical Society*, 343, 459. doi:10.1046/j.1365-8711.2003.06683.x
- Lindeberg, T. (1998). Feature Detection with Automatic Scale Selection. *International Journal of Computer Vision*,
  30, 79. doi:10.1023/A:1008045108935
- Melchior, P., & Viola, M. (2012). Means of confusion: how pixel noise affects shear estimates for weak gravitational
  lensing. *Monthly Notices of the Royal Astronomical Society*, 424, 2757. doi:10.1111/j.1365-2966.2012.21381.x
- Ofek, E. O., Shvartzvald, Y., Sharon, A., Tishler, C., Elhanati, D., Segev, N., et al. (2023). The Large Array Survey
  Telescope—Pipeline. I. Basic Image Reduction and Visit Coaddition. *Publications of the Astronomical Society of the
  Pacific*, 135, 124502. doi:10.1088/1538-3873/ad0977
- Refregier, A., Kacprzak, T., Amara, A., Bridle, S., & Rowe, B. (2012). Noise bias in weak lensing shape measurements.
  *Monthly Notices of the Royal Astronomical Society*, 425, 1951. doi:10.1111/j.1365-2966.2012.21483.x
- Stetson, P. B. (1987). DAOPHOT: A computer program for crowded-field stellar photometry. *Publications of the
  Astronomical Society of the Pacific*, 99, 191. doi:10.1086/131977
- van Dokkum, P. G. (2001). Cosmic-Ray Rejection by Laplacian Edge Detection. *Publications of the Astronomical Society
  of the Pacific*, 113, 1420. doi:10.1086/323894

Not checked against Crossref (no DOI): Lupton et al. 2001, the SDSS imaging pipelines (ASP Conf. Ser.), the origin of
HSC's cosmic-ray test, cited here only through Bosch et al. 2018. Damiani et al. 1997 (*ApJ* 483, 350,
doi:10.1086/304217, Crossref-checked) is named in Q3 but not relied on.

Documentation pages, fetched 2026-12-07:

- PSFEx, "Working" (psfex.readthedocs.io)
- SExtractor, "Position and shape" (sextractor.readthedocs.io)
- photutils DAOStarFinder and IRAFStarFinder (docs.astropy.org/projects/photutils)
- IRAF `starfind` and `psfmeasure` help (iraf.readthedocs.io)

Local sources:

- PixInsight PCL release 2026-09-27: `StarDetector.{h,cpp}`, `PSFEstimator.cpp`, `PSFFit.cpp`, `PSFSignalEstimator.cpp`
- Siril 2a724774d: `src/algos/star_finder.c`, `src/core/settings.c`
- rustafits 456fa4d: `src/star_measure/seeds.rs`, `fit.rs`
- the earlier note `.superpowers/sdd/2026-10-07-one-star-path-plan-a/task-11b-research-RS2-local-sources.md`
