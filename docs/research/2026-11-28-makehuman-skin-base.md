# MakeHuman skins as a base for the head paint

Date: 2026-11-28. Branch `makehuman-skin-base`, started from `head-fold-1127`.

David wanted to see what our procedural head paint looks like when it starts from a real skin texture instead of from noise alone. The research note `2026-11-28-open-source-skin-reuse.md` found that MPFB, the MakeHuman plugin for Blender, lays its noise over a real skin texture. This note records the textures we took, how they reach our head, the two sliders that use them, and the faults found on the way.

## The textures and their licences

Every texture used here is CC0. Each licence was read from the pack's own listing file or page.

| Pack | Where it comes from | Licence, and where it is stated | Skins used |
|---|---|---|---|
| MakeHuman system assets | `https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip`, 281 MB | CC0, on the pack page `https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html` and for each skin in `packs/makehuman_system_assets.json` | young_caucasian_male, young_african_male, young_caucasian_female, young_african_female, middleage_caucasian_female, middleage_african_female, old_caucasian_male |
| Skins 01 (natural female skins) | `https://files.makehumancommunity.org/asset_packs/skins01/skins01_cc0.zip`, 104 MB | CC0, on `https://static.makehumancommunity.org/assets/assetpacks/skins01.html` and in `packs/skins01.json` | blindsaypatten_uniform_skin_texture |
| Skins 02 (natural male skins) | `https://files.makehumancommunity.org/asset_packs/skins02/skins02_cc0.zip`, 76 MB | CC0, on `https://static.makehumancommunity.org/assets/assetpacks/skins02.html` and in `packs/skins02.json` | downloaded, none used yet |
| MPFB region masks | `src/mpfb/data/textures/mpfb_lips.jpg`, `mpfb_eyelids.jpg`, `mpfb_inside-mouth.jpg` and `mpfb_face.jpg` in `https://github.com/makehumancommunity/mpfb2` | CC0, in the repository's `LICENSE.ASSETS.md` | used only by the bake, to leave the lips, the eye openings and the inside of the mouth out of the detail |

Three of the material files in the packs (blindsaypatten_uniform_skin_texture, callharvey3d_midtoned_female and rehmanpolanski_skin_viking_tattoos) start with an AGPL header copied from a MakeHuman template. Those material files are text settings that we do not use. The pack's listing marks all three skins as CC0, and we use only their pictures.

MakeHuman's built-in default skin is not a picture of skin. It is a small lighting sphere per ethnicity, so it cannot serve as a base. MPFB ships no skin pictures of its own, only the small region masks above.

Every skin picture is 2,048 pixels square and covers the whole body. MakeHuman gives the face about 2 pixels per millimetre of skin, which is coarser than our own paint. So a MakeHuman skin can bring the skin's tone and its blotches of 1 to 10 mm. It cannot bring pores or fine grain.

## The texture layouts

Our head's mesh is MakeHuman's own head, cut out of its base mesh by `export_mh.py`. It has the same 4,750 vertices and the same 9,016 triangles in the same order. Our texture layout is not MakeHuman's: `kotor_layout.py` made a new one in November. But every vertex of our mesh still keeps the point of MakeHuman's layout that it had.

So no 3D fitting was needed. The bake tool `mh_skin_bake` finds, for each pixel of our layout, its triangle and its weights in that triangle. The same weights in the same triangle of MakeHuman's layout give the point of the skin picture to read. A vertex on one of MakeHuman's texture seams has two copies with two different points. So the tool takes each corner from the mesh's triangle and not from our layout's vertex: 337 of the 27,048 corners differ between the two.

The face, the eyes, the nose, the lips and the ears land in their places on every head. The slider heads keep MakeHuman's vertex numbers, so the texture follows every shape slider without any further work.

## The sliders

The four sliders sit in the "Base tone" tab, in a part called "Skin texture". With "Texture colour" and "Texture detail" at 0 the paint is exactly as before, because the shader skips the texture entirely.

- **Texture colour** (0 to 1) lays the texture's colour under every other layer, as it is. At 1 the base tone and the colour zones no longer show.
- **Texture detail** (0 to 2) multiplies the base tone by the texture's colour divided by its own local mean within about 6 mm. The base tone and the zones stay, so every skin tone slider still works on every head. At 1 the detail is as strong as in the texture. At 2 its light and dark are twice as strong, and its colour stays as at 1.
- **Detail in colour** (0 to 1, default 1) sets how much of the detail changes the skin's colour and not only its lightness.
- **Texture** picks one of the baked skins by its number. The viewer loads the chosen skin's two pictures and gives them to the GPU painter.

## Faults found, and how each was fixed

A reading, `skin_texture_reading`, compares the painted texture of a head with and without a slider, texel by texel. It flags four kinds of change that look sick: an ashen patch (at least 6 L* lighter and 15% less colourful), a red patch (at least 8 a* redder), a dark patch (at least 12 L* darker) and a cold patch (at least 5 less a* or b*, a green or blue cast). It counts groups of at least 40 touching flagged texels, about 2 mm across. It runs on all 14 player heads.

1. **A green halo under the lower lip and red rims round the nostrils.** MakeHuman's lips and nostrils pulled the local mean, so the skin beside them read as less red than its mean. The fix leaves the lips, the eye openings and the inside of the mouth out of the mean, using MPFB's masks, and fades the detail to nothing over them. The mean is also taken again twice, with less weight on spots far from it.
2. **The nostril holes, a ring under the eyes, and an ashen nose ridge.** MakeHuman paints dark nostrils, a dark eye socket and a highlight down the nose. The fix leaves out any spot darker than half its mean, widens the lids' mask to 5 mm, holds lightening to 1.2 times the mean and darkening to 1.6 times, and keeps each channel within a factor of 1.09 of the spot's lightness change, so no spot turns green, blue or grey.
3. **Raw nose wings and grey patches at "Texture detail" 2.** Doubling the colour part of the detail made them. Above 1 the slider now only deepens the light and dark.

## Readings after the fixes

The readings compare each paint with today's paint of the same head. Each head wears the skin of its own sex and tone: the young light-skinned man or woman, or the young dark-skinned man or woman.

At "Texture detail" 1, 9 of the 14 player heads have no flagged patch at all or only one or two small ones. The largest patch on any head is 2,220 texels, between the nostrils of pfhb04, where the dark woman's skin has a cold spot. The flagged share of a head's texels is at most 0.13% for any one kind of fault.

At "Texture detail" 2, red and cold patches are nearly gone. Two faults remain. Pale women's heads (pfha02, pfha05 and pfhc02) get an ashen strip down the nose ridge, which is 0.4% to 0.6% of their texels. Every head gets darker patches round the nose wings and the inner eye corners, which is 0.2% to 0.9% of its texels. Strength 2 is an exaggeration of the texture, and the reading says it is not clean.

Before the fixes, "Texture detail" 2 flagged up to 1.3% of a head's texels for each kind of fault, with 35 to 264 patches per head.

## What is not right yet

- MakeHuman's male skins have stubble painted on the upper lip, the chin and the scalp. With the detail on, a clean-shaven head gets that stubble. The female skins have none, and they work on men's heads too.
- The texture's colour, the first approach, replaces our skin tone with the texture's. A pale head with a dark skin or a dark head with a pale skin looks wrong, and our tone sliders do nothing to it.
- The detail is soft, because MakeHuman gives the face only about 2 pixels per millimetre. It brings blotches and tone, not pores.
