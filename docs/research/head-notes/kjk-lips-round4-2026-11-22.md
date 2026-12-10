# The lips, round 4: the Cupid's bow's width and the lower lip's ends

This note was written on 2026-11-22 by the lips round 4 conversation, started by the Face 3D Features HQ. It follows `kjk-lips-round3-2026-11-22.md`, whose "Next" list is this step's plan. It serves B3 and B5 for the mouth and part of C3. The worktree is `.claude/worktrees/lips-round4` on the branch `lips-round4`, cut from `lips-round3`. The viewer stack is `~/.claude/tools/likeness-fit/hq/parallel/lips`, served on port 8773: http://127.0.0.1:8773/viewer2/index.html?head=p_bastilah&hair=none

## Where it stands

- Since 23:31 on 2026-11-22, Cupid's bow peaks and the two lip tapers are fitted on 29 heads to KOTOR's own painted borders, and in viewer 2's default (step 11). KOTOR's own head is the paint's target. KOTOR's skin on our shape is a diagnostic only.
- The lip paint has two new controls, "Cupid's bow width" and "Pointed corners". They are fitted on every head where KOTOR's painted border can be read. They are in viewer 2's default since 21:23 on 2026-11-22, after David approved them.
- Two new shape sliders, "Mouth opening" and "Lower lip roll", are in viewer 2's default since 18:41 on 2026-11-22. 16 heads took new values.
- A shape slider for the lower lip's ends was built, tried and removed in step 4. It came back in step 6, at Bastila's new width, with its ends repaired.
- The paint part was first left out of the default, because the paint's module and recipes belong to the paint track. David looked at the before, after and KOTOR picture and approved the fold. He had no paint session open, so this conversation did the paint fold itself (see step 3).
- Mouth width's far end is repaired, and Lower lip ends is back. Both are in viewer 2's default since 21:57, by decision 72 with its bounded tolerance (step 6). Bastila's mouth is now 52.0 mm wide, against KOTOR's 53.5 mm and 48.0 mm before.
- The next real gap in the paint is the shading, not the borders. At mouth distance, KOTOR's lip textures carry painted-in shading: a hard dark line between the lips and a bright highlight on the lower lip. Our lips are an even wash of colour. That belongs to the paint track.

## Step 1: proving the two readings

`sliders lips bowends` now gives, per side, the old readings and steadier ones. `centre` is the middle of the upper border's raised part: the mean distance from the middle over 0 to 60% of the half width, weighted by how far the border rises above its own middle. `bow` is how far that raised part rises. `end_s2` is the lower lip's depth at 75% of the half width over its depth at 50%, each averaged over 2 mm each way. KOTOR's painted lower border is now read with the lip's colour taken from the middle of the lip's body, 30% to 70% of the way from the line to the shape's border. The old reading took the reddest 1 mm band, which on pale or glossy lower lips, such as Bastila's, was the slit against the line.

| Reading on KOTOR's paint | Heads | Left vs right | Two heads | Ratio | Own match |
|---|---|---|---|---|---|
| Bow peak, highest place (old) | 52 | 1.50 mm | 4.00 mm | 2.7 | 1 |
| Bow centre (new) | 45 | 0.92 mm | 3.12 mm | 3.4 | 4 |
| Bow height (new) | 44 | 0.13 mm | 1.16 mm | 8.9 | 14 |
| End fullness, single columns (old) | 23 | 0.05 | 0.16 | 3.2 | 2 |
| End fullness over 2 mm (new) | 31 | 0.03 | 0.16 | 4.7 | 9 |

- The bow's height passes check 1 well. The bow's place does not, even read as a centre. Many of KOTOR's bows are under 1 mm high (Bastila's is 0.4 mm), so where the peak sits is not well defined on them.
- The end reading passes at 4.7, but only on the 31 heads where the painted lower border reads. In the pictures (check 4) it still misreads Carth, pmhc03 and sith_app, on a shade inside the lip.
- So nothing is fitted to these single numbers. The fit compares the whole painted borders, which passed with a ratio of 8.8 in round 3, and the single numbers are kept as checks.
- KOTOR's line between the lips dips about 1 mm in the middle on Bastila and many other heads. A bow read as the border's height above the line cancels against that dip. A person sees the border's own height on the face, so the fit reads the upper border that way.

## Step 2: the paint's two new controls (`head_paint/src/lips.rs`)

- **Cupid's bow width** (`bow_width_mm`, -4 to 8 mm, default 0). It moves the bow's two peaks away from the middle by this many millimetres, and widens the dip between them in proportion. At 0 each peak sits at 22% of the half width, as before.
- **Pointed corners** (`corner_point_mm`, -2 to 4 mm, default 0). It pulls both painted borders toward the line between the lips over the outer 40% of each side. The pull grows from 0 at 60% of the half width to the full amount at 85%, and the borders stop 0.3 mm short of the opening, so they run into a point. A negative value pushes them out, full at 80% and back to 0 at the corner.
- Both are new fields at the end of `Lips` and `SLIDERS`, so the recipes keep working by id. Both are in the cache key of `head_paint_gpu/src/layers/lips.rs`. At 0 the paint is exactly as before.
- The first version of the pull peaked at 80% and let go again at the corner. On pmhc04 it left the lip's end looking cut off square, so it was changed.

## Step 3: the paint fit (`sliders lips paintfit`)

The fit compares our painted borders, drawn by the paint on each head's live shape, with KOTOR's painted borders read off its own texture.
- The upper border is compared in height on the face, lined up on the middle, out to 60% of the half width.
- The lower border is compared as a shape: its depth as a share of its own depth from 30% to 50% of the half width, against the share of the half width.
- It fits the bow's height and width and the pointed corners. Every other paint value stays as fitted.

What was held, and why:
- **The painted width is held.** Fitted to KOTOR's corners, it moved the painted corners 2 to 5 mm inward on almost every head. On pmhc04 the paint then stopped before the end of the slit, and the shape's bare lip showed past it. The mouth's width belongs to the shape. `LIPS_FIT_WIDTH=1` fits it anyway.
- **The corners are only pointed, never blunted.** Blunter ends looked boxy on Carth. The heads that asked for blunter ends had their painted lower border misread.
- A head whose painted upper border cannot be read keeps its bow. A head whose painted lower border reads in fewer than 20 columns, or fits worse than 0.3 of its depth, keeps its corners.
- A head only takes values that lower its gap to KOTOR, so no head gets worse on these borders. The shape does not change, so nothing can fold.

Results:
- Our painted ends now spread from 0.63 to 0.77 (10th to 90th percentile), against 0.68 to 0.78 before and KOTOR's 0.63 to 0.96. Our paint cannot make fuller ends than before, by the rule above.
- Bastila: bow 0.69 mm, peaks moved 5.7 mm out, pointed corners 1.44 mm. Her painted ends read 0.58 and 0.64, against 0.66 and 0.70 before and KOTOR's 0.50 and 0.54. Her painted bow rises 0.98 and 1.06 mm.
- pmhc04: bow -1.19 mm, bow width -2.26 mm, pointed corners 4.0 mm. His ends read 0.51 and 0.45, against KOTOR's 0.52 and 0.37.
- pfha05: bow 2.0 mm, its peaks 1.63 mm further out. Her bow rises 2.3 mm, against KOTOR's 2.8 to 3.0 mm.
- Carth keeps his corners. His bow is 1.19 mm, moved 3.94 mm out.
- 44 heads take a bow width other than 0, and 10 of them use the top of its range, 8 mm. 11 heads take pointed corners.

### Pictures

Before, after and KOTOR, mouth view, live paint, viewer 2 light, hair off, at one camera, for Bastila, pmhc04 and pfha05: `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/paint_before_after_kotor.png`. The change is small at this distance. Bastila's upper border gets a soft bow with two peaks, pmhc04's lower lip points into its corners, and pfha05's bow is sharper. Bastila's lower lip still ends rounder than KOTOR's, because her shape is round there and her mouth is 5.5 mm narrower.

**Folded at 21:23**, by decision 72, after David approved it. The shared module `~/.claude/tools/likeness-fit/hq/wasm/head_paint_gpu` was rebuilt from this branch. Before the build, the branch's `head_paint` and `head_paint_gpu` were checked against `character-customisation`: they differ only by these two controls, and the eye rim work of the live g79 module is on the branch. The module's version went from g79 to g80 in `hq/paint/gpu_version.js`. The shared `~/.claude/tools/likeness-fit-data/paint/live/recipes.json` took this stack's recipes, which differ from the old ones only in `lips_bow_mm`, `lips_bow_width_mm` and `lips_corner_point_mm`. The change is logged in `$TMPDIR/kjk-slider-kit-shared-changes.md`. Viewer 2 on port 8765 loads g80 and shows Bastila's mouth exactly as this stack does: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-2JtnLw/screenshot-1795379031569-30.jpg`.

## Step 4: a shape slider for the lower lip's ends (tried, removed)

"Lower lip ends" raised the lower lip's border toward the line, 1 mm per unit, from 45% of the way to the corner outward.
- The outlines do not ask for it. On Bastila, from 0 to 4 her front gap goes 0.64, 0.63, 0.65, 0.67, 0.71 mm, and her 10 mm profile gap rises from 0.40 to 0.44 mm. Solved alone on Bastila, pmhc04, pfha05 and Carth, the guard refused it on all four.
- Our ends compare with KOTOR's in millimetres from the middle, and Bastila's mouth is 48.0 mm wide against KOTOR's 53.5 mm. So her lip ends about 2.75 mm short of KOTOR's on each side, and that is the fault the outlines see. Her round ends come mostly from the missing width, which waits for the Mouth width end repair.
- Its ends were broken. At +4 it turned 2 to 18 triangles on 40 heads, and at ±1 it still turned 4 on old_w_f and 1 on pfhb04.
- So it was removed from the code. It is in commit 9a0cd2a8 of this branch, for a try after the width repair.

## Step 5: Mouth opening and Lower lip roll (in viewer 2's default)

The measure now carries the mouth's inside readings (`Lips::inside`): the opening's height and the lower lip's roll, each the median over the columns in the middle and 5 and 10 mm to each side. The cost counts each one's miss over a mark of a quarter of KOTOR's spread: 0.75 mm for the opening and 1.25 mm for the roll.

The sliders, both moving the surface back or forward 1 mm per unit, and both fading toward the corners:
- **Mouth opening** (range -2 to 1.72). The skin within about 2 mm of the line between the lips goes back, on both lips. Both lips then turn into the mouth further from the line. On Bastila, +2 takes her opening from 5.50 to 7.25 mm, against KOTOR's 6.75 mm.
- **Lower lip roll** (range -2 to 1). The lower lip between its crest and the line goes back, half way between them most. Its crest then moves down, away from the line, and the lip takes longer to turn into the mouth. A first version moved it forward, and that made the roll shorter, because the crest moved toward the line.

The solve held the 8 sliders of round 3 at their presets and solved only these two (`LIPS_ONLY=8,9`), from round 3's presets, with every triangle counted. The guard now also refuses any try that takes the opening or the roll further from KOTOR's than at the start. Without that rule, the roll got worse on Bastila, Kreia and sith_app.

Results over the 55 target heads, against round 3's default:
- 16 heads moved: comm_b_m, mod_hp_pfha01, mod_hp_pfhb02, mod_improved_bastila, mod_narve_canderous, mod_tcs_bastila, n_daraalah, old_b_m, old_w_f, old_w_m, p_baodurh, p_bastilah, p_joleeh, pfha05, pmha05 and pmhc01.
- The opening's median miss fell from 1.38 to 1.25 mm too small, over 50 heads that read. The roll's fell from 1.75 to 1.50 mm too tall. No head got worse on either.
- The outlines' medians went from 0.324 to 0.319 mm (middle profile), 0.426 to 0.420 mm (10 mm) and 0.993 to 0.967 mm (front). No head got worse on any of the three.
- `lips verify` finds no turned triangle on any of the 57 heads, the slit included. The 7 heads that read worse than without lips are the same as in round 3, minus p_baodurh: comm_a_m, mod_exile_canon, n_dorakh, n_hussef, pfha02, pfhc02 and pmhc03. None of them moved.
- By head, as middle, 10 mm and front gaps: Bastila went from 0.27, 0.40, 0.64 to 0.25, 0.39, 0.64 mm. pfha05 went from 0.25, 0.37, 1.00 to 0.19, 0.32, 0.98 mm, and her opening from 4.0 to 5.0 mm, which is KOTOR's. pmhc04, Carth, pmhc03 and sith_app did not move: the guard refused their moves.
- Bastila only took an eighth of her move, so her opening and roll read as before. pmhc04's opening stays 2.25 mm short of KOTOR's 5.0 mm.

The ends, drawn on all 57 heads:
- Mouth opening is clean from -2 to 1.5 on every head. pfhb04 turns 1 triangle from somewhere between 1.5 and 1.75. The presets reach 1.71, so the top of the range is 1.72, and that one triangle on pfhb04 is a known fault at the top.
- Lower lip roll is clean on every target head from -2 to 1.5. mod_kyle_katarn, which is not a lip target, turns 2 triangles at 1.5, so the top is 1. The presets use -2.0 to 0.25.

Close-ups in viewer 2's light, hair off, of pfha05, pmhc01 and old_w_m, closed and in lip shapes 3 and 4, from the front and in three-quarter view: clean. The change is small. The groove between the lips is a little deeper and the lower lip's edge a little sharper.

**Folded at 18:41**, by decision 72. The stack's `sliders_r2.json` and `page_r2.json` were copied over the shared `~/.claude/tools/likeness-fit-data/sliders/web/lips/`. The shared page had not changed since this step started. The change is logged in `$TMPDIR/kjk-slider-kit-shared-changes.md`. Viewer 2 on port 8765 shows both sliders with their ranges.

### Pictures

- pfha05 in three-quarter view, after: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-2JtnLw/screenshot-1795368849920-20.png`. Both sliders at 0: `screenshot-1795368849921-21.png`. KOTOR: `screenshot-1795368849922-22.png`, in the same folder.
- Lip shapes 3 and 4: pfha05 `screenshot-1795368897610-23.png` and `-24.png`, pmhc01 `screenshot-1795368897611-25.png`, old_w_m `screenshot-1795368897612-27.png`, in the same folder.

## Step 6: repairing Mouth width's far end, and Lower lip ends (in viewer 2's default)

**Folded at 21:57**, by decision 72 with its bounded tolerance (the HQ, 2026-11-22). No measure may read worse by more than 2% of its own pass mark. No triangle may turn. A lip height may pass KOTOR's by up to 0.25 mm when all three outlines improve at once. Every head that takes the tolerance is named below.

**Bastila's mouth is now 52.0 mm wide. KOTOR's is 53.5 mm. Before this step it was 48.0 mm.** Her three outlines (middle profile, 10 mm profile, front) go from 0.253, 0.388 and 0.637 mm to 0.222, 0.286 and 0.599 mm. Her values: Mouth width 2.77 (was 0.62) and Lower lip ends 1.0.

### Why Bastila stayed narrow

At a Mouth width of about 1.2, 2 slivers less than 0.5 mm across turned over at her left mouth corner (`lips turned`). On the base head they lie within 2.3 mm of the corner, which is 23.0 and 23.5 mm from the middle. There the width move is meant to be an even stretch. The three passes of smoothing and the mouth's hidden lining, which follows the nearest skin, left it uneven by about 0.02 mm per unit. Her corner triangles are thin enough for that to turn them. `lips field` prints a slider's move at given vertices.

### The Mouth width repair (`lips cornerfit`)

Each vertex within 4 mm of a corner of the base head takes the even stretch (an affine move) fitted over its neighbours, weighted as a Gaussian of 2.5 mm (`CORNERFIT_LOCAL=2.5`, blended back to the old move from 4 to 6 mm). Only unevenness finer than a few mm goes, and the corner's tip still moves as one piece. Only Mouth width's move changed.
- Bastila turns no triangle at any Mouth width from -3 to 6. Before, she turned 2 to 4 from 1.2 on.
- Over all 57 heads (`lips sweep`, the other lip sliders at 0, every triangle counted), turned triangles at a width of 6 fall from 223 on 49 heads to 27 on 11 heads, and at 4 from 24 on 11 heads to 4 on 3 heads. The ones left are in the mouth's hidden lining or the slit along the line between the lips. No preset reaches them.
- Tried and dropped:
  - One even stretch over a whole 3 to 6 mm patch. It changes the corner's shape too much, and solving the width alone cannot win the front outline back on 44 heads.
  - Evening only the hidden lining. It is much worse, because the lining then tears against its own deeper neighbours.
  - Fits over 1 to 2 mm, or a 6 to 9 mm patch. These left Jolee turning 1 to 3 slit triangles at his preset (width 6, lower lip height 5.58). His preset sits on a knife edge: even with the old set, setting any one of four of his sliders to 0 turns triangles. The 2.5 mm fit in a 4 to 6 mm patch is the setting that leaves both him and Bastila clean.

### Lower lip ends (11th lip slider)

From 45% of the way to the corner outward, the lower border rises 1 mm per unit toward the line, so the lip thins into its corners. Range -1 to 1. It now fades out over the last 4 mm before each corner (`ENDS_TIP`), and it is gone 1 mm short of the corner. In round 4 step 4 its ends turned triangles on 40 heads. Near the corner, old_w_f's triangles are about 0.25 mm across, and a difference of 0.02 mm per unit between neighbours folded them against each other. Limiting how steeply it rises from the line did nothing. With the fade, it is clean on every target head from -1 to 1. It turns triangles only at -2 on pfhb04 and at 1.5 on mod_kyle_katarn, which is not a lip target.

At Bastila's new width, the outlines ask for it. Solved on her alone at the old width, the guard refused it on all heads (step 4). At 52 mm, it takes her front outline from 0.692 (the width alone) to 0.599 mm.

### The solve

All 11 lip sliders, from the presets of a first 11-slider solve, every triangle counted (`LIPS_STRICT=1`). The guard compared against today's default outlines (`LIPS_BASE`, written by `lips gaps`) with the tolerance on (`LIPS_TOLERANCE=1`). mod_kyle_katarn and mod_kenobi keep their presets, with Lower lip ends at 0.
- 50 heads moved. No head turns a triangle anywhere, the slit included (`lips verify`).
- No reading is worse beyond the tolerance.
- The medians over the target heads: middle profile 0.319 to 0.281 mm, 10 mm profile 0.420 to 0.395 mm, front 0.967 to 0.887 mm.
- The heads that read worse than with no lip sliders at all fall from 7 to 5: comm_a_m, mod_exile_canon, n_dorakh, n_hussef and pfhc02.
- Other heads: Carth from 38.5 to 39.5 mm wide (KOTOR 39.5), front outline 1.612 to 1.049 mm. pmhc04 from 52.0 to 53.0 mm (KOTOR 54.0). pfha05 keeps 42.5 mm, which is KOTOR's, and her front outline goes from 0.976 to 0.872 mm.

### Heads that took the tolerance

Each line names the head, the reading, today's value, the new value, and how much worse it is as a share of that reading's pass mark (0.35 mm middle, 0.55 mm 10 mm, 0.90 mm front). Heights are in mm against KOTOR's.

```
('comm_a_f', 'front', 0.565, 0.5665, '0.2% of mark')
('comm_a_f2', 'front', 0.7337, 0.7447, '1.2% of mark')
('comm_a_m', 'middle', 0.3997, 0.4046, '1.4% of mark')
('comm_a_m', '10 mm', 0.6647, 0.6706, '1.1% of mark')
('comm_b_f', '10 mm', 0.7295, 0.7349, '1.0% of mark')
('comm_w_f', 'middle', 0.5164, 0.5225, '1.7% of mark')
('comm_w_f', '10 mm', 0.5461, 0.5485, '0.4% of mark')
('mod_exile_canon', 'front', 0.6805, 0.697, '1.8% of mark')
('mod_improved_bastila', 'middle', 0.2031, 0.2045, '0.4% of mark')
('mod_improved_bastila', '10 mm', 0.4007, 0.4093, '1.6% of mark')
('mod_keanu', 'upper height passes KOTOR', 7.69, 7.54, 7.85, 'by 0.16 mm')
('mod_layne', 'front', 0.7941, 0.7987, '0.5% of mark')
('mod_meetra', '10 mm', 0.3333, 0.3371, '0.7% of mark')
('mod_tcs_bastila', '10 mm', 0.2471, 0.2576, '1.9% of mark')
('n_admoffh', 'middle', 0.2006, 0.2063, '1.6% of mark')
('n_admoffh', '10 mm', 0.5959, 0.6022, '1.1% of mark')
('n_dorakh', 'front', 1.54, 1.5408, '0.1% of mark')
('n_hussef', 'middle', 0.301, 0.3066, '1.6% of mark')
('n_jedimalek', '10 mm', 0.6523, 0.6587, '1.2% of mark')
('n_traskh', '10 mm', 0.5014, 0.5116, '1.8% of mark')
('n_traskh', 'front', 0.9141, 0.9225, '0.9% of mark')
('n_zherronh', '10 mm', 0.2925, 0.2952, '0.5% of mark')
('old_a_m', '10 mm', 0.5968, 0.6009, '0.7% of mark')
('old_b_f', 'middle', 0.2871, 0.2936, '1.8% of mark')
('old_b_f', '10 mm', 0.4362, 0.4417, '1.0% of mark')
('old_w_f', 'middle', 0.5104, 0.5145, '1.2% of mark')
('old_w_f', '10 mm', 0.4779, 0.4862, '1.5% of mark')
('p_bastilah', 'upper height passes KOTOR', 8.82, 8.78, 8.97, 'by 0.15 mm')
('p_bastilah', 'lower height passes KOTOR', 10.75, 10.45, 10.9, 'by 0.15 mm')
('p_carthh', '10 mm', 0.3291, 0.3394, '1.9% of mark')
('p_joleeh', 'middle', 0.4123, 0.4193, '2.0% of mark')
('p_joleeh', '10 mm', 0.6244, 0.6338, '1.7% of mark')
('p_kreiah', 'upper height passes KOTOR', 9.85, 9.9, 9.7, 'by 0.15 mm')
('pfha02', '10 mm', 0.4572, 0.4639, '1.2% of mark')
('pfha06', 'front', 0.8614, 0.8683, '0.8% of mark')
('pfhb04', 'middle', 0.3324, 0.3338, '0.4% of mark')
('pfhc02', 'front', 1.4001, 1.4112, '1.2% of mark')
('pmba01', 'middle', 0.4759, 0.4774, '0.4% of mark')
('pmba01', '10 mm', 0.3181, 0.3229, '0.9% of mark')
('pmha02', 'front', 0.4683, 0.4686, '0.0% of mark')
('pmha04', 'middle', 0.3366, 0.3393, '0.8% of mark')
('pmha05', 'lower height passes KOTOR', 9.0, 9.15, 8.85, 'by 0.15 mm')
('pmhc01', '10 mm', 0.3727, 0.3837, '2.0% of mark')
('pmhc03', '10 mm', 0.3917, 0.4017, '1.8% of mark')
('sith_app', 'front', 0.9633, 0.97, '0.7% of mark')
```

### Pictures

- Bastila before, after and KOTOR, front and three-quarter, hair off on ours (KOTOR's head carries its own hair): `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_width_before_after_kotor.png`
- Three-quarter close-ups after: Carth `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-2JtnLw/screenshot-1795381037228-38.png`, pfha05 `-39.png` in the same folder, Jolee `-40.png`, Bastila in lip shape 3 `-41.png`. All clean. Jolee's thin red line at the right end of his slit is in today's default too (`screenshot-1795381071702-42.png` before, `-43.png` after).

Working files, in this conversation's scratchpad `w/`: `final_set.json`, `page_r2.step6.json`, `presets11.json`, `solve11b.json`, `g_old.json` and `g11.json` (outlines before and after), `report11.py`, `report11.txt` and `verify11.txt`.

## Step 7: David's three paint faults on Bastila (paint repair in viewer 2's default since 22:18)

David accepted the width ("on the lips, width is better"), then zoomed into Bastila's mouth corner. His words: "Paint shape i still find ugly, particularly on the top lip. The paint stops before the end, top lip is still not tall enough, and idk, the curve themselves are just not as sexy in ours than in kotor." Each fault was settled the way Bastila's bow was: our paint on our shape, KOTOR's own skin on our shape (the viewer's Skin "KOTOR's" button), and KOTOR's own head, from one camera at his zoom (`closeUp(0.2, 50)` for the corner, `closeUp(0.22, 0)` for the front).

**1. The paint stopped before the end of the slit.** The width fold was not the cause. The painted corners are tied to points on the mesh, so they follow the shape. They reach the slit's end, or past it, at Bastila's values both before and after the fold (`lips paintcorner`), and her old values show the same fault. KOTOR's skin on our shape runs to the point, so the shape carries it. There were two causes in the paint.
- The shader doubled the border's blend over the outer 45% of each side while the band between the borders narrowed to a point. The cover on the slit fell to 0.89 at 90% of the way to the corner, 0.69 at 95% and 0.43 at the corner.
- Pointed corners, fitted in step 3, pulled the painted lower border inside the shape's lip near the corner, so the lip showed bare as a pale wedge. pmhc04, at 4.0, showed it worst. The fit could not see this, because it compares the lower border as a shape scaled by its own depth, not where it sits. The new Lower lip ends slider now points the lip in the shape itself.

**2. The top lip was not tall enough.** Neither the border's height nor the shape is short. Measured from the same line, our painted upper border on Bastila sits 8.50 mm above the line in the middle, against KOTOR's 8.70 mm, and our bow's peaks are higher than KOTOR's. Down the middle of the front pictures, both lips' colour starts at the same row. The cause was colour. The shader faded the lip colour to 50% over the top 40% of the upper lip. Just under the border, ours read at lightness 77 and redness 12, against KOTOR's 65 and 22, so the top 1.5 mm of the upper lip looked like skin. (The first reading, 7.31 against 8.70 mm, was taken from the paint's own opening curve, not the line, and was wrong.)

**3. The curves.** With KOTOR's skin on our shape, the curves read right, so what is left is paint. Our border was a 1.2 mm blur where KOTOR's is crisp, and KOTOR has a pale rim above the upper border. Still open: KOTOR's painted-in shading. Its upper lip goes from lighter at the border to darker at the slit, its lower lip has a bright highlight band, and a wet red band lies just under the slit. Ours is an even wash.

**The repair** (shader `lips.wgsl`, for every head):
- the border's blend keeps its width to the corners;
- a band of lip colour runs along the opening to each corner's point, over the outer 30% of each side;
- the light rim fades over the outer 20% of each side, and is a fifth as strong on the lower lip;
- the upper lip's colour fades 15% at its border, as the lower lip's does, not 50%.

Recipes: Pointed corners at 0 on the 10 heads that had it. Bastila only: Border softness 1.2 to 0.6 mm, Light rim 2 to 7, Lower lip light 14 to 16.

Pictures, four columns each (before, after, KOTOR's skin on our shape, KOTOR's head):
- corner `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_corner_repair.png`
- front `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_front_repair.png`

pmhc04 after, with no wedge: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-2JtnLw/screenshot-1795382273759-64.png`.

The module is at g81. To undo, copy the four files in `$TMPDIR/kjk-lips-round5-paint-backup-2026-11-22/` back (the module's two files to `hq/wasm/head_paint_gpu/`, `gpu_version.js` to `hq/paint/`, `recipes.json` to `likeness-fit-data/paint/live/`) and set `GPU_MODULE` to g82.

New tools: `lips paintcorner` (the painted corners against the slit's end, the cover along the slit, the painted heights), `lips upperfit` (fits Upper lip size to KOTOR's painted upper border's height above its line, with nothing lined up first; `LIPS_UPPER_PROFILE=1` prints both profiles). `upperfit` was not used: on Bastila the gap was colour, not height. Its per-head results are in the scratchpad (`w/upperfit.txt`) and show gaps of 1 to 4.6 mm on some heads, which need pictures before anyone trusts them.

The lip tools now stop when a list of lip values does not match the lip sliders' count. `LIPS_PAD=1` pads a shorter list on purpose. This guards against what happened to the nose-to-brow conversation after the 21:57 fold.

## Step 8: the lips' painted-in shading (in viewer 2's default since 22:25)

The open half of David's third fault. KOTOR's skin on our shape, read down the middle of the front picture, shows two things on the lower lip that ours lacked. Just under the slit there is a wet band about 1.7 mm tall, darker and very red (lightness 39 to 54, redness 33 to 43, against our 55 to 63 and 24). Below it, about 4 mm under the slit, there is a nearly white highlight (lightness 88 to 94, redness 6 to 10, against our peak of 74 to 81). The viewer's own gloss could not make that highlight, because it mostly feeds the viewer's lighting, while KOTOR's is painted into the texture.

Two new lip paint controls (`head_paint/src/lips.rs`, shader `lips.wgsl`, uniform slots 11.z and 11.w), both 0 by default, so every other head paints exactly as before:
- "Wet inner lip" (`wet_band`, 0 to 30): a band about 2 mm tall starting 1 mm under the line, darker (0.8 L* per unit), redder and yellower, fading toward the corners.
- "Painted lower lip light" (`painted_light`, 0 to 30 L*): a soft, nearly white glow about 4 mm under the line, brightest in the middle, and a third as much along the top of the upper lip, most under the Cupid's bow.

Bastila: Wet inner lip 20, Painted lower lip light 25, Lip redness 0.231 to 0.35, Lip lines 3 to 1.5.

Judging, with two blind Fable judges per round, each seeing A and B against KOTOR's skin on our shape and KOTOR's head:
- Round 1: both scored the shading 6 out of 10, against 4 for the 22:18 repair.
- Round 2: both scored the darker upper lip (Lip darkness 14.1, Darker upper lip 4) 6 out of 10, against 5 for a lighter trial (Lip darkness 8, Darker upper lip 0). The darker one was kept.
- Left for David: the lower lip's highlight is too smooth and even, where KOTOR's is broken up; the light along the top edge of the upper lip is faint; the fine lip lines read as painted streaks; and the corners end in a hard dark point where KOTOR's fade.

Pictures:
- front `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_front_shading.png`
- corner `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_corner_shading.png`
- three-quarter `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_threequarter_shading.png`

The module is at g82. To undo, copy the four files in `$TMPDIR/kjk-lips-round5-shading-backup-2026-11-22/` back and set `GPU_MODULE` to g83.

Next: fit Wet inner lip and Painted lower lip light on every head from KOTOR's skin on our shape, which is the same middle-column reading used here. Do it only after David has seen Bastila.

The lip tools now read every feature's slider and page files from viewer 2's own `sliders.js` (`feature_files`). They had named the nose's r3_nostril pair after viewer 2 moved to r4_root at 22:23. All results before 22:23 used the files viewer 2 used at that time.

## Step 9: David's three faults again (in viewer 2's default since 22:49)

At 22:25 David said all three faults were still there: "The upper lip still doesn't look tall enough, the cupid bow still look way too narrow, and our paint still does not tapper/point enough at the edge i'd say." Steps 7 and 8 had answered two of them with numbers from the paint's own curves, and those numbers could not see what he sees.

**The reading that sees it.** Each front picture at his zoom (`closeUp(0.22, 0)`, all shots in one window) is read per column: where the lip colour starts (redness past a threshold), the darkest row (the line between the lips), and where the colour ends (`w/readlips.py` in the scratchpad; `LIPS_TOP=5` for crops with the mouth near the top). Mouths are compared as shares of their width, or in mm with ours at 52.0 mm and KOTOR's at 53.5 mm. `w/overlay2.py` draws KOTOR's own head's outline on our picture, scaled to the slit's tips. KOTOR's skin on our shape is not exactly lined up with our shape (its painted line and right corner sit off our slit), so it shows the look but is not a millimetre target.

| On Bastila | Live at 22:25 | Repaired | KOTOR's head |
|---|---|---|---|
| Upper lip height, middle | 6.0 mm | 9.1 mm | 9.5 mm |
| Upper lip height, at the peaks | 7.5 mm | 10.7 mm | 10.0 mm |
| Bow peaks apart | 15.2 mm (29%) | 18.8 mm (36%) | 18.4 mm (34%) |
| Upper / lower lip at 75% out | 7.4 / 8.8 mm | 7.0 / 7.1 mm | 5.2 / 6.3 mm |

**1. Height.** The paint-curve reading of step 7 (8.50 against 8.70 mm, measured from the shape's line) was wrong as a reading of what is seen. A person reads the lip from where its colour starts down to the dark band between the lips, and the old bow's dip cut into the middle. Fix: Upper lip size 1.2 to 3.6 mm.

**2. Bow.** Raising Cupid's bow width from 5.7 to its top of 8 moved the visible peaks 0 mm. The visible peaks come from the paint's base border (the median of KOTOR's bakes), which has its own bump about 6 mm from the middle. The bow control's wide peaks rise on top of it, and its dip lowers the middle by up to 0.76 of its height. New control "Cupid's bow peaks" (`bow_peaks`). When set, it replaces the base border over the middle 60% of each side: the border is held at the middle's height out to the peaks, then falls smoothly to its own height at 60%. The peaks rise by Cupid's bow at the chosen share, and the middle dips half as much. The old bow and its width are then unused. Bastila: 0.32, bow 0.7.

**3. Taper.** Pointed corners, set to 0 at 22:18, never made a taper. It pinched both borders onto the slit from 85% of the way out, so the lip ended in a blunt pinched end with the shape's lip bare beside it. New controls "Upper lip taper" and "Lower lip taper" (`taper_up`, `taper_lo`). From the chosen share of the way to each corner, the lip's painted height above (below) the opening is held under a straight line to 0 at the corner. A lip already thinner keeps its own height. Bastila: 0.38 and 0.15, Pointed corners 0. Starting the tapers earlier (0.3 and 0.1) matched KOTOR's corners more closely but made hard corners at the bow's peaks. Both lips stay about 1 mm fuller than KOTOR's at 75% out.

All three controls are 0 by default, so every other head paints as before. Bastila's other recipe values are as at 22:25, with Lower lip size back at 4.56.

Pictures, four columns each (live at 22:25, repaired, KOTOR's skin on our shape, KOTOR's head):
- front `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_three_faults_front.png`
- corner `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/bastila_three_faults_corner.png`

The module is at g83. To undo, copy the four files in `$TMPDIR/kjk-lips-round5-faults-backup-2026-11-22/` back and set `GPU_MODULE` to g84.

**The stack's stale page.** After the nose moved to r4_root at 22:23, the browser kept serving this stack's 17:58 page, which still loaded r3_nostril. It was always the slider-built head, never the fit head. The stack's `served/viewer2/index.html` now has new cache tags, and a fresh page address loads r4_root. Every picture in this step was taken after that. Each shot first checks `headViewer2.state.shape == "sliders"` and that the r4_root files loaded.

**Next.** Fit the three new controls, and the shading of step 8, on every other head from the same picture reading against KOTOR's own head, after David has seen Bastila.

## Step 10: fitting the three new controls on every head (not folded)

David approved Bastila's repair at 22:49 and said: "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike". So the mouth's shape is signed off, and the standing target for the paint is KOTOR's skin on our own shape, not KOTOR's own head.

**The fit (`lips bakefit`).** It reads KOTOR's painted borders on our own live head, with KOTOR's texture baked into our layout. That texture is the viewer's "KOTOR's" skin, `tex/v2/<head>_ours.jpg` in the viewer's data folder. Our mesh is laid out from `hq/paint/live/layout` (`tris.u32`, `vmap.u32`, `uv.f64`, in the texture's own orientation; flipped, it reads almost nothing). Our painted borders are compared as heights above or below the line in mm. The three controls set the border's shape, so each lip's gap is scored with its mean taken out, and that mean is reported as the border's height. A head only takes values that lower its own gap. Results: scratchpad `w/bakefit.txt` and `w/fit_bake.json`.

**Why it was not folded.** `LIPS_BAKE_PROFILE=1` prints both lips across the mouth, and it shows that the reading of KOTOR's skin is not yet sound:
- The lower border is misread in the middle. On Bastila it reads 6.75 mm under the line in the middle against 11.5 mm at 10 mm out: the redness reading stops at KOTOR's bright highlight and wet band instead of the lip's lower border.
- Near the corners the upper border reads nonsense (13 and 19 mm at 22 mm out).
- Several heads show shape gaps of 3 to 11 mm (comm_b_f, p_carthh, old_a_m, n_zezkaiellh) that the pictures do not show.
- On Bastila, whom David had just approved, the fit would move the peaks to 0.5 and drop the upper taper to 0.2.

**One finding that may be real.** Where the reading is clean, Bastila's painted upper border sits about 3 mm above KOTOR's skin's painted border: 11.0 against 7.9 mm in the middle, and 12.0 against 9.5 mm at 10 mm out. In the four-column sheet, our repaired upper lip does look taller than the KOTOR's-skin column. Step 9 matched it to KOTOR's own head, which reads 9.5 mm from colour to slit, and David approved that. So the two targets disagree on the upper lip's height, and choosing between them is for David.

**Next.**
1. Make the border reading of KOTOR's skin on our shape sound before fitting from it. The lower border needs a criterion that is not fooled by the highlight and the wet band, for example the outermost row where the lip colour gives way to skin, read from below. Columns past 85% of the half width should be left out. Check it with `LIPS_BAKE_PROFILE` on Bastila, pfha05, Carth and pmhc04, and draw the read borders on the pictures before trusting a number.
2. Then fit bow peaks and the two tapers, with the height reported apart, and fold under decision 72. Show the four columns on two or three heads other than Bastila.
3. Then the parked paint faults, one at a time, at David's zoom: the lower lip's highlight is too smooth, the light along the upper lip's top edge is faint, the lip lines look painted on, the corners end in a hard dark point, and the lips are about 1 mm fuller than KOTOR's near the corners.

## Step 11: the three new controls fitted to KOTOR's own head (round 6, in viewer 2's default since 23:31)

This step was done by the lips round 6 conversation, from this note. Its scratchpad is `/private/tmp/claude-501/-Users-david-perso-kjk/1d8ddcc4-df31-4c26-b01e-3378d0995dfb/scratchpad`, written `S` below.

**The target.** David settled it at about 23:05: "kotor own head is the best by far so far". So KOTOR's own head is the target the paint aims at, and what David judges against. KOTOR's skin baked onto our shape is a diagnostic, not a target. Its one job is to tell whether a fault is in the paint or in the shape. If a fault goes away when KOTOR's texture is laid on our mesh, the fault is in our paint. If it stays, it is in our shape. Nothing is fitted to the bake. Bastila stays as approved at 22:49, with her upper lip matched to KOTOR's 9.5 mm from colour to slit.

**What was wrong with `bakefit`.** Two faults, beside the bake not being the target.
- It built every head with its lip sliders at 0. The page file keeps a head's values under `solved.full.counts.11.values`, while `bakefit` and `upperfit` read only `values` and quietly used zeros when that was missing. The 3 to 11 mm shape gaps of step 10 come at least partly from this. The lip tools now read the page through `page_presets`, which stops on a head without values.
- The painted lower border was read walking down from the line (`border_body`). It stops at KOTOR's bright highlight, which is about as un-red as skin. This happens on KOTOR's own head too, not only on the bake. On Bastila it stopped 6 mm under the line in the middle, where her lip ends 13 mm under it.

**The new lower reading (`border_below`).** It walks up from the skin 20 mm under the line. That start is well past the fold above the chin, which on full lower lips such as Bastila's lies inside the lip. The skin's redness is the median over the walk's first 3 mm. The lip's redness is the 90th percentile between there and 1 mm under the line. The border is the first place, coming up, where the redness passes half way from the skin's to the lip's and stays past it for 1 mm. The highlight and the wet band lie above that place, so they cannot stop the walk.

**Checking it on pictures (`lips ownlook`).** The command draws KOTOR's own head from the front at the mouth, with its own texture and no light, at 0.1 mm a pixel. The readings are drawn on it: the upper border in green, the new lower one in magenta, the old lower one in red, the shape's lower border in blue and the line in yellow. The four heads of the brief are at `S/look/ownlook_four.png`, and all 55 target heads are in `S/look/sheet_0.png` to `sheet_4.png`.
- On Bastila, pfha05 and pmhc04, the new reading sits on the lip's lower border.
- On Carth it sits about 2 mm low, in a reddish shadow KOTOR paints under male lower lips, but it follows the lip's shape. The fit compares shapes with the mean taken out, so that offset does not matter.
- Over the 55 heads, the lower reading is right on 27 (`OWN_LOWER_READ`). On the others it stops inside the lip (mod_jaesa, mod_keanu, mod_meetra, n_dodonnah), in a beard, the teeth or an open mouth (p_joleeh, n_hussef, n_dorakh, old_b_m, p_kreiah), or under the lip (comm_b_f, old_w_f, pmha05).
- The upper reading is right on most heads. It misreads seven (`OWN_UPPER_MISREAD`): comm_a_m, comm_b_f, mod_hp_pfhb02, mod_jaesa, mod_meetra, old_b_m and pmba01. Heads in `UNTRUSTED_UPPER` stay out as before.
- The corners are left out. Only the middle 85% of each side is read.

**The fit (`lips ownfit`).** It reads KOTOR's own head through the prep folder of `prep_painted.py` (`S_old/painted`, the previous conversation's scratchpad). Both borders are compared as heights on the face, at the same share of each side's half width. That way a mouth narrower than KOTOR's is not asked for KOTOR's millimetres across. Heights off the line would hide the Cupid's bow, because KOTOR's line dips about 1 mm in the middle on many heads. Each lip is scored on its shape, with the mean taken out. The rules:
- A head only takes values that lower its own gap.
- A lip takes new values only for a gain of at least 0.05 mm, the reading's noise. Without this rule, 10 more heads took a new bow for gains of 0.03 mm.
- The border's mean height off the line may not move further from KOTOR's by more than 0.25 mm.
- A lip read in fewer than 20 columns keeps its values, and `LIPS_KEEP=p_bastilah` keeps Bastila as approved.
- The paint values now come from the live recipes (`likeness-fit-data/paint/live/recipes.json`), which viewer 2 paints with. The old default, `paint/lips/fit.json`, had no Cupid's bow peaks and still had Bastila's old Upper lip size of 1.2 mm. The five controls added tonight take their own default where a head's recipe leaves them out, as the viewer does. Any other missing value stops the run.

On Bastila, the reading agrees in direction with the picture readings of step 9. Her approved upper border has a deeper Cupid's bow than KOTOR's border shape, and both lips are fuller near the corners. She was kept as approved.

**A fault the pictures found, and the repair.** On Carth and pmha04, Lower lip taper made a hard angle where the taper starts, at 55 to 60% of the way out. Carth's lower lip got a six-sided outline. The taper held the lip under a straight line with a hard minimum. The repair smooths the held height over 1 mm each way, three times, from 0.75 mm inside the taper's start to the corner. The smoothing only ever lowers the height, so it never makes a lip fuller. A first try used a curved taper and smoothed from 2 mm inside the start. It softened Bastila's Cupid's bow peaks and made her lip ends fuller, so it was dropped. With the repair, Bastila's picture differs from the approved one by a mean of 0.06 out of 255 per pixel.

**Results.** 29 of the 55 target heads took new values: comm_w_f, comm_w_m, mod_exile_canon, mod_hp_pfha01, mod_improved_bastila, mod_layne, mod_narve_canderous, n_admoffh, n_daraalah, n_dodonnah, n_jedimalek, n_terenaadareh, n_zherronh, old_a_f, old_a_m, old_w_m, p_carthh, p_handmaidenbb, p_joleeh, pfha02, pfha05, pfha06, pfhb04, pmha02, pmha04, pmha05, pmhc01, pmhc04 and sith_app. Their values and gaps are in `S/w/own_all.txt` and `S/w/own_all.rows.json`.

**Heads that took the tolerance**, by decision 72. No head's border shape gets worse, except by under 0.0001 mm on the lower lip of mod_exile_canon, pfha02 and pmha02. These borders' heights off the line move further from KOTOR's, all within 0.25 mm:
- comm_w_m: the lower border's height off the line moves 0.18 mm further from KOTOR's (-0.94 to -1.11 mm).
- mod_exile_canon: the upper border's height off the line moves 0.10 mm further from KOTOR's (+0.00 to -0.10 mm).
- mod_hp_pfha01: the upper border's height off the line moves 0.07 mm further from KOTOR's (+0.45 to +0.52 mm).
- mod_improved_bastila: the lower border's height off the line moves 0.20 mm further from KOTOR's (-0.51 to -0.71 mm).
- mod_layne: the upper border's height off the line moves 0.23 mm further from KOTOR's (-0.32 to -0.54 mm).
- mod_narve_canderous: the upper border's height off the line moves 0.03 mm further from KOTOR's (+0.16 to -0.18 mm).
- mod_narve_canderous: the lower border's height off the line moves 0.16 mm further from KOTOR's (-0.81 to -0.97 mm).
- n_admoffh: the lower border's height off the line moves 0.23 mm further from KOTOR's (-0.83 to -1.06 mm).
- n_terenaadareh: the lower border's height off the line moves 0.18 mm further from KOTOR's (-0.75 to -0.93 mm).
- n_zherronh: the upper border's height off the line moves 0.23 mm further from KOTOR's (-1.54 to -1.77 mm).
- n_zherronh: the lower border's height off the line moves 0.24 mm further from KOTOR's (-1.33 to -1.57 mm).
- old_w_m: the upper border's height off the line moves 0.24 mm further from KOTOR's (+0.42 to +0.65 mm).
- p_handmaidenbb: the lower border's height off the line moves 0.12 mm further from KOTOR's (-0.21 to -0.33 mm).
- p_joleeh: the upper border's height off the line moves 0.24 mm further from KOTOR's (-1.75 to -1.99 mm).
- pfha06: the lower border's height off the line moves 0.23 mm further from KOTOR's (-0.11 to -0.33 mm).
- pfhb04: the lower border's height off the line moves 0.18 mm further from KOTOR's (-0.31 to -0.49 mm).
- pmha04: the upper border's height off the line moves 0.04 mm further from KOTOR's (+0.50 to +0.54 mm).
- pmha04: the lower border's height off the line moves 0.17 mm further from KOTOR's (-3.55 to -3.72 mm).
- pmha05: the upper border's height off the line moves 0.24 mm further from KOTOR's (-0.48 to -0.73 mm).
- pmhc04: the lower border's height off the line moves 0.16 mm further from KOTOR's (+0.61 to -0.77 mm).

**What the pictures show.** The change is small at David's zoom. pfha02 barely changes. Carth's lower lip now runs to its corners in a softer taper. pmha04's Cupid's bow has clearer peaks and his lower lip tapers a little. Our lips still differ from KOTOR's mostly in paint, not in these borders. On pfha02, KOTOR's upper border has a sharp dip in the middle that ours does not show. On Carth, our lower lip is thicker and has a hard dark outline where KOTOR's fades. The width point the HQ raised did not show: nothing looks oversized, because the fit compares shares of the width.

Pictures, four columns each (before, after, KOTOR's skin on our shape, KOTOR's head), at `closeUp(0.22, 0)`, hair off, viewer 2's light, rows pfha02, Carth, pmha04 and Bastila: `/private/tmp/claude-501/-Users-david-perso-kjk/1d8ddcc4-df31-4c26-b01e-3378d0995dfb/scratchpad/lips_fit_three_heads.png`. Each shot first checked that the head was slider-built with the live paint and the hair off. The stack's 14 slider and page files were checked byte for byte against viewer 2's shared ones.

**Folded at 23:31.** The shared module was rebuilt from this branch, whose paint crates differ from `character-customisation` only in the three lip files. GPU_MODULE went from g83 to g84. The shared recipes took the new values on the 29 heads above and on no other key. Port 8765 loads g84, and Carth there matches the stack's after picture. The change is logged in `$TMPDIR/kjk-slider-kit-shared-changes.md`. To undo, copy the four files in `$TMPDIR/kjk-lips-round6-fit-backup-2026-11-22/` back (a second copy is in `S/fit-backup/`) and set GPU_MODULE to g85.

**Next.** The parked paint faults, one at a time, at David's zoom and against KOTOR's own head:
1. Our lower lip's highlight is too smooth where KOTOR's is broken up.
2. The light along the top edge of the upper lip is too faint.
3. The fine vertical lip lines read as painted streaks.
4. The mouth corners end in a hard dark point where KOTOR's fade.
5. Bastila's lips are about 1 mm fuller than KOTOR's near the corners. The smoothed taper may now let her tapers start earlier without hard corners at the bow's peaks, but that changes an approved head, so it needs David.

Commands:
```
B=./target-lips/release/sliders; D=~/.claude/tools/likeness-fit/hq/parallel/lips/data; P=<old scratchpad>/painted
$B lips ownlook $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $P <out dir> <head>...      # LIPS_LOOK_PROFILE=0,10 prints columns
python3 -I S/fit_from_recipes.py ~/.claude/tools/likeness-fit-data/paint/live/recipes.json crates/character_customisation/head/head_paint/src/lips.rs S/w/fit_live.json
LIPS_KEEP=p_bastilah $B lips ownfit $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $P S/w/fit_live.json S/w/own_all.json   # LIPS_OWN_PROFILE=1
python3 -I S/recipes_from_own.py <recipes before> S/w/own_all.rows.json <recipes after>
```

## Step 12: the lips' surface, first fault (round 6, on the stack only, not folded)

At about 23:40 David looked at step 11's sheet and said: "lol they're so bad the lips". He meant how our painted lips look next to KOTOR's at his zoom, not the fit. The HQ read the sheet this way, and asked for the surface to be worked one fault at a time on Bastila and Carth:
1. Our lips are an even, glossy wash. KOTOR's are broken up by fine vertical creases that catch the light one by one, by patches of colour, and by a highlight that breaks off rather than running on.
2. Ours read fuller and rounder than KOTOR's, which may be our smooth shading rather than the shape.
3. Carth's lip reads as a sticker. Our beard stops in a clean band round the mouth, where KOTOR's runs up to and over the lip's border.
4. Our corners end in an even dark point, where KOTOR's are darker, warmer and fade.

**A finding.** The lip paint has had five folds today, and its borders are now close to KOTOR's. Its look is still far off. So the distance left is in the lips' surface treatment, not in anything about their outline.

**The measure (`S/breakup.py`).** It reads the lip in a front close-up as the pixels redder than the skin around them. It reports four numbers. The spread of the fine lightness, which is L* minus its blur over 8 px. The same for redness, a*. The mean lightness change across x, which is the vertical detail, the creases. The mean lightness change across y. Before this step, at David's zoom:

| Lip | Fine L* spread | Vertical detail |
|---|---|---|
| Bastila, ours | 2.00 | 2.20 |
| Bastila, KOTOR's head | 3.77 | 3.04 |
| Carth, ours | 4.80 | 2.56 |
| Carth, KOTOR's head | 5.09 | 4.30 |
| pfha02, ours | 2.80 | 2.26 |
| pfha02, KOTOR's head | 3.84 | 5.81 |
| pmha04, ours | 4.05 | 1.99 |
| pmha04, KOTOR's head | 3.59 | 4.05 |

On every head KOTOR's lips carry about twice our vertical detail.

**Two new lip paint controls**, both 0 by default so every head paints as before (`head_paint/src/lips.rs`, shader `lips.wgsl`, uniform slots 10.z and 10.w, which were unused):
- **Lip creases** (`creases`, 0 to 20 L*). Soft vertical grooves about 1.1 mm apart, a third of them left out, each with a lighter ridge beside it and its own length, strength and lean. They fan out a little toward the border and are 40% as deep on the upper lip. They also cut the lips' light into streaks. Where a crease or a soft patch about 1.3 mm across lies, the painted lower lip light, the bright part of the lips' roll and the gloss are dimmed, by up to 85%.
- **Lip mottling** (`mottle`, 0 to 10 L*). Soft patches about 1.5 mm and 0.6 mm across. Each patch is a little lighter or darker, and redder or paler by as much.

A first try had the grooves 0.7 mm apart, sharp, and as deep on the upper lip. It looked combed, and its vertical detail was 8.9, against KOTOR's 3.0 to 4.3. That is why the creases are now wider apart and softer.

**Trial, on the stack only.** Bastila and Carth each have Lip creases 8 and Lip mottling 4, in the stack's recipes. The stack's module is at g84-lips6d. The results:

| Lip | Fine L* spread | Vertical detail |
|---|---|---|
| Bastila, trial | 2.92 | 4.64 |
| Bastila, KOTOR's head | 3.77 | 3.04 |
| Carth, trial | 5.05 | 4.50 |
| Carth, KOTOR's head | 5.09 | 4.30 |

In the pictures, Bastila's lower lip highlight is now broken into streaks, as KOTOR's is, rather than one smooth glow. Carth's lip has creases. Neither fixes the rounder, fuller look or Carth's beard margin, which are the next faults.

Pictures, four columns (before, after, KOTOR's skin on our shape, KOTOR's head), at `closeUp(0.22, 0)`, hair off: `/private/tmp/claude-501/-Users-david-perso-kjk/1d8ddcc4-df31-4c26-b01e-3378d0995dfb/scratchpad/lips_surface_trial1.png`. Live on the stack: http://127.0.0.1:8773/viewer2/index.html?head=p_bastilah&hair=none

**Next**, after David has looked: fit the two controls' strength per head to KOTOR's own head with the break-up measure, then fold. Then fault 3, Carth's beard margin, then faults 2 and 4.

## Step 13: Lip creases and Lip mottling fitted (in viewer 2's default since 00:22 on 2026-11-23), and Carth's beard margin found

David approved the direction of step 12: "i mean the lips ARE better". He named the next fault on Carth: "carth lower lips omfg the shape of the paint is atrocious".

**The fit.** It is run in the page itself (`hq/parallel/lips/served/viewer2/lab/lipfit.js`, with `?keep=1`, an option of the stack's own `index.html` that makes the canvas keep its pixels). For each of the 55 target heads, the script does this at `closeUp(0.22, 0)`:
- It sets Lip creases to 0, 3, 6, 9 and 12, with Lip mottling at half of each.
- It waits for the paint and reads the canvas with step 12's measure.
- It reads KOTOR's own head in the same window.

The value taken is the one whose fine vertical detail comes closest to KOTOR's. The rules:
- A head takes creases only for a gain of at least 0.1, the reading's noise.
- A head is left out when either lip covers fewer than 30,000 pixels, because there the lip is not what is read. Those heads are comm_a_f2, n_mastkavarh, n_zezkaiellh, old_b_m, p_baodurh and p_kreiah.
- The values are capped at 8. At 12, pmba01 and pfhb04 looked combed.
- Narve (mod_narve_canderous) and pmba01 stay at 0. The pictures show that their KOTOR readings, 6.4 and 10.2, come from stubble and a moustache, not from lip creases. Narve's KOTOR lip is nearly smooth.

Results: 21 heads take creases. Bastila's value is now 4.05, which brings her down from the trial's overshoot. The other 20 are mod_hp_pfha01, mod_hp_pfhb02, mod_improved_bastila, mod_tcs_bastila, n_admoffh, n_dodonnah, n_zherronh, old_a_f, old_a_m, p_carthh (7.8), pfha02, pfha05, pfhb04, pfhc02, pmha01, pmha02, pmha04, pmha05, pmha06 and sith_app. Many of KOTOR's commoners have smoother lips than ours even at 0, and they keep 0.

Decision 72: every head that moved lowers its own gap in vertical detail. No border, shape or slider moves. The measure has no proven pass mark yet, so the tolerance cannot be put as a share of one. The heads whose fine lightness spread moves further from KOTOR's are n_zherronh (1.75 to 1.85 against 1.73), pmha04 (2.51 to 2.66 at 8 against 2.58) and pmha06 (2.66 to 2.77 against 2.45).

**Folded at 00:22.** The module went from g84 to g85, and only `lips_creases` and `lips_mottle` changed in the recipes, on the 21 heads. The fold is logged in the shared changes file. To undo it, copy the four files in `$TMPDIR/kjk-lips-round6-surface-backup-2026-11-23/` back (a second copy is in `S/surface-backup/`) and set GPU_MODULE to g86. Port 8765 loads g85 with Bastila at 4.05.

**Carth's lower lip, separated into its two parts.**
1. *The painted lip's size.* `lips lipmargin` prints where the beard's grid stops (the head's own lip borders, `LipHead`) against the painted borders (`LipShape`). On Carth the paint runs past the shape's lip by 3.8 to 4.3 mm on the lower lip over the middle 40%, and by 2.2 to 3.3 mm on the upper. The cause is his Lower lip size of 4.1 mm and Upper lip size of 2.9 mm. Set both to 0 in the viewer, his lower lip becomes much thinner and closer to KOTOR's thin lip. In step 11, KOTOR's own Carth read his lower border 1.9 mm shallower than ours, and that reading sits about 2 mm low on him, in the reddish shadow under his lip. So the paint's lower lip is about 3.5 to 4 mm too deep on Carth. Bastila (4.8 mm in the middle) and pmba01 (5.2 mm) have the same overreach.
2. *The bare ring.* It is drawn by the beard, not the lips. With the lip layer switched off, Carth's beard still leaves bare wedges beside both corners and a pale band under the lower lip. In `head_paint/src/facial_hair.rs`, the soul patch region fades to 0 between 4.5 mm and 1 mm under `lower_y`, the height of the lower lip's border in the middle. The chin region does the same between 6 mm and 1 mm under it. So no stubble grows in a band under the whole lower lip, and the band widens toward the corners, where the border rises. Beside the corners, the moustache stops at the nasolabial fold, which reaches the corner only at 3 mm past it, and the jaw region starts outside the corner, which leaves the wedges. KOTOR's stubble runs up to and over the lip's border. The HQ's guess holds in part: the bare band reads as more lip.

The beard's regions are shared by every bearded head and belong to the facial hair work, so the change there is waiting on the HQ. A repair would fade the soul patch and the chin by the distance to the lip's own border (`lips_mm`, 0 to 1 mm) instead of by height under `lower_y`, and would let the moustache and chin reach the corners.

Pictures of Carth: as he is, with lip sizes at 0, and with the lip layer off: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-XP9pc3/screenshot-1795389879114-63.png`, `-64.png` and `screenshot-1795389879115-65.png`.

## Step 14: the lip sizes refitted, and the beard grown to the lip (in viewer 2's default since 00:30 and 00:34 on 2026-11-23)

**What the step 13 fold rests on.** The fold of Lip creases and Lip mottling at 00:22 rests on pictures, not on a proven pass mark. The break-up measure has not been through the four checks. Its wobble against KOTOR's own subdivided copy has not been measured, so it has no mark. The values were taken where the measure came closest to KOTOR's own head. The cap at 8, and leaving Narve and pmba01 out, came from looking at the pictures. Three heads read slightly further from KOTOR on fine lightness after the fold, and without a mark that cannot be called within or past the tolerance. Proving the measure is open work.

**The lip sizes (00:30).** `lips ownfit` with `LIPS_FIT_SIZE=1` fits Upper lip size and Lower lip size, with the shape controls left as they are. Each lip's size is set so that its border's mean height off the line comes as close as it can to KOTOR's own painted border, read as in step 11. There are three rules:
- A lip takes a new size only when that brings it at least 0.25 mm closer.
- A lip may not take a size that makes its border's shape gap worse by more than 0.02 mm. The paint has no proven mark here either, so 0.02 mm stands for 2% of a 1 mm mark.
- Bastila is kept as approved.

The second rule was added after a first, unconstrained run. That run brought the heights within 0.05 mm of KOTOR's on 38 heads, but made the border's shape worse on 26 of them, by 0.01 to 0.41 mm. The size control moves the border's middle more than its ends, so a big size change bends the border. Refitting the bow and tapers afterwards did not win the shape back.

32 heads moved. No head's border shape is worse by more than 0.02 mm. Every moved lip is at least 0.25 mm closer to KOTOR's height. The values and gaps are in `S/w/size_c.txt` and `S/w/size_c.rows.json`. Some of the moves:
- Carth's Upper lip size went from 2.86 to 0.55 mm, and his Lower lip size from 4.12 to 3.2 mm. His lower lip still reads 0.76 mm deeper than KOTOR's. The shape rule held it there, and the reading sits about 2 mm low on him besides, so his painted lower lip is still too full.
- pmha04's lower lip went from -1.0 to -0.1 mm and his upper from 1.0 to 0.35 mm.
- pfha02's lower lip went from 1.93 to 4.2 mm.
- pmha02's lower lip went from 2.84 to 5.55 mm and his upper from -1.0 to -1.85 mm.
- n_daraalah's lower lip went from 4.6 to 0.7 mm.

**Bastila, for David to choose.** The fit would take her Upper lip size from 3.6 to 1.5 mm, which brings her border's height to KOTOR's and her border's shape gap from 1.11 to 0.66 mm. That is the 2 mm the HQ held back at 23:05, because step 9 had matched her upper lip to KOTOR's 9.5 mm read from colour to slit in pictures. The two readings disagree by about 2 mm on her upper lip. She stays as approved until David picks one.

Sheet (before, after the size fit on the stack, KOTOR's head) for Bastila, Carth, pmha04 and pfha02. Bastila's row shows the fit's version, which is not folded: `/private/tmp/claude-501/-Users-david-perso-kjk/1d8ddcc4-df31-4c26-b01e-3378d0995dfb/scratchpad/lips_size_fit.png`. In that sheet Carth's after is the first, unconstrained run (lower 2.3 mm). The folded value is 3.2 mm.

To undo: copy `$TMPDIR/kjk-lips-round6-sizes-backup-2026-11-23/recipes.json` back over the shared recipes. A second copy is in `S/sizes-backup/`.

**The beard grown to the lip (00:34).** The bare ring round bearded mouths was a rule we invented that KOTOR does not follow, the same shape of fault as the eye's invented lining. In `head_paint/src/facial_hair.rs`, the soul patch and chin regions now grow to the lower lip's own border, fading in over the first 1 mm off it (`lips_mm`). The chin also reaches up beside the corners to the mouth's height. Before, they faded out between 1 and 6 mm under the middle of the lower lip's border, which left no stubble in a band under the whole lower lip.
- The five heads with stubble were checked at David's zoom, before and after: Carth, Narve, comm_b_m, pmha05 and pmba01. The band under the lower lip is gone on Carth and Narve. pmba01 and pmha05 change little, because their stubble is sparse there. No head looks worse.
- Two smaller gaps are left. There are pale wedges at the very corners on Carth and comm_b_m, where the painted lip does not reach the shape's lip and no hair root may grow. There is a pale strip above comm_b_m's upper lip, which is the lip paint's light rim.
- The full beard variants (Keanu, Kenobi, Kyle Katarn and pmhc04 `_full_beard`) use the same regions and were not looked at.
- The module went from g85 to g86. No recipe changed. To undo, copy the three files in `$TMPDIR/kjk-lips-round6-beard-backup-2026-11-23/` back (a second copy is in `S/beard-backup/`) and set GPU_MODULE to g87.

Sheet (before at g85, after at g86, KOTOR's head) for Carth, Narve, comm_b_m, pmha05 and pmba01: `/private/tmp/claude-501/-Users-david-perso-kjk/1d8ddcc4-df31-4c26-b01e-3378d0995dfb/scratchpad/beard_margin.png`

**Next.** Carth's lower lip is still too full. Reading his lower border on KOTOR's own head without the reddish shadow under it, or a size fit judged on pictures, would settle it. Then the corner wedges, then the fuller, rounder look and the hard dark corners.

## Changed

- `head_paint/src/lips.rs`: the two paint controls.
- `head_paint_gpu/src/layers/lips.rs`: the cache key.
- `head_sliders/src/lips.rs`: `bowends` reads the steadier numbers and draws `bowends_<head>.png`; `PaintedCut::border_body`; the new `paintfit` command; `our_lip_head` and `paint_curves_on`; `LIPS_PAINT_FIT` names another paint fit; `Lips::inside` and its cost; Mouth opening and Lower lip roll; the guard on the inside readings; `LIPS_ONLY` for `lips solve`; `Live::with` leaves sliders missing from an older page at 0; `lips try` prints the inside readings.
- The stack: `wasm/head_paint_gpu` is this branch's build, and `paint/` is a folder of links to the shared `hq/paint` with its own `gpu_version.js` and `live/recipes.json`.
- Shared: `web/lips/sliders_r2.json` and `page_r2.json`, the shape folds of 18:41 and 21:57. `hq/wasm/head_paint_gpu`, `hq/paint/gpu_version.js` and `likeness-fit-data/paint/live/recipes.json`, the paint fold.

## How to undo

- The fold: copy `$TMPDIR/kjk-lips-round4-backup-2026-11-22/sliders_r2.before_r4.json` and `page_r2.before_r4.json` over `sliders_r2.json` and `page_r2.json` in `~/.claude/tools/likeness-fit-data/sliders/web/lips/`. Second copies are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/sliders_r2.before_r4.json` and `page_r2.before_r4.json`.
- The paint fold: copy the four files in `$TMPDIR/kjk-lips-round4-paint-backup-2026-11-22/` back. The module's two files go to `~/.claude/tools/likeness-fit/hq/wasm/head_paint_gpu/`, `gpu_version.js` goes to `hq/paint/`, and `recipes.json` goes to `~/.claude/tools/likeness-fit-data/paint/live/`. Then set `GPU_MODULE` to a new value, such as g81, so that browsers load the old module again. At 0 the two controls paint exactly as before, so setting the three recipe keys to their old values also undoes the look.

- The step 6 fold: copy `$TMPDIR/kjk-lips-round4-step6-backup-2026-11-22/sliders_r2.before_step6.json` and `page_r2.before_step6.json` over `sliders_r2.json` and `page_r2.json` in `~/.claude/tools/likeness-fit-data/sliders/web/lips/`. That restores the state after the 18:41 fold.

## Commands

```
export PATH="$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin:$PATH"
cd ~/perso/kjk/.claude/worktrees/lips-round4 && cargo build --release -p head_sliders --target-dir target-lips --bin sliders
B=./target-lips/release/sliders; D=~/.claude/tools/likeness-fit/hq/parallel/lips/data; S=<scratchpad>
$B lips bowends $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $S/painted $S/be/bowends.json   # LIPS_PAINT_FIT=<fit> for our paint
$B lips paintfit $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $S/painted ~/.claude/tools/likeness-fit-data/paint/lips/fit.json $S/fit_r4.json [head...]
python3 -I $S/recipes_from_fit.py ~/.claude/tools/likeness-fit/hq/paint/live/recipes.json $S/fit_r4.json ~/.claude/tools/likeness-fit/hq/parallel/lips/paint/live/recipes.json
~/.claude/tools/likeness-fit/sliders/build_wasm.sh head_paint_gpu ~/.claude/tools/likeness-fit/hq/parallel/lips/wasm/head_paint_gpu ~/perso/kjk/.claude/worktrees/lips-round4
LIPS_ONLY=8,9 LIPS_PAINTED=$S/painted LIPS_STRICT=1 LIPS_FROM=<round 3 page> $B lips solve $D $D/web/lips/sliders_r2.json out.json all
$S/page_and_check.sh     # writes the page from the solve, verifies it and compares the inside readings (its slider counts are for 11 sliders; edit before reuse)
```
The KOTOR texture prep for `painted`, `bowends` and `paintfit` is `$S/painted`, made by `$S/prep_painted.py` (copied from round 3's scratchpad). Bump `paint/gpu_version.js` in the stack after each module build.

## Traps

- `serve_feature.sh lips` deletes and rebuilds the whole lips stack, including its `paint/` folder and its paint module.
- `lips try` with the old sign of Lower lip roll showed the roll moving the wrong way. Check every new slider's direction on its own reading before solving.
- Making the lip sliders again on today's live head changes Lower lip fullness and Lower lip height a little, because the head under them has changed since round 2. Append a new slider to the live file instead of remaking all of them.
- The browser keeps the old paint module until the stack's `paint/gpu_version.js` changes.
