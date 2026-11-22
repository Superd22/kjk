You are taking over the lip work in the kjk project, at `/Users/david/perso/kjk`. The previous conversation handed over because of its context, so you start from its note and not from its transcript. You have no context from the conversation that started you.

**Read `docs/research/head-notes/kjk-lips-round3-2026-11-22.md` first, all of it.** It is the handover: every measure, slider, solve, number, trap and undo step, and a "Next" list that is your plan. It is committed on the branch `lips-round3`, in commit cf244f95. Cut your own worktree under `.claude/worktrees/` and a branch from `lips-round3` so you keep the work, and take your own viewer port with `sliders/serve_feature.sh lips <worktree>`. The previous conversation held 8772 and David's own viewer holds 8765, so take neither.

Then read, in this order: `docs/research/head-briefs/brief-lips-round3.md` for how this step is run; `docs/research/2026-11-21-head-measures-and-sliders-guide.md` in full, for the method and the four checks every measure must pass; `docs/research/2026-11-19-head-roadmap.md` for "For agents", "Working in parallel on the head" and decisions 70 and 72; and `CLAUDE.md` at the repo root for how to write anything a person reads.

**The work, in the note's own order.** David, the user, gave two new faults, and loop 3 measured both without building anything.

His first: "i think we're missing a slider on cupid bow for how wide it is." The paint's bow has one fixed shape, with its peaks at 22% of the half width on every head. Ours sit 1.7 to 7.0 mm from the middle across heads and KOTOR's sit 2.75 to 13.25 mm. On Bastila, KOTOR's painted peaks are 9.5 and 11.5 mm out and ours are 2.9 and 6.4 mm.

His second: "bastilla lower lip's end is concave, ours is convex." That one is both paint and shape. KOTOR's paint varies from 0.50 to 0.91 on the note's reading, and ours only from 0.69 to 0.80, because no paint control sets it. Bastila's shape reads 0.64 on KOTOR and 0.83 on ours, and no shape slider sets it either.

Both readings pass check 1 only weakly, with ratios of 2.3 to 3.6, so **step one is to steady and prove them before anything is fitted to them.** The note says how. Then add a bow-width control and a corner-point control to the paint, on private copies of the paint's browser module and fit file in your own stack, and fit only the paint's bow height, bow width, mouth width and corner point. Then a shape control for the lip's ends if Bastila still needs one. Then sliders for the opening's height and the lower lip's roll, whose measures are already built and proved.

Bastila's missing 5.5 mm of mouth width waits for the Mouth width end repair, which is a step of its own. Do not work around that; say it is waiting.

**Rules.** Fold only under decision 72, and only after the pictures. Commit as you go with a plain `git commit`; the pre-commit hook skips itself in worktrees under `.claude/worktrees/`. Rust for anything heavy. Test on the base head and the 57 KOTOR test heads only, never on random slider values. Sub-agents only as judges of pictures. You own `lips.rs` and the lip data; do not edit the files other conversations own, which are the crate `head_eyes` and the eye slider files, `nose.rs`, `brow.rs` and `measure.rs`'s outlines. Do the task without asking for a go-ahead.

**Reporting.** Lead with your viewer's full URL, then what changed, then the pictures, each full path inline next to the paragraph it belongs to rather than listed at the end. Keep the numbers to the ones that decide something. Keep your note in `docs/research/head-notes/` current and committed as you go, because past about 600,000 tokens of context the HQ will stop you and start a fresh conversation from it.

Report back to the conversation that started you (the Face 3D Features HQ) with SendMessage when you finish or when you are blocked.
