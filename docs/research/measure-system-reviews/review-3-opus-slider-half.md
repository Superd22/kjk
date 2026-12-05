# Review 3 of the measure system proposal, the slider half of the chain

Written on 2026-11-23 by a reviewer agent on Opus, for David. The proposal under review is
`docs/research/2026-11-23-head-measure-system-proposal.md`. This review looks hardest at the second half of the proposal's chain. That
half covers the targets, the constructions, the sliders, the solve and the presets. Another reviewer looks at the plan as a whole.

This file is the long version of a shorter report. It holds everything I found, including what did not fit in the short report. Where I
quote the plan, the words are the plan's own. Where I quote David, I give the date and, where I have it, the time. The times are in UTC,
as the transcripts store them.

## How I worked

I read the proposal whole.

I read David's own typed messages from every kjk transcript changed in the last six days. I pulled them with a script that keeps only
lines whose type is `user` and whose content is text that David typed. The script drops tool results, system reminders and briefs that one
conversation sent to another. That gave about 1,480 messages across about 160 conversations. Many of those conversations hold only one
message, which is the brief an HQ sent. I read the head conversations most closely. These were `10035d93` (the first HQ, 2026-11-19),
`323ce000` (the slider brainstorm, 2026-11-19), `78e955ef` (the eye sliders, 2026-11-20), `fa94c09e` (the pmhc04 eyes, 2026-11-21),
`52003e36` (the jaw and lips, 2026-11-21), `4706ac25` (the Face 3D Features HQ, 2026-11-22 and 2026-11-23), `6d717032` (the nose rebuild,
2026-11-23) and `c59ede31` (the nose zone measures, 2026-11-23). Where a message mattered, I read the assistant's text around it to see
what the agents did in reply.

I read decisions 30 to 77 in the roadmap copy the plan names, `.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`. I
then found decisions 78 and 79 in a newer copy, `.claude/worktrees/nose-lower/docs/research/2026-11-19-head-roadmap.md`.

I read sections 2 and 3 and part of section 7 of the measures guide, `docs/research/2026-11-21-head-measures-and-sliders-guide.md`.

I read these feature notes in full or in their slider parts.
- `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, in full.
- `.claude/worktrees/eye-opening/docs/research/head-notes/kjk-eye-opening-2026-11-23.md`, in full up to "What comes next".
- `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-nose-round2-handoff-2026-11-19.md`, the parts on how the sliders were built.
- `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-jaw-skull-build-2026-11-21.md`, the slider parts.
- `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-jaw-skull-fold-2026-11-22.md`, the slider parts.
- `.claude/worktrees/lips-round4/docs/research/head-notes/kjk-lips-round4-2026-11-22.md`, the slider parts.
- `.claude/worktrees/lid-closing/docs/research/head-notes/kjk-lid-closing-2026-11-22.md`, the slider parts.
- `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`, the slider parts.

I read the memory notes "everything-through-sliders", "kotor-first-then-ranges", "measure-before-fixed", "change-only-what-was-asked",
"measure-features-not-millimetres", "kotor-heads-as-target" and "head-customization-direction".

I changed nothing in the repository except this one file, which the coordinator asked for.

## The verdict

The main question was whether following this plan would finally give us a system that leads to good sliders. My answer is no.

The plan would give us measures we can trust. It would also stop agents from calling broken work fixed. Those are real gains, and the
first half of the chain earns them. The first half covers the feature sheet, the reference check, the measure, its proof and the
calibration with David. Every rule in that half comes from something that went wrong this week, and the rules would have prevented most of
those failures.

The second half does not lead to good sliders. It covers the ceiling test, the targets, the construction and sliders, the solve, the
presets and the guards. That half is a list of tests that a slider must pass. It never says how to build a slider that passes them.

Several of the tests conflict with each other. Several conflict with decisions David has made. Two conflict with the plan's own numbers.

Three failures that blocked slider work this week have no gate at all in the plan.
- The first is a construction that cannot make KOTOR's shape, however many sliders sit on top of it.
- The second is a crease where a slider fades out, or where a moving part meets a part held still.
- The third is a solve held inside ranges that the same solve is meant to set.

An agent that follows the plan would reach link 7 with a good, calibrated measure. It would then build sliders by whatever method it
picks. If it picks the least-squares spread that the nose rebuild used, it would fail rules 1 and 2 exactly as the rebuild did. The plan
would then tell it that its sliders fail, and would not tell it what to do instead. That is the loop David has been stuck in. He counted
"10 loops on noses" on 2026-11-23 at 12:48.

So the plan fixes the measuring. It does not yet fix the building.

## What the plan gets right in the slider half

I list these so that the problems below are read in proportion.

- Rule 3, "One name, one main effect", would have stopped nose round 1's "Shape 2" and the eye tilt that "changes the ends rather than
  just tilting" (David, 2026-11-20 12:10).
- Rule 4 asks that each range end be safe alone. That would have caught the rebuild's ranges, which the nose note says were "only safe
  together with that head's other values".
- Rule 5, "Ends repaired, not capped", matches David's words of 2026-11-19 22:13: "we could also just re-tweak them to avoid those issues
  rather than just cap them and lose variety".
- Rule 10, "A missing reach means a missing slider", matches David's words of 2026-11-23 15:07: "The local sliders will match KOTOR's noses
  a little less closely than the current ones ... => imo that should just tell us we're missing sliders."
- Section 3.3's rule that "the frame the fit and the solve work in is the head's own frame" would have stopped the eye handles of version 4
  from being fitted on the wrong centre.
- Section 7.2's stage table, which scores every step of the target pipeline with the calibrated measure, is the single best idea in the
  slider half. On 2026-11-23 it showed that the cleaning and the root blend broke 10 heads before any slider was built.
- Section 7.3, "A target may change only its own zone", is right, and its reason is right.
- Section 9's "Solve on what viewer 2 builds" is right. The nose (2026-11-21) and the brow (2026-11-22) were solved on stand-ins, and the
  presets then looked different in viewer 2.

## The problems, most serious first

### Problem 1. The slider rules are tests, not a method

#### What the plan says

Section 8.2 opens with "Each rule below is a test the sliders must pass." It then lists ten rules. Section 8.1 adds three habits for
before building. These are "Test the power of the existing sliders first", "Build from what the feature really is" and "Rebuild instead of
patching". None of these thirteen items says how a slider's movement is made.

#### The evidence

This week tried three ways of making nose sliders. The plan does not say which one worked, and does not say why.

The first way was learning directions from the fits. This was nose round 1, on 2026-11-19. David tried the sliders by hand and wrote this
on 2026-11-19 at 22:10.
- "6. shape 2 is hard to describe"
- "7. shape 3 seems like the flare of the nostrils, but changes the width of the bridge aswell, extreme negative value turns the nostril
  inside out."
- "8. shape 4 is hard to describe and changes both the very top and very bottom of the nose, which seems unatural."
Learned directions gave reach but no meaning.

The second way was named local fields. This was nose round 2, also on 2026-11-19. The round 2 handoff,
`kjk-nose-round2-handoff-2026-11-19.md`, describes `src/named.rs` as "the named sliders from smooth local fields". It describes
`src/zone.rs` as giving "the nose's weight per merged vertex, 1 on the nose and fading to 0 over 7 mm". It says round 2 added keys, so that
a slider's movement can change along its range. It also kept a "leak table" of how much each slider moved outside its own place. David's
verdict came on 2026-11-19 at 23:26: "Yeah no the sliders feel good. They still don't hit PERFECT on every mark and the extreme range
sometime still deform a tad too much or in unexpected way, but it's the best system we've had on any feature so far i would say."

The third way was named points with a least-squares spread. This was the nose rebuild of 2026-11-23. The nose rebuild note says in step 4
of "How it was built": "Each new slider is one point of the nose moved one way by 1 mm per unit. The rest of the skin follows by least
squares over the 57 cleaned targets, made mirror-symmetric." That spread is the cause of the failure the plan describes in its failure 6.
The same note says, under "Why the sliders break the nose at the ends of their ranges", that "74% to 96% of its movement lies more than
6 mm from that point". It says that "Each one moves most of the nose, because `design.py` lets the rest of the skin follow by least squares
over the 57 fits." It says "Wing depth against Wing base height has a cosine of -0.86, and Bridge width against Tip width -0.61." It says
"Wing width goes down to -10.7 and Upper wing width to -10.2, which are 10 mm moves."

So the cause of the tangle is known. It was the method that spread each slider over the targets. The rebuild's free reach was better than
round 2's, because the rebuild was fitted to the free fits rather than held by the old holds. Its usability was worse. The plan forbids
the outcome, in rules 1 and 2. It does not forbid the method, and does not offer another.

#### Why this matters most

The plan's section 1 says the features that came closest to "really good" shared the habit that "The sliders were local and named". Yet one
of the four features it lists as closest is "the nose rebuild of 2026-11-23 ('way way way better')". Those rebuilt sliders were not local.
That is a false claim in the plan, and it hides the real lesson. The rebuild looked "way way way better" at the presets because its free
reach was good. It broke at the slider ends because its fields were spread. Looking better at the presets and being usable as sliders are
two separate results, and the plan's list of good habits merges them.

#### What the plan should say instead

Link 7 should state a design loop. Here is the loop I propose, with how it would run in practice on the nose.

Step 1. Start from a small set of hand-named local fields. These are the round 2 kind of slider. Each one has a name a player understands,
a part it belongs to, and a fade that the plan's rules on fades govern (see problem 3). For the nose, this could be the round 2 set,
re-made after decision 78's symmetry fix. A good starting set is small, around 6 to 10 sliders. It covers the obvious things a person
names, such as bridge height, tip height, tip width, wing width and nostril flare.

Step 2. Solve every head against its target with those sliders. The solve has a cost on large values, so that no pair can cancel (see
problem 5). The solve has no bounds at this stage (see problem 6).

Step 3. Take each head's leftover. The leftover is the difference between the solved head and the target, read on the vertices of each
part separately. It is read in the target's own correspondence, so it is a vertex movement and not a reading.

Step 4. Find the largest pattern in the leftovers, part by part. For one part, stack the leftovers of the 57 heads and mirror them so they
are symmetric. Then find the single movement that explains the most leftover across many heads. Principal components do this. A sparse
method does it better, because it keeps the movement small in area. The pattern found becomes the candidate for the next slider.

Step 5. Make the candidate a slider. Restrict it to its part, with a fade that overlaps the neighbouring part's fade. Look at it on the base
head at both ends. A person names it in plain words. If nobody can name it, it is probably two things mixed, and it is split by looking at
which heads use it and how. If its ends fold, it gets keys, so that its movement changes along the range.

Step 6. Solve again with the new slider, and read the calibrated measure. Record how many heads moved from broken to a bit off, and from a
bit off to fine. A slider that moves no head across a pass mark is not worth its place in the budget.

Step 7. Repeat from step 3. Stop when the calibrated measure passes on the share of heads that David accepts, or when the feature's slider
budget is spent. David set the nose's budget on 2026-11-23 at 13:30: "<=20 sliders is fine with me, so happy with you to try and create
sliders that make sense to a human and match as much as possible". If the budget is spent and the measure still fails, the leftover
patterns are shown to David as pictures, and he decides whether one more slider is worth it. He said on 2026-11-23 at 14:21: "Again, if a
couple more sliders can help, no problem."

This loop has three properties the plan's rules want and cannot produce by themselves. Each slider is local, because step 5 restricts it.
Each slider has a meaning, because step 5 names it. Each slider earns its place, because step 6 counts the heads it fixes.

There is a published method that does steps 4 and 5 automatically. It is "Sparse localized deformation components" by Neumann, Varanasi,
Wenger, Wacker, Magnor and Theobalt, from SIGGRAPH Asia 2013. It learns a set of deformation components from a set of example meshes. Each
component is pushed to be sparse and local by a penalty in the learning. That fits decision 50, which says "The first bet is directions
learned zone by zone from the KOTOR heads, with soft edges between zones." It would still need a person to name each component and keys
for the ends. Either the hand loop or this method would do. What matters is that the plan names a method, and that the method is not the
least-squares spread.

#### The cost

One loop costs one solve of 57 heads, one residual analysis and one look by a person. The nose note says the refit "takes about 10
minutes". So each new slider costs perhaps an hour, most of it in looking and naming. Twenty sliders would be about a day and a half,
which is less than the four days already spent on the nose.

### Problem 2. Nothing tests whether the construction can make KOTOR's shape

#### What the plan says

Section 7.1 says: "Before targets are made, every vertex of the zone is pulled freely onto KOTOR's surface, with only a penalty on bending,
and the result is scored with the calibrated measure. Reason: this says whether the mesh can reach KOTOR's shape at all." It adds: "If the
free fit fails the measure, the problem is the mesh or the reference, and no slider work can fix it."

Section 8.2 rule 10 says: "When local sliders match KOTOR less closely than tangled ones, that is not a reason to tangle them. It shows
which sliders are missing."

#### The evidence

The free fit proves the mesh can reach KOTOR. It does not prove the construction can. A construction is the code that turns a few numbers
into a piece of the head, such as the eye curve, the lid piece or the throat corner. This week the construction, not the mesh and not the
number of sliders, was the limit at least four times.

The nose wings, 2026-11-23. The Face 3D HQ showed David a sheet of the new slider "Upper wing width" at 11:52. David answered at 11:54:
"aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area,
it's in SHAPE." The HQ replied at 11:55. It said: "Look at KOTOR's black outline on that sheet: each side breaks direction two or three
times, with a shoulder where the wing leaves the tip and another where it turns down to the cheek. Ours is one smooth arc per side. A single
arc can be pushed in and out, which is all Upper wing width does, but it can never grow a shoulder." It went on: "So we may be short of
control points, not short of sliders, and no amount of sliders on a one-control curve will fix a three-control shape."

The jaw, 2026-11-21. The jaw and skull build note, `kjk-jaw-skull-build-2026-11-21.md`, explains a fault on Jaesa and the Handmaiden. It
says: "The cause was the old soft corner: the jaw sliders bent to make up for a corner the construction could not reach." So the sliders
were solved into strange values to stand in for a construction limit.

The eye opening, 2026-11-23. The eye-opening note says: "What the handles cannot reach is KOTOR's pointed tips. KOTOR's outer corner on
pfha05, pmha02 and pmhc04, the peak of pmha02's upper lid and the lower point of n_admoffh are sharp corners of its low-poly paint. Our
curve rounds them." The eye curve has ten handles. No number of handle values makes a sharp point on a smooth curve.

The forehead, 2026-11-22. The jaw and skull fold note, `kjk-jaw-skull-fold-2026-11-22.md`, says "pmhc04's forehead is still too upright.
The solve ran Forehead slope to the top of its range (+10.9)." It ends: "pmhc04's forehead needs a Forehead slope with more reach, or a
slider that leans the upper forehead back." The jaw build note adds that "the skull sliders cannot fix it because they hold the forehead's
front".

David himself named this kind of limit on 2026-11-20 at 14:18, when he tried the eye sliders by hand: "Like no matter what i try i can't
recreate bastilla. the eyeball doesn't seem flush with the socket/covers all of it / We don't have the teardrop pink wedge / we can't
control the depth of the socket / we can't control the tilt of the socket (pointing up or down) / we can't quite control the corner shapes
(another curve)". On 2026-11-21 at 13:56 he said of the eye corners: "Like the inner 'closing' to either be pointy or straight or wtv, we
don't have good sliders for it either, do we ?"

#### Why rule 10 is not enough

Rule 10 tells the agent to add a slider when reach is missing. In the wing case, adding a slider is the wrong fix. The fix is to give the
construction two more control points, and only then to put sliders on them. An agent that follows rule 10 would add a "Wing shoulder"
slider that pushes the same one-control arc a different way. It would fail, and the agent would add another. That is the "10 loops on
noses" pattern again.

#### What the plan should say instead

The plan should add a link between the ceiling test and the sliders. I call it the construction ceiling.

The construction ceiling is the best score the construction can reach on each head when every one of its controls is free. Free means no
bounds, no cost on large values, and no fold guard. It is scored with the calibrated measure, exactly as the free fit is.

In practice it runs like this.
- For a construction made of fields, such as the nose's sliders, every field is solved with no bounds and no penalty. This is cheap. It is
  the same solve the agent would run anyway, with the limits taken off.
- For a construction made from a curve, such as the eye curve or the wing outline, every control point of the curve is solved freely. For
  the eye, that is the ten handles plus the whole-eye sliders. The eye-opening conversation already did this, in its "power test" and
  "shape test". It used `pt.js` and `pt2.js`. One build and score took 85 ms, so a full search of ten heads took minutes.
- For a construction that builds a separate piece, such as the lid piece or the throat corner, every setting of the piece is solved freely.

The three scores are then compared, head by head.
- The free fit's score says what the mesh can do.
- The construction ceiling's score says what the construction can do.
- The sliders' score says what the player can do.

If the construction ceiling is far below the free fit, the construction is missing control points. The fix is in the construction. If the
sliders' score is far below the construction ceiling, sliders are missing or held back. The fix is in the sliders, and rule 10 applies.

The reading that shows a missing control point best is the "missing features" reading. That reading counts the bends that KOTOR's line has
and ours lacks. The plan says of it, in section 4.2, "It is built only after it is proven on its own", and leaves it as open question 3:
"Is it worth a separate reading for bends KOTOR has and we lack, such as the notch into old_a_m's inner corners?" For any feature whose
construction is a curve, this reading is the most important one, because it is the one that names how many control points the curve
needs. David's "kotor seems to have 3" was a missing-features reading done by eye. It should be built before the construction is touched.

### Problem 3. "Fades to zero" makes creases, and the plan already cites three of them

#### What the plan says

Rule 1 says: "Local. Each slider moves only its own part, and fades to zero outside it. Measured as the share of its movement more than a
set distance from its own part."

#### The evidence

This week the visible creases between features came from a fade, or from skin that was held still next to skin that moved.

The nose root, 2026-11-23. The nose rebuild note, under "Where it stands", says: "The first attempt at the bar (keeping all four old root
sliders and fading the new sliders out at the root) made a crease from eye to eye on every head, worst on Bastila, which David caught in
the viewer." David's words were at 14:38: "did you really fix the bar ? in all character i can tell there's a curve that wants to split
our nose from eye to eye. on bastilla it shows really really bad but it's on everybody i reckon".

The nose root again, 2026-11-23. The same note says, under "How far the sliders may reach beside the eyes": "At 7 mm from the middle, heads
whose root goes back 6 to 11 mm (pmha04, Terena Adare) got a deep V-shaped trench at the root, because only the middle sank." The fix was
to widen the fade to 10 mm. At 11 mm, "Zez-Kai Ell gets a jagged crease at his left eye's inner corner." So the place where the fade sits
decided whether there was a trench or a crease.

The brow, 2026-11-23. The eye-opening note carries a message from the brow conversation. It says: "40 of the brow's 44 remaining fault
triangles lie within 17 mm of an eye's centre. What is left of the crease is the seam between a brow that moves and an eye area that is
held still."

The root's target, 2026-11-23. The plan itself, in section 7.3, says: "The crease at the brow line was the seam between a part that moved
and a part that was held still."

The guide, in section 7, "Vertices the zone holds at zero", says: "Hidden vertices that a slider zone gives a weight of 0 never move, and
they make notches. This happened under the jaw and at the mouth's corners (344 lining vertices)."

The eye curve, 2026-11-21. David wrote at 16:46: "To me i imemdiately see that the eye shape is better, but arround the eye and transition
to rest of the face/cheekbone is messed up, sometime looking like an 'alcove' for the eye". The alcove sat where the eye curve's
construction ended and the rest of the face began.

The lid push, 2026-11-22. The lid-closing note says that one choice's "skin push leaves a jagged band below the eye, because single
vertices are moved onto the sphere with no falloff."

#### Why this matters

Rule 1 tells the agent to make every slider fade to zero at its part's edge. Every slider then has an edge. Where the part next to it is
held still, or fades on its own schedule, the two edges make a seam. The plan's own measure, the kinks, reads exactly that kind of seam. So
the plan's slider rule creates the faults its measure flags.

#### What the plan should say instead

The fade is part of the slider, and it must pass the same tests as the slider.
- The kinks are read across the fade, on every head, at both ends of the range. A slider whose fade makes a kink fails.
- Where two parts meet, their fades overlap. The weights of neighbouring parts add to one across the boundary, so that moving both sliders
  together gives a smooth result. A boundary where one side fades out and the other side is held still is not allowed.
- Where a feature must meet a part that is held still on purpose, such as the neck's rim (decision 68), the fade is wide enough that the
  kinks pass, and its width is a setting with its own reading.
- Locality is measured on the built head, not on the raw field. The build smooths the skin, and the eye-curve step moves the skin round
  the eye after the sliders. Both spread a slider's movement. The nose rebuild note says that "Dropping the old bridge and tip sliders
  shifts the outer brows and lids by up to 2 mm on 9 heads, because those old sliders passed through the build's smoothing and the
  eye-curve step." The guide's section 7, "Moves after the smoothing", says the same from the lips. "Mouth width could not widen the
  mouth, because the smoothing spread the corners' move along the lips."
- Rule 1's measure, "the share of its movement more than a set distance from its own part", should state the distance per part, and
  should be read on the built head.

### Problem 4. The slider rules conflict with decisions 42, 47, 48 and 50

#### What the plan says

Rule 1 says each slider "moves only its own part". Rule 8 cites decision 47. Rule 7 cites decision 48. The plan never mentions variety,
feel, feature-wide sliders or global sliders.

#### Decision 47 allows global sliders

Decision 47 says: "A head is nothing but its slider values. ... A few sliders are global, such as face length, and those move every
feature." Rule 1 allows no slider that moves more than its own part. The plan should say that global sliders exist, name them, and give
them their own tests.

#### Decision 48 asks for zones, not parts

Decision 48's third test says: "Before that, agents check that a slider does not move other zones". A zone is the whole nose or the whole
eye area. Rule 1 narrows this to parts inside a zone, such as the root's top or the wings.

David accepted links inside a feature on 2026-11-19 at 22:13: "1 & 2 i like in principle, in practise tho if we really need one slider that
acts on something else because 'it's natural', i can live with that." Rule 3 lets "a natural second change" through "only when the hint
says so". Rule 1 does not. The two rules disagree.

David's fear on 2026-11-19 at 20:20 was about zones, not parts: "do they feel natural to use (ie: i tweak nose and ears don't suddently
move)".

#### Decision 42 names feature-wide sliders

Decision 42 names the first player sliders. They are "lip thickness, eye shape, ear protrusion, forehead height, eye size, jaw width, nose
size, nose shape, face proportions, cheek shape, chin shape, eye spacing and mouth size". It adds "or drags about 5 handles (nose tip,
chin, jaw corners, mouth corners)". "Nose size" and "face proportions" move a whole feature or the whole face. The plan has no place for
them.

The plan should have two kinds of slider for a feature.
- Local sliders do the reaching. They are what the design loop of problem 1 makes.
- Feature sliders are what a player reaches for first. Each feature slider is a fixed mix of local sliders. "Nose size" would scale every
  local nose slider's movement at once. Because a feature slider is a fixed mix, a head is still only its values, and decision 47 holds.

David also said on 2026-11-19 at 20:31: "let's not add a 'one slider at a time' if we have an algorithm that solves 300 sliders in 0.5 sec
that's great: it proves it's doable. Practical is left for me as 'fun'." So many local sliders are fine for power. But his fear on
2026-11-19 at 19:53 was "That we still don't have sliders, and that maybe we'll create a system that's amazing and ... impossible for a
human to use." Feature sliders are how the plan would answer that fear. Today the viewer has more than 70 sliders. The lid-closing note
mentions "the slider-built head with 73 sliders".

#### Decision 48 has a variety test that the plan drops

Decision 48's second test says: "the slider-made heads keep KOTOR's variety, and faces sampled inside the ranges the KOTOR heads use are
believable and differ from each other. The ranges may be widened by a margin if more variety is wanted. Sampling inside those ranges is
allowed for this test". Part B of the roadmap, step 2, says: "Our fitted heads must differ from each other as much as the KOTOR heads do,
and in the same ways."

The word "variety" appears once in the plan, inside a quote about caps. There is no variety test.

The test matters more with local sliders than it did before. Tangled sliders that were learned from KOTOR's heads carry KOTOR's
correlations. A wide nose then tended to come with wide wings. Independent local sliders do not carry those correlations. A random draw of
local values can give a narrow bridge with huge wings and a thin tip, which is a nose nobody makes. Whether that happens is exactly what
the variety test checks. Note that the memory note "kotor-first-then-ranges" says not to test on random settings before the KOTOR heads
are proven. Decision 48 allows sampling inside the ranges for this test only, after the KOTOR heads are proven. So the variety test belongs
after link 8, not before.

#### Decision 48's feel test belongs to David, and no link has him move the sliders

Decision 48's third test is feel. It says: "the user judges whether editing is fun". David said on 2026-11-19 at 20:20: "the last point
belongs to me i'd say".

The plan's link 10 is "David in viewer 2, next to KOTOR". That is a likeness verdict. No link has David move the sliders.

Yet the best slider feedback of the week came from David moving them.
- On the nose, 2026-11-19 at 22:10, he went through eight sliders one by one and said what each did wrong.
- On the eyes, 2026-11-20 at 12:10, he wrote: "tilt changes the ends rather than just tilting. That's a big issue for me." He also wrote:
  "I feel like we're missing named sliders that would help. Like on probably the 3 points of curves upper & lowwer / and we're definitely
  missing options on how to do the corners".
- On the eyes again, 2026-11-20 at 15:25: "when i drag the eye width too high, the eyeball gets dragged along and there's now a gap in the
  corner that doesn't follow the curve of the lid anymore (rather than widening the whole curve)".
- On the eyes again, 2026-11-20 at 20:21: "inner corner depth doesn't seem to be able to only move the depth of the inner corner, and it
  causes a weird fold to our lid fitter when it should probably shorten the lid rather than fold it".
- On the nose rebuild, 2026-11-23, the note says "David pushed a few sliders to their ends and the nose fell apart".

The plan should add a feel step after link 8. David moves each slider from two or three presets in viewer 2. He answers three questions per
slider. Does the name match what it does? Does anything move that should not? Does it break at an end? This takes him perhaps ten
minutes per feature. It is the only test in decision 48 that no agent can run.

#### Decision 50 is the method the plan does not name

Decision 50 says: "Several ways of making sliders are compared by the tests of decision 48. The first bet is directions learned zone by
zone from the KOTOR heads, with soft edges between zones." The plan does not mention decision 50. Problem 1's design loop is one way to
carry it out.

### Problem 5. Rule 2 tests the wrong thing, and rule 8 tests nothing

#### Rule 2

Rule 2 says: "Not opposed. No two sliders push the same skin in opposite ways. Measured as the cosine between their movements, which must
stay small."

The real failure was not that two movements had a negative cosine. The real failure was that the solve used two sliders against each other
to cancel. The nose note says: "The heads' values cancel each other through those pairs, so the values run large". The cosine is a proxy for
that, and a weak one.
- Two sliders can have a modest cosine, such as -0.3, and the solve can still cancel them with large values.
- Two sliders can have a strong cosine and be harmless, if they are rarely used together. Two local sliders on neighbouring parts, with
  overlapping fades, will have some cosine by design.
- Two sliders can have a cosine near zero over the whole zone and still cancel each other inside one small area.

The test should be on the presets, where the cancelling happens. For each preset, add up the size of each slider's movement taken alone,
and compare that sum with the size of the total movement. If the sum of the parts is several times the total, the sliders are cancelling.
I would call this the cancelling ratio. It reads 1 when no slider cancels another. The solve should also have a cost on large values, so that
it does not reach for cancelling in the first place. The nose round 2 solve already bounded values "at 5 spreads". The rebuild did not.

#### Rule 8

Rule 8 says: "A head is only its slider values. The same values give the same head whatever the starting point. Reason: decision 47."

Any build that gives the same output for the same input passes this rule. It cannot fail.

David asked something stronger on 2026-11-19 at 20:26: "if we for example put a slider for 'nose width' at 0.45, do we agree it will give
you the same exact nose whatever the starting point was ? or am i missing something." He was asking whether a slider does the same thing
whatever the other sliders are set to.

With the build's smoothing, the eye-curve step and constructions such as the throat, that is not true by default. A slider's effect
depends on the other values. The nose rebuild's ranges show it. The note says "one end of a range is only safe together with that head's
other values". The lips show it too. The lips round 4 note says of Jolee: "His preset sits on a knife edge: even with the old set, setting
any one of four of his sliders to 0 turns triangles."

The testable rule is this. A slider's effect, applied on any preset, matches its effect on the base head within a tolerance. The test
moves one slider by a fixed amount on the base head and on each of the 57 presets. It then compares the movement it makes. If the
movement differs too much on some preset, the slider is not independent there, and a player starting from that preset will see something
different from the slider's hint. Decision 39 says players start from a preset head, so this is what a player meets.

### Problem 6. Links 7 and 8 depend on each other, and the solves are held inside ranges they are meant to set

#### What the plan says

Rule 4 says: "Ranges from the fits, safe alone. Each range comes from the KOTOR fits, and each end must look right with every other slider
at its default."

Rule 6 says: "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets".

The chain's table puts "7. Construction and sliders" with its gate "The slider rules of section 8" before "8. Solve and presets".

#### The order problem

The ranges come from the fits, which are the solves of link 8. The 57 presets also come from link 8. So link 7's gate needs link 8's
output. As written, an agent cannot pass link 7 without doing link 8 first.

#### The circle

There is a deeper problem. The solves are held inside the ranges. The ranges are set from the solves. So a range can never grow past where
an earlier range stopped the solve.

The forehead shows it. The jaw and skull fold note says: "The solve ran Forehead slope to the top of its range (+10.9). ... The slider's
range is set by the KOTOR fits, and it cannot reach 30 degrees on this head."

The lips show it. The lips round 4 note says: "44 heads take a bow width other than 0, and 10 of them use the top of its range, 8 mm."
Ten heads pressed against the top of the range. That is a sign the range, or the slider, is too short.

The lips also show ranges set from fold onset rather than from heads. The same note says of Mouth opening: "pfhb04 turns 1 triangle from
somewhere between 1.5 and 1.75. The presets reach 1.71, so the top of the range is 1.72, and that one triangle on pfhb04 is a known fault at
the top."

#### What the plan should say instead

The order inside links 7 and 8 should be this.
1. Build the fields or the construction.
2. Solve every head with no bounds. Use a cost on large values instead of bounds.
3. Set each range from those values, plus a margin. David allowed a margin on 2026-11-19 at 20:31: "yes that's fine, we might allow +/- x%
   tho on the max/min if we need more variety."
4. Test the ends and the pair corners, and repair them (rule 5).
5. Solve the presets again, now inside the ranges.

A head whose unbounded solve runs far past where other heads go is a sign of a missing reach. Under rule 10, that names the next slider.
Under problem 2, it may instead name a construction limit.

This also matches the memory note "kotor-first-then-ranges". That note says: "The fitted values over all the KOTOR heads then give each
control's real range. When the player's sliders are built, their ranges must cover those values, and they stop at the extremes; whatever
breaks beyond them is fixed or cut then." That only works if the fitted values were not already cut by an older range.

### Problem 7. The guard repeats decision 72, which the HQ found impossible to meet

#### What the plan says

Section 9 says a new construction or preset ships to all 57 heads "only when each head passes" a guard. The first item is "no worse than
before on the other zones' readings".

#### The evidence

This is decision 72's rule. Decision 72 says a result is clearly better "when no head gets worse on any measure". David added a tolerance
on 2026-11-22: "A head may read worse on a measure by up to 2% of that measure's own pass mark, and a check may pass KOTOR's own value by up
to a quarter of a millimetre".

The Face 3D HQ found this rule cannot be met. Its own summary, written on 2026-11-23 before its context was compacted, says: "With 26
measures × 57 heads (1,482 readings) it is unmeetable; two measures are read on a 0.25 mm grid where one step is already 12–17% of the
mark. I proposed a replacement rule; David neither accepted nor refused it, so decision 72 stands."

The HQ also showed what this cost on a real slider. Of Upper wing width, on 2026-11-23 at 11:52, it said: "It works, freely solved. The
wings' median gap falls from 0.49 to 0.40 mm with no head worse ... It barely works held to decision 72, where the median only moves from
0.49 to 0.46 and two heads improve. One measure blocks it: the kit's width at the wings' widest row." It then suspected the blocking
measure was itself faulty, because "if that reading finds the widest row by searching for it, then pulling the upper wing in can make a
different row the widest and the number changes while the skin has not moved".

The guide's own guard, in section 3 "Guard every other head", is looser than decision 72. It says "no head worse than its wobble on three or
more measures".

#### What the plan should say instead

The plan should not copy a rule that its own HQ found impossible. It should replace it. One option fits the plan's own calibration. A guard
fails only when a reading crosses a calibrated pass mark for the worse. That means a head that was fine becomes a bit off, or a head that
was a bit off becomes broken. A reading that moves inside its band is not a regression, because David's calibration says he cannot see
it. This also removes the problem of readings on a coarse grid, because a grid step inside a band does not count. Readings that have no
calibrated pass mark yet should not be guards until they have one.

### Problem 8. The plan's "done" cannot be reached, and the nose has not passed link 5

#### What the plan says

Section 10.1 says: "A feature, or a fault, is done only when both are true: The calibrated measure says fine on all 57 heads, apart from
the named broken target heads. David agrees, in viewer 2, next to KOTOR."

Section 7.1 says: "If the free fit fails the measure, the problem is the mesh or the reference, and no slider work can fix it."

Section 11.1 says the nose goes first because "Its measure for the root's top is calibrated, its free fit is proven, and David called its
shapes 'great'."

#### The false claim

The plan's own table in section 7.2 gives the free fits 41 fine root tops, 13 a bit off and 3 broken. That is the free fit failing the
calibrated measure on 16 heads. By section 7.1's own words, "no slider work can fix it". So by the plan's own gates the nose stops at link 5.
Section 11.1's "its free fit is proven" is not true by the plan's own numbers. The plan does not say what happens when a free fit fails.

The note adds another stage that makes it worse. The served version with the root taken from the free fit ("the free-fit root", `k10`)
reads "11 fine, 17 a bit off and 29 broken". Yet the same note says that version's root "is broad and smooth like KOTOR's". So either the
bend penalty of the free fit leaves kinks a person does not see, or the kinks read the seam where the free-fit root meets the held brows. The
plan should say which, before it calls the free fit proven.

#### The conflict with decision 43 and with David

"Fine on all 57" as the bar for a whole feature conflicts with decision 43. Decision 43 says: "Sliders can mostly recreate every KOTOR face.
Fitting KOTOR's heads exactly is not the goal, because the KOTOR heads are proof that the system is good enough, not faces to replace."

It conflicts with what David said more than once.
- 2026-11-19 at 15:15: "I don't really care if we're never able to perfectly algortimically fit to KOTOR with smoothness rn, i'm not here
  to actually replace NPCs faces, i just use them as a proof that my system is good enough".
- 2026-11-21 at 22:55, on the lips: "happy with like 4ish loops, but if we can have something good enough in 2 that's fine, don't chase
  perfection."
- 2026-11-22 at 23:43, on the nose: "i don't need it to be perfect, just to not look SO asymetric".

#### What the memory note really says

The memory note "measure-before-fixed" says: "Never tell David a head fault is fixed unless a measure that reads that exact zone says so on
all 57 heads, and close-ups from the angle he used agree." It is about a fault that David reported. It is not about a whole feature being
done.

#### What the plan should say instead

The plan should keep two words apart.
- A fault is fixed when the measure that reads its zone says fine on all 57 heads, apart from named broken target heads, and David agrees
  from the angle he used. This is the memory note's rule.
- A feature is done when David accepts the share of heads that read fine, with the others named and shown to him. David sets the share.

The plan also needs a rule for a free fit that fails. One rule would be this. If the free fit is not fine on a head, that head's target is
the free fit's shape, and the sliders are judged against that target. The head is then named as a mesh limit, and shown to David.
Alternatively, the bend penalty of the free fit is lowered on that head until it reads fine, and the stage table records it.

### Problem 9. The targets have two holes that the calibrated measure cannot see

#### What the plan says

Section 7.2 says: "The targets are the shapes the sliders are fitted to, one per head. Each step that makes them is scored with the
calibrated measure on all 57 heads".

#### Hole one, slide along the skin

A target is a full set of our vertices for one head. The sliders are learned from how those vertices move between heads. So the targets
must put the same anatomy on the same vertex on every head. The nose's free fit does not do that by itself. The nose rebuild note says, in
step 3: "The fit's slide along the skin is arbitrary, and it folds triangles once fits are mixed. Each fit keeps its surface, but its slide
along the skin is smoothed and its vertices are put back on the surface." The cleaning that fixed it also broke 10 root tops, as the stage
table shows.

The calibrated measure cannot see slide. A cut or an outline reads where the surface is. A vertex that slides along the surface leaves the
surface where it was. So every stage can pass the measure while its vertices slide differently on each head. The slide then shows up only
when sliders are learned from the targets, as folds at the presets and as fields that spread. The nose note says "At the presets, the kit's
checker finds faults on about 20 heads, around 100 in all, mostly at the nostril rims."

The target gate should check correspondence. Landmark vertices of our mesh, such as the tip, the wing ends, the nasion and the inner eye
corners, should land on the same landmarks of KOTOR's mesh, within a tolerance. Section 3.1 already asks for landmarks on KOTOR's mesh. The
target gate should read them.

#### Hole two, places where KOTOR has no skin

The nose rebuild note's first open item is Dorak's nostril ends. It says: "The free fit has the same fault, because there is no KOTOR skin to
pull the nostril sill onto: KOTOR's nostrils are open holes. A handle 'Nostril end height' (vertex 2689, up and down) was tried and cannot
help until the target has it." David described the fault on 2026-11-23 at 14:21: "On dorak, it's not entirely 'too chunky' is that the end
of his nostril as seen from the top go back up higher than the part in between the nostrils."

The eye has the same kind of hole. KOTOR's eye is faces across the opening that carry paint, as decisions 76 and 77 explain. A free fit to
that surface pulls our skin onto faces that are not skin.

Section 7.2 should say how a target is made where KOTOR has a hole or a painted surface. It is made from a reading, not from the surface.
For Dorak, the reading is KOTOR's lower edge seen from the front. For the eye, it is the opening read from the paint island, as the
eye-opening conversation did.

### Problem 10. Nothing says what goes stale, and generated parts are not counted

#### Staleness

Decision 78 says: "Every slider made from bumps, in every feature, has to be made again, and every preset solved again, because the old
values were solved against asymmetrical sliders. The HQ schedules that remake as its own step."

Many things depend on the sliders.
- Every other feature's presets, because the build is shared.
- The lid's per-head fits. The lid-closing note has a section called "Fitted values that the slider maker's fix will make stale".
- The animation calibration, decision 62. David asked on 2026-11-20 at 17:51: "ok, and so if at some point i re-run the fitter, because
  there's new sliders or whatever, that would mean we would need to re-lean the weight rule?" Decision 62 says it "must be rerun when the
  mesh changes".
- The paint, whose masks are computed from the head (decision 32).

The lid-closing note lists three silent fallbacks found in one night of 2026-11-22. One was "a stale slider dump". Another was "viewer 2
falling back to the fit head when a stack lacked the new nose files".

The guide has a rule for this, in section 3, "Refit after a construction changes". It says: "When the construction under the sliders
changes, every preset and every learned value built on the old one is stale. Refit them from the original data." The plan drops it.

The plan should list, for each feature, what must be rebuilt when that feature's sliders change. It should also ask that every tool stop
with an error, rather than fall back, when an input is older than the sliders it was made for.

#### Generated parts

Some pieces of the head are built from the skin after the sliders run. The lid piece is one (decision 59). The lash strip, the caruncle and
the paint masks are others. A slider that moves the skin also moves these.

David saw this on 2026-11-20 at 20:21: "inner corner depth ... causes a weird fold to our lid fitter when it should probably shorten the
lid rather than fold it". The eye-opening note says: "Lowering our upper arch changes the opening and also the lid, because our lid piece
is built from the upper arch."

Rule 1's locality test and rule 6's end test should read the generated parts as well as the skin.

### Problem 11. The solve's objective is not stated, and the guide's solver rules are dropped

#### The objective

Section 9 says: "The solver is held to the calibrated readings, and to the guards below."

The calibrated readings are not something a solver can follow. The root-top reading is a sum of kinks, each counted only where our bend is
sharper than KOTOR's within 2 mm. That number jumps. It has no useful slope. The nose rebuild did not solve against it. It solved by least
squares to the targets, with "the root weighed in three times (`ROOT_WEIGHT=3`)".

The plan should say this plainly. The solve minimises a smooth gap to the target, part by part, with weights per part and a cost on large
values. The calibrated readings judge the result. If the solve does well on its gap and badly on the readings, the gap is the wrong one,
and the weights or the parts are changed.

#### The dropped solver rule

The guide's section 3 has "Make sure the solver can move every slider". It says: "A slider that acts like a threshold never moves under a
solver that takes small steps." Its example is "Outer corner reach", which stalled the eye refit on Jolee, pmha02 and pmha04 until a coarse
search was added. "Jolee's cost then fell to 9.9, against 30.9 without it." The plan drops this rule. Constructions with sharp corners, such
as the throat after its "snap", are exactly where it applies.

#### The dropped "fit the system" rule

The guide's section 3 also has "Fit the system, not the heads one by one". David said on 2026-11-20 at 17:49: "our goal is to have a
procedural system so i don't understand why we're fitting on the HEADS rather than on our sliders/the output." The lid's per-head values
break this rule (see the table below). The plan should keep it.

### Problem 12. The pair corner rule costs more than anyone can look at

Rule 6 says: "Both ends of every slider, and the four corners of every pair, on the base head and on the 57 presets, open and closed where
the eyes are near. Read with the measure and drawn as close-ups."

For the nose's 20 sliders, that is 190 pairs. Four corners per pair on 58 heads is 44,080 builds. With the eyes open and closed it doubles.
Building them is cheap. The eye build and score took 85 ms, so 44,000 builds take about an hour. Drawing them as close-ups is not cheap,
and nobody can look at 44,000 pictures.

The rule should say that every corner is measured, with the kinks, the fold guard and the guard for skin that stands apart. Only the worst
corners are drawn, for example the worst 20 per feature, and every corner whose reading crosses a pass mark.

#### When a repair fails

Rule 5 says ends are repaired, not capped. The throat shows what happens when a repair fails. The jaw and skull fold note says: "The
throat sliders' pair corners still turn triangles. 48 of the 57 heads turn 1 to 17 triangles at some slider end or pair corner. No head
turns one at its own values. One repair loop failed (see below), so the ranges were left as they were." It adds: "The throat's pair corners
need a new idea. A cap inside the construction that keeps the presets barely helps."

The guide's section 7, "Pair corners need repair, not caps", adds: "Tonight's caps either barely helped or moved presets by up to 9 mm."

The plan should say what happens next when a repair fails. One answer is that the construction is rebuilt, under section 8.1's "Rebuild
instead of patching". Another is that the fault is shown to David with the corner named, and he decides whether players will go there.

### Problem 13. Symmetry is a guard but not a slider rule

Decision 78 found that "The nose tip's only midline bump sits 0.71 mm to one side, so it moved one side of the tip about 30% more than the
other. Our tips differed left to right by a median of 1.15 mm, against KOTOR's 0.18 mm, and were worse than KOTOR's on 54 of 57 heads."
David saw it on 2026-11-22 at 22:43: "i notice in the sheet that the tip look asymetrical in most of our nose where its perfectly
simetrical in kotor".

Decision 79 then found that the fix to the maker "removes only a small part of the tips' asymmetry", because "the head mesh's vertex
layout is not mirror-symmetrical".

The plan has symmetry as a reading (section 4.5) and as a guard (section 9, "no worse symmetry"). It has no slider rule. Each slider
should be tested on the base head for symmetry. The test moves the slider to each end and compares our left side with our mirrored right
side, as section 4.5 does for heads. A slider that makes the head lopsided fails, unless it is meant to be one-sided.

### Problem 14. The plan cites old decisions

The plan says it draws on "The roadmap and its decisions 1 to 77. The newest copy is
`.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`." The copy in `.claude/worktrees/nose-lower/` has decisions 78 and
79. Both bear on sliders. Decision 78 forces every bump slider to be made again. Decision 79 says: "Sliders are not restricted to pushing
skin forward and back instead of sliding it, because that limits what they can do." The eye-opening note also refers to a "Decision 78"
that says "The ten handles are a construction and not bumps". That is a different decision 78, written in another worktree. So decision
numbers have collided between worktrees, and the plan should say which copy is authoritative.

## Would the plan's rules have stopped this week's slider failures?

This is the check the coordinator asked for, feature by feature.

| Failure | Date and source | Would the plan have stopped it? |
|---|---|---|
| Nose round 1's sliders "Shape 2", "Shape 3" and "Shape 4" | David, 2026-11-19 22:10 | Yes. Rule 3 asks for one name and one main effect. |
| The rebuilt nose sliders spread over the whole nose and opposed in pairs | Nose rebuild note, 2026-11-23 | Rules 1 and 2 would have caught them. Nothing would have told the agent how to avoid them (problem 1). |
| The rebuilt nose's range ends safe only with a head's other values | Nose rebuild note, 2026-11-23 | Yes. Rule 4 asks that ends be safe alone. |
| The crease from eye to eye when the new nose sliders faded out at the root | Nose rebuild note, and David at 14:38 on 2026-11-23 | No. Rule 1 asks for exactly that fade (problem 3). |
| Dorak's nostril ends | David, 2026-11-23 14:21, and the nose rebuild note | No. The targets have no rule for places where KOTOR has no skin (problem 9). |
| The nose wing as one arc where KOTOR has two or three bends | David, 2026-11-23 11:54 | No. There is no construction ceiling, and the missing-features reading is deferred (problem 2). |
| Nose tip asymmetry from the slider maker | Decision 78, and David on 2026-11-22 22:43 | Only as a guard after the fact. No slider rule asks that a slider be symmetric (problem 13). |
| The eye tilt moving the corners | David, 2026-11-20 12:10 | Yes. Rule 3. |
| Eye width dragging the eyeball and opening a gap at the corner | David, 2026-11-20 15:25 | Only if the slider's ends are drawn from above. Rule 6 names no views, though section 3.5 lists them. |
| Inner corner depth folding the lid | David, 2026-11-20 20:21 | No. Rules 1 and 6 read the skin, not the generated lid piece (problem 10). |
| The eye handles of version 4 fitted on the wrong centre | Guide, section 1 | Yes. Section 3.3. |
| The eye opening unable to make KOTOR's pointed tips | Eye-opening note, 2026-11-23 | No. There is no construction ceiling (problem 2). |
| The eye curve's "alcove" at the edge of the construction | David, 2026-11-21 16:46 | No. Rule 1's fade is the same kind of edge (problem 3). |
| The lid's per-head values never made sliders | Lid-closing note, "The per-head values are not yet sliders in the eye presets" | No. Rule 9 asks that every feature go through sliders, but nothing checks for values a fit sets outside the sliders. |
| The lid's outer wing, which failed four times | David, 2026-11-23 00:00, "the agent CONSISTENTLY can't see to make the outer wing" | Partly. The views of section 3.5, especially from above and below, would have shown it. No slider rule bears on it. |
| The brow crease at the edge of the eye area | Eye-opening note, the brow conversation's message | No. Rule 1 makes it more likely (problem 3). |
| The jaw sliders bending to stand in for a corner the construction could not reach | Jaw and skull build note, 2026-11-21 | No. There is no construction ceiling (problem 2). |
| The throat's pair corners folding on 48 of 57 heads | Jaw and skull fold note, 2026-11-22 | Caught by rule 6. Rule 5 then forbids caps and gives no next step (problem 12). |
| pmhc04's forehead at the top of Forehead slope's range | Jaw and skull fold note, 2026-11-22 | No. The ranges and the solve form a circle (problem 6). |
| The lips' Cupid's bow width at the top of its range on 10 heads | Lips round 4 note, 2026-11-22 | No. Nothing flags a head at a bound (problem 6). |
| Jolee's lip preset on a knife edge | Lips round 4 note, 2026-11-22 | No. Rule 8 does not test independence (problem 5). |
| The lips missing a slider for Cupid's bow width | David, 2026-11-22 16:49 | Partly. Rule 10 says missing reach means a missing slider, but only once a measure shows the gap. |
| Bastila's lower lip end concave where ours is convex | David, 2026-11-22 16:49 | Possibly, through a missing-features reading, which the plan defers. |

## The vocabulary

### What is wrong with the plan's vocabulary

The plan defines nine words at its top. They are David, KOTOR's heads, live, a feature, a zone, a link, a gate, a reading and a pass mark.
Those are useful. But the words that matter most for the slider half are missing, or are used in two ways.

"Overlap" is missing. It is David's own word, and he used it often.
- 2026-11-21 at 22:26: "Do we have good measurements & shape overlap ?"
- 2026-11-22 at 14:55: "the shape overlap of the nose to brow line as seen from the front. Do we have measuresr there yet & overlap ?"
- 2026-11-22 at 14:59: "show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing'"
- 2026-11-22 at 21:48: "we're starting to reproduce a bit a good overlap of what's hidden of the eye by the eyelid as seen by the front"
- 2026-11-23 at 00:14: "i want the same SHAPES so it's only via overlay you'll be able to convince me."
- 2026-11-23 at 12:48: "slices, SHAPE overlap as opposed to just plain size area, curves, ..."
- 2026-11-23 at 15:50: "So do we now have a good system? Like of how we need slices, curves, overlap, ... ?"
- 2026-11-23 at 16:02, asking for these reviews: "with good vocabulary on what is a measure/overlap/wtv".
The word does not appear in the plan at all.

David uses "overlap" for two things. Sometimes he means a picture with the two shapes on top of each other. That is "overlay". Sometimes he
means how much the two shapes coincide, as a number. The eye-opening conversation's shape test used exactly that number. It was "the share
of KOTOR's area where exactly one of the two shows eye", after both openings were moved to their centroids and scaled to the same area. The
same conversation's `proof.py` used a different number for the same idea, the mean distance between the two edges. The plan should pick one
meaning for each word.

"Construction", "slider", "handle", "preset", "target" and "solve" are used but never defined. Section 3.3 talks of "the eye handles of
version 4", and decision 42 talks of handles that a player drags. The eye-opening note says "The ten handles are a construction and not
bumps". The notes also use "bumps", "fields", "keys", "pushes", the slider kind "after", "whole-eye sliders", "stand-ins" and "the kit". The
plan uses none of them, so an agent reading a note cannot map its words to the plan's.

"Fit" has three meanings in the plan.
- The free fit, in section 7.1.
- A head's solved slider values, as in rule 4's "the KOTOR fits".
- Designing sliders from targets, as in 7.2's "Sliders fitted to them" and in the chain's reason "A slider fitted to a broken target copies
  the target's faults".

Section 4.2 calls place "a proportion". It says: "Place, in millimetres, is the mean distance between our cut's line and KOTOR's in the
head frame ... It is a proportion." Section 4.4 defines a proportion as "Named lengths and ratios, such as the root's width at the eye line
or the opening's height against its width." A distance between two lines is neither.

"Shape" is both the idea and one reading. Section 4.2 says "Shape is the same distance after the lining-up rule of section 3.3 is applied."
Section 3.3 then lets each feature choose its own lining-up rule. So the reading called "shape" means something different for each
feature. Section 3.3 itself says that is the problem: "Shape meant different things in different conversations."

The plan's shape reading is also a mean distance, which mixes small differences everywhere with one large difference in one place. On
2026-11-23 at 11:55 the HQ admitted the same fault in the nose slices. It said: "The slice score is a mean distance between two outlines,
lined up on the middle and the front. That mixes size and shape together." David's complaint at 11:54 was that the shape was wrong, not the
distance. A mean distance cannot see that KOTOR's line has three bends and ours has one.

"Cut" and "slice" name the same thing. The plan says "cut" in section 4.1 and "slice" when it quotes notes. David says "slice". On 2026-11-23
at 10:42 he wrote: "I think we're missing a shape overlap at an horizontal slice at the tip level for our nose."

"Done" covers both a fault and a feature in section 10.1, which causes problem 8.

### The vocabulary I propose

These definitions are meant to be used by David and by every agent in the same way. I give each its own sentence.

#### The heads

- **KOTOR head.** One of the 57 human head meshes from KOTOR 1, KOTOR 2 and a few mods that we try to reproduce.
- **Named broken head.** A KOTOR head that cannot be read in one zone, with the reason written down. It stays in the pictures and is left
  out of the pass counts for that zone.
- **Reference.** Exactly what a measure reads on a KOTOR head. It names the mesh, the triangles kept, the texture, the parts hidden, and
  whether the mesh is smoothed or subdivided.
- **Bald reference.** The reference of a haired KOTOR head, with a skull filled in under the hair (decision 71).
- **Our head.** A head that our sliders build.
- **Base head.** Our head with every slider at its default.
- **Live.** What viewer 2 shows by default today.

#### The places on a head

- **Feature.** A part of the head that has its own sliders, such as the nose, the eye opening, the lids, the brow or the lips.
- **Zone.** The area of skin that a feature's measure reads.
- **Part.** A named piece of a zone, such as the nose's root top or its wings.
- **Landmark.** A point found on each KOTOR mesh, such as the nasion or the glabella. Landmarks bound the parts, so that the same part
  covers the same anatomy on every head.

#### What is read

- **View.** A camera direction, such as the front, the side, three quarters, above or below.
- **Slice.** The line where a plane crosses the skin, seen side-on. A slice keeps skin that folds over the skin below it.
- **Outline.** A feature's edge seen from one view, as viewer 2 renders it.
- **Place.** Where a feature sits in the head's own frame.
- **Size.** How big a feature is.
- **Tilt.** How a feature is turned.
- **Proportion.** A named ratio of two lengths, each read between landmarks. A proportion catches a feature that has the right shape but is
  twice too big.
- **Shape.** What is left of a feature once its place, size and tilt are taken out. Each feature's sheet says which of the three are taken
  out. Whatever is taken out is still scored, as a proportion.
- **Bends.** The creases and ridges along a slice or an outline. Two shapes match only if their bends match in number, kind and place.
- **Kink.** A bend of our line that is sharper than any bend of the same kind in KOTOR's line within 2 mm.
- **Missing bend.** A bend of KOTOR's line that our line lacks. KOTOR's wing having three bends where ours has one is three missing bends,
  less one.

#### How ours is compared with KOTOR's

- **Lining up.** Moving and scaling our feature onto KOTOR's before comparing shapes. The feature's sheet says what is lined up, and within
  what limits.
- **Overlay.** A picture with KOTOR's feature and ours drawn on top of each other. KOTOR's is filled, and ours is a line.
- **Overlap.** A number for two filled outlines, such as two eye openings. It is the share of the two that coincides once they are lined
  up. An overlap of 1 means the same shape. An overlap of 0.9 means one tenth of the combined area belongs to only one of them.
- **Line gap.** A number for two lines, such as two slices. It is the mean distance between them once they are lined up. A line gap never
  stands alone as a shape score, because it cannot see bends. It is read together with the kinks and the missing bends.
- **Surface gap.** The distance between our surface and KOTOR's, both ways. It is a picture of where shapes differ. It is never a score.

#### Measures

- **Reading.** One number, for one head, one part, and one view or slice.
- **Measure.** A named set of readings for one feature, with its reference, its lining-up rule, its proof and its pass marks.
- **Wobble.** How much a reading differs between the two sides of one KOTOR head.
- **Spread.** How much a reading differs between two different KOTOR heads.
- **Proof.** The four checks of decision 49, run part by part. A measure is proven when its wobble is far below its spread, it sees what
  David sees, it tells KOTOR's heads apart, and its extremes look right.
- **Calibration.** David's blind ratings of about 25 heads, used to pick the readings that agree with him and to set the pass marks.
- **Pass mark.** The value of a reading where David's verdict changes between fine, a bit off and broken.
- **Fine, a bit off, broken.** David's three verdicts. Each reading is put into one of them by its pass marks.
- **Known miss.** A head David rated worse than the readings did, written down with his view on whether it matters.

#### Building a head

- **Free fit.** Our zone's vertices pulled onto KOTOR's surface, with only a cost on bending, and no sliders.
- **Ceiling.** The free fit's score with the calibrated measure. It says what the mesh can do.
- **Target.** The shape that slider design aims at for one head. It is made from the free fit, cleaned so that the same anatomy sits on the
  same vertex on every head. Where KOTOR has no skin, it is made from a reading.
- **Stage table.** The calibrated measure read on every stage that makes the targets and the sliders, on all 57 heads.
- **Field.** A fixed movement of the skin for one unit of a slider. The notes also call these bumps or pushes.
- **Key.** A point along a slider's range where its field changes, so that the movement can differ near the ends.
- **Fade.** The band where a field's weight falls from full to zero. A fade is part of its slider and is tested with it.
- **Construction.** Code that builds a piece of the head from controls. The eye curve, the lid piece and the throat corner are
  constructions.
- **Generated part.** A piece built from the skin after the sliders run, such as the lid piece, the lash strip or the paint masks.
- **Control.** Any number that a field or a construction takes.
- **Construction ceiling.** The score with the calibrated measure when every control of a construction is solved freely, with no bounds. It
  says what the construction can do.

#### Sliders

- **Slider.** A control that a player sees. It has a name, a hint, a range and a default.
- **Handle.** A slider that a player moves by dragging a point on the head, such as the eye curve's ten handles.
- **Local slider.** A slider that moves one part, with a fade that overlaps its neighbours'.
- **Feature slider.** A fixed mix of local sliders that moves a whole feature, such as Nose size.
- **Global slider.** A slider that moves every feature, such as face length (decision 47).
- **Range.** A slider's limits. They are set from unbounded solves of the 57 heads, plus a margin.
- **End.** A slider at either limit of its range.
- **Pair corner.** Two sliders each at one of their ends at the same time.
- **Cancelling ratio.** For one preset, the sum of the sizes of each slider's movement taken alone, divided by the size of the total
  movement. It reads 1 when no slider cancels another.
- **Slider budget.** The number of sliders a feature may have, set by David.

#### Solving

- **Solve.** Finding one head's slider values, by making a smooth gap to its target small, part by part, with a cost on large values.
- **Preset.** A KOTOR head's saved solved values. A player starts from a preset (decision 39).
- **Guard.** A reading that a change must not push across a pass mark for the worse, on any head.

#### The four tests of decision 48

- **Power.** Whether the sliders can make each KOTOR feature, shown by solving all 57 heads.
- **Variety.** Whether heads sampled inside the ranges look believable and differ from each other as much as KOTOR's do.
- **Feel.** Whether moving the sliders is fun and does what their names say. David judges feel by moving them.
- **Nothing breaks.** Whether the blink, the mouth, the paint, the hair, the neck rim and the smoothness hold on edited heads.

#### Verdicts

- **Fixed.** Said of a fault. The measure that reads its zone says fine on all 57 heads, apart from named broken heads, and David agrees
  from the view he used.
- **Done.** Said of a feature. David accepts the share of heads that read fine, with the others named and shown to him.

### How the old words map onto these

- "Cut" in the plan is a slice.
- "Kit" in the notes is the shared slider code and its checks.
- "Bump" and "push" in the notes are fields.
- "Stand-in" in the notes is a head built outside viewer 2 for solving. The plan rightly forbids solving on stand-ins.
- "The KOTOR fits" in rule 4 are presets.
- "Sliders fitted to targets" in 7.2 is slider design.
- "Whole-eye sliders" in the eye notes are local sliders of the eye feature that move the eye as one piece.
- The slider kind "after" in the notes is a field applied after the build's smoothing.

## Costs

The coordinator asked about costs. Here is what each part of the slider half costs, as far as I can tell.

- The construction ceiling of problem 2 costs one unbounded solve of 57 heads per construction. On the eye, one build and score took 85 ms,
  so this is minutes. On the nose, a refit takes about 10 minutes.
- The design loop of problem 1 costs one solve, one residual analysis and one look by a person per new slider. That is about an hour per
  slider, most of it looking and naming.
- The feel test of problem 4 costs David perhaps ten minutes per feature.
- The variety test of problem 4 costs a sheet of perhaps 20 sampled heads per feature, which David or a judge looks at.
- The interaction test of problem 5 costs one build per slider per preset. For 20 sliders and 58 heads that is 1,160 builds, which is
  minutes.
- The cancelling ratio of problem 5 costs nothing extra. It is computed from the solve's own values.
- The pair corner rule, as written, costs 44,080 builds and the same number of close-ups for 20 sliders. Measured and not drawn, it costs
  about an hour. Drawn only for the worst corners, it costs one sheet.
- The calibration of section 6 costs David about 25 ratings per feature and per kind of fault, plus a shorter page after big changes. For
  ten features and two or three kinds of fault each, that is several hundred ratings. That is the plan's most expensive demand on David,
  and the plan's own open question 5 asks whether he accepts it.

## Other things I found while reading

These did not fit in the short report, but bear on the slider half.

- The HQ's biggest finding of 2026-11-22 and 2026-11-23 was about silhouettes. Its summary says: "every face measure before the slices read
  an outline (profile, front, base), which cannot see the surface between the edges. This is why Kreia's tip dimple, the eyebrow crease and
  the eye's stare all passed measures that said the heads were fine." The plan uses slices for this, which is right. The slider rules
  should read the same slices at the ends, not only outlines.
- The Upper wing width slider turned triangles at both ends, "17 across 9 heads at one end and 15 across 8 at the other, though none at the
  values the solve picks". The HQ later found that on "Bao-Dur, Terena Adare, pfha05 and pmha06 the tip is already nearly folded at the
  solved values, reading cosines between -0.24 and 0.22 where a healthy head reads 0.70 or more". It called this "two different repairs
  wearing one name". A preset that sits one nudge from folding is a fault in the presets, not in the slider. Rule 6 reads ends, but nothing
  reads how close a preset is to folding. The plan should add that reading at link 8.
- The jaw's ledge measure failed check 1. The jaw build note says: "The same head measured twice differs by up to 6.3 mm (95th percentile),
  and its two sides by up to 10.4 mm. The spread between heads is 10.5 mm." So no slider was added. That is the measure rule working as it
  should, and it shows that a missing measure also blocks a slider.
- The eye-opening conversation's first report compared our opening with KOTOR's lid on. David corrected it on 2026-11-23 at 00:13 and 00:14.
  He asked "are you calculation/area & shape overlap correctly on removed eyelids ?" and said "to me i don't really care about
  smaller/larger: i want the same SHAPES so it's only via overlay you'll be able to convince me." The plan captures this in section 3.2.
- The eye-opening note found that its measure in the head's own frame tells heads apart "3.4 to 3.9 times better than its left-to-right
  wobble, against 7.7 to 9.2 times lined up on the centre". Section 3.3 says the fit and the solve work in the head's own frame. That frame
  makes the measure weaker. The plan should say that the solve uses the head's frame for place and the centred frame for shape, and read
  both.
- On 2026-11-20 at 20:32 David asked for a way to see the folds at presets, and added "If there's a way for me to know whicher slider or
  couple sliders caused it that's even better." No rule in the plan gives this. A fold at a preset could be traced by setting each slider
  to zero in turn and seeing which removes the fold. That is cheap and would help repair.
- On 2026-11-21 at 08:06 David allowed cutting skin: "i'm also happy to start cutting some skin if we need/when we need, if it's done
  procedurally via sliders and leads to good results consistently. that might be how we avoid the folds". The memory note "cutting skin
  allowed" records it. The plan does not mention it. It is one answer to problem 12, when a pair corner cannot be repaired.
- On 2026-11-19 at 16:07 David asked "do we really need size slider or just fit to the opening ? what's gonna cause less pain when we do
  have sliders after?" This is the same question as problem 2, asked early. Whether a feature is reached by a construction's controls or
  by sliders on top of it should be decided before sliders are built.
- On 2026-11-19 at 23:47 David asked whether we should "learn on one eye and copy to the other side". That is the symmetry question of
  problem 13, asked early. Decision 59 later made the lid piece "made for one eye and mirrored for the other".
- The free-fit root reads 29 broken heads by the kinks, yet the nose note calls it "broad and smooth like KOTOR's". Either the free fit's
  bend penalty leaves fine kinks, or the kinks read the seam with the held brows. The plan should settle which before it calls a free fit
  proven, because the ceiling test is the base of everything after it.
- The plan's section 1 says "The rebuilt nose sliders of 2026-11-23 move most of the nose each". It also lists that rebuild among the four
  features that came closest to "really good" because, among other things, "The sliders were local and named". Both cannot be true. The
  rebuild came close at its presets, not as sliders.
- The guide's section 3 holds a rule the plan should keep. "Always solve and judge Bastila next to pmhc04. Fixes for one have failed on the
  other three times." The plan keeps this in section 3.2, but only as a remark about broken target heads. It should be a rule of the solve.
- David's paint complaints about the lips were mostly about paint, not shape. On 2026-11-22 at 22:01 he said "kotor skin on our shape is
  moore than okay, so it's mostly our paint that i really dislike". On 2026-11-22 at 21:03 he said "Paint shape i still find ugly,
  particularly on the top lip." The plan's chain is built for shapes. Paint has sliders too, such as Cupid's bow width in the paint. The plan
  should say whether paint sliders go through the same chain, and with what reference.

## What I would change in the plan, in order

1. Add the construction ceiling as its own link, between the ceiling test and the sliders (problem 2).
2. Add a design method to link 7, and say that the least-squares spread of the rebuild is not that method (problem 1).
3. Rewrite rule 1 so that fades are tested, neighbouring fades overlap, and locality is read on the built head and on generated parts
   (problems 3 and 10).
4. Add local, feature and global sliders, and add the variety and feel tests of decision 48 (problem 4).
5. Replace rule 2's cosine with the cancelling ratio on presets and a cost on large values. Replace rule 8 with the interaction test
   (problem 5).
6. Reorder links 7 and 8 so that unbounded solves set the ranges, and then the ends are tested (problem 6).
7. Replace the guard of decision 72 with one that counts only crossings of calibrated pass marks, and ask David to confirm it (problem 7).
8. Separate "fixed" for a fault from "done" for a feature, and say what happens when the free fit fails. Remove the claim that the nose's
   free fit is proven (problem 8).
9. Add a correspondence check to the targets, and a rule for targets where KOTOR has no skin (problem 9).
10. Add a staleness list per feature (problem 10).
11. State the solve's objective, and keep the guide's solver rules (problem 11).
12. Measure every pair corner and draw only the worst, and say what follows a failed repair (problem 12).
13. Add a symmetry rule for sliders (problem 13).
14. Cite decisions 78 and 79, and settle which roadmap copy is authoritative (problem 14).
15. Adopt the vocabulary above, starting with overlap, overlay, slice, shape, bends, construction, slider, target, solve and preset.
