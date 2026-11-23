# One system for head measures, fits and sliders (proposal)

Written on 2026-11-23, for review by fresh agents and then by David. Nothing in it is decided yet. Where it conflicts with the
roadmap's decisions, the decisions win until David changes them.

This proposal describes one way of working for every feature of the head, from the reference that a measure reads to the moment
David calls the feature done. Every rule gives its reason. Most reasons come from something that went wrong, or right, between
2026-11-17 and 2026-11-23.

It draws on these sources:
- The measures guide, `docs/research/2026-11-21-head-measures-and-sliders-guide.md`.
- The roadmap and its decisions 1 to 77. The newest copy is `.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`.
- The notes of this week's head conversations, many of them only in worktrees: `nose-lower`, `eye-opening`, `lid-closing`,
  `brow-slices`, `nose-brow-front` and `lips-round4`, each under `.claude/worktrees/<name>/docs/research/head-notes/`.
- A review of David's own messages in 47 head conversations dated 2026-11-19 to 2026-11-23.
- The nose work of 2026-11-23, recorded in `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`.

Some words used throughout:
- **David** is the user. He judges likeness and fun.
- **KOTOR's heads** are the 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods.
- **Live** is what viewer 2 shows by default today.
- **A feature** is one part of the head that has its own sliders, such as the nose, the eye opening, the lids, the brow or the lips.
- **A zone** is the area of skin a feature's measure reads.
- **A link** is one step of the chain in section 2. **A gate** is the test a link must pass before the next link is built.
- **A reading** is one number a measure produces for one head, such as the kinks in the root's top.
- **A pass mark** is the value of a reading that separates fine, a bit off and broken.

## 1. Why one system is needed

After three days of work on the head, David does not call any feature "really really good". The reasons repeat across features,
which means they come from the way the work is done, not from one feature's difficulty. The review of the conversations found ten
failures that happened more than once. Each one sits at a step of the chain.

1. **Work was called fixed from numbers while the pictures were broken.** This happened when results were checked. Six eye rounds
   on 2026-11-19 improved in millimetres but not in the pictures. On 2026-11-20 an agent called the fold check a false alarm. On
   2026-11-23 the lid's outer wing "improved" by its numbers while David found it "COMPLETELY broken". The same day the nose root was
   called fixed at port 8801 twice.
2. **The measure was blind to the zone that was broken.** This happened when measures were built. On 2026-11-21 the eye solve
   matched 27 proportions on pmhc04 while the eye sat buried in the head. On 2026-11-22 the lip measure read the fold under the nose
   as the line between the lips. On 2026-11-23 no measure read the zone between the eyes' inner corners at all.
3. **The reference was wrong.** This happened when KOTOR's side was read. The lid pieces, the caruncle and the iris paint changed the
   eye readings. KOTOR's hair covered the skull. The `kotor_skin` mask cut away the lower lid and the inner corners. KOTOR's eye
   was read from its geometry when it lives in its paint.
4. **Size or millimetres were measured when David asked for shape.** David said it three times in four days. On 2026-11-19 earlier
   agents "gave me mm differences". On 2026-11-21 he said "mm^2 but of the right SHAPE". On 2026-11-23 he said "the goal isn't just
   how far are we in area, it's in SHAPE".
5. **Constructions were patched instead of rebuilt.** Seven pmhc04 eye rounds on 2026-11-21 each fixed one number and broke another.
   The lid's outer wing failed four times across three conversations. David counted "10 loops on noses".
6. **Sliders were global or tangled.** Nose round 1 had sliders named "Shape 2". The eye tilt moved the corners. The rebuilt nose
   sliders of 2026-11-23 move most of the nose each, and pairs of them push the same skin in opposite ways.
7. **Too few heads were checked, too small, from the wrong angles.** The lid was judged on 4 to 6 heads in 360-pixel tiles. Front
   clay sheets hid the crease at the root, and three-quarter views hid the crater.
8. **Pictures were faulty.** Overlay lines did not line up. A sheet was cropped where the fault was.
9. **Pass marks were invented, or set inside the noise.** The jaw's marks were inside its wobble.
10. **David was asked to judge numbers, or several features at once.** He answered that "values don't mean much", and asked for one
    feature at a time.

The features that came closest to "really good" shared four habits:
- The measure was proven on a correct, bare KOTOR reference before anyone fitted to it.
- The construction was rebuilt from a new idea instead of being patched.
- The sliders were local and named.
- Each verdict came from David looking at pictures.

These were nose round 2 ("the best system we've had on any feature so far"), the eye curve ("some are really really good"), the
skull refit on bald references ("yes way better") and the nose rebuild of 2026-11-23 ("way way way better"). The system below makes
those four habits compulsory, and adds a gate at each place where the ten failures happened.

## 2. The chain

Every feature goes through the same ten links, in this order. A link starts only when the one before it has passed its gate.

| Link | What it produces | Its gate |
|---|---|---|
| 1. Feature sheet | The zone, its named parts, the reference and its rules | Another agent reviews it against this proposal |
| 2. Reference check | Proof that KOTOR's side shows what David sees | Pictures of the bare reference on all 57 heads |
| 3. Measure | The readings | The four checks, with numbers written down |
| 4. Calibration | Pass marks | David's blind ratings agree with the readings |
| 5. Ceiling test | What the mesh can reach when nothing holds it back | Free fit scored with the measure |
| 6. Targets | One target shape per head | Every target scored with the measure, at every step that makes it |
| 7. Construction and sliders | The sliders | The slider rules of section 8 |
| 8. Solve and presets | Slider values for each KOTOR head | Measure on all 57 heads, and the guards |
| 9. Guards | Proof that nothing else broke | Other zones, folds, symmetry, closed eyes, animation |
| 10. David's verdict | Done, or what to fix | David in viewer 2, next to KOTOR |

The reason for the order is that each link depends on the one before it. A solver matches whatever the measure reads and nothing
else, so a measure that is blind to a zone lets the solver ruin that zone. That is failure 2. A slider fitted to a broken target
copies the target's faults. On 2026-11-23 the free fits had 41 fine root tops, the cleaned targets 37, and the sliders built on them
35. And a construction tuned before its measure is proven is tuned to the wrong thing. That is failure 5.

The reason for a gate at every link is failure 1. Today no step of the chain is allowed to report success without a number that has
been calibrated against David, and a picture that shows it.

## 3. The feature sheet (link 1)

Before any code is written for a feature, its sheet is written in the feature's note. The sheet answers the questions below. Another
agent reviews the sheet against this proposal before link 2 starts.

The reason for a written sheet is that every one of failures 2 and 3 came from a choice nobody wrote down. Examples are which mask
KOTOR's side uses, which parts are hidden, and where a cut is placed. Written choices can be reviewed. Unwritten choices are
rediscovered, or missed, by every new conversation.

### 3.1 The zone and its named parts

The sheet names the zone and splits it into parts that a person would name. Each part is bounded by landmarks read on KOTOR's own
mesh, not by fixed distances in millimetres.

- Example for the nose. The parts are the nose below the nasion, the root's top from the nasion to the glabella, and the brow above
  the glabella. The nasion is the deepest point of KOTOR's middle profile near the eye line. The glabella is its most forward point
  above the nasion.
- Reason for parts. A score summed over a whole zone dilutes a fault in one part. On 2026-11-23 the depth score over the whole zone
  ranked old_a_m among the best heads. Split at the nasion and the glabella, the root's top ranked it 2nd worst, which is what
  David saw.
- Reason for landmarks. KOTOR's heads do not share our mesh's layout, and their features sit at different heights. A cut at a fixed
  height lands on the column between the nostrils on one head and on the base of the tip on another. That made the nose's base
  slice fail check 1 when it moved by 0.5 mm. David also asked for the cut to be taken at KOTOR's tip: "if you slice at kotor's
  nose tip, our wingtips are sooo wrong" (2026-11-23).
- Each landmark gets a sanity picture on the heads where it is least sure. On 2026-11-23 the glabella fell at the top of the window
  on 6 heads with no brow ridge, Bastila among them. Their brow part is then empty, which must be known, not discovered later.

### 3.2 The reference: what KOTOR's side is

The sheet says exactly which mesh, which triangles and which texture KOTOR's side of the measure reads, for this feature.

- **KOTOR's own mesh, never our fit of it.** A fit is already an answer, so measuring the target on our fit hides the misses the
  measure exists to find (guide, section 1).
- **Bald references for the haired heads.** KOTOR's 21 haired heads have no scalp under the hair. David asked on 2026-11-21 to
  "redo the measurements by REMOVING the hair from every KOTOR model" (decision 71).
- **Prove the skin mask does not cut the zone.** The `kotor_skin` mask drops pmhc04's lower lid and the skin of the inner eye corners.
  The sheet must show, in a picture on all 57 heads, that the triangles it keeps cover the whole zone. If they do not, the zone is
  read on every hairless triangle (`zone_kotor` with `ZONE_ALL=1`), and the mask is used only to hide hair and cloth.
- **Paint or geometry.** Some features live in KOTOR's paint, not its shape. KOTOR's eye is a set of faces across the opening that
  carry the eye's paint. Reading those faces as geometry invented the lower lid lining, which David had deleted (decisions 76 and 77).
  The eye-opening measure therefore finds KOTOR's eye from the texture island the eyeball uses, as viewer 2 renders it. The sheet
  says, for its feature, whether the reference is KOTOR's geometry, its paint, or both, and why.
- **Parts switched off, on both heads.** The sheet lists the parts hidden on KOTOR's head and on ours while the feature is read. For
  the eye opening these are the lid pieces, the lash strip, the caruncle and the iris paint. David on 2026-11-23: "You're supposed to
  give eye opening, so you're supposed to remove eyelids from both ours and kotor's". Reason: a part that sits over the feature
  changes the reading without changing the shape, and the solver then fits the part instead of the feature (guide, section 1).
- **Smooth or faceted.** The game smooth-shades KOTOR's mesh but never subdivides it. On the nose root, subdividing KOTOR's mesh twice
  was needed, because its facet edges read as creases that nobody sees in the game. On the brow, subdividing changed the sharpest
  folds by 22 to 40 degrees at the 95th percentile, which is close to the spread between heads. Some of KOTOR's sharp points may be
  part of the look, such as the cat's-eye corners of the painted eye. So the sheet chooses per feature, and the choice is shown to
  David in pictures before it is used. Outlines (section 4.3) are always drawn as viewer 2 renders them, never subdivided.
- **Broken target heads, named.** Some heads cannot be read in a zone, or should not be trusted there. The review names
  mod_hp_pfha01, mod_narve_canderous, mod_tcs_bastila, mod_kenobi and mod_jaesa for some zones. These heads are listed with the reason,
  kept in the pictures, and left out of the pass counts. Reason: on 2026-11-23 mod_tcs_bastila was one of the four "broken" root tops,
  and nobody knew whether that was our fault or its mesh's. Also, Bastila is always solved next to pmhc04, as earlier work found.
- **Each KOTOR head's own mirror line.** KOTOR's heads sit up to 1.45 mm off our midline. Any reading that compares left and right,
  or mirrors a head, first finds that head's mirror line.

### 3.3 What is lined up, and whether size counts

The sheet says what is taken out before shapes are compared. It lists place, size and tilt, and says for each one whether it is taken
out of the shape reading and scored as a proportion instead, or left in.

- Reason. "Shape" meant different things in different conversations. Some took out only a forward shift. The nose slices scale our
  outline to KOTOR's size, held between 0.75 and 1.33. The eye opening is moved to its centroid and scaled to the same area. Without a
  written rule, a reading's meaning changes from one conversation to the next, and the numbers cannot be compared.
- Size is a choice per feature, and David has already made it for two. For the eye opening he said "i don't really care about
  smaller/larger: i want the same SHAPES" (2026-11-23). For the nostrils he wanted "the 'height' of the nostril, not in position but
  in actual size" (2026-11-21).
- Whatever is taken out of the shape is still scored, as a proportion. Decision 49 scores proportions as well as shapes. On
  2026-11-19 David said the test is whether the system "can hold proportions and shapes".
- Scaling is held within limits, and a reading at a limit is reported. Reason: free scaling can buy a match by stretching.
- The frame the fit and the solve work in is the head's own frame, not a frame moved onto our feature. Reason: the eye handles of
  version 4 were fitted to KOTOR's outline moved onto our centre, so the eyes sat in the wrong place in the face. On pmha02 the eye
  sat 3.5 mm too high (guide, section 1).

### 3.4 The states the feature is read in

The sheet lists every state the feature must look right in, and the measure reads each one.

- Eyes open and eyes closed, for anything near the eyes. When the lid is closed, its edge "should basically draw a line from inner
  to outer corner" (David, 2026-11-22). He also asked that the camera angle at which that closed edge lines up be a measure.
- The animations that move the zone. David saw the eyeball poke through the skin during the laugh on 2026-11-20.
- Every slider at both ends, and every pair at its four corners (section 8).

### 3.5 The views David judges from

The sheet lists the views used for this feature's outlines and pictures. The default set is the front, the side, three quarters,
from above and from below. Reason: each view has hidden a fault that another view showed. David judged the lid "OPENED from the top,
that's how it shows it's completely wrong" (2026-11-22). Three-quarter views hid the crater at the root that the front close-up
showed. Front clay sheets hid the crease that a three-quarter close-up showed on Bastila.

## 4. The readings (link 3)

A measure is a set of readings. Each reading has a name a person understands, and reads one thing. The readings below are the menu.
The feature sheet picks the ones its feature needs, and says why it leaves any out.

### 4.1 Cuts

A cut is the line where a plane crosses the skin, seen side-on. Cuts are the main way to read a 3D shape, because each one is a
true profile of the surface. A cut keeps skin that folds over the skin below it, which a depth map seen from the front cannot see.
David proposed them on 2026-11-23 for the zone between the eyes: "Slice the head vertically (top to bottom), look at the slices from
the side, with the profile of the nose going all the way up to the brow. Then take multiple slices at regular interval until you're
at the corner of the inner eyes."

- **Directions.** Each feature uses the directions that cross its shapes. Vertical cuts read profiles such as the nose's bridge and
  root. Horizontal cuts read widths and the hollows across the face, such as the soft dip across the root that the vertical kinks
  missed on Bastila, Commoner A female and pfha02. Some features need cuts along their own shape, such as along the bridge or around a
  nostril.
- **Placement by landmarks.** Cuts are placed relative to the feature's landmarks (section 3.1), so the same cut lands on the same
  anatomy on every head.
- **The front of the cut only.** A cut through an opening falls through to skin far behind. On the brow slices, a cut through
  mod_keanu's eye opening read a 37 mm gap. So only the skin within a few millimetres of the front-most skin at each height is kept,
  and cuts that cross an opening are flagged.
- **Spacing.** Cuts are close enough that a fault cannot fall between two of them. For the root that was 2 mm.

### 4.2 What each cut is read for

- **Place**, in millimetres, is the mean distance between our cut's line and KOTOR's in the head frame, measured as a distance
  between the two lines (both ways), not between heights. It is a proportion. It says whether the part sits in the right place.
- **Shape** is the same distance after the lining-up rule of section 3.3 is applied.
- **Kinks** are the bends of our line that are sharper than any bend of the same kind (crease or ridge) in KOTOR's line within 2 mm.
  Both lines are smoothed alike first. This is the reading that agreed best with David on 2026-11-23, with a rank correlation of 0.70,
  and it put his three broken heads at the top.
- **Missing features** are the bends KOTOR's line has and ours lacks, such as the notch into old_a_m's inner corners. This is kept as
  a separate reading, not mixed into the kinks. Reason: reading bends both ways in one number added noise, because KOTOR's facet edges
  read as bends we "lack". It is built only after it is proven on its own.
- **Soft dips.** David rated Bastila, Commoner A female and pfha02 "a bit off" for a soft, shallow dip across the root, and every
  reading scored them near zero. A coarser bend reading (smoothed by 2 mm) agreed with him less overall (0.51). David said these heads
  may be fine. So soft dips stay unmeasured until David says they matter. The calibration page records them as known misses.

### 4.3 Outlines from David's views

An outline is the edge of the feature as seen from one view, as viewer 2 renders it. Outlines are compared shape-only, after the
lining-up rule. Reason: outlines are what a person sees first. The eye curve, which David called "really really good" on some heads,
was built on an outline of the bare opening on KOTOR's own eyeball. The old nose slices read the front outline only, so other views
are added.

### 4.4 Proportions

Named lengths and ratios, such as the root's width at the eye line or the opening's height against its width. Each is defined on
landmarks, read on KOTOR's own mesh, and given its own wobble and spread. Reason: decision 49. A shape can match while the feature is
twice too big. A proportion catches that.

### 4.5 Symmetry of our own head

Our left side against our mirrored right side, compared with the same reading on KOTOR's heads. Reason: on 2026-11-22 David noticed
that "the tip look asymetrical in most of our nose where its perfectly simetrical in kotor". No reading that compares us with KOTOR
can catch that, because each side of ours can be equally far from KOTOR in opposite directions.

### 4.6 Smoothness and folds

- **Folds.** The fold guard counts turned triangles. It is a guard, not a verdict. A flagged fold is real until a close-up proves
  otherwise. A clean count is unproven until close-ups are clean too (guide, section 2). Its known blind spot is plates that stand
  apart without crossing, which passed the fold check on the lid on 2026-11-23. So the guard also looks for skin that stands apart.
- **Dents.** A cavity or a sunken hole reads as a fault even when the outline matches. Decision 43 says the starting heads look smooth
  and stay smooth under editing. KOTOR's skin is "mostly convex and smooth" (2026-11-21). The kink reading covers sharp dents. Broad
  dents are a known gap (see soft dips).

### 4.7 Relations to neighbours

Readings that tie the feature to the features around it, such as the eyeball's front against the skin beside the nose, or the brow
against the root. Reason: on pmhc04 the eye solve matched 27 proportions while the eye sat 4.8 mm back in the head, because no reading
tied the eye to its neighbours (guide, section 1).

### 4.8 Paint against shape

A test that says whether a fault is in the paint or in the shape. One way is to put KOTOR's own texture on our shape. Reason: on
2026-11-22 David said of the lips that "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike".
The same day he found that Male C4's lips are painted onto the texture, so our fit "took half of his chin as a lip". Without this
test, shape work chases paint faults and paint work chases shape faults.

### 4.9 Surface gaps, as a diagnostic only

A two-way gap between our surface and KOTOR's, per part, is useful to see where shapes differ. It is never a score. Reasons:
- It is a millimetre average, which decision 49 rejects as a measure of likeness.
- It fails where KOTOR has no skin, such as its open nostrils and the faces across its eye holes.
- It needs our parts mapped onto KOTOR's mesh, whose layout differs from ours.

### 4.10 Depth maps from the front

A depth map of the zone seen from the front, drawn as a shaded relief, is a quick picture of where faults are. Its fault score (our
creases against KOTOR's strongest crease within 2 mm) ranked pmha04 worst on 2026-11-23. It cannot see skin that folds over the skin
below it, so it is a picture and a cross-check, not the main reading.

## 5. Proving a measure (still link 3)

A measure is proven by the four checks of decision 49, with three additions learned this week. The numbers are written down in the
feature's note before anyone fits to the measure.

1. **It ignores what nobody notices.** A KOTOR head's left side against its own mirrored right side must differ far less than two
   different heads. Addition: each cut is also moved up and down by 0.5 mm, and the reading must not jump. Reason: the nose's base
   slice failed exactly that test, and the left-right test alone did not show it.
2. **It sees what David sees.** This is now done by calibration (section 6), not by the agent's judgement.
3. **It tells KOTOR's heads apart.** A head's left side must find its own right side as the nearest match among all heads. On
   2026-11-23 the root's top shape passed for 44 of 45 game heads.
4. **Its extremes look right.** Draw the heads it calls best and worst, and the best and worst fits, and look at them.

Additions:
- **Per part.** The checks are run for each named part, not only for the whole zone. Reason: on 2026-11-23 the brow part passed check
  3 for only 33 of 45 heads, while the root's top passed for 44. A whole-zone number would have hidden that.
- **Drawn on the readings.** Every reading can be drawn on a picture, at the place it comes from. The kinks are red circles on the
  cut's line. Reason: a number that cannot be pointed at cannot be checked by David, and failure 8 shows how often pictures and
  numbers disagreed.
- **Pass marks outside the noise.** A pass mark below the wobble means nothing. The jaw's provisional marks passed 54 of 56 heads
  because KOTOR's jaw meshes wobble.

## 6. Calibration with David (link 4)

The pass marks come from David's eye, not from the agent. This was missing before 2026-11-23 and is the main change this proposal
asks for.

- **A blind rating page.** About 25 heads, under letters, in shuffled order. The heads are the worst, the best and some from the middle
  by the readings. Each head shows close-ups of ours next to KOTOR's, in viewer 2's "In game" light, with the hair off, from the
  feature's views. No charts, no numbers and no names. Three choices per head: Broken, A bit off, Fine. A "Copy answers" button gives
  text David pastes into the chat. The 2026-11-23 page is `https://claude.ai/artifact/KguvUKgarkhE1dc46fTYJJ`.
- **Short text.** One sentence on what to look at. Reason: the first page of 2026-11-23 explained the cuts and the dashed lines, and
  David answered "i don't get wha you're asking me". The second page had one line, and he rated all 25 heads.
- **Heads from more than one version.** The 2026-11-23 page used one version only. Using live and the candidate together gives a
  wider spread of faults, so the pass marks hold for both.
- **What the agent does with the ratings.**
  1. It ranks every reading by how well it agrees with David, and keeps the ones that agree.
  2. It sets the pass marks where David's verdicts change.
  3. It lists the heads David rated worse than the readings did. These are the measure's misses. Each one is either explained and
     fixed, or written down as a known miss with David's view on whether it matters.
- **One rating per feature and per kind of fault.** A pass mark set on the root's kinks says nothing about the lid's shape.
- **Repeat after big changes.** When the construction changes a lot, a short new page checks that the pass marks still hold.

## 7. Ceiling test and targets (links 5 and 6)

### 7.1 Ceiling test

Before targets are made, every vertex of the zone is pulled freely onto KOTOR's surface, with only a penalty on bending, and the result
is scored with the calibrated measure. Reason: this says whether the mesh can reach KOTOR's shape at all. On 2026-11-23 it showed that
"the mesh is not the limit", and that the old sliders and their holds were. If the free fit fails the measure, the problem is the mesh
or the reference, and no slider work can fix it.

### 7.2 Targets

The targets are the shapes the sliders are fitted to, one per head. Each step that makes them is scored with the calibrated measure on
all 57 heads, and the result is written in a table in the note. A step that makes the measure worse is not kept without a reason.

On 2026-11-23 that table read like this for the nose's root top:

| Stage | Fine | A bit off | Broken |
|---|---|---|---|
| Live | 43 | 11 | 3 |
| Free fits | 41 | 13 | 3 |
| Cleaned targets, with the root blended from live | 37 | 7 | 13 |
| Sliders fitted to them, as served | 35 | 18 | 4 |

Reason: nobody had read the cleaned targets, and the cleaning and the root blend broke 10 heads that the sliders then inherited.

### 7.3 Targets and neighbours

A target may change only its own zone. Each step reads the neighbouring zones as well. Reason: taking the nose's root from the free fit
moved the brows by up to 3.86 mm on 20 heads. The crease at the brow line was the seam between a part that moved and a part that was
held still.

## 8. Constructions and sliders (link 7)

### 8.1 Before building

- **Test the power of the existing sliders first.** Solve a few heads with the existing sliders against the new measure. Then look at
  what is still out of reach. That gap names the control that is missing. Reason: this costs an hour, and building first costs a day
  when the new slider was not the gap (guide, section 2).
- **Build from what the feature really is.** Look at how the feature is built in KOTOR's mesh and in ours before designing its
  construction. Count the layers, cut it, draw it from the side. Reason: our eye's lid edge loop sits under the lid, and the visible rim
  is the third layer out. Work that moved the loop could not move the visible edge (guide, section 2).
- **Rebuild instead of patching.** When round after round fixes one symptom and breaks something nearby, stop and rebuild the
  construction from a different idea. Say how confident you are, and why, before the rebuild. Reason: failure 5.

### 8.2 Slider rules

Each rule below is a test the sliders must pass. The reason follows each one.

1. **Local.** Each slider moves only its own part, and fades to zero outside it. Measured as the share of its movement more than a set
   distance from its own part. Reason: on 2026-11-23, 74% to 96% of each rebuilt nose slider's movement lay more than 6 mm from its
   own point. Pushing a few sliders to their ends tore the nose apart.
2. **Not opposed.** No two sliders push the same skin in opposite ways. Measured as the cosine between their movements, which must stay
   small. Reason: Wing depth against Wing base height had a cosine of -0.86. The fits then used the two against each other, with values
   down to -10.7, and moving one alone undid the cancelling.
3. **One name, one main effect.** The name says in plain words what the slider does, and its measure answers it. A natural second
   change is allowed only when the hint says so. Reason: David rejected an eye tilt because "tilt changes the ends rather than just
   tilting" (2026-11-20). Nose round 1's "Shape 2" could not be used by a player.
4. **Ranges from the fits, safe alone.** Each range comes from the KOTOR fits, and each end must look right with every other slider at
   its default. Reason: on 2026-11-23 a range's end was only safe together with that head's other values.
5. **Ends repaired, not capped.** When an end breaks, the movement is changed so the end works. Reason: David asked to "re-tweak them …
   rather than just cap them and lose variety" (2026-11-19). A movement that changes along the range, as the old sliders' keys did, is
   one way.
6. **Every end and every pair corner drawn.** Both ends of every slider, and the four corners of every pair, on the base head and on the
   57 presets, open and closed where the eyes are near. Read with the measure and drawn as close-ups. Reason: the middle of a range is
   usually clean. The faults live at the ends and the corners, where a player will go.
7. **Reversible, and none dead or duplicated.** Moving a slider up and back returns the same head. No slider has no visible effect, and
   no two do the same thing. Reason: decision 48.
8. **A head is only its slider values.** The same values give the same head whatever the starting point. Reason: decision 47.
9. **Procedural, and everything through sliders.** Every head feature is reached through sliders, never through a fit-only effect.
   Sliders describe shapes, not categories. Reason: David on 2026-11-18 asked that "everything we build can be done via sliders", and on
   2026-11-22 said "'eye: male/female' reads a little wrong as a slider".
10. **A missing reach means a missing slider.** When local sliders match KOTOR less closely than tangled ones, that is not a reason to
    tangle them. It shows which sliders are missing (David, 2026-11-23).

## 9. Solve, presets and guards (links 8 and 9)

- **Solve on what viewer 2 builds.** Presets are solved on viewer 2's own build, not on a stand-in. Reason: the nose (2026-11-21) and the
  brow (2026-11-22) were solved on stand-ins, and the presets then looked different in viewer 2.
- **Stop the solver from cheating.** The solver is held to the calibrated readings, and to the guards below. Reason: on pmhc04 the solve
  pushed the whole eye 4.8 mm back to match 27 proportions (guide, section 1).
- **Guards on every head.** A new construction or preset ships to all 57 heads only when each head passes:
  - no worse than before on the other zones' readings,
  - no new folds,
  - no worse symmetry,
  - eyes closed without stray eyeball,
  - the animations that move the zone.
  Reason: decision 48, and the guide's "Guard every other head".

## 10. Showing results, and what "done" means (link 10)

### 10.1 Done

A feature, or a fault, is done only when both are true:
- The calibrated measure says fine on all 57 heads, apart from the named broken target heads.
- David agrees, in viewer 2, next to KOTOR.

Reason: the memory note "measure-before-fixed", and failure 1.

### 10.2 How results are shown

- Pictures come before numbers. David never judges numbers. He said "values don't mean much" (2026-11-22).
- Viewer 2, "In game" light, hair off, the feature's views, our head next to KOTOR's. Sheets show our heads, not diagrams.
- Every head that changed is shown, at a size where faults are visible. Reason: the lid was judged on 4 to 6 heads in 360-pixel tiles.
- Every line drawn on a picture is checked against what it marks before anyone sees it. Reason: "your lines dn't even align with
  THEMSELVES".
- Picture links go inline in the text, and the viewer URL is given every time.
- One feature at a time (David, 2026-11-22).
- The report names what is broken first, and keeps what was measured, what was seen and what was not checked apart.

## 11. How the work runs

### 11.1 One feature through the whole chain first

The nose goes through all ten links before any other feature starts a new round. Reasons:
- It is the closest to done. Its measure for the root's top is calibrated, its free fit is proven, and David called its shapes "great".
- Finishing one feature proves the chain works end to end, and makes it the template for the others.
- Working on several features at once is how the ten failures spread, because each conversation rediscovered the rules.

### 11.2 Shared tools, feature-specific definitions

The plumbing is shared, and each feature supplies its own definition. Reason: the guide's rule "Build from what the feature really is".
The eyes need paint masks, both lid states and a turning axis. The nose wings need their own landmarks. The lips needed a search near the
right place. A single generic kit would hide those differences.

Most of the shared tools below were written on 2026-11-23. They live in the `nose-lower` worktree and are not committed yet. The
Python scripts are in `crates/character_customisation/tools/python/nose_rebuild/` (`zone*.py`), and the Rust tool is
`crates/character_customisation/head/head_sliders/src/bin/zone_kotor.rs`.
- Reading KOTOR's mesh without hair, with or without the skin mask, subdivided or not (`zone_kotor`).
- Our skin as the largest connected piece of viewer 2's triangles (`zonecommon.py`).
- Cuts in any direction, with front-only filtering (`zone_cuts.py`).
- Per-cut readings of place, shape and kinks, split into parts at landmarks (`zone_cutscore.py`).
- The proof (`zone_cutsummary.py`, `zone_cutproof.py`).
- Cut sheets with kinks drawn in red, and front reliefs with faults in red (`zone_cutsheet.py`, `zone_faultsheet.py`).
- Viewer 2 close-ups, headless (`nose_slices/shoot.mjs`).
- The blind rating page.
- A stage table that scores every step of the target pipeline.

To add or generalise: horizontal and along-the-feature cuts, landmarks per feature, the missing-features reading, outlines from each view,
symmetry, and a rating page generator that takes a feature and a list of versions. Heavy readings move to Rust when they are slow (the
rule "Rust for shipped head code").

### 11.3 Notes and handoffs

Each feature keeps one note. It holds the feature sheet, the proof numbers, the calibration result and its known misses, the stage
table, and the open faults. Every brief points to the note and to this proposal. Reason: decisions and rules spread across a guide, 77
decisions and a dozen worktree notes were rediscovered, or missed, by each conversation.

## 12. Open questions for David

1. **Faceted or smooth KOTOR.** Should KOTOR's sharp points, such as the cat's-eye corners, be matched as sharp, or smoothed as the
   game's shading suggests? Per feature, from pictures.
2. **Soft dips.** Do the shallow dips across the root on Bastila, Commoner A female and pfha02 matter? If they do, a reading for them is
   built and calibrated.
3. **Missing features.** Is it worth a separate reading for bends KOTOR has and we lack, such as the notch into old_a_m's inner corners?
4. **Size per feature.** For each feature after the eye opening and the nostrils, should size be matched or taken out?
5. **Calibration effort.** Is one rating page of about 25 heads per feature acceptable, plus a short one after big changes?
6. **Order after the nose.** Which feature goes through the chain next?

## 13. What the reviewers should check

The agents who review this proposal should answer, with sources:
- Which rule in it conflicts with a roadmap decision, the measures guide, or something David said.
- Which failure of the last week it would not have prevented.
- Which rule is too costly for what it buys, and what a cheaper version would be.
- Whether the order of the chain is right, and whether any gate is missing or in the wrong place.
- Whether the shared tools listed in 11.2 are the right split between shared and feature-specific.
