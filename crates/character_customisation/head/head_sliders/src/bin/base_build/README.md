# base_build

`base_build` builds the bases of the MakeHuman-only heads in one step. It starts from the shared base mesh and the free fits, and it
writes the shared base with clean mouth corners and the male and female KOTOR-average bases. It also changes MakeHuman's slider
movements at the mouth, it adds the "Nose tip roundness" slider, and it gives each sex's base KOTOR's eye openings and eyeballs. Then it
checks the bare bases with six readings of the scorecard and the single sliders with one more test, and it fails if any of them flags
something. It takes about a minute on a quiet machine. Running it twice gives byte-identical files.

## Running it

```
cargo build --release -p head_sliders --bin base_build -p head_readings --bin r134_corner_fold --bin r135_corner_pocket --bin r52_mouth_slit --bin r133_lip_crumple --bin r137_eye_crumple --bin r138_eye_inside
target/release/base_build ~/.claude/tools/likeness-fit-data/mhonly/sets/zb1
```

The first argument is the folder to write. A second argument may name another parameters file. Without it, the command uses
`params.json` next to this file, which is built into the binary.

The command looks for the reading binaries next to itself (`READINGS` overrides that folder). It reads its inputs under
`~/.claude/tools/likeness-fit-data` (`LIKENESS_DATA` overrides that folder).

## What it writes

- `base.bin` is the shared base mesh with its mouth corners cleaned. It holds 4,750 positions as float64 x, y, z, in metres.
- `start_m.bin` and `start_f.bin` are the male and female KOTOR-average bases. Each holds 4,750 positions as float32, in metres. The
  solve (`mhonly/scratch.py`) starts from them.
- `sliders/` holds the slider files that the command changed or made: the mouth's changed movements, the nose file with "Nose tip
  roundness", and `eyes/sliders_eyeball.json` with the eyeball size sliders. The solve and viewer 2 read them from there.
- `mhonly.json` holds each head's sex, which the solve and the test page read.
- `sliders/` holds the slider files that step 8 changed, and the nose's file with the new slider of step 9.
- `_gate/` holds the two builds that the gates read, and each reading's output. `_gate/shared` has every head as the cleaned shared
  base. `_gate/sex` has every head as its sex's base. `_gate/start_m.bin` and `_gate/start_f.bin` are the sex bases before the eye
  step, which reading 137 reads against.

## The steps

1. **The shared base's mouth corners** (`mouth.rs`). The shared base mesh has a small pleat on the lower lip at each corner of the
   mouth. The lip's rim curls under itself, so the skin folds back, and in the viewer's light the pleat shows as a small dark notch at
   the corner. At the head's left corner it also shows as a faint fold on the lower lip. The step frees the skin within 4 mm of each
   corner, leaving out the crease inside the slit and the hidden mouth bag. It then fairs the freed skin so that it bends as little as
   possible, while every other vertex keeps its place exactly.
2. **The pocket at the mouth corners** (`mouth.rs`, `close`). After the fairing, each corner still ends in a small dark pocket with a
   white tip. Within about 2 mm of each corner, the upper lip's underside hangs 0.5 to 0.7 mm above the lower lip's top face, and the
   slit runs 1 to 2 mm deep. Seen at three quarters from the far side, the camera looks along the slit. The gap is in shadow, and the
   lower lip's top face catches the light. The step closes the slit near each corner in two parts.
   - **The pinch.** The slit's height and middle are measured across it, by matching each down-facing vertex of the upper lip to the
     skin just below it. The lips near the corner then move up or down toward the middle, to close 60% of the gap. The move depends
     only on the distance along the lip and changes slowly with height, so the lips' faces move almost rigidly. No vertex moves past
     the middle. The skin inside the slit is almost level, and a move that tilted it or carried it past the middle would fold it.
   - **The fill.** The crease that is left is filled from three views, the front and 35 degrees to each side, the views of reading
     135. In each of 10 rounds, the skin round each corner is drawn as a depth map from each view and closed with a square of half-width
     0.75 mm. Each vertex moves toward the camera by the depth the closing adds at its pixel. Before the moves are applied, they are
     spread over the mesh 4 times (each vertex takes the mean of its own move and its neighbours'). Without the spreading, the moves
     follow single pixels and leave kinks that fold the skin or open new holes. Below the slit, the lower lip moves only half as
     far. A lower lip that moved as far as the upper lip came forward past the upper lip's rim, and its top face showed as a thin bright
     ledge at the corner.

   On today's shared base, steps 1 and 2 move 103 of the 4,750 vertices. They all lie within 5 mm of a mouth corner.
3. **The lips apart** (`slit.rs`, `separate`). On MakeHuman's own mesh the two lips pass through each other inside the slit. In the
   middle of the mouth, the upper lip's underside hangs down to 0.5 mm below the lower lip's top face, 0.5 mm behind it, so the two
   surfaces cut through each other. On the cleaned shared base, 24 skin edges cross the skin there, from 11 mm left of the middle to
   12 mm right of it, 1 to 2.5 mm behind the front of the lips. Seen from outside it hides in the slit's shadow, and every head
   inherited it: on `zb2s3`, 56 of the 57 heads have up to 26 crossings.

   The step moves the upper lip's underside up. It tries distances in steps of `separate.step_mm` until no skin edge crosses the skin
   round the mouth, and then adds `separate.margin_mm`, so that the sliders do not bring the lips back through each other. A vertex
   takes a share of the move: the share is its normal's downward part over 0.5, held between 0 and 1. Only skin behind the front of
   the lips moves: the share is nothing up to `separate.behind_mm[0]` behind the furthest-forward skin at that place and full from
   `separate.behind_mm[1]`, so the lips' visible edges stay where they are. The move falls smoothly to nothing `separate.band_mm` above
   and below the crossings and `separate.band_mm` beyond their ends along the lip.

   The step moves the written shared base (`base.bin`) 1.05 mm. The later steps still read the shared base before this step: the
   KOTOR average's change is taken from it, and so are the sliders' weights at the mouth. When the average's change was taken from the
   separated base, its smoothing spread the lift toward the corners, and reading 134 flagged 27 solved heads instead of 14. Each sex's
   base gets the shared base's move as it is, after step 6, and then the step runs again on it for whatever crossings are left. On
   today's data that adds nothing on the male base and 0.97 mm on the female base.

   Moving the lower lip's top face down instead, or both lips, also separates them, but it moves skin that the lip paint's opening
   edges sit on, and reading 52 then flags 44 to 53 heads. A margin of 0.3 mm or more makes the bare shared base's slit lopsided on
   reading 52.
4. **The KOTOR-average bases** (`kbase.rs`). The male base is the average of the 32 male heads' free fits, and the female base the
   average of the 25 female heads' free fits. Within 15 mm of the line between the lips, the average's change from the cleaned shared
   base is smoothed, so the base keeps the broad shape of KOTOR's average mouth but not the dents that the fits copied from KOTOR's
   coarse lips. Beyond 30 mm, a base is the average itself, exactly. The smoothing treats the two edges of the slit as neighbours, so
   both lips get the same change and do not pass through each other.
5. **The slit on the KOTOR-average bases** (`slit.rs`, `restore`). The average's change closes the slit between the lips. On the
   female base, the lip paint's upper opening edge ended up 0.22 mm under the lower one in the middle of the mouth, so the lips passed
   through each other there. On the cleaned shared base the slit is 0.6 to 0.8 mm high in the middle. At each of the 43 points of the
   opening, from corner to corner, the step lifts the slit to `slit.floor_mm` where it is lower, and never above the shared base's
   height there. Half of the lift goes to each lip. Which lip a vertex belongs to is read on the cleaned shared base, where the slit is
   open. The lift falls smoothly to nothing `slit.fall_mm` above and below the slit's middle.
6. **The corners again.** The average's change folds the left corner again (reading 134 reads 7 to 11 mm on the bases without this
   step), so steps 1 and 2 run once more on each sex's base, after step 5 (or before it, with `slit.after_corners`). Then step 3 runs
   on it as described there.
7. **The nose tip** (`nose.rs`, `soften`). The step smooths the skin the way reading 128 does (`nose.rounds` steps, each moving every
   vertex half way to the mean of its neighbours) and keeps only `nose.keep` of each vertex's relief over the smoothed skin near the
   tip. It is off (`nose.keep` 1). With `nose.keep` 0.6, reading 128 flagged only 4 heads as broken, but the side of the nose, by the
   wings, got small lumps and dents in close-up on Male A4, Female A5 and Female B4. The "Nose tip roundness" slider of step 9 does
   this job instead.
8. **The sliders' movements at the mouth** (`moves.rs`). The bases close the slit near the corners, and many of MakeHuman's movements
   open it again, because they move the upper and the lower lip by different amounts. The step changes the movements of every slider
   file in `moves.files` and writes the changed files to `sliders/<file>`. The solve (`mhonly/scratch.py`) reads them from there.
   - **Near the corners and along the slit,** each movement is replaced by its average over the space round each vertex, weighted by a
     Gaussian of `moves.sigma_mm` on the distance between the vertices. The average does not know which lip a vertex belongs to, so
     the two lips' edges, which lie close together, get almost the same movement. The share replaced is full within
     `moves.reach_mm[0]` of a corner and within `moves.slit_mm[0]` of the opening's edges, and falls to nothing at `moves.reach_mm[1]`
     and `moves.slit_mm[1]`.
   - **The slit's height** (`slit.rs`, `link`). The average is not enough in the middle of the mouth. There, "Height" and
     "Angle (in / out)" of the head lower the upper lip's edge up to 0.5 mm more than the lower lip's at full value, and the lips pass
     through each other on the solved heads. At each of the opening's 43 points, the step reads how much a movement changes the height
     between the two edges, and takes that change off, half from each lip, spread like the lift of step 5 (`moves.link_fall_mm`). So
     no slider changes the slit's height, and every head keeps its base's slit.
   Both changes are linear, so a mix of sliders at any values is the mix of the changed movements.
9. **The "Nose tip roundness" slider** (`nose.rs`, `roundness`). MakeHuman's nose sliders have no control over how round or sharp the
   tip is, and KOTOR's heads differ there both ways: on `zb2s3`, 10 of the heads flagged by reading 128 had a sharper tip than KOTOR's
   and 6 a flatter one. The slider is made from the cleaned shared base's own relief at the tip: the difference between the skin
   smoothed `nose.roundness.fine_rounds` times and the skin smoothed `nose.rounds` times. At +1, every skin vertex near the tip moves
   by `nose.roundness.scale` times that difference, so the tip loses that share of its relief and is rounder. At -1, it moves the same
   distance the other way, and the tip is sharper. The movement is full within `nose.roundness.reach_mm[0]` of the tip and falls
   smoothly to nothing at `nose.roundness.reach_mm[1]`.
   - Without the light smoothing, the movement carries the base's small dents and lumps, and the slider deepens them.
   - With the full relief (`scale` 1), +1 digs a crater on top of the tip, because the tip stands about 5 mm out from the smoothed skin.
   - With a wider reach (8 to 14 mm), the movement reaches the creases by the nose's wings and makes lumps there.

   The slider is added to the nose's file as a slider without keys, in the group "base". It moves only the tip, so the solve's usual
   hold on each slider (ridge 3) kept it near 0. It carries its own, smaller hold (`nose.roundness.ridge`), which the solve reads from
   the slider.
10. **The eyes** (`eyes.rs`). KOTOR paints its eye openings instead of modelling them, so the free fits have nothing to follow there,
    and the bases keep MakeHuman's own opening. It is about 3 mm too wide and 2.5 mm too tall against KOTOR's, and its outer corner
    sits too far out and too far forward. MakeHuman's eye sliders cannot fix the outer corner: the ones that move it in also move it
    forward as far. The step gives each sex's base the opening of that sex's average KOTOR head. It averages the eye targets of
    every head's eye targets over the sex's heads. Each eyeball goes to KOTOR's eyeball as link 8 of the top of the face sized it: at
    KOTOR's eyeball's centre, with the radius that takes it through KOTOR's painted opening (0.78 to 1.64 times ours). Each vertex of
    the opening's edge goes to KOTOR's cleaned painted outline, moved toward the eyeball's centre until it stands off the eyeball as it
    does on the shared base, so the lid cannot sink into the eyeball. The command also writes every head's targets to
    `eye_targets.json`, which the solve reads. Each eyeball moves as one piece. The skin within 22 mm of an eyeball's
    centre moves freely and smoothly, so that the edge meets its targets while the change bends as little as possible. The bending also
    counts on the first ring of still vertices beyond 22 mm, so the change fades out without a kink. The mean targets go from 4.5 mm
    (male) and 4.6 mm (female) away to 1.2 mm and 1.3 mm.
11. **The gates** (`gate.rs`). Reading 134 (folded skin at the mouth corners), reading 135 (the pocket at the mouth corners) and
   reading 52 (the slit at rest) run on both builds in `_gate`. Reading 133 (crumpled skin round the mouth) runs on the sex bases, as
   their change from the cleaned shared base. Reading 137 (crumpled skin round the eyes) runs on the sex bases, as their change from
   the bases before step 10, so it reads the eye step alone. Reading 138 (the eyeball through the skin) runs on the sex bases. No skin edge may cross the skin round the mouth on the shared base or either sex's base
   (step 3's test, within `separate.radius_mm` of the opening's middle). Then every slider of `gate.sliders`, at each end of its range, must move the two lips'
   edges near the corners less than `gate.split_mm` apart. If any gate fails, the command prints what failed and exits with an error.

   Readings 134 and 135 are not run on single sliders. At full value, a slider that juts the lower lip or the chin out hides the corner
   from the reading's 35-degree view, and the narrow gap left there counts as a pocket or a fold. No change to the movements near the
   corners changes those readings.

## The parameters (`params.json`)

| Parameter | Value | What it does |
|---|---|---|
| `input` | `sliders/input` | The folder of the shared base mesh: `base.bin`, the triangles, the merged vertices, the masks and the eyes. |
| `free_fits` | `mhonly/kfit/mh0` | The folder of the free fits, one `<head>.bin` per head. They start from MakeHuman's sex base and hold nothing round the eyes. |
| `corner.radius_mm` | 4 | How far from each mouth corner the clean-up frees the skin. |
| `corner.upper_facing` | 0.4 | Above a corner, a vertex is freed only if its normal points forward by more than this (the z of the unit normal in the head frame). Below a corner, any vertex that faces forward is freed. This keeps the crease inside the slit in place. |
| `corner.rounds` | 600 | How many fairing steps the clean-up takes. |
| `corner.step` | 0.2 | How far each fairing step moves a freed vertex down its bending. |
| `corner.close.pinch.share` | 0.6 | The share of the slit's height that the pinch closes. At 0.8 and more, the lips start to fold. |
| `corner.close.pinch.reach_mm` | 2.5, 5 | Along the lip from the corner, the pinch is full up to the first distance and falls smoothly to nothing at the second. |
| `corner.close.pinch.past_mm` | 0.5 | How far beyond the corner, into the cheek, the pinch still measures and moves the skin. |
| `corner.close.pinch.facing` | 0.5 | A vertex of the upper lip counts as the slit's upper side if its normal faces down by more than this (minus the y of the unit normal). The skin it is matched to must face down by less. |
| `corner.close.pinch.match_mm` | 0.5 | How far apart in x and in z a matched pair across the slit may be. |
| `corner.close.pinch.max_gap_mm` | 1.2 | The largest height a match may give. Larger matches reach past the slit to the lower lip's rim and are left out. |
| `corner.close.pinch.blur_mm` | 0.6 | The width of the Gaussian that averages the slit's height and middle along the lip. |
| `corner.close.pinch.fall_mm` | 3 | Above and below the slit's middle, the pinch falls smoothly to nothing at this height. |
| `corner.close.views` | 0, 35, -35 | The views of the fill, as yaw in degrees. 0 is the front. They are the views of reading 135. |
| `corner.close.reach_mm` | 2.5, 5 | The fill is full within the first distance of the corner and falls smoothly to nothing at the second. |
| `corner.close.px_mm` | 0.05 | The size of a pixel of the fill's depth maps. |
| `corner.close.hole_mm` | 0.75 | The half-width of the square that closes the depth maps. A crease narrower than twice this fills up. |
| `corner.close.behind_mm` | 2 | Vertices up to this far behind the skin the camera sees move too, so the inside of the mouth does not show through. |
| `corner.close.spread` | 4 | How many times the fill's moves are spread over the mesh before they are applied. |
| `corner.close.share` | 1 | The share of the spread move that each round applies. |
| `corner.close.rounds` | 10 | How many rounds the fill takes. From 12 rounds on, the fill starts to fold the lips. |
| `corner.close.lower_share` | 0.5 | The share of its move that a vertex below the slit's middle takes. Above the middle, a vertex takes all of it. |
| `corner.close.side_mm` | 0.5 | The share changes smoothly from `lower_share` to 1 between this height below the slit's middle and this height above it. |
| `average.rounds` | 40 | How many rounds of Taubin smoothing the average's change gets near the mouth. |
| `average.near_mm` | 15, 30 | Within the first distance from the line between the lips, the smoothed change is used. Beyond the second, the average's own change is used. In between, the share falls smoothly. |
| `average.link_slit` | true | Whether the smoothing treats the slit's two edges as neighbours. |
| `eyes.openings` | `top_face_v4_inputs/link8/targets_c` | The outlines of KOTOR's painted eye openings, cleaned of their low-poly points (link 8), one file per head, each with an upper and a lower arch from the inner corner to the outer corner. |
| `eyes.balls` | `top_face_v4_inputs/link8/kballs_rim` | KOTOR's eyeballs as link 8 sized them, one file per head: each eye's centre in metres, and its radius as a scale of our 12.3 mm. |
| `eyes.lids` | `lids/lid_edges.json` | Our opening's edge vertices, each one's lid and share of the way from the inner corner, and the eyeball's vertices. |
| `eyes.reach_mm` | 30 | How far from an eyeball's centre the eye step moves the skin. At 22 mm, the step's change fell off too steeply under the lower lid, and the skin there came forward as a rounded ridge with a groove under it (reading 141 read 0.56 mm on the bare female base, against 0.20 mm now). |
| `eyes.fair` | 30 | The weight of the base's own bending on the skin below each lower lid. It flattens the ridge that the step leaves under the lower lid. At 0, reading 141 read 0.40 mm on the bare female base with `reach_mm` 30. |
| `eyes.fair_mm` | 1.5, 10 | The skin that `eyes.fair` counts on, as distances from the nearest vertex of the lower lid. |
| `eyes.bend` | 30 | The weight of the change's bending against the squared distances of the edge to its targets. Larger is smoother and misses the targets by more. |
| `eyes.stand_off` | 1 | How far the opening's edge stands off the eyeball, as a share of its stand-off on the shared base. At 0 the edge lies on the eyeball. The final set uses 0.3. |
| `eyes.corrections` | empty | The corrections of the edge's targets from the last round (that round's `eye_corrections.json`, absolute path). They add up from round to round. |
| `eyes.correct_from` | empty | Reading 136's outline dumps of the heads solved on the last round's bases (absolute path and label). Each edge target moves by how far KOTOR's outline lies from our visible white at that vertex, seen from the front. |
| `eyes.inside` | 0 | How far from the eyeball's centre, seen from the front, an edge target may lie, as a share of the eyeball's radius. 0 sets no limit. The corrections push the corners sideways, and a corner past the eyeball's outline lets the eyeball poke through the skin beyond it (reading 138). The final set uses 0.95. This limit also stops the outer corner about 72 degrees round the eyeball, where KOTOR's painted corner reaches 84 degrees on a typical head (reading 142). |
| `eyes.clear` | none | `margin_mm`, `w`, `rounds`. After the step solves, each free skin vertex inside the eyeball plus `margin_mm` gets a target `2 * margin_mm` outside it, along the line from the eyeball's centre, weighted `w`, and the step solves again, up to `rounds` times. It is meant for openings without `inside`, whose outer corner reaches round the eyeball. It is off in the final set: without `inside`, reading 138 still flags 32 bare heads with it. |
| `eyes.size` | low 0.35, high 0.7, fall 1.2 and 4, ridge 3 | The eyeball size sliders, one per eye, written to `sliders/eyes/sliders_eyeball.json`. No MakeHuman slider sizes the eyeball, and KOTOR's eyeballs run from 0.78 to 1.64 times ours. At +1 each vertex moves away from the eyeball's centre by its own offset, fully out to 1.2 times the eyeball's radius and fading smoothly to nothing at 4 times, so the socket grows with the eyeball. With a fade to 2.5 times, the skin under the lower lid bunched up as the slider pushed it out, and made a ridge with soft rings round it (reading 141). The slider runs from -0.35 (35% smaller) to +0.7 (70% larger). The solve holds it toward 0 with a ridge of 3. Without `eyes.size`, no file is written. |
| `eyes.size.skin` | true | Whether the eyeball size sliders move the skin as `fall` says. When false, each slider moves only its eyeball's 8 vertices, and the file also gets a "Depth" slider per eye that moves the eyeball 1 mm forward per unit (-15 to +5). The eyeball is then sized to the skin, never the skin to the eyeball: after the solve, `eyeball_fit` sets both sliders per head. |
| `eyes.reach_below_mm` | none | The eye step's reach below each eyeball's centre, when it differs from `reach_mm`. |
| `eyes.corner` | none | `reach_mm`, `slope`, `margin_mm`, `w`, `above_mm`. Targets for the skin round each outer corner, which would otherwise stand 4 to 7 mm in front of the corner as a wall and hide the white of the eye seen from the side (reading 142). Each skin vertex that lies, seen from the front, within `reach_mm[1]` of the outer corner and in front of it on the shared base gets a target at the corner target's depth plus `slope` times its distance from the corner seen from the front, and at least `margin_mm` in front of KOTOR's eyeball. It keeps its place relative to the corner seen from the front. The weight is `w` times an edge target's within `reach_mm[0]` and falls smoothly to nothing at `reach_mm[1]`. Above the corner it also falls from full at `above_mm[0]` to nothing at `above_mm[1]`, so the upper lid keeps its shape (reading 27). The targets go to the solve in `eye_targets.json` with their weight as a fifth number. |
| `separate.radius_mm` | 20 | How far from the opening's middle step 3 and its gate look for skin edges that cross the skin. |
| `separate.step_mm` | 0.02 | The steps in which step 3's move grows. |
| `separate.max_mm` | 1.5 | The largest move step 3 tries. |
| `separate.margin_mm` | 0.25 | How much more step 3 moves the lips apart once no edge crosses the skin. |
| `separate.band_mm` | 1.5 | Step 3's move falls smoothly to nothing this far above and below the crossings and beyond their ends. |
| `separate.behind_mm` | 0.5, 1.5 | Step 3 moves no skin less than the first distance behind the front of the lips, and the full share from the second. |
| `separate.upper_share`, `separate.lower_share` | 1, 0 | The share of the move that the upper lip's underside and the lower lip's top face take. |
| `slit.after_corners` | false | Whether step 5 runs after the corners' clean-up of step 6 instead of before it. |
| `slit.floor_mm` | 0.15 | The height, in mm, that step 5 lifts the bases' slit to where it is lower. It is never lifted above the cleaned shared base's height. |
| `slit.fall_mm` | 4 | Above and below the slit's middle, the lift of step 5 falls smoothly to nothing at this height. |
| `nose.rounds` | 12 | How many smoothing steps make the heavily smoothed skin of steps 7 and 9. Reading 128 smooths the same way. |
| `nose.keep` | 1 | The share of the tip's relief that step 7 keeps. At 1 the step does nothing. |
| `nose.reach_mm` | 10, 15 | Step 7 is full within the first distance from the tip and falls smoothly to nothing at the second. |
| `nose.roundness.name` | Nose tip roundness | The new slider's name. |
| `nose.roundness.fine_rounds` | 2 | How many smoothing steps make the lightly smoothed skin of step 9. |
| `nose.roundness.scale` | 0.5 | The share of the tip's relief that the slider takes off at +1 and adds at -1. |
| `nose.roundness.reach_mm` | 5, 9 | The slider's movement is full within the first distance from the tip and falls smoothly to nothing at the second. |
| `nose.roundness.ridge` | 0.075 | The solve's hold on the slider. The other sliders have 3. |
| `sliders` | `sliders/web` | The folder of the slider files. |
| `moves.sigma_mm` | 1 | The width of the Gaussian that averages each movement in step 8. |
| `moves.reach_mm` | 4, 8 | Round each corner, the average replaces the movement fully within the first distance and not at all from the second. |
| `moves.slit_mm` | 0.5, 2 | Along the slit, the same, measured from the opening's edges. |
| `moves.rounds` | 3 | How many times the average is taken. |
| `moves.link_fall_mm` | 4 | Above and below the slit's middle, the slit-height hold of step 8 falls smoothly to nothing at this height. |
| `moves.files` | 8 files | The slider files whose movements step 8 changes. The eyes' file is left out. |
| `gate.split_mm` | 0.3 | The most that a single slider at either end of its range may move the lips' edges apart near the corners. |
| `gate.sliders` | 9 files | The slider files of the single-slider gate. |
| `gate.reference` | `catalog/_scorecard/viewer2-2026-11-26/builds` | The reference build that reading 52 compares the slit against. |
| `sex` | 57 heads | Each head's sex, which decides which base it averages into. |

## After the solve: the eyeballs pushed to meet the lids

On the solved heads, the lids stand off the plain eyeball: the lower lid's margin and the corners float up to a few mm in front of the
white, with a shadowed ledge between them. `eyeball_lift` (a binary of `head_sliders`, with the code in `head_eyes::ball`) writes, for
every head of a solved set, how far each point of the eyeball moves to meet the lids, into `<set>/eyeballs/<head>.bin`. Viewer 2 draws
each eyeball with these pushes and stops with a red panel when a head has none.

```
cargo build --release -p head_sliders --bin eyeball_lift
target/release/eyeball_lift ~/.claude/tools/likeness-fit-data/mhonly/sets/zb23s
```

- On the front of the eyeball, every point moves straight forward. Viewer 2 maps the eye's paint by each point's place seen from the
  front, so the iris keeps its place, size and shape seen from the front.
- Toward the eyeball's outline seen from the front, the way a point moves turns to straight out from the centre, so the eyeball also
  fills a corner of the opening that reaches past its outline.
- Under the lids, each point moves until it lies 0.1 mm behind the lid in front of it. In the opening, the push is the smoothest surface
  that meets those values at the lid's margin.
- No point may show in front of the outer skin outside the opening, seen from the front or from 35 degrees to either side, as reading
  138 looks. A point of the plain eyeball that already shows through the skin stays where it is, and so do the points round it.
- The eyeball keeps the plain sphere's normals, so it is lit as the plain eyeball. As the lid closes, the viewer lets the push down, so
  the closing lid piece, made for the plain eyeball, always passes over it.

Reading 140 (`head_readings`) measures the gap that this step closes. Readings 136, 138 and 140 read the pushed eyeball when the set's
dir is followed by its push dir (`label=<set dir>:<set dir>/eyeballs`). Two runs give byte-identical files. The step takes about a
minute per set.

## The wide hold under the lower lids in the solve

The solve (`mhonly/scratch.py`, `sex_base_solve`) holds the skin under each lower lid with `BROAD_W` (1000 by default) at the width of
`BROAD_MM` (5 mm). Each vertex of the zone under the lower lid (`bag_zone`, 1.5 to `BAG_MM` mm under the lid's edge) counts how far its
change moves it in or out of the skin beyond the mean change of the skin within 5 mm of it. The eye targets pull each opening to KOTOR's
painted outline with a weight of 3 times the whole skin's mean gap, and the sliders that move the opening also bring the skin under the lid
forward. The solve's crumple hold reads each vertex against its own neighbours, about 2 mm away, so it does not see a ridge 5 to 10 mm
wide. With `BROAD_W` 0, reading 141 flags 4 heads on `zb24`; with 1000, 2. On `zb23`'s bases the same hold flags 11, so it only helps with this base's eye step.

## The set zb24

`zb24` was built with `mhonly/sets/zb24_inputs/params.json`: these parameters, with the eye corrections of three rounds on these
parameters (`eye_corrections.json`, and reading 136's outline dumps of the third round, `dumps/c3_`). `zb24s` is `scratch.py`'s solve of
it with its defaults, then `eyeball_lift`, then `head_paint`'s `set_gaze` with the old gaze `sliders/web/eyes/gaze_top23h.json`, keeping
Kreia's. Two runs give byte-identical files.
12. **The eye opening's own sliders** (`opening.rs`, `opening` in the parameters). They replace MakeHuman's lid-shaping eye sliders, and
    `mhonly/scratch.py` then keeps only MakeHuman's "Position (down / up)", "Position (in / out)" and "Size" of the eye. Each eye gets
    "Eye width", "Outer corner depth", "Outer corner height", "Inner corner height", three heights for each lid (inner, middle and
    outer), "Inner corner roundness", "Outer corner roundness", "Under-eye fullness" and, with `smooth`, "Upper lid smoothness", in `sliders/eyes/sliders_eye_opening.json`.
    Each value is in mm round the eyeball. Each slider is a fixed push. The lid's edge moves as its angles round the eyeball's centre
    change. The skin within `carry_mm` of the edge, measured along the skin, moves with its nearest edge vertex. Beyond that the push
    fades out smoothly by `reach_mm` (above and below the eye), and the eyeball never moves. The controls reproduce KOTOR's 57 eye
    outlines within 0.11 mm on average (`eye_controls_check`). `ranges` gives each slider's range by name. "Upper lid smoothness" moves the skin
    above the upper lid toward the skin smoothed `smooth.rounds` times, which takes out MakeHuman's fold over the lid. It does not move
    the lid's margin, the skin from the edge on the eyeball to the lid's front edge, and its distances are measured from the front edge.
    Below 0 it used to push the margin's own fold out too, so the lining behind the front edge stuck out into the opening and the lid
    looked crumpled on itself (Female A6, at -1.5). In every opening slider, the upper lid's lining (rings 1 and 2 of
    `head_eyes::lid_close::Rings`) moves as the front edge of its spoke does, so the lining stays tucked behind the edge. Reading 151's
    `cause` finds where the lining sticks out past the edge and which sliders push it there.
    With `depth` ([2, 14] mm), each eye also gets "Upper lid depth" and "Lower lid depth". Each moves its lid straight out from the
    eyeball's centre, 1 mm per unit, fully within the first distance of the edge (along the skin) and fading smoothly to nothing at the
    second. The lid's lining moves with it. The push falls to nothing at both corners over `depth_corner` of the lid (0.25 when not
    given), because straight out from the eyeball points along the face there and pushed the corner sideways into a fin. On the heads
    with large KOTOR eyeballs (Female A5 is 1.6 times ours), the lids otherwise stay 2 to 6 mm inside the eyeball, and the eyeball fit
    had to move the eyeball up to 8 mm back.

The eye step also reads:
- `eyes.openings`: KOTOR's outlines. `top_face_v4_inputs/link8/targets_w` is traced by `kotor_white` from the white of KOTOR's own
  eyeball. Link 8's `targets_c` was read from a fitted sphere that poked through KOTOR's skin, and it lies 0.39 mm from the white on
  average.
- `eyes.own_ball`: whether each eyeball goes to KOTOR's own eyeball sphere (from `targets_w`) instead of link 8's (`kballs_rim`). It is off,
  because KOTOR's own spheres are 1.4 mm larger, which moved every opening.
- `eyes.exceptions`: David's calls (`top_face_v4_inputs/link8/eye_exceptions.json`). The eye step's mean targets leave out the heads
  that are not learned from (Admiral and Meetra) and the heads with a broken inner corner (Female A, old). The solve gets no targets on
  the inner quarter of a broken inner corner.
- `not_learned`: more heads that the eye step's mean targets leave out. The free fits' averages keep every head, because without Admiral
  the male base's mouth corners fold (reading 134).
