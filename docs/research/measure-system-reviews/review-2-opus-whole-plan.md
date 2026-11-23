# Review of the head measure system proposal (review 2, whole plan)

This review was written on 2026-11-23 by an adversarial reviewer running on Opus. It reviews the proposal `docs/research/2026-11-23-head-measure-system-proposal.md`. The reviewer changed no file in the repository except this one.

The review is written for David. It follows the writing rules of the repository's `CLAUDE.md`. Each problem quotes the plan's own words, gives the evidence, and says what the plan should say instead. The most serious problems come first.

## What was read

The reviewer read the following sources.

- The proposal itself, all 486 lines.
- The measures guide, `/Users/david/perso/kjk/docs/research/2026-11-21-head-measures-and-sliders-guide.md`, all 420 lines.
- The roadmap, `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`. The reviewer read its "For agents" section, its parts A and B, and all of its decisions, from 1 to 77.
- The nose rebuild note, `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, in full.
- The nose slices note, `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-slices-2026-11-23.md`. The reviewer read rounds 5 and 6 closely.
- The nose handoff, `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/head-notes/kjk-nose-handoff-2026-11-23.md`. The reviewer read its section "Rules that cost us time, learned on the nose".
- The eye opening note, `/Users/david/perso/kjk/.claude/worktrees/eye-opening/docs/research/head-notes/kjk-eye-opening-2026-11-23.md`. The reviewer read its verdict, the correction after David's review, and the method.
- The lid closing note, `/Users/david/perso/kjk/.claude/worktrees/lid-closing/docs/research/head-notes/kjk-lid-closing-2026-11-22.md`. The reviewer read its section on why the outer corner keeps coming out wrong.
- The brow slices note, `/Users/david/perso/kjk/.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`. The reviewer only checked the plan's numbers against it.
- The nose symmetry note, `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-symmetry-2026-11-23.md`. The reviewer only checked the plan's numbers against it.
- The memory notes `measure-before-fixed`, `measure-features-not-millimetres`, `paint-subagent-rules`, `diagnosis-measures-not-judges` and `do-work-in-session`, in `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/`. The reviewer also read the one-line index of every other memory note.
- David's own typed messages in every kjk conversation changed in the last six days. There were 794 transcript files. A script pulled 1,317 typed messages from the top-level conversations. Tool results, system reminders and sub-agent prompts were left out. The reviewer read every head-related message from 2026-11-19 to 2026-11-23 that was shorter than 1,200 characters. That was 447 messages. The reviewer also read the longer ones that were not briefs. For messages from 2026-11-17 and 2026-11-18, the reviewer searched for the words outline, overlap, measure, proportion, shape and millimetre.
- The assistant text just before some key messages. These were David's "our curve has one control" message at 11:54 on 2026-11-23, and his "i don't get wha you're asking me" message at 15:36 on 2026-11-23.

## The verdict

**If we follow this plan as written, would we finally have a system that leads to good sliders? No, not yet.**

The plan would give us something real. It would give a reliable way to find defects. These are creases, craters, folds, plates that stand apart, tangled sliders, and targets that were broken by cleaning. It would also give good habits. Those include written reference rules, readings that can be pointed at on a picture, and scoring every stage of the target pipeline. These are real gains. They would have prevented several of the failures of the last week.

But the plan still lacks four things that a good slider needs.

1. **The plan has no reading of shape in David's sense.** David means shape as the bends of a line. How many bends are there? Where do they sit? Does each one bulge out or curve in? How sharp is it? The plan's "shape" reading is still an average distance in millimetres between two lines. On 2026-11-23 that reading agreed with David at only 0.29.
2. **The plan has no calibration of likeness.** The calibration page asked whether the zone looked "Broken", "A bit off" or "Fine". That question finds defects. Nobody has yet asked David, blind, whether our nose is the same nose as KOTOR's. So the plan has a pass mark for "does it look broken", and no pass mark for "does it look like KOTOR's".
3. **The plan has no rule that turns readings into sliders.** The plan tests sliders after they are built. It never says that each named part of a shape gets one slider, and that the slider keeps the other readings still through its own movement. The nose taught that lesson on 2026-11-23, and the plan does not carry it.
4. **The plan's ceiling test can hide limits of the mesh.** The test was scored with median gaps in millimetres. A median cannot see a feature that only some heads have. The nose slices note shows such a feature, the wing shoulder. The base mesh cannot make it on any head.

The chain from measure to target to slider can therefore still fail in this way. The defect readings pass. The sliders are local and untangled. Yet the heads still do not read as KOTOR's heads, and nobody notices until David looks.

**With the six changes described below, the reviewer thinks the answer becomes yes.** The six changes are these.

1. Define shape as bends, and build the reading for missing bends now.
2. Calibrate likeness separately from defects.
3. Add a slider map to link 7, and test every hold with no solve.
4. Score the ceiling test per head, with the shape reading.
5. Split the bar for "done" into a strict defect bar and a looser likeness bar, and bound the number of loops.
6. Treat every head David rates worse than the readings do as a miss of the measure, until David says in his own words that it does not matter.

## The most serious problems, in order

### Problem 1. "Shape" is defined as a millimetre average, which David has already rejected

**What the plan says.** Section 4.2 of the plan says: "**Shape** is the same distance after the lining-up rule of section 3.3 is applied." The distance is the "mean distance between our cut's line and KOTOR's ... measured as a distance between the two lines". So the plan's shape reading is a mean distance in millimetres, taken after place, size and tilt are removed.

The plan also treats the bends that KOTOR has and we lack as optional. Section 4.2 says: "**Missing features** are the bends KOTOR's line has and ours lacks ... It is built only after it is proven on its own." Open question 3 asks David: "Is it worth a separate reading for bends KOTOR has and we lack, such as the notch into old_a_m's inner corners?"

**Why this is wrong.** David has said many times that shape is not a distance. His examples are all about bends.

- On 2026-11-23 at 11:54, in the Face 3D Features HQ conversation, David wrote this about the nose's wing slice. "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE."
- On 2026-11-22 at 16:49 he wrote this about the lips. "I also think we're still missing the mark on the SHAPE of the mouth bastilla lower lip's end is concave, ours is convex."
- On 2026-11-18 at 14:51 he wrote: "005 lower lips ends are convex where they look concave both in the picture and the outline".
- On 2026-11-19 at 16:07 he said of Bastila's eye: "the exterior end is not as pointy as bastilla's".
- On 2026-11-22 at 21:48 he wrote: "Notice that bastilla's and comm_a_f are cup by the way."
- On 2026-11-17 he asked for curves with "some amount of N point ... for shape of mouth/lips/eyes/eyebrow/cheeks/jawline".
- On 2026-11-23 at 15:49, in the conversation that wrote the plan, he wrote: "to me it was very clear from the very begining what i meant by 'matching the shape' but the agents kept glossing over matching the 3D shapes."

Every one of these examples is about bends. It asks how many bends there are, where they sit, whether they are convex or concave, and how sharp they are. None of them is about how far one line is from another.

**The calibration on 2026-11-23 confirms this.** The nose rebuild note records how well each reading agreed with David's ratings. The root-top kinks agreed at 0.70. The root-top shape, which is the plan's distance-after-lining-up reading, agreed at only 0.29. The root-top place agreed at 0.19. So the distance reading failed the very test the plan relies on. Only the kinks reading agreed with David, and kinks are a reading about bends.

**The work already built the reading the plan calls optional.** The nose slices note, round 5, answered David's 11:54 message. Its script `breaks.py` resamples each half of the outline every 0.25 mm. It reads the turn over 0.75 mm on each side of each point, and calls a peak turn of more than 20 degrees a break. It calls a break real if it falls in the same place across many heads. It found the following on KOTOR's 45 game heads.

- There is one real convex corner per side. It falls 30% to 50% of the way from the front to the slice's depth, on 42 of the 45 heads. Its median turn is 26 degrees.
- About a third of the heads have a concave shoulder further out. It falls 70% to 90% of the way out.

On our live heads, it found the following.

- Our bends are softer, with a median of 17 degrees against KOTOR's 26.
- Our bends sit nearer the front, mostly 20% to 30% of the way out.
- At 20 degrees, half of our sides, 45 of 90, have no break at all.

That reading led straight to two named controls, "Tip corner" and "Tip corner place". This is the best example in the whole week of a shape reading leading to a slider. The plan does not mention `breaks.py`, round 5 or these controls at all.

The note also partly corrects David. KOTOR's wing at that slice has one sharp corner on nearly every head and a shoulder on some. It does not have three breaks. That is fine. It shows that a bend reading can answer David's question with numbers he can check, which a distance cannot do.

**What the plan should say instead.** Shape should be defined as the list of bends along a line, after place, size and tilt are taken out. Each bend has four properties.

- Its place along the line, as a share of the line's length, measured from a named landmark.
- Its sign, which is convex or concave.
- Its sharpness, which is the turn in degrees over a set length.
- Whether it is real, which means it falls in the same place on many KOTOR heads, or is faceting, which means it wanders.

The bends of our line are then matched to the bends of KOTOR's line. The shape reading has three parts.

1. **Extra bends.** These are bends we have and KOTOR lacks. Today's kinks reading is this part.
2. **Missing bends.** These are bends KOTOR has and we lack. This is the "missing features" reading. It is not optional. It is half of what David means by shape.
3. **Misplaced or mis-sharpened bends.** These are bends present on both lines, but at the wrong place or with the wrong sharpness.

The mean distance after lining up should be renamed "residual gap". It should stay as a diagnostic, like the surface gap of section 4.9. It should never be called shape.

The plan worries that the missing-bends reading "added noise, because KOTOR's facet edges read as bends we 'lack'". The `breaks.py` method already answers that worry. It keeps only the bends that fall in the same place across many KOTOR heads. Facet edges wander from head to head, so they drop out.

**How this would work in practice.** For the nose's wing slice, the shape reading would say: "KOTOR has a convex corner 38% of the way out with a turn of 27 degrees. Ours has one 24% of the way out with a turn of 15 degrees. KOTOR has no shoulder. We have no shoulder." For the lower lip, it would say: "KOTOR's lip end is concave over its last 4 mm. Ours is convex." Both sentences can be drawn on an overlay and checked by David at a glance. Each sentence also names a slider. The first names "Tip corner place" and "Tip corner". The second names a lip end curl slider.

### Problem 2. Calibration only checks defects, and the way it was run inflates the agreement

**What the plan says.** Section 6 sets the pass marks from a blind page with "Three choices per head: Broken, A bit off, Fine". It says "The pass marks come from David's eye, not from the agent. This was missing before 2026-11-23 and is the main change this proposal asks for."

**Why this is not enough.** The question "is it broken" finds defects. It does not test likeness.

Decision 49 asks for two things. It asks for power scored "per feature and per head, as 'can the sliders make this nose'". It also asks that "the step the user first notices becomes the pass mark". A nose can be perfectly smooth and still be a different nose. The 2026-11-23 page could never have found that, because it asked only whether the zone between the inner eye corners looked broken.

The calibration on 2026-11-23 also has two faults of method.

**First, the heads were chosen by the reading under test.** The nose rebuild note says the 25 heads were "the 10 worst and the 10 best by kinks in the nose and the root's top, and 5 from the middle". When the heads are picked from the two ends of a reading, any reading that roughly tracks the fault will look as if it agrees strongly. The middle, where pass marks are actually set, is thin. So the 0.70 figure is likely higher than the true agreement over all 57 heads.

**Second, the viewing distance is not stated.** Decision 46 says: "Eyes are judged mostly at conversation distance. They must also hold up in the editor, but they need not be perfect at 5 cm." The page used close-ups only. A pass mark set from close-ups may be stricter than what matters in the game. Or it may be looser, for a fault that shows only in game light. On 2026-11-20 at 21:00 David agreed to "giving the viewer a 'in dialog' camera setting". The plan does not use it.

**What the plan should say instead.**

- **There should be two kinds of calibration page.**
  - The defect page asks "Broken / A bit off / Fine" about the look of the zone. This is the page that was run on 2026-11-23.
  - The likeness page shows ours next to KOTOR's and asks "Same / Close / Different" about the feature. The guide records that David has used this kind of card before: "the slider page moved to single cards marked 'Same' or 'Not the same'".
- **The likeness page should include some deliberately mismatched pairs.** For example, it could show KOTOR's Bastila next to our fit of Kreia. This gives a spread of likeness from "the same" to "clearly different". Without it, every pair is a close fit, and the page cannot find "the step the user first notices".
- **At least half of the heads on each page should be drawn at random.** They should not be picked by the reading under test. The remaining heads can still come from the extremes, to make sure the ends are covered.
- **Each page should state its camera.** It should use viewer 2's in-dialog camera as well as the close-ups, and say which verdict came from which.
- **Each reading is calibrated against the page that matches its kind.** Defect readings are calibrated against the defect page. Shape, place and proportion readings are calibrated against the likeness page.

**How this would work in practice.** For the nose, David would see about 12 pairs on the likeness page. Each pair would show KOTOR's nose next to one of ours, with the hair off, from the front, the side and below. He would click "Same", "Close" or "Different". The agent would then rank each shape and proportion reading by agreement, exactly as it did for the kinks. It would set the "Same" mark where David's verdicts change.

### Problem 3. Nothing links a reading to a slider, and the plan does not define a hold

**What the plan says.** Section 8.1 says: test the power of the existing sliders first, build from what the feature really is, and rebuild instead of patching. Section 8.2 lists ten tests that finished sliders must pass. Section 9 says "**Stop the solver from cheating.** The solver is held to the calibrated readings, and to the guards below."

**Why this is not enough.** None of these says how a slider is designed from the measure. The plan's chain goes from "Targets" (link 6) to "Construction and sliders" (link 7). The only bridge between them is a list of tests. That is how the rebuilt nose sliders of 2026-11-23 were made. `design.py` let "the rest of the skin follow by least squares over the 57 fits". The result was sliders that "move most of the nose" and pairs that cancel each other. The plan's rules 1 and 2 would reject such sliders after they are built. They would not tell the agent what to build instead.

The plan also relies on the solver to hold readings still. A player who moves a slider never runs the solver. The nose handoff (`/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/head-notes/kjk-nose-handoff-2026-11-23.md`, around line 147) learned this the hard way. It says:

> A hold that lives in the solver's weights is not a hold. Upper wing width was specified to hold four things and holds two, because only two are held by its own shape. A player moving a slider does not run the solver.

It also says: "A guard must check what it is not optimising."

The nose slices note, round 6, says the same thing in its section "Which holds are real and which are not". It says: "A hold is real only if the control's own shape gives it, because a player moving the slider gets no solve."

The guide also says it directly: "Each slider sets one named measure and holds the others."

The plan's rule 3 says only that "its measure answers it". It does not say that the slider must keep every other reading still by itself.

**What the plan should say instead.**

- **Link 7 starts with a slider map.** The slider map is a table in the feature's sheet. Each row is one named bend or one proportion from the measure. Each row names the one slider that sets that reading. It also lists the readings that slider must keep still.
- **Every hold is tested with no solve.** The agent moves the slider alone, on the base head and on every preset, and reads every reading in its hold list. A slider whose holds work only through the solve fails.
- **A missing row means a missing slider.** When a KOTOR head misses a reading, the slider map shows which row has no slider, or which slider cannot reach. That is how rule 10 ("a missing reach means a missing slider") gets a place to act. On 2026-11-23 at 15:07 David said: "imo that should just tell us we're missing sliders. But no we need good zone measures first, otherwise we will never be able to create good sliders." The slider map is the link between those two sentences.

**How this would work in practice.** For the nose's tip slice, the map would have rows for "corner place", "corner sharpness", "shoulder", "tip width" and "wing width at its widest row". "Tip corner place" would set the first row. Its hold list would include the tip's width and the wing's lower edge. The round 6 note already measured that Tip corner place moves the tip's width by a median of 0.67 mm at ±2. So under this rule, either the slider is rebuilt to hold the tip's width, or the map records that it does not, and a player is warned by its hint.

### Problem 4. The ceiling test hides mesh limits, and "its free fit is proven" is false

**What the plan says.** Section 7.1 says: "On 2026-11-23 it showed that 'the mesh is not the limit', and that the old sliders and their holds were. If the free fit fails the measure, the problem is the mesh or the reference, and no slider work can fix it." Section 11.1 says of the nose: "Its measure for the root's top is calibrated, its free fit is proven, and David called its shapes 'great'."

**Why this is false.** There are three reasons.

1. **The free fit fails the plan's own calibrated measure at the root top.** The nose rebuild note gives the stage table. The free fits have 41 fine root tops, 13 a bit off and 3 broken. Live has 43 fine, 11 a bit off and 3 broken. So the free fit is not fine on all 57 heads. It is not even better than live. By the plan's own rule in section 7.1, "the problem is the mesh or the reference, and no slider work can fix it". So the root top fails its own ceiling test. The plan then declares the free fit "proven" in section 11.1.
2. **The claim that the mesh is not the limit came from medians.** The nose rebuild note says: "On today's mesh the free fit brings the median gap at the tip from 0.40 to 0.16 mm and at the wings from 0.41 to 0.17 mm". A median cannot see a feature that only some heads have.
3. **The nose slices note found such a feature.** Round 6 says: "The base head's tip has only four vertices per side in each row of the cut, at about 23, 41, 59 and 80 degrees ... KOTOR's shoulder sits 70% to 90% of the way out, between the last two of those columns, where the base head has no vertex. So no slider can grow a shoulder there. Reaching it would need more geometry in the tip." KOTOR has that shoulder on 10 distinct game heads. They are the Admiral, Darth Arla, Hussef, Malak as a Jedi, Kavar, Terena Adare, Elder B female, Bao-Dur, Jolee and pmha04. Round 6 also has a section titled "The base head's mesh decides what a control can do".

So the mesh is a limit for the shoulder on 10 heads. The median ceiling test could not see it.

**What the plan should say instead.** The ceiling test is scored per head, with the bend-based shape reading of problem 1. It does not use median gaps. It reports which heads, and which bends, the free fit cannot reach. A bend that the free fit cannot reach is either a mesh limit or a reference fault. It is never a slider task. A mesh limit goes to David as a choice. The choices are to add geometry, to accept the miss, or to fake the bend with paint.

**How this would work in practice.** The ceiling report for the nose tip would say: "The free fit reaches KOTOR's convex corner on 44 of 45 heads. It reaches the shoulder on 0 of the 10 heads that have it, because the base mesh has no vertex there." That one sentence would have saved round 6 the work of building "Wing shoulder", which was built and then left out.

### Problem 5. The bar for "done" cannot be reached, and nothing stops the loop

**What the plan says.** Section 10.1 says a feature is done only when "The calibrated measure says fine on all 57 heads, apart from the named broken target heads" and "David agrees, in viewer 2, next to KOTOR". Section 2 says "A link starts only when the one before it has passed its gate." The plan never says how many rounds a link may take.

**Why this is wrong.** There are four reasons.

- **Decision 43** says: "The bar is three things. The starting heads look smooth. Editing with sliders keeps them smooth. Sliders can mostly recreate every KOTOR face. Fitting KOTOR's heads exactly is not the goal." David said on 2026-11-19 at 15:15: "I don't really care if we're never able to perfectly algortimically fit to KOTOR with smoothness rn, i'm not here to actually replace NPCs faces, i just use them as a proof that my system is good enough".
- **David has asked several times not to chase perfection.** On 2026-11-21 at 22:55 he wrote "don't chase perfection". On 2026-11-22 at 23:43 he wrote "i don't need it to be perfect, just to not look SO asymetric".
- **The guide and the memory notes bound the loops.** The guide's checklist step 8 says: "Judge and fix, twice at most ... You are done after the second loop, whatever the result." Its section "Small steps, a bounded number of loops, and a stop" says "2 to 3 loops of fixes at most, and stop for David". The memory note "Head work rules" says two rounds, then David.
- **The bar is above the ceiling.** At the root top the free fit reaches 41 fine heads. "Fine on all 57" cannot be reached by any slider.

**What the plan should say instead.**

- **Defects have no tolerance.** No head may be "broken" or "a bit off" on folds, kinks, dents, plates standing apart or asymmetry. This follows decision 43's demand for smooth heads everywhere.
- **Likeness has a looser bar.** A feature is done for likeness when most heads are rated "Same", every miss is named with its reason, and David agrees. The exact share is David's choice. The reviewer suggests that the misses must be fewer than the ceiling's misses plus a small margin.
- **Each link gets at most two or three loops.** After that, the work stops and goes to David with what was learned, whatever the result.

### Problem 6. Bastila's crease is set aside without a measure

**What the plan says.** Section 4.2 says of the soft dips: "David rated Bastila, Commoner A female and pfha02 'a bit off' for a soft, shallow dip across the root, and every reading scored them near zero ... David said these heads may be fine. So soft dips stay unmeasured until David says they matter. The calibration page records them as known misses." Open question 2 asks: "Do the shallow dips across the root on Bastila, Commoner A female and pfha02 matter?"

**A correction to the short report.** The short report said there was no message from David saying these heads may be fine. That was wrong. The coordinator pointed out that David did say of the three soft-dip heads "that might be fine tbf". He said it on 2026-11-23, as a mid-turn message in the conversation that wrote the plan. The reviewer's script had not picked up that message. So the plan's quote has a real source.

**Why the plan's handling is still risky.** David has also named Bastila's crease as a fault, more than once, on the same day.

- At 14:38 on 2026-11-23 he wrote: "in all character i can tell there's a curve that wants to split our nose from eye to eye. on bastilla [Image #1] it shows really really bad but it's on everybody i reckon".
- At 14:44 he wrote: "But bastilla still shows a lil crease".
- At 15:39 he rated her "a bit off" on the blind page.
- At 12:40 he wrote of the nose dimples: "she had the fucking dimples her nose was atrocious she's the one i wanted to fix since the begining". Bastila and Kreia were the heads with the dimples (2026-11-22 at 20:57).

The nose rebuild note links the crease to a horizontal band across the top of the root. It says: "That band is probably Bastila's 'lil crease' that David still sees on the served version."

The memory rule "measure-before-fixed" says: "when David reports a fault, first build or find the measure that reads his zone, and check that it ranks the heads he named as worst." The plan's own section 6 says that each miss "is either explained and fixed, or written down as a known miss with David's view on whether it matters."

So David's view on these three heads is mixed. He named Bastila's crease as a fault three times, then said the soft dips "might be fine tbf". Bastila is also the head that is always solved next to pmhc04, and the one he most wants right.

**What the plan should say instead.** The plan should treat this as an open question and put it to David directly, with a picture of Bastila's band next to KOTOR's. It should ask whether the band is the "lil crease" he saw at 14:44, and whether it matters. Until he answers, Bastila's root should not be called fine. The plan should also say that the coarse dip reading (0.51) is not thrown away. It could be kept as a reading for Bastila's zone only, if David says the crease matters.

## The vocabulary

### What is wrong with the plan's vocabulary

The plan's glossary defines David, KOTOR's heads, Live, a feature, a zone, a link, a gate, a reading and a pass mark. It does not define the words David asked about. Several words are used with two meanings.

- **"Measure" is not in the glossary.** It is defined only in passing, in section 4: "A measure is a set of readings."
- **"Shape" has three meanings.**
  - Section 3.3 treats it as whatever is left after place, size and tilt are taken out.
  - Section 4.2 defines it as a mean distance after lining up.
  - The guide defines it as "an outline seen from the front, the side or below, compared after its position and size are taken out".
- **"Place" is called a proportion.** Section 4.2 says of place: "It is a proportion." Section 4.4 then defines proportions as "Named lengths and ratios".
- **"Target" has two meanings.** Section 7.2 says: "The targets are the shapes the sliders are fitted to, one per head." These are the cleaned free fits. But section 3.2 has a heading "Broken target heads, named". There, the targets are KOTOR's heads. This double meaning is dangerous. The cleaned targets broke 10 heads on 2026-11-23. An agent told to "match the target" could match those broken fits, not KOTOR.
- **"Zone" means something different in the roadmap.** In the plan, "A zone is the area of skin a feature's measure reads." In the roadmap's part B, "The zones are the forehead, the brows, around the eyes, the nose, the cheeks, the mouth, the chin and the jaw."
- **"Overlap" and "overlay" never appear as defined terms.** The word "overlap" appears zero times in the plan. The word "overlay" appears once, in failure 8. These are David's own words, and he uses them constantly.
  - 2026-11-21 at 22:26: "Do we have good measurements & shape overlap ?"
  - 2026-11-22 at 14:55: "the shape overlap of the nose to brow line as seen from the front. Do we have measuresr there yet & overlap ?"
  - 2026-11-22 at 14:59: "show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing'".
  - 2026-11-22 at 16:25: "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose".
  - 2026-11-23 at 00:14: "i want the same SHAPES so it's only via overlay you'll be able to convince me."
  - 2026-11-23 at 12:48: "SHAPE overlap as opposed to just plain size area".
  - 2026-11-23 at 15:50: "Like of how we need slices, curves, overlap, ... ?"
- **"Cut" replaces David's word "slice".** David says "slice" every time. On 2026-11-23 he wrote "if you slice at kotor's nose tip" and "Should we have the same vertical slices". Renaming his word is the opposite of building a shared vocabulary.
- **"Curve" is not defined.** David asked for "slices, curves, overlap". The plan uses "curve" only for the eye curve construction.
- **"Fit" has three meanings.** The plan uses it for the free fit (section 7.1). It uses it for the solved presets, the "KOTOR fits" (rule 4 of section 8.2). And it uses it in "The frame the fit and the solve work in" (section 3.3).
- **Several working words have no definition.** These are "construction", "reference", "wobble", "spread", "hold", "guard", "defect", "fault" and "ceiling". The guide defines "construction" and "stand-in", but the plan does not carry those definitions.
- **"Defect" and "likeness" are not told apart.** This is the deepest gap, as problem 2 shows. Kinks, folds, dents and asymmetry are defects. Shape, place and proportion are likeness. They need different checks and different bars.

There is a further sign of the defect and likeness mix-up. The plan applies check 3 of decision 49, "It tells KOTOR's heads apart", to every reading. Check 3 makes sense for likeness readings. It makes no sense for a defect reading like kinks. Kinks compare our bends with KOTOR's bends. On KOTOR against KOTOR, kinks read near zero by design. The proof table shows that root-top kinks have a wobble of 0.00 against a spread of 0.21. A defect reading should instead be proven by showing that it reads zero on KOTOR's heads and finds the defects David names.

### The proposed vocabulary

The reviewer proposes the following set of words. Every agent and David should use them the same way.

**About KOTOR's side**
- **Reference.** A reference is KOTOR's own head, prepared for reading one feature. The hair is removed, or a bald reference is used for the 21 haired heads (decision 71). The parts that hide the feature are switched off. The choice of subdivision is written down. The reference is the only truth. Our fits of KOTOR's heads are never a reference.
- **Broken reference.** A broken reference is a KOTOR head that cannot be read for one feature, with the reason written down. Examples are mod_hp_pfha01, mod_narve_canderous, mod_tcs_bastila, mod_kenobi and mod_jaesa for some features.

**About the head**
- **Feature.** A feature is one part of the head that has its own sliders, such as the nose, the eye opening, the lid, the brow or the lips.
- **Part.** A part is a named piece of a feature, such as the nose's root top or its wings.
- **Landmark.** A landmark is a named point read on each reference, such as the nasion or the glabella. Landmarks bound the parts. They are never fixed heights in millimetres.
- **Area.** The area of a feature is the skin its measure reads. This replaces the plan's "zone", so that "zone" keeps its roadmap meaning.

**About what is read**
- **View.** A view is a camera direction and a camera distance, such as "front, in-dialog distance" or "below, close-up".
- **Line.** A line is any of the three kinds below.
  - A **slice** is the line where a plane crosses the skin. This is David's word. It replaces the plan's "cut".
  - A **profile** is the slice through the middle of the face.
  - An **outline** is the edge of a feature as seen from one view, as viewer 2 renders it.
- **Region.** A region is a closed area seen from one view, such as the visible eye from the front.
- **Reading.** A reading is one number taken from lines or regions on one head.
- **Measure.** A measure is a named and proven set of readings for one feature. It comes with its reference rules, its wobble, KOTOR's spread, and its pass marks.

**About what a reading means**
- **Place.** Place is where a part sits in the head's own frame, in millimetres.
- **Size.** Size is how big a part is, as a length or an area.
- **Proportion.** A proportion is the ratio of two sizes or of two distances, such as the root's width against the eyes' spacing.
- **Shape.** Shape is the bends of a line or the corners of a region, after place, size and tilt are taken out. Each bend has a place along the line, a sign (convex or concave), and a sharpness. Only bends that fall in the same place on many KOTOR heads count.
- **Residual gap.** The residual gap is the mean distance between two lines after lining up. It is a diagnostic only, never a score of shape.
- **Overlay.** An overlay is a picture of our line or region drawn on KOTOR's, lined up by the feature's written rule.
- **Overlap.** An overlap is the score of an overlay of two regions. It is the share of the area where only one of the two shows. The eye opening's shape test already uses this.
- **Defect.** A defect is something our head has that no KOTOR head has in that place. Examples are a fold, a kink, a dent, a plate standing apart, an asymmetry, or an eyeball showing through the skin.
- **Likeness miss.** A likeness miss is a shape, place or proportion that differs from the reference by more than its pass mark.

**About proving and calibrating**
- **Wobble.** Wobble is how much a reading moves on the same head, for example between its two sides, or when a slice moves by 0.5 mm.
- **Spread.** Spread is how much a reading varies across KOTOR's heads.
- **Pass mark.** A pass mark is the value of a reading where David's verdict changes.
- **Calibration.** Calibration is setting pass marks from David's blind ratings. Defects use a defect page. Likeness uses a likeness page.
- **Known miss.** A known miss is a head David rated worse than the readings did, written down with his own words on whether it matters.

**About building**
- **Free fit.** The free fit is our mesh pulled onto the reference with no sliders, with only a penalty on bending.
- **Ceiling.** The ceiling is what the free fit scores, per head and per reading.
- **Fit target.** A fit target is the intermediate shape that the sliders are designed against. It is never called "the target". The truth is always the reference.
- **Construction.** A construction is code that builds part of the mesh from slider values, such as the eye opening built from a curve on the eyeball.
- **Slider.** A slider is one control a player moves. A **handle** is a slider that moves one named point.
- **Slider map.** The slider map is the table that links each reading of a feature to the one slider that sets it.
- **Hold.** A hold is a reading that a slider keeps still by its own movement, with no solve.
- **Global slider.** A global slider is one of the few sliders that move every feature, such as face length (decision 47).
- **Range.** A range is the lowest and highest value of a slider. It is taken from the presets, and it must be safe with every other slider at its default.

**About solving and checking**
- **Solve.** A solve finds the slider values that make one KOTOR head.
- **Preset.** A preset is the saved result of a solve. It is a list of slider values only (decision 47).
- **Guard.** A guard is a check that a change made nothing else worse. It covers other features, defects, symmetry, closed eyes and animation.
- **Fold into live.** Folding into live means putting a clearly better result into viewer 2's default (decision 72).
- **Done.** A feature is done when it passes the bar of problem 5. That means no defects on any head, most heads "Same" for likeness with every miss named, and David's agreement in viewer 2.

## Requirements David stated that the plan misses or gets wrong

- **Variety.** Decision 48's second test says: "the slider-made heads keep KOTOR's variety, and faces sampled inside the ranges the KOTOR heads use are believable and differ from each other." The roadmap's steps B1 and B2 say the same. The plan's guards and its bar for "done" never check variety. The word "variety" appears in the plan only inside one of David's quotes. The plan should add a link or a guard. It should check that our presets are as far apart from each other as KOTOR's heads are, on the calibrated readings. It should also draw heads sampled inside the ranges for David to see.
- **Feel and fun.** Decision 48's third test says that David judges whether editing is fun. David said on 2026-11-19 at 20:26 that he judges "the 'fun'" on his own. The plan's "done" leaves this out.
- **The head's volume.** Decision 9 and roadmap item A2 say our head must stay inside the original's volume, so that helmets and masks still fit. Decision 9 also says this sets the ends of the slider ranges. The plan's rule 4 on ranges does not mention it.
- **Paint features.** The plan says it is "one way of working for every feature of the head". Most of David's lip complaints were about paint. On 2026-11-22 at 22:01 he wrote: "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike". On 2026-11-22 at 21:33 he wrote: "our paint still does not tapper/point enough at the edge". The plan's section 4.8 tells shape from paint. But the chain has no link for the outline of a painted region, such as the lip paint seen from the front. That outline is a shape too, and the bend-based reading would apply to it.
- **Combined targets.** Decision 77 says the target is "the opening of the eyeball as seen from the front, shaped by the eye socket opening and hidden by the lid". Section 3.2 tells the agent to switch the lid pieces off for the eye opening. That is right for the eye opening. But the lid's own measure must read the eye with the lid on. On 2026-11-22 at 21:48 David wrote: "what i do like about the sheet you've given me is that we're starting to reproduce a bit a good overlap of what's hidden of the eye by the eyelid as seen by the front." The plan should say that some features are read together with their neighbour, and name them.
- **States that conflict.** The lid closing note says: "The covering rule fights the shape. A section big enough to cover the eye when shut stands out of the skin when open, and a small one leaves the eyeball showing when shut." The plan's section 3.4 lists the states but does not say what to do when two states pull against each other. The plan should require that the feature sheet names such conflicts before the construction is designed.
- **The number of sliders.** On 2026-11-23 at 13:30 David wrote: "<=20 sliders is fine with me". The plan sets no limit per feature.
- **Global sliders.** Decision 47 says: "A few sliders are global, such as face length, and those move every feature." Rule 1 of section 8.2 makes every slider local, with no exception.

## Rules in the plan that conflict with roadmap decisions or the guide

- **Decision 3 overrules the plan.** Decision 3 says: "A head passes when its face is within 0.5 mm of the KOTOR head, no zone is worse than 0.75 mm". The plan says at its top: "Where it conflicts with the roadmap's decisions, the decisions win until David changes them." So as written, decision 3's millimetre bar beats the plan's calibrated pass marks. The plan must ask David to retire decision 3 by name.
- **Decision 43 conflicts with "fine on all 57".** This is problem 5.
- **Decision 47 conflicts with rule 1.** This is the global slider point above.
- **Decision 72 is missing from the chain.** Decision 72 lets agents fold clearly better results into viewer 2's default without asking. It has a tolerance of 2% of a measure's pass mark. The plan's chain never says where this fold happens. The reviewer suggests it happens after link 9, before David's verdict. The tolerance should be taken from the calibrated pass marks.
- **The guide's step 0 and prototype gate are dropped.** The guide's section "A prototype gate before a full build" has three steps. Step 0 measures the change's premise on KOTOR's 57 meshes. Step 1 builds a prototype that viewer 2 does not use, set by hand on pmhc04, Bastila and a few others. Step 2 builds the full version only after "a clear win on both pmhc04 and Bastila". The memory note "check-claims-on-kotor-meshes" says the same about step 0. These gates stopped two failed eye rebuilds on 2026-11-21, as decisions 64 and 65 record. The plan's section 8.1 keeps the power test of the existing sliders but drops step 0 and the prototype. The plan should put both into link 7.
- **The Fable judges are dropped without saying so.** The guide's checklist steps 6 and 8 use two Fable judges. Decision 70 keeps "Fable judges ... for prototypes". The memory note "Head work rules" requires them. The plan never mentions judges. The reviewer thinks dropping them is right, because the guide's own section 7 says "Fable judges chose by position on every stacked sheet in two conversations". But the plan should say outright that calibrated measures and David replace the judges, so that briefs stop asking for them.
- **The order of the work clashes with the roadmap.** Section 11.1 says: "The nose goes through all ten links before any other feature starts a new round." The roadmap has a whole section, "Working in parallel on the head", on running features in parallel. David has taken the eye and the lid as his own (the HQ's summary of 2026-11-23 says so). The roadmap's rule "One feature at a time with David" is about his feedback, not about the work. Freezing every other feature is David's choice to make, not a rule the plan can set.

## Failures of the last week that the plan would still not prevent

- **Smooth heads that do not read as KOTOR's.** Without problems 1 and 2 fixed, a feature can pass every defect reading and still not look like its KOTOR head. That is David's core complaint, that the agents "kept glossing over matching the 3D shapes".
- **Sliders whose holds live in the solve.** Without problem 3 fixed, Upper wing width would pass the plan's tests. It would then fail for a player.
- **Mesh limits found late.** Without problem 4 fixed, the wing shoulder would be built again and then dropped again.
- **Two states pulling against each other.** The lid's outer wing failed four times across three conversations. The lid closing note blames the arch-based layout and the conflict between covering the eye and the open shape. The plan's chain has no step that names such a conflict before building.
- **Size passed off as shape.** The nose handoff's lesson "A measure that mixes size with shape answers neither question" is half-carried by section 3.3. But the plan's shape reading is still a distance, so a size difference that survives the 0.75 to 1.33 limit on scaling can still leak into it.
- **A silhouette that cannot see a surface.** The nose handoff says: "A silhouette cannot see a surface. Every nose measure before the slices read an outline, which is why the dimple survived for weeks while the numbers said the nose was fine." The plan's section 4.3 says "outlines are what a person sees first", and section 4.1 makes slices the main reading. That is right. But the plan should state the lesson plainly, so that no feature is measured by outlines alone.

## Rules that cost too much for what they buy

- **Drawing every pair corner on every preset.** Rule 6 of section 8.2 asks for "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets, open and closed where the eyes are near." With 20 sliders, there are 190 pairs. Four corners per pair on 58 heads makes about 44,000 head builds. Near the eyes, open and closed doubles that to about 88,000. Most pairs move different skin and cannot interact much. A cheaper rule has three steps.
  1. Read every end and every corner with the defect readings only, which is cheap in Rust.
  2. Draw close-ups only for pairs whose movements overlap. These are pairs whose cosine is above a set value, or that move the same vertices.
  3. Draw only the worst heads of each such pair.
- **A 25-head page per feature, per kind of fault, and after every big change.** David's time is the scarcest resource in this work. With about ten features, two kinds of page each, and a repeat after each big change, he could face 40 pages or more. A cheaper version keeps a log of every verdict David gives in chat. He already names heads and verdicts all the time ("pmha04 tho is completely broken", "bastilla still shows a lil crease"). That log counts as calibration data. A page is sent only when the log has too few verdicts for a reading, and then it has about 12 heads, not 25.
- **A second agent reviewing every feature sheet.** This is cheap and useful the first time. For later features, it can be folded into the review that the HQ already does of a brief.
- **The strict order of the links.** Section 2 says "A link starts only when the one before it has passed its gate." But link 4, the calibration, needs heads with a range of faults to rate. On 2026-11-23 the calibration page used the rebuilt sliders, which are the output of link 8. The plan itself asks for "Heads from more than one version. Using live and the candidate together", and the candidate only exists after link 7. So the order is circular as written. The plan should say that link 4 runs first on live, and runs again on the first candidate.

## Claims in the plan that are false or overstated

- **"its free fit is proven" (section 11.1).** This is false at the root top. The free fits have 41 fine, 13 a bit off and 3 broken root tops, which is worse than live's 43, 11 and 3. See problem 4.
- **"the mesh is not the limit" (section 7.1).** This holds at the median, but not per head. The wing shoulder cannot be made on any head, because the base mesh has no vertex there. KOTOR has it on 10 game heads. See problem 4.
- **"the cleaning and the root blend broke 10 heads that the sliders then inherited" (section 7.2).** This is overstated. The cleaned targets have 13 broken root tops. The sliders fitted to them have 4 broken. So the sliders did not inherit 10 broken heads. Most of the damage turned into "a bit off", which rose from 7 to 18. The fine count did fall, from 37 to 35, and from 43 in live. The lesson that every stage must be scored still stands.
- **"David said it three times in four days" (section 1, failure 4).** David said it at least six times. The times are 2026-11-18 at 19:56 ("you keep giving me mm, i've never stopped to ask, what's good enough?"), 2026-11-19 at 20:31 ("they gave me mm differences but we never proved we were measuring the right things"), 2026-11-21 at 08:09 ("it's mm^2 but of the right SHAPE"), 2026-11-23 at 00:14 ("i don't really care about smaller/larger: i want the same SHAPES"), 2026-11-23 at 11:54 ("the goal isn't just how far are we in area, it's in SHAPE") and 2026-11-23 at 12:48 ("SHAPE overlap as opposed to just plain size area"). He said it again at 15:49 the same day. The undercount matters, because this is the central lesson of the week.
- **"David said these heads may be fine" (section 4.2).** The short report called this unsupported. That was wrong. David did write "that might be fine tbf" about the three soft-dip heads, on 2026-11-23, in the conversation that wrote the plan. But on the same day he also called Bastila's crease "really really bad" and then "a lil crease". So his view is mixed. The plan should present it as mixed, not as settled. See problem 6.
- **"After three days of work on the head" (section 1).** This is David's own phrase, from 2026-11-23 at 15:48. But the head work in the transcripts runs from 2026-11-17, so it is closer to seven days. This is a small point.

The reviewer checked the following numbers, and they match the notes.

- The stage table of section 7.2 (live 43, 11 and 3; free fits 41, 13 and 3; cleaned targets 37, 7 and 13; sliders 35, 18 and 4).
- The kinks agreement of 0.70, and the coarse dip reading's 0.51.
- The 74% to 96% of each rebuilt slider's movement lying more than 6 mm from its point.
- The cosine of -0.86 between Wing depth and Wing base height, and the values down to -10.7.
- The root top's 44 of 45, and the brow's 33 of 45, on check 3.
- The 22 to 40 degrees at the 95th percentile under subdivision, in the brow slices note.
- The 37 mm gap read through mod_keanu's eye opening, in the brow slices note.
- The 360-pixel tiles of 4 to 6 heads, and the four tries over three conversations, in the lid closing note.
- The five broken reference heads. The eye opening note names mod_tcs_bastila, mod_kenobi and mod_jaesa. The guide names mod_hp_pfha01, mod_narve_canderous and mod_tcs_bastila.
- The quotes "values don't mean much", "OPENED from the top", "if you slice at kotor's nose tip, our wingtips are sooo wrong", "the tip look asymetrical" and "took half of his chin as a lip".

The reviewer could not check the plan's claim that the first calibration page "explained the cuts and the dashed lines". The transcript shows that David's "i don't get wha you're asking me" at 15:36 answered the agent's chat message, which described a page with "viewer 2 close-ups next to KOTOR, plus four cuts". The second page showed only the close-ups, and David rated all 25 heads on it at 15:39. So the plan's lesson, "Short text", still holds.

## Smaller points found while reading

- **The lessons of the nose handoff are missing.** The plan does not list the nose handoff (`kjk-nose-handoff-2026-11-23.md` on `character-customisation`) or the nose slices note among its sources. Its section "Rules that cost us time, learned on the nose" has four rules. Two of them ("A hold that lives in the solver's weights is not a hold" and "A guard must check what it is not optimising") are not in the plan at all.
- **The guard rule "A guard must check what it is not optimising" should be in section 9.** On the nose, a guard picked the share of a move that flagged the fewest triangles. That share then read a measure badly.
- **Each KOTOR head's own mirror line.** Section 3.2 says "KOTOR's heads sit up to 1.45 mm off our midline". The reviewer could not find that figure in the nose symmetry note. The 1.45 mm figures found in the notes are a different number (Elder A male's wing width loss, and Eye width's reach). The claim may come from another note. It should give its source.
- **The ceiling test's bend penalty.** Section 7.1 says the free fit has "only a penalty on bending". The free fit's own breaks at the root top may come from that penalty, or from the bald reference, or from subdivision. The ceiling report should say which. Otherwise "the mesh or the reference" cannot be told apart.
- **The calibration of decision 49's check 4.** Decision 49 says check 4 is that "The pairs it calls most alike and most different look right to the user". The plan's section 5 says "Draw the heads it calls best and worst ... and look at them", without saying who looks. Decision 49 says the user, which means David.
- **Live sometimes beats the rebuild.** At the root top, live (43 fine) beat the free fits (41), the cleaned targets (37) and the sliders (35). The plan should say that a fit target may take a part from live, per part, where live is better by the calibrated measure. The nose session tried this with `ROOT_FROM_LIVE`, and it copied live's crater. So the rule must be "take from live only where live is fine by the defect readings".
- **The eye opening measure in the head's own frame is weaker.** The eye opening note says that measure tells heads apart 3.4 to 3.9 times better than its wobble, against 7.7 to 9.2 times when lined up on the eyeball's centre. The plan's section 3.3 requires the head's own frame for fits and solves. That is right, because of the pmha02 eye that sat 3.5 mm too high. But the plan should say that shape is read lined up on the feature, and place is read in the head's frame. Both are kept.
- **KOTOR's sharp corners on the painted eye.** The eye opening note says KOTOR's pointed eye corners "are sharp corners of its low-poly paint", and that whether they are part of the look "is a question for David". The plan puts this in open question 1. That is right. With the bend-based shape reading, the question becomes concrete. Do KOTOR's corner bends count as real bends?

## The six changes, and how they would work in practice

1. **Define shape as bends.** Add the bend reading of problem 1 to the menu of section 4. Make missing bends a core reading. Rename the distance after lining up to "residual gap". In practice, `breaks.py` from the nose slices work becomes the shared tool. It is ported to Rust, as decision 53 requires for anything run over many heads.
2. **Calibrate likeness separately.** Add a likeness page next to the defect page, as in problem 2. Pick half of each page's heads at random. Include some deliberately mismatched pairs. State the camera, and include the in-dialog camera. In practice, the nose gets one likeness page of about 12 pairs before any new slider is built.
3. **Add a slider map to link 7, and test every hold with no solve.** This is problem 3. In practice, the feature sheet gets a table of readings and sliders. Every slider is moved alone on every preset, and every reading in its hold list is read.
4. **Score the ceiling per head with the shape reading.** This is problem 4. In practice, the ceiling report names each head and each bend the free fit cannot reach, and gives the reason: mesh, reference or bend penalty.
5. **Split "done" into a defect bar and a likeness bar, and bound the loops.** This is problem 5. In practice, no head may be broken or a bit off on any defect reading. Most heads must be "Same" for likeness, with every miss named. Each link gets two or three loops before the work goes back to David.
6. **Treat David's named heads as the measure's test.** This is problem 6. In practice, when David names a head as wrong, that head goes into the next calibration page. The measure is not proven until it ranks that head as he does, or until he says in his own words that it does not matter.

Beyond the six changes, the plan should also do these things.

- Ask David to retire decision 3.
- Add variety and feel to "done".
- Allow global sliders.
- Place decision 72's fold in the chain.
- Keep step 0 and the prototype gate.
- Say that calibrated measures replace the Fable judges.
- Leave the order of features to David.
- Make the pair-corner rule and the calibration pages cheaper.
