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

## Round 4: Upper wing width (2026-11-23)

The HQ asked for the missing control to be built as round 3 specified, solved on all 57 heads and shown to David. Nothing is folded into viewer 2, no live slider changed, and no pass mark was invented. The only bar used is KOTOR's own left-to-right wobble at the wings slice, 0.19 mm, which weighs the wing rows and decides what counts as "better" or "worse" below.

### Settled findings, not to be tested again

- **pmha06 needs the symmetry pass, not this control.** The pass alone takes its wings from 0.79 to 0.28 mm, and its sides from +1.1 and -1.6 mm to +0.6 and +0.6 mm.
- **The lower bridge is a separate fault.** Its extra width correlates with the wings' at 0.07 over the 57 heads, and only pfha05 and Kenobi are in both top tens.
- **On Kenobi and Jolee, no KOTOR height matches ours.** Their upper wing's shape is wrong, not only its height, so a control that moves the wing in and out may not fully fix them.

### What is still broken, first

- **Held to live, as decision 72 asks, the control does little.** The median wing gap falls from 0.49 to 0.46 mm, and only 2 heads improve by more than the wobble: pmhc03 (0.58 to 0.25 mm) and the Handmaiden (0.68 to 0.46 mm). With Wing width and Wing flare also free, it is 0.44 mm and 3 heads. What blocks it is the kit's width at the wings' widest row. Any move of the upper wing changes that reading, and the hold refuses it. Whether the slice or that width should win is the HQ's and David's call.
- **The slider's ends turn triangles.** At -4, 9 heads gain 17 turned triangles: Commoner A female 1, Commoner B female 3, HP pfha01 1, Hussef 3, Terena Adare 3, Bao-Dur 3, pfha02 1, pfhb04 1 and pmha01 1. At +3, 8 heads gain 15: Commoner W female 1, improved Bastila 2, Darth Arla 1, Dodonna 1, Dorak 2, Hussef 5, Trask 2 and pmha06 1. At the solved values no head gains any. The solve uses -2.97 to +0.91. The ends need a repair as a step of their own. No close-ups of the ends have been rendered.
- **The heads it leaves wrong.** With the control solved freely, these heads keep a gap of 0.5 mm or more:
  - Bao-Dur, 0.96 mm, unchanged. Every share of its move turned triangles, so the guard kept live. Its fault is our blocky tip, with a step about 5 mm out, not its wings.
  - Jolee, 0.77 to 0.66 mm. KOTOR's wing drops off the tip in a steep shoulder 8 to 10 mm out, and ours is a smooth cone. That is the settled shape finding.
  - pfha05, 0.76 to 0.58 mm.
  - The lopsided heads, which the pass fixes: pmha06 (0.70 mm), Darth Arla (0.70 mm), pmha01 (0.56 mm), pmha05 (0.56 mm) and pfha02 (0.60 mm).
  - pfhb04 (0.69 mm), improved Bastila (0.62 mm) and pmha04 (0.53 mm), and six heads near 0.5 mm, Kreia (0.52 mm) among them.
- **On the face, the change is small.** On the Sith apprentice the lower outer sides of the wings come in visibly toward KOTOR's. On Kenobi, whose outline lands almost on KOTOR's, the render changes only a little.

### The slider

Upper wing width is in the wings group, with the hint "How wide the top of the wings is, near the height of the tip. A lower value draws the upper part of each wing in toward the tip, a higher value pushes it out. The widest part of the wings, their lower edge and the tip's front do not move." Its range is -4 to +3. At 1, it pushes the skin of each wing straight out to the side, away from the midline, by up to 1 mm. The code is `upper_wing_movement` and `UPPER_WING` in `nose_tip.rs`, made by `sliders nosetip wingmake`.
- Up and down, it is nothing at the wings' widest row, full from 2 mm above it to 2 mm above the tip's height, and nothing from 6 mm above the tip. On the base head the widest row is 4.3 mm below the tip.
- Across, it is nothing within 3 mm of the midline, full from 6 mm, and fades out from 1 to 5 mm beyond the wings' widest half width.
- Behind the tip's front, it is nothing within 5.5 mm and full from 7.5 mm.
- Only skin that faces sideways moves: nothing when the normal points 20% or less to the side, full at 70%. So it pushes skin across the face instead of sliding it along the surface (decision 79).
- It moves 52 vertices of the base head.

The first version had no bound behind the front. Its push reached the lower nose 5 mm behind the front, where Tip width is read from below, and a solve held to live could not use it on Kenobi. The bound behind the front fixed that. It was the first of the two repair loops. The second loop changed no code. It freed Wing width and Wing flare beside the control, and it helped only a little.

### The solve on all 57 heads

The solve used `sliders nosetip wingpower` with only Upper wing width free, against every row of the nose solve plus the wing rows. It ran once with no hold (the control's own reach) and once held to live. Each head keeps the largest share of its move (1, 0.75, 0.5, 0.25 or 0) that turns no more triangles near the nose than the search's own head at live's values. The guard compares with the search's own head and not with viewer 2's dump, because a rebuild of viewer 2's head differs from the dump by hundredths of a millimetre, which turns a few triangles either way.

With no hold:
- The median wing gap falls from 0.49 to 0.40 mm, and 8 heads improve by more than the wobble. None gets worse by more than it.
- These measures got worse by a quarter of a mark or more:
  - The width at the wings' widest row, on 7 heads, by up to 0.64 marks. The heads are pfha06, pmha04, Kenobi, the Handmaiden, pmha06, Dorak and the Sith apprentice.
  - The tip's projection, on 4 heads, by up to 0.41 marks.
  - The tip's width, on 2 heads, by up to 0.39 marks.
  - The base from below, on 2 heads, by up to 0.31 marks.
  - Wing flare and the base outline, on 1 head each.
- Every other slice keeps its median: the root, the bridge and the base to within 0.01 mm, and the tip improves from 0.43 to 0.39 mm.

Viewer 2's own build of these values, dumped from the stack on port 8785, gives the same wing gaps as the solve on every head (largest difference 0.000 mm). The live build from the same stack is byte for byte the earlier live dump.

Per head, sorted by the live gap (mm, at the wings slice). "With the control" is the solve with no hold, which the sheets show, and "held to live" is the solve under decision 72:

| Head | Live (mm) | With the control (mm) | Its value | Held to live (mm) | Its value |
|---|---|---|---|---|---|
| Bao-Dur | 0.96 | 0.96 | +0.00 | 0.92 | -0.16 |
| Sith apprentice | 0.92 | 0.42 | -1.92 | 0.85 | -0.23 |
| Kenobi (mod) | 0.86 | 0.30 | -2.97 | 0.78 | -0.36 |
| pmha06 | 0.79 | 0.70 | +0.96 | 0.77 | +0.13 |
| Jolee | 0.77 | 0.66 | -1.05 | 0.74 | -0.25 |
| pfha05 | 0.76 | 0.58 | -1.11 | 0.77 | +0.04 |
| Darth Arla (n_daraalah) | 0.72 | 0.70 | +0.94 | 0.71 | +0.29 |
| pfhb04 | 0.69 | 0.69 | -0.01 | 0.69 | -0.01 |
| Zez-Kai Ell | 0.69 | 0.48 | -1.23 | 0.62 | -0.32 |
| the Handmaiden | 0.68 | 0.37 | -1.68 | 0.46 | -0.71 |
| Dorak | 0.68 | 0.45 | +0.91 | 0.68 | +0.02 |
| pfha06 | 0.66 | 0.46 | +0.98 | 0.62 | +0.14 |
| improved Bastila (mod) | 0.62 | 0.62 | -0.00 | 0.62 | -0.00 |
| Carth | 0.62 | 0.40 | -0.86 | 0.62 | -0.00 |
| Hussef | 0.62 | 0.45 | +0.75 | 0.61 | +0.03 |
| pmha04 | 0.62 | 0.53 | -1.36 | 0.61 | -0.06 |
| pfha02 | 0.62 | 0.60 | +0.34 | 0.62 | +0.02 |
| Terena Adare | 0.59 | 0.45 | +0.92 | 0.58 | +0.06 |
| pmhc03 | 0.58 | 0.25 | -1.30 | 0.25 | -1.02 |
| pmha01 | 0.56 | 0.56 | +0.05 | 0.56 | +0.07 |
| pmha05 | 0.56 | 0.56 | +0.01 | 0.56 | +0.01 |
| the Exile (mod) | 0.55 | 0.54 | -0.05 | 0.54 | -0.04 |
| Kreia | 0.53 | 0.52 | +0.40 | 0.52 | +0.17 |
| Elder W male | 0.53 | 0.44 | -1.14 | 0.52 | -0.03 |
| Commoner A female 2 | 0.52 | 0.51 | -0.17 | 0.51 | -0.08 |
| pmha02 | 0.51 | 0.40 | -0.63 | 0.50 | -0.03 |
| Commoner A female | 0.51 | 0.50 | +0.02 | 0.50 | +0.02 |
| Kyle Katarn (mod) | 0.50 | 0.50 | +0.03 | 0.50 | +0.02 |
| Commoner B male | 0.49 | 0.45 | -0.68 | 0.48 | -0.22 |
| Malak as a Jedi | 0.49 | 0.41 | +1.11 | 0.47 | +0.07 |
| Elder B female | 0.46 | 0.46 | -0.00 | 0.46 | +0.07 |
| HP pfha01 (mod) | 0.41 | 0.41 | +0.00 | 0.41 | +0.00 |
| pmba01 | 0.40 | 0.40 | -0.42 | 0.40 | -0.36 |
| Elder A male | 0.40 | 0.40 | +0.00 | 0.40 | +0.00 |
| pmhc01 | 0.37 | 0.25 | +1.11 | 0.31 | +0.23 |
| Kavar | 0.36 | 0.36 | +0.10 | 0.36 | +0.10 |
| Commoner B female | 0.36 | 0.36 | -0.00 | 0.36 | -0.00 |
| Commoner W male | 0.35 | 0.26 | -0.39 | 0.32 | -0.15 |
| Canderous (mod) | 0.35 | 0.36 | +0.38 | 0.34 | +0.06 |
| pmhc04 | 0.35 | 0.23 | -0.51 | 0.32 | -0.12 |
| Bastila | 0.34 | 0.34 | +0.00 | 0.34 | +0.00 |
| TCS Bastila (mod) | 0.33 | 0.20 | -0.61 | 0.21 | -0.41 |
| Elder A female | 0.32 | 0.27 | +0.23 | 0.30 | +0.10 |
| HP pfhb02 (mod) | 0.31 | 0.20 | +0.84 | 0.25 | +0.23 |
| Layne (mod) | 0.31 | 0.14 | +0.48 | 0.31 | +0.01 |
| Keanu (mod) | 0.31 | 0.31 | -0.05 | 0.31 | -0.05 |
| Elder B male | 0.30 | 0.28 | +0.40 | 0.30 | +0.09 |
| Admiral (n_admoffh) | 0.30 | 0.30 | +0.02 | 0.30 | +0.03 |
| Commoner W female | 0.29 | 0.21 | -0.43 | 0.27 | -0.09 |
| Jaesa (mod) | 0.28 | 0.27 | +0.08 | 0.28 | +0.00 |
| Elder W female | 0.27 | 0.27 | -0.03 | 0.27 | -0.03 |
| Trask | 0.26 | 0.23 | +0.23 | 0.24 | +0.12 |
| pfhc02 | 0.26 | 0.17 | +0.40 | 0.24 | +0.07 |
| Dodonna | 0.26 | 0.22 | -0.18 | 0.22 | -0.19 |
| Meetra (mod) | 0.21 | 0.17 | +0.17 | 0.19 | +0.08 |
| Commoner A male | 0.19 | 0.16 | -0.22 | 0.19 | -0.01 |
| Zherron | 0.19 | 0.19 | +0.05 | 0.19 | +0.03 |

### The sheets and the viewer

The sheets render KOTOR, our live nose and our nose with the control, each from straight ahead and 25 degrees below in viewer 2's light with the hair off, with the cut drawn on each face and the three outlines beside them. They cover Bao-Dur, the Sith apprentice, Kenobi, Jolee, pfha05, the Handmaiden, and Bastila as the control head, whose value is 0. They are in `~/.claude/tools/likeness-fit/hq/parallel/noseslices/served/slices/upper_wing/`, named `upper_wing_<head>.png`.

The stack `hq/parallel/noseslices` on port 8785 is now a full stack of its own. Its viewer 2 shows the live nose by default, and the nose with Upper wing width and its solved values with `?nose=wing`. Its module is the tip stack's, built without the symmetry pass. Its nose files are `data/web/nose/sliders_wing.json` and `page_wing.json`. The other files link to the tip stack's.

### How to undo it

Nothing live changed. Upper wing width lives only in the stack's `sliders_wing.json`. Deleting that file and `page_wing.json` removes it, and reverting commit 46f114b5 removes the code.

## Round 5: shape against size, the wing's corners, and what blocks Upper wing width (2026-11-23)

David's words: "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE." The HQ also asked whether the cost that blocks Upper wing width is real or an artefact of the measure. Nothing was built, folded or changed in the live sliders.

### What is still broken, first

- **No slider sets the corner where the tip turns into the wing.** KOTOR's corner is sharper than ours and sits further out. Our sliders can reach that shape, but only in mixes that also move the nose's other views.
- **Upper wing width does not hold the widest row or Wing flare by its own shape.** It holds them only on the base head's layout. See the second part below.
- **Six measures cross from pass to fail in Upper wing width's free solve, on five heads.** The heads and measures are listed below.
- **The shape-only score is in Python** (`shape.py`). It has to be ported to Rust before anything is fitted to it (decision 53).

### Shape against size

`shape.py` gives a shape-only gap. Our outline is scaled about its front point to the size of KOTOR's outline before the two are compared. Size is the area between the outline and the slice's depth line. Three guards stop the scaling from cheating. The scale is held between 0.75 and 1.33. Both outlines are compared only down to the shallower of their two depths. The scale itself is reported apart.

The shape-only score passes check 1 at every height: a head's two sides against two different heads, at ratios of 5.0 to 7.6.

Medians over the 57 heads, live:

| Slice | Gap (mm) | Shape-only gap (mm) | Scale (ours to KOTOR's) |
|---|---|---|---|
| Root | 0.40 | 0.34 | 1.02 |
| Upper bridge | 0.29 | 0.28 | 1.01 |
| Middle of the bridge | 0.38 | 0.33 | 0.93 |
| Lower bridge | 0.64 | 0.51 | 0.91 |
| Tip | 0.43 | 0.40 | 1.00 |
| Below the tip | 0.63 | 0.56 | 0.97 |
| Wings | 0.49 | 0.45 | 1.00 |
| Base, not proven | 1.25 | 1.15 | 0.85 (19 heads at a bound) |

**Our wings are the wrong shape, not a right shape on a wider nose.** At the wings, taking size out changes the gap from 0.49 to only 0.45 mm. On the worst heads, ours is only 3 to 8% larger (scale 0.92 to 0.97), and the shape gap stays at 0.63 to 0.98 mm. Upper wing width changes the shape, not only the size: Kenobi's shape gap goes from 0.67 to 0.30 mm, and the Sith apprentice's from 0.72 to 0.41 mm.

**The lower bridge is partly size.** Ours is about 10% larger across (scale 0.91), and a shape gap of 0.51 mm remains.

### The wing's breaks at the tip's height

`breaks.py` resamples each half of the outline every 0.25 mm. It reads the turn over 0.75 mm on each side of each point, and calls a peak turn of more than 20 degrees a break. A break is called real if it falls in the same place across many heads, and faceting if it wanders. That is the test the eyelid's fold line was settled by. Read on KOTOR's 45 game heads:

- **One real convex corner per side.** It falls 30% to 50% of the way from the front to the slice's depth, on 42 of the 45 heads (21 heads in each of the two tenths). This is where the tip's front turns into the wing's side. Its median turn is 26 degrees.
- **A concave shoulder further out, on about a third of the heads.** With the threshold lowered to 12 degrees, it falls 70% to 90% of the way out on 13 heads. This is where the wing steps out to the cheek, as on Jolee. At 20 degrees, no tenth has it on more than 5 heads.
- **Nothing else holds a place across the heads.** The median is one break per side at 20 degrees.

So KOTOR's wing at this slice has one sharp corner on nearly every head and a shoulder on some, not three breaks.

Ours, live:
- Its bends are softer, a median of 17 degrees against 26.
- They sit nearer the front, mostly 20% to 30% of the way out.
- At 20 degrees, half of our sides (45 of 90) have no break at all.
- The concave shoulder appears on no more than 3 heads in any tenth.

### What our curve can express

`sliders nosetip wingdof` nudges each nose slider in turn by a fifth of its range on viewer 2's head, on the 45 game heads, and reads the wings slice. `dof.py` reads each outline as 24 radii per side, measured from the mirror line at the slice's depth. It then counts the independent changes and fits KOTOR's outline with a linear mix.

- 19 sliders move this slice. They make a median of 4 independent changes per head, with a range of 2 to 6, counting a change when its strength is at least 10% of the strongest.
- The median radius gap to KOTOR is 0.67 mm live.
- The best mix of every slider, kept within each slider's range, brings it to 0.20 mm. The live sliders alone, without Upper wing width, bring it to 0.22 mm.
- The strong changes alone bring it to 0.31 mm.

**So the curve can already express KOTOR's wing at this slice.** Expressive power is not what is missing. What blocks a fit is that every mix which matches this slice also moves the nose's other views: the profile, the width at the widest row, the base. That is what the round 3 search found.

**What is missing.** No slider sets the corner where the tip turns into the wing, its place and its sharpness, while holding the rest of the nose. A player would read the candidates as follows:
- **Tip corner.** How sharply the front of the tip turns into the sides of the wings, seen from below. A high value gives KOTOR's crisp corner. A low value gives our soft, rounded one.
- **Tip corner place.** How far out from the middle that corner sits.
- **Wing shoulder.** Whether the wing steps out to the cheek in a shoulder, as on Jolee, or runs smoothly into it. About a third of KOTOR's heads have one.

This is a recommendation, not a build. Upper wing width already covers the deep part of the wing, 8 to 14 mm behind the front.

### Is Upper wing width blocked by a real cost or a measurement artefact?

The kit finds the widest row by searching for it. It reads the steepest sides every 0.5 mm, from 1.5 mm above the base to 4 mm above the tip, and averages each row over the five rows around it. So the artefact the HQ suspected can happen. It does happen, but most of the cost is real.

`sliders nosetip wingholds` builds viewer 2's head at live values and with Upper wing width moved. The new helper `measure::wing_width_at` reads the width at a fixed row the way the kit reads its rows. The tool also reports the largest sideways move of the skin within 1 mm of the old widest row. The seven heads that pay on the width at the widest row, at their solved values:

| Head | Value | Widest row, live then solved (mm below the eye line) | Kit width (mm) | Width read at the old row (mm) | Largest skin move at the old row, one side (mm) |
|---|---|---|---|---|---|
| pfha06 | +0.98 | 45.50 then 39.00 | 33.50 then 35.55 | 33.50 then 33.90 | 0.55 |
| pmha04 | -1.36 | 36.00 then 38.00 | 33.80 then 31.75 | 33.80 then 23.80 | 1.22 |
| Kenobi (mod) | -2.97 | 37.00 then 40.00 | 33.90 then 32.25 | 33.90 then 30.90 | 1.93 |
| the Handmaiden | -1.68 | 39.75 then 39.75 | 32.60 then 31.60 | 32.60 then 31.60 | 0.94 |
| pmha06 | +0.96 | 36.25 then 36.25 | 38.15 then 39.10 | 38.15 then 39.10 | 0.86 |
| Dorak | +0.91 | 40.25 then 38.75 | 37.05 then 37.90 | 37.05 then 37.55 | 0.47 |
| Sith apprentice | -1.92 | 37.75 then 38.75 | 35.15 then 34.10 | 35.15 then 33.65 | 0.99 |

- **The skin at the old widest row really moves**, by 0.47 to 1.93 mm per side on these seven heads. On all 57 heads at a value of -2, it moves a median of 1.35 mm, and only 2 heads move less than 0.1 mm. The reason is that the slider's hold sits at the base head's widest row, 4.3 mm below the tip. On most heads the kit's widest row lies higher, inside the push.
- **The widest row also moves.** At -2 it shifts 1 mm or more on 34 of 57 heads, and on pfha06 by 6.5 mm. pfha06's kit width rises 2.05 mm mostly because of that shift, while the width at its old row rises only 0.40 mm.
- **On pmha04, part of the reading is an artefact.** Its old-row width drops 10 mm while its skin moves at most 1.22 mm per side. At -2, HP pfha01 reads 19.4 mm less, and the push can change the width by at most 4 mm. The steepest-sides reading jumps to another edge on such heads.

Whether each of the four holds lives in the slider's own shape, read on all 57 heads with Upper wing width at -2 and at +2 and every other slider at live:
- **The tip's front point is held by the shape.** It moves at most 0.008 mm in depth and 0.012 mm in height.
- **The wing's lower edge is held by the shape.** It moves a median of 0.02 to 0.05 mm, and at most 0.51 mm.
- **The widest row is not held by the shape on most heads**, as shown above.
- **Wing flare is not held, and cannot be.** The kit reads flare as the width at the widest row minus the mean width of the rows above it, up to 4 mm above the tip. Those rows are the ones the slider moves. At -2, flare changes by a median of 1.04 mm and by up to 6.26 mm. Round 3's specification promised a hold that the definition of flare rules out.

The measures that paid a quarter of a mark or more in the free solve, with whether each passed its mark before and after:
- Kenobi: the width at the widest row 0.10 then 1.75 (mark 3.20), the tip's width 0.79 then 2.03 (mark 3.18) and flare 0.27 then 1.23 (mark 3.04). All three still pass.
- Dorak: the width at the widest row, 0.20 then 1.05. It still passes.
- Terena Adare: the tip's projection 0.11 then 0.87 (mark 1.97), still passing. The base from below goes from 2.58 to 2.90 (mark 1.13), and it already failed.
- the Handmaiden: the width at the widest row, 0.05 then 1.05. It still passes.
- **pfha05: the tip's projection goes from 1.48 to 2.03 (mark 1.97) and now fails.**
- pfha06: the width at the widest row 0.10 then 2.15 and the tip's width 0.42 then 1.39 still pass. **The base outline goes from 0.89 to 1.33 (mark 1.08) and now fails.**
- **pmha04: the width at the widest row goes from 1.40 to 3.45 and now fails**, partly because of the reading's jump. **Its projection goes from 1.90 to 2.71 and now fails.**
- **pmha06: the width at the widest row goes from 2.80 to 3.75 and now fails.** Its base from below goes from 2.64 to 2.99, and it already failed.
- **pmhc01: the tip's projection goes from 1.80 to 2.32 and now fails.**
- Sith apprentice: the width at the widest row, 0.10 then 0.95. It still passes.

So 6 measures cross from pass to fail on 5 heads. The tip's projection crosses on pfha05, pmha04 and pmhc01. The width at the widest row crosses on pmha04 and pmha06. The base outline crosses on pfha06.

### Tools added

- `measure::wing_width_at`, a public helper in the shared kit file.
- `sliders nosetip wingholds` and `sliders nosetip wingdof`.
- `shape.py`, `breaks.py` and `dof.py`, beside the other scripts.
