# Brief: the eyelid's closing turn, its outer corner and its section

Written on 2026-11-22 by the Face 3D Features HQ of the kjk project, for a fresh conversation that takes over the upper lid piece. The repo is `/Users/david/perso/kjk`. It serves the eyes, items B3 and B5, and decision 65.

A previous conversation ran four loops on this and is now closed, because it had too much context. Everything it learned is in its note. You start from the note, not from its transcript.

## What David said

> "i think you need an outline of the eyelids as seen from below aswell. to me it's plain that on the exterior corner we don't reach far enough to do the cat's eyes look.
>
> Also, i think we just close our lids too much compared to original, or our angle is off maybe. but closed, when the camera looks at the edge of the eyelids, it should basically draw a line from inner to outer corner, i say a line but it's a curve, the curve of the eyelid, but the points stand: that curve should go through both corners. Ours don't.
>
> And noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure.
>
> I really think that kotor's original might just tilt the axis when closing tho, please have a look."

Earlier in the same day he also said, about the lid hanging below the lower lid when shut: "part of the problem isn't that we go lower than the lower lid, that's expected". So the hang is **not** a fault and you must not spend a loop on it.

## What to read first

1. **`docs/research/head-notes/kjk-lid-thickness-2026-11-22.md`.** This is the previous conversation's note, with sections for loops 1 to 4. It holds every measure, every slider, the solved values, the traps and the undo steps. Read all of it. It is the handover.
2. `docs/research/head-notes/kjk-eyes-equator-lid-2026-11-21.md`, for how Bastila's heavy lid was first measured.
3. `docs/research/head-notes/kjk-eye-curve-construction-2026-11-21.md` and `kjk-eye-golive-handoff-2026-11-21.md`, for the curve the lid piece is built on.
4. `docs/research/2026-11-21-head-measures-and-sliders-guide.md`, all of it. It holds the method and the four checks every measure must pass.
5. `docs/research/2026-11-19-head-roadmap.md`: "For agents", "Working in parallel on the head", and decisions 59, 65, 67, 70 and 72.
6. `CLAUDE.md` at the repo root, for how to write anything a person reads.

## Where the work stands

The branch is `lid-thickness`, in the worktree `.claude/worktrees/lid-thickness`, and its last commits are the reach and the fold fix. Cut your own branch and worktree from it so you keep all of it.

Already built, measured on KOTOR's own lid pieces and passing the four checks: the edge step, the jut, the shape from above, the reach past each tip, the top, and the outer profile above the front edge. Already built as sliders: Inner and Outer upper lid thickness, and Inner and Outer lid reach.

Median gaps to KOTOR, as live then loop 4: edge step 2.29 then 0.21 mm, jut 1.96 then 0.89 mm, from above 1.87 then 1.08 mm. Reach is 0.50 mm at the inner tip and 0.53 mm at the outer, against 3.54 and 2.19 before. One head is worse than live, mod_narve_canderous on jut, and its KOTOR eye reads nearly closed.

Known and settled: **the crease is real, not faceting.** Every KOTOR lid is a wedge with a sharp front edge, a flat upper face and an underside running into the eye, folding at about 110 degrees, with the left and right lids identical. Only the flatness of the faces is low-poly.

Known about the closing turn: our piece turns 41 to 60 degrees about the eyeball's centre, because the worst column at the tips sets the angle for the whole piece. KOTOR turns 34 degrees. On Bastila, KOTOR's lid bone sits 5.3 mm in front of her eyeball node. Simply moving our turning point forward was tried and failed: at 3 mm forward the closing angle grows to 63 degrees, and at 6 mm to over 240.

Still broken, from loop 4: from above, the reach runs on past the eyeball's side as a thin spike at each end where KOTOR's lid stays wide; closed, both ends of Bastila's lid bend down into a hook; open, there is a small fork at the outer corner; 2 triangles turn at the solved values, on mod_hp_pfhb02 and n_terenaadareh; and the wedge section and the higher top were never built.

## The steps

**1. Read KOTOR's closing turn from KOTOR's own data.** This is first because David suspects it and because everything else about the closed lid depends on it. Do not assume our construction's axis is KOTOR's. Read, per head, from KOTOR's models and its blink clips: where the lid bone sits, which way its axis points, and how far it turns. Say plainly whether KOTOR's axis is tilted against the line through the eye's two tips, by how much, and whether the tilt differs between heads. If it is tilted, that is very likely the cause of the hooks, the spikes and the over-closing in one, and our construction should take KOTOR's axis rather than its own.

**2. Build the outline from below.** David asked for it and we have never had it. Read the lid's outline seen from under the chin, on KOTOR's own lids and on ours, and prove it with the four checks. Expect it to show the outer corner, which is where he says we fall short of the cat's-eye look.

**3. Build the closed-edge measure David described.** When the eye is shut and the camera looks along the edge of the lids, the edge should read as one curve running through both corners. Two things to measure. First, how far our closed edge departs from a curve through both corners, which is what makes ours fail. Second, the camera angle, measured from straight ahead, at which you end up looking along that edge. David asked for that angle itself to be a measure. Prove both on KOTOR's lids across the 57 heads.

**4. Fix the construction, in this order.** The closing turn first, using what step 1 found. Then the outer corner's reach, so it carries the lid's full width past the corner instead of a spike, and gives the cat's-eye shape. Then the hooks, the fork and the 2 turned triangles. Then the wedge section, with its hard front edge and flat upper face, and the higher top. Everything that varies between heads is a slider, by David's standing rule, and every slider's ends must draw clean.

**5. Fold or stop.** Decision 72, and judged from the front, from above, in profile and now from below. The hang below the lower lid is allowed and is not a fault. Keep what loop 4 won unless you can show a trade is worth it, and measure any trade rather than choosing it for David.

## How to work

- Cut a worktree under `.claude/worktrees/` on a branch off `lid-thickness`, and run `sliders/serve_feature.sh eyes <worktree>` for your own port. The old conversation holds 8770 and David's own viewer holds 8765, so take neither.
- **Carry over its viewer fix.** Its copy of viewer 2 closes KOTOR's lid pieces as well as ours, which is the only way David can judge the closed lid. It is in `hq/viewer2-lidthick/viewer2.js`, three small edits, and the Closed button under "Upper lid" turns KOTOR's lids by 34 degrees. Keep it working on your port, and make it follow whatever step 1 finds about KOTOR's real axis.
- Commit with a plain `git commit`. The pre-commit hook now skips itself in any worktree under `.claude/worktrees/`. Commit each finished piece as you go.
- For cargo, put `$HOME/.rustup/toolchains/1.98.1-aarch64-apple-darwin/bin` first on the PATH. Rust for anything heavy, decision 53.
- Test on the base head and the 57 KOTOR test heads only.
- Sub-agents only as judges of pictures. Do the research, the browser checks and the code reading yourself.
- You own the crate `head_eyes` and the eye slider files. Do not edit `nose.rs`, `brow.rs`, `lips.rs` or `measure.rs`'s outlines, which other conversations own.
- Do the task without asking for a go-ahead. Stop for the HQ only when something goes against this brief or would change what is being built.

## What to report

Lead with the viewer's full URL on your port, then what changed, then the pictures. Put each picture's full path next to the paragraph it belongs to, never in a list at the end. Keep the numbers to the ones that decide something. Show the lid from the front, from above, in profile and from below, open and closed, with KOTOR beside ours at the same camera and scale, hair off.

Say first what step 1 found about KOTOR's axis, because David asked for it directly.

Write your note as you go into `$TMPDIR/kjk-lid-closing-2026-11-22.md`, in the shape of the note you inherited, and copy it into `docs/research/head-notes/` with this brief into `docs/research/head-briefs/` when the step is finished. Add a line to the roadmap's "Now and next" when you start.
