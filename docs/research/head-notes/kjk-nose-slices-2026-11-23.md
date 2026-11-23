# The nose cut level at eight heights

This note was written on 2026-11-23 by the conversation `nose-slices`. It serves B1 and B2 for the nose, and it builds a measure only. Nothing was fitted to it, nothing was solved, and nothing in viewer 2 changed. It shares the branch `nose-lower` and the worktree `.claude/worktrees/nose-lower` with the notes `kjk-nose-lower-2026-11-22.md` and `kjk-nose-symmetry-2026-11-23.md`.

## Why

David said that he does not see much improvement on the nose, and that we are missing a shape overlap at a level slice through the tip. Every nose measure we had read an outline seen from one side: the profile, the front or below. An outline only sees the edge where the nose meets the background. Two noses with the same edges and different skin between them score the same.

## What is still broken or unproven, first

- **The wings and base slices are not proven.** The base slice fails check 1 on height. Moving it 0.5 mm up or down changes it by 0.63 mm, against 1.71 mm between two KOTOR heads, a ratio of only 2.7. Placing it between 65% and 80% of the way from the tip to the base never brought the ratio above 3.5. The wings slice passes checks 1 and 3, but check 4 shows that its extremes come partly from where the cut lands. On some heads the cut falls on the thin column between the nostrils, and on others on the broad bottom of the tip. Both slices are drawn on the sheets, and neither may be fitted to or quoted as a pass or a fail.
- **No pass mark exists for any slice.** David has not yet said which gap he can see. So no slice may be quoted as a pass or a fail.
- **The symmetry pass widens the middle and lower bridge.** On 35 of 57 heads, the middle bridge's gap to KOTOR grows by more than the slice's wobble. Its median goes from 0.38 to 0.51 mm. On the Admiral, the Exile, pmhc01 and pfhb04, the sides stand 0.5 to 1 mm further out, 3 to 5 mm behind the front. This is where the pass fades out, 15 to 25 mm below the eye line. It matches the earlier finding that the bridge bend got worse on 44 heads. The cause has not been looked for.
- **Our lower bridge is too wide, live, and nothing has ever measured it.** Three quarters of the way from the eye line to the tip, our live nose is wider than KOTOR's on 42 of 57 heads. 3.25 mm behind the front, the median is 0.95 mm wider on each side. With the pass and Tip fullness it is 1.28 mm per side, on 44 heads. On Kreia and Bastila ours is flat-topped where KOTOR's is a ridge. The kit's bridge width is read a third of the way down, so it never saw this.
- **Check 2 is only partly met.** David's hollows beside the tip show in the slice below the tip, but not strongly enough to single out his heads (see check 2 below).

## The measure

The code is `src/nose_slices.rs` in `head_sliders`, and the command is `sliders noseslices read <data> <out.json> live=<dump> pass=<dump> both=<dump>`. It reads all 57 heads, KOTOR and three builds, in about one second.

### The heights, and why

A slice's height is set by the head's own landmarks, the eye line (height 0), the tip's height and the base under the tip, all found by the kit's measure. Between the eye line and the tip, the height is a share of the way down. Between the tip and the base, it is a share of the way from one to the other. So the same slice falls on the same part of every nose, whatever the nose's length. There is one slice wherever a group of sliders acts, as listed in `nose.rs`:
1. **Root**, at the eye line. Root height, Root dip and Root width act here.
2. **Upper bridge**, a quarter of the way to the tip. Bridge height and Bridge width act here.
3. **Middle of the bridge**, halfway to the tip. Bridge line and Bridge bend act here.
4. **Lower bridge**, three quarters of the way to the tip. Bridge bend and the top of Tip projection act here.
5. **Tip**, at the tip's height. Tip projection, Tip width, Tip bluntness and Tip fullness act here.
6. **Below the tip**, a quarter of the way from the tip to the base. This is where the hollows beside the tip sit, and where Tip fullness and Wing width meet.
7. **Wings**, halfway from the tip to the base. Wing width, Wing flare and Wing height act here.
8. **Base**, four fifths of the way from the tip to the base. Nose length and the bottom of the wings act here.

### How a slice is lined up between two heads

Each slice is lined up on its own mirror line across, and on its own front-most point in depth.
- The mirror line is the place, within 3 mm of the head's midline, about which the front-most skin within 8 mm is most nearly mirror-symmetrical. KOTOR's noses sit up to 1 mm off the frame's midline, so the frame's midline would invent a lean.
- The front is the front-most skin within 4 mm of the mirror line.
- So the slice compares shape, not place. A bridge that is 2 mm too low but the right shape reads as a match. That is already read by the side profile. The place of each slice against KOTOR's (height, across and depth) is written beside the gap in the output, and is not part of the score.

### What is scored

The outline is the front-most skin of the cut, from the front out to where it first falls a set depth behind the front. That depth is 3 mm at the root, 4, 5 and 6 mm down the bridge, 10 mm at the tip, 12 mm below the tip and at the wings, and 10 mm at the base. It is deep enough at the lower heights to take in the wings' sides. The gap between two outlines is the mean distance from each to the other, both ways.

A first version scored the reach to each side at each depth. The first sheets showed why that fails. At the wings, KOTOR's cut drops off a cliff at the nostrils, so a tiny change in depth moves the reach by several millimetres. The distance between the lines does not jump like that.

## The four checks, on KOTOR's own meshes

These numbers are for KOTOR's 45 game heads. Check 1 has two wobbles. The first is a head's left side against its mirrored right side. The second is the same slice read 0.5 mm higher and lower, because the landmarks that set the height move about that much. The ratio is the spread between two heads against the larger of the two wobbles.

| Slice | Left against right (mm) | Height moved 0.5 mm (mm) | Two heads (mm) | Ratio | Check 3 |
|---|---|---|---|---|---|
| Root | 0.09 | 0.04 | 0.49 | 5.8 | 25 of 45 |
| Upper bridge | 0.09 | 0.02 | 0.47 | 5.4 | 27 of 45 |
| Middle of the bridge | 0.08 | 0.02 | 0.52 | 6.4 | 33 of 45 |
| Lower bridge | 0.08 | 0.05 | 0.69 | 8.6 | 31 of 45 |
| Tip | 0.11 | 0.05 | 0.84 | 7.8 | 35 of 45 |
| Below the tip | 0.15 | 0.11 | 1.00 | 6.5 | 29 of 45 |
| Wings | 0.15 | 0.26 | 1.38 | 5.4 | 35 of 45 |
| Base | 0.19 | 0.63 | 1.71 | 2.7 | 35 of 45 |

Check 3 counts the heads whose right side is nearest their own mirrored left side among all 45 heads. Several KOTOR heads share nearly the same nose, such as the two Commoner A females, which keeps this count below 45.

**Check 2, whether it sees what David sees.** David saw two things.
- The lopsided tip. The slices see it plainly. The median lopsidedness of the tip slice is 0.09 mm on KOTOR, 0.30 mm live and 0.06 mm with the pass. Below the tip it is 0.14, 0.31 and 0.05 mm, and at the wings 0.13, 0.47 and 0.06 mm.
- The hollows beside the tip. The slice below the tip partly sees them. The 11 heads that have a hollow of 0.15 mm or more live have a median gap of 0.92 mm there, against 0.57 mm for the other heads. Kreia ranks 13th and Bastila 14th of 57. The gap and the hollow's depth are only weakly related across heads, with a correlation of 0.18. The pictures show why. Live Kreia and Bastila have concave sides below the tip where KOTOR's are straight or convex, and the slice draws that clearly. But other heads have larger gaps for other reasons, such as a nose that is too broad.

David's other remark was that he does not see much improvement. The slices agree. The pieces on the branch made the slices more symmetrical, but they barely moved the shape. The tip slice's median gap goes from 0.43 mm live to 0.36 mm with both pieces, and the slice below the tip from 0.63 to 0.58 mm.

**Check 4, the extremes.** The sheet is `slices/check4_extremes.png` on the page. From the root to below the tip, the most alike pairs are visibly one shape, and the most different pairs plainly differ. Examples are Zez-Kai Ell's flat root against Commoner W male's peaked one, and Elder W male's narrow tip against pfha02's broad one. The best live fits lie on KOTOR's line, and the worst miss it plainly. Ours is wider than KOTOR's Kenobi at the lower bridge, and ours is lopsided on Terena Adare below the tip. At the wings and the base, the most different pairs set a thin column between the nostrils against a broad base, which is the cut's place and not the nose's shape.

## What the slices show on our heads

Medians over the 57 heads of the gap to KOTOR, for live, then the symmetry pass alone, then the pass with Tip fullness. The counts are the heads that got better and worse than live by more than the slice's wobble.

| Slice | Live (mm) | Pass (mm) | Both (mm) | Pass better, worse | Both better, worse |
|---|---|---|---|---|---|
| Root | 0.40 | 0.40 | 0.39 | 0, 0 | 0, 0 |
| Upper bridge | 0.29 | 0.30 | 0.30 | 0, 0 | 0, 0 |
| Middle of the bridge | 0.38 | 0.51 | 0.51 | 0, 35 | 0, 34 |
| Lower bridge | 0.64 | 0.73 | 0.71 | 8, 13 | 8, 11 |
| Tip | 0.43 | 0.43 | 0.36 | 10, 17 | 12, 9 |
| Below the tip | 0.63 | 0.65 | 0.58 | 8, 8 | 15, 7 |
| Wings, not proven | 1.32 | 1.29 | 1.17 | 7, 9 | 11, 8 |
| Base, not proven | 1.25 | 1.60 | 1.56 | 1, 5 | 1, 5 |

How much wider ours is than KOTOR's on each side, at half the slice's depth, median over heads (live, then both pieces):
- Root: 0.43 mm narrower, then 0.39 mm narrower.
- Middle of the bridge: 0.33 mm wider on 40 heads, then 0.71 mm wider on 51 heads.
- Lower bridge: 0.95 mm wider on 42 heads, then 1.28 mm wider on 44 heads.
- Tip: 0.23 mm narrower, then 0.03 mm wider.
- Below the tip: 0.22 mm wider on 34 heads, then 0.57 mm wider on 40 heads.

So Tip fullness moved the surface where it was built to, at the tip and just below it. On Kreia, the tip's gap falls from 0.57 to 0.26 mm and the gap below the tip from 0.98 to 0.66 mm. On Bastila they fall from 0.42 to 0.25 mm and from 0.98 to 0.58 mm. The symmetry pass mostly moved the symmetry, and it widened the bridge above its zone.

## The sheets and the viewer

The page is http://127.0.0.1:8785/slices/index.html, served from `~/.claude/tools/likeness-fit/hq/parallel/noseslices/served/`. Its `viewer2`, `nose`, `wasm`, `paint` and `lids` are links to the `nosefold` stack, so http://127.0.0.1:8785/viewer2/index.html shows the nose with the pass and Tip fullness, and `?nose=live` shows the live sliders with the pass. Viewer 2's live nose without the pass is on port 8765.

On every sheet, KOTOR is black, live is blue, the pass alone is green and the pass with Tip fullness is red. Every panel names the head and the height.
- `heads/<head>.png`, one per head. The left panel is the side profile with KOTOR's eight slice heights drawn on it. Then come three rows of eight slices: live, the pass alone, and both pieces.
- `level_tip.png`, `level_tip_lower.png`, `level_bridge_lower.png` and `level_wings.png` show all 57 heads at one height, with KOTOR, live and both pieces.
- `check4_extremes.png` and `pass_mid_bridge.png` are the proof sheets.

## How to run it again

1. Dump viewer 2's own build of the 57 heads with `crates/character_customisation/tools/python/nose_slices/dump.mjs`, run with node from any folder. `MODULE=curve_nopass node dump.mjs live.bin` gives live, `MODULE=curve node dump.mjs pass.bin` gives the pass alone, and `MODULE=curve NOSE_SLIDERS=nose/sliders_r6_fold.json NOSE_PAGE=nose/page_r6_fold.json node dump.mjs both.bin` gives both pieces. These dumps matched the `nose-fold` conversation's files byte for byte.
2. Build `sliders` with `CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin sliders`, then run `sliders noseslices read ~/.claude/tools/likeness-fit-data/sliders slices.json live=live.bin pass=pass.bin both=both.bin`. It prints checks 1 and 3 and lists any head it could not read. On 2026-11-23 it could read every head.
3. Draw with the scripts beside `dump.mjs`, run with the likeness-fit venv: `sheets.py slices.json <out dir>`, `check4.py slices.json check4.png check4.json` and `summary.py`, which reads `slices.json` and the nose-fold grade `g_live.json` from its own folder.

## Traps

- A reach read along one axis jumps at a cliff, such as the nostril's edge. Score lines by their distance, not by one coordinate.
- A slice's left-to-right wobble flatters it, because the mirror line is fitted to make the two sides match. Also move the slice up and down, which is how the base slice was caught.
- The base and wings slices move between anatomical parts from head to head. A height set by landmarks above them does not line them up. A landmark of their own, such as the top of the nostril, might.

## What could come next, for the HQ to decide

- David's look at the sheets, and his pass mark for the slices he trusts.
- The lower bridge's width, which no slider was ever measured against.
- Why the symmetry pass widens the bridge at the top of its fade.
- A landmark of their own for the wings and base slices.

## Round 2: the wings slice moved to the tip's height (2026-11-23)

David accepted the lower bridge as a fault not worth chasing. His worry is lower down, in his words: "if you slice at kotor's nose tip, our wingtips are sooo wrong on some heads". The HQ asked for a wing reading that can be trusted, a ranking of the heads, rendered sheets, and what the two pieces on the branch do to the wings.

### What was wrong with the first wings slice

It was cut halfway from the tip to the base. On some heads the middle of that cut is the thin column between the nostrils, and on others it is the bottom of the tip. Since the slice is lined up on its own front, the two kinds of head were lined up on different things. Its extremes in check 4 came from that, not from the wings' shape.

### What was tried

Trial heights can be added without changing the code, with `NOSE_SLICES_TRY=key:t:depth:skip,...`. `skip` leaves out the part of the outline nearer the front than that depth, so a trial can score the wings without the tip. 24 trials were read: heights from the tip's height to 30% of the way to the base, read 14, 16 or 18 mm deep, scoring either the whole outline or only the part from 6 mm behind the front.
- Every trial passes check 1. A head's two sides differ by 0.18 to 0.44 mm, and two heads by 1.06 to 1.99 mm. Moving the slice 0.5 mm in height changes it by 0.06 to 0.18 mm, against 0.26 mm for the first wings slice and 0.63 mm for the base slice. Down to 30% of the way to the base, the middle of the cut is the tip on every head.
- Scoring only the wings, from 6 mm behind the front, was rejected. Check 3 falls to 12 to 19 of 45 heads.
- Reading 16 or 18 mm deep was rejected. One KOTOR head's skin runs out of the cut before that depth.
- Between the tip's height and 10% below it, the checks are nearly the same. The tip's height was kept, because it is the height David named, its height wobble is the smallest (0.06 mm), and its check 3 is the best (30 of 45).

### The new wings slice

The wings slice is now cut at the tip's height and read 14 mm behind the front, which takes in the wings' sides out to where they meet the cheek. It is the tip slice read 4 mm deeper. Its checks on KOTOR's 45 game heads:
- Check 1: a head's two sides differ by 0.19 mm and two heads by 1.10 mm, a ratio of 6.0. Moving the slice 0.5 mm in height changes it by 0.06 mm, a ratio of 18.9.
- Check 3: 30 of 45 heads' right side is nearest their own left.
- Check 4: the most alike pair is the two Commoner A females (0.06 mm), which are one mesh. The most different pair is Elder W male's narrow nose against pfha02's broad one (3.44 mm), a real difference of shape. The best live fit is Zherron, which lies on KOTOR's line. The worst is Bao-Dur, whose tip is a flat-faced block with a step on each side.
- Check 2: the rendered sheets below show the faults on the face where the outlines show them, and Bastila, the control, matches on both.

Outlines are now stricter. A slice whose skin runs out of the cut before its depth has no outline and is reported unreadable. Before, it was read across the whole cut without saying so. This changed no reading at the first seven heights. It made one base reading unreadable, Zez-Kai Ell with the pass.

**The base slice is not fixed.** The same fix does not serve it, because the base lies below the tip by definition, where the cut meets the nostrils. It stays pictures only. A trustworthy base reading would need a landmark of its own, such as the top of the nostril opening, or a reading from below rather than a level cut.

### How wrong our wings are, live

The median gap to KOTOR is 0.49 mm, against a wobble of 0.19 mm and a spread between KOTOR's heads of 1.10 mm. 12 heads have a side 2 mm or more away from KOTOR's, 12 mm behind the front, and 1 head 3 mm or more. The median, over both sides of all heads, is 0.72 mm. Ours sits too far out far more often than too far in.

The worst ten, with how far ours sits outside KOTOR's on each side 12 mm behind the front (the -x side first, negative meaning inside):
1. Bao-Dur: +2.2 and +3.1 mm.
2. Sith apprentice: +2.1 and +1.4 mm.
3. Kenobi (mod): +2.2 and +2.9 mm.
4. pmha06: +1.1 and -1.6 mm. This is a lopsided nose, one side out and one in.
5. Jolee: +2.1 and +2.3 mm.
6. pfha05: +2.7 and +1.5 mm.
7. Darth Arla (n_daraalah): -2.4 and +0.1 mm.
8. pfhb04: +1.7 and +1.6 mm.
9. Zez-Kai Ell: +2.4 and +0.7 mm.
10. the Handmaiden: +1.6 and +1.5 mm.

Kreia ranks 23rd (+0.6 and +0.8 mm) and Bastila 41st (+0.1 and +0.1 mm). The full ranking is printed by `wings.py slices.json wings`.

### What the two pieces do to the wings

With the fixed reading, the median gap is 0.49 mm live, 0.46 mm with the pass alone and 0.39 mm with the pass and Tip fullness. Against live, by more than the wobble, the pass alone makes 5 heads better and 9 worse, and both pieces make 8 better and 4 worse.
- **Kreia's regression was the old cut, not the pieces.** With the fixed reading, Kreia goes from 0.53 mm live to 0.47 mm with the pass and 0.34 mm with both. The old reading's 1.54 to 2.00 mm came from a cut that fell on different parts of the nose.
- The pass fixes the lopsided heads. pmha06 goes from 0.79 to 0.29 mm and pmha05 from 0.56 to 0.33 mm.
- The pieces do not fix wings that are too wide. With both pieces, Bao-Dur goes from 0.96 to 1.09 mm, Jolee from 0.77 to 1.04 mm and Zez-Kai Ell from 0.69 to 0.94 mm. On those heads, both sides sit 2 to 3 mm out with both pieces, as they did live.

### The rendered sheets

The five worst heads and Bastila as the control are rendered in viewer 2's light with the hair off, from straight ahead and 25 degrees below. That angle shows both wings, how far they spread, and where they meet the cheek. A straight front view shows the width too, but it hides the wings' sides behind the tip. Our nose is viewer 2's live nose without the pass (port 8775, `?nose=live`). The cut is drawn in orange on both renders, and its two outlines are beside them. The sheets carry no numbers but a 5 mm scale bar.

What the renders show:
- On Bao-Dur, our tip is a flat-faced block with a step on each side, and the wings spread wider.
- On Jolee and Kenobi, our wings run out past KOTOR's.
- On Bastila, the control, the two match.

The sheets are in `~/.claude/tools/likeness-fit/hq/parallel/noseslices/served/slices/wings/`, named `wings_<head>.png`. The lower bridge sheets of the same kind, asked for earlier, are in `lower_bridge/` beside them. They are rendered from 35 degrees to the right and 30 degrees above. David judged that fault not worth chasing.

### Scripts added

`wings.py` ranks the heads on one slice and gives the per-side numbers. `shoot.mjs` renders viewer 2 headless and now writes, for a shot with `project`, where given points of the head fall on the picture. `slice_sheet.py` draws the rendered sheets.

## Round 3: can the existing sliders reach KOTOR's wings? (2026-11-23)

David has seen the sheets, and the wide wings are the fault he wants gone. Before anybody builds a slider, the HQ asked whether the live sliders can reach KOTOR's wings slice. This is a power test only. Nothing was folded, no live slider changed and the set was not re-solved.

### What is still broken, first

- **No existing slider reaches the wings without breaking another measure.** On the heads with wide wings, the gap can be closed about halfway at best. Even then, Wing flare, the width at the wings' widest row and the wing's lower edge get worse.
- **The search ran on 8 heads, not 57.** No result here may be read as a scorecard.
- **The slice still has no pass mark.** The search used KOTOR's own left-to-right wobble at the wings slice, 0.19 mm, to weigh its rows, and nothing more.

### The answer

The existing sliders cannot reach KOTOR's wings without wrecking other measures, so a control is missing. In the brief's terms, this is the second case on its way to the third.
- With the wing rows alone, the sliders reach the wings on 5 of 8 heads (0.12 to 0.25 mm). They do it only by wrecking the nose. Kenobi's Wing width goes from +2.9 to -7.9, which takes the width at the widest row 8.7 mm from KOTOR's. Zez-Kai Ell's tip turns to -18 degrees. The side profile, the tip's projection, the nose's length and the base's lines all get worse by 1 to 30 marks.
- With every measure of the nose solve and the wing rows, with no hold to live, the wings close about halfway on 4 heads: Bao-Dur from 0.96 to 0.44 mm, Jolee from 0.77 to 0.35, the Sith apprentice from 0.92 to 0.41, and Kenobi from 0.86 to 0.46. The price is Wing flare raised to between +1.4 and +2.6, which is up to 1.45 marks worse on flare (4 heads), up to 0.97 marks on the width at the widest row (3 heads), and up to 1.46 marks on the wing's lower edge (3 heads). Zez-Kai Ell moves little (0.69 to 0.64 mm), and pfha05 keeps live, because every share of its move turned triangles.
- With every measure held to live, as decision 72 asks, the wings barely move: 0.96 to 0.91 mm on Bao-Dur, 0.86 to 0.86 mm on Kenobi.

**The missing control.** Our wings are close to KOTOR's at their widest row, which the kit's Wing width reads, but they are too full higher up, at the tip's height. On four heads, our tip-height slice looks most like KOTOR's slice 2.4 to 4.3 mm lower: the Sith apprentice, the Handmaiden, pfha05 and pmha06. So our wings reach too far up toward the tip. On Kenobi and Jolee, no height of KOTOR's matches well, so the shape of the wing's upper part is wrong as well. A control would have to move the skin of the upper half of the wing, between the tip's height and the widest row, in and out across the face. It would have to hold the widest row, Wing flare, the wing's lower edge and the tip's front. It would push the skin across, not slide it along the surface, so that it does not undo decision 79's symmetry.

### pmha06 needs the pass, not a control

pmha06's wings are lopsided, not wide. The symmetry pass alone takes its wing gap from 0.79 to 0.28 mm with no search, and its sides from +1.1 and -1.6 mm to +0.6 and +0.6 mm. A search with the pass on then reaches 0.11 to 0.25 mm.

### The lower bridge is a separate fault

Over the 57 heads, how much wider our lower bridge is than KOTOR's and how much wider our wings are have a correlation of 0.07, and their gaps 0.07. Only pfha05 and Kenobi are in both top tens. In the searches, moving the wings left the lower bridge where it was, for example Kenobi's 1.67 to 1.53 mm. So it is two faults, not one zone too broad.

### The fold guard

Each head kept the largest share of its move (1, 0.75, 0.5, 0.25 or 0) that turns no more triangles near the nose than the search's own head at live's values. The search's own head is the baseline because a rebuild of viewer 2's head differs from the dump by hundredths of a millimetre, which turns a few triangles either way. Against the dump itself, 6 of 8 heads failed even with no move. The guard kept the full move on 6 of 8 heads in the free search, a quarter on Zez-Kai Ell and none on pfha05.

### How to run it

`sliders nosetip wingpower <data> <out.json>`, with `SLIDERS_SET` the live nose set, `NOSE_VALUES` the live dump's .json, `NB_VIEWER` a dump with the nose at zero built without the pass (`dump.mjs nose0.bin jaw,brow,cheeks,eyes,lips,skull` with `MODULE=curve_nopass`), `LIVE_DUMP` the live dump (`pass.bin` with `NOSE_SYM=1`), `NT_HEADS`, and `WP_MODE` set to `wings`, `free` or `all`. The free sliders are the tip, wings and base groups. A search of 8 heads takes 1 to 15 seconds. `vert.py` compares our tip-height slice with KOTOR's at other heights, read with `NOSE_SLICES_TRY`.
