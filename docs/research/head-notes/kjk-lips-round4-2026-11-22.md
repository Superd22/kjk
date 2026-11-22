# The lips, round 4: the Cupid's bow's width and the lower lip's ends

This note was written on 2026-11-22 by the lips round 4 conversation, started by the Face 3D Features HQ. It follows `kjk-lips-round3-2026-11-22.md`, whose "Next" list is this step's plan. It serves B3 and B5 for the mouth and part of C3. The worktree is `.claude/worktrees/lips-round4` on the branch `lips-round4`, cut from `lips-round3`. The viewer stack is `~/.claude/tools/likeness-fit/hq/parallel/lips`, served on port 8773: http://127.0.0.1:8773/viewer2/index.html?head=p_bastilah&hair=none

## Where it stands

- The lip paint has two new controls, "Cupid's bow width" and "Pointed corners". They are fitted on every head where KOTOR's painted border can be read. They are in viewer 2's default since 21:23 on 2026-11-22, after David approved them.
- Two new shape sliders, "Mouth opening" and "Lower lip roll", are in viewer 2's default since 18:41 on 2026-11-22. 16 heads took new values.
- A shape slider for the lower lip's ends was built, tried and removed. The outlines do not ask for it at Bastila's current width, and it turned triangles at ±1 (see step 4).
- The paint part was first left out of the default, because the paint's module and recipes belong to the paint track. David looked at the before, after and KOTOR picture and approved the fold. He had no paint session open, so this conversation did the paint fold itself (see step 3).
- The Mouth width slider's far end is repaired, but not folded (step 6). Decision 72 blocks the fold, because 25 heads read up to 0.019 mm worse on the front outline. The HQ is asked whether a small tolerance is allowed.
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

## Step 6: repairing Mouth width's far end (in progress, not folded)

**Why Bastila stays narrow.** At a Mouth width of about 1.2, 2 slivers less than 0.5 mm across turn over at her left mouth corner (`lips turned`). On the base head they lie within 2.3 mm of the corner, which is 23.0 and 23.5 mm from the middle. There the width move is meant to be an even stretch. The three passes of smoothing and the hidden lining of the mouth, which follows the nearest skin, leave it uneven by about 0.02 mm per unit. Her corner triangles are thin enough for that to turn them over. `lips field` prints the move at given vertices.

**The repair (`lips cornerfit`).** Each vertex within 6 mm of a corner of the base head takes the even stretch (an affine move) fitted over its neighbours, weighted as a Gaussian of 1.5 mm (`CORNERFIT_LOCAL=1.5`, blended back to the old move from 6 to 9 mm). Only unevenness finer than about 1.5 mm goes, and the corner's tip still moves as one piece. Only Mouth width's move changes.
- Bastila turns no triangle at any Mouth width from -3 to 6. Before, she turned 2 to 4 from 1.2 on.
- Over all 57 heads (`lips sweep`, the other lip sliders at 0, every triangle counted), turned triangles at a width of 6 fall from 223 on 49 heads to 26 on 11 heads, and at 4 from 24 on 11 heads to 4 on 3 heads. The ones left are in the mouth's hidden lining or in the slit along the line between the lips.
- Tried and dropped: one even stretch over the whole corner, within 3 to 6 mm, cleans as much but changes the corner's shape more. The front outline gets worse at the presets on 46 heads, and solving the width alone cannot win that back. Evening only the hidden lining makes things much worse, because the lining then tears against its own deeper neighbours.

**The fold is blocked by decision 72.** The presets were solved on the old move, so any change to it costs a little at them. At today's presets, the 1.5 mm repair makes the front outline a median of 0.002 mm worse. A full solve of all 10 lip sliders (`LIPS_BASE`, the guard compared against today's default outlines, written by `lips gaps`) brings most heads back. 25 heads still read worse on the front outline, by 0.0005 to 0.019 mm. That is at most 2% of the front outline's pass mark of 0.90 mm. The middle and 10 mm outlines are no worse on any head.

**Bastila.** The full solve took only half of her move: width 1.97, mouth 50.0 mm against KOTOR's 53.5 mm. Her full move reaches 53.0 mm with no turned triangle. It was refused because her lower lip's height passes KOTOR's (10.90 against 10.75 mm, from 10.45 today) and her front outline gets worse (0.637 to 0.692 mm). Stretched to KOTOR's width, her round lower lip ends show more in the front outline.

**Lower lip ends at the new width (the HQ's step 2).** Added back as the 11th lip slider from commit 9a0cd2a8, range -1 to 1, and solved on Bastila alone. Its full move has Lower lip ends at 0.97 and reaches 52.5 mm with no turned triangle. All three of her outlines are better than today's: 0.253, 0.388 and 0.637 mm become 0.238, 0.321 and 0.598 mm. So at the new width, the outlines do ask for it. The guard refused it only because both lip heights pass KOTOR's: the upper lip by 0.04 mm (8.86 against 8.82) and the lower lip by 0.20 mm (10.95 against 10.75). Lower lip ends still has its own broken ends (round 4, step 4), which need the same kind of repair before it can be folded.

Files, in this conversation's scratchpad `w/`: `m_1.5.json` (the repaired set), `solve_m15_all.json`, `g_old.json` (today's default outlines), `g_m15s.json`, `m15_ends.json` (with Lower lip ends) and `solve_bast_ends.json`.

## Changed

- `head_paint/src/lips.rs`: the two paint controls.
- `head_paint_gpu/src/layers/lips.rs`: the cache key.
- `head_sliders/src/lips.rs`: `bowends` reads the steadier numbers and draws `bowends_<head>.png`; `PaintedCut::border_body`; the new `paintfit` command; `our_lip_head` and `paint_curves_on`; `LIPS_PAINT_FIT` names another paint fit; `Lips::inside` and its cost; Mouth opening and Lower lip roll; the guard on the inside readings; `LIPS_ONLY` for `lips solve`; `Live::with` leaves sliders missing from an older page at 0; `lips try` prints the inside readings.
- The stack: `wasm/head_paint_gpu` is this branch's build, and `paint/` is a folder of links to the shared `hq/paint` with its own `gpu_version.js` and `live/recipes.json`.
- Shared: `web/lips/sliders_r2.json` and `page_r2.json`, the shape fold. `hq/wasm/head_paint_gpu`, `hq/paint/gpu_version.js` and `likeness-fit-data/paint/live/recipes.json`, the paint fold.

## How to undo

- The fold: copy `$TMPDIR/kjk-lips-round4-backup-2026-11-22/sliders_r2.before_r4.json` and `page_r2.before_r4.json` over `sliders_r2.json` and `page_r2.json` in `~/.claude/tools/likeness-fit-data/sliders/web/lips/`. Second copies are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/e5dc5cb7-dac4-45da-bed0-a850747c9d74/scratchpad/sliders_r2.before_r4.json` and `page_r2.before_r4.json`.
- The paint fold: copy the four files in `$TMPDIR/kjk-lips-round4-paint-backup-2026-11-22/` back. The module's two files go to `~/.claude/tools/likeness-fit/hq/wasm/head_paint_gpu/`, `gpu_version.js` goes to `hq/paint/`, and `recipes.json` goes to `~/.claude/tools/likeness-fit-data/paint/live/`. Then set `GPU_MODULE` to a new value, such as g81, so that browsers load the old module again. At 0 the two controls paint exactly as before, so setting the three recipe keys to their old values also undoes the look.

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
