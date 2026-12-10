# Review of version 2 of the head measure system proposal (Opus, review 1 of version 2)

Written on 2026-11-23 by an adversarial reviewer running on Opus, for David. The plan under review is `docs/research/2026-11-23-head-measure-system-proposal-v2.md` in the `measure-system` worktree. In this review it is called "version 2". Version 1 is `docs/research/2026-11-23-head-measure-system-proposal.md`. The six reviews of version 1 are in `docs/research/measure-system-reviews/`.

The reviewer changed no file in the repository except this one.

All times in this review are the UTC times stored in the transcripts, as in version 2 and in the earlier reviews. David's local time is one hour later. Version 2 never says which clock its times use, and it should say so once.

## 0. What I read

I read version 2 whole, version 1 whole, and the six reviews of version 1 whole.

I pulled David's own typed messages from every kjk transcript changed in the last six days, 802 files, with a script. The script kept lines of type `user` whose content was text he typed. It dropped briefs ("Read the brief in ..."), resumed-session summaries, system reminders and pasted reports. I then read every message in the head conversations of 2026-11-17 to 2026-11-23 in full. These were the sessions `530a0352`, `ef0788b6`, `f219be06`, `10035d93`, `323ce000`, `78e955ef`, `21573d6d`, `c0e6bd7c`, `fa94c09e`, `52003e36`, `27038a75`, `b2b54de2`, `4706ac25`, `f67bafb9`, `6d717032` and `25f13f40`.

I pulled the messages David sent while an agent was working with a second script. These are stored as text blocks in the transcript, between the words "The user sent a new message while you were working:" and "This is how Claude Code surfaces". A plain extraction misses them. There were 64 distinct ones. I read all of them.

I read the roadmap's "For agents" rules, parts A and B, the start of "Now and next" and decisions 1 to 79. The decisions are split across copies. I compared the copies in `head-paint`, `nose-lower`, `eye-opening` and `brow-slices`.

I read the measures guide in `head-paint`, which is byte-identical to `/Users/david/perso/kjk/docs/research/2026-11-21-head-measures-and-sliders-guide.md`. I diffed it against the diverged copies in `nose-brow-front`, `nose-lower` and `lips-round4`.

I read these notes, in full or in the parts that bear on the plan.
- `nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, lines 1 to 215.
- `nose-lower/docs/research/head-notes/kjk-nose-slices-2026-11-23.md`, rounds 5 and 6 in full.
- `brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`, the parts with the numbers version 2 quotes.
- `eye-opening/docs/research/head-notes/kjk-eye-opening-2026-11-23.md`, the parts with the numbers version 2 quotes, and the "Decision 78" bullet.
- `head-paint/docs/research/head-notes/kjk-nose-handoff-2026-11-23.md`, its section "Rules that cost us time".
- `head-paint/docs/research/2026-11-18-kotor-head-meshes.md`, on which KOTOR heads share a mesh layout.

I read the memory notes `measure-features-not-millimetres`, `measure-before-fixed`, `paint-subagent-rules`, `diagnosis-measures-not-judges`, `kotor-first-then-ranges`, `see-every-step`, `show-dont-claim`, `close-up-checks`, `nose-owned-by-david`, `do-work-in-session`, `fold-into-viewer-default`, `eye-shape-first`, `kotor-heads-as-target`, `everything-through-sliders`, `change-only-what-was-asked`, `one-feature-at-a-time`, `head-roadmap`, `side-by-side-in-engine`, `conversations-not-subagents` and `research-subagents-opus`.

I checked that the tools version 2 names exist. The `zone*.py` scripts are in `nose-lower/crates/character_customisation/tools/python/nose_rebuild/`, and `zone_kotor.rs` and `nose_ceiling.rs` are in `nose-lower/crates/character_customisation/head/head_sliders/src/bin/`. I checked that the rating page `https://claude.ai/artifact/KguvUKgarkhE1dc46fTYJJ` is the one the sub-agent returned on 2026-11-23, and that viewer 2 has an "In dialogue" camera.

## 1. The main question

The question is whether, if we follow version 2, we would finally have a system that leads to good sliders.

**My answer is no, not yet. It is much closer than version 1, and its shape is right, but the chain can still fail in five places, and two of them are the same failure David has complained about all week.**

Version 2 fixed most of what the six reviews found. It defines likeness readings next to fault readings. It adds a construction ceiling, a slider map, a design loop, local, feature and global sliders, unbounded solves for ranges, a variety check and a step where David plays. It splits "fixed" from "done". It bounds the loops. Those are real improvements, and I would keep nearly all of them.

The chain from measure to target to sliders can still fail in these places.

1. **The building half still runs on millimetres.** The readings that judge are about structure. But the three steps that make the sliders are all millimetre steps. The coverage check counts vertex variance. The residual analysis takes the largest vertex movement. The solve makes a vertex gap to the target small. A structure miss that is small in millimetres, such as a corner that turns 17 degrees instead of 26, is invisible to all three. The readings only notice it afterwards, and the only remedy version 2 gives is to change "the weights or the parts". This already happened once. Round 6 of the nose slices built "Tip corner" from the bend reading, then solved it with a millimetre gap, then never read the bend reading again. The solve pushed Tip corner to its soft end on several heads. Section 2.1 below has the evidence.
2. **No likeness reading is proven, and the filter that keeps "real" bends throws away the bends that make a head itself.** Version 2 keeps a KOTOR bend only when "it falls in the same place on many KOTOR heads". A bend that only pmha04 has, or only Male C3 has, is by that rule faceting. It is dropped, and if our head copies it, it reads as a kink, which is a fault. The test of "is our nose pmha04's nose" is exactly the test of those head-specific bends. Section 2.2.
3. **The rating rounds cannot set the pass marks that version 2's verdicts need.** The "Closer?" question compares two versions of ours. It can rank readings and find the smallest difference David notices between two versions. It cannot say when a head is close enough to KOTOR to be "fine". Yet section 6.10 and the bar for "done" need a "fine" mark on every likeness reading. Also, the rating is one verdict per head, while the readings and pass marks are per part. Section 2.3.
4. **"Done" is unreachable again, for faults.** Version 2 says a feature is done only when no head is "a bit off" on any fault reading. At the root's top, the free fit itself, which is the mesh ceiling, has 13 heads a bit off and 3 broken. So no slider set can ever pass. This is the same fault version 2 says it fixed in version 1. Section 2.5.
5. **The proposed guard would let the heads drift.** Version 2 replaces decision 72's guard with one that fails only when a reading crosses a pass mark. The roadmap records that exactly this kind of guard missed a real fault on 2026-11-22. Root width made the bridge width worse on 47 heads, by up to 48% of its mark, and "the old guard missed it because it only stopped a measure from crossing its mark". Section 2.6.

There is also a conflict version 2 does not see at all. Decision 42 says a player's edit goes through "one Rust solver" that "turns every edit into FLAME weights plus our own controls, holding unedited measurements". Version 2's whole slider design assumes the opposite, that "a player who moves a slider never runs the solver". That decides what a slider is, so it must be settled before any slider is built. Section 2.7.

And the plan is very expensive. It asks for about ten new tools, all ported to Rust before use, a reviewed sheet, per-part proofs of up to six reading families, two kinds of rating, two ceilings, targets, a design loop, twelve slider tests, variety and play. It gives costs only for some pieces. My estimate, which is mine and not measured, is one and a half to two and a half weeks before the nose has sliders under this chain. David said on 2026-11-23 at 12:48 "i keep having 10 loops on noses. I'd really want to just finish up." The loop limit is applied per link, so ten links times two or three rounds is twenty to thirty rounds per feature. Section 2.8.

**With the changes in section 13, I think the answer becomes yes.** The most important are these.
- Put structure into the building steps. The solve's objective gets smooth structure terms (normal angles and curvature along the slices), not only a vertex gap. The coverage check and the residual analysis run on reading residuals, not on vertex movements.
- Decide "real" per head, by whether a bend survives smoothing and shows in the game's shading, not by whether other heads share it.
- Add an identity test per part. Our pmha04 nose must be nearer KOTOR's pmha04 nose than any other KOTOR nose, by the proven likeness readings. This is the third clause of decision 3, which decision 43 still relies on, and version 2 throws it away.
- Ask one absolute question per part ("Same as KOTOR?") as well as the pairwise one, so that "fine" has a meaning for likeness.
- Make "done" for faults relative to the mesh ceiling.
- Keep a drift check in the guard.
- Settle decision 42.
- Cut the tool list to what the nose needs first, and apply the loop limit to David's checkpoints, not to each link.

## 2. The most serious problems, in order

### 2.1 The building half still runs on millimetres

**What version 2 says.** Section 10.4, step 1, the coverage check: "For each part, find the main ways KOTOR's 57 targets vary. Check that the planned sliders of the map can explain most of that variation, for example 90%." Step 4: "Stack the 57 residuals of one part, mirrored, and find the single movement that explains most of them across many heads. Principal components find it." Section 2.7 defines a residual as "the difference between the target and the stand-in, part by part". Section 12.1: "The solve makes a smooth objective small: a gap to the target part by part, with weights per part, a curvature or normal difference where the target is a set of values, and a cost on large slider values. The rated readings then judge the result. If the solve does well on its objective and badly on the readings, the objective is the wrong one, and the weights or the parts change."

**Why this is a problem.** All three building steps measure vertex movement in millimetres.
- Principal components of vertex positions rank patterns by their variance in square millimetres. The largest patterns are size, place and broad fullness. A corner that turns 26 degrees on KOTOR and 17 on ours moves a few vertices by a few tenths of a millimetre. It will sit far down the list, below the 90% line, so the coverage check will pass while it is missing.
- The same holds for the residual analysis. The first residual component is the largest leftover movement, not the most visible leftover shape.
- The solve's objective is a vertex gap wherever the target is a mesh. Version 2 adds curvature and normal terms only "where the target is a set of values", which means the nostril holes and the eye. On the nose's skin, which is most of the work, the solve aims at millimetres.

David's whole complaint was that agents "kept glossing over matching the 3D shapes" (2026-11-23, 15:49) and fell back on millimetres. Version 2 moves millimetres out of the judging and keeps them in the building. The readings will then catch the misses afterwards, round after round, which is the loop David wants to end.

**The evidence that this already failed once.** Round 6 of the nose slices note (`nose-lower/docs/research/head-notes/kjk-nose-slices-2026-11-23.md`, "Round 6: Tip corner and Tip corner place") is the slider version 2 holds up as its best example of a reading leading to a slider. The note shows these facts.
- The bend reading of round 5 found KOTOR's corner sharper (a median of 26 degrees) and further out (30% to 50% of the way) than ours (17 degrees, 20% to 30% of the way).
- Round 6 built "Tip corner" and "Tip corner place" from that finding.
- Round 6 then solved all 57 heads against the "plain gap" and the "shape-only gap", which are both millimetre distances. It reports its results in those millimetres. It never runs `breaks.py` on the solved heads.
- In the free solve, Tip corner went to its soft end on several heads. The note's table gives sith_app at -2.05, mod_kenobi at -3.74 and pfhb04 at -4.00. The slider's hint says "a lower value a soft, rounded turn". The population finding was that ours is already too soft. Whether those three heads really have soft corners on KOTOR, nobody checked with the bend reading.
- The note says "Tip corner uses its whole range of -4 to +4 in both solves", and "The changes are small on the renders."

So the reading named the slider, and then the millimetre solve decided what the slider did, and the reading was never asked again. That is the chain version 2 describes, run once, and it did not close.

**What version 2 should say instead.**
- The solve's objective always has a structure term on every part, not only where the target is a set of values. Two smooth terms exist and are cheap. The first is the angle between our normals and the target's normals, per vertex, which is smooth in the slider values. The second is the difference of curvature along each slice at matched arc-length places, which is also smooth once both lines are smoothed alike. The vertex gap stays, with a lower weight, to hold place and size.
- The coverage check runs in reading space. For each part, take the 57 KOTOR heads' structure descriptors (bend places, bend sharpness, proportions) and check that the slider map's rows can move each of them. A row with no slider is a missing slider. This is what the slider map already asks, made into a number.
- The residual analysis runs on reading residuals first. Take, per part, which bends are missing, misplaced or mis-sharpened after the solve, across the 57 heads. A bend that is wrong the same way on many heads names the next slider. Vertex principal components come second, to find the movement that fixes it.
- After every solve, the bend reading is read again on the solved heads, and the report gives it next to the millimetre gaps. A slider built from a reading is not finished until that reading has moved toward KOTOR on the heads that use the slider.

### 2.2 No likeness reading is proven, and the "real bend" filter discards the bends that make a head itself

**What version 2 says.** Section 2.3: "A bend is **real** when it falls in the same place on many KOTOR heads, and **faceting** when it wanders from head to head." Section 6.1, step 3: "Keep KOTOR's bends that are real, which means they fall in the same place across many KOTOR heads. Faceting wanders and drops out." Section 6.1, step 4: "**Extra bends.** Bends of ours with no KOTOR bend of the same sign nearby. These are kinks, and they belong to the fault family."

**Why this is a problem.** The question David asks is whether our nose is pmha04's nose. A nose is recognisable by what it has that other noses do not. The population filter keeps only what many heads share. It removes exactly the head-specific bends.
- The shoulder at the wing's side is on 10 of 45 game heads (nose slices note, round 6). With the threshold at 20 degrees, "no tenth has it on more than 5 heads". Is 10 of 45 "many"? Version 2 does not say. If it is not, the shoulder is faceting, and Jolee's nose loses the feature that makes it Jolee's.
- On 2026-11-21 at 22:30 David said of a nose kink "i get why we need a kink for male C3 and OLD_W_M but on those first 2 it registers as a bug". A kink that only Male C3 and old_w_m have is, under version 2's filter, faceting. If our Male C3 copies it, it is an extra bend, which version 2 calls a kink and puts in the fault family. The system would then punish the slider for doing what David asked.
- On 2026-11-21 at 17:28 David saw "male A2 & A4 still have caveman like sunkhole below the brows". Old_a_m's notch into the inner corners is another head-specific shape that version 1 already named.

The filter also has the opposite hole. Several KOTOR heads share a mesh layout. The KOTOR mesh inventory (`head-paint/docs/research/2026-11-18-kotor-head-meshes.md`) lists pairs and families made "from a commoner head by moving vertices, and the topology stayed the same", such as old_a_m and Jorak, Dorak and old_b_m, and pmhb01 and Gendar. A facet corner on a shared layout falls in the same place on every head of the family. By version 2's rule it is real.

And no likeness reading has been rated against a likeness verdict of David's. The bend reading was computed on one slice (the wings at the tip's height). The shading reading, the surface type and the feature lines do not exist yet. Version 2 asserts what they will do. Section 6.3 says "The coarse scale reads the soft dips that every reading missed on Bastila, Commoner A female and pfha02." No reading of that kind has been run. The only coarse reading that was tried, the kinks smoothed by 2 mm, agreed with David at 0.51 and is not reported to have singled out those three heads.

**What version 2 should say instead.**
- A KOTOR bend is real for one head when it survives smoothing at two scales (it is still there at about 1 mm and at about 2 mm), when its mirror on the head's other side is there too, and when it shows in KOTOR's shading in viewer 2's light. Facet corners vanish as the smoothing grows, and smooth shading hides them. A bend's presence on other heads is reported next to it, as a fact, not used as the filter.
- An extra bend of ours is a kink only when the head's own KOTOR line has no bend of the same sign nearby. It is not a kink because other KOTOR heads lack it.
- Section 6.3's claims about what the new readings will catch are written as hopes, to be proven, not as facts.
- Before any new rating page, the likeness readings are tested on the verdicts David already gave. Section 4 lists them. That costs David nothing.

### 2.3 The rating rounds cannot set the pass marks the verdicts need

**What version 2 says.** Section 8.1: "**Closer?** KOTOR's head in the middle and two versions of ours on either side, in shuffled order. 'Which is closer to KOTOR's shape? Left, Right, or I can't tell.' This rates the likeness readings." And: "The pass mark for likeness is the gap at which 'I can't tell' starts to win." Section 6.10: "A head is fine on a feature when every kept reading of every part is under its fine mark. It is broken when any reading is over its broken mark." Section 13.1: "Most heads read fine on the likeness readings."

**Why this is a problem.** There are four separate faults.

First, a pairwise question gives a threshold on the *difference* between two versions. It does not give a threshold on the *distance* to KOTOR. "I can't tell left from right" when both are 0.6 mm off says nothing about whether 0.6 mm off is fine. So the likeness readings have no "fine" or "broken" mark, and section 6.10 cannot be applied to them. Section 13.1's "most heads read fine on the likeness readings" has no meaning.

Second, the rating is one verdict per head, but the readings are per part. If David says "Left is closer" for pmha04's nose, the agent cannot tell whether the root, the bridge, the tip or the wings made the difference. A reading of the wings is then credited or blamed for what the root did. To calibrate a part's reading, the question must be about that part, with the part shown and the rest the same. The nose has about six parts (the root's top, the bridge, the tip, the wings, the base and the nostrils). That multiplies the pages.

Third, the families overlap. A crater makes the shading reading (a likeness reading) and the dent reading (a fault reading) both fire. If version A has a crater and version B does not, David picks B as "closer", and the shading reading gets credit for agreeing on likeness when it only saw the fault. The pairwise question cannot separate a likeness win from a cleanliness win.

Fourth, the layout. The guide, section 7, says "Fable judges chose by position on every stacked sheet in two conversations, even with the sides swapped and with enlarged side-by-side crops". Its advice is "show each attempt alone against KOTOR, with the pictures shuffled, and ask for a score". Version 2's "Closer?" layout is the stacked layout the guide warns about, with KOTOR in the middle. A person has position habits too. Shuffling averages them out, but it turns them into noise in a test that has few answers to spare.

There is also evidence that the pairwise question will often end in "I can't tell". On 2026-11-22 at 22:40 David wrote "i don't understand what i'm seeing in the sheet, live & held look identical to me". On 2026-11-23 at 10:42 he wrote "I don't much see improvement on the nose dude" after the wings' gap fell from 0.49 to about 0.39 mm. When two versions differ by a few tenths of a millimetre, most heads give no information.

**What version 2 should say instead.**
- Each part gets an absolute question and the identity test (2.4). The absolute question shows KOTOR's part next to ours, the part ringed, and asks "Same, Close, or Different?". This was proposed by review 2 and review 5, and version 2 dropped it without a reason. The guide records that David has used single cards marked "Same" or "Not the same" before.
- The pairwise question stays for one job, which is "is the new version better?". It is not used to set "fine".
- To give the scale its ends, the page includes some pairs that are deliberately far apart, such as our Kreia next to KOTOR's Bastila, and some deliberately broken versions, such as the free-fit root `k10`, which read 29 heads broken. Review 2 proposed mismatched pairs. Version 2 dropped them without a reason.
- Each reading belongs to one family only. A reading that sees both faults and likeness, such as the shading reading, is either computed on skin the fault readings call clean, or it is rated against both questions and kept only where it agrees with the likeness one.

### 2.4 Version 2 throws away the identity test, which is the most direct answer to "is our nose pmha04's nose"

**What version 2 says.** Section 14: "Decision 3: 'within 0.5 mm of the KOTOR head, no zone worse than 0.75 mm' | Pass marks come from rating rounds, not millimetres | Retire decision 3".

**Why this is a problem.** Decision 3 has three clauses. The third is "and it is nearer its own KOTOR head than any other". Decision 43, which version 2 keeps, still says "as long as the identity test still passes and the heads still read as their KOTOR originals". The roadmap's "Where things stand" records "The identity test passes on all 57 heads over the whole face". Version 2 quotes only the millimetre clauses and retires the whole decision. It never mentions the identity test.

The identity test is exactly David's question, asked of the readings. If our pmha04 nose, read by the proven likeness readings, is nearer KOTOR's pmha04 nose than it is to any of the other 56 KOTOR noses, then it reads as pmha04's nose and not as a generic nose. It needs no pass mark from David, because it is a ranking. It costs nothing to run once the readings exist. It is the same idea as check 3 of the proof ("a head's left side must find its own right side"), turned onto our stand-ins.

It also catches the failure David saw on 2026-11-17 at 23:38: "dude AL our nozes look the same to me". A system whose stand-ins all look alike fails the identity test even when every stand-in is "close".

**What version 2 should say instead.** Retire decision 3's millimetre clauses. Keep its third clause, per part, with the proven likeness readings: for each part, each stand-in must be nearer its own KOTOR head than any other KOTOR head, or second-nearest at worst, on most heads. Report the rank of the own head per part. Use it in "done" next to David's verdict.

### 2.5 "Done" and "fixed" are unreachable again for faults

**What version 2 says.** Section 13.1: "**No faults.** No head is broken or a bit off on any fault reading, apart from broken references." "A fault David reported is **fixed** when the reading of that exact part says fine on all 57 heads, apart from broken references".

**Why this is a problem.** At the root's top, the nose rebuild note gives the free fits "41 fine root tops, 13 a bit off and 3 broken". The free fit is version 2's mesh ceiling. If the mesh, pulled freely onto KOTOR, leaves 16 heads short of "fine" on the root-top kinks, no slider set will do better. Version 2's own section 3, item 6, criticised version 1 for exactly this: "It asked for fine on all 57 heads, while the free fits themselves had only 41 fine root tops." Version 2 kept the same bar for faults and for "fixed".

There is a second reason it may be unreachable. David himself rated 12 of 25 heads "a bit off" on the page of 2026-11-23, against 10 fine. "A bit off" is common, not rare. A bar of zero "a bit off" heads on every fault reading of every part asks for something David has not rated any version as having.

**What version 2 should say instead.**
- A fault reading's bar is relative to the ceiling. No head is worse than its mesh ceiling on any fault reading, and no head is broken. A head the ceiling cannot make fine is named as a ceiling limit, with its reason, and shown to David.
- The memory note "measure-before-fixed" says "fine on all 57 heads". Version 2 should ask David to amend it to "fine on all heads where the mesh ceiling is fine", because the plan's own numbers show the stricter rule cannot be met at the root.
- Before the bar is used, the free fit's 13 "a bit off" root tops should be looked at. Either the bending penalty leaves kinks a person does not see, or the kinks read something real. If the former, the kink pass marks are too strict.

### 2.6 The replacement guard would let every head drift to the edge of its band

**What version 2 says.** Section 12.2: "The guard proposed here fails only when a rated reading crosses a pass mark for the worse... A reading that moves inside its band is not a regression, because the rating says David cannot see it."

**Why this is a problem.** The roadmap's "Now and next", item 0e of the nose-to-brow work (head-paint copy, line 268), records this on 2026-11-22: "the slider's fade reached down to the height where the kit reads the bridge width, so the first shape made the nose's bridge width read worse on 47 heads by up to 0.99 mm, which is 48% of its 2.07 mm mark, and the old guard missed it because it only stopped a measure from crossing its mark." That is version 2's guard. It already missed a real, systematic fault once.

The band argument also fails over time. The root-top kinks' "fine" band runs from 0 to 0.4. A change that moves every head from 0.1 to 0.35 passes the guard. The next change moves them across. Each change looks harmless, and the system drifts toward the edge of every band. Pass marks set from about 25 ratings are also uncertain (section 6 below), so "inside the band" does not mean "David cannot see it".

**What version 2 should say instead.** The guard has three parts.
1. No head crosses a pass mark for the worse. This is version 2's rule.
2. No systematic drift. The median change of each reading over the 57 heads must not be worse than a stated share of its band, for example a tenth, and no more than a stated number of heads, for example five, may be worse by more than the reading's wobble.
3. The guide's rule stays as a backstop. No head is worse than its wobble on three or more readings.
Decision 72's 2% tolerance was found unmeetable by the Face 3D HQ, so it should go, but it should be replaced by a drift rule, not by nothing.

### 2.7 Version 2 does not see that decision 42 decides what a slider is

**What decision 42 says.** "In viewer 2, the player picks one of the 8 starting heads, then moves 13 named shape sliders (lip thickness, eye shape, ear protrusion, forehead height, eye size, jaw width, nose size, nose shape, face proportions, cheek shape, chin shape, eye spacing and mouth size) or drags about 5 handles (nose tip, chin, jaw corners, mouth corners). One Rust solver, compiled to WebAssembly, turns every edit into FLAME weights plus our own controls, holding unedited measurements and keeping the face plausible."

**What version 2 says.** Section 2.7: "**Hold.** A reading that a slider keeps still by its own movement, with no solve. A player who moves a slider never runs the solver, so a hold that only the solver keeps is not a hold." Section 10.1: feature sliders are "a fixed mix of local sliders". Section 2.7: "**Slider budget.** ... David set the nose's at 20".

**Why this is a problem.** These are two different designs.
- In decision 42's design, the player moves 13 high-level sliders, and a solver keeps the other measurements still on every edit. Holds live in the solver, by design. The nose has two sliders, "nose size" and "nose shape".
- In version 2's design, the player moves local sliders directly, holds must live in each slider's own movement, and the nose alone has up to 20 player-facing sliders, plus feature sliders on top.

Version 2's section 14 lists decision 47 and decision 48 but not decision 42. Its whole slider method, the definition of a hold, test 2 of section 11 ("Holds without a solve") and the budget all assume decision 42 is gone. The nose handoff's lesson "A player moving a slider does not run the solver" was true of the sliders as built, but decision 42 says the plan was to make it false.

David's own words point both ways. On 2026-11-19 at 20:31 he said "if we have an algorithm that solves 300 sliders in 0.5 sec that's great: it proves it's doable. Practical is left for me as 'fun'." On 2026-11-23 at 13:30 he said "<=20 sliders is fine with me".

**What version 2 should say instead.** Section 14 gets a row for decision 42, and section 17 gets a question for David: "Does a player's edit run a solver that holds the other readings (decision 42), or do the sliders hold them by their own movement?" If the solver stays, the hold test changes to "holds with the editing solver", the feature sliders are solver targets rather than fixed mixes, and the slider budget counts what the player sees, not the local fields underneath.

### 2.8 The plan is too heavy to reach sliders soon, and its loop limit multiplies the loops

**What version 2 says.** Section 4: "**Loop limit.** Each link gets at most two or three rounds of fixes." Section 15.1: "One command per feature and version produces ... The HQ refuses any report that does not include that command's output." Section 15.4 lists nine tools to build. Section 15.4 also says "the first step is to commit the tools and the data they need, and to port the readings to Rust."

**Why this is a problem.**
- Ten links with two or three rounds each is twenty to thirty rounds per feature before the work must stop. The guide's rule was "Diagnose and measure first, then plan, then run 2 to 3 loops of fixes at most, and stop for David" for a whole piece of work. The memory note "Head work rules" says "two rounds then David". Applied per link, the limit grows tenfold.
- The tools to build are a bend matcher, a normal readback, surface types and feature lines, outline overlap and turntable silhouettes, a plate reading, residual analysis and the slider map table, the cancelling ratio and the same-effect test, a two-question rating page generator, and the one command. All are to be in Rust before they are shared. Version 2 costs only the normal readback ("about one day") and the sliders ("about an hour per new slider"). My own estimate is four to eight days for the tools, and a few more days for the nose's proofs, ratings, ceilings, targets and design loop. That is one and a half to two and a half weeks. This is an estimate, not a measurement.
- The HQ cannot accept any report until the one command exists. So nothing can be reported until every tool is built.
- The nose has no HQ. The memory note "nose-owned-by-david" says "Only David and the main Claude session work on it. Nothing about the nose is reported to an HQ." Section 15.1's HQ rule does not apply to the feature version 2 sends first.

**What version 2 should say instead.**
- The loop limit applies to David's checkpoints. Between two times David looks, the work runs at most two rounds of fixes, whatever links they touch.
- The one command is built in stages. Its first stage is the stage table, the overlays and the readings that exist. Each new reading joins it when proven.
- A first, short path for the nose, with the cut tools of section 11 below, is written as its own plan, with a day count.

### 2.9 Version 2 bans the millimetre gap by fiat, and uses a cleanliness rating as evidence against it

**What version 2 says.** Section 2.4: "**Residual gap.** ... It is a diagnostic and a check. It is never called shape." Section 6.9: "The residual gap, the surface gap map and the front depth map stay as pictures and checks. They are not scores of shape... A distance is allowed as a proven, rated reading of place, never as 'shape'." Section 3, item 2: "It defined shape as 'the same distance after the lining-up rule'. That reading agreed with David at 0.29."

**Why this is a problem.**

First, version 2 contradicts itself. Its section 3, item 1, says the rating page of 2026-11-23 "rates cleanliness", so a likeness reading could not agree with it. Then item 2 uses the same page's 0.29 as proof that the distance reading fails as a likeness reading. Both cannot stand. The 0.29 says nothing about likeness.

Second, the only likeness verdicts David gave this week are on versions, and at that level the shape-only gap went the same way as he did. The rebuild of 2026-11-23 lowered the median shape-only slice gaps at the lower bridge from 0.51 to 0.36 mm, at the tip from 0.40 to 0.31, below the tip from 0.57 to 0.35 and at the wings from 0.45 to 0.34 (nose rebuild note, "The numbers of the served version"). David called it "way way way better than before" (14:21) and said "on the shape itself, the nose are great" (14:44). The HQ round that moved the wings' gap only from 0.49 to about 0.39 drew "I don't much see improvement on the nose dude" (10:42). So the gap tracked David's version verdicts in direction, and its size said when he would notice.

That does not make the gap a shape reading. Version 2 is right that it cannot count bends. But version 2's own method is to let David's ratings decide which readings are kept. Banning a candidate before the likeness rating has run is the opposite of that method.

**What version 2 should say instead.** The residual gap is never *called* shape, as version 2 says. It is a candidate likeness reading like any other, and it goes into the first likeness rating. If it agrees with David, it is kept, as one reading among several, never alone. The 0.29 is removed from section 3 as evidence.

### 2.10 Version 2 invalidates the only rated reading without saying so

**What version 2 says.** Section 5.3: "Subdividing KOTOR's mesh is allowed only when a reading is proven both with and without it."

**Why this is a problem.** The root-top kinks, the only reading rated against David, read KOTOR's mesh "subdivided twice by the butterfly scheme" (nose rebuild note, "The zone measures, first version", `zone_kotor`). That reading has not been proven without the subdivision. Under version 2's rule, the pass marks of 0.4 and 1.5 are not valid until it is. Version 2 still uses those numbers throughout (sections 3, 4, 9.2, 13.1 and 16) as if they were.

**What version 2 should say instead.** The root-top kinks are re-proven on KOTOR's own triangles before their pass marks are used again. If they do not pass without the subdivision, the stage tables and the "41, 37, 35" numbers are marked as read on a subdivided reference.

### 2.11 Version 2 builds its slider method on a reading of the wing that the wing work itself overturned

**What version 2 says.** Section 9.3: "The nose wing. David at 11:54 on 2026-11-23: 'our curve has one control, kotor seems to have 3'. The HQ answered: 'A single arc can be pushed in and out, which is all Upper wing width does, but it can never grow a shoulder ... no amount of sliders on a one-control curve will fix a three-control shape.'" Section 3, item 4: "This week the construction was the limit at least four times: the nose wing as one arc, the jaw corner, the eye's pointed tips and pmhc04's forehead."

**Why this is a problem.** The HQ's answer at 11:55 was a guess made in chat. The nose slices note measured it in rounds 5 and 6, later that day, and found otherwise.
- Round 5, "What our curve can express": "So the curve can already express KOTOR's wing at this slice. Expressive power is not what is missing. What blocks a fit is that every mix which matches this slice also moves the nose's other views". The best mix of the existing sliders brought the radius gap from 0.67 to 0.20 mm.
- Round 5, "The wing's breaks": "So KOTOR's wing at this slice has one sharp corner on nearly every head and a shoulder on some, not three breaks."
- Round 6: the shoulder is on 10 game heads, and "the base head has no vertex" there. That is a mesh limit, not a construction limit.

So the wing is evidence for two things version 2 already covers, a missing hold and a mesh limit. It is not evidence for a construction limit. pmhc04's forehead ran its slider to the top of its range, which is the range circle of section 10.6, not necessarily a construction limit. Whether the eye's pointed tips are part of the look is version 2's own open question 7. That leaves the jaw corner as the one clear construction limit of the week. The construction ceiling is still worth keeping, because it is cheap. But section 3's "at least four times" and section 9.3's wing example should be corrected, because an agent who reads them will rebuild constructions that are not the problem.

## 3. The vocabulary

David asked for "good vocabulary on what is a measure/overlap/wtv" (2026-11-23, 16:02). Version 2's section 2 is a big improvement on version 1. Its definitions of reference, landmark, slice, outline, bend, structure, overlay, overlap, kink, measure, wobble, spread, construction, control, field, support, fade, key, target, slider, hold, solve, preset and stand-in are mostly clear. But the document does not use its own words in one sense each, and several words David uses have no definition that fits his use.

### 3.1 Words version 2 uses in more than one sense in its own text

**"Fold" has four senses in version 2.** Section 2.5 says "The word 'fold' keeps only its meaning from decision 54, an anatomical crease in the paint." Then version 2 itself uses it four ways.
- For turned triangles. Section 10.2: "Inner corner depth folded the lid". Section 10.4, step 5: "If its ends fold, it gets keys." Section 11, test 12: "How close each preset is to folding" and "the tip was already nearly folded". Section 6.6: "the fold guard missed fanning lid plates".
- For merging into viewer 2's default. Section 13.2 is titled "Folding into live". Section 4: "this proposal is folded into the measures guide".
- For the brow's sharpest-bend reading. Section 5.3: "subdivision moved the sharpest folds by 22 to 40 degrees ... and the fold check failed".
- For the anatomical crease, which is the one sense it allows.
It should say "turns triangles", "goes into live" and "the brow's sharpest bend" for the first three.

**"Fit" has at least four senses, although version 2 says "A solve is never called a fit".**
- The free fit, which is defined.
- A solve. Section 5.4: "the version 4 eye handles fitted on the wrong centre". The eye handles were solved.
- Slider design. Section 4: "A slider fitted to a broken target copies the target's faults."
- Per-head values set outside the sliders. Section 12.1: "Values that a fit sets outside the sliders, such as the lid's per-head values". Section 12.4: "the lid's per-head fits".
- Our head made to look like a KOTOR head. Sections 2.1 and 5.3: "never our fit of it", "never our fit".
- Fitting in general. Section 7: "before anyone fits to it". Section 12.1: "The system is fitted".
Only "free fit" should keep the word. The others should be "solved", "designed", "per-head value" and "stand-in".

**"Hold" has two senses.** Section 2.7 defines a hold as what a slider keeps still "by its own movement, with no solve". Section 9.3 then says the construction ceiling has "no ranges, no holds and no penalty", which means the solver's constraints (decision 72's "held to live"). Section 3 says "A solver held to it". The solver's sense should be called "a constraint" or "held to live".

**"Measure" is used as "reading".** Section 2.5 defines a measure as a whole feature's bundle. Section 5.6 then says "the lid's two measures were both read from the front", and section 12.2 says "that share then read a measure badly". Both mean readings. Section 12.2 and section 14 quote decision 72's "no head gets worse on any measure", where "measure" is the old kit's per-head number. The old meaning should be translated when quoted.

**"Zone" is used in the old sense.** Section 2.2 says version 1's use "is dropped". Section 6.6 then says "failure 2 of the week was a broken zone that no measure read", and section 16 says "Its zone measure was also built after the fit". Both are the old sense. David's own sentence, "we need good zone measures first", is the brief of the whole plan, so his sense of "zone" (the skin a measure reads) will keep coming back. Version 2 should map it once: "David's 'zone measure' is a feature's measure, read on its region".

**"Value" has two senses.** Section 2.5: "**Value.** The number one reading gives for one head in one version." But "slider values", "solved values" and "target values" are used throughout (sections 2.6, 2.7, 10.6, 12.1). Section 2.6's "construction ceiling" is "The construction's values when every control is solved freely", which can be read as the controls' values or the readings' values. A slider's number should be "a setting", or the reading's number should be "a score".

**"Residual" and "residual gap" are two different things with nearly the same name.** Section 2.4: "**Residual gap.** The mean two-way distance between two lines or surfaces after the line-up rule". Section 2.7: "**Residual.** After a solve, the difference between the target and the stand-in, part by part." An agent will mix them. One of them should be renamed, for example "leftover" for the second (review 5's word).

**"Proof" has two definitions.** Section 2.5: "**Proof.** The four checks of decision 49". Section 7.2 then gives "A different proof for fault readings" made of three other checks. The definition should say "the four checks for a likeness reading, or the three checks of section 7.2 for a fault reading".

**"Region" is defined twice.** Section 2.2: "**Region.** The skin a feature's measure reads." Section 2.3: "**Area.** A closed region seen from one view". The second is a 2D picture region, not skin. Say "a closed shape seen from one view".

### 3.2 Definitions that contradict how the readings are computed

**"Fault reading" and "kink".** Section 2.5: a fault reading "finds damage on our head that no KOTOR head has there". But a kink is computed against the head's own KOTOR line, not against all KOTOR heads. A bend that pmha04 has and Bastila does not is "damage no KOTOR head has" on neither of them under the first definition, and a kink on our Bastila under the second. The definition should say "that its own KOTOR head does not have there".

**"Kink" is defined twice, and the two overlap with a likeness reading.** Section 2.5: "an extra bend: a bend of our line sharper than any bend of the same sign in KOTOR's line within 2 mm." That is how `zone_cutscore.py` computes it, as excess sharpness. Section 6.1: "**Extra bends.** Bends of ours with no KOTOR bend of the same sign nearby. These are kinks". That is an unmatched bend. Under the first, a matched bend that is too sharp is a kink. Under the second, it is a "mis-sharpened bend", which section 6.1 calls a likeness miss. So one too-sharp bend counts in both families, and the two families' ratings are confounded. Version 2 should choose. My suggestion is that a kink is an unmatched bend of ours, and a matched bend that is too sharp is a likeness miss, unless it is sharper than any bend KOTOR has anywhere on that part, in which case it is also a fault.

**"Likeness reading" is defined as comparing our head with its own KOTOR head, but version 2 uses it on pairs of KOTOR heads.** Section 2.5: "A reading that compares our head with its own KOTOR head." Spread (section 2.5) is "How much a reading's value differs between two different KOTOR heads". Check 3 (section 7.1) compares a head's left side with every other head. The variety check (section 12.3) compares the presets' spread "on each likeness reading" with KOTOR's. B1 (section 5.7) is "the spread of each likeness reading across KOTOR's heads". All of these need a likeness reading to be a comparison of *any* two heads. The definition should say "A reading that compares two heads, part by part, after the line-up rule. Used on our head against its own KOTOR head, it is a likeness score. Used on two KOTOR heads, it gives the spread." And section 2.5's "value ... for one head" should be "for one pair of heads".

**Version 2 has no word for a reading of one head alone.** Bend places, bend sharpness and proportions describe one head. The variety check, the coverage check and the slider map need them. Review 5 called this kind of quantity a descriptor, in effect. Version 2 should add "**Descriptor.** A number read on one head alone, such as the place of the wing's corner as a share of the line, or the root's width divided by the eye spacing."

**"Overlap" has no definition for an open line, which is what David asked about most.** Section 2.4 defines overlap as "the shared area divided by the combined area" of "two areas or outlines". A slice is an open line. It encloses no area. David's most-used phrase this week was "shape overlap at an horizontal slice" (2026-11-23, 10:42) and "slices, SHAPE overlap as opposed to just plain size area, curves" (12:48). Under version 2's words, a slice has no overlap. Version 2 must say what "shape overlap" of a slice is. Two options exist. The nose slices' `shape_only` already closes each slice against its depth line to get an area, so overlap can be the shared area between the two closed shapes. Or the overlap of a slice is its structure match (6.1), drawn as an overlay. Either is fine, but one must be chosen.

The existing eye opening score is also a different number from version 2's overlap. The eye opening note scores "the share of KOTOR's area where exactly one of the two shows eye". That is the area that does not overlap, divided by KOTOR's area, where zero is perfect. Version 2's overlap is the shared area divided by the combined area, where one is perfect. An agent reading the eye note will call its number "overlap" and get it upside down. Version 2 should give the conversion, or rename the eye note's number.

### 3.3 Words used in the notes that version 2 does not map

**"Handle".** Section 2.7: "A slider the player moves by dragging a point on the head." In the notes, "the ten handles" of the eye curve are construction controls shown as sliders (eye opening note, "Decision 78" bullet). In the nose rebuild, "The handles (`design.py`)" are sliders each made by moving one point by 1 mm. Decision 42's handles are dragged points. Version 2 should say that the old "handles" of the eye curve are controls, and the nose rebuild's "handles" are point fields.

**"Shape-only gap"** is the name of the main reading in the nose slices note and in `nose_slices::shape_only`. Under version 2 it is a residual gap with size taken out. Version 2 should say so once, so that agents reading the notes know which word it maps to.

**"Calibration"** is correctly kept for decision 62. Version 2 uses it only in that sense. Good.

### 3.4 Words version 2 uses and never defines

- **Correspondence** (section 9.2). It should be defined as "the same anatomy on the same vertex on every head".
- **The head's own frame** (sections 2.4 and 5.4). It should say what the origin and axes are.
- **Mirror line** (section 5.3). It should say how it is found ("by the eye centres", from the brow slices note).
- **Hold list** (section 11, test 2). It is the slider map's column of readings a slider must keep still.
- **Identity test.** Not in version 2, but decision 43 relies on it. See 2.4.
- **Game heads** against **mod heads.** The bend realness and check 3 are run on 45 game heads. The "57" elsewhere includes 12 mod heads. Version 2 never says which counts where.

### 3.5 Shape, proportion and place against decision 49

Version 2 defines place as "Where a part sits in the head's own frame, in millimetres. A place is a position, not a proportion." Decision 49 says "proportions (where the feature sits and how big it is, as ratios of the face)". The guide says "A proportion is where the feature sits and how big it is, as a ratio or a named length." So version 2 changes decision 49's and the guide's definition of a proportion. That may be right, and it follows David's "not in position but in actual size" (2026-11-21, 23:04). But it is a change to a decision, and section 14 does not list it.

Version 2 also changes decision 49's definition of shape, from "outlines from the front, the side and below, compared after position and size are removed" to structure of slices, outlines, areas and surfaces. Section 14 lists decision 49 only for size. It should list the change of what "shape" means.

## 4. Would the likeness readings tell whether our nose is pmha04's nose, and would they have agreed with David where the kinks did not?

### 4.1 What the readings would see on pmha04

David's faults on pmha04 were a crater at the top of the nose seen from the front (14:48), a broken root that is "completely fucked" (14:53), and later "on the shape itself, the nose are great" (14:44). So his verdict on pmha04's rebuilt nose was "the shape is right, the root is broken".

- The kinks saw the root. They ranked pmha04 first of 57 in the rebuilt version.
- The bend matcher would see whether pmha04's wing corner is in KOTOR's place, and whether pmha04's shoulder (pmha04 is one of the 10 heads with a shoulder) is there. It cannot be there, because the mesh has no vertex for it. So the bend matcher would report a missing bend on pmha04, which is a mesh limit. David did not mention it.
- The shading reading would see the crater, as a band of normals pointing the wrong way. That is a fault, read by a likeness reading (see 2.3).
- Nothing in version 2 answers "is this pmha04's nose rather than a generic nose". Only the identity test of 2.4 does.

### 4.2 The heads where the kinks did not agree with David

On the page of 2026-11-23, David rated Commoner A female, Bastila and pfha02 "a bit off", and the kinks read them near zero. The nose rebuild note says they have "a soft, shallow horizontal dip across the root". It also says Bastila "ranks 44th to 50th in every version, so her 'lil crease' may be below what the kinks read", and links her crease to "a dark horizontal band across the top of the root".

- **The bend matcher would probably miss them.** It is built for sharp corners. It reads a turn over 0.75 mm on each side and calls a peak over 20 degrees a break. A soft, shallow dip is neither sharp nor at a fixed place across heads. On vertical slices, the dip is a gentle sag that falls below the threshold. On horizontal slices, it is a soft concave stretch, again below the threshold.
- **The shading reading would probably see them,** because the note describes the band as dark in viewer 2's light, and a band of tilted normals is exactly what it reads. But version 2's shading reading has a practical problem it does not mention. It lines up two *pictures*, so a pixel on our head is compared with the pixel at the same place on KOTOR's picture, not with the same point of skin. Near an edge, or where the two noses differ in place by half a millimetre, the normals differ because of place, not shape. Version 2's check 1 (the head's left against its own mirrored right) will show how big that error is. The cost of "about one day" assumes it is small. It may not be.
- **The coarse surface type would probably see them,** if it is built. A soft dip turns a dome into a saddle or a shallow cup at the 3 to 5 mm scale.

So the honest answer is that the shading reading and the coarse surface type would likely have agreed with David on those three heads, and the bend matcher would likely not. None of this has been run.

### 4.3 Where the readings would disagree with David

David's verdict was not consistent across the day, and the readings cannot be expected to agree with all of it.
- At 14:44 he said "on the shape itself, the nose are great". At 14:53 he said the zone between the inner corners "is by far the worse across all faces ... it's bad on most faces". At 15:39 he rated 10 of 25 heads "fine".
- At 14:38 he called Bastila's crease "really really bad", at 14:44 "a lil crease", and at 15:41 he said of the three soft-dip heads "that might be fine tbf".

Version 2's known-miss rule (section 8.4, step 4) handles this well. Its five repeats are too few to measure David's own consistency (section 6 below).

### 4.4 A free first test

Before any new rating page, the likeness readings can be tested against verdicts David already gave, at no cost to him.
- The rebuild on port 8801 against live. David: "way way way better" (14:21) and "on the shape itself, the nose are great" (14:44). Every likeness reading should prefer the rebuild on the tip, below the tip and the wings.
- The HQ's wing rounds against live. David: "I don't much see improvement on the nose dude" (10:42). The readings should show a change below or near the smallest step David notices.
- The slice at KOTOR's tip. David: "if you slice at kotor's nose tip, our wingtips are sooo wrong on some heads" (11:15). The bend matcher should rank those heads worst. Which heads he meant is in the HQ conversation `4706ac25` around that time.
- The lid seen from above. David: "on bastilla the problem is ABSOLUTELY obvious when looked from the top ... it looks like it does from the front but that's it" (mid-turn message, 2026-11-22). Any lid reading that passes Bastila from above fails.
- Male C3 and old_w_m's nose kink, which David wants kept (2026-11-21, 22:30). Any filter that makes it a fault fails.

## 5. The slider method

### 5.1 Would it produce sliders a player can name?

Mostly yes. Step 2 starts from hand-named sliders, and step 5 has a person name each new one, with the rule "If nobody can name it, it is probably two things". That is right.

But two habits of principal components will fight the naming.
- A feature whose *place* varies across heads, such as the wing's corner at 30% to 50% of the way out, does not come out as one component. It comes out as a series of components that look like ripples, because a moving bump is not a sum of a few fixed bumps. Round 6 saw a hint of this: "The first two patterns of the head-to-head difference carry 84% of the spread. One is a bump at the corner against its flanks, and the other moves fullness from near the front to further out." Neither is "move the corner out". The slider "Tip corner place" had to be built by hand as a push that depends on the skin's angle. The design loop should say that a moving feature gets a hand-built control that moves it (as section 10.5 says for corners), and that principal components are not used for it.
- Splitting a part when a component cannot be named (step 5) changes the landmarks and the parts, and so changes the readings that were proven per part. That sends the feature back to link 3. Version 2 should say that parts may be split only into named pieces of the same part, with the part's readings unchanged.

### 5.2 Would it reach KOTOR's heads?

Only as far as the millimetre objective lets it (2.1). The structure misses will be found after each solve, not driven by it.

David's first idea for reaching likeness was curves. On 2026-11-17 at 10:26 he wrote "Not just a slider but a some amount of N point (and we can fix or bound the number of points per) curves for shape of mouth/lips/eyes/eyebrow/cheeks/jawline/...". At 12:41 the same day he wrote "I would think jaw/chin/forehead/brows/cheek/nose would fit very well with curves. Like why wouldn't we have 2 or 3 on different axes?". The eye curve, a curve with ten handles, is the construction that gave his "some are really really good" (2026-11-21, 17:28). Version 2's design loop starts from bump fields and principal components. It mentions curves only as "more control points" when the construction ceiling fails. For features whose structure is a line with a few bends (the wing's outline, the lip's ends, the lid's edge, the brow's line, the jaw's line), a curve with a bounded number of control points is the natural construction, and each control point is a row of the slider map. Version 2 should say when to start from a curve and when from bumps.

### 5.3 Would the sliders tear at their ends?

Version 2's rules on fades are better than version 1's, but one rule is wrong and one is missing.
- Section 10.2 says "Where two parts meet, their fades overlap, so that the weights add to one across the boundary." That keeps the skin smooth when both sides move together. It does not stop the crease when one slider moves alone. A single slider still fades to zero at its edge, and if the movement is large and the fade is short, the edge is a step. That is exactly the crease from eye to eye of 2026-11-23, which came from "fading the new sliders out at the root". The rule that is missing is that a fade's width grows with the slider's largest movement. The slope of the movement across the fade must stay under a stated bound at both ends of the range, so that the kinks and the shading pass there. Test 6 of section 11 detects the fault. The design rule would prevent it.
- Feature sliders are fixed mixes of local sliders (section 10.1). A feature slider at its end adds to each local slider's setting. A head with "Nose size" at its end and "Tip corner" at its end then has an effective Tip corner setting beyond Tip corner's own range, which no test has seen. Version 2 should test the ends on the effective local settings, and add the pairs of a feature slider with each of its local sliders to the corner test.
- Version 2's symmetry test (test 7) says a slider that makes the head lopsided fails. Decision 79 records that "a symmetrical bump that slides the skin 3 mm makes 1.05 mm of asymmetry" on our layout, because the mesh is not mirror-symmetrical, and David's bar is "not SO asymetric". So test 7 needs a tolerance, set against KOTOR's own left-right difference (a median of 0.18 mm at the tip, decision 78) and David's bar. Without it, every slider that slides skin fails.

### 5.4 Ranges

Section 10.6 is right. It fixes the circle the reviews found. It should add that the unbounded solve uses the structure terms of 2.1, or the ranges will be set by millimetre solves.

### 5.5 David plays too late

Section 13.1 has David play at the end, after twenty sliders, ranges, variety and guards. This week's most useful slider feedback came from David playing early, on few sliders (2026-11-19, 22:10, eight lines on nose round 1; 2026-11-20, 12:10 and 15:25, on the eyes). A short play after step 2 of the design loop, with the first six to ten sliders, would catch "Shape 2" kinds of faults before the residual loop builds on them. It costs David a few minutes.

## 6. Are the rating rounds affordable and statistically sound?

### 6.1 David's time

Version 2 estimates fifteen minutes for 57 heads with two questions, from "David rated 25 heads in about three minutes". The 25 heads were one question each, one version, close-ups only. The rating page arrived after 15:36, and David's answers came at 15:39. So the speed is real. But the "Closer?" question shows three heads per row, KOTOR and two of ours, from the feature's views, and asks a harder question. Fifteen minutes is a guess, and it should be written as one.

The bigger cost is the count of pages. If a part's reading needs a part's question (2.3), the nose needs about six pages for its first round. Eight features times about five parts is about forty pages before any later round. On top of that, version 2 sends David, per feature, the doubtful references (link 2), the mesh ceiling's misses (link 5), the mesh-limit choices (section 9.1), the construction failures (section 9.4), the residual patterns past the budget (section 10.4), the corners that fail twice (section 11), the variety sheet (section 12.3), the play session and the verdict. That is about nine touchpoints per feature.

Version 2's section 15.2 lets links 1 to 5 run on several features at once. Links 2, 4 and 5 each end with David. So parallel links mean parallel questions to David, which the rule "one feature at a time" (decision on 2026-11-22, memory note `one-feature-at-a-time`) forbids. Version 2 should say that parallel links run until their David gate and then queue for David one feature at a time.

**A cheaper version.** Batch David's touchpoints into two sessions per feature. The first, after links 2 to 5, is one page with the doubtful references, the per-part rating and the ceiling's misses. The second, after link 9, is the variety sheet, the play session and the verdict. Version 2's verdict log (section 8.4, step 5) is a good idea and should be used first, with David's verdicts since 2026-11-19 mined from the transcripts (section 4.4).

### 6.2 The statistics

- **Five repeats cannot measure David's consistency.** If he agrees with himself on 4 of 5, the 95% range of his true agreement is roughly 38% to 96%. That is no ceiling at all. Fifteen to twenty repeats, or repeats pooled across rounds, are needed.
- **"About ten heads on each side" cannot be met for "broken".** At the root's top, live has 3 broken heads and the rebuild 4. No round of real versions will have ten broken heads. Either the "broken" mark is set from deliberately broken versions (such as `k10`, with 29 broken), or it is not set and "broken" is replaced by "worse than the mesh ceiling by more than the band".
- **"80% of the pairs where David saw a difference" rests on few pairs.** With 15 such pairs, 12 of 15 is 80%, and its 95% range is roughly 55% to 93%. The rule should say "at least about 20 pairs where David saw a difference", or use the lower end of the range.
- **A rank correlation from 57 heads** is much better than from 25. A 0.70 from 57 heads has a range of roughly 0.54 to 0.81, against 0.4 to 0.85 from 25. Rating all 57 on the first round is right.
- **Six or more reading families per part, each with its own pass marks, and a verdict that is the AND of all of them** (section 6.10), means that the more readings are added, the fewer heads are "fine", even when nothing changed. With twenty readings, each wrongly "a bit off" on 5% of heads, about two heads in three would be "a bit off" on at least one. Section 6.10 should combine readings per part by the one that best agrees with David's per-part rating, or by a model fitted to his ratings, not by an AND of everything.
- **David weighs parts unequally.** On 2026-11-19 at 20:31 he said "if you're a little off on the cheek or a random part of the forehead no one cares". On 2026-11-23 at 11:15 he said of a 1.18 mm gap "imo that fault is fine. It's a tad lower i'm worried about". An AND over every part treats the cheek and the lid edge alike. The per-part pass marks from David's ratings handle some of this, but only if each part is rated.

## 7. Findings of the six earlier reviews that version 2 missed, got wrong or over-corrected

### 7.1 Taken over wrongly

- **"Two different decisions numbered 78."** Review 3 said the eye-opening note's "Decision 78" is "a different decision 78, written in another worktree". Version 2 repeats it in sections 14 and 16 ("a different decision 78 exists in the `eye-opening` copy"). It is false. The eye-opening note's bullet (line 132) says "Decision 78. The ten handles are a construction and not bumps, and the whole-eye sliders move the eye as a whole. Upper lid fullness is made from bumps (`BumpRule` in `eyes.rs`), so it will move when the bump-made sliders are remade." It explains how `nose-lower`'s decision 78 (every slider made from bumps is made again) applies to the eye. It is not a second decision, and it is in a note, not in the `eye-opening` roadmap copy, which stops at decision 77.
- **The real numbering problem** is different. The `nose-lower` roadmap jumps from decision 75 to 78. It has no decisions 76 and 77. The `head-paint`, `eye-opening` and `brow-slices` copies have 76 and 77 but not 78 and 79. So no copy has decisions 1 to 79.
- **"Say which roadmap copy is authoritative."** The roadmap's own "For agents" section already says it: "The one that counts is in the worktree, at `.claude/worktrees/head-paint/docs/research/`". The task is to merge 78 and 79 into that copy, not to ask David.
- **"Version 1 ... listed the same tool as a shared tool."** Review 6 said version 1 listed `design.py` under its shared tools. Version 2's section 3, item 3, repeats it. Version 1's section 11.2 lists `zone_kotor`, `zonecommon.py`, `zone_cuts.py`, `zone_cutscore.py`, `zone_cutsummary.py`, `zone_cutproof.py`, `zone_cutsheet.py`, `zone_faultsheet.py`, `shoot.mjs`, the rating page and the stage table. It does not list `design.py`.
- **"The nose wing" as a construction limit.** Review 3 used the HQ's chat answer at 11:55. The nose slices note's rounds 5 and 6 overturned it (2.11).

### 7.2 Over-corrected

- **The millimetre gap.** Reviews 1 and 2 said distances are allowed as readings when proven and rated, and only the *name* "shape" is wrong. Review 1: "Distances are allowed as readings when they are proven and calibrated like any other reading." Version 2 went further and allows distance only "as a proven, rated reading of place, never as 'shape'" (section 6.9). The data of the rebuild suggests the shape-only gap tracked David's version verdicts (2.9).
- **The "Clean?" question shows our head alone.** Review 6 proposed it. Version 1's page showed ours next to KOTOR. David judges whether a bend is a fault by looking at KOTOR. On 2026-11-21 at 22:30 he said "i get why we need a kink for male C3 and OLD_W_M but on those first 2 it registers as a bug". With our head alone, a bend KOTOR has will be rated broken. "Clean?" should show KOTOR's head beside ours, small, and ask about our head.
- **The guard.** Review 3 proposed the crossing-only guard, and version 2 took it. The roadmap's item 0e shows it missing a real fault (2.6).

### 7.3 Dropped without a reason

- **The absolute likeness question** ("Same / Close / Different") of reviews 2 and 5.
- **Deliberately mismatched pairs** on the rating page, from review 2.
- **The recognition test** of review 5, where David picks which KOTOR head ours copies. It is the human form of the identity test (2.4).
- **Rating the soft-dip heads with a measure before asking David** (reviews 1, 4, 5 and 6 all said the reading should exist so that the question can be asked with a number). Version 2 asks question 5 with a picture only.
- **"Mechanise the checks"** is kept (15.1), but review 4's point that most rules "were already in the guide on 2026-11-21, and agents broke them anyway" applies to version 2's own length. Version 2 is 1,044 lines, more than twice version 1. An agent briefed with it will skip parts of it, as agents skipped the guide.

### 7.4 Missed

- **The free fit's two numbers.** Review 1 and review 3 asked that the gap between the free fits (41 fine) and the free-fit root `k10` (11 fine, 29 broken) be explained before the free fit is trusted. The nose rebuild note's own explanation is that `k10` moved the brows by up to 3.86 mm and left "a dark horizontal band across the top of the root". That is a seam, which version 2's section 10.2 covers. But version 2 calls `k10` "Sliders built on the free fit's root, without its context" (section 4), which is not a phrase anyone can act on. It should say "sliders whose root target came from the free fit while the brows were held, which made a seam at the brow line".
- **The guide's divergence.** Review 4 said version 1 should be folded into the guide. Version 2 agrees (section 4). But the guide itself has diverged. The copies in `nose-brow-front`, `nose-lower` and `lips-round4` carry new sections that `head-paint`'s copy does not. Folding version 2 into one copy will fork the guide again. The copies must be merged first.

## 8. Requirements David stated that version 2 still misses or gets wrong

- **The identity test** of decision 3 and decision 43 (2.4).
- **Curves as constructions** (2026-11-17, 10:26 and 12:41), as in 5.2.
- **Parts that matter more than others.** "if you're a little off on the cheek or a random part of the forehead no one cares" (2026-11-19, 20:31). Version 2 treats every part alike (6.2).
- **David's question about absolute sliders.** Version 2's test 3 says "this is what David asked on 2026-11-19", quoting "if we for example put a slider for 'nose width' at 0.45, do we agree it will give you the same exact nose whatever the starting point was". In context, David's point (2) was about why a head could not start from any head, and his question became decision 47, "A head is nothing but its slider values" (the guide says so in "A head is only its slider values"). Version 2's test 3 checks something else, that a slider's *movement* is the same on every preset. That is a good test, but it should not be presented as David's question.
- **Finishing.** David wants to finish ("I'd really want to just finish up", 2026-11-23, 12:48; "its been 3 days and we still don't have one feature that i'd call 'really really good', soo i'm scared", 15:48). Version 2 has no time estimate and no first visible milestone.
- **"Matching where the eyeball comes through the skin, and how the skin around it is shaped"** (2026-11-21, 13:23). Version 2 quotes it. But for the eye, its reference is the paint island only (section 5.3). The skin round the opening needs slices or surface readings too. Review 6 raised this, and version 2 does not say which readings cover the skin round the eye.
- **The closed lid's camera angle as a measure.** "noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure" (2026-11-22, 16:45). The lid conversation built it. Version 2 mentions closed lids in "States" but not this reading in the menu.
- **"Show me overlap comparison ... for me to judge and say 'yes this is an overlap worth chasing' or 'no i don't think it changes the shape of the head'"** (2026-11-22, 14:59). That is a per-difference "worth chasing" verdict, which is how David has actually set priorities. Version 2's rating rounds do not ask it. It could be the absolute per-part question.
- **In-engine look.** The memory note "side-by-side-in-engine" says look comparisons "must be rendered in kjk itself", and roadmap item A5 says the look is "decided once we are in the engine". Version 2's shading reading claims to read "what David's eye reads" in viewer 2's light. That is a proxy until it is checked once in kjk. Version 2 should say so.

## 9. Conflicts with roadmap decisions, the guide and the memory notes that section 14 does not list

| Source | What it says | What version 2 does |
|---|---|---|
| Decision 3, third clause | "it is nearer its own KOTOR head than any other" | Retires it with the millimetre clauses (2.4) |
| Decision 42 | Player edits go through a solver that holds unedited measurements, 13 named sliders | Holds must live in each slider, up to 20 sliders for the nose (2.7) |
| Decision 43 | "as long as the identity test still passes" | Drops the identity test (2.4) |
| Decision 49 | Proportions include "where the feature sits ... as ratios of the face" | Place is in millimetres and is not a proportion (3.5) |
| Decision 49 | Shape is "outlines ... compared after position and size are removed" | Shape is structure of slices, outlines, areas and surfaces (3.5) |
| Decision 52 | Likeness work on single features pauses until one head goes from sliders to kjk | Never mentioned. It has been ignored in practice, and should be retired or kept on purpose |
| Decision 53 | Measures run over many heads are written in Rust | Version 2 agrees, but this makes every unproven reading a Rust job. David should be asked whether readings may stay in Python until proven |
| Decisions 76, 77, 78, 79 | Split across copies | Version 2 misdescribes the split (7.1) |
| Roadmap "For agents" | "Test on the base head and the 57 KOTOR test heads only, never on random slider settings" | The variety check samples settings. Decision 48 allows it, but the "For agents" rule should be updated in the same change |
| Roadmap "For agents" | The `head-paint` copy is the one that counts | Version 2 asks David which copy counts |
| Guide, "Test every slider at both ends" | Draw every end and pair corner on all 57 stand-ins | Read all, draw the worst. Not listed as a change |
| Guide, "Guard every other head" | "no head worse than its wobble on three or more measures" | Not mentioned. Version 2 replaces decision 72's guard only |
| Guide, checklist step 6 | Prototype judged by two blind judges | Listed (Fable question) |
| Memory, `nose-owned-by-david` | No HQ for the nose, no board entries | Section 15.1's HQ rule and section 17's board questions apply to the nose |
| Memory, `nose-owned-by-david` | "the mesh is not the limit; the sliders and their holds are" | Version 2 calls this false (section 16) but does not ask to correct the memory note |
| Memory, `kotor-heads-as-target` | "Score sliders by fitting them to a game or mod head mesh and measuring the distance" | Distance is never a shape score |
| Memory, `paint-subagent-rules` | "Two iterations per feature are enough", two Fable judges | Two or three rounds per link, judges in question |
| Memory, `side-by-side-in-engine` | Look comparisons in kjk | Shading reading in viewer 2 as "what David's eye reads" |
| Memory, `measure-before-fixed` | "fine on all 57 heads" | Kept, but unreachable by version 2's own numbers (2.5) |

## 10. Failures of the last week that version 2 would still not prevent

- **A reading that passes all four checks and reads the wrong thing.** The `nose-brow-front` copy of the guide records that the whole brow-to-nose outline "passed its four checks" while its brow part read "the upper edge of the sunken hollow around the eye" because "KOTOR's brows are painted, not modelled". Its lesson is "The checks only show that a reading is steady and tells heads apart. They do not show which part of the face it reads." Version 2's section 7.3 asks that readings be drawn, but drawing is not in the proof. A fifth check should be added: the reading's own points are drawn on KOTOR's mesh from the front, from three quarters and in profile, on several heads, and someone looks before the reading is trusted.
- **A reading that jumps when the skin barely moves.** The kit's "width at the widest row" searches for the widest row, so a small change can move it to another row and the number jumps. Round 6 found it jumps "by up to 1.7 mm" on some heads. This blocked Upper wing width under decision 72. Version 2's wobble checks move the slice by 0.5 mm and mirror the head. They never move a slider by a small step. A check should be added: each reading is read while each slider of its part moves in small steps, and it must change smoothly.
- **A guard that misses a systematic loss inside the band** (2.6).
- **Structure misses found after the solve, not prevented by it** (2.1).
- **A bend KOTOR's head has that version 2 calls faceting,** so that copying it reads as a fault (2.2).
- **Many features asking David at once,** through parallel links 1 to 5 (6.1).
- **A tool that runs for hours and says nothing.** The `nose-brow-front` copy of the guide records a fold count that "ran for two and a half hours, using 144 CPU minutes, with an empty output file". Version 2's section 12.4 asks tools to stop on stale inputs, which is right, but not to report progress.
- **Loops without end,** because the loop limit is per link (2.8).

These failures version 2 would now prevent, and it deserves credit for them: the wrong reference (5.3), parts hidden on one side only (5.3), measures read from one camera (5.6), size taken out and lost (5.4), the least-squares spread (10.4), held skin next to moving skin (10.2), generated parts not checked (10.2), ranges set inside old ranges (10.6), unreadable sheets (13.3), and "fixed" called from three-quarter clay pictures (13.1).

## 11. Rules that cost too much, and what I would cut

### 11.1 What I would cut or defer, and why no important gate is lost

- **Surface types and feature lines** (section 6.3). Defer them until the bend matcher and the shading reading fail on a named head. Two reading families are enough to start. Feature lines on low-poly meshes are a research project in themselves.
- **Turntable silhouettes every 20 to 30 degrees** (section 6.4). Defer to the final check. The five fixed views carry the readings.
- **The whole-face curvature difference map as a standing guard** (section 6.6). Keep it as a picture, drop it as a guard until it is proven. An unproven guard blocks work for no reason.
- **The reviewed feature sheet.** Version 2 already limits it to the first feature. Keep that.
- **Porting every reading to Rust before it is proven.** Ask David whether a reading may stay in Python until it passes its proof and its rating. Many readings will be thrown away. The ones that survive are then ported. This is a change to decision 53, so it needs his word.
- **Per-link loop limits.** Replace them with a limit between David's checkpoints (2.8).
- **The "one command" before any report.** Build it in stages (2.8).

### 11.2 What I would add, because it is cheap and replaces something costly

- **The identity test** (2.4). It needs no David time and answers his main question.
- **The free first test on David's past verdicts** (4.4). It needs no David time.
- **A drift check in the guard** (2.6). A few lines of code.
- **A smoothness check of each reading under small slider moves** (section 10). Minutes per reading.
- **A short early play by David** after the first sliders (5.5). A few minutes of his time, and it saves a round.

### 11.3 The gates that matter and must stay

The reference check, the proof with a fifth "draw on KOTOR's mesh" check, the identity test, the construction ceiling, the slider map with holds tested without a solve (or with the editing solver if decision 42 stays), the end and corner tests read on every head and drawn for the worst, the guard with drift, the variety check, and David playing.

## 12. Claims in version 2 that are false or go too far

1. **"Two worktrees wrote different decisions numbered 78"** (section 14) and **"a different decision 78 exists in the `eye-opening` copy"** (section 16). False (7.1).
2. **"Version 1 forbade the result and listed the same tool as a shared tool"** (section 3, item 3). False. Version 1 did not list `design.py` (7.1).
3. **"This week the construction was the limit at least four times: the nose wing as one arc ..."** (section 3, item 4) and section 9.3's wing example. The nose slices note found that the wing's curve "can already express KOTOR's wing at this slice" (2.11).
4. **"It is the best example this week of a reading leading to a slider"** (section 6.1). The reading named the sliders. The sliders were then solved in millimetres, the reading was never read again, the free solve pushed Tip corner to its soft end on several heads, and "The changes are small on the renders" (2.1). It is the best example of a reading *naming* a slider.
5. **"That reading agreed with David at 0.29"** (section 3, item 2), used as evidence against the distance reading, while section 3, item 1, says that page rated cleanliness only (2.9).
6. **"The coarse scale reads the soft dips that every reading missed"** (section 6.3). Asserted, not shown (2.2).
7. **"David said shape, not millimetres, at least six times: 2026-11-18 at 19:56 ..."** (section 16). The message of 2026-11-18 at 19:56 is "you keep giving me mm, i've never stopped to ask, what's good enough? 0.05 ? more ?". It asks for a millimetre threshold. It is not a statement that shape matters more than millimetres. The other times are right.
8. **"The nose root: 'the zone between the inner corners of the eyes on the nose', read from the side with 'the profile of the nose going all the way up to the brow' (David, 2026-11-23, 15:11)"** (section 5.1). The first phrase is from 14:53, in the words "this zone in between the inner corners of the eyes on the nose". Only the second is from 15:11.
9. **"57 heads with two questions takes him about fifteen minutes"** (section 8.2). An extrapolation from a one-question page, stated as a fact (6.1).
10. **"Say which roadmap copy is authoritative, and renumber"** (section 14). The roadmap already says which copy counts, and the problem is missing decisions, not duplicate numbers (7.1).
11. **"Test 3 ... this is what David asked on 2026-11-19"** (section 11). David's question became decision 47. Test 3 checks something else (section 8).
12. **"'its free fit is proven' ... False. The free fits had 41 fine root tops against live's 43"** (section 16). The nose rebuild note calls the free fits "about as good as live". A difference of 2 heads on a reading that agrees with David at 0.70 is within the noise. The claim was unproven, not false. The better objection is that it was scored only with a fault reading.

These numbers in version 2 I checked and found right: the stage table (41, 37, 35 fine, and 11 fine with 29 broken for the free-fit root); the rank correlations 0.70, 0.29 and 0.51; 74% to 96% of each rebuilt slider's movement beyond 6 mm; the cosine of -0.86 and values down to -10.7; 3.86 mm on 20 heads; 44 of 45 and 33 of 45 on check 3; the median midline offset of 0.5 mm and at most 2.9 mm; 22 to 40 degrees at the 95th percentile under subdivision; the 37 mm gap through mod_keanu's eye; 3.4 to 3.9 against 7.7 to 9.2 for the eye opening; 85 ms per eye build; the wing corner on 42 of 45 heads at 26 degrees against our 17, and 45 of 90 of our sides with no break; the shoulder on 10 distinct game heads; and the rating page's address. The 42 of 45 is reported in the note as "21 heads in each of the two tenths". The same note found that a similar count for the shoulder (13) counted heads twice and corrected it to 10. Version 2 should check whether the 42 has the same fault before using it.

## 13. What version 2 should change, in order

1. Put structure terms (normal angles, curvature along slices) into every solve's objective. Run the coverage check and the residual analysis on reading residuals first. Re-read the bend reading after every solve (2.1).
2. Decide whether a KOTOR bend is real per head, by smoothing-scale persistence, mirror presence and visibility in KOTOR's shading. Never call a bend faceting because other heads lack it. Compute kinks against the head's own KOTOR line only (2.2).
3. Add the identity test per part, from decision 3's third clause and decision 43 (2.4).
4. Add an absolute per-part likeness question, deliberately far pairs and deliberately broken versions. Keep the pairwise question for "is the new version better". Assign each reading to one family. Combine readings per part by agreement with David, not by an AND (2.3 and 6.2).
5. Make the fault bar relative to the mesh ceiling, and ask David to amend "measure-before-fixed" to match (2.5).
6. Keep a drift rule and the guide's wobble rule in the guard (2.6).
7. Put decision 42 to David before any slider is built (2.7).
8. Apply the loop limit between David's checkpoints, build the one command in stages, write a short first path for the nose with a day count, and queue parallel links for David one feature at a time (2.8 and 6.1).
9. Let the residual gap into the first likeness rating as a candidate. Remove the 0.29 from section 3 (2.9).
10. Re-prove the root-top kinks without the subdivision before using their marks (2.10).
11. Correct the wing story and the "four construction limits" (2.11).
12. Fix the vocabulary as in section 3. "Fold", "fit", "hold", "measure", "zone", "value", "residual", "proof", "region", "fault reading", "kink", "likeness reading" and "overlap" each get one sense. Add "descriptor", "correspondence", "frame", "mirror line", "hold list", "identity test", and the old meanings of "handle" and "shape-only gap". Say that times are UTC.
13. Add a fifth proof check (draw the reading's points on KOTOR's mesh from three views) and a smoothness check under small slider moves (section 10).
14. Make fades grow with movement, test ends on the effective settings of feature and local sliders together, and give the symmetry test a tolerance from decisions 78 and 79 (5.3).
15. Say when a feature's construction starts from a curve and when from bumps, and hand-build controls for features whose place moves (5.1 and 5.2).
16. Let David play after the first six to ten sliders, not only at the end (5.5).
17. Merge the roadmap's decisions 76 to 79 into the `head-paint` copy, and merge the guide's copies, before folding version 2 into the guide (7.1 and 7.4).
18. Correct the false claims of section 12, and add the missing conflicts of section 9 to section 14.
