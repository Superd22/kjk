# Review 6 of the head measure system proposal

Written on 2026-11-23 by a Fable reviewer. The plan under review is `docs/research/2026-11-23-head-measure-system-proposal.md` in the `measure-system` worktree. This review is read-only. It changed nothing in the plan.

## What I read

I read the plan whole. I pulled every message David typed into every kjk transcript changed in the last six days. There were 798 transcript files under `~/.claude/projects/` in folders starting with `-Users-david-perso-kjk`. After removing tool results, system reminders, briefs pasted by the HQ and cross-session messages, 2,214 short messages remained, dated 2026-11-17 to 2026-11-23. I read every message of 2026-11-19, 2026-11-20, 2026-11-21, 2026-11-22 and 2026-11-23 in full. I searched the messages of 2026-11-17 and 2026-11-18 for the words shape, slider, proportion, outline, measure and overlap and read what came up. I read the roadmap's "For agents" rules and decisions 1 to 77 in `.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`, and the top of its "Now and next" board. I read the whole measures guide `docs/research/2026-11-21-head-measures-and-sliders-guide.md`. I read the head memory notes in `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/`. I read the nose rebuild note `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, the brow slices note `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md` and the first part of the eye opening note `.claude/worktrees/eye-opening/docs/research/head-notes/kjk-eye-opening-2026-11-23.md`. I searched the nose slices note, the nose symmetry note and the lid closing note for the numbers the plan quotes.

Where I quote David, the time is the local time of the message as recorded in the transcript. Where I quote the plan, the words are the plan's exactly.

## 1. The verdict

The question was whether, if we follow this plan, we would finally have a system that leads to good sliders.

My answer is no, not as the plan is written today. The measure half of the plan is sound. It is the best description of how to measure a head feature that this project has had. It puts the reference first, it splits zones into named parts at landmarks, it reads cuts in more than one direction, it keeps the front of a cut only, it demands the four checks per part, and it makes David's eye the source of the pass marks. Those are all right, and they come from real failures.

The chain from the measure to the sliders still breaks in three places. The first break is in the calibration. The rating page asks the wrong question, so it keeps readings that detect breaks and discards readings that detect likeness. The second break is between the free fit and the sliders. The plan tests whether the mesh can reach KOTOR's shape, but never tests whether the construction can. The third break is in the slider rules. They are tests of locality and of opposition, applied after the sliders are built, with no method that builds local sliders in the first place. The method that is actually described in the notes, and that the plan's shared tools implement, builds nonlocal sliders by design.

Beyond those three breaks, the plan's definition of "done" is likeness only. Decision 48 gives four tests of the sliders. The plan carries one and a half of them. It drops variety and feel. A feature could pass every link in this plan with twenty sliders that reproduce all 57 heads and are no fun to move.

Each of these is explained below, with the fix.

## 2. The most serious problems

### 2.1 The rating page measures cleanliness and calls it likeness

The plan says in section 6 that the page offers "Three choices per head: Broken, A bit off, Fine." It then says that the agent "ranks every reading by how well it agrees with David, and keeps the ones that agree."

The words "Broken", "A bit off" and "Fine" rate whether a head is clean. They do not rate whether it looks like its KOTOR head. A head with a smooth, broad root that does not look like its KOTOR head would be rated "Fine" on that page. A head that matches its KOTOR head closely but has one crease would be rated "Broken".

David keeps the two apart himself. On 2026-11-23 at 14:44 he wrote: "ok so on the shape itself, the nose are great. But bastilla still shows a lil crease, pmha04 tho is completely broken, not just a crease." That sentence rates the shape as great and the cleanliness as poor, for the same heads, in the same breath.

The plan reports in section 4.2 that the kinks reading "agreed best with David on 2026-11-23, with a rank correlation of 0.70", and in the nose rebuild note the shape reading scored 0.29 and place 0.19. Those numbers are an artefact of the question asked. A reading of likeness cannot agree with a rating of cleanliness. Under the rule "keeps the ones that agree", every likeness reading would be deleted from the measure. The solver would then be held only to readings of breaks. It would make clean roots that need not look like KOTOR's. That is failure 2 of the plan's own list, rebuilt into the method.

The fix is a rating page with two questions per head.

- The first question is about cleanliness. It shows our head alone, in viewer 2's "In game" light, hair off, from the feature's views, as close-ups. The choices are Broken, A bit off and Fine. This question calibrates the fault readings, which are the kinks, the folds, the dents and the symmetry of our own head.
- The second question is about likeness. It shows KOTOR's head and two of ours side by side, with the two versions in shuffled order. The versions are live and the candidate, or two candidates. The question is "Which of A and B is closer to KOTOR's shape?" with a third choice "I cannot tell". This question calibrates the shape readings, the proportions, the outlines and the overlaps. David judges by comparison, not on a scale. On 2026-11-23 at 00:14 he wrote: "to me i don't really care about smaller/larger: i want the same SHAPES so it's only via overlay you'll be able to convince me." A paired question matches how he judges.

The second question gives a preference per head and per pair. A likeness reading agrees with David when, over the pairs, it ranks the head he picked as closer more often than not. The pass mark for likeness is then the gap at which David stops being able to tell, which is where "I cannot tell" starts to dominate.

One page with two questions costs David about the same time as the single-question page of 2026-11-23, which he answered for 25 heads in a few minutes.

### 2.2 The ceiling test tests the mesh, not the construction

Section 7.1 says: "every vertex of the zone is pulled freely onto KOTOR's surface, with only a penalty on bending, and the result is scored with the calibrated measure." It then says: "this says whether the mesh can reach KOTOR's shape at all."

That is true, and it is useful. But the sliders are not the mesh. The sliders are a construction with a small number of parameters. A mesh that can hold KOTOR's shape says nothing about whether twenty named sliders can.

David saw this gap on 2026-11-23 at 11:54, on the eye: "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE." The eye curve construction has too few degrees of freedom for the shapes KOTOR has. No measure of the mesh would have found that.

The plan's rule 10 of section 8.2 says: "When local sliders match KOTOR less closely than tangled ones, that is not a reason to tangle them. It shows which sliders are missing." That is David's rule, from 2026-11-23 at 15:07. But the plan gives no procedure that finds the missing slider. Rule 10 is a sentence, not a step.

The fix is a second ceiling, between link 5 and link 7. I call it the construction ceiling.

- Take the construction as it stands, with every parameter it has, and with no ranges and no holds.
- For each of the 57 heads, fit the construction's parameters freely to that head's target, with the calibrated measure as the cost.
- Score the result with the calibrated measure, part by part, on all 57 heads.
- The gap between this fit and the free fit of link 5 is the construction's own ceiling. It is what no amount of slider naming, range setting or solving can recover.
- Draw the residual, which is the target minus the construction's best fit, per part, on the ten worst heads, as overlays and as cuts.

The construction ceiling gives a number for the confidence that section 8.1 asks for in words. David asked "are we confident the slider rebuild will be better than the :8801?" on 2026-11-23 at 15:44. The honest answer to that question is the construction ceiling of the new construction against the construction ceiling of the old one.

### 2.3 "Local" and "not opposed" are tests, not a way to build

Rule 1 of section 8.2 says: "Each slider moves only its own part, and fades to zero outside it. Measured as the share of its movement more than a set distance from its own part." Rule 2 says: "No two sliders push the same skin in opposite ways. Measured as the cosine between their movements, which must stay small."

Both are measured after the sliders exist. Neither says how a slider is built so that it passes.

The method that built the 2026-11-23 nose sliders is in the nose rebuild note, under "How it was built", step 4: "Each new slider is one point of the nose moved one way by 1 mm per unit. The rest of the skin follows by least squares over the 57 cleaned targets." That method is nonlocal by design. The least squares over 57 targets spreads every handle's movement to wherever the targets vary together. The note measured the result: "74% to 96% of its movement lies more than 6 mm from that point." The plan quotes that number in rule 1 as a failure and then lists the same `design.py` under its shared tools in section 11.2.

The method that worked is also in the notes. Nose round 2, which David called "the best system we've had on any feature so far" on 2026-11-19 at 23:26, "had 14 named sliders in five groups (root, bridge, tip, wings and base). Each was tied to one measure and built from smooth mirrored bumps on its own part of the nose" (guide, section 2, "One name, one main effect"). That is a construction rule, not a test.

The fix has two pieces.

The first piece is a construction rule. Each slider is a movement with a bounded support. The support is one named part of the zone, or a named piece of one, with a fade to zero over a stated distance at the part's boundary. Inside its support the movement may be learned from the 57 targets, as decision 50 allows. Outside its support it is zero by construction. With this rule, rule 1 is satisfied by construction and only needs to be checked, and rule 2 can only fail between sliders that share a support, which is a small, known list.

The second piece is the missing-slider loop, which gives rule 10 its procedure.

1. Solve all 57 heads with the current local sliders against the calibrated measure.
2. For each head and each part, compute the residual. The residual is the target minus the slider result, as a displacement on the part's vertices.
3. Over the 57 residuals of one part, find the largest common direction of movement. Principal components of the residual over heads give it. Draw the first component as a picture of the part moving, on the base head, at both ends.
4. Name it in plain words. If it cannot be named, it is probably two things, so split the part and go back to step 3.
5. If it can be named, make it a slider with the part as its support, and check it is not opposed to a slider already there.
6. Repeat from step 1 until the residual's first component is below the pass mark of the part's shape reading on every head, or until the component cannot be seen on the base head at either end. A component nobody can see is not a slider.

This loop is what "it shows which sliders are missing" means in practice. It also bounds the slider count, because the loop stops when the residual stops being visible.

### 2.4 "Done" is likeness only

Section 10.1 says a feature is done when "The calibrated measure says fine on all 57 heads, apart from the named broken target heads" and "David agrees, in viewer 2, next to KOTOR."

Decision 48 gives four tests of the sliders. The first is power, which the plan carries. The second is variety: "the slider-made heads keep KOTOR's variety, and faces sampled inside the ranges the KOTOR heads use are believable and differ from each other." The third is feel: "the user judges whether editing is fun." The fourth is nothing breaks. The plan's guards in section 9 carry part of the fourth. The plan carries none of the second or the third.

The roadmap's B1 and B2, variety and reproduce, say the same. B2 reads: "A fit that lands close to each KOTOR head is not enough on its own. Our fitted heads must differ from each other as much as the KOTOR heads do, and in the same ways."

David's own words on the split of labour are from 2026-11-19 at 20:26: "i'm very very bad at copying so that's why i wanted agents to be the ones to try and 'solve' to 'prove': 'if you had any talent, yes it would be doable with those sliders value' and so that proves the 'powerful' and the 'fun' i can judge on my own." On 2026-11-20 at 12:10 he gave feel feedback on the eye sliders: "the sliders don't feel amazing to use right now."

The fix is two more links, or two more gates on link 10.

- A variety gate. Sample heads inside the preset ranges, as decision 48 allows. Read them with the calibrated measure for breaks. Compute the spread of each shape reading over the samples and over the 57 presets, and compare both with KOTOR's spread of the same reading. The sampled heads must be clean, and their spread must be at least KOTOR's.
- A feel verdict. David moves the sliders in viewer 2 on a starting head and says whether each one does what its name says and whether the set is fun. This is his alone. The plan should name it as a gate so that no feature is called done without it.

### 2.5 Two meanings of "target", three of "fit"

The plan's words are not consistent, and David's own words are missing. This is treated in full in section 3 below. It belongs among the most serious problems because the plan's stated goal is that "Agents and David must use these words the same way", and the plan itself does not.

## 3. Vocabulary

### 3.1 What is wrong with the plan's words

- **Target** has two meanings in the plan. Section 3.2 has a bullet titled "Broken target heads, named." There, a target head is one of KOTOR's references. Section 7.2 says: "The targets are the shapes the sliders are fitted to, one per head." There, a target is a cleaned free fit. Section 7.1 speaks of pulling our vertices "onto KOTOR's surface" and the heading says "Ceiling test and targets", which reads as KOTOR again.
- **Fit** has three meanings. Section 3.2 says "KOTOR's own mesh, never our fit of it." There, a fit is our mesh deformed onto KOTOR. Rule 4 of section 8.2 says "Each range comes from the KOTOR fits." There, a fit is a set of solved slider values. Throughout, "fitted to" means the act of solving.
- **Proportion** is misused. Section 4.2 says: "Place, in millimetres, is the mean distance between our cut's line and KOTOR's in the head frame ... It is a proportion." A mean distance in millimetres is a gap. Decision 49 defines proportions as "where the feature sits and how big it is, as ratios of the face". The guide says: "A proportion is where the feature sits and how big it is, as a ratio or a named length." The plan's use contradicts both.
- **Calibration** clashes with the animation calibration of decision 62. Every rig brief already uses "calibration" for the learned skin weights and bone places. An agent reading "the calibration is stale" will not know which one is meant.
- **Overlap** and **overlay** are David's main words and the plan never defines them. He wrote "shape overlap at an horizontal slice" (2026-11-23 10:42), "area & shape overlap" (2026-11-23 00:13), "only via overlay you'll be able to convince me" (2026-11-23 00:14), "shape overlap of the nose to brow line as seen from the front" (2026-11-22 14:55), "good proportions/outlines to catch it" (2026-11-22 22:42), "SHAPE overlap as opposed to just plain size area" (2026-11-23 12:48). He also uses the word in two senses. Sometimes an overlap is the picture. Sometimes it is the number.
- **Construction** and **stand-in** are defined in the guide's own list of words and dropped from the plan's list. The plan uses "construction" throughout without defining it.
- **Zone** overlaps between features. Section 3.1 gives the nose's parts as "the nose below the nasion, the root's top from the nasion to the glabella, and the brow above the glabella." The brow above the glabella is also the brow feature's zone. Nobody owns the glabella. See section 8.1 below for what that cost this week.
- **Shape** is used in three ways. In 3.3 it is a thing compared after lining up. In 4.2 it is a number, "the same distance after the lining-up rule". In decision 49 it is "outlines from the front, the side and below, compared after position and size are removed". The plan should pick one.
- **Reading** is defined as "one number a measure produces for one head". But readings in 4.2 are per cut, and in 5 they are per part. The definition needs the part.

### 3.2 Proposed definitions

These replace the list "Some words used throughout" at the top of the plan. They are written so that each word has one meaning and so that David's words are the main ones.

**The two sides**

- **Reference.** KOTOR's side of a comparison, for one head and one feature. The feature sheet says exactly what the reference is. It names the mesh, the triangles kept, the texture, whether the head is bald or haired, which parts are hidden, and whether the mesh is subdivided. A reference is never our fit of KOTOR. For the 21 haired heads the reference is the bald reference of decision 71.
- **Live.** What viewer 2 shows by default today on port 8765.
- **Candidate.** A version of our head that is not live, served on its own port.
- **Base head.** Our head with every slider at its default.

**Places on the head**

- **Feature.** One part of the head that has its own sliders. The nose, the eye opening, the lid piece, the brow and the lips are features.
- **Zone.** The skin a feature's measure reads. A zone may be wider than the skin the feature's sliders move.
- **Part.** A named piece of a zone, bounded by landmarks. A part belongs to exactly one feature. Where two features meet, the feature sheets name which one owns the boundary landmark and the skin on each side of it.
- **Landmark.** A point found on each head by a rule read on that head's own mesh. The nasion is the deepest point of the middle profile near the eye line. The glabella is the most forward point above the nasion. A landmark is never a fixed distance in millimetres.
- **Neighbour.** A feature whose zone touches this feature's zone.

**What is measured**

- **Place.** Where a feature or a part sits in the head's frame, as a distance in millimetres from a landmark, or as a mean two-way distance between two lines in the head's frame. A place is a gap, not a proportion.
- **Size.** How big a feature or a part is, as a length in millimetres or an area in square millimetres.
- **Proportion.** A ratio of two lengths, or a length divided by a face length such as the distance between the eye centres. A proportion has no unit.
- **Shape.** What is left of a line, an outline, an area or a surface after place and size are taken out, and after tilt is taken out where the feature sheet says so. A shape is compared only to another shape lined up by the same rule.
- **Line-up rule.** The feature's written rule for what is taken out before shapes are compared. It names the centre, the scale and its limits, and whether tilt is taken out. The eye opening's rule is "moved to its own centroid and scaled to the same area". The nose slices' rule is "scaled about the front point to KOTOR's size, held between 0.75 and 1.33".
- **Overlay.** A picture of our line, outline or area drawn on KOTOR's after the line-up rule. An overlay is what David looks at. An overlay that is not lined up by the rule the number uses is a wrong picture.
- **Overlap.** The number read from an overlay. For an area it is the share of KOTOR's area where only one of the two shows the feature, so that zero is a perfect match. For a line it is the two-way mean distance between the two lines after the line-up rule. "Shape overlap" and "area overlap" name which line-up rule was used. Area overlap takes out place only. Shape overlap takes out place and size.
- **Cut.** The line where a plane crosses the skin, read from the front-most skin at each height, and seen side-on. A vertical cut is a plane parallel to the middle plane. A horizontal cut is a plane parallel to the eye line.
- **Outline.** The edge of a feature as seen from one of David's views, as viewer 2 renders it.
- **Kink.** A bend of our line sharper than any bend of the same kind in KOTOR's line within 2 mm, after both are smoothed alike.
- **Reading.** One named number for one head and one part. "Root top kinks" is a reading. A reading has a name a person understands and reads one thing.
- **Measure.** The set of readings a feature sheet picks, with their line-up rules, their wobbles, KOTOR's spreads and their pass marks. A feature has one measure.
- **Wobble.** How much a reading moves when nothing a person notices changes. It is read as a KOTOR head's left side against its own mirrored right side, and as the same cut moved 0.5 mm.
- **Spread.** How much a reading moves between two different KOTOR heads. A reading is usable when its spread is several times its wobble.
- **Pass mark.** The value of a reading that separates fine from a bit off, and a bit off from broken. A pass mark is set from David's ratings, never invented. A pass mark inside the wobble is void.
- **Rating.** David's blind verdicts on a rating page. The word replaces "calibration" for this step, so that it cannot be confused with the animation calibration of decision 62.
- **Known miss.** A head David rated worse than the measure did, written down with the reason and with David's view on whether it matters.

**What is built**

- **Free fit.** Our mesh pulled vertex by vertex onto a reference, with only a penalty on bending and no sliders. A free fit is an upper bound on what the mesh can reach.
- **Target.** The shape one head's sliders are solved toward, built from that head's free fit and cleaned. A target is scored with the measure at every step that makes it. The word is never used for a KOTOR reference.
- **Construction.** The code that turns slider values into mesh, such as the eye opening built from a curve on the eyeball.
- **Construction ceiling.** The construction's parameters fitted freely to each target, with no ranges and no holds, scored with the measure. It is the best the construction can do.
- **Slider.** One named control with a range, a default, a hint and a support.
- **Support.** The skin a slider may move. It is one part or a named piece of one, with a fade to zero over a stated distance.
- **Solve.** Finding the slider values that bring one head's readings closest to its reference, within the ranges and under the guards.
- **Preset.** The solved slider values for one KOTOR head. The word replaces "fit" in this sense. "The KOTOR presets set the ranges."
- **Stand-in.** The head built from a preset. It is what David sees next to KOTOR in viewer 2.
- **Residual.** The target minus the slider result, as a displacement on a part's vertices, after a solve.

**How the work runs**

- **Link.** One step of the chain. **Gate.** The test a link must pass before the next link starts.
- **Feature sheet.** The written answers, in the feature's note, to every question of section 3 of the plan.
- **Guard.** A check that something else did not get worse, on every head, with decision 72's tolerance.
- **Verdict.** David's answer on a stand-in in viewer 2 next to KOTOR. A verdict is on one feature at a time.

## 4. Measuring 3D shape from first principles

David's complaint that started this plan is that the agents "kept glossing over matching the 3D shapes" and fell back on millimetre averages and front outlines. Cuts in two directions, placed at landmarks, are the right main tool, and David proposed them himself on 2026-11-23 at 10:42 and 10:46. Three things a person who matches 3D shapes for a living would use are missing or weak.

### 4.1 Compare the shading, not only the geometry

The plan spends a whole bullet of section 3.2 on "Smooth or faceted", and lists it as open question 1 in section 12. The question exists because the plan reads KOTOR's geometry while the game shows smooth-shaded facets. The brow slices note found that reading KOTOR's folds on its raw mesh wobbles by 22 to 40 degrees at the 95th percentile when the mesh is subdivided, and warned that "the subdivision invents a smooth surface" that "has to be checked against the pictures first".

A sculptor or a 3D modeller who has to match a reference compares the two objects under the same light from the same camera. What David sees in viewer 2 is shading. Shading is a function of the surface normal. So the reading closest to what David sees is a comparison of rendered normals.

The reading would work like this. Render our head and KOTOR's head in viewer 2, from each of the feature's views, with the hair off, with the same camera and the same ortho frame, writing the normal at each pixel instead of a colour. KOTOR's normals come out exactly as the game shades them, smooth across facets, because viewer 2 already applies the smoothing a player sees. Line the two normal pictures up by the feature's line-up rule. The reading per part is the mean angle between our normal and KOTOR's over the part's pixels, and the largest angle. This reading needs no subdivision choice. It sees dents, soft dips and craters that no cut happened to cross. It sees the "dark horizontal band across the top of the root on pmha04 and Bastila" of the nose rebuild note, which is a band of normals pointing the wrong way. It fails where a cut fails, on skin that folds over skin, so cuts stay as the second reading.

### 4.2 Crest lines instead of cut-dependent kinks

The kink reading is a bend on one cut. The nose rebuild note sets its pass marks "summed over the 13 cuts". Change the cut spacing from 2 mm to 1 mm and the sum doubles. Change the cut direction and a crease parallel to the cuts disappears. The brow slices note found that the horizontal soft dips on Bastila, Commoner A female and pfha02 were missed by vertical cuts for this reason.

A sculptor reads ridge and valley lines. On the nose these are the bridge ridge, the alar crease where the wing meets the cheek, the columella's edge and the crease at the root. These lines exist in 3D, independently of any cut or view. They can be extracted on both meshes as the lines where the surface's largest curvature peaks, which are called crest lines or feature lines in geometry processing. On KOTOR's mesh they are read after the same smoothing the renderer applies, so facets do not invent them.

The reading per part would be the set of crest lines on ours and on KOTOR's, and two numbers. The first is the two-way distance between the paths of matching lines after the line-up rule. The second is the difference of sharpness, which is the curvature along the line. An extra line on ours with no match on KOTOR's within 2 mm is a crease. A missing line is a missing feature, which the plan keeps separate in section 4.2. This reading does not change when the cut spacing changes.

### 4.3 Shape type at matched points

David's complaints are often about the type of a surface, not its distance. On 2026-11-21 at 08:43 he wrote "there's a concave cavity for the eyes now in male C4, in kotor models the curves are mostly convex and smooth." On 2026-11-22 at 21:48 he said Bastila's and comm_a_f's openings "are cup". On 2026-11-23 at 14:48 he saw "a literal crater at the top of his nose" on pmha04. On 2026-11-21 at 17:28 he saw that "male A2 & A4 still have caveman like sunkhole below the brows". Each of these is a place where KOTOR's skin is a dome or a gentle slope and ours is a pit or a saddle.

Geometry has a number for this. The shape index, built from the two principal curvatures, says whether a point is a dome, a ridge, a saddle, a valley or a pit, on a scale from minus one to one. Sample it at points placed by landmarks on both heads, after the same smoothing the renderer applies. The reading per part is the share of sampled points whose type differs from KOTOR's by more than one step, and a picture of them. This reading catches the soft dips that the plan leaves "unmeasured until David says they matter" in section 4.2, because a soft dip is a dome turned into a saddle, whatever its depth in millimetres. On the soft dips themselves, note the correction from the coordinator: David did say of those three heads "that might be fine tbf", so whether they matter is still his call, but the reading should exist so the question can be asked with a number.

### 4.4 Areas are readings too

The eye opening is an area, not a line. The eye opening note reads it as an area overlap, with the opening "moved to its own centroid and scaled to the same area" and the score "the share of KOTOR's area where exactly one of the two shows eye". David accepted the method and asked only that the lids be removed from both sides. Section 4 of the plan lists cuts, outlines, proportions, symmetry, folds, relations, paint against shape, gaps and depth maps. It does not list area overlap. It should, with the line-up rule written next to it.

### 4.5 Readings must combine into one verdict per head

The plan never says how several readings become one verdict for a head. Section 10.1 says "the calibrated measure says fine on all 57 heads", but a measure is a set of readings with separate pass marks. The rule should be stated. A head is fine on a feature when every kept reading of every part is under its fine mark. A head is broken when any reading is over its broken mark. Otherwise it is a bit off. The worst reading names the fault.

## 5. The slider half

Beyond sections 2.2, 2.3 and 2.4 above, these points apply to sections 7 to 9 of the plan.

### 5.1 The guards drop decision 72's tolerance

Section 9 says a new construction or preset ships "only when each head passes: no worse than before on the other zones' readings". Decision 72, as amended on 2026-11-22, says: "A head may read worse on a measure by up to 2% of that measure's own pass mark, and a check may pass KOTOR's own value by up to a quarter of a millimetre, as long as nothing turns a triangle and the result is better everywhere else." David added that tolerance after the mouth's width repair "was blocked by two hundredths of a millimetre". The plan's guards as written would block it again. The guard must carry the tolerance and the rule that "every fold report names the heads that took the tolerance and by how much".

### 5.2 Rule 1 forbids the global sliders of decision 47

Rule 1 says "Each slider moves only its own part, and fades to zero outside it." Decision 47 says: "A few sliders are global, such as face length, and those move every feature." Rule 1 needs an exception for a named list of global sliders, with the rule that a global slider moves every feature in the same way on every head.

### 5.3 Rules 4 and 5 are right, and need the variety margin

Rule 4, "Ranges from the fits, safe alone", and rule 5, "Ends repaired, not capped", match decision 2 and David's words of 2026-11-19 at 22:13. Decision 48 adds that "The ranges may be widened by a margin if more variety is wanted", and David said on 2026-11-19 at 20:31 "we might allow +/- x% tho on the max/min if we need more variety". The plan should carry the margin.

### 5.4 The solve needs the residual as its diagnostic

Section 9 says "The solver is held to the calibrated readings, and to the guards below." It gives no diagnostic for a solve that cannot reach a head. The residual of section 2.3 is that diagnostic. Every solve report should draw the residual's first component per part on the worst ten heads.

### 5.5 The plan does not say what happens when David disagrees at link 10

Section 10.1 requires both the measure and David to say fine. It does not say what to do when the measure says fine and David says broken. The memory note `measure-before-fixed.md` says that David's disagreement is first a measure failure, not a slider failure. The plan should say: when David's verdict at link 10 disagrees with the measure, the feature goes back to link 3, a reading is added or fixed, the rating is repeated on the heads David named, and only then does the slider work resume.

## 6. Requirements David stated that the plan misses or gets wrong

- **A cut wherever a slider acts.** On 2026-11-23 at 10:42 David wrote: "I think we're missing a shape overlap at an horizontal slice at the tip level for our nose. And i think we might do well to have such slices at many points along the nose, basically everywhere we have sliders." Section 4.1 places cuts by landmarks and by spacing. It never requires a cut through every place a slider acts. Both rules are needed.
- **Nostril holes as outlines.** On 2026-11-21 at 23:04 David wrote: "on pmhc04 one thing missing is like the 'height' of the nostril, not in position but in actual size ... We probably need outlines from top & bottom aswell i think, with the shape of the hole of the nostrils included i think." Section 4.9 says only that surface gaps fail "where KOTOR has no skin, such as its open nostrils". A hole has an outline, and that outline is a shape. The nose rebuild note's first open item, Dorak's nostril ends, is open because "there is no KOTOR skin to pull the nostril sill onto". The hole's outline from below is the reading that would set that handle.
- **Whole-silhouette overlays.** On 2026-11-22 at 16:25 David wrote: "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose, and i don't see that." Section 4.3 speaks of "the edge of the feature as seen from one view". The silhouette of the whole face from the front, from the side and from three quarters is a reading in its own right, because it shows how features join.
- **The skin round the opening is part of the eye's shape.** On 2026-11-21 at 13:23 David agreed with the sentence "matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped" and wrote "that's exactly what i want". The eye opening measure reads only the painted island. The plan's section 3.2 makes the texture island the reference for the eye opening and says nothing about cuts through the skin round it. Both are needed.
- **The closed lid's edge, and the camera angle at which it lines up.** On 2026-11-22 at 16:45 David wrote: "closed, when the camera looks at the edge of the eyelids, it should basically draw a line from inner to outer corner ... And noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure." Section 3.4 quotes the first half. It should state the second half as a reading, because it is a measure David designed.
- **Feel and variety**, as in section 2.4.
- **Pictures inline and the viewer URL every time.** On 2026-11-22 at 16:09 David asked for "links to pictures inline with your paragraphs", and at 16:38 "please re-give me url for the viewer each time". Section 10.2 has both. Good.

## 7. Rules that conflict with the roadmap's decisions or the guide

- Rule 1 against decision 47's global sliders, as in 5.2.
- Section 9's guards against decision 72's tolerance, as in 5.1.
- **No prototype gate.** The guide's section 5 "A prototype gate before a full build" has three steps. Step 1 builds "a prototype on code that viewer 2 does not use", sets "its values by hand on pmhc04, Bastila and a few other heads", and has "two blind judges compare it with KOTOR and live". Step 2 builds fully "only when the prototype is a clear win on both pmhc04 and Bastila". The guide's checklist steps 6 and 8 repeat this. The plan's chain goes from link 6, targets, to link 7, construction and sliders, with no prototype and no judges. Dropping the judges may be right. The guide itself records in section 7 that "Fable judges chose by position on every stacked sheet in two conversations". But the plan must say that it drops them and why, and say what replaces the step 1 gate. The construction ceiling of section 2.2 can replace it, because it answers the same question with a number instead of a judge.
- **Section 11.1 against parallel work.** Section 11.1 says: "The nose goes through all ten links before any other feature starts a new round." The roadmap's section "Working in parallel on the head" exists so that several features run at once. On 2026-11-22 David ran the lid, the lips, the brow, the nose and the eye opening at once, and on 2026-11-23 at 12:51 he took the nose into the main session alone (memory note `nose-owned-by-david.md`). Links 1 to 4 of the plan touch no sliders and no shared code. They can run on every feature in parallel while the nose goes through links 5 to 10.
- **Section 12 against one feature at a time.** Section 12 puts six questions to David in one list, across the nose, the eye and the order of features. Decision 26 in the roadmap's "For agents" and the memory note `one-feature-at-a-time.md` say "Never ask David about two features in one message." The questions should go on the board and be asked one feature at a time.
- **Section 5's check 2 replaced by the rating.** Section 5 says "It sees what David sees. This is now done by calibration (section 6), not by the agent's judgement." Decision 49 says "the step the user first notices becomes the pass mark." The plan keeps the intent. But with a single-question rating page, check 2 is run on cleanliness only. See section 2.1.

## 8. Failures from the last week the plan would not prevent

### 8.1 Two features sharing skin

The nose rebuild note says that taking the root from the free fit "moves the brows by up to 3.86 mm on 20 heads", and that "Carth's root also sits in front of the skin between the brows, which is 2.5 mm too far back on Carth and on 4 other heads ... That is the brow slider 'Brow between the eyes', not the nose." The root's top and the brow slider both own the glabella. Section 7.3 says "A target may change only its own zone." But section 3.1 puts "the brow above the glabella" inside the nose's zone, and the brow feature's zone covers the same skin. With two owners, the seam between them is where the crease appears, as the note says: "The crease at the brow line was the seam between a part that moved and a part that was held still." The feature sheet must name the boundary landmark, say which feature owns it, and say which feature may move the skin on each side of it.

### 8.2 A measure that passes the four checks and still misses what David sees

This happened on 2026-11-23 twice. The nose rebuild note says the root was called fixed twice "at port 8801" while David saw it "completely fucked on pmha04 & old_a_m". The plan's answer is the rating page. With a single-question page, the same failure can recur in the other direction, as section 2.1 explains. A head can be rated fine while its shape is wrong.

### 8.3 A construction with too few controls

The eye curve has ten handles. David said on 2026-11-23 at 11:54 that "our curve has one control, kotor seems to have 3". The eye opening note says "What the handles cannot reach is KOTOR's pointed tips." Every measure gate in the plan would have passed before this was found at the solve. The construction ceiling finds it before any slider is named.

### 8.4 The lid's outer wing, four times

David wrote on 2026-11-23 at 00:00: "the agent CONSISTENTLY can't see to make the outer wing for some reason." The lid closing note's own lessons say "Every judgement was made too small and on too few heads. This conversation looked at 4 to 6 heads in 360-pixel tiles." The plan's section 10.2 fixes the pictures. But the deeper failure was a construction whose closed shape "reads as a tent with flat sides meeting at a sharp point" (roadmap board, item 1). Section 8.1's "Build from what the feature really is" covers it in words. The construction ceiling covers it with a number: a cone fitted freely to a dome has a visible residual.

### 8.5 Stand-in heads that differ from viewer 2

Section 9's "Solve on what viewer 2 builds" prevents this one. Good.

### 8.6 Confidence stated without a number

David asked on 2026-11-21 at 10:52 area "Do we have any confidence THAT will work? we keep trying stufff that don't" (quoted in the guide), and on 2026-11-23 at 15:44 "are we confident the slider rebuild will be better than the :8801 ?". Section 8.1 asks the agent to "Say how confident you are, and why, before the rebuild." Without the construction ceiling, that is an opinion. With it, it is the gap between the old construction's ceiling and the new one's.

## 9. Rules that cost too much for what they buy

### 9.1 Rule 6, every end and every pair corner on 57 presets

Rule 6 says: "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets, open and closed where the eyes are near. Read with the measure and drawn as close-ups." For 20 sliders there are 40 ends and 190 pairs with 4 corners each, which is 800 settings. On 58 heads, from 5 views, open and closed, that is about 464,000 close-ups. Nobody will look at them, and the measure run over them is hours of compute per feature.

The cheaper version keeps what the rule is for. The middle of a range is clean, and the faults live at the ends and the pair corners. So read both ends of every slider on the base head and on the five presets whose value is nearest each end. Read pair corners only for pairs whose supports overlap, which the locality reading of rule 1 gives for free, and only on the base head and the three presets that use both sliders most. Draw close-ups only where the measure flags a fault. That is a few hundred pictures per feature.

### 9.2 Fifty-seven pictures in front of David

Link 2's gate is "Pictures of the bare reference on all 57 heads." Section 10.2 says "Every head that changed is shown, at a size where faults are visible." Both put 57 pictures in front of David per step. He said on 2026-11-19 at 22:13: "you're gonna need another way to ask me than showing me everything all at once." The agent looks at all 57. David gets the heads the agent is unsure of, the ten worst by the readings, and one blind rating page.

### 9.3 One rating per feature and per kind of fault

Section 6 says "One rating per feature and per kind of fault. A pass mark set on the root's kinks says nothing about the lid's shape." That multiplies pages. One two-question page per feature, as in section 2.1, rates cleanliness and likeness at once for every reading of the feature. A short page is repeated only after a big change of the construction, as section 6 already says.

### 9.4 Another agent reviews every feature sheet

Link 1's gate is "Another agent reviews it against this proposal." This is cheap and worth it, because the review found that most of failures 2 and 3 "came from a choice nobody wrote down". Keep it.

## 10. Claims in the plan that are false or softened

- **"KOTOR's heads sit up to 1.45 mm off our midline"** (section 3.2). The brow slices note says "KOTOR's heads sit off our frame's middle by a median of 0.5 mm and at most 2.9 mm", measured by the eye centres. I searched the nose symmetry note and the nose slices note and found no 1.45 mm offset. The only 1.45 in the symmetry note is "Elder A male (1.45 mm)", a wing width loss, which is a different thing. The claim is unsourced and the brow slices number is twice as large.
- **"Subdividing changed the sharpest folds by 22 to 40 degrees at the 95th percentile, which is close to the spread between heads"** (section 3.2). The brow slices note's table gives the fold's spread between two heads as a median of 3.1 to 14.4 degrees per cut. The subdivision wobble at the 95th percentile is 8.4 to 40.1 degrees. The note's own verdict is: "Against subdivision it passes at the median by only 1 to 2 times, and it fails at the 95th percentile." The plan turns a failed check into "close to the spread".
- **"On 2026-11-23 it showed that 'the mesh is not the limit'"** (section 7.1). The nose rebuild note says the ceiling test "scores the result with the shape-only slices". Those slices are the old measure, which the plan's own failure 2 says "read only the front-most outline" and was blind to the root between the inner corners. The ceiling test has not been scored with a calibrated measure. Section 7.1's rule is right, but its evidence is not yet the proof it claims.
- **"David said it three times in four days"** (failure 4). He said it at least six times: 2026-11-19 at 20:31, 2026-11-21 at 08:09, 2026-11-22 at 16:49 ("the SHAPE of the mouth"), and on 2026-11-23 at 00:14, 11:54 and 12:48. The undercount is harmless. The plan should quote the 2026-11-23 15:07 message, which is the brief for this whole plan: "we need good zone measures first, otherwise we will never be able to create good sliders."
- **"Soft dips stay unmeasured until David says they matter"** (section 4.2). The coordinator notes that David did say of those three heads "that might be fine tbf". The plan's wording is consistent with that. But a reading that cannot see them means the question cannot be asked with a number, as section 4.3 above explains.
- **The stage table** (section 7.2), live 43, 11, 3; free fits 41, 13, 3; cleaned targets 37, 7, 13; sliders 35, 18, 4, matches the nose rebuild note.
- **The 0.70 rank correlation**, **44 of 45 on check 3 for the root's top shape**, **the `kotor_skin` mask dropping pmhc04's lower lid**, **the 27 proportions on pmhc04**, **the eye tilt moving the corners** (2026-11-20 12:10), **"eye: male/female" reading wrong as a slider** (2026-11-22 21:13), **"re-tweak them … rather than just cap them"** (2026-11-19 22:13), and the quotes of nose round 2 (2026-11-19 23:26), the eye curve ("some are really really good", 2026-11-21 17:28), the skull refit ("yes way better", 2026-11-21 21:53) and the nose rebuild ("way way way better", 2026-11-23 14:21) all match their sources.
- **"David counted '10 loops on noses'"** matches 2026-11-23 at 12:48: "i keep having 10 loops on noses. I'd really want to just finish up."
- **The calibration page URL** `https://claude.ai/artifact/KguvUKgarkhE1dc46fTYJJ` is not in the nose rebuild note, which gives `http://127.0.0.1:8801/zone/`. David asked at 15:36 for "a sonnet sub-agent to build me an artifact". The artifact is plausible but I could not verify its address.

## 11. Things found while reading that did not fit the short report

### 11.1 David's own words for what "matching the shape" means

Across the week David defined the goal several times in his own words. The plan should carry these as the definition of the goal, before any rule.

- 2026-11-18 at 17:51: "Our new goal will be 'let's have a slider system that's able to reproduce every faces in kotor!' so that we will match the style of the original game."
- 2026-11-18 at 21:57: "i don't understand why it's so hard to create a 'feature' likeness on each nose, eyes, lips, ..."
- 2026-11-19 at 15:15: "the bar to clear is: My starting heads look as smooth. When i edit my slider, they stay smooth. Editing my slider, i can mostly re-create every kotor faces."
- 2026-11-19 at 20:31: "what's important for 'is it powerful' is can it hold proportions and shapes. hences why i split into 'Can it make this nose' / 'can it make those eyes'."
- 2026-11-21 at 13:02: "What i really wanna achieve is being able to design the same shape of eyes as kotor's."
- 2026-11-21 at 13:23: "matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped. => that's exactly what i want."
- 2026-11-23 at 15:49: "it was very clear from the very begining what i meant by 'matching the shape' but the agents kept glossing over matching the 3D shapes."

### 11.2 David's working rules that the plan should state as rules, not reasons

- "we don't need subjectivity yet, we need measurements" (2026-11-21 21:20). The plan has no judges, which honours this. It should say so.
- "if a convo is launched to do x, no need to ask 'shall i do x now?'" (2026-11-20 23:29). A conversation on a link does the link without asking.
- "i'm happy with the implementations after the brainstorming/measurement having 2 to 3 loops maximum" (guide, section 5). The plan has no loop limit on links 7 to 9. It should carry the guide's limit of two to three loops and then a stop for David.
- "if context >600k, kill old and use new convo" (2026-11-22 16:45, now decision in "For agents"). The plan's section 11.3 should say it.
- "sub-agent only to actually judge results" (2026-11-21 18:04) and "conversations build, sub-agents only judge" (guide). The plan's link 1 gate uses a sub-agent to review a sheet, which is reading, not building, and is allowed.

### 11.3 The lid's measures were all read from the front

The roadmap board records, for the upper lid, that "both of the step's measures, the edge step and the jut, are read from the front, so the solve optimised the front view and nothing constrained the shape from any other angle." The memory note `close-up-checks.md` turns this into a rule: "When every measure of a feature shares one camera, that camera is a blind spot." The plan's section 3.5 lists the views for pictures. It should also require that the readings themselves come from at least two cameras or from cuts in two directions, so that no feature's measure shares one camera.

### 11.4 The eye opening note withdrew its own verdict after David's review

The eye opening note contains a section "Correction after David's review" that withdraws the verdict "the staring look is the dome on top" because the comparison had KOTOR's lid pieces on. David caught it at 00:12 on 2026-11-23: "I don't understand why you're giving me sheets with the eyelids. You're supposed to give eye opening, so you're supposed to remove eyelids from both ours and kotor's, aren't you?" The plan's section 3.2 bullet "Parts switched off, on both heads" is the right rule. The feature sheet's review at link 1 is where this would have been caught, because the brief said to hide the lids and the agent did not.

### 11.5 "Values don't mean much"

On 2026-11-22 at 20:44 David wrote: "on values alone i'd be inclined to say yes, but values don't mean much, so if you think it's a non question, tell that to the convo, otherwise show me comparisons." The plan quotes "values don't mean much" in section 10.2. The rest of the sentence matters too. David is willing to let the agent decide a non-question on numbers. He wants comparisons only when there is something to see. The plan should allow an agent to settle a change that the measure calls a clear non-question without a picture to David, and to send a picture when it is not.

### 11.6 David's view of the sliders as a human

On 2026-11-19 at 22:10 David wrote eight lines about nose round 1's sliders as a human, such as "width at the wings changes the curve (from the side) and how flat the nose is aswell" and "shape 2 is hard to describe". This is the feel test of decision 48 in practice, and it is the kind of answer the plan's link 10 should ask for. One line per slider, in his words, on what it does and what it also does that it should not.

### 11.7 The free fit's slide along the skin

The nose rebuild note says "The fit's slide along the skin is arbitrary, and it folds triangles once fits are mixed." A free fit that only penalises bending lets vertices slide along the surface. Two free fits of two heads then put the same vertex at different places on the same shape, and any slider learned from both inherits the slide as a fake movement. The cleaning step fixed some of it and broke ten heads. The plan's section 7.1 should add a penalty on slide along the surface, or a rule that vertices move along their own normal only, so that the targets agree on where each vertex sits before anything is learned from them.

### 11.8 How David wants to be asked

On 2026-11-23 at 15:36 David wrote: "dude please send a sonnet sub-agent to build me an artifact on the 'what i need from you' and don't be too verbose there, i don't get wha you're asking me." The plan's section 6 has "Short text. One sentence on what to look at." That rule is right and should apply to every question put to David, not only rating pages.

## 12. Summary of changes to make to the plan

1. Replace the single-question rating page with a two-question page, cleanliness on our head alone and likeness as a pair against KOTOR.
2. Add a construction ceiling between link 5 and link 7, and use it as the number behind every confidence statement.
3. State the construction rule that every slider has a bounded support, and add the missing-slider loop as the procedure behind rule 10.
4. Add the variety gate and the feel verdict of decision 48 to "done".
5. Replace the list of words with the vocabulary of section 3.2 of this review, with one meaning per word and David's words overlay and overlap defined.
6. Add rendered normals, crest lines, shape type and area overlap to the menu of readings, and state how readings combine into one verdict per head.
7. Carry decision 72's tolerance in the guards and decision 47's global sliders in rule 1.
8. Name the owner of every boundary landmark and the skin on each side of it in the feature sheet.
9. Require a cut wherever a slider acts, hole outlines for the nostrils, whole-silhouette overlays, and cuts through the skin round the eye opening.
10. Cut rule 6 and the 57-picture gates down to what someone will look at.
11. Let links 1 to 4 run in parallel across features while the nose goes through links 5 to 10.
12. Correct the 1.45 mm claim, the "close to the spread" claim and the evidence for "the mesh is not the limit".
