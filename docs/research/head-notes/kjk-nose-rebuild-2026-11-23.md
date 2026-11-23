# The nose rebuilt from free fits, 2026-11-23

David and the main session work on the nose alone now, with no HQ. This note holds the whole state of the rebuild. The earlier work is in
`kjk-nose-handoff-2026-11-23.md` on `character-customisation`.

## Where it stands

The rebuilt nose is served on port 8801 (`~/.claude/tools/likeness-fit/hq/parallel/noserebuild`, started with
`python3 -m http.server 8801 --bind 127.0.0.1 -d served` from that folder). Viewer 2 there shows the rebuilt nose by default and the live
nose with `?nose=live`. Nothing is folded into viewer 2's default on port 8765.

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
