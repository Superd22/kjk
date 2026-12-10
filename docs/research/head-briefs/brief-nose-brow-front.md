# Brief: the nose-to-brow line seen from the front, a diagnosis

Written on 2026-11-22 by the Face 3D Features HQ of the kjk project, for a full conversation that runs this step. The repo is `/Users/david/perso/kjk`.

This is a diagnosis. You build measures, you measure against a reference, you draw the overlaps, and you stop. You build no slider, you publish nothing, and you change nothing that viewer 2 shows by default.

## What David said

> "now, i think another part where i think we're not really good and i'd like an estimation/brainstorm is the shape overlap of the nose to brow line as seen from the front. Do we have measures there yet & overlap ?"

The HQ answered that we do not, and proposed a diagnosis. David then said:

> "yes go, and show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing' or 'no i don't think it changes the shape of the head' if needed ofc"

That second sentence is the shape of this step's ending. For every measure you build, David wants to see KOTOR's line laid over ours, so that they can say whether that particular overlap is worth chasing or whether it does not change the shape of the head. Your report exists to let them make that call, one measure at a time.

## The goal

Find out, with numbers and with pictures, how far our nose-to-brow line is from KOTOR's when the head is seen from the front. That line is the one that runs up the side of the nose, through the root between the eyes, and out into the inner end of the brow.

Rank what is wrong there. Then propose, but do not build, the controls that would fix it.

## What to read, before you build anything

1. `docs/research/2026-11-21-head-measures-and-sliders-guide.md`, all of it, including section 7. It holds the method for a measure, the four checks a measure must pass, and the traps learned so far. Read it first.
2. `docs/research/2026-11-19-head-roadmap.md`. Read "For agents", "Working in parallel on the head", the "Now and next" block, and decisions 70, 71, 72 and 73.
3. `docs/research/head-briefs/brief-whole-head-diagnosis.md`, for the shape a diagnosis step takes here.
4. `docs/research/head-notes/kjk-nose-profile-2026-11-21.md` and `kjk-nose-nostrils-2026-11-22.md`, for what the nose work has already measured and solved.
5. `docs/research/head-notes/kjk-brow-round1-handoff-2026-11-20.md`, for the brow's first round.
6. `docs/research/head-notes/kjk-bald-references-2026-11-21.md`, for the bald references of the 21 heads whose scalp KOTOR never modelled. Decision 71 made these, and you need them, because the brow measure reads nothing under modelled hair.
7. `CLAUDE.md` at the repo root. Its writing rules apply to every reply, every note and every line you add to the roadmap. Write plain full sentences, one fact per sentence, with real numbers.

## What is known

The HQ checked the code and the data before writing this brief. These are the facts it found.

**The nose has a front outline, and it has an overlap number.** It is called "Outline from the front", defined in `crates/character_customisation/head/head_sliders/src/measure.rs` as `OUTLINES[1]` and built in the same file's measure function. It is 20 points. Each point is half the nose's width at that height, read 4 mm behind the front of the face. Its top sits at 15% of the way from the eye line down to the tip, which over the 57 heads lands 4.8 to 8.9 mm below the eye line, with a median of 6.0 mm. Its bottom sits 3 mm above the tip. Its overlap is scored as the average shape difference in millimetres, and the pass mark is 1.22 mm. At the full 14 nose sliders, 44 of the 57 heads pass every nose measure, and 4 heads miss on this outline alone: comm_a_f at 1.54 mm, comm_a_f2 at 1.51 mm, mod_kenobi at 1.25 mm and comm_b_m at 1.25 mm. Those numbers are from `~/.claude/tools/likeness-fit-data/sliders/nose/report_r2.json`, written on 2026-11-19, so they predate the nose profile and nostril steps. Check whether they are still true before you quote them.

**The brow has a front line, and it stops short of the middle.** It is called "Lower edge of the brow ridge, from the front", in `brow.rs`. It is 8 points, read at `BROW_XS`, which is 14, 18, 22, 26, 30, 34, 38 and 42 mm from the middle of the face. There is also a proportion "Slant of the brow ridge, seen from the front", in degrees.

**The junction is measured from the side, not from the front.** The nose's profile outline runs from 4 mm above the eye line down to the base of the nose, and its median gap to KOTOR at the bridge fell from 0.54 to 0.17 mm. The sliders Root height, Root dip, Bridge line, Bridge bend and Upper bridge shape that region. The brow has one depth number for the middle, "How far the brow between the eyes stands out beyond the brow ridge over the eyes", read on a cut down the middle of the face. The forehead's own profile is read from the side, 20 to 70 mm above the eye line.

**So here is the hole.** Draw a band on the face. It starts 14 mm in from each brow's lower edge, crosses the middle between the brows, and runs down the root of the nose to about 6 mm below the eye line. Inside that band, nothing reads the shape from the front, on our head or on KOTOR's, and no overlap is drawn anywhere.

**Three things make the front view of that band weak, beyond the band itself.**
1. The nose's front outline is half a width, mirrored. It cannot read one side differently from the other, so it cannot see a root that is wider on one side or a brow that runs in at a different angle on each side.
2. That outline reads the width at a fixed depth, 4 mm behind the front of the face. The root lies far deeper than the tip, so a fixed 4 mm would read the wrong surface up there even if the outline were extended.
3. The brow measure gives nothing on a head whose forehead is under modelled hair. The bald references of decision 71 are the way round that, and they must be used, or 21 of the 57 heads drop out.

## The four candidate measures

The HQ proposes these four, in this order. Drop one if its checks fail, and add one of your own if the pictures show something these miss. Say in your report which you kept and why.

1. **The inner brow line, carried to the middle.** Extend the brow's 8-point line inward from 14 mm to the middle of the face, reading the lower edge of the brow ridge the same way it is read further out. This says whether our brows run together over the nose or stay apart, which is one of the strongest things about a face seen head on.
2. **The root's width, read per side, at several heights.** Read the left and the right edge of the nose's silhouette separately, from 10 mm above the eye line down to the top of the existing nose outline. Read the depth from each head's own root, not at a fixed 4 mm. This is the direct overlap David asked for, and it is the one that would show a root that is too wide.
3. **The angle where the nose's side meets the brow.** One number per side, in degrees: how sharply the line turns as it leaves the root and runs up into the inner brow. KOTOR's heads differ a lot here, from a continuous sweep to a clear step. The HQ expects this one to fail check 1, because an angle read off a silhouette tends to wobble more between a head's own two sides than KOTOR's heads differ from each other. Prove it either way.
4. **The width of the pinch at the root.** We already have the pinch's depth from the middle cut. What is missing is how wide it is, which is what makes a root read as narrow and pinched or as broad and flat.

## The steps

1. **Pictures first, before any measure.** Draw our head and KOTOR's from the same front camera, with the hair off ours and with KOTOR's hair both on and off. Lay KOTOR's outline over ours in that band. Draw the two outlines we already have on top, the nose's front outline and the brow's line, so it is plain where each one starts and stops. Do this for pmhc04, Bastila, Carth, Kreia and pmhc03. Use the shape viewer 2 shows by default. Look at the pictures yourself and say what you see.
2. **Build the measures.** Take the four candidates above. Each one is read the same way on KOTOR's own meshes and on ours. Each one must pass the guide's four checks: the wobble between a head's own left and right side must be far smaller than KOTOR's spread between heads, the measure must see what David sees in the step 1 pictures, KOTOR's spread must be large, and the heads at each end of the measure must look right in a picture sheet. Use the bald references for the 21 haired heads, and say which heads each measure cannot read.
3. **Measure all 57 heads and the base head.** Report each measure's median on KOTOR, its spread from the 10th to the 90th percentile, and our gap to it, as a median and for pmhc04, Bastila, Carth and Kreia by name.
4. **Rank the faults.** For each measure, say how much of the difference a player would see from the front. Say whether the fault comes from the FLAME fit, from the base head, or from the live presets. Name which existing slider, if any, already moves that part of the face.
5. **Make the pictures David judges with, one set per measure.** For each measure, show KOTOR's line laid over ours from the front, on the heads where the gap is largest, and on the heads at each end of KOTOR's spread. Label each picture with the measure's name and the gap in millimetres or degrees. David will look at each set and say either that this overlap is worth chasing or that it does not change the shape of the head. Make that call easy to make: one set per measure, the same cameras, the same scale, no hair.
6. **Stop and report.** Build no slider. Change nothing that viewer 2 shows. Propose the next step: which control or fix, in which order, and what you expect it to gain. Two to four loops at most. Do not chase perfection.

## What you may not change

- **Do not change `nose.rs`, `brow.rs` or `measure.rs`'s `OUTLINES`.** Adding or editing a measure in those files changes the rows every head's presets were solved against, which would silently invalidate every solved preset in viewer 2. Put your measures in a file of their own, the way the earlier diagnosis steps did, and read the existing ones without touching them.
- **Do not change the shared kit** (`lib.rs`, `feature.rs`, `maker.rs`, `measure.rs`, `set.rs`, `heads.rs`, `mesh.rs`, `bin/sliders.rs`, `head_sliders/Cargo.toml`) or `hq/viewer2/`. If you need a line in one of them, ask the HQ and it will commit the change first.
- **Another conversation is running right now.** It is called `lid-thickness`, and it owns the crate `head_eyes` and the files `eyes.rs` and `eye_curves.rs`. Do not edit those.
- The neck's rim never moves, decision 68. Ask David, through the HQ, before anything that would change the shared base mesh's topology.

## How to work

- Get your own worktree and your own port. Make a worktree under `.claude/worktrees/` on a branch off `character-customisation`, then run `sliders/serve_feature.sh` as "Working in parallel on the head" describes. It prints every command with the paths filled in, and takes the next free port from 8770 upward. Do not use port 8765; that is David's own viewer. Say which port you used.
- Write anything heavy to compute in Rust, decision 53. Python is only for reading files, preparing inputs and gluing steps together. Run it as `.venv/bin/python -I` from `~/.claude/tools/likeness-fit/`.
- For cargo, put `$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin` first on the PATH.
- Test on the base head and the 57 KOTOR test heads only. Never on random slider settings.
- A diagnosis measures against a reference and runs no judges, decision 70. You may launch sub-agents as judges of your pictures only once something is built, which in this step means not at all unless the HQ says otherwise. Do the research, the browser checks and the code reading yourself.
- Look at every picture yourself before you report it. Every fault found on this face so far was in the targets or the method, not in the sliders.
- Do not run `git clean -xdf` in the head-paint worktree. It holds 829 MB of viewer reference data that git ignores.
- You do this task without asking for a go-ahead. Stop for the HQ only when something goes against this brief, or when a choice would change what is being built.
- At about 750,000 tokens of context, write a handoff and tell the HQ.

## What to report

Message the HQ when you finish, or when you are blocked. Start with the verdict in one or two plain sentences: how far our nose-to-brow line is from KOTOR's from the front, and whether it is worth chasing. Then give:
- which measures you built, which passed the four checks and which failed, with the wobble next to KOTOR's spread for each;
- KOTOR's median and spread, and our gap, per measure, with pmhc04, Bastila, Carth and Kreia named;
- the ranked faults, and where each comes from;
- one labelled picture set per measure, as full paths, with the set David should look at first named first;
- the proposed next step, with what you expect it to gain;
- your port.

Write a note as you go into `$TMPDIR/kjk-nose-brow-front-2026-11-22.md`, in the shape of `docs/research/head-notes/kjk-eyes-equator-lid-2026-11-21.md`: the verdict, what KOTOR's meshes show, what you built, what changed, how to undo it, the traps you hit, what a follow-up should do, and a section for David. When the step is finished, copy the note into `docs/research/head-notes/` and this brief into `docs/research/head-briefs/`, and commit them onto your branch. Add a line to the roadmap's "Now and next" when you start, and update it when you finish.
