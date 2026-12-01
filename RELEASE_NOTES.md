*Athenaeum v0.7.3: catalogs of any size — a library of 160,000 frames builds its frame sets, and nothing that works on many frames at once stops at about 32,000 any more.*

This update arrives inside the app: click **Download and install** when it is offered.

## Bug Fixes

### Very large catalogs work everywhere

- **Frame sets build for any number of frames.** With more than about 32,000 frames of one target — easy to reach
  with a smart telescope's short exposures — the Objects Library stopped with "too many SQL variables" and built no
  frame sets. It now builds them however many frames a target has. Thank you to the astrophotographer who reported
  it with a catalog of 160,000 frames.
- **The same limit is gone everywhere else.** Every place that works on a large selection of frames at once was
  checked and fixed: editing the details of many frames, the Excluded Frames list, re-checking missing files,
  removing a folder, calibration matching and manual calibration links, Frame Analysis results, collaboration
  projects, relinking moved files, and the transfer queue.
