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

## Handoff

The nose is done, apart from the guard for n_terenaadareh. David's next conversation ports the other features to the same method. That conversation should:
- Read this note's "What we learned, and how confident we are" and "The nose finished", and roadmap decisions 82 and 85.
- For each feature, start from MakeHuman's sliders for it (the tabs of `package_mh.py`: mouth 22, chin and jaw 8, cheeks 8, forehead and brows 7, eyes 34, ears 22, neck 10, head shape 17), solve every head from the shared base with `solve.py`, read the feature's own readings, and run `triage.py`.
- Build local sliders from what MakeHuman misses with `nose_add.py`'s parts mode, one per named part of the feature, then `fix_ends.py`, `ranges.sh`, `fix_ends.py` again, and the ends test (`ends.py`, `nadd_ends.sh`). The fade rules of version 4 hold: at least 2.5 times the largest movement, holes out of supports, wider fades at the eyes.
- Measure what the start shapes carry outside the features (step 8 above) and decide how sliders carry it, with the bald references for the skull.
- Known traps: MakeHuman's mouth creases the left mouth corner at seven ends (unexplained), the lips' free fit is 8 mm too narrow as a target (use the presets or the lip readings), and three heads fail the lip measure with both mouth sets. The scripts of `makehuman_test/` are written for the nose's targets and frame; `solve.py` has a mouth mode, and the other features need their own targets.
- Tools and data: the scripts in `crates/character_customisation/tools/python/makehuman_test/` (wrappers `ranges.sh`, `nadd_run.sh`, `nadd_ends.sh` and `refresh_jobs.py` hold this conversation's scratch paths and must be adapted), the test's stack (`python3 -m http.server 8782 --bind 127.0.0.1 -d ~/.claude/tools/likeness-fit/hq/parallel/mhtest/served`, with `?starts=base`, `?mh=`, `?nadd=1`, `?values=`), and the lasting inputs in `~/.claude/tools/likeness-fit-data/makehuman_test/inputs/`.

## Now

The jaw `jn3`, with the neck's end held to KOTOR's body, is viewer 2's default since 2026-11-26 (see "The neck's end held to KOTOR's body"). It reaches 0.65 mm from the shared base. The open item first in line is one line-up for the jaw and the top of the face: lined up on the round 5 top of the face, the jaw reads 2.61 mm. The skin below the ears belongs to the head outside the features. The mouth follows the jaw. Three heads that the lip measure cannot read with both mouth sets (mod_kenobi, mod_kyle_katarn and n_zezkaiellh) must be looked at before the mouth's report.

## Before step 5

The next step was step 5. David gets the viewer at `http://127.0.0.1:8782/viewer2/index.html?head=pmhc04&hair=none&starts=base&mh=nose,mouth`, with the list of the ends that break, and plays the nose tab first.
