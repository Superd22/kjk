# Brief: the skull, the cheeks and the back of the head on the shared base

Written on 2026-11-26 by the HQ conversation (David's main session). David is around today. Send questions to the HQ, not to David directly, and keep working on everything that does not wait for the answer.

## What David asked for

David's words: "do the rough shape of the skull + cheeks + back of skull. i don't need 49309435 different sliders or an amazing accuracy for the back of the skull, so i think i'm mostly fine with makehuman default sliders for there, but i just want a better fit on the following the outline of the face as seen from above. And our skulls usually bulge out in weird unatural ways, partly because of us fitting it to hairs".

So the work has three parts, in this order of importance.
1. **The outline of the face seen from above.** Cut a head with horizontal planes. On each plane, the head's outline runs from one ear, round the cheek and the front of the face, to the other ear. That outline must follow KOTOR's. It sets how wide and how flat the face is, how far the cheekbones stand out, and where the face turns into the side of the head.
2. **No bulges.** The skull must be smooth and must not bulge out in unnatural places. David thinks part of today's bulging comes from fitting the skull to KOTOR's hair. Find out where the bulges come from by measurement before changing anything.
3. **The back of the head and the top of the skull** only need a rough shape. MakeHuman's head shape sliders are enough there. Do not build many local sliders for the back of the head, and do not chase millimetres there.

Keep the slider count small. A handful of local sliders for the cheeks and the sides of the face is fine. Dozens of pattern sliders, as the jaw's 44 local ones, are not what David wants here.

## Scope

In scope: the cheekbones, the cheeks, the temples, the sides of the face up to the ear's root, the skin below the ears behind the jaw, the top of the skull and the back of the head.

Out of scope, do not change them:
- **The nose.** David owns it. Decision 85's nose (`web/nose/sliders_mhlocal.json`) stays as it is.
- **The top of the face.** The eyes, the brows, the glabella and the forehead up to the hairline are the set `tl5`, which is viewer 2's default since this morning. Fade into it at its border.
- **The jaw, the chin and the mouth.** The jaw's set `jn3` is being judged by David in a test stack. Fade into the jaw at its border.
- **The ears' own shape.** The ears are their own construction (see the face plug direction below). The skin round them is in scope.

The jaw's note found that the folds below the ears belong to the head outside the features. MakeHuman's head shape sliders with the face held weakly (`FACE_W=1`) halved those folds but moved the side of the head by 2.9 mm. That skin is yours now. Report the folds below the ears with `jaw_faultsplit.py` before and after your set.

## Read first

1. `docs/research/head-notes/kjk-makehuman-slider-test-2026-11-25.md` in the worktree `.claude/worktrees/mh-test`. Its working copy holds the jaw's uncommitted sections. Read "Step 1", "Step 8. What could carry the start shapes", "What we learned, and how confident we are", "The nose finished", "The jaw, second session" (all of it, the lessons on mirroring, lopsided bases, the hold and `FACE_W` apply to you) and "Handoff".
2. The same note on the branch `character-customisation` (worktree `.claude/worktrees/head-paint`), the sections from "The top of the face (2026-11-26)" to "Handoff for the top of the face". They hold the roughness reading, the fold reading and the solve guard that the top of the face used.
3. `docs/research/head-notes/kjk-skull-refit-2026-11-21.md` on `character-customisation`. It is the earlier skull refit under KOTOR's hair: the bald references, the skull guard, and the shoulder where the held forehead met narrower temples. Also `kjk-jaw-skull-build-2026-11-21.md` next to it.
4. `docs/research/2026-11-21-head-measures-and-sliders-guide.md`, and in `docs/research/2026-11-19-head-roadmap.md` the section "For agents" and decisions 9, 71, 73, 81, 82 and 85.
5. `docs/research/2026-11-24-head-structure-research.md` if it exists, for the face plug direction.

The face plug direction, agreed by David on 2026-11-24 and not yet in the roadmap: the face runs from the forehead to the chin, with its border on a line near the ear's root. The back of the head is wrapped from the face's border and needs only a width and a height, so the ears can match the face. It does not have to match KOTOR's skull exactly. This agrees with what David asked today.

## Where to work

- Make a worktree `.claude/worktrees/mh-skull` on a new branch `mh-skull`, cut from `character-customisation` (it has the nose and `tl5`). Copy in the scripts you need from `.claude/worktrees/mh-test` (the `makehuman_test/` folder, the jaw scripts are uncommitted there) under new names where you change them (`skull_*.py`). Do not edit anything in `.claude/worktrees/mh-test` or `.claude/worktrees/mh-top`.
- Commit on `mh-skull` as you go. Never push. Never merge. Commit titles are short noun phrases, as the project's CLAUDE.md says.
- Do not touch David's viewer 2 on port 8765, the jaw's test stack on port 8782 or the top of the face's on port 8786. Build your own test stack as the jaw and the top did: page scripts copied from today's viewer 2 into `~/.claude/tools/likeness-fit/hq/skulltest-src/viewer2/`, served from `~/.claude/tools/likeness-fit/hq/parallel/skulltest/served` on port 8788 (`python3 -m http.server 8788 --bind 127.0.0.1 -d ...`). Check the port is free first. Give it options like the others: `?mh=head,cheeks`, `?skullset=<name>`, `?values=<file>`, `?tab=<tab>`. Show the jaw's `jn3` and the top's `tl5` in it if that is cheap, so David sees the whole head.
- Python runs from `~/.claude/tools/likeness-fit/` with `.venv/bin/python -I`. Rust for anything heavy to compute.
- Lasting pictures, readings and solved values go in `~/.claude/tools/likeness-fit-data/makehuman_test/skull/`. Working files go in your scratchpad.
- Game windows must never show on David's screen. Shots are headless (`jaw_v4/shootn.mjs`).

## Rules that hold

- Every head is built from the shared base plus slider values. No head has its own start shape (decision 82). A head must be reachable from sliders alone.
- The first sliders are MakeHuman's: the tab "head shape" (17), the tab "cheeks" (8), and MakeHuman's macro shapes if they help, from `package_mh.py`. Today's viewer 2 tabs "Cheekbones and cheeks" and "Throat and skull" were solved on the old start shapes. They are a baseline to beat, not a set to keep.
- What MakeHuman misses becomes a fixed base movement plus a few local sliders, one per named part (for example the cheekbone, the cheek's hollow, the temple, the side of the face in front of the ear, the skin below the ear). A local slider's support is measured along the skin and shaped to the anatomy (decision 81). Its fade is at least 2.5 times its largest movement. Holes stay out of supports.
- Mirror through MakeHuman's vertex pairs, never the nearest vertex. Our base is lopsided by up to 4 mm.
- A slider that creases or bulges at its ends gets its shape fixed. Never narrow its range to hide the fault. Ranges come from the heads' own values.
- No invented movements. A slider's movement comes from MakeHuman (an artist's shape) or from measurement of what KOTOR's heads need.
- Every head feature must be a slider. If a shape is missing, add a slider for it.
- A fault is fixed only when a reading of that exact zone says so on all 57 heads. The readings must flag every broken head before David sees anything.
- Never say something works from numbers alone. Show it in pictures and in the test stack.
- Judges, if you use them, are two Fable sub-agents with a tiny context that score pictures and propose fixes. Builds and solves stay in your conversation.

## The targets and the hair

KOTOR models no scalp under modelled hair. On the 21 haired heads, the bald references of decision 71 fill the skull from the 36 heads whose skull shows, at least 6 mm under the hair. That fill lands 3 to 6 mm from a real skull when one head is left out. David thinks fitting to hair is part of why our skulls bulge. Check it, and decide by measurement:
- Do the bulges come from the targets (hair, or the bald references' fill), from the shared base itself, from MakeHuman's head shape sliders stacking, or from the old skull sliders?
- One likely answer is to give hair-covered skin and filled skull very little weight, or none, and let the skull follow MakeHuman's smooth shapes plus the skin KOTOR really models. Measure that against the alternatives before you pick it.

## The measures, proved first

Prove each measure on the 57 KOTOR meshes before you use it to judge our heads (the guide's rule). Show it as a picture.
1. **The outline from above.** Slice each head with horizontal planes at fixed heights tied to landmarks: the brow, the eyes, the cheekbone, the nose's base, the mouth and the jaw. Line heads up with a tilt and a shift only, as the jaw did. On each slice, compare our outline to KOTOR's from one ear root to the other. Report the gap per slice and per part (front, cheekbone, side), and also simple proportions per slice: the width at the cheekbones, the width at the temples, and how far the front stands ahead of the cheekbones. Check that the measure separates KOTOR heads that differ, and that it flags the heads whose outline is clearly wrong.
2. **Bulges.** A reading that finds skin standing out of a smooth skull: for example the distance outside a smooth convex fit of the skull, or curvature that KOTOR's real skulls do not have. Calibrate it on the 36 heads whose skull shows. It must flag today's bulging heads on its own.
3. **The rough skull.** Width, length and height of the skull, and the slope of the back of the head, against the bald references, with loose marks.
4. Turned triangles, creases over 45 degrees, and the folds below the ears.

## Order of work

1. Set up the worktree, the stack and the targets.
2. Diagnosis. Prove the measures. Then measure today's viewer 2 heads (shared base with today's tabs) and say where they bulge and why, with pictures: views from above with KOTOR's outline drawn over ours, from the back, and at three quarters. Send the HQ a short message with these results and the picture paths, then carry on.
3. Solve MakeHuman's head shape and cheek sliders from the shared base, with the nose, `tl5` and the jaw held. Read the outline, the bulges and the rough skull. Run `triage.py`.
4. Build the fixed base and a few local sliders for the cheeks and the sides of the face, from what MakeHuman misses on the outline. Repair the ends, set the ranges from the heads, run the ends test and the fold reading at each end.
5. Read the faults on all 57 heads and fix the ones that come from a slider's shape. Folds that come from a stack of sliders go to the solve guard.
6. Pictures, the note section, the digest.

## What to deliver

1. A section "The skull, the cheeks and the back of the head (2026-11-26)" in your copy of the MakeHuman test note, written like "The jaw, second session": where things are, the targets and the hair, the measures and their proof, a results table, the sliders, faults and pictures, and what is open. Compare three rows: today's viewer 2, MakeHuman's sliders alone, and the new set. Plain sentences, as the project's CLAUDE.md asks.
2. The set in the test stack on port 8788, with URLs David can open.
3. Pictures on at least eight heads (pmha01, pmha02, pmha04, pmha05, pmha06, Bastila, Jolee and pfhc02) with the hair off: from above with KOTOR's outline drawn over ours, from the front, at three quarters, in profile and from the back. Also each local slider at both ends on two heads.
4. `~/.claude/tools/likeness-fit-data/makehuman_test/skull/digest.md` for the HQ: the numbers reached, what David should look at first (URLs and full picture paths), what failed, and what is open.

## Context size and handoffs

When your context passes about 600,000 tokens, stop starting new work. Write a "Handoff" at the end of your section: what is done, where every file is, what to do next and the traps you met. Commit. Then message the HQ. Also message the HQ when you finish, or when you hit a dead end you cannot route around. A fix runs until it works or reaches a real dead end. Do not stop after two rounds to offer options.
