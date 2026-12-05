# The nose rebuilt from free fits, 2026-11-23

David and the main session work on the nose alone now, with no HQ. This note holds the whole state of the rebuild. The earlier work is in
`kjk-nose-handoff-2026-11-23.md` on `character-customisation`.

## Where it stands

The rebuilt nose is served on port 8801 (`~/.claude/tools/likeness-fit/hq/parallel/noserebuild`, started with
`python3 -m http.server 8801 --bind 127.0.0.1 -d served` from that folder). On 2026-11-24 David validated the sliding local nose
(version hf8, described under "The sliding nose and the nostril holes" at the end), and it became viewer 2's default nose on port 8765.
Its files there are `nose/sliders_r5_slide.json` and `nose/page_r5_slide.json`. Viewer 2's main module builds the 57 heads with it
exactly as the 8801 stack does, so no module was rebuilt. The 8801 stack stays as the working stack of the nose tools (`run.sh`,
`dump.mjs` with `STACK=noserebuild`).

David's verdict on the first version: "it is way way way better than before". He asked for two faults to be fixed: a small bar at the top
of the root, and Dorak's nostril ends. The first attempt at the bar (keeping all four old root sliders and fading the new sliders out
at the root) made a crease from eye to eye on every head, worst on Bastila, which David caught in the viewer. The version now served
fixes it, as described under "The root" below. Dorak's nostril ends are not fixed.

## The root, first attempts (not settled, see the first job below)

- Live's root already matches KOTOR's: a median of 0.42 mm on cuts through it 0.3 and 4 mm from the middle, from 6 mm below to 6 mm above
  the eye line, and no head over 1 mm (`rootcheck.py`). Any new version must be measured against that number on all 57 heads.
- In live the root is set by the old bridge and tip sliders as well as the four root sliders. Keeping only the root sliders left
  Bastila's root 4 mm forward.
- The served version keeps Root place and Root width, and adds new Root height and Root dip handles. Its target at the root is live's
  shape, blending into the free fit between 2 and 8 mm below the eye line (`ROOT_FROM_LIVE`), and each head's values are solved with the
  root weighed in three times (`ROOT_WEIGHT=3`). The root then reads a median of 0.50 mm from KOTOR's, with 4 heads over 1 mm.
- Live's own root faults stay: a horizontal edge at the eye line on Bao-Dur, and a pinched, pointed root on Terena Adare and pmha04.
- **How far the sliders may reach beside the eyes.** At 7 mm from the middle, heads whose root goes back 6 to 11 mm (pmha04, Terena Adare)
  got a deep V-shaped trench at the root, because only the middle sank. David saw pmha04 "completely broken". At 10 mm (`EYE_NEAR=10`,
  fading over 3 mm) the root sinks broadly as KOTOR's does: the folds at the root fall from 13 to 8 on pmha04, 11 to 2 on Terena Adare
  and 13 to 2 on Zez-Kai Ell. The brows then move by up to 1.21 mm on 3 heads (`browshift.py`), through the eye-curve step. At 11 mm,
  Zez-Kai Ell gets a jagged crease at his left eye's inner corner. Still open: pmha04's 8 folds at the root, and a sharp line down the
  left side of Terena Adare's bridge.

## How it was built

1. **The ceiling test.** `src/bin/nose_ceiling.rs` (not committed) pulls every vertex of our nose onto KOTOR's own surface, with a
   penalty on the bend of the movement, and scores the result with the shape-only slices. On today's mesh the free fit brings the
   median gap at the tip from 0.40 to 0.16 mm and at the wings from 0.41 to 0.17 mm, with a bend penalty of 1. Splitting the nose's
   triangles gains nothing at the same smoothness. **The mesh is not the limit. The old sliders and their holds were.**
2. **The targets.** The same tool, with `CEILING_SPLITS=1 CEILING_EXPORT=<dir>/targets CEILING_ROOT=<root.bin>`, writes each head's
   live build, the base build and the fits. Only the nose is pulled: within 10 mm of the middle down to 8 mm below the eye line,
   16 mm along the bridge down to 20 mm below it, and 22 mm at the wings. Rim skin that faces down into a nostril is not pulled,
   because KOTOR's nostrils are open holes. The rest of the rim, such as the outer end of each wing, is pulled.
3. **Cleaning** (`clean.py <dir> 1.0 20`). The fit's slide along the skin is arbitrary, and it folds triangles once fits are mixed. Each
   fit keeps its surface, but its slide along the skin is smoothed and its vertices are put back on the surface. Then any turned
   triangle is untangled from its neighbours. This brought the leftover after the sliders from 0.65 to 0.41 mm.
4. **The handles** (`design.py`). Each new slider is one point of the nose moved one way by 1 mm per unit. The rest of the skin follows
   by least squares over the 57 cleaned targets, made mirror-symmetric. The points are chosen by name (`curated_r4.json`), and a
   data-picked set is barely better. The fields are faded to the nose: 7 mm from the middle beside the eyes' inner corners, so the
   eye-curve step does not shift the inner brow, widening to 16 mm on the bridge and 22 mm at the wings, and fading out over the top
   6 mm of the nose so that the root stays with the old root sliders.
5. **Packaging** (`package.py`). The old Root place and Root width keep their live presets. The 18 new sliders (`curated_r5.json`) are
   of kind "after", added after the build's smoothing. That makes 20 sliders.

The exact run of the served version:
```
D=~/.claude/tools/likeness-fit-data/sliders; T=crates/character_customisation/tools/python
MODULE=curve_nopass node $T/nose_slices/dump.mjs live.bin
MODULE=curve_nopass NOSE_PAGE=<the live page with every value but Root place and Root width at 0> node $T/nose_slices/dump.mjs root.bin
CEILING_SPLITS=1 CEILING_EXPORT=$R/targets CEILING_ROOT=root.bin target-nosetip/release/nose_ceiling $D live.bin fits.json obj
python clean.py $R 1.0 20
EYE_NEAR=10 ROOT_WEIGHT=3 ROOT_FROM_LIVE=1 TOP=10 TOP_FADE=4 RIM_DOWN=1 BRIDGE_WIDE=1 EYE_FADE=3 CLEAN=1 FULL_ZONE=1 CURATED=curated_r5.json \
  python design.py $R 1.0 18 d18.npz
KEEP_ROOT="Root place,Root width" python package.py $R d18.npz <live sliders_r4_root.json> <live page_r4_root.json> <out sliders> <out page>
```
`$R` must also hold `live.bin` and `root.bin`. The scripts are in `crates/character_customisation/tools/python/nose_rebuild/`.

## The numbers of the served version

Median shape-only slice gaps over the 57 heads (mm):

| | Root | Upper bridge | Middle bridge | Lower bridge | Tip | Below tip | Wings | Base |
|---|---|---|---|---|---|---|---|---|
| Live | 0.34 | 0.28 | 0.33 | 0.51 | 0.40 | 0.57 | 0.45 | 1.19 |
| Rebuilt | 0.35 | 0.26 | 0.28 | 0.36 | 0.31 | 0.35 | 0.34 | 0.91 |
| Free fit | 0.21 | 0.17 | 0.16 | 0.21 | 0.17 | 0.18 | 0.17 | 0.61 |

The rest of the gap to the free fit comes from mirror symmetry and from 16 shapes, not from the mesh.

## What was learned, not to be tested again

- **The bar at the top of the root** came from a root that the new sliders could not set. See "The root, settled". An earlier lumpy
  bridge came from a mask that was too narrow along the bridge.
- **Check the root with `rootcheck.py` on all 57 heads and with close-ups at three quarters from above.** Clay pictures from the front
  hid the crease that David saw on Bastila.
- **Carth's root** also sits in front of the skin between the brows, which is 2.5 mm too far back on Carth and on 4 other heads
  (Layne, Canderous, Kavar, the female Commoner A). That is the brow slider "Brow between the eyes", not the nose.
- **The brows.** The new sliders move the brows by under 0.4 mm. Dropping the old bridge and tip sliders shifts the outer brows and lids
  by up to 2 mm on 9 heads, because those old sliders passed through the build's smoothing and the eye-curve step. The renders show no
  visible brow change.
- **Smoothing the slider fields** removes folds but costs shape fast: two rounds take the wings from 0.33 to 0.36 mm. Smoothing only the
  slide along the skin is worse on both counts. An untangle after the sliders clears the presets' faults but moves skin by up to 3 mm.

## First job for the next conversation: a measure of the zone between the eyes' inner corners

David, 2026-11-23: "this zone in between the inner corners of the eyes on the nose is by far the worse across all faces, but it's
completely fucked on pmha04 & old_a_m. But again, it's bad on most faces. I think we're lacking good measurements if you think it's
okay ish and you think it's fixed at :8801". Both versions on port 8801 are bad there, and live is too.

None of our measures reads this zone. The slices start at the eye line and read only the front-most outline. `rootcheck.py` cuts at
only 0.3 and 4 mm from the middle, which misses the sides of the root that run into the inner corners. The clay pictures in this note's
work were taken from angles that hide it. So the session twice called it fixed when it was not.

Before any slider work:
1. Build a measure of the whole zone from one inner eye corner to the other, from about 8 mm below the eye line to 8 mm above it,
   including the sides of the root down to the corners. For example, vertical and horizontal cuts every 2 mm across it, scored shape-only
   against KOTOR as the slices are, plus a front depth map of the zone. Prove it with the four checks of the measures guide, and read it
   on KOTOR's bald references for the haired heads.
2. Read it on live and on both versions at 8801 for all 57 heads. Check that pmha04 and old_a_m come out worst, as David sees them, and
   draw front close-ups of the zone for the worst ten heads next to KOTOR before claiming anything.
3. Only then fix the zone, with that measure, the brow check and the fold check together.

## The zone measures, first version (2026-11-23, second conversation)

The scripts are in `nose_rebuild/` (`zone*.py`), and `src/bin/zone_kotor.rs` writes KOTOR's meshes for them.

**KOTOR's side.** `zone_kotor <data> <folder>` writes each KOTOR head without its hair (`kotor_bare`), subdivided twice by the
butterfly scheme. KOTOR's facets are smooth-shaded in the game, and without the subdivision its facet edges read as creases.
`ZONE_ALL=1` keeps every triangle. Use it: KOTOR's skin mask (`kotor_skin`) cuts the skin out of the inner corners, so the old `.obj`
files from `nose_ceiling` have holes there (old_a_m's reach 8.5 mm from the middle). `rootcheck.py` read those files.

**Our side.** Our skin is the largest connected piece of viewer 2's triangles. The eyes and their lid pieces are pieces of their own.

**The vertical cuts** (`zone_cuts.py`, `zone_cutscore.py`, `zone_cutsheet.py`) follow David's idea. The head is cut by vertical
planes every 2 mm from the middle out to 12 mm on both sides, and each cut is read from 10 mm below the eye line to 14 mm above it,
up to the brow. Each cut gives three readings:
- Place is the mean distance between our line and KOTOR's in the head frame.
- Shape is the same distance after the best forward or backward shift.
- Kinks are the bends of our front profile that KOTOR's profile does not have within 2 mm.
The proof on KOTOR's game heads compares each head's left cut with its own right cut (wobble) and two different heads (spread). Place
has a wobble of 0.57 mm against a spread of 3.15 mm. Shape has 0.34 mm against 1.72 mm. Kinks have 0.07 against 1.90. Kinks rank
David's heads near the top. pmha04 is 2nd of 57 in the rebuilt version and 5th in live. Terena Adare is 3rd in live, and old_a_m is
7th in the rebuilt version. Place and shape do not rank them high, so their fault is local breaks, not a root that sits wrong overall.
The kink list's top head, Jedi Malek, has a sharp corner where the root meets the brow and a brow 3 to 4 mm in front of KOTOR's.
Bao-Dur has a jagged fold in the inner corner at 10 and 12 mm. The best heads are Commoner A female, Kreia and Jaesa.

**The front depth maps** (`zone.py`, `zone_relief.py`, `zone_faults.py`, `zone_faultsheet.py`) read the same zone from the front.
The fault score compares our crease and ridge strength at each point with the strongest of KOTOR's within 2 mm. Its wobble is 0.1 mm²
against a spread of 6.3 mm², and it ranks pmha04 1st in live and in the rebuilt version. It cannot see skin that folds over the skin
below it, which is why the cuts are needed. In the free-fit root it marks the edges of the zone beside the eyes on pfhb04 and Carth.

**The cuts in three parts.** Each cut is now read from 10 mm below the eye line to 22 mm above it. It is split at two heights of
KOTOR's middle profile:
- The nasion is its deepest point between 6 mm below and 12 mm above the eye line. Its median height is 2 mm above the eye line.
- The glabella is its most forward point above the nasion. Its median height is 18 mm above the eye line. On 6 heads, Bastila among
  them, the forehead keeps coming forward with no brow ridge, so the glabella sits at the window's top and their brow part is empty.
The parts are the nose (below the nasion), the root's top (between the nasion and the glabella) and the brow (above the glabella).
`zone_cutsummary.py` prints the scores per part.

The proof, part by part, on KOTOR's game heads (wobble against spread, then check 3, own other side nearest out of 45):

| Part | Place | Shape | Kinks | Check 3, place | Check 3, shape |
|---|---|---|---|---|---|
| Nose | 0.73 against 3.33 mm | 0.24 against 1.54 mm | 0.07 against 1.08 | 33 | 42 |
| Root top | 0.34 against 3.10 mm | 0.15 against 1.06 mm | 0.00 against 0.21 | 39 | 44 |
| Brow | 0.26 against 3.66 mm | 0.10 against 0.65 mm | 0.00 against 0.01 | 32 | 33 |

The faults David named are in the root's top. There, the rebuilt version ranks pmha04 1st of 57 by kinks, old_a_m 2nd and Terena
Adare 4th. Live ranks Terena Adare 1st, pmha04 2nd and old_a_m 13th. Jedi Malek's forward brow now counts only in the brow part,
where he is first by far. Bastila ranks 44th to 50th in every version, so her "lil crease" may be below what the kinks read.

A correction. In the cut pictures the face looks to the right, so a line to the right of KOTOR's is in front of it. Above the eye
line, the rebuilt root of pmha04 and of old_a_m sits 1 to 2 mm in front of KOTOR's, and then breaks at the step into the brow.

`zone_cutsheet.py` now draws each kink as a red circle on our line, sized by how far its bend exceeds KOTOR's, with the nasion and the
glabella as dashed lines. The marks land on the hooks and steps David sees.

**Calibration (check 2), waiting on David.** A blind page at `http://127.0.0.1:8801/zone/` shows 25 heads of the rebuilt version under
letters: the 10 worst and the 10 best by kinks in the nose and the root's top, and 5 from the middle. Each has viewer 2 close-ups
next to KOTOR and four cuts. The key (letter, head, kink score, group) is in this conversation's scratch folder,
`/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/calib_key.json`. Its heads are
mod_meetra, mod_jaesa, n_terenaadareh, comm_w_f, comm_a_f2, mod_kenobi, comm_b_m, mod_improved_bastila, mod_layne, mod_tcs_bastila,
sith_app, pmha04, comm_a_f, mod_narve_canderous, pmhc01, n_zherronh, p_bastilah, pmba01, p_kreiah, old_a_m, pfhb04, p_joleeh,
mod_exile_canon, p_baodurh and pfha02, lettered A to Y in that order. David's verdicts set the pass mark.

**Calibration result (2026-11-23).** David rated the 25 heads on a page that showed only the close-ups. He called pmha04, old_a_m and
Terena Adare broken, 12 heads a bit off and 10 fine. Root-top kinks agree best with him, with a rank correlation of 0.70. The other
readings agree far less: shape in the root's top 0.29, place 0.19, nose kinks 0.22. A coarser reading for soft dips (smoothed by 2 mm)
reached only 0.51. His three broken heads are the top three by root-top kinks. Three heads he called a bit off (Commoner A female,
Bastila and pfha02) score near zero. They have a soft, shallow horizontal dip across the root, and David said they may be fine.

The pass marks on root-top kinks, summed over the 13 cuts, are:
- Under 0.4, fine.
- From 0.4 to 1.5, a bit off.
- Above 1.5, broken.

Read on all 57 heads:
- Live has 43 fine heads, 11 a bit off and 3 broken (Terena Adare, pmha04 and mod_tcs_bastila).
- The rebuilt version has 35 fine, 18 a bit off and 4 broken (pmha04, old_a_m, mod_tcs_bastila and Terena Adare).
- The free-fit root has 11 fine, 17 a bit off and 29 broken.
So the rebuild made the root's top worse than live, and the free-fit root is far worse.

Where the breaks come from, read on the stages of the build (`e10.npz`) with the same pass marks:
- The free fits themselves (`fit`) have 41 fine root tops, 13 a bit off and 3 broken, about as good as live (43, 11 and 3).
- The cleaned targets the sliders were designed on (`Ts`) have 37 fine, 7 a bit off and 13 broken. The cleaning and the root blend
  broke 10 more heads.
- The sliders fitted to those targets, as served, have 35 fine, 18 a bit off and 4 broken.
So the free fit is not the problem at the root's top. The steps after it are. The slider rebuild must read every stage with the
measure: the targets first, then the fitted sliders. The next slider work must bring the root's top
to fine on all 57 heads by this measure, and keep the nose's other gains.

## The crater at the top of the root (2026-11-23, open)

David sees on pmha04, from the front, "a literal crater at the top of his nose": a sharp peak where the nose meets the brows, with a
pit on each side, and dark slits beside it. Terena Adare has it too. It is **live's own root shape**, made by the old Root height and
Root dip presets, and the served version copies it because its root target is live's (`ROOT_FROM_LIVE`). The base build with only
Root place and Root width has a smooth root. The clay pictures only show it from the front at high zoom, centred on the eye line
(`clay_front.py`, `CY=0`, half size 16 mm); three-quarter views hide it.

Taking the root from the free fit instead (served as `?nose=fitroot`, files `sliders_k10.json` and `page_k10.json`) removes the peak:
the root is broad and smooth like KOTOR's, and reads a median of 0.48 mm from KOTOR's with 1 head over 1 mm (live: 0.42 mm, none).
But it moves the brows by up to 3.86 mm on 20 heads (`browshift.py` against the base build), and leaves a dark horizontal band across
the top of the root on pmha04 and Bastila. That band is probably Bastila's "lil crease" that David still sees on the served version.

The next step is a root target that is the free fit's broad shape but does not move the skin within about 6 mm below the brows: for
example the fit's root blended back to the base above 4 mm over the eye line, measured with `rootcheck.py`, `browshift.py`,
`faultsat.py` and front close-ups of pmha04, Terena Adare and Bastila before showing David.

## Files and data

- Code and scripts are committed on `nose-lower`: `src/bin/nose_ceiling.rs` and `crates/character_customisation/tools/python/nose_rebuild/`.
  Build the tool with `CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin nose_ceiling`. The Python scripts run
  with `~/.claude/tools/likeness-fit/.venv/bin/python -I`.
- The data of the served version lived in the scratch folder of the conversation that made it,
  `/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/`: `rebuild/live.bin` (live dump),
  `rebuild1/base.bin` (Root place and Root width only), and `rebuild3/` (targets of the narrowed rim rule, cleaned fits, `d18w3.npz`,
  `e10.npz`, `k10.npz`, viewer dumps). That folder may be gone. Every file can be made again with the commands above; the refit takes
  about 10 minutes.
- The viewer stack is `~/.claude/tools/likeness-fit/hq/parallel/noserebuild`. Its server ran in that conversation; start it again with
  `cd ~/.claude/tools/likeness-fit/hq/parallel/noserebuild/served && python3 -m http.server 8801 --bind 127.0.0.1 -d .`. The default nose
  is `sliders_rebuild.json` and `page_rebuild.json` (the 10 mm version), `?nose=fitroot` the root from the free fit, `?nose=live` live.
- Front close-ups of the root: `clay_front.py` (set `CY=0`). The `clay_*.py` scripts read .obj files written by `dumpobj.py` and KOTOR's
  .obj files written by `nose_ceiling` into its obj folder.

## Why the sliders break the nose at the ends of their ranges (2026-11-23, measured)

David pushed a few sliders to their ends and the nose fell apart. The 18 rebuilt sliders are not local, and they are tangled:
- Each slider moves its own point by 1 mm per unit, but 74% to 96% of its movement lies more than 6 mm from that point. Each one
  moves most of the nose, because `design.py` lets the rest of the skin follow by least squares over the 57 fits.
- Several pairs move the skin in nearly opposite ways. Wing depth against Wing base height has a cosine of -0.86, and Bridge width
  against Tip width -0.61. 8 of the 153 pairs pass 0.5 either way.
- The heads' values cancel each other through those pairs, so the values run large: Wing width goes down to -10.7 and Upper wing
  width to -10.2, which are 10 mm moves. Each range is the lowest and highest value of any head (`package.py`), so one end of a
  range is only safe together with that head's other values. A player who moves one slider alone gets the large move without the
  movement that cancelled it.

David's decisions, 2026-11-23:
- The zone measures come first. The sliders are rebuilt only once the measures read what David sees.
- The rebuild makes each slider local to its own part and keeps pairs from pushing the same skin in opposite ways. If the local
  sliders then match KOTOR less closely, that does not justify linked sliders. It shows which sliders are missing.

## Open

1. **Dorak's nostril ends.** Seen from the front, the outer ends of his nostrils rise above the middle of the nose's lower edge, where
   KOTOR's lower edge is level. The free fit has the same fault, because there is no KOTOR skin to pull the nostril sill onto: KOTOR's
   nostrils are open holes. A handle "Nostril end height" (vertex 2689, up and down) was tried and cannot help until the target has it.
   The next step is to read KOTOR's lower edge from the front, as a measure, and to add it to the targets or set that handle's value from
   it.
2. **Turned triangles.** At the presets, the kit's checker finds faults on about 20 heads, around 100 in all, mostly at the nostril rims.
   At the ends of their ranges most sliders fold the skin on many heads. The likely fix is a movement that changes along the range, as
   the old sliders' keys did. David has left this to the session.
3. **pmha04's root** is pinched in live and in the rebuild, unlike KOTOR's.
4. Nothing is committed: `nose_ceiling.rs`, the scripts and this note are in the `nose-lower` worktree, beside the old session's
   uncommitted change to `nose_tip.rs`.

## The local nose (2026-11-23, night, served as `?nose=local`)

David asked for a better nose whose sliders are usable and do not blow up. This version follows his decision that each slider is local
to its own part, with no pairs that cancel. It is built by `design_local.py` and `package_local.py` in `nose_rebuild/`. The served files
are `sliders_local.json` and `page_local.json` (copies of `sliders_sm2.json` and `page_sm2.json`).

**How it is built.**
- Three whole-nose sliders come first: Nose depth, Nose height and Nose width. Each moves the whole nose zone. Their values are solved by
  least squares on each head's target.
- The 18 handle sliders of round 5 stay, plus two new ones on the upper sides of the bridge (Upper side width and Upper side depth). The
  leftover after the sliders was largest there.
- A handle's value on a head is the movement of its own point on that head's target, so the values are KOTOR's own spread. The values are
  then solved again with a pull towards those movements, and the fields refitted (three rounds).
- Each field is zero beyond its support, a radius of 6.4 to 11 mm around its point and its mirror point, plus a fade. The fade is at least
  2.5 times the slider's largest movement, so a slider alone at an end cannot fold the skin at the fade's edge.
- The skin inside each nostril follows the rim (30 rounds of neighbour averaging), and each field is smoothed twice.
- The root's target is live's root (`ROOT_SRC=live`). The free fit's root broke the root's top on 20 to 36 heads once masked, because the
  free fit moves the root's skin by 2 to 3.5 mm up to 12 mm above the eye line and the nose mask cuts that movement. Widening the mask
  made it worse and moved the brows by up to 3 mm.
- The command: `ROOT_SRC=live TOP=16 TOP_FADE=12 GLOBALS=z,y,xs FADE_GAIN=2.5 NOSTRIL=30 SMOOTH=2 EYE_FADE=6` with the other variables
  of the served version, `RADIUS=1.6 ALS=3 MU=0.05 EXTRA="Upper side width:2631:0,Upper side depth:2477:2"`. The scripts that run the
  chain and the readings are in `/private/tmp/claude-501/-Users-david-perso-kjk/a8cfb3f8-cfbc-4f83-bca8-f38969d59391/scratchpad/n/`
  (`run.sh`, `endsrun.sh`, `ends.py`, `endseval.py`, `endpics.py`) and `.../scratchpad/w/evalbuilds.py`.

**Readings on all 57 heads, at the presets** (root-top kinks on KOTOR's own triangles; trough and shading from the mesh normals):

| | Live | Rebuilt | Local |
|---|---|---|---|
| Root tops over the broken mark (kinks above 0.38) | 2 | 2 | 0 |
| Trough over 0.15 | 14 | 17 | 9 |
| Nose shading against KOTOR's, median | 10.1 deg | 7.1 deg | 8.0 deg |
| Identity test, own KOTOR nose nearest / in nearest 3 | 21 / 36 | 51 / 57 | 39 / 55 |
| Turned triangles in the nose | 70 on 10 heads | 139 on 40 heads | 1 on 1 head |
| Largest brow shift | 1.07 mm | 0.04 mm | 0.47 mm |

pmha04's root-top kinks fall from 0.44 (rebuilt) to about 0.1, and Terena Adare's from 0.59 to about 0.3.

**The ends.** Each slider was set to the low and the high end of its range on three heads, with every other slider at the head's preset
(`ends.py`, 150 builds for local, 120 for the rebuild).

| | Rebuilt | Local |
|---|---|---|
| Ends with a new crease sharper than 45 degrees | 35 of 40 | 14 of 50 |
| Ends with a new crease sharper than 90 degrees | 30 | 4 |
| Ends with new turned triangles | 34 | 7 |

The local version's worst ends are at the nostril rims: Upper wing width at its high end tears pmha06's rim, and Nose width, Underside
height and Wing height crease a rim on one head each. Two rounds of repair were made (the fades, then the nostril and the smoothing),
which is the loop limit, so these go to David as pictures.

**The trough from the pictures** (all 57 heads shot with `?nose=local`, in `.../scratchpad/w/shots_local/`): 6 heads at or above
Bastila's old score of 0.178, against 14 for the rebuild. Bastila goes from 0.178 to 0, Terena Adare from 0.244 to 0.03, comm_b_m from
0.277 to 0.07, and pmha04 from 0.366 to 0.24. sith_app stays high (0.42). The close-ups show pmha04's crater and Terena Adare's peak gone.
Thin lines remain beside the eyes' inner corners on pmha04, old_a_m and pmha06. The agent looked at all 57 close-ups and saw no head
broken that was not broken before.

David's page for this version: `https://claude.ai/artifact/4C1TT5TPzavrJFgYkSsMFs` (key in `.../scratchpad/w/page2_key.json`).

### David's answers on the comparison page

David answered the 24 cards on 2026-11-23. He judged the new nose closer to KOTOR on 15 heads, the rebuild closer on 2 heads (old_w_m and comm_w_f), and the two the same on 7 heads. He marked the rebuild broken on Terena Adare and pmha04. He marked no head broken with the new nose. He saw no obvious fault on the KOTOR heads at their own settings, but he can still break some sliders at their extreme values, and he finds some sliders weak. The next step is to go through the sliders with him one at a time.

### Open slider items from David (2026-11-24)

David tried the local nose's sliders in the viewer and listed four faults. All other sliders were fine to him.

1. Nose depth moves a rectangle of skin across the nose straight into or out of the face. Forward values work fairly well, but negative values quickly look wrong.
2. Nose height has the same fault, less strongly. Negative values are worse and leave a bump near the lips.
3. Upper wing width at its maximum turns the nostrils inside out.
4. Wing height at its minimum turns the nostrils inside out.

For items 1 and 2, David would like the nose to slide on the face rather than drag the skin with it. For items 3 and 4, he expects the inside of the nostrils to be mostly unaffected, with the nostrils rebuilt as holes whatever the rest of the nose does.

### The sliding nose and the nostril holes

These changes are in `design_local.py`. The new version is served on the nose rebuild stack as `?nose=slide` (port 8801).

The script first works out the face under the nose. It does this by filling the skin inside the nose mask with a biharmonic membrane from the skin around it. A point's relief is its height above that face.

- **Nose depth** (`GLOBALS=zr`) now makes the nose grow out of the face. Each point moves forward in proportion to its relief, by 1 mm per unit at the tip. A head's value is the forward movement of its tip, meaning the scored points at 70% or more of the nose's height. The growth fades out between 20 mm below the eye line and the eye line itself (`DEPTH_LO=-20 DEPTH_HI=0`), so the root keeps its own sliders. KOTOR's values run from −8.9 to 2.2 mm.
- **Nose height** (`GLOBALS=ys`) now slides the nose up and down along the face under it. The nose keeps its height over the face, and the skin around it only slides. It fades out over the same band (`HEIGHT_LO=-20 HEIGHT_HI=0`). Without that fade, the slide crowded the skin at the top of the root and raised the root readings.
- **The wing sliders** now fade to zero within 8 mm of the inside of the nostrils and the rim facing into it (`HOLE_FADE=8`). The nostril openings keep their shape whatever the wing sliders do.

I also tried moving each nostril as one affine piece fitted to the skin around its opening (`RING`). It made the end tests worse, so it is off.

The served version was built with these settings: `HOLE_FADE=8 HEIGHT_LO=-20 HEIGHT_HI=0 DEPTH_LO=-20 DEPTH_HI=0 ROOT_SRC=live TOP=16 TOP_FADE=12 GLOBALS=zr,ys,xs FADE_GAIN=2.5 NOSTRIL=30 SMOOTH=2 EYE_FADE=6`, plus `run.sh`'s defaults.

The readings below are at each KOTOR head's own setting, on all 57 heads, against the previous local nose (sm2).

| Reading | Previous local nose | Sliding nose |
|---|---|---|
| Roots over the kink pass mark | 0 | 0 |
| Heads with a mesh trough over 0.15 | 9 | 13 |
| Own KOTOR nose picked as nearest | 39 | 41 |
| Flipped triangles in the nose | 1 | 0 |

The end tests also improved. Ends that leave a crease sharper than 90° fell from 4 to 2. Ends that flip triangles fell from 7 to 5. Some of those flips are noise on the back of the head, because the test's zone has no depth limit.

In the pictures, Nose depth at its low end no longer leaves a vertical crease beside the nose on comm_b_m, n_hussef or pfha02. Wing height at its low end and Upper wing width at its high end no longer close the nostril openings on old_w_f, mod_layne, pmhc01, mod_kyle_katarn, old_b_m or pmha06. The wing sliders now move the wings about a third less at their ends.

### David's verdict (2026-11-24)

David validated the sliding nose (`?nose=slide`, version hf8) as it is. He said all its sliders make sense. In his view it is the biggest success so far on any face feature. The only sliders he does not love are Root height and Root dip, and he chose not to chase them for now.

### Parked faults and the variety verdict (2026-11-24)

The owed checks of the measure system proposal (version 4, section 14.4) ran on 2026-11-24. They are written up in
`kjk-nose-owed-checks-2026-11-24.md`. David agreed with the results and parked two faults next to his own Root height and Root dip
feedback. They are known and not urgent:
- Side width at its low end crumples the nostril rims seen from below, and turns rim triangles on 52 of 57 heads. The likely fix is the
  wing sliders' hole fade, applied to Side width.
- Nose width at its high end leaves a patch on the cheek beside the nose, on pmha02, pfhc02 and old_w_f. The likely fix is a fade that
  stops Nose width before the cheek.

David judged the variety sheet good. The variety check of section 11.3 passes.
