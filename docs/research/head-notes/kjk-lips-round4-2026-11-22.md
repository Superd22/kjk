# The lips, round 4: the Cupid's bow's width and the lower lip's ends

This note was written on 2026-11-22 by the lips round 4 conversation, started by the Face 3D Features HQ. It follows `kjk-lips-round3-2026-11-22.md`, whose "Next" list is this step's plan. It serves B3 and B5 for the mouth and part of C3. The worktree is `.claude/worktrees/lips-round4` on the branch `lips-round4`, cut from `lips-round3`. The viewer stack is `~/.claude/tools/likeness-fit/hq/parallel/lips`, served on port 8773: http://127.0.0.1:8773/viewer2/index.html?head=p_bastilah&hair=none

## Where it stands

- The lip paint has two new controls, "Cupid's bow width" and "Pointed corners". They are fitted on every head where KOTOR's painted border can be read, in a private copy of the paint's fit and recipes. They are only in this stack, not in viewer 2's default.
- A ninth shape slider, "Lower lip ends", is built but not live. The outlines do not ask for it at Bastila's current width (see below).
- Nothing was folded into viewer 2's default. The paint's module, recipes and fit belong to the paint track. Folding needs the shared paint module rebuilt and the shared recipes changed, so the HQ should decide it with David after looking at the pictures.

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

## Step 4: a shape slider for the lower lip's ends (built, not live)

"Lower lip ends" (`lips.rs`, slider 8) raises the lower lip's border toward the line, 1 mm per unit, from 45% of the way to the corner outward. Its range is -2 to 4. At +4 it turns 5 triangles under pmhc04's corners, and Bastila is clean at both ends.

The outlines do not ask for it. On Bastila, from 0 to 4 her front gap goes 0.64, 0.63, 0.65, 0.67, 0.71 mm, and her 10 mm profile gap rises from 0.40 to 0.44 mm. Solved alone on Bastila, pmhc04, pfha05 and Carth, the guard refused it on all four. Our ends compare against KOTOR's in millimetres from the middle, and Bastila's mouth is 48.0 mm wide against KOTOR's 53.5 mm. So her lip's end lies about 2.75 mm short of KOTOR's on each side, and that is the fault the outline sees. This slider should be tried again after the Mouth width end repair. Its file is `sliders_r4.json` in the stack, the live 8 sliders with this one added.

## Changed

- `head_paint/src/lips.rs`: the two paint controls.
- `head_paint_gpu/src/layers/lips.rs`: the cache key.
- `head_sliders/src/lips.rs`: `bowends` reads the steadier numbers and draws `bowends_<head>.png`; `PaintedCut::border_body`; the new `paintfit` command; `our_lip_head` and `paint_curves_on`; `LIPS_PAINT_FIT` names another paint fit; the ninth slider; `LIPS_ONLY` for `lips solve`; `Live::with` leaves sliders missing from an older page at 0.
- The stack: `wasm/head_paint_gpu` is this branch's build, `paint/` is a folder of links to the shared `hq/paint` with its own `gpu_version.js` and `live/recipes.json`, and `data/web/lips/sliders_r4.json` is new.

## How to undo

Nothing shared was changed. Deleting the stack, or running `serve_feature.sh lips` again, removes all of it.

## Commands

```
export PATH="$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin:$PATH"
cd ~/perso/kjk/.claude/worktrees/lips-round4 && cargo build --release -p head_sliders --target-dir target-lips --bin sliders
B=./target-lips/release/sliders; D=~/.claude/tools/likeness-fit/hq/parallel/lips/data; S=<scratchpad>
$B lips bowends $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $S/painted $S/be/bowends.json   # LIPS_PAINT_FIT=<fit> for our paint
$B lips paintfit $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json $S/painted ~/.claude/tools/likeness-fit-data/paint/lips/fit.json $S/fit_r4.json [head...]
python3 -I $S/recipes_from_fit.py ~/.claude/tools/likeness-fit/hq/paint/live/recipes.json $S/fit_r4.json ~/.claude/tools/likeness-fit/hq/parallel/lips/paint/live/recipes.json
~/.claude/tools/likeness-fit/sliders/build_wasm.sh head_paint_gpu ~/.claude/tools/likeness-fit/hq/parallel/lips/wasm/head_paint_gpu ~/perso/kjk/.claude/worktrees/lips-round4
LIPS_ONLY=8 LIPS_PAINTED=$S/painted LIPS_STRICT=1 LIPS_FROM=$D/web/lips/page_r2.json $B lips solve $D $D/web/lips/sliders_r4.json out.json <head>...
```
The KOTOR texture prep for `painted`, `bowends` and `paintfit` is `$S/painted`, made by `$S/prep_painted.py` (copied from round 3's scratchpad). Bump `paint/gpu_version.js` in the stack after each module build.

## Traps

- `serve_feature.sh lips` deletes and rebuilds the whole lips stack, including its `paint/` folder and its paint module.
- Making the lip sliders again on today's live head changes Lower lip fullness and Lower lip height a little, because the head under them has changed since round 2. Append a new slider to the live file instead of remaking all of them.
- The browser keeps the old paint module until the stack's `paint/gpu_version.js` changes.
