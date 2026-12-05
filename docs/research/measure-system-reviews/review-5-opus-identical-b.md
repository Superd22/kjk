# Review of the head measure system proposal (review 5, Opus, identical brief, copy B)

Written on 2026-11-23 by an adversarial reviewer, for David.

The plan under review is `docs/research/2026-11-23-head-measure-system-proposal.md` in the `measure-system` worktree. In this review it is called "the plan".

This review is long on purpose. The coordinator asked for everything that was found, including what did not fit in the short report.

## How this review was made

I read the plan in full.

I read the roadmap, `.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`, with its decisions 1 to 77.

I read the measures guide, `docs/research/2026-11-21-head-measures-and-sliders-guide.md`.

I read the nose rebuild note, `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`. Most of the plan's numbers come from it.

I read parts of the brow slices note (`.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`), the nose slices note (`kjk-nose-slices-2026-11-23.md` in the same folders), the lid closing note (`.claude/worktrees/lid-closing/docs/research/head-notes/kjk-lid-closing-2026-11-22.md`) and the nose round 2 handoff (`docs/research/head-notes/kjk-nose-round2-handoff-2026-11-19.md`).

I read the memory notes on measures, sliders and head work in `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/`.

I pulled David's own typed messages from every kjk transcript changed in the last 6 days. There were 1,359 typed messages in all. I read every one under 900 characters from 2026-11-19 on, and every longer one that was not a brief or a pasted report.

I then found a second set of David's messages that a plain extraction misses. When David types while an agent is working, Claude Code stores his message inside a tool result, wrapped in the text "The user sent a new message while you were working". There were 131 of these. Some of them matter a lot for this review. They are listed in section 12.

All times in this review are the UTC times stored in the transcripts. David's local time is one hour later.

I also read the agents' text around the messages that mattered most, in particular around David's "one control against three" message and around the slicing message.

## 1. The verdict

The main question is this: if we follow this plan, would we finally have a system that leads to good sliders?

My answer is no, not as the plan is written.

The plan would give the work better habits. It would make sure the reference is right, that the measure is proven, that David's eye sets the pass marks, and that every stage is scored. Those are real gains.

It would also give the work a much better fault detector. The root-top kink reading found the three heads David called broken, and that is the first time a reading has done that.

But the chain from measure to slider still breaks in four places. Each break is described in section 2, with how to fix it in practice.

If the four fixes are made, my answer becomes a qualified yes. The qualification is that the fixes have not been tried. The nose should go through the fixed chain first, as the plan already proposes, and the chain should be judged by whether David plays with the resulting sliders and likes them.

## 2. The four breaks in the chain, and how to fix each one

### Break 1. The only calibrated reading finds damage, not likeness

**What the plan says.** Section 6 says "The pass marks come from David's eye, not from the agent." It describes a page with "Three choices per head: Broken, A bit off, Fine." It then says the agent "ranks every reading by how well it agrees with David, and keeps the ones that agree." Section 4.2 says the kink reading "is the reading that agreed best with David on 2026-11-23, with a rank correlation of 0.70, and it put his three broken heads at the top." Section 10.1 says a feature is done when "The calibrated measure says fine on all 57 heads".

**The evidence.** The nose rebuild note records the calibration result. Root-top kinks agreed with David at 0.70. Shape in the root's top agreed at only 0.29. Place agreed at 0.19. Nose kinks agreed at 0.22. A coarser reading for soft dips agreed at 0.51.

**Why this is a problem.** A kink, as the plan defines it, is a bend of our line "that is sharper than any bend of the same kind (crease or ridge) in KOTOR's line within 2 mm". That reading only counts something our head has and KOTOR's head lacks. It is a damage detector. It cannot tell whether our nose is KOTOR's nose. A nose that is smooth everywhere scores zero kinks, even if it is the wrong shape.

The rating question mixed two questions. "Broken" mostly means that something is damaged, such as a crater, a crease or a trench. "A bit off" can mean slight damage, or it can mean "not quite KOTOR's shape". The calibration then kept the reading that best matched the damage. It is no surprise that a damage reading won. The likeness readings, place and shape, did badly, and the plan accepts that without asking why.

So the system's only calibrated reading answers "is it broken?". The system's goal, as David has said many times, is "is it the same shape?". David's request this week was "matching the 3D shapes". A calibration that throws out the shape readings because they do not predict damage leaves the system with no calibrated likeness reading at all.

There is also a data problem. The "broken" pass mark of 1.5 was set from three heads (pmha04, old_a_m and Terena Adare). The "fine" mark of 0.4 was set from 25 ratings of one version only. A rank correlation from 25 heads in three classes is a weak base for a mark that decides "done".

There is also a solver problem. If the solve or the stage gates are held to kinks, the cheapest way to score well is to smooth everything. A bland nose has no kinks. The guide already warns that "the solver is faithful to the measures it is given".

**How to fix it in practice.** Run two calibrations per feature, not one.

1. The fault calibration asks David one question per head: "Do you see damage here, such as a crease, a crater, a fold or a step?" The answers are "no", "a little" and "yes". This sets the pass marks of the fault readings, such as kinks, folds and standing plates.
2. The likeness calibration asks a different question. The best version is a recognition test. David sees our head's close-up and three KOTOR close-ups, one of them the right head, shuffled. He picks the KOTOR head ours copies. When he picks right easily, the likeness is good. When he hesitates or picks wrong, it is not. A simpler version asks "same shape or not the same shape?" for ours next to its KOTOR head. The guide records that David already used single cards marked "Same" or "Not the same" for the slider page, so he knows this format.
3. Each calibration keeps the readings that agree with it. The likeness readings are then place, shape after lining up, structure (see break 2) and proportions.
4. Both pages use heads from at least two versions, so the faults and the misses have a wide spread. The plan already says this for its one page.
5. The "done" rule then needs both. No damage on any head, and likeness good enough on most heads (decision 43 says "mostly", see section 7).

### Break 2. The plan postpones what David means by shape

**What the plan says.** Section 4.2 lists "Missing features", defined as "the bends KOTOR's line has and ours lacks, such as the notch into old_a_m's inner corners." It then says "This is kept as a separate reading, not mixed into the kinks" and "It is built only after it is proven on its own." Open question 3 asks David: "Is it worth a separate reading for bends KOTOR has and we lack, such as the notch into old_a_m's inner corners?"

**The evidence.** On 2026-11-23 at 11:54, in the Face 3D Features HQ conversation (session 4706ac25), David wrote this about the nose wings: "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE."

The HQ passed this to the nose slices conversation. That work then found that KOTOR's wing outline, on a horizontal slice at the tip's height, has one real sharp corner per side. That corner sits 30% to 50% of the way out and turns a median of 26 degrees, where the front of the tip turns into the side of the wing. A concave shoulder 70% to 90% of the way out is real on 13 of 45 heads. Ours is one smooth arc. The agent wrote that "A single arc can be pushed in and out, which is all Upper wing width does, but it cannot grow a shoulder, which is why Jolee stays a cone whatever we solve".

Earlier the same morning, at 11:15, David wrote: "if you slice at kotor's nose tip, our wingtips are sooo wrong on some heads".

On 2026-11-23 at 12:48 David opened the nose rebuild conversation by listing what had been learned: "So with everything we learned, slices, SHAPE overlap as opposed to just plain size area, curves, ..."

On 2026-11-23 at 15:50 he asked: "So do we now have a good system? Like of how we need slices, curves, overlap, ... ?"

**Why this is a problem.** The plan treats the bends KOTOR has and we lack as an optional extra. David treats them as the heart of what "shape" means. His "one control against three" is exactly a count of bends along a curve. The plan's own review of David's messages missed the 11:54 message. Its open question 3 asks David something he has already answered.

The kink reading and the missing-bend reading together describe the structure of a curve: where it turns, how sharply, and in which direction. The kink reading alone only sees half of that structure.

**How to fix it in practice.**

1. Make "structure" a core reading of every cut and every outline, next to the kinks. For each probe, list the corners and shoulders of KOTOR's curve and of ours, after both are smoothed the same way.
2. Keep only KOTOR corners that "hold their place" across heads, as the nose slices work did. Its finding that "Nothing else holds its place, so KOTOR's other corners are low" shows how to filter noise.
3. Read three things per corner. Read whether ours has a matching corner within a few millimetres. Read how far along the curve it sits, as a fraction of the curve's length. Read how sharply it turns, against KOTOR's turn.
4. Prove it with the four checks, as every other reading.
5. Calibrate it with the likeness page of break 1, not with the damage page.
6. Make sure the slider half can make corners (see break 3 and section 5).

### Break 3. The sliders are fitted to vertex targets, not to the readings

**What the plan says.** Section 7.2 says "The targets are the shapes the sliders are fitted to, one per head." Section 11.1 says the nose goes first and that finishing it "makes it the template for the others." Section 9 says "The solver is held to the calibrated readings, and to the guards below."

**The evidence.** The nose rebuild note describes how the rebuilt sliders were made. "Each new slider is one point of the nose moved one way by 1 mm per unit. The rest of the skin follows by least squares over the 57 cleaned targets". That least-squares step minimises a per-vertex distance, which is a millimetre average.

Decision 49 says "An average distance between two surfaces does not prove that a nose reads as the same nose."

The same note found what that least-squares step did. "74% to 96% of its movement lies more than 6 mm from that point. Each one moves most of the nose, because `design.py` lets the rest of the skin follow by least squares over the 57 fits."

The plan's stage table shows the cost. The free fits had 41 fine root tops. The cleaned targets had 37. The sliders built on them had 35.

**Why this is a problem.** The plan gates each stage with the measure, but it never makes the measure the thing that is minimised. The slider fields are still shaped by millimetre least squares. The solve's objective is not stated. "Held to" could mean a hard limit, a penalty, or a check after the fact.

The plan also never says how a slider is invented. It says how sliders are tested (section 8.2) and that "A missing reach means a missing slider" (rule 10). It does not say how the missing slider is found, drawn and named.

**How to fix it in practice.**

1. The solve minimises the calibrated readings directly, part by part, plus a penalty on large slider values. The penalty keeps pairs of sliders from cancelling each other at large values, which is what made the nose fall apart.
2. Sliders are designed on the base head by a person or an agent, as named movements of named parts, with explicit fall-off. They are not shaped by least squares over the 57 targets.
3. After the solve, each head has leftover readings: what the sliders could not reach. Lay those leftovers side by side for all 57 heads. If the same leftover pattern repeats across many heads, that pattern is the missing slider. This is a principal component analysis of the leftovers, but it can be done by eye on a sheet as well.
4. Draw that repeated pattern on the base head. Give it a plain name. Build it as a new slider. Solve again. Repeat until the leftovers no longer repeat, or until David says the slider count is enough. David set the limit for the nose on 2026-11-23 at 13:30: "<=20 sliders is fine with me, so happy with you to try and create sliders that make sense to a human and match as much as possible".
5. This is how "A missing reach means a missing slider" (rule 10) becomes a method and not only a principle. It also matches David's request on 2026-11-23 at 10:42: "i think we might do well to have such slices at many points along the nose, basically everywhere we have sliders."

### Break 4. Nothing tests feel or variety

**What the plan says.** Link 10 is "David's verdict", produced by "David in viewer 2, next to KOTOR". Section 10.2 says "David never judges numbers." The word "variety" appears once, in rule 5 ("lose variety"). There is no variety test.

**The evidence.** Decision 48 sets four tests of the sliders. "First, power ... Second, variety: the slider-made heads keep KOTOR's variety, and faces sampled inside the ranges the KOTOR heads use are believable and differ from each other ... Third, feel: the user judges whether editing is fun ... Fourth, nothing breaks".

On 2026-11-19 at 20:20 David wrote: "ok so what would we do to validate sliders? I'm thinking both 'can they replicate our fixed KOTOR looks' and 'do they bring variety' and 'do they feel natural to use' (ie: i tweak nose and ears don't suddently move) the last point belongs to me i'd say."

On 2026-11-19 at 20:31 he wrote: "Practical is left for me as 'fun'."

David's most useful slider feedback came from playing with the sliders, not from comparing presets.
- On 2026-11-19 at 22:10 he reviewed nose round 1 slider by slider: "width at the wings changes the curve (from the side) and how flat the nose is aswell ... shape 2 is hard to describe ... shape 4 is hard to describe and changes both the very top and very bottom of the nose, which seems unatural."
- On 2026-11-20 at 12:10 he reviewed the eye sliders: "tilt changes the ends rather than just tilting. That's a big issue for me ... we're definitely missing options on how to do the corners".
- On 2026-11-20 at 14:18 he listed what he could not do: "no matter what i try i can't recreate bastilla ... we can't control the depth of the socket, we can't control the tilt of the socket (pointing up or down), we can't quite control the corner shapes".
- On 2026-11-20 at 15:25 he found that "when i drag the eye width too high, the eyeball gets dragged along and there's now a gap in the corner".
- On 2026-11-23, in a message sent while an agent was working, he wrote: "how come i'm able to COMPLETELY destroy our nose by putting a few sliders to the end of their range? Are we sure our sliders are not too linked to one another ?"

**Why this is a problem.** The plan's chain ends with likeness on presets. Every failure David found by playing would be found too late, or not at all.

**How to fix it in practice.**

1. Add a link between the solve and David's verdict. Call it "David plays". David gets viewer 2 with the feature's sliders, one feature at a time, and a short list of things to try, such as "make Bastila's nose from the base head" or "push each slider to its ends".
2. Before that, agents run the cheap parts of feel themselves, as decision 48 says: a slider does not move other zones, moving a slider up and back returns the same head, and no slider is dead or a twin.
3. For variety, show David a sheet of 20 heads sampled inside the slider ranges, as decision 48 allows. He answers whether they look like believable KOTOR faces and whether they differ from each other.
4. Also run B1 before the work on a feature starts. B1 asks whether KOTOR itself varies enough in that feature to be worth reproducing. David asked for this on 2026-11-19 at 10:56 (see section 12).

## 3. The vocabulary

David asked for "good vocabulary on what is a measure/overlap/wtv" (2026-11-23, 16:02). The plan defines some words, but it leaves out or uses inconsistently the ones that caused trouble.

### 3.1 Problems in the plan's vocabulary

**"Overlap" is missing.** The word does not appear in the plan once. "Overlay" appears once. David used "overlap" 19 times and "overlay" 4 times in this week's messages. Examples follow.
- 2026-11-21 08:09: "on (5) do we agree it's not just about a number, it's mm^2 but of the right SHAPE, like that's what the human sees, shape. Right?"
- 2026-11-21 22:26: "Do we have good measurements & shape overlap ?"
- 2026-11-21 22:30: "Do we have a good side profile nose shape overlay measure yet?"
- 2026-11-22 14:55: "the shape overlap of the nose to brow line as seen from the front. Do we have measuresr there yet & overlap ?"
- 2026-11-22 14:59: "show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing' or 'no i don't think it changes the shape of the head'"
- 2026-11-22 16:21: "our also just plain does NOT have the same top overlap as kotor's."
- 2026-11-22 21:48: "we're starting to reproduce a bit a good overlap of what's hidden of the eye by the eyelid as seen by the front."
- 2026-11-22 21:56: "If it were the opening own shape then it would show when drawing the overlap of our opening vs kotor's, without eyelid."
- 2026-11-23 00:13: "are you calculation/area & shape overlap correctly on removed eyelids ?"
- 2026-11-23 00:14: "to me i don't really care about smaller/larger: i want the same SHAPES so it's only via overlay you'll be able to convince me."
- 2026-11-23 10:42: "I think we're missing a shape overlap at an horizontal slice at the tip level for our nose."

From these, David's "overlap" means two things at once. It is a picture of our outline drawn over KOTOR's. It is also a score of how much the two shapes coincide, by area and by shape. The plan must define both.

**"Reading" changes meaning.** Line 25 says "A reading is one number a measure produces for one head, such as the kinks in the root's top." Section 4 then says "A measure is a set of readings ... The readings below are the menu." That menu lists cuts, outlines, proportions and depth maps. Those are not numbers for one head. They are kinds of probes.

**"Place" is called a proportion.** Section 4.2 says place "is the mean distance between our cut's line and KOTOR's in the head frame ... It is a proportion." Section 4.4 defines proportions as "Named lengths and ratios". A mean distance in millimetres is neither a named length nor a ratio.

**"Target" means two things.** Section 7.2 says "The targets are the shapes the sliders are fitted to, one per head", which means the cleaned free-fit meshes. Decision 46 says "with KOTOR's visible eye as the target". The guide says "Draw the heads it calls best and worst" and talks about "the target" as KOTOR's head. The plan also says "Broken target heads" for KOTOR heads (section 3.2). So the same word names KOTOR's head and our cleaned mesh.

**"Fit" means three things.** Section 7.1's "free fit" pulls vertices with no sliders. Rule 4 says "Each range comes from the KOTOR fits", which means solved slider values. Section 3.2 says "KOTOR's own mesh, never our fit of it", which means our head made to look like a KOTOR head. A conversation reading the word "fit" cannot tell which one is meant.

**"Zone" clashes with the roadmap.** The plan says "A zone is the area of skin a feature's measure reads." Decision 10 says "The eight zones stay as they are for now." The roadmap's part B is "Zone by zone", with eight fixed regions.

**Undefined words.** The plan uses "construction", "handle" (section 1 and the note's "Root height and Root dip handles"), "wobble", "spread", "stand-in", "preset", "landmark", "guard" and "the four checks" without defining them in its word list. The guide defines "construction", "stand-in" and "judge". "Stand-in" and "preset" seem to mean the same thing.

**"Shape" means two things.** It is one reading, "the same distance after the lining-up rule". It is also the whole 3D form, as in "Size or millimetres were measured when David asked for shape." These are very different. Shape as David means it includes structure (break 2). Shape as the reading means a distance after shifting.

**"Gate", "guard", "check" and "pass mark" overlap.** A gate is defined. A guard is used for link 9 and for the fold check. The four checks prove a measure. A pass mark separates fine, a bit off and broken. These are four different things, but the plan does not say so in one place.

### 3.2 The proposed vocabulary in full

I propose that agents and David use these words, and only these, for the head work.

**KOTOR head.** One of the 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods.

**Our head.** One version's build of a KOTOR head, from slider values. The version must always be named, for example "live" or "nose rebuild of 2026-11-23".

**Version.** A complete set of constructions, sliders and presets that viewer 2 can show. "Live" is the version viewer 2 shows by default.

**Reference.** Exactly what KOTOR's side of a measure is read from. The reference names the mesh or the paint, the bald fill for the 21 haired heads, the parts that are hidden, the triangles that are kept, and whether the mesh is subdivided.

**Feature.** What a player edits as one thing. Examples are the nose, the eye opening, the upper lid piece, the lips and the lip paint. A paint shape is a feature too.

**Part.** A named piece of a feature, bounded by landmarks. Examples are the root's top, the bridge, the tip and the wings of the nose.

**Region.** The skin that one feature's measure reads.

**Zone.** Reserved for the roadmap's eight fixed regions of the head (decision 10). It is never used for a feature's region.

**Landmark.** A point found by a written rule on every mesh, KOTOR's and ours. An example is the nasion, the deepest point of KOTOR's middle profile near the eye line.

**Probe.** The geometry that is read. There are four kinds.
- A cut is the line where a plane crosses the skin.
- An outline is an edge seen from one view, such as a silhouette or the edge of the eye opening.
- A surface map is the depth or the curvature of a region, at each point.
- A landmark set is a list of landmarks and of points spaced along curves between them.

**Place.** Where a probe sits in the head's own frame.

**Turn.** How a probe is rotated in the head's frame.

**Size.** One number for a probe's scale, such as the area inside an outline or the spread of its points around their centre.

**Shape.** What is left of a probe once its place, its turn and, when the feature's sheet says so, its size are removed. This is the standard definition used in shape science, for example by anthropologists who compare skulls.

**Lining up.** The step that removes place, turn and size before shapes are compared. The feature's sheet says which of the three are removed.

**Proportion.** The ratio of two landmark lengths, or a length divided by a head length such as the face's height. Place and size are reported as proportions, so they mean the same on a large and a small head.

**Structure.** The corners, shoulders and dips along a probe, with where each one sits and how sharply it turns. David's "our curve has one control, kotor seems to have 3" is a statement about structure.

**Overlap.** Our probe drawn over KOTOR's after lining up. The overlap picture shows it. The overlap score is the shared area divided by the combined area, for closed outlines such as the eye opening. For open curves such as cuts, it is the distance between the two curves.

**Reading kind.** A formula that turns a probe into one number. Examples are "root-top kinks" and "eye-opening overlap score".

**Reading.** One number, for one reading kind, one head and one version.

**Likeness reading.** A reading that compares our head with its own KOTOR head. Place, shape, structure, overlap and proportions are likeness readings.

**Fault reading.** A reading that finds damage on our head, measured against what KOTOR's heads have. Kinks, folds, standing plates, dents and asymmetry are fault readings.

**Wobble.** How much a reading moves when nothing a person would notice changes. Examples are a KOTOR head's left side against its own mirrored right side, or a cut moved by 0.5 mm.

**Spread.** How much the same reading differs between two different KOTOR heads.

**The four checks.** The proof of a measure, from decision 49. It ignores what nobody notices (wobble far below spread). It sees what David sees (calibration). It tells KOTOR's heads apart (a head's own other side is its nearest match). Its extremes look right.

**Measure.** For one feature, the reference, the probes, the lining-up rule, the reading kinds, the proof numbers and the pass marks. A measure is either proven or not proven, and either calibrated or not calibrated.

**Calibration.** The step that sets pass marks from David's ratings of close-ups. There is a fault calibration and a likeness calibration.

**Pass mark.** The reading values that separate "fine", "a bit off" and "broken" for one reading kind.

**Free fit.** Our head's vertices pulled onto KOTOR's surface with no sliders, with a penalty on bending. It is never called "a fit" on its own.

**Ceiling test.** Scoring the free fit with the measure, to learn what the mesh can reach.

**Target.** What the sliders must reach for one KOTOR head. The feature's sheet says whether the target is a set of KOTOR's reading values (the preferred kind) or a target mesh made from the free fit.

**Construction.** Code that builds part of the mesh from slider values, such as the eye opening built from a curve on the eyeball.

**Slider.** One named player control, with a range and a movement. Its movement may change along its range.

**Handle.** A slider defined by moving one point of the mesh.

**Solve.** Finding one KOTOR head's slider values by minimising its readings.

**Preset.** The saved slider values from one solve. The word "stand-in" is dropped. A solve is never called a "fit".

**Leftover.** What a solve could not reach, read with the measure.

**Guard.** A check on what is not being worked on, such as other features, folds, the closed eye, the neck rim and the animations.

**Gate.** The condition that must hold before the next link of the chain starts.

**Done.** The state in which David has judged a feature in viewer 2, next to KOTOR, has played with its sliders, and has accepted it.

## 4. How the plan measures 3D shape, and what a professional would use

### 4.1 What the plan proposes

Section 4.1 says "Cuts are the main way to read a 3D shape, because each one is a true profile of the surface." It adds outlines (4.3), proportions (4.4), symmetry (4.5), folds and dents (4.6), relations (4.7), a paint test (4.8), surface gaps as a diagnostic (4.9) and front depth maps (4.10).

### 4.2 What is right about it

Cuts are a good probe. David proposed them, and he can read them. On 2026-11-23 at 15:11 he wrote: "Slice the head vertically (top to bottom), look at the slices from the side, with the profile of the nose going all the way up to the brow. Then take multiple slices at regular interval until you're at the corner of the inner eyes. That should give you good curve measures to follow, no ?" Cuts also see skin that folds over the skin below it, which a front depth map cannot see.

The plan is right to drop millimetre surface gaps as a score.

The plan is right to read every probe on KOTOR's own mesh, and to hide muddying parts on both heads.

### 4.3 What is wrong or missing

**A cut samples a surface along one line.** A fault between two cuts is missed. The plan answers this with spacing ("Cuts are close enough that a fault cannot fall between two of them. For the root that was 2 mm."). That needs many cuts per feature.

**A cut depends on where its plane falls.** The nose slices note says "The base slice fails check 1 on height. Moving it 0.5 mm up or down changes it by 0.63 mm, against 1.71 mm between two KOTOR heads, a ratio of only 2.7." It also says of the wings slice that "its extremes come partly from where the cut lands. On some heads the cut falls on the thin column between the nostrils, and on others on the broad bottom of the tip."

**A cut depends on its direction.** Each new blind spot has needed a new direction. The first slices were vertical. Then the soft dips across the root were missed, so the plan adds horizontal cuts. Then the plan adds "cuts along their own shape, such as along the bridge or around a nostril." A surface reading that is the same in every direction would not need this chase.

**Faceted KOTOR meshes make cut bends unreliable.** The brow slices note says subdividing KOTOR's mesh changed the sharpest folds "by 22 to 40 degrees at the 95th percentile", while "Two different KOTOR heads differ by a median of 10 to 14 degrees." The plan leaves this as open question 1.

**Soft dips are left unmeasured.** Section 4.2 says "soft dips stay unmeasured until David says they matter." The bend reading at one smoothing scale cannot see them.

### 4.4 What a person who matches 3D shapes for a living would use

**Curvature maps at two or three scales.** At each point of the skin, compute how it bends in its two main directions. Two standard numbers come from those two bends.
- Shape index says what kind of shape the skin is at that point: a cup, a rut, a saddle, a ridge or a dome. It does not depend on size. This is the "shape, not size" that David asked for on 2026-11-23 at 00:14.
- Curvedness says how strongly the skin bends there.

Read these after smoothing at a fine scale (about 1 mm), a middle scale (about 2 to 3 mm) and a coarse scale (about 5 mm). The fine scale finds kinks and creases in every direction at once, with no cut directions to choose. The coarse scale finds the soft dips the plan leaves unmeasured. Comparing ours against KOTOR's at each point gives a map of where the shapes differ, and a picture David can read, coloured red where ours bends more and blue where it bends less.

KOTOR's facets are a problem for curvature too. The answer is to compute curvature from the smooth-shaded normals the game uses, interpolated across each triangle, rather than from the flat faces. This also helps open question 1.

A whole-face curvature difference map, not only over the feature's region, is a cheap guard against failure 2 of the plan ("The measure was blind to the zone that was broken"). On 2026-11-23 the zone between the eyes' inner corners was broken and no measure read it. A whole-face map would have shown it in red.

**Landmarks, semilandmarks and Procrustes alignment.** This is geometric morphometrics, the standard way anthropologists and biologists compare skull and face shapes. It works like this.
1. Place landmarks by rule, such as the nasion, the tip and the wing corners.
2. Place many more points, called semilandmarks, spaced along curves and over surfaces between the landmarks. A cut or an outline becomes a row of semilandmarks.
3. Line up all heads in one standard way, called Procrustes alignment. It removes place, turn and size together. The size removed is one number, the spread of all points around their centre.
4. What is left is shape. The distance between two heads' shapes is the Procrustes distance.

This gives the plan's section 3.3 ("What is lined up, and whether size counts") a standard, tested method instead of a different rule per conversation. The plan itself says "'Shape' meant different things in different conversations."

It also gives something more. Once all 57 KOTOR heads are lined up, the main ways their shapes vary can be computed, part by part. Those ways are the natural candidates for sliders, and they are what the variety test checks. A slider set that can reach every main way KOTOR varies in a part has the power decision 48 asks for.

**Silhouettes from many angles.** Character artists who sculpt likenesses turn the head and compare outlines every 15 to 30 degrees. They do not use five fixed views. The plan's section 3.5 lists "the front, the side, three quarters, from above and from below". The plan's own evidence shows why more angles matter. "Three-quarter views hid the crater at the root that the front close-up showed. Front clay sheets hid the crease that a three-quarter close-up showed on Bastila." A turntable of outlines at every 20 degrees around the vertical axis and a few above and below would catch most of these.

**Shading renders.** What a player sees is not the mesh. It is the shading that the normals make under the game's light. KOTOR's facets are smooth-shaded in the game, so a hard facet edge does not show. Rendering ours and KOTOR's in viewer 2's "In game" light from the same views, and comparing the images, measures what the player sees. This settles open question 1 (faceted or smooth KOTOR) without choosing a subdivision. It also catches the fault found on 2026-11-21: "A crease from a height floor under the eye showed only in viewer 2's light, not in the clay sheets" (guide, section 2).

**Signed deviation maps.** Engineers who compare a made part with its design use a colour map of the signed distance from one surface to the other along the normal. Red means ours is in front, blue means ours is behind. The plan rejects surface gaps as a score, and that is right. But as a picture it is the clearest way to show David where a shape differs. It needs correspondence only for the colours, not for a score.

### 4.5 What I recommend for the measure

Keep cuts as the picture David reads and as the probe for profiles.

Make curvature at two or three scales the main dense reading, for both faults (our bends KOTOR lacks) and structure (KOTOR's bends we lack).

Use landmarks and semilandmarks with Procrustes alignment as the one standard lining-up rule.

Add silhouettes from many angles and shading renders as likeness readings.

Use the signed deviation map as a picture only.

## 5. The slider half of the plan

### 5.1 Rule 1, "Local"

**The plan's words.** "Each slider moves only its own part, and fades to zero outside it. Measured as the share of its movement more than a set distance from its own part."

**The conflict.** Decision 47 says "A few sliders are global, such as face length, and those move every feature." David said on 2026-11-19 at 22:13: "1 & 2 i like in principle, in practise tho if we really need one slider that acts on something else because 'it's natural', i can live with that."

**The measuring problem.** The evidence for rule 1 is "74% to 96% of each rebuilt nose slider's movement lay more than 6 mm from its own point." That measure only fits point handles. A slider such as nose size or bridge length moves a whole part. Its "own point" is not defined.

**What it should say.** Each slider names the part it acts on. Its movement outside that part fades to zero, unless the slider is one of the few named global sliders that decision 47 allows. The share of movement outside the part is measured against the part, not against a point.

### 5.2 Rule 2, "Not opposed"

**The plan's words.** "No two sliders push the same skin in opposite ways. Measured as the cosine between their movements, which must stay small."

**The problem.** "Must stay small" reads as small in both directions. That forbids two named sliders that rightly share skin, such as tip projection and nose length, or wing width and nostril flare. Rule 7 already forbids twins. The real fault in the evidence was not that two sliders shared skin. It was that the solve drove two sliders against each other to large values. The note says "Wing width goes down to -10.7 and Upper wing width to -10.2, which are 10 mm moves" and "A player who moves one slider alone gets the large move without the movement that cancelled it."

**What it should say.** The solve has a penalty on large slider values. Every range end must be safe with all other sliders at default (rule 4 already says this). Pairs with a strongly negative cosine are flagged, and the solve's values for those pairs are checked. Sharing skin is allowed.

### 5.3 A slider-by-reading table

The guide says "Each slider sets one named measure and holds the others." The plan's rule 3 says the slider's "measure answers it". Neither says how this is tested.

A table makes it testable. Each row is a slider. Each column is a reading kind. Each cell is how much that reading moves when the slider moves by one unit on the base head.
- A good slider has one large cell in its own column, and small cells elsewhere. That is "one name, one main effect".
- A column where KOTOR's spread is large but every slider's cell is small names a missing slider. That is "a missing reach means a missing slider" as a number.
- Two rows that look alike are twins.

This table costs one build per slider, which is cheap.

### 5.4 Targets that are not meshes

**The plan's words.** Section 7.1 says "every vertex of the zone is pulled freely onto KOTOR's surface". Section 7.2 says the targets are "one per head" and "the shapes the sliders are fitted to".

**The problem.** This only works where KOTOR's surface is the thing to match.
- KOTOR's eye lives in its paint. Decision 77 says the target is "the eyeball that shows from the front, as the socket's opening shapes it and the lid hides it". The plan itself says in section 3.2 that "Reading those faces as geometry invented the lower lid lining". A free fit of our lids onto KOTOR's eye faces would repeat that mistake.
- KOTOR's nostrils are open holes. The nose rebuild note says of Dorak: "The free fit has the same fault, because there is no KOTOR skin to pull the nostril sill onto: KOTOR's nostrils are open holes." It is still open.

**What it should say.** A target may be a set of KOTOR reading values, such as the eye opening's outline or the lower edge of the nose seen from the front. A target mesh from the free fit is one option, used where KOTOR's surface is the thing to match.

### 5.5 Sharp corners

The nose rebuild note says "Smoothing the slider fields removes folds but costs shape fast: two rounds take the wings from 0.33 to 0.36 mm." The nose slices work found that "A single arc can be pushed in and out, which is all Upper wing width does, but it cannot grow a shoulder".

Smooth bump sliders cannot make a corner. KOTOR's wings have one. The guide also says "Moves that must stay sharp, such as mouth width and Cupid's bow, are a slider kind 'after' ... applied after the smoothing."

The plan needs a slider type that can make a corner or a shoulder at a set place along a curve, applied after the smoothing. It should also say that the fault readings must not punish a corner that KOTOR has.

### 5.6 Paint features are left out

David's main lip complaint is paint.
- 2026-11-22 21:03: "Paint shape i still find ugly, particularly on the top lip. The paint stops before the end ... the curve themselves are just not as sexy in ours than in kotor."
- 2026-11-22 22:01: "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike"
- 2026-11-22 23:05: "carth lower lips omfg the shape of the paint is atrocious ahhaa"
- 2026-11-22, a message sent while an agent was working: "lol they're so bad the lips"

The plan's section 4.8 only tests whether a fault is paint or shape. It does not give paint shapes a measure. The outline of the lip paint, of the brows and of the eye's painted opening are outlines on the surface. They are probes like any other, and they need the same chain: reference, measure, calibration, sliders and David.

### 5.7 Rule 6, "Every end and every pair corner drawn"

This is discussed under costs in section 9.

### 5.8 Does the slider half reproduce every KOTOR head?

With the fixes above, the chain can show whether it does, part by part, by the leftover readings after the solve. Without them, the plan can only show whether presets look undamaged.

## 6. Requirements David stated that the plan misses or gets wrong

**Variety and feel.** See break 4. Decision 48. David on 2026-11-19 at 20:20: "do they feel natural to use (ie: i tweak nose and ears don't suddently move)".

**B1, checking KOTOR's own variety first.** On 2026-11-19 at 10:56, in a message sent while an agent was working, David laid out the plan zone by zone: "1. Check if KOTOR has good enough variety 2. Try and reproduce that 3. Fix what we can't reproduce 4. Think about painting ... 5. Make sure all of that still work either lower-poly or with sliders rahter than weight." Earlier that day at 11:10 he said "Every time i feel like i'm gonna need a visual comparison of all the KOTOR ground truths to validate that 'yes ok it's varied enough'." The plan has no step for B1.

**B5, fewer vertices.** Item 5 of the same message. The roadmap lists B5 as "Not started" with plans for fewer vertices. The plan does not say whether a construction must survive a lower-poly mesh.

**Headgear volume.** On 2026-11-19 at 10:44 David listed his two constraints: "1. Player heads need to fit into the volume that the original does so that head-gear still work and we don't redo colisions 2. I want you to have good tools for judging if our FLAME can reproduce kotor features." Decision 9 says headgear "sets the ends of the slider ranges." The plan's rule 4 takes ranges only "from the fits".

**The neck rim never moves.** Decision 68. The plan's guards do not include it.

**Animation calibration.** Decision 62 says the calibration "must be rerun when the mesh changes". The plan lists animations as a guard but not the rerun.

**Seeing every step against the base.** David on 2026-11-19 at 13:28: "I need to be able to see dude otherwise i can't help. for EVERY step we do i need to be able to compare to base". The plan covers this in section 10.2.

**Sheets with our heads.** David on 2026-11-22 at 21:27: "I need sheets with our heads, not diagrams that are unreadable please". The plan covers this.

**Being told what to look at.** David on 2026-11-23 at 11:00: "what 1.18mm gap? tell me what i should be looking at and what you want from me". The plan covers this with "Short text" in section 6.

**Continuity across features.** David on 2026-11-22 at 16:25: "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose, and i don't see that." Decision 73 makes the forehead and the skull "one measured profile". The plan's split into features and parts risks seams between them. The plan's section 4.7 ("Relations to neighbours") and section 7.3 cover part of this. A profile that runs across features, such as the middle profile from the hairline to the chin, should be a standing reading.

**Shape, not size, for the eye.** David on 2026-11-23 at 00:14: "i don't really care about smaller/larger: i want the same SHAPES". The plan covers this.

**Smoothness as the bar.** David on 2026-11-19 at 15:15: "My starting heads look as smooth. When i edit my slider, they stay smooth. Editing my slider, i can mostly re-create every kotor faces". This is decision 43. The plan's "done" rule is stricter (see section 7).

## 7. Rules in the plan that conflict with roadmap decisions or the guide

**Done on all 57 heads against decision 43.** The plan says "The calibrated measure says fine on all 57 heads, apart from the named broken target heads." Decision 43 says "Sliders can mostly recreate every KOTOR face. Fitting KOTOR's heads exactly is not the goal, because the KOTOR heads are proof that the system is good enough, not faces to replace." David said on 2026-11-19 at 15:15: "I don't really care if we're never able to perfectly algortimically fit to KOTOR with smoothness rn, i'm not here to actually replace NPCs faces". "Fine" is not "exact", but "all 57" is not "mostly". The plan should say "no damage on any head, and likeness fine on most heads, with the misses named".

**The serial gates against decision 72.** Decision 72 says "Clearly better results go straight into viewer 2's default." The plan's links run in order, and a link starts "only when the one before it has passed its gate". The plan never mentions decision 72. The nose rebuild shows the clash. David called it "way way way better" on 2026-11-23 at 14:21. By the root-top kink reading, it had 35 fine heads against live's 43. Under decision 72's rule ("no head gets worse on any measure") it could not be folded in. Under the plan, it is unclear. The plan should say how a result that is better overall but worse in one part is treated.

**The guide's prototype gate and Fable judges are gone.** The guide's checklist says "Prototype ... You are done when two blind judges, with the rows swapped, find a clear win on both pmhc04 and Bastila." The memory note on head work rules says "two rounds then David, sub-agents only as judges (two Fable, tiny context, score and propose fixes)". David said on 2026-11-21 at 17:16: "let the conversations run a couple fable sub-agent judges who will judge and propose fixes. Always keep the judge context very very very low". The word "Fable" does not appear in the plan. The plan never says whether judges stay, go, or are replaced by David's calibration. It should say. My suggestion is that judges stay for prototypes, scoring one picture at a time against KOTOR (guide section 7), and that calibration replaces them only for pass marks.

**No loop limit.** The guide says "run 2 to 3 loops of fixes at most, and stop for David." The memory note says "Two iterations per feature are enough". The plan's own failure 5 is "David counted '10 loops on noses'". The plan has no loop limit. It should keep the guide's limit.

**Decision 49 and size.** Decision 49 says shapes are "compared after position and size are removed." Section 3.3 makes size a choice per feature. David's words support the change for the nostrils ("the 'height' of the nostril, not in position but in actual size", 2026-11-21 23:04). The plan should say that it changes decision 49, so the next conversation does not see two rules.

**Zone against decision 10.** Covered in section 3.

**Rule 1 against decision 47.** Covered in section 5.1.

**Python against decision 53.** Section 11.2 says "Heavy readings move to Rust when they are slow". Decision 53 says "Such work is written in Rust", and names "measures run over many heads" among the heavy work. The shared tools in section 11.2 are Python (`zone*.py`). The plan should say these are ported to Rust, not ported "when they are slow".

**Decision 3 is not retired.** Decision 3 still says "A head passes when its face is within 0.5 mm of the KOTOR head, no zone is worse than 0.75 mm". That is a millimetre pass mark that decision 49 replaced in practice. The plan should retire it formally, or an agent reading the roadmap will use it.

## 8. Failures from the last week that the plan would still not prevent

**The wings' missing shoulders.** See break 2. The nose would go through all ten links and still have one arc where KOTOR has a corner, unless structure becomes a core reading.

**A bland nose that scores zero kinks.** See break 1.

**The eyelid's standing plates.** The lid closing note says "The fold check counts creases, not plates that stand apart without crossing, so it cannot see fanning plates." The plan says the guard "also looks for skin that stands apart", but gives no reading. A reading that would catch them is the distance from each lid vertex to the nearest skin behind it, along the view direction, compared with KOTOR's lid. The curvature map of section 4.4 would also show a plate's edge as a sharp ridge.

**Inconvenient heads left out.** The plan says broken target heads are "kept in the pictures, and left out of the pass counts". It names mod_tcs_bastila among them. The nose rebuild note says mod_tcs_bastila was one of live's three broken root tops, and "nobody knew whether that was our fault or its mesh's". Leaving it out because it is broken is circular. David also pushed back hard when an agent moved away from a head he cares about. On 2026-11-23 at 12:39 and 12:40 he wrote: "idk why you're randomly showing me kenobi, show me bastilla" and "she isn't the wrong head to judge, she had the fucking dimples her nose was atrocious she's the one i wanted to fix since the begining". The rule should be that a head is left out only after a reference picture shows its mesh is at fault, and David agrees.

**Soft dips.** David rated Commoner A female, Bastila and pfha02 "a bit off", and every reading scored them near zero. David said on 2026-11-23 at 15:41 that this "might be fine tbf". But Bastila's "lil crease" (2026-11-23 14:44) is likely the same thing. The nose rebuild note says "Bastila ranks 44th to 50th in every version, so her 'lil crease' may be below what the kinks read." Bastila is the head David wants fixed most. A coarse-scale curvature reading would read it.

**Stale viewers and many ports.** On 2026-11-21 at 22:22 David wrote: "so wait i'm fucking confused on the viewer i have 549054 toggle for eyes, curve prototype, what's our current version? and is the viewer up to date?" On 2026-11-22 at 14:50 he wrote "is it just because the viewer is stale?" and "where did the sliders go tho ? i don't see nose anymore in the viewerV2 for example". The nose rebuild is served on port 8801, apart from live on 8765. The plan says "the viewer URL is given every time", which helps. It does not say how a candidate version is named and served, or how David knows which version a picture shows. The vocabulary's "version" word, with a name on every picture, would help.

**Calling a zone fixed from the wrong angle.** The plan covers this with section 3.5 and the memory note "measure-before-fixed". A turntable of silhouettes and a whole-face curvature map would make it harder to miss.

## 9. Rules that cost too much, and cheaper versions

**Rule 6, every end and pair corner on 58 heads.** The plan says "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets, open and closed where the eyes are near. Read with the measure and drawn as close-ups." The nose has 20 sliders. That makes 190 pairs and 760 pair corners. On 58 heads that is 44,080 builds. Open and closed in the plan's five default views, that is about 440,000 pictures. Nobody can look at that.

The cheaper version builds every corner and reads it with the fault readings, which a computer can do. It then draws close-ups only of the ten worst corners by those readings, plus pmhc04 and Bastila, which the guide says must always be solved together. Pair corners on the 57 presets add little over the base head, because a player starts from one of eight starting heads (decision 39). So corners can be built on the base head and the eight starting heads, not all 57.

**Calibration pages.** The plan asks for "One rating per feature and per kind of fault" and to "Repeat after big changes". Many features times many fault kinds is a lot of David's time. The cheaper version is one page per feature with two questions per head, the fault question and the likeness question, reused until the construction changes. David rated 25 heads on the second page of 2026-11-23 quickly, once the text was short.

**A reviewer agent for every feature sheet.** Link 1's gate is "Another agent reviews it against this proposal". That costs a whole conversation per feature. A checklist at the top of the feature's note, ticked by the conversation and skimmed by David, costs almost nothing. A reviewer is worth it only when the reference choices change, such as a new mask or a new subdivision rule.

**Showing every changed head.** Section 10.2 says "Every head that changed is shown, at a size where faults are visible." With five views that is up to 285 close-ups per step. The cheaper version shows the ten worst by the readings, the named heads David cares about (Bastila, pmhc04, pmha04, Kreia), and a contact sheet of the rest at small size, so David can ask for any head.

**The ten serial gates.** Running every link in order for every feature is slow. Some links can run together. The reference check (link 2) and the ceiling test (link 5) do not depend on calibration. Calibration can use the existing live version. The plan should say which links may overlap.

## 10. Claims in the plan that are false or go too far

I checked these numbers against the notes, and they match.
- The root tops were 41 fine in the free fits, 37 in the cleaned targets and 35 with the sliders.
- The stage table matches: Live 43, 11 and 3. Free fits 41, 13 and 3. Cleaned targets 37, 7 and 13. Sliders as served 35, 18 and 4.
- The rank correlations of 0.70 and 0.51 match.
- Check 3 passed for 44 of 45 game heads on the root top's shape, and for 33 of 45 on the brow part's shape.
- 74% to 96% of each slider's movement lay more than 6 mm from its point.
- Wing depth against Wing base height had a cosine of -0.86.
- Wing width went down to -10.7.
- Taking the root from the free fit moved the brows by up to 3.86 mm on 20 heads.
- Subdivision changed the sharpest brow folds by 22 to 40 degrees at the 95th percentile.
- The lid was judged on 4 to 6 heads in 360-pixel tiles (lid closing note).
- The base slice failed check 1 when moved by 0.5 mm (nose slices note).
- The plan's claim that the whole-zone depth score ranked old_a_m among the best heads is supported by a transcript of 2026-11-23, where the rebuilt version had old_a_m at depth rank 51.

These claims go further than the evidence.

**"Its measure for the root's top is calibrated, its free fit is proven" (section 11.1).** This is given as a reason the nose is "the closest to done". The calibration covers one part of the nose out of about eight (root, upper bridge, middle bridge, lower bridge, tip, below tip, wings, base). The wings, the tip, the base and Dorak's nostril sill have no calibrated reading. The nose slices note says the base slice and the wings slice "are not proven". So the nose is the furthest along, but it is not close to done by the plan's own rules.

**"After three days of work on the head, David does not call any feature 'really really good'" (section 1).** In the same section the plan quotes "the eye curve ('some are really really good')". Both are David's words. On 2026-11-21 at 17:28 he wrote "ok so some are really really good. mods are a tad broken. the exile, mod_hp_* suck". The plan should say which heads he meant, because those are evidence that the eye curve method works on some heads.

**"A review of David's own messages in 47 head conversations" (sources).** The review missed messages David sent while agents were working, including the "one control against three" message, which was typed normally but in the HQ conversation. The plan quotes the slicing message, which was sent mid-turn, so the plan's author saw some mid-turn messages through the conversation itself. A full extraction of mid-turn messages should be part of any future review.

**"The features that came closest to 'really good' shared four habits", including "Each verdict came from David looking at pictures" (section 1).** That is true. But the nose rebuild, one of the four examples, was worse than live on the plan's only calibrated reading. That does not make the claim false. It shows that David's overall verdict and the calibrated reading can disagree, and the plan should say which one wins.

## 11. Smaller points found while reading

**Live's root was already close.** The nose rebuild note says "Live's root already matches KOTOR's: a median of 0.42 mm on cuts through it ... and no head over 1 mm". Yet David found it broken on pmha04 and old_a_m. This is more evidence that millimetre distances on cuts do not predict what David sees, and that structure and damage readings are needed.

**The free-fit root was far worse.** The note says the free-fit root, served as `?nose=fitroot`, had 11 fine, 17 a bit off and 29 broken root tops. The free fits themselves had 41 fine. The difference is the steps between them. The plan's stage table is the right tool for this, and the plan is right to require it.

**Place was weak in check 3.** In the nose part, check 3 on place passed for only 33 of 45 heads. Place readings in millimetres may need a landmark-based version to be useful.

**The camera angle of the closed lid.** On 2026-11-22 at 16:45 David asked that "noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure". The plan lists this under states (3.4) but does not give it a reading kind. It is a simple reading: the angle at which the closed lid's edge projects to the shortest line.

**The lid's shape from the top.** On 2026-11-22 at 21:48 David wrote: "looking at only the eyelid, from the top, the outline shape is still ABSOLUTELY MADDENINGLY DISGUSTINGLY NOT kotor's." A mid-turn message the same day said: "on bastilla the problem is ABSOLUTELY obvious when looked from the top ... It's just that our eyelid absolutely does not have the right shape. it looks like it does from the front but that's it". The plan includes views from above, which is right. It is a strong example of why one view is never enough.

**Overlap as David's test of what matters.** On 2026-11-22 at 14:59 David asked to be shown overlaps so he could say "yes this is an overlap worth chasing" or "no i don't think it changes the shape of the head". That is a calibration of which differences matter, done by eye. It supports the likeness calibration in break 1.

**The 2026-11-19 starting point.** On 2026-11-19 at 20:31 David wrote: "they gave me mm differences but we never proved we were measuring the right things. Hence why i proposed at some point 'outlines'." And on 2026-11-19 at 18:20: "to me the front outline of the opening of the eye sockets should match between ours and hteirs, and that should be easy to test". David has asked for shape comparisons from the start.

**Matching the shape of the eye.** On 2026-11-21 at 13:23 David confirmed an agent's words: "So matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped. => that's exactly what i want". That is a good one-line definition of the eye opening's target. It belongs in the eye's feature sheet.

**Nostrils need outlines from below.** On 2026-11-21 at 23:04 David wrote: "We probably need outlines from top & bottom aswell i think, with the shape of the hole of the nostrils included i think. (not that we care about the holes themselves, but it helps distinguish between end of the tip and exterior." The plan's default views cover this.

**Dorak from the top.** On 2026-11-23 at 14:21 David wrote: "On dorak, it's not entirely 'too chunky' is that the end of his nostril as seen from the top go back up higher than the part in between the nostrils." Dorak's fault is still open, because KOTOR has no skin there. It needs a target that is a reading (section 5.4).

**The crease from eye to eye.** On 2026-11-23 at 14:38 David wrote: "in all character i can tell there's a curve that wants to split our nose from eye to eye. on bastilla it shows really really bad but it's on everybody i reckon". That crease came from fading new sliders out at the root, a seam between a part that moved and a part held still. The plan's section 7.3 covers seams for targets. Seams between slider fields need the same rule.

**David's reaction to the measures-first order.** On 2026-11-23 at 15:07 David wrote: "imo that should just tell us we're missing sliders. But no we need good zone measures first, otherwise we will never be able to create good sliders". The plan's order follows this. My breaks do not change the order. They change what the measure contains and how it reaches the sliders.

**The solver count.** On 2026-11-19 at 20:31 David wrote: "let's not add a 'one slider at a time' if we have an algorithm that solves 300 sliders in 0.5 sec that's great: it proves it's doable." So the number of sliders is not limited by the solve. It is limited by what a player can understand, and David set about 20 for the nose.

**Agents explaining too much.** On 2026-11-23 at 15:36 David wrote: "dude please send a sonnet sub-agent to build me an artifact on the 'what i need from you' and don't be too verbose there, i don't get wha you're asking me". The plan's "Short text" rule comes from this and is right.

**One feature at a time.** On 2026-11-22 at 15:21 David wrote: "i CANNOT give feedback on 2 features at the same time". A mid-turn message on 2026-11-22 at 21:19 said: "dude you're mismatching conversations again. ONE FEATURE AT A TIME WE SAID." The plan covers this in section 10.2 and 11.1.

**Nothing is committed.** The plan says the shared tools "live in the `nose-lower` worktree and are not committed yet". The nose rebuild note says the served version's data "lived in the scratch folder of the conversation that made it ... That folder may be gone." If the system's tools and data can disappear, the system cannot be the template. Committing them should be the first step.

## 12. David's mid-turn messages that a plain extraction misses

When David types while an agent is working, his message is stored inside a tool result. I found 131 such messages in the last six days. These are the ones about heads and the way the work is run. Times are UTC where the transcript stored them.

- 2026-11-17 18:52, session 530a0352: "is it because we don't have depth data either ?"
- 2026-11-17 18:59, session 530a0352: "like they're not looking at us"
- 2026-11-17 19:20, session 530a0352: "and it's not a circle" and "i think part of the reason is that you've drawn it as a pink circle"
- 2026-11-17 19:26, session 530a0352: "it should be concave against the convex end of the white part of the eye"
- 2026-11-17 21:19, session 3e6da153: "show them to me so i can assertain likeness please"
- 2026-11-18 20:18, session f219be06: "i mean, if we manage to recreate the look of kotor with our new FLAME head, we could also replace every NPC besides alien, could we not? ... And yeah at some point we will probably have to start building side by side tests. But when we come to that (and only when we come to that) the side by sides need to be in-engine, otherwise they're worthless"
- 2026-11-19 10:56, session 10035d93: the message that set out parts A and B of the roadmap. "Our goal is to have a customisation system that's varried enough to be interesting but that fits the KOTOR look and feel ... B/ zone by zone: 1. Check if KOTOR has good enough variety 2. Try and reproduce that 3. Fix what we can't reproduce 4. Think about painting ... 5. Make sure all of that still work either lower-poly or with sliders rahter than weight. ... Everything else (so most of what we've been doing rn) is tooling around our goal". It also said: "let's take the mouth for example. You say it's 'the best zone'. But if all mouths are absolutely identical to one another, that's not worth much."
- 2026-11-19 12:27, session 10035d93: "i don't really need a 'backlog' but i really need us and other agents to understand the plan"
- 2026-11-22 14:50, session 27038a75: "is it just because the viewer is stale?"
- 2026-11-22 20:23, session 4706ac25: "fyi i have NO CLUE what i'm looking at in those two women_21 & women_40."
- 2026-11-22 21:19, session 4706ac25: "dude you're mismatching conversations again. ONE FEATURE AT A TIME WE SAID. So brow and nose, if 2 are refused and there's still a crease, why show and make me pick between 2 options ?"
- 2026-11-22 22:37, session 4706ac25: "lol they're so bad the lips"
- Session 4706ac25, time not stored: "on bastilla the problem is ABSOLUTELY obvious when looked from the top ... It's just that our eyelid absolutely does not have the right shape. it looks like it does from the front but that's it"
- 2026-11-23 12:45, session 4706ac25: "and documented ofc"
- 2026-11-23 15:11, sessions c59ede31 and 25f13f40: "imo if you have problem finding seeing the fault, you should: Slice the head vertically (top to bottom), look at the slices from the side, with the profile of the nose going all the way up to the brow. Then take multiple slices at regular interval until you're at the corner of the inner eyes. That should give you good curve measures to follow, no ?"
- 2026-11-23 15:41, sessions c59ede31 and 25f13f40: "Three heads you called 'a bit off' score near zero, so the measure is missing something there => that might be fine tbf."
- Sessions c59ede31 and 25f13f40, time not stored: "how come i'm able to COMPLETELY destroy our nose by putting a few sliders to the end of their range? Are we sure our sliders are not too linked to one another ?"

The 2026-11-19 10:56 message matters most for this review. It is the origin of the roadmap's parts A and B, and it names B1 (KOTOR's variety) and B5 (lower poly), which the plan leaves out.

## 13. What the plan should say, in short

1. Split calibration into a fault calibration and a likeness calibration. Make "done" need no damage on any head and good likeness on most heads.
2. Make structure (the corners and shoulders KOTOR has, and whether ours has them) a core reading of every cut and outline.
3. Make the solve minimise the calibrated readings with a penalty on slider values. Design sliders as named movements of named parts. Find missing sliders from the leftovers that repeat across heads. Test sliders with a slider-by-reading table.
4. Add a "David plays" link for feel, a variety sheet, and a B1 check of KOTOR's own variety.
5. Adopt the vocabulary of section 3.2, including "overlap", "structure", "probe", "likeness reading" and "fault reading". Keep "zone" for the roadmap's eight zones. Never call a solve a "fit".
6. Add curvature maps at two or three scales, Procrustes lining up with semilandmarks, silhouettes from many angles and shading renders to the probes. Keep cuts as the picture David reads.
7. Allow targets that are reading values, for the eye and the nostrils.
8. Add a slider type that can make a corner.
9. Bring paint shapes, such as the lip paint, into the same chain.
10. Reconcile with decisions 43, 47, 49, 53 and 72, keep the guide's loop limit and judges for prototypes, and retire decision 3.
11. Replace rule 6's full picture set with readings on every corner and pictures of the worst.
12. Commit the shared tools and their data before the nose goes through the chain.

## 14. Files read

- `/Users/david/perso/kjk/.claude/worktrees/measure-system/docs/research/2026-11-23-head-measure-system-proposal.md`
- `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`
- `/Users/david/perso/kjk/docs/research/2026-11-21-head-measures-and-sliders-guide.md`
- `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`
- `/Users/david/perso/kjk/.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`
- The nose slices note, `kjk-nose-slices-2026-11-23.md`, in the worktrees' `docs/research/head-notes/` folders.
- `/Users/david/perso/kjk/.claude/worktrees/lid-closing/docs/research/head-notes/kjk-lid-closing-2026-11-22.md`
- `/Users/david/perso/kjk/docs/research/head-notes/kjk-nose-round2-handoff-2026-11-19.md`
- The memory notes `measure-features-not-millimetres.md`, `paint-subagent-rules.md`, `measure-before-fixed.md`, `everything-through-sliders.md` and `kotor-first-then-ranges.md` in `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/`.
- Every kjk transcript under `/Users/david/.claude/projects/` changed in the last six days, for David's typed messages and his mid-turn messages. The most important sessions were 4706ac25 (the Face 3D Features HQ), c59ede31 and 25f13f40 (the nose zone measure and this plan), 6d717032 (the nose rebuild), fa94c09e (the eyes HQ), 52003e36 (the jaw, skull, nose and lips HQ), 323ce000 (the shape lead of 2026-11-19), 78e955ef (the eye sliders of 2026-11-20) and 10035d93 (the KOTOR heads work of 2026-11-19).
