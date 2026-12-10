# Review 1 of the head measure system proposal. What a measure of 3D shape should be.

Written on 2026-11-23 by a Fable review agent for David. This review is read-only. Nothing in the repository was changed.

The plan under review is `docs/research/2026-11-23-head-measure-system-proposal.md` in the `measure-system` worktree. Two other reviewers cover the plan as a whole and its slider half. This review goes hardest at the first half of the plan, which is what a measure of 3D shape should really be, and at the vocabulary.

Times in this review are the timestamps of the transcript files, which are in UTC. David's local time is one hour later. Where a quote has a time, it is the time the message was sent.

## 1. What I read

I read the plan whole.

I read the measures guide, `docs/research/2026-11-21-head-measures-and-sliders-guide.md`.

I read the roadmap, `.claude/worktrees/head-paint/docs/research/2026-11-19-head-roadmap.md`. I read its "Now and next" section and all 77 decisions.

I read these feature notes in the worktrees.
- `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`, in particular the sections "First job for the next conversation", "The zone measures, first version", "The crater at the top of the root" and "Why the sliders break the nose at the ends of their ranges".
- `.claude/worktrees/nose-lower/docs/research/head-notes/kjk-nose-slices-2026-11-23.md`.
- `.claude/worktrees/brow-slices/docs/research/head-notes/kjk-brow-slices-2026-11-23.md`.
- `.claude/worktrees/eye-opening/docs/research/head-notes/kjk-eye-opening-2026-11-23.md`.

I read the code of the kink reading, `.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_rebuild/zone_cutscore.py`, so that I judge what the reading computes and not what the note says about it.

I read the memory notes in `~/.claude/projects/-Users-david-perso-kjk/memory/`, in particular `measure-features-not-millimetres.md`, `measure-before-fixed.md`, `show-dont-claim.md` and `diagnosis-measures-not-judges.md`.

I pulled David's own typed messages out of the 159 kjk transcript files changed in the last six days, with a script. The script kept only lines of type `user` whose content was text, dropped tool results, system reminders, pasted reports and the "Read the brief" launch lines, and dropped the messages written by other Claude sessions. That left about 2,200 messages from 2026-11-17 to 2026-11-23. I read every message from 2026-11-19 to 2026-11-23 and searched the 17th and 18th for shape, measure, outline, proportion and millimetre remarks. I did not trust the plan's summary of the conversations.

## 2. The verdict on the main question

The question is whether, if we follow this plan, we would finally have a system that leads to good sliders.

**My answer is no, not as the plan is written.**

The plan would give us a good system for catching broken skin. Its process is right. It reads the reference first, proves a reading before using it, calibrates against David, gates each step, and shows pictures before numbers. Those rules come from real failures and I agree with nearly all of them.

But the plan never says what matching a 3D shape is. Its central readings cannot say whether our nose is pmha04's nose. They can only say whether our nose is torn, pinched or lumpy. A solver driven by those readings will make smooth noses that are not KOTOR's noses. The chain's gates will pass them. David will then look at viewer 2 and say what he said on 2026-11-23 at 10:42, "I don't much see improvement on the nose dude."

The one reading the plan calibrated against David agrees with him at a rank correlation of 0.70. That reading is a break detector. It fires only when our skin has a bend that KOTOR's lacks. It is silent when KOTOR has a bend we lack, and it is silent when our whole root is the wrong shape but smooth. The calibration page asked David whether each head was broken, a bit off or fine. His three broken heads were craters and creases. So the page tested how well we detect breakage, and the break detector won. It did not test likeness, because no reading on the page could read likeness.

So the plan has built and calibrated half of a measure. It calls that half "the measure", and it defers the other half to an open question for David. Until the other half exists, the plan is a system for clean skin and not a system for good sliders.

The rest of this review says why in detail, what David actually means by shape, what a measure of 3D shape should be, how to calibrate it, what words to use, and what is false or unsupported in the plan.

## 3. The problems, most serious first

### 3.1 The plan's "shape" reading is a millimetre average under a new name

The plan's words, section 4.2. "**Place**, in millimetres, is the mean distance between our cut's line and KOTOR's in the head frame ... **Shape** is the same distance after the lining-up rule of section 3.3 is applied."

What the code does. In `zone_cutscore.py`, the function `score()` computes `gap(a, k)`, which is the mean of the two nearest-point distances between the two point sets, both ways. The "shape" value is the minimum of that gap over forward and backward shifts of the whole line between minus 4 and plus 4 millimetres in steps of 0.25. So "shape" is a mean distance in millimetres after one translation.

The nose slices use the same idea. The note `kjk-nose-slices-2026-11-23.md` says "`shape.py` gives a shape-only gap. Our outline is scaled about its front point to the size of KOTOR's outline before the two are compared." That is a mean distance after a scale.

The eye opening uses the same idea. The note `kjk-eye-opening-2026-11-23.md` says "Each opening is moved to its own centroid and scaled to the same area, so only its shape counts. The score is the share of KOTOR's area where exactly one of the two shows eye." That is an area of mismatch after a translation and a scale.

Why this is wrong. These are exactly the readings David has refused since 2026-11-19. He said on 2026-11-19 at 20:31 that earlier agents "gave me mm differences but we never proved we were measuring the right things". He said on 2026-11-21 at 08:09 "it's not just about a number, it's mm^2 but of the right SHAPE, like that's what the human sees, shape. Right?". He said on 2026-11-23 at 11:54 "Again, the goal isn't just how far are we in area, it's in SHAPE." He said on 2026-11-23 at 00:14 "to me i don't really care about smaller/larger: i want the same SHAPES so it's only via overlay you'll be able to convince me."

The plan's own calibration confirms the problem. Section 4.2 and the nose rebuild note report that the "shape" reading in the root's top agreed with David at 0.29 and the "place" reading at 0.19. Those are poor agreements. The plan keeps both as the first two readings of every cut anyway.

What the plan should say instead. The plan should reserve the word shape for the structure of the surface. It should say that a shape reading compares the ridges, valleys and inflections of the surface, their turning direction, their order along the feature, and their relative places. It should say that a mean distance after alignment is a distance reading, that it may be kept as a check when proven, and that it is never called shape. Section 6 of this review gives the full vocabulary.

### 3.2 The one calibrated reading is a fault detector, not a likeness measure

The plan's words, section 4.2. "**Kinks** are the bends of our line that are sharper than any bend of the same kind (crease or ridge) in KOTOR's line within 2 mm ... This is the reading that agreed best with David on 2026-11-23, with a rank correlation of 0.70, and it put his three broken heads at the top."

What the code does. In `zone_cutscore.py`, `bend()` smooths the profile with a Gaussian of 0.75 mm and computes its signed curvature. `kinks()` takes the positive part of our curvature, subtracts the maximum of the positive part of KOTOR's curvature within plus or minus 2 mm, subtracts a margin of 0.1, and keeps what is above zero. It does the same for the negative parts. It sums the result along the cut. So the reading is the amount by which our bend exceeds KOTOR's nearest bend of the same sign. It is one-sided by construction.

What it cannot see. It cannot see a bend KOTOR has and we lack. It cannot see a bend we have in the wrong place by more than 2 mm, as long as KOTOR has an equally strong bend somewhere within 2 mm. It cannot see a root that is the wrong overall shape but smooth. It cannot see a tip that is too flat, a bridge with the wrong curve, or a wing that does not spread. Every one of those scores zero.

The plan knows this. Section 4.2 says "**Missing features** are the bends KOTOR's line has and ours lacks, such as the notch into old_a_m's inner corners. This is kept as a separate reading, not mixed into the kinks ... It is built only after it is proven on its own." Section 12 question 3 asks David "Is it worth a separate reading for bends KOTOR has and we lack?"

Why this is wrong. The missing-features reading is not optional. It is the half that makes a measure a likeness measure. Bastila's dip across the root, old_a_m's notch into the inner corners, the cupid's bow David asked for on 2026-11-22 at 16:49, the cat's-eye corner David asked for on 2026-11-22 at 16:45, and Dorak's nostril ends David described on 2026-11-23 at 14:21 are all features KOTOR has and we lack. The kink reading gives every one of them a perfect score.

The calibration proved what it could prove. The rating page asked for three verdicts, broken, a bit off or fine. David's three broken heads were pmha04, old_a_m and Terena Adare. The nose rebuild note describes their faults as a crater, a step into the brow and a pinch. Those are bends we have and KOTOR lacks. So the page measured breakage, and the break detector agreed with David's breakage verdicts. Nothing on the page could have agreed with a likeness verdict, because no likeness reading existed.

What the plan should say instead. The plan should split the readings into two families with two different jobs. Fault readings say whether the skin is clean. They include kinks, turned triangles, plates that stand apart, and left-right asymmetry. Likeness readings say whether the clean skin is KOTOR's shape. They include feature lines present on both sides, curvature sign maps, outlines from David's views and proportions. A feature is done when both families pass on all 57 heads and David agrees. Section 10.1 of the plan should say that, instead of "The calibrated measure says fine on all 57 heads", because today the only calibrated measure is a fault reading.

### 3.3 Cuts read one at a time lose the "3D" in "3D shape"

The plan's words, section 4.1. "A cut is the line where a plane crosses the skin, seen side-on. Cuts are the main way to read a 3D shape, because each one is a true profile of the surface."

Why this is wrong. Each cut is a true profile. But the plan reads each cut as an isolated 1D curve and sums its readings. A crease is a line that runs across many cuts in a consistent direction. A dimple is a bowl that appears in a few neighbouring cuts of both directions. A facet corner is a single point. A per-cut sum cannot tell these three apart. It cannot say which way a ridge runs. It cannot say whether the skin between two cuts is convex or concave. It cannot say whether a bend in cut 4 and a bend in cut 6 are the same feature.

The plan already shows the cost. Section 4.1 says horizontal cuts were added to read "the soft dip across the root that the vertical kinks missed on Bastila, Commoner A female and pfha02". Section 11.2 lists "horizontal and along-the-feature cuts" as work to add. The next feature will need yet another direction. Each new direction adds thirteen more readings per part to prove, and the plan's tables grow with them.

David's own words point at surfaces, not slices. He asked for slices on 2026-11-23 at 10:42, and he was right that the outline alone was blind. But what he wanted from the slices was a picture of shape, "a shape overlap at an horizontal slice at the tip level". His other remarks are about surface structure. On 2026-11-22 at 22:43 he said "the tip look asymetrical in most of our nose where its perfectly simetrical in kotor". On 2026-11-22 at 20:57 he said "Kreia & bastilla for example have fucking dimples near the tip". On 2026-11-23 at 14:48 he said "there's a literal crater at the top of his nose". On 2026-11-23 at 14:38 he said "there's a curve that wants to split our nose from eye to eye". A dimple, a crater and a curve across the nose are features of a surface. A person reading them does not count bends in thirteen lines. They look at how the surface turns.

What the plan should say instead. Cuts stay as pictures, because David asked for them and reads them well. Cuts stay as the sampling for the proofs of wobble and spread. The reading of shape moves to the surface. Section 4 of this review gives the surface readings and how they would work.

### 3.4 Subdividing KOTOR's mesh invents a surface, and the plan leaves this as a per-feature taste question

The plan's words, section 3.2. "On the nose root, subdividing KOTOR's mesh twice was needed, because its facet edges read as creases that nobody sees in the game. On the brow, subdividing changed the sharpest folds by 22 to 40 degrees at the 95th percentile, which is close to the spread between heads ... So the sheet chooses per feature, and the choice is shown to David in pictures before it is used."

The plan's words, section 12 question 1. "Should KOTOR's sharp points, such as the cat's-eye corners, be matched as sharp, or smoothed as the game's shading suggests? Per feature, from pictures."

The evidence. The brow slices note, `kjk-brow-slices-2026-11-23.md`, says "KOTOR's mesh against the same mesh subdivided twice differs by a median of 5 to 12 degrees per cut, and by 22 to 40 degrees at the 95th percentile. Two different KOTOR heads differ by a median of 10 to 14 degrees. So the fold passes check 1 at the median by only about 2 times, and fails it at the 95th percentile." So the reference itself carries noise as large as the signal, whichever choice is made.

Why this is wrong. This is not a question of taste per feature. It is a property of the renderer. The game smooth-shades the normals of KOTOR's facets and never moves its vertices. What David sees in viewer 2 next to KOTOR is KOTOR's own triangles with smooth normals. A butterfly subdivision invents a smooth surface that the game never draws. A raw facet mesh carries corners the game never shows. Neither is what David sees.

The right reference for shape is KOTOR's smooth-shaded normals on its own triangles. That is exactly what a render under the game's light gives, with no invented geometry. The right reference for position is KOTOR's vertices. The plan should state that once, and drop question 1.

An inconsistency follows from the current text. Section 4.3 says "Outlines (section 4.3) are always drawn as viewer 2 renders them, never subdivided." Section 3.2 says the cuts read KOTOR "subdivided twice". So two readings of the same zone on the same head read two different surfaces. A proof of one says nothing about the other.

### 3.5 The calibration is too thin to set pass marks, and it tested the wrong question

The plan's words, section 6. "A blind rating page. About 25 heads, under letters, in shuffled order. The heads are the worst, the best and some from the middle by the readings ... Three choices per head: Broken, A bit off, Fine."

The plan's words, section 12 question 5. "Is one rating page of about 25 heads per feature acceptable, plus a short one after big changes?"

The evidence. The nose rebuild note says the page showed "the 10 worst and the 10 best by kinks in the nose and the root's top, and 5 from the middle". David's answers on 2026-11-23 at 15:39 were 3 broken, 12 a bit off and 10 fine. The pass marks of 0.4 and 1.5 were set from those answers on one version of the nose.

Why this is not enough, statistically. The heads were selected by the very reading being tested, as its ten best and ten worst. That selection stretches the range of the reading and inflates any rank correlation. With 25 heads, a rank correlation of 0.70 has a confidence interval of roughly 0.4 to 0.85. The "broken" pass mark of 1.5 rests on three heads. The "fine" pass mark of 0.4 rests on the boundary between 10 and 12 heads, with the selection already biased toward the ends. David's own consistency was never measured, so nobody knows whether 0.70 is near the ceiling of what he can repeat or far below it. A reading cannot be asked to agree with David more than David agrees with himself, and that ceiling is unknown.

Why this is not enough, practically. David rated 25 heads in three minutes. The artifact link arrived at 15:37 and his answers arrived at 15:39. He can rate all 57 heads in about seven minutes. There is no reason to select.

Why the page tested the wrong question. The three verdicts measure how broken a head looks. They do not measure whether a head looks like its KOTOR head. A head can be fine and not be KOTOR's. For likeness, David has told us the form he trusts. On 2026-11-23 at 00:14 he said "it's only via overlay you'll be able to convince me." On 2026-11-22 at 14:59 he said "show me overlap comparison if needed for me to judge and say 'yes this is an overlap worth chasing' or 'no i don't think it changes the shape of the head'". On 2026-11-22 at 21:01 he asked for "a comparison sheet kotor vs A vs B". He judges likeness by comparing, not by grading.

What the plan should say instead. Section 7 of this review gives the protocol in full. In short, rate all 57, repeat about five under new letters to measure David's own repeatability, use two separate pages for the two questions, and for likeness use a forced choice between two versions of ours next to KOTOR rather than a three-level grade.

### 3.6 The ceiling test cannot conclude "the mesh is not the limit" with this measure

The plan's words, section 7.1. "On 2026-11-23 it showed that 'the mesh is not the limit', and that the old sliders and their holds were. If the free fit fails the measure, the problem is the mesh or the reference, and no slider work can fix it."

Why this is wrong. The free fit was scored with the kink reading. A pass on the kink reading says the free fit is not broken. It does not say the free fit reaches KOTOR's shape. A free fit pulled onto KOTOR's surface with only a bending penalty will of course be smooth and close in distance, and the kink reading will be low. That tells us the mesh can be smooth near KOTOR's surface. It does not tell us the mesh can carry Bastila's dip, old_a_m's notch or the cat's-eye corner, because the reading cannot see those.

The note also carries two conflicting free-fit results at the root's top. One passage says "The free fits themselves (`fit`) have 41 fine root tops, 13 a bit off and 3 broken". An earlier passage says "The free-fit root has 11 fine, 17 a bit off and 29 broken." The plan's table in section 7.2 quotes only the 41. The two numbers presumably come from two different stages, the raw fit and the fit's root blended into live, but the plan does not say so, and a reader of the plan sees only the favourable one. A ceiling test only means something once a likeness reading exists to score it with, and its two numbers must be reconciled in the note.

### 3.7 The plan over-corrects on millimetres and then contradicts itself

The plan's words, section 4.9. "A two-way gap between our surface and KOTOR's, per part, is useful to see where shapes differ. It is never a score. Reasons: It is a millimetre average, which decision 49 rejects as a measure of likeness."

The evidence that David's objection was never to the unit. On 2026-11-18 at 21:58 David said "Like again i don't understand why we can't just do mean surface deviation or something". In the same message he said "and there's also the relationship between the features, no?". On 2026-11-18 at 19:55 he said "you keep giving me mm, i've never stopped to ask, what's good enough? 0.05 ? more ?". On 2026-11-18 at 19:57 he said "two identical KOTOR meshes come out 0.03 to 0.07 mm apart => explain that to me, doesn't make sense." On 2026-11-21 at 23:04 he asked for "the 'height' of the nostril, not in position but in actual size", which is a millimetre quantity.

So David's objection is to averages over the wrong region, never proven to read what he sees, with no pass mark and no wobble. It is not to distances as such. A landmark-aligned, per-part distance, proven and calibrated like any other reading, is a legitimate reading.

The contradiction. The plan bans gaps as scores in section 4.9 and then uses a gap after a shift as the "shape" reading in section 4.2. Both cannot stand.

What the plan should say instead. Distances are allowed as readings when they are proven and calibrated like any other reading. The word shape is reserved for structure. Decision 49's "an average distance between two surfaces does not prove that a nose reads as the same nose" is still true. It means a distance alone is not enough. It does not mean a distance is forbidden.

### 3.8 The plan's word for its central idea, overlap, is never defined

David's most used word for what he wants is overlap, with overlay as its picture. He used it on 2026-11-22 at 14:55, "the shape overlap of the nose to brow line as seen from the front. Do we have measuresr there yet & overlap ?". He used it on 2026-11-22 at 16:25, "I would also expect to see an overlap of the whole extremity of the brows down to the tip of the nose". He used it on 2026-11-22 at 21:48, "our also just plain does NOT have the same top overlap as kotor's" and "we're starting to reproduce a bit a good overlap of what's hidden of the eye by the eyelid as seen by the front". He used it on 2026-11-23 at 00:13, "are you calculation/area & shape overlap correctly on removed eyelids ?". He used it on 2026-11-23 at 10:42, "I think we're missing a shape overlap at an horizontal slice at the tip level". He used it on 2026-11-23 at 12:48, "slices, SHAPE overlap as opposed to just plain size area, curves".

The plan does not define overlap or overlay anywhere. Its word list in the preamble has David, KOTOR's heads, live, feature, zone, link, gate, reading and pass mark. Agents will keep reading "overlap" as "area of intersection after centring and scaling", which is what the eye opening note built, and David will keep meaning "lay the two shapes on top of each other and look whether they are the same shape". Section 6 of this review defines both.

## 4. What David means by "matching the shape"

David said on 2026-11-23 at 15:49 "it was very clear from the very begining what i meant by 'matching the shape' but the agents kept glossing over matching the 3D shapes." The plan should write down what he meant, in his words, so that no agent has to guess again. Here is what his messages say.

On 2026-11-17 at 10:26 he said "I've mentioned curves before, but i really feel like that's what missing to be able to copy a likeness. Not just a slider but a some amount of N point (and we can fix or bound the number of points per) curves for shape of mouth/lips/eyes/eyebrow/cheeks/jawline". Shape to him is a curve with a bounded number of control points.

On 2026-11-17 at 19:14 he said "her bottom eyelid clearly goes up towards the interior and the top eyelid starts at the interior and goes convex for a little bit while going upwards, whereas ours goes concave". Shape to him is which way a curve turns and where.

On 2026-11-18 at 14:51 he said "005 lower lips ends are convex where they look concave both in the picture and the outline". Same thing.

On 2026-11-19 at 20:31 he said "Imo what's important for 'is it powerful' is can it hold proportions and shapes. hence why i split into 'Can it make this nose' / 'can it make those eyes'". Shape and proportion are two different things to him, and both must hold.

On 2026-11-19 at 18:20 he said "to me the front outline of the opening of the eye sockets should match between ours and theirs, and that should be easy to test". Outlines from a view are part of shape.

On 2026-11-21 at 13:23 he agreed with the sentence "matching the shape means matching where the eyeball comes through the skin, and how the skin around it is shaped" with the words "that's exactly what i want". Shape includes the surface round the feature, not only its edge.

On 2026-11-21 at 08:43 he said "there's a concave cavity for the eyes now in male C4, in kotor models the curves are mostly convex and smooth." Shape to him includes the sign of curvature over an area.

On 2026-11-22 at 16:49 he said "I also think we're still missing the mark on the SHAPE of the mouth bastilla lower lip's end is concave, ours is convex." Same thing, in capitals.

On 2026-11-22 at 15:08 he said of Bastila's lips "the upper lip doesn't have the cute little arch in the middle" and "both lips don't go far enough wide, bastilla's tamper into a sexy thin curve than ours can't seem to reproduce." Shape includes a feature that is present or absent, and how a curve tapers.

On 2026-11-22 at 16:45 he said of the closed lid "it should basically draw a line from inner to outer corner, i say a line but it's a curve, the curve of the eyelid, but the points stand: that curve should go through both corners. Ours don't." Shape includes which landmarks a curve passes through.

On 2026-11-23 at 11:54 he said "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area, it's in SHAPE." Shape is the number of bends a profile has.

On 2026-11-23 at 14:21 he said "On dorak, it's not entirely 'too chunky' is that the end of his nostril as seen from the top go back up higher than the part in between the nostrils." Shape is the relative height of two named places along an edge.

Put together, matching the 3D shape means this. The two surfaces have the same ridges, valleys and inflections. Those features turn the same way, convex where KOTOR is convex and concave where KOTOR is concave. They come in the same order along the feature. They pass through the same landmarks. They sit at proportionally the same places. Size and position are separate questions that David decides per feature. Distance is a consequence of all of this and not the thing itself.

The plan's section 4 has pieces of this. It has outlines from views in 4.3, proportions in 4.4, and the missing-features reading deferred in 4.2. It does not have the sign of curvature over the zone, the correspondence of feature lines between the two surfaces, or the order of bends along a feature. It has no sentence that says what shape is.

## 5. What a measure of 3D shape should be

This section says what someone who matches 3D shapes for a living would use, how each reading would work in practice on our data, and what each costs.

### 5.1 Correspondence first

Every shape reading needs to know which point on our head corresponds to which point on KOTOR's head. The plan's landmark rule in section 3.1 is right for this. The nasion and the glabella are found on KOTOR's middle profile, and parts are bounded by them. The plan should go one step further and build a small set of landmarks per feature on both meshes, and then a frame per feature from those landmarks, so that every reading below is taken at corresponding places. For the nose that is the nasion, the glabella, the tip, the two wing bases, the two inner eye corners and the columella base. For the eye it is the two corners, the eye centre and the brow's inner end.

In practice this is a per-feature Rust or Python function that returns landmark positions from a mesh, with a sanity picture per head. The plan already asks for the sanity picture in section 3.1. The cost is one day per feature, most of which is already done for the nose.

### 5.2 Curvature maps and curvature sign

A curvature map is the mean or the principal curvature of the surface at each point of the zone. A sign map is the same map reduced to three values, convex, concave or saddle. Both are computed on the mesh directly from its triangles and normals, with no cuts.

How it would work. Take KOTOR's bare mesh with its smooth-shaded normals, and ours. Resample both over the zone onto the same grid in the feature's frame from 5.1. Compute mean curvature at each grid point, smoothed at the scale of the facets, about 2 mm. Compare the sign maps, which gives the share of the zone where KOTOR is convex and we are concave or the reverse. Compare the ridge and valley lines, which are the zero crossings of the derivative of curvature in the principal direction. The reading is then two numbers per part. The first is the length of ridge and valley lines KOTOR has within the part that have no line of ours within 2 mm. The second is the length of lines we have that KOTOR lacks within 2 mm. These are the two halves of the missing-features reading the plan deferred, computed on the surface and not on thirteen lines.

What it buys. It reads a dimple as a dimple, a crater as a crater, a crease as a line with a direction, and a facet corner as a point that smoothing removes. It is two-way by construction. It gives one picture per head that David can read, with KOTOR's lines in one colour and ours in another on the same relief. It does not care which direction a cut runs.

The cost. The curvature computation is standard mesh processing. It is about two days of Rust, using the mesh code the kit already has. Resampling onto a grid in the feature's frame reuses the depth-map code of `zone_relief.py`. The proof with the four checks is the same work as for any reading.

### 5.3 Normals under the game's light

The game never shows David geometry. It shows shaded normals. A rendered comparison of ours against KOTOR in viewer 2's "In game" light, from the feature's views, is the only reading that corresponds one to one with what David judges.

How it would work. Render both heads from each of the feature's views with the same camera, hair off, parts off as the feature sheet says. Read back the normal at each pixel of the zone, which the renderer has. Compute the angle between our normal and KOTOR's normal at each pixel after the two heads are aligned in the head's frame. The reading is the share of zone pixels whose normal angle exceeds a threshold, and the median angle. A shaded difference picture goes with it.

What it buys. A normal error is visible at conversation distance where a 0.3 mm position error is not. This reading is what David's eye does. It also settles the subdivision question of 3.4 for free, because the renderer already smooth-shades KOTOR's facets exactly as the game does.

The cost. Viewer 2 already has the headless shooter, `nose_slices/shoot.mjs`. Adding a normal readback is a small change to the page's render target. The comparison is pixel arithmetic. This is about one day.

### 5.4 Outlines and silhouettes from David's views

The plan's section 4.3 is right. Outlines are what a person sees first, and the eye curve that David called "really really good" on 2026-11-21 at 17:28 was built on an outline. Keep them. Add the views the plan lists in 3.5. Compare them as shapes, which means by the bends, their order and their landmarks, and not only by distance after alignment.

### 5.5 Proportions

The plan's section 4.4 is right. Keep it.

### 5.6 Fault readings

The plan's kinks, fold guard, standing plates and symmetry readings are right as fault readings. Keep them and call them what they are.

### 5.7 Cuts

Keep cuts as pictures, because David asked for them and reads them well. Keep cuts as the sampling for the proofs of wobble and spread. Stop calling them "the main way to read a 3D shape".

### 5.8 Why not feature points or a morphable model fit

A researcher in morphable models would fit a model to both heads and compare coefficients. That does not fit our case, because the goal is to make KOTOR's heads from our own sliders, not to describe them in someone else's basis. A character artist would match by eye from several views in the game's light, which is what David does and what 5.3 turns into a number. Scanning people compare meshes by signed distance maps and by normal maps, and they look at curvature maps to find shape faults. That is 5.2 and 5.3. So the readings above are the usual tools of the field, chosen for a case where the reference is a low-poly, smooth-shaded mesh and the judge is a person in a viewer.

## 6. Vocabulary

### 6.1 What is wrong with the plan's words

The plan's word list defines David, KOTOR's heads, live, feature, zone, link, gate, reading and pass mark. It does not define measure except as "a set of readings" in section 4. It does not define shape, proportion, place, outline, overlap, overlay, target, fit, free fit, ceiling, construction, solve, preset, stand-in, score, check, guard, wobble or spread. Several of these are used with more than one meaning.

Shape has three meanings. In section 4.2 it is a distance after a shift. In decision 49 it is "outlines from the front, the side and below, compared after position and size are removed". In David's words it is structure.

Place "is a proportion" in section 4.2. A place is a position in millimetres. A proportion is a ratio or a named length. The sentence will confuse every agent.

Fold has two meanings. In section 4.6 "The fold guard counts turned triangles." In decision 54 "A fold is a crease that anatomy places and that exists at any age: the nose-to-mouth fold, the mouth corner fold". The paint track and the shape track will talk past each other.

Kink, crease, dent, dip, bend and fold are all used in sections 4.2 and 4.6 without boundaries between them.

Target has two meanings. In section 3.2 "Broken target heads" are KOTOR heads. In section 7.2 "The targets are the shapes the sliders are fitted to, one per head", which are cleaned meshes made from free fits.

Score, check, guard, gate and pass mark overlap. Section 4.9 says a gap "is never a score" without saying what a score is.

Overlap and overlay are never defined, although they are David's main words.

### 6.2 The proposed vocabulary

This list is meant to replace the plan's preamble word list in full. Each word gets one meaning. Agents and David use the words the same way.

**David.** The user. He judges likeness and fun by eye, in viewer 2.

**KOTOR's heads.** The 57 human head meshes of KOTOR 1, KOTOR 2 and a few mods.

**Live.** What viewer 2 shows by default today.

**Feature.** One part of the head with its own sliders. The nose, the eye opening, the lids, the brow and the lips are features.

**Zone.** The patch of skin a feature's measure reads. Its boundary is set by landmarks.

**Landmark.** A named point found on KOTOR's own mesh by a written rule. The nasion, the glabella, the eye centre and the wing base are landmarks. A landmark is never a fixed distance in millimetres.

**Part.** A piece of a zone between landmarks. Each part is scored on its own.

**Frame.** The coordinate system of a feature, built from its landmarks, so that readings are taken at corresponding places on both heads.

**Reference.** KOTOR's side of a comparison. The feature sheet says which mesh is read, bare or bald, which triangles are kept, which texture is read, and whether the reading uses KOTOR's vertices, its paint or its smooth-shaded normals.

**View.** A camera placement David judges from, in viewer 2's "In game" light, with the hair off and the feature's hidden parts off.

**Alignment.** What is removed before two shapes are compared. It is a rigid move, a scale, both or neither. The feature sheet states it per feature and per reading.

**Reading.** One number per head from one written computation on a zone or a part.

**Place.** A reading of position in the head's frame, in millimetres.

**Proportion.** A reading that is a ratio or a named length between landmarks. The root's width at the eye line is a proportion.

**Shape.** The structure of a surface or a curve. It is the set of its ridges, valleys and inflections, which way each turns, the order they come in along the feature, and their relative places. A shape reading compares that structure between ours and KOTOR's. A distance after alignment is not a shape reading.

**Distance reading.** A mean nearest-point distance between two point sets, in millimetres, in a stated frame after a stated alignment. It is allowed as a check when proven. It is never called shape.

**Outline.** The silhouette of a feature from one view, as viewer 2 renders it.

**Cut.** The curve where a plane meets the skin. **Profile.** The front-most line of a cut at each height.

**Overlay.** A picture with ours and KOTOR's outlines, cuts or lines drawn on each other after alignment.

**Overlap.** The reading behind an overlay. It is the share of area or length that the two shapes have in common after alignment. Overlap is one reading among others and is not shape by itself.

**Feature line.** A ridge or a valley line on the surface, found from curvature. A feature line present on KOTOR and absent on ours is a **missing feature**. A feature line present on ours and absent on KOTOR is an **extra feature**.

**Kink.** A bend in our profile sharper than any bend of the same sign in KOTOR's profile nearby. It is a fault reading.

**Dip.** A soft, shallow hollow across a part.

**Turned triangle.** A triangle whose normal points the wrong way after a change. The count of turned triangles is a fault reading. The word fold is not used for it.

**Fold.** Kept with the meaning of decision 54. It is an anatomical crease in the paint, such as the nose-to-mouth fold.

**Fault reading.** A reading that detects broken skin. Kinks, turned triangles, plates that stand apart and left-right asymmetry are fault readings. A fault reading can only say clean or not clean.

**Likeness reading.** A reading that compares our shape or proportion with KOTOR's. Feature lines, curvature sign, normals under the light, outlines and proportions are likeness readings. A likeness reading can say same or different.

**Measure.** The named set of readings for one feature, with their reference, frame and alignment written in the feature sheet.

**Wobble.** How much a reading changes for the same shape. It is read as a head's left against its own right, as a cut moved by 0.5 mm, and as KOTOR's mesh against its own smooth-shaded render. **Spread.** How much a reading differs between two different KOTOR heads.

**Proof.** The four checks of decision 49 applied to one reading, per part, with wobble and spread written down.

**Calibration.** Matching readings to David's verdicts on all 57 heads. **Pass mark.** The value of a reading at which David's verdict changes. A pass mark is set only from a calibration and only outside the wobble.

**Guard.** A proven reading used only to refuse a change. The guards are no worse than before, no new turned triangles, no worse symmetry, eyes closed without stray eyeball, and the animations that move the zone.

**Gate.** The condition a link of the chain must pass before the next link starts.

**Fit.** Our mesh moved toward one KOTOR head by any means. **Free fit.** A fit with no sliders and only a bending penalty. **Ceiling.** What the free fit reaches, scored with the measure.

**Target.** The mesh the sliders are fitted to for one head. A KOTOR head is never called a target. It is called the KOTOR head or the reference.

**Construction.** The code that builds a part of the mesh from slider values.

**Solve.** Finding the slider values for one head against the measure and the guards. **Preset.** The saved slider values for one head. **Stand-in.** A head made only from a preset.

**Judge.** A fresh sub-agent that only looks at pictures. Judges are not used in diagnosis, by decision 70.

## 7. Calibration done properly

### 7.1 Two questions, two pages

The first question is whether anything is broken. It calibrates the fault readings. The page shows one head at a time, ours next to KOTOR, from the feature's views. The verdicts are broken, a bit off or fine, as today.

The second question is which of two versions of ours is closer to KOTOR's shape. It calibrates the likeness readings. The page shows KOTOR in the middle and two versions of ours on either side, with the sides swapped at random per head. The verdict is left, right or same. David asked for this form himself, on 2026-11-22 at 21:01, "Option A vs Option B for brow line, i need a comparison sheet kotor vs A vs B", and on 2026-11-23 at 00:14, "it's only via overlay you'll be able to convince me."

### 7.2 All 57 heads, with repeats

Both pages show all 57 heads, not a selection. About five heads appear twice under different letters, so that David's own repeatability is known. No reading is asked to agree with David more than David agrees with himself. Known broken reference heads stay on the page and are marked in the key, so that the analysis can leave them out.

### 7.3 What the agent does with the answers

For the fault page, the agent ranks fault readings by rank correlation with David, with the confidence interval reported. It sets pass marks only where at least about ten heads sit on each side, and only outside the wobble.

For the likeness page, the agent checks how often each likeness reading agrees with David's choice between the two versions. A reading that agrees on fewer than about 80% of the heads where David saw a difference is not a likeness reading yet. The agent lists the heads where David saw a difference and no reading did. Those are the measure's blind spots and are written in the note.

### 7.4 Repeat after big changes

The plan's rule to repeat after big changes is right. The repeat is the likeness page with the old version against the new version, which also answers the question "is the new version better" at the same time.

### 7.5 Cost

David rated 25 heads in three minutes on 2026-11-23. Both pages on 57 heads take him about a quarter of an hour per feature. The page generator the plan lists in 11.2 is the same work either way.

## 8. False, unsupported or overstated claims in the plan

This section lists sentences in the plan that I could not support from the sources, or that the sources contradict.

Section 4.2 says "David said these heads may be fine" about Bastila, Commoner A female and pfha02. In David's typed messages of 2026-11-23 I found his ratings at 15:39 and nothing after them about those heads. The coordinator has since confirmed that David did say "that might be fine tbf" of the three soft-dip heads, as a mid-turn message in the session that wrote the plan. So the claim is true. The plan should still cite the message with its time, because a reviewer who reads the transcripts cannot find it otherwise. And a "that might be fine" does not settle the matter. David rated those three heads "a bit off" on a blind page. The reading scored them near zero. Three misses on one page of 25 is a blind spot of the measure, and it should be written as such in the note, next to David's remark.

Section 7.1 says the ceiling test "showed that 'the mesh is not the limit'". As said in 3.6, the ceiling test was scored with a fault reading, so it showed that the free fit is not broken, and the nose rebuild note carries two conflicting free-fit results.

Section 1 says "The lid's outer wing failed four times across three conversations." The roadmap's "Now and next" item 1p says "Four conversations in a row have now failed at the outer corner". The counts of rounds and conversations differ slightly between the plan and the roadmap. This is minor but the plan should quote the roadmap's count.

Section 4.9 says a gap "is a millimetre average, which decision 49 rejects as a measure of likeness." Decision 49 says an average distance "does not prove that a nose reads as the same nose". That is not a rejection of distances as readings. It is a statement that a distance alone is not proof. The plan hardens the decision beyond its words.

Section 1 says "David does not call any feature 'really really good'." On 2026-11-21 at 17:28 David said of the eye curve "ok so some are really really good." The plan quotes this itself in section 1. So the sentence should say "David does not call any feature really really good on every head", which is what he said on 2026-11-23 at 15:48, "we still don't have one feature that i'd call 'really really good'".

Section 4.1 says "A cut keeps skin that folds over the skin below it, which a depth map seen from the front cannot see." This is true of a depth map from the front. It is not an argument for cuts over surface readings, because a curvature map on the mesh itself also sees skin that overhangs.

## 9. Smaller points, section by section

### Preamble

"A reading is one number a measure produces for one head, such as the kinks in the root's top." This is a good definition. Keep it.

### Section 1

The ten failures are well sourced and I found each of them in David's messages. Failure 4 cites three dates and I found all three quotes. Failure 10 cites "values don't mean much", which David said on 2026-11-22 at 20:44.

### Section 2

The order of the chain is right. The gate at link 3, "The four checks, with numbers written down", should add "for every reading, fault and likeness alike".

### Section 3.1

The landmark rule is right and well argued. The example of the depth score ranking old_a_m among the best until the zone was split is a strong one.

### Section 3.2

Bald references, the mask check, paint or geometry, parts switched off and each head's mirror line are right and well sourced. The subdivision choice is wrong as discussed in 3.4.

### Section 3.3

The rule that whatever is taken out of the shape is still scored as a proportion is right. The sentence "Size is a choice per feature, and David has already made it for two" is right and both quotes are real.

### Section 3.4

Right. David's closed-lid remarks of 2026-11-22 at 16:45 are quoted correctly.

### Section 3.5

Right. David's "OPENED from the top" correction of 2026-11-22 at 15:32 is quoted correctly.

### Section 4.2 on soft dips

"So soft dips stay unmeasured until David says they matter." David rated the three heads "a bit off" and then said "that might be fine tbf". The plan should carry both facts. A reading that sees the dip should still be built as a likeness reading, because a dip across the root is a shape feature whether or not it bothers David on those three heads. The curvature sign map of 5.2 reads it directly.

### Section 4.5

Right. David's asymmetry remark of 2026-11-22 at 22:43 is real.

### Section 4.6

Right as a fault reading. Rename fold to turned triangles.

### Section 4.7

Right. The pmhc04 example is in the guide.

### Section 4.8

Right. David's "kotor skin on our shape is moore than okay, so it's mostly our paint that i really dislike" is from 2026-11-22 at 22:01.

### Section 4.10

Right as a picture. The normal reading of 5.3 is the better version of this.

### Section 5

The additions are right. The per-part proof is a real improvement over whole-zone numbers. Add a fifth check for likeness readings, which is that the reading agrees with David's forced choices on at least about 80% of heads where he saw a difference.

### Section 6

The one-sentence rule is right. David said "i don't get wha you're asking me" on 2026-11-23 at 15:36 to the first page. The protocol should change as in section 7 of this review.

### Section 7.2

The stage table is a good idea. It should be scored with both families of readings.

### Section 7.3

Right. The brow shift of 3.86 mm on 20 heads is in the nose rebuild note.

### Section 8

Mostly outside my angle. One remark. Rule 10, "A missing reach means a missing slider", is David's own words from 2026-11-23 at 15:07, "imo that should just tell us we're missing sliders." But a missing reach can only be seen by a likeness reading. With only fault readings, the solver will never report a missing reach, because it will always find a smooth answer. This is one more reason the likeness family must exist before link 7.

### Section 10.1

"The calibrated measure says fine on all 57 heads" should become "Every fault reading says clean, and every likeness reading says same, on all 57 heads apart from the named broken reference heads."

### Section 11.1

The nose first is right. It should start with the likeness readings for the nose, not with the sliders.

### Section 11.2

The split between shared tools and feature-specific definitions is right. Add to the shared tools a curvature and feature-line reader on a landmark grid, and a normal readback from viewer 2's renderer.

## 10. Things found while reading that did not fit the short report

David has asked for the same measurement several times without it being built. On 2026-11-21 at 23:04 he asked for "outlines from top & bottom aswell i think, with the shape of the hole of the nostrils included". On 2026-11-22 at 16:45 he asked for "an outline of the eyelids as seen from below aswell." On 2026-11-22 at 16:45 he also asked that "at what camera angle relative to seeing the face from the front do we end up on that eyelid edge i think should be a measure." The lid work built the camera angle measure. The nose work has not built the nostril outline from below as a measure. The plan's section 3.5 lists "from below" as a default view, which is good, but a view is not a reading until a reading is written for it.

David named the mesh smoothness bar on 2026-11-19 at 15:15. "My starting heads look as smooth. When i edit my slider, they stay smooth. Editing my slider, i can mostly re-create every kotor faces." This became decision 43. The plan's fault family serves the first two sentences. Only a likeness family serves the third.

David asked on 2026-11-18 at 21:58 "and there's also the relationship between the features, no?" The plan's section 4.7 covers this. It is one of the few places where the plan reads a relation, and it should be kept.

David asked repeatedly for a single measure that explains what is wrong when he cannot describe it. On 2026-11-21 at 21:16 he said "do we have measurements for what's wrong with the pmhc04 ? i can't even describe it? ... 'ours look like a fucking alien'". A normal difference picture under the game's light, from 5.3, is the picture most likely to show him what his eye is reacting to.

On 2026-11-22 at 21:48 David gave a precise description of a construction problem and a measurement he wanted in one message. "we need to start matching the curve of the 'seeable' eye from the front as hidden by our eyelid to draw them better. Notice that bastilla's and comm_a_f are cup by the way. Then the outer corner is still mostly completely wrong, and i think just a top view, with the eyelid open, fitted on the eye, would probably show that." The word "cup" is a shape word. It is the kind of word a feature-line reading can turn into a number, and a distance reading cannot.

On 2026-11-20 at 17:49 David said of the brow rig "our goal is to have a procedural system so i don't understand why we're fitting on the HEADS rather than on our sliders/the output." The same question applies to measures. A measure that only works on a fit of one KOTOR head is not a measure of the system. The feature-line and normal readings work on any head made from any slider values, which is what a creator needs.

The nose rebuild note says the kink reading has a wobble of 0.00 against a spread of 0.21 in the root's top. A wobble of exactly zero on the left against the right of KOTOR's own heads is suspicious for a reading that depends on facet corners, and it may mean that the smoothing and the subdivision together remove every bend from KOTOR's own profiles, so that KOTOR against itself always reads zero. If so, check 1 is passed trivially and says nothing. The note should report the wobble before smoothing as well.

The brow slices note says "A 2 mm chord wobbled by up to 66 degrees under subdivision." That is a second piece of evidence that angle readings on KOTOR's geometry are at the mercy of its facets, and that the reference for shape must be the smooth-shaded normals the game draws.

The eye opening note's power test moved only the ten curve handles and brought pmhc04 from 24.7 mm² of mismatch to 13.9. David's reply on 2026-11-23 at 11:54 was "aren't we missing a couple curve? our curve has one control, kotor seems to have 3." So a 44% reduction of an area reading did not move David, because the number of bends was still wrong. This is the clearest single example in the transcripts of why an area or distance reading is not a shape reading.

## 11. Costs

The plan's ten links with a reviewed feature sheet per feature are heavy. They are justified by the loops they prevent. David said on 2026-11-23 at 12:48 "i keep having 10 loops on noses. I'd really want to just finish up." A chain that costs two days per feature and ends the loops is cheaper than ten loops.

The costly items that buy little are these. The subdivided-mesh proof tables cost a day per feature and read a surface the game never shows. Thirteen cuts in two directions per feature, each proved per part, cost a day per direction and grow with every feature. The selected 25-head rating page saves David four minutes and costs the calibration its validity.

The cheap items that are missing are these. A normal readback from viewer 2's own renderer is about a day and reuses `shoot.mjs`. A curvature and feature-line reader on a landmark grid is about two days of Rust and reuses the relief code. A forced-choice rating page is the same generator as today's page with two of our versions instead of one. Rating all 57 heads costs David about seven minutes per page.

## 12. A simpler system that would do better

One shared zone tool, fed a feature sheet, produces for all 57 heads the following.

First, close-ups of ours against KOTOR from the feature's views, in viewer 2's "In game" light, hair off, hidden parts off. These are what David judges and what the rating pages show.

Second, a normal difference picture and reading per view, from the same renders.

Third, a curvature sign map and feature lines on both heads in the feature's frame, with the missing and extra feature line lengths per part as the likeness readings.

Fourth, the feature's proportions between landmarks.

Fifth, the fault readings, which are kinks, turned triangles, standing plates and asymmetry.

Sixth, cut sheets as pictures, with the kinks drawn in red as today.

The likeness readings are calibrated on David's forced-choice page over all 57 heads. The fault readings are calibrated on his broken-or-not page. Then links 5 to 10 of the plan run as written, with every stage of the target pipeline scored by both families and every guard read on every head.

This is less machinery than thirteen cuts in two directions per feature proved part by part. It reads the surface David is looking at, in the light he looks at it in. It gives him one picture per head that shows where KOTOR has a line we lack and where we have a line KOTOR lacks, which is the picture he has been asking for under the name overlap since 2026-11-22.

## 13. Answers to the plan's section 13

Which rule conflicts with a roadmap decision, the guide or something David said. Section 4.9's ban on gaps as scores conflicts with David's own words of 2026-11-18 at 21:58. Section 4.2's "shape" conflicts with decision 49's meaning of shape and with every "SHAPE" David wrote. Section 4.6's use of "fold" for turned triangles conflicts with decision 54. Section 3.2's subdivision conflicts with section 4.3's "never subdivided".

Which failure of the last week it would not have prevented. It would not have prevented the eye opening power test being reported as a gain on 2026-11-23 at 00:19 while David saw a curve with one bend against KOTOR's three. No reading in the plan counts bends both ways. It would not have prevented a solver producing a smooth nose that is not pmha04's nose, because the only calibrated reading cannot see that.

Which rule is too costly for what it buys, and the cheaper version. The subdivided-mesh reference and its proof tables. The cheaper version is to read shape from KOTOR's smooth-shaded normals in the renderer. Thirteen cuts in two directions as the main reading. The cheaper version is curvature on the surface with cuts as pictures.

Whether the order of the chain is right and whether a gate is missing. The order is right. A gate is missing at link 3. It should say that a measure has at least one proven likeness reading and at least one proven fault reading before link 4 starts, and that a calibration at link 4 covers both.

Whether the shared tools are the right split. The split is right. Two shared tools are missing, the curvature and feature-line reader and the normal readback.

## 14. Summary for David

The plan fixes how the work is run, and that part is good. It does not yet fix what is measured. Its shape reading is a distance. Its calibrated reading is a break detector. Its central primitive, the cut, is read as thirteen separate lines instead of one surface. Its reference is a subdivided mesh the game never draws. Its calibration tested breakage on 25 selected heads and not likeness on 57.

If the plan adds a likeness family of readings built on the surface and on the game's own shaded normals, calibrates it with forced choices on all 57 heads, and reserves the word shape for structure, then the chain it describes would lead to good sliders. Without those changes it would lead to clean skin that is not KOTOR's.
