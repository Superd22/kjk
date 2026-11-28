# Free fit, version 2 (2026-11-28)

The fit itself is the Rust tool `free_fit` (`head/head_sliders/src/bin/free_fit.rs`). It fits our base mesh onto each of the 57 KOTOR heads, starting from today's viewer 2 slider head of that head, and writes `~/.claude/tools/likeness-fit-data/freefit2/<set>/<head>.bin`. Today's slider heads come from `compare_catalog/read57.mjs` run on viewer 2 (`freefit2/today`).

The scripts here are glue for the test viewer and the checks.

- `freefit_viewer2.patch` is the test copy of viewer 2. It adds `?fit=<set>` (a free fit set, or `old` for the smoothed fit of 2026-11-19) and the "Head shape test" switch, which changes the shape in place without a reload (the F key steps through the three). It takes our ears off every build and cuts KOTOR's ears away, unless `?showears=1`. It carries the full-page red error panel of the sex-base test, so a fit that fails to load never shows a stand-in head.
- `stage.sh <set>` writes the served page with the set that "New free fit" opens.
- `ears_prep.py` lists KOTOR's ear triangles per head for the viewer.
- `zone_dist.py` gives each zone's mean distance from KOTOR (the skull under modelled hair against the bald reference) for several shapes.
- `faults.py` counts the triangles that turned over or folded, by zone.
- `compare3.py` makes the sheet of KOTOR, today's slider head and a fit from catalog sets.
- `check.mjs` and `switch.mjs` load the test page headless and check that it builds, that no error panel shows, and that the switch changes the head.
