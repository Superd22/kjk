# One system for head measures and sliders (proposal, version 3)

Written on 2026-11-23, after three reviews of version 2 and a pilot on the nose. Nothing in it is decided until David says so. Where it
conflicts with a roadmap decision, section 13 lists the conflict, and the decision wins until David answers.

Version 2 is `docs/research/2026-11-23-head-measure-system-proposal-v2.md`. Its three reviews are
`docs/research/measure-system-reviews/v2-review-1-opus.md`, `v2-review-2-opus.md` and `v2-review-3-fable.md`. The pilot is
`docs/research/head-notes/kjk-measure-pilot-2026-11-23.md`. All are in the `measure-system` worktree.

All times are UTC, as the transcripts store them. David's clock is one hour later.

Version 3 is shorter than version 2 on purpose. Version 2 had 1,044 lines, and the reviews pointed out that agents skip parts of long
briefs, as they skipped parts of the guide. Where version 2 already said something well and no review objected, version 3 keeps it in one
line and points to version 2's section.

## Contents

1. The goal
2. What the pilot showed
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
15. Corrections to version 2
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
- **Field**: a fixed movement of the skin for one unit of a slider (old words: bump, push, handle in the nose rebuild). **Support**: the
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
bar or a seam is a local shading line and a kink on the slices that cross it. A band or a soft dip is a coarse shading fault, which no
reading reads yet. "Inside out", a flap or a plate is a turned triangle or a plate standing apart. A cup or a cavity is a likeness miss in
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

**When David finds a broken head the readings missed.** The head goes on the broken list, the feature goes back to link 3, and no page or
report goes to David until a fault reading flags that head. This is the memory notes "broken-first" and "measure-before-fixed".

## 5. Readings

A measure has two families of readings. Fault readings find damage. Likeness readings say whether our part is KOTOR's. A reading belongs
to one family. A reading that sees both, such as shading, is split into a local part (faults) and a broad part (likeness), as the pilot did.

The menu below says what each reading is for, and what the pilot showed. The feature sheet picks from it and says why it leaves any out.

### 5.1 Fault readings

- **Kinks on slices.** Our profile's bend against the strongest bend of the same sign that KOTOR has within 2 mm. Proven and rated at the
  root's top (0.70 against David's 25 verdicts). It reads KOTOR's mesh subdivided twice, so it is proven again on KOTOR's own triangles
  before its pass marks are used again.
- **Local shading.** Each normal picture minus its own 3 mm blur, ours against KOTOR's, as the share of pixels over 10 degrees and the
  largest connected patch. It finds craters and creases that fall between slices, as on pmha04 and on the line down Terena Adare's bridge.
- **Coarse shading, for bands.** Bastila's band is a soft change in how much the skin faces up, about 4 to 8 mm wide. No reading reads it
  yet. The first try, a detrended up-down normal difference down the root's middle, read the step into the brow instead. The next try
  separates the root from the brow by the junction, before reading the band.
- **Junction height.** The height where the root turns into the brow, at the middle and at the sides, ours against KOTOR's. It reads
  David's "our brows meet the nose way higher". Not proven yet.
- **Place of the neighbour.** The depth of the brow behind or in front of KOTOR's above the junction, which reads comm_b_m's fault, and the
  height of the whole root profile, which reads Zez-Kai Ell's. Not built yet.
- **Turned triangles**, **plates standing apart**, **our own asymmetry**, **eyeball through skin**, as in version 2, section 6.6.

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
  held. That made a seam at the brow line, which section 9.3 forbids.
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

Reasons. The eye curve is the one construction David called "really really good" (2026-11-21 at 17:28). He asked for curves on
2026-11-17 at 10:26, on 2026-11-20 at 12:10, and on 2026-11-23 at 11:54 and 15:50. A curve point is named before it is built, which avoids
"shape 2 is hard to describe". Curves also move to another mesh more easily, which matters while the shipped mesh is still open (roadmap
items A4 and B5).

### 9.2 The slider map comes first

Before a slider is built, its row in the slider map names the one bend, descriptor or proportion it sets, and its hold list. A missing row
names a missing slider before anything is built.

### 9.3 Supports and fades

- A local slider's field is zero outside its support by construction.
- Each slider's fade is wide enough, and smooth in its slope, that moving that slider alone to either end adds no kink and no local shading
  fault at its edge. Its width grows with the slider's largest movement. Reason: the crease "from eye to eye on every head" came from one
  set of sliders fading out at the root. Weights that add to one help only when both sides move together.
- Locality is read on the built head, after the smoothing and the eye-curve step, and on generated parts.
- Global sliders apply first. Local fields are defined in the head frame after them.

### 9.4 The design loop, in reading space

1. **Coverage check.** For each part, list KOTOR's descriptors (bend positions and sharpness, proportions) across the 57 heads. Every
   descriptor that varies must have a slider-map row.
2. **Start small**: a few named local sliders per part, or the curve's points.
3. **Early play.** David moves the first six to ten sliders and says in one line each what they do and what else they do. Reason: his
   reviews of nose round 1 (2026-11-19 at 22:10) and of the eyes (2026-11-20) caught unusable sliders before more were built on them.
4. **Solve** every head with structure terms in the objective (section 11.1).
5. **Read the leftover** with the readings, per part: which bends are missing, misplaced or mis-sharpened, and on which heads. A leftover
   that repeats on many heads names the next slider. Vertex patterns may draw a first guess of its field, never decide what it is. A
   feature whose place moves, such as the wing's corner at 30% to 50% of the way out, gets a hand-built control that moves it.
6. **Count what it buys**: heads moved from broken to a bit off, and from a bit off to fine, and the identity test's ranks.
7. **Repeat** until the parts pass or the budget is spent. Then the next leftovers go to David as pictures.

### 9.5 Corner sliders and ranges

- A corner slider moves a corner and its sharpness along a curve, after the build's smoothing. Its ends are read against the sharpest
  corner any KOTOR head has at that place, not against the base head, where every corner would read as a kink.
- Ranges come from unbounded solves with structure terms and a cost on large settings, plus a margin, checked against the headgear volume
  (decision 9). A head that runs far past the others shows a missing slider or a construction limit.

## 10. Testing sliders

Each slider passes these, on the base head, the starting heads and the presets:
1. **One name, one main effect.** It moves its own row strongly and its hold list little.
2. **Gain and steadiness.** Its own row changes steadily with it, without jumps or reversals, by a set amount per unit. The report counts
   presets within 10% of each end. Reason: Tip corner moved the skin 0.24 mm at most and the solve used its whole range of -4 to +4.
3. **A head is only its settings** (decision 47). Each preset built from its settings alone on a fresh base head matches its stand-in.
4. **No cancelling.** The cancelling ratio stays under the mark set on nose round 2's presets, which David found good.
5. **Locality**, on the built head and on generated parts.
6. **Ends and pair corners**, read with the fault readings on every head, from the starting heads too, with the eyes open and closed near
   the eyes. Pairs are those whose movements meet on the built head, not only those whose supports overlap by design. Feature sliders are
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

- The objective has a structure term on every part: the angle between our normals and the target's, and the curvature difference along
  each slice at matched positions. The vertex gap stays, with a lower weight, for place and size. Reason: all three reviews found that a
  millimetre objective ignores the bends the readings ask for. Round 6 built Tip corner from the bend reading, solved it in millimetres and
  never read the bend reading again.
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

### 12.2 Fixed

A fault David reported is fixed when the reading of that exact part says fine on every head where the mesh ceiling is fine, and David agrees
from the view he used. Asked of David: amend the memory note "measure-before-fixed" from "all 57 heads" to that.

### 12.3 How results are shown

- Pictures before numbers. Every report has an overlay per part. Viewer 2, "In game" light, hair off, our heads next to KOTOR's.
- The agent looks at all 57 heads before anything is sent. A broken head that no reading flags stops the report (section 4).
- Close-ups are at least 800 pixels across the feature, from the camera distance David used, including three quarters from above for the
  root.
- David gets the broken heads first, then the ten worst by the readings, then the heads he named.
- Every question names the head, the view and the place on the face, with a picture. One feature at a time.
- Every version is served in viewer 2 with a switch to live and to KOTOR on the same head. The viewer page shows its version and the date of
  its data.

## 13. Conflicts with the roadmap, the guide and the memory notes

Until David decides each one, the roadmap's decision wins. The roadmap that counts is the `head-paint` copy, as its "For agents" section
says. The copies have drifted: `head-paint` lacks decisions 78 and 79, which are in `nose-lower`, and `nose-lower` lacks 76 and 77. The
guide has drifted too: the copies in `nose-brow-front`, `nose-lower` and `lips-round4` carry sections that `head-paint`'s copy lacks. Both
are merged into `head-paint` before this proposal is folded into the guide.

| Source | What this proposal changes | Asked of David |
|---|---|---|
| Decision 3 | Its millimetre clauses retire. Its third clause, the identity test, stays per part | Confirm |
| Decision 42 | Decided on 2026-11-23: model A, no solver at edit time | Amend the roadmap text |
| Decision 43 | "Mostly recreate" becomes the done bar of section 12.1 | Set the shares |
| Decision 48 | "David plays" is free play only, never copying | None |
| Decision 49 | Shape becomes structure and overlap. Size is a choice per feature. Fault readings get their own proof (section 6.1) | Confirm |
| Decision 52 | Shape work on single features has gone on all week against it | Retire it, or say it still holds |
| Decision 53 | Readings stay in Python until proven and rated, then the ones that run over 57 heads are ported to Rust | Confirm |
| Decision 62 | A stale calibration warns, it does not stop | None |
| Decision 70 and the memory note "paint-subagent-rules" | Judges only propose fixes on single pictures, never give verdicts | Confirm |
| Decision 72 and the guide's guard rule | Replaced by the three-part guard of section 11.2, on a fixed baseline | Accept or refuse |
| Memory note "measure-before-fixed" | "All 57 heads" becomes "every head where the mesh ceiling is fine" | Confirm |
| Memory note "nose-owned-by-david" | Its claim that the mesh is not the limit was unproven. The wing shoulder is a mesh limit on 10 heads | Update the note |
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

The pilot's tools are in a scratch folder: the headless shooter with normal and position pictures (`shootn.mjs`), the shading readings
(`shade.py`, `local.py`), the bend matchers (`bends.py`, `wingb.py`), the identity test (`ident.py`) and the junction reading
(`halfrise.py`). The nose's tools are in the `nose-lower` worktree: `zone*.py`, `breaks.py`, `shoot.mjs`, `zone_kotor.rs` (at
`crates/character_customisation/head/head_sliders/src/bin/`) and `nose_ceiling.rs`. Whether the `nose-lower` tools are committed is
checked first, and both sets are committed before the next round.

### 14.4 The nose, from here

| Step | Agent time | David's time |
|---|---|---|
| 1. Commit the pilot's tools and the nose's tools with their data | Half a day | None |
| 2. Fault readings that flag all six broken roots (pmha04, Terena Adare, old_a_m, Bastila, Zez-Kai Ell, comm_b_m): kinks re-proven without subdivision, local shading, junction height, brow depth, root height, and a coarse band reading | One to two days | None |
| 3. A page with "This is broken", "Would you pass it?" and "Which one is this?" for the root and the wings, on live and the rebuild | Half a day | A few minutes |
| 4. Mesh ceiling with the rated readings, head by head | Half a day | Pictures of the misses |
| 5. The wing at the tip as a curve construction. The root, bridge and tip as fields. Slider map, coverage check, first sliders, early play | Two to three days | A few minutes |
| 6. Solve with structure terms, ranges, ends, corners, guards | One to two days | None |
| 7. Variety sheet, David plays, verdict | Half a day | About half an hour |

That is about six to nine agent days and under an hour of David's time. The first visible milestone is step 3: a page where every broken
root is already flagged before David sees it.

## 15. Corrections to version 2

The reviews found these errors in version 2. Version 3 does not repeat them.

- **"Two worktrees wrote different decisions numbered 78."** False. The eye opening note's "Decision 78" bullet explains how the real
  decision 78 applies to the eye. The real problem is that the copies lack different decisions (section 13).
- **"Say which roadmap copy is authoritative."** The roadmap already says it is the `head-paint` copy.
- **"Version 1 listed the same tool as a shared tool."** False. Version 1 did not list `design.py`.
- **The wing as a construction limit.** The nose slices note found that the wing's curve "can already express KOTOR's wing at this slice"
  and that KOTOR has one sharp corner and, on 10 heads, a shoulder, not three bends. The shoulder is a mesh limit. The jaw corner is the
  one clear construction limit of the week.
- **"The best example this week of a reading leading to a slider."** The bend reading named Tip corner and Tip corner place. The sliders
  were then solved in millimetres, the reading was not read again, and the changes were small on the renders.
- **"That reading agreed with David at 0.29"**, used against the gap. That page rated cleanliness, so it says nothing about likeness.
- **"The coarse scale reads the soft dips."** Asserted, not shown. The pilot's coarse band reading did not read them.
- **"2026-11-18 at 19:56"** as a time David said shape, not millimetres. At 19:56 he asked for a millimetre threshold: "what's good enough?
  0.05 ? more ?". The other times are right.
- **"David rated 25 heads in about three minutes."** About two minutes, with one question per head.
- **"A player who moves a slider never runs the solver."** True of the kit, false of decision 42 as it was written. David has since
  decided model A, so it is now true by decision.
- **Test 3, "this is what David asked on 2026-11-19".** David's question became decision 47, "a head is only its slider values". Version 3
  tests that directly (section 10, test 3).
- **"The outline of the hole is the reading that gives the target."** David does not care about the holes themselves. The target for
  Dorak is the nose's lower edge, with the hole as a landmark.
- **"Its free fit is proven" called false.** Unproven is more exact. The free fits had 41 fine root tops against live's 43, which is within
  the noise of a reading that agrees with David at 0.70.
- **"A real bend falls in the same place on many KOTOR heads."** Replaced by per-head realness. The pilot showed that per-head realness
  works on the wing.
- **The absolute "Same / Close / Different" question**, which reviews asked to restore. The pilot showed that David answers it as a pass
  verdict. It is replaced by "Would you pass it?" and "Which one is this?".
- **"Make Bastila's nose from the base head."** Removed. David does not copy faces.

## 16. Questions for David

These are asked one at a time, each with one line and, where it helps, a picture.

1. Do you accept the done bar of section 12.1, where a head may be a bit off only where the mesh ceiling is too?
2. Do you accept the three-part guard of section 11.2 in place of decision 72?
3. May readings stay in Python until they are proven and rated (decision 53)?
4. Does decision 52 still hold?
5. Should judges stay only as proposers of fixes, never as verdicts?

The nose, when it is asked about:

6. Does Bastila's band across the root matter? A picture of it next to KOTOR's goes with the question. Your evening answers say yes.
7. What share of heads must pick their own KOTOR nose in "Which one is this?" for the nose to be done?
