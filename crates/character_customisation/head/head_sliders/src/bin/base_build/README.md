# base_build

`base_build` builds the bases of the MakeHuman-only heads in one step. It starts from the shared base mesh and the free fits, and it
writes the shared base with clean mouth corners and the male and female KOTOR-average bases. Then it checks the bare bases with three
readings of the scorecard and fails if any reading flags a head. It runs in about 2 seconds. Running it twice gives byte-identical files.

## Running it

```
cargo build --release -p head_sliders --bin base_build -p head_readings --bin r134_corner_fold --bin r52_mouth_slit --bin r133_lip_crumple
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
  base. `_gate/sex` has every head as its sex's base.

## The steps

1. **The shared base's mouth corners** (`mouth.rs`). The shared base mesh has a small pleat on the lower lip at each corner of the
   mouth. The lip's rim curls under itself, so the skin folds back, and in the viewer's light the pleat shows as a small dark notch at
   the corner. At the head's left corner it also shows as a faint fold on the lower lip. The step frees the skin within 4 mm of each
   corner, leaving out the crease inside the slit and the hidden mouth bag. It then fairs the freed skin so that it bends as little as
   possible, while every other vertex keeps its place exactly. On today's shared base, it moves 66 of the 4,750 vertices. They all lie
   within 5 mm of the line between the lips, and none moves by more than 1.2 mm.
2. **The KOTOR-average bases** (`kbase.rs`). The male base is the average of the 32 male heads' free fits, and the female base the
   average of the 25 female heads' free fits. Within 15 mm of the line between the lips, the average's change from the cleaned shared
   base is smoothed, so the base keeps the broad shape of KOTOR's average mouth but not the dents that the fits copied from KOTOR's
   coarse lips. Beyond 30 mm, a base is the average itself, exactly. The smoothing treats the two edges of the slit as neighbours, so
   both lips get the same change and do not pass through each other.
3. **The corners again.** The average's change folds the left corner again (reading 134 reads 7 to 11 mm on the bases without this
   step), so step 1 runs once more on each sex's base.
4. **The gates** (`gate.rs`). Reading 134 (folded skin at the mouth corners) and reading 52 (the slit at rest) run on both builds in
   `_gate`. Reading 133 (crumpled skin round the mouth) runs on the sex bases, as their change from the cleaned shared base. If any of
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
| `average.rounds` | 40 | How many rounds of Taubin smoothing the average's change gets near the mouth. |
| `average.near_mm` | 15, 30 | Within the first distance from the line between the lips, the smoothed change is used. Beyond the second, the average's own change is used. In between, the share falls smoothly. |
| `average.link_slit` | true | Whether the smoothing treats the slit's two edges as neighbours. |
| `gate.reference` | `catalog/_scorecard/viewer2-2026-11-26/builds` | The reference build that reading 52 compares the slit against. |
| `sex` | 57 heads | Each head's sex, which decides which base it averages into. |
