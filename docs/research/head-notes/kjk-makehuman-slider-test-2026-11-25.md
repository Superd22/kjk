# The MakeHuman slider test, 2026-11-25

This note records the test briefed in `../head-briefs/brief-makehuman-slider-test.md`. It serves part B of the roadmap, steps B2, B3 and B5, for every feature. The test asks two questions. The first is what today's sliders reach when every head is built from the shared base and slider values only. The second is whether MakeHuman's 180 sliders are a better source of slider shapes than ours. The nose is the control and the mouth is the trial.

## Where things are

- The worktree is `.claude/worktrees/mh-test`, on the branch `mh-slider-test`, cut from `character-customisation`.
- The scripts are in `crates/character_customisation/tools/python/makehuman_test/`. Run the Python ones from `~/.claude/tools/likeness-fit/` with `.venv/bin/python -I`.
- The viewer stack is `~/.claude/tools/likeness-fit/hq/parallel/mhtest/`, served on port 8782. Its page scripts are a copy of viewer 2 in `~/.claude/tools/likeness-fit/hq/mhtest-src/viewer2/`. David's viewer on port 8765 is unchanged.
- The lasting copies of the pictures, readings and solved values are in `~/.claude/tools/likeness-fit-data/makehuman_test/`. The working files are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/`.
- The brief names pmha03, but pmha03 is not one of the 57 test heads. The player heads in the set are pmha01, pmha02, pmha04, pmha05 and pmha06. The test uses pmha02 and pmha04 in its place.

## The tools

- `lib.py` holds the loaders, the zones and a small renderer. Every loader stops with a message when a file or a key is missing.
- `mhbuild.mjs` builds heads through viewer 2's own kit in a headless browser, like `jaw_v4/v2build.mjs`, but on the test's own stack. It loads the page once. `QUERY="&starts=base"` builds every head on the shared base. `VALUES` replaces chosen slider values, and `JOBS` builds a list of single slider settings from the head at rest. Its builds match David's viewer to the last bit on pmhc04 and Bastila.
- The page copy has two options. `?starts=base` replaces every head's start shape with the shared base. `?mh=nose,mouth` shows only those MakeHuman tabs. Without `mh`, all ten MakeHuman tabs show.
- `cat57.py` joins the 57 builds into one file in the nose readings' order, and lines each head up on its preset with the start shapes. `face` lines a head up on the face skin outside the nose and the mouth, which takes out only where the whole head sits. `nose` lines it up on the nose itself.
- `ends.py` reads single slider ends and pairs. `endpics.py` draws close-ups of the ends that break. `solve.py` solves one slider set's values on all 57 heads from the shared base.
- The nose readings are `nose_owed_checks/readings.py`, unchanged.

## Step 1. The size of the start shapes

`step1_starts.py` measures how far each head's start shape lies from the shared base. "Posed" first lines the start up on the base with a turn and a shift fitted on the face skin. That takes out where the head sits in space, which is the neck's business, and leaves its shape.

The start shapes sit up to 50 mm from the base before they are lined up, with a median of 15 mm. That shift is the head's place, not its shape. Their turn against the base is 1.2 degrees for the median head and 3.9 degrees at most.

| Zone | Median over the heads (mm) | Largest on any head (mm) |
|---|---|---|
| Forehead | 4.0 | 14.6 |
| Brows | 3.7 | 12.1 |
| Around the eyes | 2.4 | 11.0 |
| The eye's own area | 2.1 | 11.9 |
| Nose | 1.8 | 5.2 |
| Cheeks | 3.1 | 9.8 |
| Mouth | 3.5 | 9.5 |
| Chin | 3.3 | 16.4 |
| Jaw | 4.2 | 16.9 |
| Ears and sides | 9.5 | 23.7 |
| Neck | 18.1 | 41.9 |
| Skull and back of the head | 8.4 | 32.9 |

The median is taken over each head's own median. The heads whose starts differ most from the base are old_b_m, pfhc02, n_admoffh, comm_b_m and n_terenaadareh.

So on the face the start shapes carry 2 to 4 mm on a typical head, and up to 17 mm on the chin and the jaw. Outside the face they carry 8 to 18 mm on a typical head. A slider set without start shapes has to carry all of it.

Picture: `~/.claude/tools/likeness-fit-data/makehuman_test/step1_sheet.png`. It shows pmha02, pmha04, pmhc04, Bastila, Kreia and Terena Adare coloured by the posed distance from 0 to 8 mm, and the zones on the base.

## Step 2. Today's sets without the start shapes

All 57 heads were built from the shared base, the fixed base movements ("Jaw base" and "Top base") and today's slider values, with no start shape. The nose's values were then solved again from the shared base against the nose's own targets. The targets are the cleaned free fits with live's root, as the validated nose was made. The nose was read twice. "In place" lines the head up on the face, so the nose sits where the face puts it. "Lined up" lines the head up on the nose itself, so only the nose's shape is read.

The yardstick is how far the head sits from the nose's targets over the nose's whole mask, as a median over the heads. Today's presets with their start shapes sit 1.48 mm away. Today's values on the shared base sit 3.38 mm away.

Readings in place, all 57 heads:

| | Root kinks over 0.38 | Trough over 0.15 | Own KOTOR nose nearest | In the nearest 3 | Turned triangles (heads) | Place gap (mm) | Shape gap (mm) | Shading (deg) |
|---|---|---|---|---|---|---|---|---|
| Today, with the start shapes | 0 | 5 | 46 | 57 | 0 (0) | 0.63 | 0.32 | 7.5 |
| Today's values on the shared base | 0 | 2 | 18 | 38 | 0 (0) | 2.02 | 0.39 | 9.1 |
| Our nose, solved from the shared base | 0 | 1 | 21 | 37 | 44 (13) | 1.00 | 0.41 | 10.0 |

Lined up on the nose itself, today's values on the shared base find their own KOTOR nose nearest on a median rank of 1, with a worst rank of 8. So without the start shapes the nose keeps most of its shape, and loses most of its place. Solving the values again brings the place gap from 2.02 mm to 1.00 mm, but pushes a median of 5 of the 25 values to a limit, and turns 44 triangles on 13 heads.

The turned triangles here are counted against the shared base at rest. The readings script's own "turned" and "brow" readings compare against each head's old root, so they do not apply to heads built on the shared base, and they are left out.

## Step 3. MakeHuman's sliders in the viewer

`package_mh.py` writes MakeHuman's 180 sliders in the kit's format, one tab per zone of the MakeHuman note: nose (21), mouth (22), head shape (17), forehead and brows (7), eyes (34), cheeks (8), chin and jaw (8), ears (22), neck (10) and asymmetry (31). Our own 14 early eye controls are left out.

Each slider is one signed value from -1 to 1. Below 0 it uses MakeHuman's decrease shape, and above 0 its increase shape. In the kit's format that is a slider with keys at -1, 0 and 1. The offsets are scaled by 0.96. The kit smooths every head after its keyed sliders. On the nose and the mouth that keeps nearly all of each shape: the movement keeps its direction with a cosine of 0.95 to 1.0, except the mouth's dimples (0.83 at -1) and laugh lines (0.90 at -1), which are small and sharp.

With every MakeHuman slider at 0, the heads are identical to today's.

## Step 4. The ends

Each MakeHuman nose and mouth slider was set to -1 and to 1 alone on the shared base. Then every pair whose movements meet was set to its four corners. A pair meets when at least 30 vertices move by 10% of each slider's own peak. That gave 151 nose pairs and 152 mouth pairs. As a control, our own nose and lip sliders were set to the ends of their ranges in the same way.

A crease is the largest rise of the angle between two neighbouring skin triangles over the head at rest. An end breaks when its crease passes 45 degrees or it turns a triangle.

**The nose.** One of MakeHuman's 42 single nose ends breaks. Flaring at -1 creases a nostril rim by 52 degrees. No nose end turns a triangle. Our own validated nose has 9 of its 50 range ends over 45 degrees, and Side width at its low end creases by 101 degrees and turns 8 triangles. Thirteen of MakeHuman's 604 nose pair corners break where both sliders are fine alone. The worst is Nostrils angle at -1 with Width at -1, at 108 degrees. Flaring at 1 is in 5 of the 13.

In the close-ups, MakeHuman's nose ends are caricatures rather than torn skin. Depth at -1 flattens the nose so far that both nostrils close to slits. Tip at -1 pulls the tip down by 14 mm into a point. Flaring at -1 and Nostrils angle at -1 pinch one nostril's rim. Picture: `~/.claude/tools/likeness-fit-data/makehuman_test/ends_nose_single.png`.

**The mouth.** Seven of MakeHuman's 44 single mouth ends break. They are Lower lip width at 1 (126 degrees, 1 turned triangle) and at -1 (109 degrees, 5 turned), Position in/out at 1 (111 degrees, 1 turned), Depth at -1 (80 degrees, 1 turned), Height at -1 (62 degrees), Width at 1 (57 degrees) and Lower lip volume at 1 (43 degrees). Every one breaks at the same place, the left corner of the mouth, where the two lips meet. The right corner stays clean. Lower lip width at -1 pulls the lower lip in at that corner, and the others leave a small dark fold there. This is likely the trap the brief names: our base's corner differs from MakeHuman's surface on that side. That is not yet checked. Fourteen pair corners break where both sliders are fine alone, and Width at -1 is in 6 of them. Our own lip sliders break at one range end, Mouth corner depth at its high end (60 degrees). Picture: `~/.claude/tools/likeness-fit-data/makehuman_test/ends_mouth_single.png`.

**Reach and symmetry.** MakeHuman's sliders reach further than the kotor_fit zones they are named for, mostly where the anatomy says they should. Laugh lines and dimples move skin 28 to 32 mm out from the mouth zone, on the cheeks. The nose's Position and Septum angle sliders move the upper lip by 1.5 to 2.6 mm. Every central slider is symmetric to within 0.35 mm, read through MakeHuman's own mirror pairs. The two Position (in / out) sliders move one side on purpose.

## Step 5. David plays

**Our nose, by mistake, 2026-11-25.** The MakeHuman tabs sat at the end of a long row of tabs, and David did not see them. He played with our own "Nose" tab on the shared base instead. The page now takes `?tab=mh_nose` to open on a tab. His words: "The sliders feel good to use. But i haven't tested likeness". He named three faults, and said all three were there before.
- "root height still creates a V crease."
- "nose height lowering still creates folds in the skin around the nose where it should just slide imo."
- "nose width max still creates a fold and a plateau in the skin around the nose where it should just slide imo."

David confirmed that he tested our nose. So the three faults are in our set, and MakeHuman's nose has not been played yet. They match the ends test: our Root height at its low end creases by 70 degrees and turns 2 triangles, Nose height at its low end creases the cheek beside the nose by 51 degrees, and Nose width at its high end creases the cheek by 68 degrees.

**MakeHuman's nose, 2026-11-25.** David played with the MakeHuman nose tab on the shared base. His verdict: "Otherwise the rest work. Again, i haven't tested likeness." He named three faults.
- "position back/forward create a flat plateau against the lip when max value." The ends test read Position (back / forward) at 1 as moving the nose forward by 5.1 mm on average, with 1.2 mm of movement more than 10 mm from the nose and its sharpest crease (20 degrees) at the lip. The crease reading did not flag it.
- "hump moves the nose down for some reason when moving it up." Measured on our base, Hump at 1 moves the skin it moves down by 3.1 mm on average and forward by only 0.1 mm. So on our base the shape is mostly a downward pull of the bridge, not a hump.
- "tip down negative value make the nose COMICAL." Tip (down / up) at -1 pulls the tip down by 14.3 mm, the largest movement of any nose slider. It does not tear skin, so the crease reading passed it at 37 degrees.

So 18 of the 21 MakeHuman nose sliders worked for David as they are, and none of his three faults was a torn or turned surface.

**MakeHuman's mouth, 2026-11-25.** David played with the MakeHuman mouth tab on the shared base. His verdict: "Otherwise i don't see huge problems". He named two faults, both the same dip.
- "depth at -1 creates a dip that's weird looking above the top lip"
- "position back at -1 creates the same dip above the top lip"

He did not name the left corner's creases that the ends test found. So 20 of the 22 MakeHuman mouth sliders worked for him as they are.

## Step 6. Reach on the nose, first numbers

The values were solved from the shared base for three sets, against the nose's targets, lined up on the face. MakeHuman's use one signed value per slider from -1 to 1, with a pull toward 0.

| Set | Gap to the targets (mm, median) | Worst head (mm) | Values at a limit per head (median, of the set) |
|---|---|---|---|
| Today's presets with start shapes (yardstick) | 1.48 | 2.15 | — |
| Our 25 nose sliders | 1.70 | 3.27 | 5 of 25 |
| MakeHuman's 21 nose sliders | 1.83 | 2.82 | 2 of 21 |
| Both, 46 sliders | 1.20 | 2.23 | 2 of 46 |
| MakeHuman's, range widened to 1.5 | 1.84 | 3.34 | 0 of 21 |

Widening the range changes nothing, so MakeHuman's range is not what limits it.

| Set, in place | Root kinks over 0.38 | Trough over 0.15 | Own KOTOR nose nearest | In the nearest 3 | Turned triangles (heads) | Place gap (mm) | Shape gap (mm) | Shading (deg) |
|---|---|---|---|---|---|---|---|---|
| Ours | 0 | 1 | 21 | 37 | 44 (13) | 1.00 | 0.41 | 10.0 |
| MakeHuman's | 0 | 0 | 23 | 41 | 2 (1) | 0.94 | 0.39 | 9.6 |
| Both | 0 | 3 | 40 | 52 | 14 (4) | 0.78 | 0.42 | 8.1 |

The pictures of all 57 heads, the readings lined up on the nose, and the ends test from the neutral head with solved values are still to come.

## Step 7. Reach on the mouth

**These readings are weaker than the nose's.** The lips have no cleaned targets and no proven fault readings. The readings here are the lip readings of `head_sliders/src/lips.rs` (`sliders lips checks`, built in this worktree), read against KOTOR's own meshes, and a surface gap on the mouth zone.

**The target.** Three targets were tried, and only the third is fair.
- Each head's free fit (`fit_smooth`) is a poor mouth target. Read with the lip readings, its mouth is 8 mm narrower than KOTOR's and its corners sit 4.6 mm too shallow. The start shape holds that free fit on the mouth (they are 0.01 mm apart), and today's lip sliders move the preset about 3 mm away from it toward KOTOR.
- The wrap (our mesh laid on KOTOR's skin) also reads 5.5 mm too narrow, because our mesh's mouth corners stop short of KOTOR's when it is laid on KOTOR. Pulling our corner landmarks to KOTOR's corners as well, read by `sliders lips cols`, gave worse heads, up to 14 mm off. Our corner landmark is probably not where the lip readings end the mouth.
- So the mouth's target is each head's preset with its start shape (`MOUTH_TARGET=preset`). It reads closest to KOTOR on every lip reading. The question becomes whether each set reaches today's mouth from the shared base.

| Set | Gap to today's mouth (mm, median) | Worst head (mm) | Values at a limit per head (median) |
|---|---|---|---|
| Today's values on the shared base, not solved | 4.85 | — | — |
| Our 12 lip sliders | 2.10 | 5.02 | 6 of 12 |
| MakeHuman's 22 mouth sliders | 1.00 | 1.73 | 1 of 22 |
| Both, 34 sliders | 0.64 | 1.01 | 2 of 34 |
| MakeHuman's, range widened to 1.5 (free fit target) | — | — | 0 of 22 |

The lip readings against KOTOR, median over the heads (bias / gap for the proportions, in mm):

| Reading | Today with start shapes | Today's values on the shared base | Ours solved | MakeHuman's solved | Both solved |
|---|---|---|---|---|---|
| Front outline | 1.11 | 1.97 | 2.89 | 1.44 | 1.45 |
| Line between the lips, front | 0.52 | 0.56 | 1.96 | 0.51 | 0.54 |
| Middle profile | 0.30 | 0.72 | 1.06 | 0.51 | 0.46 |
| Profile 10 mm out | 0.41 | 0.95 | 1.38 | 0.70 | 0.52 |
| Width | -1.0 / 1.0 | +7.0 / 7.0 | -3.0 / 5.0 | -1.0 / 1.5 | -1.5 / 2.0 |
| Corner height | +0.26 / 0.75 | -2.83 / 2.83 | -1.77 / 2.67 | -0.05 / 0.86 | +0.62 / 0.89 |
| Corner depth | -0.50 / 0.70 | +1.57 / 2.58 | -2.22 / 2.69 | -1.37 / 1.62 | -1.30 / 1.35 |
| Lower lip height | -0.18 / 0.63 | -0.43 / 1.17 | -1.33 / 1.77 | -1.21 / 1.90 | -1.27 / 1.53 |

So from the shared base our lip sliders cannot reach today's mouths. They do worse on every outline than today's values with no solve at all, with half their values at a limit. MakeHuman's mouth sliders come close to today's presets on the outlines, and both together come closer. Neither reaches the presets' corners and lower lip height. Our lip set has no slider that moves the whole mouth, and the start shapes used to carry the mouth's place.

Faults. With both sets together, the lip measure cannot read 3 heads (mod_kenobi, mod_kyle_katarn and n_zezkaiellh), which may mean a broken mouth there; they must be looked at. Turned triangles in the mouth are a weak reading here: today's presets already turn 128 on 48 heads, mostly thin triangles inside the slit that `lips.rs` itself leaves out. Ours turn 8 on 1 head (mod_layne), MakeHuman's 2 on 2 heads, and both 9 on 7 heads.

## Step 8. What could carry the start shapes

`step8_carry.py` fits each head's start shape, lined up on the shared base, with two kinds of slider set. It measures only and builds nothing. On the 21 haired heads with a bald reference (decision 71), the skull and the back of the head come from that reference, so hair cannot pull the skull up. The movements are raw offsets with no smoothing.

- "MakeHuman" is its head shape (17), forehead (4), cheek (8), neck (10) and ear (22) sliders, each side its own value from 0 to 1, and its 16 macro shapes from -1 to 1. That is 131 values. A median of 6 sit at a limit per head.
- "FLAME 10", "FLAME 20" and "FLAME 40" are FLAME's first 10, 20 and 40 shapes, from -3 to 3, as a yardstick.

What is left, in mm: the median over the heads of each head's mean, with the worst head in brackets.

| Zone | The start shape itself | MakeHuman | FLAME 10 | FLAME 20 | FLAME 40 |
|---|---|---|---|---|---|
| Forehead | 3.97 (6.5) | 2.38 (3.6) | 3.08 (5.8) | 3.19 (6.1) | 2.33 (4.7) |
| Brows | 3.66 (6.7) | 2.81 (5.2) | 3.99 (7.9) | 3.90 (7.6) | 3.52 (6.7) |
| Around the eyes | 2.56 (4.9) | 2.09 (3.5) | 2.96 (5.8) | 3.10 (5.7) | 2.92 (5.3) |
| The eye's own area | 2.22 (4.8) | 1.61 (2.8) | 2.89 (5.4) | 3.26 (6.1) | 3.02 (5.5) |
| Nose | 1.84 (3.2) | 2.34 (4.0) | 2.16 (3.8) | 2.32 (4.0) | 2.05 (3.6) |
| Cheeks | 3.32 (6.0) | 2.34 (3.0) | 2.83 (4.7) | 2.12 (4.2) | 2.01 (3.4) |
| Mouth | 3.39 (6.2) | 2.90 (5.0) | 2.40 (3.8) | 1.98 (3.1) | 1.73 (2.8) |
| Chin | 3.88 (7.1) | 2.52 (4.4) | 2.51 (4.8) | 2.70 (4.7) | 2.24 (3.8) |
| Jaw | 4.48 (7.1) | 2.65 (4.4) | 2.90 (5.3) | 2.65 (4.8) | 2.09 (3.6) |
| Ears and sides | 9.99 (16.2) | 2.96 (4.1) | 5.59 (9.9) | 4.22 (8.2) | 3.47 (7.3) |
| Neck | 17.67 (27.6) | 10.34 (16.3) | 7.51 (11.8) | 5.80 (9.1) | 4.61 (8.4) |
| Skull and back | 9.66 (13.8) | 4.89 (7.1) | 5.58 (8.9) | 4.71 (8.4) | 3.34 (7.7) |

MakeHuman's whole-head sliders carry the ears and the sides best of all the sets, and they carry the skull about as well as FLAME's first 20 shapes. They carry the neck worst. FLAME's first 40 shapes carry the neck and the skull best. No set leaves less than 1.6 mm on any face zone, because the face zones belong to the feature sliders, which this step leaves out. The fit is over the whole head at once, so a set can make one zone worse to help a larger one, as every set does on the nose.

## Step 9. The report on the nose

The sheets put KOTOR's nose next to the three solved sets on all 57 heads, at three quarters and in profile, in six pages: `~/.claude/tools/likeness-fit-data/makehuman_test/nose_report_1.png` to `nose_report_6.png`. The order is the 18 heads with a fault in any set first, then the ten worst by the identity rank, then pmha02, pmha04, pmhc04 and Bastila, then the rest. `nose_report.json` holds the order and every head's readings. In the viewer, `?values=nose_nose.json`, `?values=nose_mh_nose.json` and `?values=nose_nose%2Bmh_nose.json` load each set as the heads' presets.

What the pictures show, after looking at all 57 heads:
- Our set, solved from the shared base, often crumples the wings and the nostril rims. It does so on pfha06 (9 turned triangles), comm_b_m (13 turned and a trough), mod_hp_pfha01 (a lumpy nose at rank 20), pfha02, pfhb04, pfha05 and p_joleeh. A median of 5 of its 25 values sit at a limit, so the solve pushes it past what its shapes can do from the shared base.
- MakeHuman's set gives a smooth, whole nose on every head, with the nostrils open. It turns 2 triangles on 1 head (mod_hp_pfha01). Its noses are less sharp than KOTOR's on some heads, for example pmha06's wings and old_a_m's tip.
- Both together give smooth noses too, and the closest numbers. They crease a nostril rim on a few heads: pmba01 (6 turned), old_b_m (3), n_dorakh (3) and comm_b_m (2). Their trough reads over 0.15 on comm_w_m, n_terenaadareh and n_zezkaiellh.

### Which of our nose sliders add the most to MakeHuman's

David asked whether "MakeHuman's with ours" meant all 46 sliders. It did in the test, so our sliders were then added to MakeHuman's 21 one at a time, each round taking the one that lowers the median gap to the nose's targets most (`solve.py` with `KEEP`).

| Sliders | Gap to the targets (mm, median) |
|---|---|
| MakeHuman's 21 alone | 1.83 |
| plus Upper wing width | 1.76 |
| plus Nose depth | 1.71 |
| plus Wing crease depth | 1.63 |
| plus Wing height | 1.57 |
| plus Upper side width | 1.53 |
| plus Side width | 1.48 |
| plus Wing base height | 1.46 |
| plus Wing projection | 1.42 |
| All 46 | 1.20 |
| Today's presets with start shapes (yardstick) | 1.48 |

No single slider of ours stands out. Each buys 0.02 to 0.08 mm. Six of the first eight are wing sliders, so the wings are where MakeHuman's nose falls short. Upper wing width and Side width each have a known fault at one end.

### Where MakeHuman's nose falls short

David did not want our sliders picked by brute force: "i'd love a better solution of pin-pointing where we're lacking and how we could \"slidify\" that lack". So the leftover after MakeHuman's solve was read as version 4, section 9.4, step 5 says (`leftover.py`). The leftover is the nose's target minus the head built with MakeHuman's solved values, on the nose's mask.

- On a typical head the leftover is 1.90 mm. Of that, 0.95 mm is the same on every head, mostly on the cheek beside the wings and inside the nostrils. That part is a fixed base movement, not a slider.
- The part that varies from head to head is 1.64 mm. Its first three patterns hold 26%, 14% and 11% of it. The next ones hold 6% or less each.
- Pattern 1 moves the side walls of the bridge and the wings outward against the underside and the columella. The KOTOR heads at its one end are pmba01, pmhc04, n_dorakh and n_hussef, which have broad noses with wide, flat sides. At its other end are comm_a_f, pfha05, mod_exile_canon and old_a_f, which have narrow noses.
- Pattern 2 moves the bridge's sides against the root and the skin beside the nose. Its ends are pfha06, old_w_m, n_dorakh and old_b_m against n_admoffh, p_baodurh, mod_narve_canderous and p_carthh.
- Pattern 3 moves the nostril sills and the skin under the nose against the groove round the wings. Two of the heads at its one end are mods with finer meshes (mod_hp_pfhb02 and mod_tcs_bastila), so part of it may be the reference's own detail, not a missing slider.
- The largest misses of all sit inside the nostrils, where the brief warns that MakeHuman's targets were shaped on a surface that differs from ours.

Pictures: `~/.claude/tools/likeness-fit-data/makehuman_test/leftover_mh_nose.png` (the maps and the patterns, red outward and blue inward) and `leftover_mh_nose_ends.png` (KOTOR's noses at both ends of each pattern). A pattern only shows where something is missing. What a new slider moves is named by David (decision 83).

### New nose sliders made from what MakeHuman's nose leaves over

David then said decision 83 might not apply here, and asked the model to work out the missing sliders itself and show them in the viewer. `nose_add.py` makes them from the leftover of MakeHuman's solve.
- The leftover's mean over the heads becomes a fixed base movement, "Nose base". It flattens the front of the tip a little and fills the groove beside the wings.
- Its first four patterns over the heads become sliders. Each is made mirror-symmetric through MakeHuman's own mirror pairs and smoothed by 8 rounds of Taubin's method. Each is zero within 3 mm of the nostrils' insides and fades in over the next 14 mm. Each is zero within 18 mm of an eyeball's centre and above 4 mm over the eye line, and fades in over 6 mm. One unit moves its largest point by 1 mm in the nose's head frame. All are added after the build's smoothing.
- They were named from their pictures (`~/.claude/tools/likeness-fit-data/makehuman_test/nose_add_sliders.png`, red outward and blue inward). Lower nose fullness swells the tip and the lower sides. Wing top width pushes the tops of the wings out against the sides of the bridge. Cheek beside the bridge sinks the cheek beside the upper bridge against the skin under the nose. Wing groove fill fills the groove beside the wings against the tip. The names were written into the slider file afterwards, so a new run of `nose_add.py` gives "Nose pattern 1" to "Nose pattern 4" again.

Three faults were found and fixed on the way. The first version turned 247 triangles on 12 heads at the nostrils' sills, and setting Nose pattern 2 to zero removed them (version 4's test 11). A fade at the nostrils and more smoothing brought that to 13. Its ends then creased by up to 169 degrees with a left-to-right difference of 3.7 mm, because the patterns peaked around the eyes' inner corners, where the leftover belongs to the eye construction. The fade at the eyes fixed that. The last flips sat at the outer end of each nostril sill, and the wider nostril fade brought them to 18 on 6 heads.

Readings on all 57 heads, in place, against the shared base at rest with the new base applied:

| Set | Gap to the targets (mm) | Own KOTOR nose nearest | In the nearest 3 | Turned triangles (heads) | Root kinks over 0.38 | Trough over 0.15 | Place gap (mm) | Shading (deg) |
|---|---|---|---|---|---|---|---|---|
| MakeHuman's 21 | 1.83 | 23 | 41 | 2 (1) | 0 | 0 | 0.94 | 9.6 |
| MakeHuman's 21, the base and 4 new | 1.43 | 34 | 51 | 18 (6) | 4 | 6 | 0.93 | 8.5 |
| Ours and MakeHuman's, 46 | 1.20 | 40 | 52 | 14 (4) | 0 | 3 | 0.78 | 8.1 |

The ends of the new sliders, from the neutral head: no end turns a triangle, and every movement stays on the nose. The left-to-right difference is 0.3 to 0.8 mm. Only Cheek beside the bridge at its high end creases past 45 degrees (72). The faults on the solved heads come from several new sliders stacked at 1.5 to 2.8 units each, on the broad noses of n_dorakh, pmba01, old_b_m and comm_b_m.

In the viewer: `http://127.0.0.1:8782/viewer2/index.html?head=n_dorakh&hair=none&starts=base&mh=nose&nadd=1&tab=nose_add&values=nose_mh_nose%2Badd.json`. The tab "New nose sliders" holds the four new sliders, and "Nose base" is applied without a slider.

### David's play of the new nose sliders (2026-11-25)

David's words:
- "lower nose fullness touches the top of the nose wayy too much"
- "same for wing top width, they seem to affect more the top of the nose than the wings..."
- "Cheek beside the bridge touch the nostrils aswell"
- "wing groove fill touches everything in the nose aswell..."
- "It looks like they're ALL tied to many other sliders"

The cause is how they were made. A principal mode over the heads spreads over the whole nose by construction, because it is the best single pattern for the whole mask. Version 4 (section 9.4, step 5) already says a mode is kept only when it is compact and moves one patch, and section 9.3 says a support follows the part (decision 81). These four broke both rules. The fades at the nostrils and the eyes only cut the edges.

**The fix for the next conversation.** Make each new slider local to one part before it is fitted. Cut the nose into its parts (the bridge's top, the bridge's sides, the tip, the wings, the groove beside the wings and the cheek beside the bridge), with supports measured along the skin and faded by at least 2.5 times the largest movement. Then fit each slider's field only inside its own support, from the leftover there, as `nose_rebuild/design_local.py` fits the validated nose's handles. Check every slider's reach (how far it moves skin from its own part) before David plays, and check that no slider moves a part it is not named for.

### Local nose sliders, one per part (2026-11-25)

David allowed one more round. `nose_add.py` with `MODE=parts` cuts the nose into six parts: the top of the bridge, the sides of the bridge, the tip, the wings, the groove beside the wings and the cheek beside the bridge. Each part is a box in the nose's head frame with soft edges 6 mm wide, mirrored to both sides (the boxes are listed in `PARTS`). Each slider is the first pattern of the leftover inside its own box, cut to the box, then made symmetric, smoothed and kept off the nostrils and the eyes as before. The fixed base stays as it was. The boxes are straight-line regions, not supports measured along the skin, which is a simplification of decision 81.

Locality: five of the six sliders put 3% to 7% of their movement outside their own part. Groove beside the wings puts 27% outside. The picture is `~/.claude/tools/likeness-fit-data/makehuman_test/nose_parts_sliders.png`. Bridge sides reaches a little onto the cheek beside the bridge, where Cheek beside the bridge also works.

The ends, from the neutral head: no end turns a triangle. Four ends crease past 45 degrees: Bridge top at its low end (49), Groove beside the wings at its low end (63), and Cheek beside the bridge at its low end (64) and its high end (83). The left-to-right difference is 0.1 to 1.0 mm.

Readings on all 57 heads, in place:

| Set | Gap to the targets (mm) | Own KOTOR nose nearest | In the nearest 3 | Turned triangles (heads) | Root kinks over 0.38 | Trough over 0.15 | Place gap (mm) | Shading (deg) |
|---|---|---|---|---|---|---|---|---|
| MakeHuman's 21 | 1.83 | 23 | 41 | 2 (1) | 0 | 0 | 0.94 | 9.6 |
| MakeHuman's 21, the base and 6 local sliders | 1.54 | 37 | 53 | 0 (0) | 0 | 8 | 0.82 | 8.2 |
| Ours and MakeHuman's, 46 | 1.20 | 40 | 52 | 14 (4) | 0 | 3 | 0.78 | 8.1 |

Open: the trough at the root on 8 heads, the four ends over 45 degrees, and the overlap of Bridge sides with the cheek. In the viewer: `http://127.0.0.1:8782/viewer2/index.html?head=n_dorakh&hair=none&starts=base&mh=nose&nadd=1&tab=nose_add&values=nose_mh_nose%2Badd.json` (the files `sliders_nose_add.json` and `nose_mh_nose+add.json` now hold this set; the earlier pattern set is not kept).

David played with the six local sliders and confirmed on 2026-11-25: "ok so the 6 local sliders work i can confirm that."

### Where to go next on the nose: the triage

David asked whether more of KOTOR's noses would come nearest by a new slider or by tweaking existing ones. `triage.py` reads the leftover of the current set (MakeHuman's 21, the base and the 6 local sliders) three ways. The leftover is 1.61 mm RMS, and 0.60 mm of it is shared by every head.
- **Widen.** Three of the new sliders sit at a limit on 22 or 23 heads each: Groove beside the wings, Wing shape and Tip shape. Their ranges came from the pattern's scores before the pattern was smoothed and cut to its part, so the smoothed slider needs larger values than its range allows. That is a fault in how the ranges were set, and the fix is to set them from the solve without limits plus a margin, as version 4, section 9.5 says. MakeHuman's Width1 sits at a limit on 16 heads, and 30% of those heads' leftover points along its own movement, so it is the one MakeHuman slider worth widening.
- **Tweak.** Correcting the shapes of the existing sliders inside their own supports would remove 27% of the leftover in all, but spread thinly. The largest are MakeHuman's Depth (4.4%), Nostrils angle (3.0%) and Height (2.0%).
- **Add.** After the tweaks, the largest and most coherent leftover is on the cheek beside the bridge: 1.75 mm, with 47% in its first pattern. The wings come next with 1.10 mm, but no strong pattern (24%). The skin outside every part holds 1.17 mm with no strong pattern (19%).

So the order is: set the new sliders' ranges properly, then a second slider on the cheek beside the bridge, then the tweaks of Depth and Nostrils angle. The cheek beside the bridge touches the top of the face's work around the eyes, so its leftover may partly belong to the eyes' construction. That should be checked before a slider is added there.

### Steps 1 and 2 of the triage (2026-11-25)

David asked for the ranges to be set properly (step 1) and for a second slider on the cheek beside the bridge (step 2).

**Step 1, the ranges.** `ranges.sh` solves with no limits on the six new sliders and sets each range from the values the 57 heads use, plus 15% on each side. Three ranges were far too narrow: Wing shape went from -1.4 to 1.7 to KOTOR's -3.9 to 3.9, Tip shape from -2.7 to 2.8 to -4.9 to 4.0, and Groove beside the wings from -1.7 to 1.8 to -5.0 to 2.9. MakeHuman's Width1 was given a range of -1.5 to 1.5 (`WIDE` in `solve.py`).

The larger values exposed faults in the sliders' shapes. Four builds were tried:
- 6 mm part edges with the old fades: 40 heads nearest, 24 turned triangles on 10 heads, trough over its mark on 4 heads.
- 12 mm part edges: less local (Groove beside the wings put 48% of its movement outside its part) and no better at the ends. Dropped.
- A narrow nostril fade (2 + 6 mm) and a wider fade at the eyes and the root (14 mm): Bridge top and Cheek beside the bridge passed their ends, but Wing shape turned 22 and 27 triangles at its ends. Dropped.
- The skin inside the nostrils following the rim (30 rounds): 186 turned triangles on 24 heads. Dropped.

The kept build has 6 mm part edges, the 3 + 14 mm nostril fade and the 14 mm fade at the eyes and the root (`MODE=parts SMOOTH=8 PART_FADE=6 HOLE_NEAR=3 HOLE_FADE=14 NOSTRIL=0 EYE_FADE=14`, then `ranges.sh` with `WIDE="mh_nose:Width1=1.5"`). Its readings on all 57 heads: 37 own KOTOR noses nearest, 52 in the nearest 3, 29 turned triangles on 10 heads, no root kinks over the mark, the trough over its mark on 2 heads, a place gap of 0.80 mm and a gap to the targets of 1.57 mm. Its ends: Wing shape breaks at both ends (155 to 179 degrees, 8 and 15 turned triangles) and Groove beside the wings at its low end (140 degrees, 8 turned). Bridge top's and Tip shape's low ends crease by 58 and 65 degrees with no turned triangle. Bridge sides and Cheek beside the bridge pass. The creases of Wing shape and Groove beside the wings sit 8 to 14 mm from the nostrils, in the groove where the wing meets the cheek, so the wing moves against a cheek that stays. Their shapes must be fixed, and their ranges must not be cut (version 4, section 9.5).

**Step 2, the cheek beside the bridge.** Before adding a slider, the leftover there was split by distance from the eyeballs' centres. 71% of it lies within 20 mm of an eyeball's centre, at the skin round the inner corner of the eye, where the eye construction and the top of the face's work own the shape. So no nose slider was added. That leftover goes to the eyes' work.

## What we learned, and how confident we are

This section answers David's question of 2026-11-25: will the new approach work? The approach starts every head from the shared base. It takes MakeHuman's sliders as the first slider shapes. It then finds what they miss on KOTOR's heads and turns that into local sliders, one per part.

**What the test established.**
1. Without the start shapes, today's sliders do not reach KOTOR's heads. Our nose keeps its shape but loses its place, and our 12 lip sliders cannot reach today's mouths (2.10 mm against MakeHuman's 1.00 mm). Decision 82 was right to call the start shapes a miss.
2. MakeHuman's shapes behave well on our base. Its nose solves cleanly from the shared base on all 57 heads (2 turned triangles on 1 head, against 44 on 13 for ours). David found 18 of its 21 nose sliders and 20 of its 22 mouth sliders fine to use.
3. MakeHuman alone is not enough for likeness. Its nose finds its own KOTOR nose nearest on 23 heads, against 46 with today's presets and their start shapes.
4. What MakeHuman misses can be found and turned into sliders by measurement, without anyone drawing them, if each slider is cut to one part of the feature first. Patterns over the whole nose failed: David found every one moving the whole nose. Six local sliders, one per part, worked. David confirmed them, and they took the nose from 23 to 37 heads nearest.
5. The rules of version 4 held every time. The fade must be at least 2.5 times the largest movement, holes stay out of supports, ranges come from the heads' own values, and a fault at an end is fixed in the shape, not the range. Each fault met here broke one of them.
6. `triage.py` says, after any solve, whether the next step is to widen a range, to correct a slider's shape or to add a slider, and where. It also showed that the largest remaining miss beside the nose belongs to the eyes.

**Confidence, feature by feature.**
- **The nose: high, and finished on 2026-11-26** (see "The nose finished"). The approach reached 37 to 40 heads nearest from the shared base, against 46 with the start shapes, which a player never gets. What is open is known and local: Wing shape and Groove beside the wings fold the groove beside the wing at KOTOR's full range, so their shapes must carry the groove along. The trough at the root still passes its mark on 2 heads. Nobody has yet judged likeness on the pictures, and David said so himself.
- **The mouth: medium.** MakeHuman's mouth reaches today's mouths far better than ours, and David found it usable. But the lips have no cleaned targets. The left corner creases at seven of MakeHuman's ends for a reason not yet found. Three heads cannot be read by the lip measure with both sets. The local-slider step has not been tried on the mouth.
- **Everything outside the features: low to medium.** What the start shapes carry outside the feature zones (8 to 18 mm on the skull, the ears and the neck of a typical head) is not carried by anything yet. MakeHuman's whole-head sliders carry about half of it on the ears and the skull and less on the neck. FLAME's first 40 shapes do better. Nothing was built, so this is the largest open part of decision 82.
- **The method as a whole: medium to high.** The nose went from a test to sliders David confirmed in one conversation, with each fault traced to a written rule. It has been proven on one feature only, and the nose was already the best understood feature.

**What would lower this confidence.** The open wing and groove shapes cannot be fixed without breaking locality. Likeness on the pictures does not follow the readings. The mouth's left corner turns out to be a fault of the base mesh that no slider can fix. The head outside the features cannot be carried without global sliders that tie the face to the skull, which made pointed skulls once before.

## Viewer 2's default since 2026-11-26

David asked for the new sliders to become the default and for the viewer's tabs to be cleaned up. In viewer 2 on port 8765 (`hq/viewer2/sliders.js`, copied to `crates/character_customisation/tools/viewer2/sliders.js`):
- Every head is built on the shared base (decision 82). `?starts=own` brings back the old start shapes, on which the presets of the jaw, the brow, the cheeks, the eyes and the lips were solved.
- The Nose tab holds the set of decision 85: MakeHuman's 21 nose sliders (group "MakeHuman"), the fixed base, and the six local sliders (group "Local"), with the ranges set from the heads in step 1 of the triage. It is `web/nose/sliders_mhlocal.json`, and each head's preset comes from `web/nose/values_mhlocal.json`. Our old 25 nose sliders are no longer in the viewer; their files stay on disk.
- No MakeHuman test tab is shown. The old file is kept as `hq/viewer2/sliders.js.bak-before-mhlocal`.
- Viewer 2's builds of pmhc04, n_dorakh and Bastila match the test's builds exactly.

The test's own stack on port 8782 was stopped. To play with MakeHuman's mouth again, start it with `python3 -m http.server 8782 --bind 127.0.0.1 -d ~/.claude/tools/likeness-fit/hq/parallel/mhtest/served`.

The nose's targets and KOTOR meshes were copied to `~/.claude/tools/likeness-fit-data/makehuman_test/inputs/` (`rebuild3/targets` and `kotor_raw`), and the scripts of `makehuman_test/` read them there. The shared `nose_owed_checks/` scripts still read the temporary folders, so they must be pointed at the copy before the machine restarts.

## The nose finished (2026-11-26)

David asked for the nose to be finished in this conversation, so that the next one can port the other features. `fix_ends.py` repairs a slider's shape at its ends, as the jaw's `FIELD_FIX` does. At each end it finds the creases over 40 degrees and the turned triangles, and averages the slider's movement with its neighbours over two rings round them, only where the slider already moves. The six local sliders are added after the build's smoothing, so this check is exact; it reproduced the viewer's readings (179 and 155 degrees for Wing shape). The chain was: repair, set the ranges from the heads again (`ranges.sh`), repair again, solve and read. Then each slider was rescaled so that one unit moves its largest point by 1 mm.

The final nose, on all 57 heads from the shared base: 40 own KOTOR noses nearest, 53 in the nearest 3, 4 turned triangles on 1 head, no root kinks over the mark, the trough over its mark on 2 heads (Bastila 0.16 and pfha02 0.17), a place gap of 0.77 mm and a gap to the targets of 1.54 mm. Every end of the six local sliders creases by 39 degrees or less and turns no triangle. With the old start shapes, which a player never gets, 46 noses were nearest. Ranges in mm: Bridge top -4.0 to 3.2, Bridge sides -3.9 to 4.9, Tip shape -5.3 to 4.1, Wing shape -2.9 to 3.0, Groove beside the wings -2.2 to 1.8, Cheek beside the bridge -4.7 to 4.0. MakeHuman's Width1 runs from -1.5 to 1.5, the others from -1 to 1.

The one fault left is on n_terenaadareh. Several narrowing sliders stack there (MakeHuman's Width, Width1 and Width2, and Bridge top at -2.7), and they pinch the middle of the bridge into a thin ridge with 4 to 5 turned triangles. Setting any one of Bridge top, Width or Width2 to 0 removes it. It is a fault of a combination, so its fix is a guard in the solve that keeps a head's values away from settings that fold (version 4, section 11.2). The picture is `~/.claude/tools/likeness-fit-data/makehuman_test/nose_final_1.png`.

Viewer 2 on port 8765 shows this set by default (`web/nose/sliders_mhlocal.json` and `values_mhlocal.json`, copies in `likeness-fit-data/makehuman_test/`), and its builds match the test's to 0.0002 mm.

## The top of the face (2026-11-26)

The brief is `../head-briefs/brief-mh-top-face-2026-11-26.md`. This was round 1, run at night while David slept. The top of the face is the eyes (the opening and the skin round it), the brows, the glabella and the forehead up to each head's hairline. The nose was not touched.

### Where things are

- The worktree is `.claude/worktrees/mh-top`, on the branch `mh-top-face`. The scripts are `top_*.py`, `top_*.sh` and `top_shoot.mjs` in `makehuman_test/`. `mhbuild.mjs` gained `FULL=1`, which also writes the viewer's own mesh: the 4,750 positions, every new vertex of the eyes', the jaw's and the brow's finer triangles, and the triangles the viewer draws.
- The test stack is `~/.claude/tools/likeness-fit/hq/parallel/toptest/served`, on port 8786. Its page scripts are a copy of today's viewer 2 in `hq/toptest-src/viewer2/`, with the changes in `top_viewer2_sliders.patch`. Its own files are in `hq/parallel/toptest/data/web/toptest/`. David's viewer on port 8765 is unchanged.
- The page takes four options. `?mh=forehead,eyes` shows MakeHuman's forehead and eye tabs. `?topset=<name>` loads the brow's sliders, page and finer triangles from `toptest/`. `?values=<file>` replaces each head's preset values of the sliders the file names. `?tab=<feature>` opens that tab.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/`: the pictures, the set's files and values in `values/`, the targets as `targets_l.npz`, and `digest.md`. The working files are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/efb694b5-68f2-45b5-b993-c242aaf64bc6/scratchpad/top/`.

### The targets, the eyes and the frame

- The targets are the old chain's link 7 targets, `top_face_v4_inputs/link9/targets_l`, on our 4,553 merged vertices and the 3,722 new vertices of the brow's finer triangles. They are the same split as viewer 2's `brow/split_top23h.json`. n_admoffh has no target, so 56 heads are read.
- A head counts only below its own hairline, with 3 mm to spare. A head with no hairline file takes the median hairline.
- The feature's vertices are the skin the old fit moved freely, without the nose's zone. Two more parts are left out, and each was found on the way:
  - The socket's lining. Our mesh lines the socket behind each eyeball, and that skin was 1,381 of the first 3,735 vertices. Nobody sees it, and the old chain left it out of its scores too.
  - The opening's ring, the skin within 5 mm of the opening's edge. The leftover there is mostly the ring itself, placed a little off, and sliders fitted to it folded the skin round the corners. That skin belongs to the eye's construction and to link 8's own readings.
  That leaves 1,772 vertices.
- **The eyes.** On the shared base the eyeballs sat 3.1 mm from KOTOR's centres at the median. `top_eyes.py` solves Eye depth, Eye height, Eye spacing and Eyeball size again for every head, by Gauss-Newton on slopes read from the kit. The eyeballs now sit 0.94 mm from KOTOR's centres at the median, and their radius is within 0.06 mm. The rest is KOTOR's own difference between the left and the right eye (0.65 mm at the median) and where each head sits sideways, which symmetric sliders cannot follow. The ten curve handles keep top23h's values. They are millimetres on the eyeball, so with the eyeball in place they give link 8's opening. Some heads need values outside today's ranges: Eye spacing on 15 heads, Eye depth and Eye height on 6, Eyeball size on 2.
- **No line-up.** The targets and the builds share the world frame, and the eyeballs now sit at KOTOR's own centres. Lining the skin up would pull it off its eyes. A shift of each whole head explains only 0.06 mm of the leftover.

### MakeHuman's sliders on the top of the face

- The forehead and brows tab (7 sliders) is used as it is. "Forehead: temple" sat at a limit on 38 heads, and "Bags" on 21, so both are solved up to 1.5, as the nose did with Width1.
- MakeHuman's eye tab has 34 sliders, 17 for each eye. Each left and right pair is solved as one value, because both eyes are the same by default.
- **Ten of the 17 eye sliders were left out:** Size, Height 1 to 3, Corner 1 and 2, Push 1 and 2, Position up and down, and Position in and out. They reshape the opening itself. Our opening is link 8's curve on KOTOR's openings, and the eye position sliders place the eyeball. At their ends these ten crease the eye's corners on our construction by 90 to 144 degrees. Leaving them out costs nothing: the gap goes from 2.33 to 2.34 mm, and the turned triangles fall from 410 to 9. The seven kept are Bags, Bags height, Bags in and out, Eye fold up and down, Eye fold angle, Eye fold concave and convex, and Epicanthus. `toptest/sliders_mh_eyes_skin.json` holds a tab with only those 14 sliders, but the stack still loads the full tab of 34. The other 20 sit at 0.
- **A solve guard on one slider.** "Eye fold (concave / convex)" at -1 draws a deliberate fold over the lid. That is MakeHuman's double eyelid. The solve put it on heads whose KOTOR lids have no such fold, such as n_terenaadareh. The solve now keeps that value at -0.3 or above (`GUARD`). Players keep the full range.

### Results

The figure is the median over the 56 heads of each head's mean distance from its target, in mm, below its hairline. "Nearest" counts the heads whose build lies nearest to their own KOTOR head's target among the 56, once a plain shift is taken out. "Turned" counts the triangles that face the other way from the same head with the set at rest. It is read on the viewer's own mesh, off the opening's edge and its four rings, without slivers.

| Build | Whole | Forehead | Brows | Around the eyes | Nearest | Turned (heads) |
|---|---|---|---|---|---|---|
| top23h with the old start shapes | 0.48 | 0.27 | 0.38 | 0.53 | 56 | |
| top23h's values on the shared base (today's viewer 2) | 3.67 | 3.43 | 3.75 | 3.73 | 16 | |
| The same, with the eyeballs placed again | 2.62 | 3.44 | 3.26 | 2.06 | 26 | |
| MakeHuman's forehead and 7 eye sliders, solved | 2.60 | 2.34 | 2.98 | 2.42 | 20 | 69 (10) |
| top23h's 23 sliders, solved on the shared base | 2.01 | 2.31 | 2.41 | 1.73 | 45 | 446 (29) |
| Both | 1.50 | 1.32 | 1.37 | 1.58 | 55 | 522 (39) |
| MakeHuman, a shared base and 13 local sliders (`tli`), free | 1.40 | 1.04 | 1.23 | 1.49 | 55 | 356 (37) |
| The same with the solve guard (round 1's set) | 1.76 | 1.65 | 1.67 | 1.75 | 42 | 1 (1) |

How far our skin lies from KOTOR's raw skin by height above the eyes' line, below each hairline (`top_reach.py`, the old chain's `reach.py`), median over the heads, mm:

| Height (mm) | Old start shapes | Today's viewer 2 | MakeHuman | Local, free | Guarded | Heads |
|---|---|---|---|---|---|---|
| 0 to 20 | 0.66 | 2.41 | 2.30 | 1.05 | 1.34 | 48 |
| 20 to 40 | 0.46 | 1.80 | 1.36 | 0.63 | 0.81 | 48 |
| 40 to 50 | 0.45 | 1.56 | 1.49 | 0.66 | 1.05 | 47 |
| 50 to 60 | 0.55 | 1.39 | 1.28 | 0.89 | 1.25 | 45 |
| 60 to 70 | 0.67 | 1.60 | 1.13 | 1.10 | 2.03 | 32 |
| 70 to 78 | 0.56 | 1.60 | 1.17 | 0.94 | 1.06 | 17 |

The old zone readings, run as `top_v4` has them (`top_zones.sh`):

| Build | V over KOTOR's by 2 mm or more | pmha02's V (KOTOR 1.8) | Crease at the top of the nose, 10 degrees sharper than with the old start shapes | Folds under the brow |
|---|---|---|---|---|
| Old start shapes | 8 | 1.1 | | 0 |
| Today's viewer 2 | 17 | 0.4 | 0 | 0 |
| MakeHuman | 10 | 4.4 | 10 | 0 |
| top23h's sliders, solved | 6 | 1.6 | 11 | 0 |
| Both | 2 | 0.8 | 17 | 2 |
| Local, free | 13 | 4.2 | 22 | 2 |
| Guarded | 15 | 4.2 | 18 | 1 |

What the tables say:
- The old start shapes carried most of the top of the face. Without them, today's values sit 3.67 mm from the targets.
- Putting each eyeball back at KOTOR's centre is worth a full millimetre on its own.
- Neither MakeHuman nor top23h's sliders reach the targets alone. Together they come to 1.50 mm, with 38 sliders.
- MakeHuman with a shared base and 13 local sliders comes to 1.40 mm with 35 sliders. Every head but one finds its own KOTOR head nearest.
- Solved freely, every set turns triangles round the eye, top23h's own sliders included. The guard below removes them at a price: 1.76 mm, and 42 heads nearest.
- The crease where the nose meets the brow is sharper than today's viewer 2 on 28 heads with the guarded set.

### The local sliders

`top_add.py` makes them as `jaw_add.py` made the jaw's, with these changes, each found on the way:
- **Parts.** The eight parts are named on the mean target by height and distance from the middle: upper lid, lower lid, inner corner and the cheek beside the bridge, outer corner, brow ridge, glabella, temple and forehead. The picture is `parts.png`. The fit's own zones put the brow right over the opening, so the parts go by height instead.
- **Distances along the skin** never cross the opening: the hidden triangles that close it are left out.
- **Held skin.** Each slider holds the nose, the cheeks below the feature, the mouth and the ears still, and the opening's edge. The socket's lining stays at zero.
- **The fade rule, measured where it applies.** Version 4 asks for a fade of at least 2.5 times the movement. Taken as the slider's largest movement anywhere, it made the lids' fade wider than the lids, so the slider vanished on its own part and the heads asked for ever larger values, up to 22 mm. The fade is now 2.5 times the movement the slider makes within 8 mm of the held skin. It is never less than 10 mm from the still skin, or 8 mm from the opening's edge.
- **The end repair** runs until the ends pass, up to 300 rounds. Each slider is then scaled again so that one unit moves its largest point by 1 mm, as the nose's were. Without that, the repair had flattened the inner corner's slider to 18% of its unit.
- **Shapes per part.** The set `tli` has one shape for each lid and for the outer corner, and two for each other part: 13 sliders. They still carry part names, such as "Glabella, shape 2", because nobody has named what they do yet.

Ranges in mm: upper lid -5.6 to 5.8, lower lid -3.8 to 1.7, inner corner -2.9 to 2.2 and -1.9 to 3.0, outer corner -3.9 to 2.6, brow ridge -5.3 to 3.6 and -4.1 to 4.5, glabella -6.6 to 4.9 and -6.4 to 5.7, temple -7.1 to 6.0 and -6.9 to 5.6, forehead -6.3 to 6.0 and -4.5 to 4.8.

**The solve guard (version 4, section 11.2), `top_guard.py`.** The set was solved at four strengths of the jaw's roughness penalty (`BEND` 0, 100, 300 and 1,000). Each head takes the weakest strength at which its build turns no triangle and no crease rises by more than 60 degrees. 14 heads keep their free values, 10 take 100, 15 take 300 and 17 take 1,000. Two heads still fail at the strongest. A single strength for every head did worse: at 100 the gap was 1.53 mm with 117 turned triangles on 28 heads, and at 1,000 it was 2.06 mm.

### Faults and pictures

The pictures are in the lasting folder:
- `sheet_1.jpg` and `sheet_2.jpg`: KOTOR and round 1's set on pmha01, pmha02, pmha04, pmha05, pmha06, Bastila, Jolee and pfhc02, at three quarters, from the front and in profile, in clay, with the lid pieces hidden.
- `glabella_sheet.jpg` and `glabella_sheet_2.jpg`: close-ups of the glabella and the V on the same heads, in clay and in light.
- `ends_pmha02.jpg` and `ends_pfha05.jpg`: each local slider at rest and at both ends.
- `parts.png`: the parts.

What they show:
- The brows stand forward and the dark band under them is deeper than today's. KOTOR's low-poly brows also cast that band, and a notch between the brows, on pmha01 and Jolee. On Bastila, whose KOTOR head is smooth there, it is too strong.
- A trough under each eye, 5 to 15 mm below the lid, reads as bags. It is there with the shared base movement alone, and smoothing the base or fading it 16 mm from the opening does not remove it. KOTOR's cheek stands forward and its lower lid is a thick ledge, while our held ring keeps the lid on the eyeball, so the skin between sinks. The old chain found the same: our lids stand off the eyeball by 0.3 mm where KOTOR's stand off by 1.5 mm. Its conclusion was that the ledge must come from the eye's construction.
- The crease where the nose meets the brow sits 3 to 7 mm above the eyes' line, where the validated nose's zone ends. The targets were fitted with the top 20 mm of the nose following the brow, which David chose on 2026-11-25. Round 1 did not touch the nose, so the targets ask the glabella for a movement the held nose cannot follow.
- Some ends fault. Both glabella sliders dent or knot the skin between the brows at their ends. The brow ridge at -5.3, the lower lid at -3.8 and the inner corner at -2.9 crumple. The upper lid at 5.8 tears at the inner corner. The end repair could not take away the last creases of the upper lid, the outer corner and the temple (73 to 79 degrees), likely where their fades meet the held skin at the opening.

In the viewer: `http://127.0.0.1:8786/viewer2/index.html?head=pmha02&hair=none&mh=forehead,eyes&topset=tli&values=values_tli_guard.json&tab=brow`. The brow's tab holds the shared base and the 13 local sliders. MakeHuman's forehead and eye tabs have their own tabs, and the eye tab still lists the 20 sliders that were left out, at 0. Add `&eyes=shape` to hide the lid pieces.

### What is open on the top of the face

1. **The lids' thickness.** The trough under the eyes needs a lower lid that stands off the eyeball, as KOTOR's does. That is the eye construction's lift (`Sizes::lift`, native only today) or a ledge in the construction. Local sliders cannot carry it while the opening's ring is held.
2. **The nose's top.** David chose on 2026-11-25 that the top 20 mm of the nose follows the brow, and the targets carry that. Decision 85's nose does not follow. Either the nose's top follows the top of the face, which is David's call, or the targets near the nose are made again around the validated nose.
3. **The ends** listed above: the glabella's two shapes, the brow ridge, the lower lid, the inner corner and the upper lid.
4. **The guard's cost.** The guard gives up 0.36 mm and 13 heads nearest. Fixing the shapes, so that fewer heads need it, is the better route.
5. **The eye position sliders' ranges** need widening for the shared base. The ten opening handles were not solved again, because they are relative to the eyeball. Link 8's opening reading was not run on the new builds.
6. **Names** for the 13 local sliders, and David's play of them.
7. Nobody has judged likeness on the pictures yet.

### Round 2 (2026-11-26)

Round 2 ran at night from the brief's section "Round 2, written by the HQ after round 1". Its set is `tl2`. It is the step `tl2j` under a final name, and the steps `tl2a` to `tl2k` are in the scratchpad. The HQ had seen bags under every eye, and wrinkles and lumps on the brows, the glabella and the forehead, in round 1's pictures. Round 2 set out to remove them.

#### Where things are

- The scripts are in `makehuman_test/`. These are new:
  - `top_rough.py` is the roughness reading.
  - `top_bags.py` is the bag reading.
  - `top_standoff.py` reads the lids' stand-off.
  - `top_opening.py` reads the opening seen from the front.
  - `top_lift.py` fits each head's lift.
  - `top_guard.sh` runs the solve guard.
- `top_lib.py` and `top_add.py` gained these options: `CHEEK`, `NOSE_TARGET`, `SMOOTH_MM`, `FAIR_MM`, `LIFT` and `CHEEK_STILL`. `top_run.sh` gained `LIFTS`. Every option is off by default, so round 1's runs still give round 1's set.
- The test stack on port 8786 has three changes, and David's viewer on port 8765 is unchanged:
  - It now serves its own `head_sliders` module, built from this worktree, in `served/wasm/curve/head_sliders`. Every other module is still a link to the shared folder.
  - Its eyes folder holds its own copy of `sliders_curve.json`, with wider ranges for the eye position sliders.
  - The module reads two new curve sliders, "Upper lid lift" and "Lower lid lift" (`SliderSet::curve_lift` in `head_sliders/src/set.rs`). Built at rest, the module gives heads identical to round 1's.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r2/`: the pictures, and the set's files and readings in `values/`. The working files are in `/private/tmp/claude-501/-Users-david-perso-kjk/1cc814cd-d27c-4345-9b09-4e99460c55d5/scratchpad/top2/`.
- In the viewer: `http://127.0.0.1:8786/viewer2/index.html?head=pmha02&hair=none&eyes=shape&mh=forehead,eyes&topset=tl2&values=values_tl2_guard.json&tab=brow`.

#### 1. The roughness reading

`top_rough.py` reads the skin as the viewer shades it. The viewer gives each vertex the mean normal of its triangles. KOTOR's large triangles are therefore shaded as broad, smooth planes, and our dense mesh shows every small fold. At each probe, the reading fits the drawn normals within 3 mm with a field that changes evenly across the patch. The probe's roughness is the angle between the drawn normals and that field, in degrees. The probes are KOTOR's own skin every 1.5 mm, more than 4 mm from the opening and below the hairline. It is read in five zones: the upper lid skin, the lower lid skin, the brow, the glabella and the forehead.

A first version read the shape alone, as how far the skin lies from a fitted bowl within 3 mm. It read KOTOR's facet edges as rougher than our creases, so it failed its proof and was replaced.

The proof is on round 1's own builds. Round 1 reads rougher than viewer 2 by 1.5 times or more on the glabella on 48 heads. It does the same on the brow on 19 heads, on the forehead on 19 heads and on the upper lid skin on 15 heads. Viewer 2 and the old start shapes read rougher than viewer 2 on none. This matches what the pictures show.

The lid zones read high on every build, viewer 2's included, at 7 to 10 degrees against KOTOR's 2.3. The roughness sits within 9 mm of the opening, where the eye's construction lays the lid. Beyond 9 mm, round 1 is rougher than viewer 2 and viewer 2 is not. The reading therefore compares the lids with viewer 2, not with KOTOR.

`top_bags.py` reads the bags themselves. It cuts vertical slices under each eye and finds the deepest trough in the profile, a place lower than the skin both above and below it. KOTOR's median is 0.69 mm and viewer 2's is 0.14 mm. Round 1 reads 0.89 mm, and 15 heads are deeper than their KOTOR head by more than 0.5 mm.

#### 2. Where the bags came from, and the cheek under the eye

Slices under pmha02's eyes showed the cause. Round 1 brought the lower lid's skin within 0.4 mm of KOTOR. The cheek below it was held at the shared base, 1.5 mm behind KOTOR at the median and up to 6 mm behind on pmha02. The skin between them made a ledge and then a dip, and the dip reads as a bag.

`CHEEK=1` adds the cheek under the eye to the feature. That is the fit's cheek zone from 14 to 30 mm under the eyes' line and from 14 to 52 mm out from the middle of the face. It has its own local slider, "Cheek under the eye". The cheek is held still only from 38 mm under the eyes' line down. The merged mesh is coarse there, so this adds only 43 vertices.

With this change alone, the bags go. The trough is 0.35 to 0.46 mm in the steps that solve freely, and 5 to 6 heads are deeper than KOTOR, as many as with viewer 2. The guarded set `tl2` reads 0.64 mm, with 10 heads deeper than KOTOR.

#### 3. The nose's border

Decision of the night: the targets near the nose are made again around the validated nose of decision 85 (`NOSE_TARGET`). Inside the fit's nose zone, the target is what the build of that head at rest has there. Outside the zone, the target fades back to the old target over 12 mm along the skin. Nothing on the nose moved.

The crease where the nose meets the brow is read by `nasion.py`, now with KOTOR added:

| Build | Heads sharper than viewer 2 by 10 degrees or more | Median bend, degrees (KOTOR 46) | Heads sharper than KOTOR by 10 degrees or more | The inverted V higher than KOTOR's by 2 mm or more |
|---|---|---|---|---|
| Viewer 2 | 0 | 23 | 3 | 17 |
| Old start shapes | 12 | 27 | 7 | 8 |
| Round 1 | 28 | 35 | 9 | 15 |
| `tl2` | 12 | 29 | 8 | 12 |
| `tl2k` (the lower lid lifted) | 9 | 28 | 8 | 12 |

pmha02's V is still 4.5 mm, against KOTOR's 1.8.

**What letting the nose's top follow the brow would buy.** It was measured but not built. The old targets put the top of the nose a median of 2.82 mm from where the validated nose builds it, and 4.36 mm on one head in ten. In the 12 mm band beside the nose, the solved `tl2k` heads lie 2.30 mm from the old targets and 0.89 mm from the new ones. So letting the nose's top follow would buy up to about 2.8 mm on the nose's top and about 1.4 mm in the band beside it.

#### 4. The lids' thickness and the lift

The lift was ported to the test stack's module as the two curve sliders, each from 0 to 5. At 0 a slider gives today's lift, and each unit adds today's lift once more.

`top_standoff.py` reads the stand-off as link 8's `lip.py` reads it. It uses KOTOR's opening outline, because our mesh's visible edge lies deeper, at the socket.

At today's lift, our upper lid stands 1.48 mm off the eyeball, against KOTOR's 3.76 mm. Our lower lid stands 0.71 mm off, against KOTOR's 1.54 mm. `top_lift.py` fitted each head's lift from builds at lifts 0, 2 and 5:
- The lower lid reaches KOTOR's stand-off at a median lift of 2.7.
- The upper lid sits at the top of the range, 5, on 45 heads, and is still 1.41 mm short. Most of KOTOR's thick upper lid would have to come from the skin 2 to 6 mm above the edge, which the lift does not reach. Nothing was invented to carry it.

The lift does not take the bags away. The cheek did that (section 2). The lift also makes things worse in three ways:
- With both lids lifted, the gap rises from 1.22 to 1.29 mm and the turned triangles double. Round 1's targets were made at today's lift.
- With only the lower lid lifted (`tl2k`), the gap is unchanged. But the lifted edge stands as a ridge with a trough under it. The bag reading then flags 28 heads, against 10 without the lift.
- At 5, both lift sliders fold the outer corner of the head's right eye, by 136 to 146 degrees, on their own.

So `tl2` keeps the lift sliders at 0. The upper lid needs a construction that thickens the lid over 2 to 6 mm, and that is open.

#### 5. Smooth local sliders

Reading each slider alone at its ends found where the creases come from (`slr_tl2d` in the scratchpad):
- MakeHuman's sliders alone, solved, are as smooth as viewer 2.
- The shared base alone made the glabella rough. It was rougher than viewer 2 on 35 heads, and it drew a fold along the underside of the brow (`base_alone_sheet.jpg`).
- The local sliders Upper lid, Outer corner, Temple and Brow ridge added roughness on the lids and the brow. The two Glabella shapes and Forehead, shape 2 added roughness on the glabella.

Two changes fixed the shapes, and no range was cut:
- `SMOOTH_MM=8` smooths the leftover over the feature before any shape is taken from it. The targets carry the noise of a free fit to KOTOR's low-poly facets.
- `FAIR_MM` fairs each finished movement, the base's and every slider's. It solves (I + tL)m' = m over the moving skin, with the held skin kept at zero. This is the bend penalty of version 4.

Wider fades from the opening (12 mm for the base, 8 mm for the sliders) and a single shape per part changed little.

| Step | Leftover smoothed | Fairing | Gap, free solve (mm) | Brow | Glabella | Forehead | Upper lid skin |
|---|---|---|---|---|---|---|---|
| `tl2a` | none | none | 1.10 | 38 | 54 | 49 | 22 |
| `tl2b` | 4 mm | none | 1.12 | 41 | 48 | 34 | 14 |
| `tl2d` | 8 mm | none | 1.16 | 37 | 37 | 31 | 11 |
| `tl2h` | 8 mm | 7 mm | 1.18 | 13 | 5 | 6 | 7 |
| `tl2i` | 8 mm | 10 mm | 1.20 | 13 | 4 | 3 | 9 |
| `tl2j` = `tl2` | 8 mm | 14 mm | 1.22 | 10 | 3 | 1 | 9 |

The four zone columns count the heads rougher than viewer 2 by 1.5 times or more, out of 56.

With fairing, the slider ends crease much less. Before fairing, the Glabella, Brow ridge and Forehead sliders creased by 60 to 80 degrees at their ends. They now crease by 6 to 19 degrees.

#### 6. The opening

The test stack's eye position sliders got ranges wide enough for every head's value, with `extend` set. It changed nothing. A build at Eye spacing -6.4, -9 and -12 is the same head, so the value stops at the slider's old key at -6.4 somewhere else in the eye's build. That limit was not found tonight. The eyeballs sit 0.94 mm from KOTOR's centres at the median, as in round 1.

`top_opening.py` reads the opening seen from the front, as the place where the eyeball stands in front of the skin. It compares that outline with KOTOR's. Viewer 2 is 1.12 mm from KOTOR's outline at the median, round 1 is 0.41 mm and the lower-lid-lifted `tl2k` is 0.43 mm. Width is 0.5 mm narrower than KOTOR's on all three.

#### 7. The guard's cost

The guard needed two changes:
- MakeHuman's "Eye fold (concave / convex)" is held at -0.3 or above, as in round 1.
- MakeHuman's Bags slider stays in its own range of -1 to 1. Round 1 had widened it to 1.5, which invites bags.

With these, the unguarded solve of `tl2` turns only 77 triangles, on 9 heads. 37 heads keep their free values. 11 heads take bend 100, 2 take 300 and 6 take 1,000. 2 heads still fail at the strongest bend.

The guarded set turns no triangle on any head. Crease rises over 45 degrees remain on 18 heads.

The guard costs 0.02 mm and 2 heads nearest, against 0.36 mm and 13 heads in round 1.

#### Results

All rows are read on round 2's targets: the nose's border made again, and the cheek under the eye added.

| Build | Gap (mm) | Own KOTOR head nearest (of 56) | Turned triangles | Rougher than viewer 2: brow / glabella / forehead / upper lid | Bags: heads deeper than KOTOR |
|---|---|---|---|---|---|
| top23h with the old start shapes | 0.78 | 56 | | 1 / 0 / 0 / 0 | 4 |
| Today's viewer 2 | 3.61 | 14 | | 0 / 0 / 0 / 0 | 6 |
| MakeHuman's sliders alone, solved | 2.22 | 32 | | | |
| Round 1, `tli`, free | 1.39 | 56 | 812 on 49 heads | 37 / 53 / 50 / 21 | 11 |
| Round 1, `tli`, guarded | 1.50 | 46 | 1 | 19 / 48 / 19 / 15 | 15 |
| `tl2`, free | 1.22 | 56 | 77 on 9 heads | 10 / 3 / 1 / 9 | |
| **`tl2`, guarded** | **1.24** | **54** | **0** | **10 / 2 / 1 / 8** | **10** |

How far our skin lies from KOTOR's raw skin, by height above the eyes' line, in mm:

| Height (mm) | Viewer 2 | Round 1 | `tl2` |
|---|---|---|---|
| 0 to 20 | 2.41 | 1.34 | 1.50 |
| 20 to 40 | 1.80 | 0.81 | 0.73 |
| 40 to 50 | 1.56 | 1.05 | 0.82 |
| 50 to 60 | 1.39 | 1.25 | 1.01 |
| 60 to 70 | 1.60 | 2.03 | 1.17 |
| 70 to 78 | 1.60 | 1.06 | 0.95 |

The lids' stand-off with `tl2` is 1.90 mm on the upper lid and 0.84 mm on the lower lid, against KOTOR's 3.76 and 1.54.

#### Pictures and judges

The pictures are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r2/`:
- `sheet_1.jpg` and `sheet_2.jpg` show the eight heads in clay with the lid pieces hidden. Each head is seen from the front, at three quarters and in profile, as KOTOR, round 1 and round 2 side by side.
- `glabella_sheet.jpg` shows close-ups of the glabella and the V. Its columns are KOTOR, viewer 2, round 1 and round 2, in clay, and then KOTOR and round 2 in light.
- `ends_pmha02.jpg` and `ends_pfha05.jpg` show each local slider at rest and at both ends.
- `parts.png` shows the nine parts.
- `base_alone_sheet.jpg` shows the shared base alone, before fairing.

Two Fable judges with tiny context compared the sheets. Each gave round 1 a 5 for shape and a 3 for clean skin. Each gave round 2 a 6 for shape and a 7 for clean skin. Both said the forehead is now smooth on every head and the skin round the eyes is much calmer.

Both judges also named the same faults in round 2:
- The brow is too soft. KOTOR's hard brow bar with its dark underside is lost on pmha01, pmha04, p_joleeh and pfhc02, and p_joleeh loses his frown.
- A faint pad remains under the lower lid on pmha01, pmha02 and pmha06.
- There is a soft lump or dent at the glabella and beside the top of the nose, on pmha05, pmha06, p_bastilah and pfhc02.

One judge also found the upper lid swollen on pmha01, pmha02, pmha06 and p_bastilah.

The soft brow is the price of fairing at 14 mm. The judges proposed a brow-bar shape with a hard underside. Under the rule that no slider movement is invented by eye, such a shape must come from MakeHuman or from measurement, not from a judge.

#### What is open after round 2

1. **The brow's hard edge.** Fairing softened KOTOR's brow bar. The next step is to fair less inside the brow ridge part only, or to carry the edge with a part cut along the brow's underside, measured on KOTOR's heads. The roughness reading must still pass.
2. **The upper lid's thickness.** KOTOR's upper lid stands 3.76 mm off the eyeball and ours stands 1.90 mm off. The lift cannot carry the difference.
3. **The outer corner of the head's right eye.** It folds at the ends of Upper lid, Outer corner and both lifts (124 to 146 degrees). It is the eye's construction, which the brief parks, and it is one-sided.
4. **The eye position sliders' hidden limit** at their old key.
5. **The nose's top**, which is David's call. Following the brow would buy up to 2.8 mm (section 3).
6. **pmha02's V**, which is 4.5 mm against KOTOR's 1.8.
7. **Names** for the 15 local sliders, and David's play of them.

### Round 3 (2026-11-26)

Round 3 ran at night from the brief's section "Round 3, written by the HQ after round 2". Its set is `tl3`, which is the step `tl3i` under its final name and with plain slider names. A second set, `tl3s`, is round 2's recipe with the eyes placed again and no brow bar. It is the smooth alternative. The steps `tl3a` to `tl3i` are in the scratchpad.

#### Where things are

- The new scripts are in `makehuman_test/`:
  - `top_browbar.py` reads how sharp the brow bar is.
  - `top_pad.py` reads the pad under the lower lid.
  - `top_bar.py` measures the brow bar that the targets lack.
  - `top_describe.py` says what each local slider moves.
  - `top_names.py` gives the sliders their plain names.
- `top_lib.py` and `top_add.py` gained the options `BAR`, `BAR_PART`, `BAR_N`, `BAR_PART_ACROSS`, `BAR_BAND`, `BAR_CLEAN` and `BAR_ACROSS`. `top_rough.py` gained `BAR_STRIP`. Every option is off by default, so round 2's runs still give round 2's set.
- The test stack's eyes folder now holds its own copy of `sliders_top23h.json` (see section 1). David's viewer on port 8765 is unchanged.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r3/`. That folder holds the pictures, the set's files and values in `values/`, every reading in `readings/`, and the likeness trials in `likeness/`. The working files are in `/private/tmp/claude-501/-Users-david-perso-kjk/4f5e9e06-7c2f-4114-bb3e-5621e68d6bce/scratchpad/top3/`.
- In the viewer: `http://127.0.0.1:8786/viewer2/index.html?head=pmha04&hair=none&eyes=shape&mh=forehead,eyes&topset=tl3&values=values_tl3_guard.json&tab=brow`. The smooth alternative is `topset=tl3s&values=values_tl3s_guard.json`.
- The recipe of `tl3`: the env of round 2's `tl2` (`CHEEK=1 NOSE_TARGET=<round 1>/r_mh/b0 LIFT=1 SMOOTH_MM=8 BASE_LID_FADE=12 LID_FADE=8 FAIR_MM=14` and two shapes for the inner corner, the brow ridge, the glabella, the temple and the forehead), plus `BAR=1 BAR_PART=1 BAR_N=1 BAR_PART_ACROSS=1.5 BAR_BAND=6,9,24,28`. The bar targets were made with `ALONG=10 ACROSS=1`. The guard adds `mh_eyes:Bags=-1:0.4` to round 2's guard.

#### 1. The eye position sliders' hidden limit

**The cause.** The test stack's page does not read `eyes/sliders_curve.json`. Its `sliders.js` replaces the eye tab's file with `eyes/sliders_<TOP_SET>.json`, and `TOP_SET` is `top23h` by default. Round 2 widened the ranges in `sliders_curve.json`, which the page never loads. In `sliders_top23h.json`, "Eye height" and "Eye spacing" have no `extend` flag. Their movement is a mix of keys, and `Slider::add_key_weights` holds the value at the first and the last key when `extend` is off. Eye spacing's keys are at -6.4 and 10.7 mm, so every value past them built the same head. A build of pmhc04 at Eye spacing -6.4, -7, -8 and -10 moved the skin by exactly the same 1.94 mm. The same module with `extend` on went on past the key.

**The fix.** The stack's eyes folder now holds its own copy of `sliders_top23h.json`, in place of the link to the shared file. In that copy, Eye depth, Eye height, Eye spacing and Eyeball size have `extend` set and the wider ranges of `sliders_curve.json`. The shared file is unchanged.

**Solved again.** `top_eyes.py` solved the four eye sliders for every head again. The worst eyeball now sits 1.99 mm from KOTOR's centre, against 7.70 mm before. The median is 0.63 mm, against 0.77 mm. The radius is within 0.21 mm at the median. Every value is inside the widened ranges. The rest is KOTOR's own difference between the two eyes, which symmetric sliders cannot follow.

**The openings,** read by `top_opening.py` as in round 2:

| Build | Distance to KOTOR's outline, mm (median / 90th percentile) | Width, mm |
|---|---|---|
| Viewer 2 | 1.12 / 2.28 | -0.54 |
| Round 2 | 0.41 / 0.70 | -0.53 |
| Round 3 (`tl3s`, the same eyes as `tl3`) | 0.38 / 0.59 | -0.44 |

#### 2. The brow bar

**The reading.** `top_browbar.py` cuts the skin by planes front to back at 18, 24, 30, 36 and 42 mm from the middle, on both sides, as link 4's slices do. It reads each cut as the profile seen from the side. On each profile, it finds the largest turn of the skin between 9 and 32 mm over the eyes' line. The "sharp" turn is the turn within 6 mm (chords of 3 mm), which a hard bar has and a soft brow spreads out. The "broad" turn is the turn within 20 mm, the whole bend of the brow. KOTOR is read on its raw skin.

**The proof.** On the four heads where the judges saw the bar go soft, round 2 reads much softer than KOTOR. pmha01 reads 19 degrees against KOTOR's 43. pmha04 reads 23 against 44. p_joleeh reads 22 against 49. pfhc02 reads 23 against 42. Bastila, whose KOTOR brow is smooth, reads 29 degrees on KOTOR, so the reading also tells KOTOR's soft brows from its hard ones.

**What it found.** The old chain's targets themselves read 19 degrees, the same as round 2. The fairing did not take the bar away: the bar was never in the targets. The old fit followed KOTOR's mass and not its facet folds (David, 2026-11-25), and the bar went with the folds.

**The fix.** `top_bar.py` measures, for each head, how far KOTOR's raw skin lies from the target along the target's normal, in a band over the brows. It smooths that 10 mm along the brow and 1 mm across it. KOTOR's facet folds change along the brow and go, and the bar's profile across the brow stays. The band fades in from 6 to 9 mm over the eyes' line and out from 24 to 28 mm. KOTOR's bar sits 9 to 22 mm over the eyes' line, with a median of 13.75 mm. With `BAR=1` the targets carry this bar. With `BAR_PART=1`, the base and the other local sliders are made from the leftover without the bar, exactly as in round 2. The bar gets its own local slider, "Brow bar sharpness". Its shape is the first pattern of the measured bar over the heads, and it is faired only 1.5 mm across the brow.

Steps tried, read on the free solves (the sharp turn's median, and the heads rougher than viewer 2 on the brow, out of 56):

| Step | What changed | Sharp turn (KOTOR 36.2) | Softer than KOTOR by 10 degrees | Brow rougher than viewer 2 |
|---|---|---|---|---|
| `tl2` | round 2 | 21.2 | 38 | 10 |
| `tl3a` | the eyes placed again | 21.7 | 39 | 11 |
| `tl3b`, `tl3c` | bar targets, all smoothing 2 or 1 mm across the brow | 24.8, 25.6 | 30, 26 | 26, 27 |
| `tl3d`, `tl3e` | the bar put back after the leftover's smoothing | 26.2, 24.9 | 26, 31 | 26, 26 |
| `tl3f` | the bar's own part, two shapes | 29.0 | 24 | 35 |
| `tl3g` | the same, faired 3 mm across | 29.1 | 24 | 35 |
| `tl3h` | one bar shape | 32.3 | 18 | 30 |
| `tl3i` = `tl3` | one bar shape, band up to 28 mm | 30.6 | 18 | 31 |

**Decision of the night.** `tl3` keeps the bar slider. The pictures show one clear bar along the brow on pmha04, pmha05, p_joleeh and pfhc02, closer to KOTOR's, and no new wrinkles on the forehead. But the roughness reading flags the brow, so the bar is not "fixed on all heads". The two readings do not pass together. `tl3s` is the same set without the bar, for comparison.

**Why the roughness reading flags the bar.** Three checks:
- Leaving out a strip 2.5 mm each side of each head's bar line (`BAR_STRIP`) does not lower the count. The extra roughness lies within about 7 mm of the line, above and below it, where the bar's own bend is. On comm_a_f there is also a faint second line 5 to 7 mm above the bar, which round 3 took away in part by lowering the band's top from 34 to 28 mm.
- The targets with the bar read barely rougher than without it (0.75 against 0.65 degrees on the brow, and no head 1.5 times rougher). So a bar smoothed along the brow need not read rough.
- The slider-made bar reads rougher than that target. The bar's movement lives mostly on the brow's finer triangles, and how the slider is built adds roughness that the target does not have. This is open.

#### 3. The pad under the lower lid

**The reading.** `top_pad.py` cuts the skin under each eye by vertical planes, 20 to 44 mm from the middle, as `top_bags.py` does. On each profile it reads how far the skin stands in front of the chord between the points 4 mm above and 4 mm below, at its largest between 7 and 14 mm under the eyes' line. A head's value is the median over its cuts. KOTOR's values (0.4 to 6.7 mm) follow its facets and cannot serve as a reference, so heads are compared with each other.

**The proof.** On round 2's set, pmha01 reads 0.67 mm, pmha02 0.73 mm and pmha06 0.62 mm. The five other sheet heads read 0.08 mm or less. These are exactly the three heads the judges named.

**The cause.** Builds of each head with each slider turned off in turn:
- On pmha02 and pmha06, the pad comes from MakeHuman's "Bags" sliders. The solve put Bags at its top value, 1.0, on both. Turning Bags off takes the pad down by 0.3 to 0.4 mm.
- On pmha01, the pad is there with every top-of-face slider at rest (0.87 mm). It comes with the eye's own placement on that head.
- The lid is not the cause, so the lift was not tried again. Both lifts stay at 0.

**The fix.** The solve guard holds MakeHuman's Bags at 0.4 or below (`mh_eyes:Bags=-1:0.4`). Players keep the full range. With `tl3`, pmha02 reads 0.32 mm and pmha06 reads -0.02 mm. pmha01 still reads 0.55 mm.

#### 4. pmha02's inverted V

`vfront.py` was read on builds of pmha02 with each slider turned off in turn, with the head's own nose values:

| Build of pmha02 | V, mm (KOTOR 1.8) |
|---|---|
| Every top-of-face slider at rest (shared base, validated nose, eyes placed) | 4.76 |
| Round 2's set | 4.53 |
| Any one local or MakeHuman slider turned off | 4.34 to 4.83 |
| Viewer 2 (the same nose, with top23h's sliders) | 0.40 |

The V is not a slider's shape, and it is not the solve. It is in the head before any top-of-face slider moves, and no top slider can change the nose. Viewer 2 reads 0.4 mm with the same nose because top23h's sliders still move the top 20 mm of the nose. So the V is the nose's border, and it goes with the choice to let the nose's top follow the brow, which is David's call. On all heads, `tl3` reads 14 heads over KOTOR's V by 2 mm or more, against 12 for round 2 and 17 for viewer 2.

#### 5. Likeness

The test is a forced choice. Each trial picture shows one of our heads between two KOTOR heads: its own, and the KOTOR head nearest to its own on the top of the face. The other Bastila heads are left out as near heads. Left and right are drawn at random. The trials cover 16 heads: the eight of the sheets and eight drawn at random. Each head is shown three times: as viewer 2, as round 2 and as round 3, in clay, from the front and at three quarters, with the lid pieces hidden. The 48 trials are mixed, so the judges do not know the set. Two Fable judges with tiny context answered every trial.

| Set | Hits out of 32 (16 heads, 2 judges) | Judge 1 | Judge 2 | Heads both judges missed |
|---|---|---|---|---|
| Viewer 2 | 19 | 9 | 10 | pmha05 |
| Round 2 | 20 | 9 | 11 | p_carthh, pfhc02, pmha02 |
| Round 3 | 24 | 14 | 10 | none |

Chance is 16 out of 32. The judges were seldom sure (confidence 1 or 2 out of 3 on almost every trial). The trials and the key are in `r3/likeness/`.

#### 6. Names

Each local slider has a plain name from what it moves (`top_describe.py`, `top_names.py`). A positive value always means what the name says. Where the measured movement went the other way, the slider was turned round: its movement, its range and every head's value changed sign. The ranges in mm:

| Name | Part it came from | Range |
|---|---|---|
| Upper lid fullness | upper lid | -5.1 to 7.6 |
| Lower lid fullness | lower lid | -3.3 to 3.3 |
| Fullness beside the bridge | inner corner and the cheek beside the bridge | -4.8 to 5.9 |
| Hollow under the inner brow | the same part, second shape | -6.4 to 3.3 |
| Width at the outer corners | outer corner | -10.8 to 8.5 |
| Brow ridge prominence | brow ridge | -5.0 to 4.7 |
| Upper brow fullness | brow ridge, second shape | -4.8 to 3.4 |
| Glabella prominence | glabella | -7.9 to 5.3 |
| Glabella height | glabella, second shape | -2.8 to 6.0 |
| Temple width | temple | -8.9 to 6.5 |
| Temple fullness | temple, second shape | -7.9 to 6.3 |
| Forehead width | forehead | -5.8 to 6.7 |
| Forehead prominence | forehead, second shape | -4.9 to 6.0 |
| Cheek fullness under the eye | cheek under the eye | -7.2 to 7.9 |
| Brow bar sharpness | the brow bar (new) | -2.4 to 7.1 |

#### Results

All rows are guarded solves, read on round 2's targets (without the bar), so they compare with round 2.

| Build | Gap (mm) | Own KOTOR head nearest (of 56) | Sharp turn of the brow bar (KOTOR 36.2) | Heads softer than KOTOR's bar by 10 degrees | Rougher than viewer 2: brow / glabella / forehead / upper lid | Bags deeper than KOTOR | Crease at the top of the nose sharper than viewer 2 by 10 degrees | Folds under the brow |
|---|---|---|---|---|---|---|---|---|
| Old start shapes | 0.78 | 56 | 22.3 | 40 | 1 / 0 / 0 / 0 | 4 | 12 | 0 |
| Viewer 2 | 3.61 | 14 | 19.6 | 43 | 0 / 0 / 0 / 0 | 6 | 0 | 0 |
| Round 2 | 1.24 | 54 | 21.2 | 38 | 10 / 2 / 1 / 8 | 10 | 12 | 2 |
| `tl3s` (no bar) | 1.27 | 54 | 22.2 | 38 | 11 / 0 / 1 / 6 | 7 | 15 | 4 |
| **`tl3`** | **1.27** | **54** | **27.5** | **22** | **28 / 17 / 5 / 5** | **7** | **24** | **3** |

The broad turn of the brow (within 20 mm) is 46.0 degrees with `tl3`, against 36.6 for round 2 and 54.5 for KOTOR.

The guard: 41 heads keep their free values, 9 take bend 100 and 6 take bend 1,000. Four heads still fail at the strongest bend. comm_a_f2 (7 turned triangles), comm_w_f (3) and n_traskh (15) turn triangles at the lower inner corner of the head's right eye. n_terenaadareh keeps a crease of 69 degrees. Round 2 left 2 heads failing and no turned triangle.

#### Faults and pictures

The pictures are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r3/`:
- `sheet_1.jpg` (pmha01, pmha02, pmha04, pmha05) and `sheet_2.jpg` (pmha06, Bastila, Jolee, pfhc02) show KOTOR, round 2 and round 3, in clay with the lid pieces hidden, from the front, at three quarters and in profile.
- `browbar_sheet.jpg` shows close-ups of the brow bar on the eight heads, at three quarters and in profile, as KOTOR, round 2 and round 3.
- `ends_pmha02.jpg` and `ends_pfha05.jpg` show each local slider at rest and at both ends.

What they show, and the faults:
- The bar is back on pmha04, pmha05, p_joleeh and pfhc02. On pmha04 and pmha05 it reads partly as a thin dark crease along the brow rather than a broad hard bar.
- "Brow bar sharpness" at its high end, 7.1, draws a heavy dark bar across both brows. At its low end, -2.4, it leaves a faint ripple over the brow.
- "Hollow under the inner brow" at -6.4 creases the inner brow hard.
- "Fullness beside the bridge" at -4.8 crumples the skin by the inner corner. Its low end creases by 103 degrees and turns 3 triangles. Round 2's worst end there was 74 degrees with none. The guard's turned triangles on three heads sit at the same place.
- The crease where the nose meets the brow is sharper than viewer 2 by 10 degrees or more on 24 heads, against 12 for round 2. The bar's band reaches the glabella.
- **The outer corner of the head's right eye stays parked.** In round 3 it folds at the ends of "Width at the outer corners" (94 degrees at -10.8, 88 at 8.5), "Temple width" (72 at -8.9) and "Cheek fullness under the eye" (76 at -7.2, 73 at 7.9). Round 2 found the same at Upper lid, Outer corner and both lifts.

#### What is open after round 3

1. **The roughness of the bar.** The bar slider gives back most of KOTOR's bar, but the roughness reading flags the brow on 28 heads and the glabella on 17. The targets with the bar do not read rough, so the slider's construction adds the roughness. The next step is to build the bar slider so that it reads as smooth as its target: for example a smoothing along the brow after the fade, or a band that leaves out the glabella.
2. **The inner corner.** "Fullness beside the bridge" folds at its low end, and three heads turn triangles there.
3. **pmha01's pad** comes with the eye's placement on that head.
4. **The V and the nose's top** wait for David's call on the nose.
5. **David's play** of the named sliders, and his choice between `tl3` (with the bar) and `tl3s` (without).

### Round 4 (2026-11-26)

Round 4 ran at night from the brief's section "Round 4, written by the HQ after round 3". Its set is `tl4`, which is the step `tl4d` under its final name and with the plain slider names. The steps `tl4a` to `tl4d` are in the scratchpad.

#### Where things are

- These scripts are new in `makehuman_test/`:
  - `top_addmove.py` adds any movement given on the solved vertices to a finished build. It let round 4 read the measured bar and the slider's bar on the same heads.
  - `top_barpin.py` gives each head the value of the bar slider that best matches the bar measured on its KOTOR skin.
- These scripts gained options:
  - `top_rough.py` gained `--table`, which prints the tables again from a saved reading. Its tables now also count the heads that are rougher than both KOTOR and viewer 2.
  - `top_solve.py` gained `PIN`, which holds one slider's value on each head at a value from a file.
  - `top_add.py` gained `PART_LID_FADE`, `PART_HOLD_FADE`, `REPAIR_DAMP` and `WHERE_FAULTS`.
  - `top_chain.sh` gained `PIN_BAR`.
  Every option is off by default, so round 3's runs still give round 3's set.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r4/`. That folder holds the pictures, the set's files and values in `values/`, every reading in `readings/`, and the likeness trials in `likeness/`. The working files are in `/private/tmp/claude-501/-Users-david-perso-kjk/516d09e4-3830-4441-b845-9e5eadd639ef/scratchpad/top4/`.
- Round 1 had used the name `tl4` for one of its steps. Those files in the stack's `toptest/` folder are now named `tl4_round1step`.
- In the viewer: `http://127.0.0.1:8786/viewer2/index.html?head=pmha04&hair=none&eyes=shape&mh=forehead,eyes&topset=tl4&values=values_tl4_guard.json&tab=brow`.
- The recipe of `tl4` is round 3's recipe for `tl3`, with these changes:
  - `BAR_PART_ACROSS=4` replaces 1.5.
  - `REPAIR_DAMP=1` is added.
  - `PIN_BAR=1` is added.
  - The guard has the same bounds as round 3's, plus `PIN="brow:Brow bar=pin_tl4d.json"`.

#### 1. The roughness yardstick against KOTOR

The HQ decided on a new rule. A head now fails on roughness in a zone only where it is rougher than both its KOTOR head and viewer 2 by 1.5 times. Until round 3, a head failed where it was rougher than viewer 2 alone. KOTOR's own brow has a real bar, so a bar can read rough against viewer 2 and still be right. `top_rough.py` now prints three counts per zone: rougher than KOTOR, rougher than viewer 2, and rougher than both. The tables below give all three, so the change can be checked.

Heads rougher by 1.5 times, out of 56 (than KOTOR / than viewer 2 / than both):

| Zone | Viewer 2 | Round 2 | `tl3s` | `tl3` | `tl4` |
|---|---|---|---|---|---|
| Upper lid skin | 47 / 0 / 0 | 50 / 8 / 6 | 50 / 6 / 4 | 50 / 5 / 3 | 50 / 5 / 3 |
| Lower lid skin | 53 / 0 / 0 | 53 / 1 / 1 | 53 / 1 / 1 | 53 / 1 / 1 | 53 / 1 / 1 |
| Brow | 9 / 0 / 0 | 14 / 10 / 5 | 17 / 11 / 7 | 33 / 28 / 23 | 17 / 11 / 7 |
| Glabella | 24 / 0 / 0 | 33 / 2 / 0 | 32 / 0 / 0 | 44 / 17 / 14 | 34 / 1 / 1 |
| Forehead | 46 / 0 / 0 | 41 / 1 / 1 | 41 / 1 / 1 | 42 / 5 / 4 | 41 / 1 / 1 |

The new rule did not rescue `tl3`. Even against both KOTOR and viewer 2, `tl3`'s brow fails on 23 heads and its glabella on 14.

#### 2. Why `tl3`'s bar was rough

The HQ expected that one step of the slider's construction (the band, the fade, the fairing, or the glabella in the band) added the roughness. Measuring showed that the cause was the solve, not the construction.
- With the bar slider set to 0 and every other value of `tl3` kept, the heads read exactly like `tl3s`. On the brow, 7 heads fail, as with `tl3s`. On the glabella, 0 heads fail. So the bar slider alone carries all of `tl3`'s extra roughness.
- Each head's measured bar, the one `top_bar.py` takes from KOTOR's raw skin, can be written as a value of the bar slider by least squares. The median of those values is 0.53. The solve gave a median of 2.40, about 4.5 times the measured bar. The two agree poorly from head to head (correlation 0.54). On pmha04, the measured bar moves the skin by at most 0.57 mm and the solved slider by 2.61 mm. The bar was the one narrow shape in the set, so the solve used it to chase other leftovers of the brow that the broad, faired sliders cannot reach.
- The measured bar of each head, added as it is to the heads with the bar at 0 (`top_addmove.py`), reads 21.2 degrees of sharp turn, against 21.4 without it. So the bar that KOTOR's skin really carries, smoothed along the brow as the targets carry it, barely sharpens our brow. KOTOR's 36 degrees are mostly a facet corner. The viewer shades that corner softly over KOTOR's large triangles, while on our dense mesh the same corner shows as a crease. The sharp turn of `tl3` (27.5 degrees) came only from the overdriven slider, and so did its thin dark crease on pmha04 and pmha05 and the second line on comm_a_f.
- Fairing the bar slider wider across the brow does not fix this while the solve is free. Faired 4 mm across, the free solve reads 28.9 degrees, and the brow fails on 25 heads and the glabella on 17. Faired 7 mm across, it reads 26.5 degrees, and both zones fail on 17 heads.

**Decision of the night.** `tl4` holds each head's bar at the bar measured on its own KOTOR skin (`PIN`). The bar's shape is faired 4 mm across the brow. The heads' values set the bar's range as for every slider, so "Brow bar sharpness" now runs from -0.5 to 1.3 mm. Builds of `tl3`'s values with the bar at the measured value (`bar1`) and at twice it (`bar2`) read:

| Build | Sharp turn (KOTOR 36.2) | Brow, rougher than both | Glabella, rougher than both | Crease at the top of the nose sharper than viewer 2 |
|---|---|---|---|---|
| `tl3`, the bar at 0 | 21.4 | 7 | 0 | 11 |
| The bar at the measured value | 22.0 | 7 | 0 | 15 |
| The bar at twice the measured value | 22.5 | 9 | 1 | 19 |
| The measured bar itself, per head | 21.2 | 9 | 2 | |
| `tl3` | 27.5 | 23 | 14 | 24 |

So the bar now reads as smooth as its target, and the thin creases are gone from the reading and from the pictures. The price is that the brow is as soft as round 2's. KOTOR's sharp bar cannot come from a smooth shape on our mesh. It needs a construction that gives the dense skin a hard edge that the shading still reads as one plane. That is open.

#### 3. The crease where the nose meets the brow

The crease is counted on the heads sharper than viewer 2 by 10 degrees or more. Two changes of round 3 raised that count:
- Placing the eyes again (with the eye position limit fixed) and holding Bags at 0.4 or below took it from 12 (round 2) to 15 (`tl3s`).
- The overdriven bar took it from 15 to 24 (`tl3`). With `tl3`'s values and the bar at 0 it is 11, and with the bar at the measured value it is 15.

`tl4` reads 20. The solve again leans on other sliders round the glabella to stand in for the bar it can no longer overdrive. The nose's sliders were not touched. This is not fixed, and it is the first thing to look at next.

#### 4. "Fullness beside the bridge" at its low end

`WHERE_FAULTS` showed where the slider's end turned 3 triangles. They sit at the inner corner of the head's right eye, on one coarse triangle that joins held nose skin to skin that moves by 1 mm. The end repair's averaging stalls there at a fixed point. Neither more rounds (2,000), a wider fade from the opening (14 mm), nor a wider fade from the held skin (16 or 22 mm) changed it. `REPAIR_DAMP=1` softens the movement on the turned triangles and two rings round them by 10% a round until neither end turns a triangle. The range is not cut. The slider's ends now turn no triangle, and its worst crease rise is 85 degrees (round 2's worst there was 74).

On the solved heads, n_traskh now turns no triangle. comm_a_f2 (7 triangles) and comm_w_f (3) still turned a row of thin triangles of the eye's finer mesh under the inner corner of the head's right eye. That was true at every strength of the guard. Builds that leave out one slider at a time showed that "Lower lid fullness" alone sets them off on both heads, although its values there are small (-0.24 and -0.41 mm). Solving the two heads again with the lower lid held at 0 did not help, because the solve then turned the triangles with the other sliders. So, as a guard choice for these two heads only, the lower lid is set to 0 and every other guarded value is kept. **`tl4` turns no triangle on any head.** Crease rises over 45 degrees remain on 13 heads, against 18 in round 2. n_terenaadareh keeps a crease of 69 degrees at the outer corner of its right eye, which is the parked outer corner.

#### 5. pmha01's pad

pmha01 was built with its eyeball moved by up to 1.5 mm in depth, height and spacing, and by more in height, and its pad was read with `top_pad.py` each time:
- Moving the eyeball up 1.5 mm lowers the pad from 0.55 to 0.34 mm. The eyeball then sits 1.89 and 1.42 mm from KOTOR's centres.
- Moving it up 2 mm, or up 2 mm and back 1 mm, lowers the pad to 0.29 and 0.22 mm, but the eyeball then sits 2.4 to 2.5 mm from KOTOR's centre, past the 2 mm limit.
- Depth and spacing change the pad by 0.05 mm or less.

So no placement within 2 mm of KOTOR's centre removes the pad. The rest of it comes with how the eye's construction lays the lower lid on that head's eyeball, and the eye's construction is outside the top of the face's sliders. pmha01's placement in `tl4` is unchanged. With `tl4`, no head has a pad more than 0.3 mm deeper than its KOTOR head's.

#### 6. Likeness

The test is round 3's: our head between its own KOTOR head and the nearest other KOTOR head, front and three quarters, in clay, with left and right drawn at random. The 32 trials hold round 4's 16 heads and round 3's 16 heads again, mixed. Two Fable judges with tiny context answered every trial.

| Set | Hits out of 32 | Judge 1 | Judge 2 | Heads both judges missed |
|---|---|---|---|---|
| Round 4 | 24 | 12 | 12 | mod_jaesa, n_jedimalek |
| Round 3, shown again | 18 | 9 | 9 | mod_jaesa, n_jedimalek, pfhc02, pmha01, pmha04, pmha05 |
| Round 3, in round 3's own test | 24 | 14 | 10 | none |

The same round 3 heads scored 24 in round 3's test and 18 in this one. So the judges' answers move by about 6 hits from one run to the next, and this test cannot tell round 3 from round 4. What it shows is that round 4 is well above chance (16) and did not lose likeness by giving up the overdriven bar.

#### Results

All rows are guarded solves, read on round 2's targets (without the bar), as in round 3.

| Build | Gap (mm) | Own KOTOR head nearest (of 56) | Turned triangles | Sharp turn of the brow bar (KOTOR 36.2) | Rougher than both KOTOR and viewer 2: brow / glabella / forehead / upper lid | Bags deeper than KOTOR | Pad over KOTOR's | Crease at the top of the nose sharper than viewer 2 | Folds under the brow |
|---|---|---|---|---|---|---|---|---|---|
| Viewer 2 | 3.61 | 14 | | 19.6 | 0 / 0 / 0 / 0 | 6 | 3 | 0 | 0 |
| Round 2 | 1.24 | 54 | 0 | 21.2 | 5 / 0 / 1 / 6 | 10 | 0 | 12 | 2 |
| `tl3s` | 1.27 | 54 | | 22.2 | 7 / 0 / 1 / 4 | 7 | 0 | 15 | 4 |
| `tl3` | 1.27 | 54 | 25 on 3 heads | 27.5 | 23 / 14 / 4 / 3 | 7 | 0 | 24 | 3 |
| **`tl4`** | **1.28** | **54** | **0** | **21.5** | **7 / 1 / 1 / 3** | **8** | **0** | **20** | **6** |

The broad turn of the brow (within 20 mm) is 38.3 degrees with `tl4`, against 46.0 for `tl3`, 36.6 for round 2 and 54.5 for KOTOR. The openings of `tl4` lie 0.37 mm from KOTOR's outline at the median and 0.58 mm at the 90th percentile, against 0.38 and 0.59 mm for `tl3s` and 1.12 and 2.28 mm for viewer 2. The guard: 41 heads keep their free values, 9 take bend 100 and 6 take bend 1,000. pmha02's V is 4.7 mm (KOTOR 1.8), as in round 3. It is the nose's border.

#### Pictures

The pictures are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r4/`:
- `sheet_1.jpg` (pmha01, pmha02, pmha04, pmha05) and `sheet_2.jpg` (pmha06, Bastila, Jolee, pfhc02) show KOTOR, viewer 2 today, round 2 and round 4, in clay with the lid pieces hidden, from the front, at three quarters and in profile.
- `browbar_sheet.jpg` shows close-ups of the brow at three quarters and in profile, with the same four columns.
- `ends_pmha02.jpg` and `ends_pfha05.jpg` show each named slider at rest and at both ends.

What they show: the brows of round 4 are smooth and close to round 2's, without the dark line of round 3 on pmha04 and pmha05. The brow bar is as soft as round 2's. KOTOR's hard bar is not there.

#### What is open after round 4

1. **The hard brow bar.** A smooth slider cannot carry it. The measured bar barely sharpens our brow, and a slider driven harder creases. It needs a construction that gives our dense skin a hard edge that still shades as one plane, as KOTOR's large triangles do.
2. **The crease at the top of the nose**, on 20 heads against viewer 2's 0 and round 2's 12. The pinned bar leaves the solve leaning on the sliders round the glabella.
3. **Folds under the brow** on 6 heads, against 3 for `tl3` and 2 for round 2.
4. **pmha01's pad** comes from the eye's construction on that head (section 5).
5. **The nose's top**, the lid lift, `tl3` against `tl4`, and whether the set goes into viewer 2 are David's decisions.

### Round 5 (2026-11-26)

Round 5 ran in the early morning from the brief's section "Round 5, written by the HQ after round 4". Its scope was two faults of `tl4`: the folds under the brow on 6 heads and the crease where the nose meets the brow on 20 heads. Its set is `tl5`. Every other slider of `tl4` is kept exactly as it was.

#### Where things are

- These scripts are new or changed in `makehuman_test/`:
  - `top_reshape.py` is new. It gives one local slider of a set a new shape and writes the set again under a new name, with every other slider unchanged.
  - `top_solve.py` gained `CREASE`. It is the bend penalty of `BEND`, applied only to the skin where the nose meets the brow (within 12 mm of the middle, from 12 mm under the eyes' line to 16 mm over it).
  - `top_guard.sh` takes strengths such as `100c3000`, which means `BEND=100` and `CREASE=3000`. With `ZONES=1` it also reads the fold under the brow and the crease on every strength.
  - `top_guard.py` with `ZONES=1` passes a head only if its build turns no triangle, has no crease rise over 60 degrees, has no fold under the brow, and has a crease no sharper than KOTOR's own crease by more than 10 degrees. A head that passes at no strength takes the weakest strength with the fewest faults.
  - `mhbuild.mjs` gained `JOBS_SOLVED=1`. Job builds then start from each head's own values, so the nose, the jaw and the rest keep the head's values.
  Every new option is off by default, so round 4's runs still give round 4's results.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r5/`. That folder holds the set's files and values in `values/`, every reading in `readings/` (with the slider-by-slider blame of the folds and the crease), and the two picture sheets. The working files are in `/private/tmp/claude-501/-Users-david-perso-kjk/b9f26eb8-c455-419e-86a3-5d186aaca783/scratchpad/top5/`.
- In the viewer: `http://127.0.0.1:8786/viewer2/index.html?head=mod_hp_pfha01&hair=none&eyes=shape&mh=forehead,eyes&topset=tl5&values=values_tl5_guard.json&tab=brow`.

#### 1. The folds under the brow

Each of the 6 heads was built again with one solved slider at a time put back to rest, and the fold was read on each build. On all 6 heads the fold sits on the same column, the inner column over the head's left eye, 4 to 5.5 mm above the opening. On all 6 heads one slider makes it: "Hollow under the inner brow", at values from -4 to -7. Putting that slider back to rest raises the lowest climb by 29 to 42 degrees. No other slider adds more than 6 degrees.

This is a fault of the slider's shape, not a stack. Built on every head with `tl4`'s other values, the slider alone folds the skin on 25 heads at -5 and on 28 heads at its low end (-7.27). At its low end it moves the inner brow 4 mm forward and 2.7 mm down, while its movement grows from almost nothing to its full size within 4 mm of skin above the opening. So the brow comes out over the lid as a ledge. The ends test of round 1 did not see it, because it reads the angle between neighbouring triangles and not this broad fold.

Two of the 6 heads match KOTOR. KOTOR's own n_mastkavarh and pmhc01 read 9.5 and 10.8 degrees on the same column, under the 13 degrees that count as a fold, and `tl4` read 9.4 and 10.9 there.

The fix is in the shape. `top_reshape.py` fairs the slider's movement again, as `top_add.py`'s `FAIR_MM` does, but only on this slider. The opening's edge, the still skin and the socket's lining stay at zero. One unit then moves its largest point by 1 mm again. Its range was then taken from a free solve of the heads plus 15% on each side, as for every slider. The range was not narrowed: it is now -8.59 to 3.35 mm, against -7.27 to 3.02 before. Five shapes were tried:

| Shape | Free solve, gap (mm) | Free solve, heads that fold |
|---|---|---|
| `tl4`'s shape | 1.25 | 11 |
| Faired 6 mm | not solved freely (its old range held it) | |
| Faired 10 mm | 1.27 | 3 |
| Faired 14 mm (kept) | 1.28 | 1 |
| A wider fade from the opening, 14 or 20 mm | not solved: at its low end it folded 37 and 39 heads | |

The faired slider still folds at the far end of its new range (25 heads at -8.59, median climb 19 degrees, against -1 degree for `tl4`'s shape at its end). The heads ask for about 7 mm at the slider's peak, and a brow brought 7 to 8 mm forward over an opening whose edge the eye's construction holds will fold whatever the shape is. That is still open (see below). The solved heads do not fold.

#### 2. The crease where the nose meets the brow

The 20 heads were also built with one slider at a time at rest. The crease is a stack. No single slider carries it. Summed over the 20 heads, the slider that adds most is "Brow bar sharpness" (adding more than 3 degrees on 9 heads), then "Glabella prominence", MakeHuman's "Eyebrows: position (back / forward)", "Epicanthus", "Eyebrows: angle", "Glabella height" (each on 4 or 5 heads) and "Hollow under the inner brow" (11 to 16 degrees on mod_hp_pfha01, n_daraalah and n_dodonnah). On 13 of the 20 heads the crease is sharper than viewer 2 but still softer than KOTOR's own reading. KOTOR's crease, read on its smoothed low-poly skin, has a median of 46 degrees, against 23 for viewer 2 and 32 for `tl4`.

A stack goes to the solve guard. Round 4's guard strengths already soften the crease somewhat: on round 4's solves, the count is 20 at strength 0, 17 at 100, 14 at 300 and 15 at 1,000. So round 5 added the crease term `CREASE` to the solve, and the guard was run at eight strengths: `0`, `0c3000`, `100`, `100c3000`, `0c30000`, `300c30000`, `1000` and `1000c30000`.

| Strength | Gap (mm) | Folds | Crease sharper than viewer 2 by 10 degrees | Crease sharper than KOTOR by 10 degrees |
|---|---|---|---|---|
| 0 | 1.28 | 1 | 16 | 9 |
| 0c3000 | 1.60 | 0 | 4 | 7 |
| 100 | 1.36 | 0 | 11 | 9 |
| 100c3000 | 1.66 | 0 | 5 | 7 |
| 1000 | 1.73 | 0 | 6 | 8 |
| 1000c30000 | 2.23 | 0 | 4 | 7 |

The crease term works, but it is costly when every head takes it. So the guard gives it only to the heads that need it. Decisions of the morning:
- **The rule for the crease is KOTOR's own crease, as the brief suggested.** A head fails only where its crease is sharper than its KOTOR head's crease by more than 10 degrees. Holding every head to viewer 2's crease instead brought the count to 3 heads, but it cost 0.11 mm of gap (1.44 mm), because it flattens heads whose KOTOR crease is sharp.
- **The guard's strengths are `0`, `100`, `100c3000`, `1000` and `1000c30000`.** I chose this list by comparing combinations of the eight solves on the gap and the faults. It is the one that turns no triangle at the lowest gap. 34 heads keep their free values, 12 take 100, 2 take 100c3000, 2 take 1,000 and 6 take 1000c30000.
- Round 4 set "Lower lid fullness" to 0 on comm_a_f2 and comm_w_f to stop their turned triangles. That no longer helps with the new shape. Those two heads, comm_a_f, n_traskh and old_a_f now take the strength `1000c30000`, at which no head turns a triangle.

8 heads pass at no strength. n_terenaadareh keeps the parked outer corner (a crease rise of 82 degrees). comm_b_f, comm_w_f, mod_meetra, mod_tcs_bastila, n_zezkaiellh, old_b_f and pfhb04 keep a crease sharper than KOTOR's at every strength.

#### Results

All rows are read as in round 4: on round 2's targets, with round 4's readings, on all 56 heads with a target.

| Build | Gap (mm) | Own KOTOR head nearest (of 56) | Turned triangles | Sharp turn of the brow bar (KOTOR 36.2) | Rougher than both KOTOR and viewer 2: brow / glabella / forehead / upper lid | Bags deeper than KOTOR | Pad over KOTOR's | Crease at the top of the nose sharper than viewer 2 | Crease sharper than KOTOR | Folds under the brow |
|---|---|---|---|---|---|---|---|---|---|---|
| Viewer 2 | 3.61 | 14 | | 19.6 | 0 / 0 / 0 / 0 | 6 | 3 | 0 | 3 | 0 |
| `tl4` | 1.28 | 54 | 0 | 21.5 | 7 / 1 / 1 / 3 | 8 | 0 | 20 | 9 | 6 |
| **`tl5`** | **1.32** | **54** | **0** | **22.7** | **8 / 1 / 0 / 2** | **6** | **0** | **11** | **7** | **0** |

`tl5` removes every fold under the brow and brings the crease back to 11 heads, below round 2's 12. It is also better on the bags (6 heads against 8), the brow bar (22.7 degrees against 21.5), and the roughness of the forehead and the upper lid. The inverted V over the nose is over KOTOR's by 2 mm on 11 heads, against 13. Its gap is worse by 0.04 mm, and one more head fails the brow's roughness (8 against 7). Crease rises over 45 degrees remain on 17 heads, against 13 for `tl4`.

**`tl4` stays the best set by the brief's rule**, because `tl5` is worse on two rows: the gap and the brow's roughness. `tl5` is the alternative for David. It trades 0.04 mm of gap and one rough brow for no folds and 9 fewer creased heads.

#### Pictures

The pictures are in `~/.claude/tools/likeness-fit-data/makehuman_test/top/r5/`:
- `folds_sheet.jpg` shows KOTOR, `tl4` and `tl5` on 4 of the 6 heads that folded (mod_hp_pfha01, mod_hp_pfhb02, n_daraalah and old_b_m). It has a close-up of the inner corner of the eye and a view at three quarters, in clay with the lid pieces hidden. On mod_hp_pfha01 and mod_hp_pfhb02, `tl4`'s inner brow casts a dark ledge over the inner corner, and `tl5`'s runs down to the lid as a smooth slope.
- `crease_sheet.jpg` shows the top of the nose from the front on mod_hp_pfha01, n_daraalah, n_dodonnah and old_b_f. On mod_hp_pfha01, `tl4`'s dark vertical crease beside the bridge is softer with `tl5`. On the other three heads the difference is small at this size.

#### What is open after round 5

1. **The ends of "Hollow under the inner brow".** The faired slider no longer folds on the solved heads, but it still folds at the far end of its range. A brow brought 7 to 8 mm forward over the held opening needs the lid to come with it. That is the lid thickness question again (the lid lift, a decision for David).
2. **The crease on 7 heads** stays sharper than KOTOR's at every guard strength.
3. **`tl4` against `tl5`**, which is David's decision.
4. Everything round 4 left open: the hard brow bar, pmha01's pad, the nose's top and the lid lift.

### Handoff for the top of the face

The top of the face ran five rounds overnight on 2026-11-26. This is where a new conversation picks it up.
- **The sets.** `tl4` is the best set by the brief's rule. `tl5` is `tl4` with "Hollow under the inner brow" faired and a guard that also checks folds and the crease. Both are in the test stack on port 8786 (`python3 -m http.server 8786 --bind 127.0.0.1 -d ~/.claude/tools/likeness-fit/hq/parallel/toptest/served`). Open them with `topset=tl4&values=values_tl4_guard.json` or `topset=tl5&values=values_tl5_guard.json`. David's viewer on port 8765 is unchanged.
- **The state for the HQ** is the top of `~/.claude/tools/likeness-fit-data/makehuman_test/top/digest.md`, "For David, in the morning".
- **How to rebuild `tl5`.** Run `top_reshape.py tl4 tl5f14 "Hollow under the inner brow"` with `FAIR_MM=14`. Then take the slider's range from a free solve (`FREE=1 top_run.sh`) plus 15% on each side. Then run `top_guard.sh` with `ZONES=1`, `OWN=<viewer 2's build>`, `ZS=<zone landmarks>`, round 4's `PIN`, `GUARD` and `WIDE`, and the strengths `0,100,100c3000,1000,1000c30000`. The exact commands are in round 5's scratchpad (`final/`, `guard_tl5.json`).
- **Traps.**
  - Builds of `mhbuild.mjs` with `JOBS` start every slider at rest, the nose's and the jaw's too, unless `JOBS_SOLVED=1` is set.
  - Eight solves in parallel take about 35 minutes, and one of them hung once. Run four at a time.
  - The fold reading (`fold.py`) is not part of the ends test (`top_add.py`'s repair). A slider can pass its ends test and still fold the skin. Read `fold.py` at each new slider's ends.
  - The crease reading's KOTOR value comes from KOTOR's smoothed facets, and it ranges from 14 to 138 degrees. It is a loose yardstick.
- **Next.** David chooses between `tl4` and `tl5`. Then the lid lift should be decided, because it is what the hollow under the inner brow and pmha01's pad both wait for.

## The jaw (2026-11-26)

David asked to port the jaw, the chin, the underside and the neck to the same method. The jaw's set is `v4zi`, viewer 2's default since 2026-11-24, with 37 named sliders and a fixed base (`kjk-jaw-v4-2026-11-24.md`). Its presets were solved on the old start shapes.

### Where things are

- The scripts are `jaw_lib.py`, `jaw_solve.py`, `jaw_add.py`, `jaw_run.sh` and `jaw_faults.py` in `makehuman_test/`.
- The test stack is `~/.claude/tools/likeness-fit/hq/parallel/jawtest/served`, on port 8782. Its page scripts are a copy of today's viewer 2 in `hq/jawtest-src/viewer2/`, with the changes in `jaw_viewer2_sliders.patch`. Its own files are in `hq/parallel/jawtest/data/web/jawtest/`. David's viewer on port 8765 is unchanged.
- The test page takes four options. `?mh=chin,neck` shows MakeHuman's chin and neck tabs. `?jawset=<name>` loads a jaw set from the `jawtest` folder. `?values=<file>` replaces each head's preset values of the sliders the file names. `?tab=jaw` opens the jaw's tab.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/jaw/`. The working files are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/1f189989-684c-4ab5-bdcf-f8f164a27930/scratchpad/jaw/`.

### The targets and the line-up

The targets are those the jaw's version 4 sets were fitted to: each head's free fit, from `design_h5_3.npz` in `jaw_v4_scratch`. They lie on our merged vertices and on the 241 new vertices of the jaw's finer triangles, in the head frame. Only the vertices of the jaw's six parts are read: the chin, the jaw to the cheek, the back of the jaw, under the chin, under the jaw and the neck (`coverage_targets.json`).

Each head built on the shared base is lined up on today's build of the same head with the old start shapes, on the forehead, the brows, around the eyes and the cheeks. The jaw's own design build cannot serve, because the top of the face changed after the jaw was made. On the jaw, today's build lies within 0.1 mm of the design's own prediction.

The line-up only tilts the head forward or back and shifts it up, down, forward or back. A free turn first gave worse numbers. It rolled the shared base's symmetric jaw sideways to follow each KOTOR head's lopsided upper face, and that left about 1 mm of sideways leftover on every part that no symmetric slider can carry. With the tilt only, the same solved values read 1.44 mm instead of 1.51 mm.

A slider that moves the whole head would seem to move the jaw for nothing, because the head is lined up on the face again. So each slider's movement loses the turn and shift that best explain its movement of the face skin used for lining up. The solve also prints how much the solved values change the shape of that face skin.

### Results

The yardstick is the median over the 57 heads of each head's mean distance from its target, in mm.

| Set | Whole jaw | Chin | Jaw to cheek | Back of the jaw | Under the chin | Under the jaw | Neck | Values at a limit (median) |
|---|---|---|---|---|---|---|---|---|
| Today, with the old start shapes | 0.59 | 0.31 | 0.50 | 0.64 | 0.59 | 0.76 | 0.88 | — |
| Today's values on the shared base | 6.02 | 4.25 | 5.35 | 8.35 | 5.11 | 6.39 | 10.35 | — |
| Our 37 jaw sliders, solved | 2.30 | 2.23 | 1.85 | 5.13 | 1.24 | 1.64 | 4.55 | 9 of 37 |
| MakeHuman's chin (8) and neck (10), solved | 2.63 | 1.92 | 3.10 | 5.41 | 1.90 | 2.53 | 4.28 | 3 of 18 |
| Both, 55 sliders | 1.40 | 0.95 | 1.26 | 3.49 | 0.93 | 1.12 | 2.39 | 4 of 55 |
| Both, with our ranges lifted | 1.33 | 0.95 | 1.25 | 3.19 | 0.88 | 1.10 | 2.28 | 1 of 55 |
| Both, a shared base and 6 local sliders (`jl3`) | 1.15 | 0.77 | 1.09 | 2.43 | 0.85 | 1.03 | 2.11 | 4 of 61 |
| Both, a shared base and 9 local sliders (`jl4`) | 1.13 | 0.74 | 1.08 | 2.35 | 0.82 | 1.00 | 1.99 | 3 of 64 |

What the table says:
- The old start shapes carried most of the jaw. Today's values on the shared base sit 6 mm from the targets, and 10 mm on the neck.
- Neither set reaches the jaw alone. Ours and MakeHuman's together come to 1.40 mm.
- Widening our ranges buys only 0.07 mm. So what is missing is shapes, not range.
- The local sliders bring the jaw to 1.15 mm. A second slider in the back of the jaw, the neck and the jaw to the cheek buys only 0.02 mm more, so `jl3` is the set kept. Local sliders stall here, as the jaw's own note found for its handles.

**MakeHuman's head shape sliders were tried and left out.** With them the jaw comes to 0.98 mm. But the solved values then change the shape of the forehead, the brows, the skin around the eyes and the cheeks by 2.8 mm on a typical head, and by 5.1 mm at worst. Those belong to other features. The head shape sliders belong to the work on the head outside the features (step 8).

### The local sliders

`jaw_add.py` makes them as `nose_add.py`'s parts mode made the nose's, with the rules of version 4:
- The leftover's mean over the heads becomes a fixed base, "Jaw shared base". It is 2.8 mm at its largest point.
- Inside each of the six parts, the first pattern of what is left becomes a slider. A part's support is its own skin, faded over 10 mm measured along the skin.
- The leftover is known only on the parts' skin. The movement is carried onto the skin around (behind the jaw and round the neck) by smooth filling, made symmetric and smoothed. It is held at zero on the rest of the face, the mouth and the ears.
- Each slider fades over at least 2.5 times its largest movement on any head. The first set faded over 10 mm only, and the back of the jaw, which moves up to 7 mm, turned 49 triangles on 8 heads under the ear.
- The ranges come from a solve without limits, plus 15% on each side. Then the ends are repaired as `fix_ends.py` does.

The six sliders still carry pattern names, such as "Neck pattern 1", because nobody has named what they do yet.

The neck's slider is large. The heads ask for -31 to +22 mm, and the median head for 6.7 mm. It moves the front of the neck up or down, which looks like the angle at which each KOTOR neck leaves the face. The old start shapes carried that angle. Its extremes include two short neck stubs (comm_b_m and n_admoffh) but also full necks (Terena Adare, Jolee, Kreia and pmha02).

### Faults and pictures

`jaw_faults.py` reads the jaw's skin and the skin within 15 mm of it on all 57 heads.
- Ours and MakeHuman's, solved, turn no triangle. One head creases by more than 45 degrees.
- `jl3` turns 9 triangles on 3 heads. Terena Adare turns 7 under the side of the chin, pmba01 1 there, and comm_b_m 1 behind the jaw. Seven heads crease by more than 45 degrees.

The sheets `jl3_sheet_1.png` and `jl3_sheet_2.png` in the lasting folder put KOTOR next to `jl3` for eight heads, at three quarters, in profile and from below. `below_cmp.png` shows the same heads from below in four versions: KOTOR, today with the old start shapes, the shared base before the local sliders, and `jl3`.
- At three quarters and in profile, the chin, the jaw line and the underside follow KOTOR's on all eight heads.
- From below, the bumps along the seam between the underside and the neck on pmha02 and pmha04 were already there today. The local sliders do not add bumps on six of the eight heads.
- Terena Adare gets a new crumple under the jaw, where the faults reading found the turned triangles.
- Bastila's neck has a small lump at its lower edge.

In the viewer: `http://127.0.0.1:8782/viewer2/index.html?head=pmha02&hair=none&mh=chin,neck&jawset=jl3&values=values_jl3.json&tab=jaw`. The jaw's tab holds our 37 sliders and the six local ones in group "Local". MakeHuman's chin and neck have their own tabs. Heads built on the shared base no longer sit where KOTOR's heads sit, so the comparison with KOTOR in the viewer is not lined up.

### What is open on the jaw

1. **The shared part on the back of the jaw and the neck.** After `jl3`, what every head shares is still 1.6 mm on the back of the jaw and 1.0 mm on the neck. It was 3.0 and 1.6 mm before. The back of the jaw is a band of only 14 of our vertices, and the smoothing takes most of its shared base away. This is the largest open part of the jaw.
2. **Terena Adare's crumple** under the side of the chin. It is likely a stack of sliders, as her nose was. If so, the fix is the same guard in the solve.
3. **Names.** The six local sliders need names from what they move, after David has played with them.
4. **David's play.** Nobody has played with `jl3` yet, and nobody has judged its likeness on the pictures.
5. **The bar's readings** of the jaw's note (the chin's corner angle, the jaw edge's sharp turn, pfhc02's throat front) have not been read on the shared base.
6. **The neck's angle.** If the neck's slider is the neck's angle, it may belong to the construction that plugs the face into the neck, and not to the jaw.

## The jaw, second session (2026-11-26 night)

David found `jl3` still too far from the targets and asked to keep iterating. The jaw now reaches 0.60 mm from the shared base with the set `jn3`, level with today's build on the old start shapes (0.59 mm).

### What held the jaw back, and the fixes

Each fix below was found by a measurement, in this order.

1. **The processing threw the leftover away.** With the exact patterns of the leftover, one per part would reach 0.90 mm, two 0.70 mm and four 0.56 mm. `jl3` reached 1.15 mm. Two steps lost most of it:
   - The mirror paired the nearest vertex. Our shared base is itself lopsided by about 4 mm on the back of the jaw and the neck, so it paired the wrong vertices there. The sliders are now mirrored through MakeHuman's own vertex pairs, which are exact.
   - The smoothing ran over the parts' own skin. It now runs only off the parts.
2. **The fixed base must be lopsided.** Part of what every head shares corrects the shared base's own lopsidedness. "Jaw shared base" is no longer made symmetric. It is not a slider.
3. **The base broke the fade rule.** The base moves up to 5.3 mm next to the ears but faded over 6 mm, and it folded the skin below the ear on 32 heads. Its fade now follows its own largest movement, as the sliders' do.
4. **Every KOTOR head is a little lopsided.** On its own, the lopsided part of each head's leftover is 0.57 mm. No symmetric slider can carry it, and symmetric sliders stop at 0.77 mm at best. The old start shapes carried it. MakeHuman's asymmetry tab carries it.
   - With all 31 asymmetry sliders the jaw reaches 0.70 mm, but they also move the ear (Ear 3, up to 10 mm), the side of the skull (Temple 1 and 2) and the mouth (0.3 mm on a typical head).
   - The three jaw ones alone, "Jaw 1 to 3 (left / right)", give 0.77 mm against 0.75 mm with all of them. Only those three are kept (`MH_KEEP=mh_asym:Jaw`).
5. **The solve's line-up and the readings' line-up disagreed** for lopsided sliders. The solve took a full turn out of each slider's movement, while the line-up allows only a tilt. The solve now takes out only the tilt and the shift. It also holds the face skin used for lining up still (`FACE_W`). The solved values change that skin by 0.02 mm.
6. **The hold was too wide.** The whole "ears and sides" zone, and the skin behind the neck that the parts call "rest of the face", were held still. The old start shapes moved them by 9.5 mm on a typical head. `STILL=narrow` now holds only the face's own skin, the mouth and the ear above the jaw line.
7. **More local sliders, in rounds.** Round 1 makes four sliders per part from the base solve's leftover. Round 2 adds four on the back of the jaw and four on the neck, made from round 1's leftover. Round 3 adds two each on the chin, the jaw to the cheek, under the chin and under the jaw, and four more on the neck. Each round mines the leftover of the full solve before it (`ROUND`, `BASE` and `JAWSET` in `jaw_chain.sh`).
8. **A roughness guard in the solve** (`BEND=3`) keeps each head's summed movement smooth. It halves the heads with creases over 45 degrees for 0.03 mm.

Tried and dropped:
- A stronger guard at the fold places (`BEND_AT`). It costs 0.15 to 1.0 mm and the folds stay.
- Smoothing every slider at the fold places (`FAULTS`). It removes the folds but costs 0.4 to 1.3 mm on the back of the jaw.
- Leaving out MakeHuman's neck "Position (back / forward)" and chin "Bones", the two sliders that shear the folding triangle most. The other sliders take over and fold the same place.
- A ring of skin around the jaw with the old start shapes' build as its target (`RING`). That skin sits 6.5 mm away from the shared base, and pulling it there folded 147 triangles on 35 heads.

### Results

| Set | Whole jaw | Chin | Jaw to cheek | Back of the jaw | Under the chin | Under the jaw | Neck |
|---|---|---|---|---|---|---|---|
| Today, with the old start shapes | 0.59 | 0.31 | 0.50 | 0.64 | 0.59 | 0.76 | 0.88 |
| `jl3`, the first port | 1.15 | 0.77 | 1.09 | 2.43 | 0.85 | 1.03 | 2.11 |
| `jn1`, round 1 with every fix | 0.72 | 0.42 | 0.72 | 1.43 | 0.48 | 0.66 | 1.42 |
| `jn2`, round 2 | 0.64 | 0.39 | 0.65 | 1.22 | 0.46 | 0.64 | 1.19 |
| `jn3`, round 3 | **0.60** | 0.36 | 0.64 | 1.17 | 0.44 | 0.61 | 1.10 |

`jn3` has 85 jaw sliders: our 37, 44 local ones and 4 fixed bases. With MakeHuman's chin (8), neck (10) and three jaw asymmetry sliders, a head has 106 values in the jaw. Under the chin and under the jaw now come closer to the targets than today's build. The back of the jaw and the neck do not.

Turned triangles (`jaw_faultsplit.py`):

| Set | Below the ears | Elsewhere |
|---|---|---|
| Today, with the old start shapes | 56 on 17 heads | none |
| `jn1` | 48 on 25 heads | 5 on 1 head |
| `jn3` | 84 on 29 heads | 17 on 4 heads |

The folds below the ears sit in the same small area as today's, below the left ear, where the skin behind the jaw meets the side of the head. They are an old fault there, made worse. Elsewhere, Terena Adare folds 11 triangles under the middle of the chin, and pmba01, Kreia and Admoff fold 1 to 3 each.

The sheets `jn3_sheet_1.png` and `jn3_sheet_2.png` in `likeness-fit-data/makehuman_test/jaw/` show KOTOR, `jl3` and `jn3` on eight heads. `jn3` is smooth on seven of them, and its necks end nearer to where KOTOR's do. Bastila's lump at the lower edge of the neck is gone. Terena Adare still crumples under the left side of the jaw.

In the viewer: `http://127.0.0.1:8782/viewer2/index.html?head=pmha02&hair=none&mh=chin,neck,asym&jawset=jn3&values=values_jn3.json&tab=jaw`. Its builds match the measured heads exactly.

### The command

From `makehuman_test/`, with the scratch folder as S and the env `STILL=narrow MH=chin,neck,asym MH_KEEP=mh_asym:Jaw BEND=3 HOLD_FADE=6 SETS=jaw,mh_chin,mh_neck,mh_asym`:
1. `jaw_run.sh $S v4zi jaw,mh_chin,mh_neck,mh_asym`, then rename `r_v4zi` to `r_v4zi_asym`.
2. `BASE=r_v4zi_asym NPER="chin=4,jaw to cheek=4,back of the jaw=4,under the chin=4,under the jaw=4,neck=4" jaw_chain.sh $S jn1`.
3. `JAWSET=jn1 JAWDIR=<jawtest folder> ROUND=2 BASE=r_jn1 NPER="chin=0,jaw to cheek=0,back of the jaw=4,under the chin=0,under the jaw=0,neck=4" jaw_chain.sh $S jn2`.
4. `JAWSET=jn2 ROUND=3 BASE=r_jn2 NPER="chin=2,jaw to cheek=2,back of the jaw=0,under the chin=2,under the jaw=2,neck=4" jaw_chain.sh $S jn3`.

### MakeHuman's head shape with the face held still

Earlier, the head shape sliders were left out because they reshaped the face by 2.8 mm. With the face held still in the solve (`FACE_W`), they were tried again on `jn3`:

| Face hold | Whole jaw | Back of the jaw | Neck | Face skin's change | Turned below the ears | Turned elsewhere |
|---|---|---|---|---|---|---|
| Without the head shape sliders | 0.60 | 1.17 | 1.10 | 0.02 | 84 on 29 heads | 17 on 4 heads |
| 1 | 0.60 | 0.97 | 1.02 | 0.18 (worst 0.45) | 37 on 25 heads | none |
| 10 | 0.61 | 1.16 | 1.07 | 0.04 | 63 on 27 heads | 10 on 2 heads |
| 50 | 0.62 | 1.26 | 1.10 | 0.01 | 80 on 30 heads | 15 on 3 heads |

At weight 1, the head shape sliders halve the folds below the ears, to fewer than today's build has, and remove the others, Terena Adare's among them. But once the head's tilt and shift are taken out, they also reshape the side of the head by 2.9 mm and the skull by 3.0 mm on a typical head. They move the mouth by 0.48 mm on a typical head (2.7 mm at worst) and the nose by 0.27 mm. With the face held harder, the gain goes away. So the folds are fixed by moving the side of the head, which confirms that they belong to the head outside the features. This variant is in the viewer as `&mh=chin,neck,asym,head&jawset=jn3&values=values_jn3_head.json`, for David to judge. It is not the set kept.

### What is open on the jaw

1. **The skin below the ears.** It meets the back of the jaw, and nothing carries it since the start shapes went. The folds there and most of what is left on the back of the jaw come from it. This belongs to the head outside the features (step 8), not to more jaw sliders.
2. **Terena Adare's crumple** under the chin, likely a stack of sliders. The fix is a guard in the solve for that head, as for her nose.
3. **The slider count and names.** The 44 local sliders carry pattern names, and many of them hold little. David should play first. Then the set can be pruned to the sliders that matter, and the rest named.
4. **David's play and judgement of likeness**, the bar's readings, and the neck's angle, as listed for `jl3`.

## The neck's end held to KOTOR's body (2026-11-26)

David was happy with `jn3` and asked for one change. The end of the neck must stay in place, so that it meets KOTOR's body the same way on every head.

The end of the neck is the lower edge of our drawn mesh. Viewer 2 draws our neck down to a ring that runs about 158 mm below the eyes at the front and 112 mm below them at the back. Below it, the head mesh goes on into the body but is not drawn. On `jn3`, the sliders moved this edge by up to 29 mm between heads. The sliders of the other features moved it too: the skull and the face sliders moved it by up to 10.5 mm. In pictures with KOTOR's body on, the moved edge showed a dark patch of the body's inside in the V of Carth's collar.

The fix is a pin in viewer 2's build, so that it holds for every feature's sliders and not only the jaw's:
- Every slider's movement of a vertex is scaled by a weight. The weight is 0 on the edge and on the skin below it. It rises smoothly to 1 at 40 mm above the edge, measured along the skin. A fade of 25 mm made the lower neck crease more, so 40 mm is used.
- A fixed movement, the same for every head, puts the edge on the median of the 57 KOTOR necks, measured along our normal. It moves the skin by at most 8.3 mm and fades out above with the same weight.

The pin is `jaw/neck_pin_jn3.json`, made by `makehuman_test/neck_pin.py` from the edge's vertices (`likeness-fit-data/makehuman_test/jaw/neck_ring.npy`, read from viewer 2's mesh). The jaw's values were solved again with the pin in place (the test's set `jq1`, the same sliders as `jn3`).

| | `jn3` | `jn3` with the pin |
|---|---|---|
| Whole jaw (mm) | 0.60 | 0.65 |
| Neck part (mm) | 1.10 | 1.27 |
| The neck's edge, spread between heads | up to 29.4 mm | 0.000 mm |
| Turned triangles below the ears | 84 on 29 heads | 82 on 28 heads |
| Turned triangles elsewhere | 17 on 4 heads | 17 on 4 heads |
| Lower neck, crease rise over 30 degrees | 15 heads | 9 heads |

The neck part loses 0.17 mm, because the lowest 40 mm of the neck now move less. In pictures on the bodies of Carth and pmhc01, the dark V at the collar shrinks to a thin sliver. That sliver is left because our edge is rounded where KOTOR's runs down into the V.

### Folded into viewer 2

Since 2026-11-26, `jn3` with the pin is viewer 2's default jaw on `character-customisation`. Its files are `jaw/sliders_jn3.json`, `page_jn3`, `split_jn3`, `round_jn3`, `values_jn3` (each head's values of the jaw and the three MakeHuman tabs) and `neck_pin_jn3.json`. MakeHuman's chin (8 sliders), neck (10) and jaw asymmetry (3) are new tabs, from `mh/sliders_mh_chin.json`, `mh_neck` and `mh_asym`. Built on a copy of the viewer, the jaw's parts match the test's builds to within 0.013 mm on all 57 heads.

One mismatch is open. The jaw was solved and is read with each head lined up on its forehead, brows, eyes and cheeks as today's build with the old start shapes has them. The top of the face of round 5 (`tl5`), folded in the same day, moves that upper face by 3.25 mm on a typical head. Lined up on the new upper face, the same jaw reads 2.61 mm from its targets instead of 0.65 mm. The jaw's shape is the same. What changed is where it sits against the new forehead and eyes. The jaw and the top of the face need one common line-up, and the jaw's values should then be solved again against it.

## One jaw tab without doubles (2026-11-26)

David asked for one clean jaw tab, as the eyes and the brow have. Before, the jaw took four tabs with 102 sliders on the page: "Jaw and chin" (81 shown), "MakeHuman chin and jaw" (8), "MakeHuman neck" (10) and "MakeHuman jaw asymmetry" (3). Now it takes one tab, "Jaw and chin", with 100 sliders. Our 44 local pattern sliders, 17 jaw sliders, 13 chin sliders and 6 throat sliders come first. MakeHuman's chin and jaw (7), neck (10) and jaw asymmetry (3) follow inside the same tab, each under its own title. The pattern sliders are untouched.

### How the doubles were found

`makehuman_test/jaw_pairs.py` compares each named slider's movement with MakeHuman's movements on the skin. A pair that moves alike there counts as a double only if the solve without one of them reads as well. Each solve is `jaw_run.sh` with the pin (`STILL=narrow MH="chin,neck,asym&neckpin=r40" MH_KEEP=mh_asym:Jaw BEND=3`), and `MH_DROP` leaves a MakeHuman slider out. All readings are the jaw's parts on the 57 heads, lined up as `jn3` was. The baseline is `jq1`, which is `jn3` with the pin, at 0.65 mm with the worst head at 1.12 mm and the neck at 1.27 mm.

| Pair | Alike on our slider's skin (cosine) | Without ours | Without MakeHuman's | Kept |
|---|---|---|---|---|
| Chin width and MakeHuman chin "Width" | 0.86 | jaw to cheek 0.63 to 0.67 mm | whole 0.68 mm | both |
| Chin height and MakeHuman chin "Height" | 0.81 | whole 0.67 mm | worst head 2.53 mm | both |
| Chin projection and "Prominent" | 0.88 | worst head 1.47 mm | whole 0.67 mm | both |
| Neck side width and MakeHuman neck "Width" | 0.82 | neck 1.32 mm | neck 1.39 mm | both |
| Neck fullness and "Double" | 0.82 | neck up to 0.12 mm worse on 4 heads | neck up to 0.25 mm worse on 6 heads | both |
| Jaw corner back and "Bones" | R2 0.89 over all the skin | 0.65 mm, one head's neck 0.07 mm worse | back of the jaw 1.37 mm | "Bones" |
| Jaw line height and "Jaw drop" | R2 0.68 over all the skin | jaw to cheek 0.66 mm | 0.65 mm, no head worse by more than 0.04 mm | "Jaw line height" |

The first five pairs move the skin alike where both act, but MakeHuman's slider reaches further, or ours shapes a part that MakeHuman's does not. Without either one, some heads get worse. They are not doubles. Only two pairs are. Our "Jaw corner back" is removed, and MakeHuman's "Jaw drop" is hidden, because jc9 keeps it at 0 on every head.

### Results

The new set is `jc9`: `jn3` without "Jaw corner back", solved with "Jaw drop" left out.

| Reading | jn3 (jq1) | jc9 |
|---|---|---|
| Whole jaw, median of heads | 0.65 mm | 0.66 mm |
| Worst head | 1.12 mm | 1.12 mm |
| Chin, jaw to cheek, back of the jaw | 0.38, 0.63, 1.19 mm | 0.38, 0.64, 1.19 mm |
| Under the chin, under the jaw, neck | 0.46, 0.63, 1.27 mm | 0.47, 0.63, 1.28 mm |
| Heads worse by more than 0.02 mm | | 5, at most 0.044 mm (mod_jaesa) |
| Turned triangles | 99 on 29 heads | 98 on 29 heads |
| Lower neck, crease rise over 30 degrees | 9 heads | 8 heads |

The loss is 0.01 mm on the median and at most 0.044 mm on one head. On the six heads that lost most (mod_jaesa, mod_exile_canon, old_b_f, mod_layne, comm_b_f and pmha01), the pictures of KOTOR next to `jq1` and next to `jc9`, from the front, at 45 degrees and from the side, cannot be told apart. Since 2026-11-26 `jc9` is viewer 2's default, with the files `jaw/<kind>_jc9.json` and `neck_pin_jc9.json` (the same pin as `jn3`). The `jn3` files stay in the data folder for the scripts that read them.

## The skull, the cheeks and the back of the head (2026-11-26)

The brief is `../head-briefs/brief-mh-skull-2026-11-26.md`. David asked for the rough shape of the skull, the cheeks and the back of the head. What matters most to him is that the outline of the face seen from above follows KOTOR's, and that the skull stops bulging in unnatural places. The back of the skull only needs a rough shape. The set made here is `sk14`. It is MakeHuman's head shape (17 sliders) and cheek (8 sliders) tabs, a fixed base and 4 local sliders. David's verdict was to merge it: it is not amazing, but he does not want many more sliders. `sk15` has the same sliders as `sk14`, with each head's values solved again under a weaker hold (see "pmhc04's cheek from above"). Since 2026-11-26 `sk15` is viewer 2's default.

### Where things are

- The worktree is `.claude/worktrees/mh-skull`, on the branch `mh-skull`, cut from `character-customisation`. The scripts are `skull_*.py` and `skull_*.sh` in `crates/character_customisation/tools/python/makehuman_test/`. Run the Python ones from `~/.claude/tools/likeness-fit/` with `.venv/bin/python -I`.
  - `skull_lib.py` holds the loaders: KOTOR's raw meshes, the bald references, builds in the head frame, slicing, and a dense surface for closest points.
  - `skull_measure.py` takes the readings (the outline from above, the stand-off and bulges, the rough skull) on KOTOR's heads, on KOTOR's heads read against each other (`pairs`), or on a build folder.
  - `skull_report.py` turns readings into the tables below and prints the proofs with `PROOF=1`.
  - `skull_solve_masks.py` names the skin the skull solves and the skin it holds still, and the ears' flaps.
  - `skull_solve.py` solves the sets from the shared base. `skull_run.sh` builds the slider ends, solves and reads.
  - `skull_add.py` makes the fixed base and the local sliders. `skull_chain.sh` runs it, the free solve, the ranges and the final solve.
  - `skull_faults.py` reads turned triangles and creases. `skull_guard.py` is the solve guard. `skull_ends.py` is the ends test on the solved heads. `skull_rough.py` is the roughness reading. `skull_triage.py` asks triage.py's three questions on the skull.
  - `skull_pics.py` and `skull_endpics.py` draw the pictures.
- The test stack is `~/.claude/tools/likeness-fit/hq/parallel/skulltest/served`, on port 8788. Its page scripts are a copy of today's viewer 2 (with `jn3`, the neck pin and `tl5`) in `hq/skulltest-src/viewer2/`, with the changes in `skull_viewer2_sliders.patch`. Its own files are in `hq/parallel/skulltest/data/web/skulltest/`. David's viewer on port 8765 is unchanged.
- The page takes four options. `?mh=head,cheeks` shows MakeHuman's head shape and cheek tabs. `?skullset=<name>` loads the skull's fixed base and local sliders as the tab "Skull and cheeks". `?values=<file>,<file>` replaces each head's preset values of the sliders each file names. `?tab=<feature>` opens that tab.
- The lasting copies are in `~/.claude/tools/likeness-fit-data/makehuman_test/skull/`: the pictures, `digest.md`, and in `values/` the set's files, its values and the readings. The working files are in this conversation's scratchpad, `/private/tmp/claude-501/-Users-david-perso-kjk/e62c84ea-1454-49db-9709-5efa9beaf570/scratchpad/sk/`.

### The targets and the hair

The target of a head is KOTOR's own surface, read point to plane. Each of our vertices is pulled along KOTOR's normal at its closest point on KOTOR's skin, and the closest points are found again after each of three rounds. A match counts only within 12 mm and where KOTOR's normal is within 60 degrees of ours. Without that rule, the skin under the jaw's corner matched the side of KOTOR's jaw, and the fixed base peaked at 13.8 mm there.

- On the 36 heads whose skull shows, KOTOR's surface is its raw mesh (`jaw_v4_scratch/k0`). Our builds share its frame, so nothing is lined up.
- On the 21 haired heads, KOTOR's surface is the bald reference of decision 71. It lies on KOTOR's raw skin within 0.15 mm at the median on its real part. Its filled skull counts 0.2 in the solve, because the fill is 3 to 6 mm off a real skull. KOTOR's hair is never a target.

**Where today's bulges come from.** David thought part of them came from fitting the skull to KOTOR's hair. The measurements say:
1. **The shared base is the main source.** Today's skull above the ears is 8.4 mm wider than KOTOR's at the median, where KOTOR's own spread is 8.5 mm. With the old "Throat and skull" and "Cheekbones and cheeks" values set to 0, it is 12.7 mm wider. So the base itself is too wide, and the old skull sliders take back only about 4 mm. The base stands 7 to 10 mm outside KOTOR's skin at the temples, over the ears and on the back of the head.
2. **The hair made the old fits bulge, but today's heads no longer use them.** On the haired heads, the old start shapes stand about 9 mm outside the bald skull at the side, the top and the back. Today's heads are built on the shared base without the start shapes, so the hair no longer reaches them.
3. **The skin below the ears** stands 3.3 mm outside KOTOR's skin on today's heads. My first message to the HQ said 10 mm. That figure read our ear lobe as skin, and the bulge reading now leaves the ears' flaps out.

So the answer was to give the filled skull a low weight, the hair none, and let MakeHuman's smooth shapes plus a few local sliders follow the skin KOTOR really models. Fitting to the fill at full weight was not tried.

### The measures and their proof

Each measure was proved on KOTOR's 57 heads before it was used on ours.

1. **The outline from above** (`skull_measure.py`). Planes at six heights cut both meshes: the brow (12 mm over the eyes' line), the eyes, the cheekbone (35% of the way down to the nose's base), the nose's base, the mouth and the jaw (halfway from the mouth to the chin's underside). The heights come from each KOTOR head's middle profile. On each plane, rays every 2 degrees from a point 40 mm behind the eyes find the outermost skin, from the front round each side until KOTOR's skin passes 80 mm behind the eyes, which is in front of the ear's root. The gap is the difference of the radii, in three parts: the front (within 25 degrees of straight ahead), the corner (25 to 60 degrees, which holds the cheekbones on the lower planes) and the side. On the eyes' plane only the side is read, because the front and the corner cross the eye's opening. The proof:
   - The same skin read twice, as the raw mesh and as the bald reference, differs by 0.23 mm at the median on the 21 haired heads.
   - A KOTOR head lies 1.60 mm from its nearest other KOTOR head at the median, from 0.80 to 3.60 mm. So the measure separates heads that differ by 7 times its own noise.
   - The old start shapes, which were fitted to each KOTOR head, find their own KOTOR outline nearest on 53 of the 57 heads. Today's heads find it on 7.
   - A plane fails when the build's gap there is larger than the gap from its KOTOR head to the nearest other KOTOR head. The build then looks more like another head than its own.
2. **Bulges.** At points every 3 mm over five regions (the temples, the side over the ear, the top, the back, and the skin below the ear behind the jaw), the stand-off is how far our skin stands outside KOTOR's along KOTOR's normal. "Out" is its 95th percentile. "Bulge" is the 95th percentile of the stand-off minus its own mean within 40 mm, which leaves out a skull that is only too large. The marks are the 95th percentile of each KOTOR head read against its nearest other KOTOR head. A build fails a region where it stands out more than all but the three most different pairs of real heads. Filled skin gets 4 mm more. A first version read the skin's local height over its mean within 25 mm. It failed its proof: KOTOR's own facet edges read as bumps, and our smooth skulls read smooth while they visibly ballooned. The proof of the version kept: it flags 39 of today's heads and 17 of the old start shapes, and the pictures show the same bulges.
3. **The rough skull**: the width above the ears (45 to 90 mm over the eyes), the length, the height of the top and the slope of the back, against KOTOR's spread over the 57 heads (8.5, 8.8, 8.1 mm and 6.7 degrees). The marks are loose, one spread.
4. **Faults** (`skull_faults.py`): turned triangles and crease rises over 45 degrees against the same head with the skull's sets at rest, on the viewer's own mesh, below the ears, on the ear's flap and elsewhere.
5. **Roughness** (`skull_rough.py`), added after the first pictures. Each vertex's height over the skin smoothed over about 4 mm, minus that height smoothed over about 10 mm, as an RMS per region. A head is rougher than another by 1.5 times and at least 0.3 mm. The floor comes from the pictures: MakeHuman's smooth cheek reads 0.27 mm and the lumpy cheeks of `sk6` read 0.39 mm. The proof: today and MakeHuman alone read the same, and `sk6`, which showed lumps, reads rougher on the cheek on 24 heads.

### Results

The figures are medians over the 57 heads. "Corner and side" is the mean gap of the outline's corners and sides over the six planes, which is the part the skull's sliders own. The front of the lower planes is the nose's, the mouth's and the chin's.

| Build | Corner and side (mm) | Whole outline (mm) | Own KOTOR outline nearest (of 57) | Heads failing a bulge region | Skull width against KOTOR (mm) | Skull length against KOTOR (mm) | Turned triangles | Rougher than MakeHuman alone |
|---|---|---|---|---|---|---|---|---|
| Today's viewer 2 | 3.12 | 3.06 | 7 | 39 | +8.4 | -2.5 | none | none |
| The old start shapes, which a player never gets | 1.32 | 1.49 | 53 | 17 | +0.6 | +0.3 | not comparable | 1 cheek |
| MakeHuman's head shape and cheeks alone, solved | 1.98 | 2.48 | 22 | 13 | +6.3 | -8.4 | 7 on 3 heads | |
| `sk14`, guarded | 1.88 | 2.29 | 29 | 11 | +2.5 | -8.1 | none | 1 cheek, 3 sides over the ear |
| **`sk15`, guarded at four holds, on `jc9`** | **1.66** | **2.16** | **32** | **10** | **+2.4** | **-7.6** | **none** | **1 cheek, 2 sides over the ear** |

The outline per plane, for the corners and sides, in mm (front / corner / side; signed, positive is ours outside KOTOR's):

| Plane | Today | MakeHuman alone | `sk14` | `sk14`, signed corner / side | Heads failing on the corner and side, today / `sk14` |
|---|---|---|---|---|---|
| Brow | 1.61 / 1.19 / 3.04 | 1.68 / 1.30 / 1.74 | 1.68 / 1.21 / 1.08 | -0.76 / -0.10 | 42 / 16 |
| Eyes (side only) | 3.57 | 1.68 | 1.25 | +0.51 | 47 / 19 |
| Cheekbone | 2.94 / 1.81 / 4.04 | 2.98 / 1.61 / 1.48 | 2.94 / 1.40 / 1.50 | -1.08 / +0.32 | 51 / 31 |
| Nose base | 2.24 / 3.61 / 4.07 | 2.05 / 2.18 / 2.17 | 2.03 / 1.91 / 1.24 | +1.36 / +0.77 | 54 / 38 |
| Mouth | 3.78 / 3.34 / 2.83 | 3.79 / 2.30 / 1.69 | 3.77 / 2.81 / 2.12 | +1.39 / +1.82 | 52 / 45 |
| Jaw | 2.52 / 1.57 / 2.77 | 2.50 / 1.45 / 3.20 | 2.50 / 1.50 / 2.87 | +0.67 / +2.37 | 32 / 32 |

The stand-off per region on real skin, median over the heads of "out" and "bulge" (mm):

| Region | Today | MakeHuman alone | `sk14` | Mark (out / bulge) |
|---|---|---|---|---|
| Temple | 6.9 / 2.9 | 4.3 / 2.3 | 2.2 / 2.2 | 7.2 / 5.2 |
| Side over the ear | 8.8 / 4.0 | 5.9 / 3.5 | 4.2 / 3.4 | 10.2 / 5.3 |
| Top | 4.3 / 3.1 | 2.1 / 2.7 | 2.1 / 2.9 | 19.6 / 9.1 |
| Back | 10.8 / 3.3 | 4.5 / 3.4 | 4.6 / 3.2 | 16.6 / 6.0 |
| Below the ear | 3.3 / 1.5 | 0.5 / 1.5 | 2.5 / 2.0 | 8.6 / 6.5 |

What the table says:
- MakeHuman's head shape and cheek sliders alone, solved from the shared base with the face held, take away most of today's balloon. The heads failing a bulge region fall from 39 to 13, and the sides of the brow, eyes and cheekbone planes come from 3.0 to 4.0 mm to 1.5 to 1.7 mm.
- The fixed base and four local sliders take the corners and sides from 1.98 to 1.88 mm, the skull's width from +6.3 to +2.5 mm, and the temples' stand-off from 4.3 to 2.2 mm. The side of the brow plane comes to 1.08 mm, the eyes' to 1.25 mm and the nose base's to 1.24 mm.
- The sides of the mouth and jaw planes stay about 2 mm too wide with every set. 92 to 100% of that outline lies on the jaw's held skin (the jaw's parts of `jn3`), so it belongs to the jaw, not to the skull.
- The old start shapes still read best on the outline (1.32 mm), because each was each head's own fit. A player never gets them.
- The skull is 8 mm shorter than KOTOR's at the median with MakeHuman and with `sk14`, within KOTOR's spread of 8.8 mm. The back of the head was left to MakeHuman's sliders, as David asked.

### The sliders

The set is `sk14`: MakeHuman's head shape tab (17), its cheek tab (8, each left and right pair solved as one value), a fixed base "Skull shared base", and four local sliders. Each local slider's high end moves its part outward, at 1 mm per unit at its largest point. Ranges come from a free solve plus 15% on each side.

| Slider | Range (mm) | Median value over the heads (mm) | Fade from the held skin (mm) |
|---|---|---|---|
| Cheekbone | -11.5 to 10.9 | 2.5 | 30 |
| Lower cheek | -15.2 to 2.5 | 5.8 | 43 |
| Temple | -9.5 to 14.5 | 3.4 | 38 |
| Side of the face | -22.1 to 2.8 | 9.2 | 62 |

How they are made (`skull_add.py`), each step found on the way:
- **The leftover** is each head's gap to KOTOR's surface after MakeHuman's solve, along KOTOR's normal, smoothed over 8 mm. Its weighted mean over the heads is the fixed base. It is not made symmetric, because part of it corrects the shared base's own lopsidedness. Inside each part, the first pattern of what is left over the heads becomes a slider.
- **The ears' flaps** follow the affine map that best carries their root ring. Filled vertex by vertex, as a smooth movement, the flap sheared between the skin in front of the ear and behind it, and 106 triangles turned below the ears on 54 heads (`sk1`). Moved as one piece, the root sheared where the ring stretched. The skin within 8 mm of the ring is not solved either, because its target there was KOTOR's ear: "Side of the face" chased it to 14.6 mm and sank the ear into the skin (`sk4`).
- **The fade and the fairing.** Each movement fades off the held skin over at least 2.5 times its largest movement, now taken from its final range. Then it is faired by the bend penalty of version 4, solving (I + 196 L) m' = m with the held skin at zero (`FAIR_MM=14`). Fairing before the fade left the held zones' jagged edges in the cheek as streaks, and 24 cheeks read lumpy (`sk6`). The skin round each ear is faired again with the flap in place.
- **Only outward skin.** The fairing carried movement into the throat's lining, which joins the neck's skin, and turned 38 triangles on 31 heads (`sk10`). Movements now stay on skin facing away from the head's long axis.
- **The ends repair** runs on the shared base and on the solved heads that creased at an end (`REPAIR_ON`).
- **"Below the ear" was dropped.** Its range reached -34 to +25 mm, 98% of its movement lay off its part, and at both ends it turned 6 to 7 triangles on the shared base. Without it the outline and the bulges are the same (1.88 mm, 11 heads against 9). MakeHuman's sliders alone bring the skin below the ear within 0.5 mm of KOTOR's.

**The solve** (`skull_solve.py`) holds the nose, the brows, the skin round the eyes, the forehead within 45 mm of the middle, the mouth, the chin, the jaw's parts and the neck. Their movement counts 10 times the gap (`HOLD_W`). The held skin moves 0.19 mm at the median. **The guard** (`skull_guard.py`) gives each head the weakest hold (10, 100 or 1,000) at which it turns no triangle and raises no crease over 45 degrees. 50 heads keep the free solve and 7 take 100. The folds it removes sit in the finer skin under the lower lids, and come from MakeHuman's head shape sliders stacked: no single slider makes them.

### Faults and pictures

- **Turned triangles and creases** (`skull_faults.py`, against the same head with the skull's sets at rest): `sk14` with the guard turns none and raises no crease over 45 degrees, below the ears, on the ears or elsewhere, on all 57 heads.
- **The ends test** (`skull_ends.py`): each local slider at both ends on every solved head turns no triangle and raises no crease over 45 degrees. The median rise is 8 to 17 degrees. On the plain shared base, where a player starts, the worst crease at any end is 22 degrees and no triangle turns.
- **Roughness** (`skull_rough.py`): rougher than MakeHuman alone on 1 cheek and on 3 sides over the ear, by the rule above. Today: none.

The pictures are in `~/.claude/tools/likeness-fit-data/makehuman_test/skull/`:
- `sheet_1.jpg` to `sheet_4.jpg`: pmha01, pmha02, pmha04, pmha05, pmha06, Bastila, Jolee and pfhc02 with the hair off, in clay, from the front, at three quarters, in profile, from the back and from above. The rows are KOTOR (the bald reference on haired heads), today, MakeHuman alone and `sk15`. The panel on the left draws the six outlines from above, KOTOR in black, today in red and `sk15` in blue.
- `pmhc04_from_above.jpg`: pmhc04's six cuts from above, KOTOR, today, `sk14` and `sk15`. `pmhc04_clay.jpg`: pmhc04 in clay, KOTOR, today and `sk15`.
- `standoff_1.jpg` and `standoff_2.jpg`: the same heads, today and `sk15`, coloured by how far the skin stands outside KOTOR's (red) or inside it (blue), 0 to 8 mm.
- `diag_today_1.jpg`, `diag_today_2.jpg` and `diag_oldfit.jpg`: the diagnosis, today's heads and the old fits on haired heads.
- `ends_pmha02_pfha05.jpg`: each local slider at its low end, at the head's value and at its high end on pmha02 and pfha05.

What they show:
- Today's heads have narrow temples and a back that balloons wider than the face, like a light bulb. `sk14` takes the bulb away: the temples fill and the sides run flatter toward the back, as KOTOR's do.
- On Bastila, today's skull narrows at the temples and widens above them. `sk14` is rounder and more even, like the bald reference.
- The cheeks of `sk14` are smooth, with a soft hollow under the cheekbone where KOTOR's low-poly heads have one.

In the viewer, `sk15` is the default: `http://127.0.0.1:8765/viewer2/index.html?head=pmha02&hair=none`, tab "Skull and cheeks". The test stack on port 8788 now serves the same page. The test-only options `?mh=`, `?skullset=`, `?values=` and `?tab=` are gone with it. `skull_viewer2_sliders.patch` keeps them for the record, and `skull_run.sh` builds on the default with `SKULL_QUERY=""` and the sets `mh_head,mh_cheeks,skull`.

### What was tried and dropped

- A bulge reading from the skin's own bending (its height over its mean within 25 mm). KOTOR's facet edges read as bumps, and our ballooning skulls read smooth.
- Scaling the faired fixed base back to the heads' mean leftover (`sk11`). "Lower cheek" then asked for -32 mm and 66 triangles turned on 42 heads.
- Smoothing the leftover only (`sk1` to `sk6`): the movements kept the held zones' edges and read lumpy.
- The guard at strengths 100 and 1,000 for every head: it costs 0.3 to 0.7 mm of gap.

### pmhc04's cheek from above

David found that pmhc04's cheek reads very wrong from above. `pmhc04_from_above.jpg` draws its six cuts, one panel each, with KOTOR in black, today in blue, `sk14` in red and `sk15` in green. `skull_cuts.py` gives the gap per cut, side and part, as our outline's radius minus KOTOR's (positive: ours stands outside). The character's left is on the right of each panel.

With `sk14`, the cheekbone cut was right, within 0.7 mm on average. The fault was the lower cheek. At the nose base cut (55 mm under the eyes), the lower cheek's corner stood 3.5 mm outside KOTOR's on the left and 3.0 mm on the right, up to 4.6 mm. At the mouth cut (67 mm under the eyes), the corner stood 5.4 mm out on the left and 4.4 mm on the right, up to 6.8 mm. At the jaw cut, the whole outline stood 2.8 to 4.3 mm out. KOTOR's pmhc04 has a hollow, gaunt lower cheek that runs straight down from the cheekbone, and ours bulged there.

No slider was at a range end. "Lower cheek" was at -11.1 mm of its -15.2 mm. The cause was the hold. MakeHuman's cheek sliders ("Volume", "Inner" and "Bones") also move the mouth's and the jaw's held skin. At a hold of 10, the solve stopped them before they took the cheek in. With the hold at 1, "Volume" and "Bones" reach -1, and the cheek comes in. Most of the mouth cut's corner is held skin of the jaw: 15 of its 18 rays land there.

The fix is a solve setting and adds no slider. The guard now tries a hold of 1 first, then 10, 100 and 1,000, and each head takes the weakest hold at which it turns no triangle and raises no crease over 45 degrees. 28 heads take 1, 22 take 10 and 7 take 100. pmhc04 takes 1. This is `sk15`.

On pmhc04 with `sk15`, the nose base cut's corner stands 2.0 mm out on the left and 1.3 mm on the right, and its side 0.7 mm. The mouth cut's corner stands 3.0 mm and 1.7 mm out, and its side 0.2 mm out and 0.5 mm in. The jaw cut stands 1.6 to 3.4 mm out. One ray at the ear's root on the right reads 10.8 mm, where the outline meets the ear. What is left has two causes. "Volume" and "Bones" sit at their -1 end on pmhc04. Solved up to 1.5 on pmhc04 alone, they take the nose base's corner to 1.5 and 0.7 mm and the mouth's to 2.3 and 1.0 mm. The rest is the jaw's held skin.

Over the 57 heads, `sk15` takes the corners and sides from 1.88 to 1.66 mm. 32 heads find their own KOTOR outline nearest, against 29. The heads failing a bulge region go from 11 to 10. The heads failing at the nose base's corner and side go from 38 to 28, and at the mouth's from 45 to 41. It turns no triangle, and each local slider's ends on every head turn none and raise no crease over 45 degrees. The cost is that the held skin moves 0.54 mm at the median on the 28 heads at a hold of 1, against 0.19 mm. Measured on the same solve on `jn3`, its p95 per zone stays under 1.9 mm on every head, except the jaw's skin on pmhc04 (3.8 mm, toward KOTOR's). Two vertices behind old_b_m's eye and one under mod_meetra's brow move 7 to 12 mm, and close-ups show no change, because they are hidden behind the eyeball.

`sk15` was solved on viewer 2's default jaw `jc9`. `sk14` was solved on `jn3`, and `jc9` moves its heads by up to 0.63 mm. Viewer 2's builds of pmhc04, pmha02 and Bastila match the measured builds of `sk15` to 0.0000 mm.

### MakeHuman's one-sided head shapes

Seven of MakeHuman's head shapes are one-sided: Inverted triangular, Diamond, Oval, Rectangular, Round, Triangular and Square. The page gave them a range from 0 to 1. The solve has always used them below 0 too, because the page extends them past their ends. With `sk15`, Round is below 0 on 41 heads, Diamond on 32, Square on 29 and Rectangular on 28. The builds are right, but a player could not set those values from the panel. So the earlier reading "at a limit on 31 to 37 heads" was wrong. Those sliders were below their low end of 0, not at their high end.

Each low end now comes from the heads' lowest value plus 15%. Diamond's is -0.93, Rectangular's -0.66, Triangular's -0.68 and Square's -0.88. At these ends, on every head, none of them turns a triangle or raises a crease over 45 degrees. Inverted triangular, Oval and Round keep their range from 0 to 1. At their low ends from the heads (-0.52, -0.40 and -1.10), they crease next to the eye on 16, 2 and 4 heads. The solve uses them down to -0.45, -0.35 and -0.96.

### What is still missing on the skull and the cheeks

**pmhc04's lower cheek.** With `sk15`, pmhc04's lower cheek still stands 1.3 to 2.0 mm outside KOTOR's at the nose base cut, and 1.7 to 3.0 mm at the mouth cut. MakeHuman's cheek "Volume" and "Bones" are at their -1 end on pmhc04. "Volume" is at an end on 3 heads, "Inner" on 9 and "Bones" on 6. Widening their ranges to 1.5, as the nose did with Width1, would gain about 0.6 mm on pmhc04. It costs no slider, only a solve, the guard and the ends test at -1.5. The rest is on the jaw's held skin, and the next point covers it.

**The mouth and jaw cuts.** The mouth and jaw cuts stay too wide on most heads. The sides stand 1.3 mm out at the mouth and 2.4 mm at the jaw (median, signed), and the jaw cut's side reads 2.7 mm. Of the jaw cut's outline, 92 to 100% lies on `jc9`'s held skin. The skull's solve cannot take it in without moving the jaw. The fix belongs to the jaw: its solve should read the outline from above at the mouth and the jaw, or the skull's solve may be allowed to move the jaw's sides. That is a call between the two features. It costs no new slider if the jaw's own sliders can take the sides in.

**The one-sided head shapes.** Inverted triangular, Oval and Round are used below their low end of 0 on 19, 14 and 41 heads, and crease next to the eye at their low ends. Their shape at the negative end needs the ends repair that the local sliders have (`REPAIR_ON`), near the eye. Then their ranges can open as the other four did. It costs no slider.

**The share every head has.** After the solve, 1.5 mm of the leftover is the same on every head: 2.1 mm on the back of the head and 1.8 mm below the ear. The fixed base should carry it, but it is only 1.4 mm at its largest after the fairing, because the fairing smooths it away. The fix is a second fixed base made after the solve, from the leftover that every head shares, faired over a wider area. It costs no slider a player sees.

**Boxy skulls.** KOTOR's skulls are boxier than ours, with flatter sides and a flatter back that meet at a corner. Ours are round. The rough skull reads 2.4 mm wider and 7.6 mm shorter than KOTOR's at the median, inside KOTOR's spread of 8.5 and 8.8 mm. MakeHuman's "Square" and "Rectangular" go part of the way. The fix is one local slider, "Back of the head", that flattens the back and the sides behind the ear and sharpens the corner between them, shaped like the leftover's first pattern on the back (30% of what varies there). It costs one slider. It is not built, as the HQ asked.

**"Side of the face" is broad.** Its movement fades over 62 mm, and 89% of it lies outside its part. Its median value is 9.2 mm, so it also carries part of the share every head has. If the second fixed base takes that share, "Side of the face" can be made again with a narrower fade. It costs no new slider. David should judge whether it reads as one control.

**Nobody has played with it.** Nobody has played with the sliders or judged likeness on the skull and the cheeks. The next step is David in viewer 2, with the tab "Skull and cheeks", on pmhc04, pmha02 and Bastila. Likeness should be asked as a forced choice between two KOTOR heads.

## Handoff

The jaw is `jc9` in one tab (see "One jaw tab without doubles"). Its next step is the common line-up with the top of the face, then a new solve of its values. Every later change to the jaw's sliders should be checked with `jaw_pairs.py` and a solve without each suspected double, as that section did.

The nose is done, apart from the guard for n_terenaadareh. David's next conversation ports the other features to the same method. That conversation should:
- Read this note's "What we learned, and how confident we are" and "The nose finished", and roadmap decisions 82 and 85.
- For each feature, start from MakeHuman's sliders for it (the tabs of `package_mh.py`: mouth 22, chin and jaw 8, cheeks 8, forehead and brows 7, eyes 34, ears 22, neck 10, head shape 17), solve every head from the shared base with `solve.py`, read the feature's own readings, and run `triage.py`.
- Build local sliders from what MakeHuman misses with `nose_add.py`'s parts mode, one per named part of the feature, then `fix_ends.py`, `ranges.sh`, `fix_ends.py` again, and the ends test (`ends.py`, `nadd_ends.sh`). The fade rules of version 4 hold: at least 2.5 times the largest movement, holes out of supports, wider fades at the eyes.
- Measure what the start shapes carry outside the features (step 8 above) and decide how sliders carry it, with the bald references for the skull.
- Known traps: MakeHuman's mouth creases the left mouth corner at seven ends (unexplained), the lips' free fit is 8 mm too narrow as a target (use the presets or the lip readings), and three heads fail the lip measure with both mouth sets. The scripts of `makehuman_test/` are written for the nose's targets and frame; `solve.py` has a mouth mode, and the other features need their own targets.
- Tools and data: the scripts in `crates/character_customisation/tools/python/makehuman_test/` (wrappers `ranges.sh`, `nadd_run.sh`, `nadd_ends.sh` and `refresh_jobs.py` hold this conversation's scratch paths and must be adapted), the test's stack (`python3 -m http.server 8782 --bind 127.0.0.1 -d ~/.claude/tools/likeness-fit/hq/parallel/mhtest/served`, with `?starts=base`, `?mh=`, `?nadd=1`, `?values=`), and the lasting inputs in `~/.claude/tools/likeness-fit-data/makehuman_test/inputs/`.

## Now

The top of the face `tl5`, the jaw `jc9` with the neck's end held to KOTOR's body, and the skull and cheeks `sk15` are viewer 2's defaults since 2026-11-26 (see "The neck's end held to KOTOR's body", "One jaw tab without doubles" and "The skull, the cheeks and the back of the head"). The jaw reaches 0.66 mm from the shared base, and all its sliders are in one tab. The skull's outline from above reads 1.66 mm on the cheeks and the sides, and 10 heads still bulge in a region. The open item first in line is one line-up for the jaw and the top of the face: lined up on the round 5 top of the face, the jaw reads 2.61 mm. The jaw also owns the mouth and jaw cuts from above, which stay about 2 mm too wide. The skull's next steps are in "What is still missing on the skull and the cheeks". The mouth follows the jaw. Three heads that the lip measure cannot read with both mouth sets (mod_kenobi, mod_kyle_katarn and n_zezkaiellh) must be looked at before the mouth's report.

## Before step 5

The next step was step 5. David gets the viewer at `http://127.0.0.1:8782/viewer2/index.html?head=pmhc04&hair=none&starts=base&mh=nose,mouth`, with the list of the ends that break, and plays the nose tab first.
