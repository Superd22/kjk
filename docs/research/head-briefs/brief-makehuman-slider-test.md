You are starting a test in the kjk project's head customizer. David, the user, starts you himself, and you work with him directly, with no HQ in between. You have no context from the conversation that wrote this brief.

The head work is in the worktree `/Users/david/perso/kjk/.claude/worktrees/head-paint`, on the branch `character-customisation`. Every path below is relative to that worktree unless it starts with `~`.

## Why this test exists

On 2026-11-25 David asked whether to bring MakeHuman back, because the slider work kept hitting roadblocks. A review answered him, and he then set two rules.

His first rule is roadmap decision 82: "It's a HARD requirement for me that we can reach for example male A3's face by moving slider when we have something that looks like male A4". The review had found that every preset in viewer 2 is a per-head start shape plus slider values, so nothing yet proves what the sliders reach from one shared base.

His second rule is roadmap decision 83: "Models are not amazing at vision, they don't really know what a brow edge is, or how it's supposed to move, or what should draw along and what shouldn't". So a model must not invent what a slider moves. MakeHuman's 180 sliders were shaped by an artist, they are on disk, and they fit our 4,750 vertices.

This test answers two questions with pictures and readings.
1. What do today's sliders reach when every head is built from the shared base and slider values only?
2. Are MakeHuman's sliders a better source of slider shapes than ours, by how they feel to David and by how close they get to KOTOR?

The nose is the control, because David validated our nose on 2026-11-24. The mouth is the trial, because the lips have not been through version 4 of the method.

## Read first, in this order

1. `docs/research/head-notes/kjk-slider-review-2026-11-25.md`, all of it. It is the review.
2. `docs/research/head-notes/kjk-slider-review-makehuman-2026-11-25.md`, sections 3 and 4. Section 4 says how to load MakeHuman's sliders, lists their names by zone, and gives the units, the frame and the scale.
3. `docs/research/head-notes/kjk-slider-review-road-to-game-2026-11-25.md`, section 2, for what a start shape holds and where the code adds it.
4. `docs/research/2026-11-19-head-roadmap.md`: "For agents", "Working in parallel on the head", and decisions 47, 71, 80, 81, 82, 83 and 84.
5. `docs/research/2026-11-24-head-measure-system-proposal-v4.md`, sections 4, 9 and 10.
6. `docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, from "The local nose" to the end, for the nose's readings and its ends test.
7. `CLAUDE.md` at the root of the kjk repo, for how to write anything a person reads.

## What is already known

- **The shared base.** It is `~/.claude/tools/likeness-fit-data/sliders/input/base.bin`, which is FLAME's average head on MakeHuman's mesh. The jaw and the top of the face each add a fixed base movement that is the same on every head ("Jaw base" and "Top base"). Those are allowed. The nose has none.
- **The start shapes.** `web/starts_all.bin` holds 57 heads of 4,750 vertices. Each start is the head's old FLAME fit, with the "own shape" of the nose, the jaw, the brow, the cheeks and the eyes taken out, and the old eye shape pasted on. Inside those five zones a start keeps the head's broad proportions. The lips, the mouth, the skull, the ears, the neck and the back of the head belong to no zone, so there the start holds the head's whole fitted shape. It is made by `sliders all-features starts` (`head_sliders/src/bench.rs`, `all_starts`), and viewer 2 builds every head on it (`tools/viewer2/sliders.js`).
- **Every preset was solved on top of a start.** The nose's targets are `fit - root`, the jaw's are `(fit - start) + (live - rest)` and the top of the face's are `target - start`. Removing the starts means solving every value again.
- **MakeHuman's sliders.** Load them with `Head` from `~/.claude/tools/likeness-fit/head.py`. `head.dense(t)` gives a target as offsets in metres on our vertex numbers, in our axes. Multiply the offsets by 0.96, because MakeHuman's head is larger than our base. A slider's value runs from -1 to 1, and it uses the increase target when positive and the decrease target when negative, never both. Of the 194 sliders in that file, 14 are our own early eye controls and are left out.
- **The earlier fit was not fair.** On the 57 KOTOR heads the set of 194 left 1.00 mm on the face against 0.70 mm for FLAME's raw shapes. That fit had no pull toward small values and let both sides of one slider be on together. It also let the 17 head shape sliders raise the skull under KOTOR's hair, which made pointed skulls.
- **Nobody has checked MakeHuman's sliders at their ends.** Whether they crease, turn triangles or tear the nostrils at -1 and at 1 on our base is not known.

## The steps

Do them in order. Go to David only where a step says so, or when something goes against this brief.

1. **Size the start shapes.** For all 57 heads, measure how far the start is from the shared base, per zone, in millimetres, as a median and a maximum. Make one sheet that shows it as colour on the head, for six heads that include pmha03, pmha04, pmhc04 and Bastila. This is the size of what sliders will have to carry.
2. **Today's sets without the starts.** Build all 57 heads as the shared base, the fixed base movements and today's slider values, with no start shape. Then solve the nose's values again from the shared base against the nose's own targets, and build again. Read the nose with the readings of the nose note (the root-top kinks, the trough, the shading, the identity test and the turned triangles). A feature's target includes where the feature sits on the head, and the start used to carry that. So read the nose twice, once in place on the head and once lined up on itself, and report both.
3. **MakeHuman's sliders as a set in the kit's format.** Write a packager that turns the 180 sliders into the slider files viewer 2 reads, grouped by the zones of the MakeHuman note. Serve them from a stack of your own, on a port of your own, as tabs. Nothing changes in David's viewer on port 8765.
4. **The ends, before David looks.** Set each MakeHuman nose and mouth slider to -1 and to 1 on the shared base, alone, and then in the pairs whose movements meet. Read the crease angle, the turned triangles, how far the slider moves skin from the place it is named for, and the left to right difference. List every slider that breaks, with a picture, before David opens the tab.
5. **David plays.** Give David the URL, the list of sliders that break, and the nose tab first. Ask him for free play and one line on the group, plus any slider he wants to name. Then the mouth tab. One feature at a time. He is never asked to copy a head.
6. **Reach on the nose.** For each of the 57 heads, solve the values from the shared base against the nose's targets, for three sets: our 25 nose sliders, MakeHuman's 21 nose sliders, and both together. For MakeHuman's, use one signed value per slider, a range of -1 to 1, and a pull toward 0. Report how many values sit at a limit. Run it once more with the range widened to 1.5, only to learn whether the range is the limit. Score all three with the same readings as step 2, and run the ends test of the nose note from the neutral head.
7. **Reach on the mouth.** The same three sets: today's 12 lip sliders, MakeHuman's 22 mouth sliders, and both. The lips have no cleaned targets and no proven fault readings yet. Use the lip readings in `head_sliders/src/lips.rs` and the surface gap to KOTOR in the mouth zone, and say plainly in the report that these are weaker than the nose's readings.
8. **What could carry the start shapes.** Fit each head's start minus the shared base with MakeHuman's head shape, forehead, cheek, neck and ear sliders and its 16 macro targets. Use the bald references of decision 71 for the skull, so that hair cannot pull the skull up. Fit it again with FLAME's first 10, 20 and 40 shapes as a yardstick. Report what is left per zone. Build nothing from it. This step only measures.
9. **Report to David, one feature at a time.** Start with the nose. Show KOTOR next to each of the three sets on all 57 heads, with the broken heads first, then the ten worst by the readings, then pmha03, pmha04, pmhc04 and Bastila. Then ask the one question the test exists for: do this feature's slider shapes come from our set, from MakeHuman's, or from MakeHuman's with our own sliders added where it falls short? Then the mouth.

## Traps the review found

- KOTOR's skin flag comes from the texture's colour. It dropped the painted brows and then the foreheads on 2026-11-25. Check what a target counts as skin before you believe a gap.
- `k1all` and `k2all` are smoothed subdivisions of KOTOR's meshes and move their edges by up to 2 mm. Read KOTOR on its own flat meshes.
- Viewer 2 runs steps after the build that exist only in JavaScript, such as the chin's rounding, the seam's smoothing and the split meshes. Read a head on viewer 2's own build (`tools/python/jaw_v4/v2build.mjs`), not only on a slider build.
- A tool that falls back quietly when a file or a key is missing has cost days. Make every loader fail loudly.
- A MakeHuman target was shaped on MakeHuman's own surface. Around the thinned lids and the nostrils our base differs from it, so a target may push in a slightly wrong direction there. Look at close-ups of those places.

## Rules

- Nothing from this test is folded into viewer 2's default. Its result is David's choice, not a fold.
- Out of scope: the eye opening, the lid piece and the blink, the paint, the hair, the engine, a change of mesh, and a symmetrical vertex layout.
- Cut your own worktree under `.claude/worktrees/` and a branch off `character-customisation`. Take your own viewer stack and port with `tools/sliders/serve_feature.sh`.
- You own new files only: a folder `crates/character_customisation/tools/python/makehuman_test/`, your stack, and your note. Do not change a script or a data file that others use.
- Build every head through the kit's own builder, so that the smoothing and the eye curve run as they do in viewer 2. Small least squares over 57 heads may stay in Python. Anything heavier is Rust.
- Test on the shared base and the 57 KOTOR heads only, never on random slider values.
- Pictures before numbers. Look at all 57 heads yourself before anything goes to David. Lead every report with your viewer's full URL, and put each picture's full path next to the paragraph it belongs to.
- When you name a link of version 4's chain, say what it is, for example "link 9 (the sliders)".
- Sub-agents only for research or for judging single pictures, on Opus or a smaller model. Long commands run in this conversation.
- Do the task without asking for a go-ahead. When a fix is yours to make, iterate until it works or reaches a dead end.
- Keep your note current and committed as `docs/research/head-notes/kjk-makehuman-slider-test-<date>.md`. Past about 600,000 tokens of context, write its "Handoff" section and tell David, who starts the next conversation himself.
- Add each new roadblock as a row in `docs/research/head-notes/kjk-slider-review-roadblocks-2026-11-25.md`, with its cause class.

## Done

The test is done when David has played with MakeHuman's nose and mouth sliders, has seen the three sets next to KOTOR on both features, and has said where each feature's slider shapes come from. Then record his answer in the roadmap, under "Now and next" and as a decision.
