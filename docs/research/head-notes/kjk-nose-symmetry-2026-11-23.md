# The nose's left-to-right symmetry

This note was written on 2026-11-23 by the conversation `nose-lower`. It covers the symmetry work only, under roadmap decisions 78 and 79. The tip rebuild, which came out of the same conversation, has its own note: `kjk-nose-lower-2026-11-22.md`. Both share the branch `nose-lower` and the worktree `.claude/worktrees/nose-lower`.

## Verdict

The symmetry pass is built and measured. It brings the nose tips of the six heads it was checked on from 0.62 to 2.61 mm of left-to-right difference down to 0.20 to 0.33 mm. That is under the 0.8 mm bar, and close to KOTOR's median of 0.18 mm. It is off by default, and nothing is folded into viewer 2.

It has a cost to the nose's shape, and the cost is mixed. The base outline seen from below gets clearly better, and the wing width gets a little worse. That is set out under "What the pass costs" below, with the heads that got worse. It also moves the tip's front outline by 0.25 to 1.10 mm, which matters to the tip rebuild.

Measured: everything under "What the pass buys" and "What the pass costs". Not yet measured: the pass on all 57 heads in viewer 2 (only six were read there), and the folds it might make at slider ends. Still a plan: the fold into viewer 2, which the HQ decides.

## The story in order

1. **David's observation.** On a sheet of Kreia, Bastila, pmhc04 and Bao-Dur in viewer 2's light, David saw that the tips look lopsided on most of our noses, where KOTOR's are symmetrical.
2. **The measurement.** Each tip was mirrored about its own best vertical line, and the difference between the two sides was read over the tip (`scratchpad/asym2.py`). The 95th percentile of that difference is the head's asymmetry. KOTOR's median is 0.18 mm and ours is 1.15 mm. Ours was worse on 54 of the 57 heads.
3. **Where it comes from.** The base head alone reads 0.29 mm, and every head's start shape (the fit with every feature taken out) reads 0.29 to 0.45 mm, so the base head and the fit are clean. Putting only the nose's slider values on the base head brings back the whole 1.1 to 1.5 mm. So the nose sliders do it. The tip sliders are the worst: Tip width, Tip bluntness, Tip projection's low end, and the ends of Nose length and Wing height.
4. **The midline bump fault, and decision 78.** The slider maker (`maker.rs`) mirrors each bump onto the other side of the face, but it left a bump within 1 mm of the midline unmirrored. The tip's only midline bump sits 0.71 mm to one side. Decision 78 makes such a bump symmetrical (commit 5298b799). David said "yes defo real fix". The fix is correct and cheap. Re-solving the nose's presets took 10 seconds, the presets moved by a median of 1.6 mm in the built heads, the scorecard went from 37 to 39 of 57 noses made, and Tip projection, Tip bluntness and Wing width reach their ends without repairs. But it barely changed the tips: Kreia went from 1.61 to 1.58 mm and Bastila from 1.11 to 0.96 mm.
5. **The real cause: the head mesh's vertex layout.** Our 4,750-vertex mesh is not laid out mirror-symmetrically. Within 15 mm of the tip there are 64 vertices on one side and 69 on the other, and a vertex's mirror image lies a median of 1.18 mm from the nearest real vertex. A bump that is symmetrical by construction keeps the tip symmetrical when it pushes the skin forward 3 mm (0.43 mm against the base's 0.44). It gives 1.05 mm of asymmetry when it slides the skin up 3 mm. When a slider slides skin along the surface, the triangles between the moved vertices take a shape that depends on where the vertices lie. The tip sliders slide the most skin. The tool is `examples/nose_symmetry.rs`.
6. **The three ways out, and David's choice.** (a) A mirror-symmetrical layout for the mesh. That is the real fix, but it touches the texture places, the rig's weights, the lid edges and every feature's fields. (b) Refine where sliders slide skin. (c) Restrict sliders to pushing skin forward and back. David chose the middle road: "on the nose, happy with refining the sliders, i don't need it to be perfect, just to not look SO asymetric". That is decision 79. Refining the mesh itself turned out to cost nearly what (a) costs, because the vertex count is built into the kit (the eye centre rings sit at fixed vertex numbers in `measure.rs`, `eye_curves.rs`, `eyes.rs` and `solve.rs`). So the HQ chose a symmetry pass after the sliders, which adds no vertices.
7. **The bar.** A ladder of tips in viewer 2's light (`scratchpad/ladder/ladder.png`) showed that tips up to 0.84 mm read as even, Bastila's 1.20 mm shows a lopsided notch, and Kreia's 1.61 mm plainly leans. The HQ accepted 0.8 mm. 34 of our 57 heads were over it.

## How far the fault spread, across features

Each feature's slider values alone were put on the base head, and the whole face was read on a 1.5 mm grid, in five regions, against the base head's own floor (`scratchpad/face.js` and `faceasym.py`, all 57 heads). In the 95th percentile of the left-to-right difference, median over heads:
- The nose raises the nose region from 0.35 to 0.73 mm and the chin from 0.75 to 1.07 mm.
- The lips raise the chin and jaw from 0.75 to 1.06 mm and the nose region from 0.35 to 0.50 mm.
- The brow raises the brow from 0.80 to 1.01 mm.
- The jaw (0.75 to 0.82 mm at the chin) and the cheeks (0.74 to 0.78 mm) add little.
- The eyes and the skull add nothing.

Ours as shown is less symmetrical than KOTOR's on 53 of 57 heads at the lips, 37 at the chin and jaw, 35 at the nose, 31 at the brow and 20 at the cheeks. Since the layout is the cause, these numbers measure how much each feature slides skin. The pass is the nose's only, under decision 79. Using it for the lips or the brow is a separate decision.

## The symmetry pass

`src/nose_sym.rs`, commit d3533e3b. After the sliders and the smoothing, and before the eye press, each vertex of the nose moves along its normal by half the gap between it and the mirror image of the other side's surface. This repeats 4 times. The mirror image is found with a nearest-triangle search on a 3 mm grid. The mirror plane is x = 0 in the head's frame of the eyes (`Frame::head()`).
- **Where it acts.** Fully within 16 mm of the midline, from 20 mm to 56 mm below the eye line, and more than 15 mm in front of the eyes' centre. It fades to nothing over 5 mm beyond those bounds. So it stays below the eye line and above the upper lip.
- **Where it runs.** In `SliderSet::build` (`set.rs`), which the viewer and the tools build heads with, and in `Evaluator::positions` (`solve.rs`), which the solver measures. Both run it at the same point, so the solve measures the surface that is shown. It runs only when the set has nose sliders (zone "nose").
- **How it is switched on.** It is off unless `NOSE_SYM=1` is set when the tools run, or `NOSE_SYM_BUILD=1` when the browser module is built (`sliders/build_wasm.sh` with that variable set). To fold it, the switch becomes on by default and the shared browser module is rebuilt.
- **Its cost in time.** The nose's presets solve in about the same 10 seconds with it on.

## What the pass buys

Read in viewer 2 on port 8792 (the stack `hq/parallel/nosesym`, with the module built with the pass, and the nose's 14 bump sliders made with decision 78). Asymmetry of the tip as shown, before and after the pass:
- Kreia: 1.47 to 0.20 mm.
- Bastila: 1.11 to 0.33 mm.
- Kavar: 2.61 to 0.24 mm.
- Commoner W female: 1.67 to 0.20 mm.
- pmha05: 0.82 to 0.24 mm.
- pmhc04: 0.62 to 0.22 mm.

All six are under the 0.8 mm bar. Only these six were read. The other 51 heads have not been read with the pass.

Pictures, from the front in viewer 2's light, each with the same picture mirrored next to it so shading from the light can be told from shape. Today and its mirror image differ at the tip. With the pass, the two match apart from the light's highlight:
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/symp/sym_p_kreiah.png`
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/symp/sym_p_bastilah.png`
- `/private/tmp/claude-501/-Users-david-perso-kjk/47091ae1-1a94-47a6-8891-c63b99eaaa1b/scratchpad/symp/sym_n_mastkavarh.png`
- Three-quarter views, today and with the pass, in `sym_<head>_three.png` in the same folder.

## What the pass costs

The nose's presets were solved twice with the 14 bump sliders made under decision 78, once with the pass and once without (`sliders nose presets` in the `nosesym` data folder, pages in `data/nose/page_sym_off.json` and `page_sym_on.json`). The scorecard made 39 of 57 noses without the pass and 38 with it. Per measure, the median gap to KOTOR without the pass, then with it, then how many heads got worse and better by more than 2% of the measure's pass mark:
- Base outline from below: 0.78 to 0.59 mm. 7 heads worse, 44 better. This is the clearest gain.
- Tip roundness from the side: 0.14 to 0.11 mm. 15 worse, 28 better.
- Tip width: 0.23 to 0.20 mm. 17 worse, 25 better.
- Width at the wings: 0.35 to 0.50 mm. 28 worse, 20 better. This is the clearest loss. The worst are Terena Adare (1.10 mm worse), Elder A male (1.05 mm) and pmha06 (0.85 mm).
- Outline from the front: 0.66 to 0.69 mm. 35 worse, 13 better.
- Tip bluntness from below: 0.75 mm either way. So the pass does not blunt the tip.
- The other measures change by 0.05 mm or less at the median. Single heads move both ways. The largest losses are Elder A male's tip turn (2.3 degrees worse) and Elder B female's flare (2.1 mm worse).

So the pass is not "no head worse". It would not pass decision 72's rule as it stands. The likely cause of the wing loss is that the wings' outer edges sit 16 to 21 mm from the midline, where the pass fades out, so the pass pulls on one part of the wing and not the rest. That has not been checked.

## Round 2: the pass's zone widened past the wings

The pass's full zone was widened from 16 mm to 22 mm of the midline (`X_FULL` in `nose_sym.rs`), so it covers the whole wing instead of fading out across it. The presets were solved again with it on (`data/nose/page_sym_on22.json`). The scorecard made 42 of 57 noses, against 39 without the pass and 38 with the 16 mm zone. Against the solve without the pass, per measure (median gap without, then with, then heads worse and better by more than 2% of the pass mark):
- Width at the wings: 0.35 to 0.30 mm, 24 worse and 24 better. The 16 mm zone's loss is gone at the median. pmha06 (1.70 mm worse), Elder A male (1.45 mm) and Meetra (0.95 mm) are still worse.
- Base outline from below: 0.78 to 0.59 mm, 7 worse and 47 better.
- Tip width: 0.23 to 0.17 mm. Bridge height: 0.25 to 0.21 mm. Root dip: 0.10 to 0.07 mm. Flare: 0.32 to 0.30 mm.
- Outline from the front: 0.66 to 0.68 mm, 36 worse and 14 better. This is the one outline that gets a little worse.
- Tip bluntness from below: 0.75 to 0.78 mm, 29 worse and 19 better.
- The worst single losses are Elder A male's tip turn (2.0 degrees), Elder W male's flare (1.9 mm), Zez-Kai Ell's base outline (1.35 mm) and the high-detail Female A1's bluntness (1.2 mm).

The 22 mm zone is the one committed. Its symmetry in viewer 2 has not been read yet, because the browser module on port 8792 is still built with the 16 mm zone. Rebuild it with `NOSE_SYM_BUILD=1 sliders/build_wasm.sh head_sliders <stack>/wasm/curve/head_sliders <worktree>` before reading it. The single heads moving both ways means it still would not pass decision 72's "no head worse" as written. Whether the gains outweigh that is the HQ's and David's call.

## The tip's front outline moves

The tip rebuild solves against the tip's outline from the front. The pass moves that outline by 0.39 mm on Kreia, 1.10 mm on Bastila, 0.50 mm on Kavar and 0.25 to 0.29 mm on the other three. Against KOTOR, the outline's gap goes from 1.61 to 1.70 mm on Kreia, 1.20 to 0.76 mm on Bastila and 0.94 to 0.87 mm on Kavar. So the tip rebuild must solve with the pass on (`NOSE_SYM=1`), or it solves against a surface that is not the one shown.

## Next steps, for whoever continues

1. Read all 57 heads with the pass in viewer 2 (`scratchpad/depth.js` and `asym2.py` on port 8792), and count how many stay over the 0.8 mm bar.
2. Rebuild the browser module with the 22 mm zone and read its symmetry in viewer 2, on the six heads and then on all 57.
3. Check every nose slider at both ends with the pass, and the pairs' corners, for folds and creases, in close-ups.
4. Hand the result to the HQ for the fold. The fold turns the switch on by default and rebuilds the shared browser module. It has to land together with decision 78's remade sliders and the re-solved presets.

## Files this work touched

- `src/maker.rs`: decision 78's midline bump.
- `src/nose_sym.rs` (new), and the one-line hooks in `src/lib.rs`, `src/set.rs` and `src/solve.rs`. `lib.rs`, `set.rs` and `solve.rs` are shared kit files.
- `examples/bump_centres.rs`, `examples/nose_symmetry.rs`, `examples/tip_section.rs`.
- `docs/research/2026-11-19-head-roadmap.md` (decisions 78 and 79, numbered provisionally) and `docs/research/2026-11-21-head-measures-and-sliders-guide.md` (the threshold trap).
- `src/nose.rs` got the hollow reading behind `NOSE_HOLLOW` earlier (commit fc09691e). It is now the tip rebuild's.
- Outside git: the stack `hq/parallel/nosesym` on port 8792, with its own `viewer2.js` and `sliders.js` copies. They add `noseCloseUp`, `sceneK`, `kotorGroup`, `buildFrom` and `startOf` for the probes. The stack `hq/parallel/nose` on port 8774 now belongs to the tip rebuild. Its `web/nose/sliders_r4_root.json` is the live file again.

## Round 3: the pass and Tip fullness together (2026-11-23, the conversation `nose-fold`)

This round was briefed to make the symmetry pass and Tip fullness foldable together. Nothing is folded into viewer 2. The result is on port 8793 (stack `hq/parallel/nosefold`), whose browser module is built with the pass. `?nose=live` there shows viewer 2's live nose with the pass, and port 8775 `?nose=live` shows viewer 2's live nose without it.

### What is still broken, first

- **Decision 72 as written is not met, by either piece or by the two together.** Every measure was read on viewer 2's own build of all 57 heads (`sliders nosetip grade`), on 26 measures: the kit's 14 proportions and 3 outlines, the side profile's three scores, the base's six lines and the tip's outline. Against live, every one of the 57 heads reads worse than 2% of a pass mark on at least one measure with both pieces together. The pass alone makes all 57 heads worse somewhere, and Tip fullness alone, as it is on the branch, makes 46 worse. The losses are mostly small, but the largest are not. The bridge bend is worse on 44 heads, the side profile on 44, the outline from the front on 40 and the base's lower line on 41. The worst single losses are pmhc04's profile swing (0.35 mm, 88% of its mark) and Elder A female's bend (0.36, 51%).
- **Two of the measures move in steps.** Nose length and the crease top are read on a 0.25 mm grid, so one step is 17% and 12% of their marks. Decision 72's 2% cannot be met on them by any change that moves them at all.
- **The ends and corners of the lower nose still fold, as before the pass.** See "Folds" below.

### What the round changed

1. **The pass no longer turns triangles.** At live values it turned 118 triangles on 12 heads, in the crease above the wing on one side of the mesh (triangles 4852 to 4893). After each round, the vertices of a turned or folded triangle and their neighbours now slide along the skin toward their neighbours' middle, up to 40 times, until the triangle faces the way it did. This changes the layout there and not the shape. No head gains a turned triangle from the pass now, from 20 to 100 untangle steps alike, and the tip's lopsidedness is unchanged. Averaging the moves with their neighbours' and capping the moves by edge length were tried first and failed: the first lost the symmetry and the second turned more triangles. Commit 2a317f3e.
2. **Tip fullness's ends were repaired.** With the pass on, its first shape turned 73 triangles on 7 heads at -4 and 8 on 3 heads at 6. Its push now fades out from 5 to 10 mm across instead of 8 to 13 mm, and moves only skin facing at least 45% forward, full at 95%, instead of 15% and 65%. At the solved values its low end turns 2 triangles on Terena Adare and its high end none.
3. **The lower nose and the bridge were solved again with the pass on**, held to viewer 2's live heads on all 26 measures with a penalty for any measure worse than live (`LIVE_DUMP`). The root keeps its live values. The solve runs the pass once on the whole head, as viewer 2 does. Its head at live values lies within 0.03 to 0.12 mm of viewer 2's on 95% of the nose's vertices.

### The 22 mm zone read in viewer 2 on all 57 heads

The tip's lopsidedness was read with `asym2.py` on depth grids cast in viewer 2 (port 8793 `?nose=live` against port 8775 `?nose=live`). The median falls from 1.15 to 0.24 mm, against KOTOR's 0.18 mm. 38 heads were over the 0.8 mm bar before and none are after. No head gets more lopsided. On the six heads of round 1: Kreia 1.61 to 0.24 mm, Bastila 1.20 to 0.32, Kavar 3.36 to 0.23, the female Commoner W 2.03 to 0.20, pmha05 1.34 to 0.20 and pmhc04 0.61 to 0.22. These grids were cast before the untangle, which changes the layout in the crease and not the tip.

### The two together, against live and each piece alone

Medians over the 57 heads in viewer 2's build, live first, then Tip fullness alone, then both together:
- Lopsidedness of the tip (on the mesh): 1.13, 0.90, 0.21 mm. Heads over 0.8 mm: 38, 33, 0.
- The tip's outline from the front: 0.83, 0.53, 0.70 mm. Both together gain less than Tip fullness alone, because the narrower push and the hold on every measure leave it less to do.
- Heads with a hollow beside the tip of 0.15 mm or more: 11, 3, 2. Zez-Kai Ell and Bao-Dur keep theirs.
- The base's outline from below: 0.96, 1.08, 0.79 mm.
- The wing line from the side: 1.34, 1.21, 1.15 mm.
- Losses: the bridge bend 0.157 to 0.178, the side profile 0.23 to 0.28 mm, the outline from the front 0.67 to 0.71, the base's lower line 0.42 to 0.51 mm.
- Turned triangles at the solved values: one head gains one (the Exile, canon mod).

### The three heads the pass made worse

- Elder A male's tip turn: live 0.74 degrees from KOTOR, the pass alone 2.28, both together 1.26. Still 0.52 degrees worse than live, 9% of its 5.85 mark.
- Elder W male's flare: live 0.75 mm, the pass alone 0.95, Tip fullness alone 1.90, both together 1.07. Still 0.32 mm worse, 10% of its 3.04 mark.
- pmha06's wing width: live 2.80 mm, the pass alone 2.60, Tip fullness alone 5.40, both together 2.55. Repaired.

### Folds at the slider ends and corners

`sliders nosetip corners` puts each of the 10 lower-nose sliders at both ends and each pair at its four corners, 200 settings, on all 57 heads at their solved values. With the pass, 1 of 200 settings turns no triangle on any head, and without it 2. Over the 20 ends the count is 1,526 triangles with the pass and 1,492 without. Over the corners the pass turns fewer: 33,217 against 36,442. So the pass does not change the ends' fault, which is the board's known item for the nose. The worst ends are Wing width low (40 heads, 364 triangles), Tip projection low (41 heads, 296) and Wing flare high (13 heads, 139). The lists are in the scratchpad's `corners_on.txt` and `corners_off.txt`.

### Files

- `src/nose_sym.rs`: the untangle, and `held`, which lets a tool run the pass once on a whole head.
- `src/nose_tip.rs`: Tip fullness's new bounds (`FULLNESS`), and the commands `grade`, `passtest` and `corners`, and the solve's hold to live (`LIVE_DUMP`).
- Outside git: the stack `hq/parallel/nosefold` on port 8793, with `nose/sliders_r6_fold.json` and `nose/page_r6_fold.json`, and a second module built without the pass in `wasm/curve_nopass`. The scratchpad is `/private/tmp/claude-501/-Users-david-perso-kjk/16f86bbf-732d-4aa5-a809-609b47889d99/scratchpad/nf/`, with `solve.sh`, `dump.mjs`, `cmp.py`, the grades `g_*.json` and the solve `s_c3b.json`.
