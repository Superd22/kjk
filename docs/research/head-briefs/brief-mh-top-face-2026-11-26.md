# Brief: the top of the face on the shared base, with MakeHuman's sliders and local sliders

Written on 2026-11-26 at night by the HQ conversation, for conversations that run while David sleeps. David is away until the morning. Do not wait for him and do not ask him anything. Decide by the rules below and write each decision down in the note.

## The goal

Port the top of the face to the method that finished the nose and that the chin and jaw are going through now. The top of the face is the eyes (the opening and the skin round it), the brows, the glabella (the skin between the brows, down to where the nose begins) and the forehead up to each head's hairline.

The method, which is roadmap decision 85:
- Every one of the 57 KOTOR heads is built from the one shared base plus slider values. No head has its own start shape. A player who builds a head never gets a start shape, so a head must be reachable from sliders alone.
- The feature's first sliders are MakeHuman's artist-made sliders for it: the tab "forehead and brows" (7 sliders) and the tab "eyes" (34 sliders), from `package_mh.py`.
- Every head is solved from the shared base with these sliders. `triage.py` then says whether to widen a range, correct a slider's shape, or add a slider, and where.
- What MakeHuman misses on KOTOR's heads becomes a fixed base movement plus local sliders, one per named part of the feature, cut to that part before it is fitted (`nose_add.py`'s parts mode, as the jaw's `jaw_add.py` did). The old top-of-face work found the same need: its sliders fitted over the whole mesh moved the whole top of the face, and David rejected them.
- Then the ends are repaired and the ranges come from the heads: `fix_ends.py`, `ranges.sh`, `fix_ends.py` again, and the ends test (`ends.py`, `nadd_ends.sh`).

The feature was never finished under the old plan (version 4's links). Use its measures, its targets and its lessons, not its sliders. Its 23 sliders (the set top23h) were solved on the old start shapes, and they are only a baseline to beat.

## Read first

1. `docs/research/head-notes/kjk-makehuman-slider-test-2026-11-25.md`, in the worktree `.claude/worktrees/mh-test`. Read "What we learned, and how confident we are", "The nose finished", "The jaw" and "Handoff". The working copy there has the jaw's uncommitted section; the committed copy does not.
2. `docs/research/head-notes/kjk-top-face-v4-2026-11-24.md` on the branch `character-customisation` (worktree `.claude/worktrees/head-paint`). It is 2285 lines. Read "The goal", "Link 1" (the landmarks: the opening, the crease, the brow, the glabella and the temple), "Link 4" (the readings and the slices front to back), "Link 6" (the free fits and the fold), "Link 7" (the targets), "Link 8" (the eye curve and the ten opening handles), "Link 9, the forehead up to the hairline", "Link 9, the checks on top23h", and everything from "Item 6 parked" to the end. The last section, "The V, third round", shows that the inverted V over the top of the nose lived in the start shapes. That is exactly what the shared base takes away.
3. `docs/research/2026-11-21-head-measures-and-sliders-guide.md` and the version 4 proposal `docs/research/2026-11-24-head-measure-system-proposal-v4.md` (sections on fades, holes, ranges and the solve guard, 11.2).
4. Roadmap decisions 82 and 85 in the roadmap note the guide points to.

## Where to work

- Your worktree is `.claude/worktrees/mh-top`, on the branch `mh-top-face`, cut from `mh-slider-test`. Commit there as you go. Never push. Never merge. Commit messages are short noun phrases, as the project's CLAUDE.md says.
- Another conversation is porting the chin and the jaw right now in `.claude/worktrees/mh-test`, with its test stack on port 8782. Do not edit anything in that worktree, do not touch port 8782, and do not touch its folders (`hq/parallel/jawtest`, `hq/jawtest-src`, its scratchpad). You may read its scripts (`jaw_lib.py`, `jaw_solve.py`, `jaw_add.py`, `jaw_faults.py`, `jaw_chain.sh`) and copy them into your worktree under new names (`top_*.py`).
- David's viewer 2 on port 8765 must not change overnight. Build your own test stack, as the jaw did: copy today's viewer 2 page scripts to `~/.claude/tools/likeness-fit/hq/toptest-src/viewer2/`, serve from `~/.claude/tools/likeness-fit/hq/parallel/toptest/served` on port 8786 (`python3 -m http.server 8786 --bind 127.0.0.1 -d ...`), with your own data folder `hq/parallel/toptest/data/web/toptest/`. Give it options like the jaw's: `?mh=forehead,eyes`, `?topset=<name>`, `?values=<file>`, `?tab=<tab>`.
- Python runs from `~/.claude/tools/likeness-fit/` with `.venv/bin/python -I`. Rust is for anything heavy to compute.
- Lasting copies of pictures, readings and solved values go in `~/.claude/tools/likeness-fit-data/makehuman_test/top/`. Working files go in your own scratchpad.
- The old top-of-face chain's inputs are in `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/` (openings `link8/`, hairlines `link9/hairline`, fits `link9/brow57l`, targets `link9/targets_l`, the readings in `top_v4/`).
- Game windows must never show on David's screen. Shots are headless (`jaw_v4/shootn.mjs`, `SHOOT_GPU=1` when the paint is judged).

## Rules that hold

- **Do not touch the nose.** David owns the nose. The nose's sliders (decision 85, `web/nose/sliders_mhlocal.json`) stay as they are. Your supports stop at the border with the nose, which the old note's "The border with the validated nose" describes. The nose test found that the largest leftover beside the nose, on the cheek next to the bridge, belongs to the eyes; take it into the top of the face.
- **Do not touch the jaw and the chin.** The mouth is also out of scope.
- **Eye shape first.** Compare eyes with the lid pieces, the caruncle and the eye paint hidden. Look only at the opening and the skin round it.
- **The eye openings.** Link 8 reached KOTOR's openings with ten handles on KOTOR's cleaned outline and each eyeball moved to KOTOR's centre. Keep that construction. What changes is that the handles' values are solved from the shared base like every other slider. Both eyes are the same by default.
- **Local supports follow the skin.** Supports are measured along the skin and shaped to the anatomy. The fade is at least 2.5 times the largest movement, and wider at the eyes. Holes stay out of supports. A slider that creases at its ends gets its shape fixed. Never narrow its range to hide the fault.
- **No invented movements.** A slider's movement comes from MakeHuman (an artist's shape) or from measurement of what KOTOR's heads need. A model never invents one by eye.
- **Measure, then judge.** A fault is fixed only when the reading of that exact zone says so on all 57 heads. Readings must flag every broken head before David sees anything. Judges, if you use them, are two Fable sub-agents with tiny context that score pictures and propose fixes. Builds, solves and benches stay in your conversation.
- **The skull above the hairline is out of scope.** So is the outer corner of the eye seen from the side (parked).
- **The yardstick** is the old note's zone readings: `reach.py` (gap to KOTOR by height, with `HAIRLINE=link9/hairline`), `nasion.py` (the crease at the top of the nose), `fold.py` (the fold under the brow), `vfront.py` (the inverted V, read on viewer builds), the opening readings of link 8, and turned triangles and creases. Report the median over the 57 heads per zone, and how many heads find their own KOTOR top of the face nearest, as the nose did. Compare three rows: top23h with the old start shapes, top23h's values on the shared base, and the new set.

## What to deliver

1. A section "The top of the face (2026-11-26)" in a copy of the MakeHuman test note in your worktree (`docs/research/head-notes/kjk-makehuman-slider-test-2026-11-25.md`), written like "The jaw": where things are, targets and line-up, a results table, the local sliders, faults and pictures, and what is open. Plain sentences, as the project's CLAUDE.md asks.
2. The set in the test stack on port 8786, with a URL David can open, for example `http://127.0.0.1:8786/viewer2/index.html?head=pmha02&hair=none&mh=forehead,eyes&topset=<name>&values=<file>&tab=eyes`.
3. Pictures that show the result: KOTOR next to the new set on at least eight heads (the five player heads pmha01, pmha02, pmha04, pmha05 and pmha06, plus Bastila, Jolee and pfhc02), at three quarters, from the front and in profile, with lid pieces hidden. Add a close-up sheet of the glabella and the V. Also a picture of each local slider at both ends on two heads.
4. A short file `~/.claude/tools/likeness-fit-data/makehuman_test/top/digest.md` for the HQ: what was reached (the numbers), what David should look at first (the URL and the picture files, with full paths), what failed, and what is open.

## Context size and handoffs

When your context passes about 600,000 tokens, stop starting new work. Write a section "Handoff" at the end of your section of the note: what is done, where every file is, what to do next, and any traps you met. Commit. Then send the HQ a message that says you have handed off. The HQ starts the next conversation from your handoff. Also send the HQ a message when you finish, or if you hit a dead end you cannot route around.

## Order of work

1. Set up the worktree, the stack and the targets. The targets are the old chain's targets (`link9/targets_l`), cut at each head's hairline. Check they still fit what the readings expect.
2. Solve MakeHuman's forehead, brows and eyes from the shared base. Compare with top23h's sliders solved from the shared base and with both together, as the jaw's table does. Run `triage.py`.
3. Name the parts of the feature on KOTOR's skin (for example: the upper lid skin, the lower lid skin, the outer corner, the inner corner and the cheek beside the bridge, the brow ridge, the glabella, the temple, the forehead). Show them as a picture in the lasting folder.
4. Build the shared base movement and one local slider per part. Repair the ends, set the ranges from the heads, and run the ends test.
5. Read faults on all 57 heads. Fix the ones that come from a slider's shape. Fold faults from a stack of sliders go to the solve guard of version 4, section 11.2.
6. Pictures, the note section, the digest.

## Round 2, written by the HQ after round 1

Round 1 (commit a4a8e342) built the set `tli`: MakeHuman's forehead tab, 7 of its eye sliders, a shared base and 13 local sliders. Its section in the note, "The top of the face (2026-11-26)", and its digest (`~/.claude/tools/likeness-fit-data/makehuman_test/top/digest.md`) are the state. Read them first. Solved with the guard, it reads 1.76 mm and 42 heads nearest, against 3.67 mm and 16 heads for today's viewer 2.

The HQ looked at `sheet_1.jpg`, `sheet_2.jpg` and `glabella_sheet.jpg`. The numbers are good but the heads do not pass yet:
- Every new head has bags under the eyes: a trough and ridges under the lower lid that KOTOR does not have.
- The brows, the glabella and the forehead are wrinkled and lumpy. KOTOR's skin there is smooth, with a few broad planes. Ours has many small dark creases above the upper lid and through the brow.
- The upper lid's skin also creases in several thin lines.

The HQ's answers to round 1's two questions:
1. **The nose's top stays as the validated nose builds it.** David owns the nose, and nobody changes it tonight. Make the targets near the nose again around decision 85's nose: inside the nose's zone the target is what the nose already builds, and the top of the face fades into it at the border. Measure the crease where the nose meets the brow (`nasion.py`) against KOTOR and against today's viewer 2 after this change. Write down, for David, what letting the nose's top follow the brow would buy, as a number, but do not build it.
2. **The lids' thickness goes into the eye's construction.** Link 8's lift (`Sizes::lift`, native only today) is part of the construction David approved. Port it to the viewer's build (the test stack only), solve each head's lift and stand-off from the shared base like any other slider, and check that the trough under the eye goes. If the lift alone cannot make KOTOR's lower lid ledge, say what is missing and how big it is, before inventing anything.

The work of round 2, in this order:
1. **A roughness reading.** Build a reading that flags the wrinkles and lumps seen in the sheets, zone by zone (upper lid skin, lower lid skin, brow, glabella, forehead), against KOTOR's own heads. Prove it first: it must rank round 1's heads as worse than KOTOR's and than today's viewer 2 where the pictures show it. No picture goes in the digest as "fixed" unless this reading says so on all 57 heads.
2. **The nose border and the lid lift**, as answered above.
3. **Smooth local sliders.** Find which sliders, or which part of the shared base, make the creases. The likely cause is local patterns fitted to noise in the targets, or stacks of sliders. Fix the shapes (a bend penalty, as the old V sliders used, wider fades, fewer modes), not the ranges. Then repair the ends round 1 listed: the glabella's two shapes, the brow ridge, the lower lid, the inner corner and the upper lid.
4. **The opening.** Widen the eye position sliders' ranges for the shared base, and run link 8's opening reading on the new builds.
5. **The guard's cost.** Once the shapes are fixed, solve again and see how much of the 0.36 mm and the 13 heads the guard still costs.
6. **Pictures and judges.** The same sheets as round 1, side by side with round 1's set, plus the readings. Before writing the digest, show the sheets to two Fable judges with tiny context. Ask them to compare KOTOR with the new heads and to name the faults they see. Report what they said.

Name the new set `tl2` (or `tl2a`, `tl2b` for steps). Update the digest in place: put round 2 first and keep round 1 under it. Report to the HQ when you finish, at a dead end, or past 600,000 tokens after writing a handoff.

## Round 3, written by the HQ after round 2

Round 2 (commit bdca5d2a) built the set `tl2`. Its section of the note, "Round 2 (2026-11-26)", and the digest are the state. The HQ looked at `r2/sheet_1.jpg`. The skin is now smooth, the bags are mostly gone, and the gap is 1.24 mm with 54 heads nearest. The heads now look softer and rounder than KOTOR's. KOTOR's top of the face is made of a few hard planes with a sharp bar along the brow. That character is what makes the likeness, and the 14 mm fairing took it away.

The HQ's decisions:
- The nose's top stays as it is. The 2.8 mm it would buy goes to David in the morning, not into the set.
- The lid lift stays at 0 in the set unless step 3 below finds a lift that does not make a ridge.
- The outer corner of the right eye stays parked, as the brief says. Write down which slider ends fold it.

The work of round 3, in this order:
1. **The hidden limit on the eye position sliders.** Find where the eye's build clamps the value to the slider's old key and fix it in the test stack, so that the widened ranges work. Then solve again and read the openings with link 8's reading. This is a bug, so find its cause. Do not work around it.
2. **The brow bar.** Build a reading of the brow bar's sharpness before changing anything. For example, the bend of the skin across the brow, read along the same slices front to back as link 4 used, on KOTOR and on ours. Prove it on pmha01, pmha04, p_joleeh and pfhc02, where the judges saw the bar go soft. Then give the sharpness back where KOTOR has it, without letting the wrinkles return. Possible routes are a smaller fairing inside the brow ridge's part only, a fairing that spares the direction across the brow, or a local slider whose shape is the bar's own profile measured on KOTOR's heads. Both readings, the roughness reading and the new sharpness reading, must pass together on all 57 heads.
3. **The pad under the lower lid** on pmha01, pmha02 and pmha06. Find its cause with a reading first. Try the lift again only if the cause is the lid.
4. **pmha02's inverted V**, 4.5 mm against KOTOR's 1.8. Read it on the viewer's builds with `vfront.py`, on all heads. Say whether it is a slider's shape, the solve, or the nose's border.
5. **Likeness.** Run a forced-choice likeness test with two Fable judges with tiny context: show a new head between two KOTOR heads (its own and the nearest other one), and ask which one it is. Do this on at least 16 heads, including the eight of the sheets. Report the hits, for round 2 and for round 3, and for today's viewer 2.
6. **Names.** Give each local slider a plain name from what it moves, as a player would read it in the menu. For example "Brow ridge height" or "Lower lid fullness". No "pattern" names.
7. **Pictures.** The same sheets with columns KOTOR, round 2 and round 3, plus a close-up sheet of the brow bar in profile and at three quarters.

Name the set `tl3`. Update the digest in place with round 3 first. Report to the HQ when you finish, at a dead end, or past 600,000 tokens after writing a handoff.

## Round 4, written by the HQ after round 3

Round 3 built `tl3` (with the measured "Brow bar sharpness" slider) and `tl3s` (without it). Its section of the note, "Round 3 (2026-11-26)", and the digest are the state. Likeness went up: two Fable judges picked the right KOTOR head 24 times out of 32 for round 3, against 20 for round 2 and 19 for viewer 2. The open faults are the bar's roughness, the crease where the nose meets the brow, and the inner corner's low end.

This is the last working round of the night. Leave the set in a state David can judge in the morning, and leave time for the pictures and the digest.

The HQ's decisions:
- The roughness reading compares with viewer 2 today. KOTOR's own brow has a real bar, so a bar can read "rough" against viewer 2 and still be right. Read KOTOR's own heads with the same reading, and from now on report each zone against both KOTOR and viewer 2. A head fails on roughness only where it is rougher than both KOTOR and viewer 2 by the margin. Write this change down plainly, and show the numbers both ways, so nobody can say the yardstick moved to hide a fault.
- The nose's top is still David's call. Do not build it.

The work of round 4, in this order:
1. **The roughness yardstick against KOTOR**, as decided above, on viewer 2, `tl2`, `tl3s` and `tl3`.
2. **A bar that reads as smooth as its target.** Round 3 found that the slider's construction adds the roughness, not the target. Find which step does it (the band, the fade, the fairing, the glabella in the band) and fix the shape. The thin dark crease on pmha04 and pmha05, and the second line above the bar on comm_a_f, must go on the pictures and in the reading.
3. **The crease where the nose meets the brow.** It went from 12 heads sharper than viewer 2 in round 2 to 24 in round 3. Find which change of round 3 did it and fix it without touching the nose's sliders.
4. **"Fullness beside the bridge" at its low end.** Fix its shape so that the three heads (comm_a_f2, comm_w_f, n_traskh) turn no triangle.
5. **pmha01's pad**, from the eye's placement. Find out whether a different solve of the eye's placement, still within 2 mm of KOTOR's centre, removes it. If not, write down why.
6. **The likeness test again** on the same 32 cases, for the new set, with the same two judges' setup.
7. **Pictures.** The sheets with columns KOTOR, viewer 2 today, round 2 and round 4, the brow bar sheet, and each named slider at its ends.
8. **The digest's top for David.** Above the round sections, add "For David, in the morning": the best set and its viewer URL, a table of viewer 2, round 2, round 3 and round 4 over the gap, the heads nearest, the likeness hits, the roughness (both ways), the bags, the bar, the crease at the top of the nose and the turned triangles, then the three pictures to open first, and the decisions waiting for him (the nose's top, the lid lift, `tl3` against `tl3s` if it still matters, whether the set goes into viewer 2). Write it in plain sentences.

Name the set `tl4`. Report to the HQ when you finish, at a dead end, or past 600,000 tokens after writing a handoff.

## Round 5, written by the HQ after round 4

Round 4 built `tl4`, and the digest's top section "For David, in the morning" is written. This is the last round of the night. Its scope is narrow: two faults that the readings flag on `tl4` and that do not need a new construction.

1. **The folds under the brow on 6 heads** (`fold.py`, against 2 for round 2). Find which sliders or which part of the solve make them on each head. Fix a slider's shape if the fault is in a shape. If it is a stack of sliders, add it to the solve guard. Never narrow a range.
2. **The crease where the nose meets the brow on 20 heads** (round 2 had 12). Round 4 found that the solve leans on the sliders round the glabella in place of the bar. Find out whether a fairer shape of those sliders, or a guard term on the crease itself (the crease reading as a cost in the solve, held to KOTOR's own value per head), brings the count back to round 2's or lower. The nose's sliders stay untouched.

Keep everything else of `tl4` as it is. Do not start a construction for the hard brow bar. That is a design question for David, and it waits for him.

Name the result `tl5`. `tl5` replaces `tl4` as the best set only if it is no worse than `tl4` on every row of the morning table (gap, heads nearest, roughness both ways, bags, bar, crease, folds and turned triangles). Likeness is too noisy to decide, so leave it out of that rule. Add a column for `tl5` and a row for the folds under the brow to the morning table, update the URL and the pictures if `tl5` wins, and say in one plain sentence at the top which set is best and why. Report to the HQ when you finish or at a dead end.
