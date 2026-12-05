# The head comparison catalog

David asked on 2026-11-26 why every conversation built its own comparison pictures. The catalog answers that. It is one command that shoots any set of sliders the same way, and one page that shows every set ever shot. Each set is kept, so a later set can always be compared with an older one.

The scripts live in `crates/character_customisation/tools/python/compare_catalog/`. The catalogs are written to `~/.claude/tools/likeness-fit-data/catalog/<set name>/`. The page is served from that folder.

## What a set holds

For each head, the catalog shows KOTOR's head next to ours. When the set comes from a test stack, it also shows viewer 2 as it stands, in a middle column. The hair is off on every head.

- **Views.** Front, left side, right side, three-quarter from each side, top and back, in game light and in clay. Every view uses one fixed camera in the world frame the page draws in: 1 metre from the point (0, 0.715, 0.03), with a vertical field of view of 18 degrees. Nothing is lined up, so a face that sits lower than KOTOR's shows lower.
- **Silhouettes.** Flat outlines from the front, the left side and the top, drawn with a near-orthographic camera (20 metres away, the same 0.317 metres of height at the target). KOTOR is red, viewer 2 is blue, and the test set is green. Lines across each picture mark the brow, the eyes, the nose tip, the nose's base, the line between the lips and the bottom of the chin. KOTOR's lines are solid and ours are dashed. In the top view the lines mark how far forward each landmark sits.
- **Coronal sections.** Seven vertical cuts parallel to the face, seen from the front, from 5 mm behind the mouth's corners to the ear's centre, set on KOTOR's own landmarks. KOTOR is red over ours (`gaps/coronal_strip.py`, run by `catalog.py`). Reading 124 scores them.
- **Close-ups.** The eyes from the front and turned 30 degrees, the nose from the front and in profile, the mouth from the front and in profile, the jaw and chin, and the ear, in game light and in clay. Each close-up is framed on KOTOR's own landmark, so its frame is the same in every set.
- **Numbers.** The heights of the top of the skull, the brow, the eyes, the nose tip, the nose's base, the line between the lips and the bottom of the chin, ours against KOTOR's, in millimetres in the head frame. Then the standing readings that exist: the eye check (`eyes_check.py`), the proportions of the lower face (`face_prop.py`) and the roughness of the skin between the nose and the upper lip (`mouth_skin.py`). These three are copies from the mh-mouth worktree, in `compare_catalog/readings/`.

## KOTOR's hair

Several KOTOR heads have their hair or a cap modelled into the head mesh, so turning the hair off is not enough. For the 28 heads that have a bald reference, the page removes KOTOR's triangles that stand more than 1.5 mm outside the reference's skin. It then draws the reference's filled skull, in a flat grey-beige, wherever triangles were removed. Triangles within 30 mm of KOTOR's ears are never removed, so the ears stay KOTOR's own.

The references come from two folders. The seven heads with a modelled cap (pmha01, pmha02, pmha04, pfha05, Carth, comm_w_m and comm_a_f) use `makehuman_test/skull2/bald_caps`. The 21 heads of decision 71 whose skull sits under hair (pmha06 and Bastila among them) use `top_face_v4_inputs/bald/ref`.

## How to run it

Python is the likeness-fit virtual environment, `~/.claude/tools/likeness-fit/.venv/bin/python`.

```sh
cd crates/character_customisation/tools/python/compare_catalog
PY=~/.claude/tools/likeness-fit/.venv/bin/python

# viewer 2 as it stands, which is the reference for the test sets
$PY -I catalog.py viewer2-2026-11-26 "http://127.0.0.1:8765/viewer2/index.html" --title "Viewer 2, 26 November"

# a test stack, shown next to that run of viewer 2
$PY -I catalog.py skull-e1 "http://127.0.0.1:8790/viewer2/index.html?hair=none&skullset=e1" --reference viewer2-2026-11-26 --title "Skull e1"

# every one of the 57 heads instead of the 14 standing ones
$PY -I catalog.py viewer2-all "http://127.0.0.1:8765/viewer2/index.html" --heads all

# the page, at http://127.0.0.1:8794/
./serve.sh
```

The command never overwrites a set. A new run needs a new set name.

The default heads are the 14 player heads (pfha02, pfha05, pfha06, pfhb04, pfhc02, pmba01, pmha01, pmha02, pmha04, pmha05, pmha06, pmhc01, pmhc03 and pmhc04), then Bastila, Kreia, Jolee, the Sith apprentice, comm_a_f and comm_w_m. In the viewer, pfhb04 is "Female B4" and pmba01 is "Male B1". A set of 20 heads takes about six minutes on the graphics card.

## The steps inside

1. `kotor_prep.py` reads KOTOR's side once per head into `catalog/_kotor/`: its landmarks and its bald reference.
2. `shoot.mjs` loads the page once per head in a headless Chrome that never opens a window. It takes every picture, and saves the page's own build and eyeballs for the readings. It only reads the page, so David's viewer 2 on port 8765 is safe to shoot.
3. `readout.py` reads the numbers, runs the standing readings and draws the silhouette overlays.
4. `catalog.py` runs the three steps and adds the set to `catalog/sets.json`, which the page reads.

Chrome drew our eyeballs correctly without `SHOOT_GPU=1` on 2026-11-26. The page says so on any set where Chrome had no graphics card, because our eyeballs then show as dark ovals.
