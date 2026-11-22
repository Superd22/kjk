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
