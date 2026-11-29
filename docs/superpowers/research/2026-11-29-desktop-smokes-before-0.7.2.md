# Desktop smokes before 0.7.2 (2026-11-29)

The owed desktop checks of `open-items.md`, run by Claude in the real Tauri window (`npm run tauri dev`, main `825c20a2`)
on a COPY of the dev data tree (`ATHENAEUM_APP_DATA_DIR`; account and sync settings removed, monitoring off, stacking
folders in the job folder). The owner's dev catalog was not touched. The window was driven by real OS pointer and key
events (CGEvent / System Events) and read from screenshots. MCP calls went through the real `athenaeum-mcp` bridge from a
small stdio client, one bridge process per call (so every `plan_status` came over another connection than its plan).
Test files were own copies under the job folder: two byte copies of set-184 lights (duplicates), two set-184 lights with
IMAGETYP / OBJECT blanked, one set-221 frame with a `MY-TEMP` card.

## Passed

| Check (open-items entry) | What was seen |
| ---- | ---- |
| Solve pane (Solve verification) | Set 231 frame `…01-25-40…0007` re-solved in 0.56 s; pane `Confidence: odds 10^826 to 1`, `Inliers: 284 / 480`; a 2026-11-21 row reads `Confidence: —`, `Inliers: 157`. |
| Stack in the desktop window (Starloom phase 0) | Set 231 after Find Calibration (4 of 4 lights linked to darks and flats): run #10 done in 47 s, master `LDN_1272_NoFilter_osc_180s_3x.fits` on the result card with its preview; Blink of a selection opens aligned and switches to the originals. |
| S3 Black Hole plan (MCP M2) | Window opened by itself and the app came to the front; only the copies marked, the originals "Stays", bytes compared; untick a group → "1 of 4 files marked · 49.8 MB"; a scrim click did nothing; Escape → `plan_status` "cancelled in Athenaeum's window; nothing changed"; the Black Hole tab lists the applied copy with source `assistant`; Restore brings it back. |
| S7 changed on disk (MCP M2) | `touch` of one planned copy before Apply → report "1 applied" and "1 skipped: changed on disk since the plan (modified time)". |
| S9 Apply and rescan (MCP M3) | Frame-type fill by the user's word (`light`), then an object fill (`Alnitak`): 2 + 2 applied with `override = 1`; files touched and rescanned (`processed 2`): the values stayed. A second plan waits behind the first plan's report. |
| S10 the panel (MCP M3) | Sidebar "Plate solve (assistant) 1/2" with ×; the set page "Plate solve started from the assistant — 1 of 2 … Cancel"; a Plate Solve clicked in the window meanwhile → toast "Plate solve not started". |
| S12′ (MCP smoke fixes) | `list_operations(kind = "mcp_plan_apply")` over the copy's logs lists the Black Hole apply, both metadata applies and the solve apply with their plan ids; the cancelled plan is absent. |
| FITS keywords §9.4, desktop | `+ keyword` MY-TEMP; a real-pointer drag moved it ahead of CCD-TEMP; counter "1296 frames … Sensor temperature 1 · Filter 1295"; per-field confirm; Apply took 0.87 s over 40 490 frames (log `header fallbacks applied`, `by_field ccdTemp=1 filter=1295`); the metadata pane reads CCD-TEMP −12.5; Export writes only the changed field; a wrong-format file → "FITS keywords not imported"; Reset all, then Import → "CCD-TEMP, DET-TEMP → MY-TEMP, CCD-TEMP, DET-TEMP". |
| Move removes the folders it empties, same disk | F6 of `night/` (a subfolder with a file, an empty subfolder) → the tree with the empty subfolder at the destination, the source gone; log `file_op emptied source folders removed` count 3, kept 0. |

## Findings

- **A frame dropped by the minimum weight still reads Included** (fixed the same day in a2df0b2a; re-checked in the window: run #11 shows it Excluded with "channel weight 0.000 below the minimum weight 0.005", chips "Included 3 · Excluded by the run 1"). Set 231 frame `…01-25-40` is trailed (long vertical
  trails in Blink; Analysis says `Trailed`). Integrate dropped it (`droppedBelowMinWeight: 1`, the master is `3x`, the
  card says "3 frames"), but `stacking_run_frames.included = 1`, and the Frames table and Blink show it `Included` with
  "Included 4 · Excluded by the run 0".
- **A plane with no fitted star averages in as zero.** The same frame fitted 0 of 9000 stars in G and B (refused
  `trailed`) and 4323 in R, where no star was refused as trailed. The Frames table shows FWHM 0.45 px (the mean of 1.36,
  0 and 0) and Seeds 0; the result card shows "SNR gain 0.80 / — / —" (`snrGain` [0.80, 0, 0], master PSF SNR R 0.015
  against G 29.1 and B 17.1).
- **A good frame that does not solve.** Set 231 frame `…04-45-52…0056` (the stack's own reference, 5449 stars fitted,
  FWHM 1.80 px) is refused `MATCH_STARVED` twice: blind from the window (53.6 s), and with the header position from the
  assistant's plan. The funnel keeps `sel=72` of 600 detected, against `sel=361` on `…01-25-40`. The assistant's plan
  hints with the header RA/DEC (RA 89.5°, about 90° off the field at RA 0.6°), while a window solve of the same frame
  runs blind.
- **The calibration finder contradicts itself.** After Find Calibration on set 231 the dialog shows, in red, "Missing
  Calibration — Flats missing Dark/Bias: 4" and, in green, "Perfect! All frames have complete calibration with no
  warnings."
- **Move confirm says "Move 1 items?"**
- **The dev catalog's stacking and transfer folders still point at the calib-geometry acceptance folder**
  (`/Volumes/bigbase3/athenaeum-acc-geom-2026-10-25/…`, global `stacking.working_dir` / `output_dir` and
  `sync.outgoing_staging_dir` / `incoming_working_dir`); that registry row expired on 2026-11-14.
- **Vite logs "<button> cannot be a descendant of <button>"** at startup (React nesting warning; the page was not found).
- **The 0.7.1 residue is real.** The copy showed "1295 frames read differently under these rules: Filter 1295" before
  any change: the release-note line asking users to apply the FITS keywords once after the update is needed.

## Not run

The refusal on purpose with a wrong scale hint (`NOT_CONFIDENT` / `TOO_FEW_MATCHED` as warnings); a set re-solving once
under the new recipe; focus and the one-second arming of Apply (screenshots show neither); Escape during a chip drag and
the arrow keys; the Exposure / Camera keyword Apply; the web build; Windows and Linux; Claude desktop (П2′, S6, S11);
Move to a NAS and with the folder open in Finder; the transparency loss in the project tables and the frame panel
(set 231 holds one night, so no reference; one zero point, 18.73 from 2145 stars, on `…04-52-46`).

## Second round, the same evening (the 0.7.2 checks Claude can run alone)

| Check | What was seen |
| ---- | ---- |
| Update over migrated cache rows (before the release) | A copy of the RELEASE data tree; the installed 0.7.1 stacked set 231 in its layout; the current build on the same copy recomputed every stage once, replaced and removed the old frame-level files; the next run: calibrate 1 ms, measure 1 ms, no fan-out, 11.6 s against 44 s. |
| Two-pass decision cache | `two-pass decision reused`; Register 0.67 s against 2.69 s. |
| Cost of the clear-sky reference (before the release) | A stress copy with 32 635 measured lights of one camera (5× the largest real one): the reference read adds 0.15–0.17 s to `get_frame_set_detail` (Caldwell 7, 11 155 frames: 0.81–0.83 s against 0.64–0.66 s without current zero points), under the 0.3 s bar. |
| FITS keywords: Escape and arrows, Exposure and Camera | Escape mid-drag puts the chip back and saves nothing; Left/Right on a focused chip move and save it. CAMERAID ahead of INSTRUME: 5 403 frames, 132 calibration sets regrouped, 1 278 light links dropped; frame sets, nights and sessions unchanged in count and every session's camera equals its members'. |
| Dark guard on set 182 | The per-group lines and the rejected-low lines, as specified; every group writes a master today. |
| Manual-link note | `Another offset` on the cards, the link written, the warning toast. |
| Reference strip, star across tabs, aligned Blink | As specified (set 182 run #8 and #10; set 194). |
| Move to the NAS | The tree with its empty subfolder on the NAS, the source gone. |

New findings: XISF keyword values keep their XML escapes (`&amp;` in a camera name after Camera read CAMERAID); a frame
of a group skipped for too few frames reads Included; the Results selection stays on the older run (reproduced on a
second set). Not reached: the `NOT_CONFIDENT` / `TOO_FEW_MATCHED` warning form; a dark-caused skipped group; a healthy
short-narrowband or OSC-narrowband set; the Finder-open `kept > 0` case.
