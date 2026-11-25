# MakeHuman checks of 2026-11-25

These scripts were written on 2026-11-25 by a read-only review of whether MakeHuman could come back as the base of the head customizer. The findings are in `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/head-notes/kjk-slider-review-makehuman-2026-11-25.md`. The scripts only read files and write nothing.

Run each one from `~/.claude/tools/likeness-fit/` with `.venv/bin/python -I scan/trials-2026-11-25-makehuman/<script>`.

## mirror_pairs.py

This script checks how many vertices have a mirror partner across the head's midline. It reads the raw MakeHuman head (`likeness-fit-data/likeness/head.json`), the current kit base (`sliders/input/base.bin`) and the FLAME transfer's base (`flame/targets.npz`). It measures about the plane x = 0 and about a best-fit plane.

Numbers on 2026-11-25:
- On the raw MakeHuman head, all 4,553 welded vertices have a mirror partner within 0.01 mm.
- On the current base, 1 vertex has a partner within 0.01 mm, 9 within 0.1 mm and 490 within 0.5 mm. The median gap is 1.37 mm.
- MakeHuman's own mirror pairs (by vertex number) lie a median of 1.53 mm apart on the current base, and 3.78 mm at the 95th percentile.
- The current base and the FLAME transfer's base are identical.

## symmetry_by_step.py

This script finds the step where the symmetry was lost. It reads the wrap of the FLAME transfer (`flame/wrapped.npz`), whose `start` is the mesh before the wrap and whose `wrapped` is the mesh after it.

Numbers on 2026-11-25:
- Before the wrap (`start`), the mirror pairs are 0.000 mm apart.
- After the wrap (`wrapped`), they are a median of 1.46 mm apart.
- On the current base, they are 1.53 mm apart.
- A mirrored vertex lies a median of about 0.6 mm from the head's own surface. That surface was approximated by splitting each triangle three times, so this number is rough.

## target_frame.py

This script compares the size and the placement of the MakeHuman head with the current base, to tell how a MakeHuman target must be scaled before it is added to the base. It fits a scale, a rotation and a shift (Umeyama) on the face skin above y = 0.62 m.

Numbers on 2026-11-25:
- The best fit from the raw MakeHuman head onto the current base has a scale of 0.9587 and a rotation of 2.0 degrees.
- From MakeHuman's average head, as `kotor_fit.py` builds it (gender 0.5, age 0), the scale is 0.9598 and the rotation is 1.7 degrees.
- The eye centres are 61.5 mm apart on the raw MakeHuman head, 58.3 mm on that average head and 59.0 mm on the current base.
- The skin kept above y = 0.62 m is 233.0 mm tall on the raw MakeHuman head and 214.3 mm on the current base. That is 8.7% taller.
- `Head.dense` returns an array of 4,750 by 3 in metres. The nose width increase target moves 448 vertices, by 3.4 mm at most.

## fit_table.py

This script prints the per-zone table of the KOTOR fit results. For every slider set, it gives the mean gap, the 95th percentile, the sliders at a limit and how far the skin with no target under it moved. Pass a file name such as `kotor_fit_v5.json`, or nothing to read every result file.

Numbers on 2026-11-25 for `kotor_fit_v5.json` (57 heads):
- MakeHuman's face gap is 1.00 mm (2.40 mm at the 95th percentile). FLAME's is 0.70 mm (1.47 mm).
- MakeHuman has a mean of 21.2 values at a limit out of 394, with a median of 12 and a maximum of 152.
- The skin with no target under it moved 7.43 mm with MakeHuman and 6.53 mm with FLAME.
- The average head with no sliders scores 2.29 mm.
