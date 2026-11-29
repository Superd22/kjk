# base_build

`base_build` builds the bases of the MakeHuman-only heads in one step. It starts from the shared base mesh and the free fits, and it
writes the shared base with clean mouth corners and the male and female KOTOR-average bases. Then it checks the bare bases with six
readings of the scorecard and fails if any reading flags a head. It runs in about 3 seconds. Running it twice gives byte-identical files.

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
- `mhonly.json` holds each head's sex, which the solve and the test page read.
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
3. **The KOTOR-average bases** (`kbase.rs`). The male base is the average of the 32 male heads' free fits, and the female base the
   average of the 25 female heads' free fits. Within 15 mm of the line between the lips, the average's change from the cleaned shared
   base is smoothed, so the base keeps the broad shape of KOTOR's average mouth but not the dents that the fits copied from KOTOR's
   coarse lips. Beyond 30 mm, a base is the average itself, exactly. The smoothing treats the two edges of the slit as neighbours, so
   both lips get the same change and do not pass through each other.
4. **The corners again.** The average's change folds the left corner again (reading 134 reads 7 to 11 mm on the bases without this
   step), so steps 1 and 2 run once more on each sex's base.
5. **The eyes** (`eyes.rs`). KOTOR paints its eye openings instead of modelling them, so the free fits have nothing to follow there,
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
6. **The gates** (`gate.rs`). Reading 134 (folded skin at the mouth corners), reading 135 (the pocket at the mouth corners) and
   reading 52 (the slit at rest) run on both builds in `_gate`. Reading 133 (crumpled skin round the mouth) runs on the sex bases, as their change from the cleaned shared base. Reading 137 (crumpled skin round the eyes) runs on the sex bases, as their change from the bases before step 5, so it reads the eye step alone. Reading 138 (the eyeball through the skin) runs on the sex bases. If any of
   them flags a head, the command prints what failed and exits with an error.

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
| `eyes.reach_mm` | 22 | How far from an eyeball's centre the eye step moves the skin. |
| `eyes.fair` | 0 | The weight of the base's own bending on the skin below each lower lid. Off: it did not lower the bags. |
| `eyes.fair_mm` | 1.5, 10 | The skin that `eyes.fair` counts on, as distances from the nearest vertex of the lower lid. |
| `eyes.bend` | 30 | The weight of the change's bending against the squared distances of the edge to its targets. Larger is smoother and misses the targets by more. |
| `gate.reference` | `catalog/_scorecard/viewer2-2026-11-26/builds` | The reference build that reading 52 compares the slit against. |
| `sex` | 57 heads | Each head's sex, which decides which base it averages into. |
