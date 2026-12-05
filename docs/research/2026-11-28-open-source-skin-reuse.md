# Open source skin reuse

Date: 2026-11-28.
This note asks whether kjk should reuse an open source skin shader, a procedural skin generator or a free skin texture set, instead of building its own procedural skin paint from scratch.
The paint code today lives on branch `head-fold-1127` under `crates/character_customisation/head/head_paint` and `head_paint_gpu`.
Its results look painted and sometimes diseased, so the question is whether a proven open base exists.

## How to read the source marks

- **(read)** means I opened the page, file or API answer myself and read the passage I cite.
- **(search summary)** means I only saw a search engine's summary, so treat the claim as unconfirmed.
- **(not verified)** means I could not confirm the claim from a primary source.
- **(inference)** means the sentence is my own reasoning.

## Short answer

No complete open source skin generator exists that is both permissively licensed and better than what kjk already has.
The best open procedural skin I found is the one in MPFB, the MakeHuman plugin for Blender.
It is GPL-3.0 code, and it is simpler than kjk's own layer stack, so kjk would gain a recipe at most.
The free texture sets that exist are CC0 for MakeHuman skins, and CC BY for one head scan.
Neither set can replace procedural paint, because both are fixed pictures of one look.
The renderer side has a permissive and proven answer, which is Jimenez's separable subsurface scattering with a BSD-style licence.
The earlier note `docs/research/2026-11-28-procedural-skin-that-reads-as-skin.md` argues that paint cannot make light scatter, so that port is the most promising reuse.

## Licence facts that decide most of the question

- kjk is MIT licensed (`docs/research/2026-11-18-open-source-character-customizers.md`, line 32).
- Code under the GPL or AGPL cannot be ported or copied into an MIT repository without changing kjk's licence (same note, line 33).
- MakeHuman splits its licence in two. The source code is AGPL. The assets are "released under CC0 1.0 Universal" (read: [MakeHuman LICENSE.md](https://github.com/makehumancommunity/makehuman/blob/master/LICENSE.md), and the same split in [MPFB LICENSE.md](https://github.com/makehumancommunity/mpfb2/blob/master/LICENSE.md)).
- MPFB uses GPLv3 for its code instead of AGPL (read: [MPFB LICENSE.md](https://github.com/makehumancommunity/mpfb2/blob/master/LICENSE.md)).
- In MPFB, "source code" means "files that contain program logic", including "python files, shell scripts and configuration files". Assets include "Textures" and "JSON data with mesh information" (read: same file).

## Candidates

### 1. MPFB procedural skin (Blender node groups)

**What it ships.**
MPFB 2 has two procedural skin models.
The first is called Enhanced, or "procedural skin". It "adds bumps, structure and color adjustments on top of a diffuse/normal map type material" ([MPFB materials overview, read](https://static.makehumancommunity.org/mpfb/docs/materials/overview.html)).
Its pores come from one Voronoi texture, with sliders for scale, detail, distortion and strength ([Enhanced skin page, read](https://static.makehumancommunity.org/mpfb/docs/materials/skinv1.html)).
It also exposes colour mix-in, brightness, contrast, roughness, clearcoat and subsurface settings (same page).
The second model is called Layered, or "multilayered skin" ([MPFB materials page, read](https://static.makehumancommunity.org/mpfb/docs/materials.html)).
Its source is a set of Python files that each hold one Blender node group.
The files are `nodewrappermpfbskinmastercolor.py`, `nodewrappermpfbskincolorvariation.py`, `nodewrappermpfbskinspot.py`, `nodewrappermpfbskinveins.py`, `nodewrappermpfbskinnormaldermal.py`, `nodewrappermpfbskinnormalunevenness.py` and `nodewrappermpfbskinnavel.py` (read: [repository tree listing](https://github.com/makehumancommunity/mpfb2/tree/master/src/mpfb/entities/nodemodel/v2/composites)).
I opened several of these files and counted their node classes.
The colour variation group is one Noise texture, two Math nodes and a Mix node, with inputs for strength, scale multiplier, detail, roughness, distortion and brightness.
The spot group is one Noise texture and a threshold, with peak and valley inputs.
The veins group uses two Wave textures.
The dermal normal group uses one Voronoi texture into a Bump node.
The unevenness group uses one Noise texture into a Bump node.
The master colour group mixes ten colour layers, with separate overrides for skin, lips, eyelids, fingernails, toenails, genitals, areolae, navel, veins and spots.
The only image textures that ship are small per-region JPEGs under 40 KB in `src/mpfb/data/textures`, plus a 1.4 MB `sss.png` (read: repository tree listing).

**Licence.**
The node group files are Python, so they are GPLv3 under MPFB's own definition.
The JSON node trees `enhanced_skin.json` and `makeskin.json` are "configuration files" or "JSON data". Which of the two they count as is not stated (not verified).
The GitHub API reports the repository licence as `NOASSERTION`, because it has several licence files (read: GitHub API for `makehumancommunity/mpfb2`).

**Can it be bundled or ported?**
Bundling the files is not possible in an MIT repository.
Translating the node graphs into WGSL would produce a derivative work of GPL code (inference, not legal advice).
Reading the recipe and building the same idea from scratch is allowed, because an idea such as "noise for colour variation" is not code.

**How good does it look?**
I found no showcase render and no reputable review. The Enhanced page has one screenshot of a settings panel and no before-and-after images (read: [Enhanced skin page](https://static.makehumancommunity.org/mpfb/docs/materials/skinv1.html)).
The MPFB docs say the Layered model "increases" detail at the cost of render time (search summary).
In structure it is a stack of noise layers over a base texture, so I expect it to be weaker than kjk's Voronoi net with flow (inference).

**Fit and effort for kjk.**
Borrow the recipe only.
The useful idea is the list of separate colour layers per region (skin, lips, eyelids, nails, veins, spots) with one override each.
kjk's colour zones already cover most of that.
Effort is about half a day to read it and compare, and it would not replace anything.

### 2. MakeHuman skin textures (CC0)

**What it ships.**
MakeHuman publishes three CC0 skin packs: Skins 01 (natural female), Skins 02 (natural male) and Skins 03 (non-natural) ([asset packs page, read](https://static.makehumancommunity.org/assets/assetpacks.html)).
The page gives no texture count, size or resolution for them (read).
MakeHuman's FAQ says skin PNGs are "in the span between 1024x1024 and 8192x8192" ([how to create skin textures, read](https://static.makehumancommunity.org/assets/creatingassets/faq/how_can_i_create_skin_textures.html)).
Third-party OpenGameArt copies of two of them, from the community asset repository, are 2048x2048 and CC0 (search summary: [toigo natural male skin](https://opengameart.org/content/toigo-natural-male-skin)). I could not open that page myself (HTTP 403).
The built-in default skin is not a photo. It is a tiny "litsphere" lookup image per ethnicity (25 to 52 KB each) with automatic blending by ethnicity, plus subsurface scale values of 4, 2 and 1 for red, green and blue (read: [`default.mhmat`](https://github.com/makehumancommunity/makehuman/blob/master/makehuman/data/skins/default.mhmat), [file sizes from the repository tree](https://github.com/makehumancommunity/makehuman/tree/master/makehuman/data/litspheres)).

**Licence.**
The assets are CC0 ([MPFB LICENSE.ASSETS.md, read](https://raw.githubusercontent.com/makehumancommunity/mpfb2/master/LICENSE.ASSETS.md)).
The default skin file says it "was explicitly released as CC0 in september 2020" (read: `default.mhmat`).
CC0 allows bundling, modification and commercial use with no attribution.
The skin pack repository itself was not located. The `makehumancommunity` organisation has no repository named `makehuman-assets` (read: GitHub API organisation listing), so the download comes from the asset page and I could not read a file list (not verified).

**How good does it look?**
I found no review of the quality of the stock skins, and no showcase images (not verified).
Community material points the other way: the people who use them add pore bump maps and subsurface scattering on top, and sell higher-resolution packs (search summary: [Blender Artists thread](https://blenderartists.org/t/jdjames89-sketchbook/585122), [Skins Vol.0](https://rpatterson-smokeworks.itch.io/skins-vol0)).

**Fit and effort for kjk.**
These textures are painted for MakeHuman's own UV layout, which has an "Annotated Skin" showing which body part sits where ([FAQ, read](https://static.makehumancommunity.org/assets/creatingassets/faq/how_can_i_create_skin_textures.html)).
Whether kjk's head uses that UV layout is not stated in the notes I checked (not verified).
If it does, a skin can go in as a base albedo layer under the procedural layers. Effort is one to two days, including tone matching and a check of the seams.
If it does not, the texture must be re-projected to the KOTOR head UV, which is a larger job and loses sharpness.
A cheaper use is to treat the packs as a measured reference. Sample the colour of the forehead, cheek, nose and chin on each pack skin, and compare the zone colours with kjk's output.

### 3. Lee Perry-Smith head scan (CC BY 3.0)

**What it ships.**
It is one photogrammetry head scan from Infinite Realities, released in 2010 ([CG Channel, search summary](https://www.cgchannel.com/2010/09/infinite-realities-releases-free-photorealistic-head-model/)).
The three.js repository ships a copy with a colour map, a specular map, a tangent normal map and a 4096 displacement map (read: [GitHub listing of the folder](https://github.com/mrdoob/three.js/tree/dev/examples/models/gltf/LeePerrySmith)).
The three.js colour map is only 148 KB, so it is a reduced copy (read: same listing).

**Licence.**
The bundled licence file says "Infinite, 3D Head Scan by Lee Perry-Smith is licensed under a Creative Commons Attribution 3.0 Unported License" and "Permissions beyond the scope of this license may be available at http://www.ir-ltd.net/" (read: [license file in three.js](https://raw.githubusercontent.com/mrdoob/three.js/dev/examples/models/gltf/LeePerrySmith/LeePerrySmith_License.txt)).
CC BY allows commercial use and redistribution if the credit is kept.
That fits a shipped open source game, if the credits screen names the author.

**How good does it look?**
It is a real scan, so it carries real skin structure. It is also one person with baked-in lighting that I did not check (not verified).

**Fit and effort for kjk.**
It cannot become a base layer, because one real face does not suit KOTOR characters of every species and age.
Its strongest use is as a measuring reference. Measure its pore density, pore size, furrow spacing and colour zone values from the displacement and colour maps, and set kjk's defaults to those numbers.
Effort is one day.

### 4. Tileable skin detail sets

- **TextureCan "Human Face Skin Texture (Skin 0001)".** The page labels its textures "(CC0 Textures)" and offers 1K, 2K and 4K packs plus an SBSAR file for changing skin colours. Its maps are base colour, normal, roughness, displacement and ambient occlusion ([read](https://texturecan.com/details/574)). The licence page returned HTTP 404, so the CC0 claim rests on the page label alone (not verified).
- **Sketchfab "Human Materials 1".** The author wrote "CC0 free to use however you want", while the licence field says CC Attribution. It has 2K seamless maps ([read](https://sketchfab.com/3d-models/human-materials-1-cc0-be48a7526b304914b7c9f45c289b2ecf)). I would treat it as CC BY.
- **Poly Haven and ambientCG.** I queried both APIs. Poly Haven has 873 textures and none is skin or human. ambientCG returned one hit for "skin", which is Leather008 (read: [Poly Haven API](https://api.polyhaven.com/assets?t=textures), [ambientCG API](https://ambientcg.com/api/v2/full_json?q=skin&type=Material&limit=20)). Poly Haven says all its assets are CC0 (search summary).
- **Blender Studio Human Base Meshes.** It is a CC0 bundle of 17 meshes (search summary: [CG Channel](https://www.cgchannel.com/2023/06/download-blender-studios-free-human-base-meshes)). I found nothing about skin textures in it. The Blender wiki page returned HTTP 403, so I could not read the contents (not verified).

**Fit and effort for kjk.**
A tileable skin photo could serve as a fine detail layer for the pores and grain, but a photo carries lighting and colour that fight the paint (inference).
The better use is to take its normal or displacement map as an exemplar and measure its spectrum.
Effort is one day. The value is low, because kjk already generates pores.

### 5. MB-Lab and ManuelbastioniLAB

**What it ships.**
It ships Blender skin shaders. Version 1.6.3 added "basic procedural pore and skin cell bump mapping", 1.7.0 a freckle generator and 1.7.6 "MBLab Skin 2", and 1.8.0 added texture maps for subsurface, roughness, specular, bump and displacement with the shader "MBLabSkin3" (search summary: [MB-Lab changelog and wiki results](https://www.github.com/animate1978/MB-Lab/discussions/399)).

**Licence.**
Python files are GPL 3. All data files, "all the images and all the json files", are AGPL 3 (read: [`license.txt`](https://raw.githubusercontent.com/animate1978/MB-Lab/master/license.txt)).
The repository is archived, and the last push was 2024-07-21 (read: GitHub API for `animate1978/MB-Lab`).

**Verdict.**
Do not use it. The AGPL data cannot enter an MIT game, and the project is dead.

### 6. Blender shaders by individuals and on markets

- **Eugenio Pignataro's free "HumanSkinShader.blend".** It is free to download, and it has procedural pores. The article states no licence (read: [80.lv article](https://80.lv/articles/free-procedural-skin-shader-for-blender)). With no licence, the default is all rights reserved, so it cannot be reused.
- **Paid shaders on Superhive and Blender Market.** They are sold as royalty free for renders. One listing states that redistribution of the node setups requires permission (search summary: [Superhive listings](https://superhivemarket.com/products/procedural-skin-shader/docs)). They cannot ship in a game.
- **Substance Share graphs.** I did not check any licence (not verified).

### 7. Research code

Weiss et al. 2023 is the paper behind kjk's Voronoi pore and furrow net. I found no code release or repository for it. The supplementary PDF says the original runs on CUDA and OpenGL and draws into a 16k displacement map (search summary: [Disney Research project page](https://studios.disneyresearch.com/?p=42514)).
FLAME's texture model is CC BY-NC-SA, and FaceScape, Headspace and the Max Planck datasets are non-commercial (read: `docs/research/2026-11-17-head-scan-datasets.md`, lines 21 to 29 and 190). None of them can ship.

## Renderer side

The earlier kjk note says paint cannot make light scatter, and that the soft look of skin comes from subsurface scattering in the renderer ([GPU Gems 3 chapter 14, cited there](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-14-advanced-techniques-realistic-real-time-skin)).
So the renderer may matter more for "painted and diseased" than any texture set.

- **Jimenez separable subsurface scattering.** The repository `iryoku/separable-sss` has a BSD-style licence. It requires the copyright notice, and binary redistributions must say "Uses Separable SSS. Copyright (C) 2011 by Jorge Jimenez and Diego Gutierrez." ([read: repository page](https://github.com/iryoku/separable-sss), [LICENSE.txt](https://raw.githubusercontent.com/iryoku/separable-sss/master/LICENSE.txt)). It ships a header, `SeparableSSS.h`, that computes the blur kernel, and a DirectX 10 demo (read: repository page). I did not verify the shader language or any demo asset licences (not verified). A WGSL port is a screen-space blur in two passes that reads depth. Effort is three to five days, including the kjk renderer hookup (inference). Licence fit is good.
- **Filament.** It is Apache-2.0 (read: GitHub API for `google/filament`). Its material guide lists a `subsurface` shading model with thickness, subsurface colour and subsurface power parameters (read: [Materials source](https://github.com/google/filament/blob/main/docs_src/src_markdeep/Materials.md.html), section headings only). I could not open the section text, so I do not know how close this is to real skin scattering. I expect it to be a cheap translucency approximation (inference, not verified).
- **Godot.** Its StandardMaterial3D has subsurface scattering for Forward+ only (read: [Godot docs](https://docs.godotengine.org/en/stable/tutorials/3d/standard_material_3d.html)). Godot is MIT licensed (read: GitHub API). Its implementation could be read as a second reference, but I did not open the source.
- **Bevy.** I found no subsurface scattering feature. A related open issue asks for a mesh thickness prepass ([bevyengine/bevy issue 14487](https://github.com/bevyengine/bevy/issues/14487)). The status of that issue was open at the time of the search. I did not check whether kjk's renderer is plain Bevy, so the hookup cost is unknown.
- **Pre-integrated skin shading and NVIDIA FaceWorks.** I did not verify any code licence for either (not verified).

## Ranked recommendation

1. **Port Jimenez's separable subsurface scattering to the renderer.** The licence is permissive, the technique is proven, and it addresses the one effect that paint cannot fake. Effort is three to five days. Before starting, check what blur the kjk head renderer already has, because the notes I read did not say.
2. **Do not adopt any open skin generator. Keep building kjk's own paint.** I found none that is permissively licensed and better. The nearest, MPFB's procedural skin, is GPL-3.0 and is a plain stack of noise layers.
3. **Check the CC0 MakeHuman skins as a base layer, but only after confirming the UV question.** If kjk's head shares MakeHuman's UV layout, a skin from Skins 01 or 02 can sit under the procedural layers at no licence cost. If it does not, use them only as colour references. Effort is one to two days.
4. **Use the Lee Perry-Smith scan as a measurement reference only.** Take pore density, furrow spacing and zone colours from it, and credit the author if any derived file is shipped. Effort is one day.
5. **Skip the tileable photo sets, MB-Lab, the paid Blender shaders and the research datasets.** The photo sets add little over kjk's own pores. MB-Lab is AGPL and archived. The paid shaders forbid redistribution. The research datasets are non-commercial.

## What I could not verify

- Whether the kjk head texture uses MakeHuman's UV layout.
- The file count, file sizes and resolutions of MakeHuman Skins 01, 02 and 03, and where their files live in a repository.
- Any showcase image or reputable review of MPFB's procedural skin or of MakeHuman's stock skins.
- The legal class of MPFB's `enhanced_skin.json` (asset or configuration file).
- The CC0 status of TextureCan Skin 0001 beyond its page label.
- The contents of Blender Studio's Human Base Meshes bundle.
- The text of Filament's subsurface section, and any code licence of pre-integrated skin shading, NVIDIA FaceWorks or Substance Share graphs.
