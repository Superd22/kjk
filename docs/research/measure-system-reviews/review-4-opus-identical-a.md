# Review of the head measure system proposal (Opus, identical brief A)

Written on 2026-11-23 by an adversarial reviewer, for David.

The plan reviewed is `docs/research/2026-11-23-head-measure-system-proposal.md`. Line numbers in this review refer to that file.

The reviewer changed nothing in the repository. This file is the only file it wrote.

## 0. What this review read

The reviewer read the whole plan.

The reviewer extracted every message David typed in the kjk conversations changed in the last six days. There were 160 top-level transcripts and 1,359 typed messages. The reviewer read every message from the head conversations in full or in large part. These were the conversations `530a0352` and `ef0788b6` (2026-11-17), `f219be06` (2026-11-18), `10035d93`, `323ce000` and `c3910254` (2026-11-19), `78e955ef`, `7774edf4`, `21573d6d`, `39bc57ae` and `c0e6bd7c` (2026-11-20), `fa94c09e` and `52003e36` (2026-11-21), `27038a75`, `4706ac25`, `b2b54de2`, `f67bafb9` and `e5dc5cb7` (2026-11-22), and `6d717032`, `c59ede31` and `25f13f40` (2026-11-23).

Most of the other head conversations were started by an HQ with a brief. In those conversations David typed little or nothing.

The reviewer also read the assistant text of the measure-system conversation (`25f13f40`) between 15:20 and 16:00 on 2026-11-23. That is where the plan was drafted.

The reviewer read these documents:
- The roadmap's "For agents" rules, its sections A and B, and decisions 1 to 77. The file is `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`.
- The whole measures guide, `/Users/david/perso/kjk/docs/research/2026-11-21-head-measures-and-sliders-guide.md`.
- The whole nose rebuild note, `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`.
- Parts of the brow slices note, `/Users/david/perso/kjk/.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`.
- Parts of the lid closing note, `/Users/david/perso/kjk/.claude/worktrees/lid-closing/docs/research/head-notes/kjk-lid-closing-2026-11-22.md`.
- Parts of the nose symmetry note, `/Users/david/perso/kjk/.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-symmetry-2026-11-23.md`.
- The memory index in `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/MEMORY.md`.

## 1. The verdict

The main question was this. If we follow this plan, would we finally have a system that leads to good sliders?

The answer is no, not as the plan is written today.

The plan is a good set of gates. Its gates would stop agents from calling broken work fixed. That was the most frequent failure of the last week, so the gates are worth keeping.

But gates only catch failures. They do not produce success. The plan is missing the two things that would produce success.

The first missing thing is a definition of 3D shape that matches what David means. The plan's "shape" reading is still a distance in millimetres. Its only reading that agrees with David detects defects. It does not measure likeness.

The second missing thing is a method for building sliders. The plan lists ten tests that sliders must pass. It never says how to build sliders that pass those tests and still reach KOTOR's heads. The nose note of 2026-11-23 shows that building the sliders is exactly where the root's top broke.

Section 2 explains these two problems in detail. The other sections cover the vocabulary, the slider half, the missed requirements, the conflicts, the failures not prevented, the costs and the false claims.

## 2. Where the chain from measure to sliders still fails

The plan's chain is measure, then targets, then sliders, then solve, then David's verdict. It is drawn in section 2, at lines 72 to 83. The chain can fail at three places even if every gate is followed.

### 2.1 The calibrated reading detects faults, and does not measure likeness

The plan's proof that calibration with David works is the root-top kink reading. Line 214 says:

> "**Kinks** are the bends of our line that are sharper than any bend of the same kind (crease or ridge) in KOTOR's line within 2 mm. Both lines are smoothed alike first. This is the reading that agreed best with David on 2026-11-23, with a rank correlation of 0.70, and it put his three broken heads at the top."

A kink counts a bend in our line that KOTOR's line does not have. It is one-sided by design.

So a perfectly flat, featureless root scores zero kinks. A root with no character at all would pass as "fine".

This means the kink reading answers one question only. Did we add a crease that KOTOR does not have?

It cannot answer the question that matters for likeness. Did we copy KOTOR's shape?

The rating page of 2026-11-23 asked David to look at faults. The assistant's instruction on the page was "compare our skin between the inner corners of the eyes with KOTOR's, then click 'Broken', 'A bit off' or 'Fine'" (conversation `25f13f40`, 2026-11-23 15:37). The heads David called broken were pmha04, old_a_m and Terena Adare. Those three heads had craters and creases. So David was rating defects, and the reading that agreed with him was a defect reading.

On the same page, the plan's own "shape" reading agreed with David at only 0.29. The place reading agreed at 0.19. The nose kinks agreed at 0.22. These numbers are in the nose rebuild note, under "Calibration result (2026-11-23)".

The plan presents this as a success for calibration. The other way to read it is that the plan's definition of shape does not match what David sees. The plan does not discuss that reading of the result.

What the plan should say instead. Calibration must be run separately for two kinds of reading. One kind detects defects, which are things no KOTOR head has. The other kind measures likeness, which is how close we are to one specific KOTOR head. A feature is only proven when both kinds have a calibrated reading. Today the nose has a calibrated defect reading for one part and no calibrated likeness reading at all.

### 2.2 The plan's "shape" is still a millimetre average

Line 213 defines shape this way:

> "**Shape** is the same distance after the lining-up rule of section 3.3 is applied."

The "same distance" is the place reading of line 212. That reading is "the mean distance between our cut's line and KOTOR's in the head frame". So shape is a mean distance in millimetres, taken after a shift.

That is the kind of number David has rejected three times. The plan itself quotes him at lines 44 to 46. The quotes are these:
- 2026-11-19 at 20:31, conversation `323ce000`. "they gave me mm differences but we never proved we were measuring the right things. Hence why i proposed at some point 'outlines'."
- 2026-11-21 at 08:09, conversation `fa94c09e`. "it's not just about a number, it's mm^2 but of the right SHAPE, like that's what the human sees, shape."
- 2026-11-23 at 11:54, conversation `4706ac25`. "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE."

Taking the mean distance per cut instead of over the whole surface does not change what it is. It is still an average gap.

David's own descriptions of shape faults are about structure. They are not about distance. These are his words:
- "our curve has one control, kotor seems to have 3" (2026-11-23 11:54). That is a count of bends.
- "bastilla lower lip's end is concave, ours is convex" (2026-11-22 16:49, conversation `4706ac25`). That is the sign of a bend.
- "Notice that bastilla's and comm_a_f are cup by the way" (2026-11-22 21:48). That is a surface class.
- "005 lower lips ends are convex where they look concave both in the picture and the outline" (2026-11-18 14:51, conversation `f219be06`). That is the sign of a bend again.
- "Kreia & bastilla for example have fucking dimples near the tip" (2026-11-22 20:57). That is a surface class.
- "there's a literal crater at the top of his nose" (2026-11-23 14:48, conversation `6d717032`). That is a surface class.
- "the outer corner shape seen from the profile is way more pointy" (2026-11-21 08:04). That is the sharpness of a bend.
- "On dorak … the end of his nostril as seen from the top go back up higher than the part in between the nostrils" (2026-11-23 14:21). That is the order of high and low points along a line.
- "there's a concave cavity for the eyes now in male C4, in kotor models the curves are mostly convex and smooth" (2026-11-21 08:43). That is the sign of the surface.

None of these is a distance. A mean gap can be small while a concave end has become convex. A mean gap can be large while the bends are all in the right places and only shifted.

The plan has exactly one reading that would see David's "one control against three". It is the "missing features" reading at line 217:

> "**Missing features** are the bends KOTOR's line has and ours lacks, such as the notch into old_a_m's inner corners. This is kept as a separate reading, not mixed into the kinks. … It is built only after it is proven on its own."

The plan postpones this reading. It also puts it in open question 3 at line 474, which asks whether it is worth building at all. That postponed reading is the one David has been asking for since 2026-11-17.

What the plan should say instead. Shape is the arrangement of convex, concave and saddle areas, and the number, sign, position and sharpness of the bends in each section. Section 3 of this review describes how professionals read that. The bends KOTOR has and we lack must be a first-class reading from the start, not an open question.

### 2.3 The slider link has rules and no method

Section 8 of the plan, at lines 352 to 393, is a list of tests that sliders must pass. Section 8.1 adds three working habits. None of it says how to make sliders.

The nose rebuild note shows that the slider link is where the root's top broke. The note, under "Calibration result (2026-11-23)", gives these counts for the root's top:
- Live had 43 fine heads, 11 a bit off and 3 broken.
- The rebuilt version had 35 fine, 18 a bit off and 4 broken.
- The free-fit root had 11 fine, 17 a bit off and 29 broken.

The same note, under "Where the breaks come from", gives the build stages:
- The free fits themselves had 41 fine, 13 a bit off and 3 broken.
- The cleaned targets had 37 fine, 7 a bit off and 13 broken.
- The sliders fitted to those targets, as served, had 35 fine, 18 a bit off and 4 broken.

The plan's stage table at lines 337 to 342 copies the second list. It leaves out the free-fit root row from the first list.

That missing row matters. When the root target came from the free fit, the sliders fitted to it produced 29 broken root tops. The free fits themselves had only 3. So the slider fit turned a good target into a broken result on 26 more heads.

The plan explains the damage with one sentence at line 344: "the cleaning and the root blend broke 10 heads that the sliders then inherited". That explains a loss of 10 heads. It does not explain the loss of 26 heads in the slider fit.

The plan's slider rules make this harder, not easier. Rule 1 (local, at line 369) and rule 2 (not opposed, at line 372) restrict what sliders can do. Rule 10 (at line 392) says a missing reach means a missing slider. Together they mean that the plan will need more sliders, each more restricted. The plan offers no technique for building such sliders so that they still reach the targets.

The nose note itself records the tension. Under "Why the sliders break the nose at the ends of their ranges", it says the 18 rebuilt sliders moved 74% to 96% of their effect more than 6 mm from their own point. It says some pairs had cosines of -0.86. Those sliders reached the targets only by being global and by cancelling each other.

What the plan should say instead. Each feature must state its slider-building method before building sliders. The method must say how locality is achieved and how the sliders are made to span KOTOR's variation. Section 5 of this review suggests methods.

### 2.4 Smaller weak points in the chain

The ceiling test is scored with a different reading than the one that is calibrated. Line 327 says the ceiling test showed "the mesh is not the limit". The nose note, step 1 of "How it was built", shows this was measured with median slice gaps in millimetres. On the calibrated root-top reading, the free fits score 41 fine heads and live scores 43. So, by the plan's own calibrated measure, the free fit is not better than live at the root's top. The claim "the mesh is not the limit" is only shown for the tip and the wings, with a millimetre reading the plan elsewhere calls diagnostic only (line 267).

The pass marks come from a thin sample. David rated 25 heads. Only 3 were broken. The pass marks at 0.4 and 1.5 rest on those ratings (nose note, "Calibration result"). A rank correlation of 0.70 on 25 heads with many ties is a useful sign. It is not a firm boundary. The plan treats the marks as settled.

The free fit has no correspondence rule. The nose note says the fit's slide along the skin is "arbitrary" (step 3 of "How it was built"). The cleaning step then had to fix that slide, and it broke 10 heads. The plan says to score every target step (line 332). It does not say how to make targets with correct correspondence in the first place. Landmarks and feature lines placed on both heads, with the fit held to them, would remove most of the arbitrary slide.

## 3. How 3D shape should be measured, from first principles

### 3.1 What the plan proposes

The plan's main tool is the cut. Line 192 says "A cut is the line where a plane crosses the skin, seen side-on. Cuts are the main way to read a 3D shape, because each one is a true profile of the surface."

That part is sound. A section through the skin is a true profile. It keeps overhangs that a front depth map misses. David proposed it himself on 2026-11-23 at 10:42: "I think we're missing a shape overlap at an horizontal slice at the tip level for our nose. And i think we might do well to have such slices at many points along the nose, basically everywhere we have sliders."

The problem is what the plan reads from each cut. It reads place (a distance), shape (a distance after a shift) and kinks (extra sharp bends). It adds outlines (section 4.3), proportions (4.4), symmetry (4.5), folds (4.6), relations (4.7) and a front depth map (4.10).

What is missing is any reading of curvature structure, any reading of surface class, and any reading of what the surface looks like under light.

### 3.2 What professionals use

People who match 3D shapes for a living use several tools. Each one is described below, with how it would work for kjk's heads.

**Curvature combs on sections.** Car and product surface modellers draw a comb on every section line. A comb is a row of spikes along the line. Each spike's length shows how sharply the line bends at that point, and its side shows which way it bends. A modeller compares two sections by their combs, not by the gap between them. The things compared are the number of bends, the sign of each bend, the position of each turning point (where the bend changes sign), and the height of each peak.

How this works for kjk. The plan's cuts are already computed. For each cut, smooth the line by a fixed amount, compute the curvature at each point, and find the peaks and turning points. Do the same on KOTOR's line. Then read three things. The first is the number of curvature peaks on each side, which is David's "one control against three". The second is the sign of each matching peak, which is his "concave against convex". The third is the position and height of each matching peak, which is "more pointy" or "further back". A missing peak is a missing feature. An extra peak is a kink. This one reading replaces both the kink reading and the postponed missing-features reading.

**Reflection lines and zebra stripes.** Car surface modellers check a surface by reflecting a set of parallel stripes off it. Where the surface is smooth, the stripes run smoothly. Where it has a crease, the stripes break. Where it has a soft dip, the stripes bend. This finds faults that a section misses, because it looks at the whole surface at once.

How this works for kjk. Render the zone in viewer 2 with a stripe environment map instead of the normal lighting, from David's views, on our head and on KOTOR's. Compare the stripe pictures. This is cheap, because viewer 2 already renders both heads. It would show the soft dips on Bastila, Commoner A female and pfha02 that line 220 says every reading missed.

**Shape index and curvedness.** Surface analysis labels each point of a surface by its two principal curvatures. The shape index turns them into one value that says whether the point is a cup, a rut, a saddle, a ridge or a dome. The curvedness says how strongly it bends. This is a standard tool for faces in 3D face recognition.

How this works for kjk. Compute the shape index at every vertex of our zone and of KOTOR's reference, after matching points between the two. Read the share of the zone where the two heads have the same surface class. Read where the classes differ. A crater is a cup where KOTOR has a dome. A dimple is a small cup where KOTOR is smooth. "Cupped" lids are a rut or cup class along the lid. "Mostly convex and smooth", which David said on 2026-11-21, is a dome or ridge class everywhere. This reading also works on coarse scales, which catches soft dips.

**Normal deviation.** The angle between the two surfaces' normals at matching points is what controls shading. Two surfaces with the same normals look the same under any light, even if one sits a millimetre behind the other.

How this works for kjk. After alignment, read the angle between our normal and KOTOR's at each matching point, in degrees. Report the median and the 95th percentile per part. This is close to what David sees in viewer 2, because he judges by shading.

**Landmarks and Procrustes alignment.** Facial morphometrics, the science of measuring face shape, places named landmarks on each face. It then lines the faces up by a Procrustes fit, which removes place, size and rotation in one standard step. What remains is the shape. The remaining differences can be read per landmark or summarised.

How this works for kjk. The plan already asks for landmarks per part (section 3.1) and a written lining-up rule (section 3.3). Procrustes gives that rule a standard form. It removes place, then size if the feature sheet says so, then rotation. It reports the scale factor and rotation it removed, which become proportions. This would fix the problem at line 156, where different conversations meant different things by "shape".

**Dense correspondence.** For whole surfaces, professionals first find which point on one surface matches which point on the other. This is done by non-rigid registration, guided by landmarks and feature lines. Every per-point comparison above depends on it.

How this works for kjk. The free fit already does a form of this. Its slide along the skin is "arbitrary" (nose note, step 3). Holding the fit to landmarks and to feature lines (the nasion, the glabella, the lid edges, the lip line) would make the slide meaningful. Then the shape index and the normal deviation can be compared point by point.

**Silhouettes on a turntable.** Sculptors check a likeness by turning the head and comparing the silhouette at many angles. They also look at the shapes of light and shadow under one fixed key light.

How this works for kjk. The plan's outlines (section 4.3) use five fixed views. A turntable of, say, 12 angles at the feature's height, with the outline compared after alignment, costs little. It catches faults that sit between two fixed views. Comparing the light and shadow shapes under viewer 2's "In game" light is also cheap, because the renders already exist.

**Overlap of outlines.** David's word "overlap" fits a standard reading. Draw both outlines after alignment, fill them, and read the share of their combined area that both cover. This is called intersection over union in image analysis. It is one number per outline, between 0 and 1. The area that only one covers can also be drawn, which shows where the outlines differ.

### 3.3 What the plan should say about shape

The plan should define shape as the arrangement of convex, concave and saddle areas, and the number, sign, position and sharpness of the bends in each section and outline.

It should read shape by curvature profiles on sections, by a surface-class map, and by normal deviation.

It should keep kinks as a defect guard, not as the main likeness reading.

It should give every feature a shaded comparison in viewer 2's light from David's views, and a stripe comparison. Shading is how David sees these faults.

These readings also cover the soft dips. That would remove open question 2 at line 472.

The two-way surface gap (section 4.9) and the front depth map (section 4.10) can stay as diagnostics, as the plan says.

## 4. The vocabulary

### 4.1 What David asked for

David asked for clear definitions. His instruction to the reviewers on 2026-11-23 at 16:02 was: "Tell her the goal is really to try and now come up with a good system, with good vocabulary on what is a measure/overlap/wtv". The brief to this reviewer listed measure, reading, overlap, shape, proportion, place, target, fit and construction.

### 4.2 What the plan defines

The plan's word list is at lines 18 to 26. It defines David, KOTOR's heads, live, a feature, a zone, a link, a gate, a reading and a pass mark.

Of the words David asked for, it defines only reading. It does not define measure, overlap, shape, proportion, place, target, fit or construction in its word list. Some of these are described later in the text, but in ways that conflict.

### 4.3 The words the plan uses inconsistently

**Reading.** Line 25 says "A **reading** is one number a measure produces for one head, such as the kinks in the root's top." Line 187 says "A measure is a set of readings. Each reading has a name a person understands, and reads one thing. The readings below are the menu." In the first sentence a reading is a value for one head. In the second it is a kind of number, the same for all heads. Both meanings are used through the plan.

**Place and proportion.** Line 212 says place "is a proportion. It says whether the part sits in the right place." Decision 49 does include place in "proportions (where the feature sits and how big it is, as ratios of the face)". But David separates position from size. On 2026-11-21 at 23:04 he said: "one thing missing is like the 'height' of the nostril, not in position but in actual size." A proportion is a ratio, which has no unit. A place is a position in millimetres. Calling a millimetre distance a proportion invites the confusion David complained about.

**Shape.** Line 213 makes shape a distance. Lines 153 to 163 make shape whatever is left after a per-feature lining-up rule, which may or may not remove size. So "shape" changes meaning between features. The plan notices this problem at line 156 but keeps the word.

**Overlap.** David used this word in many messages:
- "Do we have good measurements & shape overlap ?" (2026-11-21 22:26).
- "I'd need both overlap & measurement from side and face" (2026-11-21 22:55).
- "the shape overlap of the nose to brow line as seen from the front. Do we have measuresr there yet & overlap ?" (2026-11-22 14:55).
- "show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing'" (2026-11-22 14:59).
- "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose" (2026-11-22 16:25).
- "we're starting to reproduce a bit a good overlap of what's hidden of the eye by the eyelid as seen by the front" (2026-11-22 21:48).
- "If it were the opening own shape then it would show when drawing the overlap of our opening vs kotor's, without eyelid." (2026-11-22 21:56).
- "are you calculation/area & shape overlap correctly on removed eyelids ?" (2026-11-23 00:13).
- "it's only via overlay you'll be able to convince me" (2026-11-23 00:14).
- "SHAPE overlap as opposed to just plain size area" (2026-11-23 12:48).

The plan never defines overlap. In David's use it means two things. One is a picture of our outline drawn on KOTOR's. The other is how well the two coincide. Both need names.

**Target.** Line 332 says "The targets are the shapes the sliders are fitted to, one per head." Line 144 says "Broken target heads, named." and means KOTOR's own meshes. So target means both the cleaned free fit and KOTOR's head.

**Preset.** Section 9 at line 397 says "Presets are solved on viewer 2's own build". There a preset is a solved KOTOR head. Decision 39 says "The creator offers 4 random KOTOR player heads for males and 4 for females as starting heads". David said on 2026-11-19 at 14:59: "i think we'll keep 4/5 presets and then they tweak." There a preset is a starting head for the player. The guide calls the solved KOTOR head a "stand-in". The plan drops that word.

**Zone.** Line 23 says "A **zone** is the area of skin a feature's measure reads." The roadmap's section B says "The zones are the forehead, the brows, around the eyes, the nose, the cheeks, the mouth, the chin and the jaw." Those are much larger. Decision 10 is about those large zones.

**Calibration.** The plan uses it for David's blind ratings (section 6). Decision 62 and the memory note "Animation calibration" use it for the optional step that learns the mouth and brow weights. Two different steps now share one name.

**Fold.** Line 245 says "The fold guard counts turned triangles." Decision 54 says "A fold is a crease that anatomy places and that exists at any age: the nose-to-mouth fold, the mouth corner fold, the chin crease and the under-eye crease." So a fold is a mesh error in one place and an anatomical feature in another.

**Fit.** The plan uses "free fit" (line 81), "the KOTOR fits" (line 378) and "fitted" for sliders (line 332). It never defines fit. A free fit is a mesh pulled onto KOTOR. "The KOTOR fits" are slider values solved per head. "Fitted to targets" means slider design. These are three different operations.

**Construction.** The guide defines it at its line 12. The plan uses it (lines 77, 80, 360) without defining it.

**Guard, wobble and spread.** These are used (lines 82, 234, 297, 401) but not defined in the plan.

**Kink, crease, ridge, dent, dip, crater.** These are used as fault names without definitions. "Dent" (line 248) and "soft dip" (line 220) overlap.

### 4.4 Proposed vocabulary

The definitions below are meant to be used the same way by every agent and by David. Each one is one idea.

**The heads**
- **KOTOR's heads.** The 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods.
- **Reference.** One KOTOR head prepared for one feature. It is bald where the head has hair. It has the parts named in the feature sheet hidden. It has the smoothing choice of the feature sheet applied. It is read from KOTOR's own mesh and texture, never from our fit of it.
- **Base head.** Our head with every slider at its default.
- **Live.** What viewer 2 shows by default today.
- **Version.** One complete build of our heads, such as live or a candidate.

**The parts of the face**
- **Area.** One of the roadmap's eight large regions, such as the nose or the mouth. This replaces the roadmap's word "zone".
- **Feature.** One part of the head that has its own sliders, such as the nose or the eye opening.
- **Region.** The skin that a feature's readings cover. It includes the seams with the neighbouring features.
- **Part.** A named piece of a feature that a person would name, such as the root's top or the wing.
- **Landmark.** A named point read on each reference, such as the nasion or the glabella. Parts are bounded by landmarks.

**What is compared**
- **Alignment.** The step that removes place, size and tilt before shapes are compared. Each feature's sheet says which of the three it removes. The standard form is a Procrustes fit on landmarks.
- **Place.** Where a part sits in the head frame, in millimetres.
- **Size.** How large a part is, in millimetres.
- **Tilt.** How a part is turned, in degrees.
- **Proportion.** The ratio of two lengths. It has no unit. An example is the opening's height divided by its width.
- **Shape.** What remains of a part after alignment. It is the arrangement of convex, concave and saddle areas, and the number, sign, position and sharpness of the bends.
- **Section.** The line where a plane cuts the skin, seen side-on. This replaces the plan's word "cut".
- **Outline.** The edge of a part seen from one view, as viewer 2 renders it. A silhouette outline is the edge against the background. A boundary outline is the edge of a part against the skin, such as the eye opening or the lip paint.
- **Bend.** A peak of curvature along a section or outline. It has a sign (convex or concave), a position and a sharpness.
- **Overlay.** A picture of our outline or section drawn on KOTOR's after alignment.
- **Overlap.** The share of the combined area of two aligned outlines that both cover. It is 1 when they match exactly.

**Numbers**
- **Reading.** A named formula that turns one part of any head into one number. An example is "root-top extra bends".
- **Value.** The number one reading gives for one head and one version.
- **Measure.** One feature's reference rule, alignment rule, readings and pass marks, together.
- **Wobble.** How much a reading's value moves between a KOTOR head's left and right sides, or when a section moves by 0.5 mm.
- **Spread.** How much a reading's value differs between two different KOTOR heads.
- **Proof.** The four checks of decision 49, run on a reading and written down.
- **Rating.** David's blind verdict on one head, given as broken, a bit off or fine. This replaces the plan's word "calibration".
- **Pass mark.** The value of a reading where David's rating changes.

**What is wrong**
- **Miss.** A difference between our head and one specific KOTOR head. Misses are likeness faults.
- **Defect.** Something wrong with our head that no KOTOR head has. Kinks, turned triangles, standing plates, dents and asymmetry are defects.
- **Turned triangle.** A triangle whose face points the wrong way. This replaces "fold" for the mesh error. "Fold" stays for the anatomical creases of decision 54.
- **Guard.** A defect reading run on every head after a change. A guard must not get worse.

**Building**
- **Free fit.** Our mesh pulled onto the reference with only a smoothness penalty, and no sliders.
- **Target.** The cleaned free fit of one head. Sliders are designed against targets.
- **Slider.** One named control that a player moves, with a range.
- **Handle.** One internal control point that a slider moves.
- **Field.** The movement that a handle or slider makes across the skin.
- **Construction.** Code that builds part of the mesh from slider values, such as the eye opening built from a curve on the eyeball.
- **Objective.** The smooth function that a solve makes as small as it can. It is not the same as the pass-mark readings.
- **Solve.** Finding the slider values that make one KOTOR head.
- **Stand-in.** The head that a solve produces for one KOTOR head.
- **Starting head.** A saved list of slider values that a player can pick, as in decision 39. This replaces "preset".

**The four tests of decision 48**
- **Power.** The sliders can make every KOTOR head's feature, as proven by solves.
- **Variety.** Stand-ins keep KOTOR's variety, and heads sampled inside the ranges are believable and different.
- **Feel.** David finds editing fun and predictable.
- **Nothing breaks.** Blinks, the mouth, paint, hair, the neck rim and smoothness all hold on edited heads.

**Done**
- **Done.** Every part of the feature has a calibrated likeness reading and a calibrated defect reading, every head passes both, and David agrees in viewer 2 next to KOTOR.

## 5. The slider half

### 5.1 There is no method for making sliders

The plan's section 8 lists tests. Section 8.1 says to test existing sliders first, to build from what the feature really is, and to rebuild instead of patching. None of these says how to make a slider.

The project has tried at least four methods in the last week:
- Regression on the KOTOR heads, giving unnamed sliders. This was nose round 1. David found "shape 2 is hard to describe" and "shape 4 … changes both the very top and very bottom of the nose, which seems unatural" (2026-11-19 22:10).
- Smooth mirrored bumps on named parts. This was nose round 2. David called it "the best system we've had on any feature so far" (2026-11-19 23:26).
- Hand-built constructions with handles. This was the eye curve (decision 67).
- Handles with least-squares fields over the targets. This was the nose rebuild of 2026-11-23. Its sliders were global and tangled.

Decision 50 says "The first bet is directions learned zone by zone from the KOTOR heads, with soft edges between zones." The plan does not mention decision 50.

What the plan should say instead. Each feature's sheet names its slider method before any slider is built. The method must say how locality is reached. Two known methods fit the plan's rules. One is sparse localised deformation components. These are learned from the 57 targets, with a penalty that keeps each component's movement inside a small region. The other is named handles with bounded smooth weights. Each handle's movement fades to zero at the edge of its part by construction, not by least squares over the targets. Nose round 2 was close to the second method, and it was the best result of the week.

### 5.2 The objective and the pass mark are mixed up

Line 399 says "The solver is held to the calibrated readings, and to the guards below."

The kink reading is a threshold. It counts bends sharper than KOTOR's. A small change to a slider often changes it by zero. A solver that takes small steps cannot follow such a reading.

The guide records this problem. Its section "Make sure the solver can move every slider" says "A slider that acts like a threshold never moves under a solver that takes small steps."

What the plan should say instead. The solve uses a smooth objective. Curvature differences along sections, normal angles and outline distances are smooth. The calibrated readings are the score that decides pass or fail. The guards are the limits the solve must not cross.

### 5.3 There is no coverage test before building

The plan does not check that the named sliders can span KOTOR's variation in each part before they are built.

A cheap check exists. For each part, run a principal-component analysis of the 57 targets. That gives the main directions in which KOTOR's heads differ. Then check that the planned named sliders explain most of that variation, for example 90% of it. If they do not, a slider is missing before any building starts. This is rule 10 of the plan (line 392) moved to the front of the chain, where it costs minutes instead of a day.

### 5.4 The variety test is missing

Decision 48 lists four tests. The second is "variety: the slider-made heads keep KOTOR's variety, and faces sampled inside the ranges the KOTOR heads use are believable and differ from each other. The ranges may be widened by a margin if more variety is wanted."

The roadmap's section B also makes variety the first two steps of every zone (B1 and B2).

The plan's chain has no variety link. Its slider rules do not mention variety. Its "done" rule (line 413) does not mention variety.

David cares about this. On 2026-11-19 at 20:20 he listed three ways to validate sliders: "can they replicate our fixed KOTOR looks" and "do they bring variety" and "do they feel natural to use".

What the plan should say instead. After the solve, compare the spread of the stand-ins with the spread of the references, per part, with the same readings. Then sample heads inside the ranges and show a small sheet of them to David.

### 5.5 The feel test is missing

Decision 48's third test is feel. David said on 2026-11-19 at 20:20 that this test "belongs to me".

The plan has no step where David moves the sliders himself. Link 10 is "David in viewer 2, next to KOTOR". That compares stand-ins with KOTOR. It does not test editing.

The guide has a tool for this. Its section "David judges, in viewer 2, next to KOTOR" says "the slider page moved to single cards marked 'Same' or 'Not the same'".

What the plan should say instead. After the slider rules pass, David gets a feature page in viewer 2 with only that feature's sliders. He moves them for a few minutes and says what each one does in his own words. A slider whose effect he describes differently from its name fails rule 3.

### 5.6 Global sliders are not covered

Decision 47 says "A few sliders are global, such as face length, and those move every feature."

The plan's rule 1 says every slider is local. It does not say how global sliders and local sliders combine. A global slider changes the frame the local sliders work in. The plan should say whether local sliders are defined before or after global ones are applied.

### 5.7 The range rule needs one more line

Rule 4 (line 378) says "Each range comes from the KOTOR fits, and each end must look right with every other slider at its default."

Decision 48 allows the ranges to be widened by a margin. David said on 2026-11-19 at 20:31: "we might allow +/- x% tho on the max/min if we need more variety." The plan should allow that margin, and test the widened ends.

### 5.8 Slider count

David has said he is fine with many sliders. On 2026-11-17 at 10:42 he said "i'm happy having many sliders, we'll hide some by default if we need." On 2026-11-23 at 13:30 he said "<=20 sliders is fine with me". On 2026-11-19 at 20:31 he said "if we have an algorithm that solves 300 sliders in 0.5 sec that's great: it proves it's doable. Practical is left for me as 'fun'."

The plan does not mention slider count, grouping or hiding. It should say that a feature may have as many local sliders as rule 10 needs, grouped by part, with the less used ones hidden by default.

## 6. Requirements David stated that the plan misses

### 6.1 Curves as controls

On 2026-11-17 at 10:26 (conversation `ef0788b6`), David said: "I've mentioned curves before, but i really feel like that's what missing to be able to copy a likeness. Not just a slider but a some amount of N point (and we can fix or bound the number of points per) curves for shape of mouth/lips/eyes/eyebr…"

On 2026-11-23 at 11:54 he said "aren't we missing a couple curve? our curve has one control, kotor seems to have 3."

The eye curve (decision 67) is the one feature built this way. David called some of its results "really really good" (2026-11-21 17:28).

The plan's section 8 does not mention curves as a way to build sliders. It should list curve constructions as one of the slider methods, and say when to prefer them.

### 6.2 Paint shapes

David's main lip complaints are about paint, not geometry. These are his words:
- "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike" (2026-11-22 22:01).
- "The paint stops before the end … top lip is still not tall enough, and idk, the curve themselves are just not as sexy in ours than in kotor." (2026-11-22 21:03).
- "our paint still does not tapper/point enough at the edge i'd say" (2026-11-22 21:33).
- "carth lower lips omfg the shape of the paint is atrocious" (2026-11-22 23:05).
- "010 the paint doesn't seem to fill our lower light lbue outline" (2026-11-18 14:51).

The plan's section 4.8 (line 258) only gives a test that separates paint faults from shape faults. It gives paint outlines no reading of their own.

What the plan should say instead. A painted boundary, such as the lip paint's edge or the brow's edge, is an outline. It gets the same outline readings as a geometric outline. That means overlap after alignment, bends along the outline, and the tapering at its ends. The reference is KOTOR's texture as viewer 2 renders it on KOTOR's own head.

### 6.3 Soft dips

David rated Bastila, Commoner A female and pfha02 "a bit off" on 2026-11-23 at 15:39. Their fault is a soft dip across the root, according to the nose note.

The plan says at line 222 "soft dips stay unmeasured until David says they matter." David already said they matter enough to rate them a bit off.

The plan's "done" rule at line 414 says done is when "The calibrated measure says fine on all 57 heads". If soft dips are unmeasured, the measure can say fine on all 57 heads while David still sees three heads as a bit off.

The shape index and the stripe renders of section 3 of this review would read soft dips.

### 6.4 Head volume for headgear

Roadmap item A2 says "Our head must stay inside the original head's volume." David said on 2026-11-19 at 10:44: "Player heads need to fit into the volume that the original does so that head-gear still work and we don't redo colisions".

Decision 9 says this is checked late, because it sets the ends of the ranges. The plan's guards in section 9 do not include it. Since rule 4 sets ranges, the volume check belongs in that rule.

### 6.5 Speed

David wants to finish. On 2026-11-23 at 12:48 he said "i keep having 10 loops on noses. I'd really want to just finish up." On 2026-11-23 at 15:48 he said "its been 3 days and we still don't have one feature that i'd call 'really really good', soo i'm scared".

The plan has ten links per feature, each with a gate. It has no time budget and no loop limit. It does not estimate how long one feature takes through the chain. The nose has finished links 1 to 4 for one of its parts in about one day.

### 6.6 Cutting skin

David allowed cutting skin on 2026-11-21 at 08:06: "i'm also happy to start cutting some skin if we need/when we need, if it's done procedurally via sliders and leads to good results consistently. that might be how we avoid the folds". The guide has a section on it. The memory note "Cutting skin allowed" records it.

The plan does not mention it. It belongs in section 8.1 as an option for constructions.

### 6.7 Overlays as the proof David accepts

David said on 2026-11-23 at 00:14: "i want the same SHAPES so it's only via overlay you'll be able to convince me."

The plan's section 10.2 says pictures come before numbers. It does not require overlays in every report. It should require one overlay per part, from the views that part is judged from.

## 7. Rules in the plan that conflict with the roadmap and the guide

### 7.1 Decision 3 is still in force

Decision 3 says: "A head passes when its face is within 0.5 mm of the KOTOR head, no zone is worse than 0.75 mm, and it is nearer its own KOTOR head than any other."

The plan replaces this with calibrated pass marks. It does not mention decision 3.

The plan's preamble at line 3 says "Where it conflicts with the roadmap's decisions, the decisions win until David changes them." So, by the plan's own rule, decision 3 wins. The plan should ask David to retire decision 3 explicitly.

### 7.2 The guard is stricter than decision 72

The plan's guard at line 402 is "no worse than before on the other zones' readings".

Decision 72 allows a tolerance. Its words are: "A head may read worse on a measure by up to 2% of that measure's own pass mark, and a check may pass KOTOR's own value by up to a quarter of a millimetre, as long as nothing turns a triangle and the result is better everywhere else."

The guide's guard is different again. Its section "Guard every other head" says "no head worse than its wobble on three or more measures".

Three versions of the same rule now exist. The plan should use decision 72's version and say so.

### 7.3 The prototype gate is gone

The guide's section "A prototype gate before a full build" has three steps. Step 0 measures the premise on KOTOR's 57 meshes. Step 1 builds a prototype on code viewer 2 does not use, and tests it by hand on pmhc04, Bastila and a few others. Step 2 builds fully only when the prototype is a clear win.

The plan's link 7 builds sliders directly. It has no prototype step.

Decision 70 keeps blind judges for prototypes. Its words are "Fable judges are kept for prototypes, and David judges in viewer 2." The plan drops judges without saying so.

The memory note "Head work rules" says "sub-agents only as judges (two Fable, tiny context, score and propose fixes)". The plan does not mention it.

### 7.4 The loop limit is gone

The guide's section "Small steps, a bounded number of loops, and a stop" says to run "2 to 3 loops of fixes at most, and stop for David."

The memory note "Head work rules" says "two rounds then David".

David said on 2026-11-21 at 00:23: "I'm fine with the implementations after the brainstorming/measurement having 2 to 3 loops maximum."

The plan's gates have no limit. A link that fails its gate can be retried forever.

### 7.5 A third document beside the roadmap and the guide

The roadmap's "For agents" section and decision 21 say the roadmap is the one plan. The memory note "Head roadmap" says the same.

The plan's section 11.3 says "decisions and rules spread across a guide, 77 decisions and a dozen worktree notes were rediscovered, or missed, by each conversation."

Adding the plan as a third document repeats that problem. The plan should be folded into the guide, with the roadmap's decisions updated to match.

### 7.6 Freezing other features

The plan's section 11.1 at line 434 says "The nose goes through all ten links before any other feature starts a new round."

This is David's choice to make. He is working on the eye opening, the lid, the lips and the brow in other conversations. The memory note "Nose owned by David" says only David and the main session work on the nose.

The plan should put this as a question to David, not as a rule.

### 7.7 Smoothing the reference

Line 143 says "Outlines (section 4.3) are always drawn as viewer 2 renders them, never subdivided." Lines 139 to 142 say cuts may be read on a subdivided mesh.

So one feature's outlines and sections could be read on two different versions of the same reference. The feature sheet should choose one for all readings of that feature, or say why it differs.

## 8. Failures from the last week the plan would still not prevent

### 8.1 Rules that agents already ignored

Most of the plan's rules were already in the guide on 2026-11-21.
- "Pictures before numbers" is in the guide's section 4.
- "Close-ups from every side, in viewer 2's light, with the hair off" is in the guide's section 4.
- "Prove a measure with the four checks" is in the guide's section 1.
- "Folds, and the fold guard's blind spots" is in the guide's section 2.
- "When patching stops working, rebuild the construction" is in the guide's section 2.

Agents broke these rules anyway on 2026-11-22 and 2026-11-23. The lid conversation judged on 4 to 6 heads in 360-pixel tiles (lid closing note, line 337). The nose conversation called the root fixed twice from three-quarter views (nose rebuild note, "First job for the next conversation").

Adding more rules in prose will not change this. What would change it is mechanising the checks. One command per feature and version should produce the stage table, the overlays, the guards and the rating page. The HQ should refuse any report that does not include that command's output.

### 8.2 The lid's outer wing

David said on 2026-11-23 at 00:00: "the agent CONSISTENTLY can't see to make the outer wing for some reason."

That was a construction failure. The measure was not the missing piece. The plan's gates would catch the failure. They would not help the agent build the wing.

### 8.3 Unreadable sheets

David said on 2026-11-22 at 22:40: "i don't understand what i'm seeing in the sheet, live & held look identical to me". He said on 2026-11-22 at 21:27: "the sheet is fucking cropped. I need sheets with our heads, not diagrams that are unreadable please".

The plan's section 10.2 checks that lines are aligned. It does not require that a sheet visibly shows the difference it claims. It should require a zoom on the part, and a sheet where the claimed difference can be seen without reading the caption.

### 8.4 Fault reports David has to translate

David said on 2026-11-23 at 11:00: "what 1.18mm gap? tell me what i should be looking at and what you want from me".

He said on 2026-11-23 at 15:36: "i don't get wha you're asking me".

The plan's section 6 fixes this for the rating page. It does not fix it for ordinary reports. The rule should be that every question to David names the head, the view and the place on the face, with a picture.

### 8.5 The asymmetric nose

David said on 2026-11-22 at 22:43: "the tip look asymetrical in most of our nose where its perfectly simetrical in kotor".

The plan's section 4.5 adds a symmetry reading. That is good. But the nose note says the rebuilt sliders were "made mirror-symmetric". Asymmetry can still come from the construction or the base mesh. The symmetry reading must run on the base head as well as on the stand-ins.

## 9. Rules that cost too much, and cheaper versions

### 9.1 Every end and pair corner drawn on 58 heads

Rule 6 at line 383 says "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets, open and closed where the eyes are near. Read with the measure and drawn as close-ups."

With 18 sliders there are 153 pairs. Four corners each on 58 heads gives 35,496 heads. Each is drawn as close-ups from the feature's five views. For the eyes, each is drawn open and closed. That is more than 100,000 renders, or more than 350,000 for the eyes.

A cheaper version keeps the coverage and cuts the pictures. Compute the guards and the defect readings for every end and corner on every head. That is only numbers, and it is fast in Rust. Then render the base head, plus the five worst heads for each end and each corner by those readings. Only test pairs whose fields overlap, for example pairs with a cosine above 0.1 or a shared region of movement. Local sliders on different parts do not need pair tests.

### 9.2 One rating page per feature and per kind of fault, repeated after big changes

Section 6 at line 318 says "One rating per feature and per kind of fault." Line 319 says "When the construction changes a lot, a short new page checks that the pass marks still hold."

Each page costs David time. David has said he cannot judge two features at once (2026-11-22 15:21). Many pages per feature will slow the work.

A cheaper version gives one page per feature, with one click per part. The page uses heads from two versions, as line 311 suggests. A new page is made only when David disagrees with a reading in viewer 2, not after every big change.

### 9.3 A reviewed feature sheet before any code

Section 3 at line 96 says "Another agent reviews the sheet against this proposal before link 2 starts."

This is cheap in agent time but adds a wait. A cheaper version merges the sheet review into the guide's step 0. The agent who writes the sheet also measures its premise on the 57 heads, and the HQ reads both together.

### 9.4 Five views by default

Line 180 sets the default views to the front, the side, three quarters, from above and from below.

This is fine for the final check. For the rating page it is too many. David rated 25 heads quickly on a page with close-ups only. A cheaper version shows each head from the one or two views where the feature's faults show, as named in the feature sheet.

### 9.5 Freezing other features

Section 11.1 freezes every other feature until the nose is done. A cheaper version lets other features build and rate their measures in parallel. Those are links 1 to 4. They need no slider work. The failures of the week started there, so this is where parallel work pays.

## 10. Claims in the plan that are false or selective

### 10.1 The four habits

Lines 58 to 66 say the features closest to "really good" shared four habits. The first is "The measure was proven on a correct, bare KOTOR reference before anyone fitted to it." The third is "The sliders were local and named." The plan lists the nose rebuild of 2026-11-23 among those features.

For the nose rebuild, both habits are false.

The rebuild's sliders were not local. The nose note says "74% to 96% of its movement lies more than 6 mm from that point. Each one moves most of the nose."

The rebuild's zone measure was built after the fit. The nose note's section "The zone measures, first version" was written in the second conversation of 2026-11-23, after the rebuild was served. The rebuild was measured with the slices, which were not calibrated.

So the claim that these four features shared the four habits is false for at least one of the four.

### 10.2 The mesh is not the limit

Line 327 says "On 2026-11-23 it showed that 'the mesh is not the limit', and that the old sliders and their holds were."

The nose note shows this was measured with median slice gaps in millimetres. The tip went from 0.40 to 0.16 mm and the wings from 0.41 to 0.17 mm.

The plan's own rule at line 325 is that the ceiling test "is scored with the calibrated measure". It was not. On the calibrated root-top reading, the free fits score 41 fine heads and live scores 43. So by the calibrated reading, the free fit is slightly worse than live at the root's top.

### 10.3 The stage table leaves out a row

The plan's table at lines 337 to 342 has four rows. The nose note's "Calibration result" adds a fifth: "The free-fit root has 11 fine, 17 a bit off and 29 broken."

That row is the sliders fitted to targets whose root came from the free fit. It shows the largest loss of the whole build, which is in the slider fit, not in the cleaning.

The assistant in conversation `25f13f40` showed David this row at 15:42 and said "the free-fit root is far worse". At 15:44 it said "If the targets themselves are broken at the root's top, any sliders fitted to them will copy that". At 15:45 it measured the raw targets and found them as good as live. It then blamed the cleaning step. It did not return to the 29 broken heads of the free-fit-root sliders.

### 10.4 "Really really good" both said and not said

Line 30 says "David does not call any feature 'really really good'."

Line 64 says the eye curve earned "some are really really good".

David did say "ok so some are really really good" on 2026-11-21 at 17:28 (conversation `fa94c09e`). He was talking about the eye curve's refit preview. So line 64 is true, and line 30 needs a qualifier. A fairer wording is that David has called some heads of one feature really really good, and no feature as a whole.

### 10.5 "Today no step of the chain is allowed"

Line 90 says "Today no step of the chain is allowed to report success without a number that has been calibrated against David". This reads as a description of today. It is a proposal. Today almost no reading has been calibrated against David.

### 10.6 The rating page story

Lines 309 to 310 say "the first page of 2026-11-23 explained the cuts and the dashed lines, and David answered 'i don't get wha you're asking me'."

The transcript shows that David answered a chat message, not a page. The assistant's message at 15:34 ended with a section "What I need from you". David replied at 15:36: "dude please send a sonnet sub-agent to build me an artifact on the 'what i need from you' and don't be too verbose there, i don't get wha you're asking me". The assistant then said at 15:36 that "the charts are what made it confusing". The lesson is the same, but the plan's account of it is not exact.

### 10.7 Claims that are correct

The reviewer checked these numbers against the notes. They are correct:
- "the free fits had 41 fine root tops, the cleaned targets 37, and the sliders built on them 35" (line 87). This matches the nose note.
- "On the brow, subdividing changed the sharpest folds by 22 to 40 degrees at the 95th percentile" (line 141). This matches the brow slices note, line 17.
- "a cut through mod_keanu's eye opening read a 37 mm gap" (line 205). This matches the brow slices note, line 130.
- "The lid was judged on 4 to 6 heads in 360-pixel tiles" (line 51). This matches the lid closing note, lines 330 and 337.
- "Wing depth against Wing base height had a cosine of -0.86" and "values down to -10.7" (lines 372 to 374). These match the nose note.
- "74% to 96% of each rebuilt nose slider's movement lay more than 6 mm from its own point" (line 370). This matches the nose note.
- "moved the brows by up to 3.86 mm on 20 heads" (line 349). This matches the nose note.
- "the root's top shape passed for 44 of 45 game heads" (line 288) and "the brow part passed check 3 for only 33 of 45 heads" (line 292). These match the nose note's proof table.
- "rank correlation of 0.70" (line 215). This matches the nose note.
- David's quotes on millimetres (lines 44 to 46), on the eyelid "OPENED from the top" (line 181), on "values don't mean much" (line 421) and on "the best system we've had on any feature so far" (line 64). These match the transcripts.
- "KOTOR's 21 haired heads" (line 126). This matches decision 71.

The reviewer could not check the claim at line 15 that the review covered "47 head conversations". David typed messages in about 22 head conversations. The rest were started by an HQ with a brief.

## 11. Other things found while reading

### 11.1 David's goal, in his words

David's goal has been stable all week. On 2026-11-18 at 13:4x (conversation `f219be06`) he said "To me my goal is 'prove our sliders/character designer' can reproduce any design. I'm not trying to solve the 'solver' only the sliders/chara design."

On 2026-11-19 at 15:15 he said "I don't really care if we're never able to perfectly algortimically fit to KOTOR with smoothness rn, i'm not here to actually replace NPCs faces, i just use them as a proof that my system is good enough".

On 2026-11-19 at 20:20 he said "My end goal is 'it's fun to build and it's powerful in what it can achieve' and a proxy to 'powerful' is replicating kotor heads".

The plan's "done" rule (line 413) is about matching all 57 heads. That is the proxy, not the goal. The plan should say that the 57 heads are the test of power, and that variety and feel are tested too.

### 11.2 David asked early for per-feature likeness, not surface distance

On 2026-11-18 at 21:57 David asked "i don't understand why it's so hard to create a 'feature' likeness on each nose, eyes, lips, ...". At 21:58 he added "and there's also the relationship between the features, no ? Like again i don't understand why we can't just do mean surface deviation or something".

So on 2026-11-18 David himself proposed mean surface deviation. On 2026-11-19 he rejected millimetre differences. The plan is right to keep surface gaps as a diagnostic only (section 4.9). It should record that this was David's change of mind, so future agents do not reopen it.

### 11.3 David's view on matching the eye

On 2026-11-21 at 13:23 David agreed with this definition: "So matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped. => that's exactly what i want".

On 2026-11-22 at 21:51 he set decision 77: "my goal is to have the opening of the eyeball as seen from the front, shaped by the eye socket opening and hidden by the lid be AS close as possible to KOTOR's."

These two sentences are good models for the "feature sheet" the plan asks for. Each feature's sheet should start with one sentence of this kind, agreed with David, that says what "matching" means for that feature.

### 11.4 David asked for the eye from above and below

David said on 2026-11-22 at 16:45: "i think you need an outline of the eyelids as seen from below aswell." He said on 2026-11-22 at 21:48: "i think just a top view, with the eyelid open, fitted on the eye, would probably show that."

He said on 2026-11-21 at 23:04, of the nostrils: "We probably need outlines from top & bottom aswell i think, with the shape of the hole of the nostrils included".

The plan's default views (line 180) include above and below. That matches.

### 11.5 David asked for a camera-angle measure

David said on 2026-11-22 at 16:45: "noting at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure."

The plan mentions this at line 174. It does not put it in the reading menu of section 4. It should be listed there as a reading for the closed lid.

### 11.6 What the main session itself said before the plan

At 15:50 on 2026-11-23, the main session told David "We don't have a good system for measures yet." At 15:48 it said "I don't know that the nose will be 'really really good' after the rebuild."

At 15:50 it listed what was missing, including "Kinks are one-sided. They catch bends we have and KOTOR doesn't. They miss bends KOTOR has and we don't, like the notch into old_a_m's inner corners." The final plan moved that item to an open question. The earlier draft had it right.

### 11.7 The early slider experience

On 2026-11-17 at 10:36, David said "free vertex looks ok, not great but ok, but omg sliders look either horrible or like caricatures".

That gap between free fits and sliders is the same gap the nose showed on 2026-11-23. The free fit was good, and the sliders fitted to it were not. Six days later, the plan still has no method for closing that gap. This is the strongest single reason for the "no" verdict in section 1.

### 11.8 Fault names David uses

David's fault names include crater, dimple, crease, bar, alcove, sunkhole, bulge, cavity, kink, fold, flap, plate, cup, pointy, flare and inside out. The plan should keep a short list of these fault names, each defined by the readings that detect it. That would let David name a fault and an agent know which reading should move.

## 12. What the plan should change, in order of importance

1. Define shape as curvature structure, not as a distance. Read it with curvature profiles on sections, a surface-class map and normal deviation.
2. Make the reading for bends KOTOR has and we lack a first-class reading from the start.
3. Separate likeness readings from defect readings. Calibrate both. Require both for "done".
4. Require a stated slider-building method per feature, with a coverage check before building.
5. Separate the solve's smooth objective from the calibrated pass marks.
6. Add the variety and feel tests of decision 48 to the chain.
7. Add paint outlines as readings for painted features such as the lips and brows.
8. Adopt the vocabulary of section 4.4 of this review, or one like it, and use it in the guide and the roadmap.
9. Ask David to retire decision 3. Use decision 72's guard tolerance.
10. Keep the guide's prototype gate and loop limit.
11. Replace rule 6's full render grid with computed guards and renders of the worst heads.
12. Mechanise the stage table, the overlays, the guards and the rating page as one command per feature and version.
13. Fold the plan into the guide instead of keeping a third document.
14. Correct the false claims of section 10 of this review.
