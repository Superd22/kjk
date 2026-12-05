# MakeHuman sliders alone on three bases (2026-11-28)

Each of the 57 KOTOR human heads was built from a base for its sex plus MakeHuman's own sliders only. There were no local sliders, no fixed bases and no special constructions. The 109 MakeHuman sliders are every MakeHuman target that viewer 2 loads, except the ears, "Jaw drop" and the 20 eye sliders viewer 2 hides. The eyes and their eye curve keep today's values. The ears are left out of the fit and the measures.

The three bases:
- KOTOR-average bases (set mhk). The male base is the average of the 32 male heads' free fits, and the female base the average of the 25 female heads'. The free fits are free-fit-v2's version 5, commit a55a525b.
- MakeHuman's own sex bases (set mhs), with the overall size taken out (sex-base-test's sexbase_prep.py, data sexbase/r1).
- Control (set mhc): today's shared base for every head.

The solve is head_sliders' sex_base_solve in two passes, with HOLD_W 0.005 and RIDGE 0.01. Every head is then built by viewer 2's own kit (?mhonly=<set> in the test page). Across the 57 heads, between 9 and 10 slider values per head end up at an end of their range.

## Distance to KOTOR per zone (mm, mean over the heads)

All 57 heads

| Zone | Today's sliders | MH, KOTOR-avg base | MH, MH sex base | MH, shared base | Free fit | KOTOR-avg base alone |
|---|---|---|---|---|---|---|
| forehead | 1.97 | 1.90 | 2.02 | 2.02 | 0.82 | 3.20 |
| brows | 1.33 | 1.08 | 1.15 | 1.06 | 0.54 | 2.04 |
| around the eyes | 1.75 | 0.86 | 0.91 | 0.90 | 0.57 | 2.00 |
| nose | 1.69 | 0.58 | 0.60 | 0.58 | 0.48 | 1.74 |
| cheeks | 1.41 | 0.77 | 0.78 | 0.76 | 0.39 | 1.67 |
| mouth | 1.02 | 0.45 | 0.51 | 0.50 | 0.67 | 1.57 |
| chin | 1.21 | 0.72 | 0.82 | 0.80 | 0.55 | 2.37 |
| jaw | 1.17 | 0.67 | 0.72 | 0.71 | 0.46 | 1.95 |
| skull and back | 3.03 | 2.28 | 2.56 | 2.55 | 1.43 | 3.51 |
| Mean of the zones | 1.62 | 1.04 | 1.12 | 1.10 | 0.66 | 2.23 |

32 male heads

| Zone | Today's sliders | MH, KOTOR-avg base | MH, MH sex base | MH, shared base | Free fit | KOTOR-avg base alone |
|---|---|---|---|---|---|---|
| forehead | 1.83 | 1.97 | 2.02 | 2.07 | 0.79 | 3.05 |
| brows | 1.17 | 1.01 | 0.98 | 1.00 | 0.53 | 1.74 |
| around the eyes | 1.50 | 0.87 | 0.87 | 0.90 | 0.53 | 1.72 |
| nose | 1.39 | 0.58 | 0.60 | 0.59 | 0.49 | 1.62 |
| cheeks | 1.49 | 0.73 | 0.85 | 0.81 | 0.40 | 1.67 |
| mouth | 0.92 | 0.46 | 0.52 | 0.51 | 0.70 | 1.51 |
| chin | 1.07 | 0.73 | 0.81 | 0.75 | 0.56 | 2.37 |
| jaw | 1.21 | 0.71 | 0.77 | 0.73 | 0.48 | 2.11 |
| skull and back | 3.16 | 2.35 | 2.62 | 2.63 | 1.54 | 3.56 |
| Mean of the zones | 1.53 | 1.05 | 1.11 | 1.11 | 0.67 | 2.15 |

25 female heads

| Zone | Today's sliders | MH, KOTOR-avg base | MH, MH sex base | MH, shared base | Free fit | KOTOR-avg base alone |
|---|---|---|---|---|---|---|
| forehead | 2.15 | 1.82 | 2.02 | 1.97 | 0.85 | 3.39 |
| brows | 1.53 | 1.17 | 1.37 | 1.13 | 0.54 | 2.42 |
| around the eyes | 2.07 | 0.85 | 0.98 | 0.89 | 0.62 | 2.36 |
| nose | 2.08 | 0.58 | 0.60 | 0.57 | 0.47 | 1.88 |
| cheeks | 1.31 | 0.83 | 0.69 | 0.69 | 0.38 | 1.68 |
| mouth | 1.16 | 0.44 | 0.49 | 0.49 | 0.63 | 1.65 |
| chin | 1.39 | 0.70 | 0.84 | 0.87 | 0.53 | 2.36 |
| jaw | 1.11 | 0.63 | 0.66 | 0.69 | 0.42 | 1.74 |
| skull and back | 2.88 | 2.19 | 2.49 | 2.44 | 1.28 | 3.44 |
| Mean of the zones | 1.74 | 1.02 | 1.13 | 1.08 | 0.64 | 2.32 |


## Scorecard (heads flagged, and broken in brackets)

| Reading | Today's sliders | MH on KOTOR-average base | MH on MH sex base | MH on shared base | Free fit |
|---|---|---|---|---|---|
| 105 Side outline and the face's place | 54 (27 broken) | 51 (15 broken) | 53 (26 broken) | 51 (16 broken) | 33 (9 broken) |
| 106 Three-quarter outline and the skull's turn to the back | 50 (20 broken) | 48 (6 broken) | 51 (8 broken) | 52 (9 broken) | 38 (1 broken) |
| 107 The back of the head in level slices | 56 (29 broken) | 52 (9 broken) | 55 (9 broken) | 54 (12 broken) | 42 (5 broken) |
| 109 The neck from the side | 53 (33 broken) | 51 (28 broken) | 50 (24 broken) | 52 (29 broken) | 52 (27 broken) |
| 111 Ear turn | 0 | 0 | 0 | 0 | 0 |
| 8 Eye check | 48 | 53 | 47 | 49 | 48 |
| 58 Skin over the upper lip | 0 | 0 | 2 | 0 | 0 |
| 52 Slit at rest | 0 | 20 | 42 | 33 | 14 |
| 53 The M from the front | 3 | 1 | 2 | 4 | 3 |
| 54 Pursed lips | 4 | 6 | 2 | 3 | 8 |
| 55 Lower lip in profile | 19 | 19 | 24 | 23 | 17 |
| 59 Lumps under the nose | 1 | 0 | 0 | 0 | 1 |
| 60 Lumps at the mouth's corners | 2 | 1 | 0 | 0 | 2 |
| 90 Crease under the ear | 0 | 0 | 2 | 0 | 1 |
| 25 Bags under the eyes | 11 | 13 | 20 | 22 | 12 |
| 26 Pad under the lower lid | 0 | 4 | 3 | 3 | 3 |
| 27 Roughness of the top of the face | 30 | 39 | 37 | 37 | 32 |
| 28 Brow bar sharpness | 38 | 31 | 33 | 32 | 41 |
| 78 Outline from above at six heights, and bulges | 57 | 33 | 39 | 37 | 14 |
| 114 Peak at the top of the skull | 1 | 1 | 1 | 1 | 0 |
| 115 Height of the skull's top | 13 (13 broken) | 13 (13 broken) | 17 (17 broken) | 17 (17 broken) | 1 (1 broken) |
| 116 Skin roughness of the whole head | 54 | 57 | 57 | 57 | 55 |
| 117 Lip colour on the upper lip | 0 | 5 | 15 | 10 | 2 |
| 127 Lip colour on the lower lip | 29 | 4 | 5 | 5 | 2 |
| 118 Lips shut in B M P | 1 | 0 | 0 | 0 | 4 |
| 119 Iris in its opening | 1 (1 broken) | 1 (1 broken) | 11 (11 broken) | 12 (12 broken) | 1 (1 broken) |
| 120 Lower lip fullness | 12 | 32 (29 broken) | 52 (50 broken) | 52 (48 broken) | 22 (11 broken) |
| 121 Female heads that read as male in clay | 0 | 1 (1 broken) | 10 (10 broken) | 13 (13 broken) | 1 (1 broken) |
| 126 Lower lip's forward reach | 5 (3 broken) | 4 (1 broken) | 9 (8 broken) | 8 (6 broken) | 12 (6 broken) |
| 122 Cheek and the back of the jaw beside the mouth | 48 (9 broken) | 21 (1 broken) | 34 | 29 | 1 |
| 124 Coronal sections | 57 (39 broken) | 57 (30 broken) | 57 (38 broken) | 57 (37 broken) | 56 (21 broken) |
| 125 Bend of the lower cheek from the front | 23 (23 broken) | 15 (15 broken) | 18 (18 broken) | 16 (16 broken) | 18 (18 broken) |
| 128 Ridge across the nose's tip and notch at its root | 50 | 55 (14 broken) | 52 (27 broken) | 55 (24 broken) | 37 |
| 83 Skull silhouettes | 55 | 54 | 55 | 56 | 53 |
| All readings, flags summed | 775 (197 broken) | 742 (163 broken) | 855 (246 broken) | 840 (239 broken) | 626 (101 broken) |
