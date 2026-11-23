# The lower nose: the dimples beside the tip

This note belongs to the conversation `nose-lower`, started by the Face 3D Features HQ on 2026-11-22 from `head-briefs/brief-nose-lower.md`. It serves B1, B2 and B3 for the nose. The worktree is `.claude/worktrees/nose-lower` on the branch `nose-lower`, cut from `character-customisation` at 28ed5edd. The viewer stack is `hq/parallel/nose`, served on port 8774.

## Step 0: whose dimples, and how many heads

**The dimples are ours.** David said so at the same time ("lower nose dimples are ours fyi"), and the pictures agree. KOTOR's Kreia and Bastila have a smooth, round tip that runs into the wings with no notch. Our Kreia and Bastila have a small hollow on each side of the tip, where the tip's lower edge meets the front of the wing. Seen from the front, it reads as a dark notch on each side of the tip, which splits the bottom of our nose into three lobes.

**The dimple is a shape in the mesh, not the paint.** It shows in clay as well as in viewer 2's "In game" light with our paint.

**This is the first of the brief's three cases.** It is a repair of our construction, not a missing control and not a fit fault.

The pictures were taken between 22:00 and 22:20, before the nose's 18th slider (Root width) folded into viewer 2 at 22:23. Root width moves the skin beside the top of the nose, not the lower nose, so these pictures are still a fair "before" for the lower nose. That is an assumption and has not been checked.

Pictures, KOTOR on the left of each pair and ours on the right, hair off:
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/p_kreiah_sheet.png` and `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/p_bastilah_sheet.png`. The top row is viewer 2's light from the front, the three-quarter view and a low three-quarter view. The middle row is the same in clay. The bottom row is the profile in viewer 2's light, then the view from below in viewer 2's light and in clay.
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/p_kreiah_closeup.png` and `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/p_bastilah_closeup.png`. These are closer: front, three-quarter and below, in viewer 2's light on top and clay underneath.
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/ours_top_vs_clean.png`. Ours only, front, in viewer 2's light. The top row holds the six heads with the deepest dimples by the reading below (Bao-Dur, Jaesa, Kreia, pmha06, pmha04, Bastila). The bottom row holds six heads with shallow or no dimples (pmhc04, the Handmaiden, the Sith apprentice, Dodonna, Carth, pfhb04).

### How the heads were counted

The reading was taken from viewer 2's own built heads, so it reads exactly what David sees. For each of the 57 heads, a headless Chrome loaded viewer 2 on port 8774 and cast rays straight from the front onto our skin and onto KOTOR's mesh. The rays form a grid with a 0.75 mm step, 40 mm wide, from just below the mouth to 10 mm below the eyes. Each ray gives the depth of the surface.

A dimple is a spot lower than the surface round it in every direction. So at each point, the reading takes the surface 2, 3 and 4 mm away in four directions (across, up and down, and the two diagonals). For each direction, it averages the two opposite points and subtracts the centre. The smallest of the four is the pit depth, and it is positive only when the point is a hollow in every direction. A groove, such as the crease round the wing, is not a hollow along its own length, so it reads near zero.

The reading only counts the zone where the dimples sit: between 1.5 and 9 mm to the side of the tip, from 5 mm below the tip's front point to 1.5 mm above it, and between 1.5 and 8.5 mm behind the tip. Without that zone, the reading also picks up the crease at the top of the wing and the edge of the nostril, on KOTOR's heads as well as ours.

Results, the deeper side of each head:
- 14 of our 57 heads have a pit of 0.15 mm or more: Bao-Dur 1.74 mm, Jaesa 0.59, Kreia 0.59, pmha06 0.47, pmha04 0.32, Bastila 0.32, Terena Adare 0.30, pfha02 0.27, Carth 0.18, Elder A male 0.18, Commoner B female 0.17, improved Bastila 0.17, pfhb04 0.16 and Malak as a Jedi 0.15.
- 2 of KOTOR's 57 heads read 0.15 mm or more: Terena Adare 0.74 mm and Elder A male 0.41. Neither has been looked at in a picture yet, so they may be a different shape that the zone also catches.
- The other 43 of our heads read below 0.15 mm, and most read below zero, which means no hollow at all.

### What this reading is not yet

It is a first count, not a proven measure. Three things are open, and they are the next step's work under the four checks of the measures guide:
- The left and right sides of one head can differ a lot. Bao-Dur reads -0.67 mm on one side and 1.74 on the other, and Jaesa -0.42 and 0.59. Our heads are built symmetric, so this is the reading's own wobble, probably from the 0.75 mm grid and the edges of the zone. Check 1 cannot pass until it is much smaller.
- The 0.15 mm line is a guess. On the six top heads the notch is easy to see in the pictures. On Carth and pfhb04, which read 0.18 and 0.16, a smaller notch is still visible, while pmhc04, the Handmaiden and the Sith apprentice look smooth.
- KOTOR's spread on this reading is small: almost every KOTOR head reads near zero. That fits the finding that the dimple is ours alone, but it means the measure is a guard against a fault rather than a target with variety to reproduce (check 3 in the brief's sense).

## Tools made in this step

All in the scratchpad `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/`:
- `shoot.mjs` drives a headless Chrome over viewer 2. It is copied from the under-jaw conversation's tool, with two additions: a shot can run JavaScript to place the camera, and a probe's result can be written to a file.
- The stack's `viewer2.js` on port 8774 is a copy of the shared one, not a link. It adds `noseCloseUp(d, yaw, pitch, up)`, which puts the camera d metres from a point above the mouth, and exposes `sceneK` and `kotorGroup`. The shared viewer 2 is untouched.
- `depth.js` is the probe that casts the rays. Its output for each head is in `depth/<head>.json`.
- `pit.py`, `zone.py`, `count.py`, `where.py` and `pitpic.py` read the depth grids. They are light Python. If the measure is kept, it moves to Rust.

## A fault in my own pictures, found and fixed

At 22:23 the nose's shared files moved to `sliders_r4_root.json`. My stack had been seeded at 21:59 without that file. Viewer 2 then fell back to the smoothed fit head, and said so only in its status line. The first version of `ours_top_vs_clean.png` was made at 22:29 and showed fit heads. The Kreia and Bastila sheets (22:02 to 22:04) and the first 57-head depth run (22:10 to 22:19) came before the fold and read the slider heads. I copied the r4 files into the stack, and `shoot.mjs` now stops when viewer 2 is not showing the slider-built head. Every stack seeded before 22:23 has the same silent fallback.

The 57 heads were read again on the slider heads with a 0.5 mm grid (`depth2/`, results in `zone2.txt`). The same 14 heads read 0.15 mm or more. On KOTOR, three heads do: Terena Adare at 0.66 mm, Bao-Dur at 0.49 mm and Elder A male at 0.42 mm.

## The cause: Tip width's narrow end

On Kreia and Bastila, each of the 18 nose sliders was set back to its zero in turn, and the hollow was read again. Only Tip width removes it. On Kreia the hollow falls from 0.67 mm to -0.42 mm, and on Bastila from 0.30 mm to -0.16 mm. No other single slider moves it by more than 0.2 mm.

Sweeping Tip width over its range shows the same thing on every head tried (Kreia, pmhc04 and pmha01), with their presets and with every other nose slider at zero. From -3 upward there is no hollow. Below about -4 it starts, and at the range's end of -6.7 it is 0.7 to 1.1 mm deep. Kreia's Tip width is -5.92 and Bastila's is -5.37, the two narrowest of all 57 heads, which is why David saw it on exactly those two.

The reason is the blind spot the HQ suspected. Tip width is made from bumps on the tip alone, and the maker holds the 14 other proportions and the 3 outlines still while it narrows the tip. Nothing it holds reads the front of the lower nose between the tip and the wing. So the cheapest narrowing pulls the sides of the tip in and leaves the skin in front of the wings behind, and that step is the dimple.

The 14 heads fall into two groups:
- Six heads have a narrow Tip width, from -2.5 to -5.9: Kreia, Bastila, Bao-Dur, Malak as a Jedi, the improved Bastila and Jaesa. This is the fault David saw.
- Five heads have a Tip projection at the far low end, from -11 to -13: pfha02, pmha06, pmha04, Terena Adare and Elder A male. Their hollow has another cause, and pmha06 also shows a slit above the tip. Tip projection's low end is already on the board as a fold fault. It is not part of this step yet.

## The prototype: hold the hollow while Tip width is made

`nose.rs` now has `tip_hollow`, the same reading as the Python one, done on the measure's own surface with level cuts. It is the 15th proportion only when `NOSE_HOLLOW=1`, so nothing changes for anyone else (commit fc09691e). With the flag on, the maker holds it still like the other proportions.

The prototype works in the stack's own data folder `hq/parallel/nose/data`. It has its own `nose/marks.json` with a 15th entry, and its scale is a quarter of `spread_proportions[14]` (the mark value itself is not used by the maker's holds). `SLIDERS_ONLY=width_tip` remakes Tip width into `nose/sliders_try.json`. `scratchpad/merge.py` puts it into a copy of `sliders_r4_root.json` in place of the live Tip width. The live file is kept as `nose/sliders_r4_root.orig.json`, and the run scripts always copy it back afterwards.

Loop 1, with a hold scale of 0.125 mm, roughly halved the hollow at the narrow end. Kreia went from 0.50 mm (the same slider remade without the hold) to 0.24 mm, Bastila to 0.12 mm, and pmhc04 with every other nose slider at zero from 0.51 to 0.19 mm. The remade slider reaches -5.90 to 8.05, against live's -6.73 to 8.04, because the maker's span comes from KOTOR's spread. Beyond its last key a slider holds the last key's shape.

Loop 2 uses a hold scale of 0.03 mm.

### Loop 2's result, and why the step stops here

With the hold scale at 0.03 mm, the hollow at Tip width's narrow end is 0.05 mm on Bastila's preset, 0.02 mm on pmhc04's and 0.23 mm on Kreia's. Live reads 0.94 mm on Kreia and 0.68 mm on pmhc04 at the same setting. With every other nose slider at zero, Kreia reads 0.07 mm. The presets were not solved again, so each head keeps its live values with the new Tip width under them.

The pictures do not show a clear win. They are in `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/loop2_game.png` and `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/pics/loop2_clay.png`. Each row is one head, Kreia, Bastila, pmhc04 and Bao-Dur. For the front, the three-quarter view and the view from below, the row shows KOTOR, then live, then loop 2. The notch beside the tip is a little softer on Bastila. On Kreia it is still plainly there. On every head our tip is still a pinched, pointed wedge from the front, where KOTOR's Kreia and Bastila have a round ball of a tip.

My reading of why: KOTOR's Kreia and Bastila do not have narrow tips from the front. Their tips are round balls that narrow behind the front, and Tip width reads its width 4 mm behind the front, seen from below, so it calls them narrow. Our slider then narrows the whole tip, which makes the wedge and the notches. Holding the hollow only stops the notch from getting deeper. It cannot turn the wedge into a ball. If this is right, the repair is a measure of the tip's shape from the front, such as its outline or how round it is, and a slider or a change to Tip width that makes a round tip. That changes what is being built, so it goes to the HQ and David before a third loop. It has not been proved yet. The next check is to read KOTOR's tips from the front on all 57 heads.

How to undo the prototype: nothing live has changed. `hq/parallel/nose/data/web/nose/sliders_r4_root.json` is the live file again (the run scripts copy `nose/sliders_r4_root.orig.json` back). The Rust reading is off unless `NOSE_HOLLOW=1`.

## David's answer, and the tip's asymmetry (2026-11-22, late)

David approved a rebuild of the tip. His condition is that measures which catch the fault come first. The holding patch stays in the branch and will not be folded. He also saw that the tip is asymmetrical on most of our noses and symmetrical on KOTOR's.

### How big the asymmetry is

Each tip was read on the 0.5 mm depth grids (`depth2/`, `asym2.py`). Each mesh is mirrored about its own best vertical line, found by a search over 6 mm in steps of 0.1 mm. The difference between the tip and its mirror image is then read over the tip, 11 mm to each side and 5 mm above and below its front point, down to 6 mm behind the front. The 95th percentile of that difference is the head's asymmetry.

KOTOR's median is 0.18 mm and ours is 1.15 mm. Ours is the worse of the two on 54 of the 57 heads.

### Where it comes from

Four builds of each head were read in viewer 2's own builder (`src.js`). The probe needs two extra calls, `buildFrom` and `startOf`, so the stack now serves its own copy of `sliders.js`.
- The base head alone reads 0.29 mm. That is the reading's own noise floor on our mesh, so the base head is symmetrical.
- Each head's start shape alone, which is the fit with every feature's shape taken out, reads 0.29 to 0.45 mm. So the fit is not the cause.
- The base head with only the head's nose slider values reads 1.12 to 1.53 mm on Kreia, pmha05, Bastila and Commoner B male. That is the whole asymmetry of the head as shown.

So the nose sliders move the two sides by different amounts. On the base head, one slider at a time (`one.js`, on Kreia's values and at each range end), the asymmetric sliders are:
- Tip width: 1.48 mm at Kreia's -5.92, 1.87 mm at -6.73 and 1.00 mm at 8.04.
- Tip bluntness: 1.16 mm at Kreia's 0.86, 1.63 mm at -4.70 and 8.9 mm at 3.18.
- Tip projection at its low end of -13.33: 2.36 mm.
- Nose length at its ends: 1.30 and 1.06 mm. Wing height at its ends: 1.39 and 1.03 mm. Bridge height at -13.02: 1.56 mm.
- Every root slider, every bridge slider at Kreia's values, Root place, Upper bridge and Root width stay at the 0.29 mm floor.

### The cause in the code

The maker builds sliders from bumps (`maker.rs`, `bumps`). A bump off the midline is mirrored onto the other side of the face. A bump whose centre lies within 1 mm of the midline is treated as a midline bump and is not mirrored. Its Gaussian stays centred wherever its vertex happens to be. On the nose (`examples/bump_centres.rs`), the tip's only midline bump sits at x = -0.71 mm. The base's three sit at -0.41, -0.47 and +0.91 mm, the bridge's at +0.99, and the root's two at +0.91 and +0.93. A bump 4 mm wide centred 0.71 mm off the midline moves a point 3 mm to one side by 0.85 of its peak and the point 3 mm to the other side by 0.65. That is a 30% difference between the two sides of the tip.

This is in the shared kit, not in the nose. The base head and the fit are clean. The same code builds the bumps of every feature made by the maker, so the jaw, the brow, the cheeks and the lips may carry the same fault along their own midlines. That has not been measured.

The repair is to make a midline bump symmetrical: move the y and z with the mean of the Gaussian at its centre and at the centre's mirror image, and move x with their difference. Every slider made from bumps then has to be made again, and every preset solved again. The change has not been made, because `maker.rs` is a shared file.

### The maker fix is right but small, and the main cause is the mesh's vertex layout (2026-11-23)

The fix to `maker.rs` was checked in viewer 2 on five heads. The 14 bump-made nose sliders were made again with it (`nose/all14_fixed.json` in the stack) and without it (`all14_prefix.json`), and each was put in place of the live ones. The tip's asymmetry with only the nose's values on the base head barely moved:
- Kreia: 1.61 mm before the fix, 1.58 mm after.
- Bastila: 1.11 to 0.96 mm.
- pmha05: 1.15 to 0.99 mm.
- Commoner B male: 0.93 to 0.97 mm.
- pmhc04: 0.81 to 0.70 mm.

`examples/nose_symmetry.rs` then read the tip's asymmetry on the measure's own surface, before and after the build's smoothing:
- The base head reads 0.44 mm before the smoothing and 0.35 mm after.
- Tip width at -5.9 reads 2.09 mm before the smoothing and 1.45 mm after, with the fix. So the smoothing is not the cause. It reduces the asymmetry.
- Single bumps on the tip, each moved 3 mm, read up to 1.2 mm, mirrored ones included.
- The zone's weights and the hidden vertices are symmetrical near the tip: 4 hidden vertices on each side, and mean weights of 0.987 and 0.981.
- The layout is not. Within 15 mm of the tip there are 64 merged vertices on one side and 69 on the other. A vertex's mirror image lies a median of 1.18 mm from the nearest real vertex, and up to 2.78 mm.

The decisive test was a field that is symmetrical by construction: a Gaussian centred on the midline at the tip, 3 mm high. Moving the skin forward (z) with it leaves the tip symmetrical, at 0.43 mm against the base's 0.44 mm, whether the Gaussian is 2, 4 or 8 mm wide. Moving the skin up (y) with a 4 mm Gaussian reads 1.05 mm. When a slider slides skin along the surface, the triangles between the moved vertices make a shape that depends on where the vertices lie. Our layout is not mirror-symmetrical, so the two sides come out different. The nose's tip sliders slide a lot of skin, which is why they are the worst.

So the main cause is the head mesh's vertex layout, under sliders that slide skin. The maker fix removes a real but small part.

Ways out, none of them tried:
- Give the head mesh a mirror-symmetrical layout, at least on the face. That is the real fix, and it is a large change. The mesh's layout carries the texture places, the rig's weights, the lid edges, the hidden flags and every feature's fields.
- Refine the mesh where sliders slide skin, so the triangles are small next to the bumps. That makes the error smaller without removing it.
- Build sliders that move skin forward and back rather than sliding it. That restricts the sliders.

## The tip's front shape as a measure (2026-11-23)

The brief's premise was that KOTOR's narrow-tipped heads have round ball tips that narrow behind the front. It is wrong as stated. Read in a level cut through the tip, KOTOR's Kreia is 0.8 mm wide 0.5 mm behind the front and keeps widening, to 11.3 mm at 5 mm back. Ours is wider at the very front (2.3 mm) and then stops widening, reaching 10.0 mm at 5 mm back. Bastila's is the same: ours is 2.3 to 2.7 mm narrower than KOTOR's from 3 to 5 mm behind the front, where the notch sits. The fault is a tip that is too narrow behind its front, not one that is too narrow at its front.

Two candidate measures were read on KOTOR's own meshes and through the four checks:
- **The tip's section** (`examples/tip_section.rs`, in the measure's frame on KOTOR's meshes). At each depth from 0.5 to 6 mm behind the front, it reads how far the tip reaches to each side of the tip's own centre, in three level cuts through the tip's height. The centre is the middle of the part within 1.5 mm of the front, because KOTOR's noses sit up to 1 mm off the frame's midline. Check 1: on the 45 game heads, KOTOR's left and right sides differ by a median of 0.17 to 0.25 mm, against a spread of 2.8 to 8.3 mm between heads from 1 mm behind the front onward, a ratio of 17 to 50. At 0.5 mm the ratio is only 5. Check 3: a head's right side is nearest its own left side on 27 of 45 heads, and its own sides are 5.8 times closer than other heads'. Check 2: it marks Bastila (11th worst of 57 against KOTOR) but not Kreia (31st), whose notch lies 2.5 mm below the cut.
- **The tip's outline from the front** (`scratchpad/tipcontour.py`, on viewer 2's depth grids). At 2, 3, 4 and 5 mm behind the front, it takes the outline of the skin within that depth of the front, as a radius at 48 angles around the region's own centre. Check 1: KOTOR's left and right sides differ by 0.15 mm, against 0.81 to 1.05 mm between heads, a ratio of 5.5 to 7.2. Check 3: a head's right side is nearest its own mirrored left side on 42 of 45 heads. Check 2: it ranks Kreia 12th and Bastila 21st of 57, so it does not single them out. A notch is small against the whole outline.

So both pass checks 1 and 3, and neither sees David's fault on its own. The hollow reading (`tip_hollow`) does see it, ranking Kreia 2nd and Bastila 8th of 57, but KOTOR's spread on it is about zero, so it is a guard rather than a measure with variety to reproduce. The plan for the rebuild is the outline as the measure the solve matches, and the hollow as a guard held at the base head's value. Check 4, the pictures of the extremes, has not been done.

## The bar for "no longer visibly lopsided"

The picture `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/ladder/ladder.png` shows tips from the front in viewer 2's light. In order: KOTOR's Kreia (0.08 mm) and Trask (0.53 mm), then ours at 0.45 (pfha05), 0.61 (pmhc04), 0.84 (pmba01), 1.20 (Bastila), 1.61 (Kreia), 2.03 (Commoner W female) and 3.36 mm (Kavar). Our tips up to 0.84 mm look even to me. Bastila's at 1.20 mm already shows a lopsided notch, and from Kreia's 1.61 mm up the tip plainly leans. KOTOR's own tips are 0.18 mm in the median head and 0.54 mm at the 90th percentile. I propose 0.8 mm as the bar, read with `asym2.py`. The light in viewer 2 comes from the upper left, so some of the difference in shading between the two sides is the light and not the shape.

## Refining the mesh is nearly as large as the layout

Our head mesh has 4,750 vertices, and that count is built into the kit. `measure.rs` holds the eye centre rings at fixed vertex numbers 4734 to 4749. Every feature's fields, the texture places, the rig's weights, the lid edges, the hidden flags and the stand-ins are stored per vertex. Adding vertices around the nose touches all of them, which is the cost David turned down for the layout.

A cheaper way that fits "refining the sliders": after the sliders are applied, a symmetry pass in the nose zone. Each nose vertex is moved part of the way toward the mirror image of the other side's surface, along its normal, a few times over. Once a head's surface is mirror-symmetrical, the layout no longer shows. It adds no vertices and changes no stored data. It is procedural and gives the same result for the same values on any head. It would stay below the eye line, so it does not touch the eye work. Its cost is a nearest-triangle search over the nose's 600 or so vertices per build. It has not been tried.

## Check 4 on the two tip measures (2026-11-23, the conversation `nose-tip-rebuild`)

This part was written by the conversation `nose-tip-rebuild`, which was split out of `nose-lower` to do the tip rebuild while `nose-lower` keeps the symmetry pass. The HQ stopped the night after this check, so nothing was built. No code file was touched.

### The fault and what is known, for whoever continues

David's fault, in his words: Kreia and Bastila "have fucking dimples near the tip it's so weird". Ours have a small hollow on each side of the tip, where the tip's lower edge meets the front of the wing. KOTOR's Kreia and Bastila have smooth tips.

The proved cause is Tip width's narrow end. Setting Tip width to 0 removes the hollow on Kreia and Bastila, and no other slider does. The hollow starts below a Tip width of about -4. The maker holds 14 proportions and 3 outlines while it makes Tip width, and none of them reads the front of the lower nose, so the cheapest narrowing leaves a step in front of the wings.

The corrected finding: KOTOR's narrow tips are not round balls. In a level cut through the tip, our tip is wider than KOTOR's at the very front and 2.3 to 2.7 mm too narrow 3 to 5 mm behind the front, on Bastila. That gap is the notch. KOTOR's narrow tips are shaped like a cone. They are narrow at the front point and widen steadily backward into the wings. Ours are a ball with steep sides that stops widening, and then the wings start with a step.

The two measures and their checks:
- The tip's outline from the front (`tipcontour.py`) passes check 1 (ratio 5.5 to 7.2), check 3 (42 of 45 heads) and now check 4. It fails check 2 on its own: it ranks Kreia 12th and Bastila 21st of 57.
- The tip's section in level cuts (`examples/tip_section.rs`, and `tipsec.py` on the depth grids) passes check 1 (ratio 17 to 50 from 1 mm behind the front), check 3 (27 of 45 heads, own sides 5.8 times closer than other heads') and now check 4. On check 2 it ranks Bastila 17th and Kreia 29th of 57 against KOTOR.
- The hollow reading (`tip_hollow` in `nose.rs`) ranks Kreia 2nd and Bastila 8th, but KOTOR has no spread on it. It is a guard, not a target.

### What check 4 showed

Both measures pass check 4. The heads each measure puts at its ends look like what the measure says.

The outline from the front:
- Its smallest outlines are old_w_m and Carth. old_w_m has a sharp, narrow wedge of a tip in viewer 2. Its largest outlines are pfha06 and pfha02, which have broad, blunt, flat tips. That is right.
- Its most alike pair is Commoner B female and pfhb04, which look like the same mesh in viewer 2, and the second pair is Commoner A female and its copy. Its most different pairs are Carth against pfha05 and Carth against Jolee.
- Its best fits, mod_hp_pfhb02 and Keanu, look the same as KOTOR from the front. Its worst fits, Carth (2.53 mm) and Dorak (2.55 mm), look plainly different: our Carth's tip is a pointed wedge where KOTOR's is round, and our Dorak's tip is longer and leans to one side.
- On Kreia (gap 1.62 mm), the drawing shows the fault directly. KOTOR's outlines at 2, 3, 4 and 5 mm behind the front are spaced apart, which is a cone. Ours are bunched together on the sides, which is a ball with steep sides, and they lean to one side.

The section across the tip:
- Its narrowest tips at 3 mm behind the front are old_w_m (6.3 mm) and Kenobi (6.5 mm). Its widest are pfha06 (16.7 mm) and Dorak (17.2 mm). Those look right in viewer 2.
- Its best fits are Jaesa and pmha01 (0.17 mm), and its worst are Dorak (3.4 mm) and Carth (4.1 mm).
- On our Kreia and Bastila the three cuts pass straight through the dark notches.

One weakness is shared by both measures. They are placed from the tip's front-most point. On Carth's KOTOR mesh that point sits on the tip's lower edge. The outline is then short from top to bottom, and the section's cuts straddle the underside of the tip. So Carth's extreme readings come partly from where the front point lies and not only from the tip's shape. The outline also has a flat top on every head, because it is cut 5 mm above the front point to leave out the bridge. Neither weakness stops the measures, but anyone who solves on them should look at Carth's pictures.

The pictures, all in `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/`:
- `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/v_small_large_half.png` shows KOTOR's Carth, old_w_m, pfha06 and pfha02 in viewer 2's light, from the front on top and from below underneath.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/v_alike_diff_half.png` shows KOTOR's Commoner B female, pfhb04, pfha05 and Jolee the same way.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/v_fits_s.png` shows KOTOR then ours from the front. The top row is mod_hp_pfhb02, Dorak and Carth, and the bottom row is Kreia and Bastila.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/outline_fit_kreia.png` and `outline_fit_bastila.png` in the same folder show the outline drawn at the four depths, on KOTOR's tip and on ours.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/check4/sec_all.png` shows the section's reach at 1.5, 3 and 5 mm on the extremes, on Kreia and Bastila, and on the best and worst fits.
- The single close-ups are in `/private/tmp/claude-501/-Users-david-perso-kjk/a95b5cad-4bd1-4026-ab9f-d1b91488ab9e/scratchpad/c4pics/`, named `<head>_<original or ours>_<front or below>.png`.

The scripts are `check4.py` and `check4s.py` in the same scratchpad. They read the 0.5 mm depth grids in `depth2/`, copied from the `nose-lower` scratchpad. Those grids were cast before decision 78's maker fix, on the live sliders.

### The control to build next, not built

The new slider would be called **Tip fullness**. It sets how full the sides of the tip are, between the tip's front and the front of the wings.
- At a high value, the skin beside the tip comes forward, 2 to 8 mm behind the tip's front and 2 to 9 mm to each side of the midline, at the tip's height. The tip then widens steadily from its front point back into the wings, like KOTOR's narrow tips. The step in front of the wings fills in, so the notch goes.
- The tip's front point does not move, and neither do the wings' outer sides. So Tip width, read from below, and the wing measures stay where they are.
- At a low value, the sides of the tip sink back, and the tip stands out from the wings as a ball. Some of KOTOR's tips, such as Jolee's, are closer to that shape.

How to build it:
- Build it as a hand-made movement, like Wing height in `nose_base.rs` (`wing_height_movement` and `Slider::from_movement`). It does not need the maker.
- Move the skin straight forward, out of the face, and do not slide it along the surface. A check on 2026-11-23 found that a symmetrical forward push keeps the tip symmetrical (0.43 mm against the base head's 0.44 mm), while sliding skin up made 1.05 mm of asymmetry. A forward push therefore also suits decision 79.
- Fade it smoothly to zero at the tip's front point, at the wings' outer sides, above the tip and under the nose. Keep each fade longer than the largest push, as the nostril work found.
- Put it in a new file of its own, such as `nose_tip.rs`, so it stays out of `nose.rs`, `nose_base.rs` and `nose_profile.rs`.
- Solve it on the 57 heads with the solve of `nose_base.rs` (`solve_all`) as the pattern. Add the outline from the front as new rows, ported to Rust on the measure's own surface. Hold the hollow as a guard at the base head's value. The recipe for the viewer dumps the solve needs is under "How to run it again" in `kjk-nose-nostrils-2026-11-22.md`.
- First, solve Kreia, Bastila and pmhc04 with only the 18 live sliders and the outline rows, to see what is out of reach (the guide's "test the power of the existing sliders"). Then add Tip fullness and solve again. Then run the turned-triangle check at the solved values and at both ends of the slider, and take close-ups of one tip at a time, KOTOR beside ours, in viewer 2's light.

What could change under it:
- Decision 78's maker fix and decision 79's symmetry pass both change the tip. The depth grids, the fits and the check 2 ranks above were all read before either of them. Check 4's KOTOR side does not change, because it reads KOTOR's own meshes. Our side's fits and ranks would need to be read again.
- If the symmetry pass removes most of the lean, the remaining fault is the cone shape alone, and that is what Tip fullness targets.

### What this conversation left behind

- A copy of the nose viewer stack, at `~/.claude/tools/likeness-fit/hq/parallel/nosetip/`, served on port 8775. Its slider files match live. It can be deleted, and its server can be stopped.
- This section of the note. No code, slider data or live file was changed.

## Tip fullness, built and solved (2026-11-23, the conversation `nose-tip-build`)

This part was written by the conversation `nose-tip-build`, started by the Face 3D Features HQ to build the control designed above. The code is in commit 92bb797f, in the new file `crates/character_customisation/head/head_sliders/src/nose_tip.rs`. The only other changes are one line each in `lib.rs` and `bin/sliders.rs`. Nothing live changed. Viewer 2's default on port 8765 still shows the old nose. The result can be seen on the stack on port 8775.

### What is still wrong, first

- **On most heads, the solve does not use Tip fullness the way it was designed.** The notch goes away mainly because the solve undoes Tip width's narrow end. Kreia's Tip width goes from -5.92 to -2.12, and Bastila's from -5.37 to -1.64. The solve then sets Tip fullness below zero on 30 heads, so that the tip is not too wide 4 to 5 mm behind the front. It sets Tip fullness above zero on 16 heads and leaves it at 0 on 11. Six heads sit at the range's low end of -4: Kreia, Malak as a Jedi, the Exile, Hussef, Trask and pmhc03.
- **No slider narrows the first 2 mm of the tip.** On Kreia, KOTOR's tip is 4.8 mm wide to each side 2 mm behind the front. Ours is 6.4 mm wide at the solved values. The outline gap on Kreia falls only from 1.45 to 1.05 mm. A pointed front is what is still missing, not a fuller side.
- **Zez-Kai Ell still has a deep hollow.** It falls only from 1.06 to 0.81 mm, because the guard let the head keep a quarter of its move. Bao-Dur (0.18 mm) and Terena Adare (0.20 mm) keep a small hollow.
- **Terena Adare's and pmha06's tips are still broken.** In viewer 2 there is a slit above the tip and a sharp edge under it, before and after this change. This is the fault at Tip projection's low end, already on the board. At Tip fullness 6, Terena Adare also shows a pale crease along the underside of the tip.
- **Tip fullness's low end turns triangles.** At -4, 8 heads gain 31 turned triangles over Tip fullness at 0: mod_hp_pfha01 11, Terena Adare 8, old_a_m 4, pmha06 3, pmha04 2, and old_w_m, pfha02 and pmha05 1 each. At 6, Terena Adare and pmha05 gain 1 each. At the solved values, Terena Adare gains 1 over Tip fullness at 0.

### What was built

**The slider.** Tip fullness pushes the skin beside the tip straight forward, out of the face. At 1, the largest push is 1 mm. Behind the front, the push grows from nothing at 2 mm to its full size at 5.5 mm, and fades out from 9 to 14 mm. Across, it grows from nothing at 0.5 mm from the midline to full at 3 mm, and fades out from 8 to 13 mm. Up and down, it is full from 4 mm below the tip's front point to 2 mm above it. It fades out over 5 mm below and 6 mm above. Skin that faces down or sideways moves less, by how much its normal points forward. The skin under the tip therefore does not slide. On the base head, 46 vertices move. The range is -4 to 6.

A first version started the push 0.5 mm behind the front. It widened the outline 2 mm behind the front as much as 5 mm behind it, which is the opposite of KOTOR's cone. The push was moved back to start at 2 mm.

**The measure, in Rust.** `nose_tip::outline` reads the tip's outline from the front on the measure's own surface. It works like `tipcontour.py`, with three changes:
- The depth map is built from level cuts every 0.25 mm.
- Each ray stops where the skin falls behind the level, found between samples 1/16 mm apart.
- The front point is the weighted centre of the skin within 0.5 mm of the front-most skin. It is not the single front-most cell. With the single cell, Bastila's front point jumped when the slider moved, and the reading jumped with it.

Checks 1 and 3 were run again on KOTOR's meshes (`sliders nosetip checks`). A head's left side and right side differ by 0.08 to 0.15 mm. Two heads differ by 1.01 to 1.13 mm. That is a ratio of 7.6 to 12.8 over the four depths, against 5.5 to 7.2 for the Python version. On 43 of the 45 game heads, the mirrored outline is nearest the head's own.

**The solve** (`sliders nosetip solve`) follows `nose_base`'s `solve_all` on viewer 2's own build. The rows are these:
- the kit's 14 nose proportions and its outlines;
- the fine side profile;
- the rows of the base seen from below;
- the tip's outline at four depths and 48 rays, with a mark of 0.35 mm;
- the hollow beside the tip, as a guard with a mark of 0.05 mm. It costs only where it is deeper than the base head's (-0.16 mm) or the live head's, whichever is deeper. When KOTOR's own head is deeper, the guard allows KOTOR's depth.

Only the lower nose moves: Tip projection, Tip turn, Tip width, Tip bluntness, Tip roundness, Wing width, Wing flare, Nose length, Wing height and Tip fullness. The root and the bridge keep their live values. A first try that let every slider move changed Root width on Kreia by 5.7, for no gain at the tip.

Each head keeps the largest share of its move (1, 0.75, 0.5 or 0.25) that meets all of these conditions:
- it has no more turned triangles near the nose than live;
- fewer than three kit rows are worse than live by more than half their mark;
- the side profile is no worse;
- the base's cost from below is at most 5% above live's;
- the hollow is no deeper than its allowance plus 0.05 mm;
- the tip outline's gap is at least 0.05 mm smaller than live's.

### The result on the 57 heads

The numbers are from viewer 2's own build:
- **With Tip fullness,** 46 heads take a move. The median outline gap to KOTOR falls from 0.83 to 0.53 mm. The heads with a hollow of 0.15 mm or more fall from 11 to 3.
- **With only the 18 live sliders** (the brief's test of the existing sliders, on all 57 heads), 36 heads take a move. The median gap falls to 0.64 mm, and the heads with a hollow fall to 5. Kreia's hollow stays at 0.49 mm, because the guard let her keep only a quarter of her move. With Tip fullness, her hollow falls to -0.06 mm.
- **Turned triangles.** No head has more turned triangles near the nose at its solved values than live. Terena Adare goes from 17 to 11, and Bao-Dur from 1 to 0. This was counted on the solve's build. The ends were counted with `sliders nosetip ends`, and the numbers are in the list at the top.

The hollow, live then solved:
- Bao-Dur: 2.18 to 0.18 mm.
- Kreia: 0.73 to -0.06 mm.
- Jaesa: 0.66 to -0.05 mm.
- pmha06: 0.51 to 0.12 mm.
- The improved Bastila: 0.44 to -0.10 mm.
- Bastila: 0.32 to -0.06 mm.
- Carth: 0.24 to -0.17 mm.
- Malak as a Jedi: 0.20 to -0.07 mm.

### What the pictures show

In viewer 2's light, with the hair off, KOTOR is on the left, live in the middle and the solved head with Tip fullness on the right. The rows are the front, the three-quarter view and the view from below.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/sheet_p_kreiah.png`. Live Kreia has a dark notch on each side of the tip. The new tip runs smoothly into the wings, with no notch in any of the three views. Next to KOTOR's tip, it is broader and softer at the front.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/sheet_p_bastilah.png`. The notches are gone. The tip now widens in one slope into the wings, which is closer to KOTOR's wedge.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/front_others.png`, from the front only. The top row is Bao-Dur, Jaesa and pmha06, and the bottom row is the improved Bastila and Terena Adare. Each group of three is KOTOR, live, then new. Bao-Dur and Jaesa change only a little. The improved Bastila loses its notch. pmha06 and Terena Adare keep the slit above the tip.
- `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/carth_zez.png` shows Carth on the left and Zez-Kai Ell on the right. Each has KOTOR, live and new, from the front on top and from below underneath. Live Carth's tip is a narrow, pointed wedge. The new tip is rounder and softer, and closer to KOTOR's. Zez-Kai Ell barely changes. No dark notch shows from the front, although the hollow reads 0.81 mm.
- The sheet of each head is beside these, named `sheet_<head>.png`, and the single pictures are in `pics/`.
- The ends: `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/ends_p_kreiah.png`, `ends_p_bastilah.png` and `ends_n_terenaadareh.png` in the same folder. Each shows Tip fullness at -4, at the head's solved value and at 6. Kreia's solved value is -4, so her first two columns are the same build. At 6, her tip's sides are fuller and show no fold.

### How to run it again, and how to undo it

The tools for this step are in `/private/tmp/claude-501/-Users-david-perso-kjk/a87611fc-17b9-4246-abd8-5efa6b1a200f/scratchpad/nt/`:
- `dump.mjs` builds the 57 heads the way the stack's viewer 2 builds them. It takes all 7 features from the stack's `sliders.js`.
- `run57.sh` runs the two solves.
- `jobs.py` writes the picture jobs for `shoot.mjs`.
- `sheet.py` makes the sheets.

```
cd /Users/david/perso/kjk/.claude/worktrees/nose-lower
CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin sliders
node $S/dump.mjs $S/live.bin; node $S/dump.mjs $S/nose0.bin jaw,brow,cheeks,eyes,lips,skull
NT_LOW=-4 NT_HIGH=6 ./target-nosetip/release/sliders nosetip make $D $W/sliders_r4_root.json $S/sliders19.json
SLIDERS_SET=$S/sliders19.json LIVE_SET=$W/sliders_r4_root.json NOSE_VALUES=$S/live.json NB_VIEWER=$S/nose0.bin ./target-nosetip/release/sliders nosetip solve $D $S/solve19.json
./target-nosetip/release/sliders nosetip page $D $W/page_r4_root.json $S/solve19.json $W/page_r5_tip.json
SLIDERS_SET=$S/sliders19.json NT_SOLVE=$S/solve19.json ./target-nosetip/release/sliders nosetip ends $D
```

Here `D` is `~/.claude/tools/likeness-fit-data/sliders`, and `W` is the stack's `data/web/nose`. The solve of 57 heads takes about 5 minutes.

The stack on port 8775 shows the new nose (`nose/sliders_r5_tip.json` and `nose/page_r5_tip.json`) by default. Add `&nose=live` to the URL for viewer 2's live nose. That switch is in the stack's own copy of `sliders.js`, at its line 25. To undo, drop the two r5 files and that switch. Nothing else outside the branch was changed.

### Traps

- **`shoot.mjs` takes about 70 seconds per job.** A 25-minute timeout stopped the first picture run after 7 of 9 heads.
- **`pgrep -f` matches its own shell.** A wait loop on `pgrep -f "shoot.mjs jobs_main"` sees the zsh that runs it.
- **The dump's slider counts must match `LIVE_SET`.** The solve stops if the dump's nose does not have as many sliders as `LIVE_SET`.

### What could come next, for the HQ to decide

- A control for how pointed the tip is in its first 2 mm, seen from the front, is what Kreia still lacks.
- Tip fullness's low end, or a range ending at -3, could be repaired.
- Zez-Kai Ell's hollow, and the fault at Tip projection's low end on Terena Adare and pmha06, are still open.

## Tip fullness with the symmetry pass (2026-11-23, the conversation `nose-fold`)

Tip fullness was solved again together with the symmetry pass. The full account is under "Round 3" in `kjk-nose-symmetry-2026-11-23.md`. In short:
- Its push now fades out from 5 to 10 mm across and moves only skin facing at least 45% forward. With the pass, its low end then turns 2 triangles on Terena Adare and its high end none, where the first shape turned 73 and 8.
- Together with the pass, the median gap of the tip's outline from the front is 0.70 mm, against 0.83 mm live and 0.53 mm for Tip fullness alone. Heads with a hollow of 0.15 mm or more fall from 11 to 2.
- Tip fullness alone, as solved on 2026-11-23, makes 46 heads read worse than live by more than 2% of a mark on at least one measure. Its own guard allowed up to two kit rows worse by half a mark. So it did not meet decision 72 either.
