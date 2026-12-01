# Mosaics, part 1: the mosaic object, detection and tile editing — design

Date: 2026-12-01. Status: draft for the owner's approval.

This is part 1 of a four-part program. The parts are brainstormed and built in order:

1. **This document:** the mosaic object, finding mosaics in the catalog, merging objects into a mosaic, and the Mosaic
   tab's frame view and editor. The view draws every frame and tile on a plain sky plane.
2. The Mosaic tab gains the Sky Chart background and each frame's real image drawn in place.
3. Export with a `TILE_<n>` level for WBPP, and stacking every tile.
4. A mosaic as a collaboration project, where members contribute to single tiles.

Findings for parts 2–4 that came up while brainstorming are kept in **Later parts** at the end, so they are not lost.

## Intent

A mosaic (panorama) is several overlapping fields shot to cover a target larger than one frame. The owner has mosaics in
the catalog, some built up over several years, and wants Athenaeum to know them as mosaics.

- A mosaic is a new kind of object (owner).
- A mosaic holds several objects, and each tile is its own ordinary object (owner).
  - Each tile is calibrated, stacked and exported like any object.
  - Assembling the tiles into one image happens in an external program (owner).
- Mosaics are found automatically from the Objects page (owner).
  - Mosaic tiles are usually shot at about the same focal length, with overlap (owner).

**Why it matters.** Today a mosaic is invisible, or worse, it is merged into one object. The current grouping threshold
is 3°, wider than the field of most rigs, so neighbouring tiles fall into one object:

- An object made of several tiles cannot be stacked: a stack registers every frame to one reference.
- It cannot be exported so that WBPP keeps the tiles apart.

## What the catalog holds today

Owner's catalog, read 2026-12-01:

| Case | What is there | What it shows |
| ---- | ---- | ---- |
| Veil, ASI2600MC Pro and Duo, 411–414 mm, 2022–2024 | Object #160 "Veil Pano" (custom, built by hand) holds at least 5 distinct pointings: the NINA 2×2 grid `NGC6960_1-1`, `1-2`, `2-1`, `2-2` (2023) and the 2022 framings `veil`, `veilup`, `veildown`. Object #259 holds `veilanlea` (2022), at the same centre as `veil` | Tiles are merged inside objects. One region is spread over two objects |
| Same Veil region over the years | `veil` 2022 at rotation 105°, `veilanlea` 2022 at −1° with the same centre, `NGC6960_1-1` 2023 0.5° away | One tile is shot at several rotations over several years |
| Veil 2024-07-06, ASI2600MC Duo | One frame per pointing, stepping about 0.9° in RA | Strays (a sweep or test shots) that must never become tiles |
| QHY268M 352 mm, 2023 | Folders "Heart Nebula" and "Soul Nebula" are both in object #225. Centres are 2.6° apart; the field is 3.8°×2.6° | Two targets whose fields overlap: by geometry this is a 2-panel mosaic |
| Western Veil, QHY268M 1014 mm | Object #194, inside the region of the 411 mm Veil | A different scale, so not a tile of the 411 mm mosaic |
| Heart, ASI183MM 141 mm, 2021 | 596 files in `Heart/Pane 1…7` (no Pane 5). They are WBPP outputs (`_c_lps_r.xisf`, calibrated and registered) with no IMAGETYP. They are in no object, and the raw subs are not in the catalog | Detection does not see them: they are not LIGHT and in no object. No new input path is built for them (my call). If the owner marks them LIGHT with the existing metadata tools and attests the object as calibrated externally, auto-generate puts them in objects and detection then finds them |
| NINA names | `NGC6960_1-2` (row-column), `Pane 3` | Tile labels and numbering are often already written by the capture program |

**A plate solve overwrites the frame's catalog coordinates.**

- `plate_solve/storage.rs::update_frame_from_solve` writes `ra`, `dec`, `rotation`, `objctra` and `objctdec` on
  the `frames` row.
- So for a solved frame, `frames.ra/dec` is where the frame really landed, not where the mount was pointed.
- The capture header is still in `fits_header.header`. Every one of the catalog's 40 468 files has one.

## Goals

- **Find mosaics in the catalog** from the Objects page:
  - the search takes the owner's parameters (overlap range, focal-length range, minimum per tile);
  - each candidate is shown as a schematic of its tiles;
  - one Apply reshapes the objects into tiles under a new mosaic.
- **Never let a drifted frame or a stray become a tile.** This holds for detection and for manual editing (owner).
- **Let dismissed candidates be shown again**, one at a time or all at once (owner).
- **Merge an object into a mosaic** with each frame placed in its tile, including new tiles (owner: "как будет
  происходить определение в какой тайл попадет снимок").
- **A view and edit mode** (owner):
  - see at once which frames sit in which tile and which ones sit wrong;
  - move frames between tiles by hand;
  - send frames to the Black Hole;
  - changes collect in a draft and are written only on Apply (owner, 2026-12-01).
- **Create and edit mosaics by hand** (owner: "аккуратно проработать ручное создание и редактирование тайлов"):
  - from objects;
  - by moving frames between tiles;
  - by merging and splitting tiles;
  - by adding or removing a tile.
- **Keep tiles ordinary objects.** Stacking, calibration matching, export, archive, the Sky Chart, MCP and the collab
  set-match suggestion keep working on a tile with no change.
- **Route new frames of later seasons** to their tile, never to a neighbouring tile.

## Non-goals (this part)

- The sky background and the frames' images drawn in place (part 2). Part 1 draws frames and tiles as shapes on a
  plain sky plane, and shows a selected frame's preview beside the view.
- Export with `TILE_<n>` and a "stack all tiles" action (part 3).
- Collab mosaic projects (part 4).
- Assembling a mosaic image. That stays in the external program (owner).
- Changing how `auto_generate_frame_sets` groups frames. It keeps its 3° threshold. Detection reshapes what it produced.
- Undo. Every edit is previewed before it is applied and recorded in the mosaic's history, but there is no undo button.

## Anti-goals

- A drifted frame, a stray single frame or a sweep becomes a tile.
- A tile's "find new frames", or the folder monitor, pulls a neighbouring tile's frames into it. That would happen today:
  both use the 3° grouping threshold around the set's centre.
- Detection silently moves frames: every change is a plan the owner applies.
- A tile number changes on its own. The number becomes a folder name (`TILE_<n>`) in part 3.

## Approaches

| | Approach | Trade-off |
| ---- | ---- | ---- |
| **A (picked by the owner)** | A new `mosaics` table. A tile is an ordinary `frames_set` row with a `mosaic_id`, a tile number and a label | The whole pipeline keeps working on tiles unchanged. New code: the mosaic API, detection, the mosaic card and page |
| B | The mosaic is itself a `frames_set` with a kind flag, and tiles are child sets | Rename, archive and the listing are reused. But dozens of readers treat any set as a set of frames (counts, stacking, export readiness, MCP, the Sky Chart): a set with no frames of its own shows "0 frames" everywhere or needs a guard everywhere — the class of the 2026-10-25 "0 frames · 1.7 h" bug |
| C | A mosaic as a tag on objects | Cheap, but no tile number, no mosaic page, no archiving as a unit |

Frame sets are not part of personal sync (no `frames_set` reader in `sync/`, `athenaeum-transfer`), so the new tables
are local. That holds for A and B alike.

## Terms

- **Intended pointing** of a frame: where the mount was sent, read from the capture header (see Detection, step 1).
- **Footprint:** the frame's field as a rectangle on the sky. Its size comes from the frame's field of view, and it is
  rotated by the frame's rotation when one is known.
- **Overlap** of two footprints: the area of their intersection divided by the area of the smaller one, in percent.
- **Core:** frames whose intended pointings lie close together — one place the mount held.
- **Tile:** one region of sky inside a mosaic.
  - Frames whose footprints overlap the tile by more than the upper overlap bound belong to it, whatever their
    rotation, camera or year. **Owner decision 2026-12-01: a tile is a region of sky, not a framing.**
  - The cost the owner accepted: WBPP crops a tile master to the area common to its framings. Veil at about 90°
    apart loses about a third.
  - The gain: the depth of every year adds up.
- **Candidate:** a mosaic proposed by detection, not yet created.

## Design

### 1. Data model (approach A)

New tables. Created in `db/schema.rs::init_db()`, idempotent like every other migration.

```sql
CREATE TABLE IF NOT EXISTS mosaics (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    next_tile_no INTEGER NOT NULL DEFAULT 1,  -- numbers are never reused, see §5
    -- The mosaic's own tile rule, copied from the parameters it was created with and edited only
    -- on the mosaic page. The new-frame routing (§6) and the drift guard (§5) read these, never the
    -- last-used dialog values, so trying other values in Find mosaics changes no existing mosaic.
    overlap_max_pct      REAL NOT NULL,
    min_frames_per_tile  INTEGER NOT NULL,
    min_minutes_per_tile REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS mosaic_log (           -- the History tab
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    mosaic_id   INTEGER NOT NULL REFERENCES mosaics(id) ON DELETE CASCADE,
    occurred_at TEXT NOT NULL,
    action      TEXT NOT NULL,      -- 'created_by_detection', 'created_from_objects', 'tile_added', 'frames_moved', …
    detail_json TEXT NOT NULL       -- tile numbers, frame counts, source and target object ids and names
);

CREATE TABLE IF NOT EXISTS mosaic_dismissals (    -- dismissed candidates, see §3 step 7
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    dismissed_at TEXT NOT NULL,
    label        TEXT NOT NULL,     -- the candidate's name when it was dismissed
    tiles_json   TEXT NOT NULL      -- per tile: centre ra/dec, field width/height, pixel scale
);
```

New columns on `frames_set`:

| Column | Holds |
| ---- | ---- |
| `mosaic_id INTEGER REFERENCES mosaics(id) ON DELETE SET NULL` | The mosaic this object is a tile of. NULL for an ordinary object |
| `tile_no INTEGER` | The tile number. Unique within a mosaic (partial unique index on `(mosaic_id, tile_no) WHERE mosaic_id IS NOT NULL`) |
| `tile_label TEXT` | The capture program's name for the tile when one was found (`1-2`, `Pane 3`), else NULL |

- A tile object is always custom (`is_custom = 1`). So `delete_auto_generated_frame_sets` never removes it, and
  auto-generate never touches its frames, because it only takes frames that are in no set.
- A mosaic's place on the Objects tabs is derived, not stored:
  - **Archive** when every tile is archived;
  - **WIP** otherwise.
- Archiving a mosaic archives every tile (§5).
- New model types (`Mosaic`, `MosaicSummary`, `MosaicDetail`, `MosaicCandidate`, `MosaicTileCandidate`,
  `MosaicDetectParams`, `MosaicLogEntry`, `MosaicDismissal`) use `#[serde(rename_all = "camelCase")]`, go into the
  `ts_export.rs` registry and are mirrored in `src/types/models.ts`.

### 2. Which frames are considered

Detection considers LIGHT frames that are members of non-archived objects with `mosaic_id IS NULL`.

- Frames in no object are not considered. They reach objects through auto-generate first.
- **A frame can be a member of more than one object today.**
  - `create_frame_set_from_selection` copies frames into a new set without taking them out of the old one.
  - The owner's catalog has 197 lights in both #109 "LDN 1272" and #204 "LDN1272-test".
- **Detection considers each frame once**, with the list of every considered object it is a member of.
- **A frame is in at most one tile of a mosaic** (owner, 2026-12-01). This is the hard rule: the same frame in two
  tiles would be exported into two `TILE_n` folders and integrated into two tile masters.
- **Other objects that hold a tile's frames keep them unless the owner takes them out** (owner, 2026-12-01).
  - The preview lists every source object with a switch, "Take frames out of <name>", on by default. With it on, a
    lumped object like "Veil Pano" is reshaped into the tiles.
  - The owner can turn it off for a deliberate copy like "LDN1272-test", which then keeps its frames.
  - A source that is a tile of the same mosaic has no switch: its frames always move, because of the hard rule.
  - The preview names every object that loses frames or is deleted.
- Memberships in archived objects are not read and not touched.
- A frame already in a tile is not considered for another mosaic (my call).
- A light in the Black Hole (`db::FRAME_NOT_IN_BLACK_HOLE_SQL`) is not counted.
- Neither is the unused copy of a frame held twice (`db::frame_is_used_copy_sql`).
- **Both of those still travel with their tile on Apply.**
  - They are members of the source object, placed by their own pointing.
  - They count toward no minimum, exactly as the set listing counts them today.
- A frame with no intended pointing or no field size is skipped. The candidate counts it as "skipped: no position" or
  "skipped: no field size".

**Every SQL statement over frame or object lists obeys the bound-parameter rule** (`db::MAX_BIND_PARAMS`,
`query_in_chunks` / `exec_in_chunks`, or `json_each` for a merge-sensitive list). Tests run under
`db::test_support::lower_variable_limit`. Veil alone is several hundred frames, and a whole-catalog detection reads
tens of thousands.

### 3. Detection

A pure function in a new core module `mosaic/` (`mosaic::detect`).

- Input: the frames of §2 with their headers, and `MosaicDetectParams`.
- Output: the candidates. It writes nothing.

**Parameters.** The owner sets them in the Find mosaics dialog. Last-used values are stored as JSON under the setting
`mosaic.detect` (generic `get_setting`/`set_setting`, like `skychart.view`). It is not a Settings-page item.

| Parameter | Default (my call) | Meaning |
| ---- | ---- | ---- |
| `overlapMinPct`, `overlapMaxPct` | 5, 50 | Neighbouring tiles overlap within this range. Overlap above `overlapMaxPct` means "the same tile" (owner: the overlap range is a search parameter) |
| `focalMinMm`, `focalMaxMm` | empty (any) | Only frames whose focal length lies in the range (owner) |
| `minFramesPerTile` | 5 | A core with fewer usable frames is not a tile |
| `minMinutesPerTile` | 30 | A core with less usable exposure is not a tile |

Two values are fixed in code, not in the dialog (my call):

- the scale tolerance between frames of one mosaic, ±10% of pixel scale;
- the core radius, 10% of the short side of the field.

**Step 1 — intended pointing, field and scale of each frame.**

- **Pointing:**
  - A frame with a `plate_solves` row: its capture header from `fits_header.header`, parsed by `athenaeum-fits` with
    the catalog's FITS keyword rules, the same reader and rules the scanner uses. The coordinate preference is the one
    `clustering` uses: numeric RA/DEC first, then OBJCTRA/OBJCTDEC.
  - A frame without a solve: `frames.ra/dec`, then `objctra/objctdec`. These still hold the header's values, or the
    user's own override.
  - A solved frame whose header has no position falls back to the solved centre, and the candidate notes it.
- **Why the header and not the solve:**
  - When guiding fails, the mount still reports the target, so the header says where the frame was meant to go.
  - Membership follows intent. A drifted frame stays in its tile.
  - The solve is for display and for showing drift (the Mosaic tab's Landed mode, §5a). It never moves a frame to
    another tile.
- **Field size and rotation:**
  - From the plate solve when there is one (`api::spatial::frame_fov`, CD branch). Drift does not change the size,
    and barely changes the rotation.
  - Otherwise from the header (`frame_fov`'s header branch, and the header rotation).
  - No rotation known: the footprint is axis-aligned.
- **Pixel scale:** the solve's `pixel_scale_arcsec`, else 206.265 · XPIXSZ / FOCALLEN.
  - Corrected 2026-12-01 at plan review: XPIXSZ already carries binning in this codebase (`plate_solve/hints.rs`).
    Multiplying by XBINNING would put a bin-2 frame at twice its true scale.
- **Focal length** for the range filter: FOCALLEN, including a solve-derived value.

**Step 2 — scale groups.** Frames are grouped by pixel scale within ±10%, seeded from the most common scale. Each group
is searched on its own. This keeps the 1014 mm Western Veil apart from the 411 mm Veil.

**Step 3 — cores.**

- Within a scale group, intended pointings are clustered by the seed-and-grow single link that
  `clustering::cluster_frames` uses. The radius is 10% of the group's median short field side.
- **One framing per core** (added 2026-12-01 at plan review).
  - A pointing cluster is split by orientation: rotation modulo 180°, 15° tolerance.
  - Frames with no rotation join the cluster's largest orientation group.
  - A core's rotation is the axial mean (modulo 180°), so a meridian flip keeps its framing.
  - A core's field is its own frames' median.
  - Without this, `veil` (105°) and `veilanlea` (−1°) at one centre would average into a box at 52° that no frame
    has. With it they are two cores, and step 4 joins them into one tile.
- A core whose usable frames meet both `minFramesPerTile` and `minMinutesPerTile` seeds a tile. Other cores do not.

**Step 4 — one region, one tile.** Seed cores are taken in order of usable exposure, largest first.

- **Joining:**
  - A core joins an existing tile when it overlaps **every** core already in that tile by more than `overlapMaxPct`.
  - When several tiles qualify, it joins the one with the largest minimum overlap.
  - Otherwise it starts a new tile; its first core is the tile's **anchor**.
- **Footprints:**
  - Each core's footprint is the group's median field, centred on the core's spherical-mean pointing and rotated by its
    circular-mean rotation.
  - Footprints are compared on the gnomonic (TAN) plane at the pair's midpoint, with convex-polygon intersection.
- **Why every core and not any core.** A single link would chain tiles through an intermediate framing.
  - Veil 2022 `veilup` overlaps both 2023 tiles `1-1` and `1-2` by more than 50%, while `1-1` and `1-2` overlap each
    other by about 37%.
  - With a single link, the two 2023 tiles would become one.
  - With this rule, two cores that are neighbours of each other never share a tile, and a framing between two tiles
    joins one of them.
- This is the owner's "a tile is a region of sky" rule: the Veil framings at 105°, −1° and 22° around one centre join
  one tile.
- Where a framing sits about halfway between two tiles, the 50% bound decides by a few percent. The candidate's
  schematic shows the result, and the owner moves frames by hand (§5) or changes the bound.

**Step 5 — everything else attaches or stays out.** A frame not in a seed core is handled by its own footprint:

- **Same region.** If it overlaps a tile's anchor footprint by more than `overlapMaxPct`, it joins the tile with the
  largest overlap.
- **Otherwise it stays where it is** and is listed in the candidate as "left out", with its reason (a pointing below
  the minimum). The 2024 single-frame sweep ends up here.
- **A stray never makes a tile.** Only seed cores make tiles.
- **Drift is caught twice.** Membership is by intended pointing, and only a seed core can make a tile.

**Step 6 — mosaics.**

- Tiles are nodes; two tiles are linked when their anchor footprints overlap by at least `overlapMinPct`.
  - Corrected 2026-12-01 at plan review: there is no upper bound here.
  - Step 4 already keeps distinct tiles apart, and two tiles' anchors can overlap above `overlapMaxPct`. In Veil, the
    `veilup` anchor overlaps `1-2` by about 54%; it is still a neighbour.
- A connected group of two or more tiles is a candidate.
- **A candidate that touches an existing mosaic is an extension instead.** That means a tile overlapping an existing
  tile of the same scale above the upper bound, or within the range.
  - It proposes "add N frames to tile k" or "add a new tile next to tile k".
  - New frames of a later season arrive this way when they did not come through §7.

**Step 7 — candidate names, numbers and dismissal.**

- **Tile label:**
  - the majority capture-program label among the tile's frames, read from OBJECT and then the file name;
  - patterns (case-insensitive): `<name>_<row>-<col>`, `Pane <n>`, `Panel <n>`, `Tile <n>`.
- **Proposed numbering** (my call):
  1. Every tile has a row-column label: by (row, col).
  2. Else every tile has a numbered label: by that number.
  3. Else by position: north to south in rows (a new row when the centres' Dec differs by more than half a field
     height), then east to west (RA descending), i.e. top-left first on a north-up image.
- **Mosaic name** (my call), the first that exists:
  1. the majority OBJECT with the panel suffix stripped (`NGC6960`);
  2. the name of the source object holding most of the frames, unless it is an `Unknown @ …` name;
  3. `Mosaic @ RA=…, Dec=…`.

  The owner can change it in the dialog before Apply.
- **Dismissal:**
  - Stores the candidate's tiles: centre, field, scale.
  - A later candidate counts as the dismissed one, and is hidden, when it has the same number of tiles, each matching a
    dismissed tile within 25% of the field side at the same scale.
  - A candidate that gained a tile is a new candidate and is shown (owner: "вдруг я случайно отклоню"; my rule for
    re-showing).
  - The dialog lists dismissed candidates under a "Show dismissed (N)" toggle, each with **Restore**, and has a
    **Reset all dismissed** action (owner).

**Performance.**

- Detection reads lights in bulk and parses only the stored headers of solved frames: 2 319 frames in the owner's
  catalog today.
- It should finish in seconds. Seed-and-grow is O(n²) per scale group, the same bound `clustering` documents.
- No progress events are required. The dialog shows a spinner. The builder adds an emitter if a real catalog takes
  longer than about 2 s.

### 4. Apply a candidate

`create_mosaic_from_candidate` takes the candidate as shown: tiles with frame ids and source object ids, the name and
the numbering.

- It runs in one `BEGIN IMMEDIATE` transaction, like `split_frame_set`. Any error rolls everything back.

1. **Compare and set.** The plan carries every (frame, object) membership it read. Apply refuses with "The catalog
   changed since the search — search again", and changes nothing, when:
   - any of those memberships is gone;
   - a considered frame gained a membership in another non-archived object;
   - an object of the plan is now in a mosaic or archived.
2. Insert the `mosaics` row, with the tile rule (`overlap_max_pct`, `min_frames_per_tile`, `min_minutes_per_tile`)
   copied from the search parameters.
3. **Each tile, in number order:**
   - **Reuse.** If one source object's members, all of them including Black Hole and duplicate copies, are exactly the
     tile's frames, that object becomes the tile: set `mosaic_id`, `tile_no`, `tile_label`, mark it custom.
     - It keeps its id, history, stacking config, registration reference, attestation and name.
     - An `Unknown @ …` name is renamed `<mosaic name> · Tile <n>`.
   - **New object.** Otherwise a new custom object is created for the tile, named `<mosaic name> · Tile <n>`, and the
     frames move into it.
     - A frame leaves each source object whose switch is on (§2); a source with the switch off keeps it.
     - The move uses the machinery `split_frame_set` uses: membership, nights re-derived by `sessions`, metadata and
       pointing by `frames_set_metadata`.
     - The new tile is attested as calibrated externally only when every object that gave it frames was attested
       (my call: the user's word about each source holds for the union, never for more).
     - A new object has no stacking config or registration reference. Those start from defaults.
4. **Source objects.**
   - Emptied: deleted the way `merge_frame_sets` deletes its source.
   - Left with frames ("left out" frames stay where they were): nights re-derived, metadata and pointing refreshed,
     marked custom.
5. Set `next_tile_no` past the highest number. Write a `mosaic_log` entry `created_by_detection` with per-tile frame
   counts and the source objects (ids and names).
6. Log `info` `"mosaic created"` with `mosaic_id`, `tiles`, `frames_moved`, `objects_reused`, `objects_created`,
   `objects_deleted`. The fields are new and go into the logging spec.

An extension candidate (§3 step 6) applies the same way into the existing mosaic, with the log action `extended`.

### 5. Manual creation and editing

Every operation:

- shows what will change (frames, tiles, objects) before it runs, in a `DialogShell` or in the Mosaic tab's draft
  (§5a);
- runs in one `BEGIN IMMEDIATE` transaction;
- writes a `mosaic_log` entry;
- ends in one `notify()` on failure, following the frontend rules;
- has a Tauri command and the matching Axum route (§8).

**Frame-level edits live in one place, the Mosaic tab's editor (§5a).**

- Moving frames, a new tile from frames, removing frames from the mosaic and the Black Hole all happen there.
- The tile's object page gets no extra frame actions (my call: one place, one draft).

**The drift guard (owner).**

- Any operation that makes a new tile checks it against the minimums:
  - in an existing mosaic, its stored `min_frames_per_tile` and `min_minutes_per_tile`;
  - for Create from objects, the dialog's values, which the new mosaic then stores.
- Below them the dialog warns, for example "3 frames · 15 min — looks like a drift, not a tile", and the owner must
  tick an explicit "Create the tile anyway" before Apply is enabled.
- The core accepts a `confirmedSmallTile: true` flag and refuses without it, so the web host cannot skip the guard.

| Operation | Where | Rule |
| ---- | ---- | ---- |
| Create a mosaic from objects | Objects page: multi-select, "Create mosaic" | Only non-archived objects outside any mosaic can be chosen. Each selected object becomes one tile as it is; no regrouping. A frame held by two of the selected objects is refused with both names, so it cannot sit in two tiles. Different scales are allowed by hand (owner: a detail tile at another focal length), with a warning when scales differ by more than ±10%. A tile that overlaps no other selected tile is accepted and marked **No overlap detected** (§5b). Drift guard per tile. Name proposed as in §3 step 7 |
| Merge an object into the mosaic | Drag an object card onto the mosaic card, or "Add frames from object…" on the mosaic page | Frames are placed tile by tile (below). The preview shows the result on the schematic: frames per tile, new tiles, frames left in the object. The emptied object is deleted as a merge deletes its source; a remnant stays an ordinary object. When no frame would land in a tile or a new tile, because the object does not overlap the mosaic, the preview says "No overlap detected with this mosaic" and offers the switch below |
| Add an object as one tile | A switch in the merge preview: "Add the whole object as one new tile" | The object becomes one tile as it is. A different scale is allowed by hand; same checks as Create from objects, including frames already in another tile of this mosaic |
| Merge tiles | Tiles tab row menu, or a tile selected in the Mosaic tab | Tile A's frames move into tile B; A's object is deleted as a merge deletes its source; A's number is retired |
| Make a tile its own object | Tiles tab row menu, or a tile selected in the Mosaic tab | The owner's "выделить отдельный тайл как отдельный объект": `mosaic_id`, `tile_no` and `tile_label` are cleared, and the object returns to the Objects grid with its frames, name, history and stacking config; its number is retired. Doing this to the last tile dissolves the mosaic |
| Delete a tile | Tiles tab row menu, or a tile selected in the Mosaic tab | The tile's object is deleted as `delete_frames_set` deletes an object today. Its frames stay in the catalog in no object, and the next auto-generate groups them again. The confirmation names the frame count. The number is retired; deleting the last tile deletes the mosaic |
| Renumber tiles | Mosaic page | Explicit only, with the warning "Export folders TILE_n will change" (part 3) |
| Rename | Mosaic page | |
| Edit the tile rule | Mosaic page | Changes `overlap_max_pct` and the minimums of this mosaic only; logged |
| Dissolve the mosaic | Mosaic page | Every tile becomes an ordinary object; the mosaic row and its log are deleted |
| Archive | Mosaic page | Sets the existing soft archive flag (`archive_frame_set`) on every tile in one transaction. There is no unarchive, as there is none for an object today. Move and ZIP and a zipped tile's Unarchive stay per tile, run from the tile's object page as today (my call) |

**Which tile a merged frame goes to.** The rule is the one new frames follow (§6), applied to every considered frame
of the object (§2: Black Hole lights and unused copies travel by their own pointing but count toward no minimum):

1. **An existing tile.** The frame goes there when its footprint, from intended pointing and field (§3 step 1),
   overlaps the tile's anchor footprint by more than the mosaic's `overlap_max_pct` at a scale within ±10%. When two
   tiles qualify, the larger overlap wins.
2. **A new tile.** The remaining frames are grouped into cores (§3 step 3). A core meets the mosaic's minimums and
   overlaps some tile's anchor within `[overlapMinPct, overlap_max_pct]`: it is proposed as a new tile, numbered from
   `next_tile_no`. `overlapMinPct` is the last-used dialog value. Several such cores that overlap each other above the
   bound form one new tile, by §3 step 4.
3. **Left in the object.** Everything else stays: strays, cores below the minimums, frames at another scale, frames
   with no position or field. The preview lists each with its reason.

The plan is applied like a detection candidate:

- compare-and-set on the memberships it read (§4 step 1);
- one transaction;
- a `mosaic_log` entry `object_merged`, with the per-tile counts.

**Numbers.**

- A tile number is never reused: `next_tile_no` only grows. A retired number leaves a gap (`Tile 1, 2, 4`), which
  keeps every later export folder stable.
- Renumber closes the gaps explicitly.
- The capture-program label is shown beside the number.

**Existing object operations on a tile object.**

- Rename works.
- Split works: the result is outside the mosaic.
- Delete works: it removes the tile. A mosaic left with no tiles is deleted.
- The Objects page drag-merge is not offered for tiles, since tiles are not on the grid.

### 5a. The Mosaic tab: view and edit

The owner asked to see which frames sit in which tile, to spot wrongly placed frames at a glance, and to move them or
send them to the Black Hole. The tab is on the mosaic page. Part 2 adds the sky background and the frames' images to
this same view.

```
Veil mosaic ›  [Tiles] [Mosaic] [History]                Position: [landed ▾]
┌───────────────────────────────────────────┬──────────────────────────┐
│   ●●●●●            ○○○○○                  │ ⚠ 7 frames off their tile│
│  ●●●●●● Tile 1    ○○○○○ Tile 3            │   [Select them]          │
│   ●●●●     ◉ ← ring: frame off its tile   │ Selected: 3              │
│   ▲▲▲▲             ■■■■                   │ [frame preview]          │
│  ▲▲▲▲▲ Tile 2     ■■■■■ Tile 4            │ Ha · 300 s · 2023-07-15  │
│   ▲▲▲     ░ grey: in the Black Hole       │ To tile [3 ▾]  New tile  │
│                                           │ Out of mosaic  Black Hole│
├───────────────────────────────────────────┴──────────────────────────┤
│ Draft: 3 → Tile 3 · 2 → Black Hole                  [Discard] [Apply] │
└──────────────────────────────────────────────────────────────────────┘
```

**The view.**

- The mosaic region is drawn on the gnomonic plane at the mosaic's centre, north up and east left.
- Each tile's anchor footprint is drawn as a numbered rectangle.
- Each frame is a dot at its centre, in its tile's colour.
  - Hovering draws the frame's footprint and shows its file name, filter, exposure, date and tile.
  - A click selects; a drag draws a selection rectangle; Shift adds to the selection.
- Lights in the Black Hole are grey dots, hidden by a toggle. The unused copy of a frame held twice is not drawn.
- The geometry (centres, footprint corners, anchors) comes from the backend in plane coordinates, so part 2's sky
  background and the find-mosaics schematic use the same numbers.

**Position switch.**

- **Landed:** where the plate solve put the frame, from its `plate_solves` row (centre and CD matrix). This shows
  frames that drifted.
  - A frame with no solve is drawn hollow at its aimed position.
  - "Solve N frames" starts the existing plate-solve batch for those frames.
- **Aimed:** the intended pointing (§3 step 1). This shows frames that were put in the wrong tile.
- Landed is the default.

**Off-tile frames.**

- A frame whose footprint, in the current position mode, overlaps its own tile's anchor by no more than the mosaic's
  `overlap_max_pct` gets a warning ring.
- The side panel counts them ("7 frames off their tile") and has "Select them".

**Side panel.**

- **The selected frame's preview**, from the app's existing frame preview rendering (the one Blink and the file browser
  use). This catches clouds, trails and wrong targets.
- **The selected tile's frame list:** file, filter, date, exposure, and the offset from the tile's anchor centre in
  percent of the field side (landed and aimed). It can be sorted by offset, filtered to off-tile frames only, and its
  selection is shared with the view.

**Edit actions on the selection.** Each one goes into the draft:

- **To tile N.**
- **New tile.** One new tile from the selection, with the drift guard: a checkbox in the draft bar confirms a tile below
  the mosaic's minimums.
- **Out of mosaic.** The frames go into one new ordinary object named `<mosaic name> · out of mosaic`, with nights
  re-derived. An object of that name made by an earlier Apply is not reused (my call).
- **Black Hole.** The existing Black Hole flow; restore from the Black Hole page.
- **A tile that the draft empties is removed** and its number retired. The draft bar says so.

**Tile actions.**

- Clicking a tile's rectangle selects the tile.
- Merge into tile N, Make it its own object and Delete (§5) then go into the same draft.
- The Tiles tab's row menu runs the same actions at once, each after a `DialogShell` confirmation. Both paths are one
  `apply_mosaic_edits` call; the Tiles tab sends a draft of one action.

**The draft (owner: changes collect, Apply writes them).**

- The view recolours frames at once. The bar lists the pending changes. Discard drops them.
- Leaving the tab with a draft asks to Apply or Discard.
- Apply sends the whole draft with the membership state it was built on, to `apply_mosaic_edits`:
  1. Compare-and-set on that state, refused with "The mosaic changed — reload" if it differs.
  2. One `BEGIN IMMEDIATE` transaction:
     - moves, new tiles, removed tiles, out-of-mosaic objects;
     - nights re-derived and metadata refreshed for every touched object;
     - one `mosaic_log` entry `edited` with the counts per change.
  3. After the commit, the Black Hole list goes through `api::black_hole::bulk_move_to_black_hole`. Its `from_where`
     names the mosaic editor. It emits `blackhole-changed` and notes the collab auto-publish change, as every Black Hole
     move does.
     - A black-holed light stays a member of its tile; it is only left out of use.
     - If this step fails, the membership changes stand and the failure is logged and notified.
- One Apply is one history entry.

### 5b. No overlap detected

Owner: a tile that does not overlap the rest of the mosaic stays in the mosaic and is marked. It is never refused or
removed on its own; the owner keeps it, makes it its own object, or deletes it (§5).

- **The rule.** A tile is marked **No overlap detected** when its anchor footprint (aimed geometry) overlaps no other
  tile's anchor at all. A mosaic of one tile marks that tile too.
  - It is computed whenever the mosaic is read (`get_mosaic_detail`, `get_mosaic_frames`, `get_mosaics`), never stored,
    so moving frames or adding a tile clears it on its own.
- **Where it shows:**
  - a chip on the tile's row in the Tiles tab;
  - a dashed rectangle with the chip in the Mosaic tab;
  - a "N tiles without overlap" line on the mosaic card;
  - the chip in the tile's breadcrumb on its object page.
- **The view.**
  - The Mosaic tab frames the largest group of tiles that overlap each other.
  - A tile outside that group, possibly far away on the sky, is not fitted into the view, which would shrink every
    other tile to dots.
  - It appears as an edge marker pointing toward it with its number and distance ("Tile 5 · 12° away"), and in the side
    panel. Clicking either centres the view on it.

### 6. New frames for an existing mosaic

`auto_merge::find_candidates_for_set` today proposes every unassigned light within the 3° grouping threshold of a set's
centre. Two callers use it:

- `find_new_frames_for_set` (the button);
- the folder monitor (`monitor/orchestrator.rs`, source `"monitor"`), which attaches candidates on its own.

This breaks a mosaic both ways:

- a tile would pull its neighbours' frames in;
- an ordinary object nearby would take a tile's frames — for example the remnant left after Apply, centred inside the
  mosaic, or Western Veil #194. The monitor's pass (`run_auto_merge_pass`) walks sets in list order, so which one wins
  is chance.

So the tile rule is catalog-wide (my call), in one function both callers use:

- **A tile's candidates.**
  - An unassigned light is a candidate for a tile when its footprint (intended pointing and field, §3 step 1) overlaps
    the tile's anchor footprint by more than the mosaic's stored `overlap_max_pct`, at a scale within ±10%.
  - The anchor is recomputed from the tile's members by §3 steps 1–4: the core with the most usable exposure.
  - When two tiles qualify, the one with the largest overlap wins.
- **Tiles claim first.**
  - A light that some tile claims is never a candidate for an ordinary object, in the button path and in the monitor's
    pass.
  - The monitor's pass handles tiles before ordinary objects.
- **Western Veil keeps its own frames.** A 1014 mm frame is not claimed by a 411 mm tile, because the scales differ.
- **Partial overlaps are not candidates.** Frames that overlap a tile only within the neighbour range are not
  candidates for it. Detection proposes them as a new tile (extension, §3 step 6).

### 7. Objects page and mosaic page

**Objects grid and table** (owner, 2026-12-01: tiles are shown only inside their mosaic).

- Objects with a `mosaic_id` are hidden from the grid and the table.
- Each mosaic shows one card in its derived tab: a schematic of its tile rectangles, the tile count, frames, hours and
  date range.
  - The counts use the same live member sums as object cards: Black Hole and duplicate copies are left out.
- Name search also matches tile objects. A match shows as `Tile 2 · Veil mosaic` and opens the tile.
- The existing filters (camera, filter, dates) apply to tiles. A mosaic shows when any of its tiles matches.

```
┌─────────────────────┐ ┌──────────────┐
│ ▦ Veil mosaic       │ │ M 31         │
│ ┌──┬──┐  4 tiles    │ │ 389 frames   │
│ ├──┼──┤  612 frames │ │ 32.4 h       │
│ └──┴──┘  51.0 h     │ └──────────────┘
└─────────────────────┘
```

**Find mosaics.**

- A toolbar action on the Objects page opens a `DialogShell` with:
  - the parameters of §3, prefilled from `mosaic.detect`;
  - a Search button;
  - the candidate list.
- Each candidate shows:
  - the schematic: tile rectangles on the gnomonic plane, numbered, coloured by the object the frames come from today;
  - its tiles with frames and hours per filter, camera and focal length;
  - "left out: N frames" with reasons, expandable, and the skipped counts;
  - an editable name;
  - Create and Dismiss.
- Extension candidates show which mosaic they extend.
- A "Show dismissed (N)" toggle lists dismissed candidates with Restore, plus **Reset all dismissed**.
- The schematic is a small SVG component in `src/components/mosaic/`. Part 2 draws the same footprints over the sky, so
  the projection and footprint geometry come from the backend (the candidate carries each tile's corner points), not
  from frontend math.

**Mosaic page.**

- Route `objects/mosaic/:id`.
- Header: name, tiles, frames, hours, date range.
- Part 1 tabs:
  - **Tiles:** a table with number, label, frames, hours per filter (to see which tiles need more depth), cameras,
    nights and a link to the tile's object page, plus the tile-level actions of §5.
  - **Mosaic:** the view and editor of §5a.
  - **History:** `mosaic_log`.
- Part 2 adds the sky background and images to the Mosaic tab; part 3 adds **Export**.

**Tile object page.** The existing `FrameSetDetail` gets only a breadcrumb `Veil mosaic › Tile 2 (1-2)`. Frame-level
edits are made in the Mosaic tab.

UI follows the frontend conventions: design tokens, `src/components/ui/` primitives, `lucide-react`, `notify()` on
failure only, and the StrictMode-safe listener pattern if any event is listened to.

### 8. Commands

Logic in `crates/athenaeum-core/src/api/mosaics.rs`, a Tauri wrapper in `commands/mosaics.rs` and the Axum mirror in
`routes/mosaics.rs`, following "Adding a Tauri Command" (`#[tracing::instrument(skip_all, err)]` on each).

| Command | Purpose |
| ---- | ---- |
| `detect_mosaics` | Parameters → candidates (new and extensions), with left-out and skipped counts. Stores the parameters as `mosaic.detect` |
| `create_mosaic_from_candidate` | §4 |
| `create_mosaic_from_objects` | §5, with `confirmedSmallTile` |
| `get_mosaics` | Summaries for the Objects grid |
| `get_mosaic_detail` | The mosaic page |
| `get_mosaic_log` | History |
| `plan_merge_object_into_mosaic`, `apply_merge_object_into_mosaic` | §5: the per-frame placement plan and its compare-and-set apply. The "whole object as one tile" switch is a flag on both |
| `get_mosaic_frames` | §5a: per frame, its tile, aimed and landed centre and footprint corners in plane coordinates, filter, exposure, date, file name, Black Hole flag and off-tile flag; and each tile's anchor |
| `apply_mosaic_edits` | §5a: the draft, with the membership state it was built on |
| `renumber_tiles`, `rename_mosaic`, `update_mosaic_rule`, `dissolve_mosaic`, `archive_mosaic` | §5. Merge tiles, Make a tile its own object and Delete a tile are actions inside `apply_mosaic_edits`'s draft |
| `dismiss_mosaic_candidate`, `get_mosaic_dismissals`, `restore_mosaic_dismissal`, `reset_mosaic_dismissals` | §3 step 7 |

- `get_frames_sets` keeps returning every set, tiles included, with `mosaic_id`/`tile_no` on the row, so every other
  caller is unchanged. The Objects page does the hiding.
- The command count and recount go into `docs/architecture/commands.md`.

### 9. What does not change

These work on a tile because a tile is an object:

- the stacking plan and run per tile;
- calibration matching (per frame);
- export of one tile (the existing tree);
- send;
- MCP (a tile answers as `set:<id>`);
- the Sky Chart (each tile is a footprint);
- the per-object archive;
- the collab set-match suggestion on set creation. Detection's new tile objects get it if `create_frames_set`'s
  callers emit it today. The builder checks this and changes nothing about that behaviour.

## Tests and acceptance

**Core unit tests.**

- **Detection on synthetic pointings:**
  - a 2×2 grid with about 35% overlap gives one candidate with four tiles;
  - one centre at 0° and 90° rotation gives one tile;
  - a framing that overlaps two neighbouring tiles by more than the bound joins one of them and never merges the two;
  - a one-frame-per-step sweep gives no tile and lists the sweep as left out;
  - frames whose solve is 40% off but whose header is at the tile stay in the tile;
  - a solved frame's intended pointing is read from `fits_header`, not `frames.ra/dec`;
  - the focal range and the overlap range filter as specified;
  - mixed scales split into groups;
  - numbering: row-column labels, `Pane n`, and positional order.
- **Dismissal:** the same tiles stay hidden, an extra tile shows the candidate, and Restore and Reset work.
- **Apply:**
  - an exactly matching object is reused (id, name and stacking config kept);
  - a tile assembled from two objects is a new object, with attestation only when both sources were attested;
  - an emptied source is deleted, and a partial source keeps its remnant with re-derived nights;
  - Black Hole and duplicate copies follow their pointing;
  - compare-and-set refuses after a membership change;
  - a failing step rolls back everything;
  - lists above the bind limit run under `lower_variable_limit`.
- **Multi-membership:** a frame held by two considered objects is counted once and ends in its tile only; Create from
  objects refuses a frame held by two selected objects.
- **New frames:**
  - on a tile, `find_candidates_for_set` and the monitor path never offer a neighbouring tile's frame;
  - an ordinary object whose centre lies inside the mosaic never gets a frame a tile claims, whatever the set order;
  - a frame at another scale is left to the ordinary object;
  - changing the last-used dialog values changes no existing mosaic's routing.
- **Manual edits:** the drift guard refuses without `confirmedSmallTile`; numbers are never reused; Renumber closes the
  gaps; Dissolve and Remove leave ordinary objects.
- **Merging an object:**
  - its frames land in the matching tiles;
  - a qualifying core becomes a new tile;
  - strays and other-scale frames stay in the object;
  - the switch adds the whole object as one tile;
  - compare-and-set refuses after a membership change.
- **No overlap detected:**
  - a tile disjoint from every other tile is flagged, kept in the mosaic, and cleared once frames or a new tile make it
    overlap;
  - an unrelated object merged with the switch becomes a flagged tile;
  - Make it its own object returns it to the grid with its name and stacking config;
  - Delete leaves its frames in no object.
- **The editor's draft:**
  - `apply_mosaic_edits` applies moves, a new tile (guarded), out-of-mosaic and an emptied tile in one transaction;
  - it refuses on a stale state and changes nothing;
  - the Black Hole list runs after the commit, and its failure leaves the membership changes in place;
  - `get_mosaic_frames` flags a frame whose landed footprint overlaps its tile's anchor by no more than the bound, and
    falls back to aimed for an unsolved frame.
- **Cross-platform:** every test passes on Windows, Linux and macOS (portable test names, no bare path against log
  text).

**Frontend tests.**

- The grid hides tiles and shows mosaic cards.
- Search finds a tile and labels it with its mosaic.
- The dialog's dismissed toggle, Restore and Reset.
- The drift-guard checkbox gates Apply.
- In the Mosaic tab:
  - selecting by click and rectangle;
  - "Select them" selects the off-tile frames;
  - draft actions recolour frames, Discard restores the view, and leaving with a draft asks first;
  - the position switch moves the dots.

**Acceptance on a copy of the owner's catalog.** Job directory under `~/.athenaeum-acc/` with a `REGISTRY.tsv` row; the
app run on the copy through `ATHENAEUM_APP_DATA_DIR`. These are expectations; the run confirms them.

- **Veil 411–414 mm** (objects #160 and #259):
  - one candidate, the 2×2 NINA grid `1-1 … 2-2` as tiles 1–4;
  - the 2022 framings `veil` and `veilanlea` join the `1-1` tile, `veilup` joins `1-1` or `1-2` (it lies between them), and `veildown` joins `2-1`;
  - the 2024 single frames are left out;
  - the four tiles are linked.
- **Western Veil 1014 mm** is not in that candidate.
- **QHY268M Heart + Soul** (#225): one two-tile candidate. Dismiss hides it; Restore shows it again.
- **The focal range 400–420 mm** shows only the Veil candidate.
- **The Heart ASI183 panes** are not part of this acceptance: they are not lights in the catalog today.
- **After Apply:**
  - the Objects grid shows "Veil mosaic" with its schematic and no tile cards;
  - the Mosaic tab draws the four tiles and their frames;
  - a frame moved to the wrong tile on purpose shows its ring in Aimed mode, and moving it back through the draft clears
    the ring;
  - one frame sent to the Black Hole from the editor turns grey and appears on the Black Hole page;
  - each tile's object page stacks and exports as before;
  - the History tab lists the creation.
- **Owner smoke** in the real app after the merge goes to `docs/superpowers/open-items.md` until it passes.

## Constraints that bind the builder

- Two backends in sync; no `@tauri-apps/*` outside `src/api/`; camelCase serde with TS mirrors.
- `anyhow` inside core, `.map_err(|e| e.to_string())` at the boundary; errors logged before returning, never
  swallowed.
- `tracing` only. Short stable messages with snake_case fields; new fields go into the logging spec.
- Every read-then-write transaction is `BEGIN IMMEDIATE`. The bound-parameter rule applies to every list.
- Design tokens; `DialogShell` for every new modal; `notify()` on failure only.
- Algorithms are written from their published methods and cited (References). No code is copied from another program.
- A new reference `docs/mosaics/README.md`, plus a row in the `CLAUDE.md` docs map and a Subsystems line with the rules
  that bite:
  - a tile is an object;
  - membership is by intended pointing;
  - new frames for a tile follow the tile rule;
  - tile numbers are never reused.

## Decided by the owner (2026-12-01)

- A mosaic is its own kind of object. Its tiles are ordinary objects, one per tile; stacking per tile; assembly outside.
- Detection starts from the Objects page.
- A frame is in at most one tile of a mosaic. Other objects holding a tile's frames keep them unless the owner leaves
  the preview's "Take frames out of <name>" switch on (the default).
- A tile is a region of sky: frames overlapping it above the bound join it at any rotation, camera or year.
- The search takes an overlap range and a focal-length range.
- Dismissed candidates can be shown again, one at a time or all.
- Manual creation and editing must not let a drifted frame become a tile.
- Tiles appear only inside their mosaic, not on the Objects grid.
- Approach A: a `mosaics` table with tiles as `frames_set` rows that point to it.
- A view and edit mode:
  - see which frames sit in which tile and spot wrong ones at a glance;
  - move frames between tiles by hand;
  - send frames to the Black Hole.
- Edits collect in a draft and are written by one Apply; Discard drops them.
- A tile added by mistake that overlaps nothing stays in the mosaic, marked "No overlap detected".
- A tile can be made its own object, or deleted, from the mosaic.

## My calls (marked so the owner can check them)

- Parameter defaults: overlap 5–50%, at least 5 frames and 30 minutes per tile, scale tolerance ±10%, core radius 10%
  of the short field side.
- Intended pointing from the stored capture header for solved frames; the solve never moves a frame between tiles.
- Cores join a tile only when they overlap every core already in it, largest exposure first, so tiles never chain
  through a framing that lies between them.
- Strays and partial-overlap singles stay in their old object, listed as left out; they never attach as "drift" to a
  neighbouring tile.
  - This replaces the time-continuity idea from the conversation. Header intent already keeps drift in its tile, so the
    time rule is not needed.
- Dismissal matching within 25% of the field side, and a candidate with a new tile shows again.
- Numbering order (row-column label, then panel number, then north-to-south / east-to-west), with numbers never reused.
- Naming rules for the mosaic and new tile objects. A reused object keeps a custom name.
- Attestation of a new tile only when every source was attested.
- A mosaic's tab is derived from its tiles' archive state.
  - Archive sets the soft flag on every tile; there is no unarchive, as for objects today.
  - Move and ZIP and Unarchive of a zipped tile stay per tile.
- Last-used detection parameters stored as the setting `mosaic.detect`, not on the Settings page. Each mosaic stores
  its own tile rule, which routing and the drift guard read.
- New-frame routing is catalog-wide: tiles claim first, and an ordinary object never takes a frame a tile claims.
- The Heart ASI183 WBPP outputs get no new input path; they are found only after they are marked LIGHT with the
  existing tools.
- No undo; preview plus history instead.
- Merging an object places each frame by the new-frame rule (existing tile, else a qualifying new tile, else it stays
  in the object). Adding the whole object as one tile is a switch in the same preview.
- The view and editor (the Mosaic tab) move into part 1 on a plain sky plane. Part 2 adds only the sky background and
  the images.
- All frame-level edits are made in that tab, none on the tile's object page.
- Landed position is the default; aimed is one switch away.
- The off-tile ring uses the mosaic's own overlap bound.
- Out-of-mosaic frames from one Apply go into one new ordinary object.
- Black Hole runs after the membership commit, through the existing function.
- "No overlap" means overlapping no other tile at all, computed on read, never stored. The view fits the largest
  overlapping group and points to a stray tile with an edge marker.
- Delete a tile deletes its object the way deleting an object does today; its frames return to no object.

## Left to the builder

- Module layout inside `mosaic/` and how the split and merge internals are factored for reuse.
- The polygon intersection implementation (cited below).
- Whether detection needs a progress emitter (only if a real catalog takes more than about 2 s).
- The SVG schematic's styling within the design tokens.
- Exact wording of dialog texts, in English.

## Later parts (findings kept for their brainstorms)

**Part 2, sky and images in the Mosaic tab.**

- d3-celestial is a global singleton held by `celestialHost.ts`, so the tab cannot open a second chart. Part 1's local
  gnomonic view therefore gains the Sky Chart's HiPS background (#18) under it.
- A frame's image is drawn through its solve's CD matrix: coarse, with no star-to-star alignment (owner).
- Exact tile placement needs one solved frame per framing (night × rotation) of each tile, not every frame. Solving all
  frames can run in the background but changes nothing on the picture.

**Part 3, export and stacking.** Checked against WBPP (forum and tutorial sources; one confirming WBPP run on Veil is
owed):

- WBPP reads grouping keywords from the whole file path as `KEYWORD_VALUE`.
- Today's export already relies on this:
  - `CAMERA`, `BIAS`, `DARKS` and `FLAT` are all Pre keywords;
  - a dark whose path has no `FLAT_` still matches lights that have one.
- So a calibration file without a keyword is not constrained by it.
- **Layout:** `<mosaic>/camera_<x>/BIAS_<id>/DARKS_<id>/FLAT_<id>/TILE_<n>/lights/`. Only lights carry `TILE`;
  calibration is shared by every tile instead of being copied and integrated per tile. Uppercase like the other levels.
  The calibrated-lights mode gives `camera_<x>/TILE_<n>/lights/`.
- One tile can sit under several `FLAT_` and `camera_` branches (years, cameras). WBPP integrates it by `TILE`.
- **WBPP setup:**
  - `TILE` with Pre and Post ticked. Post is required, or every tile goes into one integration.
  - Registration Reference Image mode "auto by keyword" = `TILE`, so each tile gets its own reference. Plain "auto"
    picks one reference for everything, and other tiles fail to register.
  - The setup guide in `ExportTab.tsx` gains these lines for a mosaic.
- **Assembly** stays outside: ImageSolver → MosaicByCoordinates → PhotometricMosaic.
- **Stacking:** a tile is an object, so "stack all tiles" is a batch of per-tile runs.

**Part 4, collab.** A hub project today is one circle: `collab_projects.target_ra_deg/target_dec_deg/target_radius_deg`
plus the signed snapshot. A mosaic project needs tiles on the hub (the `athenaeum-hub` repository) and contributions
tagged by tile.

## References

- Sutherland, I. E., and Hodgman, G. W. "Reentrant polygon clipping." *Communications of the ACM* 17(1), 32–42 (1974) —
  the footprint intersection.
- Calabretta, M. R., and Greisen, E. W. "Representations of celestial coordinates in FITS." *Astronomy & Astrophysics*
  395, 1077–1122 (2002) — the gnomonic (TAN) projection of footprints.
- WBPP behaviour for mosaics (community sources, to be confirmed by one WBPP run):
  [PixInsight forum: WBPP 2.0 and mosaics](https://pixinsight.com/forum/index.php?threads/wbpp-2-0-how-do-i-automate-to-calibrate-images-for-mosaics.17626/),
  [Deep Space Place: PixInsight Mosaic Workflow](https://deepspaceplace.com/tutorials/pixinsight-mosaic-workflow).
