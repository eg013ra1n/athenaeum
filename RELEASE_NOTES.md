*Athenaeum v0.7.2: ask an AI assistant about your catalog, see how clear the sky was for every frame, and meet starloom and solvemyastro — Athenaeum's stacking and plate-solving engines, now open-source projects of their own.*

This update arrives inside the app: click **Download and install** when it is offered.

## What's New

### Ask an AI assistant about your catalog

- **Connect Athenaeum to an AI assistant.** Athenaeum now speaks MCP, the protocol assistants such as Claude desktop
  and Claude Code use to work with other programs. Turn it on in **Settings → General → Assistant access (MCP)**; **Add to
  Claude desktop** writes the entry into Claude's configuration for you. It stays off until you turn it on, and it works only
  on this computer.
- **Ask in plain words.** "How many hours of Hα do I have on the Veil?", "which frames have no object name?", "are
  there duplicate copies of my M 42 frames?" The assistant reads your catalog and answers with the files and folders
  it found. A question never changes anything.
- **Changes are plans you apply yourself.** When you ask the assistant to send duplicate copies to the Black Hole,
  fill in missing object names, cameras, dates or frame types, or plate-solve frames, it prepares a plan. The plan
  opens in Athenaeum's own window: you see every file, untick what you want to keep, and press **Apply** — or
  **Cancel**, and nothing happens. A file that changed on disk after the plan was made is skipped and says why, and a
  value you fill in by hand stays through every rescan.
- **The web and Docker version** offers the same once an `ATHENAEUM_API_KEY` is set for the server.

### See how clear the sky was for every frame

- **A transparency figure for every frame.** Frame Analysis now compares the brightness of each frame's stars with
  the Gaia catalogue and keeps the frame's photometric zero point. Athenaeum compares it with the clearest frames of
  the same camera, telescope, filter and exposure, and shows how much light the frame lost to haze, thin cloud or a
  low target — in magnitudes, beside every frame in the Stacking tab's Frames table and in a collaboration project's
  frame tables. Mono and colour cameras alike.
- **It uses stars chosen before any pixel is read.** The stars come from the catalogue, the same ones in every frame
  of a field, so a soft or trailed frame cannot pick easier stars and look clearer than it was. The installed star
  catalogue for plate solving is all it needs; Frame Analysis says how many frames are waiting for it.
- **A fair limit for a collaboration project.** A coordinator can set a **Transparency loss** limit in the project's
  quality gate, the same for every telescope in the project. It becomes available on the project server shortly after
  this release.

### Your camera's own header keywords

- **Choose which header keyword fills each field.** **Settings → General → FITS keywords**: add your camera's keyword
  (for example a temperature written only as `DET-TEMP`, or an exposure written as `EXPOSURE`), drag the keywords into
  the order you want, and see how many frames would read differently before you apply it to the frames already in
  your catalog. Your files are never changed. Share your setup with **Export…** and **Import…**.

### Plate solving that tells you how sure it is

- **Odds instead of guesses.** The solver now decides whether a match is real or chance with one figure: how many
  times more likely the stars are under the solution than by accident. A solution is accepted only past a billion to
  one. The metadata pane shows it for every frame solved from now on (`Confidence: odds 10^826 to 1`), with how many
  stars it matched.
- **Straighter edges.** The lens-distortion fit no longer bends a solution that rests on stars in one row or one
  column of the frame — a solution that used to be right in the centre and tens of pixels off at the edge.

### Stacking that keeps its work

- **Regroup without starting over.** Change the exposure grouping, merge or split groups: frames keep their
  calibration, measurements and alignment, and only what really changed runs again.
- **Copy your data anywhere.** Lights, masters or a whole working folder copied onto an external drive or a network
  share no longer recompute the stack: a file is known by its size and a sample of its content, not by its date. A
  working folder moved to another path keeps its cache, and the Stacking tab shows that before you run.
- **Stack on a network share.** With the working or output folder on a NAS, local normalization is now computed and the
  master is written; a stack made on a share equals one made on a local disk.
- **It tells you when a dark does not fit.** A run, and the dialog where you link calibration by hand, warn when a
  dark, bias or dark flat was taken at another gain or offset than the lights, or leaves most of their pixels at zero.
  A group that ends without a master says why on its card and in the notification.

### starloom and solvemyastro: Athenaeum's engines, now open source

- **[starloom](https://github.com/eg013ra1n/starloom)** is Athenaeum's stacking engine as a library and a command of
  its own: calibration, star measurement, registration, local normalization, rejection and integration, drizzle, and
  the FITS / XISF writer. Install it from crates.io or download a ready `starloom` command for macOS, Linux or Windows,
  and stack from a terminal or a script. Athenaeum stacks through it, so every improvement to starloom reaches
  Athenaeum, and anyone can now read, check and improve how their stacks are made. Version 0.3.0 rewrote two
  rejection methods to their exact published form: the ESD test's critical values and the line linear-fit clipping
  measures against.
- **[solvemyastro](https://github.com/eg013ra1n/solvemyastro)** is Athenaeum's plate solver, and the tool that builds
  the star catalogues it solves against from Gaia. It too is on crates.io and in its own repository.
- **Written from the published methods.** Every algorithm in both was written from its paper, and each README names
  the papers. Our other open library, [rustafits](https://github.com/eg013ra1n/rustafits), keeps reading, rendering
  and measuring your images.
- This is the open stacking engine 0.7.1 announced for 0.7.3, a release early and in a library of its own.

## Changes

- **Heavy jobs at the same time.** **Settings → General → Heavy jobs** sets how many analyses, master builds, stacks
  and other heavy jobs run together (1 to 8, default 1).
- **Moving a folder leaves no empty folders behind,** on the same disk or onto another one.
- **Locate works in the web version,** through the folder browser.
- **The Stacking tab's settings panel scrolls on its own,** so the Frames table always starts right under the Groups
  card (issue #28).
- **The Frames table shows what each frame became in the run.** A frame the run left out reads **Excluded** with the
  reason, and the frames of a group that ended without a master read **Group skipped** or **Group failed**.
- **The Stacking tab shows the run that just finished,** not the one you looked at before.
- **XISF files** read the exposure from `EXPOSURE` when `EXPTIME` is missing, and their text values are trimmed.
- **The metadata pane** no longer offers a master's `EGAIN` (electrons per ADU) as its original gain.

## Bug Fixes

- **A frame dropped for a weight below the minimum was listed as Included** although the master did not hold it —
  most often a trailed colour frame. It now reads **Excluded** with the reason.
- **Set Frame Type in Missing Metadata** wrote a master dark or master flat as a plain dark or flat. It writes masters
  as masters now.
- **Missing Metadata listed frames already in the Black Hole.** It leaves them out.
- **A camera name ending in " N" and a number** got a second unique-camera suffix when its folder keeps cameras apart.
  It no longer does; names that already carry two are left as they are.

## Good to know after updating

- **Apply your FITS keywords once.** Open **Settings → General → FITS keywords**: if it shows a count, press **Apply
  to catalog** once, so frames cataloged by 0.7.1 read the same as new ones.
- **The first stack of each frame set runs every stage once.** It starts with "checking the inputs" — a short read of
  each light and master — and later stacks reuse their work again, even after you move or copy the files.
- **Masters made with linear-fit clipping or ESD rejection can differ very slightly** from 0.7.1's, because those
  methods are now exact.
- **Plate solutions made before this update show no confidence figure** until the frame is solved again. A
  collaboration project's stack solves its frames once more.
- **Transparency needs a Frame Analysis run.** Frames analyzed before this update show `—` until you analyze them again;
  the Analysis tab says how many are waiting.

## Coming in 0.7.3

- **Mosaics.** A mosaic target becomes one object in your library, panels and all, and collaboration projects can
  cover a mosaic, not just a single field.
