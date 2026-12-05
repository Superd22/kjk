# Review of version 2 of the head measure system proposal (Fable, review 3 of version 2)

Written on 2026-11-23 by a Fable review agent, for David. This review is read-only. Nothing in the repository was changed except this file.

The plan under review is `docs/research/2026-11-23-head-measure-system-proposal-v2.md` in the `measure-system` worktree. I call it "version 2" below. Version 1 is `docs/research/2026-11-23-head-measure-system-proposal.md`. The six reviews of version 1 are in `docs/research/measure-system-reviews/review-1-fable-3d-measures.md` to `review-6-fable-identical.md`.

Times in this review are UTC, which is how the transcripts store them and how version 2 cites them. David's clock is one hour later. A quote with a time is the time the message was sent.

## What I read, and how

I read version 2 whole, all 1,045 lines. I read version 1 whole. I read review 1 and review 2 whole, review 3 up to its vocabulary section and its two closing sections, and the sections of reviews 4, 5 and 6 that hold findings (the slider half, the requirements David stated, the conflicts, the failures, the costs and the false claims), so that I could check whether version 2 answered each finding.

I read the roadmap's "For agents" section, its parts A to D, its "Now and next" board and its decisions in all three copies David named. The `head-paint` and `eye-opening` copies carry decisions 1 to 77. The `nose-lower` copy carries decisions 1 to 75 and then 78 and 79, with no 76 or 77. The `eye-opening` note refers to a third "decision 78" about the ten eye handles. So the three copies disagree in exactly the way version 2's section 14 says.

I read the measures guide whole. I read the memory notes `nose-owned-by-david`, `measure-before-fixed`, `paint-subagent-rules`, `kotor-first-then-ranges` and the one-line index of all the others. I read the nose handoff's "Rules that cost us time", and I checked version 2's numbers against the nose rebuild note, the nose slices note, the brow slices note, the eye opening note and the lid closing note by searching for each figure.

I pulled David's own typed messages from the 799 kjk transcript files changed in the last six days with a script. The script kept lines of type `user` whose content is text, dropped tool results, system reminders, task notifications, the "Read the brief" launch lines and the briefs one session sent to another, and converted the times to UTC. That left 190 messages from 2026-11-17, 309 from the 18th, 182 from the 19th, 186 from the 20th, 95 from the 21st, 95 from the 22nd and 79 from the 23rd. I read every message from the 19th to the 23rd and searched the 17th and 18th for shape, measure, outline, proportion, overlap, slider and millimetre. A second pass pulled the 227 messages David sent while an agent was working, which are wrapped in tool results as "The user sent a new message while you were working". I also read the assistant text around his slider questions of 2026-11-19 between 20:20 and 20:39, because version 2 and decision 48 rest on that exchange.

I did not trust version 2's summary of the conversations, and I did not trust the six reviews' summaries either. Where I agree with a review, I say so and I give my own evidence.

## 1. The main question

The question is whether, if we follow version 2, we would finally have a system that leads to us being able to create good sliders.

**My answer is no, not yet. Version 2 is much closer than version 1, and most of what is missing is small and nameable.** I would say yes after the eight changes listed at the end of this section. I would not say yes to version 2 as written, for the reasons below. Each reason is a place where the chain from reading to target to slider can still fail silently.

### 1.1 The chain has no absolute likeness verdict, so "fine on likeness" is never defined

Version 2's only rating question for likeness is a comparison. Section 8.1 says: "KOTOR's head in the middle and two versions of ours on either side, in shuffled order. 'Which is closer to KOTOR's shape? Left, Right, or I can't tell.'" It then says: "The pass mark for likeness is the gap at which 'I can't tell' starts to win."

That gap is the smallest difference David can see between two of our versions. It is not a mark for "this is KOTOR's nose". If live and the candidate are both far from KOTOR, David will pick one and the reading will agree with him, and the system learns nothing about whether either is close enough.

Yet section 6.10 says: "A head is fine on a feature when every kept reading of every part is under its fine mark." Section 13.1 says: "Most heads read fine on the likeness readings. David sets the share." Section 12.2's guard fails when "a head that was fine becomes a bit off". Every one of these needs a fine mark on the likeness readings, and no step of version 2 produces one. The two-question round produces fine, a bit off and broken for the fault readings only, and a preference for the likeness readings only.

Review 2 proposed the absolute question, "Same / Close / Different", with deliberately mismatched pairs (KOTOR's Bastila next to our Kreia) so that the scale has an anchor at "different". Version 2 took review 1's forced choice and dropped review 2's absolute question and its mismatched pairs. The forced choice is the right tool for "is the new version better". It is the wrong tool for "is it KOTOR's", and the whole chain's bar for done rests on the second.

What version 2 should say instead. The "Closer?" question stays, because it is cheap and it answers "did we improve". A third question is added to the first round only, on about 20 heads: "Is this KOTOR's nose? Same, Close, Different", with about five pairs where our head belongs to another KOTOR head, so that David's "Different" has a known meaning. The likeness fine mark is set where "Same" turns into "Close". The share of heads that must read "Same" for done is then David's number, as section 13.1 already says.

### 1.2 The bend matcher's "real bend" rule would discard the features David wants most, and may keep the facets it means to drop

Section 2.3 says a bend is "real when it falls in the same place on many KOTOR heads, and faceting when it wanders". Section 6.1 step 3 says: "Keep KOTOR's bends that are real, which means they fall in the same place across many KOTOR heads."

This rule decides realness by how many heads share a bend. That is the wrong test, for two reasons.

First, it throws away the bends that make a head itself. David said on 2026-11-21 at 22:30: "i get why we need a kink for male C3 and OLD_W_M but on those first 2 it registers as a bug." Male C3's kink is a feature of male C3. By version 2's rule it is faceting, because it does not fall in the same place on many heads. The wing shoulder is on 10 game heads by the nose slices note, and that note itself calls it a real feature ("the wing steps out to the cheek in a shoulder, as on Jolee"). Version 2 cites those 10 heads in section 9.1 as a mesh limit worth reporting, while its section 6.1 rule would not count the shoulder as a bend to match on them. "Many" is never given a number. A reading whose core rule has an undefined threshold is not a proven reading.

Second, the rule may not drop facets at all. The nose slices note says, at line 383, "A break is called real if it falls in the same place across many heads, and faceting if it wanders." That sentence states the test. It does not report a measurement showing that KOTOR's facet corners wander. If KOTOR's game heads share one mesh layout, which is likely for the player heads and which nobody has checked in these notes, then facet corners fall in the same place on many heads, and the rule keeps them as real. The memory note `check-claims-on-kotor-meshes` says a structural claim is checked on the 57 meshes before it is built on. This claim was not.

What version 2 should say instead. Realness is decided per head and per bend, not by a vote across heads. A bend of KOTOR's is real on a head when it survives the renderer's own smoothing, which section 5.3 already names as the reference for shading. In practice that means the bend still shows in the smooth-shaded normals of KOTOR's own triangles, or that it is sharper than the median facet turn of that head's mesh by a stated margin. A bend that many heads share is a shared feature, and that is a fact about variety (section 5.7), not about realness. Before any of this is built, one step 0 measures whether KOTOR's facet corners do wander across heads, on the 45 game heads.

### 1.3 The readings that would read David's named faults are deferred, so his most-wanted head is still unmeasured

Version 2 splits the likeness readings into 6.1 (bends on slices and outlines), 6.2 (shading), 6.3 (surface type and feature lines), 6.4 (outlines and overlap) and 6.5 (proportions). Section 6.3 says: "These two readings are new, and are built and proven only after 6.1 and 6.2."

Section 6.3 is the reading that reads "cup", "crater", "dimple", "sunkhole", "alcove", "mostly convex and smooth" and the soft dips. Version 2 says so itself: "The coarse scale reads the soft dips that every reading missed on Bastila, Commoner A female and pfha02." Bastila is the head David most wants right. He said on 2026-11-23 at 12:40: "she isn't the wrong head to judge, she had the fucking dimples her nose was atrocious she's the one i wanted to fix since the begining." He said at 14:38: "on bastilla it shows really really bad but it's on everybody i reckon." Section 8.4 says her root "is not called fine until he settles it". But the reading that would read her band is third in line.

The bend matcher of 6.1 reads peaks of curvature over 0.75 mm. A soft band across the root has no such peak. The shading reading of 6.2 would see the band as a dark stripe, and version 2 says so, so 6.2 is the reading that stands between Bastila and nothing. That makes 6.2 the most important reading in the plan for the faults David has actually named this week, and version 2 ranks it second and gives it one day. I agree with its priority between 6.1 and 6.3, but 6.3's coarse scale is the cheapest of the three to build (it is a smoothed curvature sign on the mesh, which the relief code already half does) and it should not wait for 6.2's proof.

### 1.4 The design loop finds sliders in millimetre space and lets agents name them

Section 10.4 step 4 says: "Stack the 57 residuals of one part, mirrored, and find the single movement that explains most of them across many heads. Principal components find it." Step 1 says the coverage check tests whether "the planned sliders of the map can explain most of that variation, for example 90%."

Both are variance in vertex positions. That is the millimetre average, back under the name "residual". A component that explains 90% of vertex variance in a part can still miss the one bend KOTOR has and we lack, because a bend is a small-area, high-curvature feature and a principal component favours broad, low-curvature movements. That is exactly what happened to the wing shoulder in the nose slices note, where "Wing shoulder" helped "as a plain push of the wing's side, which is size, not shape". So the loop can run its budget of 20 sliders on broad pushes and never make a corner. The gate in step 6 is right, because it counts heads that cross a rated pass mark. But a loop that proposes candidates in the wrong space will burn the budget before it reaches the gate.

Step 5 says: "A person names it in plain words. If nobody can name it, it is probably two things." The person is an agent. Nose round 1's "Shape 2" was named by an agent too, and the agent found a name for it. David found at 22:10 on 2026-11-19 that "shape 2 is hard to describe". Test 1 of section 11, "one name, one main effect", catches this only if the slider's row in the slider map names one reading, and section 10.3's map is written before the loop, so a component found by the loop has no row until someone writes one. The loop and the map are two methods that version 2 does not join.

What version 2 should say instead. The residual is read in the reading space, not the vertex space. For each part, the solve's leftover is the list of missing bends, misplaced bends, wrong surface types and wrong proportions, per head. A candidate slider is proposed where the same leftover reading repeats across many heads. Its row in the slider map is written first, naming the one reading it sets, and only then is its field designed, as a bounded field that moves that reading. Vertex-space components may be used to draw a first guess of the field's shape, never to decide what the slider is. The agent's name for the slider is checked by David in the "David plays" step, one line per slider, which section 13.1 already asks for.

### 1.5 The construction ceiling is meaningless for a field construction, which is what the nose is

Section 9.3 says: "If the construction ceiling is far below the mesh ceiling, the construction lacks control points. The fix is in the construction, and adding sliders will not help."

That is true for a curve construction such as the eye opening, where the handles are the construction and a slider is a handle. It is false for a field construction such as the nose, where the construction is the set of fields and adding a field is exactly how the construction grows. For the nose, "every control of the construction solved freely" is the same thing as "every slider solved with no ranges and no holds", so the construction ceiling and the unbounded slider solve of section 10.6 step 1 are one number. The gap between them is zero by definition, and the three-way comparison of section 9.3 collapses to two.

This matters because version 2 uses the construction ceiling as "the number behind every confidence statement". For the nose, the only confidence the number carries is about ranges and holds. The question David asked at 15:44, "are we confident the slider rebuild will be better than the :8801 ?", is about whether a new set of fields reaches more than the old set, and that is answered by running the design loop's coverage check and the mesh ceiling, not by a construction ceiling.

What version 2 should say instead. For a curve or piece construction, the construction ceiling is as written. For a field construction, the ceiling is the unbounded solve of the current fields, and the question "is the construction the limit" becomes "does the slider map have a row with no field, or a field that cannot make a corner", which section 10.5 already answers. Section 9.3 should say which kind each feature is. The nose is a field construction with one curve inside it, the wing outline.

### 1.6 Version 2 asks David to copy faces, which he refused and decision 48 forbids

Section 13.1 says: "David moves the feature's sliders in viewer 2 from two or three starting heads, with a short list of things to try, such as 'make Bastila's nose from the base head' and 'push each slider to its ends'."

On 2026-11-19 at 20:26 David wrote: "i'm very very bad at copying so that's why i wanted agents to be the ones to try and 'solve' to 'prove': 'if you had any talent, yes it would be doable with those sliders value' and so that proves the 'powerful' and the 'fun' i can judge on my own." The HQ answered at 20:27: "Agreed. Agents prove 'powerful', and you judge 'fun'. I'll drop the idea of you copying faces." Decision 48 records it: "First, power: agents prove that the sliders can make each KOTOR feature, with a full optimiser. The user does not copy faces by hand."

"Make Bastila's nose from the base head" is copying a face by hand. The feel test is David moving sliders and saying what each does, which is what he did at 22:10 on 2026-11-19 and at 12:10 on 2026-11-20. It is not David reproducing a KOTOR head. Section 14 does not list this conflict with decision 48.

### 1.7 The guard has no fixed baseline, so a head can be worsened in steps that each stay inside the band

Section 12.2 says: "The guard proposed here fails only when a rated reading crosses a pass mark for the worse ... A reading that moves inside its band is not a regression."

The guard compares a change with what came before it. If each of five changes moves a head a fifth of the way across its band, none crosses a mark, and the sixth crosses it while being blamed for all five. Decision 72's 2% tolerance had the same ratchet, and the Face 3D HQ's summary that version 2 quotes complained about the grid, not the ratchet. The fix is one sentence. The guard compares every candidate with the last version David accepted for that feature, not with the previous candidate.

### 1.8 The tooling in front of the nose is not costed, and David wants to finish

Section 15.4 lists nine tools to build: the bend matcher port, the normal readback, surface types and feature lines, outline overlap and turntable silhouettes, the plate-distance reading, the residual analysis and slider map table, the cancelling ratio and same-effect test, the two-question page generator, and the one command of section 15.1. It also asks that the Python readings be ported to Rust before they become shared tools (section 14, decision 53) and that the uncommitted tools and data be committed first. Only three of these have a cost in the text: the normal readback at "about one day", the construction ceiling at "minutes per feature" and the design loop at "about an hour per new slider".

Section 15.3 then says the nose's next step is "Rate a likeness reading and a fault reading for every part, on live first", which needs the bend matcher, the page generator with repeats and random draws, and probably the shading reading. So before the nose moves, somewhere between one and two weeks of agent work sit in the way, and nobody has said so. David said at 12:48 on 2026-11-23: "i keep having 10 loops on noses. I'd really want to just finish up." At 15:48 he said: "its been 3 days and we still don't have one feature that i'd call 'really really good', soo i'm scared."

Version 2 should give a total, and it should name a minimum path for the nose that uses what exists today. Section 11 of this review proposes one.

### 1.9 What would make my answer yes

1. Add the absolute likeness question with mismatched anchors to the first round, so that a likeness fine mark exists (1.1).
2. Define a real bend per head, by survival under the renderer's smoothing, and run a step 0 on whether facets wander (1.2).
3. Build the coarse surface type reading with 6.2, not after it, because it reads the faults David named (1.3).
4. Make the design loop propose sliders from leftover readings, with the slider map row written before the field (1.4).
5. Say that the construction ceiling applies to curve and piece constructions, and what replaces it for fields (1.5).
6. Replace "make Bastila's nose" with the feel test David actually gave (1.6).
7. Give the guard a fixed baseline (1.7).
8. Cost the tooling and name a minimum path for the nose (1.8).

With those eight, the chain reads the right thing, proves it against David in both senses, builds sliders from what the readings say is missing, and tests them the way David uses them. That would be a system that leads to good sliders. Everything below is in support of that answer or is smaller.

## 2. The vocabulary

David asked for "good vocabulary on what is a measure/overlap/wtv". Version 2's section 2 is a real improvement on version 1. It has one meaning for zone, slice, outline, overlay, overlap, reference, target, preset, solve, stand-in, construction, field, support, fade, hold and guard, and it says which old word each replaces. I checked every term of section 2 against every later use in the document. The following words are still used in two senses, or are used without being defined.

### 2.1 Words used in two senses

**Reading.** Section 2.5 says: "Reading. A named formula that turns one part of any head into one number." Two lines later: "Likeness reading. A reading that compares our head with its own KOTOR head." A formula that takes two heads is not a formula on one head. Section 6.2 then gives a reading that returns "the median angle between our normal and KOTOR's, and the share of pixels above a set angle", which is two numbers and a picture. The definition should say that a reading takes one head and, for a likeness reading, its reference, and returns one number. Where 6.2 returns two, those are two readings.

**Kink.** Section 2.5 says: "Kink. An extra bend: a bend of our line sharper than any bend of the same sign in KOTOR's line within 2 mm." Section 6.1 says: "Extra bends. Bends of ours with no KOTOR bend of the same sign nearby. These are kinks." These differ. Under the first, a bend of ours that is sharper than a weaker KOTOR bend nearby is a kink. Under the second, it is not, because KOTOR has a bend nearby. The code in `zone_cutscore.py`, as review 1 read it, implements the first. Section 6.1 should match it.

**Fault reading's answers.** Section 2.5 says: "A fault reading can only say 'clean' or 'not clean'." Section 8.1's Clean? question has three answers, "Broken, A bit off, Fine", and section 6.10 gives fault readings a fine mark and a broken mark. So fault readings say three things, not two. One of the two passages should change. I would keep the three levels, because David used them, and say that a fault reading says fine, a bit off or broken.

**Fine, a bit off, broken.** These words serve as David's answers to the Clean? question, as the three bands of a fault reading, and in section 6.10 as the verdict of every reading including likeness. The likeness readings have no such bands under section 8.1, as said in 1.1. Either the likeness readings get bands from an absolute question, or section 6.10 is rewritten so that fine, a bit off and broken apply to fault readings and same, close and different apply to likeness readings.

**Residual and residual gap.** Section 2.4 defines "Residual gap" as "The mean two-way distance between two lines or surfaces after the line-up rule, in millimetres." Section 2.7 defines "Residual" as "After a solve, the difference between the target and the stand-in, part by part." These are different things with almost the same name, and section 10.4 and 12.1 use "residual" for the second while 6.9 uses "residual gap" for the first. One should be renamed. "Leftover" for the solve's difference, which review 3 used, would do.

**Fit.** Section 2.7 says: "A solve is never called a fit." The document then uses "fit" and "fitted" in several senses: "our fit" of a KOTOR head (sections 2.1 and 5.3), "a fit is already an answer" (5.3), "a Procrustes fit on landmarks" (2.4 and 5.4), "the version 4 eye handles fitted on the wrong centre" (5.4), "the lid's per-head fits" (12.4), "The system is fitted, not the heads one by one" (12.1), and "Values that a fit sets outside the sliders" (12.1). Free fit is defined. Fit alone is not. The word needs its own entry, or the sentences should use the defined words (free fit, solve, line-up).

**Miss.** "Known miss" is defined in 2.5 as a head David rated worse than the readings. Section 6.1 has "likeness misses" for missing and misplaced bends. Section 9.1 has "Every miss named as a mesh limit". Section 13.1 has "Every head that misses is named". Three senses: a disagreement between David and a reading, a bend difference, and a head that fails. Define "miss" once or use three words.

**Measure.** Section 2.5 defines a measure as one feature's whole set: reference rule, line-up rule, readings, proof numbers and pass marks. Section 5.6 says "the lid's two measures were both read from the front", where measure means one reading. Section 12.2 quotes "26 measures × 57 heads". Quotations can keep their words, but the plan's own sentence in 5.6 should say "readings".

**Score.** The verbs "scored" and "score" appear 17 times ("scored with the rated readings", "a score summed over a whole region"). "Score" is never defined. Readers will take it to mean a number that is not a reading. Either define score as "a reading's value on one head in one version" and merge it with "Value" in 2.5, or replace the verb with "read".

**Rated.** "Rated reading" is used throughout and is the plan's most important adjective. It is never defined. It should be: a reading is rated when a rating round has set its pass marks.

**Shape and size.** Section 2.4 says shape is what is left after the line-up rule. Section 5.4 says size is a choice per feature, and for the nostrils size is kept. So for the nostrils, shape includes size, and for the eye it does not. That is fine, but the definition should say so: shape is what is left after the feature's line-up rule, and the line-up rule says whether size is removed. The sentence in section 1, "Size and place are separate questions", then needs "unless the feature's sheet keeps size in the shape".

**Clean.** Section 2.5 uses "clean" as a fault verdict. Section 9.2 uses "cleaned targets" for the pipeline step that smooths the free fit's slide. The two "clean"s have nothing to do with each other and sit three sections apart. "Cleaned targets" could become "smoothed targets" or keep the note's own name for the step.

### 2.2 Words used but not defined

- **Version** is defined, but "candidate" and "live" are the only versions named. The nose's "port 8801" version, which David looked at and judged, has no name in the vocabulary. Every version David has seen should have a name on every picture, as review 5 asked.
- **Region** (2.2) is "the skin a feature's measure reads", and **part** is "a piece of a feature". Section 5.2 then speaks of "the region and its parts". Parts are pieces of the region, not of the feature, and the two definitions should agree.
- **Correspondence** (9.2) is used for "the same anatomy on the same vertex" and is not in section 2. It should be, because it is a gate.
- **Objective** is defined; **cost on large values** and **penalty** are used in 10.4, 10.6 and 12.1 without a word. "Penalty" also appears in "a penalty on bending" (2.6). One word should cover all three.
- **Stage table** (9.2) is used as a defined thing and is not in section 2.
- **Coverage check** (10.4) likewise.
- **Turntable** (6.4) likewise.

### 2.3 Words that are right

Overlay and overlap are now defined, and defined apart, which David asked for on 2026-11-23 at 16:02. Slice replaces cut, which was David's word. Zone goes back to the roadmap's eight regions. Target is never a KOTOR head. Turned triangle replaces fold, so decision 54's fold is free for the paint. Rating round replaces calibration, so decision 62's calibration is free for the animation. Wobble and spread are defined. These are the right choices and nobody should reopen them.

One addition would help agents and David alike. Review 4 proposed a short list of David's own fault words, each tied to the reading that detects it. His words this week were crater, dimple, crease, bar, alcove, sunkhole, bulge, cavity, kink, flap, plate, cup, pointy, flare, inside out and "a curve that wants to split our nose". Section 6.3 lists some as surface types. A table with each word, its surface type or reading, and an example head would let David name a fault and an agent know which reading must move. Version 2 does not have it.

## 3. Would the likeness readings tell whether our nose is pmha04's nose

The brief asks whether the bend matcher, the shading, the surface type, the feature lines, the overlap and the proportions would really say whether our nose is pmha04's nose, and whether they would have agreed with David where the kinks did not.

### 3.1 Where the kinks disagreed with David this week

I list each case from David's messages, and say which of version 2's readings would read it.

- **pmha04's crater at the top of the root** (14:48 on 2026-11-23, "there's a literal crater at the top of his nose"). The kinks caught it, and David rated it broken. The bend matcher keeps this. No disagreement.
- **old_a_m's root** (14:53, "completely fucked on pmha04 & old_a_m"). The whole-region depth score ranked old_a_m among the best heads, and the root-top kinks, split at the landmarks, ranked it second worst. Version 2's parts fix this. No disagreement once parts exist.
- **Bastila's band across the root** (14:38 and 14:44). Every reading scored her near zero, and she ranked 44th to 50th. The bend matcher of 6.1 would not see a soft band, because a soft band has no peak of curvature over 0.75 mm. The shading reading of 6.2 would see it as a dark stripe, because David sees it as one. The coarse surface type of 6.3 would read it as a rut across a dome. So 6.2 and 6.3 would agree with David. 6.1 would not. Version 2 builds 6.1 first and 6.3 last.
- **Commoner A female's and pfha02's soft dips** (rated a bit off at 15:39, then "that might be fine tbf" at 15:41). The same as Bastila's band. David's view is mixed, and version 2 records that correctly in 8.4.
- **The wing's "one control against three"** (11:54). The bend matcher was built for this and found the corner on 42 of 45 heads. It would agree with David. It also partly corrects him, since KOTOR has one sharp corner and a shoulder on a third of heads, not three bends everywhere. That correction is a good sign that the reading is honest.
- **Dorak's nostril ends** (14:21, "the end of his nostril as seen from the top go back up higher than the part in between the nostrils"). This is a relation between the heights of two named places along the hole's edge seen from above. It is not a bend. Section 6.4's hole outline would draw it, but the structure reading of 6.1 reads bends and the overlap of 6.4 reads shared area. A hole outline whose ends are higher than its middle can have the same overlap as one whose ends are lower, if the areas match. The reading that would agree with David is a proportion of 6.5: the height of the nostril's outer end above the height of the sill between the nostrils, read on the outline from above. Version 2 does not name it. It should, as an example in 6.5, because it is the exact fault David described.
- **Kreia's and Bastila's tip dimples** (20:57 on 2026-11-22). A dimple is a cup inside a dome. Surface type (6.3) at the fine scale reads it. Shading (6.2) shows it. A slice at 2 mm spacing crosses a dimple a few millimetres wide, so the bend matcher on a horizontal slice may see two bends of opposite sign close together. All three agree with David, with 6.3 the most direct.
- **The tip's asymmetry** (22:43 on 2026-11-22). Section 6.6's asymmetry reading, and 11.7's slider symmetry test. They would agree with David.
- **"A curve that wants to split our nose from eye to eye"** (14:38). This is a feature line, a valley across the root, that KOTOR lacks. Section 6.3's feature lines read it as "a line of ours with no match", which section 6.3 rightly calls a fault. It is the third reading to be built.
- **Terena Adare's root** (rated broken at 15:39). The kinks caught it.

So the kinks disagreed with David on exactly the heads whose faults are soft and broad. The readings that would have agreed are 6.2 and 6.3. The reading version 2 builds first, 6.1, agrees where the kinks already agreed and adds the missing-bend half, which is what the wing needed. The order should be 6.2, the coarse scale of 6.3, then 6.1's missing bends, then the rest of 6.3. That is cheaper than it sounds. The coarse surface type is a Gaussian-smoothed mean curvature sign on the mesh, and the nose relief code already samples the mesh on a grid.

### 3.2 Would the readings together say "this is pmha04's nose"

Pmha04 is a hard case for the system, because David called him "completely broken" at 14:44 and his fault is a crater, which is a fault reading's job. Once the crater is gone, the question is whether the rest reads as his nose. His nose has a particular wing shoulder (he is one of the 10 heads with one), a root that goes back 6 to 11 mm (the note names him with Terena Adare for the deep root), and a profile the free fit reaches.

The bend matcher on vertical slices would read his root's depth bends. The bend matcher on the tip slice would read his corner and, if "real" is defined per head as 1.2 asks, his shoulder. If "real" stays a vote across heads, the shoulder is dropped as faceting and his nose is matched without the one thing that is most his. The shading reading would read the whole surface against KOTOR's in the game's light. Proportions would read his root's width and the tip's height. Together, with 1.2 fixed, these would say whether our nose is his nose, part by part, in sentences David can check on an overlay ("KOTOR has a shoulder 75% of the way out turning 14 degrees; ours has none").

Without 1.2 fixed, the readings would say "same" on a smooth nose with a corner and no shoulder, and David would look at viewer 2 and say what he said at 10:42: "I don't much see improvement on the nose dude."

### 3.3 Three gaps in the readings themselves

- **Slice placement depends on sliders that do not exist yet.** Section 6.1 says slices go "through every place a slider acts". Slices are link 3 and sliders are link 8. The sentence should say that the landmark slices are placed at link 3 and the slider slices are added at link 8, and that both sets are proven.
- **The bend matcher's place is "a share of the line's length from a landmark".** On a slice that crosses an opening or a hole, the line's length changes with the hole. Section 6.1 flags such slices. It should also say what the share is measured along when a line has two pieces.
- **The shading reading's line-up.** Section 6.2 says the two pictures are lined up "by the feature's line-up rule", which is a Procrustes fit on landmarks in 3D. A picture is 2D. The rule has to say whether the heads are lined up in 3D before rendering, with the same camera, or whether the renders are lined up in 2D. The first is right, because viewer 2 renders both heads in the same head frame, but it should be written.

## 4. Would the slider method produce sliders a player can name, that reach KOTOR's heads, and do not tear at their ends

### 4.1 What is right

The three kinds of slider (10.1) match decisions 42 and 47 and David's "i can live with that" of 2026-11-19 at 22:13. Bounded supports with overlapping fades (10.2) address every crease version 2 lists. The slider map (10.3) is the right bridge from readings to sliders. Unbounded solves before ranges (10.6) break the circle that trapped Forehead slope. The tests of section 11 are the tests David has run by hand, written down. The cancelling ratio replaces a weak cosine with the thing that failed. The same-effect test replaces a rule that could not fail. Ends are read everywhere and drawn where they fail, which cuts the 44,000 pictures of version 1 to something a person looks at.

### 4.2 Where it would still fail

- **Naming.** As said in 1.4, an agent names the component. David found agent-named sliders hard to describe twice. The "David plays" step is the only check, and it comes at link 10. If a name is wrong, the slider goes back through links 8 and 9. A cheaper check is to send David the slider's name and its two-end pictures on the base head as soon as the slider is built, one slider per message under the one-feature rule, before any solve. He answers in one line. That is what he did on 2026-11-19 at 22:10 for eight sliders in one message, so it costs him minutes.
- **Reach.** The design loop's coverage check is in vertex space (1.4). The loop's gate is right, because it counts heads crossing pass marks. But the gate only sees likeness crossings if a likeness fine mark exists, which it does not (1.1). So as written, step 6 can only count fault crossings, and the loop would add sliders that make heads cleaner, not sliders that make them KOTOR's.
- **Corners.** Section 10.5 says the method "must include a slider type that moves a corner and its sharpness along a curve, applied after the build's smoothing". It names the guide's "after" kind. It does not say how such a slider has a bounded support and a fade, which 10.2 requires of every local slider, or how its end is tested for a kink when the reading that reads kinks is the same reading that reads the corner. Section 10.5's last sentence, "The fault readings must not punish a corner that KOTOR has", is right and is the whole difficulty. A kink is defined relative to KOTOR's own line within 2 mm, so a corner that KOTOR has is not a kink on that head. On the base head and at a slider's ends, there is no KOTOR line to compare with, so every corner slider reads as a kink at its ends. Section 11.6, "Fades read at both ends of the range, with the kinks", would fail every corner slider. The test for a corner slider's ends has to compare with the sharpest corner any KOTOR head has at that place, which is a different rule, and it should be written.
- **Ends on the base head only.** Section 11.9 reads ends on "the base head, the starting heads and the presets nearest each end". David broke the nose by "putting a few sliders to the end of their range" on a preset, not the base head (his message while the agent was working on 2026-11-23, in sessions c59ede31 and 25f13f40). A player starts from a starting head (decision 39), so the ends that matter are the ends from the eight starting heads with the other sliders at that head's values. Section 11.9 includes the starting heads, which is right. It should say that the pair corners are read from the starting heads too, not only the base head, because the two-slider failure David found was on a preset.
- **Global sliders.** Section 10.1 says "The sheet says whether local sliders are defined before or after the global ones apply." That is a question, not a rule. If face length applies after the nose's local sliders, a nose slider's effect in millimetres depends on face length, and the same-effect test of 11.3 fails for every head whose face length differs from the base head's. If it applies before, the nose's fields are defined on a stretched head and their supports move. One answer has to be picked for all features, and it should be: global sliders apply first, local fields are defined in the head's frame after the globals, and the same-effect test is run at the preset's global values. Otherwise the three kinds of slider are a list, not a design.
- **Decision 47's "same slider value gives the same result on every head".** Section 11.3 tests "the same movement within a tolerance". With smoothing after the fields and a lid built from the skin, the movement differs by head. The tolerance is never given. It should come from the rating round, as the smallest movement David notices, which is decision 49's rule applied to sliders.

### 4.3 Would a player be able to name them

Twenty local sliders for the nose, plus feature sliders, plus globals, is more than decision 42's thirteen for the whole face. David allowed twenty for the nose at 13:30 on 2026-11-23. Whether twenty nose sliders are fun is his feel test. Version 2 does not say how the feature sliders of 10.1 are built from the locals ("a fixed mix"), who picks the mix, or how "Nose size" is checked to hold the nose's shape while scaling it. A feature slider that is a fixed mix of locals will change the shape unless the mix is a true scale of every local field's effect, which is only true if the fields are linear in their values and the smoothing is linear. Neither is said. The feature sliders are what a player reaches for first, and they have no test in section 11.

## 5. Are the two-question rating rounds affordable in David's time, and statistically sound

### 5.1 Time

Section 8.2 says the first round shows "all 57 heads, plus about five heads shown twice", with two questions each, and estimates fifteen minutes from "David rated 25 heads in about three minutes". The 25 heads were one question with one close-up each. The Closer? question shows three heads from several views and asks for a comparison. I would expect it to take two to three times as long per card. So the first round is 62 cards times two questions, perhaps 25 to 30 minutes, not 15. Section 8.5 then runs the first round again on the first new candidate. With the nose, the eye opening, the lid, the brow, the lips and the jaw, that is six features times two first rounds, plus later rounds of 12 to 20 heads, plus the "David plays" step. Something like four to six hours of David's attention across the project, in sittings of up to half an hour.

That is affordable if it ends the loops. It also runs against David's own words of 2026-11-19 at 22:13: "you're gonna need another way to ask me than showing me everything all at once." Section 13.3 honours that for reports (ten worst, named heads, a small contact sheet) and section 8.2 breaks it for rating. The two are different things, and David may accept a long page when the answer is one click per card. But version 2 should say that the first round may be split into two sittings, and that the Closer? question in the first round is asked on about 30 heads, half random and half the extremes, with all 57 kept for the Clean? question, which is fast. That keeps the statistics (5.2) and halves the time.

Section 8.4 step 5, the log of chat verdicts, is the best cost saver in the plan, and it should be the first source for every pass mark before any page is sent.

### 5.2 Statistics

The Clean? question on 57 heads with 5 repeats gives a rank correlation whose range is about plus or minus 0.15 at 0.7, against plus or minus 0.25 on 25 heads. The repeats give David's own consistency, which bounds what any reading can reach. Setting a mark only where about ten heads sit on each side is sound. Keeping the middle by drawing half at random is sound, and fixes the selection that inflated the 0.70.

The Closer? question is a paired comparison. Its agreement rate is well defined only on the heads where David saw a difference. If he says "I can't tell" on most heads, there are few pairs to agree on, and the 80% rule of section 8.4 rests on a handful. Version 2 should say the minimum number of decided pairs before a likeness reading is kept or thrown out, for example 20. It should also say that the two versions shown differ by a known amount on the reading under test, because a pair of versions that differ only in noise teaches nothing. That is why the first round, which compares live with "one candidate", needs a candidate that differs from live in a way the readings can name. At link 4 no candidate from the chain exists yet. Section 8.5 should say that the first candidate is an earlier served version, such as the nose's port 8801, or the free fit's stand-in, and that its differences from live are read before the page is made.

The absolute question of 1.1 is also a statistical need, not only a vocabulary one. Without an anchor at "different", David's "I can't tell" cannot be told from "both are equally far".

### 5.3 A soundness problem in how marks are used

Section 6.10 makes a head's verdict the worst of all its readings on all its parts. With ten parts and six readings each, a head has sixty chances to be called a bit off by chance alone, near a mark. The pass marks are set per reading, each with its own noise. Section 6.10 should say that a mark is set on the per-part reading, and that the whole-head verdict is checked against David's whole-head verdict in the same round, so that the rule "worst reading wins" is itself rated and not assumed.

## 6. Which findings of the six reviews version 2 missed, got wrong or over-corrected

Version 2 took most of the six reviews. I list what it did not take, or took wrongly.

### 6.1 Missed

- **Review 2's absolute likeness question and mismatched pairs.** Version 2 has only the forced choice. See 1.1.
- **Review 1's and review 4's priority for surface readings.** Version 2 says it keeps slices as the main reading "because David proposed them and reads them". David proposed slices as a way to see the root (15:11, "That should give you good curve measures to follow, no ?"). He did not say a slice is the measure. Keeping slices as pictures and as one reading is fine. Deferring the surface readings to third is what costs Bastila. See 1.3.
- **Review 4's fault-word glossary.** See 2.3.
- **Review 4's "curves as controls".** David asked on 2026-11-17 at 10:26 for "some amount of N point ... curves for shape of mouth/lips/eyes/eyebrow/cheeks/jawline", and the eye curve is the one feature that earned "really really good". Version 2 mentions curve constructions in 9.3 and 10.5 as examples. It does not say when a feature should be a curve construction rather than fields. Given that the one success was a curve, and the wing's problem is a one-control curve, the plan should say that a feature whose shape David describes by bends and corners is a curve construction, and a feature he describes by fullness and width is fields.
- **Review 5's and review 6's "cuts through the skin round the eye opening".** Section 5.1 quotes "how the skin around it is shaped" as part of matching the eye. Section 5.3 makes the texture island the eye opening's reference and says nothing about the skin around it. The eye's sheet needs two references, the paint island for the opening and the mesh for the skin around it, and version 2 should say so as the example it already half gives.
- **Review 6's camera-angle reading for the closed lid.** David said on 2026-11-22 at 16:45: "noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure." Version 1 mentioned it. Version 2's 5.5 quotes the first half of his sentence and drops the measure. It is the one reading David designed himself, and it belongs in section 6.
- **Review 3's lesson that a preset near folding is a preset fault.** Taken in 11.12. Good.
- **Review 3's "which slider caused it".** Taken in 11.11. Good.
- **Review 2's and review 5's B1 and B5.** Taken in 5.7 and 15.6. Good.
- **Review 1's note that the kinks' wobble of 0.00 is suspicious.** Taken in 7.2. Good. Version 2 does not add that on the brow part the spread is also 0.01, which means the kink reading cannot tell brows apart at all and should not be a brow reading. The rebuild note's proof table shows it (brow: 0.00 against 0.01).

### 6.2 Got wrong

- **"He said shape, not millimetres, at least six times: 2026-11-18 at 19:56"** (section 16). At 19:56 on 2026-11-18 David wrote: "you keep giving me mm, i've never stopped to ask, what's good enough? 0.05 ? more ?" That is a request for a millimetre threshold, not a statement that shape is not millimetres. Review 2 listed it, and version 2 copied the list without checking. Five of the six times are real. This one is the opposite of what it is cited for.
- **The HQ's reply to "one control against three"** (section 9.3). Version 2 quotes the HQ: "no amount of sliders on a one-control curve will fix a three-control shape." Review 3 quoted the same. But the nose slices note, round 5, then found that KOTOR has one sharp corner and, on a third of heads, a shoulder, not three bends. So the HQ's diagnosis was half right (the wing curve had too few controls) and half wrong (three was David's eye, not KOTOR's count). Version 2 uses the quote as a clean example of a construction ceiling finding. It should add the correction, because the lesson is that a reading settled what two people's eyes disagreed on.
- **"David rated 25 heads in about three minutes"** (section 8.2). The artifact link reached David at 15:37 and his answers came at 15:39, so it was about two minutes for 25 cards with one question. The estimate of fifteen minutes for 124 question-cards of two kinds is low. See 5.1.
- **"Version 1 ... would have ... thrown out every likeness reading for disagreeing with a cleanliness question"** (section 3, item 1). Version 1 said it would keep "the ones that agree". It did not run that step, so this is a prediction stated as a fact. Small, but the document is otherwise careful about this.

### 6.3 Over-corrected

- **Dropping the Fable judges entirely, pending David.** Section 14 asks David whether judges stay anywhere. The guide's section 7 records that judges picked by position twice. I agree with dropping them for verdicts. But review 3 noted that judges are the only fresh eyes an agent can get in the night when David is asleep, and David asked for exactly that on 2026-11-21 at 17:16: "let the conversations run a couple fable sub-agent judges who will judge and propose fixes. Always keep the judge context very very very low." A judge who proposes fixes is useful even if its verdict is not trusted. Version 2 should keep judges as proposers of fixes on single pictures, never as verdicts, instead of asking David to choose between all and nothing.
- **"Done" requires no head a bit off on any fault reading** (section 13.1). Decision 43 says the starting heads look smooth and stay smooth under editing. The free fits have 3 broken root tops and the mesh ceiling has misses. Section 9.1 says a bend the mesh cannot reach goes to David as a choice. Section 13.1 does not exempt a fault David has accepted as a mesh limit. As written, a feature with one accepted mesh limit can never be done. Section 13.1 should exempt faults David has accepted at link 5.
- **Loop limit per link** (section 4). "Each link gets at most two or three rounds of fixes." Ten links times three rounds is thirty rounds per feature. The guide's limit was two to three loops on the fix phase, then stop for David. A per-link limit is finer, but the plan should also set a total, for example eight rounds per feature before everything stops and David decides whether to continue, because David's complaint was "10 loops on noses", not ten loops on one link.
- **The first round on all 57 heads for both questions.** See 5.1.

## 7. Requirements David stated that version 2 still misses or gets wrong

- **He does not copy faces.** 2026-11-19 at 20:26, and decision 48. Version 2's 13.1 asks him to. See 1.6.
- **The camera-angle measure for the closed lid.** 2026-11-22 at 16:45. See 6.1.
- **Dorak's relative nostril height.** 2026-11-23 at 14:21. Version 2 quotes it as an example of shape in section 1, and gives no reading for it in section 6. See 3.1.
- **"If it were the opening own shape then it would show when drawing the overlap of our opening vs kotor's, without eyelid."** 2026-11-22 at 21:56. This is a rule for deciding which feature owns a fault: read the suspect feature with its neighbour off, and if the fault stays, it is that feature's. Version 2 has the paint-against-shape test (6.8) and the boundary owner (5.2). It has no rule for deciding, when two features share a view, which one a fault belongs to. David gave the rule, and it should be in 6.8 as a second test next to the paint one.
- **"Sliders describe shapes, not categories."** On 2026-11-22 at 21:13 David said "'eye: male/female' reads a little wrong as a slider." Version 1 had this as rule 9. Version 2 dropped it. Decision 74 then made the lid's turn default "per body" with a slider on top, which David accepted at 20:03 ("two defaults then, one for female one for males?"). So the rule is: a default may depend on the body, a slider may not be a category. It should come back.
- **The hole of the nostril is not a slider.** The roadmap board says under the nose: "KOTOR's nostril holes are wedges and ours are round spots. No slider, by David's choice." David said on 2026-11-21 at 23:04: "not that we care about the holes themselves, but it helps distinguish between end of the tip and exterior." Section 6.4 makes the hole outline a reading and "the reading that gives the target" for Dorak. That is consistent with David if the hole outline is a reading of the sill's height and not a target for the hole's own shape. Version 2 should say the hole's shape itself gets no slider.
- **Smoothness under editing, not only at presets.** Decision 43: "When i edit my slider, they stay smooth." Section 13.1's "No faults" is read on presets. Section 11.9 reads ends and pair corners. Section 12.3 reads 20 sampled heads. Nothing reads smoothness along a slider's travel between its default and its end, which is where David drags. One reading at the midpoint of each range on the starting heads would close it cheaply.
- **"For EVERY step we do i need to be able to compare to base."** 2026-11-19 at 13:28, and the memory note `see-every-step`. Section 13.3 says results are shown in viewer 2 next to KOTOR. It does not say that each candidate version is served in viewer 2 with a switch to live and to KOTOR on the same head, which is what "compare to base" means to David. The nose had this on port 8801 by accident of the work. It should be a rule of 15.1's one command: every version is served, named, and switchable against live and KOTOR in one viewer.
- **"What is our current version? and is the viewer up to date?"** 2026-11-21 at 22:22, and 2026-11-22 at 14:50 "is it just because the viewer is stale?". Section 12.4 makes tools stop on stale inputs. It does not make the viewer show its version and the date of its data on the page. One line on the page would have answered both of David's questions.
- **"I need pictures to be able to help, descriptions alone won't help."** 2026-11-22 at 15:27. Covered in 13.3.
- **"Everything through sliders."** 2026-11-18 at 14:27. Covered in 12.1 for per-head values. Good.

## 8. Conflicts with roadmap decisions or the guide that section 14 does not list

- **Decision 48, first test.** "The user does not copy faces by hand." Section 13.1 asks David to make Bastila's nose. See 1.6.
- **Decision 49, the four checks.** Section 7.2 replaces check 3 for fault readings with three other checks. That is a change to decision 49, and section 14 lists only the size change. Both should be listed.
- **Decision 49, the meaning of shape.** Decision 49 says shapes are "outlines from the front, the side and below, compared after position and size are removed". Section 2.4 redefines shape as structure and overlap on slices, outlines, areas and surfaces. That is the central change of the whole proposal, and section 14 does not list it as a change to decision 49.
- **Decision 2.** "The values the 57 fits use will set each slider's range, and the sliders stop at those ends." Section 10.6 adds a margin. Decision 48 already allowed the margin, so the conflict is between decisions 2 and 48, but section 14 should say that decision 2 is amended.
- **The memory note `nose-owned-by-david`.** "Since 2026-11-23 the nose is worked on only by David and the main session; no HQ, no reports to an HQ, no roadmap board entries for it." Section 15.1 says "The HQ refuses any report that does not include that command's output." Section 15.3 gives the nose's next steps as if an HQ ran them. Section 15.7 says conversations are started to do a link. For the nose there is no HQ and no conversations. The plan should say that the nose runs in the main session under the same chain, with David as the only gatekeeper, and that the one command of 15.1 is what the main session runs. Otherwise the first feature through the chain is the one feature the chain's process does not apply to.
- **The memory note `do-work-in-session`.** "When iterating on one problem with the user, build and measure in the main session; no new sub-agent per symptom." Section 15.7's "A conversation started to do a link" is written for the HQ model. It should say both models exist.
- **The roadmap's "For agents" rule on sub-agents.** "A conversation launches sub-agents only for ... research, judging pictures, code review, quick lookups or a browser check." Section 4's link 1 gate, "Another agent reviews it for the first feature only", is a review and is allowed. Section 15.7 says "Sub-agents are used for research, reviews and judging, never for building". Consistent. No conflict, but section 14's table could say so, since review 6 raised it.
- **The guide's "In a new feature, draw KOTOR's 57 heads on the area first, then set sliders by hand on a few heads, and look."** Link 2 keeps the first half. The second half, setting sliders by hand and looking before any measure, is the "pictures first" habit of the memory note `paint-subagent-rules`. Version 2's chain has no step where an agent moves sliders by hand and looks before link 3. The construction ceiling (link 7) replaces the prototype, but it comes after four links of measuring. A half-hour of hand-set pictures at link 1 is cheap and is what the guide and the memory note ask for.
- **Decision 72's wording "without asking".** Section 13.2 keeps it. Good. But section 13.2 says a result "better on the rated readings goes into viewer 2's default without asking". With no likeness fine mark (1.1), "better on the rated readings" means better on the fault readings only, so a fold could ship a cleaner nose that is less KOTOR's. Section 13.2 should wait for the likeness mark.

## 9. Failures from the last week that version 2 would still not prevent

- **A smooth nose that is not pmha04's nose, on the heads whose features are rare.** See 1.2. The bend matcher would match the shared corner and drop the shoulder, and every gate would pass.
- **Bastila's band.** See 1.3. Until 6.2 and 6.3 exist, the only reading on the root is the bend matcher, which cannot see a soft band. Section 8.4 says her root is not called fine until David settles it, which is a rule about words, not a reading. David could settle it tomorrow by saying it matters, and the plan would still have nothing to read it until the third reading is built.
- **The root called fixed at 8801 twice.** Version 2 fixes this with parts, rating rounds and "measure-before-fixed". But the two "fixed" claims came from an agent looking at three-quarter clay sheets. Section 13.3 fixes the pictures. Section 15.1's one command fixes the habit, if the command is built. Until it is built, the rule is prose again, and review 4 showed that prose rules were already in the guide on 2026-11-21 and were broken on the 22nd and 23rd.
- **The eye opening's power test reported as a gain** (00:19 on 2026-11-23, a 44% drop in mismatched area while David saw one bend against three). Section 6.4's overlap would report the same gain. Section 6.1's missing bends would report the loss. Section 6.10 says the worst reading names the fault, so the report would lead with the bends. That works only if the bend reading is on the outline too, which 6.1 says it is. Prevented, if 6.1 is built before any eye report.
- **The lid's outer wing, four times.** The lid is a piece construction. Section 9.3's construction ceiling would show that a flat-sided piece fitted freely to a dome leaves a residual, and section 5.5 would name the covering-against-shape conflict before building. Prevented, if the lid's sheet is written. But the lid has no entry in section 15.3's order of work, and David said at 00:00 on 2026-11-23 "I'll pick that up tomorrow morning". Version 2 does not say what the lid's next step is under the chain.
- **A fold judged on 4 to 6 heads in 360-pixel tiles.** Section 13.3 says the agent looks at all 57 and David gets the ten worst. It does not say a minimum picture size or camera distance for the agent's own look. The lid note's lesson was "David looks at his own head, closer, and moves the camera." One line, such as "close-ups are at least 800 pixels across the feature, from the camera distance David used in his screenshot", would make the rule testable.
- **Decision numbers colliding across worktrees.** Section 14 asks David which copy is authoritative. It does not propose a rule that stops it happening again, such as one copy on one branch that every worktree reads from, or decisions numbered by date and feature. The same collision will happen next week.
- **The HQ losing a digest when its context was summarised** (roadmap board, item 0b of the nose-to-brow line, "That is the HQ's fault"). Version 2's 15.7 has the 600k rule. It does not have the board's own fix, "resend rather than wait if a message goes unanswered for more than about half an hour". Small, but it cost a conversation three hours.

## 10. Rules that cost too much, with a cheaper version, and what I would cut

### 10.1 Too costly

- **Rating all 57 heads on the Closer? question in the first round, twice per feature** (8.2 and 8.5). Cheaper: all 57 on Clean?, about 30 on Closer? with half random, and the repeat of 8.5 only on the heads whose reading moved. See 5.1.
- **The turntable every 20 to 30 degrees for final checks** (6.4). Twelve to eighteen views per head, per part, per version, on 57 heads, is a thousand silhouettes nobody looks at. Cheaper: read the silhouette overlap on the turntable, draw only the views where it crosses a mark, and keep the five default views as pictures.
- **Porting the readings to Rust before they become shared tools** (section 14, decision 53). The readings run once per version over 57 heads. The nose refit takes ten minutes in Python. A port of six readings is days of work that the nose does not need to finish. Decision 53 says heavy work goes to Rust. Cheaper: port the one reading that is slow, when it is slow, and ship the rest in Python until the nose is done. The decision should be asked of David as a deferral, not silently kept.
- **Surface types and feature lines after 6.1 and 6.2** (6.3). The cost is in the wrong place. The coarse surface type is cheap and reads David's named faults. The fine-scale feature lines are the expensive half. Split 6.3: coarse surface type with 6.2, feature lines later.
- **Proving slices in two directions per feature, per part** (6.1 and 5.6). Each direction is thirteen lines per part, each proven. Cheaper: prove the shading reading once per view, which covers the surface, and prove slices only in the one direction David reads for that feature. The two-camera rule of 5.6 is then met by the shading reading's views.

### 10.2 What I would cut without losing a gate that matters

- The requirement that the first rating round runs again on the first new candidate (8.5). The log of chat verdicts (8.4 step 5) plus a 12 to 20 head round does the same.
- The whole-face curvature difference map as a standing fault guard (6.6). The shading difference picture of 6.2 from the five views shows the same thing, and it is already a picture David can read.
- The Rust port before shared use, as above.
- The per-link loop limit of two or three, in favour of one total per feature.
- The requirement that "Another agent reviews it for the first feature only" at link 1. The nose's sheet will be reviewed by David, because he owns the nose. For later features the HQ reviews the brief anyway.

### 10.3 What I would not cut

The rating rounds, the two families of readings, the mesh ceiling per head, the stage table, the correspondence check, the slider map, the bounded supports, the unbounded solves before ranges, the ends read everywhere, the guards on a fixed baseline, the variety sheet, the feel step, and the one command. Each closes a failure that happened this week.

## 11. A minimum path for the nose, with what exists today

Version 2's section 15.3 gives the nose four steps and no cost. The nose has the bend matcher (`breaks.py`), the slices and their proof (`zone_cuts.py`, `zone_cutscore.py`, `zone_cutproof.py`), the relief and fault sheets, the headless shooter (`shoot.mjs`), the free fit (`nose_ceiling.rs`), a rating page, and a stage table. All of these exist in the `nose-lower` worktree today. The following path uses them and adds the two readings that David's named faults need.

1. Commit the tools and their data. Half a day.
2. Add the coarse surface type to the relief code, as a smoothed curvature sign on the grid the relief already samples, and the shading readback to `shoot.mjs`. Two days.
3. Run the root's top, the bridge, the tip, the wings and the base through the four checks for the bend matcher, the surface type and the shading, part by part. One day.
4. One rating round on live and port 8801. Clean? on 57 heads, Closer? on 30, and the absolute question on 20 with five mismatched pairs. Half an hour of David, half a day of agent.
5. The mesh ceiling per head with the rated readings, reporting the shoulder's 10 heads and any other bend the mesh cannot reach, to David with pictures. Half a day.
6. The slider map from the rated readings, then the design loop in reading space with a budget of 20. Two days.
7. Unbounded solves, ranges, ends and corners from the starting heads, guards on a fixed baseline. One day.
8. David plays, one line per slider. Half an hour of David.

About eight agent days and about one hour of David's time. That is a number the plan should state, and David should hear it before the work starts, because he asked at 15:44 whether the rebuild would be better than 8801 and the honest answer today is that nobody can say until step 5.

## 12. Claims in version 2 that are false, unsupported or overstated

I checked every number and quote I could find a source for. These are the ones that did not hold.

- **Section 16: "2026-11-18 at 19:56"** as one of six times David said shape, not millimetres. At 19:56 he asked for a millimetre threshold. Five of the six are right.
- **Section 8.2: "David rated 25 heads in about three minutes."** About two minutes, from 15:37 to 15:39, with one question per head. The fifteen-minute estimate for the two-question round on 62 heads is an extrapolation from a different kind of card.
- **Section 6.1: "Faceting wanders and drops out."** Stated as a fact in 2.3, 5.3 and 6.1. The nose slices note at line 383 states it as the rule of `breaks.py`, not as a measured result. Nobody has shown that KOTOR's facet corners fall in different places on different heads. If the game heads share a mesh layout, they do not.
- **Section 9.3: "A construction that cannot make KOTOR's shape cannot be saved by adding sliders."** True of a curve construction. False of a field construction, where adding a field is how the construction grows. See 1.5.
- **Section 3, item 1: version 1 "would have ... thrown out every likeness reading".** A prediction, not a record.
- **Section 10.4: "Twenty sliders take about a day and a half, which is less than the four days already spent on the nose."** Both numbers are estimates from review 3. The nose's work runs from round 1 on 2026-11-19 to 2026-11-23, which is five days. The day and a half assumes one hour per slider and no failed loops.
- **Section 8.3: "The page uses the in-dialog camera as well as close-ups."** The page of 2026-11-23 used close-ups only, as review 2 found. This sentence describes what the plan asks for, not what the page did. The paragraph is a list of rules, so it is not false, but it sits next to a link to a page that did not do it.
- **Section 5.3: "mod_tcs_bastila ... was one of the four 'broken' root tops."** True for the rebuilt version (4 broken: pmha04, old_a_m, mod_tcs_bastila, Terena Adare). Live had 3 broken, and mod_tcs_bastila was among them too. Fine.
- **Section 15.4: the tools "are not committed".** I could not run git in that worktree from this session. The files are present in `nose-lower/crates/character_customisation/tools/python/nose_rebuild/` and `nose_slices/`, and `zone_kotor.rs` is in `head_sliders/src/bin/` next to `nose_ceiling.rs`. Whether they are committed on `nose-lower` should be checked by whoever acts on 15.4. The claim is plausible and I did not verify it.

Numbers I checked and found right: the stage table (43/11/3, 41/13/3, 37/7/13, 35/18/4 and 11/17/29); the wing corner on 42 of 45 heads at 30% to 50% with a median turn of 26 degrees, ours 17 degrees and 45 of 90 sides with no break; the shoulder on 10 game heads and "Wing shoulder" built and left out; the base head's four vertices per side per row; the 3.86 mm brow shift on 20 heads; `ROOT_FROM_LIVE` copying live's crater; the 2 mm shift of brows and lids on 9 heads; the dark horizontal band on pmha04 and Bastila; about 100 faults at the presets; the 85 ms eye build; the 10 minute refit; the median 0.5 mm and at most 2.9 mm off the midline in the brow slices note; the 22 to 40 degrees at the 95th percentile; the 37 mm gap through mod_keanu's eye; the kinks' wobble of 0.00 against 0.21; the 4 to 6 heads in 360-pixel tiles; the cosine of -0.86 and the values down to -10.7; the 74% to 96%; and every David quote with a time that I list in sections 1 and 7.

## 13. Smaller points, section by section

- **Section 1.** The seven quotes are real and the dates and times are right. The sentence "Put together, two shapes match when they have the same ridges, valleys and corners, turning the same way, in the same order along the feature, through the same landmarks, at proportionally the same places" is the best sentence in the document. It should be the first sentence of the definition of shape in 2.4, not a paragraph in section 1 that 2.4 then shortens.
- **Section 2.1, "Broken reference ... named only after a picture shows the fault in KOTOR's mesh and David agrees."** Right. It answers review 5's point about mod_tcs_bastila and David's "show me bastilla".
- **Section 2.3, "Bend ... sharpness (its turn in degrees over a set length)."** The set length is 0.75 mm in 6.1. It should be in the definition, because a bend's sharpness changes with the length.
- **Section 4, "Links 1 to 5 touch no sliders, so they may run on several features at once."** Link 5, the mesh ceiling, is a free fit of the whole region, and on the nose the free fit's root, once taken into the target, moved the brows by 3.86 mm on 20 heads. Two features' free fits run on the same skin at their boundary. Links 1 to 4 are safe in parallel. Link 5 needs the boundary owners of 5.2 first.
- **Section 5.2, boundary owner.** Right. The glabella example is the one that mattered. It should also say what happens when two sheets name different owners for the same landmark, which is the HQ's job at merge time under "Working in parallel on the head".
- **Section 5.3, "Each KOTOR head's own mirror line is found before any left-right reading."** Right, and sourced.
- **Section 5.4, "The default is a Procrustes fit on landmarks."** Procrustes with scaling removes size. For a feature that keeps size (the nostrils), the default is wrong and the sheet must say "Procrustes without scaling". The section says size is a choice; it should say the default changes with the choice.
- **Section 5.6.** Right. The lid's two front-read measures are the right example.
- **Section 6.2, stripe render.** A good cheap picture. It should be in 13.3's list of what David sees, not only in 6.2.
- **Section 6.4, "Holes are outlines too."** See section 7 of this review on the nostril hole and David's choice.
- **Section 6.9.** Right, and the recording of David's change of mind between 2026-11-18 and 2026-11-19 is exactly what review 4 asked for.
- **Section 7.1, check 3: "A head's left side must find its own right side as the nearest match among all heads."** For a likeness reading that compares our head with its KOTOR head, the natural check 3 is that our head's reading finds its own KOTOR head as nearest among the 57, which is decision 3's identity test. The left-right version checks the reading on KOTOR alone. Both are useful and the plan should say which it means, because they test different things.
- **Section 8.1, "A paired question also answers 'is the new version better?' in the same round."** Right, and the reason to keep it.
- **Section 8.4, step 4 on Bastila.** Right, and honest about David's mixed view.
- **Section 9.1, "A bend the free fit cannot reach is never a slider task. It goes to David as a choice: add geometry, accept the miss, or fake the bend in paint."** Right. David said on 2026-11-20 at 21:07 "if we need i'm definitely happy to add more points to the eyes, they are the most important part of the face", so "add geometry" is a real option for him, and the plan could cite it.
- **Section 9.2, "A target may take a part from live where live is fine by the fault readings and better by the likeness readings."** Right, with the `ROOT_FROM_LIVE` lesson. It needs the likeness mark of 1.1 to be usable.
- **Section 10.2, "Where a feature meets skin that is held on purpose, such as the neck rim."** Right. The brow at the eye area is the other such boundary, and it is not held on purpose, so 10.2's rule "A boundary where one side fades out and the other is held still is not allowed" means the eye area's ring must take a fade from the brow. Who owns that is the boundary owner question of 5.2 again, and the two sections should cross-reference.
- **Section 11.4.** The cancelling ratio is a good test. It needs a mark, and the mark should come from the presets of nose round 2, which David found good, so that "large" has a number.
- **Section 12.3.** The variety check compares spreads. On 2026-11-19 at 11:47 David asked "how can it be 102%? above 100". A spread of ours larger than KOTOR's can be noise or breakage. The check should say that our spread must be within a band of KOTOR's, not only at least as large.
- **Section 12.4.** Right. The viewer should also show its version and data date on the page, as said in section 7.
- **Section 13.3, "an agent may settle a clear non-question on the readings".** Right, and it is the correct reading of David's full sentence at 20:44 on 2026-11-22.
- **Section 14.** The table is a good idea. It is missing the items of section 8 of this review.
- **Section 15.2.** Right to allow parallel links. See the point on link 5 above.
- **Section 17.** Asking one feature at a time is right. Questions 1 to 4 are "the system as a whole", which is not a feature, and they will land on David in one message. That is allowed by the one-feature rule, since they are not two features, but four questions at once is still what he pushed back on at 15:36 ("don't be too verbose there, i don't get wha you're asking me"). Question 1, "Do you accept this chain", is not a question David can answer from the document; it is what the reviews are for. Questions 2 to 4 are real decisions and should be asked one at a time with one line each.

## 14. What version 2 should change, in order

1. Add the absolute likeness question with mismatched anchors to the first rating round, and define the likeness fine mark from it. Rewrite 6.10, 12.2, 13.1 and 13.2 to use it (1.1).
2. Define a real bend per head, by survival under the renderer's smoothing, and run a step 0 on whether KOTOR's facets wander (1.2).
3. Build the coarse surface type with the shading reading, before the bend matcher's proof is finished, and name Dorak's relative nostril height as a proportion (1.3 and 3.1).
4. Make the design loop propose sliders from leftover readings, with the slider map row written before the field, and send each new slider's name and ends to David before any solve (1.4 and 4.2).
5. Say that the construction ceiling applies to curve and piece constructions, and what the question becomes for field constructions (1.5).
6. Replace "make Bastila's nose from the base head" with the feel test David gave, and list decision 48 in section 14 (1.6).
7. Give the guard a fixed baseline, the last version David accepted (1.7).
8. Cost the tooling, state the minimum path for the nose, and say that the nose runs in the main session with David as the gatekeeper (1.8, section 8, section 11).
9. Fix the vocabulary of section 2.1 of this review: reading, kink, fault verdicts, residual, fit, miss, score, rated, shape with size, clean (section 2).
10. Add the fault-word glossary, the camera-angle reading, the neighbour-off attribution rule, and "sliders describe shapes, not categories" (sections 2.3 and 7).
11. Pick one order for global and local sliders, and give the same-effect test a tolerance from the rating round (4.2).
12. Write the corner slider's end test against the sharpest KOTOR corner at that place, so that 11.6 does not fail every corner slider (4.2).
13. Cut the first round's Closer? question to about 30 heads, require a minimum number of decided pairs, and say what the first candidate is (section 5).
14. Keep judges as proposers of fixes on single pictures, never as verdicts, and ask David that instead of all or nothing (6.3).
15. Add a total loop limit per feature next to the per-link limit (6.3).
16. Exempt accepted mesh limits from "No faults" in 13.1 (6.3).
17. List decisions 2, 48 and 49's checks and definition of shape in section 14 (section 8).
18. Correct the 19:56 citation, the three-minute figure, and the HQ's "three-control" quote (section 12).
19. Add a minimum picture size and camera distance for the agent's own close-ups, and a version and data date on the viewer page (sections 7 and 9).
20. Propose a rule that stops decision numbers colliding (section 9).

## 15. Summary for David

Version 2 fixed the three holes the six reviews found in version 1. It has a likeness family, its shape is structure and not distance, and it has a method for building sliders. Its vocabulary is close to usable, with about ten words still carrying two meanings. It is a good document and most of it should stand.

It is not yet a system that leads to good sliders, for one big reason and several smaller ones. The big reason is that it never produces a mark for "this is KOTOR's nose". Its likeness rating is a comparison between two of our versions, so every rule that says "fine on likeness" has nothing to read. The smaller reasons are that its bend matcher decides what is real by a vote across heads, which would drop the very features that make a head itself and may keep the facets it means to drop; that the readings for the faults you actually named this week, Bastila's band and the dimples, are third in line; that its design loop proposes sliders in millimetre space and lets agents name them; that its construction ceiling means nothing for the nose; that it asks you to copy Bastila's nose when you said you are bad at copying and decision 48 says you do not; and that it does not say how many days of tooling stand between today and the nose moving.

Each of these is a paragraph to change, not a rewrite. With the eight changes of section 1.9, I would answer yes.
