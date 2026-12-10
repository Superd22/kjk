# MakeHuman skins as a base for the head paint

Date: 2026-11-28. Branch `makehuman-skin-base`, started from `head-fold-1127`.

David wanted to see what our procedural head paint looks like when it starts from a real skin texture instead of from noise alone. The research note `2026-11-28-open-source-skin-reuse.md` found that MPFB, the MakeHuman plugin for Blender, lays its noise over a real skin texture. This note records the textures we took, how they reach our head, the sliders that use them, and the faults found on the way. David approved the detail on 2026-11-28 ("it's way way better and less flat looking this way"). The second half of the note covers the fold into viewer 2 the same day: the painted light taken out of the textures, the pick of a texture per head, and the defaults.

## The textures and their licences

Every texture used here is CC0. Each licence was read from the pack's own listing file or page.

| Pack | Where it comes from | Licence, and where it is stated | Skins used |
|---|---|---|---|
| MakeHuman system assets | `https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip`, 281 MB | CC0, on the pack page `https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html` and for each skin in `packs/makehuman_system_assets.json` | Baked: young_caucasian_female, young_asian_female, middleage_caucasian_female and middleage_asian_female. The men's skins (young, middle-aged and old; Caucasian, African and Asian) only count in the map of the painted light. |
| Skins 01 (natural female skins) | `https://files.makehumancommunity.org/asset_packs/skins01/skins01_cc0.zip`, 104 MB | CC0, on `https://static.makehumancommunity.org/assets/assetpacks/skins01.html` and in `packs/skins01.json` | Baked: blindsaypatten_uniform_skin_texture, callharvey3d_midtoned_female, cutoff3d_indian_female_skin and onlytheghosts_middle_aged_eurasian_female |
| Skins 02 (natural male skins) | `https://files.makehumancommunity.org/asset_packs/skins02/skins02_cc0.zip`, 76 MB | CC0, on `https://static.makehumancommunity.org/assets/assetpacks/skins02.html` and in `packs/skins02.json` | mindfront_skin_male_african_middleage, only in the map of the painted light |
| MPFB region masks | `src/mpfb/data/textures/mpfb_lips.jpg`, `mpfb_eyelids.jpg`, `mpfb_inside-mouth.jpg` and `mpfb_face.jpg` in `https://github.com/makehumancommunity/mpfb2` | CC0, in the repository's `LICENSE.ASSETS.md` | used only by the bake, to leave the lips, the eye openings and the inside of the mouth out of the detail |

Three of the material files in the packs (blindsaypatten_uniform_skin_texture, callharvey3d_midtoned_female and rehmanpolanski_skin_viking_tattoos) start with an AGPL header copied from a MakeHuman template. Those material files are text settings that we do not use. The pack's listing marks all three skins as CC0, and we use only their pictures.

MakeHuman's built-in default skin is not a picture of skin. It is a small lighting sphere per ethnicity, so it cannot serve as a base. MPFB ships no skin pictures of its own, only the small region masks above.

Every skin picture is 2,048 pixels square and covers the whole body. MakeHuman gives the face about 2 pixels per millimetre of skin, which is coarser than our own paint. So a MakeHuman skin can bring the skin's tone and its blotches of 1 to 10 mm. It cannot bring pores or fine grain.

## The texture layouts

Our head's mesh is MakeHuman's own head, cut out of its base mesh by `export_mh.py`. It has the same 4,750 vertices and the same 9,016 triangles in the same order. Our texture layout is not MakeHuman's: `kotor_layout.py` made a new one in November. But every vertex of our mesh still keeps the point of MakeHuman's layout that it had.

So no 3D fitting was needed. The bake tool `mh_skin_bake` finds, for each pixel of our layout, its triangle and its weights in that triangle. The same weights in the same triangle of MakeHuman's layout give the point of the skin picture to read. A vertex on one of MakeHuman's texture seams has two copies with two different points. So the tool takes each corner from the mesh's triangle and not from our layout's vertex: 337 of the 27,048 corners differ between the two.

The face, the eyes, the nose, the lips and the ears land in their places on every head. The slider heads keep MakeHuman's vertex numbers, so the texture follows every shape slider without any further work.

## The sliders

Three sliders sit in the "Base tone" tab, in a part called "Skin texture". With "Texture detail" at 0 the paint is exactly as before, because the shader skips the texture entirely. Viewer 2's pictures with "Texture detail" at 0 match its pictures from before the fold to within 2 levels of 255.

- **Texture detail** (0 to 4, default 3) multiplies the base tone by the texture's colour divided by its own local mean within about 6 mm, with the painted light taken out. The base tone and the zones stay, so every skin tone slider still works on every head. At 1 the detail is as strong as in the texture.
- **Detail in colour** (0 to 1, default 1) sets how much of the detail changes the skin's colour and not only its lightness.
- **Texture** (0 to 8, default 0) picks the texture. At 0 the texture is picked from the head's melanin and age, as described below. From 1 to 8 it picks one of the list by hand.

The first way, "Texture colour", laid the texture's own colour under our layers. It replaced the head's tone, so it was rejected and removed, with its colour pictures and its texture binding. The GPU painter now takes one picture, the detail.

## The textures in the list

| Number | Name | Texture |
|---|---|---|
| 1 | ycf | Young light skin (MakeHuman young_caucasian_female) |
| 2 | yasf | Young light skin, a second one (MakeHuman young_asian_female) |
| 3 | harv | Young mid-toned skin (callharvey3d_midtoned_female) |
| 4 | ind2 | Young brown skin (cutoff3d_indian_female_skin) |
| 5 | mcf | Middle-aged light skin (MakeHuman middleage_caucasian_female) |
| 6 | masf | Middle-aged light skin, a second one (MakeHuman middleage_asian_female) |
| 7 | emf | Middle-aged mid-toned skin (onlytheghosts_middle_aged_eurasian_female) |
| 8 | uni | Even skin with few features (blindsaypatten_uniform_skin_texture) |

All the textures in the list are women's skins or the even skin. MakeHuman's men's skins have stubble painted on the upper lip, the chin and the scalp, and the facial hair layer paints our stubble. So no man's skin is baked, and no head ever gets painted stubble. The detail is a ratio to the texture's own mean, so a woman's skin works on a man's head.

Three kinds of skin were left out after a look at their baked detail. MakeHuman's three dark skins (young, middle-aged and old African women) have light painted in a style of their own: bright nose wings with dark rims, and dark lines from the inner eye corners down the cheeks. The map of the painted light does not catch it. MakeHuman's old skins have eyebrows painted in, which our brow layer paints. Two community skins (cutoff3d_indian_female_enhanced and nyloseth_zoeyskin) have strong spots that look like a skin disease at any strength.

The pick for "Texture" at 0 (`skin::texture_pick`) uses the base tone's melanin and the wrinkles' "Age":
- A head younger than 60 years gets a young skin. With melanin below 0.09 it gets the young light skin. From 0.09 to 0.16 it gets the mid-toned skin. From 0.16 it gets the brown skin.
- A head of 60 years or more gets a middle-aged skin: the light one below 0.09 melanin, the mid-toned one from 0.09 to 0.16, and the brown skin from 0.16, because no middle-aged brown skin is clean.

The 14 player heads are all fitted at 43 to 54 years. So pfha02, pfha05, pfha06, pfhc02, pmha02, pmha04, pmha05, pmha06, pmhc01 and pmhc03 get the young light skin. pmha01 and pmhc04 get the mid-toned skin. pmba01 and pfhb04 get the brown skin. The middle-aged skins have faint lines from the nose to the mouth corners, which suits older heads.

## The bake

The bake tool is `mh_skin_bake`. It reads a list of skins, one name and one picture path per line. It writes one detail picture per named skin. A skin named `-` only counts in the map of the painted light. The run for viewer 2 listed the eight textures above and, as `-`, the eleven men's skins of the system pack and mindfront_skin_male_african_middleage. The pictures are in `~/.claude/tools/likeness-fit/hq/paint/skins/`, which viewer 2 serves at `/paint/skins/`.

These are the steps, in order:
1. The local mean leaves out the lips, the eye openings and the inside of the mouth (MPFB's masks), and the detail fades to nothing over them. It also leaves out the inner faces of the lids and the socket. Those are the vertices within 20 mm of MakeHuman's eye landmark that lie behind it, 184 per eye. MPFB's lid mask does not reach them, and MakeHuman paints them red.
2. Holes are left out: any spot darker than half its mean, with 2.5 mm of skin round it. This takes out the nostrils.
3. The painted light is taken out. Its map is the median detail of all the listed skins, texel by texel, smoothed over 1.5 mm. The highlight down the nose and the shadows round the nose wings and in the inner eye corners show in it clearly, because every skin was painted on the same mesh. Each skin's own strength of that map is fitted per channel in windows of 4 mm, between 0 and 2 times the map, and removed. A skin that lacks a shadow where the map has one keeps its own skin there, without a pale trace of the map.
4. Where the map of the light is strong, the detail keeps less of what is left, because what is left cannot be told from light either. The share kept is 1 / (1 + (l / 0.08)^2), where l is the map's change of lightness in log2. On the face, l is under 0.02 at half the texels and under 0.06 at nine tenths of them.
5. The strongest spots are held softly. A spot's lightening bends toward 0.10 in log2, its darkening toward 0.18, and each channel's change against the spot's lightness toward 0.04. Most of the detail sits well inside these limits.

The shader holds the detail a second time after "Texture detail" scales it: lightening toward 0.3 in log2, darkening toward 0.54 and colour toward 0.09. At the default of 3 this hardly acts. It stops the top of the slider's range from turning spots sick.

Three other ways to find the painted light failed, and are kept here so nobody tries them again:
- Splitting each texel's change into a grey part and our two pigments (melanin and blood) does not separate the light. MakeHuman's highlight reads as less pigment, and its shadows read as more blood.
- Removing the patterns that the other skins share (their first four principal components) also removes most of the blotches. Many of MakeHuman's skins are made from the same photograph, so their blotches are shared too. On the middle-aged dark skin almost no detail was left, and the young dark skin got pale wrinkle lines from the old skins.
- Fitting the light on the mesh's shape (its curvature, how open each vertex is to the sky, which way it faces) explained 3% to 8% of the detail. MakeHuman's head mesh is too coarse on the face for its curvature to find the highlight down the nose.

## The reading

The reading `skin_texture_reading` compares the painted texture of a head with and without the texture, texel by texel. It flags four kinds of change that look sick: an ashen patch (at least 6 L* lighter and 15% less colourful), a red patch (at least 8 a* redder), a dark patch (at least 12 L* darker) and a cold patch (at least 5 less a* or b*, a green or blue cast). It counts groups of at least 40 touching flagged texels, about 2 mm across. It runs on all 14 player heads. Its flag pictures now paint each kind in its own colour: ashen in white, red in red, dark in black and cold in blue.

Red and cold now count only where the skin is at least 20 L* light before or after the change. The reason is pfhb04. Inside her nostrils, today's paint has a deep red rim at about 12 L*, and any texture turns it dark brown. That change flagged as cold, but colour at 12 L* cannot be seen, and a strength of 0.01 changes nothing there.

The reading, in patches of at least 40 texels, on the 14 player heads:

| Strength | Patches on all 14 heads | Largest patch | Heads with a patch |
| --- | --- | --- | --- |
| 2 | 0 | 0 | none |
| 3, the default | 0 | 0 | none |
| 4, the top of the range | 2 | 66 texels | pfha02 and pmhc03 |

Before this fold, at 2, the first version flagged dark patches on 0.2% to 0.9% of every head's texels, and an ashen strip on 0.4% to 0.6% of the pale women's texels.

At 4, the two patches are the same 2 mm spot in the middle of the nose ridge of the young light skin. The texture is a little paler and less red there than round it. At the bake level this is a natural gap between two reddish blotches, and only at four times the texture's strength does it read as cold.

## Our own mottling and light flecks

They stay as each head's recipe has them. Pictures of the four test heads at "Texture detail" 3, with "Mottling" and "Light flecks" at their values and at 0, look almost the same. On pmba01 the red speckle round the nose stays at 0, so it does not come from these two layers.

## A lip fix from another branch

Viewer 2's paint module had been built from commit 7feead47 on branch mh-mouth-13 since 2026-11-27. That commit paints the lip colour down the whole lower lip. Branch head-fold-1127 did not have it, so the first fold of this branch painted the lower half of the lower lip in skin colour. The paint part of that commit is now on this branch, as its own commit.

## The pore shader test

The test `the_pore_shader_helpers_match_their_rust_twins` in `head_paint_gpu/tests/pore_helpers.rs` fails with "Binding size 128 of Buffer is less than minimum 160". It fails the same way on head-fold-1127 without this branch's changes, so it was left as it is.

## Undoing the fold

Viewer 2's files from before the fold are kept with the suffix `.bak-before-mhskin-1128`: `hq/viewer2/paint_live.js`, `hq/wasm/head_paint_gpu/` and `hq/paint/gpu_version.js`, all under `~/.claude/tools/likeness-fit/`. Copying them back and running `hq/viewer2/restage.sh` undoes the fold.

## What is not right yet

- On dark heads the texture is hard to see. The brown skin's detail is a ratio, and on dark skin a ratio moves the colour by few levels. A clean dark skin with stronger detail would help. MakeHuman's own dark skins need their painted light removed in another way first.
- Taking out the painted light also took away a part of the look David approved. On the young light skin, the light was about half of the detail's lightness variation. The default of 3 brings the remaining blotches back to about the strength of the approved version.
- The detail is soft, because MakeHuman gives the face only about 2 pixels per millimetre. It brings blotches and tone, not pores.
