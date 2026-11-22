# Brief: the lips, round 3, on David's three faults

Written on 2026-11-22 by the Face 3D Features HQ of the kjk project, for a full conversation that runs this step. The repo is `/Users/david/perso/kjk`. It serves B3 and B5 for the mouth, and part C3 for the lip paint.

Lips round 2 ran overnight without David and put a seventh feature, "Lip shape", into viewer 2's default with 8 sliders. David has now looked at it and found three faults. This step fixes them.

## What David said

> "last thing i want launched in parallel, on the mouth, which went afk without me last night:
>
> 1. Male C4 his lips are painted on the texture and i think our fit mistakenly took half of his chin as a lip, so our painted lip is huge for him.
>
> 2. bastilla's is a target that's not reached imo:
> a/ the upper lip doesn't have the cute little arch in the middle, making it seem like it doesn't reach high enough from the front
> b/ the upper lips doesn't go down low enough/isn't tall enough
> b/ both lips don't go far enough wide, bastilla's tamper into a sexy thin curve than ours can't seem to reproduce."

"Male C4" is the head `pmhc04`. "Bastilla" is `p_bastilah`. Both are the project's two main targets.

The HQ confirmed for David that viewer 2 is on the latest lips, so this step starts from what they saw.

## The goal

1. pmhc04's painted lip must stop covering part of his chin, and must look like the lip KOTOR paints on him.
2. Bastila's upper lip must get its Cupid's bow back, must get taller, and both her lips must reach wider, so they taper into the thin curve KOTOR gives her.

Nothing else about the mouth may get worse while you do it. Decision 72 is the fold rule: a result goes into viewer 2's default when no head gets worse on any measure, nothing turns a triangle at the solved values, and the close-ups are clean.

## What to read, before you build anything

1. `docs/research/head-notes/kjk-lips-round2-2026-11-22.md`. This is the step you are following, with its measure, its 8 sliders, its guard, its gaps per head, its undo steps, its traps and its own "Next" list. Read all of it.
2. `docs/research/head-notes/kjk-lips-shape-2026-11-22.md`, the first pass, whose measure misread 21 of our heads.
3. `docs/research/2026-11-21-head-measures-and-sliders-guide.md`, all of it, including section 7. It holds the method and the four checks a measure must pass.
4. `docs/research/2026-11-19-head-roadmap.md`. Read "For agents", "Working in parallel on the head", the "Now and next" block, and decisions 70, 71, 72 and 73.
5. `CLAUDE.md` at the repo root. Its writing rules apply to every reply, every note and every line you add to the roadmap. Write plain full sentences, one fact per sentence, with real numbers.
6. `crates/character_customisation/head/head_paint/src/lips.rs`, whose header explains how the lip paint finds the lips. You need it for fault 1.

## What is live right now

- Viewer 2's default carries "Lip shape" with 8 sliders and a preset for each of the 57 heads. The sliders are Mouth width (range -3 to 6), Mouth corner depth (-1.13 to 5.28), Mouth corner height (-4 to 3.94), Upper lip fullness (-1.17 to 1.63), Lower lip fullness (-0.92 to 1.91), Upper lip height (-5 to 4.62), Lower lip height (-2 to 6) and Cupid's bow (-1.84 to 2.6).
- The live data is `~/.claude/tools/likeness-fit-data/sliders/web/lips/sliders_r2.json` and `page_r2.json`. The page was last written at 01:53 on 2026-11-22, which is the strict re-solve after the turned-triangle fix, so it is the newest. Its note says 15 heads were re-solved with every triangle counted.
- The browser module in `hq/wasm/curve/head_sliders` was built at 01:31 and holds the "after" slider kind that Mouth width and Cupid's bow need.
- The median gaps to KOTOR, as the round 2 measure reads them, are 0.35 mm in the middle profile, 0.45 mm at 10 mm to the side, and 0.89 mm from the front. The pass marks are 0.35, 0.55 and 0.90 mm.

## What is known about fault 2, Bastila

The HQ read her live preset out of `page_r2.json` before writing this brief. Her solved values are these, in the order of the table above:

`Mouth width 0.656, Mouth corner depth 0.923, Mouth corner height 0.0, Upper lip fullness 0.033, Lower lip fullness 0.937, Upper lip height -1.092, Lower lip height 1.75, Cupid's bow -1.250.`

Read against what each slider means, the solve went the wrong way on all three of David's points.

- **Cupid's bow is at -1.250 on a range of -1.84 to 2.6.** The slider raises the two peaks of the upper lip above the dip between them, so a negative value flattens her bow. David's point 2a is that the arch is missing. The solve removed it.
- **Upper lip height is at -1.092 on a range of -5 to 4.62.** The slider sets how tall the upper lip is, from the line between the lips to its border, so a negative value makes it shorter. David's point 2b is that it is not tall enough. The solve made it shorter.
- **Mouth width is at 0.656 on a range of -3 to 6.** The slider moves the width 1.9 to 2.0 mm per unit, so her mouth was widened by about 1.3 mm. Round 2 measured that our mouths are 8 mm narrower than KOTOR's at the median, where KOTOR's median is 51.5 mm, and that our corners lie 4.5 mm less deep. David's point 2c is that the lips do not reach wide enough. The solve used a ninth of the width slider's upward range.

Her gaps after round 2 are 0.30 mm in the middle profile, 0.40 mm at 10 mm, and 0.96 mm from the front. The first two pass. The front, which is the view David is judging, misses the 0.90 mm mark.

So the shape she has is close to what the measure asked for. That points at the target, not at the sliders. Two candidate causes, both worth testing before anything is built.

- **The target border may not be the lip.** Round 2 reads each lip's border as the place where the lip has fallen back half way from its crest to the hollow beside it. Its own note says that this often lies in the skin under the nose, and that it is not the painted lip border. It also says that reading our border from the paint's border rows was tried and rejected, because on KOTOR's heads the painted border lies 2 to 6 mm inside the geometric one. If the geometric border sits above Bastila's real lip, then a taller upper lip and a higher bow both look like errors to the measure, and the solve will remove them. Measure this on her before you believe it.
- **The guard may be refusing her width.** The guard tries shares of the move from 1 down to 0.125 and keeps the cheapest try with no turned triangle outside the slit and no outline worse than before. Round 2 also recorded that Mouth corner height at its top end of 3.94 turns 2 triangles on Bastila, 12 mm out on the lower lip, and that Mouth width turns 1 or 2 thin triangles at its own ends on Carth, old_w_f and pmhc04. Find out whether Bastila's width move was cut by the guard, by the cost, or by a turned triangle, and say which.

## What is known about fault 1, pmhc04

The HQ read the lip paint's fit data before writing this brief. These are facts, not a diagnosis.

- The lip paint finds the lips from four curves of 43 anchors each, in `head_paint::lips`: the upper border, the lower border, and the upper and lower edges of the opening. They follow our mesh's vertices, so they move with any slider that reshapes the lips, and they were read once on the median of KOTOR's 57 bakes. The x > 0 half is the mirror of the x < 0 half.
- The paint's per-head fit is `~/.claude/tools/likeness-fit-data/paint/lips/fit_all.json`. pmhc04 is marked `bearded: true`, and its `colour_gap`, `kotor_lip_read` and `natural_gap` are all null, which means the measure refused to read his lip off KOTOR's bake.
- Because of that, his fitted values are the sliders' plain defaults: Upper lip size 0.0 mm, Lower lip size 2.5 mm, Cupid's bow 0.0 mm. Across the 57 heads, the fitted Lower lip size has a median of 2.71 mm and reaches 5.0 mm, so his 2.5 mm is not unusual on its own.
- Seven heads are marked bearded: mod_keanu, mod_kenobi, mod_kyle_katarn, n_admoffh, n_zezkaiellh, old_b_m and pmhc04. Whatever you fix for pmhc04 should be checked on the other six.
- David's own words are that the fit took half of his chin as a lip. The paint follows fixed vertex rows, so if the likeness fit placed pmhc04's lip rows low, onto his chin, the paint lands on his chin however well its sliders are fitted. That is the first thing to test, and it is a different fault from a badly fitted slider.

Three candidate causes, to separate by measurement:
1. The likeness fit put pmhc04's lip border and opening rows too low on the head, so the painted lip starts on his chin.
2. The fit is right and the paint's four anchor curves, read on the median of 57 bakes, do not suit his mouth.
3. The fit and the curves are right, and the fault is the bearded fallback to the default Lower lip size of 2.5 mm.

Separate them by comparing where our painted lip lands against where KOTOR paints his lip in his own bake, in our layout. His KOTOR bake is the reference. Measure it, do not judge it by eye alone.

## The steps

1. **See both faults first.** Open viewer 2's default on your own port. Take close-ups of pmhc04 with his paint on, from the front and three-quarter, with the hair off, and of Bastila with her paint on, from the front. Put KOTOR's own head beside ours at the same camera and scale. Confirm that you can see what David sees, and say so in your own words. If you cannot see one of the faults, say that too and stop for the HQ.
2. **Fault 1, find the cause.** Work through the three candidates above with measurements against pmhc04's KOTOR bake. Report which one it is, with the numbers, before you fix anything. Check the other six bearded heads for the same cause.
3. **Fault 1, fix it.** Fix the cause you found. If the cause is the likeness fit's rows, do not refit the head: report it to the HQ, because a refit touches every feature and David has to agree. If the cause is the bearded fallback, give the bearded heads a reading that works, or set them by hand the way `~/.claude/tools/likeness-fit-data/paint/lips/overrides.json` already does for Kreia, old_w_f and old_w_m, and say which you chose and why.
4. **Fault 2, test the target.** Measure, on Bastila and on KOTOR's own mesh, where the round 2 border rule lands against where her lip really is. Do the same on five more heads, including pmhc04, Carth and pfha05. If the rule lands above her lip, propose the rule that does not, and prove it with the guide's four checks before you solve anything with it.
5. **Fault 2, reach the three things David named.** Her bow, her upper lip's height and both lips' width. Say for each one whether it was the target, the guard, the cost, a turned triangle, or a slider's range that stopped it. Fix each in its own cause. If a slider's range is the limit, widen the range and draw its new ends clean. If the smoothing is erasing the bow, the "after" slider kind exists for exactly that and Cupid's bow already uses it.
6. **Re-solve and guard.** Re-solve the heads your change affects, with every triangle counted, which round 2 did with `LIPS_STRICT=1`. Then run `lips verify` on the current default and report that no head turns a triangle, the slit included, and no outline is worse than before.
7. **Look at it, then fold it or stop.** Close-ups of pmhc04 and Bastila first, then the heads that moved most, closed and in lip shapes 3 and 4, in viewer 2's "In game" light with the hair off. If it is clearly better by decision 72, make it viewer 2's default, delete what it replaces, and write how to undo it. If it is not, stop and report. Two to four loops at most. Do not chase perfection.

## Decisions the HQ has put to David

David is being asked these separately, from round 2's own open list. Do not wait for the answers, and do not decide them yourself. If one of them blocks you, say so and the HQ will chase it.

1. Whether mod_kyle_katarn and mod_kenobi stay in the lip test set. Our Kyle Katarn has nearly closed flat lips whose width reads 5 mm, and mod_kenobi has a beard over KOTOR's mouth.
2. Whether sith_app's open mouth gets a reading that works when the inside is only 2 mm deep, or whether its 1.11 mm front gap is accepted.
3. Whether the lip sliders' far ends get repaired or narrowed.
4. Whether the paint's lip fit is rerun on the new lip shapes, and by whom.
5. Whether the geometric lip border stays the target, which is the question your step 4 answers with numbers.

## What you own, and what you may not touch

- **You own the lips.** That is `lips.rs` in `head_sliders`, and the lip data folder `~/.claude/tools/likeness-fit-data/sliders/web/lips/`.
- **The lip paint is not yours by default.** `head_paint/src/lips.rs` and `~/.claude/tools/likeness-fit-data/paint/lips/` belong to the paint track, and no paint conversation is running right now. You may read them freely. You may change them for fault 1, and if you do, log the change in `$TMPDIR/kjk-slider-kit-shared-changes.md` with the time, and tell the HQ in your report.
- **Two other conversations are running.** `lid-thickness` owns the crate `head_eyes` and the files `eyes.rs` and `eye_curves.rs`. `nose-brow-front` is building front-view measures for the nose root and the brow in a file of its own. Do not edit their files.
- **Do not change `nose.rs`, `brow.rs` or `measure.rs`'s `OUTLINES`.** Editing those changes the rows every head's presets were solved against and would silently invalidate the solved presets in viewer 2.
- **Do not change the rest of the shared kit** (`lib.rs`, `feature.rs`, `maker.rs`, `set.rs`, `heads.rs`, `mesh.rs`, `bin/sliders.rs`, `head_sliders/Cargo.toml`) or `hq/viewer2/` without telling the HQ first. Round 2 already added the "after" kind to `set.rs` and `solve.rs`, so that part is done.
- The neck's rim never moves, decision 68. Ask David, through the HQ, before anything that would change the shared base mesh's topology.

## How to work

- Get your own worktree and your own port. Make a worktree under `.claude/worktrees/` on a branch off `character-customisation`, then run `sliders/serve_feature.sh lips <worktree>`. It prints every command with the paths filled in, and takes the next free port from 8770 upward. Do not use port 8765; that is David's own viewer. Say which port you used.
- Round 2's commands still work, and they are listed at the end of its note, including `lips make`, `lips solve`, `lips ends`, `lips borders`, `lips ourcols` and `lips verify`. For cargo, put `$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin` first on the PATH.
- Round 2's traps are real and they cost it time. Other conversations break the crate's build while they edit it, and a failed build leaves the old binary in place, so check every build's result. The live head changes under you. A vertex the smoothing keeps is skipped by most slider makers, and the mouth's corners have such vertices. The guard's slit rule once hid real turned triangles, so count every triangle.
- Write anything heavy to compute in Rust, decision 53. Python is only for reading files, preparing inputs and gluing steps together. Run it as `.venv/bin/python -I` from `~/.claude/tools/likeness-fit/`.
- Test on the base head and the 57 KOTOR test heads only. Never on random slider settings.
- Sub-agents only as judges of pictures, on Fable, with a tiny prompt and the picture paths. Do the research, the browser checks and the code reading yourself.
- Look at every picture yourself before you report it.
- Do not run `git clean -xdf` in the head-paint worktree. It holds 829 MB of viewer reference data that git ignores.
- You do this task without asking for a go-ahead. Stop for the HQ only when something goes against this brief, or when a choice would change what is being built.
- At about 750,000 tokens of context, write a handoff and tell the HQ.

## What to report

Message the HQ when you finish, or when you are blocked. Start with the verdict in one or two plain sentences: whether pmhc04's painted lip and Bastila's three faults are fixed, and whether it went into viewer 2's default. Then give:
- the cause of pmhc04's oversized painted lip, with the numbers that prove it, and what you changed;
- for each of Bastila's three faults, what stopped it and what you did;
- her new solved values next to the ones in this brief;
- the gaps to KOTOR before and after, for pmhc04, Bastila, Carth, pmhc03, sith_app and pfha05 by name, and as a median over 57;
- the count of turned triangles from `lips verify` on the current default;
- whether any other head got worse, and on which measure;
- the close-ups, as full paths, with pmhc04 and Bastila named first;
- your port, and how to undo everything you changed.

Write a note as you go into `$TMPDIR/kjk-lips-round3-2026-11-22.md`, in the shape of `docs/research/head-notes/kjk-lips-round2-2026-11-22.md`: what is still broken first, what changed in the measure, what changed in the sliders, the solve and the guard, what was seen, what was not checked, the pictures, how to undo, the commands, the traps, and what comes next. When the step is finished, copy the note into `docs/research/head-notes/` and this brief into `docs/research/head-briefs/`, and commit them onto your branch. Add a line to the roadmap's "Now and next" when you start, and update it when you finish.
