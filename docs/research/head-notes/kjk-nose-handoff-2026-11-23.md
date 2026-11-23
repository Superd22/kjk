# The nose, handed to David on 2026-11-23

David is taking the nose out of the Face 3D Features HQ and running it himself.
This note is the whole state. Nothing about the nose is left only in a conversation.

## Where the work is

Branch `nose-lower`, worktree `.claude/worktrees/nose-lower`. Fifteen commits, from
2e5d0466 to f22a24cb. The last two matter on their own. 6f3fe48b commits the ends
repair half done, changing no push's shape, and adds two readings to
`sliders nosetip ends`: `NT_NEAR` says how near each triangle is to turning, and
`NT_WHERE` gives each fault's place in the model frame so it can be circled on a
picture. f22a24cb is the hand-over section at the end of the slices note.
Nothing is folded into viewer 2. Viewer 2's default on port 8765 is untouched and
still shows the live nose.

Three notes carry the detail, and all three are on that branch under
`docs/research/head-notes/`:

- `kjk-nose-slices-2026-11-23.md`, rounds 1 to 6. The measure, the wings, the power
  test, the two corner controls, and the per-head tables.
- `kjk-nose-lower-2026-11-22.md`. Tip fullness and the dimples.
- `kjk-nose-symmetry-2026-11-23.md`. The symmetry pass.

The roadmap's board, on `character-customisation`, carries all of it in entries 0b to
0af under "Now and next", at commits f5ca5fc9 through b3650666.

## What is built, none of it folded

1. **The symmetry pass.** Our tips are crooked because the head mesh's vertices are
   not laid out symmetrically. It mirrors the nose region. Off unless `NOSE_SYM` is
   set, or `NOSE_SYM_BUILD` for the browser module. The tips' lopsidedness falls from
   a median of 1.15 mm to 0.24, where KOTOR's own is 0.18, and the heads over the
   0.8 mm bar fall from 38 to none.
2. **Tip fullness.** Removes the hollow beside the tip. Bastila's hollow went from
   0.32 mm deep to none, measured with this slider alone.
3. **Upper wing width.** Draws the upper wing in or out. Ends repaired, top capped
   at +2.5. It does not hold the widest row, and its hint says so.
4. **Tip corner** and **Tip corner place.** How sharply the tip's front turns into the
   wing, and how far out that corner sits.
5. **Wing shoulder**, built and deliberately left out. See the vertex limit below.

## The three things to know before touching it

**Nothing has ever been solved with all five pieces together.** The Bastila sheet at
`/Users/david/.claude/tools/likeness-fit/hq/parallel/nosecorner/served/sheets/bastila_tip.png`
is a combination of two different solves: the pass and Tip fullness from the nose-fold
solve, the three new controls from a solve that did not include them. Solving all five
together is the first job for whoever picks this up.

**Almost all of Bastila's gain is the pass with Tip fullness.** Those two give her
0.25 mm at the tip and 0.58 below it. The three new controls add 0.02 mm and 0.01 mm.
At her tip she goes from 0.42 to 0.25 mm and below it from 0.98 to 0.57, and her two
sides from 0.11 mm apart to 0.05.

**Her dimples are smaller and softer, not gone.** A faint shadow remains on each side
from the front.

## What no slider can reach

Each side of each row of our tip carries only four vertices, and the base head has no
vertex anywhere near where KOTOR's wing shoulder sits. On the 10 game heads that have
that shoulder, Wing shoulder moves the shape gap's median from 0.470 to 0.468 mm and
no solved head grows one. Bao-Dur's blocky tip and Jolee's square shoulders are the
same family. Reaching them needs more geometry in the tip, which is a vertex-budget
question under A4 and the low-end GPU target in
`2026-11-18-minimum-gpu-target.md`. Nobody has costed it.

KOTOR's corner sits a median of 7.9 mm out and 3.3 mm behind the front. Ours sits
4.9 mm out and 1.5 mm behind.

## What still turns triangles

Nothing may ship turning a triangle. At the held solve's values: Tip corner's low end
turns 4 on Bao-Dur, Carth and pmha06; Tip corner place's low end 4 on the same three
and its high end 7 on Terena Adare, pfha05 and pmha06; Upper wing width's low end 10
on 8 heads. Bao-Dur, Terena Adare and pfha05 turn one even at plus or minus 1, so the
push's shape is wrong on those heads rather than merely too strong. A cap cannot clean
them. The repair was in progress when this was handed over, and its note says how far
it got.

The reason a cap cannot clean those three is worth knowing. On Bao-Dur, Terena Adare,
pfha05 and pmha06 the tip is already nearly folded at the solved values, with cosines
between -0.24 and 0.22 where a healthy head reads 0.70 or more. Carth and the three
cheek heads are different: those are true folds made by the push itself. The close-ups
of the ends were never rendered.

## The measure, and what it may and may not be used for

A horizontal slice at eight heights, set per head from its own landmarks. Six heights
are proven on all four checks. The shape-only score, which scales both outlines to the
same size, is now in Rust and agrees with the Python to a millionth of a millimetre.

Two heights may not be fitted to. The base slice fails check 1, because below the tip
the cut runs into the nostrils; it would need a landmark of its own, such as the top of
the nostril opening, or a reading from below rather than a level cut. The wings slice
is fixed and passes, read at the tip's own height 14 mm deep.

No slice has a pass mark. Where a bar was needed, KOTOR's own left-to-right wobble was
used, which is 0.19 mm at the wings. Do not quote a measure with no pass mark as a
pass or a fail.

## The fold, and the rule in the way

The HQ never folded any of this. Read strictly, decision 72 forbids it: with 26
measures on 57 heads, 1,482 readings, something always reads a shade worse. Held to
live, 52 heads read worse than live by more than 2% of a mark across 173 readings, at
most 0.21 of a mark, and no measure pays a quarter of a mark. On the 17 measures with
a pass mark, the earlier fold candidate was a net gain: passing readings 926 to 933,
heads passing all 17 from 25 to 26, 15 readings crossing into passing against 8 out,
each of those 8 missing its mark by under 20%.

The HQ proposed replacing decision 72's wording for work measured in bulk. David
neither accepted nor refused it. **Decision 72 stands until he says otherwise.**

## Open nose faults, measured and unchased

- Our lower bridge, three quarters of the way to the tip, is too wide on 42 of 57
  heads, by a median of 0.95 mm per side. Ours is flat-topped where KOTOR's is a ridge.
  **David looked and said this one is fine. Do not chase it.** Part of KOTOR's crispness
  there is shading painted into its texture, not shape.
- The lopsided heads pmha06, Darth Arla, pmha01, pmha05 and pfha02 need the symmetry
  pass, not a wing control. The pass alone takes pmha06's wings from 0.79 to 0.28 mm.
- Still 0.5 mm or more at the wings when held: Bao-Dur 0.96 mm unchanged, pfha05,
  Jolee, Dorak, Kenobi, Zez-Kai Ell, improved Bastila, pfha06, Terena Adare and the
  Sith apprentice.
- Kenobi shows a pale facet on top of his left wing in the free solve.
- Terena Adare turns one triangle at her solved value.
- Viewer 2 cannot read Elder A male's held values, because the kit finds his base
  within 2 mm of the tip.
- In the free solve three readings cross from passing to failing: the Exile's wing
  line from below 0.82 to 1.91 mm against a 1.55 mm mark, pfha06's base outline 0.89
  to 1.33 against 1.08, and Jolee's crease top 2.00 to 2.50 against 2.00.
- Older, from before this work: Wing height's top end with Nose length's or Tip
  projection's bottom end folds every head. pmhc04's nostril wing is 2.8 mm short.
  KOTOR's nostril holes are wedges and ours are round spots, which David has ruled out
  of scope. Terena Adare and pmha06 keep a broken tip from Tip projection's low end.

## Ports

Viewer 2's own default is 8765 and is untouched. The nose stacks are 8785 (the
slices and their sheets), 8796 and 8799 (the corner controls, `&nose=corner`,
`&nose=cornerfree`, `&nose=all`). 8775 serves the live nose without the pass.

## Rules that cost us time, learned on the nose

- A hold that lives in the solver's weights is not a hold. Upper wing width was
  specified to hold four things and holds two, because only two are held by its own
  shape. A player moving a slider does not run the solver.
- A guard that picks the share flagging the fewest triangles can pick a share that
  reads a measure badly. A guard must check what it is not optimising.
- A silhouette cannot see a surface. Every nose measure before the slices read an
  outline, which is why the dimple survived for weeks while the numbers said the nose
  was fine.
- A measure that mixes size with shape answers neither question. Scale both outlines
  before comparing.

## Not part of the handed-over work

`crates/character_customisation/head/head_sliders/src/bin/nose_ceiling.rs` appeared
untracked in the worktree at 13:54 on 2026-11-23, written outside this HQ. Nothing
here touched it and it is still uncommitted. It answers the vertex question directly:
it pulls each head's nose onto KOTOR's own surface vertex by vertex with no slider in
the way, on our mesh as it is and on the same mesh with the nose's triangles split
once and twice, then scores each with the nose slices shape-only. The gap left on our
mesh is the most any slider could ever win, and the gap left on the split mesh says
how much of what remains is the mesh's fault.

The viewers on ports 8796 and 8799 were left running.
