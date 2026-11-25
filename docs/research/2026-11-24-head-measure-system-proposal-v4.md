# One system for head measures and sliders (proposal, version 4)

Written on 2026-11-24, after the nose was built with version 3 and David validated it. Nothing in it is decided until David says so. Where
it conflicts with a roadmap decision, section 13 lists the conflict, and the decision wins until David answers.

Version 4 keeps version 3's chain, readings, proving rules, pages, tests, guards and done bar. It changes only what the nose showed to be
wrong or missing, and section 15 lists every change. It was amended in place on 2026-11-24 at night, at David's request, with what the jaw
showed (`docs/research/head-notes/kjk-jaw-v4-2026-11-24.md`, from "Link 9, the coverage check of the other parts" on). Those amendments are in
sections 5.1, 6.1, 9.3, 9.4, 9.5, 10, 12.1 and 12.3, each with its reason. A test or check that the nose skipped stays in the plan. Skipping it was a gap in the
work, not a finding that the test is unneeded, and section 2b lists what the nose still owes.

Version 3 is `docs/research/2026-11-23-head-measure-system-proposal-v3.md`, and version 2 is
`docs/research/2026-11-23-head-measure-system-proposal-v2.md`. Version 2's three reviews are
`docs/research/measure-system-reviews/v2-review-1-opus.md`, `v2-review-2-opus.md` and `v2-review-3-fable.md`. The pilot is
`docs/research/head-notes/kjk-measure-pilot-2026-11-23.md`. The root fault readings are in
`docs/research/head-notes/kjk-measure-root-faults-2026-11-23.md`, and the nose that was built with them is in
`docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`. All of these are on the branch `character-customisation`.

All times are UTC, as the transcripts store them. David's clock is one hour later.

Version 3 was shorter than version 2 on purpose, and version 4 keeps that length. Version 2 had 1,044 lines, and the reviews pointed out
that agents skip parts of long briefs, as they skipped parts of the guide. Where version 2 already said something well and no review
objected, versions 3 and 4 keep it in one line and point to version 2's section.

## Contents

1. The goal
2. What the pilot showed
2b. What the nose showed
3. Words
4. The chain
5. Readings
6. Proving a reading
7. Asking David
8. Ceilings and targets
9. Building sliders
10. Testing sliders
11. Solving, guards and variety
12. Done, fixed, and how results are shown
13. Conflicts with the roadmap, the guide and the memory notes
14. How the work runs, and what it costs
15. Changes from version 3
16. Questions for David

## 1. The goal

The goal is a creator in which a player can make any head that fits KOTOR's look, and have fun doing it. KOTOR's 57 human heads prove
that the creator is powerful enough. They are not faces to copy exactly. David on 2026-11-19 at 20:20: "My end goal is 'it's fun to build
and it's powerful in what it can achieve' and a proxy to 'powerful' is replicating kotor heads".

Two shapes match when they have the same ridges, valleys and corners, turning the same way, in the same order along the feature, through the
same landmarks, at proportionally the same places. A small distance follows from a match. It is not the match itself. David on 2026-11-23
at 11:54: "the goal isn't just how far are we in area, it's in SHAPE".

This proposal has one more rule at its centre, from David on 2026-11-23 in the evening: "i'd expect our measurements to be OBVIOUSLY
showing that a head is broken, so when you show me a broken head i go: 'huh??? why didn't u pick it up?????'" So the system's first job is
to find every broken head before David does. Its second job is to tell whether a head is KOTOR's. Its third job is to build sliders that
reach KOTOR's heads without breaking anything.

## 2. What the pilot showed

The three reviews of version 2 asked for a pilot before the plan was trusted. It ran on the nose on 2026-11-23, on David's 25 verdicts of
that afternoon and on a new page of 21 cards he answered that evening. The full numbers are in the pilot note. These are the findings that
change the plan.

1. **The readings already flag the worst broken heads.** The root-top kinks (an extra bend of our profile that KOTOR's does not have
   nearby) and a new local shading reading both rank pmha04 first and Terena Adare second of 57. David called both "CLEARLY broken".
2. **They miss three broken roots.** David called the root of Bastila, Zez-Kai Ell and comm_b_m "Different" on the evening page, which he
   then said meant "would not pass". No reading flags them. The pictures show three different faults:
   - Bastila: at 6 mm from the middle, KOTOR's skin turns into the brow about 2 mm above the eye line, and ours about 9 mm above it. A dark
     band crosses our root where KOTOR's bridge highlight carries on up.
   - comm_b_m: our brow sits 1.5 to 2 mm behind KOTOR's, with no forward bulge.
   - Zez-Kai Ell: the whole root profile sits 2 to 3 mm too low.
3. **David's hypothesis is half right.** He said: "our brows meet the nose way higher". At the sides of the root, our junction with the
   brow is higher than KOTOR's by a median of 1.25 mm, and by 2 mm or more on 25 of 57 heads. In the middle of the root, it is lower on
   every head David failed. The middle reading agreed with his evening answers at 0.64, but with his afternoon verdicts at only 0.08, so
   it is not proven.
4. **Shading reads likeness at the level of versions.** The angle between our normals and KOTOR's falls from live to the rebuilt nose on
   the tip (10.6 to 8.2 degrees), the wings (12.0 to 7.7) and the bridge (8.2 to 7.1). It does not move at the root (14.5 against 14.7).
   That is what David said of the rebuild: better shape, root still bad.
5. **Shading does not read faults, unless it is split.** The whole angle mostly reads broad tilt and the brow's height. It agrees with
   David's verdicts at 0.24 to 0.41 at the root. The local part alone (each normal picture minus its own 3 mm blur) agrees at 0.53 and
   finds the craters. Most heads read exactly zero on it, so it cannot rank the middle.
6. **The identity test works and costs nothing.** For each of our noses, the 56 KOTOR noses were ranked by shading. With the rebuilt nose,
   the head's own KOTOR nose is nearest on 31 heads and in the nearest three on 51. With live it is nearest on 20. On the wings alone it
   is nearest on 45 heads with the rebuild, against 10 with live. At the root it is nearest on only 7.
7. **The bend matcher works where a line has real corners, and fails on soft surfaces.** On the wing slice at the tip's height, with a
   bend counted as real on its own head when it survives an extra smoothing of 0.5 mm, KOTOR has a corner on 66 of 90 sides, live on 43
   and the rebuilt nose on 20. KOTOR against its own mirror reads zero. On the root, the same matcher reads as many bends on KOTOR against
   its mirror as on our head. A smoothing of 1 mm or more removes every corner, KOTOR's included.
8. **An absolute likeness question collapses into a pass verdict.** David answered "Same" for our Kreia next to KOTOR's Bastila. He then
   said: "i was grading 'would i give that a pass'". So an absolute question gives a pass mark, never a likeness mark.
9. **The shading reading's floor is high at the root.** The root taken from the free fit, the nearest thing to a perfect root on our mesh
   that exists, reads 11.8 degrees against live's 14.5.
10. **Mirror pairs hide wobble.** A reading that takes the median over slices read in mirror pairs gives a wobble of exactly zero. The
    wobble must come from moving the slices by 0.5 mm instead.

## 2b. What the nose showed

Version 3's plan for the nose (section 14.4) ran from 2026-11-23 to 2026-11-24. David validated the result on 2026-11-24: "i can definitely
validate the nose at it is today, the sliders all make sense". He called it the biggest success so far on any face feature. It is viewer
2's default nose and roadmap decision 80. These are the findings that change the plan.

1. **Two fault readings flag all six broken roots.** The root-top kinks, re-proven on KOTOR's own triangles without subdivision, rank
   Terena Adare first and pmha04 second. A new trough reading finds the band across the root that Bastila, Zez-Kai Ell and comm_b_m share.
   It reads viewer 2's "In game" light on the normal pictures, and measures how far the shading dips below the brightest points within
   8 mm above and below, ours minus KOTOR's. All six broken heads are in its top 15. Junction height and brow depth were not needed.
2. **The trough reads better from the pictures than from the mesh.** Read on the mesh's own normals, it agreed with David's answers at
   0.30, against 0.46 from the pictures. The pictures stay.
3. **A millimetre fit to a clean target keeps the bends.** The sliders were fitted in millimetres to cleaned free fits of KOTOR's heads,
   which already carry KOTOR's bends. The readings then checked every build. No structure term was needed in the fit. A millimetre fit
   loses bends only when its target lacks them, as round 6's did.
4. **A slider's value should be a movement on the target.** Each local slider is a handle: one point of the feature moved one way. A
   head's value is how far that point moves on the head's target, in millimetres. KOTOR's spread then sets the ranges directly, and no
   pair of sliders can reach a head by cancelling each other.
5. **Fades sized by movement stop the ends from breaking.** With each fade at least 2.5 times the slider's largest movement, ends that
   leave a crease sharper than 90 degrees fell from 30 of 40 to 4 of 50.
6. **Whole-feature sliders must move the feature relative to the face under it.** Nose depth first pushed a patch of skin straight in or
   out, and David saw a rectangle. The fix fills the face under the nose with a smooth surface from the skin around it. Depth then grows
   the nose out of that surface, in proportion to each point's height above it. Height slides the nose along it. Both fade out before the
   root, which has its own sliders.
7. **Holes must stay out of the sliders that would close them.** Upper wing width at its high end and Wing height at its low end turned
   the nostrils inside out. The wing sliders now fade to zero within 8 mm of the nostril openings. Moving the inside of each nostril as one
   piece with the skin around it was tried and made the ends worse.
8. **Every slider fitted to the free fits was a field.** Version 3 said the wing at the tip should be a curve construction. The validated
   nose is all fields, wings included. Curves stay the right choice for features David describes by edges and lines, such as the eye
   opening.
9. **The nose skipped several checks.** It went live without the slider tests for pair corners, along the travel and symmetry at the ends
   (section 10, tests 6 to 8), without the variety sheet (section 11.3) and without the three-part guard (section 11.2). These are owed.
   The nose is not done by section 12.1 until they pass or David accepts what they find.

## 3. Words

Each word has one meaning. Agents and David use these words and no others for these things. Old words are given so that notes can be read.
This list keeps version 2's section 2 where no review objected, and fixes the words the reviews found used in two senses.

**Heads and versions.**
- **KOTOR head**: one of the 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods. **Game heads** are the 45 from the two games.
  **Mod heads** are the other 12.
- **Reference**: one KOTOR head prepared for reading one feature, always KOTOR's own mesh or paint, never our free fit of it. The 21 haired
  heads use their bald references (decision 71).
- **Broken reference**: a KOTOR head that cannot be read for one feature, named only after a picture shows the fault and David agrees.
- **Our head**, **base head** (every slider at its default), **version** (one complete build), **live** (what viewer 2 shows by default on
  port 8765), **candidate** (a version served on its own port). Every picture names its version.

**Places.**
- **Zone**: one of the roadmap's eight regions (decision 10). When David says "zone measure" he means the skin one measure reads. This
  document calls that skin a **region**.
- **Feature**: a part of the head a player edits as one thing. **Part**: a named piece of a feature's region, bounded by landmarks.
- **Landmark**: a named point found by a written rule on every mesh. **Boundary owner**: the feature that owns the skin at a landmark where
  two features meet.
- **Head frame**: millimetres, with the eye line at y = 0, x running to the head's left and z pointing forward, from the eye centres.
  **Mirror line**: each KOTOR head's own middle, found from its eye centres. KOTOR's heads sit off our middle by a median of 0.5 mm and at
  most 2.9 mm.

**What is looked at.**
- **View**: a camera direction and distance, in viewer 2's "In game" light, hair off. **Slice**: the line where a plane crosses the skin,
  front only (old word: cut). **Profile**: the slice through the middle. **Outline**: the edge of a feature seen from one view.
- **Bend**: a peak of curvature along a slice or an outline. It has a position along the line (a share of its length from a landmark), a
  sign (convex or concave) and a sharpness (its turn in degrees over 0.75 mm each side).
- **Real bend**: a bend of one KOTOR head that survives an extra smoothing of 0.5 mm, at the same place and sign and at least half the turn,
  on that head. Whether other heads share it is reported as a fact. It is never the test. Version 2's vote across heads is dropped,
  because it would call Male C3's nose kink and Jolee's wing shoulder faceting.
- **Trough**: how far the shading of a vertical row dips below the brightest points within 8 mm above and below it, in viewer 2's "In
  game" light. The trough reading is our deepest trough minus KOTOR's.
- **Junction**: where the root's slope turns into the brow, read on each vertical slice as the height where the skin has come halfway
  forward from the root's deepest point to the front of the brow.

**What is compared.**
- **Place** is a position in the head frame, in millimetres. **Size** is a length or an area. **Proportion** is a ratio of two lengths.
- **Descriptor**: a number read on one head alone, such as the position of the wing's corner along the slice.
- **Line-up rule**: what is taken out before shapes are compared. The default is a Procrustes fit on the part's landmarks, without scaling
  when the feature keeps size.
- **Shape**: what is left after the line-up rule, read by structure and overlap. **Structure**: the list of real bends of a shape, with
  their order, signs and positions.
- **Overlay**: our shape drawn on KOTOR's after the line-up rule. **Overlap**: shared area over combined area. An open line, such as a
  slice, is closed first by the straight line at the shallower of its two ends.
- **Gap**: the mean two-way distance between two lines or surfaces after the line-up rule, in millimetres (old words: residual gap,
  shape-only gap). It is a candidate reading like any other. It is never called shape.

**Readings.**
- **Reading**: a named formula that takes one part of one head and, for a comparison, its reference, and gives one number. Its **score** on
  one head in one version is that number.
- **Fault reading**: finds damage on our head that its own KOTOR head does not have there. Its verdicts are **fine**, **a bit off** and
  **broken**.
- **Likeness reading**: compares our part with its KOTOR part. Used on two KOTOR heads, it gives their **spread**.
- **Kink**: a bend of ours with no bend of the same sign on its own KOTOR line within 2 mm, or sharper than that KOTOR bend by more than a
  set factor. A bend of ours at a KOTOR bend's position, with the wrong sharpness, is a likeness miss, not a kink.
- **Missing bend**: a real KOTOR bend that our line lacks.
- **Identity test**: for one part, whether our head is nearer its own KOTOR head than any other KOTOR head, by a likeness reading. It
  reports the rank of the own head.
- **Wobble**: how much a score moves when nothing a person would notice changes: a slice moved by 0.5 mm, or a KOTOR head against its
  own mirror where the reading is not built from mirror pairs.
- **Floor**: a likeness reading's score for the free fit against KOTOR. A pass mark below the floor means nothing.
- **Measure**: one feature's references, line-up rules, readings, proof numbers and pass marks together. In decisions 49 and 72 and in the
  guide, "measure" means what this document calls a reading.
- **Proof**: the checks of section 6. **Rated**: a reading whose pass marks come from David's answers.
- **Pass mark**: the score where David's verdict changes, set only from his answers, and only above the wobble.
- **Broken list**: every head David has called broken on any part, with the part, the view and his words. **Known miss**: a head on the
  broken list that no fault reading flags.

**Building.**
- **Free fit**: our mesh pulled vertex by vertex onto a reference, with a penalty on bending and on sliding, and no sliders. **Mesh
  ceiling**: the free fit's scores.
- **Construction**: code that builds part of the head from controls, such as the eye curve or the lid piece. **Curve construction**: one
  built from a curve with a bounded number of **curve points** (old word: the eye's ten handles). **Field construction**: one built from
  fields.
- **Field**: a fixed movement of the skin for one unit of a slider (old words: bump, push).
- **Handle**: the one point and direction a local slider is named after. A head's value for that slider is how far the point moves on the
  head's target, in millimetres.
- **Face under a feature**: the skin a feature sits on, as if the feature were not there. It is filled in by a smooth surface from the
  skin around the feature. A point's **relief** is its height above it. **Support**: the
  skin a field may move. **Fade**: the band where its weight falls to zero. **Key**: a point along a range where the field changes.
- **Construction ceiling**: the scores when every control of a curve or piece construction is solved freely. For a field construction it
  is the coverage check of section 9.4.
- **Generated part**: a piece built from the skin after the sliders run, such as the lid piece or the paint masks.
- **Target**: what the sliders aim at for one KOTOR head, a cleaned free fit or a set of descriptors. A KOTOR head is never called a target.

**Sliders and solving.**
- **Slider**: a control a player sees. Every slider is a fixed, direct push of the skin, and no solver runs while a player edits (model A,
  decided by David on 2026-11-23). **Drag point**: a slider the player moves by dragging a point on the head.
- **Local slider**, **feature slider** (a fixed mix of local sliders), **global slider** (moves every feature, applied first).
- **Slider map**: a table in the feature's note. Each row is one bend, descriptor or proportion. It names the one slider that sets it and
  the readings that slider must keep still, its **hold list**.
- **Hold**: a reading a slider keeps still by its own movement. **Constraint**: what a solve keeps still (old phrase: held to live).
- **Gain**: how much a slider's own row of the slider map changes per unit of the slider.
- **Solve**: finding one KOTOR head's slider settings by making an objective small. A solve is never called a fit. **Setting**: one
  slider's number. **Preset**: the settings from one solve. **Stand-in**: the head built from a preset. **Starting head**: a preset
  offered to the player (decision 39).
- **Leftover**: after a solve, what the stand-in still misses, read with the readings, part by part (old word: residual).
- **Range**, **end**, **pair corner**, **cancelling ratio**: as in version 2, section 2.7.

**Checks and verdicts.**
- **Turned triangle**: a triangle whose face points the wrong way after a change (old word: fold). **Fold** keeps only decision 54's
  meaning, an anatomical crease in the paint. Putting a result into viewer 2's default is **going live**.
- **Guard**, **feature sheet**, **verdict**: as in version 2, section 2.8. **Stage table**: the scores of every step that makes the
  targets and sliders, on all 57 heads.
- **Fixed**: said of one fault David reported (section 12.2). **Done**: said of a whole feature (section 12.1).

David's own fault words map to readings as follows. A crater, a pit, a dimple or a sunkhole is a local shading fault and a kink. A crease, a
bar or a seam is a local shading line and a kink on the slices that cross it. A band or a soft dip is a trough. "Inside out", a flap or a plate is a turned triangle or a plate standing apart. A cup or a cavity is a likeness miss in
structure.

## 4. The chain

Every feature goes through these links in order. A link starts when the one before has passed its gate.

| Link | What it produces | Its gate |
|---|---|---|
| 1. Feature sheet | Region, parts, landmarks, boundary owners, references, line-up rules, states, views, slider budget, curve or field | Checklist complete |
| 2. Reference check | Pictures of the feature on all 57 KOTOR heads, front, three quarters and profile | Looked at by the agent; doubtful heads go to David with a picture |
| 3. Fault readings | Readings that flag every head on the broken list | Section 6.1, with zero known misses |
| 4. Likeness readings | Readings that tell KOTOR's heads apart and prefer the version David prefers | Section 6.2 |
| 5. Asking David | Pass marks and likeness choices | Section 7 |
| 6. Mesh ceiling | What the mesh can reach, head by head | Every miss named as a mesh limit or a reference fault |
| 7. Targets | One target per head, with a stage table | No step makes the scores worse without a stated reason |
| 8. Construction ceiling | What a curve or piece construction can reach | No large gap to the mesh ceiling |
| 9. Sliders | The slider map, the sliders, an early play by David | Sections 9 and 10 |
| 10. Solve, guards, variety | Presets, ranges, guards, a variety sheet | Section 11 |
| 11. David plays and judges | Feel and the verdict | Section 12 |

Reasons for the order. A solver matches what the readings read and ruins what they do not, so the readings come first. Fault readings come
before likeness readings, because a broken head shown to David as "close" is the failure he named. A slider fitted to a broken target
copies the target's faults, so every stage is scored.

**Loop limit.** Between two times David looks, the work runs at most two rounds of fixes, whatever links they touch. A feature stops for
David after eight rounds in all. Reason: the guide's rule of two to three loops was meant for a whole piece of work. Version 2 applied it
per link, which allows thirty rounds per feature. David on 2026-11-23 at 12:48: "i keep having 10 loops on noses. I'd really want to just
finish up."

**Features measured before version 3 start at link 1.** David said this on 2026-11-24, when the chin and jaw were the next feature. The
jaw, the chin and the throat already have measures (`jaw.rs`, `under_jaw.rs`, `chin_neck.rs`), and the eyes, the lips, the brow and the
cheeks have their own. These measures were built before this chain existed. They read rows, such as widths, slopes and the chin's
projection, and outlines, such as the jaw seen from the front and the profile from the chin into the neck. They do not split KOTOR's own
heads into parts with landmarks, so a fault inside a part, such as a crater, a crease or a band, never reaches them. They were never
checked against a broken list. An old measure is therefore a candidate reading for links 3 and 4. It is never counted as a proven
reading, and its feature goes through every link from the feature sheet on.

**When David finds a broken head the readings missed.** The head goes on the broken list, the feature goes back to link 3, and no page or
report goes to David until a fault reading flags that head. This is the memory notes "broken-first" and "measure-before-fixed".

## 5. Readings

A measure has two families of readings. Fault readings find damage. Likeness readings say whether our part is KOTOR's. A reading belongs
to one family. A reading that sees both, such as shading, is split into a local part (faults) and a broad part (likeness), as the pilot did.

The menu below says what each reading is for, and what the pilot showed. The feature sheet picks from it and says why it leaves any out.

### 5.1 Fault readings

- **Kinks on slices.** Our profile's bend against the strongest bend of the same sign that KOTOR has within 2 mm. Proven and rated at the
  root's top (0.70 against David's 25 verdicts), and proven again on KOTOR's own triangles without subdivision.
- **Local shading.** Each normal picture minus its own 3 mm blur, ours against KOTOR's, as the share of pixels over 10 degrees and the
  largest connected patch. It finds craters and creases that fall between slices, as on pmha04 and on the line down Terena Adare's bridge.
- **Trough, for bands.** Bastila's band is a soft change in how much the skin faces up, about 4 to 8 mm wide. The trough reads it, from
  the normal pictures in viewer 2's light. With the kinks, it flags all six broken roots (section 2b). It also flags sith_app, Zherron and
  pmha01, which David passed, and he agreed to count those flags as right.
- **Junction height** and **place of the neighbour** (the brow's depth, the whole root's height). Not needed at the nose's root, because
  the kinks and the trough flagged every broken head. They stay on the menu for the brow.
- **Turned triangles**, **plates standing apart**, **our own asymmetry**, **eyeball through skin**, as in version 2, section 6.6.
- **Roughness against the target, per head.** The mean difference, in degrees, between how much each pair of neighbouring triangles bends on
  our build and on the head's own target, per part and per head (`jaw_v4/rough_check.py`). It flags lumps and creases too small for the fold
  check. Reason: the jaw's fold check counts only bends over 40 degrees, and it missed lumps along the seam on pmha02's own build that were
  plain in the picture.

### 5.2 Likeness readings

- **Broad shading.** The angle between our normals and KOTOR's after the 3 mm local part is removed, per part, from the front and three
  quarters. It read the rebuild's gain below the root. Its floor is reported next to every score.
- **Identity test**, per part, with broad shading. It needs no pass mark, because it is a ranking. It is the third clause of decision 3,
  which decision 43 still relies on.
- **Structure on slices and outlines.** Real bends matched per head: missing, misplaced and mis-sharpened. It fits lines with real corners,
  such as the wing at the tip, the lip's ends, the lid's edge and the brow's line. It does not fit soft surfaces such as the root.
- **Proportions and descriptors.** For example the root's width over the eye spacing, or Dorak's nostril end height against the sill
  between the nostrils, read on the nose's lower edge from the front and from below. The nostril hole is a landmark for where the tip ends,
  not a target. David on 2026-11-21 at 23:04: "not that we care about the holes themselves".
- **Outlines and overlap** from the feature's views, as in version 2, section 6.4, with open lines closed as section 3 says.
- **Gap.** A candidate likeness reading. It went the same way as David's version verdicts on the rebuild.

Dropped: **feature lines** (ridge and valley lines). On KOTOR's coarse meshes they mostly find facet edges, and the shading readings do the
same job. Deferred: **surface type**, until a named fault needs it. The turntable every 20 to 30 degrees is kept only for the final check,
on the ten worst heads and on Bastila and pmhc04.

### 5.3 Combining readings

A head's verdict on a part is not the worst of every reading. With twenty readings, each wrong on 5% of heads, two heads in three would be
"a bit off" on something by chance. Instead, each part keeps the one or two fault readings that best agree with David, and a head is
broken on that part when any kept reading says broken. Parts are weighted by what David says matters. David on 2026-11-19 at 20:31: "if
you're a little off on the cheek or a random part of the forehead no one cares".

## 6. Proving a reading

### 6.1 Fault readings

A fault reading is proven when all five of these hold, part by part, with the numbers written in the feature's note:
1. **It flags every head on the broken list for its part.** This is the first gate. A reading that misses a head David called broken is
   not finished, whatever else it does.
2. It reads near zero on every KOTOR head against itself.
3. Its wobble is reported before and after smoothing, and with the slices moved by 0.5 mm. A wobble of exactly zero is checked, not
   trusted.
4. It finds each fault in the place David names, drawn as a mark on the picture.
5. Its points are drawn on KOTOR's own mesh from the front, three quarters and the side, on the five heads where it is least sure, and the
   agent says in words what each point lands on. Reason: a brow reading once passed its checks while reading the rim of the eye's hollow.

A measure made during a fix, to find or to score a fault that David showed, is checked on a picture of that fault before any fix is tuned
by it: the measure's worst point must land where David's fault is, and must shrink when the picture improves. Reason: on the jaw, a bump
measure pointed at one of the chin split's new vertices, which always sits halfway between its parents and cannot be a peak, and a cone
measure read a beak that was really an overhang. Each cost a round of fixes that changed nothing David could see.

### 6.2 Likeness readings

1. **It ignores what nobody notices**: the slice moved by 0.5 mm, and KOTOR's mirror where the reading is not built from mirror pairs.
2. **It tells KOTOR's heads apart**: each KOTOR head's own other side, or its own unshifted slices, are its nearest match.
3. **It prefers the version David prefers**, on the verdicts he has given (the rebuild against live, for the nose).
4. **Its floor is measured**: the free fit's score against KOTOR.
5. **Its points are drawn on KOTOR's mesh**, as in 6.1.
6. **It changes smoothly** when each slider of its part moves in small steps. Reason: the kit's "width at the widest row" jumped by up to
   1.7 mm when the widest row changed.

## 7. Asking David

### 7.1 What a page asks

Every card shows KOTOR's head beside ours, in viewer 2's light, each head with its own skin, close up from the feature's views. The page
has one line of text and no numbers. Every card has, in this order:
1. **"This is broken"**, a plain button. A broken flag goes on the broken list. It never counts as a pass answer or a likeness answer.
   Reason: David on 2026-11-23: "you should go and ask me plainly / let me say 'ok there's a huge issue'. That would help me be more at
   ease to then answer other things without being scared that i'm mis directing u."
2. **"Would you pass it?"**, as Pass, A bit off, or Fail, per part. These answers set the pass marks of fault readings. Reason: the pilot
   showed that David answers any absolute question this way.
3. **"Which one is this?"**, when likeness is asked. Our part beside two KOTOR parts, its own and another head's, in shuffled order. The
   other head is drawn from the heads the identity test ranks nearest, so the choice is not trivial. Reason: an absolute "Same?" question
   became a pass verdict, and David saw at once that our Kreia is not KOTOR's Bastila when he looked for it.

A fourth question, "Which is closer to KOTOR, left or right?", is asked only to choose between two versions of ours.

### 7.2 Which heads, and how many

- The agent runs the fault readings on every head and looks at every close-up before a page is made. If the agent sees a broken head that
  no reading flags, the page waits until a reading does. This is the memory note "broken-first".
- About 20 to 30 heads per page. At least half are drawn at random. The rest are the heads on the broken list and the extremes of the
  readings. Reason: picking only the best and worst by the reading under test flatters it.
- Repeats are a whole short page a day later, not five hidden cards. Reason: five repeats cannot measure David's consistency. His
  answers moved between the two pages of 2026-11-23 (comm_b_m went from fine to fail).
- The chat log of David's verdicts, with head and view, is the first source. A page is sent only when the log is thin.
- A pass mark is set only where enough heads sit on each side of it. Broken heads are rare, so the broken mark may rest on few heads. The
  note says so when it does.
- David's time: he answered 25 one-question cards in about two minutes, and a page of 21 two-question cards in one sitting. A feature
  needs about two pages before sliders and one after.

### 7.3 Using the answers

1. Rank each reading against the question of its family, with its range.
2. Keep the readings that agree. Keep a reading only if it also agrees on a second page it was not chosen on.
3. Set the pass marks where David's answers change.
4. Every head on the broken list that a kept reading misses is a known miss. It sends the feature back to link 3.

## 8. Ceilings and targets

- **Mesh ceiling (link 6).** The free fit with penalties on bending and sliding, scored with the rated readings head by head. A bend the
  free fit cannot reach is a mesh limit. Adding geometry is already allowed at the eyes (David on 2026-11-20 at 21:07) and at the nose tip
  (decision 79). Elsewhere, David is shown the miss as a picture, and the agent proposes the fix.
- **Targets (link 7).** Every step is scored in a stage table. A **correspondence check** makes sure the same anatomy sits on the same
  vertex on every head. A target may take a part from live only where live is clean by the fault readings. The lesson of `ROOT_FROM_LIVE`
  stands: it copied live's crater.
- **The free-fit root (`k10`)** read 11 fine root tops and 29 broken because its root target came from the free fit while the brows were
  held. That made a seam at the brow line, which section 9.3 forbids. The validated nose takes its root's target from live, which is clean
  at the root by the kinks and the trough. A target taken from the free fit and cut by the feature's mask left a crease on 20 to 36 heads.
  Widening the mask moved the brows by up to 3 mm.
- **Construction ceiling (link 8)** applies to curve and piece constructions, such as the eye curve, the lid piece and the throat corner.
  A ceiling that misses KOTOR's shape means the construction is rebuilt before any slider is added. For field constructions such as the
  nose's surface, the question becomes the coverage check of section 9.4. The ceiling is shown as a picture on pmhc04 and Bastila next to
  KOTOR, not only as a number.

## 9. Building sliders

### 9.1 Curves or fields

A feature whose shape David describes by its edges, corners and lines is a curve construction. These are the eye opening, the lid's edge,
the lips and their paint outline, the brow line, the jaw line and the nose's wing seen from below and at the tip. The curve's points are its
local sliders, and their number is set by the count of real bends the structure reading finds on KOTOR. A feature David describes by
fullness and width is a field construction. These are the cheek, the forehead and the nose's bridge and root.

The nose showed that a field construction can also carry a feature's edges, when its fields are fitted to clean targets that have those
edges. The validated nose is all fields, wings and tip included (section 2b). So the choice is made per feature on its feature sheet, with
the reason. A curve is still chosen when David describes the feature by its lines, and when the fields cannot reach KOTOR's lines on the
free fits' own test.

Reasons. The eye curve is the one construction David called "really really good" (2026-11-21 at 17:28). He asked for curves on
2026-11-17 at 10:26, on 2026-11-20 at 12:10, and on 2026-11-23 at 11:54 and 15:50. A curve point is named before it is built, which avoids
"shape 2 is hard to describe". Curves also move to another mesh more easily, which matters while the shipped mesh is still open (roadmap
items A4 and B5).

### 9.2 The slider map comes first

Before a slider is built, its row in the slider map names the one bend, descriptor or proportion it sets, and its hold list. A missing row
names a missing slider before anything is built.

**Each row also names where the slider's movement comes from** (roadmap decision 83, 2026-11-25). The source is a shape an artist made
(MakeHuman's 180 sliders are on disk and fit our 4,750 vertices, see `head-notes/kjk-slider-review-makehuman-2026-11-25.md`), or David's
own sentence describing the movement, or David's early play. A model never decides from pictures what a slider moves and what it drags
along. Reason: David on 2026-11-25, "Models are not amazing at vision, they don't really know what a brow edge is, or how it's supposed to
move, or what should draw along and what shouldn't". Of the 86 roadblocks from 2026-11-19 to 2026-11-25, 19 came from how a slider's shape
was made. Section 9.4's fit then sets values, ranges and a correction inside the support the source gave. Its step 5, sliders taken from
the leftover's main modes, stays a last resort that David sees named and drawn before it is kept.

### 9.3 Supports and fades

- A local slider's field is zero outside its support by construction.
- Each slider's fade is wide enough, and smooth in its slope, that moving that slider alone to either end adds no kink and no local shading
  fault at its edge. Its width grows with the slider's largest movement. Reason: the crease "from eye to eye on every head" came from one
  set of sliders fading out at the root. Weights that add to one help only when both sides move together.
- Locality is read on the built head, after the smoothing and the eye-curve step, and on generated parts.
- Global sliders apply first. Local fields are defined in the head frame after them.
- **Each fade is at least 2.5 times the slider's largest movement** over KOTOR's spread and the range margin. Fades this wide took the
  nose's ends with a crease over 90 degrees from 30 of 40 to 4 of 50.
- **Whole-feature sliders move the feature relative to the face under it**, never as a patch of skin pushed straight in, out, up or down.
  Depth grows the feature out of that face in proportion to each point's relief, and position slides the feature along that face. Both
  fade out before any neighbouring part that has its own sliders.
- **A slider may move its own part and the parts that touch it, never a part that does not touch its own.** Its support is cut to that
  region and faded inside the region's edge. David on 2026-11-24: "not a chin that moves the neck with no connected vertex whatsoever, or
  chin and back of jaw. But back of jaw/jaw or jaw/chin or jaw/throat or whatever is fine." Reason: sliders kept inside one part need far more
  of them for the same fit (the jaw's targets needed at least 42 against 16 that move everything), and named handles inside one part stalled.
  A fade at a part's border that runs through a feature (the chin's bottom corners) is widened or moved, not kept at 10 mm.
- **A support is measured along the skin and shaped to its part, not cut as a ball** (roadmap decision 81, 2026-11-25). Distance is
  geodesic over the mesh with openings as holes, so a brow slider cannot reach the lower lid across the eye. The support's shape follows
  the anatomy: a band along the brow line, a small patch between the brows, broad areas cut at the hairline on the forehead. Reason: the
  top of the face's first sliders were fitted over the whole mesh and each moved skin up to 134 mm from its handle, and a straight-line
  ball would still cross the eye. Every feature's sliders are checked for reach (how far each moves skin from its handle, and its own
  handle's share of its largest movement), the lips first.
- **Holes and openings stay out of the supports of sliders that would close them.** A slider that moves the skin around a hole fades to
  zero near it, as the nose's wing sliders do within 8 mm of the nostrils. Other sliders move the hole as a whole.

### 9.4 The design loop, in reading space

1. **Coverage check.** This step was not run on the nose, and it stays in the plan. For each part, list KOTOR's descriptors (bend positions and sharpness, proportions) across the 57 heads. Every
   descriptor that varies must have a slider-map row.
2. **Start small**: a few named local sliders per part, or the curve's points.
3. **Early play.** Before David plays, every slider passes the ends check of section 10, item 6. David moves the first six to ten sliders and says in one line each what they do and what else they do. Reason: his
   reviews of nose round 1 (2026-11-19 at 22:10) and of the eyes (2026-11-20) caught unusable sliders before more were built on them.
4. **Fit** the local sliders to the targets. Each slider is a handle, and a head's value is its handle's movement on that head's target.
   At each vertex, the fields are fitted by ridge regression on the values of the handles whose support covers it, with a penalty that
   grows towards the edge of each support. A few rounds then refine the values on the whole feature, pulled towards the handle movements.
   This is the nose's `design_local.py`, and the jaw's `jaw_v4/jaw_local.py`.
   **The shift that every head shares is a fixed base movement, never a slider.** The targets' mean over the heads is taken out before the
   fit and applied to every head at full strength. Viewer 2 marks it `"fixed"`, always applies it and does not list it. Sliders at 0 then give
   KOTOR's average for the feature. David on 2026-11-24: "jaw base doesn't make sense as a slider. even as discrete value it would suck".
5. **Read the leftover** with the readings, per part: which bends are missing, misplaced or mis-sharpened, and on which heads. A leftover
   that repeats on many heads names the next slider. Vertex patterns may draw a first guess of its field, never decide what it is.
   When named handles stall (each new one buys under a tenth of a millimetre), a part's sliders may be taken from the data: the leftover's main
   modes over the heads, rotated so that each moves one patch (`jaw_v4/underside_modes.py`). A mode is kept only when it is compact, with at
   least 70% of its movement within 25 mm of its peak, and it is named from a colour picture of its movement on the head (outward and inward).
   A mode that is a patchwork of spots moving out and in is dropped, and a named handle placed on what it carried takes its place. Reason:
   the jaw's rotated underside modes were the first underside sliders David found usable, and the three patchy ones were the three he could not
   understand. A
   feature whose place moves, such as the wing's corner at 30% to 50% of the way out, gets a hand-built control that moves it.
6. **Count what it buys**: heads moved from broken to a bit off, and from a bit off to fine, and the identity test's ranks.
7. **Repeat** until the parts pass or the budget is spent. Then the next leftovers go to David as pictures.

### 9.5 Corner sliders and ranges

- A corner slider moves a corner and its sharpness along a curve, after the build's smoothing. Its ends are read against the sharpest
  corner any KOTOR head has at that place, not against the base head, where every corner would read as a kink.
- Ranges come from unbounded solves with structure terms and a cost on large settings, plus a margin, checked against the headgear volume
  (decision 9). A head that runs far past the others shows a missing slider or a construction limit.
- **A range always reaches every head's own value.** A range is never cut to keep a slider away from a fault at its end. The fault is fixed
  in the slider's shape. David on 2026-11-24: "I don't like you just remove value ranges rather than fixing the vertex issues."

## 10. Testing sliders

Each slider passes these, on the base head, the starting heads and the presets:
1. **One name, one main effect.** It moves its own row strongly and its hold list little.
2. **Gain and steadiness.** Its own row changes steadily with it, without jumps or reversals, by a set amount per unit. The report counts
   presets within 10% of each end. Reason: Tip corner moved the skin 0.24 mm at most and the solve used its whole range of -4 to +4.
3. **A head is only its settings** (decisions 47 and 82). Each preset built from its settings alone on the shared base head matches its
   stand-in. The shared base is the kit's base plus each feature's fixed base movement, and never a per-head start shape. This test is run
   on every feature before David plays, and its sheet shows KOTOR next to the head built from settings alone. Reason: on 2026-11-25 a
   review found that this test had never been run. Every preset in viewer 2 was a per-head start shape (`starts_all.bin`) plus slider
   values, the heads at rest still differed by up to 20 mm, and the nose's, the jaw's and the top of the face's scores were all read on
   top of those starts. David made it a hard requirement (`head-notes/kjk-slider-review-2026-11-25.md`).
4. **No cancelling.** The cancelling ratio stays under the mark set on nose round 2's presets, which David found good.
5. **Locality**, on the built head and on generated parts.
6. **Ends and pair corners**, read with the fault readings on every head, from the starting heads too, with the eyes open and closed near
   the eyes. Ends are read first from the neutral head (every slider at 0, the base applied), as a player starts, over the full range, and
   then from the heads' own values, with the crease, the bump and the peak of `jaw_v4/extremes_check.py` and `pair_check.py`. Reading them only
   from a head that already sits at one end of a slider makes faults that no player meets. Reason: on the jaw these were first read after David
   asked, and his play found a V, a bulge and a peak that the other tests had passed. A fault at an end is fixed in the slider's shape: its sharp
   spots are smoothed (`FIELD_FIX`), or its support is widened when it moves a block of skin (`RADIUS`), and the heads' values are solved
   again. A fault that comes from a combination of sliders and no single shape, such as a corner pushed past the face in front of it, may need a
   step after the build, such as the chin's rounding (`jaw_v4/peak_round.py`), or David may accept it at that extreme. Pairs are those whose movements meet on the built head, not only those whose supports overlap by design. Feature sliders are
   read at their effective local settings. Only the worst corners are drawn, with pmhc04 and Bastila.
7. **Along the travel.** A reading at the middle of each range, on the starting heads. Reason: David drags through the middle, and
   decision 43 asks that heads "stay smooth" while he edits.
8. **Symmetry** at each end, within the tolerance of decisions 78 and 79 and KOTOR's own left-right difference.
9. **Reversible, visible, not a twin** (decision 48).
10. **Ends repaired, not capped**, with keys. After two failed repairs, the construction is rebuilt, or David sees the corner and decides.
11. **Which slider caused it**, by setting each to zero in turn.
12. **How close each preset is to turning triangles.**

## 11. Solving, guards and variety

### 11.1 The solve

- When the targets are clean, the sliders are fitted to them in millimetres, as section 9.4 says. The targets carry KOTOR's bends, so the
  fit keeps them. The readings are read on every build, and a reading that gets worse stops the build.
- When a solve runs against descriptors rather than a target, or when the readings show a bend lost, the objective gets a structure term
  on every part: the angle between our normals and the target's, and the curvature difference along each slice at matched positions. The
  vertex gap stays, with a lower weight, for place and size. Reason: round 6 built Tip corner from the bend reading, solved it in
  millimetres against a target that lacked the bend, and never read the bend reading again.
- After every solve, the readings are read again on the stand-ins and reported next to the objective.
- Solves run on what viewer 2 builds. Bastila and pmhc04 are solved together. Values set outside the sliders are a fault.

### 11.2 Guards

A change ships to all 57 heads only when each head passes its guards. A guard compares the candidate with the last version David accepted
for that feature, not with the previous candidate. It fails when any of these happen:
1. A head crosses a pass mark for the worse.
2. The median of a reading over the 57 heads moves by more than a tenth of its band, or more than five heads get worse by more than the
   wobble. Reason: Root width made the bridge width worse on 47 heads by up to 48% of its mark, and a crossing-only guard missed it.
3. A head gets worse than its wobble on three or more readings. This is the guide's own rule, and it guards readings that are not rated yet,
   such as the brow's while the nose is worked on.

### 11.3 Variety

- The presets' spread on each likeness reading must sit within a band of KOTOR's spread, not only reach it.
- About 20 heads sampled inside the ranges are read with the fault readings and shown to David on one sheet. A sheet of the feature on all
  57 KOTOR heads goes with it. Reason: David on 2026-11-19 at 11:10: "i'm gonna need a visual comparison of all the KOTOR ground truths to
  validate that 'yes ok it's varied enough'".

### 11.4 Staleness

Every tool stops with an error when an input is older than the sliders it was made for. The animation calibration is the exception. It
warns, as David asked on 2026-11-20 at 17:54 and decision 62 says. Every long tool prints a line per head, states its expected time, and
reports to the session after fifteen minutes. Reason: a fold count ran for two and a half hours on an empty file.

## 12. Done, fixed, and how results are shown

### 12.1 Done

A feature is done when all of these hold:
- **No head is broken** on any fault reading. A head may be a bit off only where the mesh ceiling is a bit off on the same head and
  reading, and it is named as a mesh limit. Reason: the free fits themselves had 13 root tops a bit off and 3 broken.
- **The broken list is empty** for the feature, apart from mesh limits David has accepted.
- **The identity test** puts the own KOTOR head first or second on most heads, per part. David sets the share.
- **The likeness choice** ("Which one is this?") picks our head's own KOTOR head on most cards. David sets the share.
- **Variety** passes.
- **David plays**: free play from two or three starting heads, and each slider pushed to its ends. He says in one line per slider what it
  does and what else it does. He is never asked to reproduce a head. Reason: "i'm very very bad at copying" (2026-11-19 at 20:26) and
  decision 48.
- **David's verdict** in viewer 2, next to KOTOR.

The millimetre bars are read together with the ends check and David's play, never alone. A set that gives up some fit so that its sliders are
clear and safe at their ends may pass, when David accepts the trade. Reason: the jaw's distance to its targets went from 0.44 mm (the old
sliders, which David found each controlled several things at once) to 0.58 mm, while its sliders became readable and its ends stopped creasing.
David on 2026-11-24: "we can always chase more mm later".

### 12.2 Fixed

A fault David reported is fixed when the reading of that exact part says fine on every head where the mesh ceiling is fine, and David agrees
from the view he used. Asked of David: amend the memory note "measure-before-fixed" from "all 57 heads" to that.

### 12.3 How results are shown

- Pictures before numbers. Every report has an overlay per part. Viewer 2, "In game" light, hair off, our heads next to KOTOR's.
- The agent looks at all 57 heads before anything is sent. A broken head that no reading flags stops the report (section 4). This is done at
  the end of every round of fixes, on the heads' own builds, and not only on the six heads of the bar. The roughness reading of section 5.1
  sorts the heads to look at first. Reason: on the jaw a round that fixed the sliders' ends put lumps along the seam on pmha02's own build, and
  it was seen only at the very end.
- Close-ups are at least 800 pixels across the feature, from the camera distance David used, including three quarters from above for the
  root.
- David gets the broken heads first, then the ten worst by the readings, then the heads he named.
- Every question names the head, the view and the place on the face, with a picture. One feature at a time.
- Every version is served in viewer 2 with a switch to live and to KOTOR on the same head. The viewer page shows its version and the date of
  its data.

## 13. Conflicts with the roadmap, the guide and the memory notes

Until David decides each one, the roadmap's decision wins. The roadmap that counts is the `head-paint` copy, the branch
`character-customisation`, as its "For agents" section says. On 2026-11-24 the `nose-lower` branch was merged into it, so it now holds
decisions 76 to 80. The guide has still drifted: the copies in `nose-brow-front` and `lips-round4` carry sections that `head-paint`'s copy
lacks. They are merged into `head-paint` before this proposal is folded into the guide.

| Source | What this proposal changes | Asked of David |
|---|---|---|
| Decision 3 | Its millimetre clauses retire. Its third clause, the identity test, stays per part | Confirm |
| Decision 42 | Decided on 2026-11-23: model A, no solver at edit time | Amend the roadmap text |
| Decision 43 | "Mostly recreate" becomes the done bar of section 12.1 | Set the shares |
| Decision 48 | "David plays" is free play only, never copying | None |
| Decision 49 | Shape becomes structure and overlap. Size is a choice per feature. Fault readings get their own proof (section 6.1) | Confirm |
| Decision 52 | Shape work on single features has gone on all week against it | Retired on 2026-11-25 (roadmap decision 84) |
| Decision 53 | Readings stay in Python until proven and rated, then the ones that run over 57 heads are ported to Rust | Confirm |
| Decision 62 | A stale calibration warns, it does not stop | None |
| Decision 70 and the memory note "paint-subagent-rules" | Judges only propose fixes on single pictures, never give verdicts | Confirm |
| Decision 72 and the guide's guard rule | Replaced by the three-part guard of section 11.2, on a fixed baseline | Accept or refuse |
| Memory note "measure-before-fixed" | "All 57 heads" becomes "every head where the mesh ceiling is fine" | Confirm |
| Memory note "nose-owned-by-david" | Its claim that the mesh is not the limit was unproven. The wing shoulder is a mesh limit on 10 heads | Update the note |
| Decision 80 | The validated nose is the model for other features' sliders. This proposal writes its method into sections 9 and 11 | None |
| Memory note "kotor-heads-as-target" | "Score sliders by ... measuring the distance" becomes the readings of section 5 | Update the note |
| Roadmap "For agents" | "Every fault found so far was in the targets or the method, not the sliders" was overturned by the rebuild's spread sliders. "Never on random slider settings" gets decision 48's variety check as an exception | Update the text |
| Guide, prototype gate | Kept for curve and piece constructions, as the construction ceiling with pictures | None |

## 14. How the work runs, and what it costs

### 14.1 Who runs it

- **The nose runs in David's main session**, with no HQ and no board entries (memory note "nose-owned-by-david"). Its gates are checked
  there, and David is the only gatekeeper.
- Other features run in conversations started by an HQ. Links 1 to 4 may run on several features at once. Each feature then queues for
  David one at a time (memory note "one-feature-at-a-time").
- Sub-agents are used for research, reviews and judging, never for building.

### 14.2 One command, built in stages

One command per feature and version produces the stage table, the readings on all 57 heads, the broken-list check, the guards and, last,
the overlays and the page. It is built in stages: readings and stage table first, then the broken-list check, then pictures. It has a time
budget and prints a line per head.

### 14.3 Tools

All tools are committed on `character-customisation`. The pilot's tools are in
`crates/character_customisation/tools/python/measure_pilot/`: the headless shooter with normal and position pictures (`shootn.mjs`), the
shading readings (`shade.py`, `local.py`), the bend matchers (`bends.py`, `wingb.py`), the identity test (`ident.py`) and the junction
reading (`halfrise.py`). The nose's tools are in `crates/character_customisation/tools/python/nose_rebuild/`: `zone*.py`, `design_local.py`
(the local sliders, the face under the feature and the hole fade), `package_local.py` and `run_local.sh`. The Rust tools `zone_kotor.rs`
and `nose_ceiling.rs` are in `crates/character_customisation/head/head_sliders/src/bin/`. The trough reading, the end tests and the
comparison pages were written in a session's scratch folder, and the nose note names each one. They are committed with the nose's owed
checks.

### 14.4 The nose, from here

Version 3's seven steps for the nose ran as follows.

| Step | State |
|---|---|
| 1. Commit the tools | Done on 2026-11-24 |
| 2. Fault readings that flag all six broken roots | Done with the kinks and the trough |
| 3. A page for the root and the wings | Done, then a second page comparing the rebuild with the local nose |
| 4. Mesh ceiling with the rated readings | Done for the root and the brows' shift. Not read head by head for the wings |
| 5. Construction, slider map, coverage check, first sliders, early play | Done as fields. The slider map and coverage check were not written |
| 6. Solve, ranges, ends, corners, guards | Fitted as section 9.4 says. Ends done. Pair corners and guards owed |
| 7. Variety sheet, David plays, verdict | David played and validated. The variety sheet is owed |

What the nose still owes, before it is done by section 12.1:
1. Section 10, test 6: pair corners, read on the pairs of sliders whose movements meet on the built head.
2. Section 10, test 7: each slider at the middle of its range, on the starting heads.
3. Section 10, test 8: the left-to-right difference at each end, against KOTOR's own.
4. Section 11.2: the three-part guard of the validated nose against the previous accepted version (the rebuild), head by head.
5. Section 11.3: the variety sheet, with about 20 heads sampled inside the ranges, read with the fault readings, next to the 57 KOTOR noses.
6. The slider map and the coverage check of section 9.4, written after the fact, to name any descriptor no slider sets.
7. Root height and Root dip, which David does not love. He chose not to chase them for now.

Items 1 to 6 ran on 2026-11-24 (`head-notes/kjk-nose-owed-checks-2026-11-24.md`). David judged the variety sheet good, so item 5 passes.
He agreed with the other results and parked their two worst faults with item 7: Side width at its low end crumples the nostril rims, and
Nose width at its high end leaves a patch on the cheek.

## 15. Changes from version 3

- **Section 2b** is new. It records what the nose showed.
- **Words**: trough, handle, face under a feature and relief are new. The word handle no longer means a field.
- **Section 5.1**: the kinks are proven on KOTOR's own triangles. The trough replaces the unbuilt coarse band reading. Junction height and
  the place of the neighbour stay on the menu for the brow.
- **Section 8**: the root's target comes from live where live is clean, and the free-fit root's crease is recorded.
- **Section 9.1**: curves or fields is chosen per feature with a reason, because a field construction carried the nose's edges.
- **Section 9.3**: three rules are added. Fades are at least 2.5 times the largest movement. Whole-feature sliders move the feature relative
  to the face under it. Holes stay out of the supports of sliders that would close them.
- **Section 9.4**: step 4 is the handle fit of the nose, in place of a solve with structure terms.
- **Section 11.1**: structure terms are kept for solves against descriptors, and for any build where the readings show a bend lost.
- **Sections 13, 14.3 and 14.4** are brought up to date, and section 14.4 lists what the nose still owes.
- **Section 4**, added on 2026-11-24 when the chin and jaw started: a feature measured before version 3 starts at link 1, and its old
  measures are only candidate readings.
- **Unchanged**: the chain, the loop limit, the proving rules, the pages, every slider test of section 10, the guards, the variety check
  and the done bar. Version 3's corrections to version 2 still hold, and are in version 3's section 15.

## 16. Questions for David

These are asked one at a time, each with one line and, where it helps, a picture.

1. Do you accept the done bar of section 12.1, where a head may be a bit off only where the mesh ceiling is too?
2. Do you accept the three-part guard of section 11.2 in place of decision 72?
3. May readings stay in Python until they are proven and rated (decision 53)?
4. Does decision 52 still hold? Answered on 2026-11-25: no. Shape work does not wait for the engine, and decision 52 is retired (roadmap
   decision 84).
5. Should judges stay only as proposers of fixes, never as verdicts?

The nose, when it is asked about:

6. What share of heads must pick their own KOTOR nose in "Which one is this?" for the nose to be done? Today the identity test puts it
   first on 41 of 57 heads and in the nearest three on 54.

Version 3's question about Bastila's band is answered: the trough reads it, and David agreed with its flags.
