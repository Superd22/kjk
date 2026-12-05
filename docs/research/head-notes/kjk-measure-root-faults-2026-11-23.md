# Root fault readings, round 1 (2026-11-23)

This note follows `kjk-measure-root-faults-handoff-2026-11-23.md`. It is step 2 of section 14.4 of the proposal (version 3).

## Where things are

The scripts and results are in the scratch folder
`/private/tmp/claude-501/-Users-david-perso-kjk/a8cfb3f8-cfbc-4f83-bca8-f38969d59391/scratchpad/w/`. A reboot can wipe it.
- `profs.py` reads the front profile of every vertical slice, every 0.5 mm from 12 mm right to 12 mm left, for KOTOR's raw triangles,
  KOTOR subdivided twice, live and the rebuilt nose. It writes `profs.npz` in about 4 seconds.
- `roots.py` reads the slice readings: kinks, depth difference, junction height (middle and sides), root height and brow depth.
  `summ.py` ranks them against the broken list.
- `ngrid.py` puts the front and three-quarter normal pictures of all heads on a millimetre grid (`ngrid_rebuilt.npz`, `ngrid_live.npz`).
- `trough2.py` is the trough reading. `allsheet.py` draws all heads sorted by it (`all_rebuilt_0.png` to `all_rebuilt_3.png`).
- `nmap.py` and `dsmap.py` draw normal maps and shading maps per head.
- KOTOR's raw meshes are in `kotor_raw/` in the same scratch folder. They were written by `zone_kotor` in the `nose-lower` worktree, which
  now takes `ZONE_SUB=0` for no subdivision. The first 360 vertices of the raw and the subdivided meshes are identical, so both sit in
  the same head frame.

## The trough reading

The three missed heads share one fault in the close-ups. Our root has a dark band across it, from eye to eye, between the lit bridge and
a lighter brow. KOTOR's bridge highlight carries on up into the forehead without a dip.

The reading shades our normals and KOTOR's with viewer 2's "In game" light, without the paint. That light is a sky light of 0.75, from
white above to 0x444444 below, and a key light of 0.75 from (-0.5, 0.6, 1.0). The shading is averaged across the root's middle, 2 mm each
side of the mirror line, and smoothed by 1 mm along the height. At each height between 2 mm below the eye line and 14 mm above it, the
trough is how far the shading sits below the brightest point within 8 mm above it and within 8 mm below it, taking the smaller of the
two. The reading is our deepest trough minus KOTOR's.

On the rebuilt nose, which David judged, it ranks the six broken heads as follows:

| Head | Trough | Rank of 57 |
|---|---|---|
| old_a_m | 0.426 | 2 |
| pmha04 | 0.366 | 3 |
| Zez-Kai Ell | 0.312 | 4 |
| comm_b_m | 0.277 | 7 |
| Terena Adare | 0.244 | 10 |
| Bastila | 0.178 | 15 |

- Fifteen heads score at or above Bastila. Of the seven heads David passed ("Same") on the evening page, only pfha02 is among them. He
  called pfha02 "a bit off" on the afternoon page. None of the five heads he called "Close" is among them.
- Its wobble, with the band moved 0.5 mm sideways, has a median of 0.003 and a maximum of 0.037. KOTOR mirrored against itself has a
  median of 0 and a maximum of 0.040. Both are far below Bastila's 0.178.
- On live, Bastila falls to 25th. David judged the rebuilt nose, so the rebuilt ranks are the ones that count.
- A wider band (3, 4 or 6 mm each side) gives nearly the same ranks.
- A light straight from the front ranks Bastila 30th. The light from above matters, as in the game.

## The slice readings

None of the slice readings flags Bastila, Zez-Kai Ell and comm_b_m without also flagging most of the heads David passed. This includes
the depth difference, the junction height in the middle and at the sides, the root height and the brow depth. David's hypothesis, that
our brows meet the nose higher, is not what separates the broken heads. The dark band is.

## The kinks on KOTOR's own triangles

On KOTOR's raw triangles, the root-top kinks rank Terena Adare 1st, pmha04 2nd and old_a_m 8th, with a wobble of 0.01. On the subdivided
meshes old_a_m was 3rd. The kinks still flag the three heads they flagged before. A mark at old_a_m's score (0.24) flags 8 heads. Four of
them are flagged by kinks alone: Canderous (Narve), Dodonna, Jolee and pfhc02. David passed Dodonna on the evening page.

## Kinks and trough together

A head is flagged when its trough is at or above Bastila's, or its kinks are at or above old_a_m's. That flags 19 heads, including all six
on the broken list. These marks are set from the broken list alone. David's pass marks come from step 3.

## What the agent saw on all 57 close-ups

- The heads the trough flags beyond the broken list (sith_app, pmha06, pmba01, pmha02, Zherron, comm_a_m and
  pmha01) all show the same dark band across our root, with KOTOR's highlight carrying on up. David called sith_app fine on the afternoon
  page, which rated craters, not bands.
- pmhc04, 16th, sits just below the mark and has the band too.
- Jolee shows a sharp horizontal crease across our root. The kinks flag it, and the trough does not.
- Jedi Malek (18th) has a sharp corner where the root meets the brow. Neither reading flags it on raw triangles. It was the top kink
  head on the subdivided meshes.
- No head below the marks shows a root that looks as broken as the six on the list.

## Not done yet

- Proof items 4 and 5 of section 6.1: the trough's height drawn on the pictures, and its points drawn on KOTOR's mesh for the five heads
  where it is least sure.
- Step 3, the page with "This is broken", "Would you pass it?" and "Which one is this?".

## David's answers on the root and wings page (2026-11-23, late evening)

The page is `https://claude.ai/artifact/TUfCgYdY1taZSyZ9CR3HUt`. The answers are `answers2.txt` and the key is `page_key.json` in the
scratch folder. All pictures are of the rebuilt nose.
- David pressed "This is broken" on two heads, pmha04 and Terena Adare. He failed their roots. The kinks rank them 2nd and 1st.
- He called the root "a bit off" on old_a_m, Bastila, Zez-Kai Ell, pmba01, pfhb04, Kyle Katarn, Jedi Malek, pmha06, pmhc04 and Kenobi.
- He passed comm_b_m. That is its third verdict: fine in the afternoon, Different in the evening, Pass now.
- He passed sith_app, Zherron and pmha01, which the trough flags. So the trough flags heads he passes.
- He passed every wing except pmha06's ("a bit off").
- "Which one is this?": he picked the right KOTOR nose on 7 of 12 cards, near the 6 that guessing gives.

David asked whether the root's kink is read from painted pixels. The kinks are read on the meshes. The trough is read from the normal
pictures, which hold no paint but are 8-bit pixels framed by the camera. The next step is to read the trough on the mesh's own normals.

## The trough read on the meshes (2026-11-23, night)

`meshgrid.py` samples the front-most skin's smooth normals on the millimetre grid, straight from the meshes (`mgrid.npz`). The shading
maps match the pictures: KOTOR's own triangles give KOTOR's picture, and our rebuilt build gives ours. KOTOR subdivided twice does not.
It shows bands the game does not show.

Agreement with David's root answers on the page above (rank correlation over the 24 heads):

| Reading | Agreement | Ranks of the two broken heads |
|---|---|---|
| Kinks, on KOTOR's own triangles | 0.33 | 1 and 2 |
| Trough, from the pictures | 0.46 | 3 and 10 |
| Trough, from the meshes | 0.30 | 6 and 19 |
| Trough, from the meshes, against KOTOR subdivided | 0.42 | 17 and 20 |

- The kinks are the broken reading. They rank Terena Adare first (0.59) and pmha04 second (0.44). The next head, Dodonna, reads 0.34.
- The trough from the pictures is the "a bit off" reading. Reading it on the meshes made it worse, so the pictures stay.
- David agreed to count the trough's flags on sith_app, Zherron and pmha01 as right ("it might just be me being too nice").
