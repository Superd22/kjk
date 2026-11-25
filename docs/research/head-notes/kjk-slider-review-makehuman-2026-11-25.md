# MakeHuman in the head customizer, as of 2026-11-25

This note is an appendix of `kjk-slider-review-2026-11-25.md`. It was written by a read-only research pass on 2026-11-25. David had asked whether MakeHuman should come back as the base of the head customizer, because making sliders keeps running into problems, so the pass gathered what the files say about MakeHuman's place in the system today. Each fact carries a tag. "Read in a file" means the fact was read in a note, a script or a transcript. "Measured" means it was measured during this pass. "Inference" means it is the author's conclusion and was not checked directly.

The research notes are in `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/`. The fit tools are in `~/.claude/tools/likeness-fit/`, and their data is in `~/.claude/tools/likeness-fit-data/`. The scripts that made the measurements of this pass are in `~/.claude/tools/likeness-fit/scan/trials-2026-11-25-makehuman/`. Their README says how to run each one and what it gave.

## 1. What from MakeHuman is still in the system

- The kit's base mesh is MakeHuman's head. It has 4,750 vertices, which become 4,553 when the copies along the texture seams are welded, and 9,016 triangles. (Read in `2026-11-17-head-parts-and-controls.md:43`.)
- The kit's triangles in `likeness-fit-data/sliders/input/tris.bin` are identical to those of the MakeHuman export. (Measured.)
- `likeness-fit/export_mh.py` cut the head out of MakeHuman's `base.obj` above y = 5.3 dm. It split vertices at the texture seams and added the vertices of the eye joints. (Read in `export_mh.py:12-48`.)
- The base head is MakeHuman's mesh laid onto FLAME 2023's average head by `likeness-fit/scan/flame_transfer.py`. That script wraps the mesh onto FLAME's average head with `wrap.py`, snaps it onto FLAME's surface and carries FLAME's 300 shapes over to it. (Read in `flame_transfer.py:78, 102-114`.)
- The transfer keeps MakeHuman's own lids within 15.5 mm of each eye's centre. It thins that lid skin to 0.35 of its height. (Read in `flame_transfer.py:27-31, 141-186`.)
- The transfer also keeps MakeHuman's own shape inside the nostrils and adds a learned nose correction. (Read in `flame_transfer.py:122-140, 192`.)
- The kit's base (`sliders/input/base.bin`) is identical to the `base` in `flame/targets.npz`. (Measured.)
- The texture layout is no longer MakeHuman's. The new layout comes from `kotor_layout.py` and is saved as `layout_v2.npz`. Its seams raised the vertex count to 5,716. (Read in `2026-11-19-head-roadmap.md:557`.)
- Viewer 2's head has 5,852 vertices. `viewer_map.bin` maps them back to the kit's 4,750. (Read in `kjk-nose-symmetry-2026-11-23.md`, and measured.)
- The skin weights are not MakeHuman's. `likeness-fit/build_rig.py` paints them for KOTOR's face bones, and it computes the lid weights on each head's own shape. (Read in `build_rig.py:1-8, 77-124`.)

## 2. When and why MakeHuman's sliders stopped being the slider set

- On 2026-11-17, in session 530a0352, the plan agreed was to "replace MakeHuman's artist shapes with shapes learned from real scans". (Read in the memory note `likeness-fit-tool.md:30`.)
- On twelve scanned heads, the 194 sliders left a mean gap of 1.02 mm. The 100 ICT shapes left 0.99 mm. The two sets together left 0.85 mm, "and the face becomes lumpy". (Read in `2026-11-17-head-sub-systems-plan.md:29-41`.)
- On the same heads, the 300 FLAME shapes left 0.72 mm with a weak prior and 0.82 mm with a strong prior. Every vertex left free reached 0.15 mm. (Read in the same lines.)
- That scan test held each one-sided target between 0 and 1, which is MakeHuman's normal range. It used a ridge penalty of 1e-5. (Read in `likeness-fit/scan/capacity.py:115, 132`.)
- The "194 sliders" are not all MakeHuman's. 180 of them come from MakeHuman. The other 14 are our own eye controls, added by `likeness-fit/eye_targets.py` (upper lid, lower lid, width, tilt, lid fold, socket and shift, for each eye). (Measured.)
- On the 57 KOTOR heads, in fit version 5, the face gap was 0.70 mm with FLAME, about 1.0 mm with MakeHuman and about 1.9 mm with the named controls. (Read in `head-notes/kjk-kotor-heads-handoff-2026-11-19.md:38`.)
- The same handoff says that MakeHuman's result was "partly bought with pointed skulls". (Read in the same line.)
- The handoff also says: "MakeHuman's sliders at their limits turn noses inside out and make pointed skulls. Their low scores are misleading." (Read in `kjk-kotor-heads-handoff-2026-11-19.md:55`.)
- On 2026-11-18 at 21:31, in session f219be06, the assistant explained the skulls. It said: "Its sliders tie the face to the skull's height, so the fit raises the hidden skull to fix the face." (Read in the transcript.)
- `kotor_fit.py` holds every MakeHuman target between 0 and 1, which is inside MakeHuman's normal range. (Read in `likeness-fit/scan/trials-2026-11-18/kotor_fit.py:142`.)
- That fit has no prior. Its docstring says: "No pull holds the weights small: only each slider's own range limits it." (Read in `kotor_fit.py:293`.)
- A slider's decrease target and its increase target are separate unknowns in that fit, so both can be on at once. (Read in `kotor_fit.py:131`.)
- So the inside-out noses and the pointed skulls happened with every slider inside its own range. They came with no prior, with many sliders stacked, and possibly with both sides of one slider on together, which MakeHuman's own interface does not allow. (Inference.)
- On average, 21.2 of the 394 bounded values in the MakeHuman fit sat at a limit on each head. The median was 12 and the maximum was 152. (Measured from `kotor_fit_v5.json`.)
- The skin with no target under it moved 7.43 mm on average in the MakeHuman fit and 6.53 mm in the FLAME fit. (Measured.)

## 3. A fit with MakeHuman's sliders inside their normal range

Yes, such a fit exists, but it had no prior. The results are in `likeness-fit-data/kotor-heads/kotor_fit_v5.json`, over 57 heads. (Measured with `fit_table.py`.)

| Zone | MakeHuman, mean (95th percentile) | FLAME, mean (95th percentile) |
|---|---|---|
| Face | 1.00 mm (2.40) | 0.70 mm (1.47) |
| Forehead | 1.62 mm (3.14) | 1.05 mm (1.79) |
| Brows | 1.49 mm (2.84) | 0.81 mm (1.36) |
| Around the eyes | 1.08 mm (2.52) | 0.93 mm (2.82) |
| Nose | 0.79 mm (1.77) | 0.56 mm (1.11) |
| Cheeks | 1.13 mm (2.27) | 0.77 mm (1.25) |
| Mouth | 0.72 mm (1.55) | 0.51 mm (0.98) |
| Chin | 1.40 mm (2.82) | 0.80 mm (1.32) |
| Jaw | 1.14 mm (2.17) | 0.81 mm (1.35) |

- The average head with no sliders scored 2.29 mm. (Measured.)
- The MakeHuman fit started from MakeHuman's own average head, with gender 0.5 and age 0, and not from the FLAME base. (Read in `kotor_fit.py:128-130`.)
- No MakeHuman fit of the KOTOR heads with a prior or a ridge penalty was found. (Searched the fit scripts and every `kotor_fit*.json` result.)
- MakeHuman was left out of fit versions 6 and 7. (Measured.)

## 4. MakeHuman's targets on disk

- The targets are in `~/.claude/tools/likeness-fit-data/likeness/head.json` and `targets.bin`. There are 194 modifiers, 380 modifier targets and 16 macro targets, for 396 targets in all. (Measured.)
- 180 of the modifiers, with 352 targets, are MakeHuman's own. The other 14 modifiers, with 28 targets, are ours. (Measured.)
- The targets are stored by vertex number on the same 4,750 vertices as the current base. So they can be added to it vertex by vertex. (Measured.)

### How to load them

- Load the head with `Head(os.path.expanduser("~/.claude/tools/likeness-fit-data/likeness"))` from `likeness-fit/head.py`. It reads `head.json` and `targets.bin`, or `targets.b64.txt` when the binary file is missing.
- `head.by_name[name]` gives a modifier's index. `head.modifiers[i]` is a dictionary with `name`, `label`, `group`, `side`, `neg` and `pos`.
- `neg` is the number of the decrease target and `pos` is the number of the increase target. A value of -1 means the modifier has no such target. The 8 one-sided modifiers have only `pos` and carry `"oneSided": true`.
- `head.dense(t)` returns target t as a float64 array of 4,750 by 3. Each row is that vertex's offset in metres at a weight of 1. Vertices the target does not touch are zero. (Measured. The nose width increase moves 448 vertices, by 3.4 mm at most.)
- A slider value v between -1 and 1 means v times the `pos` target when v is positive, and -v times the `neg` target when v is negative. This is what `Head.target_weights` does.
- In the file, each target is a count, then that many 16-bit vertex numbers, then three 16-bit offsets per vertex. An offset unit is 1/50,000 m, which is 0.02 mm. (Read in `head.py:5` and `export_mh.py:145-153`.)
- Paired modifiers carry the suffix `-L` or `-R` on the name, `side` is `L` or `R`, and `pair` names the other side. `L` is the character's left, which is +x. Central modifiers have `side` `C`.
- The 16 macro targets are listed in `head.macro`, by names such as `universal-female-young` and `african-male-old`. `Head.macro_weights(gender, age, regions)` mixes them.

### Units, scale and frame against the current base

- The offsets are in metres. The export divided MakeHuman's decimetres by 10. (Read in `export_mh.py:35, 69`.)
- The offsets use MakeHuman's axes. +x is the character's left, +y is up and +z points forward out of the face. The current base uses the same axes, because `flame_transfer.py` maps FLAME into our head's frame. The left eye sits at x = +30.8 mm on MakeHuman's head and at x = +29.5 mm on the base. So no axis change is needed. (Read in `flame_transfer.py:84-85`, and measured.)
- The offsets were made for MakeHuman's head, which is larger than the current base. The best fit of scale and rotation on the face skin maps MakeHuman's raw head onto the base with a scale of 0.959 and a turn of 2.0 degrees. From MakeHuman's average head the scale is 0.960 and the turn is 1.7 degrees. (Measured with `target_frame.py`.)
- The eye centres are 61.5 mm apart on MakeHuman's raw head and 59.0 mm on the base. The skin kept above y = 0.62 m is 233.0 mm tall on MakeHuman's raw head and 214.3 mm on the base, which is 8.7% taller. (Measured.)
- To add a MakeHuman target to the base at the base's size, multiply its offsets by about 0.96. Turning them by the 2 degrees is optional. The shift does not matter, because these are offsets and not positions. (Inference from the measures above.)
- The 8% size mismatch in the 2026-11-19 handoff was about the KOTOR wrap. That wrap sized each KOTOR head to the MakeHuman head instead of the FLAME base, and it was fixed then. The same size gap applies to the targets, and it measures 4% by the best fit and 8.7% by height. (Read in the transcript of session f219be06 on 2026-11-19 at 00:09, and measured.)
- A target was shaped on MakeHuman's surface. Where the base's surface differs from MakeHuman's, for example at the thinned lids and around the nostrils, the target may push in a slightly wrong direction. (Inference.)

### The 194 modifier names by zone

Names of paired modifiers are given once, without `-L` or `-R`. Each of them exists for both sides. Names marked "one-sided" have only an increase target.

- **Head shape, 17, central.** These are the modifiers that move the skull with the face. `head-angle-in-out`, `head-scale-vert-decr-incr`, `head-trans-backward-forward`, `head-trans-down-up`, `head-fat-decr-incr`, `head-invertedtriangular` (one-sided), `head-diamond` (one-sided), `head-oval` (one-sided), `head-rectangular` (one-sided), `head-trans-in-out`, `head-back-scale-depth-decr-incr`, `head-round` (one-sided), `head-age-decr-incr`, `head-scale-depth-decr-incr`, `head-scale-horiz-decr-incr`, `head-triangular` (one-sided), `head-square` (one-sided).
- **Forehead, 4, central.** `forehead-temple-decr-incr`, `forehead-trans-backward-forward`, `forehead-scale-vert-decr-incr`, `forehead-nubian-decr-incr`.
- **Brows, 3, central.** `eyebrows-angle-down-up`, `eyebrows-trans-down-up`, `eyebrows-trans-backward-forward`.
- **Eyes, MakeHuman's 17 pairs.** `eye-corner1-down-up`, `eye-height1-decr-incr`, `eye-scale-decr-incr`, `eye-push1-in-out`, `eye-eyefold-down-up`, `eye-height3-decr-incr`, `eye-height2-decr-incr`, `eye-bag-decr-incr`, `eye-push2-in-out`, `eye-trans-down-up`, `eye-bag-height-decr-incr`, `eye-epicanthus-in-out`, `eye-eyefold-angle-down-up`, `eye-bag-in-out`, `eye-corner2-down-up`, `eye-trans-in-out`, `eye-eyefold-concave-convex`.
- **Eyes, our own 7 pairs (not MakeHuman's).** `eye-upper-lid`, `eye-lower-lid`, `eye-width`, `eye-tilt`, `eye-lid-fold`, `eye-socket`, `eye-shift`.
- **Nose, 21, central.** `nose-nostrils-angle-down-up`, `nose-flaring-decr-incr`, `nose-curve-concave-convex`, `nose-scale-depth-decr-incr`, `nose-scale-vert-decr-incr`, `nose-point-width-decr-incr`, `nose-scale-horiz-decr-incr`, `nose-width1-decr-incr`, `nose-trans-backward-forward`, `nose-trans-down-up`, `nose-hump-decr-incr`, `nose-nostrils-width-decr-incr`, `nose-trans-in-out`, `nose-greek-decr-incr`, `nose-point-down-up`, `nose-width2-decr-incr`, `nose-width3-decr-incr`, `nose-septumangle-decr-incr`, `nose-base-down-up`, `nose-compression-compress-uncompress`, `nose-volume-decr-incr`.
- **Mouth, 22, central.** `mouth-lowerlip-height-decr-incr`, `mouth-scale-horiz-decr-incr`, `mouth-cupidsbow-decr-incr`, `mouth-laugh-lines-in-out`, `mouth-scale-depth-decr-incr`, `mouth-lowerlip-volume-decr-incr`, `mouth-angles-down-up`, `mouth-upperlip-ext-down-up`, `mouth-lowerlip-width-decr-incr`, `mouth-trans-backward-forward`, `mouth-upperlip-width-decr-incr`, `mouth-scale-vert-decr-incr`, `mouth-dimples-in-out`, `mouth-upperlip-height-decr-incr`, `mouth-upperlip-volume-decr-incr`, `mouth-cupidsbow-width-decr-incr`, `mouth-lowerlip-ext-down-up`, `mouth-upperlip-middle-down-up`, `mouth-trans-down-up`, `mouth-trans-in-out`, `mouth-lowerlip-middle-down-up`, `mouth-philtrum-volume-decr-incr`.
- **Chin and jaw, 8, central.** `chin-jaw-drop-decr-incr`, `chin-height-decr-incr`, `chin-prominent-decr-incr`, `chin-bones-decr-incr`, `chin-width-decr-incr`, `chin-cleft-decr-incr`, `chin-triangle` (one-sided), `chin-prognathism-decr-incr`.
- **Cheeks, 4 pairs.** `cheek-trans-down-up`, `cheek-volume-decr-incr`, `cheek-inner-decr-incr`, `cheek-bones-decr-incr`.
- **Ears, 11 pairs.** `ear-lobe-decr-incr`, `ear-shape-square-round`, `ear-trans-backward-forward`, `ear-rot-backward-forward`, `ear-trans-down-up`, `ear-scale-vert-decr-incr`, `ear-flap-decr-incr`, `ear-shape-pointed-triangle`, `ear-scale-decr-incr`, `ear-scale-depth-decr-incr`, `ear-wing-decr-incr`.
- **Neck, 10, central.** `measure-neck-circ-decr-incr`, `measure-neck-height-decr-incr`, `neck-scale-depth-decr-incr`, `neck-trans-backward-forward`, `neck-double-decr-incr`, `neck-trans-in-out`, `neck-back-scale-depth-decr-incr`, `neck-scale-horiz-decr-incr`, `neck-scale-vert-decr-incr`, `neck-trans-down-up`.
- **Asymmetry, 31.** Each moves one side against the other, from left to right. `asym-brown-1-l-r` and `asym-brown-2-l-r` (the brows), `asym-cheek-1-l-r`, `asym-cheek-2-l-r`, `asym-ear-1-l-r` to `asym-ear-4-l-r`, `asym-eye-1-l-r` to `asym-eye-8-l-r`, `asym-jaw-1-l-r` to `asym-jaw-3-l-r`, `asym-mouth-1-l-r`, `asym-mouth-2-l-r`, `asym-nose-1-l-r` to `asym-nose-4-l-r`, `asym-temple-1-l-r`, `asym-temple-2-l-r`, `asym-top-1-l-r`, `asym-top-2-l-r`, and two body ones, `asymm-breast-1-l-r` and `asymm-trunk-1-l-r`.

Only the eyes, the cheeks and the ears come in left and right pairs. Every other group is central and made symmetric by MakeHuman.

### The MPFB2 clone is in a temporary folder

The MPFB2 source that `export_mh.py` reads is in `/private/tmp/claude-501/-Users-david-perso-kjk/51f97dae-ea85-4ddb-aded-e32134362d75/scratchpad/mh/mpfb2`. macOS empties `/private/tmp` when the machine restarts, so this clone can disappear at any time. It can be cloned again from https://github.com/makehumancommunity/mpfb2. The research notes cite commit `9de0707fdc88438d7c53a1a2ac7937d9221e2431`. The export itself (`head.json` and `targets.bin`) is kept in `likeness-fit-data/likeness/` and does not need the clone.

## 5. Mirror symmetry of the vertex layout

These were measured with `mirror_pairs.py` and `symmetry_by_step.py`.

- On the raw MakeHuman head, all 4,553 welded vertices have a mirror partner within 0.01 mm. (Measured.)
- The mesh before the wrap onto FLAME (`flame/wrapped.npz`, array `start`) is still exactly symmetric. (Measured.)
- After the wrap (array `wrapped`), MakeHuman's mirror pairs lie a median of 1.46 mm apart. (Measured.)
- On the current base, 1 vertex has a mirror partner within 0.01 mm, and 490 have one within 0.5 mm. The median gap to the nearest mirrored vertex is 1.37 mm. (Measured.)
- MakeHuman's own pairs lie a median of 1.53 mm apart on the current base, and 3.78 mm at the 95th percentile. (Measured.)
- So the symmetry was lost in the wrap onto FLAME's average head, which slid the vertices along the surface unevenly. (Inference from those numbers.)
- The nose symmetry note found a similar median of 1.18 mm and named the layout as the cause of the crooked nose tips. (Read in `head-notes/kjk-nose-symmetry-2026-11-23.md:19`.)
- The vertex numbers still hold MakeHuman's mirror pairs. These pairs could be used to make the layout symmetric again. (Inference.)

## 6. David's own words

These come from `user_msgs.txt`, the extract of David's messages from every past conversation.

- Session 51f97dae, 2026-11-16 at 21:43. "yeah we can use MakeHuman as a base … happy for you to look at Makehuman if you think it's a good base".
- Session 530a0352, 2026-11-17 at 10:36. "free vertex looks ok, not great but ok, but omg sliders look either horrible or like caricatures".
- Session 530a0352, 2026-11-17 at 10:42. "nah i'm happy having many sliders, we'll hide some by default".
- Session 530a0352, 2026-11-17 at 13:48. "i'm logged in at https://flame.is.tue.mpg.de/download.php".
- Session f219be06, 2026-11-18 at 17:56. "we already proved we could do it from the makehuman face".
- Session f219be06, 2026-11-18 at 18:37. "and how many was that in MakeHuman ?"
- Session f219be06, 2026-11-18 at 20:31. "Why is makehuman layout the obvious choice if we use FLAME ?"
- Session f219be06, 2026-11-18 at 21:59. "talk to me about how we're gonna let people edit FLAME in UI ?"
- Session 10035d93, 2026-11-19 at 10:06. "prove to me we can do all KOTOR heads with our flame."
- Session 32279b05, 2026-11-24 at 13:22. "starting from SCRATCH on both fitting FLAME to the jaws and then creating sliders".
- Session ebb29758, 2026-11-25 at 20:44. "is it worth it bringing back makehuman?"

## 7. What the research notes concluded about slider sets made by artists

- `2026-11-16-character-sculpting.md:297` describes "Design C", which has 30 to 60 signed blend shapes made by hand in MPFB's style. The note calls it the most expensive option, because it needs a 3D artist. Lines 122 to 145 of the same note favour local statistical regions, with a prior or hard ranges to keep faces believable.
- `2026-11-16-character-creation-tech.md:328` concludes that "a hand-sculpted set of named sliders is the realistic scope". It judged a statistical model impractical, because it assumed no scans were available.
- `2026-11-17-head-sub-systems-plan.md:47-49` finds that about 1 mm is what roughly a hundred fixed shapes reach on new people. It also finds that the learned ICT shapes drift toward one young, slim face.
- `2026-11-18-open-source-character-customizers.md:38-42` says that almost every open-source creator is built on MakeHuman's assets. It also says that MakeHuman's face sliders "fit real heads less closely than the FLAME shapes". Line 208 says that UMA's face uses bones and blend shapes made by artists, with no learned face space.
- `2026-11-21-head-measures-and-sliders-guide.md:88` records that sliders learned by regression were tangled and also turned the nostril's wall inside out. It also records that named sliders, each tied to one measure, were "the best system we've had".
- `2026-11-17-morphable-model-list-survey.md:527-528` ranks ICT first and FLAME second. It does not compare them with sets made by artists.
- `2026-11-18-kotor-head-meshes.md` does not mention MakeHuman or FLAME.
