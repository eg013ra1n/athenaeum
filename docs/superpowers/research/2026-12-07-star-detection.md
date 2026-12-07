# Star detection: the detector and the benchmark that has to prove it

Research R4 for starloom issues #4 and #5, 2026-12-07. Research and design only: no code was written, nothing was
built or run. The handoff is `.superpowers/sdd/2026-12-06-starloom-issues-4-5/task-R4-handoff-r1.md`. It reopens
decision A of `2026-12-07-one-yardstick-star-measurement.md` (R3), which took today's pass 1 as the detector without
measuring it. Everything else in R3 stands.

How to read it: a number with a file name was measured in this job. *estimate* marks my own arithmetic, which nothing
has measured yet. Our code was read on rustafits `main` (`src/star_measure/seeds.rs`). PixInsight, Siril and ASTAP
were read in their sources by a read-only agent (file:line in its report, summarised in section 2); their methods are
described and no code is reproduced. Papers were gathered by two read-only agents; section 9 says which were read.

## Decisions

| # | Question | Decision | Status |
| ---- | ---- | ---- | ---- |
| 1 | The detector | A fixed bank of five matched filters one octave apart (1.5, 3, 6, 12, 24 px), run on every frame; each candidate keeps the scale where its own signal-to-noise is highest. | Design; arm A3 against the control A0 |
| 2 | Single-pixel events | The 3×3 median goes. A candidate must still be significant with its brightest pixel left out (the ring test). | Design; the median's loss on sharp stars is *estimate*, measured first |
| 3 | Threshold | K per scale against the larger of the propagated pixel noise and the local scatter of that scale's own response. Start at K = 6 everywhere. | Design; K is set by measured false detections |
| 4 | Close pairs, spikes, flat tops | Two maxima are two stars only when the saddle between them is significantly lower than the fainter one. A saturated plateau is one candidate. | Design |
| 5 | Nebula and gradients | Zero-sum kernels remove what is smooth at each scale; a line test removes ridges. Knots the size of a star stay candidates and are refused by the fit. | Design; the main open risk |
| 6 | OSC | Detection on the native green lattice (pitch 1.41 px) as the arm; the G1 + G2 sum (pitch 2 px) is the control. | Experiment |
| 7 | Fit cap (owner ruling of 2026-12-07) | The detector ranks: unsaturated, unblended, by matched signal-to-noise, drawn evenly over the frame. | Design |
| 8 | The proof | Completeness at an equal false-detection rate, per star width, against five programs, on truth that no program made. | Design; bars in section 6 |
| 9 | Where it lives | Detector: rustafits `star_measure`. Harness: athenaeum-lab `star-lab` (`bin/detect_bench.py`, `starlab/detectors.py`). | T1 agrees |

The rule that stays: one list per frame, yes/no selection only. The bank is the same for every frame. A candidate's
scale is its own, read from its own pixels. It is never pooled, voted or reported as a frame width, and no fit reads
another star's scale. M2a and M3 measured out a *frame* width taken from a bank ("nebula wins wide rungs", `neb3`
20.7 px of 3.0). This design has no frame width to win.

## 1. Why pass 1 is reopened

**What pass 1 is** (`seeds.rs`): the 128 px mesh background is subtracted; on a white plane a 3×3 median is taken;
one Gaussian matched filter of FWHM 3 px runs on the median plane; local maxima (3×3) above K = 6 times the
propagated filter noise are candidates; each must have two cross-neighbours above min(K σ, 0.15 × peak) on the raw
plane; the position is a centroid in a 7×7 box.

**Finding 1: the kernel is matched to one width.** For Gaussians of width a (kernel) and b (star) the matched filter
keeps 2ab/(a²+b²) of the best possible signal-to-noise (Zackay & Ofek 2017, Eq. 31). With a 3 px kernel:

| Star FWHM, px | 1.2 | 2 | 3 | 5 | 9 | 14 | 18 | 25 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Signal-to-noise kept | 0.69 | 0.92 | 1.00 | 0.88 | 0.60 | 0.41 | 0.32 | 0.24 |

This is measured, too: pass 1's recall on M2b's wide scenes (`m2b-recall.txt`, 10 seeds) is 0.82 / 0.73 at
integrated SNR 10–20 for 14 / 18 px stars, and 0.94 / 0.89 / 0.80 at SNR 20–40 for 14 / 18 / 22 px. Those are stars
the one-yardstick fit lets vote (ν ≥ 20), lost before the fit. The reporter's failing frames are 6–9 px with 50 to 570
stars; a C11 frame is 8 px.

**Finding 2: the median removes sharp stars** (*estimate*, from pixel integrals of a Gaussian; not measured). A
3×3 median keeps the fifth largest of nine values:

| Star | Raw peak pixel, share of flux | Same pixel after the median | Kept |
| ---- | ---- | ---- | ---- |
| FWHM 1.2 px, centred on a pixel | 0.45 | 0.11 | 24 % |
| FWHM 1.2 px, centred on a pixel corner (four equal pixels) | 0.23 | 0.01 | about 5 % |
| FWHM 2.0 px, centred | 0.20 | 0.11 | 54 % |

The code's own test says the same thing from the other side: `median3_removes_events_up_to_four_pixels`. A 1.2 px
star on a pixel corner *is* a four-pixel event. Today this is hidden, because pass 2 runs on the raw plane at the
field width and finds those stars again. R3 deletes pass 2. With pass 1 alone, a 1.2 px star would need *estimate*
3 to 10 times the flux that an optimal detector needs, and a 2 px star about 1.5 times. Many amateur frames sit at
1.5–3 px.

**Finding 3: what the median is for can be had cheaper.** D1's contaminant is the single pixel: 1 400–1 800 per Mpx
above 7 σ. The physical difference from a star is in the neighbours. A pixel-integrated star of FWHM 1.2 px always
has its four edge neighbours at 24 % of its peak or more (1.0 px: 15.7 %, which is `HOT_PIXEL_NEIGHBOUR_RATIO`); a
hot pixel has none. The SDSS and HSC pipelines use this ("no pixel is sharper than the PSF allows", Bosch et al. 2018
§4.4), and Rhoads (2000) shows the optimal filter for it is the PSF minus a delta. A test on the neighbours alone
costs a star only its one brightest pixel, not its whole core (section 4, step 4).

**Conclusion.** Pass 1 is safe and proven against outliers, and it is far from the best at both ends of the width
range. It stays as the control arm A0. The benchmark decides; nothing here is decided blind.

## 2. The methods, compared

| Method | Source | What it thresholds | Width needed in advance | Strong at | Weak at | Cost |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Matched filter, one kernel | Zackay & Ofek 2017; Bosch et al. 2018 §4.7 (5 σ on the PSF-smoothed image); Lang et al. 2010 | Filter response in σ | Yes (or fixed) | The optimum for faint isolated stars of that width | Other widths: 2ab/(a²+b²) | 1 pass |
| DAOFIND | Stetson 1987; photutils `DAOStarFinder` | Response of a zero-sum truncated Gaussian, plus sharpness and roundness | Yes | Flat or sloped sky drops out; sharpness refuses hot pixels and blobs | One width per run; undersampled and soft stars fail sharpness | 1 pass |
| Filtered threshold + connected area + multi-threshold tree | Bertin & Arnouts 1996 (SExtractor); Barbary 2016 (sep) | Area of connected pixels above a level | No | Everything bright; deblending by 32 levels, contrast 0.005 | Faint sharp stars fail the minimum area; halos and spikes shred; a 64 px mesh eats soft stars | 1 pass + labelling |
| Peaks + significant saddle | Lang et al. 2010 (saddle 3 σ in the paper, 5 σ in the code); Magnier et al. 2020 (4 σ) | Peak, and the drop to the saddle | Fixed kernel | Close pairs without a tree; no noise bumps on bright stars | The fixed kernel | 1 pass |
| À trous wavelets, multiresolution support, vision model | Starck & Murtagh 1994; Starck, Murtagh & Bijaoui 1995; Bijaoui & Rué 1995 | k σ_j per scale, objects linked across scales | No | Every width at 88–93 % of the matched optimum (computed by the agent); band-pass removes sky | Negative rings round bright stars; wrong σ_j on correlated noise; a lone pixel is strong at scales 1–2 | 5–6 full-size passes |
| Scale-normalised Laplacian, difference of Gaussians | Lindeberg 1998; Lowe 2004 | Extrema over position and scale | No | A width per blob; the edge test refuses lines | Not in noise units; nebula gives coarse extrema; fails under about 1.7 px | pyramid, about 1.4 passes |
| Find, fit, subtract, find | Stetson 1987; Schechter, Mateo & Saha 1993 | Residual after model subtraction | PSF model | Truly crowded fields | Needs the PSF; several fits per star | several passes |
| False discovery rate | Miller et al. 2001; Hopkins et al. 2002 | A threshold chosen per frame | — | An honest false fraction | Up to 5 % false by design; peak statistics differ from pixel statistics (Vio & Andreani 2016) | none |
| Morphology, max-tree | Akhlaghi & Ichikawa 2015; Teeninga et al. 2016; Haigh et al. 2021 | Regions | No | Faint diffuse light | Erosion deletes faint compact stars | heavy |
| Neural | Vafaei Sadr et al. 2019 | Learned | Training set | Its training data | No stated false rate; weights to ship; not reproducible bit for bit | heavy |

**What the three programs do** (sources read; INF = inferred, not run):

| Program | Detection in one line | Where it fails |
| ---- | ---- | ---- |
| PixInsight `StarDetector` (PCL 1.9.5) | 3×3 median; minus a 33 px Gaussian (5 "layers" is this kernel size, not a wavelet stack); binarised at median + 3 σ; structures scanned to rectangles; refused when more than one 5×5 local maximum, when coverage is under 0.31, or on a peak-SNR and kurtosis rule | INF: 15–25 px stars lose 60–80 % of their peak to the high-pass and show several maxima; faint 1–2 px stars go with the median and the automatic size cut; both members of a close pair are dropped; bright knots skip the kurtosis test |
| Siril `findstar` (1.4.x) | Blur σ 2 px; a peak of the *blurred* plane above 5 σ of the *raw* noise; local maximum in 11×11; 3 of 8 raw neighbours above the threshold | A 1.2 px star needs a raw peak near 60–85 σ (`oy-siril-compare.md`); one candidate per 11×11 box; soft faint stars lost to the noisy width guess |
| ASTAP | A raw pixel above a global background on a ladder of levels; two cross-neighbours above 4 σ; HFD in a box of radius 14; a 3 × HFD exclusion disc | INF: stars wider than the box are dropped (15–25 px); one global background; no shape test, trails pass; the default list stops at 500 stars |

None of the three runs a filter matched to the star, and none uses the star-minus-its-peak test. That is the room.

## 3. The hard cases

| Case | One 3 px kernel + median (A0) | Octave bank, ring test, saddle rule (A3) | Area + tree (sep) | PixInsight | Siril | ASTAP |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Stars at 1.2–2 px | weak (median) | near optimal above about 8 σ | bright only | weak | weak | fair |
| Stars at 14–25 px | 0.41–0.24 of optimal | 0.94 or better | good if the mesh is large | weak | good | dropped |
| Single-pixel events | removed | refused by the ring test | fail the area | removed | refused | refused |
| An event on a soft star's peak | star kept | star kept | star kept | star kept | start value inflated | star kept |
| Events of 2–4 pixels | removed | **stay candidates** | pass at area 3–5 | mostly removed | pass | pass |
| Nebula knots, galaxy cores | few (narrow kernel) | candidates at their own scale; left to the fit | all detected | bright ones pass | pass if symmetric | pass if compact |
| Gradients, vignetting | mesh + noise map | the same + zero-sum kernels | mesh | high-pass | global level | global level |
| Close pairs | 3×3 maxima, merge at 1 px | saddle rule; one maximum under about 1.2 FWHM | tree | both dropped | one per box | one per disc |
| Saturated, spikes, halos | bumps can seed | plateau = one; bumps fail the saddle rule | shreds | kept | plateau walk | large ones dropped |
| Trails (all stars elongated) | found | found, at 0.7 of optimal | found | refused over 3.2 : 1 | refused by the fit | found |
| Satellite and cosmic-ray lines | chains of seeds | refused by the line test | long objects | refused | refused by the fit | pass |
| Frame edges | normalised over present pixels | the same; flagged when the window leaves the frame | flagged | refused | margin | 15 px margin |
| OSC mosaic | G1 + G2, then the median | native green lattice | none | none | interpolated green | channel 0 |

Limits that no single-frame detector removes, to be said plainly in the release notes:
- **A faint 1.2 px star and a hot pixel carry the same pixels.** They can be told apart only when a quarter of the
  peak clears the noise, so under a peak of roughly 10–15 σ the choice is to lose the star or keep the pixel. A dark
  or a hot-pixel map is the only cure. This design loses the star.
- **A 2–4 pixel event looks like an undersampled star** unless it is compared with the frame's other stars, which
  the ruling forbids. It becomes a candidate and the fit refuses it (`NarrowerThanPixel`, quality, ν).
- **Two equal stars closer than 0.85 FWHM have one maximum** (Sparrow 1916; Behboodian 1970); after a matched filter
  the limit is 1.2 FWHM, and 1.4 FWHM at 10 : 1 before smoothing. Such pairs are scored as blends, for every program.

## 4. The proposed detector

In order. Each numeric rule cites a paper or is marked as a value the experiment sets.

1. **Background and noise.** Kept as they are: the 128 px mesh and its noise map (Bertin & Arnouts 1996), the
   saturation plane. No median plane.
2. **The bank.** Five Gaussian kernels of FWHM 1.5, 3, 6, 12 and 24 px. The worst mismatch is √2, which keeps 0.943;
   stars of 1.06 to 34 px are covered at 94 % or better (2ab/(a²+b²)). Each kernel is made zero-sum over its
   footprint (Stetson 1987): at every position this is a least-squares fit of a star's height plus a constant local
   sky, so a flat or sloped background under the kernel gives nothing. The 6, 12 and 24 px kernels run on 2×2, 4×4
   and 8×8 block sums, as today's super-pixel pass does (the same least-squares terms on a coarser grid).
   Absent pixels stay out of the sums, as today.
3. **Threshold.** A candidate is a local maximum of a scale's response above K σ_j(x). σ_j(x) is the larger of
   (a) the propagated pixel-noise map times that kernel's gain, as today, and (b) the robust scatter of that scale's
   own response in a mesh cell. (b) matters at 6 px and wider, where flat-field residue and nebula make the noise
   non-white: there the clutter is the noise a star has to beat. K starts at 6 on every scale, the value Task 6a
   measured. In pure Gaussian noise the expected count of noise maxima is about 31 750 · ν · exp(−ν²/2) / s² per Mpx
   for a kernel of σ = s px (derived by the agent from Vio & Andreani 2016, Eq. 28, and the peak statistics of
   Bardeen et al. 1986; it gives 0.36 per Mpx at 5 σ and 3.5 at 4.5 σ for the 3 px kernel, against 0.56 and 3.42
   measured in the lab's threshold table). So K = 5 is possible only if real noise is that clean. The benchmark's
   false-detection tests set K; it is one number per scale for all frames.
4. **The ring test.** For each candidate the response is computed again with the brightest pixel of its core left
   out and the kernel renormalised. The candidate stands when that response is above K_r σ (K_r about 3.5, set by
   the dark-frame test). A lone pixel of any height fails. A soft star with an event on its peak passes on its own
   light, and the event cannot promote it. Cost of the test on a real star, *estimate*: 4 % of its signal at 3 px;
   at 1.2 px a centred star keeps 0.44, so centred stars between about 5.5 and 8 σ are lost. The median loses them up
   to about 25 σ.
5. **One candidate per star across scales.** Maxima at neighbouring scales within the finer scale's radius are one
   candidate; it keeps the scale of highest response in σ. This is the likelihood-ratio test over the unknown width,
   and Lindeberg's (1998) scale selection in noise units.
6. **The saddle rule.** Two maxima inside one connected region are separate stars only when the response at the
   saddle between them is lower than the fainter maximum by K_s local σ (4, from Magnier et al. 2020; Lang et al.
   2010 use 3 to 5) and the fainter holds at least 0.5 % of the pair's response (Bertin & Arnouts 1996). Otherwise
   the fainter is dropped. Local σ includes the star's own shot noise where the gain is known. This is what stops
   noise bumps on a 20 px star, on a halo or along a spike from becoming stars, and what lets a real pair through.
   The same number, a maximum's height above the saddle where it joins a brighter one, is its persistence
   (Edelsbrunner, Letscher & Zomorodian 2002); it needs one union-find pass over the pixels above threshold.
7. **Saturation.** A connected plateau at the clip level is one candidate at the plateau's centre, flagged
   saturated: kept for registration, out of the statistic and the flux sums (R3, section D).
8. **Lines.** A candidate whose response has principal curvatures in a ratio above 10 is a ridge: a satellite trail,
   a cosmic-ray track, a spike, a bleed column (Lowe 2004, r = 10). The ratio matches R3's post-fit axis ratio 0.3,
   so a frame of trailed stars keeps its stars.
9. **Position and signal.** The sub-pixel maximum of the response at the chosen scale, by a quadratic through the
   3×3 neighbours (Lowe 2004; Magnier et al. 2020). For a known profile in sky-limited noise the maximum of the
   matched filter is the maximum-likelihood position. Each candidate carries its position, its matched
   signal-to-noise ν_d, its scale index, and the flags saturated, edge and blended. The scale may start the fit's
   window (R3, section B, has the growth curve for that; the experiment says which start is better).
10. **Edge.** A candidate whose own window leaves the frame is flagged edge and is not fitted.

**Ranking for a fit cap** (owner ruling 2026-12-07: a cap is allowed where proven harmless per consumer). The
detector hands the list in this order and the cap takes the top N:
1. unsaturated, not edge, not blended first;
2. the frame is cut into a fixed grid (8×8, as `budget.rs` does) and stars are drawn round-robin from the cells, so
   the cap never empties a corner (tilt, field curvature and registration all need the corners);
3. inside a cell, by ν_d, highest first.
ν_d is an integrated signal, so the order does not prefer narrow stars over wide ones of the same flux, which a peak
order would do. Stars under the vote gate (ν < 20) come last: they cannot vote. Saturated stars are appended for
registration and are never fitted for the figure. The cap is on fits; the detected count shown to the user stays the
full count. Proof of "harmless": the frame figure and the registration residual with the cap against without, in the
benchmark's downstream rows.

**OSC.** The control is today's G1 + G2 sum with the bank at half scale. The arm is the bank on the native mosaic
with the green mask: the green sites are a square lattice turned 45° with pitch 1.41 px, against 2 px for the sum, so
a 2–3 px star is sampled twice as densely and the ring test has real neighbours (a star centred on a red or blue site
has four equal green neighbours and no peak pixel at all). The masked filter already exists (`has_neighbours` falls
back to diagonals on a checkerboard mask). Debayered and warped planes keep today's rule: the noise gain is read from
the plane's own correlation, and the ring test is not applied, because interpolation has already spread every event.

**Not in the design, and why.**
- A threshold chosen per frame by the false discovery rate: it admits a stated share of false stars by design, and
  the peak statistics it needs are not the pixel statistics (Vio & Andreani 2016). It is an arm of the threshold
  experiment only.
- Find, fit, subtract, find: it needs the profile, which the yardstick fits after detection. A globular's core is
  refused as blends by every consumer anyway.
- A neural detector: no stated false rate, weights to ship, and not ours to explain.

**The arms.**

| Arm | What | Expected strength | Expected failure | Cost, *estimate* (units of one full-size separable pass) |
| ---- | ---- | ---- | ---- | ---- |
| A0 | Today's pass 1 (control) | proven; no outliers | 1.2–2 px and 14–25 px stars | 1 + the median |
| A1 | A0 without the median, with the ring test | sharp stars back | wide stars as A0 | 1 |
| A2 | A1 + one second kernel at 12 px on 4×4 sums (R3's fallback) | most of the wide loss back | 6–9 px at 0.6–0.9; 25 px at 0.78 | 1.1 |
| A3 | The proposal: the five-kernel bank, ring, saddle, line | 0.94 or better at every width | nebula candidates at 12–24 px; 2–4 px events | 1.9 |
| A3-K | A3 with K per scale lowered to the measured false budget | deeper | false detections | 1.9 |
| A4 | sep, tuned (stands in for an area-and-tree arm; not built by us) | pairs | faint sharp stars | — |
| A5 | PixInsight, tuned (stands in for a structure-map arm) | — | — | — |

Today's detection is pass 1, pass 2 at the field width, the width reads and the knot metrics; A3 is *estimate* no
dearer than that, because four of its five kernels are small or run on block sums. Cost is measured first, on B6's
frames, before any accuracy work.

## 5. The benchmark: truth

A program is never the referee (the lab's doctrine). Truth is what was put in, or what a deeper measurement shows.

| Set | What | Truth | Exists? |
| ---- | ---- | ---- | ---- |
| T1 | Lab v2: 185 families, 444 images (`~/.athenaeum-acc/star-lab-v2`) | per-star CSV (x, y, flux, Fisher SNR, FWHM, β, `pair_id`, CRLB) and artefact lists (hot, cosmic) | yes |
| T2 | B1 scenes (45, `issue5-oy/b1-fits`) | per-star TSV with the contaminants classed | yes |
| T3 | **Detection ladder**, new: 9 widths (1.2, 1.6, 2, 3, 5, 8, 12, 18, 25 px) × Moffat β 2.5 and 4 × 10 seeds; star fluxes log-uniform over SNR 3 to 100; 1 600 events per Mpx; plus one scene each for a pair grid (0.6–3 FWHM × flux ratio 1, 3, 10), nebula (`neb3` style), gradient and vignetting, saturated stars with spikes and halos, trails, edges; all also as mosaics | generator | to build with `starlab` (lab v2 stops at 16 px and has few stars under SNR 5) |
| T4 | Injection into real frames (`manifests/inject.json`, 22 frames; `inject_mono`, `inject_mosaic`): synthetic stars of the frame's own width at SNR 3–100 on Horse C11, M42, the reporter's frames, Markarian mosaics. A few per cent of the frame's own star count per run (Stetson & Harris 1988; Suchyta et al. 2016) | the injected list only | tool exists |
| T5 | Real frames with Gaia: Markarian (33, WCS present), m101 (15), then m42, Bubble, Horse C11 by a hinted solve | Gaia positions at the frame's epoch | projector to write (T1: a core example on `zero_point::catalog_for_frame`) |
| T6 | Dark frames of the test cameras, minus their master dark, plus a synthetic sky's noise: real hot, warm and cosmic events, no stars | every detection is false | to assemble |
| T7 | Each real frame of T5 with its background-subtracted sign flipped | every detection is a noise false alarm (Serra, Jurek & Flöer 2012) | free |

Notes on Gaia truth (T5):
- It scores **recall and position only**. A detection with no Gaia match is "unmatched", never "false": galaxies,
  knots and hot pixels are not in Gaia (T1 says the same). False detections are scored on T1–T4, T6 and T7.
- The signal-to-noise axis is **not** the catalogue magnitude. A filter's flux cannot be predicted from G, BP and RP
  for narrowband at all. Each catalogue star's signal is measured by a forced aperture at its Gaia position (the
  zero-point code does this), on the frame's group master where one exists, scaled to the frame. Detection never
  enters that number.
- Gaia is complete to about G 19–20 away from crowding and misses pairs under 1.5″ (Fabricius et al. 2021;
  Cantat-Gaudin et al. 2023). Frames whose limit is deeper than Gaia's are scored only down to Gaia's.
- Matching is one-to-one, brightest first, radius max(1.5 px, 0.5 FWHM) (`starlab/match.py`). The chance-match rate
  1 − exp(−π r² n) is measured per frame by shifting the catalogue 25 px and matching again, and is reported.

## 6. The benchmark: metrics, comparators, bars

**Metrics.**
1. **Completeness** per cell of (true SNR bin × width bin): found / true, with a Wilson 95 % interval. Summaries
   ν50 and ν90, the SNR where completeness crosses 50 % and 90 %. The theoretical floor for a matched filter at
   threshold K is Φ(SNR − K): ν50 = K.
2. **False detections per Mpx by kind**: hot, cosmic, star wing, nebula, nothing (`classify_unmatched`), plus spike
   and halo, line, edge.
3. **The curve of the two**: each program's threshold is swept and completeness is plotted against false detections
   per Mpx. Programs are compared at the SAME false rate (1 per Mpx). This is the row that cannot be won by picking a
   lower threshold.
4. **Centroid error** of matched stars against truth, as a ratio to the Cramér–Rao bound in the truth CSV (sky
   limited, a Gaussian star: 0.60 × FWHM / SNR; King 1983; Mendez, Silva & Lobos 2013; Winick 1986 for pixels).
5. **Close pairs**: share of pairs returned as two, as one, as none, per separation in FWHM and flux ratio.
6. **Downstream**: the frame FWHM's error through the one fit with each detector's list; registration (inliers,
   residual, frames that fail) on the sparse and hard frames; both with and without the fit cap.
7. **Cost**: ms per Mpx, median of 3, quiet machine.

**Comparators**, each as shipped and as tuned. Tuning is done on the odd-numbered seeds and scored on the even ones,
and the settings are printed (Haigh et al. 2021 tune every tool by a stated procedure).

| Program | As shipped | Tuned | Traps |
| ---- | ---- | ---- | ---- |
| Siril `findstar` | `setfindstar reset`, then `-moffat` | `-sigma`, `-radius`, `-relax` swept | the list is after its fit; Y from the bottom, half-pixel origin |
| PixInsight `StarDetector` | defaults (5 layers, sensitivity 0.5) | `structureLayers` 6–7 on soft frames, `hotPixelFilterRadius` 0 and `minStructureSize` 1 on sharp ones, sensitivity swept | flux includes the pedestal; one instance; the owner's licence |
| ASTAP | `-extract 10 -s 100000` | `-extract 7` | default stops at 500 stars; minimum size comes from the GUI's saved settings; headless mode unverified (T1) |
| sep | mesh 64, threshold 1.5 σ, 3×3 kernel, area 5 | threshold swept, Gaussian kernel at the frame's width, area 3 | returns every object; a stated post-filter (flag 0, axis ratio) |
| photutils | `DAOStarFinder` at 5 σ, FWHM 3 | FWHM told from the truth (a gift no real user gets; it is the upper bound for a one-kernel finder) | version pinned; 3.x renamed parameters |
| SExtractor | `default.sex` | as sep | 1-based pixels |

Every list is converted to the lab's convention (0-based pixel centres, rows top down), calibrated on one B1 scene
with exact truth before any real row. The same edge margin is applied to every program.

**Bars proposed** (the controller approves them, by the owner's word of 2026-12-07; none is loosened after a result):

| id | Bar | Where |
| ---- | ---- | ---- |
| D1 | At 1 false detection per Mpx, ν50 and ν90 are not above the best comparator's (shipped or tuned) in ANY of the nine width bins. A difference inside both Wilson intervals is a tie. | T3, T4 |
| D2 | At shipped settings: at most 1 false detection per Mpx on every T1–T3 family and on T6, at most 0.5 on T7; and never more than the best comparator at its shipped settings. | T1–T3, T6, T7 |
| D3 | Against the control A0: completeness is not lower in any cell, on any family. | T1–T4 |
| D4 | Centroid error of matched stars at SNR ≥ 20: not above the best comparator's, and within 1.5 × the bound. | T1, T3 |
| D5 | Pairs at 1.5 FWHM or wider and flux ratio up to 3: returned as two at least as often as the best comparator; a pair returned as one is flagged blended at least as often. | T3 |
| D6 | Gaia recall per measured-SNR bin on every real set: not below the best comparator. | T5 |
| D7 | Downstream: R3's bars B1–B4 and B7 hold with the new list; no frame that registers today fails. | R3's sets |
| D8 | Detection wall time not above today's detection (pass 1 + pass 2 + reads + knots) on B6's frames; the whole measure inside B6. | B6 frames |

Reported, not judged: the comparison at each program's shipped settings (the number a user meets), nebula candidates
per frame on M42, LDN 1272 and Horse C11, and the fit cap's effect.

**Harness** (T1's proposal, adopted): athenaeum-lab `star-lab/bin/detect_bench.py`, `starlab/detectors.py` (one
adapter per program), `manifests/detect-bench.json`, results under `star-lab/results/detect-bench/`; the Gaia
projector is a core example in the athenaeum checkout. Job data under `~/.athenaeum-acc/detect-bench/` with a
registry row. One heavy process at a time; PixInsight and Siril never beside a probe.

## 7. Order of work

| Phase | What | Stops when |
| ---- | ---- | ---- |
| E0 | Build T3 and the adapters; calibrate pixel conventions on one B1 scene; run A0 and the comparators as shipped | — |
| E1 | Probe code for A1, A2, A3 on a rustafits diag branch behind a feature; cost on B6's frames first | A3 over D8 with block sums: fall back to A2 and say so |
| E2 | The curve (metric 3) for every arm and program on T3; set K, K_r, K_s on the odd seeds | no arm meets D1: the owner is told which bins lose and to whom |
| E3 | T1, T2, T4, T6, T7 for the winning arm; then T5 | D2 or D3 fails: the cell is traced before any tuning |
| E4 | Downstream rows with R3's fit, with and without the cap | D7 |

## 8. Owner questions

1. **Publishing the comparison.** The benchmark names PixInsight, Siril, ASTAP, SExtractor and photutils, with
   versions and settings. May its tables be published with the release (docs site, release notes), PixInsight's
   numbers included? If yes, the frames and truth lists that can be shared should be published too, so anyone can
   repeat it.
2. **Faint sharp stars against hot pixels.** On undersampled frames the detector will give up stars below about 8 σ
   that sit exactly on one pixel, so that no hot pixel is taken for a star. The other choice finds them and takes hot
   pixels with them. Is "never a hot pixel" the right side?
3. **The fit cap and the count on screen.** With a cap, a frame shows two numbers: stars detected and stars
   measured. Should the frame's "stars" stay the detected count (it does not change with the cap)?
4. **Installing the comparison programs** on the dev Mac: a Python environment with sep and photutils under
   `~/.athenaeum-acc/`, and SExtractor from Homebrew. May the lab job install them after OY1 ends?
5. **The plate solver** keeps its own detector inside `solvemyastro` (R3 left it outside the ruling). Leave it, or
   plan to give it this detector once it has passed its bars?

## 9. References

DOIs were checked on Crossref (api.crossref.org) on 2026-12-07 by the two literature agents or by me; each returned
the title given. **Read** = the text was read in this pass (by an agent, through arXiv or the publisher).
**Not read** = cited for the method named beside it, from secondary sources or memory; to be read before a spec
quotes a number from it.

Read:
- Zackay, B., & Ofek, E. O. (2017). How to COADD Images. I. Optimal Source Detection and Photometry of Point Sources Using Ensembles of Images. *The Astrophysical Journal*, 836, 187. doi:10.3847/1538-4357/836/2/187
- Vio, R., & Andreani, P. (2016). The correct estimate of the probability of false detection of the matched filter in weak-signal detection problems. *Astronomy & Astrophysics*, 589, A20. doi:10.1051/0004-6361/201527463
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., et al. (2018). The Hyper Suprime-Cam software pipeline. *Publications of the Astronomical Society of Japan*, 70, S5. doi:10.1093/pasj/psx080
- Magnier, E. A., Sweeney, W. E., Chambers, K. C., Flewelling, H. A., et al. (2020). Pan-STARRS Pixel Analysis: Source Detection and Characterization. *The Astrophysical Journal Supplement Series*, 251, 5. doi:10.3847/1538-4365/abb82c
- van Dokkum, P. G. (2001). Cosmic-Ray Rejection by Laplacian Edge Detection. *Publications of the Astronomical Society of the Pacific*, 113, 1420. doi:10.1086/323894
- Rhoads, J. E. (2000). Cosmic-Ray Rejection by Linear Filtering of Single Images. *Publications of the Astronomical Society of the Pacific*, 112, 703. doi:10.1086/316559
- Miller, C. J., Genovese, C., Nichol, R. C., Wasserman, L., et al. (2001). Controlling the False-Discovery Rate in Astrophysical Data Analysis. *The Astronomical Journal*, 122, 3492. doi:10.1086/324109
- Hopkins, A. M., Miller, C. J., Connolly, A. J., Genovese, C., et al. (2002). A New Source Detection Algorithm Using the False-Discovery Rate. *The Astronomical Journal*, 123, 1086. doi:10.1086/338316
- Lang, D., Hogg, D. W., Mierle, K., Blanton, M., & Roweis, S. (2010). Astrometry.net: Blind astrometric calibration of arbitrary astronomical images. *The Astronomical Journal*, 139, 1782. doi:10.1088/0004-6256/139/5/1782
- Haigh, C., Chamba, N., Venhola, A., Peletier, R., et al. (2021). Optimising and comparing source-extraction tools using objective segmentation quality criteria. *Astronomy & Astrophysics*, 645, A107. doi:10.1051/0004-6361/201936561
- Akhlaghi, M., & Ichikawa, T. (2015). Noise-based detection and segmentation of nebulous objects. *The Astrophysical Journal Supplement Series*, 220, 1. doi:10.1088/0067-0049/220/1/1
- Fabricius, C., Luri, X., Arenou, F., Babusiaux, C., et al. (2021). Gaia Early Data Release 3: Catalogue validation. *Astronomy & Astrophysics*, 649, A5. doi:10.1051/0004-6361/202039834
- Cantat-Gaudin, T., Fouesneau, M., Rix, H.-W., Brown, A. G. A., et al. (2023). An empirical model of the Gaia DR3 selection function. *Astronomy & Astrophysics*, 669, A55. doi:10.1051/0004-6361/202244784
- Suchyta, E., Huff, E. M., Aleksić, J., Melchior, P., et al. (2016). No galaxy left behind: accurate measurements with the faintest objects in the Dark Energy Survey. *Monthly Notices of the Royal Astronomical Society*, 457, 786. doi:10.1093/mnras/stv2953 (abstract)
- Mendez, R. A., Silva, J. F., & Lobos, R. (2013). Analysis and Interpretation of the Cramér-Rao Lower-Bound in Astrometry: One-Dimensional Case. *Publications of the Astronomical Society of the Pacific*, 125, 580. doi:10.1086/671126 (abstract)
- Vafaei Sadr, A., Vos, E. E., Bassett, B. A., Hosenie, Z., et al. (2019). DeepSource: point source detection using deep learning. *Monthly Notices of the Royal Astronomical Society*, 484, 2793. doi:10.1093/mnras/stz131 (abstract)

Not read (DOI checked):
- Stetson, P. B. (1987). DAOPHOT: A computer program for crowded-field stellar photometry. *Publications of the Astronomical Society of the Pacific*, 99, 191. doi:10.1086/131977 (through the IRAF `daofind` help and photutils)
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement Series*, 117, 393. doi:10.1051/aas:1996164 (through the SExtractor and sep documentation)
- Barbary, K. (2016). SEP: Source Extractor as a library. *Journal of Open Source Software*, 1, 58. doi:10.21105/joss.00058
- Starck, J.-L., Murtagh, F., & Bijaoui, A. (1995). Multiresolution Support Applied to Image Filtering and Restoration. *Graphical Models and Image Processing*, 57, 420. doi:10.1006/gmip.1995.1036
- Bijaoui, A., & Rué, F. (1995). A multiscale vision model adapted to the astronomical images. *Signal Processing*, 46, 345. doi:10.1016/0165-1684(95)00093-4
- Starck, J.-L., & Murtagh, F. (1998). Automatic Noise Estimation from the Multiresolution Support. *Publications of the Astronomical Society of the Pacific*, 110, 193. doi:10.1086/316124
- Lindeberg, T. (1998). Feature Detection with Automatic Scale Selection. *International Journal of Computer Vision*, 30, 79. doi:10.1023/A:1008045108935
- Lowe, D. G. (2004). Distinctive Image Features from Scale-Invariant Keypoints. *International Journal of Computer Vision*, 60, 91. doi:10.1023/B:VISI.0000029664.99615.94
- Schechter, P. L., Mateo, M., & Saha, A. (1993). DOPHOT, a CCD photometry program: Description and tests. *Publications of the Astronomical Society of the Pacific*, 105, 1342. doi:10.1086/133316
- Bardeen, J. M., Bond, J. R., Kaiser, N., & Szalay, A. S. (1986). The statistics of peaks of Gaussian random fields. *The Astrophysical Journal*, 304, 15. doi:10.1086/164143
- Edelsbrunner, H., Letscher, D., & Zomorodian, A. (2002). Topological Persistence and Simplification. *Discrete & Computational Geometry*, 28, 511. doi:10.1007/s00454-002-2885-2
- Teeninga, P., Moschini, U., Trager, S. C., & Wilkinson, M. H. F. (2016). Statistical attribute filtering to detect faint extended astronomical sources. *Mathematical Morphology - Theory and Applications*, 1. doi:10.1515/mathm-2016-0006
- Sparrow, C. M. (1916). On Spectroscopic Resolving Power. *The Astrophysical Journal*, 44, 76. doi:10.1086/142271
- Behboodian, J. (1970). On the Modes of a Mixture of Two Normal Distributions. *Technometrics*, 12, 131. doi:10.1080/00401706.1970.10488640
- Stetson, P. B., & Harris, W. E. (1988). CCD photometry of the globular cluster M92. *The Astronomical Journal*, 96, 909. doi:10.1086/114856
- Serra, P., Jurek, R., & Flöer, L. (2012). Using Negative Detections to Estimate Source-Finder Reliability. *Publications of the Astronomical Society of Australia*, 29, 296. doi:10.1071/AS11065
- King, I. R. (1983). Accuracy of measurement of star images on a pixel array. *Publications of the Astronomical Society of the Pacific*, 95, 163. doi:10.1086/131139
- Winick, K. A. (1986). Cramér–Rao lower bounds on the performance of charge-coupled-device optical position estimators. *Journal of the Optical Society of America A*, 3, 1809. doi:10.1364/JOSAA.3.001809

No DOI, not checked: Starck, J.-L., & Murtagh, F. (1994). Image restoration with noise suppression using the wavelet
transform. *Astronomy and Astrophysics*, 288, 342.

Programs, methods only: PixInsight 1.9.5 (PCL `StarDetector.cpp` / `.h`), Siril (`star_finder.c`, tree 2a724774d;
the installed app is 1.4.4), ASTAP (`astap_main.pas`, `unit_stack.pas`, `unit_star_align.pas`), sep and photutils
3.1.1 (documentation). Not run in this pass.

## 10. What is not known yet

- Finding 2 (the median's loss on sharp stars) and every "kept" share in sections 1 and 4 are arithmetic on Gaussian
  stars. Lab v2's `sharp/*/f1.2`, `f1.6`, `f2.0` and `under` families measure them in phase E0 at no new cost.
- The predicted failures of PixInsight and ASTAP are read from their sources, not run.
- Nebula at the 12 and 24 px scales is where M2a and M3 found trouble. The design changes what that trouble can do
  (a candidate, not a frame width), not whether it appears.
- The false-alarm formula is a derivation checked against one lab table; real noise has heavier tails.
- Cost figures are counts of passes, not timings.
