# What stands between the head sliders and the game, as of 2026-11-25

This note is an appendix of `kjk-slider-review-2026-11-25.md`. A read-only research pass wrote it on 2026-11-25. That pass read the roadmap, the head notes, the memory notes, the slider data and the code, and it changed nothing. David had asked whether the head work would keep hitting problem after problem, so the pass measured how much of the road from the sliders to a head a player can use in kjk has been walked, and what has never been tried. Each claim carries a tag. "[file]" means it was read in a note, "[code]" means it was seen in code or data, and "[inference]" means it is the pass's own conclusion.

Paths in the repository are given from the root of the kjk repository, on the branch `character-customisation`, whose worktree is `/Users/david/perso/kjk/.claude/worktrees/head-paint`. "The roadmap" means `docs/research/2026-11-19-head-roadmap.md`. The slider data lives in `/Users/david/.claude/tools/likeness-fit-data/sliders/web/`, and the live viewer 2 lives in `/Users/david/.claude/tools/likeness-fit/hq/viewer2/`.

## 1. Part A, and decision 52

- No slider-made head has ever been loaded in kjk. No crate outside `crates/character_customisation/` depends on any head crate. The only hit outside that folder is a KOTOR node name in `crates/game/src/aim_pose_probes.rs:112`, which has nothing to do with these crates [code].
- No head crate depends on `fmt_odyssey`, on an asset crate or on Bevy. No MDL writer was found anywhere in `crates/` [code].
- Our head wears KOTOR's body, plays KOTOR's animation clips and lip syncs only in viewer 2, which is a browser page (roadmap line 85, and `crates/character_customisation/tools/viewer2/viewer2.js:228`) [file, code].
- A1 (our head moves like KOTOR's) is marked "validated" for viewer 2 only. The computed blink "has not run in kjk yet" (roadmap lines 38 and 614) [file].
- The animation calibration last ran on 2026-11-20 at 20:54 (`/Users/david/.claude/tools/likeness-fit-data/calibration/`). That is before every version 4 slider set [code]. The roadmap lists rerunning it as a step before anything ships (roadmap line 400) [file].
- A2 (headgear and volume) is still waiting. The first check reported heads up to 15 mm outside the original and was not trusted. Making that check trustworthy is still open (roadmap lines 615 and 570) [file].
- The slider ranges are KOTOR's spread plus a margin of 15% on each side. No headgear check sets them (`MARGIN` in `crates/character_customisation/tools/python/nose_rebuild/package_local.py`) [code].
- A3 (our head loads in kjk), A4 (vertex and performance budget) and A5 (the look in the engine) are "Not started" (roadmap line 616). Nothing found since then changes that [file].
- Decision 52 (roadmap line 680) paused shape polish "until one head goes from sliders to kjk". That never happened [file].
- Decision 52 was never retired either. Two reviews of the measure system said it was "ignored in practice" (`docs/research/measure-system-reviews/v2-review-1-opus.md:448` and `docs/research/measure-system-reviews/v2-review-2-opus.md:318`) [file].
- Proposals v3 and v4 both ask David "Does decision 52 still hold?" (`docs/research/2026-11-24-head-measure-system-proposal-v4.md:617` and `:708`). No answer was recorded before this review [file].
- An earlier handoff called this step "the spine". It said the spine "was the reason the slider work started, and nothing has gone through it yet" (`docs/research/head-notes/kjk-shape-lead-handoff-2026-11-20.md:63`) [file].

**David's answer, given on 2026-11-25 after he read the review.** Taking a slider-made head into kjk does not worry him. His words were "we've already proven that would work" and "it doesn't scare me". So shape work does not wait for that step, and the items of part A stay as they are. The roadmap records this as decision 84.

## 2. Vertex counts, and whether the sliders survive a change of mesh

### The counts

- A KOTOR face mesh has about 500 vertices, and the face itself has about 250 (`docs/research/2026-11-18-kotor-head-meshes.md:12`) [file].
- Our mesh has 4,750 vertices, and every slider file declares a `vertex_count` of 4,750 [code]. The slider designs work on 4,553 merged vertices [code]. Viewer 2 draws 5,852 vertices, because the texture seams split some of them (the header of `crates/character_customisation/tools/viewer2/sliders.js`) [code].
- The default sets add vertices on top of that. The jaw's split adds 241 vertices (`jaw/split_v4zi.json`) [code]. The top of the face's split adds 3,722 vertices, which brings the skin to 8,275 (`brow/split_top23h.json`, and `docs/research/head-notes/kjk-top-face-v4-2026-11-24.md:1216`) [code, file].
- Extra geometry is also allowed at the eyes and at the nose tip (version 4 proposal, section 8, and decision 79) [file].
- So the working mesh has grown, while roadmap step B5 asks for fewer vertices [inference].

### The plan for the shipped mesh

- The agreed order is in the memory note `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/kotor-heads-as-target.md` [file].
- Step 1 is a shape test that recovers slider-made targets exactly.
- Step 2 is a curve of the fit's loss at about 700, 1,500 and 3,000 vertices. It was run only for a FLAME fit, on 2026-11-18, and never for the sliders. Reducing the mesh alone lost 0.17 mm at about 2,900 vertices, 0.33 mm at about 1,450 and 0.45 mm at about 690 (`docs/research/2026-11-17-head-parts-and-controls.md:655-666`) [file].
- Step 3 (a desk check of each candidate against the rig contract) and step 4 (a talking head in the engine) were never done. B5 is "Not started" (roadmap line 623) [file].
- The minimum GPU note (`docs/research/2026-11-18-minimum-gpu-target.md`) sets no vertex budget for a head. The word "head" appears in it once [file].

### How the sliders are stored

- Every slider is a table of offsets per vertex, keyed by the vertex's index. A `Slider` holds `vertices: Vec<u32>` and `moves: Vec<f32>`, which give metres per unit for each listed vertex. A slider with keys mixes `Field`s, which have the same form. `add_to` writes into `positions[v]` directly (`crates/character_customisation/head/head_sliders/src/set.rs:30-32`, `:61-66` and `:172-178`) [code].
- The nose's local handles are vertex indices. For example, "Root height" is vertex 2311 moved along axis 2. `package_local.py` writes each nose slider as `vertices` and `moves` (`crates/character_customisation/tools/python/nose_rebuild/package_local.py`) [code].
- The jaw (`crates/character_customisation/tools/python/jaw_v4/jaw_package.py:29`) and the top of the face (`crates/character_customisation/tools/python/top_v4/top_package.py`) write the same format [code].
- The eye construction reads vertex rings from `lid_edges.json`. The corners are vertices 3611 and 3607, and each eyeball is found from a ring of 8 vertices (`crates/character_customisation/head/head_eye_curve/src/maker.rs:113-126`) [code].
- The jaw's rounding, the splits (which store parent vertex indices), the nose's symmetry pass and the start shapes are all tied to this mesh as well [code].
- So none of today's sliders would survive a new vertex count or a symmetrical layout without being made again. At best the offsets could be resampled onto a new mesh, and no tool for that exists [inference].
- Decision 79 already refused a symmetrical layout, because it "would touch the texture places, the rig's weights, the lid edges and every feature's fields" [file].
- The version 4 proposal says curves "move to another mesh more easily, which matters while the shipped mesh is still open" (section 9.1) [file].

### The start shapes

Decision 47 says "a head is nothing but its slider values". That is not true today. Each head in viewer 2 is a start shape of its own plus the values of every slider (the header of `sliders.js`). The top of the face's note says "That start shape is not a slider. A player who builds a head never gets it" (`docs/research/head-notes/kjk-top-face-v4-2026-11-24.md`, section "Where the V starts") [code, file]. The next conversation must remove the start shapes, so this passage says exactly what they are.

**Where `starts_all.bin` is made.** The command is `sliders all-features starts <data>`. In `crates/character_customisation/head/head_sliders/src/bin/sliders.rs:110-112`, the key "all-features" calls `head_sliders::bench::all_starts`. That function is in `crates/character_customisation/head/head_sliders/src/bench.rs:1074-1105`. It writes `web/starts_all.bin` under the slider data folder [code]. The file in use is dated 2026-11-20 at 21:29, in both the data folder and viewer 2's served copy (`/Users/david/.claude/tools/likeness-fit/hq/nose/data/starts_all.bin`) [code].

**What it holds per head.** The file is 3,249,000 bytes. That is 57 heads times 4,750 vertices times 3 float32 coordinates, in metres in each fit's frame [code]. For each head, `all_starts` does four things [code].
1. It reads the head's stand-in `heads/<name>/standin_pre`. That stand-in is the head's old FLAME fit from `kotor-heads/fits_v6`, placed with its neck rim on KOTOR's ring and before smoothing. It is written by `crates/character_customisation/tools/sliders/prep_nose.py:117`.
2. It walks through the five features of `feature::all()`, which are the nose, the jaw, the brow, the cheeks and the eyes (`crates/character_customisation/head/head_sliders/src/feature.rs:323-325`).
3. For each feature, it subtracts the feature's "own shape" from the stand-in. The own shape is the head's movement from the base head, minus the harmonic fill of that movement from the zone's edge, times the zone's weight (`Zone::own_shape`, `crates/character_customisation/head/head_sliders/src/zone.rs:62-72`).
4. It pastes the old eye shape onto the result (`eyes::paste_start_mesh`). This paste is on unless `EYES_PASTE=0` is set, and it is always on in the browser module (`crates/character_customisation/head/head_sliders/src/eyes.rs:1055-1061`).

So inside the five zones, a start keeps the smooth fill of that head's fit, which carries the head's broad proportions through the zone. Outside the five zones, a start keeps the whole fit [code]. The lips, the mouth, the skull, the ears, the neck and the back of the head are in no zone of `feature::all()`, so each head's own fitted shape there lives entirely in its start [code, inference].

**The per-feature starts.** Each feature also has its own `web/<feature>/starts.bin` (`feature.rs:214`). `write_starts` writes it (`bench.rs:1031`). It holds each stand-in with only that feature's own shape taken out (`crates/character_customisation/head/head_sliders/src/heads.rs:101-107`). Viewer 2 loads `eyes/starts.bin` for the eye kit (`sliders.js:55` and `:122`) [code].

**Where the start is added.** Viewer 2 loads `starts_all.bin` at `sliders.js:53`. It builds each head with `builder.build(starts.subarray(i * VC * 3, (i + 1) * VC * 3), values)` at `sliders.js:109` [code]. The Rust builder takes the start as its `start` argument and adds the slider movements to it (`SliderSet::unsmoothed` and `SliderSet::build`, `set.rs:184-254`) [code]. The native tools read the same file, in `crates/character_customisation/head/head_sliders/src/jaw_edge.rs:223`, `crates/character_customisation/head/head_sliders/src/lips.rs:980`, `crates/character_customisation/head/head_sliders/src/bin/eye_ceiling.rs:112` and `crates/character_customisation/head/head_sliders/src/bin/eye_audit.rs:389` [code]. The native solver `World::load` builds per-feature starts the same way (`heads.rs:101-107`) [code].

**Which presets were solved on top of it.** Every preset in viewer 2 was solved on top of the starts [code, inference].
- The older sets were solved by the native kit on the starts. These are the lips (`lips/sliders_r2.json`, 12 sliders), the cheeks (4), the old brow, the eye curve and the skull (8). `lips.rs:901` says so for the lips [code].
- The nose (hf8, `nose/sliders_r5_slide.json`) was fitted to `T = fit - root`. Here `root` is each head's own build from `root.bin` (`crates/character_customisation/tools/python/nose_rebuild/design.py:20-31` and `crates/character_customisation/tools/python/nose_rebuild/build.py`) [code].
- The jaw (`v4zi`) was fitted to `T = (fit - start) + (live - rest)`. Here `rest` is viewer 2's build of each head with the jaw's sliders at rest (`crates/character_customisation/tools/python/jaw_v4/jaw_design.py:20-37`, built by `crates/character_customisation/tools/python/jaw_v4/v2build.mjs` with `REST=jaw`) [code].
- The top of the face (`top23h` and the local sets) was fitted to `T = target - start`. Here `start` is each head's `<head>_start.obj`, which is a viewer 2 build (`crates/character_customisation/tools/python/top_v4/top_local.py:87-89` and `crates/character_customisation/tools/python/top_v4/targets.py:28-64`) [code].
- All of those rest builds start from `starts_all.bin`. So every head's slider values only make sense on that head's own start [inference].

**What a head would be without it.** Without the starts, a head would be the shared base head (`base.bin`, 57,000 bytes, which is 4,750 vertices times 3 float32) [code]. The fixed base movements would be added at full strength. These are "Jaw base" in `jaw/sliders_v4zi.json` and "Top base" in `brow/sliders_top23h.json`, and the nose has none [code]. The slider values would be added on top. No file holds a shared mean start, so nothing stands in for the starts' broad shape [code]. With every slider at rest, the heads' builds differ by up to 20 mm, and pmha02's V over the nose reads 4.8 mm where KOTOR's reads 1.8 mm (the top-face note, "Where the V starts") [file]. A 2026-11-20 handoff noted that "no one has drawn a head made from the base head and its slider values alone" (`docs/research/head-notes/kjk-shape-decision-handoff-2026-11-20.md`). That picture was not found anywhere since [file].

**David's requirement, set on 2026-11-25 after he read the review.** David called the start shapes "a BIG BIG miss on my part that i did not catch in v4". He set a hard requirement. Any head must be reached from any other head by moving sliders only. His example was "we can reach for example male A3's face by moving slider when we have something that looks like male A4". The roadmap records this as decision 82.

## 3. Features under version 4

- **The nose is validated** (decision 80). It has 25 sliders (`nose/sliders_r5_slide.json`) [code]. It still sits on the old start shapes [code].
- **The jaw, chin and throat are paused and near-validated.** The set `v4zi` has 37 sliders and a fixed base [code]. It meets the distance bar on 4 of 6 parts. The lumps along the seam, the back of the jaw, the neck and the roughness are still open (`docs/research/head-notes/kjk-jaw-v4-2026-11-24.md:1646`) [file].
- **The eyes, the brows and the forehead are not validated.** The default `top23h` has 23 brow and forehead sliders, a fixed base, and 24 eye handle entries (`brow/sliders_top23h.json`, `eyes/sliders_top23h.json`) [code]. David rejected the brow and forehead sliders on 2026-11-25, because each one moved the whole top of the face (decision 81). The local redo is in progress. `top26l` has 26 sliders and `top26m` has 31. They still crumple at their ends, and the inverted V over the nose is not fixed (top-face note, lines 2153 to 2300) [file].
- **Not started under version 4.** The lips have 12 old sliders, the cheeks have 4, and the skull has 8 [code]. The ears exist only as previews behind `?ears=`, and decision 69 keeps them out of every measure [code, file]. The back of the head has no sliders [code]. The "face plugged into a neck" structure is not in the roadmap yet (memory note `/Users/david/.claude/projects/-Users-david-perso-kjk/memory/face-plug-structure.md`) [file].
- **Checks never run across features.** Nobody has set all features to their ends on one head. Nobody has tested pairs of sliders from different features. Nobody has read the seams between features. Symmetry has never been checked over the whole head. A variety sheet of sampled heads exists for the nose only. The neck rim has never been read with every feature moving at once. The blink and the lip sync have never been checked on edited heads. The jaw note still lists "the talking shapes AA and OW with the new jaw" as open (line 1654). The top-face note puts the blink and the lid piece out of scope (line 168) [file].

## 4. Paint and hair

**Paint (part C).** The paint runs live in viewer 2. It is written in Rust and WGSL in `crates/character_customisation/head/head_paint_gpu`, and the browser runs it through WebGPU. It has layers for the skin, the lips, the brows, facial hair groups and the eyes [code]. On 2026-11-25 David found the skin flat, "like SWTOR", and the pores far too big. Pushing the existing layers made the skin look dirty or bruised, so new kinds of layers are needed (memory note `skin-paint-needs-new-layers.md`) [file]. Lip texture work is ongoing on the branch `lips-surface` [file]. Whether to copy KOTOR's painted-in shading waits for the engine (decisions 20 and 27). The body's skin is not matched to the head yet [file].

**Hair (part D).** The first hair prototype (D1) was done on 2026-11-19. It builds Bastila's and Carth's hair from small files of curves. Its known flaws are listed in the roadmap under "First hair prototype (D1)" [file]. The hair crate `crates/character_customisation/head/head_hair` has had no commit since the crates commit of 2026-11-22 [code]. Step D2 never started. The hair caps must be placed again on the new skulls before anything ships (roadmap line 400) [file].

## 5. Parts that are Python or browser-only

- Several steps run only in viewer 2's JavaScript [code].
  - The jaw's chin rounding and its seam smoothing (`sliders.js:312-330`).
  - The topology of the split meshes (`refinedTopo`, `sliders.js:499`).
  - Applying the fixed base movements.
  - The map from 4,750 to 5,852 vertices.
  - The ear previews.
  - `keepOutOfEyes` (`viewer2.js:272`).
  - Turning the lid pieces.
- The jaw note says "What ships must be Rust" (`kjk-jaw-v4-2026-11-24.md`, from line 1596) [file].
- The slider design and packaging scripts are Python. These are `design_local.py`, `jaw_local.py`, `top_local.py` and the `*_package.py` scripts, under `crates/character_customisation/tools/python/` [code].
- The readings are Python too. Whether they may stay in Python is question 3 of the version 4 proposal [file].
- The texture layout comes from `kotor_layout.py` [file]. The start shapes come from the native `all_starts` and `World::load` [code].
- The paint shader has never run natively. The "light from maps" look would need a change to kjk's renderer (roadmap line 498) [file].

## 6. Open matters that could undo finished slider work

- The shipped mesh and its vertex count (B5 and A4) are undecided, and every slider is stored per vertex.
- A symmetrical layout is "a separate and larger decision, not yet taken" (decision 78).
- The start shapes still carry part of every head, so decision 47 is not met. David has since made reaching any head through sliders alone a hard requirement (decision 82). Every preset of every feature was solved on top of the starts, so every preset must be solved again once they are removed [inference].
- Decision 52 was unanswered at the time of the pass. David answered it on 2026-11-25 (decision 84, see section 1).
- Decision 42 was overridden by "model A" (memory note `sliders-direct-model-a.md`), but the roadmap text was not amended.
- The face-plug structure, and the seam line over the top of the head, are not yet chosen.
- The headgear volume, which is meant to set the slider ranges, is unverified (decision 9).
- Two choices wait for the engine. One is whether the engine or the sliders carry the blink (decision 5). The other is the painted-in shading (decisions 20 and 27).
- The lid piece is deferred until there are real lid meshes. David found the lid "badly broken" on 2026-11-23 (roadmap, item 1p of the board).
- Decisions 78, 79 and 81 are marked "provisional".
- Several parts of the version 4 done bar are still open. David has not set the shares. The guard that would replace decision 72 is not accepted yet. The mesh ceiling rule is not confirmed. The nose's "Root height" and "Root dip" sliders are parked.
- Where the code will live is "not final and will move before the mod ships" (decision 23).
- Patents on hair are checked before shipping (decision 38).
- The calibration is stale, and it "must be rerun when the mesh changes" (decision 62).
- The branch holds 291 commits since 2026-11-22. It adds about 102,000 lines under `crates/character_customisation` and about 38,600 lines under `docs` [code].
