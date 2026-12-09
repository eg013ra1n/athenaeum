# Star detection: the reference programs read again for P's seven weak points

Research R5 for starloom issue #5, 2026-12-09. Research only: no detector code was written and no program was run
except two Python checks on data that already exists. The handoff is
`.superpowers/sdd/2026-12-06-starloom-issues-4-5/task-R5-handoff-r1.md`. It follows R4
(`2026-12-07-star-detection.md`) and the decision of 2026-12-08 that the detector of record is **P**: production's
whole detection (pass 1 on the 3×3 median plane → field width → pass 2 on the raw plane → knot tests, K 6;
rustafits `main` 456fa4d, `src/star_measure/seeds.rs`).

How to read it: a number with a file name was measured. *estimate* marks my own arithmetic or reading, which nothing
has measured. Other programs' methods are described with file:line; no code is reproduced. PixInsight, Siril, ASTAP
and photutils were read by me. astrometry.net, PHD2, N.I.N.A., SExtractor, sep and astroscrappy were read by two
read-only agents; I spot-checked four of their citations. The checks' outputs are
`~/.athenaeum-acc/detect-bench/r5/hotrule.txt` and `evmask.txt` (scripts beside them).

## Decisions

| # | Weak point | Decision | Origin and licence | Status |
| ---- | ---- | ---- | ---- | ---- |
| 1 | Hot pixels, pairs, cosmic rays | A per-pixel **event mask**, built once per white plane before pass 2. A pixel is an event when it stands 5 local σ above the median of its 8 neighbours AND those neighbours, without their largest, hold less than half of what the narrowest star (FWHM 1.0 px) must put there. Events are in-painted (median of 8) on the plane that pass 2, the width reads, the centroid and the knot tests use; the fit sees them as absent. | Own code from the method (van Dokkum 2001; Siril and PHD2 read) | Checked on real data (section 2); not enough alone for D2 |
| 2 | Saturated stars | One candidate per clipped plateau (as today), plus a **saddle rule near a plateau only**: a seed within the plateau star's own reach stands only when the filtered plane drops by K_s σ between it and the plateau. | Take the rule, rewritten in Rust, from astrometry.net `util/dpeaks.c` (BSD-3 file header) | *estimate*; arm S |
| 3 | Wide stars (12–25 px) | No new arm. Reported by T3 only. The saddle rule of row 2 is tried on pass-2 super-pixel seeds only if arm S is in cost. | — | Report only |
| 4 | OSC | Arm: detection on the **sliding 2×2 mean** of the mosaic at full resolution (each window holds R + 2G + B). Control: today's G1 + G2 sum at pitch 2 px. | Take, rewritten in Rust, from PHD2 `image_math.cpp` (BSD-3) | *estimate*; arm O, judged on Markarian |
| 5 | Seed positions | An iterated **Gaussian-windowed centroid** on the in-painted plane replaces the box centroid: window σ from the field width, radius 4 σ, at most 16 steps, stop under 10⁻⁴ px. | Own code from the method (SExtractor `winpos.c` GPL and sep LGPL read only; N.I.N.A.'s MPL variant read) | Arm C, judged by D4 |
| 6 | Cost of refused seeds | No own arm. It is measured again after arm 1. No sharpness test is added as a seed refusal: both tried here cost real stars. | — | Follows arm 1 |
| 7 | Crowded faint cells | No change. No reference does better without a tree, and the tree was measured out as an arm. | — | Report only |
| 8 | App option: hot-pixel map from the matched master dark | Weighed in section 4. It removes the repeating hot pixels at no cost in stars. It is the owner's decision. | Precedent: PHD2 defect map, Siril, SExtractor weight maps | Owner |

**Controller review (2026-12-09).** The plan of section 5 is approved with four changes:
- **Arm M changes detection only.** The fit of record keeps reading the raw plane with its own clipping; the mask is
  not handed to it. A fit change is its own arm, judged on the fit bars.
- **Rows 2 and 4 are own code.** The saddle rule is written from Lang et al. (2010) and Magnier et al. (2020), with
  `dpeaks.c` cited as read (its file header is BSD-3 but the packaged work is GPL-3+). The sliding 2×2 mean is a
  plain box sum, written as our own, with PHD2 cited as precedent. Detection only: the fit stays on the green sites
  (owner ruling).
- **Step 0 runs alone, first**, as its own phase. Arm M follows only if step 0 does not reopen the root cause.
- **Row 8 goes to the owner after arm M**, with the numbers that remain (what the mask leaves on raw lights, and
  what the dark map would remove of it).

Three findings that change the picture, all from section 2:
- **The raw darks show no inter-pixel halo.** Round isolated hot pixels above 300 σ the cross neighbours hold 0.2 %
  of the peak at the 95th percentile. The E0b reading ("the ring test passes them: the camera has a halo") does not
  hold on the darks themselves.
- **Hot pixels pass today's neighbour rule by noise and by sitting on real signal.** Of the fixed hot pixels that
  pass it on a raw light, 70 % have a peak under 15 σ. At that height 0.15 × peak is 1–2 σ, and two of four
  neighbours clear it by chance.
- **In my stand-in for pass 2 on a raw light, seeds on fixed hot pixels are a minority** (21–47 per Mpx of
  535–1 264). The stand-in is not P. So E5 starts with the direct check on P itself (section 5, step 0).

## 1. What each program does for the seven points

Commits and licences: PixInsight PCL 1.9.x `StarDetector.cpp` (PCL licence, read only); Siril 2a724774d (GPL-3);
ASTAP 874d15a (MPL-2.0); photutils 3.1.1 (BSD-3); astrometry.net baed34f (BSD-3 file headers; `util/ctmf.c` is GPL
and the packaged whole is GPL-3+); PHD2 9174a18 (BSD-3); N.I.N.A. 59f16f9 (MPL-2.0); SExtractor 90296de (GPL-3);
sep 1.4.1 tarball (LGPL-3 core); astroscrappy a5bcf00 (BSD-3).

### 1.1 Hot pixels, pairs, cosmic rays

| Program | Method | Where |
| ---- | ---- | ---- |
| PixInsight | 3×3 median of the whole image before the structure map (radius 1 default); structures of one pixel in width or height refused; an automatic minimum structure size from the clustering of all structure areas. | `StarDetector.cpp:67-76`, `:715-717`, `:851-880`; default `StarDetector.h:856` |
| Siril `findstar` | At least 3 of the 8 raw neighbours above median + 5 σ (8 of 8 on debayered data). Pre-fit checks: the two amplitude guesses and the left/right widths within a factor 2. | `star_finder.c:310-330`, `:514-516` |
| Siril cosmetic correction | A pixel is hot when it exceeds the median of its 24 neighbours (5×5, step 2 on CFA) by max(1, sig) × the average deviation AND the mean of its 8 neighbours is within half a deviation of that median. It is replaced by the mean. A second route reads deviant pixels from the master dark. | `cosmetic_correction.c:634-758`; `core/preprocess.c:389` |
| ASTAP | Two of four cross neighbours above 4 σ; in the HFD routine one lit pixel is "one hot pixel"; HFD must exceed 0.8. | `unit_star_align.pas:1470-1475`, `:1478`; `astap_main.pas` HFD, "check on hot pixels" |
| photutils `DAOStarFinder` | Sharpness = (peak − mean of the other kernel pixels) ÷ the fitted height; kept in 0.2–1.0. | `daofinder.py:270`, `sharpness` property |
| astrometry.net | Nothing. Only the σ 1 px smoothing; a lone pixel above about 14 σ passes (*estimate* by the reading agent). | `simplexy.c:278-323`, `simplexy.h:10-20` |
| PHD2 | 3×3 median before auto-find. A **defect map** from the master dark (dark minus its wide median, threshold in σ); each defect is replaced by the median of its 8 neighbours. A star of HFD under 1.5 is refused. | `star.cpp:733-752`, `:400-404`; `image_math.cpp:899-907`, `:982-986`, `:1148-1188` |
| N.I.N.A. | Optional median or blur on large images; a minimum blob size "to prevent hot pixels". | `StarDetection.cs:957-983`, `:105-109` |
| SExtractor, sep | No hot-pixel code at all. Minimum area (3 shipped, 5 in sep) after a 3×3 filter; known bad pixels go in through a weight map or mask. | `preflist.h:195`, `default.sex:15`; `weight.c:121-129`; sep `extract.c:172-203` |
| astroscrappy (L.A.Cosmic) | Laplacian of the 2× subsampled image over the noise above 4.5; kept as an event only when that is 5 times the fine structure (3×3 median minus the 7×7 median of it); neighbours grown at 0.3 × 4.5; up to 4 iterations. It needs gain, read noise and the sky level. Four full-frame medians per iteration. Nothing in code or docs covers stars under 2 px. | `astroscrappy.pyx:26-32`, `:224`, `:276-399` |

### 1.2 Saturated stars

| Program | Method | Where |
| ---- | ---- | ---- |
| Siril | A plateau is recognised (neighbours within 10 % of the range of the peak, above 70 % of the range), walked round its edge, and the candidate is put at its centre. A later candidate within 0.2 × the box radius of an earlier one is a duplicate. | `star_finder.c:48-49`, `:345-400`, `:147-159` |
| PixInsight | A local maximum counts only below 0.75 of the range, so a plateau gives no multiple maxima; a structure with more than one maximum is refused; peaks above `upperLimit` refused. | `StarDetector.cpp:215-232`, `:323-325`, `:787`; `StarDetector.h:867` |
| astrometry.net | No saturation test. The saddle rule does the work: peaks are taken faintest first; the cutout is thresholded at peak − 5 σ, never above 0.99 × peak; a peak that shares its island with a brighter peak is dropped. Equal plateau peaks therefore join into one. | `dpeaks.c:152-172`, `simplexy.h:10-20` |
| PHD2 | Flat-top test (the three highest values within 32/65535); auto-select refuses peaks above 90 % of the inferred clip level. | `star.cpp:422-446`, `:1022-1095` |
| SExtractor | Only a flag (`OBJ_SATUR`). Wing detections are merged by CLEAN: the brighter object's profile is extrapolated as a Moffat (β 1) and a fainter neighbour below it is absorbed. The amplitude comes from the isophotal flux, which clipping truncates (the agent's inference). | `analyse.c:596-597`; `clean.c:101-192` |
| sep, N.I.N.A., ASTAP | Nothing (ASTAP leaves saturated stars out of its HFD statistic). | — |

### 1.3 Wide stars

No program has a multi-scale detector. N.I.N.A. resizes the image to 1 552 px wide, or by a factor read from the
image scale (`StarDetection.cs:71-101`). astrometry.net rebins ×2 and retries only when it found nothing
(`image2xy.c:76-97`). PHD2 box-means ×2 under 0.6″/px (`star.cpp:758-777`). Siril keeps one 11×11 maximum per star
and sizes the fit box from the second-derivative zero crossings of the blurred profile (`star_finder.c:398-500`).
ASTAP drops a star as wide as its box (`astap_main.pas`, HFD: "star is equal or larger then box"). SExtractor stops
wing splits with the 0.5 % contrast rule and CLEAN (`refine.c:101-170`). P already runs pass 2 at the field width on
2×2 sums, which is more than any of them does.

### 1.4 OSC

| Program | Plane used for detection | Where |
| ---- | ---- | ---- |
| Siril | The mosaic with every non-green site filled from its adjacent green sites (weights 1 and 1/√2): a full-resolution green plane. | `image_format_fits.c:4315-4348`; `star_finder.c:1240-1245`, `:1373-1379` |
| PHD2 | A sliding 2×2 mean at full resolution. | `image_math.cpp:79-148` |
| ASTAP | 2×2 binning to mono. | `unit_astrometric_solving.pas:473-486` |
| N.I.N.A. | The debayered, stretched luminance. | `StarDetection.cs:61-67`, `:112-118` |
| astrometry.net, SExtractor, sep | Nothing: a mosaic is treated as mono. | — |

### 1.5 Seed positions

| Program | Method | Where |
| ---- | ---- | ---- |
| SExtractor, sep | Gaussian-windowed centroid: σ = half-light radius × 2/2.35, radius 4 σ, each step moves by twice the weighted mean offset, at most 16 steps, stop under 10⁻⁴ px. | `winpos.h:32-36`, `winpos.c:92-268`; sep `aperture.c:35-38` |
| N.I.N.A. | The same idea, 3 steps, stop at 0.01 px, window σ = max(r/2, 1). | `StarDetection.cs:131-139`, `:248-352` |
| astrometry.net | Parabola vertices along the three rows and three columns of the smoothed 3×3, two lines through them, intersected. | `dcen3x3.c:60-125` |
| photutils | Stetson's marginal Gaussian fits along x and y. | `daofinder.py:957-1040` |
| PixInsight | Barycentre of the structure's box after clipping at median + 1.5 σ; then a PSF fit. | `StarDetector.cpp:326-349`, `:511` |
| Siril, ASTAP, PHD2 | The fit itself (Siril); first moment above 3 σ (ASTAP, PHD2). | — |

P today: a first moment with weights max(d, 0) in a box of half-width ⌈F⌉ around the brightest pixel
(`seeds.rs:714-742`, called at `:960`). It has no window, so noise and neighbours pull it. That is the 0.11 px.

### 1.6 Cost and 1.7 crowded fields

Cheap tests first is common to all: PHD2 ranks 9×9 maxima and runs the full star test on the best 100
(`star.cpp:798-860`); Siril's pre-fit checks (`star_finder.c:514-516`) run before any fit. For crowding only
astrometry.net's saddle rule and SExtractor's tree exist; ASTAP, Siril and PHD2 keep one star per disc or box. P's
seeds already beat the best comparator in most crowded cells (`sa-matched.txt`, F = 5: 5 worse of 30).

## 2. Checks on existing data

Both scripts read only. Frame A is the reporter's raw light `LIGHT_Bubble Nebula_2026-10-11_23-08-29…0108.xisf`
(26 Mpx, mono), with three of his raw 300 s darks and T5's Gaia truth for the same frame. Set B is T6r, s01 and s02
of each width, with P's own seed lists (`sa/lists-t3/ours-Pseed/p-k6`). Candidates on frame A are my stand-in for
pass 2: maxima of a Gaussian matched filter at 1.5 px (the floor the app ends at) and at 3 px, K 6, then today's
neighbour rule on the brightest pixel. It is not P's code.

**The darks** (`hotrule.txt`). Fixed hot pixels, above 8 σ in each of three darks: 2 269 per Mpx. Cross neighbour ÷
peak for isolated ones: 95th percentile 0.023 at 30–100 σ, 0.0075 at 100–300 σ, 0.0023 above 300 σ. That is the
noise over the peak and nothing more.

**Seed refusal rules on frame A** (`hotrule.txt`, share refused among candidates that pass today's rule):

| Class (kernel 3 px) | n | 0.15 × peak only | ring under half the 1.0 px bound | DAOFIND sharpness > 1 | Siril's cosmetic rule |
| ---- | ---- | ---- | ---- | ---- | ---- |
| fixed hot, single | 445 | 16.6 % | 20.7 % | 89.2 % | 41.1 % |
| fixed hot, pair | 106 | 0.0 % | 15.1 % | 40.6 % | 20.8 % |
| Gaia star, SNR 7–10 | 291 | 0.0 % | 0.0 % | 56.7 % | 39.5 % |
| Gaia star, SNR 10–20 | 1 032 | 0.0 % | 0.0 % | 53.7 % | 34.8 % |
| Gaia star, SNR 20–50 | 936 | 0.7 % | 0.3 % | 41.5 % | 17.4 % |

DAOFIND's sharpness and Siril's cosmetic rule both refuse a third to a half of real stars here. The stars are wider
than the 5×5 the rules read, so a faint star's top pixel is a noise spike on a flat top and looks "sharp". Both are
refused as seed rules. The two geometric rules are safe for stars and remove only 15–21 % of the hot seeds that
are left, because those sit on real signal or passed by noise.

**The event mask** (`evmask.txt`). The geometric bound: for a pixel-integrated Gaussian of FWHM 1.0 px at any
sub-pixel phase, the 8 neighbours of the brightest pixel, without their largest, hold at least 0.511 of it (0.881
at 1.2 px, 1.547 at 1.5 px). Leaving the largest neighbour out is what lets both pixels of a pair be flagged. The
rule tested: pixel above 5 σ (pre-test, 1.25 % of the pixels); pixel − median of 8 above 5 × max(σ, the neighbours'
own scatter); neighbours without their largest, above the median of the 5×5 rim, under 0.5 × 0.511 of the pixel
above that rim.

| Frame A | Result |
| ---- | ---- |
| Fixed hot pixels flagged | 95.6 % of those above 7 σ of the light, 99.0 % above 20 σ, 99.6 % above 50 σ |
| Flagged pixels that are not in the darks | 2 250 per Mpx (non-repeating events; not classified further) |
| Gaia recall, kernel 3 px, raw → in-painted, SNR 3–5 / 5–7 / 7–10 / 10–20 / 20–50 / ≥ 50 | .314 .402 .566 .811 .902 .949 → .358 .451 .644 .903 .958 .961 |
| Gaia recall, kernel 1.5 px | .302 .303 .467 .804 .969 .971 → .302 .307 .468 .818 .985 .972 |
| Gaia stars whose brightest pixel within 2 px is a fixed hot pixel (where the width read is centred, `seeds.rs:86`) | 4.7 % → 1.2 % |
| Seeds per Mpx, kernel 1.5 px (Gaia / at a fixed hot pixel / other) | 185 / 46.6 / 1 032 → 187 / 38.5 / 933 |
| Time in numpy | 9 ms per Mpx |

| T6r | 1.2 px | 1.6 | 2 | 3 | 5 | 8 | 12 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Star peaks flagged, SNR < 10 | 6/512 | 1/493 | 1/478 | 3/459 | 0/414 | 1/409 | 1/379 |
| Star peaks flagged, SNR ≥ 10 | 0/602 | 0/621 | 0/643 | 0/669 | 2/687 | 0/709 | 4/720 |
| Hot singles ≥ 8 σ flagged, % | 95.1 | 94.8 | 92.4 | 90.1 | 94.5 | 94.6 | 92.3 |
| Pairs flagged, % | 81.4 | 80.1 | 74.6 | 68.1 | 80.4 | 79.1 | 72.0 |
| Clusters flagged, % | 39.8 | 41.9 | 31.4 | 28.6 | 49.0 | 44.7 | 31.6 |
| False seeds per Mpx, 3 px stand-in, raw → in-painted | 35 → 21 | 34 → 21 | 73 → 49 | 128 → 88 | 38 → 21 | 33 → 20 | 91 → 69 |
| Star recall at SNR ≥ 10 | .954 → .997 | .970 → .998 | .978 → .997 | .977 → .996 | .956 → .999 | .930 → .995 | .909 → .958 |

What this says:
- The mask costs no real star that either set can show, and it **raises** recall: a hot pixel beside a star moves
  the seed's brightest pixel or fails the star at the neighbour rule.
- It removes about a third of the stand-in's false seeds, not all. What is left: pairs and clusters it does not
  flag, and events under the 5 σ pre-test that add up inside the kernel. So the mask alone will not bring T6r to
  D2's 1 per Mpx. The dark-derived map (section 4) is the only thing that removes the repeating ones cleanly.
- The "at a fixed hot pixel" seeds on frame A barely fall, because most of them are real stars beyond the Gaia tier
  (G 17.8 on Bubble) that happen to hold a hot pixel. The label is positional. This number cannot judge the mask.

## 3. The choice per weak point, and why

**1. Hot pixels: the event mask.** It is the one variant that fixes the plane for every reader at once (pass 2, the
half-maximum reads, the centroid, the knot tests, the fit). It reads a pixel's own 5×5 and nothing else. It differs
from what was measured out: the 3×3 median changes every pixel and flattens sharp stars; the ring test asked whether
the rest of the core is significant in σ, which noise and real signal under the event satisfy; this rule asks
whether the pixel is sharper than a 1.0 px star can be, relative to its own neighbours. A5's event mask was E3's
largest gain (`progress.md`, E3) and was never tried on P. Cost in stars: none seen on Gaia truth (frame A) or on
1.2 px synthetic stars above SNR 10; 6 of 512 under SNR 10 at 1.2 px. Cost in time: one comparison per pixel and
the 5×5 work on about 1 % of them, *estimate* under 5 % of detection. Refused variants and why: L.A.Cosmic whole
(needs gain, read noise and sky; four medians per iteration; no guard for stars under 2 px); DAOFIND sharpness and
Siril's cosmetic rule as seed rules (table above); minimum area (costs faint sharp stars by construction);
PixInsight's automatic minimum size (reads the other stars, which the owner's rule forbids). On a debayered plane
the mask is not applied, as today's median is not.

**2. Saturated stars: a saddle rule near a plateau.** P already makes a clipped plateau one candidate
(`near_clip`, `seeds.rs:1610`). The 241–965 false per Mpx are halo and spike bumps round it. astrometry.net's rule
fits P best: a seed stands only when a path to the brighter peak has to drop K_s σ below it. Applied only to seeds
inside the reach of a saturation-plane component (reach read from that star's own profile, where it falls to the
threshold), it costs nothing elsewhere. Real companions of a saturated star survive when they are deep enough;
shallow ones are lost, which is the right side for a measurement list. Siril's plateau walk and PixInsight's 0.75
limit solve the plateau, which P has solved. CLEAN is GPL and its amplitude is wrong for clipped stars. K_s starts
at 4 (Magnier et al. 2020) and is set on T3's saturated family, odd seeds. *estimate*: no number here is measured.

**3. Wide stars: no arm.** No reference has a better method than P's pass at the field width, and no real wide-star
truth exists. Reported by T3. P's ν50 of 14+ at 12–25 px on T6r is partly hot pixels on wide wings (set B: the
"hot" seeds at 12–25 px sit on star wings), so arm 1 is re-read there before anything else is tried.

**4. OSC: the sliding 2×2 mean.** Today's G1 + G2 sum throws away half the light and samples at 2 px. Every 2×2
window of a Bayer mosaic holds one R, two G and one B site, so the sliding mean is flat-field-neutral, keeps all the
light and stays at 1 px pitch. Its noise correlation is known exactly (a 2×2 box), so the detection gain is derived,
not read. Siril's interpolated green keeps the 1 px pitch but only the green light, and a hot green pixel is spread
into four interpolated sites. N.I.N.A.'s debayer is a heavier version of the same mean. Risk: a star's colour
changes its sub-pixel centre between channels by chromatic shift; the position still comes from arm C on the chosen
plane. The event mask runs on the mosaic per colour lattice (step 2, as Siril's cosmetic correction does on CFA)
before the mean. Judged on Markarian (T5), where P loses 5 of 6 isolated bins.

**5. Positions: the windowed centroid.** It is the method behind the comparators' 0.02–0.05 px. Window σ = the
field width ÷ 2.355, started at the seed, on the in-painted plane. E3 wrote one on the diag branch
(`progress.md`, E3) with the same constants; it is reused. The 3×3 parabola of astrometry.net is cheaper and good
at 2–4 px, and poor on wide and undersampled stars. Cost: about 5 small window sums per seed, *estimate* 1–2 % of
detection at 9 000 seeds.

**6. Cost.** The 60–90 % `NarrowerThanPixel` share on the reporter's frames is measured again after arm 1. If it
stays high, the cheap pre-fit read is the ring ÷ block ratio of section 2 used as an order (fit the stars first),
never as a refusal.

**7. Crowded faint cells.** Left alone.

## 4. The app-level option: a hot-pixel map from the matched master dark

Athenaeum's catalog knows each light's matched master dark. A map made from it (dark minus its wide median, above a
threshold in σ, as PHD2's defect map and Siril's dark route do) would mark the repeating hot pixels as absent before
Analysis reads a raw light.

- **What it fixes:** 2 269 fixed hot pixels per Mpx on the reporter's camera (above 8 σ in three darks), including
  the pairs and clusters the event mask misses and the faint ones under any single-frame test. It costs no star: a
  star never matches the map.
- **What it does not fix:** events that do not repeat. Dark A minus dark B still shows 1 759 single events per Mpx
  at K 8 (`progress.md`, controller check). Cosmic rays. Frames with no matched dark. Stacking reads calibrated
  lights, where the dark is already subtracted; there the map would be the cosmetic map the calibration writes.
- **What it costs:** a new product of the master library (a map per master, its identity in the measurement's
  hash), a read of it in Analysis, and a rule for lights whose dark is missing or was rebuilt. It ties a
  measurement to the calibration match, which Analysis does not depend on today.
- **My reading:** the event mask goes first because it needs nothing from the app and serves every frame. The map
  is the complete answer for raw lights. Whether Analysis may depend on the matched dark is a product decision and
  is the owner's.

## 5. The plan for E5

One implementer at a time, on rustafits `diag/one-yardstick`, each arm behind the diag feature until accepted.

| Step | What | Judged by | Stops when |
| ---- | ---- | ---- | ---- |
| 0 | **Direct mechanism check, no detector change.** The probe dumps P's seeds, pass-1 seeds and half-maximum reads on the reporter's three raw lights. Each is classed against the dark map and T5's Gaia list (the WCS applies to the raw frame). | Shares of seeds and of width reads that sit on a fixed hot pixel; the width mode with those reads left out | Hot pixels turn out not to drive the floor: the root cause is re-opened before any arm |
| 1 | **Arm M:** the event mask before pass 2, the reads, the centroid, the knots; masked pixels absent in the fit. | Real truth first: D6 at matched T7 false rates on the five T5 sets (no cell worse than P); the raw Bubble frames (field width off the floor, Gaia recall not lower); then D2 at seed level per kind on T6r and T3 cosmic; D3 against P on T3 1.2–2 px | Any D6 cell falls outside the Wilson interval: the rule's θ or z is traced on that cell, once; a second failure ends the arm |
| 2 | **Arm C:** the windowed centroid. | D4 on T1/T3 (0.11 → the comparators' 0.02–0.05 px MAD); registration residual on B7's frames | D4 unchanged at narrow widths: the 3×3 parabola is the fallback under 3 px |
| 3 | **Arm S:** the saddle rule near plateaus. | T3 saturated family (241–965 → the best comparator's 0.6–7 per Mpx is the aim); T5 recall within the reach of saturated Gaia stars, reported | Real companions lost on T5 beyond the comparators' loss |
| 4 | **Arm O:** the sliding 2×2 mean for OSC. | Markarian D6 (isolated and crowded) against the G1 + G2 control and sep; T3 osc ladder second | No bin gained on Markarian: the control stays |
| 5 | Judgment run | B6 (whole measure ≤ ×1.10 on the dense frames, quiet machine); the fit-of-record bars B1, B2, B4, B7 unchanged; identity off/on | Any bar fails: the arm that moved it is removed |

Rules for the phase: real truth ranks first and a T3 gain with a T5 loss is refused; one setting for all widths;
no arm tunes a threshold on even seeds; the fit of record is not touched; wide stars and crowded cells are
reported, not ranked. What ends E5 early: step 0 contradicting the root cause, or arm M failing D6 twice.

## 6. What is not known

- Step 0 is not done. My stand-in is not P; whether hot pixels drive the 1.5 px floor through the seeds or through
  the width reads is open. The 4.7 % of stars with a hot pixel at the read centre does not look enough by itself.
- The 2 250 flagged pixels per Mpx that are not in the darks were not classified. Some are noise spikes on bright
  wings; in-painting them is harmless for detection, and the fit never sees the in-painted plane.
- Arms S, O and C carry no measurement from this job.
- The mask's θ (half the 1.0 px bound) and z (5) were set once, before the result, and not swept.
- astrometry.net's files are BSD-3 by header while the packaged work is GPL-3+. The saddle rule is small and is
  described in Lang et al. (2010); if the owner prefers, it is written from the paper and the file is only cited.

## References

Papers (methods; DOIs as checked for R4 where marked there):
- Stetson, P. B. (1987). DAOPHOT: A computer program for crowded-field stellar photometry. *Publications of the Astronomical Society of the Pacific*, 99, 191. doi:10.1086/131977 (sharpness, roundness, marginal centroid; through photutils)
- van Dokkum, P. G. (2001). Cosmic-Ray Rejection by Laplacian Edge Detection. *Publications of the Astronomical Society of the Pacific*, 113, 1420. doi:10.1086/323894
- Rhoads, J. E. (2000). Cosmic-Ray Rejection by Linear Filtering of Single Images. *Publications of the Astronomical Society of the Pacific*, 112, 703. doi:10.1086/316559
- Bertin, E., & Arnouts, S. (1996). SExtractor: Software for source extraction. *Astronomy and Astrophysics Supplement Series*, 117, 393. doi:10.1051/aas:1996164 (deblending, CLEAN; the windowed centroid is in the SExtractor manual and `winpos.c`)
- Barbary, K. (2016). SEP: Source Extractor as a library. *Journal of Open Source Software*, 1, 58. doi:10.21105/joss.00058
- Lang, D., Hogg, D. W., Mierle, K., Blanton, M., & Roweis, S. (2010). Astrometry.net: Blind astrometric calibration of arbitrary astronomical images. *The Astronomical Journal*, 139, 1782. doi:10.1088/0004-6256/139/5/1782 (the saddle rule)
- Magnier, E. A., Sweeney, W. E., Chambers, K. C., Flewelling, H. A., et al. (2020). Pan-STARRS Pixel Analysis: Source Detection and Characterization. *The Astrophysical Journal Supplement Series*, 251, 5. doi:10.3847/1538-4365/abb82c (saddle at 4 σ)
- Bosch, J., Armstrong, R., Bickerton, S., Furusawa, H., et al. (2018). The Hyper Suprime-Cam software pipeline. *Publications of the Astronomical Society of Japan*, 70, S5. doi:10.1093/pasj/psx080 ("no pixel sharper than the PSF allows"; saturated footprints)
- McCully, C., Crawford, S., Kovacs, G., Tollerud, E., et al. (2018). astropy/astroscrappy: v1.0.5. *Zenodo* (software record; DOI not checked, not read; the code was)
- Zackay, B., & Ofek, E. O. (2017). How to COADD Images. I. *The Astrophysical Journal*, 836, 187. doi:10.3847/1538-4357/836/2/187

Not found: a published method for detection on an undemosaiced CFA plane, or for false detections round saturated
stars, beyond the pipeline papers above. Sections 1.2 and 1.4 rest on the programs' code.

Programs, methods only (files and commits in section 1): PixInsight PCL `StarDetector.cpp` / `.h`; Siril
`star_finder.c`, `cosmetic_correction.c`, `image_format_fits.c`; ASTAP `unit_star_align.pas`, `astap_main.pas`,
`unit_astrometric_solving.pas`; photutils `detection/daofinder.py`; astrometry.net `util/simplexy.c`, `dpeaks.c`,
`dcen3x3.c`, `image2xy.c`; PHD2 `src/star.cpp`, `image_math.cpp`; N.I.N.A. `NINA.Image/ImageAnalysis/StarDetection.cs`;
SExtractor `src/clean.c`, `refine.c`, `winpos.c`, `weight.c`; sep `src/extract.c`, `aperture.c`; astroscrappy
`astroscrappy.pyx`.
