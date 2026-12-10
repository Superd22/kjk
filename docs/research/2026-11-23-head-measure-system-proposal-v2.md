# One system for head measures, fits and sliders (proposal, version 2)

Written on 2026-11-23, after six adversarial reviews of version 1. Nothing in it is decided yet. It is for David to review, and then for
fresh agents to review again.

Version 1 is `docs/research/2026-11-23-head-measure-system-proposal.md`. The six reviews are in `docs/research/measure-system-reviews/`:
- `review-1-fable-3d-measures.md`, a Fable review focused on what a measure of 3D shape should be.
- `review-2-opus-whole-plan.md`, an Opus review of the whole plan.
- `review-3-opus-slider-half.md`, an Opus review focused on targets, constructions and sliders.
- `review-4-opus-identical-a.md`, `review-5-opus-identical-b.md` and `review-6-fable-identical.md`, three reviews from one identical brief.

All six answered David's main question the same way. If we followed version 1, we would have good gates and a good fault detector, but
not a system that leads to good sliders. Version 1 had three holes. It had no proven reading of likeness, its "shape" reading was still a
millimetre average, and it had tests for sliders but no method for building them. Version 2 is written to close those three holes. Every
rule says why it is there, and most reasons cite David's own words or a note.

Where this proposal conflicts with a roadmap decision, section 14 lists the conflict and what David is asked to decide. Until he decides,
the decision wins.

## Contents

1. The goal, in David's words
2. Words
3. Why version 1 would not have worked
4. The chain
5. The feature sheet
6. Readings
7. Proving a reading
8. Rating rounds with David
9. Ceilings and targets
10. Building sliders
11. Testing sliders
12. Solving, guards, variety and feel
13. Done, fixed, and how results are shown
14. Conflicts with the roadmap and the guide
15. How the work runs
16. Corrections to version 1
17. Questions for David, one feature at a time
18. What the next reviewers should check

## 1. The goal, in David's words

This section exists because the reviews found that agents kept replacing David's goal with an easier one. Every brief should quote it.

The goal of the head work is a creator in which a player can make any head that fits KOTOR's look, and have fun doing it. KOTOR's 57 human
heads are the proof that the creator is powerful enough. They are not faces to copy exactly.
- On 2026-11-19 at 20:20 David wrote: "My end goal is 'it's fun to build and it's powerful in what it can achieve' and a proxy to 'powerful'
  is replicating kotor heads".
- On 2026-11-19 at 15:15 he set the bar: "My starting heads look as smooth. When i edit my slider, they stay smooth. Editing my slider, i
  can mostly re-create every kotor faces." That became decision 43.
- On 2026-11-19 at 20:31 he said what powerful means: "can it hold proportions and shapes. hence why i split into 'Can it make this nose' /
  'can it make those eyes'".

Matching the shape is the heart of "powerful", and David described it the same way all week. Shape to him is structure, not distance:
- "our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE" (2026-11-23,
  11:54).
- "bastilla lower lip's end is concave, ours is convex" (2026-11-22, 16:49).
- "Notice that bastilla's and comm_a_f are cup by the way" (2026-11-22, 21:48).
- "there's a concave cavity for the eyes now in male C4, in kotor models the curves are mostly convex and smooth" (2026-11-21, 08:43).
- "On dorak, it's not entirely 'too chunky' is that the end of his nostril as seen from the top go back up higher than the part in between
  the nostrils" (2026-11-23, 14:21).
- "matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped" was confirmed by
  David as "that's exactly what i want" (2026-11-21, 13:23).
- "i don't really care about smaller/larger: i want the same SHAPES so it's only via overlay you'll be able to convince me" (2026-11-23,
  00:14).
- "it was very clear from the very begining what i meant by 'matching the shape' but the agents kept glossing over matching the 3D shapes"
  (2026-11-23, 15:49).

Put together, two shapes match when they have the same ridges, valleys and corners, turning the same way, in the same order along the
feature, through the same landmarks, at proportionally the same places. Size and place are separate questions, which each feature answers
in its sheet. A small distance is a consequence of a match, not the match itself.

The brief for this whole proposal is David's sentence of 2026-11-23 at 15:07: "we need good zone measures first, otherwise we will never be
able to create good sliders."

## 2. Words

David asked for "good vocabulary on what is a measure/overlap/wtv". The reviews found that version 1 used "shape", "target", "fit",
"place", "zone", "calibration" and "fold" in two or three senses each, and never defined "overlap", David's most used word. Each word below
has one meaning. Agents and David use these words and no others for these things. Where an old word is replaced, the old word is given so
that notes can be read.

### 2.1 Heads and versions

- **KOTOR head.** One of the 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods.
- **Reference.** One KOTOR head prepared for reading one feature. The feature's sheet says exactly what it is: which mesh, which triangles,
  which texture, bald or haired, which parts are hidden, and how it is smoothed. A reference is always KOTOR's own mesh or paint, never
  our fit of it. For the 21 haired heads it is the bald reference of decision 71.
- **Broken reference.** A KOTOR head that cannot be read for one feature. It is named only after a picture shows the fault in KOTOR's mesh
  and David agrees.
- **Our head.** A head that our sliders build.
- **Base head.** Our head with every slider at its default.
- **Version.** One complete build of our heads, with its constructions, sliders and presets. Every picture and every number names its
  version.
- **Live.** The version viewer 2 shows by default, on port 8765.
- **Candidate.** A version that is not live, served on its own port.

### 2.2 Places on the head

- **Zone.** One of the roadmap's eight regions: the forehead, the brows, around the eyes, the nose, the cheeks, the mouth, the chin and the
  jaw (decision 10). Version 1 used "zone" for something else. That use is dropped.
- **Feature.** A part of the head that a player edits as one thing, with its own sliders. The nose, the eye opening, the lid piece, the
  brow and the lips are features. A painted shape, such as the lip paint, is a feature too.
- **Region.** The skin a feature's measure reads. A region may be wider than the skin the feature's sliders move.
- **Part.** A named piece of a feature, bounded by landmarks, such as the nose's root top or its wings. Each part is read and scored on its
  own.
- **Landmark.** A named point found by a written rule on every mesh, KOTOR's and ours. The nasion and the glabella are landmarks. A
  landmark is never a fixed distance in millimetres.
- **Boundary owner.** The feature that owns the skin at a landmark where two features meet, such as the glabella between the nose and the
  brow. Each feature sheet names the owner.

### 2.3 What is looked at

- **View.** A camera direction and distance, in viewer 2's "In game" light, with the hair off and the feature's hidden parts off.
  Examples are "front, conversation distance" and "below, close-up".
- **Slice.** The line where a plane crosses the skin, seen side-on, keeping only the front of the skin. This is David's word. Version 1
  said "cut".
- **Profile.** The slice through the middle of the face.
- **Outline.** The edge of a feature seen from one view, as viewer 2 renders it. It may be a silhouette against the background, or an edge
  on the skin, such as the eye opening or the edge of the lip paint.
- **Area.** A closed region seen from one view, such as the visible eye from the front.
- **Surface map.** A value at every point of a region, such as curvature or the shading normal.
- **Bend.** A peak of curvature along a slice or an outline. A bend has a place along the line, a sign (convex or concave) and a
  sharpness (its turn in degrees over a set length). A bend is **real** when it falls in the same place on many KOTOR heads, and
  **faceting** when it wanders from head to head.
- **Feature line.** A ridge or valley line on the surface itself, independent of any slice, such as the bridge ridge or the crease where
  the wing meets the cheek.
- **Surface type.** What the skin is at one point: a dome, a ridge, a saddle, a rut or a cup. It comes from the shape index, a standard
  number built from the two principal curvatures.

### 2.4 What is compared

- **Place.** Where a part sits in the head's own frame, in millimetres. A place is a position, not a proportion.
- **Size.** How big a part is, as a length or an area.
- **Tilt.** How a part is turned, in degrees.
- **Proportion.** A ratio of two lengths between landmarks, or a length divided by a face length. A proportion has no unit.
- **Line-up rule.** The feature's written rule for what is taken out before shapes are compared: place, size, tilt, or some of them, with
  limits on scaling. The default is a Procrustes fit on landmarks, which removes all three in one standard step and reports what it
  removed.
- **Shape.** What is left of a slice, an outline, an area or a surface after the line-up rule. Shape is read by its structure and by
  overlap, never by a distance alone.
- **Structure.** The list of real bends, feature lines and surface types of a shape, with their order, signs and places. David's "one
  control against three" is a statement about structure.
- **Overlay.** A picture of our shape drawn on KOTOR's after the line-up rule. KOTOR's is filled or black, ours is a coloured line. An
  overlay lined up differently from the number it illustrates is a wrong picture.
- **Overlap.** The number behind an overlay of two areas or outlines. It is the shared area divided by the combined area, after the
  line-up rule. An overlap of 1 means the same shape. Where David says "shape overlap", size has been taken out. Where he says "area
  overlap", only place has.
- **Residual gap.** The mean two-way distance between two lines or surfaces after the line-up rule, in millimetres. It is a diagnostic and
  a check. It is never called shape. Version 1 called it "shape".
- **Surface gap.** The signed distance from our surface to KOTOR's, drawn as a colour map. It is a picture, never a score.

### 2.5 Readings and measures

- **Reading.** A named formula that turns one part of any head into one number, such as "root-top extra bends".
- **Value.** The number one reading gives for one head in one version.
- **Likeness reading.** A reading that compares our head with its own KOTOR head. Structure, overlap, proportions, place and shading are
  likeness readings. A likeness reading can say "same" or "different".
- **Fault reading.** A reading that finds damage on our head that no KOTOR head has there: extra bends (kinks), turned triangles, plates
  standing apart, dents, asymmetry, or eyeball showing through skin. A fault reading can only say "clean" or "not clean".
- **Kink.** An extra bend: a bend of our line sharper than any bend of the same sign in KOTOR's line within 2 mm. It is a fault reading.
- **Missing bend.** A real bend of KOTOR's line that ours lacks. It is a likeness reading.
- **Turned triangle.** A triangle whose face points the wrong way after a change. Version 1 called these "folds". The word "fold" keeps
  only its meaning from decision 54, an anatomical crease in the paint.
- **Dip.** A soft, shallow hollow across a part.
- **Measure.** One feature's reference rule, line-up rule, readings, proof numbers and pass marks, together. A measure is either proven or
  not, and either rated or not.
- **Wobble.** How much a reading's value moves when nothing a person would notice changes: a KOTOR head's left side against its own
  mirrored right side, or a slice moved by 0.5 mm.
- **Spread.** How much a reading's value differs between two different KOTOR heads.
- **Proof.** The four checks of decision 49, run on one reading, part by part, with the numbers written down (section 7).
- **Rating round.** David's blind verdicts on a rating page (section 8). Version 1 called this "calibration", which is already the name of
  the animation step of decision 62.
- **Pass mark.** The value of a reading where David's verdict changes. It is set only from a rating round, and only outside the wobble.
- **Known miss.** A head David rated worse than the readings did, written down with his own words on whether it matters.

### 2.6 Building

- **Free fit.** Our mesh pulled vertex by vertex onto a reference, with a penalty on bending and on sliding along the surface, and no
  sliders. It shows what the mesh can reach.
- **Mesh ceiling.** The free fit's values, head by head and reading by reading.
- **Construction.** Code that builds part of the head from controls, such as the eye opening built from a curve on the eyeball, the lid
  piece, or the throat corner.
- **Control.** Any number a construction or a field takes.
- **Construction ceiling.** The construction's values when every control is solved freely, with no ranges, no holds and no penalty, head by
  head and reading by reading. It shows what the construction can reach.
- **Field.** A fixed movement of the skin for one unit of a slider. Notes also call these bumps or pushes.
- **Support.** The skin a field may move: one part, or a named piece of one.
- **Fade.** The band at the edge of a support where a field's weight falls from full to zero. A fade belongs to its slider and is tested
  with it.
- **Key.** A point along a slider's range where its field changes, so that the movement can differ near the ends.
- **Generated part.** A piece built from the skin after the sliders run, such as the lid piece, the lash strip, the caruncle or the paint
  masks.
- **Target.** What the sliders aim at for one KOTOR head. It is either a target mesh, made from the free fit and cleaned, or a set of
  target values, read on the reference. Where KOTOR has no skin, such as its open nostrils, or where the feature lives in KOTOR's paint,
  such as the eye, the target is a set of values. A KOTOR head is never called a target. It is the reference.

### 2.7 Sliders and solving

- **Slider.** A control a player sees, with a name, a hint, a range and a default.
- **Handle.** A slider the player moves by dragging a point on the head.
- **Local slider.** A slider whose support is one part.
- **Feature slider.** A fixed mix of local sliders that moves a whole feature, such as "Nose size" (decision 42).
- **Global slider.** One of the few sliders that move every feature, such as face length (decision 47).
- **Slider map.** A table in the feature sheet. Each row is one bend, feature line or proportion of the measure. It names the one slider
  that sets it and the readings that slider must hold still.
- **Hold.** A reading that a slider keeps still by its own movement, with no solve. A player who moves a slider never runs the solver, so
  a hold that only the solver keeps is not a hold.
- **Slider budget.** The number of sliders a feature may have. David set the nose's at 20 on 2026-11-23 at 13:30.
- **Objective.** The smooth function a solve makes small. It is not the same as the readings that judge the result.
- **Solve.** Finding one KOTOR head's slider values by making its objective small.
- **Preset.** The saved slider values from one solve. Version 1 also said "the KOTOR fits". A solve is never called a fit.
- **Stand-in.** The head built from a preset. It is what David sees next to KOTOR.
- **Starting head.** A preset offered to the player in the creator (decision 39).
- **Residual.** After a solve, the difference between the target and the stand-in, part by part.
- **Range.** A slider's limits, set from unbounded solves plus a margin (section 10.6).
- **End.** A slider at one limit of its range. **Pair corner.** Two sliders at one of their ends each, at the same time.
- **Cancelling ratio.** For one preset, the sum of the sizes of each slider's movement taken alone, divided by the size of the total
  movement. It reads 1 when no slider cancels another.

### 2.8 Checks and verdicts

- **Link.** One step of the chain in section 4. **Gate.** The test a link must pass before the next starts.
- **Guard.** A check that a change made nothing else worse, on every head (section 12.2).
- **Feature sheet.** The written answers, in the feature's note, to every question of section 5.
- **Verdict.** David's answer on one feature, in viewer 2, next to KOTOR.
- **Fixed.** Said of one fault David reported. The reading of that exact part says fine on all 57 heads apart from broken references, and
  David agrees from the view he used. This is the memory note "measure-before-fixed".
- **Done.** Said of a whole feature. The bar is in section 13.1.

## 3. Why version 1 would not have worked

This section summarises the six reviews, so that the changes below can be read in proportion.

1. **Version 1 had no likeness reading.** Its only reading rated against David was the root-top kinks, at a rank correlation of 0.70. A
   kink is an extra bend. A perfectly smooth root that is the wrong shape scores zero. The rating page asked "Broken, A bit off, Fine",
   which rates cleanliness. David keeps the two apart himself: "on the shape itself, the nose are great. But bastilla still shows a lil
   crease, pmha04 tho is completely broken" (2026-11-23, 14:44). So version 1 would have rated a fault detector, kept it, and thrown out
   every likeness reading for disagreeing with a cleanliness question. A solver held to it would make clean noses that are not KOTOR's.
2. **Version 1's "shape" was a millimetre average.** It defined shape as "the same distance after the lining-up rule". That reading agreed
   with David at 0.29. It also put the reading David actually asked for, the bends KOTOR has and we lack, off to an open question, although
   David had answered it at 11:54 that morning.
3. **Version 1 had tests for sliders and no method to build them.** The rebuilt nose sliders were made by moving one point and letting
   "the rest of the skin follow by least squares over the 57 cleaned targets". That method spreads every slider over the whole nose by
   design, so 74% to 96% of each slider's movement landed more than 6 mm from its point. Version 1 forbade the result and listed the same
   tool as a shared tool.
4. **Version 1 tested the mesh, not the construction.** Its ceiling test showed the mesh could hold KOTOR's shape. It did not show the
   sliders could. This week the construction was the limit at least four times: the nose wing as one arc, the jaw corner, the eye's
   pointed tips and pmhc04's forehead.
5. **Version 1 dropped two of decision 48's four tests.** It had no variety test and no step where David moves the sliders.
6. **Version 1's "done" could not be reached.** It asked for fine on all 57 heads, while the free fits themselves had only 41 fine root
   tops. It also had no loop limit.
7. **Version 1 made some false claims.** These are listed in section 16.

## 4. The chain

Every feature goes through the same links, in order. A link starts when the one before has passed its gate. Links 1 to 5 touch no
sliders, so they may run on several features at once (section 15.2).

| Link | What it produces | Its gate |
|---|---|---|
| 1. Feature sheet | The region, parts, landmarks, boundary owners, reference, line-up rule, states, views, slider budget | Checklist complete. Another agent reviews it for the first feature only |
| 2. Reference check | Proof that the reference shows what David sees | Pictures of the reference on every head, looked at by the agent. Doubtful heads go to David |
| 3. Readings and proof | Likeness readings and fault readings for every part | The four checks, written down, for every reading (section 7) |
| 4. Rating round | Pass marks for both kinds of reading | David's blind ratings, live first (section 8) |
| 5. Mesh ceiling | What the mesh can reach, per head and per bend | Every miss named as a mesh limit or a reference fault, and shown to David |
| 6. Targets | One target per head | Every step that makes the targets scored, plus a correspondence check (section 9) |
| 7. Construction ceiling | What the construction can reach | No large gap to the mesh ceiling, or the construction is rebuilt first (section 9.4) |
| 8. Sliders | The local, feature and global sliders, with the slider map | The design loop (section 10) and the slider tests (section 11) |
| 9. Solve, guards, variety | Presets, ranges, guards, a variety sheet | Section 12 |
| 10. David plays and judges | Feel and the verdict | Section 13 |

The order has reasons:
- A solver matches whatever the readings read, and nothing else. A reading that is blind to a part lets the solver ruin that part. So the
  readings come before any fitting.
- A slider fitted to a broken target copies the target's faults. On 2026-11-23 the free fits had 41 fine root tops, the cleaned targets
  37, and the sliders built on them 35. Sliders built on the free fit's root, without its context, had 11. So every stage is scored.
- A construction that cannot make KOTOR's shape cannot be saved by adding sliders. The wing's one arc could not grow a shoulder however it
  was pushed. So the construction ceiling comes before slider design.

**Loop limit.** Each link gets at most two or three rounds of fixes. After that, the work stops and goes to David with what was learned,
whatever the result. Reason: the guide's rule "2 to 3 loops of fixes at most, and stop for David", the memory note "Head work rules", and
David on 2026-11-23 at 12:48: "i keep having 10 loops on noses. I'd really want to just finish up."

**When David disagrees.** If a reading says fine and David says broken, the feature goes back to link 3. A reading is added or fixed, the
heads he named go into the next rating round, and only then does slider work resume. Reason: the memory note "measure-before-fixed".

**Where this lives.** Once David accepts it, this proposal is folded into the measures guide, which it replaces in part, and the roadmap's
decisions are updated. Reason: the roadmap says it is the one plan, and version 1 blamed scattered documents for the rediscovery failures
while adding a third one.

## 5. The feature sheet (link 1)

Before any code is written for a feature, its sheet is written at the top of the feature's note. Reason: every failure of the reference
and of blind readings this week came from a choice nobody wrote down.

### 5.1 What "matching" means for this feature

One or two sentences, agreed with David, in his words where possible. Examples:
- The eye opening: "the opening of the eyeball as seen from the front, shaped by the eye socket opening and hidden by the lid, AS close as
  possible to KOTOR's" (decision 77), and "matching where the eyeball comes through the skin, and how the skin around it is shaped".
- The nose root: "the zone between the inner corners of the eyes on the nose", read from the side with "the profile of the nose going all
  the way up to the brow" (David, 2026-11-23, 15:11).

### 5.2 Region, parts, landmarks and boundary owners

- The region and its parts are named, each part bounded by landmarks read on KOTOR's own mesh. Reason: a score summed over a whole region
  dilutes a fault in one part. The whole-region depth score ranked old_a_m among the best heads. Split at the nasion and the glabella, the
  root's top ranked it second worst, which is what David saw.
- Every landmark has a sanity picture on the heads where it is least sure. Reason: the glabella fell at the top of the window on six heads
  with no brow ridge, Bastila among them, which left their brow part empty.
- Where the feature meets a neighbour, the sheet names the boundary owner and which feature may move the skin on each side. Reason: the
  nose's root top and the brow slider "Brow between the eyes" both moved the glabella. Taking the root from the free fit moved the brows by
  up to 3.86 mm on 20 heads, and the crease at the brow line was the seam between them.

### 5.3 The reference

- **KOTOR's own mesh, never our fit.** Reason: a fit is already an answer (guide, section 1).
- **Bald references for the 21 haired heads** (decision 71).
- **Prove the skin mask does not cut the region.** The `kotor_skin` mask drops pmhc04's lower lid and the skin of the inner eye corners.
  The sheet shows, on every head, that the triangles kept cover the region. If they do not, the region is read on every hairless triangle
  (`zone_kotor` with `ZONE_ALL=1`).
- **Geometry or paint.** The sheet says whether the reference is KOTOR's geometry, its paint, or both. Reason: KOTOR's eye is faces across
  the opening that carry paint. Reading them as geometry invented the lower lid lining (decisions 76 and 77). The eye opening is found
  from the texture island the eyeball uses.
- **Parts switched off, on both heads.** For the eye opening these are the lid pieces, the lash strip, the caruncle and the iris paint.
  David on 2026-11-23: "You're supposed to give eye opening, so you're supposed to remove eyelids from both ours and kotor's". Some
  features are read with a neighbour on. The lid's own measure reads the eye with the lid on, because decision 77's target is the eye
  "hidden by the lid".
- **How KOTOR is smoothed.** The game smooth-shades KOTOR's facets and never moves its vertices. So the rule is:
  - Shading readings use KOTOR's own triangles with smooth normals, exactly as viewer 2 renders them. No subdivision is needed.
  - Geometry readings on slices keep only real bends, which hold their place across heads. Faceting wanders, so it drops out. This is the
    method of `breaks.py` in the nose slices work.
  - Subdividing KOTOR's mesh is allowed only when a reading is proven both with and without it. Reason: on the brow, subdivision moved the
    sharpest folds by 22 to 40 degrees at the 95th percentile, and the fold check failed at the 95th percentile.
  - Whether KOTOR's sharp painted points, such as the cat's-eye corners, are part of the look is David's call (section 17).
- **Broken references** are named only after a picture shows the fault in KOTOR's mesh and David agrees. Reason: version 1 left
  mod_tcs_bastila out of the counts on the agent's say-so, while it was one of the four "broken" root tops and nobody knew whose fault it
  was.
- **Each KOTOR head's own mirror line** is found before any left-right reading. KOTOR's heads sit off our midline by a median of 0.5 mm and
  at most 2.9 mm, measured by the eye centres (brow slices note).
- **Bastila is always solved and judged next to pmhc04.** Fixes for one have failed on the other three times (guide).

### 5.4 The line-up rule and size

- The sheet states what is taken out before shapes are compared, with the scaling limits. The default is a Procrustes fit on the part's
  landmarks. Reason: "shape" meant different things in different conversations. The nose slices scaled about the front point, the eye
  opening moved to its centroid and scaled to equal area, and the root slices only shifted forward and back.
- Size is a choice per feature. David has made it twice. For the eye opening: "i don't really care about smaller/larger: i want the same
  SHAPES". For the nostrils: "the 'height' of the nostril, not in position but in actual size". This changes decision 49, which removes
  size everywhere (section 14).
- Whatever is taken out of the shape is still scored, as a place or a proportion.
- Place is read in the head's own frame. Shape is read after the line-up rule. Both are kept. Reason: the eye opening tells heads apart 3.4
  to 3.9 times better than its wobble in the head's frame, and 7.7 to 9.2 times when lined up on its centre. The free fit and the solve
  still work in the head's frame, because the version 4 eye handles fitted on the wrong centre put pmha02's eye 3.5 mm too high.

### 5.5 States

The sheet lists every state the feature must look right in:
- Eyes open and closed, for anything near the eyes. When the lid is closed its edge "should basically draw a line from inner to outer
  corner" (David, 2026-11-22, 16:45).
- The animations that move the region. David saw the eyeball poke through the skin in the laugh on 2026-11-20.
- Where two states pull against each other, the sheet names the conflict before the construction is designed. Reason: the lid note found
  "The covering rule fights the shape. A section big enough to cover the eye when shut stands out of the skin when open".

### 5.6 Views

The sheet lists the views for the feature's readings and pictures. The default set is the front, the side, three quarters, from above and
from below. At least two views, or slices in two directions, must carry readings. Reason: the lid's two measures were both read from the
front, so the solve optimised the front view and nothing held the shape from any other angle. David judged it "OPENED from the top, that's
how it shows it's completely wrong" (2026-11-22). Three-quarter views hid the crater at the root that the front showed.

### 5.7 Slider budget, KOTOR's variety, and limits

- The sheet records David's slider budget for the feature.
- It records roadmap step B1: does KOTOR itself vary enough in this feature to be worth reproducing? David on 2026-11-19: "if all mouths
  are absolutely identical to one another, that's not worth much." The answer is the spread of each likeness reading across KOTOR's heads.
- It records the fixed limits that apply: the headgear volume, which sets the ends of the ranges (decision 9), and the neck rim, which
  never moves (decision 68).

## 6. Readings (link 3)

A measure has two families of readings, and a feature needs both. **Likeness readings** say whether our head is KOTOR's shape. **Fault
readings** say whether our skin is clean. Reason: version 1 had only the second family rated, and would have certified clean noses that are
not KOTOR's. The feature sheet picks readings from the menu below and says why it leaves any out.

### 6.1 Likeness: structure along slices and outlines

This is the reading David has asked for all week. On every slice and every outline, the real bends of KOTOR's line and of ours are found
and matched.

How it works:
1. Resample each line every 0.25 mm. Smooth both alike.
2. Compute the curvature along the line. A bend is a peak, with its place as a share of the line's length from a landmark, its sign, and
   its sharpness as the turn in degrees over 0.75 mm each side.
3. Keep KOTOR's bends that are real, which means they fall in the same place across many KOTOR heads. Faceting wanders and drops out.
4. Match our bends to KOTOR's. The reading has three parts:
   - **Missing bends.** Real KOTOR bends with no bend of ours of the same sign nearby. These are likeness misses.
   - **Misplaced or mis-sharpened bends.** Bends on both lines but at the wrong place or with the wrong sharpness. These are likeness
     misses.
   - **Extra bends.** Bends of ours with no KOTOR bend of the same sign nearby. These are kinks, and they belong to the fault family
     (section 6.6).

Reason: the nose slices work built this on 2026-11-23 to answer David's "one control against three". It found that KOTOR's wing at the tip
has one real convex corner per side on 42 of 45 heads, 30% to 50% of the way out, turning a median of 26 degrees. Ours turned a median of 17
degrees, sat 20% to 30% out, and on 45 of 90 sides had no corner at all. That one reading named two sliders, "Tip corner" and "Tip corner
place". It is the best example this week of a reading leading to a slider.

The output can be said in a sentence David can check on an overlay. For example: "KOTOR has a convex corner 38% of the way out with a turn
of 27 degrees. Ours has one 24% of the way out with a turn of 15 degrees."

**Where slices go.** Slices are placed by landmarks, in the directions that cross the feature's shapes, close enough that nothing falls
between two of them (2 mm on the root), and through every place a slider acts. Reason: David on 2026-11-23 at 10:42: "we might do well to
have such slices at many points along the nose, basically everywhere we have sliders." Slices that cross an opening are flagged, because a
slice through the eye opening read a 37 mm gap on mod_keanu.

### 6.2 Likeness: shading in the game's light

What David sees is shading, which comes from the surface normals. So one likeness reading compares normals as viewer 2 renders them.

How it works:
1. Render our head and KOTOR's from each of the feature's views, with the same camera, hair off, and the hidden parts off. Write the
   normal at each pixel instead of a colour. KOTOR's normals come out smooth across facets, exactly as the game shades them.
2. Line the two pictures up by the feature's line-up rule.
3. The reading, per part, is the median angle between our normal and KOTOR's, and the share of pixels above a set angle. A difference
   picture goes with it.

Reason: it reads what David's eye reads. It needs no choice about subdividing KOTOR. It sees dents, soft dips and craters that no slice
crossed, such as the "dark horizontal band across the top of the root on pmha04 and Bastila" in the nose note. A crease from a height floor
under the eye once "showed only in viewer 2's light, not in the clay sheets" (guide). Cost: about one day, reusing the headless shooter
`nose_slices/shoot.mjs`.

A stripe render is a cheap companion picture. Surface modellers reflect parallel stripes off a surface. Stripes break at a crease and bend
at a soft dip. It is a picture for David, not a number.

### 6.3 Likeness: surface type and feature lines

- **Surface type.** At points placed by landmarks on both heads, read the shape index after the same smoothing the renderer applies, at a
  fine scale (about 1 mm) and a coarse one (about 3 to 5 mm). The reading is the share of points whose type differs from KOTOR's by more
  than one step, with a picture. Reason: many of David's words name a type. "Cup", "crater", "dimple", "sunkhole", "concave cavity" and
  "mostly convex and smooth" are all types. The coarse scale reads the soft dips that every reading missed on Bastila, Commoner A female
  and pfha02.
- **Feature lines.** Extract the ridge and valley lines of both surfaces. Compare the paths of matching lines after the line-up rule, and
  their sharpness. A KOTOR line with no match is a missing feature. A line of ours with no match is a crease, which is a fault. Reason:
  unlike a bend summed over slices, a feature line does not change when the slice spacing or direction changes. The root-top pass marks
  were "summed over the 13 cuts", so changing the spacing from 2 mm to 1 mm would double them.

These two readings are new, and are built and proven only after 6.1 and 6.2. The reviews agree they are what a professional would use. Two
of the six reviews would make surface readings the main reading, with slices kept as pictures. This proposal keeps slices as a main
reading, because David proposed them and reads them, and because the bend reading on slices already worked on the wing.

### 6.4 Likeness: outlines, overlap and areas

- Outlines from the feature's views are compared after the line-up rule, by their structure (section 6.1) and by their overlap.
- Closed regions, such as the eye opening, the nostril holes seen from below and the lip paint, are read as areas with an overlap.
- Holes are outlines too. David on 2026-11-21 at 23:04: "We probably need outlines from top & bottom aswell i think, with the shape of the
  hole of the nostrils included". Dorak's nostril ends are open because KOTOR has no skin there to pull onto. The outline of the hole seen
  from below is the reading that gives the target.
- A whole-face silhouette overlay from the front, the side and three quarters is a standing reading. Reason: David on 2026-11-22 at 16:25:
  "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose, and i don't see that." It shows
  how features join, which per-feature outlines cannot.
- For the final checks, outlines are compared on a turntable every 20 to 30 degrees, not only at five fixed views. Reason: three-quarter
  views hid the crater at the root that the front showed, and the front hid the crease that three quarters showed.

### 6.5 Likeness: proportions and place

Named ratios between landmarks, such as the root's width at the eye line divided by the eyes' spacing, and the place of each part in the
head's frame. Each is read on KOTOR's own mesh and proven like any reading. Reason: decision 49 scores proportions as well as shapes. A shape
can match while the feature is twice too big.

### 6.6 Faults

- **Kinks**, the extra bends of section 6.1, and **extra feature lines** of section 6.3. A kink reading compares our bend with the
  strongest bend of the same sign that KOTOR has within 2 mm, after both are smoothed alike. Reason: a point-by-point comparison scored
  KOTOR's facets as faults, and comparing with the nearest bend brought KOTOR's own wobble down to almost nothing.
- **Turned triangles**, counted on our skin and on every generated part.
- **Plates standing apart.** The distance from each lid vertex to the nearest skin behind it, along the view direction, compared with
  KOTOR's lid. Reason: the fold guard missed fanning lid plates that stand apart without crossing.
- **Dents**, read by the surface type at the fine scale.
- **Asymmetry of our own head.** Our left side against our mirrored right side, against the same reading on KOTOR's heads. Reason: David on
  2026-11-22: "the tip look asymetrical in most of our nose where its perfectly simetrical in kotor". No reading against KOTOR could catch
  it.
- **Eyeball through skin**, with the eyes closed and in the animations.
- **A whole-face curvature difference map**, as a cheap standing fault guard over the whole head. Reason: failure 2 of the week was a broken
  zone that no measure read. A whole-face map would have shown it in colour.

### 6.7 Relations to neighbours

Readings that tie the feature to the features around it, such as the eyeball's front against the skin beside the nose, or the middle
profile from the hairline to the chin across features. Reason: on pmhc04 the eye solve matched 27 proportions while the eye sat 4.8 mm back
in the head, because no reading tied the eye to its neighbours. Decision 73 makes the forehead and the skull one measured profile.

### 6.8 Paint against shape

A test that says whether a fault is in the paint or the shape, such as putting KOTOR's own texture on our shape. Reason: David on
2026-11-22: "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike". Painted shapes then go through
the same chain as geometry, with the painted outline as the probe and KOTOR's texture as viewer 2 renders it as the reference (section
15.5).

### 6.9 Diagnostics, not scores

The residual gap, the surface gap map and the front depth map stay as pictures and checks. They are not scores of shape. Reason: David
rejected millimetre differences as a measure of likeness (2026-11-19), although he had proposed "mean surface deviation" himself on
2026-11-18. A distance is allowed as a proven, rated reading of place, never as "shape". This is recorded so that no agent reopens it.

### 6.10 How readings make one verdict per head

A head is fine on a feature when every kept reading of every part is under its fine mark. It is broken when any reading is over its broken
mark. Otherwise it is a bit off. The worst reading names the fault, so a report can say what is wrong and where. Reason: version 1 never
said how several readings become one verdict.

## 7. Proving a reading (still link 3)

Every reading is proven before anyone fits to it, part by part, with the numbers written in the feature's note.

### 7.1 The four checks, for likeness readings

1. **It ignores what nobody notices.** A KOTOR head's left side against its own mirrored right side must differ far less than two
   different heads. Each slice is also moved up and down by 0.5 mm, and the value must not jump. Reason: the nose's base slice moved by
   0.63 mm when shifted 0.5 mm, against 1.71 mm between two heads, and the left-right test alone did not show it.
2. **It sees what David sees.** This is the rating round of section 8.
3. **It tells KOTOR's heads apart.** A head's left side must find its own right side as the nearest match among all heads. On 2026-11-23
   the root's top shape passed for 44 of 45 game heads, the brow part for only 33.
4. **Its extremes look right.** The heads it calls most alike and most different are drawn, and David looks at them, as decision 49 says.

### 7.2 A different proof for fault readings

Check 3 makes no sense for a fault reading, because a fault reading reads near zero on KOTOR by design. A fault reading is proven instead
by three things:
- It reads near zero on every KOTOR head, against itself and with its own mirrored side.
- Its wobble is reported before smoothing as well as after. Reason: the root-top kinks had a wobble of exactly 0.00, which may mean the
  smoothing removes every bend from KOTOR's own lines and the check passes trivially.
- It finds the faults David names, on the heads he names, in the place he names.

### 7.3 Every reading can be drawn

Each reading is drawn on a picture at the place it comes from. Kinks are red circles on the slice's line. Missing bends are marks on
KOTOR's line. Reason: a number nobody can point at cannot be checked, and pictures and numbers disagreed often this week.

### 7.4 Pass marks outside the noise

A pass mark below the wobble means nothing. The jaw's provisional marks passed 54 of 56 heads because KOTOR's jaw meshes wobble.

## 8. Rating rounds with David (link 4)

The pass marks come from David's eye. This was the main addition of 2026-11-23. Version 2 changes how it is run, because the first round
rated cleanliness only, and its heads were picked by the reading being tested.

### 8.1 Two questions

Each head on the page gets two questions.
- **Clean?** Our head alone, close-up, from the feature's views. "Broken, A bit off, Fine." This rates the fault readings.
- **Closer?** KOTOR's head in the middle and two versions of ours on either side, in shuffled order. "Which is closer to KOTOR's shape?
  Left, Right, or I can't tell." This rates the likeness readings. Reason: David judges likeness by comparing, not on a scale. On
  2026-11-22 at 21:01 he asked for "a comparison sheet kotor vs A vs B". On 2026-11-23 at 00:14 he said "it's only via overlay you'll be
  able to convince me." A paired question also answers "is the new version better?" in the same round.

A likeness reading agrees with David when it prefers the version he picked. The pass mark for likeness is the gap at which "I can't tell"
starts to win, which is decision 49's "the step the user first notices".

### 8.2 Which heads

- The first round for a feature shows all 57 heads, plus about five heads shown twice under new letters. Reason: David rated 25 heads in
  about three minutes once the text was short, so 57 heads with two questions takes him about fifteen minutes. The repeats measure his own
  consistency. A reading cannot be asked to agree with David more than David agrees with himself.
- Later rounds are short, about 12 to 20 heads. At least half are drawn at random. The rest come from the extremes and from the heads David
  has named. Reason: picking the 10 best and 10 worst by the reading under test inflates its agreement and leaves the middle thin, where
  pass marks are set.
- A pass mark is set only where about ten heads sit on each side of it. Agreement is reported with its range. Reason: on 2026-11-23 the
  "broken" mark rested on three heads, and a rank correlation of 0.70 from 25 heads has a range of roughly 0.4 to 0.85.

### 8.3 How the page looks

- One line of text, saying what to look at. Reason: David answered "i don't get wha you're asking me" to a long explanation, and rated all
  25 heads on a page with one line.
- Close-ups only. No charts, numbers or names. Heads under letters, shuffled.
- The camera is stated. The page uses the in-dialog camera as well as close-ups. Reason: decision 46 says eyes are judged "mostly at
  conversation distance" and "need not be perfect at 5 cm".
- Viewer 2's "In game" light, hair off.
- A "Copy answers" button whose text David pastes into the chat. The page of 2026-11-23 is
  `https://claude.ai/artifact/KguvUKgarkhE1dc46fTYJJ`.

### 8.4 Using the ratings

1. Rank every reading of each family against its question, with its range.
2. Keep the readings that agree. A likeness reading that agrees on fewer than about 80% of the pairs where David saw a difference is not
   yet a likeness reading.
3. Set the pass marks where David's verdicts change.
4. List the known misses, the heads David rated worse than the readings. Each is explained and fixed, or written down with David's own
   words on whether it matters. Example: David rated Bastila, Commoner A female and pfha02 "a bit off", every reading scored them near
   zero, and David then said "that might be fine tbf" (2026-11-23). Earlier the same day he called Bastila's crease "really really bad"
   and "a lil crease". His view is mixed, and Bastila is the head he most wants right, so her root is not called fine until he settles it.
5. Keep a log of every verdict David gives in chat, with the head and the view. Those verdicts are rating data too. A new page is sent only
   when the log is thin for a reading. Reason: David's time is the scarcest resource here.

### 8.5 Run it on live first

The first rating round of a feature runs on live and one candidate, and runs again on the first new candidate. Reason: version 1 put the
rating before the sliders, but the first round of 2026-11-23 used the rebuilt sliders, which only exist after link 8. Rating live first
breaks that circle.

## 9. Ceilings and targets (links 5 to 7)

### 9.1 The mesh ceiling (link 5)

Every vertex of the region is pulled onto the reference with a penalty on bending and a penalty on sliding along the surface. The result is
scored with the rated readings, head by head and bend by bend, not by medians.

The report names each head and each bend the free fit cannot reach, and why: the mesh has no vertex there, the reference is faulty, or the
bending penalty smooths it away. A bend the free fit cannot reach is never a slider task. It goes to David as a choice: add geometry, accept
the miss, or fake the bend in paint.

Reasons:
- Version 1 claimed "the mesh is not the limit" from median slice gaps. A median cannot see a feature only some heads have. The nose slices
  found that the base head's tip has only four vertices per side in each row, so no slider can grow KOTOR's wing shoulder, which 10 game
  heads have. "Wing shoulder" was built and then dropped.
- The penalty on sliding is new. The nose note says "The fit's slide along the skin is arbitrary, and it folds triangles once fits are
  mixed". The cleaning that fixed it broke 10 root tops.

### 9.2 Targets (link 6)

- Each step that makes the targets is scored with the rated readings on all 57 heads, in a stage table in the note. A step that makes the
  readings worse is not kept without a reason. Reason: on 2026-11-23 the free fits had 41 fine root tops, the cleaned targets 37, the
  sliders on them 35, and the sliders on the free fit's root alone 11. Version 1's table left out that last row, which held the largest loss.
- **Correspondence check.** The same anatomy must sit on the same vertex on every head. Landmark vertices of our mesh must land on the same
  landmarks of the reference, within a tolerance. Reason: slices and outlines read where the surface is, not where the vertices slid. Fields
  learned from targets that slide differently on each head carry the slide as fake movement, which showed up as about 100 faults at the
  presets, mostly at the nostril rims.
- **Target values where KOTOR has no skin or lives in paint.** For Dorak's nostril ends, the target is the outline of the hole from below.
  For the eye, it is the opening read from the paint island.
- **A target may take a part from live** where live is fine by the fault readings and better by the likeness readings. Reason: at the root
  top live (43 fine) beat the free fits (41). The earlier attempt, `ROOT_FROM_LIVE`, copied live's crater, so the rule is "only where live
  is clean".
- A target changes only its own feature's skin, up to its boundary owners. Each step reads the neighbouring features too.

### 9.3 The construction ceiling (link 7)

Every control of the construction is solved freely for every head, with no ranges, no holds and no penalty, and scored with the rated
readings. Three numbers are then compared, head by head:
- The mesh ceiling says what the mesh can reach.
- The construction ceiling says what the construction can reach.
- The sliders' result, later, says what the player can reach.

If the construction ceiling is far below the mesh ceiling, the construction lacks control points. The fix is in the construction, and
adding sliders will not help. If the sliders' result is far below the construction ceiling, sliders are missing or held back, and section
10.4 applies.

Reasons, from this week:
- The nose wing. David at 11:54 on 2026-11-23: "our curve has one control, kotor seems to have 3". The HQ answered: "A single arc can be
  pushed in and out, which is all Upper wing width does, but it can never grow a shoulder ... no amount of sliders on a one-control curve
  will fix a three-control shape."
- The jaw: "the jaw sliders bent to make up for a corner the construction could not reach".
- The eye opening: "What the handles cannot reach is KOTOR's pointed tips."
- pmhc04's forehead ran Forehead slope to the top of its range and still could not lean back far enough.

Cost: minutes per feature. One eye build and score took 85 ms. A nose refit takes about 10 minutes. The construction ceiling is also the
number behind every confidence statement. When David asks "are we confident the slider rebuild will be better than the :8801?", the answer is
the new construction's ceiling against the old one's.

It replaces the guide's prototype gate for constructions, because it answers the same question with a number. The guide's step 0, which
checks the premise of a change on KOTOR's 57 meshes before anything is built, stays.

### 9.4 When the construction ceiling fails

The construction is rebuilt from a different idea before any slider work, under the guide's rule "When patching stops working, rebuild the
construction". Options include more control points, a slider type that can make a corner (section 10.5), or cutting skin, which David
allowed on 2026-11-21 if it is procedural and good on every head.

## 10. Building sliders (link 8)

Version 1 had ten tests and no method. This section is the method. Its source is what worked this week: nose round 2, which David called
"the best system we've had on any feature so far", was "built from smooth mirrored bumps on its own part of the nose", each tied to one
measure.

### 10.1 Three kinds of slider

- **Local sliders** do the reaching. Each has one part as its support, and a fade.
- **Feature sliders** are what a player reaches for first, such as "Nose size" or "Eye shape" (decision 42). Each is a fixed mix of local
  sliders, so a head is still only its slider values (decision 47).
- **Global sliders**, such as face length, move every feature (decision 47). The sheet says whether local sliders are defined before or
  after the global ones apply.

Reason: decision 42 names feature-wide sliders, decision 47 names global ones, and version 1's rule "each slider moves only its own part"
forbade both. David on 2026-11-19: "if we really need one slider that acts on something else because 'it's natural', i can live with that."

### 10.2 Supports and fades

- A local slider's field is zero outside its support by construction, not by a fit. Reason: the rebuild's least-squares spread made every
  slider move most of the nose. With bounded supports, locality holds by construction and only needs checking.
- Where two parts meet, their fades overlap, so that the weights add to one across the boundary. A boundary where one side fades out and the
  other is held still is not allowed. Reason: every crease between features this week came from a fade or from held skin. Fading the new
  sliders out at the root "made a crease from eye to eye on every head". The brow crease was "the seam between a brow that moves and an eye
  area that is held still". The eye curve's "alcove" sat where its construction ended. Hidden vertices held at weight zero made notches
  under the jaw and at the mouth's corners.
- Where a feature meets skin that is held on purpose, such as the neck rim (decision 68), the fade is wide enough that the kinks pass, and
  its width is a setting with its own reading.
- Locality is measured on the built head, after the smoothing and the eye-curve step, and on generated parts. Reason: the old nose sliders
  moved the brows and lids by up to 2 mm through the build's smoothing and the eye-curve step. Inner corner depth folded the lid, because
  the lid is built from the skin.

### 10.3 The slider map

Before any slider is built, the feature sheet gets a slider map. Each row is one bend, feature line or proportion of the measure. It names
the one slider that sets it, and the readings that slider must hold still.

Reason: the guide says "Each slider sets one named measure and holds the others", and the nose handoff learned that "A hold that lives in
the solver's weights is not a hold. Upper wing width was specified to hold four things and holds two." A missing row in the map names a
missing slider before anything is built.

### 10.4 The design loop

1. **Coverage check.** For each part, find the main ways KOTOR's 57 targets vary. Check that the planned sliders of the map can explain
   most of that variation, for example 90%. If they cannot, a slider is missing before any building starts. This costs minutes.
2. **Start small.** Build a few hand-named local sliders per part, around 6 to 10 for the nose, of the round 2 kind: bounded support, a
   fade, mirrored, named in plain words.
3. **Solve every head** against its target, with no bounds yet and with a cost on large values (section 12.1).
4. **Take the residuals**, part by part. Stack the 57 residuals of one part, mirrored, and find the single movement that explains most of
   them across many heads. Principal components find it. A sparse method keeps it small in area.
5. **Make it a slider.** Restrict it to its part, with a fade. Draw it on the base head at both ends. A person names it in plain words. If
   nobody can name it, it is probably two things, so the part is split and step 4 is repeated. If its ends fold, it gets keys.
6. **Count what it buys.** Solve again and count the heads that moved from broken to a bit off, and from a bit off to fine. A slider that
   moves no head across a pass mark does not earn its place in the budget.
7. **Repeat** from step 3 until the rated readings pass on the share of heads David accepts, or the budget is spent. If the budget is spent,
   the next residual patterns are shown to David as pictures, and he decides. David on 2026-11-23: "if a couple more sliders can help, no
   problem."

A published method does steps 4 and 5 automatically: "Sparse localized deformation components" (Neumann and others, SIGGRAPH Asia 2013).
It learns local components from a set of meshes, with a penalty that keeps each small in area. It fits decision 50, "directions learned zone
by zone from the KOTOR heads, with soft edges between zones". It still needs a person to name each component and keys for the ends.

The least-squares spread of the rebuild's `design.py` is not this method and is not a shared tool.

Cost: about an hour per new slider, most of it looking and naming. Twenty sliders take about a day and a half, which is less than the four
days already spent on the nose.

### 10.5 Sliders that can make a corner

Some shapes need a sharp corner or a shoulder at a set place along a curve. Smooth bump fields cannot make one: smoothing the nose's fields
"costs shape fast". The design method must include a slider type that moves a corner and its sharpness along a curve, applied after the
build's smoothing, as the guide's slider kind "after" already is for mouth width and Cupid's bow. The fault readings must not punish a
corner that KOTOR has.

### 10.6 Ranges

1. Solve every head with no bounds, with a cost on large values.
2. Set each range from those values, plus a margin. David on 2026-11-19: "we might allow +/- x% tho on the max/min if we need more
   variety."
3. Check the range against the headgear volume (decision 9).
4. Test the ends and the pair corners (section 11), and repair them.
5. Solve the presets again, now inside the ranges.

A head whose unbounded solve runs far past where other heads go shows a missing reach, under the design loop, or a construction limit,
under section 9.3. Reason: solving inside old ranges and then setting ranges from those solves is a circle. pmhc04's forehead hit the top of
Forehead slope's range, and 10 lip heads sat at the top of Cupid's bow width.

## 11. Testing sliders (still link 8)

Each test below is something a slider must pass. Each gives its reason.

1. **One name, one main effect.** The slider moves its own row of the slider map strongly and other readings little. Reason: nose round 1's
   "Shape 2" could not be used. David rejected an eye tilt because "tilt changes the ends rather than just tilting".
2. **Holds without a solve.** The slider is moved alone on the base head and every preset, and every reading in its hold list is read.
3. **Same effect on every head.** Moving the slider by a fixed amount on the base head and on every preset gives the same movement within a
   tolerance. Reason: this is what David asked on 2026-11-19: "if we for example put a slider for 'nose width' at 0.45, do we agree it will
   give you the same exact nose whatever the starting point was". The rebuilt nose's ends were "only safe together with that head's other
   values". Version 1's rule 8 could not fail, so it is replaced by this test.
4. **No cancelling.** The cancelling ratio is read on every preset. A large ratio means sliders are working against each other. The cosine
   between two sliders is flagged only when it is strongly negative and the presets use both. Sharing skin is allowed. Reason: Wing depth
   against Wing base height had a cosine of -0.86, and the solve used them against each other down to -10.7. Two named sliders such as tip
   projection and nose length rightly share skin.
5. **Locality** on the built head and generated parts (section 10.2).
6. **Fades read** at both ends of the range, with the kinks.
7. **Symmetry.** At each end, our left side is compared with our mirrored right side on the base head. A slider that makes the head lopsided
   fails unless it is meant to be one-sided. Reason: the nose tip's only midline bump sat 0.71 mm to one side and moved one side of the tip
   about 30% more than the other (decision 78).
8. **Reversible, not dead, not a twin.** Moving it up and back returns the same head. It has a visible effect. No two sliders do the same
   thing (decision 48).
9. **Ends and pair corners, read everywhere, drawn where they fail.** Every end of every slider and every corner of every pair whose
   supports overlap is built on the base head, the starting heads and the presets nearest each end, and read with the fault readings, with
   the eyes open and closed where the eyes are near. Only the worst corners, and every corner that crosses a pass mark, are drawn as
   close-ups, with pmhc04 and Bastila. Reason: version 1 asked for about 44,000 builds drawn as close-ups for 20 sliders. Nobody looks at
   that.
10. **Ends repaired, not capped.** When an end fails, its movement is changed, for example with keys. Reason: David on 2026-11-19: "re-tweak
    them to avoid those issues rather than just cap them and lose variety". When a repair fails twice, the construction is rebuilt, or the
    corner is shown to David with its name and he decides whether players will go there. Cutting skin is an option.
11. **Which slider caused it.** When a preset has a fault, each slider is set to zero in turn to find which removes it. Reason: David asked
    for this on 2026-11-20.
12. **How close each preset is to folding.** A preset that sits one nudge from turning triangles is a fault in the preset. Reason: on
    Bao-Dur, Terena Adare, pfha05 and pmha06 the tip was already nearly folded at the solved values. Jolee's lip preset sat "on a knife
    edge".

## 12. Solving, guards, variety and feel (link 9)

### 12.1 The solve

- The solve makes a smooth objective small: a gap to the target part by part, with weights per part, a curvature or normal difference where
  the target is a set of values, and a cost on large slider values. The rated readings then judge the result. If the solve does well on its
  objective and badly on the readings, the objective is the wrong one, and the weights or the parts change. Reason: kinks are a threshold
  with no useful slope, so a solver cannot follow them. The guide's rule "Make sure the solver can move every slider" stays, with its coarse
  search for threshold-like sliders. Jolee's cost fell to 9.9 against 30.9 once a coarse search was added.
- The solve runs on what viewer 2 builds, never on a stand-in made elsewhere. Reason: the nose and the brow were solved on stand-ins and
  then looked different in viewer 2.
- Every solve report draws the residual's first component per part on the ten worst heads.
- Bastila and pmhc04 are always solved together.
- The system is fitted, not the heads one by one. Values that a fit sets outside the sliders, such as the lid's per-head values, are flagged
  as a fault. Reason: David on 2026-11-20: "our goal is to have a procedural system so i don't understand why we're fitting on the HEADS
  rather than on our sliders/the output."

### 12.2 Guards

A new construction, slider or preset ships to all 57 heads only when each head passes its guards. A guard checks what is not being worked
on: the other features' readings, turned triangles, plates, symmetry, the closed eye, the animations, the neck rim and the headgear volume.

The guard proposed here fails only when a rated reading crosses a pass mark for the worse: a head that was fine becomes a bit off, or one
that was a bit off becomes broken. A reading that moves inside its band is not a regression, because the rating says David cannot see it.
Readings without a pass mark are not guards until they have one. Reason: decision 72's rule, "no head gets worse on any measure" with a
2% tolerance, was found impossible to meet by the Face 3D HQ: "With 26 measures × 57 heads (1,482 readings) it is unmeetable; two measures
are read on a 0.25 mm grid where one step is already 12–17% of the mark." It blocked Upper wing width on one reading the HQ suspected was
itself faulty. Decision 72 stands until David accepts this replacement (section 14).

A guard checks what it is not optimising. Reason: on the nose, a guard picked the share of a move that flagged the fewest triangles, and
that share then read a measure badly (nose handoff).

### 12.3 Variety

After the presets pass, two checks run:
- The presets' spread on each likeness reading is compared with KOTOR's spread. Our heads must differ from each other as much as KOTOR's do,
  and in the same ways (roadmap B2).
- About 20 heads are sampled inside the ranges, as decision 48 allows, read with the fault readings, and shown to David on one sheet. He
  says whether they look like believable KOTOR faces and whether they differ from each other.

Reason: decision 48's second test. Local sliders do not carry KOTOR's correlations, so a random draw can give a narrow bridge with huge
wings, a nose nobody makes. The memory note "kotor-first-then-ranges" forbids testing random settings before the KOTOR heads are proven.
This check runs after, which is allowed.

### 12.4 Staleness

The feature sheet lists what must be rebuilt when its sliders change: every preset, the other features' presets that share the build, the
lid's per-head fits, the animation calibration of decision 62, and the paint masks. Every tool stops with an error, rather than falling
back, when an input is older than the sliders it was made for. Reason: the lid note found three silent fallbacks in one night, including a
stale slider dump and viewer 2 falling back to the fit head.

## 13. Done, fixed, and how results are shown (link 10)

### 13.1 Done

A feature is done when all of these hold:
- **No faults.** No head is broken or a bit off on any fault reading, apart from broken references. Reason: decision 43 asks for smooth
  heads everywhere.
- **Likeness on most heads.** Most heads read fine on the likeness readings. David sets the share. Every head that misses is named with its
  reason: a mesh limit, a construction limit, or a slider the budget did not allow. Reason: decision 43 says "mostly", and David said
  "don't chase perfection" (2026-11-21) and "i don't need it to be perfect" (2026-11-22). The mesh ceiling itself has misses.
- **Variety** passes (section 12.3).
- **David plays.** David moves the feature's sliders in viewer 2 from two or three starting heads, with a short list of things to try, such
  as "make Bastila's nose from the base head" and "push each slider to its ends". He says, one line per slider in his own words, what it
  does and what it also does that it should not. Reason: decision 48's feel test is his alone. This week's most useful slider feedback came
  from him moving sliders: nose round 1 on 2026-11-19, the eye tilt and eye width on 2026-11-20, and the rebuilt nose falling apart at its
  ends on 2026-11-23.
- **David's verdict**, in viewer 2, next to KOTOR.

A fault David reported is **fixed** when the reading of that exact part says fine on all 57 heads, apart from broken references, and David
agrees from the view he used. Reason: the memory note "measure-before-fixed" is about faults, not whole features. Version 1 merged the two
and made "done" unreachable.

### 13.2 Folding into live

A result that passes the guards of section 12.2 and is better on the rated readings goes into viewer 2's default without asking, as
decision 72 allows. The old preview code is deleted. A result that is better overall but worse on one part is shown to David with that part
named. Reason: the nose rebuild was "way way way better" to David and worse than live on root-top kinks, and version 1 did not say what to
do with such a result.

### 13.3 How results are shown

- Pictures come before numbers. David never judges numbers. He said "values don't mean much, so if you think it's a non question, tell that
  to the convo, otherwise show me comparisons" (2026-11-22). So an agent may settle a clear non-question on the readings, and send pictures
  when there is something to see.
- Every report has at least one overlay per part, from the views the part is judged from. Reason: "it's only via overlay you'll be able to
  convince me."
- Viewer 2, "In game" light, hair off, our heads next to KOTOR's. Sheets show our heads, not diagrams. A sheet must visibly show the
  difference it claims, zoomed on the part, without reading the caption. Reason: "the sheet is fucking cropped. I need sheets with our
  heads, not diagrams" and "live & held look identical to me" (2026-11-22).
- Every line drawn on a picture is checked against what it marks before anyone sees it.
- The agent looks at all 57 heads. David gets the ten worst by the readings, the heads he has named, and a small contact sheet of the rest.
  Reason: "you're gonna need another way to ask me than showing me everything all at once" (2026-11-19).
- Every question to David names the head, the view and the place on the face, with a picture. Reason: "what 1.18mm gap? tell me what i
  should be looking at and what you want from me" (2026-11-23).
- Picture links go inline. The viewer URL and the version are given every time.
- One feature at a time. Reason: "i CANNOT give feedback on 2 features at the same time" (2026-11-22).
- The report names what is broken first, and keeps what was measured, what was seen and what was not checked apart.

## 14. Conflicts with the roadmap and the guide

Until David decides each one, the roadmap's decision wins.

| Decision or rule | What this proposal changes | Asked of David |
|---|---|---|
| Decision 3: "within 0.5 mm of the KOTOR head, no zone worse than 0.75 mm" | Pass marks come from rating rounds, not millimetres | Retire decision 3 |
| Decision 42: one live solver turns every edit into FLAME weights, holding unedited measurements | **Decided by David on 2026-11-23: strictly model A.** Every slider and handle is a fixed, direct push of the skin. No solver runs at edit time. Holds come only from each slider's own movement. Solvers run offline only, for presets and power | Amend decision 42 in the roadmap |
| Decision 43: "mostly recreate" | "Done" is no faults everywhere, likeness on most heads | Confirm, and set the share per feature |
| Decision 47: global sliders | Kept, with local and feature sliders (section 10.1) | None |
| Decision 48: four tests | Variety and feel added as gates | None |
| Decision 49: size removed before shape | Size is a choice per feature | Confirm |
| Decision 53: heavy work in Rust | The shared readings, written in Python on 2026-11-23, are ported to Rust before they become shared tools | None |
| Decision 62: "calibration" is the animation step | David's ratings are now called rating rounds | None |
| Decision 70: Fable judges for prototypes | The construction ceiling replaces the prototype's judges. Judges stay only where David wants them | Confirm whether judges stay |
| Decision 72: no head worse on any measure, 2% tolerance | Guards fail only when a rated reading crosses a pass mark (section 12.2) | Accept or refuse the replacement |
| Decision 78 | Two worktrees wrote different decisions numbered 78 (the nose symmetry fix in `nose-lower`, and "the ten handles are a construction" in `eye-opening`) | Say which roadmap copy is authoritative, and renumber |
| Guide: prototype gate | Step 0 kept. The prototype step replaced by the construction ceiling | Confirm |
| Guide: 2 to 3 loops | Kept, on every link (section 4) | None |
| Roadmap: "Working in parallel on the head" | Links 1 to 5 may run in parallel across features | None |

## 15. How the work runs

### 15.1 One command per feature and version

Most of version 1's rules were already in the guide on 2026-11-21, and agents broke them anyway on 2026-11-22 and 2026-11-23. More prose
will not change that. So the checks are made mechanical. One command per feature and version produces:
- the stage table,
- the overlays for every part from every view,
- the readings of both families on all 57 heads,
- the guards,
- the rating page.

The HQ refuses any report that does not include that command's output. Reason: a rule that a tool enforces cannot be skipped by a tired
conversation.

### 15.2 Parallel links

Links 1 to 5 touch no sliders and no shared code, so they may run on several features at once. The nose goes through links 6 to 10 first,
if David agrees. Reason: version 1 froze every other feature until the nose finished all ten links. That clashes with the roadmap's
"Working in parallel on the head" section and with David running the lid, lips, brow, nose and eye opening at once on 2026-11-22. The
failures of the week started at links 1 to 4, which is where parallel work pays.

### 15.3 The nose as the first full run

The nose is the furthest along: one part, the root's top, has a rated fault reading, and the wing has a working bend reading. It is not
close to done. The wings, tip, base and Dorak's nostril sill have no rated reading, and the bridge has none either. Its next steps are:
1. Rate a likeness reading and a fault reading for every part, on live first.
2. Run the mesh ceiling with the rated readings, head by head, and report the wing shoulder and any other mesh limits.
3. Run the construction ceiling of the current nose fields.
4. Build the slider map and run the design loop.

### 15.4 Shared tools

The shared plumbing is generic, and each feature supplies its own definitions. Reason: the guide's rule "Build from what the feature really
is". The eyes need paint masks, both lid states and a turning axis. The wings need their own landmarks.

The tools that exist since 2026-11-23 live in the `nose-lower` worktree and are not committed: the Python scripts `zone*.py` in
`crates/character_customisation/tools/python/nose_rebuild/`, and the Rust tool `src/bin/zone_kotor.rs`. The nose rebuild's data lived in a
conversation's scratch folder that may be gone. So the first step is to commit the tools and the data they need, and to port the readings
to Rust. A system whose tools can disappear cannot be a template.

To build:
- the bend matcher of section 6.1, from the nose slices' `breaks.py`,
- the normal readback of section 6.2,
- surface types and feature lines (section 6.3),
- outline overlap and turntable silhouettes (section 6.4),
- the plate-distance reading (section 6.6),
- the residual analysis and the slider map table (section 10),
- the cancelling ratio and the same-effect test (section 11),
- the two-question rating page generator, with repeats and random draws (section 8),
- and the one command of section 15.1.

### 15.5 Painted features

Painted shapes, such as the lip paint and the brows, go through the same chain. The probe is the painted outline. The reference is KOTOR's
texture as viewer 2 renders it on KOTOR's head. The likeness readings are the outline's structure and its overlap, and the taper at its
ends. Reason: most of David's lip complaints were about paint: "our paint still does not tapper/point enough at the edge", "carth lower lips
omfg the shape of the paint is atrocious", "Paint shape i still find ugly, particularly on the top lip."

### 15.6 Fewer vertices

Roadmap step B5 asks that everything still works with fewer vertices. David listed it on 2026-11-19: "Make sure all of that still work
either lower-poly or with sliders rahter than weight." The feature sheet records whether its construction must survive a lower-poly mesh.

### 15.7 Notes and conversations

- Each feature keeps one note. It holds the feature sheet, the proof numbers, the rating results and known misses, the stage table, the
  ceilings and the open faults. Every brief points to the note and to the guide.
- A conversation started to do a link does it without asking. Reason: David on 2026-11-20: "if a convo is launched to do x, no need to ask
  'shall i do x now?'".
- A conversation past about 600k tokens stops and starts a fresh one from its note (memory note "fresh-conversation-at-600k").
- Sub-agents are used for research, reviews and judging, never for building (guide).

## 16. Corrections to version 1

The reviews found these errors in version 1. Version 2 does not repeat them.

- **"its free fit is proven" (version 1, section 11.1).** False. The free fits had 41 fine root tops against live's 43, and the mesh cannot
  make the wing shoulder on 10 heads.
- **"the mesh is not the limit" (section 7.1).** It held at the median only, measured with the old slices, which version 1 itself called
  blind at the root.
- **The stage table (section 7.2)** left out the sliders built on the free fit's root, with 11 fine root tops and 29 broken, the largest
  loss of the build.
- **"the cleaning and the root blend broke 10 heads that the sliders then inherited".** Overstated. The cleaned targets had 13 broken root
  tops and the sliders on them had 4. Most of the damage became "a bit off", which rose from 7 to 18.
- **"The sliders were local and named" as a habit of the nose rebuild (section 1).** False. The rebuild's sliders were neither local nor
  untangled. The rebuild came close at its presets, not as sliders. Its zone measure was also built after the fit, not before.
- **"KOTOR's heads sit up to 1.45 mm off our midline" (section 3.2).** No source. The brow slices note gives a median of 0.5 mm and at most
  2.9 mm.
- **"close to the spread between heads" (section 3.2), of subdivision.** Softened. The brow slices note says the fold check passes at the
  median by only 1 to 2 times and fails at the 95th percentile.
- **"David said it three times in four days" (failure 4).** He said shape, not millimetres, at least six times: 2026-11-18 at 19:56,
  2026-11-19 at 20:31, 2026-11-21 at 08:09, 2026-11-23 at 00:14, 11:54 and 12:48, and again at 15:49.
- **"David does not call any feature 'really really good'" (section 1).** He called some eye curve heads "really really good" on
  2026-11-21. No feature is really good on every head.
- **The first rating page's story (section 6).** David's "i don't get wha you're asking me" answered a chat message describing the page,
  not the page itself. The lesson, short text, still holds.
- **"Today no step of the chain is allowed to report success" (section 2).** This described a proposal as if it were the present. Today
  almost no reading has been rated.
- **Decisions "1 to 77".** The `nose-lower` copy of the roadmap has decisions 78 and 79, and a different decision 78 exists in the
  `eye-opening` copy.

## 17. Questions for David, one feature at a time

These go on the roadmap's board and are asked one at a time, never together. Reason: decision 26 and the memory note "one-feature-at-a-time".

The system as a whole:
1. Do you accept this chain, with its two families of readings and its two-question rating rounds?
2. Will you retire decision 3, and replace decision 72's guard with the pass-mark crossing of section 12.2?
3. Should Fable judges stay anywhere, now that rating rounds and the construction ceiling exist?
4. May links 1 to 5 run on several features in parallel, with the nose going first through links 6 to 10?

The nose, when it is asked about:
5. Do the soft dips across the root on Bastila, Commoner A female and pfha02 matter? A picture of Bastila's band next to KOTOR's goes with
   the question.
6. What share of heads must read fine on likeness for the nose to be done?

The eye, when it is asked about:
7. Are KOTOR's sharp painted points, such as the cat's-eye corners, part of the look to match?

Each further feature, when it starts:
8. Is size matched or taken out for this feature?
9. What is its slider budget?

## 18. What the next reviewers should check

- Does any rule here conflict with a roadmap decision, the guide or something David said, beyond the table of section 14?
- Which failure of the last week would this version still not prevent?
- Are the likeness readings of section 6 enough to tell whether our nose is pmha04's nose? Would the bend matcher and shading readings have
  agreed with David where the kinks did not?
- Does the design loop of section 10.4 produce sliders a player can name, while still reaching the targets?
- Is the two-question rating round affordable in David's time, and is it statistically sound?
- Is any word in section 2 still used in two senses anywhere in this document?
- What would a reviewer cut to make this cheaper without losing a gate that matters?
