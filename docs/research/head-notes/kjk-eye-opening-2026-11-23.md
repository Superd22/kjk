# The visible eye opening seen from the front (2026-11-23)

Written by the conversation `eye-opening`, started by the Face 3D Features HQ from the brief `eye-opening-1795391061.md`. The work serves the eyes, items B3 and B5, under decision 77. The worktree is `.claude/worktrees/eye-opening` on the branch `eye-opening`, cut from `character-customisation` at 908e9d16. The scratch folder was `/private/tmp/claude-501/-Users-david-perso-kjk/f67bafb9-e4f0-4837-a6b9-19a12907134f/scratchpad`. Everything that has to outlast it was copied out, as listed under "Where things are".

## Verdict

- The measure of the visible eye exists and is proven on checks 1, 3 and 4. Check 2 holds for the cup that David named and for pmhc04's lower lid, but not for every claim the brief carried. Nothing is folded and nothing in viewer 2 on port 8765 changed.
- Two of the three findings handed to this conversation do not hold when the eye is read from its paint in viewer 2. Our openings are not larger than KOTOR's. Our lower lid does not leave white under the iris on most heads. The details are under "Where we stand".
- What does hold is the look David calls staring. With the lid pieces on, KOTOR's visible eye has a straight, low top cut by its lid. Ours has a high dome on top. That is the cup on Bastila and comm_a_f.
- A first power test, with only the ten curve handles and no fold guard, brings the visible eye much closer to KOTOR's on all 10 heads tried. It also makes a notch in the upper lid on comm_a_f and comm_a_m. It is a test, not a result.

## Correction after David's review (2026-11-23)

David pointed out that the report compared the opening with KOTOR's lid pieces on. The opening must be read with the lid pieces and the caruncle off on both heads. So the verdict's "the staring look is the dome on top", the upper iris numbers with the lids, and the first power test are withdrawn. They compared our opening with KOTOR's lid, not with KOTOR's opening. The bare numbers and the four checks on bare masks stand.

David also said that size does not matter to him. He wants the same shapes, and only overlays will convince him. He allowed mod_tcs_bastila and mod_kenobi to be dropped. Their lid pieces are not listed in `kotor_eye_tris.json`, so their bare reading cannot be trusted.

### The shape test (`pt2.js`, results in `results/shape_test.json`)

- Both heads are read bare. Each opening is moved to its own centroid and scaled to the same area, so only its shape counts. The score is the share of KOTOR's area where exactly one of the two shows eye, the mean of both eyes.
- Two guards stop the search from changing the eye instead of its shape. The opening's area may change by at most 20% from live, and its middle may move by at most 1 mm. No head reached either guard.
- Only the ten curve handles were searched, at steps of 25%, 10% and 4% of each range.

| Head | Live | Fitted |
|---|---|---|
| pmhc04 | 16% | 5% |
| p_bastilah | 6% | 3% |
| comm_a_f | 9% | 5% |
| pfha05 | 13% | 8% |
| comm_a_m | 13% | 7% |
| p_carthh | 8% | 6% |
| pmha02 | 16% | 15% |
| n_admoffh | 13% | 12% |
| p_kreiah | 6% | 5% |
| n_dodonnah | 9% | 4% |

- The overlay sheet is `/Users/david/.claude/tools/likeness-fit-data/eye-opening/pics/shape_overlay.png`. KOTOR is filled grey, ours live is a red line and ours fitted is a green line.
- What the handles cannot reach is KOTOR's pointed tips. KOTOR's outer corner on pfha05, pmha02 and pmhc04, the peak of pmha02's upper lid and the lower point of n_admoffh are sharp corners of its low-poly paint. Our curve rounds them. Whether those points are part of the look or only KOTOR's faceting is a question for David.
- On pmhc04 the shape fit raised Upper lid height from 3.2 to 4.6, which is the opposite of the lids-on test.
- The lit pictures, bare on both heads, are `/Users/david/.claude/tools/likeness-fit-data/eye-opening/pics/front_bare_fit.png`, with KOTOR, ours live and ours fitted. The changes are small to the eye. KOTOR's Bastila still shows a dark band at the top, which is paint on its skin and not a lid piece.

## What still looks broken, first

- The power test's heads have a kinked upper lid edge on comm_a_f and comm_a_m, and a heavy flat slab of lid on n_admoffh. The search had no fold guard and no hold on the eye's height. See the picture below.
- mod_jaesa cannot be read. Its eye on the +x side draws nothing in the island mask, so it is left out of every number, by name.
- Kreia's iris paint has low contrast on both heads, so her iris numbers are the least reliable.
- The measure in the head's own frame is weaker than the one lined up on each eyeball's centre. It tells heads apart 3.4 to 3.9 times better than its left-to-right wobble, against 7.7 to 9.2 times lined up on the centre. Part of its wobble is that our two eyeball centres do not sit exactly where KOTOR's do.
- Nothing was checked from above, in profile or from below, and nothing was checked with the eye closed. The brief's standing rule asks for those before any eye result is called working, so the power test is not one.

## The method

KOTOR's visible eye is read from its paint in viewer 2, not from its geometry. KOTOR's head mesh has faces lying across the eye opening, inside the eyeball's sphere. Read as geometry they look like skin over the eye, and that reading is what produced the lower lid lining that David had deleted (decisions 76 and 77).

- KOTOR's eyeball takes its paint from a small island of the head's texture. Some of the head's faces near the eyeball sample that same island. Others sample the painted skin round the eye.
- So "eye" on KOTOR's head is defined with no colour guessing. A pixel shows eye when the front-most surface there samples a texel inside the island that the eyeball's triangles cover in texture space.
- On our head, a pixel shows eye when the front-most surface there is our eyeball.
- The lid pieces and the caruncle are hidden on both heads for the "bare" reading. The lid pieces are shown for the "lids" reading, which is what a player sees.
- Each eye is drawn by an orthographic camera looking straight from the front, 44 mm across at 880 pixels, so one pixel is 0.05 mm.
- Two frames are used. Lined up on each head's own eyeball centre, the reading compares shapes. In the head's own frame, with both heads' cameras on our eyeball centre, the reading also compares the eye's place in the face, which is what a fit needs (guide, "Lining shapes up on the wrong centre").

### The three checks of the mask renderer

The eyelid conversation listed three checks before its `mask.js` could be trusted. This conversation wrote its own renderer, `em.js`, on the same idea, and ran them.
1. **Each KOTOR texture is found on its material.** It is, on 56 of 57 heads. The renderer stops when a material with eyeball triangles has no loaded texture, and none stopped. mod_jaesa's +x eye is the one failure.
2. **The island lines up with the texture and is not flipped.** It lines up. The island is drawn with `v = 1 - uv.y` on a canvas texture that keeps the source texture's `flipY`. Its outline, drawn in green on KOTOR's unlit texture, follows the sharp edge of the painted eye on pmhc04, comm_a_m, Carth, pmha02, comm_a_f, pfha05, Bastila and n_admoffh (`ov.png`).
3. **White in a mask is the eye that shows.** It is. KOTOR's painted eye has sharp polygonal edges, because the eye is paint on faces, and the island outline lies on those edges. On comm_a_m the corners of KOTOR's painted sclera are tinted the skin's colour, and the mask counts them as eye, because they are the eye's own paint. Mod heads were checked on the 56-head sheets. mod_narve_canderous reads as a thin slit and mod_keanu as a sliver with a gap, which matches the earlier notes that called these meshes broken.

### The outline and its numbers

`outline.py` turns each mask into numbers in millimetres, in a frame with x running from the inner corner to the temple and y up. The +x eye is mirrored so that both eyes read the same way. It keeps only the connected part nearest the middle. It gives the area, the length, the height, each corner's place, the tilt, the arches at 19 places along the length, and the arches measured from the line through both corners as a share of the length.

`proof.py` compares two outlines by the mean distance between their edges, both ways. "Outline" keeps place and size. "Shape" moves both outlines onto a common centre and scales each to the area of a typical KOTOR eye, 128 mm².

`iris.py` reads the iris from the paint with Daugman's operator. It finds the circle across whose edge the paint gets lighter most sharply, counting only the parts of the edge that lie inside the visible eye on both sides. On KOTOR it reads the unlit texture render. On ours it reads viewer 2's lit render with the live paint. It stops when less than 20% of the circle can be read.

## The four checks

Over 56 heads, both eyes each.

| Measure | KOTOR left eye against right | Two different KOTOR heads | Ratio | Own head nearest |
|---|---|---|---|---|
| Outline, bare, on the eyeball's centre | 0.18 mm | 1.64 mm | 9.2 | 49 of 56 |
| Shape, bare | 0.09 mm | 0.56 mm | 6.2 | 48 of 56 |
| Outline, with lids, on the eyeball's centre | 0.18 mm | 1.41 mm | 7.7 | 49 of 56 |
| Shape, with lids | 0.11 mm | 0.52 mm | 4.8 | 46 of 56 |
| Outline, bare, in the head's frame | 0.38 mm | 1.47 mm | 3.9 | 36 of 56 |
| Outline, with lids, in the head's frame | 0.38 mm | 1.27 mm | 3.4 | 33 of 56 |
| Iris radius | 0.05 mm | 5.3 to 7.1 mm over the heads (10th to 90th percentile) | | |
| Lower lid against the iris's bottom | 0.15 mm | 0.4 to 3.1 mm over the heads | | |

- **Check 1 passes.** The wobble between a head's two eyes is 4 to 9 times smaller than the difference between two heads.
- **Check 3 passes.** A head's right eye finds its own left eye as nearest for 46 to 49 of 56 heads lined up on the centre. Most of the misses are heads that share a mesh: comm_a_f and comm_a_f2, comm_w_m and old_w_m, old_a_m and pmha01.
- **Check 4 passes on the sheets.** The most alike are comm_w_m and old_w_m (0.22 mm), which share a mesh. The most different are pfhc02 (a tall round eye) against n_terenaadareh and pmha06 (slits). Our best fits with lids on are Carth (0.32 mm) and Kreia (0.39 mm). Our worst are mod_narve_canderous, n_zezkaiellh, comm_a_f (1.99 mm), mod_tcs_bastila, Bao-Dur and pfhc02. The sheets are `all_lids.png` and `all_lids_head.png`.
- **Check 2 passes for what David named, with one caution.** The cup on Bastila and comm_a_f is a flat, straight top with a round bottom, and it shows only with the lids on. KOTOR's lid cuts the top of the eye in a straight line, and ours does not. With lids, KOTOR's lower arch takes 0.63 of the two arches' bow on Bastila and ours 0.48. On comm_a_f, KOTOR's takes 0.49 and ours 0.42. So the measure sees KOTOR as more cup-shaped than ours on both heads, as David does. Over all heads, though, comm_a_f is not a strong cup in KOTOR's own ranking (31st of 56). Its cup is a difference from ours more than an extreme of KOTOR's.

## Where we stand on the 57 heads

These replace the three findings the brief handed over. They are read from the paint, in viewer 2, on viewer 2's iris, not on the old sheets' drawn iris.

- **Our openings are not larger than KOTOR's.** Bare, lined up on the eyeball's centre, KOTOR's opening is 140 mm² at the median and ours 123 mm². Ours is larger on only 5 of 56 heads. It is 22.3 mm long against KOTOR's 24.0 mm and 7.6 mm tall against 8.5 mm. With the lid pieces on, KOTOR's visible eye is 121 mm² and ours 118 mm², and ours is larger on 21 of 56 heads. Ours is 7.2 mm tall against 7.6 mm.
- **Ours is slightly rounder with the lids on.** Height against length is 0.34 for ours and 0.32 for KOTOR's, and ours is rounder on 34 of 56 heads. Bare, the two are 0.35 and 0.37.
- **What reads as staring is the top.** With the lids on, the top of KOTOR's visible eye is a flat line, because KOTOR's lid piece hangs into the opening. Ours is a dome, because our upper arch is the lid. Our upper lid hides less of the iris: the iris's top stands 2.6 mm above our visible top against 3.2 mm in KOTOR, at the median, and ours hides less on 42 of 56 heads. On Bastila the gap is 0.9 mm against 3.2 mm. In the head's own frame the dome stands above KOTOR's lid line on most women's heads (comm_a_f, comm_b_f, comm_w_f, old_a_f, old_b_f, pfha02, pfhb04, n_dodonnah, Bastila) and on several men's (pmhc04, n_admoffh, Jolee).
- **The lower lid covers the iris's bottom as much as KOTOR's at the median.** KOTOR's lower lid stands 1.54 mm above the bottom of the iris and ours 1.49 mm. Neither shows white under the iris on more than 2 heads. The earlier figure of 46 of 57 heads came from sheets that drew every iris at 0.42 radians round the eyeball, not from viewer 2's painted iris. On the four men David's test named, pmhc04 is the one case that holds strongly: KOTOR's lower lid covers 4.4 mm of the iris and ours 2.2 mm. On comm_a_m and Carth ours already covers more than KOTOR's, and on pmha02 ours covers 2.4 mm against 3.2 mm.
- **The corners.** Lined up on the centre, our inner corner sits 0.6 mm closer to the middle than KOTOR's at the median (-9.6 mm against -10.2 mm), and closer on 39 of 56 heads. Our outer corner falls 0.5 mm short of KOTOR's (12.3 mm against 12.8 mm), and short on 40 of 56 heads. With the lids on, our eye tilts up toward the temple by 3.4 degrees against KOTOR's 2.6, and more than KOTOR's on 43 of 56 heads.
- **The equator numbers of 2026-11-21 still stand as geometry.** KOTOR's eyeball radius is 1.26 times half the opening's length where ours is 0.99, and its outer corner sits near the eyeball's equator on 42 of 57 heads. This conversation did not re-read them, because they are about depth, which a front view cannot see.

## The power test of the existing sliders

`pt.js` scores a head in viewer 2's own build, in the head's frame, as the area where exactly one of KOTOR's visible eye and ours shows eye, with the lids on, both eyes. It then searches the ten curve handles alone with steps of 25%, 10% and 4% of each range. One build and score takes 85 ms. There is no fold guard and nothing is held. The results are in `results/power_test.json`.

| Head | Live, mm² of mismatch | After the handle search |
|---|---|---|
| pmhc04 | 24.7 | 13.9 |
| p_bastilah | 52.3 | 14.6 |
| comm_a_f | 61.0 | 25.8 |
| pfha05 | 72.1 | 36.9 |
| comm_a_m | 33.6 | 18.6 |
| p_carthh | 17.8 | 6.7 |
| pmha02 | 28.9 | 21.5 |
| n_admoffh | 94.2 | 25.3 |
| p_kreiah | 22.0 | 13.0 |
| n_dodonnah | 102.1 | 28.9 |

- The handles have the power to lower and flatten our top toward KOTOR's lid line. No new control is shown to be missing yet.
- pfha05 keeps the largest gap, 33 mm² of KOTOR's eye that ours does not show. KOTOR's opening there runs further toward both corners than our corner handles reach.
- The picture `/Users/david/.claude/tools/likeness-fit-data/eye-opening/pics/front_lids_test.png` shows six heads in viewer 2's light from the front with the lids on and the hair off: KOTOR, ours live, and ours with the searched handles. The searched eyes look less staring on pmhc04, Bastila, comm_a_f and n_admoffh. comm_a_f and comm_a_m now have a notch in the upper lid's edge, and n_admoffh's lid is a heavy flat slab.

## What this means for the work

- Lowering our upper arch changes the opening and also the lid, because our lid piece is built from the upper arch. The eyelid conversation owns the lid's files. KOTOR gets its flat top from a lid that hangs into a higher socket. We would get it from a lower arch. Decision 77 judges what is seen from the front, so either is allowed, but the choice changes what the lid conversation builds. That is a question for the HQ and David before any solve.
- The four sliders the brief lists as stage A's (Eye tilt, Socket angle, Inner corner depth and Lower lid flatness) are not in the live kit. The curve replaced them (decision 67). The live eye sliders are Eye depth, Eye prominence, Eye height, Eye spacing, Eyeball size, Upper lid fullness and the ten handles.
- Decision 78. The ten handles are a construction and not bumps, and the whole-eye sliders move the eye as a whole. Upper lid fullness is made from bumps (`BumpRule` in `eyes.rs`), so it will move when the bump-made sliders are remade.

## Handed in by the brow conversation, not acted on

- On n_jedimalek the brow crease reads 2.09 where KOTOR's 90th percentile is 0.86. Eye height at +3.5, Outer corner height at -5.6 and Eye depth at -5.3 each add to it. On p_joleeh it reads 0.67, and Upper lid fullness at +3.8 and Eye depth at -4.6 add to it.
- 40 of the brow's 44 remaining fault triangles lie within 17 mm of an eye's centre. What is left of the crease is the seam between a brow that moves and an eye area that is held still.
- Would this conversation's fit make those two heads worse? Not known. The power test did not touch Eye height, Eye depth or Upper lid fullness. It moved Outer corner height on the heads it tried, and Jedi Malek was not among them. A full solve must read the brow's `crease` as a guard on those two heads.
- My view on the seam is that the eye work should own it, because the eye's sliders are the ones that crowd it, and only the eye's construction decides how far the still area reaches. That is a recommendation for the HQ, not a decision.

## Where things are

- **Viewer stack.** `~/.claude/tools/likeness-fit/hq/parallel/eye-opening/`, served on port 8776 with `python3 -m http.server 8776 --bind 127.0.0.1 -d <stack>/served`. It was made by `serve_eo.sh`, a copy of `serve_feature.sh` that writes to `parallel/eye-opening` instead of `parallel/eyes`, so it cannot delete another stack. The page's scripts are `hq/viewer2-eyeopen/`, a copy of viewer 2 whose only change is that `window.headViewer2` also exposes `sceneK`, `kotorGroup`, `eyeParts` and `applyEyeParts`.
- **Headless pictures.** Chrome runs headless with the Mac's own GPU (`--headless=new --use-angle=metal --enable-unsafe-webgpu --remote-debugging-port=9277`), so WebGPU and the live paint work and no window opens on David's workspace. The software renderer (`--use-angle=swiftshader`) has no WebGPU, so the paint fails there. `cdp2.mjs` evaluates a script file in the page (`CDP_PORT=<port> node cdp2.mjs <url or -> <file.js> <out dir>`), saves the data URLs it returns as files, and offers `window.shot(name)` for a screenshot of the page.
- **Code, in the repository.** `crates/character_customisation/tools/eye_opening/`: `em.js` (masks), `pt.js` (power test), `outline.py`, `proof.py`, `iris.py`, `irisall.py`, `msheet.py`, `ov.py`, `shootall.sh`, `t4.js` (our lit eye renders) and `cdp2.mjs`. The scripts were written against the scratch folder and port 8776, so their paths need adjusting before reuse. Run the Python as `.venv/bin/python -I` from `~/.claude/tools/likeness-fit/`.
- **Numbers.** `crates/character_customisation/tools/eye_opening/results/`: `o1.json` (outlines lined up on the centre), `o1h.json` (in the head's frame), `iris_ko.json`, `proof_*.json`, `proofh_*.json` and `power_test.json`.
- **Masks and pictures.** `~/.claude/tools/likeness-fit-data/eye-opening/masks/` holds every mask and render with `meta.json`, which gives each eye's centre and the scale. The pictures are in `~/.claude/tools/likeness-fit-data/eye-opening/pics/`.

## What comes next

1. The HQ takes the question above to David: should our flat top come from a lower upper arch, or from a lid that hangs into the opening as KOTOR's does?
2. Port the score to Rust in the eye solve, with KOTOR's side read once from the masks into a file, and the fold guard and the brow's crease as guards. The browser search was only a test.
3. Solve all 56 heads, then judge the result from the front, above, in profile and below, open and closed, in viewer 2's light, before calling it working.
4. Read pfha05's corners, which the handles could not reach.

## How to undo

Nothing live changed. Delete the branch `eye-opening`, its worktree, `hq/parallel/eye-opening`, `hq/viewer2-eyeopen` and `likeness-fit-data/eye-opening`.
