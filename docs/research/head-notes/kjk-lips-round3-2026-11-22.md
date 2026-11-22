# The lips, round 3, on David's three faults

This note was written on 2026-11-22 by the lips round 3 conversation, started by the Face 3D Features HQ. The brief is `docs/research/head-briefs/brief-lips-round3.md`. It serves B3 and B5 for the mouth and part of C3. The worktree is `.claude/worktrees/lips-round3` on the branch `lips-round3`. The viewer stack is on port 8772. Nothing has gone into viewer 2's default yet.

## Where it stands

Loops 1 and 2 are in viewer 2's default: pmhc04's lower lip (17:13) and the split target (17:42). Loop 3 measured the bow's width and the lower lip's ends and stopped for a fresh conversation; its "Next" list is the plan. Both faults come from the same place. The shape measure of round 2 targets the lip's geometric border, and on KOTOR's heads the lip that a person sees is the painted one, which is smaller. Fixing Bastila needs either a change of target (open decision 5) or changes to the lip paint's values (decision 4 says the paint fit waits).

The medians below are over 55 heads. mod_kyle_katarn and mod_kenobi are out of the lip test set, by David's decision.

## Step 1, what was seen

- pmhc04, viewer 2's default, live paint, mouth view, front. Our painted lips are wide and the lower lip is tall and pink down onto where KOTOR shows the bare skin of his chin between the beard. KOTOR's own head shows a narrower lip framed by the beard.
- Bastila, the same view. Our upper lip is flat, with no Cupid's bow, and our corners are round. KOTOR's own bake, put on our current shape at the same camera, shows the bow, a taller upper lip and corners that taper to a point. So our mesh can already carry most of her look, and our paint does not draw it.

## Fault 1, pmhc04: the cause

None of the brief's three candidates is the main cause. The lip shape solve is.

1. **The likeness fit's rows are not low.** The lip paint's opening on our fit of pmhc04 sits at -65.8 mm, and KOTOR's line between the lips at -66.0 mm. They are 0.2 mm apart.
2. **The paint's curves are not the fault.** Without the lip shape sliders, the paint's lower lip curve on pmhc04 is 8.13 mm below the opening, and KOTOR paints his lower lip 8.5 to 8.8 mm below its line.
3. **The bearded default of 2.5 mm adds a little.** It is not the main cause. It is a paint value, and the HQ asked for no paint hand values yet.
4. **The lip shape solve stretched his painted lower lip.** The paint follows the vertices. Round 2 solved pmhc04 to Lower lip height 3.12, because round 2's measure reads his lower border on KOTOR's mesh 12.1 mm under the line, in the bare patch of his chin, where KOTOR paints it 8.6 mm under. The paint's lower lip curve grew from 8.1 to 10.0 mm. Measured at the same camera in viewer 2, with KOTOR's 8.6 mm painted lower lip as the ruler, our lower lip became about 11.5 mm tall, and its edge lay about 2.6 mm below KOTOR's. Round 2's width (Mouth width 5.72) made our painted lip only about 5% wider than KOTOR's, so the width was not the fault.

## Fault 2, Bastila: what stopped each move

All three were stopped by the target. None was stopped by the guard, a turned triangle or a slider's range. The guard kept her whole move (share 1.0).

| Move, with her other values held | Front gap (mm) | Middle profile gap (mm) | Cost | Turned triangles |
|---|---|---|---|---|
| Solved values | 0.96 | 0.30 | 10.3 | 0 |
| Mouth width 0.66 to 3.5 | 1.27 | 0.29 | 7.3 | 0 |
| Mouth width to 6 | 1.52 | 0.33 | 12.4 | 0 |
| Upper lip height -1.09 to 1 | 1.21 | 0.26 | 11.7 | 0 |
| Cupid's bow -1.25 to 1 | 0.92 | 0.51 | 14.0 | 0 |

- **Width.** The cost alone falls until Mouth width 3.5. The front outline gets worse at every step, and the solve charges steeply for an outline worse than today's, so it stopped at 0.66.
- **Upper lip height.** The geometric upper border lies in the skin under her nose, 11.7 mm above the line. Her painted lip reaches 6.5 mm at the peaks. A taller upper lip moves our own geometric border further up, away from KOTOR's.
- **Cupid's bow.** KOTOR's mesh has no bow in its shape. The bow is painted. So any bow in our shape makes the middle profile worse.
- **The paint.** Before the shape sliders, our painted upper lip is about 4.5 mm tall and flat, against KOTOR's 6.5 mm at the peaks with a bow. Our painted mouth is 46 mm wide with round corners, against KOTOR's 52 mm with pointed ones. The paint fit never fits the width (`width_mm` stays at 0).

## Step 4, the geometric border against the painted one

`sliders lips painted` reads, on KOTOR's own textured mesh, where the colour turns from skin to lip (the redness passing half way), in the middle and 5 and 10 mm to each side, and compares it with round 2's geometric border.

- The upper border reads both ways on 50 heads. The geometric border lies a median of 4.2 mm above the painted one. It lies more than 1.5 mm above it on 44 of the 50 heads.
- By head (median of the columns, geometric against painted, mm): Bastila 11.7 against 8.8 in the cut (6.5 at the peaks on the front picture), pmhc04 11.2 against 5.0, Carth 8.9 against 5.5, pfha05 13.3 against 9.0, pmhc03 13.8 against 7.2, sith_app 12.2 against 3.4.
- The lower border: the geometric border lies a median of 3.6 mm below the painted one. This reading is weaker. It misreads glossy or pale lower lips, such as Bastila's, whose edge is as light as her skin.
- The rule has not been proven with the guide's four checks yet. It is only a diagnosis.

## The safe re-solve of the bearded heads (asked by the HQ)

The HQ asked for pmhc04 and the other bearded heads to be re-solved with Mouth width and Lower lip height held at their values from before round 2, which is 0. mod_kenobi and mod_kyle_katarn are no longer lip targets (decision 1), so they keep their presets and were not changed.

- **Holding both at 0 was wrong for the width.** At the same camera in viewer 2, round 2's painted lip on pmhc04 was about 5% wider than KOTOR's painted lip, and the version with Mouth width at 0 was about 15% narrower. My earlier reading of KOTOR's painted width at 43 mm, from the paint tool's front pictures, was wrong.
- **The lower lip was the fault.** Measured down the middle at the same camera, with KOTOR's 8.6 mm painted lower lip as the ruler, round 2's lower lip was about 11.5 mm tall. Its edge lay about 2.6 mm below KOTOR's.
- **So only Lower lip height is held at 0** (`LIPS_HOLD=6`, with `LIPS_STRICT=1`). pmhc04, mod_keanu, n_admoffh, n_zezkaiellh and old_b_m were re-solved this way.

| Head | Round 2 values | New values | Lip gaps round 2 (mm) | Lip gaps new (mm) |
|---|---|---|---|---|
| pmhc04 | 5.72 2.38 -0.90 -0.47 0.21 0.26 3.12 0.00 | 4.88 2.33 -0.77 -0.47 0.27 -0.34 0 0 | 0.54 0.47 0.95 | 0.68 0.42 1.03 |
| mod_keanu | 4.59 0.47 -2.45 -0.25 -0.11 -1.54 3.25 0.21 | 4.17 0.87 -2.45 -0.75 -0.65 -1.77 0 0 | 0.38 0.49 0.97 | 0.42 0.55 1.19 |
| n_admoffh | 4.50 1.37 -0.02 -0.35 0.29 0.31 0.94 0.23 | 4.59 2.68 -0.90 -0.65 0.23 0 0 0.45 | 0.19 0.52 0.87 | 0.20 0.60 0.84 |
| n_zezkaiellh | 3.00 0.71 -2.00 -0.37 -0.11 0 0 1.30 | 3.00 0.71 -2.00 -0.40 -0.11 -0.09 0 1.21 | 1.00 - - | 1.01 - - |
| old_b_m | 3.31 2.74 -0.16 0.01 0.28 -0.68 0.94 0 | 3.27 2.67 -0.17 -0.05 0.31 -0.68 0 0 | 0.35 0.43 1.59 | 0.39 0.40 1.65 |

- pmhc04's paint curves: the lower lip's curve is 8.16 mm (round 2 9.95, no lip sliders 8.13), and the width is 54.7 mm (round 2 56.4).
- In viewer 2 at the same camera, pmhc04's painted lip is now as wide as KOTOR's, and its lower edge lies about 1 mm below KOTOR's painted edge instead of 2.6 mm.
- `lips verify` on the whole page: no head of the 57 turns a triangle, the slit included, and no outline is worse than on the head without lips.
- Against round 2's presets, the round 2 shape measure scores these heads worse: pmhc04's front gap is 1.03 against 0.95 mm, and mod_keanu's 1.19 against 0.97 mm. That measure is the target that asked for the taller lower lip.
- **Folded at 17:13, on David's word.** David said that it fixes his fault and that he is happy to fold it because it is better, although the mouth is still bad overall. The stack's `page_r2.json` was copied over the shared `~/.claude/tools/likeness-fit-data/sliders/web/lips/page_r2.json`, which viewer 2 loads by default. `lips verify` on the shared default then found no turned triangle on any of the 57 heads, the slit included, and no outline worse than on the head without lips.
- **It fails round 2's own shape measure on four of the five heads, and that does not hold it back.** That measure is the one that asked for the tall lower lip, because it reads pmhc04's lower border 12.1 mm under the line, in the bare patch of his chin. A measure that caused the fault cannot judge its repair. The pictures at one camera, and KOTOR's painted lower lip of 8.6 mm, are the judge here.
- The measures of the jaw and the nose were not rerun on these five heads.

## The four checks on the painted-border reading

Over the 55 test heads, in the columns 5 and 10 mm to each side and the middle.

| Border | Left against right, median | Two heads, median / 5th percentile | Ratio | Own match of 46 or so | Read on all 5 columns |
|---|---|---|---|---|---|
| Painted upper | 0.25 mm | 2.20 / 0.20 mm | 8.8 | 15 of 46 | 46 of 55 |
| Painted lower | 0.37 mm | 3.25 / 0.35 mm | 8.7 | 14 of 33 | 33 of 55 |
| Shape upper | 0.31 mm | 1.45 / 0.15 mm | 4.7 | 12 of 48 | 48 of 55 |
| Shape lower | 0.28 mm | 1.33 / 0.14 mm | 4.8 | 10 of 54 | 54 of 55 |

- Check 1 passes for the painted upper border, by a ratio of 8.8, better than the shape rule's 4.7.
- Check 3 is weak for every reading, because each side gives only two numbers.
- Check 2 needs our side read the same way, which needs our own paint as a texture. It is not done.
- Check 4: on the six named heads the painted upper ticks sit on the lip's edge in the pictures.
- The painted lower border cannot be trusted on 31 heads. It is missing a column on 23 of them, where the lower lip is barely redder than the skin. Its sides disagree by more than 2 mm on 6. Its middle is more than 3 mm off on 3. Bastila, pmhc03 and sith_app are among them.
- The painted upper border cannot be trusted on 11 heads: comm_a_f2, comm_b_m, mod_tcs_bastila, n_dorakh, n_zezkaiellh, old_b_f, p_baodurh, p_kreiah, pfhb04, pmha06 and sith_app.

## Loop 2: the split target (David approved it at about 17:15)

### What changed in the measure (`head_sliders/src/lips.rs`)

- **The upper border is where KOTOR paints it**, on 44 heads, when `LIPS_PAINTED` names the prep folder of KOTOR's textured meshes. On KOTOR's side it is read off KOTOR's own texture in every column. It is the place where the redness, coming down from the skin under the nose, passes half way to the lip's reddest 1 mm band. On our side it is the lip paint's own border after the vertices move (`head_paint::lips::LipShape`), with each head's paint values. The paint's Cupid's bow and width are set to 0 there, because those two now belong to the paint.
- **11 heads keep the shape's upper border**, because the paint there cannot be read: comm_a_f2, comm_b_m, mod_tcs_bastila, n_dorakh, n_zezkaiellh, old_b_f, p_baodurh, p_kreiah, pfhb04, pmha06 and sith_app.
- **The lower border stops at the fold above the chin.** It is the place where the lip has fallen back half way from its crest to the fold. The fold is the deepest place between the crest and the chin's front. Round 2 took the deepest place within 10 mm instead, and on 39 of KOTOR's 55 heads its border lay past the fold in the middle. The new rule never does. Its left and right sides differ by a median of 0.25 mm and two heads by 1.75 mm, a ratio of 7.0. Round 2's rule had a ratio of 4.8.
- **Where KOTOR has no fold under the lower lip**, its lower border cannot be read, and the solve keeps that head's Lower lip height. pmhc04 is such a head. His lower lip runs into a chin that slopes back, and the hollow under it is only 0.35 mm deep.

### The solve

- `LIPS_FROM` starts each head from today's presets and refuses any outline worse than at those presets. A first try started from no lips. It made the side profiles worse on 35 head-measures, so it was not used.
- The 55 target heads were solved with every triangle counted. 33 heads moved. mod_kyle_katarn and mod_kenobi keep their presets.
- Bastila's values, with round 2's in brackets: Mouth width 0.62 (0.66), Mouth corner depth 1.12 (0.92), Mouth corner height 0.25 (0), Upper lip fullness 0.08 (0.03), Lower lip fullness 1.06 (0.94), Upper lip height -0.49 (-1.09), Lower lip height 2.31 (1.75), Cupid's bow -1.42 (-1.25).
- pfha05's Upper lip height fell from 1.91 to 0.32. That gives her KOTOR's thin upper lip.

### What still stops Bastila's width

Mouth width turns 2 to 4 slivers inside the slit at her -x corner, from a width of about 1.2. The slivers are under 1 mm across. The stretch toward the corner moves their corners by different amounts, 1.86 against 1.92 mm, and they turn over. A field that moves the corner's tip as one piece cleared her at a width of 2. It also made the 57 heads cleaner at widths 2 and 3. But it turned triangles on six heads at the wide widths their presets already use, Mouth width 3 to 6. So it belongs to the slider-end repair's own step, and the field was put back to round 2's.

### Numbers, on the split target

| Outline, median in mm | 44 painted-target heads, before | after | 11 shape-target heads, before | after |
|---|---|---|---|---|
| Middle profile | 0.35 | 0.32 | 0.34 | 0.33 |
| Profile 10 mm | 0.44 | 0.43 | 0.41 | 0.41 |
| Front | 1.21 | 0.98 | 1.29 | 1.27 |

"Before" is the default after the 17:13 fold. No head got worse on any of the three outlines.

The named heads, as middle, 10 mm and front gaps in mm:
- Bastila went from 0.30, 0.40 and 0.83 to 0.27, 0.40 and 0.64.
- pmhc04 went from 0.68, 0.42 and 0.97 to 0.68, 0.42 and 0.90.
- pfha05 went from 0.25, 0.39 and 1.30 to 0.25, 0.37 and 1.00.
- Carth, pmhc03 and sith_app did not move.

`lips verify` on the shared default finds no turned triangle on any of the 57 heads, the slit included. Against the head without lips, 8 heads read worse on the new target: comm_a_m, mod_exile_canon, n_dorakh, n_hussef, p_baodurh, pfha02, pfhc02 and pmhc03. They read the same way with round 2's presets, and this step left none of them worse.

The mouth's width: ours is now a median of 1.0 mm narrower than KOTOR's 51.5 mm. Without the lips it was 8.0 mm narrower. The corners lie 0.7 mm less deep, where they lay 4.3 mm less deep without the lips. Bastila is the exception: her mouth is 48.0 mm wide against KOTOR's 53.5 mm.

**Folded at 17:42.** The stack's page was copied over the shared `web/lips/page_r2.json`. The sliders file did not change. The page before is `$TMPDIR/kjk-lips-round3-backup-2026-11-22/page_r2.before_split.json`, and the change is logged in `$TMPDIR/kjk-slider-kit-shared-changes.md`.

### Pictures

The pictures are in `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-CR7maZ/`.
- Bastila now, mouth view, live paint: `screenshot-1795365652489-35.png`. Round 2 at the same camera: `screenshot-1795364092343-22.png`. KOTOR at the same camera: `screenshot-1795364092344-23.png`. Her upper lip is a little taller. Her bow and pointed corners are still missing, and they belong to the paint.
- pfha05 now: `screenshot-1795365652490-36.png`. KOTOR at the same camera: `screenshot-1795365652490-37.png`.
- n_zherronh, the head that moved most: `screenshot-1795365719918-42.png` and `screenshot-1795365719919-43.png`. It is clean.

## David's flat lower lip: mostly paint

Seen from the front, KOTOR's own texture laid on our current shape shows the curve under Bastila's lower lip (`screenshot-1795364092342-21.png`), as KOTOR's own head does (`screenshot-1795364092344-23.png`). Our paint draws a flat, even slab (`screenshot-1795364092343-22.png`). Carth shows the same thing: our paint is `screenshot-1795364164372-31.png`, KOTOR's texture on our shape is `screenshot-1795364164373-32.png`, and KOTOR is `screenshot-1795364164373-33.png`. In profile, our bare shape already has the rounded lower lip and the notch under it (`screenshot-1795364134038-28.png`). KOTOR's notch is a little deeper (`screenshot-1795364134039-30.png`). So the curve belongs with the paint work.

## The mouth's inside: two new measures

`lips inside` follows each lip from its crest toward the line between the lips, until the lip lies 1 mm behind its crest. The opening's height is the height between those two places. A lip's roll is the height from its crest to its own place. A lip that rounds over slowly has a tall roll, and one with a sharp edge has a short roll.

| Measure, mm | Left vs right | Two heads | Ratio | KOTOR median (10th to 90th) | Ours median | Ours minus KOTOR |
|---|---|---|---|---|---|---|
| Opening height | 0.25 | 1.25 | 5.0 | 5.25 (4.00 to 7.00) | 4.50 | -1.25 |
| Lower lip roll | 0.25 | 1.50 | 6.0 | 3.00 (1.75 to 6.75) | 4.25 | +1.25 |

These are over 53 to 54 heads. Check 1 passes. Check 3 is weak: 7 and 16 of 54 heads find themselves, as for every lip reading with two numbers a side. Checks 2 and 4 are not done. With a 2 mm threshold, our closed lips did not read on 41 heads, so the threshold is 1 mm.

So our mouths open 1.25 mm less than KOTOR's, and our lower lip rounds into the mouth over 1.25 mm more height than KOTOR's sharper edge.
- Bastila: an opening of 6.00 against 7.00 mm, and a roll of 4.75 against 5.00 mm.
- pmhc04: an opening of 2.50 against 4.25 mm, and a roll of 3.50 against 2.25 mm.
- sith_app: an opening of 2.75 against 4.75 mm, and a roll of 2.75 against 5.00 mm.

No slider sets either one yet.
## Loop 3: the bow's width and the lower lip's ends, measured (not built)

David named two new faults after loop 2. The first is that the Cupid's bow has no width control: KOTOR's bow is two distinct narrow peaks, and ours is one soft wide arc. The second is that Bastila's lower lip ends are concave on KOTOR and convex on ours. Both were measured before anything was built. This conversation stopped here because its context reached about 520,000 tokens. The next conversation starts from this note.

### The measure (`lips bowends`)

`sliders lips bowends <data> <sliders.json> <page.json> <prep dir> <out.json>` reads both features on four sources: KOTOR's painted lips (off its own texture), KOTOR's shape, our painted lips (the paint's curves with each head's paint values) and our shape.
- **The bow's peak** is, on each side, the place of the upper border's highest point from 1.5 mm out to 60% of the half width. Its distance from the middle is the bow's half width.
- **The end's fullness** is the lower lip's depth at 75% of the half width over its depth at 50%. A lip that runs straight to the corner gives 0.5. A lip that bulges out to a blunt end gives more, and one that sweeps in to a point gives less.

### What it found, over 55 heads (44 for KOTOR's paint)

| Reading | KOTOR paint | Ours paint | KOTOR shape | Ours shape |
|---|---|---|---|---|
| Bow peak, median mm from the middle (10th to 90th) | 7.25 (2.75 to 13.25) | 5.72 (1.73 to 7.04) | 7.00 (4.25 to 12.00) | 9.50 (2.00 to 14.50) |
| End fullness, median (10th to 90th) | 0.70 (0.50 to 0.91) | 0.74 (0.69 to 0.80) | 0.83 (0.70 to 0.94) | 0.87 (0.81 to 0.95) |

Bastila, right and left sides:
- Bow peak: KOTOR paint 9.5 and 11.5 mm, ours paint 2.9 and 6.4 mm, KOTOR shape 8.5 and 9.0 mm.
- End fullness: KOTOR paint 0.51 and 0.56, ours paint 0.67 and 0.71, KOTOR shape 0.64 and 0.67, ours shape 0.83 and 0.87.

### Shape or paint

- **The bow's width is mostly paint.** Our painted bow has one fixed shape: the paint's `bow()` puts its peaks at 22% of the half width on every head. So our painted peaks spread only from 1.7 to 7.0 mm, against KOTOR's 2.75 to 13.25 mm. The shape's Cupid's bow slider also has a fixed place and brings the lip forward rather than up, so the shape's peaks are not what shows.
- **The lower lip's end is both.** Our paint has no control for it, so our painted ends spread only from 0.69 to 0.80, against KOTOR's 0.50 to 0.91. Our shape is fuller at the ends than KOTOR's at the median (0.87 against 0.83), and much fuller on Bastila (0.83 against 0.64). No shape slider sets it: the corner sliders move the corner as one piece.

### The checks so far

| Reading | Left vs right | Two heads | Ratio |
|---|---|---|---|
| Bow peak, KOTOR paint | 1.50 mm | 3.50 mm | 2.3 |
| End fullness, KOTOR paint | 0.05 | 0.16 | 3.6 |
| End fullness, KOTOR shape | 0.04 | 0.10 | 2.6 |

Check 1 passes only weakly. The peak is the highest place of a noisy border, so it jumps. Before fitting anything to it, read the peak as the centre of the border's raised part (for example, the weighted middle of the border above its middle value), and read the end on the border smoothed over 2 mm. Checks 2 to 4 are not done.

## Next

In this order, as the HQ set on 2026-11-22.
1. **Prove the two readings above**, with the smoother peak and end.
2. **Paint controls, in a private copy.** Give the paint two new controls in `head_paint/src/lips.rs` (`LipShape::new`): a bow width, which moves the `bow()` peaks from 22% of the half width, and a corner point, which pulls both borders toward the opening over the outer 40% of each half, so the lip thins to a pointed, concave end. Add both to the cache key in `head_paint_gpu/src/layers/lips.rs`. Build the paint's browser module into the stack (replace the stack's `wasm/head_paint_gpu` symlink with a copy), and copy the paint data the stack serves (`served/paint` is a symlink to the shared `hq/paint`).
3. **Fit the paint's bow height, bow width, width and corner point** against KOTOR's bake in our layout. Use a border that reads the redness, not the full colour, because a lip's edge can be as light as the skin. `lip_fit`'s own border reading uses the full colour and fails on glossy and pale lips. Do not rerun the whole paint fit (decision 4). Change only these keys in a copy of `paint/lips/fit.json`.
4. **A shape control for the lower lip's ends**, if the paint alone does not reach Bastila's 0.64.
5. **Sliders for the opening's height and the lower lip's roll.** Both measures pass check 1, and both have a target: ours open 1.25 mm less than KOTOR's, and our roll is 4.25 mm against KOTOR's 3.00 mm.
6. **Not this step:** the Mouth width end repair. Bastila's missing 5.5 mm of width waits for it.

## Changed so far

- `head_sliders/src/lips.rs`: the live-head loader read the nose from `web/` and now reads it from `web/nose/`, where the nose moved on 2026-11-22. Two new commands, `lips painted` and `lips heights`, and `LIPS_HOLD` for `lips solve`, which holds the listed sliders at 0. No slider or measure changed.
- The five re-solved heads are in viewer 2's default (see above).

## How to undo

- The fold: copy `$TMPDIR/kjk-lips-round3-backup-2026-11-22/page_r2.before_r3.json` over `~/.claude/tools/likeness-fit-data/sliders/web/lips/page_r2.json`, and over the stack's `~/.claude/tools/likeness-fit/hq/parallel/lips/data/web/lips/page_r2.json`. A second copy is `/private/tmp/claude-501/-Users-david-perso-kjk/debe135c-fed7-44c5-9fc6-0c741646d240/scratchpad/page_r2.before_r3.json`. It is logged in `$TMPDIR/kjk-slider-kit-shared-changes.md` at 17:13.
- The code is only in the worktree `lips-round3` and is not committed.

## Pictures

- pmhc04, viewer 2, our live paint and KOTOR's bake on our shape at the same camera: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-CR7maZ/screenshot-1795360479176-2.png` and `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-CR7maZ/screenshot-1795360479175-1.png`.
- Bastila, the same: `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-CR7maZ/screenshot-1795361220278-3.png` and `/var/folders/sw/l_t3dnys0t7cwtp6ptyx279m0000gn/T/claude-chrome-screenshots-CR7maZ/screenshot-1795361220279-4.png`.
- KOTOR's own head against our paint without the shape sliders, front, 10 pixels per mm: `/private/tmp/claude-501/-Users-david-perso-kjk/debe135c-fed7-44c5-9fc6-0c741646d240/scratchpad/pair_p_bastilah.png` and `pair_pmhc04.png` in the same folder.
- KOTOR's textured mouths with the geometric border in red, the painted one in green and the line in blue: `/private/tmp/claude-501/-Users-david-perso-kjk/debe135c-fed7-44c5-9fc6-0c741646d240/scratchpad/painted_four.png`, and all heads in `painted_all.png`.

## Commands

```
export PATH="$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin:$PATH"
cd ~/perso/kjk/.claude/worktrees/lips-round3 && cargo build --release -p head_sliders --target-dir target-lips --bin sliders
B=./target-lips/release/sliders; D=~/.claude/tools/likeness-fit/hq/parallel/lips/data
$B lips painted $D <prep dir> out.json [head...]      # prep dir from scratchpad/prep_painted.py
$B lips heights $D $D/web/lips/sliders_r2.json $D/web/lips/page_r2.json [head...]
$B lips try $D $D/web/lips/sliders_r2.json <head> v1,...,v8
```

## Traps

- Round 2's `lips` tools read the nose from the root of `web/`. Since the nose moved into `web/nose/`, they panicked until the loader was fixed.
- The paint follows the vertices, so any lip shape slider also moves and stretches the painted lip. KOTOR's bake in viewer 2 follows our vertices too, so "KOTOR's" skin on our head is not KOTOR's own lip size. Compare against KOTOR's own head.
