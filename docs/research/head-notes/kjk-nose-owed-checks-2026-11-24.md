# The nose's owed checks, 2026-11-24

This note reports the six checks that the validated nose still owed under section 14.4 of the measure system proposal, version 4. The validated nose is viewer 2's default nose (`nose/sliders_r5_slide.json` and `nose/page_r5_slide.json`, tag hf8). Nothing here changes the nose, and no fix is applied. The Root height and Root dip check (item 7) was left alone, as asked.

The scripts are in `crates/character_customisation/tools/python/nose_owed_checks/`. Every picture and result file named below is in the scratch folder `/private/tmp/claude-501/-Users-david-perso-kjk/842bd689-2203-4da7-ba90-3c4c67b14220/scratchpad/o/`, which I call SC.

## How the checks were run

- One test is one page. Each of the 57 heads keeps its own preset, except for the slider values the test sets. One dump of the validated nose's own module builds all 57 heads, which takes 2 seconds. The build was checked against the earlier `hf8.bin` and is byte-identical.
- The fault readings are these. New turned triangles are triangles of the nose zone whose normal flips against the base head, minus the preset's. A new crease is the largest rise, in degrees, of the angle between two neighbouring triangles of the nose zone over the preset's. The kinks are the root-top kinks on KOTOR's own triangles, minus the preset's. The nose zone is |x| below 25 mm, y from -52 to 12 mm and z above 0 in the head frame.
- The earlier `endseval.py` counted turned triangles with no depth limit, so it picked up noise from the back of the head. My copy keeps z above 0. That is the only change to the reading.
- The readings reproduce the earlier note's table for the rebuilt nose exactly: 2 root tops over a kink mark of 0.38, 17 heads with a trough over 0.15, 139 turned triangles on 40 heads, and the own KOTOR nose nearest on 51 heads.
- The pictures are drawn from the mesh's smooth normals in viewer 2's "In game" light (sky light 0.75, key light 0.75 from (-0.5, 0.6, 1.0)), with no paint and no hair. They are not screenshots of viewer 2 itself. Ours and KOTOR's are drawn by the same code. KOTOR's raw meshes have few triangles, so they look more angular than ours.
- Not done: the "eyes closed" half of test 6. The nose zone does not reach the lids, and the creases that sit beside the eyes are at the root, so I read the eyes open only.

## 1. Pair corners

I tested all 300 pairs of the 25 sliders, not only the pairs that overlap. Each pair was set to its four corners (low and low, low and high, high and low, high and high) on three heads each, which is 3,600 builds. The three heads of a corner are chosen by a fixed formula that spreads them over the 57 heads. The other 23 sliders stay at the head's preset.

To say which pairs meet, I built each slider alone at each end on all 57 heads and took the median distance each vertex moves. Two sliders meet when the sum over the skin of the smaller of their two normalised movements is at least 5. That is 165 of the 300 pairs. The overlap is in `SC/p/pairs.json`.

A slider alone often breaks the nose at its end. So I also built every slider alone at both ends on all 57 heads (2,850 builds, `SC/p/singles.json`). A pair test counts as a new fault of the pair when its crease is more than 20 degrees above both sliders alone, or it has more turned triangles than both, or its kinks are more than 0.2 above both.

- The pair is worse than both of its sliders alone in 224 of the 3,600 tests, in 116 of the 1,200 corners, and in 215 of the 1,980 tests of meeting pairs.
- The pairs involved most often are Nose height with Upper wing width (7 tests), Root place with Root height, Nose depth with Side width, Nose height with Side width, Root height with Root dip, Side width with Wing height and Side width with Underside height (6 tests each).
- Most of the worst corners contain Side width at its low end. That slider alone already breaks the nose (see below), and a second slider makes the tear in the nostril rim larger.
- The worst ten are drawn in `SC/pics/pairs_worst.png`. In nine of them the nostril rim is torn when seen from below. Side width low with Wing projection high on n_admoffh turns 33 triangles and p_carthh turns 28. Side width low with Upper wing width high on mod_tcs_bastila turns 24 triangles and raises one crease by 161 degrees. The tenth is Root height low with Root dip low on mod_improved_bastila. It cuts a dark crease across the root and turns 11 triangles. Root height and Root dip are the sliders David chose not to chase.

### Each slider alone at its ends, on all 57 heads

An end is a fault when it turns triangles inside out. Of the 50 ends, 21 have no turned triangles and no crease over 45 degrees on any head. The worst are in this table.

| End | Heads with new turned triangles | Heads with a crease over 45 degrees | Heads with a crease over 90 degrees |
|---|---|---|---|
| Side width low | 52 | 54 | 21 |
| Root height low | 30 | 42 | 6 |
| Nose width high | 22 | 54 | 2 |
| Upper wing width high | 20 | 49 | 12 |
| Root dip low | 17 | 12 | 1 |
| Nose height high | 11 | 47 | 16 |
| Underside height low | 9 | 27 | 2 |
| Wing projection high | 5 | 9 | 6 |

`SC/pics/single_ends.png` shows these. Side width low pinches the sides of the nose in and tears both nostril rims, which is clear from below on n_admoffh, pfha06 and comm_a_f2. Nose width high leaves a visible rectangular patch of cheek beside the nose on pmha02, pfhc02 and old_w_f. David reported the same kind of rectangle for Nose depth before the slide change. The earlier end test used three heads per end, so it missed how many heads Side width low breaks.

## 2. Along the travel

Each slider was set at a quarter and at three quarters of its range on three heads each (150 builds, `SC/p/travel.json`). 26 of the 150 tests show a new turned triangle, a crease over 25 degrees, or kinks 0.1 higher. 11 have a crease over 45 degrees and one has a crease over 90 degrees.

- The sliders that fault most often are Side width (5 tests), Root height (4), Upper wing width (4) and Root dip (3).
- Three tests turn triangles. They are Root dip at a quarter on pmha02 (8 triangles, crease 96 degrees), and Root height at a quarter on comm_w_m and Wing projection at three quarters on comm_w_m (1 triangle each).
- The largest kink rise is 0.83, from Root height at a quarter on n_mastkavarh.
- `SC/pics/travel_worst.png` draws the worst ones with a close-up of each crease. The root ones (Root dip on pmha02, Root height on comm_w_m and n_mastkavarh) show a dark crease across the root that is plain to see. The nose ones are small. Upper wing width at a quarter on comm_b_m leaves a jagged notch about half a millimetre wide in the nostril rim, and Wing projection on comm_w_m shows a small notch in the rim.

## 3. Symmetry at the ends

I used asym2.py's reading. The tip's depth is mirrored about its best vertical line (searched within 3 mm), and the head's value is the 95th percentile of the left-to-right difference over the tip. The bar of decisions 78 and 79 is 0.8 mm. Every slider was set to each end on three heads (150 builds, `SC/s/sym.json`).

- On my grid KOTOR's own tips have a median of 0.25 mm (the earlier note found 0.18 mm on its grid). The validated nose's presets have a median of 0.61 mm, and 13 of 57 presets are over 0.8 mm. The rebuild had a median of 0.70 mm and 22 heads over 0.8 mm.
- At the ends, the median is 0.61 mm and 39 of 150 builds are over 0.8 mm. The same heads at their presets have a median of 0.65 mm. So the ends do not make the median worse.
- Only one end makes the tip lopsided on several heads: Tip width high adds 0.85, 0.45 and 0.80 mm on mod_hp_pfha01, pfhc02 and n_traskh, ending at 1.60, 1.51 and 1.36 mm. These are drawn in `SC/pics/sym_worst.png`.
- The whole-nose version of the reading is not useful. It has a median of 1.7 mm on the presets, because the mesh layout is not mirror-symmetrical.

## 4. The guard

The validated nose against the rebuild, on 57 heads (`SC/guard.json`, made by `guard.py`). A head is worse on a reading when it rises by more than the reading's wobble. The wobbles are: kinks 0.01 and trough 0.04 (from the root faults note), brow shift 0.1 mm, tip asymmetry 0.3 mm (the base head's own noise floor), shading 0.14 degrees and place gap 0.70 mm and shape gap 0.17 mm (measured here, in `wobbles.py`), and any rise in turned triangles or in the rank. The band of a reading is the spread from its 10th to its 90th percentile over the rebuild's 57 heads.

| Reading | Median, rebuild | Median, validated | Heads worse | Heads better | Crossings of a pass mark for the worse |
|---|---|---|---|---|---|
| Root-top kinks | 0.055 | 0.047 | 11 | 21 | pmha02 |
| Trough | 0.058 | 0.068 | 7 | 20 | comm_w_m, n_jedimalek, old_w_m |
| Turned triangles | 1 | 0 | 0 | 40 | none |
| Brow shift (mm) | 0.005 | 0.019 | 22 | 0 | none |
| Nose shading against own KOTOR nose (degrees) | 7.12 | 7.60 | 43 | 6 | not rated |
| Rank of own KOTOR nose | 1 | 1 | 13 | 1 | mod_kyle_katarn, n_zherronh, old_b_f |
| Tip asymmetry (mm) | 0.70 | 0.61 | 8 | 16 | comm_a_f, comm_a_f2, comm_b_f, mod_hp_pfha01, n_dodonnah, n_dorakh, old_a_f, pfha02 |
| Nose place gap (mm) | 0.80 | 0.97 | 3 | 0 | not rated |
| Nose shape gap (mm) | 0.40 | 0.46 | 13 | 5 | not rated |

- Part 1 of the guard (a crossing for the worse) fails on 15 distinct heads, listed in the last column. The validated nose also fixes crossings: 6 root tops, 8 troughs, and 17 tip asymmetries cross back under their marks.
- Part 2 fails. The median of the brow shift, the shading, the place gap and the shape gap moves by more than a tenth of the band. More than five heads get worse on kinks, trough, brow, shading, rank, asymmetry and shape gap. The brow numbers are tiny in millimetres (the largest shift is 0.43 mm on mod_layne, under the 0.5 mm mark). The band of the rebuild's brow shift is only 0.013 mm, so the rule trips on a change that nobody can see.
- Part 3 names 16 heads that get worse on three or more readings: comm_a_m, mod_exile_canon, mod_kyle_katarn, mod_tcs_bastila, n_admoffh, n_dodonnah, n_dorakh, n_zherronh, old_a_f, old_b_f, old_w_f, old_w_m, p_kreiah, pfha02, pmha05 and pmhc04.
- The largest single worsenings are the shading of old_a_f (3.3 degrees), the rank of old_b_f (from 1 to 8) and the place gap of comm_a_m (1.0 mm).
- The mesh trough was read, not the trough from pictures. The earlier work found the pictures agree better with David. The mesh numbers reproduce the note's counts (13 heads over 0.15 for the validated nose).

David validated this nose with these changes in front of him on pictures, so the guard is a list for him to look at, not a veto. The heads to look at first are old_b_f, mod_kyle_katarn, n_zherronh, pfha02 and mod_tcs_bastila.

## 5. Variety

Sampling: 171 samples in three groups of 57, one per head's own starting shape (the seed is 20261124). In the "mix" group, each slider takes its value from a random KOTOR head's preset, so every value is inside KOTOR's spread and the combination is new. In the "range" group, each slider is drawn uniformly from the middle 80% of its range. In the "corners" group, each slider sits 75% of the way from the middle of its range to a random end.

The sheet `SC/v/variety_samples.png` shows 20 of them: 7 from mix, 7 from range and 6 from corners, taken in the order the random generator gave them, not by how they look or read. `SC/v/variety_kotor.png` shows the 57 KOTOR noses next to it. Both are in viewer 2's "In game" light, hair off, front and three-quarter view.

| Group | Root tops over 0.38 | Troughs over 0.15 | Heads with turned triangles | Tips over 0.8 mm | Brow shift over 0.5 mm |
|---|---|---|---|---|---|
| Presets, for comparison | 0 | 13 | 0 | 13 | 0 |
| Mix | 9 | 24 | 1 | 12 | 37 |
| Range | 12 | 29 | 7 | 12 | 42 |
| Corners | 20 | 33 | 39 | 18 | 47 |

- On the pictures the mix and range samples look like plausible noses with a wide variety, and some are broken at the root (n_zherronh in the range group has a deep band across the root, kinks 0.69). Three of the six corner samples are broken: mod_hp_pfha01 has a long thin ridge with a torn root (kinks 1.30), mod_keanu has 30 turned triangles around the nostrils, and p_bastilah has 23.
- The brow shift is the surprise. Even the mix group moves the brows by more than 0.5 mm on 37 of 57 samples, up to 2.7 mm. The presets themselves stay under 0.43 mm. So the root sliders, in a new combination, move the brows more than David has seen so far.
- KOTOR's spread of nose shapes is wider than the mix group on the front view. KOTOR has long thin noses, very flat ones and very broad ones with a round tip. The mix group looks like a family of similar noses. The range group is closer to KOTOR's spread but has more faults.

## 6. Slider map and coverage check

### The slider map, written after the fact

The "what it sets" column follows each slider's hint. The "measured" column is what the slider moves most, in standard deviations of KOTOR's spread on that descriptor, when it goes to either end on all 57 heads (`SC/c/coverage.json`, `coverage.py`).

| Slider | Group | What it sets | Measured main effect |
|---|---|---|---|
| Root place | root | Height of the dip at the top of the nose | nasion height 1.0 |
| Root width | root | Width of the skin beside the root | root width 2.1 |
| Root height | root | How far the top of the nose stands out | root depth 4.6 |
| Root dip | root | How deep the dip is between the eyes | root depth 1.6, root width 1.5 |
| Nose depth | bridge | How far forward the whole nose sits | tip projection 1.9, tip width 1.7 |
| Nose height | bridge | How high the whole nose sits | tip height 1.2 |
| Nose width | bridge | How wide the whole nose is | crease depth 3.1, wing projection 1.6 |
| Bridge height | bridge | How far the middle of the bridge stands out | bridge bulge 0.5 |
| Bridge width | bridge | How broad the bridge is at its middle | bridge width 0.8 |
| Side width | bridge | Width of the sides, just above the wings | wing projection 1.0 |
| Upper side width | bridge | Width of the sides below the eyes' inner corners | below 0.3 on every descriptor |
| Upper side depth | bridge | How far the upper sides stand out | bridge bulge 1.4, nasion height 1.0 |
| Tip projection | tip | How far the tip stands out | underside drop 1.4 |
| Tip height | tip | How high the tip sits | tip height 0.3 |
| Tip width | tip | How wide the tip is | tip width 1.4 |
| Tip roundness | tip | How full the sides of the tip are | tip width 0.4 |
| Wing width | wings | How wide the nose is across the wings | crease depth 0.7 |
| Upper wing width | wings | How wide the front of the wings is | crease depth 0.9 |
| Wing height | wings | How high the top of each wing sits | below 0.3 on every descriptor |
| Wing projection | wings | How far forward the front of each wing sits | crease depth 0.3 |
| Wing base height | wings | How high the bottom of each wing sits | wing height 0.5 |
| Wing crease depth | wings | How deep the crease is between wing and cheek | wing width 0.9, crease depth 0.8 |
| Nostril end height | wings | How high the outer end of each nostril sits | crease depth 0.5 |
| Underside height | base | How high the underside of the tip sits | underside drop 0.9 |
| Nose base projection | base | How far forward the bottom of the nose sits | underside drop 0.9 |

### The coverage check

I read 15 descriptors on KOTOR's 57 raw noses: nose length (the tip's height), tip projection, nasion height, root depth, bridge projection, bridge bulge, bridge width, tip width, wing width, root width, underside drop, upper side projection, wing height, wing projection and crease depth. Each one is defined in `coverage.py`. KOTOR's standard deviation is 3.6 mm on tip height, 3.8 on tip projection, 3.7 on nasion height, 1.2 on root depth, 4.1 on bridge projection, 1.9 on bridge bulge, 2.4 on bridge width, 2.6 on tip width, 4.8 on wing width, 5.3 on root width, 2.0 on underside drop, 9.6 on wing height, 3.4 on wing projection and 2.8 on crease depth.

- Every descriptor that varies is moved by at least one slider by at least half a standard deviation. No descriptor is without a slider.
- Several descriptors are only moved by whole-nose sliders, not by a slider of their own. Wing height is only set by Nose height (the wing sliders move it by under half a standard deviation). Bridge bulge is mainly set by sliders that belong to other parts (Root height, Root dip, Upper side depth, Nose depth). Wing projection is set by Nose depth, Nose width and Side width, but not by Wing projection, which moves it by only 0.3 standard deviations on my descriptor.
- The sliders Wing height, Upper side width, Tip height, Wing projection and Tip roundness each move none of my descriptors by half a standard deviation or more. My descriptors may simply not see what they do, so this needs a look at pictures before anyone concludes that those sliders are weak.
- Our presets' spread is much smaller than KOTOR's on several descriptors. As a share of KOTOR's standard deviation, ours is 43% on root width, 48% on bridge width, 55% on bridge bulge, 66% on underside drop, 69% on tip width, 69% on wing height and 72% on tip projection's neighbour crease depth is above 100%. The ranges of the matching sliders, or the fit, hold the spread back there. Root width and bridge width are the two to look at first.
- The upper side projection descriptor has a huge spread on our builds (a standard deviation of 46 mm). That is a flaw of the descriptor next to the eye holes, so it is not used.

## What to do next (proposals, not applied)

1. Side width at its low end tears the nostril rims on 52 of 57 heads. Raise its low end, or fade the slider to zero near the nostril rims as the wing sliders do (decision from section 9.3, "holes stay out of the supports of sliders that would close them").
2. Nose width at its high end leaves a patch of cheek on at least three heads. It needs the same fade into the cheek that Nose depth got.
3. Upper wing width high (20 heads turned), Nose height high (11 heads) and Underside height low (9 heads) need the same hole fade checked.
4. The guard's list of 16 heads (part 3) goes to David as pictures, starting with old_b_f, mod_kyle_katarn, n_zherronh, pfha02 and mod_tcs_bastila.
5. Tip width high makes the tip lopsided on three heads. Its field is probably asymmetrical on our layout.
6. The root sliders at new combinations move the brow by more than 0.5 mm on most samples. The brow's own sliders could take that up.
