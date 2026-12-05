# The top of the face with version 4: eyes, brows and forehead

Written on 2026-11-24 in David's main session. This note is the roadmap for redoing the top of the face with version 4 of the measure
system (`docs/research/2026-11-24-head-measure-system-proposal-v4.md`). It plays the part that `kjk-jaw-v4-2026-11-24.md` plays for the
jaw. Nothing in it is decided until David says so. Its section "Questions for David" lists what he is asked first.

## The goal

The eyes and the brows are to reach their final version. David said on 2026-11-24 that the eyes and the brows are by far the most
important features of the face. The forehead comes with them because the three are as connected as the chin, the jaw and the throat. A
change to the brow moves the skin over the upper lid, and a change to the eye moves the skin under the brow.

The eyes are compared with their lid pieces removed. Only the opening in the skin is looked at. KOTOR's lid pieces, our lid piece, the
lash strip, the caruncle and the eye paint are all switched off until the opening is done. This is David's rule of 2026-11-21 (memory note
"eye-shape-first"). Every asset already cleaned up for the eyes is reused.

Like the jaw, the feature is redone from scratch. A fresh free fit gives the targets, and a new slider map gives new sliders. The 16 eye
sliders and the 8 brow and forehead sliders of viewer 2 are only a baseline, and all 24 are removed once the new set does their job.

Done means section 12.1 of version 4.

## Where the top of the face stands today

### The eyes

- **Construction.** The eye opening is a curve construction (`head_eye_curve`). A curve on the eyeball is drawn by 10 handles. The rim sits
  three rings of vertices out from the 28-vertex lid edge loop, and a biharmonic field moves the skin within 22 mm. `refine.rs` adds 930
  vertices along the lower lids. David called the curve "really really good" on 2026-11-21. It went live as decision 67.
- **Sliders.** There are 16, in `sliders/web/eyes/sliders_curve.json`. Five move the whole eye rigidly: Eye depth, Eye prominence, Eye
  height, Eye spacing and Eyeball size. Ten are the curve's handles: the place and height of each corner, the upper lid's height and peak
  place, the lower lid's depth and low point place, and the shape of each corner. The last, Upper lid fullness, is made of bumps, and
  decision 78 makes it stale. The old press from before the curve still runs first (`eye_curves.rs:1055`).
- **How the presets were made.** They were fitted to KOTOR's openings read from the geometry, in the head's frame. That geometry included
  where KOTOR's lid pieces meet the eyeball, so the fits mixed the lid with the skin.
- **What was learned after.** On 2026-11-23 the conversation on the branch `eye-opening` read the visible opening from KOTOR's paint, with
  the lid pieces and the caruncle removed. That reading passed three of the four checks of a measure. It was never checked against a broken
  list, and its branch is not merged.
- **What is still open on the eyes.** These faults are known.
  - KOTOR's sharp low-poly corners on pmha02, n_admoffh and pfha05 are out of reach of the curve's handles. pfha05's corners reach further
    than the handles go.
  - pmhc04's lower lid covers 2.2 mm of the iris, where KOTOR's covers 4.4 mm.
  - comm_a_f's opening is 1.99 mm from KOTOR's, and Bao-Dur's is nearly as far.
  - On men's heads our skin alone hides 0.45 of the upper iris, where KOTOR's hides 0.28.
  - KOTOR's women's eyeballs have a radius of 17.8 mm, where ours have 13.1 mm. This is why KOTOR's 21 degree lid turn closes their eyes
    and cannot close ours. It matters for the blink, which is out of scope here, but the opening must not make it worse.
  - The lid piece itself is broken, and David stopped its work on 2026-11-23. It is out of scope until the opening is done.

### The brows and the forehead

- **Sliders.** Viewer 2 has 8: Brow depth, Brow bulge, Brow sweep, Brow between the eyes, Forehead slope, Forehead roundness, Temple width
  and Brow edge sharpness. The first seven are Gaussian bumps from the slider kit (`brow.rs`), faded 10 mm before the eye's zone. Brow edge
  sharpness is drawn after the smoothing. None is a version 4 handle slider, and all were made before decision 78's symmetry fix.
- **Unmerged work.** The brow remake on the branch `nose-brow-front` (rounds 8 to 12) added a ninth slider, Brow height, and `EyeFollow`,
  which lets the skin over the upper lid follow Brow depth. It took the heads with a crease at the brow line from 5 to 0. It was never
  merged, and the branch is 155 commits behind `character-customisation`. The slices on the branch `brow-slices` found the crease 8.7 to
  10.8 mm above the eye's centre.
- **What David said.** He saw a crease at the brow line that KOTOR does not have, worst on pmba01 and pfhb04 (2026-11-23). He refused
  round 9 because Malak's brow went too high. He called the zone between the eyes' inner corners the worst on every face, and "completely
  fucked" on pmha04 and old_a_m. The nose rebuild has since repaired the root there. Judges found a diagonal crease above Jolee's brow and
  a groove on Bastila's lower forehead.
- **A trap that is already known.** KOTOR's brows are painted, not modelled. A reading that follows raised skin around the brow ends up on
  the rim of the eye's hollow. Round 3 of the nose-to-brow work fell into this.
- **The forehead.** pmhc04's forehead reaches only 21 degrees of slope, against 30 on its bald reference, because Forehead slope hits the
  end of its range. David said on 2026-11-19 that a little off on a random part of the forehead does not matter to anyone. The forehead
  gets few sliders.

### The border with the validated nose

The nose is validated (decision 80) and must not move. Its root sliders reach up into the brow. Root place moves skin up to 22.6 mm above
the eye line, and Root width moves skin up to 12.2 mm above it, by up to 6.9 mm. The nose's guards must still pass after every round of
the top of the face: the root-top kinks, the trough, the root's place and the brow shift. The nose rebuild also recorded that moving the
skin within about 6 mm below the brows left a band across the root.

## The plan, link by link

The links are version 4's (section 4). The eyes and the brows go first in every link. The forehead rides along with few parts.

### Step 0, before link 1

1. **Keep the cleaned assets safe.** Several of them lived only in scratch folders that a restart empties. They were copied on 2026-11-24
   to `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`. That folder holds KOTOR's lid rig per head (`lid_rig/`), the older
   geometric eye curves (`old_eye_curves/`), the bald references and hair parts (`bald/`) and the trough scripts (`trough/`).
2. **Merge the branch `eye-opening` into `character-customisation`.** It holds the paint-based opening measure, its tools and its
   results (24 files). Its tools point at port 8776 and at a scratch folder, and are pointed at durable paths when merged.
3. **Take what is worth taking from `nose-brow-front`.** That is the idea of `EyeFollow` and the `slider_zone` hook, as code to read. Its
   sliders are not taken, because the brow starts from scratch.

### Link 1, the feature sheet

- **Region.** From the lower lid down to the cheek's top, up to the hairline, and out to the temples. The middle border is the nose's
  root, which the nose owns below the nasion.
- **Parts.** The eye opening, with its two corners. The lower lid skin. The upper lid skin, from the opening to the crease under the brow.
  The brow, as a ridge with an inner, middle and outer piece. The glabella between the brows. The forehead. The temples.
- **Landmarks.** Each corner of the opening, read on the bare opening. The eyeball's centre. The brow's peak and its outer end. The
  glabella. The nasion, shared with the nose. The temple's edge. The hairline at the top.
- **Boundary owners.** The skin between the opening and the brow is where the eye and the brow collide. One feature must own it, and
  both of today's builds fought over it. My proposal is that the upper lid skin is an eye part, and that the brow ends at the crease.
- **References.** KOTOR's own meshes, with the lid pieces and the caruncle removed through `kotor_eye_tris.json`. The 21 haired heads use
  their bald references (decision 71).
- **Line-up rule.** Procrustes on the part's landmarks, without scaling.
- **States.** Open eyes only. The closed lid comes back with the lid piece.
- **Views.** Front, three quarters, profile and from above, in viewer 2's "In game" light with the hair off. The view from above is
  David's rule for the eyes since 2026-11-22.
- **Curve or field.** The eye opening stays a curve construction, because David describes it by its lines and praised the curve. The
  number of curve points is set by the count of real bends on KOTOR's bare openings, not kept at 10. The brow line is a candidate curve.
  The forehead, the temples and the lid skin are fields.

### Link 2, the reference check

Pictures of the top of the face on all 57 KOTOR heads, bare eyes, hair off, in the four views. Doubtful heads go to David with a picture.
These are known to be doubtful already: mod_jaesa (one eye unreadable), mod_tcs_bastila and mod_kenobi (no lid triangles listed, and David
allowed dropping them), mod_hp_pfha01 (its bald reference keeps a fringe over the brow), mod_narve_canderous, mod_exile_canon, n_daraalah
and pfha06.

### Link 3, the fault readings and the broken list

The broken list starts from what David has already said. For the brows, it holds pmba01 and pfhb04 (the crease at the brow line),
n_jedimalek (the crease reads 2.09 against KOTOR's 90th percentile of 0.86), pmha04 (a shadow between the brow and the upper lid), Jolee
(a diagonal crease) and Bastila (a groove on the lower forehead). For the eyes, it holds comm_a_f, Bao-Dur and pmhc04. David confirms or
corrects this list on the first page, on today's live heads.

Candidate fault readings are local shading and the trough (both proven at the root), kinks on the brow slices, and roughness against the
target. Each must flag every head on the list before any page goes to David.

### Link 4, the likeness readings

- **The bare opening.** The masks drawn from KOTOR's paint are the reference: 57 heads, both eyes, 0.05 mm per pixel, in
  `~/.claude/tools/likeness-fit-data/eye-opening/masks/`. The reading is the overlap of the two outlines after the line-up rule, and the
  real bends along them. Masks are seen only from the front, so the opening's depth and the skin around it are read on the meshes too.
- **The identity test** for the opening, the lid skin and the brow.
- **The brow's edge.** The jaw found that KOTOR's jaw is two flat planes meeting at an edge that ours rounds off. The same check is run on
  the brow ridge: how sharply the skin turns across the brow, on KOTOR and on ours.
- **The brow on slices front to back**, placed by each head's eyes, as on the branch `brow-slices`.

### Link 5, asking David

One page with the "This is broken" button first, then "Would you pass it?", per part. Likeness is asked as a choice between two KOTOR
heads.

### Link 6, the mesh ceiling

A free fit of our mesh to each KOTOR head over the whole region, built from `jaw_ceiling.rs` with the lid pieces removed from KOTOR's
side. No free fit of the eyes or the brow exists yet. Adding geometry at the eyes is allowed (David, 2026-11-20), and so is cutting the
skin when it is procedural and good on every head (2026-11-21). If our mesh cannot reach KOTOR's sharp corners, this link shows it.

### Link 7, the targets

The free fits, cleaned and made symmetric, scored in a stage table. The root's target stays live's, because the nose is validated there.

### Link 8, the construction ceiling of the eye curve

Every curve point solved freely against the bare openings. If the curve misses KOTOR's corners where the free fit reaches them, the curve
is rebuilt before any slider. This is where the number of curve points is decided.

### Link 9, the sliders

Coverage check first: KOTOR's descriptors over the 57 heads, with their spread against noise, and a slider map with a hold list per row.
Then named handles fitted with the nose's and the jaw's method (`design_local.py`, `jaw_v4/jaw_local.py`): fades at least 2.5 times the
largest movement, the shared shift as a fixed base, whole-feature sliders that move the eye relative to the face under it, and the
opening kept out of the supports of sliders that would close it. Every old eye and brow slider goes once the new ones do its job.

### Links 10 and 11

Ends from the neutral head, pairs, symmetry, the variety sheet, and David's play and verdict.

## Out of scope until the opening is done

The lid piece, the blink, the lash strip, the caruncle and the eye paint. The lid piece's outer wing and the women's turn wait for it. The
eyeball's size is in scope only as far as the opening needs it.

## Questions for David

1. Does the region and its parts suit you, and in particular, does the upper lid skin belong to the eye, with the brow ending at the crease?
2. Is the target for the opening the bare opening read from KOTOR's paint, from the front, together with the free fit for its depth? This
   leaves decision 77 (the opening seen from the front with the lid is KOTOR's) to the lid piece's work later.
3. Do the 16 eye sliders and the 8 brow sliders all go, as the jaw's did?
4. Does the work run in your main session with rounds in fresh conversations, as the jaw did?

### David's answers, 2026-11-24

1. The upper lid skin belongs to the eye, and the brow ends at the crease, for now. David cannot judge this before he plays with the
   sliders, and every part's sliders are built at once anyway.
2. Yes. The lid piece is excluded for now, and the target is the bare opening.
3. Yes. All 24 old sliders are only a reference, and the feature starts from scratch.
4. The work runs in David's main session. Whenever the session's context passes 600,000 tokens, it brings this note up to date as a
   handoff and warns David. David starts the new conversation himself.

## Step 0, done on 2026-11-24

- The at-risk scratch assets were copied to `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`.
- The branch `eye-opening` was merged into `character-customisation` (merge commit f635382e). Its tools are in
  `crates/character_customisation/tools/eye_opening/`, and its readings of the bare openings are in `results/o1.json` and `o1h.json`.

## Link 1, the landmarks on KOTOR's heads (first session)

The tools are in `crates/character_customisation/tools/python/top_v4/`. `lm.py <scratch>` writes `lm.json` for the 57 heads, and
`draw.py <scratch> <out.png> heads...` draws them in clay with the eyeballs. Both reuse the jaw's `common.py`. They read KOTOR's meshes
from `~/.claude/tools/likeness-fit-data/jaw_v4_scratch/` (`k0` for KOTOR's own triangles, `k2all` for the twice-smoothed skin), linked
into the scratch folder. The outputs of this session, with all the sheets, are copied to `top_face_v4_inputs/link1/`.

### The opening

KOTOR's skin has no hole at the eye. It folds into a pocket behind the eyeball, and the eyeball and the lid pieces are separate meshes.
So the opening cannot be read as a hole in the skin. It is read the way the paint masks read it: the place, seen from the front, where
the eyeball's own triangles lie ahead of the skin. The rim is that place's outline, lifted onto the skin's depth, as 72 points.

A full sphere was tried first, and it made the opening 3 mm too long at the outer corner. KOTOR's eyeballs are only a front cap of 28
triangles, so a sphere claims eyeball where there is none.

Checked against the paint masks on 56 heads, both eyes: the inner corner differs by a median of 0.36 mm, the outer corner by 0.70 mm, the
top by 0.39 mm and the bottom by 0.30 mm. Our rim is slightly larger than the masks' on every side, by about half a millimetre. The likely
reason is that the masks count only the eyeball's texture island, while the outer ring of the eyeball's front may be painted as skin.
The masks stay the reference for the opening's shape seen from the front. The rim gives its depth.

Two reference faults were found and handled:
- pfhc02's left eyeball is misshapen. Its vertices lie 0.65 to 1.67 radii from its fitted centre. Its right eyeball, mirrored on the
  head's middle, is used in its place. The paint mask of that eye is wrong for the same reason.
- mod_kenobi's eyeballs hold a vertex near their centres. The triangles that do not lie on the sphere are dropped.

The opening's landmarks are the inner and outer corners (the rim's points nearest and furthest from the middle), the rim's highest point
and its lowest point. No corner differs by more than 3 mm between the head's two sides.

### The crease, the brow, the glabella and the temple

Each is read on vertical columns (slices front to back) at 20%, 50% and 80% of the way from the inner corner to the outer corner, from the
bends of the skin's profile. The pick is made once per column for both sides, from the two sides' bends added together. A pick on one
faceted column alone differed by up to 28 mm between the two sides on 117 landmarks of the 57 heads. With the shared pick, none differs.

Four rules were tried for the brow, and each traded one group of heads for another.
1. The front-most point within 35 mm of the rim. It climbed onto foreheads that lean forward (pmha04, pmba01).
2. The first bulge going up, then the most convex point. Both still wandered onto forehead facets on soft brows (comm_b_f, comm_b_m,
   mod_exile_canon).
3. The crease first, as the most concave point above the rim, and then the brow above it. It worked on most heads. It failed on heads
   whose brow ridge sits right over the eye (pmha01, n_dodonnah, pfha05, mod_narve_canderous, n_daraalah), where the crease caught the
   groove above the ridge.
4. The brow first. Taken as the strongest roll-over, it landed on the lip of the opening on Bastila. Taken as the most forward roll-over,
   which is the rule in the code now, it fixes Bastila but brings back the forward-leaning foreheads (pmha01, pfha05, pmha05, and the
   outer brow of pmha04 and sith_app).

The cause is that KOTOR paints its brows. On many heads the mesh has two plausible roll-overs above the eye: the lip of the opening and the
brow ridge, or the brow ridge and a lean of the forehead. Only the paint says which one the player sees as the brow. The proposal is to
read the painted brow from KOTOR's textures, the way the eye-opening masks read the opening, and to take as the brow the roll-over nearest
the painted brow. This is put to David.

The glabella is the roll-over of the middle line above the nasion, searched up to 8 mm above the inner brow's height. Without that limit it
climbed onto the forehead on n_jedimalek, mod_meetra, n_hussef and old_w_m. The nasion is the deepest point of the middle line between 12
mm below and 20 mm above the eye line. The temple's edge is where the level slice through the middle brow turns more than 50 degrees to the
side.

### Doubtful heads

- mod_hp_pfha01. A band of hair lies over its brow. It needs its bald reference.
- pfhc02. Its left eyeball is misshapen, as above.
- mod_jaesa, mod_tcs_bastila and mod_kenobi were doubtful for the eyes before. Their rims are read, and they look right on the sheets.

### David's answer on the painted brow, 2026-11-24

Yes. KOTOR's painted brows are read from KOTOR's textures only to place the brow landmark on KOTOR's meshes. Painting our own brows is out
of scope for this feature and belongs to the paint pass (roadmap part C).

### The painted brow (`brow_paint.py`)

Each head is drawn from the front, unlit, with its own texture, at 0.2 mm per pixel. The tool uses KOTOR's triangles and UVs from viewer
2's data (`crates/character_customisation/tools/viewer-data/`), without the eyeballs and the lid pieces. A pixel where a textured surface
lies more than 1 mm in front of KOTOR's bare skin (`k0`) is hair or cloth and is not read.

On each column, the painted brow is the highest band whose colour differs from the forehead's skin by at least 25% of the skin's
brightness, from 3 to 30 mm above the rim's top. The rules behind it:
- It is the highest band, because the eye's makeup, the lash line and the painted lid shadows all lie below the brow. On Bastila the
  makeup is darker than the brow.
- It is a colour difference, not only darkness, because some brows are painted lighter than the skin.
- The band ends where the colour comes back toward the skin by 0.03. Without that, Bastila's brow ran on into her eye shadow.
- A band that starts at the window's top edge is a painted hairline and is skipped, as on n_dodonnah.

The painted brow is read on 318 of the 342 columns. Most of the unread columns are under hair: mod_hp_pfha01, the right sides of pfha05,
pmha06, mod_hp_pfhb02 and mod_kenobi, and the left side of mod_jaesa.

`lm.py` then takes as the brow the clear convex roll-over of the mesh nearest the painted brow's height, within 6 mm. That height is the
median of the two sides. When the two sides differ by more than 3 mm, it is the side nearer the head's other readings. A column with no
painted brow keeps the "most forward roll-over" rule. The crease is the most concave point between the rim and 2 mm under the brow.

Checked by eye on the texture sheets `ps_1.png` to `ps_5.png`, the brow lands on the painted brow on most heads, Bastila, Carth, Kreia,
pfha02, pfhb04, pfhc02 and pmba01 among them. These misses are known:
- The Handmaiden's white brows fall just under the 25% threshold. Her readings sit on her eye shadow.
- comm_b_f's inner columns read the eye shadow, because the inner end of her brow is faint.
- pmba01 has one reading on a forehead wrinkle, and comm_b_m's thick brow pulls a few points toward the lid.
- On Malak the brow sits on his forehead, above the ridge over the eye. His painted brows are faint.

The sheets are in `top_face_v4_inputs/link1/`: `ps_*.png` (texture, front), `all_*.png` (clay, front and profile), `six_a.png` and
`six_b.png` (the six heads in four views), and `paint_front/` (each head's unlit front picture).

### David's look at the clay sheets, 2026-11-24

David does not judge the texture sheets, because the texture's layout distorts angles. They were deleted from `link1/`. The clay sheets
look good to him. He asked for three changes, which are made:
1. **The rim in profile.** It looked cut short. That was the drawing only: every head has all 72 rim points, but in profile the eyeball
   and the smoothed skin the clay is drawn with lie in front of most of them. The hidden points are now drawn pale blue.
2. **The slope from the inner corner to the nose, seen from the side.** `inner_to_nose_<side>` is the level slice through the inner
   corner, from the corner to the head's middle, every 0.5 mm. `inner_slope_<side>` is the angle of the straight line from the corner to
   the middle line's point on that slice, positive when the nose stands in front of the corner. It reads on both sides of all 57 heads, at
   a median of 49 degrees (5th to 95th percentile 34 to 54 degrees). It is drawn as a green dotted line.
3. **One more brow point, halfway between the inner corner and the head's middle.** `brow_front_root_<side>` is on the brow line, searched
   within 6 mm of the inner column's brow height, with no crease. Searched from the rim, it first found the roll-over of the nose's root,
   because no eye lies under that column. It is read on all 57 heads.

## Link 2, the reference check

`refcheck.py <scratch>` measures each KOTOR head over the top of the face, and `draw.py` with `TOP_PLAIN=1` draws KOTOR's own head with
only the rim, from the front, three quarters, the profile and above. The sheets of all 57 heads are `top_face_v4_inputs/link2/ref_1.png`
to `ref_6.png`. The doubtful heads are drawn larger in `doubt_a.png` and `doubt_b.png`. The numbers are in `refcheck.json`.

The measures:
- The share of the front view covered by hair or cloth, over the brow band (from the rim's top to 30 mm above it) and over the forehead
  (30 to 52 mm above it).
- The share of each eyeball's triangles that lie on its sphere.
- The open edges of KOTOR's skin inside the region.
- The largest gap between the rim and the paint mask.
- How many of the 8 columns read a painted brow.

All 57 heads were looked at in the four views. 41 heads are clean over the whole top of the face. These are not:

| Head | What is wrong | Proposal |
|---|---|---|
| mod_hp_pfha01 | A band of hair lies in the skin mesh across the brow and the forehead (hair over 43% of the brow band and 97% of the forehead, 27 open edges) | Leave out the brow and the forehead. Keep the eyes |
| mod_kenobi | A hair piece in the skin mesh forms a plate over the forehead that ends in an edge at the brow. Its eyeballs carry a vertex near their centres | Leave out the brow and the forehead. Keep the eyes, with the stray triangles dropped |
| mod_tcs_bastila | Lash cards are built into the skin mesh around both eyes, and the skin has 1,018 open edges. Its lid pieces are not listed apart | Leave out the eyes. Keep the brow and the forehead |
| mod_exile_canon | Lash cards are built into the skin around both eyes, as on mod_tcs_bastila, but smaller. A strand of hair stands off the side in profile | Keep, and watch the eyes. The rim is within 0.9 mm of the paint mask |
| pfhc02 | The left eyeball is misshapen, and a shard of it crosses the left eye in three quarters and in profile | Keep, with the right eyeball mirrored in its place, as link 1 does |
| pfha06, pmha06, mod_kyle_katarn | Plates of hair at the top of the forehead and the temples (forehead covered 59%, 72% and 53%) | Leave out the forehead. Keep the eyes and the brow |
| mod_hp_pfhb02, mod_jaesa, n_dodonnah | Hair covers the forehead in the textured view (79%, 90% and 100%), but their bare skin is clean in clay | Keep. The forehead is read on the bare skin, which is what link 1 uses |

mod_keanu (53 open edges), mod_layne (10), pfha05 (10) and pfha06 (7) have open edges in the region, and their clay pictures show no hole or
flap. They are kept.

David accepted every proposal of this table on 2026-11-24. The parts left out are in `LEFT_OUT` in `top_v4/lm.py`.

## Link 3, the first page for David

Our live heads and KOTOR's are shot in viewer 2 on port 8765 with `?eyes=shape&hair=none`, which switches off the lid pieces, the
caruncle and the eye paint. `top_v4/mkjobs.py` writes the jobs for `jaw_v4/shootn.mjs`, with four views (front, three quarters, profile and
from 40 degrees above) centred 80 mm above the mouth at a distance of 0.27. `top_v4/page.py` builds the page from the jaw's template.

The page has 22 cards. Ten are the heads David or the judges named before: pmba01, pfhb04, n_jedimalek, pmha04, p_joleeh, p_bastilah,
comm_a_f, p_baodurh, pmhc04 and old_a_m. Twelve are drawn at random from the rest, leaving out the heads whose parts link 2 left out. Each
card asks "This is broken" first, then "Would you pass it?" for the eyes, the brows and the forehead. The page is
https://claude.ai/artifact/MYbwysdrNYHqvFWNx73XNC, and its key and shots are in `top_face_v4_inputs/link3/`.

Before the page went out, all 22 heads were looked at from the front, three quarters and above. No head showed a tear, a flap or a shard.
The difference seen most is that our openings read rounder and more open than KOTOR's narrow ones (pmba01, n_jedimalek, sith_app).

### David's answers on the first page, 2026-11-24

David said he cannot say that a head fits from stills alone. He marked only the heads where he sees a fault in the skin, or one that is
plainly wrong. "Left" and "right" are as seen on the picture. The broken list for the top of the face is:

| Head | Card | Verdict | David's words |
|---|---|---|---|
| pmha01 | D | Broken | "left eye has a kink right above it and right eye has a big bulge" |
| pmha05 | J | Broken | "eye on the right has a big bulge on the brow, left has a small bump" |
| old_a_m | O | Broken | "eye on the right has a bulge on the brow" |
| pmha04 | Q | Brows fail | "the brows look way too harsh" |
| n_jedimalek | R | Brows fail | the same as pmha04 |

The other 17 heads have no mark. That is not a pass, only the absence of a plain fault. Link 3's fault readings must flag the three broken
heads, at the place David names, before any other page. The two harsh brows are a likeness fault of the brow's edge and go to link 4.

### Link 3, the first fault reading: local shading (`top_v4/local.py`)

All 57 heads were shot again with normal and position pictures (`shots57`, about 70 seconds on 6 workers). The reading takes each normal
picture minus its own blur, ours against KOTOR's, per part (brow, between the brows, forehead, around the eye) and per side of the picture,
from the front, three quarters and above. The forehead band reads empty, because the pictures are framed on the eyes. It needs its own
framing.

Round 1, two-sided as at the nose's root (|ours minus KOTOR's|). It fails. The three broken heads rank between 5th and 53rd. The top is held
by heads where KOTOR has relief that ours lacks: hair cards built into KOTOR's skin (pfhc02, Carth, Bastila) and its sharp facets.

Round 2, one-sided (only where our local relief is stronger than KOTOR's). The best setting is the 90th percentile over the brows, from
above, with a 1.5 mm blur. It ranks pmha05 7th, old_a_m 14th and pmha01 16th of 57. The heads above them, pmha02, pfha05, n_daraalah,
n_mastkavarh, Terena Adare and comm_a_m, show the same lumpy, wrinkled brow skin on ours in the pictures, where KOTOR's is smooth. So the
fault may be on many more heads than the page showed, and it most likely comes from the legacy brow and eye sliders.

The reading is not proven. Its scores are small (a 90th percentile of about 0.3 degrees), so its spread between heads may not stand above
its wobble, which is not measured yet. The ranked heads are drawn in `top_face_v4_inputs/link3/brow_bumps_1.png` and `brow_bumps_2.png`, and
listed in `brow_bumps_rank.json`.

The next candidate is a reading on the meshes rather than the pictures: our live head dumped from viewer 2 (`jaw_v4/dumpmesh.mjs`) and
KOTOR's smoothed skin (`k2all`), with the bend between neighbouring triangles compared over the brow band, as the jaw's roughness reading
does.

### David's look at the top 20 of the picture reading, 2026-11-24

- pfha05 is broken: "does have the two bumps on the two eyes". It joins the broken list, which is now pmha01, pmha05, old_a_m and pfha05.
- pmha01 also "has a crease at the top of the nose". That is the nose's root, which David owns. It is noted here and not chased.
- n_daraalah "looks far off but not broken", with raised brows. That is a likeness miss for link 4.
- n_terenaadareh "looks meh but not broken".
- The others were not called broken, pmha02 among them, which the reading ranks first.

So the picture reading fails: three of its top five (pmha02, n_daraalah, n_terenaadareh) are not broken. The work moves to a reading on the
meshes.

### Link 3, round 3: bumps on the meshes (`top_v4/bumps.py`)

Our live heads were dumped from viewer 2 (`jaw_v4/dumpmesh.mjs`, 20 seconds for 57 heads). For each vertex of the brow band, a quadric is
fitted to the skin 3 to 6 mm around it, and the vertex's height over that quadric is its bump. The same runs on KOTOR's twice-smoothed skin.

It fails as well. On the best setting (the share of vertices more than 0.3 mm off, ours minus KOTOR's), the broken heads rank 2nd (pfha05),
11th (pmha05), 24th (old_a_m) and 44th (pmha01), and pmha02, which is not broken, ranks first on most settings. The likely cause is that the
band holds real features within 6 mm of each other (the rim of the eye socket, the crease and the brow), which a quadric cannot follow, so
its misfit reads strong shapes as well as bumps.

Three rounds have run since David's last look, one over the loop limit of section 4. The work stops here for David.

The proposal put to David: prove the fault reading on the new builds rather than on today's heads. Every new head will have its own target
(links 6 and 7), and the jaw's "roughness against the target" (v4 section 5.1) compares each edge's bend with the target's, which needs no
guess of what a smooth brow is. Today's broken heads stay on the broken list, and the new reading must flag them when it is run on today's
builds against the new targets.

### David's choice, 2026-11-24 at night

David agreed to move on. The bump reading is proven later, on the new builds, with the jaw's roughness against each head's own target.
The broken list stays: the new reading must flag pmha01, pmha05, old_a_m and pfha05 on today's builds before it counts as proven.

## Link 4, the likeness readings (first session, 2026-11-25)

### Our side

Our heads are the link 3 dumps of viewer 2 (`top_face_v4_inputs/link3/ours/`). `lm.py` and `draw.py` run on them with `JAW_OURS` set.
The dumps hold our lid pieces, and the loader leaves them out. It keeps only our skin and our eyeballs, so the opening is the bare one.
Viewer 2 builds both eyeballs as one mesh of 1,680 vertices. `our_balls` in `lm.py` splits it at the head's middle and fits a sphere to
each half. Our rim is read by the same rule as KOTOR's, and it lands on the opening on every head drawn.

### The crease, fixed on both sides

The crease of link 1 was wrong on KOTOR's heads too, on about half of them. It lay inside the eye socket, behind the eyeball, from 10 to
36 mm behind the front skin. The clay sheets hid it, because the eyeball covers those points. There were three causes.
1. Near the opening, the slice runs on into the skin inside the socket. KOTOR's skin folds into its pocket, and ours has a hole.
2. The column keeps the front-most point within 0.4 mm of each height. Where our triangles above the lid are taller than that, a point
   inside the socket won instead.
3. The bend profile resampled the slice with a straight line across the opening, from the lower lid to the upper lid.

The crease is now read on a separate column, cut at the socket and filled in every 0.1 mm, with gaps across the opening left empty. Its
search starts 1.5 mm above the opening's top, because from 1 mm below it caught the lid's own edge rolling into the opening (pmha04).
Every other landmark of link 1 is read exactly as before. This was checked on all 57 heads: no brow, glabella, temple or rim point moved.
The crease is found on 47 to 53 of KOTOR's 57 heads per column. A head with no crease has a brow ridge right over the lid.

### The readings (`top_v4/read.py`)

Noise is a KOTOR head's left side against its right. Spread is the median gap between two KOTOR heads. Gap is the median gap between ours
and KOTOR's. "Ours higher" is the share of heads where our value is above KOTOR's.

| Part | Reading | Noise | Spread | Gap | Ours higher | KOTOR median | Our median |
|---|---|---|---|---|---|---|---|
| Opening | outline gap after the line-up rule (mm) | 0.14 | 1.39 | 0.50 | | | |
| Opening | width (mm) | 0.34 | 2.78 | 1.39 | 14% | 24.9 | 23.1 |
| Opening | height (mm) | 0.09 | 2.36 | 0.52 | 46% | 9.0 | 9.0 |
| Opening | inner corner's distance from the middle (mm) | 0.42 | 1.55 | 1.25 | 95% | 18.7 | 20.1 |
| Opening | tilt from the inner to the outer corner (degrees) | 0.12 | 3.64 | 1.03 | 62% | 2.7 | 2.8 |
| Opening | inner corner set back behind the top (mm) | 0.67 | 2.99 | 1.40 | 57% | 4.0 | 3.8 |
| Opening | outer corner set back behind the top (mm) | 0.69 | 2.55 | 1.55 | 41% | 11.9 | 11.0 |
| Opening | slope from the inner corner to the nose (degrees) | 1.51 | 5.60 | 1.59 | 34% | 48.7 | 47.4 |
| Brow | brow in front of the lid's top, middle column (mm) | 0.56 | 3.11 | 2.88 | 16% | 8.7 | 5.8 |
| Brow | crease height above the opening, middle column (mm) | 0.41 | 2.62 | 1.36 | 41% | 7.5 | 6.8 |

The opening passes the identity test. A KOTOR side's own other side is its nearest match on 88 of 112 sides. Our outline ranks its own
KOTOR head at a median of 2nd of 57. What the readings say about our openings today: they are 1.8 mm narrower than KOTOR's on 86% of the
heads, with the same height, so they read rounder, as the link 3 pictures showed. Their inner corners sit 1.5 mm further from the nose on
95% of the heads. Our brows stand 2 to 3 mm less in front of the lid on more than 80% of the heads.

The brow's height on our side is not trusted yet. The table's brow heights used KOTOR's painted brow to place our brow, which pulls ours
toward KOTOR's (and copies it when no ridge lies within 6 mm). Without the paint, the strongest roll-over of our skin lands on the lip
of the opening, or on the rim of the eye's hollow when searched from 4 mm up (pmha04, n_daraalah, Bastila). This is the trap of round 3
of the nose-to-brow work. The code now holds the 4 mm rule on our side, unproven.

The brow's edge turn was dropped. Read over 8 mm each side, it fell into the socket. Read on the front skin only, it barely follows
KOTOR's variety (correlation 0.21), and it says our pmha04's brow turns less than KOTOR's (17 against 47 degrees), while David called it
"way too harsh". The pictures show what harsh is: on our pmha04 and Jedi Malek the inner ends of the brows come down and in toward the
nose, like a frown, with knots between the brows on pmha04. KOTOR's brows on both heads are a level ridge.

The forehead's readings (the temple's half-width, the forehead's slope and bulge, the glabella) fail the identity test (own side nearest
on 8 of 104). The forehead gets few sliders, as David said.

### The proposal put to David

Stop picking a brow landmark on our heads. Read our skin at KOTOR's own brow and crease heights instead, on the same columns placed by
the eyes: the depth of our skin against KOTOR's at each height from the opening's top to 25 mm above it. This compares the same place on
both heads, needs no guess of where our brow is, and reads a brow that comes down at its inner end as skin standing forward too low on
the inner column. It is the "brow on slices front to back" of the plan.

### David's choice on our brow, 2026-11-25

David pointed out that our heads do have painted brows. Our own paint draws each brow along three fixed vertices of our mesh, chosen so
that on KOTOR's heads they run along the lower edge of the painted brow, moved by the brow paint's sliders (`head_paint/src/brows.rs`).
Viewer 2 can also show KOTOR's texture baked onto our head, which is decided on the old wrap and never ships (`kotor_bake.rs`).

Placing our brow by our own paint would bring "where to paint our own brows" into this feature, and David was cautious about KOTOR's
texture moved onto our head. So no brow point is picked on our head. Our skin is read on the slices at the same heights as KOTOR's. The
paint pass (roadmap part C) can later take the place of our ridge from these slices. David said he would not fight bringing the brow
paint in scope, and it stays out.

### The slices front to back (`top_v4/prof.py`)

Each of the inner, middle and outer columns over the eye gives a profile: the skin's depth in front of the top of the upper lid, at every
height from 1.5 to 25 mm above the opening's top, every 0.5 mm. KOTOR's and ours are read at the same heights above each head's own
opening.

| Slice | Noise (mm) | Spread (mm) | Gap (mm) | Own other side nearest | Our own head's median rank |
|---|---|---|---|---|---|
| Inner | 0.64 | 3.45 | 2.70 | 58 of 110 | 13 of 55 |
| Middle | 0.52 | 3.27 | 2.69 | 73 of 110 | 17 of 55 |
| Outer | 0.59 | 3.28 | 2.57 | 66 of 110 | 22 of 55 |

The whole profile tells heads apart poorly, because each head's lid top moves it. Our skin stands 2.3 to 2.8 mm less far forward than
KOTOR's at the median, at KOTOR's brow height and below it.

The profiles of pmha04 and Jedi Malek show a shape the two heads share. KOTOR's skin rolls forward smoothly from the lid to the brow. Ours
stays back and then steps forward like a ledge. On Jedi Malek the step is almost flat. The candidate reading is the steepest step: the
largest forward rise of the skin over 2 mm of height, ours minus KOTOR's. On the inner slice it ranks Jedi Malek 1st of 55, then pfhc02,
n_dorakh, comm_w_f, old_b_m, old_w_m and pmba01. pmha04 ranks only 27th. Its harshness is likely the frown and the knots between the
brows, where none of the three slices passes. The sheet of these heads is `top_face_v4_inputs/link4/steep_sheet.jpg`. It goes to David.

### David on the step, and the fold reading (`top_v4/fold.py`), 2026-11-25

David looked at the sheet of the steepest steps: "our brows look like they fold on themselves rather than just curve into the eyes". So
the fault is a fold, which belongs to link 3, not a likeness gap. A front-most profile cannot see a fold, because the fold's underside
hides behind its front.

The reading follows each column's slice along the skin itself, from the top of the opening up to 25 mm above it, and reads how steeply
the skin climbs over 2 mm of skin, from +90 degrees (straight up) to -90 (straight down). Skin that curves into the eye keeps climbing. A
ledge runs level, and a fold goes down. The reading is the lowest climb on the walk, above 1.5 mm over the opening's top, where KOTOR's
lid edge runs level. Three faults of the walk were fixed on the way:
- The slice breaks at the opening, and on our heads the lower lid's piece also touches the opening's top. Each piece is walked both ways,
  and the walk kept is the one that stands highest 8 mm along the skin.
- Our skin at the hole goes on into a lining of the socket behind the eyeball, which first rises in front and then goes back. A walk that
  goes more than 5 mm behind the opening's top is that lining and is not taken.
- Read over 1 mm of skin, the climb caught small zigzags of KOTOR's lid edge, so it is read over 2 mm.

KOTOR's lowest climb has a median of 19 degrees per head, and ours 29. KOTOR's skin goes level or down on three heads: mod_meetra (-35),
n_admoffh (-10) and Jedi Malek (-5). These two first are doubtful and not looked at yet. The fold score of a head is the largest amount by
which our lowest climb falls below KOTOR's on the same column. Ranked by it, the first heads are n_dorakh (-56), old_b_m (-45),
mod_tcs_bastila (-40, whose eyes are left out), pfhc02 (-32), Jedi Malek (-32), pmha01 (-29), pmha06, pmhc03, pfha05 and mod_jaesa. Of
link 3's broken list, pmha01 ranks 6th, pfha05 9th, old_a_m 16th and pmha05 25th. Their fault was bumps, which may be a different one.

David found that sheet hard to read and did not know what to look at. It was replaced by a page with one question per card,
https://claude.ai/artifact/LkTiBgAZEmbz22Zpfdy9K2 (`top_v4/fold_page.py`). Each card shows KOTOR's head and ours from three quarters and in
profile, and a side cut through the brow on the slice where the reading finds the largest fold, with the lowest point circled. It asks
"Does our brow fold?" on 12 heads in a shuffled order: the reading's 8 highest (mod_tcs_bastila left out) and 4 of its lowest (pmhc04,
n_dodonnah, Bastila and Carth). The key is `top_face_v4_inputs/link4/fold_key.json`.

### David's answers on the fold page, 2026-11-25

David said his answers are soft. "Curves" means "that does not look like a huge fold to me", not "perfect".

| Head | David | Rank by the gap to KOTOR | Our lowest climb (degrees) |
|---|---|---|---|
| n_dorakh | folds | 1 | -1 |
| old_b_m | folds | 2 | 5 |
| pfhc02 | folds | 4 | -13 |
| n_jedimalek | folds | 5 | -24 |
| pmha01 | curves | 6 | 36 |
| pmha06 | folds | 7 | 32 |
| pmhc03 | curves | 8 | 29 |
| pfha05 | curves | 9 | 33 |
| pmhc04, n_dodonnah, p_bastilah | curves | 34 to 47 | 29 to 52 |
| p_carthh | can't tell | 53 | 33 |

Our own lowest climb separates David's answers better than its gap to KOTOR's. Four of his five folds climb at 5 degrees or less, and
every head he said curves climbs at 29 degrees or more. The next heads by this reading, between 8 and 12 degrees, were not on the page:
p_joleeh, pmba01, comm_w_f, n_zezkaiellh and p_handmaidenbb.

pmha06 is missed. In its pictures the fault looks like a sharp crease close above the lid. Two more numbers on the same walk were tried,
and neither catches it:
- The sharpest inward bend over 2 mm of skin. Ours on pmha06 is 36 degrees, the same as KOTOR's. It ranks pfhc02, n_dorakh and old_b_m
  high, but also heads not looked at.
- The depth of the hollow behind the straight line from the opening's top to the brow's front. KOTOR's hollows are deeper than ours on
  most heads (median 4.6 against 2.7 mm), so it reads nothing.
pmha06 went back to David. He said it does not fold. Its faults are three others: "a weird bump near the eyes", eyes that "look like
they're deep in sockets", and "a top ridge" along our brows where KOTOR's low-poly heads show a smooth curve. So the lowest climb agrees
with every answer of the page. pmha06's bump goes to link 3's bump reading. Its deep-set eyes and its ridge along the brow are likeness
gaps for link 4: the eye's depth behind the brow and the cheek, and the brow's edge.

A second page shows the next heads by the lowest climb, to set the threshold: the five between 8 and 12 degrees (p_joleeh, pmba01,
comm_w_f, n_zezkaiellh and p_handmaidenbb) and three between 15 and 16 degrees (n_admoffh, pmhc01 and old_w_m).

### David's answers on the second fold page, and the rule

David said the answers are hard to give and he is not sure of them. He called p_joleeh, pmba01, comm_w_f, n_zezkaiellh, p_handmaidenbb
and pmhc01 folds, and n_admoffh and old_w_m not folds. Over both pages, with our lowest climb in degrees:
- Every one of the 9 heads at 12 degrees or less is a fold for David (Jedi Malek -24 to the Handmaiden 12).
- At 15 and 16 degrees he called one of three a fold (pmhc01, against n_admoffh and old_w_m).
- Every head he saw at 29 degrees or more is not a fold.

The rule: our brow folds when our skin climbs at less than 13 degrees anywhere on the walk from the opening to the brow. From 13 to 20
degrees is a band where the call is unsure. Today 9 of our 57 heads fold, 3 sit in the band, 16 lie between 20 and 29 degrees (not
looked at), and 29 climb at 29 degrees or more. David is not asked this yes-or-no question again.

The rule does not compare with KOTOR. KOTOR's own smoothed skin climbs at less than 13 degrees on several heads (Jolee 7, Kenobi 7,
old_w_f 5, comm_w_f and the Handmaiden 12), but KOTOR's low-poly heads show a smooth curve in the game's light, and David judged our heads
fold at the same climbs. So this reading checks our builds only: every new build must climb at 13 degrees or more, and preferably 20.

### The eye's depth and the brow's ridge (`top_v4/depth.py`), for pmha06

The eye's depth is read from the front of the eyeball to three places on the skin, positive when the skin stands in front of the
eyeball: the top of the opening, the brow on the middle column at KOTOR's brow height, and the cheek 8 mm under the opening. The ridge is
the sharpest outward bend over 2 mm of skin on the walks of `fold.py`, above their lowest climb.

| Reading (mm, or degrees for the ridge) | Noise | Spread | KOTOR median | Our median | Gap | Ours higher |
|---|---|---|---|---|---|---|
| Top of the opening in front of the eyeball | 0.20 | 1.59 | -2.1 | -0.4 | 1.78 | 84% |
| Brow in front of the eyeball | 0.52 | 3.04 | 7.3 | 5.9 | 1.82 | 21% |
| Cheek in front of the eyeball | 0.29 | 2.43 | 0.4 | -1.5 | 2.38 | 17% |
| Ridge along the brow (degrees) | 3.0 | 37.3 | 86 | 65 | 39.7 | 30% |

The first three are clean readings: their noise is a tenth of their spread. They say our eyeball sits 1.7 mm further back behind the top
of its opening than KOTOR's, on 84% of the heads, so our lids stand in front of the eyeball like the rim of a socket. Our brow and our
cheek stand back too. This is a likely cause of the deep-set look on many heads. It does not single out pmha06 (+0.5 mm against KOTOR).

The ridge reading fails. It is noisy, it reads KOTOR's faceted brows as sharper than ours, and it does not flag pmha06. The ridge David
sees is likely a shading line in the game's light that no bend of 2 mm catches. It is left for the roughness against each head's target
(link 7), as the bump reading is.

## Link 6, the free fits (first session, 2026-11-25)

David agreed to go from link 4 to link 6 and leave link 5 for later. Yes-or-no pages on today's heads proved hard for him, and a page
comparing a free fit with today's head is an easier question.

### The tool

`crates/character_customisation/head/head_sliders/src/bin/top_ceiling.rs` is `jaw_ceiling.rs` with the top of the face's region. Build it
with `CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin top_ceiling`, and run it as
`target-nosetip/release/top_ceiling ~/.claude/tools/likeness-fit-data/sliders <out>` with `CEILING_HEADS`, `CEILING_SPLITS`,
`CEILING_LAMBDAS`, `CEILING_EYES=~/.claude/tools/likeness-fit-data/sliders/eyes/kotor_eyes.json`, and optionally `CEILING_START`,
`CEILING_RING` and `CEILING_PINS`. Four heads take about 30 seconds.
- The zone runs from 12 mm below the eyes to 75 mm above them, out to 62 mm from the middle, each border faded over 12 to 15 mm. The
  nose is validated, so it is held, and the skin within 6 mm of it fades in.
- Only skin seen from the front takes part near the eyes. KOTOR's skin folds into a pocket behind each eyeball, which is left out when
  KOTOR's other skin or its eyeball sphere lies in front of it. Our mesh holds a lining of the socket behind our eyeball, which is left
  out when it lies behind the eye's centre. A first version hid our skin behind a sphere of KOTOR's eyeball size, and since KOTOR's
  eyeballs are larger than ours, it hid our lids too, and the fit did not move them.
- Our mesh is closed at the eyes by hidden triangles, so the opening's edge is the visible skin next to the hidden skin. The mesh's
  `keep` flag, which only asks the smoothing to hold a vertex, covers the lid's edge and a ring round each eye, and it is not held within
  26 mm of the eyes. `flags.json` in the output lists the hidden and held vertices.
- `top_v4/rim_pins.py` pins our opening's edge onto KOTOR's opening outline of link 1. The pins work (the edge lands within 0.21 mm), but
  the lid ring's dense skin crumpled round the pinned edge. So the opening is left to link 8, as the plan has it.
- `CEILING_RING=<mm>` holds the skin within that distance of the opening's edge and fades it in over as much again. With it, the fit
  starts from viewer 2's build (`jaw_v4/v2build.mjs`, `CEILING_START`), so the ring is the eye curve's. At the bend penalty of 10, no
  triangle turns on pfhc02, n_dorakh and Bastila, and 9 to 14 turn on Jedi Malek.

### What the fits show about the fold

All nine heads where our brow folds fold at the same height: 5 to 7 mm above the top of the opening (comm_w_f, n_dorakh, Jedi Malek,
n_zezkaiellh, old_b_m, the Handmaiden, Jolee, pfhc02 and pmba01). A fault that came from KOTOR's shapes would vary from head to head. A
constant height points at a border of our eye construction: the rim of the eye curve, three rings out from the lid's edge, or the band
that `refine.rs` adds.

The free fit pulls the brow and the forehead toward KOTOR's, and on Jedi Malek the shelf of today's brow shrinks. It does not remove the
fold. Our lowest climb, in degrees (KOTOR's is 14 on pfhc02, -5 on Jedi Malek and 33 on n_dorakh):

| Fit | pfhc02 | n_dorakh | Bastila |
|---|---|---|---|
| Today | -13 | -1 | 52 |
| Ring of 4 mm held, penalty 10 / 3 / 1 | -12 / -9 / -7 | -6 / -8 / -7 | 30 / 23 / 6 |
| Ring of 2 mm held, penalty 10 / 3 / 1 | -9 / -3 / 2 | 9 / 10 / 7 | 33 / 31 / 31 |

Holding less of the ring lifts the fold, but no fit reaches 13 degrees. The walk of `fold.py` fails on Jedi Malek's fits and must be
looked at. So the fold sits in the skin the eye construction owns. Pulling the surface onto KOTOR's does not reach it, and its fix
belongs to the eye construction (links 8 and 9). The next step was to find which border of the construction lies 5 to 7 mm above the
opening on our mesh.

### The fold comes from today's brow sliders

On the base mesh, counted in rings of vertices from the opening's edge, every fold lies at ring 6 to 8. That is beyond the eye curve's
rim (ring 3) and beyond the skin the smoothing holds still (`keep`, ring 4). It lies 1.4 to 3.4 mm from the border between the mesh's
zones "around the eyes" and "brows" on all nine heads. On Bastila, which does not fold, that border is 6 mm from her lowest climb.

Each head was then built in viewer 2 with one feature's sliders at rest (`jaw_v4/v2build.mjs` with `REST`), and its lowest climb read in
degrees:

| Head | Today | Brow sliders at rest | Eye sliders at rest |
|---|---|---|---|
| comm_w_f | 10 | 17 | 16 |
| n_dorakh | -1 | 39 | -2 |
| n_jedimalek | -24 | 36 | -18 |
| n_zezkaiellh | 10 | 41 | 10 |
| old_b_m | 5 | 41 | 1 |
| p_handmaidenbb | 12 | 16 | 18 |
| p_joleeh | 8 | 34 | 10 |
| pfhc02 | -13 | 24 | -11 |
| pmba01 | 9 | 36 | 10 |
| p_bastilah (no fold) | 52 | 51 | 45 |

With the brow sliders at rest, no head folds. With the eye sliders at rest, the folds stay. So today's brow sliders make the fold, where
their push stops at the eye zone. The new brow sliders (link 9) must carry their push smoothly into the skin over the upper lid, as
`EyeFollow` of the old branch `nose-brow-front` tried. Every new build is checked with the fold rule (13 degrees or more).

### Link 6 on all 57 heads, the night of 2026-11-25

All 57 heads were built in viewer 2 with the brow sliders at rest (`REST=brow`, 90 seconds) and fitted with `top_ceiling` at the bend
penalties 10, 3 and 1 (5 minutes). `top_v4/gap.py` measures how far each mesh lies from KOTOR's raw skin (`k0`) over the brow band (3 to
25 mm above the opening) and the forehead (25 to 55 mm), within 45 mm of the middle: the median over the heads of each head's median and
90th percentile, in mm. The fold count is the heads whose lowest climb is under 13 degrees.

| Mesh | Brow band | Forehead | Heads that fold | Unsure (13 to 20) | Turned triangles (median, max) |
|---|---|---|---|---|---|
| Today | 1.27 / 2.79 | 1.40 / 2.96 | 9 | 3 | |
| Brow sliders at rest | 1.71 / 3.85 | 2.05 / 4.07 | 0 | 2 | |
| Fit, ring of 2 mm held, penalty 10 | 0.30 / 0.75 | 0.42 / 1.39 | 10 | 14 | 0, 15 |
| Fit, ring of 2 mm held, penalty 3 | 0.22 / 0.56 | 0.28 / 1.13 | 12 | 17 | 20, 96 |
| Fit, ring of 2 mm held, penalty 1 | 0.17 / 0.44 | 0.20 / 1.06 | 13 | 13 | 39, 150 |
| Fit, ring following, penalty 10 | 0.31 / 0.77 | 0.43 / 1.39 | 6 | 13 | 1, 70 |
| Fit, ring following, penalty 3 | 0.22 / 0.57 | 0.28 / 1.13 | 11 | 14 | 31, 158 |
| Fit, ring following, penalty 1 | 0.17 / 0.45 | 0.20 / 1.01 | 13 | 10 | 61, 210 |

Our mesh reaches KOTOR's brow and forehead: at the penalty of 10 it lies 0.3 mm from KOTOR's skin over the brow band, against 1.27 mm
today. The fits do not copy KOTOR's folds: their lowest climb follows KOTOR's only weakly (correlation 0.10). With the ring of 2 mm held,
the fits folded 1.5 to 3 mm above the opening, where the moved skin met the held ring (mod_hp_pfhb02 climbed at 1 degree where KOTOR
climbs at 21, and n_dorakh at 7 against 33). So a second run held only the opening's edge (`CEILING_RING=0.5`) and pulled the skin onto
KOTOR's only from 4 mm out (`CEILING_PULL_FROM=4`), letting the ring follow through the smoothing. At the penalty of 10 it folds on 6
heads instead of 10, with the same distance to KOTOR, and turns a median of 1 triangle per head (up to 70). Three of the six are heads
whose own skin climbs that little on KOTOR (Jolee 7, n_admoffh -10, Kenobi 7). The other three climb at 11 to 12 degrees (mod_hp_pfhb02,
n_dorakh, n_zezkaiellh). `fold.py`'s walk still fails on Jedi Malek and Canderous.

The pictures are `top_face_v4_inputs/link6/fits57_sheet.jpg`: KOTOR, today, the brow sliders at rest and the fit with the ring following
at the penalty of 10, on n_dorakh, pfhc02, old_b_m, pmba01, Bastila, pmha04, Jolee and mod_hp_pfhb02, from the front, three quarters and
in profile. The fits carry the brow's mass back without today's shelf.

### The stiff band over the upper lid, 2026-11-25

David looked at `fits57_sheet.jpg` and found the fits good at first glance. To fix the last folds, `top_ceiling` takes
`CEILING_BAND="<mm>,<times>"`. It makes the bend penalty that many times stronger on the skin within that distance of the opening's
edge, fading out over half as much again. The fit can then still pull the brow toward KOTOR's, but it cannot bend the skin over the upper
lid sharply enough to fold it.

Three settings were tried on the six folding heads and six others: 10 mm at 3 times, 10 mm at 10 times, and 14 mm at 10 times. The
last one lifts all six folding heads above 13 degrees. It was then run on all 57 heads as `link6/fit57c`, with the rest of last night's
best setting (`CEILING_RING=0.5 CEILING_PULL_FROM=4`, from the build with the brow sliders at rest). At the penalty of 10:

| Fit | Brow band | Forehead | Heads that fold | Unsure (13 to 20) | Turned triangles (median, max) | Fold reading fails |
|---|---|---|---|---|---|---|
| Last night's best (`fit57b`) | 0.31 / 0.77 | 0.43 / 1.39 | 6 | 13 | 1, 66 | 2 |
| Stiff band (`fit57c`) | 0.42 / 1.17 | 0.43 / 1.42 | 2 | 7 | 0, 10 | 0 |

The stiff band costs 0.1 mm of distance to KOTOR's brow, which is still three times closer than today's 1.27 mm. The forehead does not
change. The fold reading now works on every head, because the walk no longer meets a sharp bend.

The two heads that still fold are Jedi Malek (-1.8 degrees) and Canderous (7.1). Both folds sit 2.3 to 2.9 mm above the opening at the
inner corner, on the eye curve's own skin, where KOTOR's Jedi Malek climbs at -4.5 degrees. That skin belongs to link 8 and is fitted
again there.

The sheet `link6/band_sheet.jpg` shows KOTOR, last night's fit and the stiff band fit on the six heads and the two, from three quarters,
in profile and from below. The difference is small at this size. The run script is `link6/band.sh` and the drawing script
`link6/banddraw.py`.

### The revised order, agreed with David on 2026-11-25

Link 4 found the openings too narrow, the inner corners too far out and the eyeballs set back, and link 6 held the opening as it is
today. Link 7's targets would carry today's wrong opening and the skin leading up to it, and the bump reading near the eye would read
against them. So link 8 comes before link 7:
1. Link 6's folds fixed with the stiff band (done above).
2. Link 8: the eye opening fitted to KOTOR's bare openings, and the eyeball's depth with it, on all 57 heads. The eyeball's depth was
   not in link 8 before and is added.
3. Link 6 run again around the new openings, with the stiff band.
4. Link 7, the targets.
5. Link 9, the sliders.

## Link 8, the eye curve's ceiling (first session, 2026-11-25)

### The tool

The curve's construction cannot be run twice on the same head: rebuilding viewer 2's finished head on its own handles moved the skin by
up to 2.5 mm. So `crates/character_customisation/head/head_sliders/src/bin/eye_ceiling.rs` builds each head natively from its slider
values, with viewer 2's slider sets and without the curve, and then lays a curve on it. Rebuilt on its own handles, this gives back
viewer 2's build to within 0.05 mm everywhere except about 50 vertices under the jaw, where viewer 2 runs the jaw's last steps.
- `head_eye_curve::maker::Maker::build_on` builds the opening on any curve, not only on one drawn from the handles. `Target::new` makes
  a curve from two arches of directions.
- `jaw_v4/v2values.mjs` dumps each head's slider values from viewer 2 (`REST=brow` as `v2build.mjs`).
- `top_v4/eye_target.py` lays KOTOR's rim of link 1 on our eyeball: each point seen from the front is moved along the depth onto the
  eyeball's front. Points beyond the eyeball's outline seen from the front are pulled in to 97% of the radius and counted.
- `top_v4/eye_handles.py` fits the ten handles to the same outline, one curve shared by both eyes, held only to wide bounds.
- `top_v4/eye_read.py` reads each built opening as `lm.rim` reads KOTOR's, and its distance to KOTOR's rim seen from the front, with no
  line-up, since the opening's place counts.
- With `EYE_BALLS`, the tool first moves and scales each eyeball (its ring of 8 vertices) to KOTOR's eyeball centre and radius.
- The data, the viewer's slider files it builds from, and the pictures are in `top_face_v4_inputs/link8/` (`eyes_sheet.jpg`,
  `eyes_sheet_small_balls.jpg`, drawn by `draw8.py`).

### The results on all 57 heads

Distances are the medians over the 114 eyes, in mm, seen from the front. "Inner corner" is how much further from the head's middle our
inner corner sits than KOTOR's.

| Build | Mean distance to KOTOR's rim (median / 90th pct) | Worst point | Width | Height | Inner corner |
|---|---|---|---|---|---|
| Today | 0.62 / 1.12 | 1.92 | -1.58 | -0.12 | +1.29 |
| KOTOR's outline on our eyeball | 0.20 / 0.37 | 0.69 | -0.60 | +0.31 | +0.17 |
| Ten handles fitted, our eyeball | 0.32 / 0.57 | 0.99 | -0.77 | +0.16 | +0.24 |
| Today's handles on KOTOR's eyeball | 1.16 / 2.23 | 2.22 | -0.23 | -0.12 | +0.50 |
| KOTOR's outline on KOTOR's eyeball | 0.18 / 0.22 | 0.60 | -0.28 | +0.30 | +0.16 |

- The construction reaches KOTOR's openings when the curve is KOTOR's: 0.20 mm against 0.62 today.
- The ten handles lose about 0.1 mm against the free curve. They miss KOTOR's sharp corners, such as n_admoffh's lower point.
- Our eyeball is too small for many openings. On 50 of the 114 eyes, more than a tenth of KOTOR's rim lies beyond our eyeball's outline
  seen from the front, so the opening stays 0.6 mm too narrow. These are mostly women's heads (pfha05 37%, comm_b_f, mod_meetra,
  pfha02). With KOTOR's eyeball, the width gap closes and the 90th percentile falls from 0.37 to 0.22 mm.
- KOTOR's eyeball is 1.13 times ours at the median (0.88 to 1.72). On the seven heads where it is smaller (Zherron, Jolee, old_w_m and
  others), the build on KOTOR's eyeball shows no tear in the clay pictures. On 2026-11-21 the same idea under the old press tore Zherron's
  outer corner and made pmhc04's eye too round (`kjk-eyes-rebuild-2026-11-21.md`), so these heads must be checked in viewer 2's light too.

### What the earlier eye passes warn about

- KOTOR's eyeball radius is a sphere fitted to a front cap of 16 to 33 flat triangles, not a surface.
- Decision 64 stopped a rebuild around a larger eyeball set back. Decision 77 says the front opening must be KOTOR's.
- The handles are millimetres on our eyeball, so a new eyeball size changes their meaning and their ranges.
- The blink depends on the eyeball's size. The opening must not make it worse.

### The corners seen from the side, 2026-11-25

David asked whether the corners reach far enough back. They did not. KOTOR's outer corner sits a median 11.9 mm behind the top of its
opening, and its inner corner 3.7 mm. Moving KOTOR's outline straight back onto our eyeball's front matched it seen from the front, but
brought the outer corner 3.2 mm too far forward on our eyeball and 4.6 mm on KOTOR's. Today's handles reach further back (0.5 mm), because
today's curve runs round the side of the eyeball.

KOTOR's whole opening lies inside its own fitted eyeball sphere, at 0.93 to 0.95 of its radius (the corners and the top alike). KOTOR's
eyeball is a cap of flat triangles, and the sphere fitted to its vertices is about 6% too large. So the eyeball was also tried at KOTOR's
centre with the radius of KOTOR's opening (the mean distance from the centre to its rim, 1.04 times ours at the median, 0.78 to 1.64),
and `eye_target.py` gained `EYE_PROJECT=radial`, which moves each point of the outline toward the eyeball's centre and keeps its
direction. Medians over the 114 eyes, ours minus KOTOR's, in mm (`link8/depthcmp.py`; depth positive when ours is further forward):

| Build | Front distance | Width | Inner corner further out | Inner corner depth | Outer corner depth | Top depth |
|---|---|---|---|---|---|---|
| Today | 0.62 | -1.58 | +1.29 | -0.16 | -0.53 | +0.12 |
| Outline moved straight back, our eyeball | 0.20 | -0.60 | +0.17 | -1.28 | +3.21 | +0.32 |
| Outline moved to the centre, our eyeball | 0.45 | -1.32 | +1.13 | -0.30 | +0.07 | +0.11 |
| Outline moved straight back, KOTOR's fitted eyeball | 0.18 | -0.28 | +0.16 | +1.58 | +4.56 | +1.24 |
| Outline moved to the centre, KOTOR's fitted eyeball | 0.75 | +1.21 | -0.33 | +0.94 | +0.16 | +0.80 |
| Today's handles, eyeball through KOTOR's opening | 1.15 | -1.13 | +0.66 | 0.00 | +0.86 | -0.11 |
| Outline moved to the centre, eyeball through KOTOR's opening | 0.34 | -0.93 | +0.66 | +0.08 | -0.01 | -0.46 |

The last build is the first to reach both: the corners land at KOTOR's depth, and the front is 0.34 mm from KOTOR's. It is still 0.9 mm
too narrow seen from the front, because our skin wraps over the eyeball near the corners where KOTOR's opening goes on. The pictures are
`link8/eyes_front_v2.jpg` and `link8/eyes_side_v2.jpg` (KOTOR, today, the outline moved straight back, and the last build), drawn by
`draw8f.py` and `draw8s.py`, with KOTOR's rim as red dots and its corners as blue rings in the side views.

### KOTOR's outline cleaned, and the corners' depth, 2026-11-25

David does not want the low-poly points copied: pfha05's points in the middle of her lower and upper lids, and n_admoffh's lower point
that sticks out. The sharpest bend over 1.5 mm, away from the corners, is 21 degrees on the median lid and over 45 on only 6 of 228 lids
(mod_keanu's upper lids, pfhc02, n_admoffh, pfha05 and Canderous's lower lids, `link8/spikes.py`). But pfha05's and n_admoffh's points
are 5 to 8 mm wide, so a short cleaning leaves them.

- `eye_target.py` gained `EYE_CLEAN=<mm>`: each arch is blurred along its length (a Gaussian of a third of that length, in depth too),
  and what a second blur would take off is added back, so the opening does not shrink (the top drops 0.08 mm at 9 mm, against 0.25
  without the step). The two corners are kept: the cleaning fades out over 2 mm at each end. At 9 mm the outline moves a median 0.32 mm
  at its furthest point per eye (0.72 at most, pfhc02). pfha05's points go, n_admoffh's lower point becomes a rounded dip, and smooth
  heads such as Bastila barely change (`link8/outlines_cleaned.png`, red raw, green 6 mm, blue 9 mm). 9 mm is used.
- `eye_read.py` compares with the cleaned outline when `EYE_CLEAN` is set, and reads each corner's depth behind its own eyeball's centre
  (the steadiest corner depth tried on KOTOR's heads: noise 0.54 mm, spread 3.56). Where our opening reaches past the eyeball's outline
  seen from the front, the skin beside the edge is the inside of the head seen through the opening; such points take the nearest good
  depth. Today's head has such points on 44 of 114 eyes (2 of 72 points each at the median), right at the outer corner.
- `eye_handles.py` fits with a robust loss (`soft_l1`, 0.3 mm), so a stray point cannot drag the curve.

All heads were built on the cleaned outline with the eyeball through KOTOR's opening (`link8/c57c`, today in `link8/c57t`). Medians over
the 114 eyes, ours minus KOTOR's cleaned outline, in mm:

| Build | Front distance (90th) | Width | Height | Inner corner further out | Inner corner depth | Outer corner depth |
|---|---|---|---|---|---|---|
| Today | 0.61 (1.12) | -1.58 | -0.12 | +1.29 | -0.90 | +0.29 |
| Cleaned outline, new eyeball | 0.33 (0.64) | -1.05 | +0.44 | +0.69 | +0.15 | +0.62 |
| Ten handles fitted to it, new eyeball | 0.36 (0.76) | -1.04 | +0.44 | +0.69 | +0.12 | +0.55 |

On the cleaned outline the ten handles come within 0.03 mm of the free curve, so ten handles look enough once the low-poly points are
gone. The outer corner's depth is still unsteady on our heads (its 90th percentile is 6 mm off), so it is not trusted yet. The pictures
are `link8/eyes_front_v3.jpg` and `link8/eyes_side_v3.jpg` (KOTOR, today, the cleaned outline, the ten handles; `draw8fc.py`,
`draw8sc.py`).

### n_admoffh left out, the corners' depth made steady, and the curve corrected, 2026-11-25

- David: n_admoffh's dip in the middle of its lower lid is not to be made. `eye_target.NOT_A_TARGET` holds it: no curve is built or
  fitted for it, and the summaries leave it out (112 eyes).
- The outer corner's depth was off by 6 mm on a tenth of our eyes: at the tip the skin runs steeply back, so a tenth of a millimetre
  across changes the depth a lot. Four readings were compared (`link8/cornerread.py`). The mean depth of the rim over the last 4 mm
  toward the corner is the steadiest reading of the skin: on KOTOR's outer corners noise 0.43 mm against a spread of 2.06, our own noise
  0.46 mm, and our 90th percentile gap 1.6 mm instead of 6.4. The eyeball's surface at the tip is steadier still (noise 0.07) but only
  repeats the corner's place seen from the front, so it is not used. `eye_read.py` now reads both corners this way.
- Seen from the front our opening came out 1 mm narrower than its curve, because the lid's edge stands a little above the eyeball and
  hides it near the corners, where the eyeball is seen almost edge on. `top_v4/eye_correct.py` moves each curve point by how far our
  opening fell short of KOTOR's at that point, and puts it back on the eyeball. Two rounds (`link8/c57c1`, `link8/c57c2`).

Medians over 112 eyes against KOTOR's cleaned outline (`link8/summary.py`):

| Build | Front distance (90th) | Width | Height | Inner corner further out | Inner corner depth | Outer corner depth (90th of size) |
|---|---|---|---|---|---|---|
| Today | 0.61 (1.12) | -1.59 | -0.11 | +1.29 | -0.74 | +0.63 (4.21) |
| Cleaned outline, new eyeball | 0.33 (0.64) | -1.05 | +0.45 | +0.69 | -0.08 | +0.52 (1.62) |
| Ten handles fitted to it | 0.36 (0.78) | -1.00 | +0.44 | +0.69 | -0.19 | +0.56 (1.74) |
| Curve corrected once | 0.14 (0.24) | -0.69 | +0.16 | +0.38 | -0.32 | +0.74 (1.95) |
| Curve corrected twice | 0.11 (0.15) | -0.50 | +0.10 | +0.21 | -0.44 | +0.79 (2.31) |

Corrected twice, our opening seen from the front lies 0.11 mm from KOTOR's cleaned outline. The corners still stop 0.25 mm short of
KOTOR's tips each, and pushing the curve out round the eyeball cost 0.3 to 0.4 mm of the corners' depth. The pictures are
`link8/eyes_front_v4.jpg` and `link8/eyes_side_v4.jpg` (KOTOR, today, the cleaned outline, corrected twice; the red line is KOTOR's raw
outline).

### The ten handles on the corrected curves, and viewer 2's light, 2026-11-25

David agreed on 2026-11-25 that each head's eyeball moves to KOTOR's eyeball centre, sized to pass through KOTOR's opening.

The ten handles fitted to the corrected curves (`link8/fitted_c2`, built in `link8/c57h2`) land 0.15 mm from KOTOR's cleaned outline
(90th percentile 0.29), against 0.11 for the free curve, with the same corners: width -0.59, inner corner +0.26 further out, depths -0.47
and +0.65. So ten handles are enough, which answers link 8's question on the number of curve points. Some heads need handle values
outside today's slider ranges: the outer corner's shape on 14 heads, the lower lid's low point place on 7, the outer corner's place on 5,
and four other handles on one or two heads each.

`top_v4/eyejob.py` writes shooter jobs that show a head of `eye_ceiling` in viewer 2: the difference between the native build with the
new opening and today's native build is added to viewer 2's own build and to its finer vertices below the lower lids, and viewer 2 places
the eyeballs from the moved eyeball-centre vertices. `eye_ceiling` now writes `<head>_<kind>.bin` and `.extra.bin` for it. Viewer 2's
`eyes=shape` hides the lid pieces, the caruncle and the eye's paint. The sheets `link8/viewer2_eyes_a.jpg` (Zherron, Jolee, pmhc04) and
`link8/viewer2_eyes_b.jpg` (pfha05, comm_a_f, Bastila) show KOTOR, today and the ten fitted handles with the new eyeball, from the front,
three quarters and in profile.

### The skin lip at the opening, 2026-11-25

David found the new openings good in shape on the flip page (https://claude.ai/artifact/E62GnN5fCepJb5nN6wjXVf). He saw no tear, crease
or bulge on Zherron, Jolee and pmhc04, but Jolee's skin next to the opening is a little crumpled (to fix when the opening is built for
real). His one likeness point: our skin forms a small lip where it meets the eyeball, and we have no control of it. It covers part of the
opening from three quarters on comm_a_f and pfha05, especially at the corners, and not on Jolee or pmhc04. The lip's height is fixed in
the construction (`curve.rs`: `PIN_RISE` 0.5 mm, `RISE` 0.5 mm per mm within `FLOOR` 1.5 mm).

- `top_v4/lip.py` reads the lip: each skin sample seen from the front gets a height, its distance from the eyeball's centre minus that of
  the opening's nearest edge point. The lip is the height 0.5 to 1 mm outside the opening, above the straight line from the edge to the
  height 2.5 to 3 mm out, in four places (upper lid, lower lid, inner and outer corners). A first version without the straight line read
  2 to 5 mm on KOTOR, the lid's normal climb. KOTOR still reads positive on the upper lid (up to 4 mm on pfha05), because its lid is broadly
  convex there, so the reading is used to compare our builds with each other, not with KOTOR.
- With the eyeball moved alone (its ring of 8 vertices), comm_a_f's outer corners read +1.1 and +1.2 mm and pfha05's right upper lid +1.5
  mm, against at most +0.2 today. Their eyeballs grew the most: pfha05's from a 12.5 to a 20.4 mm radius, comm_a_f's from 13.4 to 19.0
  mm, each centre moving about 7.5 mm, while the skin round them stayed.
- `eye_ceiling` with `EYE_BY_SLIDERS` moves the eyeballs instead through Eye depth, Eye height, Eye spacing and Eyeball size, solved by
  Gauss-Newton on numeric slopes, so the skin round the eye follows; what the sliders cannot reach is made up by moving the ring. They
  reach KOTOR's eyeball within 0.2 mm on four heads. On pfha05 and comm_a_f, Eye depth and Eyeball size work against each other, and the
  eyeball stays 1.7 to 3.5 mm too far forward and 0.7 to 1.4 mm too small before the ring makes it up.
- Built this way (`link8/v2s`), comm_a_f's and pfha05's lip goes back to today's (at most +0.2 mm at the corners), and the openings stay
  0.1 to 0.4 mm from KOTOR's. But Jolee's left upper lid reads +1.5 mm (her right one -0.1) and pmhc04's upper lid and outer corners +0.3
  to +0.9 mm, and Jolee shows a deeper fold above the upper lid in viewer 2 (`link8/viewer2_eyes_sliders.jpg`; the flip page has all
  three builds).

### The lid's stand-off and a lift handle, 2026-11-25

David on the lip: pmhc04's KOTOR head has one too, because its eye is set back a little, and so does Jolee's, so a lip there is not
wrong. The lip must follow each KOTOR head, not go away.

- `lip.py` gained the stand-off (`off_<place>`): the skin's height 0.5 to 1.5 mm outside the opening, seen from the front, above the
  sphere through the opening's edge. It compares with KOTOR: on KOTOR's heads its noise is 0.14 to 0.24 mm against a spread of 0.69 to
  1.36. KOTOR's lids stand much further off than ours (`link8/lip_all.json`, medians): upper lid 3.8 mm against our 1.0 today and 1.1
  new, lower lid 1.5 against 0.3, inner corner 3.4 against 0.8 and 1.0, outer corner 1.5 against 0.8 and 0.9. KOTOR's lids are thick
  ledges; ours hug the eyeball.
- `head_eye_curve::curve::Sizes::lift` (and `Maker::lift`) is a lift factor per lid, upper and lower, 1 today. It scales the first
  layer's rise at the lid's edge (`PIN_RISE`, the lower lid's `PIN_LOWER` rise) and the floor's climb (`RISE`). `eye_ceiling` takes
  `EYE_LIFTS` (a sweep) and `EYE_LIFT_FILE` (per head).
- All heads were built at lifts 1, 2, 3, 4 and 6 (`link8/lift`, `link8/lip_lift.json`). The opening stays on KOTOR's (0.08 to 0.11 mm
  from the front). The upper lid's stand-off grows from 1.0 to 2.5 mm and the lower lid's from 0.3 to 1.2, but the inner corner stops at
  1.3 and the outer corner does not grow. Fitted per head to KOTOR's stand-off (`link8/lifts_fit.json`), the lift reaches the top of the
  sweep on 33 upper lids and 36 lower lids of 56 heads, and the upper lid stays 1.3 mm short at the median.
- In the pictures (`link8/eyes_lift_front.jpg`, `link8/eyes_lift_side.jpg`; KOTOR, lifts 1, 3 and 6), a high lift makes a thick rim
  round the opening, a wall on the lower lid at 6, which is the lip David pointed at and not KOTOR's look. KOTOR's stand-off comes from the
  skin round the eye, which sits further forward, and the lift only acts within 1.5 mm of the edge. So the lift is the lip's handle, and
  KOTOR's stand-off is for link 6's fit, run again round the new openings, to bring. The lift is fitted only after that, on what is left.

### Link 6 run again round the new openings, 2026-11-25

Every head was built with its new opening (`eye_ceiling` with `EYE_BY_SLIDERS`, `EYE_BALLS=link8/kballs_rim`,
`EYE_FITTED=link8/fitted_c2`, written to `link8/start6`, the 4,750 positions in `link8/start6bin`), and `top_ceiling` ran from those builds
with `CEILING_BAND=14,10 CEILING_RING=0.5 CEILING_PULL_FROM=4`, penalties 10 and 3 (`link8/fit6`, 56 heads, n_admoffh left out, 2
minutes). `fold.py` walks from the opening's top in its landmark file, and the openings have moved, so its landmarks were rebuilt from
each build's own rims and eyeballs (`link8/fit6/lm_start6.json`, `lm_split0_l10.json`); read against today's landmarks it reported 16
false folds.

| Build | Brow band | Forehead | Heads that fold | Unsure | Front distance | Upper / lower / inner / outer stand-off minus KOTOR's |
|---|---|---|---|---|---|---|
| New openings, before the fit | 2.01 / 3.73 | 2.00 / 4.09 | 1 (n_daraalah 11.1) | 3 | 0.16 | -2.44 / -1.24 / -2.25 / -0.52 |
| Fitted, penalty 10 | 0.45 / 1.20 | 0.45 / 1.43 | 6 | 13 | 0.29 | -1.80 / -1.13 / -2.26 / -0.16 |

The six folding fits: Jedi Malek 2.5, old_w_f 7.0, pfhc02 7.6, mod_hp_pfhb02 9.4, the Handmaiden 9.5, Kenobi 12.6. The fold reading
still fails on Canderous. At most 15 triangles turn. The fit carries KOTOR's ledge over the upper lid onto our heads, which brings the
upper lid's and the outer corner's stand-off toward KOTOR's, and the folds sit in that ledge (`link8/eyes_fit6_front.jpg`,
`link8/eyes_fit6_side.jpg`: KOTOR, today, the new opening, and the fit, on pmhc04, comm_a_f, pfha05, Jedi Malek and the Handmaiden).
The fit moves the opening a little (0.16 to 0.29 mm from KOTOR's), because only 0.5 mm of skin round the edge is held. The lower lid's
and the inner corner's stand-off do not move: within 4 mm of the edge the skin is not pulled onto KOTOR's.

### The six folding fits looked at again, 2026-11-25

The script that rebuilt the fold landmarks round the new openings was not kept. `top_v4/lm_build.py` now does it, and it gives back
`link8/fit6/lm_split0_l10.json` exactly. `$TMPDIR/top4/link8/pull.sh <out> <mm> heads...` runs link 6 round the new openings with the
stiff band, rebuilds the landmarks, and reads the fold and the gap.

- Pulling the skin from nearer the opening does not remove the folds. Twelve heads were fitted with `CEILING_PULL_FROM` at 1, 2, 3 and
  4 mm (`$TMPDIR/top4/link8/pull1` to `pull4`). The six folding heads read the same at every distance, except mod_hp_pfhb02, which
  climbs at 17.8 degrees at 1 mm. Jolee gets worse at 1 and 2 mm (12 degrees, against 23 at 4 mm). The brow band moves from 0.48 to
  0.45 mm from KOTOR's.
- Every one of these folds sits 1.5 to 3 mm above the opening. That is the lid's own ledge, not the fold under the brow that the rule of
  13 degrees was set on (5 to 7 mm above the opening).
- On three of the six heads the fit copies KOTOR. KOTOR's own skin climbs at -4 degrees on Jedi Malek, 7 on Kenobi and 13 on the
  Handmaiden at the same place.
- On the other three (old_w_f, pfhc02 and mod_hp_pfhb02), the fold is on the right eye's middle column only, and KOTOR climbs at 21 to 27
  degrees there. These are real faults. The build with the new opening is already lopsided before the fit: its right middle column climbs
  at 22 to 30 degrees, against 30 to 53 on the left. KOTOR's eyeballs and openings are not mirror images on these heads (on
  mod_hp_pfhb02 the right eyeball sits 1.5 mm lower and the right opening's top 1.4 mm lower), and the new opening follows each side,
  while the skin above it starts from today's head, which is a mirror image.

David looked at the six on a page (https://claude.ai/artifact/9ukUZpDdUHhzASexF69BzN, pictures in `$TMPDIR/top4/link8/foldpics`, drawn
by `link8/drawfold.py`) on 2026-11-25. None of our six fits looks folded to him. Only KOTOR's own Jedi Malek looks folded, and ours does
not. The three lopsided right eyes look fine. So the six fits of `link8/fit6` pass, and the rule of 13 degrees over-flags the lid's
ledge, 1.5 to 3 mm above the opening. The rule stays for the fold under the brow, 4 mm or more above the opening.

### The lid's stand-off and the fit, 2026-11-25

Item 2 of the handoff was tried on the same twelve heads with `pull.sh` (`BAND=<mm>,<times>` sets the stiff band). The openings were read
with `eye_read.py` and the stand-off with `lip.py` (`$TMPDIR/top4/link8/lip_pull.json` and `lip_band.json`). Medians over the eyes, ours
minus KOTOR, in mm, upper lid / lower lid / inner corner / outer corner:

| Fit | Stand-off | Folds under the brow (4 mm or more up) | Brow band gap | Turned triangles (max) |
|---|---|---|---|---|
| Pull from 4 mm, band 14 mm at 10 times (`fit6`) | -1.81 / -0.85 / -1.85 / +0.37 | 0 | 0.48 | 7 |
| Pull from 1 mm, same band | -2.00 / -1.03 / -1.60 / +0.48 | 0 | 0.45 | 6 |
| Pull from 1 mm, no band | -2.08 / -0.82 / -0.76 / +0.07 | 1 | 0.33 | 54 |
| Pull from 1 mm, band 6 mm at 10 times | -2.07 / -1.02 / -1.54 / +0.34 | 1 | 0.33 | 11 |
| Pull from 1 mm, band 14 mm at 3 times | -2.30 / -0.89 / -1.10 / +0.33 | 0 | 0.38 | 26 |
| Pull from 1 mm, band 6 mm at 3 times | -2.36 / -0.90 / -1.07 / +0.25 | 0 | 0.33 | 29 |

No setting closes the upper lid's 2 mm. Seen from the side (`foldpage/img/lid_slices.png` on the page above), KOTOR's upper lid leaves
the opening almost level and runs 3 to 6 mm forward before it climbs. Ours climbs close to the eyeball first. On pfhc02, comm_a_f and
Jolee our skin sits 2 to 5 mm behind KOTOR's, 3 to 10 mm above the opening. So the ledge has to come from the eye construction, by
pushing the first rings over the upper lid forward instead of outward from the eyeball as the lift does. That is put to David as
question 3 on the page.

## Link 7, the targets (first session, 2026-11-25)

`top_v4/targets.py <scratch> <fits> <today> <out>` builds the targets and scores them. The target of each head is its build with the new
opening (`link8/fit6/<head>_start.obj`) plus the fit's movement at the bend penalty of 10, made mirror-symmetric as the jaw's design does.
Each eye's opening stays its own. The 56 targets are in `$TMPDIR/top4/link7` (`<head>_target.obj`, `scores.json`). Today's heads were
built in viewer 2 into `$TMPDIR/top4/today` (`v2build.mjs`, no REST).

The score is how far our vertices lie from KOTOR's raw skin, per zone: the median over the heads of each head's median and 90th
percentile, in mm. The zones are the mesh's own, cut by place in the shared head frame: the glabella within 12 mm of the middle and under
30 mm above the eyes' line, the temples over 48 mm from the middle, and the lid's ledge within 4 mm above the opening. Only the skin the
fit moves freely counts, and the lining of the socket is left out.

| Stage | Brows | Glabella | Forehead | Temples | Around the eyes | Lid's ledge |
|---|---|---|---|---|---|---|
| Today | 1.33 / 3.31 | 1.30 / 2.51 | 1.77 / 4.68 | 0.76 / 1.79 | 0.86 / 2.44 | 0.70 / 1.66 |
| New openings, skin not fitted | 1.94 / 3.70 | 1.86 / 3.09 | 2.21 / 5.07 | 0.92 / 1.89 | 0.84 / 2.40 | 0.58 / 1.48 |
| Fit | 0.60 / 1.30 | 0.37 / 1.33 | 0.53 / 2.73 | 0.44 / 1.06 | 0.56 / 1.54 | 0.47 / 1.10 |
| Target | 0.63 / 1.35 | 0.41 / 1.35 | 0.63 / 2.78 | 0.49 / 1.09 | 0.58 / 1.51 | 0.51 / 1.12 |

- Making the movement symmetric costs 0.03 to 0.10 mm. The fit's movement lies a median 0.09 mm off its mirror (90th percentile 0.44),
  and most on mod_hp_pfha01.
- The forehead's 90th percentile stays high: link 2 found hair built into the forehead's skin on a few KOTOR heads, and the score does
  not leave those heads out yet.
- The bump reading of link 3 (`bumps.py` at 6 mm) does not work on our merged mesh. Its vertices are too far apart, so 10 heads get no
  reading. Where it reads, today, the fit and the target are alike (95th percentile about 2 mm, KOTOR's twice-smoothed skin 1.5 mm). It
  needs viewer 2's denser dumps before it can judge the targets.
- `link8/draw7.py` draws KOTOR, today and the target from the front, three quarters and in profile. The pictures of eight heads are on a
  page for David: https://claude.ai/artifact/W8L5iTTApzdnGBv56YxmF8. On pfhc02 the target carries KOTOR's overhanging brow.

### The crease between the nose and the brow, 2026-11-25

David found the targets like KOTOR's brows at first glance, to be judged for real in viewer 2. He saw pmha02's target crease where the
nose meets the brow. The fit holds the validated nose and pulls the glabella forward, so a groove forms along the nose's top row.
- `top_v4/nasion.py` reads the sharpest bend over 1.5 mm on five slices through the top of the nose (0, 3 and 6 mm from the middle),
  from 8 mm below the eyes' line to 20 mm above it. KOTOR's skin, even smoothed once, bends 14 to 138 degrees there, so it is not a
  reference. Against today's head, the target is a median 6.7 degrees sharper, and over 10 degrees sharper on 21 of 56 heads (worst:
  Jedi Malek 56, pmha02 48, pmba01 45, pmhc01 43, against 31, 33, 34 and 21 today). The sharpest bends sit 3 to 6 mm from the middle.
- `targets.py` with `NOSE_SMOOTH=<rounds>` smooths the target in a band outside the nose (8 mm, fading by 14), with the nose held. At 20
  rounds pmha02 reads 38 degrees and 10 heads stay over +10, for 0.09 mm more distance to KOTOR on the glabella. But the close-up
  (`link7/zoom/pmha02_crop.jpg`) shows the groove unchanged: it lies on the nose's own top row, which the smoothing does not move.
- So the fix has to let the top of the nose follow the brow. The nose belongs to David, so that is his call.

David chose to let the top of the nose follow the brow (2026-11-25). He also saw the same crease on today's head, so it comes from the
held nose and not from the sliders. `top_ceiling` takes `CEILING_NOSE_FREE=<mm>`: the top <mm> of the nose's zone is not held (the zone
ends 4.2 mm above the eyes' line on the base head), and it fades into the held nose over 6 mm. `nasion.py` now reads from 20 mm below the
eyes' line, so that it sees the new border. All 56 heads were fitted with 8, 12, 16 and 20 mm free (`$TMPDIR/top4/link8/nose<mm>`, targets
in `link7n<mm>`):

| Nose | pmha02 | Jolee | Jedi Malek | pmba01 | Heads over 10 degrees sharper than today | Brows | Glabella |
|---|---|---|---|---|---|---|---|
| Today | 33 | 26 | 31 | 34 | | 1.33 | 1.37 |
| Held | 48 | 32 | 56 | 45 | 20 | 0.62 | 0.45 |
| Top 8 mm free | 48 | 50 | 39 | 56 | 32 | | |
| Top 12 mm free | 29 | 45 | 35 | 45 | 10 | 0.53 | 0.36 |
| Top 16 mm free | 24 | 46 | 37 | 52 | 8 | 0.53 | 0.36 |
| Top 20 mm free | 19 | 48 | 36 | 52 | 7 | 0.52 | 0.36 |

The close-ups (`link7/nosefree/<head>_close.jpg`, drawn by `link8/draw7n.py`) show pmha02's groove gone at 20 mm. Jolee and pmba01 read
sharper, and their KOTOR heads have a deep step there. They are on the page for David.

David approved the targets with the top 20 mm of the nose free on 2026-11-25, Jolee and pmba01 included. They are link 7's targets:
`$TMPDIR/top4/link7n20/<head>_target.obj`, from the fits in `$TMPDIR/top4/link8/nose20` (`pull.sh nose20 4` with
`CEILING_NOSE_FREE=20`, so `CEILING_BAND=14,10 CEILING_RING=0.5 CEILING_PULL_FROM=4`, from `link8/start6bin`). He will judge them for
real in viewer 2.

## Link 9, the sliders (first session, 2026-11-25)

### The base

The builds with the new opening (`link8/start6bin`, the fits' `_start.obj`) have every brow slider at rest, with the eye position
sliders (Eye depth, Eye height, Eye spacing, Eyeball size) and the ten curve handles solved. They are the base the new sliders move. A
head's movement is its target minus that base.

### The coverage count (`top_v4/coverage.py`)

A plain PCA of the 56 movements, zone by zone, with the shared shift as a fixed base: the median over the heads of each head's mean
distance from its target, in mm. It is the best any set of that many sliders can do on the zone. `TODAY=<builds>` adds today's head.

| Zone | Vertices | 0 modes | 1 | 2 | 3 | 4 | 6 | 8 | 10 | 12 | Today's head |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Brows | 100 | 1.08 | 0.39 | 0.28 | 0.22 | 0.18 | 0.13 | 0.09 | 0.06 | 0.05 | 3.07 |
| Glabella | 28 | 1.25 | 0.47 | 0.34 | 0.24 | 0.18 | 0.09 | 0.06 | 0.04 | 0.03 | 2.82 |
| Forehead | 87 | 2.12 | 0.91 | 0.88 | 0.72 | 0.60 | 0.44 | 0.31 | 0.24 | 0.18 | 2.43 |
| Temples | 107 | 1.42 | 0.93 | 0.75 | 0.61 | 0.49 | 0.37 | 0.29 | 0.22 | 0.18 | 2.13 |
| Around the eyes | 483 | 0.78 | 0.33 | 0.28 | 0.24 | 0.19 | 0.15 | 0.10 | 0.07 | 0.06 | 2.72 |
| Lid's ledge | 86 | 0.70 | 0.29 | 0.21 | 0.17 | 0.12 | 0.06 | 0.04 | 0.03 | 0.02 | 2.09 |
| Top of the nose | 80 | 1.30 | 0.60 | 0.48 | 0.37 | 0.32 | 0.24 | 0.17 | 0.13 | 0.09 | 1.50 |
| Whole feature | 971 | 1.06 | 0.66 | 0.52 | 0.47 | 0.43 | 0.37 | 0.30 | 0.27 | 0.22 | 2.54 |

- The whole feature needs 3 modes to reach 0.5 mm, 5 to reach 0.4, 9 to reach 0.3 and 14 to reach 0.2. Today's head lies 2.54 mm from
  the targets, counted vertex by vertex, which also counts the skin sliding along the surface.
- The forehead and the temples need the most sliders. The brows, the glabella and the skin round the eyes need few.
- The shared shift moves every zone 0.4 to 0.9 mm forward and 0.2 to 0.6 mm outward: all of KOTOR's brows sit further forward than ours.
  It becomes part of the base.
- Mode 1 (37% of the spread) moves the forehead back or forward, by 1.9 mm at one standard deviation, and nothing else. Mode 2 (23%)
  moves the brows, the skin round the eyes and the top of the nose back together, and lifts them a little. Mode 3 (8%) moves the brow
  ridge back and up against the top of the nose forward.
- The forehead's targets carry hair on the heads link 2 left out (mod_hp_pfha01 and mod_kenobi over the brow and the forehead, pfha06,
  pmha06 and mod_kyle_katarn over the top of the forehead). The design must leave those heads out of those zones. The count above does
  not yet.

### The slider map and the first design, 2026-11-25

David approved this map "for now". The 14 sliders replace today's 8 brow sliders and the old eye sliders Upper lid fullness and Eye
prominence. Eye depth, Eye height, Eye spacing and Eyeball size stay, and so do the opening's ten handles and the nose's own sliders.

`top_v4/top_design.py <fits> <targets> [out.npz]` makes them as the jaw's design does: each slider is one point on the head's left moved
along one axis by 1 mm per unit, and the rest of the skin follows by least squares across the heads. The shared shift goes into the base.
The five heads with hair in their skin are left out of the learning, and their values are solved on the rest of their skin. The design is
`top_face_v4_inputs/link9/design14.npz`, and each head's build from its values is in `link9/b14/<head>_sliders.obj`.

| Slider | Handle (x, y in mm, axis) | Values over the heads (5th to 95th percentile) |
|---|---|---|
| Forehead slope | 0.9, 53.7, forward | -5.0 to 5.1 |
| Forehead roundness | 0.8, 34.7, forward | -4.8 to 5.6 |
| Forehead width | 43.3, 37.7, outward | -2.0 to 1.9 |
| Brow depth | 27.4, 12.6, forward | -1.7 to 1.6 |
| Brow ridge | 31.7, 26.8, forward | -2.8 to 2.4 |
| Brow height | 27.4, 12.6, up | -1.6 to 1.4 |
| Brow tilt | 46.1, 12.8, up | -1.5 to 1.2 |
| Brow ridge sharpness | 29.8, 10.0, forward | -1.8 to 1.5 |
| Glabella depth | 0.8, 11.5, forward | -2.8 to 2.5 |
| Glabella width | 15.7, 13.6, outward | -1.3 to 1.1 |
| Temple width | 57.4, 29.7, outward | -1.6 to 1.5 |
| Temple hollow | 50.9, 4.6, outward | -0.9 to 1.3 |
| Upper lid fullness | 28.2, 7.8, forward | -1.8 to 1.5 |
| Under-eye fullness | 28.1, -8.0, forward | -1.3 to 1.6 |

How far the skin lies from the targets, the median over the heads of each head's mean, in mm. "Left out" learns the sliders without the
head it scores:

| Zone | No slider | Sliders | Left out |
|---|---|---|---|
| Brows | 1.08 | 0.16 | 0.21 |
| Glabella | 1.13 | 0.24 | 0.29 |
| Forehead | 2.12 | 0.45 | 0.59 |
| Temples | 1.41 | 0.38 | 0.47 |
| Around the eyes | 0.78 | 0.13 | 0.18 |
| Top of the nose | 1.30 | 0.36 | 0.46 |
| Whole feature | 1.04 | 0.22 | 0.28 |

- The PCA bound at 14 modes is 0.20 mm, so the named handles lose little.
- No head folds under the brow (4 mm or more above the opening). The crease at the nose is over 10 degrees sharper than today on 5 heads,
  against 7 for the targets. Jedi Malek is the worst at 55 degrees.
- Jedi Malek and Bao-Dur each turn one triangle near the outer corner of the eye, even at the strongest pull toward 0. Their values are
  pulled hard, which costs Jedi Malek his crease reading.
- Jolee's sliders land 0.25 mm from her target over the brows. Her target lies 0.8 mm from KOTOR's brow there (a head's median is
  0.62), because the fit smooths out the dip KOTOR's brow makes toward the middle.

### Viewer 2 preview (`top_v4/topjob.py`)

The sliders are not packaged in viewer 2 yet, and neither is link 8's opening. `topjob.py` writes shooter jobs that lay link 8's native
build with the new opening plus the sliders' movement over viewer 2's build, as `eyejob.py` does. The finer vertices below the lower lids
must follow the sliders: left behind, they crumpled the lower lid. In the preview each follows its 3 nearest merged vertices. The real
packaging must move them properly. Shots are in `link9/shots/out`, and the page for David is
https://claude.ai/artifact/9cCbTQMmGHzgzTvSrS9vb8 (KOTOR and the new top of the face on eight heads). David asked for KOTOR and the new
version only, without today's head, on every comparison page.

### Jolee's brow, and KOTOR's painted brows left out of the fit, 2026-11-25

David on the viewer 2 page: Jolee's new brow looks nothing like KOTOR's. From the front, the curve from the middle of the nose to the end
of the eyebrow is completely wrong, as if it was not a target. The sliders land 0.25 mm from her target, so the fault is in the target.

The brow ridge's line (the front-most point of each slice from 0 to 35 mm above the eyes' line, height / depth in mm, by distance from
the middle):

| Jolee | 0 | 8 | 16 | 24 | 32 | 40 | 48 |
|---|---|---|---|---|---|---|---|
| KOTOR | 7.5/31.1 | 7.9/30.2 | 10.8/28.5 | 9.6/27.2 | 11.1/24.7 | 12.3/19.2 | 7.8/9.2 |
| Target of link 7 | 2.7/29.8 | 6.9/29.4 | 8.1/28.1 | 11.3/24.8 | 15.5/21.2 | 15.3/15.2 | 12.1/6.2 |
| Brow as skin, split, band 6 mm at 3 times | 5.3/29.8 | 5.3/29.3 | 9.0/27.7 | 11.7/25.4 | 12.0/22.6 | 11.3/17.1 | 11.0/8.5 |

- What did not change it: a weaker or no stiff band, bend penalties down to 0.3, a split alone, and pairing surfaces that face further
  apart (`CEILING_FACING`, added to `top_ceiling`).
- The cause: the fit pulls only toward KOTOR's triangles whose three vertices are skin, and the skin flag (`kotor_skin`) comes from the
  texture's colour. The painted brows are dark, so 2 of the 10 vertices at Jolee's outer brow and 3 of 7 at pfhc02's are not skin, and
  the brow ridge was left out of the fit. `CEILING_BROW_SKIN=<low>,<high>` counts every KOTOR vertex between those heights above the
  eyes' line as skin. Alone it moves Jolee's outer brow from 4 to 2.6 mm behind KOTOR's.
- With the brow as skin, one split (`CEILING_SPLITS=2`) and the band at 6 mm and 3 times (`$TMPDIR/top4/link8/jsk2`), Jolee's outer brow
  comes to KOTOR's height and stays 2 mm behind it. At the bend penalty of 3, pfhc02's outer brow comes to KOTOR's height too. Jolee turns
  1 triangle at the penalty of 10 and 8 at 3.
- From the front Jolee still does not read like KOTOR (the picture is on the page above): KOTOR's sharp V between the brows is made of
  hard facets that the fit rounds off, and her bare openings look larger than KOTOR's with its lid pieces hidden.
- The split adds vertices (8,275 against 4,553). The slider design and viewer 2 work on the 4,553 today, so a split brow needs the jaw's
  split support (`JAW_SPLIT`, viewer 2's `jaw/split_*.json`) extended to the brow. Every target of link 7 must be rebuilt with the brow
  as skin.

### All 56 heads refitted with the brow as skin, 2026-11-25

David agreed to refit every head. `top_ceiling` ran with `CEILING_BROW_SKIN=-2,35 CEILING_NOSE_FREE=20 CEILING_BAND=6,3 CEILING_RING=0.5
CEILING_PULL_FROM=4 CEILING_SPLITS=2 CEILING_LAMBDAS=10` from `link8/start6bin`. The fits are kept in `top_face_v4_inputs/link9/brow57`
(`<head>_split1_l10.obj`, 8,275 vertices).
- Turned triangles: Jedi Malek 35, Canderous 36, Kenobi 24 (hair in his skin), comm_w_f 20, the rest 3 or fewer.
- `top_v4/browline.py` reads the brow ridge's line (the front-most point from 0 to 35 mm up, on slices 0 to 48 mm from the middle, both
  sides) against KOTOR's. The new fits improve it on 39 of 56 heads, but the median only moves from 2.99 to 2.65 mm in height and stays
  at 1.0 mm in depth. The reading is not proven: on flat brows (Bastila, Meetra, Jaesa) the front-most point wanders up and down, and
  those heads read worst.
- The pictures (https://claude.ai/artifact/Ca6EdEHgCQzPFZtpoNT1HR, KOTOR and the new fit from the front and three quarters, clay) show
  the fault plainly: KOTOR's brows are hard, angled shapes made of flat facets with sharp folds between them (Jolee's V, n_dorakh's thin
  ridge lines). The fit lands within half a millimetre of KOTOR's surface on average, but it smooths the folds into soft bulges, and the
  brow's shape does not read. A looser fit sharpens them a little and starts turning triangles over.
- Open question for David: should our brows carry KOTOR's sharp folds, as named creases the sliders can draw, or should their look come
  from the painted brow and the light, with the shape only matching KOTOR's mass?

## Where the chain stands

2026-11-25, afternoon: links 1, 2 and 4 are done. Link 3 has its broken list and the fold rule, and its bump reading waits for link 7.
Link 5 waits by David's choice. Link 8 has reached KOTOR's openings: ten handles on a cleaned outline, with each eyeball at KOTOR's centre
and sized through KOTOR's opening, land 0.15 mm from KOTOR's openings seen from the front, with the corners at KOTOR's depth. David found
their shape good. Link 6 has run again round the new openings. The lid's stand-off and six folding fits are open. Read "Handoff" below.

## Handoff, written on 2026-11-25 at night for the next conversation

A fresh conversation reads this note from the top, then the version 4 proposal (`docs/research/2026-11-24-head-measure-system-proposal-v4.md`),
and the jaw note's "Handoff" section for the method of links 7 to 9 (`kjk-jaw-v4-2026-11-24.md`). It works in David's main session. Past
about 600,000 tokens of context, it brings this note up to date and warns David, who starts the next conversation himself. It runs two
rounds of fixes at most between David's looks, shows pictures for every claim about looks, writes plain sentences as the project's
CLAUDE.md asks, and never pushes.

### Where things are

- **Code.** Worktree `/Users/david/perso/kjk/.claude/worktrees/head-paint`, branch `character-customisation`, last commit of this session
  "Top of the face, link 6 on all heads". Python tools in `crates/character_customisation/tools/python/top_v4/`, run with
  `~/.claude/tools/likeness-fit/.venv/bin/python -I`. They import `jaw_v4/common.py` and `jaw_v4/draw.py`.
  - `lm.py <scratch> [heads]` finds the landmarks. With `JAW_OURS=<dumps>` it reads our heads from viewer 2's dumps (lid pieces left
    out, eyeballs split from viewer 2's single eyeball mesh). On our heads the brow is the strongest roll-over from 4 mm above the
    opening, which is not trusted and no longer used by any reading. The crease is read on a column cut at the eye socket
    (`column(..., front=...)`), every other landmark as David approved it in link 1. Run it twice on KOTOR's side (the first run writes
    the rims that `brow_paint.py` reads).
  - `draw.py` draws clay sheets, of our heads too with `JAW_OURS`.
  - `read.py <kotor lm> <our lm> <out>` holds link 4's readings of the opening (size, tilt, corners, outline after the line-up rule,
    identity test). `prof.py` the slices front to back. `depth.py` the eye's depth and the failed ridge reading.
  - `gap.py <scratch> <lm.json> <out> [heads]` measures how far a mesh lies from KOTOR's raw skin over the brow band and the forehead.
  - `fold.py <scratch> <lm.json> <out> [heads]` is the fold reading: it walks each column's slice along the skin and keeps the lowest
    climb. It reads KOTOR's heads, our dumps with `JAW_OURS`, and any mesh with `JAW_MESH=<path with {h}>`. Its walk fails on some of
    Jedi Malek's free fits, which is not looked at yet.
  - `fold_page.py` and `fold_page_tpl.html` build the fold pages. `rim_pins.py` pins our opening's edge onto KOTOR's outline for
    `top_ceiling` (`CEILING_PINS`), not used since the lid ring is held.
- **The free fit tool.** `crates/character_customisation/head/head_sliders/src/bin/top_ceiling.rs`. Build with
  `CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin top_ceiling` (cargo is not on the PATH; see the memory note
  "cargo on the PATH"). Run as `target-nosetip/release/top_ceiling ~/.claude/tools/likeness-fit-data/sliders <out>` with
  `CEILING_HEADS=a,b`, `CEILING_SPLITS=1`, `CEILING_LAMBDAS=10,3,1`, `CEILING_EYES=~/.claude/tools/likeness-fit-data/sliders/eyes/kotor_eyes.json`,
  `CEILING_RING=<mm>`, `CEILING_PULL_FROM=<mm>` and `CEILING_START=<folder of viewer 2 builds>`. The best run so far uses
  `CEILING_RING=0.5 CEILING_PULL_FROM=4` from the builds with the brow sliders at rest. It writes `<head>_start.obj`, one .obj per penalty, `summary.json`
  (turned triangles) and `flags.json` (hidden, keep, zone label and held per merged vertex).
- **Viewer 2 builds.** `jaw_v4/v2build.mjs <out> heads...` writes each head's build; `REST=brow` or `REST=eyes` sets that feature's
  sliders to rest. Viewer 2 serves on port 8765.
- **Data**, all in `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`:
  - `link4/`: `lm.json` (KOTOR's landmarks with the crease fix), `lm_ours.json`, `fold_k.json` and `fold_o.json`, `prof.json`,
    `depth_*.json`, `read.json`, the fold pages and their keys (`fold_key.json`, `fold_key2.json`), the sheets.
  - `link6/`: the fits on all 57 heads (`fit57` with the ring of 2 mm held, `fit57b` with the ring following, `fit57c` with the stiff band, each with its
    `fold_*.json`, `gap_*.json` and `summary.json`), the first fits (`ceil4`, `ceil5`, `ceil6`), the builds (`live/`, `rest_brow/`, `rest_eyes/`) with their starts
    (`ceil_rest_*`), the fold readings of the three builds, `brow_rest.png`, and the drawing scripts `fitdraw.py` and `cols.py`.
  - `link3/ours/` holds the dumps of our heads (with `.npz` caches).
  - A scratch folder for the tools holds links `k0`, `k1all` and `k2all` to the same names in
    `~/.claude/tools/likeness-fit-data/jaw_v4_scratch/`, plus `lm.json` and `paint.json`, and for our side a folder `our/` with the same
    links, `paint.json` and `lm_ours.json` renamed `lm.json`, and `ours` linked to `link3/ours`.

### What is decided

Everything decided before 2026-11-25 stands (see the earlier sections). Since then:
- No brow point is picked on our heads, and where to paint our own brows stays out of scope (David, 2026-11-25).
- The fold rule: our brow folds when our skin climbs at less than 13 degrees anywhere between the opening and the brow. 13 to 20 is
  unsure. Every new build must climb at 13 degrees or more, and preferably 20. David is not asked the yes-or-no question again.
- pmha06 does not fold. Its bump near the eyes goes to the bump reading; its deep-set eyes and its ridge along the brow are likeness gaps.
- Link 5 waits. David's judgement goes into pages comparing a fit with today's head.
- The opening stays a curve construction, fitted on its own in link 8. Link 6 fits the skin outside the lid ring.
- The fold comes from today's brow sliders. The new brow sliders must carry their push into the skin over the upper lid.
- Link 8 comes before link 7, so that the targets are built round the right openings (David, 2026-11-25).
- Each head's eyeball moves to KOTOR's eyeball centre, sized to pass through KOTOR's opening (David, 2026-11-25).
- KOTOR's low-poly points are not copied: the openings are fitted to KOTOR's outline cleaned over 9 mm (`EYE_CLEAN=9`), and n_admoffh is
  not a target at all (`eye_target.NOT_A_TARGET`).
- Ten handles are enough for the curve: on the cleaned and corrected outlines they come within 0.04 mm of a free curve.
- David found the new openings good in shape (flip page, 2026-11-25). A lip where the skin meets the eye is fine where KOTOR has one, as
  on pmhc04 and Jolee, and must be controllable.

### What the readings say about today's heads

- The openings are 1.8 mm narrower than KOTOR's on 86% of the heads, with the same height, and their inner corners sit 1.5 mm further
  from the nose on 95%.
- The eyeball sits 1.7 mm further back behind the top of its opening than KOTOR's on 84% of the heads (the deep-set look). The brow and
  the cheek stand 1.4 and 1.9 mm further back than KOTOR's.
- 9 of 57 heads fold under the brow, all 5 to 7 mm above the opening, at the border of the zones "around the eyes" and "brows".

### Decisions of 2026-11-25, afternoon and evening

- The fold rule leaves out the lid's ledge, the first 4 mm above the opening. It still applies to the fold under the brow.
- The top 20 mm of the nose follows the brow (`CEILING_NOSE_FREE=20`). The rest of the nose stays as validated.
- The 14 named sliders of the slider map ("Link 9, the sliders") are approved for now. They replace today's 8 brow sliders, Upper lid
  fullness and Eye prominence.
- Comparison pages show KOTOR and the new version only, without today's head.
- KOTOR's brow ridge under the painted brows counts as skin in the fit (`CEILING_BROW_SKIN=-2,35`), with one split of our skin and the
  band at 6 mm and 3 times. David passed the refit of all 56 heads (`link9/brow57`, https://claude.ai/artifact/Ca6EdEHgCQzPFZtpoNT1HR).
  Our brows match KOTOR's mass and do not copy its sharp facet folds; the painted brow and the light carry the rest.
- KOTOR's thick upper lid waits for viewer 2: once the sliders are there, David looks at a few heads from the side next to KOTOR.

### What to do next

The fresh conversation reads this note from the top, the jaw note's handoff for the split (`kjk-jaw-v4-2026-11-24.md`), and works in
David's main session.

1. **Targets on the split mesh.** Rebuild link 7's targets from `link9/brow57/<head>_split1_l10.obj` (8,275 vertices). `targets.py`,
   `coverage.py` and `top_design.py` work on the 4,553 merged vertices today; give them the jaw's split support (`jaw_design_frame.py` with
   `JAW_SPLIT=<fits dir>`, the fits' `split1_parents.json`). The split here covers the whole mesh, not the jaw's box, so check that the
   parents file and viewer 2's split format still fit.
2. **Turned triangles.** The split fits turn 237 triangles over 28 heads (Jedi Malek 35, Canderous 36, Kenobi 24 with hair, comm_w_f 20).
   Look at where they are before making targets; the slider values' pull guard is the fallback, not the fix.
3. **Redo link 9 on the new targets**: the coverage count, the 14 sliders, the fold and crease readings, Jedi Malek's and Bao-Dur's
   turned triangle near the outer corner of the eye.
4. **Package for viewer 2**: link 8's openings (each head's ten handles, eye position sliders and eyeball) and the 14 sliders, as the jaw
   did (`jaw_package.py`: kind "after", a fixed base, a page file of the heads' values, split files). The finer vertices below the lower
   lids must follow the sliders; the preview showed them crumple the lower lid when left behind. Then David moves the sliders himself.
5. Older open items: the lid's stand-off and lift handle (link 8), Jolee's crumpled skin next to the opening, wider ranges for some of
   the ten curve handles, and Eye depth against Eyeball size on pfha05 and comm_a_f.

### Steps 1 to 3 on the split mesh, 2026-11-25 in the afternoon

The brow's split adds 3,722 vertices, all inside the top of the face's zone (from 19 mm below the eyes' line to 81 mm above it). It
shares no vertex and no triangle with the jaw's split in viewer 2 (`split_v4zi.json`, 241 vertices), so viewer 2 can carry both splits
side by side. `targets.py`, `coverage.py` and `top_design.py` now take `JAW_SPLIT=<fits>`. Per-vertex flags reach the new vertices
through `EXT1` in `jaw_design_frame.py`, which copies the first parent's value.

**Where the fits turn triangles.** `top_v4/turned.py` places each turned patch. All 237 turned triangles lie in the skin round the eyes:
62% within 2 mm of the opening and 87% within 4 mm. They are tiny, with a median area of 0.19 mm² against 2.2 mm² for a typical
triangle. 65 of them are slivers, triangles under 0.05 mm² already on the start, which the new opening pinches at the eye corners.
Turning a sliver cannot be seen, so the tools now count slivers apart. The larger patches sit along the crease above the upper lid
(Jedi Malek, comm_w_f, Canderous, Kenobi), where the fit moves the skin 4 to 6 mm.

**Targets.** Made symmetric, the movement spreads the turned patches to more heads (251 turned triangles on 29 heads, slivers left
out). `targets.py` with `UNTANGLE=<rings>` smooths the target's movement over the turned triangles and that many rings round them, until
none is turned. Smoothing the positions instead shrank the skin and turned new triangles beside the held lid ring. With 3 rings,
12 turned triangles remain on 5 heads, none in a patch of more than 4. The largest move is 0.86 mm on Kenobi, and the median move is
0.07 mm. The zone scores do not change. The targets are in `top_face_v4_inputs/link9/split/` (`<head>_target.obj`, `scores.json`).

| Stage | Brows | Glabella | Forehead | Temples | Around the eyes | Lid's ledge |
|---|---|---|---|---|---|---|
| Today | 1.26 / 3.17 | 1.28 / 2.51 | 1.75 / 4.27 | 0.79 / 1.78 | 0.90 / 2.42 | 0.71 / 1.69 |
| Fit, split, brow as skin | 0.33 / 0.71 | 0.28 / 0.59 | 0.54 / 2.87 | 0.28 / 0.60 | 0.38 / 0.98 | 0.43 / 0.92 |
| Target, untangled | 0.36 / 0.81 | 0.30 / 0.65 | 0.61 / 3.01 | 0.34 / 0.77 | 0.43 / 1.06 | 0.46 / 0.97 |

The brows' target lies 0.36 mm from KOTOR's skin, against 0.52 for link 7's last targets (top 20 mm of the nose free, unsplit).

**Coverage.** The split targets carry more detail, so they need more modes. The whole feature needs 3 modes to reach 0.5 mm, 6 to reach
0.4, 10 to reach 0.3 and 17 to reach 0.2 (before: 3, 5, 9 and 14). The forehead and the temples still need the most.

**The 14 sliders on the split targets** (`split/design14s.npz`). Every handle stays within 4 mm of its place in the first design.

| Zone | No slider | Sliders | Left out |
|---|---|---|---|
| Brows | 1.11 | 0.17 | 0.24 |
| Glabella | 1.12 | 0.23 | 0.31 |
| Forehead | 1.73 | 0.41 | 0.58 |
| Temples | 1.32 | 0.46 | 0.56 |
| Around the eyes | 0.77 | 0.18 | 0.24 |
| Top of the nose | 1.44 | 0.47 | 0.62 |
| Whole feature | 1.03 | 0.26 | 0.34 |

- The slider builds turn small triangles that no target turns, on 13 heads. About 80% of their corners are the split's new vertices.
  Smoothing each slider's field (`FIELD_SMOOTH`, 2 to 10 rounds) changes nothing, so the cause is not noise in the fields.
- `top_design.py` now has the jaw's guard: it first weights the vertices of each turned triangle toward the target, then pulls the
  values toward 0. 13 heads still need a pull of 10 to 50, and 7 heads keep 1 to 5 turned triangles at the strongest pull (Kenobi 35,
  with hair in his skin). The pull costs those heads 0.05 to 0.12 mm and shrinks their values to about 65%.
- The close-ups (`split/turned_sheet.jpg`: KOTOR, the fit, the target and the slider build, 24 mm across) show where they are. On Jedi
  Malek and comm_w_f, the fit's turned triangles lie along the crease above the upper lid, and the target and the sliders smooth them
  away. On Zez-Kai Ell, a spike of skin at the outer corner turns, in the fit, the target and the sliders alike. On pfhb02, the sliders
  turn 5 triangles under the lower lid, where the target has none, and a faint crease shows there.
- Open question for David: should the guard pull hard for 1 to 5 turned triangles near the opening, or should those heads keep their
  free values and the few triangles be fixed in the sliders' shape?

**David's answer, 2026-11-25 in the afternoon.** He could not see the turned triangles on the sheet. Close-ups 8 mm across
(`split/free8.jpg`: the target, the pulled build and the build with free values) show none of them either: they are under a millimetre
across, on the lid's edge, where the skin barely faces the camera. David agreed to drop the pull. `top_design.py` now solves every head's
values freely and only counts the turned triangles; `TURN_GUARD=1` brings the jaw's guard back. `split/design14s.npz` is the design with
free values. Faults are judged on pictures in viewer 2 (step 4). Zez-Kai Ell's outer corner goes on that list: with free values the edge
of the upper lid there sits a little differently from the target.

### Step 4, the top of the face in viewer 2, `?top=top14`, 2026-11-25 in the afternoon

`top_v4/top_package.py` packages link 8's openings and link 9's sliders for viewer 2, as `jaw_package.py` did for the jaw. It writes these files into
`hq/nose/data`:
- `eyes/page_top14.json` holds each head's eye values from link 8's builds (`link8/start6/<head>_values.json`). Those are the ten curve handles fitted to
  KOTOR's opening, and the eye position sliders that put the eyeball at KOTOR's centre.
- `eyes/sliders_top14.json` holds the eye sliders. Each range is widened to take every head's new value, for example Eye depth down to -10.
- `brow/sliders_top14.json`, `brow/page_top14.json` and `brow/split_top14.json` hold the 14 sliders of `split/design14s.npz` in place of today's 8 brow
  sliders. They are of kind "after". The shared shift is the fixed "Top base", which viewer 2 applies at 1 and does not list. The split's new vertices are
  in the jaw's split format.

Three sliders were renamed for the panel. Glabella depth and Glabella width became "Between the brows depth" and "Between the brows width". Upper lid
fullness became "Skin over the lid", because the eyes keep a slider of that name. The eyes' Upper lid fullness and Eye prominence stay for now, with each
head's values from link 8's builds (0 to 5.4 for Eye prominence). The 14 sliders were learned on top of those values. Removing them needs new fits from a
start with both at rest.

Viewer 2 (`hq/viewer2/sliders.js`, backup `sliders.js.bak-top14`) takes the temporary option `?top=<name>`, which loads these files. Its split loader now
takes a list of splits, the jaw's and then the brow's. 608 faces of the brow's split fall on triangles below the lower lids that the eyes' own finer
triangles already replace. Those faces are left out, and the page warns about them in the console. The pictures show no crack where the two meet.

The sheet `split/viewer2_top14.jpg` shows KOTOR and the new head in viewer 2's light, from the front, three quarters, in profile and close up, on eight
heads. Zez-Kai Ell's outer corner shows a small pinch in the close-up.

### The openings ranked against KOTOR's raw outline, and David's list, 2026-11-25 in the afternoon

Read against KOTOR's raw outline (`eye_read.py` without `EYE_CLEAN`, `$TMPDIR/top4/link8/c57h2/read_raw.json`), the new openings lie a median 0.17 mm
from KOTOR's, against 0.15 from the cleaned outline and 1.11 for today's openings. No head's opening is closer to KOTOR's today than in the new build.
The worst heads are the same either way: Canderous 0.70 mm, pmhc03 0.64, pfha02 0.44, comm_a_f 0.38, old_a_f 0.34 and comm_a_f2 0.34. So the cleaning
does not explain why pmhc03 looks different.
- pmhc03's two KOTOR eyes differ. The right one fits at 0.32 mm and the left one at 0.96 mm. The left one has a blunt, cut-off outer end. One curve
  serves both eyes, so it fits their average, and its Outer corner shape sits at the fit's limit of 3.
- Canderous's Lower lid depth sits at its lowest value, 0. His corners are low and his lower lid curves upward between them, which the curve cannot
  make, so his opening is 1.7 mm too wide.

David's list, to work through one item at a time:
1. Let Lower lid depth go below 0 ("the lower lid curves upward") and refit Canderous and any other head that wants it.
2. Keep the construction symmetric. Fit pmhc03's opening to his right eye only.
3. Count how many heads move Outer corner shape past 3 when it is free. A new slider is only worth it if it means something on several heads.
4. comm_a_f and comm_a_f2: their openings are about 0.6 mm too wide with no handle at a limit. Find why.
5. Bao-Dur and Zez-Kai Ell look as if their eyes look lower than KOTOR's.
6. Bastila's outer corner seen from the side. On ours a fold of skin wraps over the end of the eyeball. On KOTOR's the corner is open there, and the
   side of the eyeball nearly shows. This needs a measure, and probably a slider.

### Items 1 to 3, and each eye on its own handles, 2026-11-25 in the afternoon

- **Item 1.** `eye_handles.py` lets Lower lid depth go down to -10. Only Canderous uses it, and the shared curve gains just 0.03 mm.
- **Item 3.** With the corner shapes free up to 10 (`EYE_SHAPE_BOUND=10`), only pmhc03 goes past 3, for 0.01 mm. No head needs a slider for a
  blunter corner.
- **Item 2.** Both bad heads are asymmetric. Fitted to one eye at a time, each eye of Canderous and pmhc03 lies within 0.2 mm of KOTOR's outline.
  David asked to reproduce both eyes, with a toggle that splits each eye slider into a left and a right one.

**Each eye on its own handles.** `head_sliders` builds each eye on its own ten handles (`Maker::build_pair`). A curve slider whose measure is a
handle followed by " right" holds how much the right eye differs from the shared handle. At 0 the eyes are the same, and every head built
without those sliders is unchanged, byte for byte. `eye_handles.py` with `EYE_SPLIT=0.15` fits each eye on its own too. A head whose eyes come
0.15 mm or more closer on average gets its eyes split. The median head gains only 0.06 mm, which is the freedom of fitting one eye alone. Nine
heads are split (`link8/fitted_e`, built by `eye_ceiling` into `link8/start7`):

| Head | Gain | Shared curve, left / right eye (mm) | Split, left / right eye (mm) | Width against KOTOR, before / after |
|---|---|---|---|---|
| Canderous | 0.71 | 0.56 / 0.85 | 0.09 / 0.14 | +1.74 / +0.69 |
| pmhc03 | 0.62 | 0.96 / 0.32 | 0.14 / 0.16 | -0.36 / -0.62 |
| pfha02 | 0.36 | 0.41 / 0.47 | 0.18 / 0.20 | +0.27 / +0.21 |
| comm_a_f | 0.22 | 0.30 / 0.45 | 0.19 / 0.21 | +0.63 / +0.44 |
| pfhc02 | 0.22 | 0.32 / 0.27 | 0.18 / 0.13 | +0.24 / +0.23 |
| pmha04 | 0.22 | 0.30 / 0.22 | 0.16 / 0.15 | -1.10 / -1.14 |
| Zez-Kai Ell | 0.19 | 0.22 / 0.21 | 0.14 / 0.13 | +0.31 / -0.02 |
| comm_a_f2 | 0.19 | 0.30 / 0.37 | 0.20 / 0.23 | +0.61 / +0.53 |
| pmba01 | 0.16 | 0.22 / 0.17 | 0.12 / 0.10 | -0.91 / -0.94 |

The distances are read against KOTOR's raw outline, seen from the front.

The nine heads' brows were fitted again from their new openings (`link9/brow57e`, merged into `link9/brow57s`). The targets and the 14 sliders were
rebuilt on them (`link9/splite/design14s.npz`), with the same distances to KOTOR as before.

**A packaging bug, fixed.** The first `?top=top14` took the eye values from `link8/start6/<head>_values.json`. Those files keep today's curve handles,
because the fitted handles were only applied inside `eye_ceiling`. So viewer 2 showed each eyeball at KOTOR's centre with today's opening shape.
`top_package.py` now takes the handles from the fit (`<fitted dir>/<head>.json`) and the eye positions from the builds.

**Viewer 2.** The module was rebuilt (see the shared changes log). The eyes' set of `?top=top14` has ten more curve sliders, "<handle> (right eye)".
The Eyes tab has a "Both eyes the same" switch. When it is on, each handle moves both eyes. When it is off, each handle shows as "Left ..." and
"Right ...", and the right one moves the right eye alone. A head whose eyes are split loads with it off. Turning it on gives the right eye the left
eye's values. The sheet `link9/splite/eyes_split_sheet.jpg` shows KOTOR and the new build of six split heads.

### Item 4, the eyeballs that viewer 2 could not place, 2026-11-25 in the afternoon

comm_a_f and comm_a_f2 led to a fault on eight heads, all female: pfha05, pfha06, old_a_f, old_w_f, comm_a_f, pfha02, mod_hp_pfha01 and comm_a_f2.
Link 8 puts each eyeball at KOTOR's centre by solving Eye depth, Eye height, Eye spacing and Eyeball size (`eye_ceiling` with `EYE_BY_SLIDERS`). What
the sliders could not reach, it made up by moving the eyeball's ring of 8 vertices directly. That move exists only in the native build. Viewer 2 has
only the slider values, so on these heads its eyeball sat up to 3.5 mm too far forward and up to 1.4 mm too small in radius.

The sliders could not reach because Eye depth's keys end at -5.34 and Eyeball size's at 4.0, and a slider holds its last key's movement past it.
These heads need Eye depth from -5.6 to -10 and Eyeball size up to 6.5. A slider can now go on along its last two keys' line (`Slider::extend`), set
only on those two sliders in `eyes/sliders_top14.json`. Solved again with it (`EYE_EXTEND`, `link8/start8`), the eyeball lands within 0.2 to 1.0 mm of
KOTOR's on all eight heads, against 2.8 to 7.1 mm before, with the same slider values. The skin round the eyes now follows the eyeball and moves up
to 12 mm against the earlier builds. The eight heads' brows were fitted again (`link9/brow57f`, merged into `link9/brow57t`), and the targets and the
14 sliders rebuilt on them (`link9/splitf/design14s.npz`, the same distances as before). Viewer 2's opening edge now matches the native build within
0.1 mm at the median.

Against KOTOR's raw outline, comm_a_f goes from 0.38 to 0.21 mm and comm_a_f2 from 0.34 to 0.22 (both also split). Their openings stay 0.44 and
0.53 mm too wide, at the corners' tips. In the pictures (`link9/splitf/eyes_extended_sheet.jpg`: comm_a_f, comm_a_f2, pfha05 and old_w_f, KOTOR and new,
front and three quarters) our openings are smooth almonds where KOTOR's are angular, with a puffier lower lid on these heads. old_w_f stays 1.3 mm too
wide.

### Item 6, the outer corner seen from the side, first round, 2026-11-25 in the afternoon

David skipped item 5: Bao-Dur and Zez-Kai Ell look right to him after the eye changes above.

`eye_read.py`'s `outer_depth` (the outer corner's depth behind its eyeball's centre over the last 4 mm, ours minus KOTOR's, positive when ours is
further forward) shows the fold David saw. Bastila's (`p_bastilah`) is +1.7 mm. Over the heads the median is +0.7 mm and the 90th percentile +2.3 mm,
with pmhc01 +3.6 and n_dorakh +3.4.

The construction keeps the opening's edge on the eyeball's surface and makes the skin rise from it. A new eleventh handle, "Outer corner tuck"
(`head_eye_curve::curve::HANDLES`, `Target::tuck`), sinks the edge, the layers under it and the first layer outside it behind the eyeball's surface by
that many mm at the outer tip. It fades out over the last quarter of each arch (`TUCK_FADE`), and it lowers the height floor there by the same amount.
At 0 it changes nothing: comm_a_f, pfha02 and pfha05 build byte for byte as before. It is in the native build only. Viewer 2's module was not rebuilt.

Every head was built with the tuck at 0 (`link8/start9_e`) and at 2 mm (`link8/start9_t2`):
- The corner's depth moves by a median 0.48 mm per mm of tuck, and the wrong way on a tenth of the eyes. Bastila's left eye goes from +0.99 to +1.24.
- The distance to KOTOR's outline from the front goes from 0.163 to 0.184 mm.
- In the pictures (`link9/splitf/tuck_sheet.jpg`: Bastila, pmhc01 and n_dorakh in profile and three quarters, KOTOR, tuck 0 and tuck 2 mm), 2 mm
  of tuck changes little. What hides the eyeball's side on ours is a wall of skin round the opening: the construction makes the skin rise at least
  0.5 mm per mm from the edge (`RISE`, `PIN_RISE`), and at the outer corner that wall faces sideways. KOTOR's skin there runs flush or behind.

**Round two.** David saw the same wall and asked for round two. The tuck now also shrinks the skin's rise from the edge near the outer corner, by the
tuck's share (1 at the tip): the first layer's `PIN_RISE` and the height floor's `RISE`. At 0 it still changes nothing. With 2 mm of tuck, the corner's
depth against KOTOR's barely differs from round one (pmhc01 +2.07 and +1.77, n_dorakh +1.69 and +2.07, Bastila +1.20 and +1.27, against +4.0, +3.4,
+3.4, +3.4, +1.0 and +1.8 at 0). In the pictures (`link9/splitf/tuck_sheet2.jpg`: KOTOR, tuck 0, round one and round two, profile and three quarters)
the three builds look almost the same. In profile the clearer difference from KOTOR is that KOTOR's eyeball stands out ahead of the skin round it,
while ours sits back in the skin on every side. That matches link 4's reading that our eyeballs sit 1.7 mm further back behind the top of the opening
than KOTOR's on 84% of the heads. Two rounds are done, so this goes back to David.

### Item 6, looking for a measure, 2026-11-25 in the afternoon

David: tuck 0 looks better than either round, so the tuck stays at 0 and gets no slider for now. To his eye the fix is to pull the skin back at the
outer corner. He agreed to measure first. Bastila is read on her right eye, which KOTOR's modelled hair does not hide.

The pictures (`link9/splitf/bastila_right_side.jpg`, viewer 2 with `?top=top14`, in profile and at 60 degrees) show the fault plainly on Bastila's right
eye and on pmhc01: KOTOR's eyeball shows a wedge to the side past the outer corner, and ours shows less, with skin over its end. Four readings were
tried. None is proven yet:
- `protrude.py`, the eyeball area that shows from the side by casting rays from points on the eyeball. As area or as projected area it reads Bastila's
  right eye about the same as KOTOR's (69 against 75 mm²), because it also counts the eyeball seen through the front of the opening. Counting only the
  part outward of KOTOR's corner tip gives 0 on KOTOR's heads, since KOTOR's skin hides everything past its tip.
- `corner_skin.py`, the skin's depth 2 to 8 mm outward of KOTOR's outer corner, ours minus KOTOR's. On the builds with the new openings and no brow
  sliders, the median is -0.76 mm, with 10 heads more than 1 mm forward (pmhc01 +3.3, Bastila +1.0). On the slider builds the median is +0.17 mm and
  3 heads are more than 1 mm forward. Bastila reads +0.61 mm on her right eye and +1.16 on her left, pmhc01 +1.8 and -0.1. The targets read the same
  (median +0.13). The fit does not pull the skin within 4 mm of the opening (`CEILING_PULL_FROM=4`), so the targets keep that skin where the start had it.
- `side_pixels.py`, the eyeball's pixels in viewer 2's side shots, ours over KOTOR's. On close shots it flags Bastila (0.77 in profile, 0.70 at 60
  degrees) and pmhc01 (0.76). On shots of all 56 heads at the usual distance (`link9s/side`) each eyeball is only a few dozen pixels, and KOTOR's
  modelled hair and the light on one side swing the counts from 0.3 to 5 (`link9/splitf/side_extremes.jpg`). It needs close shots centred on each eye,
  and heads with hair over the eye left out, before it can be trusted.

### Item 6, option 1, the fit pulls the outer corner, 2026-11-25 in the afternoon

David chose to let the brow fit pull the skin at the outer corner. `top_ceiling` takes `CEILING_PULL_CORNER=<mm>`: the skin within that distance of
each opening's outer corner (the edge vertex furthest from the middle on the base head) is pulled onto KOTOR's even inside `CEILING_PULL_FROM` and
behind the eyeball's centre. KOTOR's skin near the corner counts as skin under its painted liner and lashes, and is kept although the front view
cannot see it. `CEILING_DEBUG` prints how many corner vertices are pulled (28 on Bastila at 6 mm).

Six heads, the skin's depth 2 to 8 mm outward of KOTOR's corner on the raw fit (`corner_skin.py`, ours minus KOTOR's, left / right, mm):

| Fit | Bastila | pmhc01 | Jedi Malek | Canderous | pmha02 | comm_w_f |
|---|---|---|---|---|---|---|
| As today | +0.56 / +0.51 | +0.72 / +0.35 | -0.59 / -0.63 | +0.13 / -0.55 | +0.84 / +0.51 | +0.35 / +0.34 |
| Corner pulled, 6 mm | +0.56 / +0.51 | +0.71 / +0.35 | -0.56 / -0.49 | -0.00 / -0.67 | +0.84 / +0.51 | +0.18 / +0.18 |
| Corner pulled, 10 mm | +0.40 / +0.33 | +0.44 / +0.15 | -0.41 / -0.34 | +0.09 / -0.53 | +0.53 / +0.45 | +0.33 / +0.27 |

At 10 mm the turned triangles grow (pmhc01 from 5 to 37, pmha02 from 9 to 15, Bastila from 0 to 9). The raw fits already read only about +0.5 mm
on Bastila, while the pictures show a plain difference, so this reading may not be what the eye sees either. Two rounds are done, and this goes back
to David. The option is off unless set.

### David's marks on the outer corner, 2026-11-25 in the afternoon

A marking page (https://claude.ai/artifact/6Vnj9mcD3jXdFE2MrXaSmU, close shots of Bastila's right eye and pmhc01's left eye in viewer 2, KOTOR and new,
in profile, at 60 degrees and near the front) lets David click where KOTOR and ours differ. His marks, all in profile:
- Bastila: on ours, "Skin covers the eyeball", "the skin folds and so hides the corner"; on KOTOR, "The corner's tip", at about the same place, a
  little further back.
- pmhc01: on ours, "Skin covers the eyeball", "not as bad as Bastila's"; on KOTOR, "The corner's tip", further back (about 30 pixels of 560).
So the fault is that seen from the side, KOTOR's opening shows its outer tip, while on ours a fold of skin in front of the corner hides it. The
reading to build: seen from the side, how far back the opening's edge stays in sight.

**The reading.** `top_v4/corner_white.py` reads viewer 2's side shots, aimed at each eyeball with `eyeCloseUp(0.12, yaw, 0, side)` so that every eye
is framed alike (`link9s/side2`, all 56 heads, each eye in profile and at 60 degrees, `?top=top14`, `eyes=shape`). It finds where the eyeball's white
ends toward the back of the head, and gives how many pixels further forward ours ends than KOTOR's in a picture 560 pixels wide. It matches David's
marks: Bastila's right eye reads +28 and pmhc01's left eye +30. A ray reading in 3D (`corner_view.py`) did not: it read pmhc01 the wrong way round.

| View | Median | 10th percentile | 90th percentile | Eyes over 15 px |
|---|---|---|---|---|
| Left eye, profile | +4 | -9 | +22 | 10 of 51 |
| Right eye, profile | +10 | -13 | +29 | 19 of 54 |
| Left eye, 60 degrees | +2 | -11 | +21 | 12 of 55 |
| Right eye, 60 degrees | +0 | -18 | +20 | 11 of 56 |

The worst in profile are pfhc02 (+45), pmha02's left eye, old_b_f, old_w_f, comm_a_m, pmhc01's left eye, old_a_m and pmhc04 (+29 to +34). The
sheet `link9/splitf/corner_white_ranking.jpg` shows those eight next to four eyes reading +1: on the eight, KOTOR's white runs back to a sharp point
and ours ends rounder and further forward under the skin; on the four the two look alike. The most negative readings (pfhb02, mod_tcs_bastila,
n_daraalah, mod_exile_canon, Bastila's left eye) are KOTOR heads with hair modelled over the eye, which hides KOTOR's eyeball.

### Item 6, the press, and the cause upstream, 2026-11-25 in the afternoon

A twelfth handle, "Outer corner skin" (`curve::HANDLES`, `Target::press`, `PRESS_REACH` 6 mm), presses the skin outside the opening toward the
eyeball round the outer tip. At 0 it changes nothing. At 2 and 4 mm it moves the skin up to 3.3 mm on about 80 vertices, but the eyeball's white
ends at the same place on all nine heads tried (`link9/splitf/press_shots/sheet.jpg`: Bastila and old_a_m, KOTOR, press 0 and press 4 mm). The
pictures show why: KOTOR's opening runs much further back round the side of the eyeball than ours. Our opening ends too early; no skin beside it
hides it. The earlier section "The corners seen from the side" already measured this: moving KOTOR's outline straight back onto our eyeball's front
(today's targets) matches the front view but brings the outer corner about 3 mm too far forward, and moving it toward the eyeball's centre
(`EYE_PROJECT=radial`) keeps the corners' depth but left the opening 0.9 mm too narrow from the front, because our skin wraps over the eyeball near
the corners where KOTOR's opening goes on. KOTOR's opening lies at 0.93 to 0.95 of its own eyeball's radius, so its skin passes behind the eyeball
there.

Also found: pmhc01's fold comes mostly from the brow sliders. Built with the eye's construction only, his left eye reads -4 px, and +30 with the
14 sliders. Bastila's fold is there without them (+32 and +28).

## Handoff, written on 2026-11-25 in the afternoon for the next conversation

This replaces the handoff above. A fresh conversation reads this note's sections from "Steps 1 to 3 on the split mesh" on, then carries on from
"What to do next" below. It works in David's main session, runs two rounds of fixes at most between David's looks, shows pictures for every claim
about looks, writes plain sentences as the project's CLAUDE.md asks, and never pushes. Past about 600,000 tokens it brings this note up to date.

### Where things are

- **Viewer 2** shows the new top of the face with `?top=top14`, for example http://127.0.0.1:8765/viewer2/index.html?head=pmhc03&top=top14. The
  default without the option is unchanged, byte for byte. The files are `hq/nose/data/eyes/{sliders,page}_top14.json` and
  `hq/nose/data/brow/{sliders,page,split}_top14.json`, written by `top_v4/top_package.py <design.npz> <start values dir> <fitted dir> <data> top14`
  with `JAW_SPLIT=<fits>`. `hq/viewer2/sliders.js` loads them (`TOP_SET`), takes a list of splits (the jaw's, then the brow's; 608 brow faces fall
  on the eyes' finer triangles below the lower lids and are left out), and has the Eyes tab's "Both eyes the same" switch. Backups:
  `sliders.js.bak-top14` (before the option) and `sliders.js.bak-eyesplit` (before the switch).
- **The wasm module** `hq/wasm/curve/head_sliders` was rebuilt twice today (SLIDERS_MODULE_VER "53"). Build it with the scratchpad script's
  recipe: toolchain `~/.rustup/toolchains/1.98.1-aarch64-apple-darwin` first on the PATH, `CARGO_TARGET_DIR=target-wasm cargo build --offline
  --release -p head_sliders --lib --target wasm32-unknown-unknown`, then `~/.claude/tools/likeness-fit/sliders/bin-tools/bin/wasm-bindgen --target web
  --no-typescript`. Check every rebuild by building pmha02, Bastila and pmhc03 with `jaw_v4/v2build.mjs` before and after (byte for byte the same
  without `?top=`). The module before today is in `~/.claude/tools/likeness-fit-data/backups/wasm_curve_head_sliders_before_eye_split_2026-11-25/`.
  Every change is in `kjk-slider-kit-shared-changes.md`. The module does not yet carry the "Outer corner tuck" and "Outer corner skin" handles
  (native only, both 0 everywhere).
- **Rust, native**: `head_eye_curve` has `Maker::build_pair` (each eye on its own handles), `Target::tuck` and `Target::press` (handles 11 and 12,
  0 by default), `HANDLES` of 12. `head_sliders` has `set::RIGHT` (" right"), `set::N_HANDLES`, `Slider::extend` (go on past the end keys).
  `eye_ceiling` takes `EYE_EXTEND="Eye depth,Eyeball size"`. `top_ceiling` takes `CEILING_PULL_CORNER=<mm>` and `CEILING_DEBUG`. Build with
  `CARGO_TARGET_DIR=target-nosetip` and `DYLD_FALLBACK_LIBRARY_PATH=<toolchain>/lib`.
- **The current chain**, in `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`:
  - `link8/fitted_e_copy/` the handles per head (nine heads split: Canderous, pmhc03, pfha02, comm_a_f, pfhc02, pmha04, Zez-Kai Ell, comm_a_f2,
    pmba01), from `eye_handles.py` with `EYE_SPLIT=0.15` on `link8/targets_c2` (front projection) and the eyeballs of `$TMPDIR/top4/link8/c57h2`.
  - `link8/start8bin/` the 4,750-position builds with the new openings and the eyes placed with `EYE_EXTEND` (all 56 heads), `link8/start8v/` their
    slider values.
  - `link9/brow57t/` the brow fits from those builds (8,275 vertices, `split1_parents.json`, `flags.json`).
  - `link9/targets_sf/` the targets (`targets.py` with `UNTANGLE=3`), `design14s.npz` the 14 sliders (free values, `top_design.py`), `b14/` each
    head's slider build. `link9/splitf/design14s.npz` is the same design.
  - The scratch folder `$TMPDIR/top4` (links `k0`, `k1all`, `k2all`, `lm.json`, `today/`, `link8/values`, `link8/kballs_rim`, `link8/targets_c2`)
    is still there; it is not durable.
- **Readings added today**: `top_v4/turned.py` (turned triangles, slivers apart), `corner_white.py` (the outer corner from the side, proven on
  David's marks, needs viewer 2 shots from `eyeCloseUp(0.12, yaw, 0, side)`), `corner_skin.py`, `protrude.py`, `corner_view.py` and `side_pixels.py`
  (tried, not proven; do not use them to judge). `eye_read.py` reads the openings (without `EYE_CLEAN` against KOTOR's raw outline).
- **The marking page** https://claude.ai/artifact/6Vnj9mcD3jXdFE2MrXaSmU holds David's marks (collection `marks`), and can take new pictures for
  his next marks (files under `img/`, `<head>_<view>_<kotor|ours>.jpg`; the page's head and view lists are at the top of its script).

### What is decided, 2026-11-25 in the afternoon

- The pull guard against turned triangles is off: the turned triangles on the split mesh cannot be seen. `TURN_GUARD=1` brings it back.
- Each eye may have its own ten handles. A head is split when both eyes come 0.15 mm closer on average. Viewer 2 shows "Left ..." and "Right ..."
  sliders when "Both eyes the same" is off; a player may turn it off on any head.
- Lower lid depth may go below 0. No new slider for blunter corners: only pmhc03 wanted one, by 0.01 mm.
- Eye depth and Eyeball size go on past their end keys, so the eyeballs reach KOTOR's centres in viewer 2 too.
- Bao-Dur's and Zez-Kai Ell's gaze is fine now (item 5 closed).
- The outer corner tuck stays at 0: David found tuck 0 better looking than either round.
- The outer corner is judged by `corner_white.py` and by eye from the side.

### What to do next

1. **The outer corner, the fix David wants to test.** Lay KOTOR's outline toward the eyeball's centre (`eye_target.py` with `EYE_PROJECT=radial`,
   probably with `EYE_CLEAN=9` as today) so the outer corner keeps its depth round the side, and let the skin near the corners pass slightly
   behind the eyeball as KOTOR's does (the tuck, `Target::tuck`, now with the corner in the right place), so the opening is not narrowed by our
   skin wrapping over it. Refit the handles (`eye_handles.py`, with `EYE_SPLIT=0.15`), build with `eye_ceiling` (`EYE_EXTEND`, `EYE_BY_SLIDERS`,
   `EYE_BALLS=$TMPDIR/top4/link8/kballs_rim`, `EYE_VALUES=$TMPDIR/top4/link8/values`), and judge on a few heads first: Bastila's right eye, old_a_m,
   pmhc04, old_b_f, pfhc02 and two heads that read well (pmba01, Bao-Dur). Read `corner_white.py` on viewer 2 shots of the native builds (the
   `pre` injection of `top_v4/eyejob.py` with `eyeCloseUp` views, as in `$TMPDIR/top4/link9s/press/jobs.json`) and `eye_read.py` for the front
   match together, and show David the side and front pictures. The front view matched to 0.17 mm today; any loss there must be shown too.
2. If it works, redo the chain on all heads: openings, the brow fits (`top_ceiling` with the settings in "Steps 1 to 3", from the new builds),
   `targets.py`, `top_design.py`, `top_package.py`, and give the tuck a slider with a right-eye version if heads need different amounts.
3. **pmhc01's fold from the sliders.** Look at what the 14 sliders' targets do round his outer corner (+30 px with them, -4 without).
4. Older open items: the puffy lower lid on the heads with large eyeballs (comm_a_f and the others of item 4), old_w_f's opening 1.3 mm too
   wide, Jolee's crumpled skin next to the opening, the lid's stand-off, and Eye depth against Eyeball size on pfha05 and comm_a_f. Upper lid
   fullness and Eye prominence still hold link 8's values under the 14 sliders; removing them needs fits from a start with both at rest.

### Item 6, KOTOR's outline toward the eyeball's centre, 2026-11-25 in the evening

Step 1 of the last handoff was tried on nine heads (Bastila, old_a_m, pmhc04, old_b_f, pfhc02, pmhc01, pmha02, pmba01 and Bao-Dur). KOTOR's
outline was laid toward each eyeball's centre (`eye_target.py` with `EYE_PROJECT=radial` and `EYE_CLEAN=9`, on the eyeballs of
`link8/start9_e`), the handles were fitted to it (`EYE_SPLIT=0.15`, `link8/fitted_rad`), and each head was built with the tuck at 0, 1 and
2 mm (`link8/start12_rad`, `start12_rad_t1`, `start12_rad_t2`).

- From the front, the openings lie 0.26 to 0.63 mm from KOTOR's raw outline, against 0.10 to 0.20 mm with today's curves. They are about
  0.6 mm narrower. pmhc01 goes wrong: 1.2 mm off and 3 to 4 mm too wide.
- From the side, `corner_white.py` barely moves. The worst eyes gain a few pixels (pfhc02's left eye from +19 to +9, pmha02's left eye from
  +44 to +35, Bastila's right eye from +32 to +29). The tuck changes nothing, and at 2 mm it raises a bump under pmha02's eye.
- The pictures are `link9/splitf/radial/sheet_side.jpg` (KOTOR, today, radial, radial with 2 mm of tuck) and `bas_zoom.png`.

**Why the opening is not the cause.** On Bastila's right eye the radial build puts the opening's outer tip where KOTOR's is, within 0.1 mm
across and in depth, and the eyeball's white still ends 3 mm further forward. Rays cast from the eyeball toward a camera at the side
(`radial/occl.py`) show that every eyeball point within 3 mm of the tip is hidden. Most of them are hidden by skin about 6 mm further out,
at the same height and depth as the tip. Horizontal cuts at the height of KOTOR's corner (`radial/xsec.png`, drawn by `radial/xsec.py`)
show that skin. Right beside our outer tip the skin rises into a ridge 3 to 4 mm in front of the tip, within 2 to 4 mm of it. KOTOR's skin
there runs flat or falls back, and its ridge, where it has one, sits 1.5 to 3 mm further back and further out:

| Head, eye | Ridge beside the tip, ours (mm forward of the tip) | KOTOR's skin at the same place |
|---|---|---|
| Bastila, right | +3.8 at 3 mm out | -1.0 at 3 mm out, its ridge +1.8 at 4 mm out |
| pfhc02, right | +3.2 at 3 mm out | +0.3, flat to 6 mm out |
| pmha02, left | +2.2 at 2.5 mm out | +0.7 |

That ridge lies inside the 4 mm round the opening that the brow fit does not pull (`CEILING_PULL_FROM=4`), so it comes from the eye's
construction. It is the "skin that covers the eyeball" David marked. The next fix is to lay the skin within about 5 mm outward of the outer
tip onto KOTOR's depth, and to check it with `corner_white.py` and the cuts. The radial outline is not needed for it, so today's curves
stay.

### Item 6, the ridge beside the outer corner laid on KOTOR's skin, 2026-11-25 in the evening

David said to try the fix. `link9/splitf/ridge/corner_flat.py` is a test on the native builds of today's curves (`link8/start9_e`), not yet a
construction. It takes our skin within 6 mm of each opening's outer tip, on its outer side and off the eyeball, and moves it along the depth onto
KOTOR's skin, fully within 3 mm and fading out at 6 mm. A move over 5 mm is refused, which leaves pmhc04 and pmba01's left eye unchanged (their
tips read wrong there). `SMOOTH=<rounds>` blurs the move over the skin round the patch, keeping its size. Builds in `link8/start13_flat` (moved
as is) and `link8/start13_smooth` (8 rounds, also kept in `ridge/builds_smoothed`).

`corner_white.py` on viewer 2's close shots, pixels our white ends further forward than KOTOR's (today, laid on KOTOR, smoothed):

| Eye | Today | Laid on KOTOR | Smoothed |
|---|---|---|---|
| Bastila, right, profile | +32 | +18 | +11 |
| old_a_m, right, profile | +36 | +24 | +24 |
| pfhc02, right, profile | +40 | +20 | +24 |
| pmha02, right, profile | +11 | -4 | +9 |
| pmha02, right, 60 degrees | +20 | +9 | +20 |
| old_a_m, right, 60 degrees | +18 | +12 | +12 |
| pfhc02, left, profile | +19 | +19 | +19 |
| pmha02, left, profile | +44 | +44 | +41 |
| pmhc04, right, profile | +30 | +30 | +30 (not moved) |

- On the right eyes the white now runs further back, toward KOTOR's sharp tip. Laid on KOTOR as is, the skin beside the corner crumples, because
  each vertex lands on a different flat triangle of KOTOR's. Smoothed, the crumples mostly go (`ridge/sheet_side2.jpg`: KOTOR, today, laid on
  KOTOR, smoothed, in profile).
- The left eyes do not change, although the cuts (`ridge/xsec.png`) show their ridge laid on KOTOR's skin as well. On them the white ends at our
  opening's own end, under the upper lid's overhang (pmha02's left eye), so the left eyes have a second cause.
- Two rounds are done, so this goes to David.

### Item 6 parked, 2026-11-25 in the evening

David looked at the smoothed build: the skin beside the outer corner is torn into folds, and the eye is destroyed. He parked the outer corner
seen from the side, so that it does not eat more days. Where it stands:
- The fault is real and measured. `corner_white.py` reads it on viewer 2's close shots and matches David's marks. The other readings
  (`corner_skin.py`, `protrude.py`, `corner_view.py`, `side_pixels.py`) are not proven.
- Tried without success, each with its pictures above: the tuck (`Target::tuck`, two rounds), the press (`Target::press`), the brow fit
  pulling the corner (`CEILING_PULL_CORNER`), KOTOR's outline laid toward the eyeball's centre (`EYE_PROJECT=radial`, worse from the front
  and no gain from the side), and the skin beside the tip laid on KOTOR's (better reading on the right eyes, but it tears the skin).
- What is known of the cause. On the right eyes, a ridge of skin 2 to 4 mm beside the outer tip stands 2 to 4 mm in front of it and hides the
  end of the eyeball from the side (`radial/occl.py`, `radial/xsec.png`). On the left eyes, the opening itself ends early under the upper lid's
  overhang. A clean fix would shape that skin inside the eye's construction, not move vertices afterwards.
- Left in the code: the tuck and the press stay as handles 11 and 12 at 0, native only, which builds every head as before. `corner_flat.py`
  stays in the scratch folder `link9/splitf/ridge/` only.
- The radial outline is not used. Today's curves (`link8/fitted_e_copy`) stay.

## Link 9, the old eye sliders removed, 2026-11-25 in the evening

Upper lid fullness and Eye prominence still held today's values under the 14 sliders (Upper lid fullness -2.0 to 4.5, Eye prominence 0 to
5.4, Jedi Malek 5.4 and pmha02 4.4). The chain was run again on all 56 heads with both at 0:
- `link8/values_rest` and `link8/fitted_rest`: today's values and the fitted handles (`fitted_e`) with both sliders at 0.
- `link8/start14` (builds, `eye_ceiling` with `EYE_EXTEND`, `EYE_BY_SLIDERS`, `EYE_BALLS=link8/kballs_rim`), `start14bin`, `start14v`. The
  openings do not move: 0.16 mm from KOTOR's raw outline at the median, as before, and no eye changes by more than 0.03 mm.
- `link9/brow57r`, the brow fits with the settings of "Steps 1 to 3" (5 minutes). The split's parents file is the same as before.
- `link9/targets_sr`, the targets (`UNTANGLE=3`). Turned triangles left: 1 to 4 on seven heads, as before.
- `link9/splitr/design14s.npz`, the 14 sliders. No head needs a pull.

| Zone | Sliders, before | Sliders, old eye sliders at rest | Head left out, before / at rest |
|---|---|---|---|
| Brows | 0.16 | 0.17 | 0.24 / 0.24 |
| Glabella | 0.20 | 0.21 | 0.28 / 0.29 |
| Forehead | 0.41 | 0.44 | 0.58 / 0.59 |
| Temples | 0.46 | 0.44 | 0.57 / 0.57 |
| Around the eyes | 0.19 | 0.19 | 0.24 / 0.24 |
| Top of the nose | 0.44 | 0.46 | 0.61 / 0.62 |
| Whole feature | 0.26 | 0.27 | 0.35 / 0.36 |

`top_package.py` now leaves both sliders out of the eyes' set (`GONE`) and checks that the builds and fits have them at 0. It wrote
`?top=top14r` (`hq/nose/data/eyes/*_top14r.json`, `brow/*_top14r.json`); `?top=top14` is unchanged. In viewer 2 the heads move a median 0
mm between the two. On heads that had Eye prominence high, some vertices move up to 15 mm, but those are the 28 to 36 vertices inside
the eyeball (0.92 of its radius), which the eyeball hides. Most of the skin that moves slides along the surface. Off the old surface, the
moved skin of Jedi Malek and pmha02 sits a median 0.8 mm, and a tenth of it 3.3 to 4.9 mm. The pictures (`link9/splitr/sheet_a.jpg` and `sheet_b.jpg`: KOTOR, the old set and the new one, from the
front, three quarters and in profile, on Jedi Malek, pmha02, pmhc04, Jolee, Bastila and pfha05) show small changes: pmha02 and pfha05 lose
part of the dark line over the upper lid.

### The crease where the nose meets the brow comes back through the sliders, 2026-11-25 in the evening

David saw pmha02's crease where the nose meets the brow in viewer 2 again, although its KOTOR head has none. `nasion.py` now reads only the
heads that viewer 2 builds were made for. The sliders' own builds are written in the targets' frame by `link9/splitr/sbuild.py` (copied
from the scratchpad) so that `nasion.py` reads them on the split mesh. The sharpest bend over the top of the nose, in degrees:

| Head | Today | Target with the top 20 mm of the nose free (approved) | Target now | 14 sliders, old set | 14 sliders, new set |
|---|---|---|---|---|---|
| pmha02 | 32.9 | 18.9 | 16.9 | 32.2 | 32.5 |
| mod_kyle_katarn | | | 16.1 | | 32.1 |
| pmba01 | 33.7 | 51.9 | 40.9 | 48.2 | 48.3 |
| Jedi Malek | 30.7 | 36.4 | 32.1 | 45.3 | 38.6 |

- The targets keep the fix, and viewer 2 matches the sliders' build within 0.2 mm there. So the sliders bring the crease back, in the old set
  as in the new one. Removing the old eye sliders did not cause it.
- At pmha02's crease (3 mm from the middle, 4.4 mm above the eyes' line), the target slides the skin down by 1.15 mm and back by 0.46 mm
  against the start. The 14 sliders give 0.47 and 0.38.
- A fifteenth learned slider (`top_design.py` with `EXTRA_HANDLES`, a handle at 0/4, 3/2 or 0/0 mm, forward) leaves pmha02 at 27.5 to 32.6.
- A hand-shaped bump at the top of the nose, moving down and forward, its two values solved per head (`blend.py`, radius 6 to 10 mm),
  leaves pmha02 at 27.5 to 30.3 and mod_kyle_katarn at 31.
- The crease is in the start already (today's pmha02 reads 33 against a median of 19 over the heads). Where it comes from in the start is not checked yet: pmha02's own nose sliders are the likely cause. The
  fit removes it by moving the nose's top, which no slider shared across heads repeats. Two rounds are done, so this goes to David.

**Option 1, where the crease comes from, 2026-11-25 in the evening.** `jaw_v4/v2build.mjs` now takes slider names in `REST` too. Built in
viewer 2 with today's sliders, pmha02's crease reads 32.9 degrees, 17.2 with the nose's sliders at rest and 34.6 with the brow's at rest.
It comes from the nose's root sliders (Root place +3.5, Root height -6.9, Root dip +4.8 on pmha02), which work together: Root place alone at
rest gives 23.6, Root height alone 68.7. Their push is not cut off at the nose zone's edge. It reaches 6 to 7 mm from 2 to 8 mm above the
eyes' line and fades to 0.5 mm by 16 mm.
- The 14 sliders' miss over the top of the nose cannot be told from the three root values: predicted from them with the head left out,
  the miss goes from 0.54 to 0.56 mm. mod_kyle_katarn has the same crease with quite different root values. So widening the root sliders
  upward is not the fix.
- A relaxation of the skin along its normal in a band where the nose meets the brow (`splitr/relax.py`, within 14 mm of the middle, 4 mm
  below to 14 mm above the eyes' line, 15 rounds) brings every head within 10 degrees of its target: pmha02 21.6, mod_kyle_katarn 20.9,
  against 16.9 and 16.1 in the targets. Jolee and pmba01 go 4 to 8 degrees softer than their targets. The band moves 0.11 mm further from
  the targets. But in viewer 2 (`splitr/relax_sheet.jpg`: KOTOR, the 14 sliders and relaxed, on pmha02, mod_kyle_katarn, Jolee and pmba01)
  pmha02 barely changes, and mod_kyle_katarn shows ripples, because only the 4,553 merged vertices were moved and the split's new vertices
  were left at their parents' midpoints. Two rounds are done, so this goes to David.

### The eyes looking up, 2026-11-25 in the evening

David saw pmhc04's and pmhc01's eyes looking up at the sky in `?top=top14r`. `?top=top14` does it too, so the old eye sliders are not the
cause. Each head's eye texture (`eye_texture.py`, recovered into `link9/gaze/eye_texture_found.py`) is KOTOR's eye seen from the front round
KOTOR's eye centre, drawn at the scale of the eyeball's radius when it was baked. Viewer 2 lays it on the eyeball's front. Link 8 moved each
eyeball to KOTOR's eye centre and changed its radius (pmhc04's left from 11.8 to 11.0 mm), so the painted iris moved and shrank with it.
- Viewer 2 now reads the texture at the old radius round the new centre when `?top=` is on (`eyes/oldballs_top14r.json`, see the shared
  changes log). The live paint, which paints its iris for the new eyeballs, is left as it is.
- `top_v4/gaze3d.mjs` finds each iris in 3D: KOTOR's from a circle fitted to its eye texture (`link9/gaze/irisfit.py`, OpenCV's Hough
  circles), carried onto its eyeball through the texture coordinates (`GAZE_UV`), and ours the same way. After the change, our iris centres lie
  within about 1 mm of KOTOR's on six heads (pmhc01 0.14 and 0.35 mm higher). The circle fit fails on the small textures of pmhc04, n_hussef
  and old_a_f. The darkest-spot reading tried first is pulled by painted shading and is not used.
- `top_v4/gaze.py`, a reading from the pictures, failed to find the iris from colour and is not used.
- The pictures are `link9/gaze/gaze_fixed_sheet.jpg` (KOTOR, today, and the new top of the face with the fix, from the front).

### The inverted V seen from the front, and five more sliders, 2026-11-25 in the evening

David: the profiles are mostly fine; what distracts is an inverted V from the top of the nose to the inner corners of the eyes, seen from
the front. He asked to iterate until it is fixed or a dead end is reached, without stopping to offer options.

**The reading.** `top_v4/vfront.py` samples the front of the skin on a 1 mm grid from the middle to 16 mm out, 12 mm below to 8 mm above the
eyes' line. The sideways tilt does not show the V (pmha02's sliders read 32.5 degrees along the line to the inner corner, KOTOR 31.4). With
`VF_DOWN=1` it reads the downward tilt, and the V is the border between the skin facing down (the brow's underside) and the skin facing up
(the nose and the cheek): on KOTOR's pmha02 it runs straight across, on ours it rises toward the bridge (`split19/vfd_maps.png`). The reading
is how much higher that border sits at the bridge (2 to 6 mm out) than near the inner corners (11 to 15 mm out). KOTOR's pmha02 reads 1.8 mm,
its target 2.9, the 14 sliders 5.2. Over the heads, 8 are more than 2 mm above KOTOR with the 14 sliders, against 3 for the targets.

**Where it comes from.** Side cuts (`split19/vcuts.png`) show our skin 1 to 1.5 mm in front of KOTOR's between 4 and 8 mm out, from 5 mm below
to 2 mm above the eyes' line. `top14t`, a test set with one slider per head that holds that head's miss, shows the targets themselves in
viewer 2: pmha02's target has a much weaker V than its 14 sliders, so the sliders miss the target there. The miss (`split19/vdiff.png`) is a
broad arch 1 to 2 mm deep over the top of the nose and the skin beside it.

**Tried.** Handles at the bridge alone (0/-6, 6/-6, both: pmha02 V 5.2 to 3.8 or 3.9, `top16`), main patterns of the zone's miss as extra
sliders (`resmode.py`: the miss falls from 0.52 to 0.33 mm but the V barely moves), and a relaxation of the band (earlier section).

**The fix.** `split19/hsearch.py` searches handle places greedily: a grid from the middle to 12 mm out and 10 mm below to 5 mm above the eyes'
line, moving forward or up, scored by the miss over that zone (median plus 90th percentile, design runs take 2.4 seconds). Five handles were
kept, all named in `top_package.py`:

| Slider | Handle (mm out, mm up, axis) |
|---|---|
| Inner corner skin height | 9, -1, up |
| Inner corner hollow | 12, -4, forward |
| Side of the nose depth | 9, -10, forward |
| Inner corner skin lift | 12, -4, up |
| Skin above the inner corner height | 12, 2, up |

| Design | Zone miss, median / pmha02 (mm) | Whole feature | Top of the nose | V over KOTOR by 2 mm or more | pmha02's V | Crease over the target by 10 degrees or more |
|---|---|---|---|---|---|---|
| 14 sliders | 0.52 / 0.68 | 0.27 | 0.46 | 8 heads | 5.2 | 2 heads |
| 17 sliders (first three) | 0.34 / 0.28 | 0.24 | 0.33 | 6 | 3.7 | 2 |
| 19 sliders | 0.27 / 0.20 | 0.21 | 0.27 | 6 | 2.9 | 4 (mod_kyle_katarn, n_mastkavarh, pmba01, comm_w_m) |
| Targets | | | | 3 | 2.9 | 0 |

With the head left out of the learning, the whole feature goes from 0.36 to 0.30 mm. In viewer 2 (`?top=top19`, `split19/sheet.jpg`: KOTOR, 14
sliders, 19 sliders and the target on six heads), pmha02's arch now sits as low as in its target, and the four heads the crease reading flags
look like their targets. The design is `split19/design19s.npz`. The target itself still keeps a softer arch than KOTOR's on pmha02 (2.9 mm
against 1.8): the fit holds part of the nose there.

### The eyes looking up, the live paint, 2026-11-25 at night

David: the gaze is not solved. Viewer 2 uses the live paint by default where the browser has WebGPU, which David's has and the headless
shooter had not, so the fix above only reached the baked texture. `shootn.mjs` now takes `SHOOT_GPU=1` (headless Chrome on Metal has WebGPU),
and the shots show the fault as David sees it (`link9/gaze/gaze_live_before.jpg`).

The live paint puts each iris at the middle of the skin opening, from the eyeball's centre, moved by the gaze sliders, which are 0 on every
head (`head_paint::eyeball::iris_centres_on`). With KOTOR's taller openings and the eyeball at KOTOR's centre, that middle sits above KOTOR's
iris: pmhc04's live iris was 0.19 radii, about 2 mm, above the centre.
- `top_v4/livegaze.mjs` reads the live iris places (the paint's new `irises()` hook), the eyeballs' centres and radii, on the real GPU.
- KOTOR's iris centre comes from a circle fitted in KOTOR's own eye texture and carried onto its eyeball (`gaze3d.mjs` with `GAZE_UV`). On
  39 heads both eyes read within 1 mm of each other, and those heads take that reading. The other 17 take the baked texture's iris
  (`link9/gaze/bakedfit.py`, a circle fit or the pupil), lowered by 0.67 mm, the median gap between the two methods (across they agree to
  0.2 mm). Kreia's blind eyes keep 0.
- Each head's gaze (up and inward, in mm, one value for both eyes) is the mean over its eyes of KOTOR's iris minus the live one, written to
  `hq/nose/data/eyes/gaze_top19.json` (copy in `link9/gaze/`). pmhc04 goes 1.95 mm down and 0.71 mm inward. pmhc01 stays at height (+0.1)
  and goes 0.88 mm inward: its irises sat about 0.9 mm too far out on both sides. Over the heads, up goes from -2.0 to +2.9 mm.
- A reading of the pupils from the rendered pictures (`top_v4/pupils.py`) failed: dark irises and the lid's line pass for pupils.
- The pictures: `link9/gaze/gaze_live_sheet.jpg` (KOTOR, before and with the gaze, live paint).

## Handoff, written on 2026-11-25 at night for the next conversation

This replaces the handoffs above. A fresh conversation reads this note's sections from "Item 6 parked" on, then carries on from "What to do
next". It works in David's main session. When David asks for a fix, it iterates until the fix works on pictures or reaches a dead end, and
does not stop after two rounds to offer options. It shows pictures for every claim about looks, writes plain sentences as the project's
CLAUDE.md asks, and never pushes.

### Where things are

- **Viewer 2's latest set is `?top=top19`**, for example http://127.0.0.1:8765/viewer2/index.html?head=pmha02&top=top19. It holds link 8's
  openings without Upper lid fullness and Eye prominence, and the 19 sliders of `link9/split19/design19s.npz` (the 14, plus five beside the
  nose's bridge, in `top_package.py`'s `SHOWN`). Older sets stay for comparison: `top14` (old eye sliders), `top14r` (14 sliders, old eye
  sliders at rest), `top16` and `top17` (trials), `top14t` (a test set whose last six sliders turn six heads into their targets).
- **The chain of top19**, in `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`: `link8/values_rest`, `link8/fitted_rest` (handles),
  `link8/start14bin` and `start14v` (builds and values), `link9/brow57r` (brow fits), `link9/targets_sr` (targets), `link9/split19/design19s.npz`.
  Package with `JAW_SPLIT=link9/brow57r top_package.py <design> link8/start14v link8/fitted_rest <hq/nose/data> <name>`, then copy
  `eyes/oldballs_top14r.json` to `eyes/oldballs_<name>.json`, and `eyes/gaze_top19.json` to `eyes/gaze_<name>.json`, or the eyes look up.
- **The gaze.** Viewer 2 shows the live paint where the browser has WebGPU (David's does). With `?top=` it reads each head's gaze from
  `eyes/gaze_<name>.json` (`paint_live.js`) and maps the baked eye texture at the old eyeball radius (`eyes/oldballs_<name>.json`, `sliders.js`).
  Shots that must show what David sees use `SHOOT_GPU=1` with `jaw_v4/shootn.mjs`. David has not yet confirmed the gaze on pmhc04 and pmhc01.
- **Readings added today**: `top_v4/vfront.py` (the V seen from the front, `VF_DOWN=1`), `nasion.py` (now on any heads), `gaze3d.mjs` and
  `livegaze.mjs` (irises in 3D), `link9/split19/hsearch.py` (greedy search of slider handles), `split19/resmode.py`, `splitr/sbuild.py`
  (slider builds as meshes). `gaze.py` and `pupils.py` failed and are not to be used.
- The viewer changes are in `kjk-slider-kit-shared-changes.md`, with backups `sliders.js.bak-oldballs`, `viewer2.js.bak-oldballs` and
  `paint_live.js.bak-topgaze`.

### What is decided

- The outer corner seen from the side is parked (section "Item 6 parked").
- Upper lid fullness and Eye prominence are gone from the top of the face; the sliders do their job.
- The V from the top of the nose to the inner corners: David finds top19 mostly fine.

### What to do next

1. **David's remaining faults.** He has more to give after this conversation; take them one at a time.
2. **David's check of the gaze** on pmhc04 and pmhc01 with the live paint.
3. **Link 9, item 2**: the fold reading (13 degrees, 4 mm or more above the opening) and the crease reading on top19. The crease reading
   flags 4 heads (mod_kyle_katarn, n_mastkavarh, pmba01, comm_w_m) that look like their targets.
4. **Link 9, item 3**: whether Eye depth, Eye height and Eye spacing cover moving the whole eye, and keeping the opening out of the reach
   of sliders that could close it.
5. **David's look at top19 in viewer 2**, with the thick upper lid of KOTOR seen from the side, then links 10 and 11.
6. Older open items: the puffy lower lids on the large-eyeball heads, old_w_f's opening 1.3 mm too wide, Jolee's crumpled skin by the
   opening, the upper lid's ledge, and pmha02's target keeping a softer arch than KOTOR's at the top of the nose.

## Link 9, the forehead up to the hairline, 2026-11-25 in the evening

David confirmed the gaze is fixed on pmhc04 and pmhc01 with the live paint. He has no more faults on top19, but he finds that the top of
the face does not reach high enough, and asked to do the forehead while the top of the face is open.

**Decision.** The top of the face goes up to the hairline. The skin above the hairline and the rest of the skull go to another agent at a
later point.

**The reading.** `reach.py` (scratchpad, to be copied into `top_v4/`) measures how far our skin lies from KOTOR's raw skin by height above
the eyes' line, on the front of the head within 45 mm of the middle. The figure is the median over the heads of each head's median, in mm.
`NOHAIR=1` leaves out the 21 haired heads that have a bald reference, because KOTOR's raw skin there is hair.

| Height (mm) | Start | top19 sliders | Targets | Heads |
|---|---|---|---|---|
| 0 to 20 | 2.35 | 0.59 | 0.52 | 35 |
| 20 to 40 | 1.53 | 0.49 | 0.42 | 35 |
| 40 to 50 | 2.28 | 0.66 | 0.58 | 33 |
| 50 to 60 | 2.71 | 1.09 | 1.02 | 33 |
| 60 to 70 | 3.56 | 1.62 | 1.52 | 33 |
| 70 to 78 | 3.66 | 2.08 | 1.94 | 32 |
| 78 to 85 | 4.71 | 4.34 | 4.46 | 28 |
| 85 to 95 | 6.06 | 5.41 | 5.60 | 22 |

**The cause.** `top_ceiling`'s zone fades out between 75 and 90 mm above the eyes' line, so the fit stops moving the skin there. In
profile along the middle line (`profiles.png`: pmha02, pmhc01, comm_w_m, pmha01, pfha05 and Jedi Malek), KOTOR's upper forehead often stays
upright up to the hairline, while ours already curves back. Jedi Malek is bald, and his skin already lay close.

**The change.** `top_ceiling` takes `CEILING_TOP=<mm>`. The zone then fades out over the 15 mm below that height instead of below 90 mm.
The split still uses the zone of 90 mm, so the split mesh and its parents file stay the same as `link9/brow57r`'s, and viewer 2's split
mesh does not change. The fit is pulled onto KOTOR only where KOTOR's texture says skin, so the hair is left out, and the skin above the
hairline only follows the bend penalty. The fits with `CEILING_TOP=115` and the settings of `brow57r` are in `link9/brow57h`.

**The real cause, KOTOR's skin flag.** With the zone raised alone (`brow57h`), the gap above 78 mm barely moved. Measured on KOTOR's skin
flag alone, top19 already lay close, but the flag leaves out most foreheads. It comes from the texture's colour per triangle, and KOTOR's
forehead triangles are large and span skin and painted hair. So the fit ignored the forehead above 35 to 55 mm on most heads, and the
whole forehead of Jedi Malek. `reach.py` now has three ways to count KOTOR's skin: `SKIN=1` (the colour flag), `SKULL=1` (all of the
mesh on the 36 heads of `bald::SKULL_SHOWS`) and `HAIRLINE=<dir>` (all of the mesh below each head's hairline).

**Two changes to `top_ceiling`.**
- `CEILING_HAIR=<KOTOR's hair parts>` uses the bald references' hair rule (`bald::tools::hair_faces`) instead of the colour flag. Alone
  (`brow57k`), it pulled the forehead into the tufts and plates of hair that some heads carry in their face mesh: a step on comm_w_m and
  a bump on pmha02 and pmha01 (`link9/forehead/prof23_0.png`).
- `CEILING_HAIRLINE=<dir>` leaves out KOTOR's surface above each head's hairline. `top_v4/hairline.py` reads the hairline from new shots of
  `shootn.mjs`: the kind "albedo" (the texture, unlit) and "pos" with `KVERTS=1 POS_R=0.25 POS_UP=0.05`. A pixel is hair when its colour lies
  more than 25 Lab units from the head's own cheeks. A fixed rule for dark pixels read dark skin and face paint as hair. The page's
  KOTOR mesh is lined up with KOTOR's own vertices by iterated closest points (0.01 mm on 51 heads). The sheet of the 48 hairlines kept is
  `link9/forehead/all.jpg`. No hairline is used on five heads whose line-up misses by 2.6 to 6.9 mm (mod_hp_pfhb02,
  mod_improved_bastila, mod_meetra, n_dodonnah, p_bastilah), nor on three bald heads whose face paint reads as hair (Jedi Malek, Zez-Kai
  Ell, Bao-Dur). Five bald heads find no hair and are not cut. The hairlines are in `link9/hairline/`.

**The run.** `brow57l`: `CEILING_HAIRLINE=link9/hairline CEILING_HAIR=bald/hair CEILING_TOP=115` with the settings of `brow57r`. The split
is the same. Targets in `link9/targets_l` (`UNTANGLE=3`). The sliders are the 19 plus four on the forehead, `link9/splitl/lE.npz`:

| Slider | Handle (mm out, mm up, axis) |
|---|---|
| Upper forehead | 0, 72, forward |
| Upper forehead sides | 30, 72, forward |
| Hairline | 0, 90, forward |
| Hairline sides | 30, 88, forward |

Two forehead sliders at 80 mm, or three with a hairline slider, gained less (`splitk/kB`, `kD`). Zone scores of the 23 sliders: forehead
0.28 mm (0.46 with the head left out), against 0.41 for top19's design; whole feature 0.15 (0.26).

How far our skin lies from KOTOR's below each head's hairline (`HAIRLINE=link9/hairline`), median over the heads, mm:

| Height (mm) | top19 | Targets | top23h | Heads |
|---|---|---|---|---|
| 0 to 20 | 0.58 | 0.50 | 0.58 | 48 |
| 20 to 40 | 0.46 | 0.38 | 0.46 | 48 |
| 40 to 50 | 0.62 | 0.37 | 0.41 | 43 |
| 50 to 60 | 0.92 | 0.50 | 0.54 | 42 |
| 60 to 70 | 1.38 | 0.56 | 0.65 | 30 |
| 70 to 78 | 1.16 | 0.39 | 0.50 | 15 |
| 78 to 85 | 1.37 | 0.77 | 0.89 | 8 |
| 85 to 95 | 1.79 | 0.47 | 0.90 | 5 |

**Viewer 2.** `?top=top23h` (with `oldballs_top23h.json` and `gaze_top23h.json` copied). The profiles (`link9/forehead/prof23h_0.png`)
show the forehead following KOTOR's up to the hairline on pmhc01 and pfha05, and smooth on comm_w_m, pmha02 and pmha01, whose tufts no
longer pull. The sheet `link9/forehead/forehead_sheet.jpg` shows KOTOR and top23h on eight heads, in profile in clay and in three quarters
in the game's light. `top21` and `top23` were steps on the way and are not to be used.

Viewer 2's latest set is now `?top=top23h`, for example http://127.0.0.1:8765/viewer2/index.html?head=pmhc01&top=top23h. It replaces top19
as the set to look at. The skin above the hairline and the rest of the skull stay for another agent.

**Male C4 (pmhc04), for the agent of the skull.** David finds pmhc04 odd. It looks the same in top19 and top23h, so the forehead work did
not cause it. KOTOR's pmhc04 wears a hair volume and has no skull of its own, so our skull comes from the skull sliders aimed at its bald
reference (`bald/ref/pmhc04_ref.bin`, a skull filled in under the hair). Our skull misses that reference. It is 10 mm narrower than the
reference 80 mm above the eyes' line (73 against 83 mm), 21 mm narrower at 90 mm (63 against 83 mm), and its top is 4 mm lower. That
makes the top of the head a narrow, pointed dome. A ridge of about 1.5 mm also runs down the middle of the forehead and the crown. The
pictures are in the scratchpad (`forehead/c4_sheet.jpg`, `c4_prof.png`). This sits above the hairline, so it goes to the agent of the
skull.

## Link 9, the checks on top23h, 2026-11-25 at night

The pictures and readings are in `top_face_v4_inputs/link9/checks/`. The slider builds were written by `link9/splitr/sbuild.py`.

- **The crease where the nose meets the brow** (`nasion.py`, over the targets by 10 degrees or more): 4 heads with top19 (comm_w_m,
  mod_kyle_katarn, n_mastkavarh, pmba01), 1 head with top23h (mod_kyle_katarn, 28 degrees against 16 for its target).
- **The fold under the brow** (`fold.py` with `JAW_MESH`, a climb under 13 degrees 4 mm or more above the opening): no head with top19
  or top23h. The lowest climb is Jolee's, 15 degrees. The walk fails on Canderous's columns, as it did on some fits.
- **The opening.** None of the 23 sliders narrows the eye's opening by more than 0.01 mm at the ends of its range, at the inner, middle
  and outer columns. The design holds the opening's ring, so no slider can close it.
- **The whole-eye sliders** (Eye depth, Eye height and Eye spacing, shot at the ends of their ranges on pmha02 and pfha05,
  `eyes_*.jpg`). They move the eyeball, the opening and the skin round it together. Eye spacing is clean. Eye height at its top end
  creases the skin under the brow. Eye depth at its forward end ripples the skin under pfha05's eyes. Both sliders move an oval round
  each eye whole and fade the movement out by twice the oval (`eyes::tools::whole_weight`). A fade to three times the oval, with or
  without the oval's top lowered from 12 to 10 mm, changed little (`w_height.jpg`, `w_depth.jpg`; the trial sets were deleted). The cause
  is not found yet. These are slider ends, so they go to link 10 as its first items.

**Link 9 closed, 2026-11-25 at night.** David agreed to make top23h viewer 2's default. The `?top=` option is gone and the old preview
sets are deleted (see the shared changes log). Every head in viewer 2 now has the top of the face of version 4. Link 10 is next, starting
with Eye height and Eye depth at the ends of their ranges.

## Link 9 (the sliders) reopened, local sliders with shaped supports, 2026-11-25 at night

David, trying top23h in viewer 2: "EVERY slider in brow and forehead control 430943 things at once." He is right, and it is a step of
link 9 (the sliders) that was skipped. The plan asked for named handles fitted with the nose's and the jaw's local method
(`nose_rebuild/design_local.py`, `jaw_v4/jaw_local.py`), with fades at least 2.5 times the largest movement. `top_v4/top_design.py`
instead fits each slider's field over the whole mesh by least squares across the heads, so each slider drags along everything that moved
with its handle across the 56 heads.

How far each of the 23 sliders of `link9/splitl/lE.npz` reaches (the skin it moves by more than a fifth of its largest movement):

- Every slider moves skin 95 to 134 mm from its own handle, which is the whole top of the face.
- That skin covers 17 to 144 cm² per slider.
- Several sliders move other places more than their own handle. Brow depth moves its handle by 0.19 of its largest movement, Brow ridge
  sharpness 0.29, Inner corner skin height 0.35, Side of the nose depth 0.45 and Upper lid fullness 0.46.

**Smarter supports (David agreed, 2026-11-25).** The nose and the jaw cut a slider's support by straight-line distance from its handle
(a ball, mirrored), with a fade at least a set multiple of the largest movement, parts as hard limits on the jaw (`SUPPORT_PARTS`) and a
fade before the nostrils. On the top of the face a ball is wrong twice: a straight line crosses the eye's opening, so a brow handle would
reach the lower lid and the cheek, and anatomy is not round (a brow is a long band, a forehead is broad and flat). The redo uses:

1. **Distance along the skin** (geodesic over the mesh, with the opening a hole), not a straight line. A brow slider cannot jump the eye.
2. **Supports shaped to the anatomy.** Brow sliders get a band that follows each head's brow line. The skin between the brows gets a
   small patch. Forehead sliders get broad areas, cut at the hairline (`link9/hairline/`). Temple sliders stop at the eye's outer corner.
3. **Parts as hard limits.** No brow or forehead slider reaches the lids or the opening's ring. Lid sliders stay off the brow ridge.
4. **The fade rule of version 4 (section 9.3)**, each fade at least 2.5 times the slider's largest movement.

Then one map per slider of the skin it moves, for David to say where two sliders overlap or one still does too much (that belongs to
link 10, each slider at both ends). The fit to KOTOR will lose a little against today's global sliders; measure and show how much.

David thinks the same may be why other features' sliders are bad, the lips first: "this might be why our other sliders are bad aswell
tbf... Like specifically on the lips we might gain from that". That is recorded in the roadmap (decision 81) and in version 4's
section 9.3.

## Handoff, written on 2026-11-25 at night for the next conversation

This replaces the handoffs above. David starts the new conversation himself. It runs in his main session. Read "Item 6 parked" and
everything after it, then do "What to do next". Iterate on a fix David asked for until it works on pictures or reaches a dead end. Show
pictures for every claim about looks. Write plain sentences as the project's CLAUDE.md asks. Always name a link with what it is, such as
"link 10 (each slider at both ends)", never a bare number. Never push.

### Where things are

- **Viewer 2 (port 8765) shows top23h by default**: link 8's openings, the eye position sliders, and the 23 sliders of
  `link9/splitl/lE.npz` (the old 8 brow sliders, Upper lid fullness and Eye prominence are gone). `sliders.js` and `paint_live.js` hold
  `TOP_SET = "top23h"`; the `?top=` option is gone. A new set is packaged with
  `JAW_SPLIT=link9/brow57l top_package.py <design> link8/start14v link8/fitted_rest ~/.claude/tools/likeness-fit/hq/nose/data <name>`
  (run from `top_face_v4_inputs`). Then copy `eyes/oldballs_top23h.json` and `eyes/gaze_top23h.json` to the new name, point
  `TOP_SET` at it, run `restage.sh`, and log it in `kjk-slider-kit-shared-changes.md`.
- **The chain of top23h**, in `~/.claude/tools/likeness-fit-data/top_face_v4_inputs/`: `link8/start14bin` (start builds),
  `link9/hairline/` (each head's hairline, `top_v4/hairline.py`), `link9/brow57l` (fits: `CEILING_HAIRLINE=link9/hairline
  CEILING_HAIR=bald/hair CEILING_TOP=115 CEILING_BROW_SKIN=-2,35 CEILING_NOSE_FREE=20 CEILING_BAND=6,3 CEILING_RING=0.5 CEILING_PULL_FROM=4
  CEILING_SPLITS=2 CEILING_LAMBDAS=10 CEILING_EYES=sliders/eyes/kotor_eyes.json CEILING_START=link8/start14bin`), `link9/targets_l`
  (`targets.py`, `UNTANGLE=3`), `link9/splitl/lE.npz` (`top_design.py` with the five inner-corner handles and the four forehead handles in
  `EXTRA_HANDLES`, see "Link 9, the forehead up to the hairline").
- **Readings**: `top_v4/reach.py` (gap to KOTOR by height, `HAIRLINE=link9/hairline` for skin below each hairline), `nasion.py` (crease
  at the top of the nose), `fold.py` with `JAW_MESH` (fold under the brow), `vfront.py` (the inverted V). Slider builds as meshes:
  `link9/splitr/sbuild.py <design> <targets> <out>`. Shots: `jaw_v4/shootn.mjs` with `SHOOT_GPU=1`; it also takes kinds "albedo" and
  "pos" and `KVERTS=1`. The scores of top23h are in "Link 9, the checks on top23h".

### What is decided

- The top of the face reaches up to the hairline. The skin above it and the skull go to a later agent (Male C4's narrow skull is noted
  for it).
- The outer corner seen from the side stays parked.
- The sliders are rebuilt as local sliders with supports measured along the skin and shaped to the anatomy (section above).

### What to do next

1. **Link 9 (the sliders), the local redo.** Build `top_v4/top_local.py` from `jaw_v4/jaw_local.py` and `nose_rebuild/design_local.py`
   with the four rules above, on `link9/targets_l`. Keep the handles' names and places unless a shaped support needs a better place.
   Measure the fit against lE's (zone scores, `reach.py` by height) and each slider's reach and own-handle share (the table above), and
   re-run the crease, fold and opening checks.
2. **One map per slider** of the skin it moves, and the sliders at both ends on a few heads, as pictures for David. Package as a new set
   in viewer 2 for him to try, and make it the default once he agrees.
3. **Link 10 (each slider at both ends, pairs, symmetry, variety sheet).** First items: Eye height at its top end creases the skin under
   the brow, and Eye depth at its forward end ripples the skin under pfha05's eyes (`link9/checks/eyes_*.jpg`). Both come from
   `eyes::tools::whole_weight`, which moves an oval round each eye whole and fades it by twice the oval; a fade of three times changed
   little, so the cause is still open. Changing those sliders changes every head's start, so the chain from `link8/start14bin` is run
   again after.
4. **Link 11 (David plays with the sliders and gives his verdict).**
5. Older open items, not on the path unless David asks: the puffy lower lids on the large-eyeball heads, old_w_f's opening 1.3 mm too
   wide, Jolee's crumpled skin by the opening, the upper lid's ledge, and pmha02's target keeping a softer arch than KOTOR's at the top
   of the nose.

## Link 9 (the sliders), the local redo, first round, 2026-11-25 at night

`top_v4/top_local.py` builds the top of the face's sliders as local sliders (decision 81). Its output has `top_design.py`'s keys. The
design is `link9/local/L7.npz` (run with `JAW_SPLIT=link9/brow57l top_local.py link9/brow57l link9/targets_l link9/hairline <out>`).
- **Distance along the skin.** It is measured over the visible triangles. The edge of the eye's opening is the lid margin, the skin
  `top_ceiling` holds round each eye. The visible skin's border with the hidden triangles lies behind the eyeball and is not the opening.
- **Shaped supports.** A brow slider's core is a band along the brow line of the mean target (y 16 to 19 mm from 0 to 42 mm out), at its
  handle's height over that line. The forehead and temple sliders have broad areas as cores. The skin between the brows has small patches,
  and the five inner corner sliders have small areas. Each support is its core plus R mm along the skin, then a fade of at least 2.5 times
  the slider's largest movement.
- **Hard limits.** Each slider is cut to its own parts. Brow, forehead and temple sliders fade out 6 to 10 mm from the lid margin. Lid
  sliders fade to zero at the margin and stay under the brow line. Temple sliders stay outside the eye's outer corner. Forehead sliders
  stop 10 mm above the highest hairline of the heads.
- **Fit.** The jaw's ridge fit is done vertex by vertex, with a penalty that scales with each handle's own values. Then there are 6 rounds
  where values and fields are solved in turn (pull 0.005). The haired heads take 0 on handles whose core lies on the forehead or the brows.
- **Three sliders were added for coverage.** Forehead sides (30, 45, forward), Forehead side depth (52, 55, forward) and Temple depth
  (56, 20, forward). That makes 26 sliders.

How far each slider reaches (`top_v4/slider_reach.py`): the old set lE moves skin 47 to 127 mm from its handles (median 91). The new set
moves skin 8 to 49 mm from its handles (median 25). Maps of every slider, the old one beside the new one, are in
`link9/local/maps_L7_a.png` and `maps_L7_b.png` (`top_v4/slider_maps.py`).

The fit costs this much. The table gives the miss in mm, as the median over the heads of each head's mean. The second figure in each cell
is the part of the miss that runs across the skin, which is the part that changes the shape one sees.

| Zone | lE (23 global sliders) | L7 (26 local sliders) |
|---|---|---|
| Glabella | 0.12 / 0.08 | 0.30 / 0.18 |
| Temples | 0.30 / 0.19 | 0.52 / 0.33 |
| Brows | 0.11 / 0.07 | 0.21 / 0.13 |
| Forehead | 0.28 / 0.18 | 0.65 / 0.35 |
| Around the eyes | 0.11 / 0.06 | 0.28 / 0.15 |
| Top of the nose | 0.22 / 0.13 | 0.45 / 0.27 |
| Whole feature | 0.15 / 0.09 | 0.36 / 0.20 |

With the head left out of the learning, L7's whole feature reads 0.38. lE's read 0.26 in "Link 9, the forehead up to the hairline".

**Viewer 2.** The set is packaged as top26l. A temporary option, `?top=<set>`, is back in `sliders.js` and `paint_live.js`. For example,
http://127.0.0.1:8765/viewer2/index.html?head=pmha02&top=top26l. The default stays top23h. The backups are `*.bak-toplocal`.

**Slider ends.** Each of the 26 sliders was shot at its low and high end on pmha02 and pfha05, in clay from three quarters
(`link9/local/ends/sheet_<head>_<0|9|18>.jpg`). The faults seen so far:
- Forehead slope at its high end raises a soft ridge across the forehead.
- Forehead width at its low end creases the side of the forehead.
- Under-eye fullness at its high end and Inner corner skin height at its high end crease the skin along the lower lid and across the top of
  the nose. Skin over the lid and Inner corner hollow at their low ends dent the skin above the inner corner. These sliders fade to zero
  over 2 mm at the lid margin, which is far steeper than the 2.5 times rule. That fade is the likely cause.
The crease, fold and opening checks have not been run on L7 yet.

### The crumpling and the V, second round, 2026-11-25 at night

David on top26l: "reverse V on the nose is back. also most features when pushed hard make the skin crumple rather than move realistically".

**The crumple reading** (`top_v4/crumple.py`). It sets each slider to its lowest and highest value over the heads, on pmha02, pfha05 and
comm_w_m. For each visible edge it reads how much the angle between its two triangles changes. Slivers under 0.05 mm² are left out. A
smooth round swell, laid on the head by hand, reads 4 to 7 degrees at the 99th percentile and 9 to 16 degrees at its largest. With the
fields fitted vertex by vertex, both the old set lE and L7 read 24 degrees at the median slider's 99th percentile. lE's largest bends
reach 144 degrees and L7's 45. So the old global sliders crumpled too.

**The fix for the crumpling.** `top_local.py` now solves all the fields together by conjugate gradients. It puts a penalty of BEND times
the mean of the handles' squared values on each field's bend (the square of its Laplacian over the visible skin), with each field held at
0 outside its support. BEND=100 is the default. The lid margin was also wrong at the outer corner. Its tip lies 1 to 5 mm deep, so the
margin now takes held vertices down to 3 mm behind the eyes' line. With BEND=100, the median slider reads 8 degrees at the 99th
percentile and 14 to 17 at its largest, which is close to a smooth swell. The whole feature's miss is 0.33 mm (L7 0.36, lE 0.15). Still
over 15 degrees: Brow height (it slides the brow band down into the upper lid), Skin over the lid, Under-eye fullness, and the small
sliders by the inner corner. Their worst bends sit on the lip of skin that turns into the opening, which is folded already.

**The V** (`vfront.py` with `VF_DOWN=1`, the scratch folder linking `jaw_v4_scratch/k0`, `k1all` and `link4/lm.json`). The number of
heads whose V stands more than 2 mm above KOTOR's: targets 4, lE 3, L7 7, BEND=100 alone 9 to 10. pmha02 reads 1.8 on KOTOR, 3.1 for its
target, 3.0 with lE, and 5.3 to 5.8 with the local sets. On pmha02 the local sliders' miss draws the V itself. The skin along the line
from the top of the nose to each inner corner is left 0.5 to 0.8 mm too far back, and the skin above and below that line is left too far
forward. Tried:
- letting the brow sliders reach 1 mm from the lid margin (`LID`, `LID_FADE`): no change;
- three more sliders, Nose bridge depth, Bridge side depth and Nose to inner corner line (a band along the V's line): pmha02 5.3;
- weighting the V's zone 5 or 20 times in the fit (`V_WEIGHT`, default 5): pmha02 4.2 and 3.6, but mod_hp_pfhb02 (8.2 against 4.2 for its
  target), pfhc02 (5.4 against 3.0) and n_dodonnah (3.8 against 1.5) stay over;
- an area core for Between the brows depth, and a slider for the skin under the inner corner: the miss there shrank, the reading did not;
- a weaker penalty for the small sliders by the nose (`BEND_NOSE` 10 and 1): pmha02 3.8 to 3.9, but those sliders crumple again (12 to 29
  degrees).
The V and the crumpling pull against each other in this zone. pmha02's V comes from its start, from the nose's root sliders (see "Option 1,
where the crease comes from"), and the targets remove it with a fairly sharp correction that a smooth local slider does not carry.

The current set is `link9/local/J.npz` (31 sliders), packaged as `?top=top26m`. The front shots in `link9/local/vshots/` are unreliable: the
camera sometimes ends inside a hair piece and the eyes come out red, and one run hung.

### Where the V starts, 2026-11-25 at night

David: "go fix the V where it starts". The V reading was run on viewer 2's own builds (`jaw_v4/v2build.mjs`, `vfront.py` with kind
"bin"). `v2build.mjs`'s REST now takes features and slider names in one list. Before, a feature in a list was ignored. The V over the top
of the nose on pmha02 (KOTOR reads 1.8):

| Build | pmha02 |
|---|---|
| Today's viewer 2 (top23h) | 3.2 |
| The top of the face at rest (the start) | 6.2 |
| ... and the nose's four root sliders at rest | 4.9 |
| ... and the whole nose at rest | 6.1 |
| ... and the eyes and the nose at rest | 4.8 |
| Every feature's sliders at rest | 4.8 |

- The nose is not where the V starts. Widening the root sliders' fades to 13 to 22 mm, and even smoothing all but the strongest 30% or
  60% of their push, left pmha02 at 6.2 to 6.7. That trial (`nose_rebuild/root_fade.py`, `?nose=`) was removed.
- With every slider at rest, the heads' builds still differ by up to 20 mm, and pmha02 still reads 4.8. Each head is built from its own
  start shape (`starts_all.bin`, which the native `World::load` made with the old eye paste, see `kjk-eye-cleanup-2026-11-22.md`), and
  every slider adds to it. So pmha02's V lives in its start shape. The global sliders of top23h cancelled it head by head. The local sliders
  cannot.
- That start shape is not a slider. A player who builds a head never gets it, which goes against "everything through sliders".

### The V, third round, 2026-11-25 at night

David let me try the fix after committing. What was tried, in order:
- **Refilling the starts.** Each start's shape away from the heads' mean was filled in again smoothly from the border of the V's zone
  (within 20 mm of the middle, 14 mm below to 12 mm above the eyes' line). The V did not drop: 13 heads more than 2 mm over KOTOR's
  against 12 before, and pmha02 from 5.8 to 4.9. So the V is mostly shared by the start heads. KOTOR's heads differ in how deep their V
  is (from -4.4 to 5.6), and that difference has to come from a slider. The trial was removed.
- **Sliders taken from the leftover** (`top_local.py` with `V_MODES=2`, now the default; version 4, section 9.4 step 5). The two main
  patterns of the leftover in the V's zone take 34% and 16% of it. 88% and 71% of their movement lies within 25 mm of their peak. They
  are mirrored, smoothed with a bend penalty of 30, and faded out over 8 mm. Viewer 2 shows them as "Nose top V" and "Nose top V, second
  shape". On the slider builds (`sbuild.py`), 6 heads stand more than 2 mm over KOTOR's (targets 4, lE 3), and pmha02 reads 4.1. Without
  the smoothing it was 5 heads and 3.8, but the patterns crumpled (16 to 23 degrees at the 99th percentile).
- **On viewer 2's own builds**, which add the steps after the build, the V is not fixed:

| Head | KOTOR | top23h | top26m before | top26m now |
|---|---|---|---|---|
| pmha02 | 1.8 | 3.2 | 4.8 | 4.7 |
| n_dodonnah | 1.8 | 2.0 | 8.4 | 6.0 |
| mod_hp_pfhb02 | 5.6 | 2.5 | 6.0 | 4.6 |
| mod_kyle_katarn | 1.9 | 2.4 | 3.0 | 3.0 |
| pfhc02 | 4.4 | 3.0 | 3.4 | 2.6 |
| pmba01 | 5.3 | 4.1 | 4.3 | 4.0 |

The slider builds read better than viewer 2's, so the V must be read on viewer 2's builds (`v2build.mjs` with `QUERY=&top=<set>`, then
`vfront.py` with kind "bin") from now on. The set is `link9/local/P.npz`, packaged as `?top=top26m`.
