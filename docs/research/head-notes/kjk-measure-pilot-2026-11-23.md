# The measure pilot, 2026-11-23

This note holds the results of the pilot asked for in `kjk-measure-pilot-handoff-2026-11-23.md`. The pilot tested the likeness readings of
proposal version 2 on the verdicts David had already given, before any new tool or slider work. Version 3 of the proposal is written after
David answers the rating page of step 5.

## Where things are

The scripts and pictures are in the scratch folder of the conversation that ran the pilot,
`/private/tmp/claude-501/-Users-david-perso-kjk/aeb74b83-11ef-4ece-b72c-61704e093030/scratchpad/shade/`. A reboot can wipe it.
- `shootn.mjs` drives viewer 2 on port 8801 headless. For each head it loads viewer 2 once per nose version and shoots our head and KOTOR's
  from the same camera, with `noseCloseUp(0.075, 0, 0, 0.05)` for the front and `noseCloseUp(0.075, 35, 20, 0.05)` for three quarters.
  Each shot is taken three ways: in the game's light, with the surface normal written as colour, and with the 3D position written as
  colour. The position picture puts every pixel into a part by its place in millimetres from the eye line and the middle of the face.
- `shots/` holds the pictures for all 57 heads, for live and the rebuilt nose, and for the free-fit root on the 25 rated heads.
  mod_hp_pfha01 is missing on our side: its normal picture comes out blank, and it was left out.
- `shade.py` is the shading reading, `local.py` the local shading reading, `band.py` the band reading, `bends.py` the bend matcher on the
  root slices, `wingb.py` the bend matcher on the wing slices, and `ident.py` the identity test. `david.py` holds David's 25 verdicts and the
  rank correlation with a bootstrap range.

All rank correlations below are against David's 25 verdicts of 2026-11-23 (fine, a bit off, broken), on the rebuilt nose. That page rated
cleanliness, and its heads were picked by the kinks, which flatters the kinks. The ranges are the 5th to 95th percentiles of a bootstrap.
For comparison, the root-top kinks alone agree at 0.70, with a range of 0.48 to 0.86.

## Step 1. The shading reading

The reading is the angle between our normal and KOTOR's at each pixel, per part.

**At the level of versions, it agrees with David.** Over the 57 heads, the median angle on the front view falls from live to the rebuilt
nose on every part below the root: the tip from 10.6 to 8.2 degrees, the wings from 12.0 to 7.7 degrees and the bridge from 8.2 to 7.1
degrees. David called the rebuild "way way way better" and said "on the shape itself, the nose are great". At the root the reading does not
move (14.5 against 14.7 degrees), and David said the root stayed bad.

**At the level of heads, on the root, it does not agree with David.** The median angle agrees at 0.24 at best, and at 0.41 once the part is
narrowed to 2 mm below to 8 mm above the eye line and 7 mm each side. Seven part shapes were tried on 22 heads, so the best of them is
flattered. The pictures show why. The median reads broad tilt, such as a root that leans more upright than KOTOR's, or our brow ridge at a
different height. That is likeness, not the cleanliness the page rated.

**Its wobble and floor.** KOTOR's front picture against its own mirror gives a median of 2.6 degrees on the root, 6.0 on the bridge, 6.1 on
the tip and 3.9 on the wings. The bridge and the tip have little room between the wobble and our values. The free-fit root, the nearest
thing to a perfect root on our mesh that exists, reads 11.8 degrees on the root from the front. Live reads 14.5, so the reading's floor
leaves only about 3 degrees of room on the root.

**The local shading reading, round 2.** Each normal picture minus its own blur of 3 mm keeps the local detail and drops the broad tilt. The
reading is the share of the root's pixels where our local detail differs from KOTOR's by more than 10 degrees. It agrees with David at
0.53, with a range of 0.16 to 0.76.
- It ranks pmha04 first and Terena Adare second, and old_a_m fourth. Those are David's three broken heads. The sheet `local_sheet.png` shows
  the crater on both in red.
- It reads comm_b_m at zero, which David called fine and the kinks read at 0.53.
- It reads Bao-Dur sixth, which David called fine.
- It reads 17 of the 25 heads at exactly zero, so it cannot rank the middle.
- Added to the root-top kinks by rank, it gives 0.65, which is no better than the kinks alone.
- On Terena Adare it marks the sharp line down the bridge that the rebuild note lists as open.

## Step 2. The bend matcher with per-head realness

A bend of KOTOR's counts as real on its own head when the line, smoothed again, still turns the same way at the same place by at least
half as much. No vote across heads is used.

**On the root it does not work.** With a threshold of 8 degrees, KOTOR's head against its own mirror reads as many missing and extra bends
as our head does (root top: 2 missing and 2 extra against our 3 and 1), so the reading is noise. With thresholds of 15 or 25 degrees,
nearly no head has any bend at the root. No setting agrees with David above 0.3. The root is a soft saddle. Counting discrete bends is the
wrong tool there, and the continuous kinks stay the better reading.

**On the wing slice at the tip's height it works.** The slice was read with `sliders noseslices read` on live and the rebuilt nose
(`slices.json` in the scratch folder). With an extra smoothing of 0.5 mm, KOTOR has one real corner on 66 of its 90 wing sides (both sides
of the 45 game heads). KOTOR's left side against its own right reads zero. Live has a corner on 43 of 90 sides, and the rebuilt nose on only
20. This is David's "one control against three", read per head. A smoothing of 1 mm or more removes every corner, KOTOR's included, so the
realness test must stay at about 0.5 mm. The rebuilt nose served on 8801 predates round 6's Tip corner sliders.

## Step 3. The band reading

Bastila's band was unseen by steps 1 and 2. The crops show it: on KOTOR's Bastila the bridge's highlight carries on up through the root, and
on ours a darker horizontal band crosses the root above the inner corners. The band reading takes the row mean of our up-down normal minus
KOTOR's down the root's middle, removes its straight-line trend, and reads the largest swing left. It agrees with David at 0.28 to 0.36, and
Bastila sits in the middle. Its largest swings, about 50 degrees, come from the step into the brow, not from the band. That made two rounds
on the shading and one on step 3, which is the loop limit, so the work stopped there. No number reads Bastila's band yet.

## Step 4. The identity test

For each of our noses, the 56 KOTOR noses are ranked by the median shading angle per part, from the front, on a grid in millimetres from the
eye line and the middle of the face, with no scaling. KOTOR against itself ranks its own nose first on every head and every part.

| Part | Live, own nose nearest | Rebuilt, own nose nearest | Rebuilt, own nose in the nearest 3 |
|---|---|---|---|
| Whole nose | 20 of 56 | 31 of 56 | 51 of 56 |
| Wings | 10 | 45 | 54 |
| Tip | 11 | 15 | 31 |
| Bridge | 8 | 17 | 27 |
| Root | 4 | 7 | 10 |

Our rebuilt pmha04 nose is nearest to KOTOR's pmha04 nose, at 8.8 degrees, with pmha02's next at 11.0. Live's pmha04 nose was nearest to
pmha02's. Because the grid does not scale, part of this ranking is place and size, not shape alone.

## Step 5. The likeness rating page

The page is `https://claude.ai/artifact/Y7YWK2mCf4bUUV5UbCjPpd`. It has 21 cards. Each card shows KOTOR's head and ours from the front and
from three quarters, in viewer 2's light with each head's own skin, and asks "Same, Close or Different" for the root and for the wings.
- Nine heads were chosen because David named them: pmha04, old_a_m, Bastila, Bao-Dur, Dorak, Jolee, Terena Adare, Kreia and comm_b_m.
- Nine were drawn at random with seed 23: Dara, comm_w_m, comm_a_f2, pfhc02, Dodonna, old_b_f, Zez-Kai Ell, pfha02 and Kavar.
- Three are mismatched on purpose: our Kreia next to KOTOR's Bastila, our pmha04 next to KOTOR's Jaesa, and our comm_b_m next to KOTOR's
  pfha02.
The key from letters to heads is `rate_key.json` in the scratch folder. A clay render with one material on both heads was tried and dropped,
because it shows KOTOR's facets, which the game's texture hides.

## What the pilot says for version 3

- The likeness readings agree with David at the level of versions. The shading and the identity test both prefer the rebuild below the root,
  as David did.
- At the root, no new reading beats the root-top kinks against David's cleanliness verdicts. The local shading comes closest and sees the
  same broken heads, plus comm_b_m correctly.
- The bend matcher with per-head realness works on a slice with real corners (the wing) and fails on a soft surface (the root). Version 3
  should say which features it fits.
- Bastila's band is the one named fault that no reading sees. It needs its own reading, built for it, and David's view on whether it matters.
- The shading reading's floor is high at the root. Version 3 must report it next to every shading value.
- The identity test is cheap, needs no pass mark, and separates versions well. Version 3 should bring it back, per part.

## David's answers on the likeness page, and the brow-root junction (2026-11-23, evening)

David answered all 21 cards. The answers and the key are `answers.txt` and `rate_key.json` in the scratch folder.
- He called the root Different on pmha04 (twice, once on the card paired with KOTOR's Jaesa), Terena Adare, Zez-Kai Ell, comm_b_m, Bastila
  and old_a_m. He said: "M & H & B's root is CLEARLY broken and i'd expect our system to be able to tell without me." M and B are pmha04
  and H is Terena Adare. The root-top kinks and the local shading already rank pmha04 first and Terena Adare second of all heads.
- The three mismatched cards did not work as anchors. Our Kreia next to KOTOR's Bastila got Same for both parts. Our comm_b_m next to KOTOR's
  pfha02 got Close and Same. So at this framing the answers rate whether the root looks broken, not which KOTOR nose it is. A likeness
  pass mark cannot be set from this page.
- His answers moved between the two pages for some heads. comm_b_m was fine on the first page and Different on this one. pfha02 was a bit
  off and is now Same.

David's hypothesis: KOTOR has a kink where the brow meets the root, we reproduce it, but our brow meets the nose much higher.
`halfrise.py` reads, on each vertical slice, the height where the skin has come halfway forward from the root's deepest point to the
brow's front.
- At the sides of the root (6 to 10 mm out), our junction is higher than KOTOR's by a median of 1.25 mm, and by 2 mm or more on 25 of 57
  heads. That supports the hypothesis. Bastila shows it clearly at 6 mm out (`prof1.png`): KOTOR turns into the brow at about 2 mm above
  the eye line, and ours at about 9 mm.
- In the middle of the root (within 4 mm), our junction is lower than KOTOR's on every head David called Different. On his 18 answers of
  this page, that agrees at 0.64. On his 25 verdicts of the first page, it agrees at only 0.08. So it is not proven.
- The V shape of the junction (sides minus middle) agrees at 0.27 and -0.32 on the two pages. It does not work.
- The mirror wobble of these readings is exactly zero because the slices are read in mirror pairs and their median is the same. A real
  wobble needs the slices moved by 0.5 mm.
- comm_b_m's fault is different: our brow sits 1.5 to 2 mm behind KOTOR's, with no forward bulge. Zez-Kai Ell's whole root profile sits
  about 2 to 3 mm too low.

**David's correction (2026-11-23, evening).** The trap cards did not fail because the noses look alike. David said: "imo the trap failed
just because i was calling out 'this is broken' ... now that i look at it, i can clearly see J is not the same. but i was grading 'would i
give that a pass'." So:
- The 21 root and wing answers are pass-or-fail verdicts. They are the right data for a pass mark on the fault readings.
- An absolute "Same, Close or Different" question is read as "would I pass this". Likeness must be asked as a forced choice that cannot be
  answered with "pass": our nose with two KOTOR noses, its own and another head's, and the question "which one is this?". That is the
  identity test asked of David.

**David on 2026-11-23, evening:** "imo you should go and ask me plainly / let me say 'ok there's a huge issue'. That would help me be more
at ease to then answer other things without being scared that i'm mis directing u. It's always the same problem, i'd expect our
measurements to be OBVIOUSLY showing that a head is broken, so when you show me a broken head i go: 'huh??? why didn't u pick it up?????'"

For version 3 this means:
- The first gate of every fault reading is that it flags every head David has called broken. Today that list is pmha04, Terena Adare,
  old_a_m, Bastila, Zez-Kai Ell and comm_b_m at the root. The readings miss Bastila, Zez-Kai Ell and comm_b_m.
- Before a page is sent, the agent runs the fault readings on every head and looks at every close-up. A broken head that no reading flags
  stops the page until a reading is fixed.
- Every card starts with a plain "This is broken" button, separate from the pass and likeness questions.
