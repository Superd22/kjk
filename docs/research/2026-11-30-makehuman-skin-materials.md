# MakeHuman skin materials, shaders and skin packs

Date: 2026-11-30. This note is the reference for MakeHuman 1.x's skin side: the `.mhmat` material format, the shaders that draw skin, every skin in the four official CC0 skin packs, the face parts (lips, eyelids, mouth, teeth, tongue, brows, lashes, eyes), the makeup assets, and the licences. It extends three earlier notes and does not repeat them: `docs/research/2026-11-28-makehuman-skin-base.md` (how the CC0 skins reach our layout), `docs/research/2026-11-30-lips-makehuman-texture-and-shading.md` (section "MakeHuman 1.x") and `docs/research/2026-11-28-open-source-skin-reuse.md`. MPFB2's Blender materials are covered by another note.

## Summary

MakeHuman 1.x has no real skin shader. Its viewer draws skin with a "litsphere", a 256 by 256 picture of a lit ball that is looked up with the surface's direction as seen from the camera. The skin's colour picture is multiplied by that lookup and by a brightness correction. There are no lights, no specular highlight and no subsurface scattering in the viewer. Subsurface scattering exists only in the optional offline OpenGL render, which bakes a light map in texture space, blurs its red channel by about 3.4 mm and its green channel by about 1.7 mm, and multiplies it into the colour.

Every skin in the packs is one colour picture of the whole body. Of the 79 skin materials in the four packs, 74 have a 2,048 pixel picture, 4 have a 4,096 or 4,050 pixel picture, and one (toon01) has none. Only 7 ship any other map. Two are human and useful to us: Mindfront's "Aksel" and "male African middle-aged" skins each ship a 2,048 pixel tangent-space normal map and a specular map. MakeHuman itself never reads those specular maps, because their material files use a key name the parser does not know. On the face, the two normal maps hold fine grain, the lip outline and the lip grain, and the eyelid folds. The lips tilt the normal 1.7 to 2 times as much as the face skin does. No pack ships a roughness, subsurface, displacement or ambient occlusion map for skin.

Skin colour, ethnicity and age reach the skin material in one way only. The default skin (no picture) blends three ethnic litspheres and three ethnic colours by the ethnic sliders' weights. Age and gender never touch the material.

Makeup in MakeHuman is always baked into a whole-body skin picture. The packs hold eight makeup skins by Margaret Toigo (lipstick, eye shadow, eyeliner and blush), all CC0. Each one is a copy of a plain skin with paint added on three zones that line up exactly with the UV layout: the lips, the eyelids and two cheek ovals. MakeHuman has no layer or decal system, so a community "smokey eyes" overlay (CC0) is a transparent 2,048 pixel picture meant to be composited outside MakeHuman.

All the pictures and material files we would use are CC0. The GLSL shaders and the parser are AGPL code, so we may reuse their ideas and numbers but not their text. Four skin material files carry a stale AGPL header from a template, and the litsphere pictures are stamped "Lic. AGPL" in a corner even though MakeHuman's licence file puts all textures under CC0.

## How to read the source marks

- **(read)** means I opened the file or page and read the passage. The path or URL follows.
- **(measured)** means I computed the number from the file with a script. The script is listed at the end.
- **(inference)** means the sentence is my own reasoning.
- **(not verified)** means I could not confirm it from a primary source.

`MH` stands for the MakeHuman 1.x repository, cloned at commit a8bc2d54 (2024-06-26) from `https://github.com/makehumancommunity/makehuman` into `<R>/mhskin/mh/makehuman`. `REL` stands for the data folder of the official MakeHuman 1.2.0 macOS release, `https://files.makehumancommunity.org/releases/makehuman-community-1.2.0-macos.zip`, unpacked at `<R>/mhskin/x/rel120/MakeHuman.app/Contents/Resources/makehuman/data`. `<R>` is `/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research`. The packs are unpacked under `<R>/mhskin/x/<pack>`.

The git repository does not hold the litspheres the skins use (`lit_standard_skin.png`, `lit_matte.png` and others). They come from a separate assets repository, `makehumancommunity/makehuman-assets`, which no longer exists on GitHub (read: `MH/download_assets_git.py` line 60, and the GitHub API answers 404). The 1.2.0 release ships them, so this note reads them from `REL/litspheres`.

The parser in 1.2.0 (`shared/material.py` in the release zip) is byte-identical to the one on master. The parser in the 1.3.2 package on PyPI differs only in line endings (measured: `cmp` and `diff -w`). The shaders in 1.2.0 are byte-identical to master (measured). So everything below holds for MakeHuman 1.1, 1.2 and 1.3 (inference for 1.1, which I did not open).

## The .mhmat material format

### How a file is read

The parser is `Material.fromFile` in `MH/shared/material.py`, lines 332 to 487 (read).

- The file is read as UTF-8, line by line. Each line is split on white space.
- A line whose first word is exactly `#` or `//` is a comment. A line such as `#comment` with no space is not a comment by that rule, but it is still ignored, because no key matches it.
- Any key the parser does not know is silently ignored. There is no warning. This matters, because several pack files use key names that MakeHuman never reads (see "Keys in the packs that MakeHuman ignores" below).
- A boolean is true when its word is `yes`, `enabled` or `true`, in any case. Any other word is false.
- A colour takes three numbers. Each is clamped to 0 to 1.
- A texture path is looked up first next to the material file, then through MakeHuman's search of its data folders (`getpath.thoroughFindFile`). A `data/...` prefix is therefore found from anywhere.
- `shader` names a shader without its suffix. The parser looks for `<name>_vertex_shader.txt`, `<name>_fragment_shader.txt` or `<name>_geometry_shader.txt`.
- After the last line, the parser applies the `shaderConfig` switches it found (see "Which shader features turn on").

### Every key MakeHuman 1.x reads

Defaults come from `Material.__init__` (lines 189 to 268, read). "Uniform" means the value is passed to the GLSL program under that name. "Not used by the viewer" means no shader in `MH/data/shaders/glsl` reads it (read: all six shader pairs).

| Key | Value | Default | What MakeHuman does with it |
|---|---|---|---|
| `name` | one word | `UnnamedMaterial` | The material's name. Only the first word is kept. |
| `description` | rest of line | "<name> material" | Shown in the material chooser. |
| `tag` | rest of line | none | Adds a tag for the library filters. It can repeat. |
| `ambientColor` | 3 floats | 1, 1, 1 | Uniform `ambient`. The phong shader multiplies it by the light's ambient colour. The litsphere shader ignores it. The offline render's light map does not use it. |
| `diffuseColor` | 3 floats | 1, 1, 1 | Uniform `diffuse` (with `opacity` as its fourth value). The phong shader multiplies the light's diffuse term by it. The litsphere shader ignores it, so a skin's `diffuseColor 0.5 0.5 0.5` has no effect in the viewer. Exports write it as the material's colour (the OBJ writer writes it as `Kd`, read: `MH/shared/wavefront.py` lines 255 to 270). The offline render multiplies the scene's ambient light by it. With `autoBlendSkin`, it is replaced by the ethnic blend colour. |
| `diffuseIntensity` | float | none | Deprecated. The parser logs a warning and drops it. |
| `specularColor` | 3 floats | 1, 1, 1 | Uniform `specular` (with `shininess` as its fourth value). Phong only. |
| `specularIntensity` | float | none | Deprecated, dropped with a warning. |
| `shininess` | float, clamped 0 to 1 | 0.2 | Phong uses `shininess × 255` as its specular exponent. The default skin's 0.96 would mean an exponent of 245, but the default skin uses the litsphere shader, which ignores it. |
| `emissiveColor` | 3 floats | 0, 0, 0 | Uniform `emissive`. Phong adds it to the output. The litsphere shader ignores it. The system skins set 0.196, 0.102, 0.102, which therefore does nothing in the viewer. |
| `viewPortColor` | 3 floats | 0, 0, 0 | A flat colour for exporters and MPFB. Setting it also turns on "has view port colour". |
| `viewPortAlpha` | float, 0 to 1 | 1 | Same, for alpha. |
| `opacity` | float, 0 to 1 | 1 | The fourth value of the `diffuse` uniform. |
| `translucency` | float, 0 to 1 | 0 | Stored and written back. No shader reads it. |
| `shadeless` | bool | false | Turns lighting off for the object. The offline render sets it after baking its light map. |
| `wireframe` | bool | false | Wireframe drawing. |
| `transparent` | bool | false | Turns on blended drawing. Eyebrows, eyelashes and eyes set it. |
| `alphaToCoverage` | bool | true | Uses multisample alpha to coverage when `transparent` is on. |
| `backfaceCull` | bool | true | Brows and lashes set it to false. |
| `depthless` | bool | false | Draws without depth testing. |
| `castShadows`, `receiveShadows` | bool | true, true | Stored. The viewer has no shadows (inference: no shader samples a shadow map). |
| `autoBlendSkin` | bool | false | Replaces `diffuseColor` and the uniform `litsphereTexture` with the ethnic blend (see "Skin colour, ethnicity and age"). Only the default skin and `toon01` use it. |
| `diffuseTexture` | path | none | Uniform `diffuseTexture`, define `DIFFUSE`. |
| `bumpmapTexture`, `bumpmapIntensity` | path, float 0 to 1 | none, 1 | Define `BUMPMAP`, uniforms of the same names. No shader declares `BUMPMAP`, so a bump map is never drawn in the viewer. |
| `normalmapTexture`, `normalmapIntensity` | path, float 0 to 1 | none, 1 | Define `NORMALMAP`. The litsphere shader uses it. A normal map turns the bump map off. |
| `displacementmapTexture`, `displacementmapIntensity` | path, float 0 to 1 | none, 1 | Define `DISPLACEMENT`. No shader uses it. |
| `specularmapTexture`, `specularmapIntensity` | path, float 0 to 1 | none, 1 | Define `SPECULARMAP`. No shader uses it. The OBJ export writes it as `map_Ks`. |
| `transparencymapTexture`, `transparencymapIntensity` | path, float 0 to 1 | none, 1 | Define `TRANSPARENCYMAP`. No shader uses it. |
| `aomapTexture`, `aomapIntensity` | path, float 0 to 1 | none, 1 | Define `AOMAP`. The litsphere and phong shaders multiply the colour by it. The offline render multiplies its ambient term by `mix(AO, white, aomapIntensity)`. |
| `sssEnabled` | bool | false | Turns on the offline render's subsurface option for the skin. The viewer ignores it. |
| `sssRScale`, `sssGScale`, `sssBScale` | float, at least 0 | 0, 0, 0 | The offline render's blur levels. `sssBScale` is never read (see "Subsurface scattering in the offline render"). |
| `shader` | path without suffix | none | The GLSL program. Without one, MakeHuman uses fixed-function OpenGL. |
| `uvMap` | path to `.mhuv` | none | Replaces the mesh's texture coordinates. `uvs/default.mhuv` means "the default layout". |
| `shaderParam` | name and value | none | A custom uniform. A number becomes a float. Two or more values become a list of floats. Anything else is treated as a path and becomes a texture. The names of the material's own uniforms (`diffuse`, `ambient`, `specular`, `emissive` and the texture names) are protected and raise an error. |
| `shaderDefine` | word | none | A custom GLSL `#define`. The eight config defines are protected. |
| `shaderConfig` | switch and bool | all true | Eight switches: `diffuse`, `bump`, `normal`, `displacement`, `spec`, `vertexColors`, `transparency`, `ambientOcclusion`. An unknown switch logs a warning. |

The litsphere is not a key of its own. It is passed as `shaderParam litsphereTexture <path>`, and `shaderParam AdditiveShading <float>` sets the litsphere shader's blend (read: `MH/data/shaders/glsl/litsphere_fragment_shader.txt`).

### Which shader features turn on

`_updateShaderConfig` (lines 956 to 1016, read) adds a define only when three things hold. The `shaderConfig` switch must be true. The texture must be set. The shader must declare the define or the texture's uniform. `VERTEX_COLOR` is added whenever its switch is on. A normal map wins over a bump map: `BUMPMAP` is set only when there is no usable normal map. The defines are sorted, because the shader cache keys on them.

### The writer

`toFile` (lines 511 to 620, read) writes keys in this order: name, description, the colours, shininess, opacity, translucency, the drawing flags, each texture with its intensity, the subsurface block only when `sssEnabled` is true, `uvMap`, `shader`, the custom `shaderParam` and `shaderDefine` lines, and the `shaderConfig` lines. This is why most pack files look alike: they were saved by MakeHuman's material editor.

### Keys in the packs that MakeHuman ignores

These keys appear in pack files but are not in the parser's list, so MakeHuman drops them without a word (measured over all 130 material files in the six packs, checked against the list above).

| Key | Files | Effect |
|---|---|---|
| `specularTexture` | mindfront_aksel_skin, mindfront_skin_male_african_middleage (skins02), callharvey3d_baboon_people (skins03), flower-angel_red_head_skin (skins01) | The specular maps are never loaded. The correct key is `specularmapTexture`. flower-angel's file `redheadspec` is also missing from the pack. |
| `bumpTexture` | all 12 system eyebrows (eyebrow001 to eyebrow012) | The bump map is never loaded. The correct key is `bumpmapTexture`. |
| `license`, `metallic`, `ior` | sohh_female_zombie_skin (skins03) | Written by the newer MakeSkin tool. MakeHuman 1.x drops them. |
| `author` | xhado84_young_asian_female_body_suit_gold (skins03) | Dropped. |

MPFB's own key list accepts `bumpTexture` as an alias of `bumpmapTexture`, but it has no alias for `specularTexture` (read: `mpfb2/src/mpfb/entities/material/mhmatkeys.py` lines 95 to 108). So the Mindfront specular maps are probably ignored by MPFB too (inference). MPFB also adds keys MakeHuman 1.x does not know, such as `roughnessmapTexture`, `metallicmapTexture`, `subsurfaceColorMapTexture`, `roughness`, `metallic`, `ior` and `blendMaterial` (read: same file). The other note covers them.

## MakeHuman's shaders

The shaders are in `MH/data/shaders/glsl` (read). There are six vertex and fragment pairs: `litsphere`, `phong`, `normalmap`, `skin`, `toon` and `xray`. Only `litsphere` and `phong` are named by skin, eye, teeth, tongue, brow and lash materials (measured over all pack files). The Mindfront brows and lashes name `normalmap`. I did not read `toon` and `xray` line by line, because no skin uses them.

### The litsphere shader, step by step

This is the shader of the default skin, of every system skin, and of most community skins (read: `litsphere_vertex_shader.txt` and `litsphere_fragment_shader.txt`, GLSL 1.20).

1. The vertex shader turns the vertex normal into view space: `n = normalize(gl_NormalMatrix × normal)`. With `NORMALMAP`, it also builds a tangent frame in view space. The tangent comes from a per-vertex `tangent` attribute, and the binormal is `cross(n, tangent)`.
2. With `NORMALMAP`, the fragment shader reads the normal map and decodes it as `n_t = (2 × rgb − 1) × normalmapIntensity`. It then turns it into view space with the tangent frame and normalises it. The intensity scales all three components before normalising, so it does not flatten the normal (inference from the order of the operations). Without a normal map, it uses the interpolated vertex normal.
3. The shader looks up the litsphere at `uv = n.xy × 0.495 + 0.5`. A normal facing the camera reads the centre of the picture. A normal at right angles to the view reads the rim of the disc. The factor 0.495 keeps the lookup 0.5% inside the picture's edge.
4. With `VERTEX_COLOR`, the lookup is multiplied by the vertex colour.
5. With `DIFFUSE`, the output is `shading × diffuse × (2 − mean(shading))`, where `mean` is the average of the three channels of the lookup. With a uniform `AdditiveShading` a, the output is `(1 − a) × that + a × (shading + diffuse)`. The default of a is 0. The alpha is the diffuse picture's alpha.
6. Without `DIFFUSE`, the output is the lookup alone. This is how the default skin is drawn: its colour is the litsphere's own colour.
7. With `AOMAP`, the output is multiplied by the ambient occlusion picture.

The factor `2 − mean(shading)` lifts dark lookups more than bright ones. A lookup of grey 0.5 gives 0.5 × 1.5 = 0.75 of the diffuse colour. A lookup of 1.0 gives 1.0 of it. So the shader compresses the litsphere's contrast (inference from the formula).

There is no light, no view vector and no specular term. The litsphere is fixed to the camera, so turning the model never moves the light (inference from the shader using only the view-space normal). The shader does no sRGB conversion. It multiplies 8-bit picture values as if they were linear (inference: no conversion in either shader).

What this does to a skin, computed from `REL/litspheres/lit_standard_skin.png` (measured):

| Where on the ball | Lookup (0 to 255) | Factor 2 − mean | Multiplier on the skin picture (R, G, B) |
|---|---|---|---|
| Centre (facing the camera) | 155, 146, 143 | 1.42 | 0.86, 0.81, 0.80 |
| Rim (edge-on) | 108, 83, 78 | 1.65 | 0.70, 0.54, 0.50 |
| Brightest point (upper right) | 179, 173, 171 | 1.32 | 0.93, 0.90, 0.89 |

So the litsphere darkens the edge of the face by about 20% in red and 37% in blue, and warms it. That is a cheap stand-in for subsurface scattering (inference). The picture is brightest toward the top and right. Its upper third is on average twice as light as its lower third (140 against 72 in luminance, measured), so the fixed light comes from above.

### The litspheres

All are 256 by 256 except `lit_toon01.png` at 800 by 800 (measured from `REL/litspheres`). Each one is a lit ball on a grey background, with "(c) MakeHuman" and "Lic. AGPL" printed in its corners. A contact sheet is at `<R>/mhskin/litspheres_sheet.png`.

| File | Used by | Centre RGB | Rim RGB | Mean RGB inside the disc |
|---|---|---|---|---|
| `lit_standard_skin.png` | every system skin and most community skins | 155, 146, 143 | 108, 83, 78 | 131, 110, 105 |
| `lit_caucasian.png` | none in the packs | byte-identical to `lit_standard_skin.png` (measured with `cmp`) | | |
| `lit_asian.png` | none in the packs | 155, 135, 128 | 110, 71, 61 | 132, 98, 87 |
| `lit_african.png` | none in the packs | 97, 77, 69 | 52, 33, 29 | 73, 49, 42 |
| `lit_caucasian_sweat.png`, `lit_asian_sweat.png`, `lit_african_sweat.png` | none in the packs | about 10 to 25 levels brighter at the centre than the plain ones, the same at the rim | | |
| `skinmat_caucasian.png` | the default skin's ethnic blend | 164, 104, 83 | 115, 48, 32 | 139, 70, 51 |
| `skinmat_asian.png` | the default skin's ethnic blend | 155, 103, 84 | 110, 43, 24 | 132, 68, 45 |
| `skinmat_african.png` | the default skin's ethnic blend | 115, 84, 72 | 76, 50, 45 | 95, 60, 52 |
| `skinmat_eye.png` | all nine eye materials | 61, 43, 32 | 81, 56, 51 | 57, 37, 30, with white highlight dots up to 191 |
| `lit_matte.png` | tongue01, three skins03 skins | 127, 127, 127 | 72, 72, 72 | 99, 99, 99 |
| `lit_leather.png` | sohh_female_zombie_skin | 221, 217, 217 | 114, 103, 101 | 152, 144, 142 |
| `lit_toon01.png` | the `toon01` skin | flat white and grey with a black rim | | |
| `lit_hair.png`, `lit_refl_sharp*.png` | hair and clothes | grey | | |

### The default skin and the ethnic blend

`MH/data/skins/default.mhmat` (read) has no picture. It sets `autoBlendSkin true`, the litsphere shader, `shaderConfig diffuse false`, ambient 0.11, specular 0.3, shininess 0.96, and `sssRScale 4`, `sssGScale 2`, `sssBScale 1`. Its colour on screen is therefore the blended `skinmat_*` litsphere alone.

`EthnicSkinBlender.update` in `MH/apps/autoskinblender.py` (read) does the blend:
1. It reads the three ethnic weights, caucasian, african and asian. MakeHuman keeps them summing to 1 (read: `MH/apps/human.py` `_setEthnicVals`, lines 847 to 885). When one slider moves, the other two are rescaled in proportion to fill the rest.
2. If only one weight is above 0, the litsphere is that ethnicity's picture.
3. Otherwise it mixes the first two pictures with their weights, `round(w1 × A + w2 × B)`, in 8-bit values. If there is a third, it mixes the result with weight 1 and the third picture with its weight. Because the weights sum to 1, the result is the weighted average of the three pictures (inference). The mix happens on stored 8-bit values, with no linear conversion.
4. The blend colour is `asian × (0.721, 0.568, 0.431) + african × (0.207, 0.113, 0.066) + caucasian × (0.843, 0.639, 0.517)`. It replaces the material's `diffuseColor`. The litsphere shader does not use it. Exporters do, and MakeHuman's socket server sends it to MPFB as `skinColor` (read: `MH/plugins/8_server_socket/meshops.py` lines 215 to 217).
5. The result is cached, and rebuilt only when the weights change.

### The phong shader

`phong_vertex_shader.txt` and `phong_fragment_shader.txt` (read) do one-light Blinn-Phong per pixel, with OpenGL light 0:
- `colour = ambient_light × ambient × tex + diffuse_light × diffuse × max(N·L, 0) × tex`
- plus `specular_light × specular × max(N·H, 0)^(shininess × 255)` where N·L is above 0
- plus `emissive`
- `tex` is the diffuse picture times the AO picture, or white without a picture. The alpha is the picture's alpha.

Teeth, system eyebrows, system eyelashes and 18 community skins use it. The Toigo skins (all makeup skins among them) use phong with `shininess 1`, which gives an exponent of 255 and a tiny highlight, and `specularColor 0.027`, which makes that highlight almost invisible (measured from the files, inference about the look).

### The normalmap and skin shaders

`normalmap_fragment_shader.txt` (read) is per-pixel Phong in tangent space. It uses a diffuse and a normal map, OpenGL's fixed material colours and `reflect` for the highlight. The Mindfront brows and lashes name it, but they set every `shaderConfig` switch to false, give no picture, and set `diffuseColor 0 0 0`. So they draw black (inference).

`skin_vertex_shader.txt` and `skin_fragment_shader.txt` (read) are an older shader that no material names (measured: no `.mhmat` in the repository, the release or the packs refers to it). It is still worth knowing, because it is the only one with a skin idea in it. It looks up a one-dimensional "colour temperature" gradient with `s = clamp(N·L × ao.b, 0.01, 0.99)`, so the light's colour changes with how much the surface faces it. Its comment says that `diffuse_color makes it too dark`, so the shader drops the material's diffuse colour.

### Subsurface scattering in the offline render

The "Render" tab's OpenGL renderer has a "lightmapSSS" option. `MH/plugins/4_rendering_opengl/mh2opengl.py` lines 56 to 83, `MH/shared/projection.py` lines 281 to 420 and `MH/shared/image_operations.py` lines 49 to 95 hold the code (read). These are its steps:

1. **Light per vertex.** For each scene light, each vertex gets `clamp(dot(normalize(light − position), normal) × 256, 0, 255)`. The light's position is first turned back by the camera's rotation, so the light follows the view.
2. **Into texture space.** The vertex values are drawn as colours into a 1,024 by 1,024 picture in UV space (on the GPU when possible). Seams are padded by `sssRScale` pixels.
3. **Several lights and ambient.** Each light's map is multiplied by its colour, and the maps are added. With more than one light, the sum is rescaled so that its brightest texel is 255. The ambient map is `scene ambience × diffuseColor`, times `mix(AO map, white, aomapIntensity)` when the material has an AO map. The final light map is `L + (1 − L) × ambient`.
4. **Scattering.** The green channel is blurred with level `sssGScale`. The red channel is blurred with level `sssRScale`. The blue channel is not blurred. `sssBScale` is never read.
5. **The blur.** It is a separable Gaussian of 13 taps. Tap k (from −6 to 6) has weight `exp(−0.1 × (3.333 k / level)²)`, normalised to sum 1. In pixels, that is a standard deviation of `0.671 × level`. The kernel is cut at 6 pixels.
6. **Combine.** The three channels are recombined, resized to the diffuse picture's size, multiplied with the diffuse picture, and the model is drawn shadeless with that picture.

With the skins' values `sssRScale 5` and `sssGScale 2.5`, the red blur has a standard deviation of 3.4 pixels and the green one 1.7 pixels on the 1,024 light map (measured from the formula). The face gets about 1 pixel per millimetre at 1,024 (inference from the 2 pixels per millimetre at 2,048 in the skin base note). So red light spreads about 3.4 mm, green about 1.7 mm, and blue not at all. The red blur is cut at 1.8 standard deviations, so its tails are clipped (inference).

## Skin colour, ethnicity and age

- The ethnic sliders change the default skin's litsphere and colour, as described above. They change nothing on a skin that has a picture, because no pack skin sets `autoBlendSkin` (measured: only `default.mhmat` and `toon01.mhmat` set it).
- Age, gender, muscle, weight and the other macro sliders never touch the material (read: `autoskinblender.py` reads only the three ethnic weights, and nothing else in `MH/apps`, `MH/lib`, `MH/shared` or `MH/plugins` calls the skin blender or changes the skin material on a macro change).
- MakeHuman never picks a skin picture by age or ethnicity. The system skins are named by age, sex and ethnicity, but the user picks one by hand in the skin library (inference from the material chooser, which has no such logic, read: `MH/plugins/3_libraries_material_chooser.py`).
- The system pack's "Asian" skins use the "light-skinned" pictures (`young_lightskinned_female_diffuse3.png`, `middleage_lightskinned_female_diffuse2.png` and so on), not pictures of their own (measured from the material files). So the system pack holds only two photo families per age and sex, light and dark.

The litsphere's role is therefore threefold. For the default skin, it is the colour itself. For a textured skin, it is the only lighting, with a warm, darker rim that stands in for scattering. In both cases, it never moves with the scene.

## Every skin in the packs

Four packs hold skins. The links are on `https://static.makehumancommunity.org/assets/assetpacks.html` (read). The other packs on that page are clothes, hair, targets, poses and parts, with no skins.

| Pack | Download | Skin materials |
|---|---|---|
| MakeHuman system assets | `https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip`, 281 MB | 23, plus the default skin in MakeHuman itself |
| Skins 01, natural female | `https://files.makehumancommunity.org/asset_packs/skins01/skins01_cc0.zip`, 104 MB | 23 |
| Skins 02, natural male | `https://files.makehumancommunity.org/asset_packs/skins02/skins02_cc0.zip`, 76 MB | 13 |
| Skins 03, non-natural | `https://files.makehumancommunity.org/asset_packs/skins03/skins03_cc0.zip`, 137 MB | 20 |

Everything in the tables below is measured from the material files and pictures, unless marked otherwise. "Standard litsphere" means `shader litsphere` with `litsphereTexture lit_standard_skin.png`. "Standard values" means `ambientColor 0.302 0.278 0.278`, `shininess 0.5`, `sssEnabled True` with `sssRScale 5`, `sssGScale 2.5`, `sssBScale 1`, `shaderConfig normal False` and `bump True`. "Toigo values" means the phong shader, `diffuseColor 1 0.95 0.85` (female) or `1 1 1` (male), `specularColor 0.027`, `shininess 1`, no subsurface block, and every `shaderConfig` switch false except `diffuse`. Every picture is RGB or RGBA PNG.

### MakeHuman system assets

All 22 textured skins use the standard litsphere and standard values. Each ships one diffuse picture of 2,048 by 2,048 pixels and no other map. The release 1.2.0 ships the same 22 pictures in `REL/skins/textures`, with the same byte sizes (measured).

| Skin | Picture | diffuseColor | specularColor |
|---|---|---|---|
| young_caucasian_female | young_lightskinned_female_diffuse.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| young_caucasian_female2 | young_lightskinned_female_diffuse2.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| young_asian_female | young_lightskinned_female_diffuse3.png | 1, 0.95, 0.85 | 0.027 (ambient 0.302, 0.294, 0.235) |
| young_african_female | young_darkskinned_female_diffuse.png | 0.5, 0.5, 0.5 | 0.043, 0.027, 0.027 |
| middleage_caucasian_female | middleage_lightskinned_female_diffuse.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| middleage_asian_female | middleage_lightskinned_female_diffuse2.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| middleage_african_female | middleage_darkskinned_female_diffuse.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| old_caucasian_female | old_lightskinned_female_diffuse.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| old_asian_female | old_lightskinned_female_diffuse2.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| old_african_female | old_darkskinned_female_diffuse.png | 1, 1, 1 | 0.063, 0.051, 0.051 |
| young_caucasian_male | young_lightskinned_male_diffuse.png | 1, 1, 1 | 0.027 |
| young_caucasian_male2 | young_lightskinned_male_diffuse2.png | 1, 1, 1 | 0.027 |
| young_asian_male | young_lightskinned_male_diffuse3.png | 1, 0.95, 0.85 | 0.027 |
| young_african_male | young_darkskinned_male_diffuse.png | 0.5, 0.5, 0.5 | 0.027 |
| middleage_caucasian_male | middleage_lightskinned_male_diffuse.png | 1, 0.95, 0.85 | 0.027 |
| middleage_asian_male | middleage_lightskinned_male_diffuse2.png | 1, 0.95, 0.85 | 0.027 |
| middleage_african_male | middleage_darkskinned_male_diffuse.png | 1, 0.95, 0.85 | 0.027 |
| old_caucasian_male | old_lightskinned_male_diffuse.png | 0.5, 0.5, 0.5 | 0.027 |
| old_asian_male | old_lightskinned_male_diffuse2.png | 0.5, 0.5, 0.5 | 0.027 |
| old_african_male | old_darkskinned_male_diffuse.png | 0.5, 0.5, 0.5 | 0.027 |
| young_caucasian_female_special_suit | young_caucasian_female_special_suit.png | 1, 1, 1 | 0.027 |
| young_caucasian_male_special_suit | young_caucasian_male_special_suit.png | 1, 1, 1 | 0.027 |
| toon01 | no picture, litsphere `lit_toon01.png`, `autoBlendSkin` not set, values of the default skin | | |

The two "special suit" skins are the same people with painted makeup and a body suit. The skins01 listing says darthfurby's skin takes "the young caucasian female suit face texture" and that it has "red lipstick" (read: `skins01.json`).

### Skins 01, natural female

| Skin | Maps | Shader and values | Notes from the listing |
|---|---|---|---|
| blindsaypatten_uniform_skin_texture | diffuse 2,048 | standard litsphere, standard values, specular 0.027 | Even skin with no body-part colouring. File header is AGPL (see "Licences"). |
| bobby_03_young_female_hairless | diffuse 2,048 RGBA | litsphere with `litspheres/lit_standard_skin.png`, specular 0.02, `shaderConfig normal True` and `displacement True` but no normal or displacement map | A commented-out line names `greyskinned_person_map.png` and `woodf_default_gloss.png`. |
| callharvey3d_midtoned_female | diffuse 2,048 RGBA | standard, diffuseColor 0.5, specular 0.043, 0.027, 0.027 | "Bastardized MH young african female skin with some added detail". AGPL header. |
| cutoff3d_indian_female_enhanced | diffuse 2,048 RGBA | standard, specular 0.063, 0.051, 0.051 | |
| cutoff3d_indian_female_skin | diffuse 2,048 RGBA | standard, specular 0.063, 0.051, 0.051 | |
| darthfurby_caucasian_female | diffuse 2,048 | standard, specular 0.063, 0.051, 0.051 | The special suit face with red lipstick on the caucasian female2 body. |
| flower-angel_red_head_skin | diffuse 2,048 RGBA; a specular map named but missing; a normal map commented out | litsphere, diffuseColor 1, specular 0.1, 0.1, 0, shininess 1 | The specular key is the ignored `specularTexture`. |
| nyloseth_zoeyskin | diffuse 2,048 RGBA | Toigo values | The ginger skin with a moon shape. |
| onlytheghosts_young_eurasian_female | diffuse 2,048 | standard, specular 0.063, 0.051, 0.051 | Blend of the system young Asian and Caucasian female. |
| onlytheghosts_middle_aged_eurasian_female | diffuse 2,048 | same | Same, middle-aged. |
| onlytheghosts_old_eurasian_female | diffuse 2,048 | same | Same, old. |
| saltycowdawg_genuine_caucasian_female_with_genitals | diffuse 2,048 RGBA | same | |
| skalldyrssuppe_creamy_female | diffuse 2,048 RGBA | standard, diffuseColor 0.5, specular 0.043, 0.027, 0.027 | A rework of the Harvey mid-toned skin. |
| spreadcore_alana_caucasian_female_with_genitals_skin | diffuse 2,048 | standard, specular 0.063, 0.051, 0.051 | |
| toigo_light_skin_female_bronze | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_female_bronze_with_makeup | diffuse 2,048 RGBA | Toigo values | Makeup, see "Makeup". |
| toigo_light_skin_female_freckles | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_female_ginger | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_female_ginger_2 | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_female_ginger_with_makeup | diffuse 2,048 RGBA | Toigo values | Makeup. |
| toigo_light_skin_female_with_violet_makeup | diffuse 2,048 RGBA | Toigo values | Makeup. |
| toigo_light_skin_with_makeup | diffuse 2,048 RGBA | Toigo values | Makeup: "blue eye shadow, black eyeliner, pink blush" and red lips (read: listing, measured: picture). |
| toigo_light_skin_with_natural_makeup | diffuse 2,048 RGBA | Toigo values | Makeup. |

### Skins 02, natural male

| Skin | Maps | Shader and values | Notes |
|---|---|---|---|
| jartur69_middleage_slavic_male_with_genitals_and_beard | diffuse 2,048 | standard with `litspheres/` path, diffuseColor 0.5, specular 0.027 | Beard painted in. |
| jartur69_old_slavic_male_with_genitals_and_beard | diffuse 2,048 | same | Beard painted in. |
| ken1138_caucasian_male_tattooed_skin | diffuse 2,048 | Toigo values, no litsphere line | Scar, freckles and tattoos. |
| mindfront_aksel_skin | diffuse 2,048 RGBA, **normal 2,048 RGBA**, **specular 2,048 RGBA** | standard with `litspheres/` path, specular 0.02, `shaderConfig normal True` | The specular map key is the ignored `specularTexture`. |
| mindfront_skin_male_african_middleage | diffuse 2,048 RGBA, **normal 2,048**, **specular 2,048** | same as Aksel | Same ignored key. The listing says the source pictures were 8,192 pixels and the normal map is "quite strong and looks better when not set to 1, e.g. 0.7". |
| onlytheghosts_old_eurasian_male | diffuse 2,048 | standard, diffuseColor 1, 0.95, 0.85, specular 0.027 | |
| rehmanpolanski_skin_viking_tattoos | diffuse 2,048 | standard, diffuseColor 0.64, specular 0.043, 0.027, 0.027, vertex colours off | Tattoos. AGPL header. |
| toigo_light_skin_male_bronze | diffuse 2,048 RGBA | Toigo values (male) | |
| toigo_light_skin_male_freckles | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_male_ginger | diffuse 2,048 RGBA | Toigo values | |
| toigo_light_skin_male_with_emo_eyes | diffuse 2,048 RGBA | Toigo values | Makeup. |
| toigo_light_skin_male_with_eyeliner | diffuse 2,048 RGBA | Toigo values | Makeup. |
| toigo_light_skin_male_with_goth_makeup | diffuse 2,048 RGBA | Toigo values | Makeup. |

### Skins 03, non-natural

| Skin | Maps | Shader and values | Notes |
|---|---|---|---|
| bobby_03_grey_skinned_person | diffuse 2,048, **normal 2,048** | litsphere, specular 0.02, normal on | Grey alien. The normal map is a baked sculpt (see below). |
| bogdan666_elfskinsohlen | diffuse 2,048 RGBA | litsphere, specular 0.1, 0.1, 0, shininess 1 | Pale skin, darker soles. |
| callharvey3d_baboon_people | diffuse 2,048 RGBA, **normal 2,048**, **specular 2,048** | as Mindfront | The maps carry Mindfront's file names but are different, furred pictures. Ignored `specularTexture`. |
| culturalibre_dr_manhattan | diffuse 4,096 RGBA | no shader line, diffuseColor 0.64, specular 0.1 | Comic. |
| culturalibre_tigra_skin | diffuse 2,048 RGBA | litsphere `lit_matte.png`, ambient 1, diffuseColor 0.64 | Comic. |
| culturalibre_tigra_white_skin | diffuse 2,048 RGBA | same | Comic. |
| joepal_annotated_skin | diffuse 4,096 RGBA, plus an `.xcf` source | no shader | A map of the UV layout. See "The UV layout of the face". |
| naim_abbassi_zombie_skin | diffuse 2,048 RGBA | Toigo values, opacity 0.8 | Zombie. |
| reizibarrientos_blue_leopard_skin | diffuse 4,050 RGBA | litsphere, specular 0.1, 0.1, 0 | |
| reizibarrientos_white_walker_skin | diffuse 2,048 RGBA | same | |
| sohh_female_zombie_skin | diffuse 4,096, **bump 4,096 grey** | litsphere `lit_leather.png`, diffuseColor 0.5, specular 0.3, shininess 0.3, `bumpmapIntensity 0.066` | Written by MakeSkin. The bump map is never drawn by the 1.x viewer. |
| sonntag78_orkifyheadtarget_custom_skin | diffuse 2,048, **normal 2,048** | litsphere `lit_matte.png`, diffuseColor 0.590, 0.439, 0.337, values of the default skin, but `shaderConfig normal False` | Orc head. The normal map is never drawn. |
| spreadcore_gray_alien_bio_armor_skin_1 | diffuse 2,048 | standard | |
| spreadcore_green_alien_skin_1 | diffuse 2,048 | standard | |
| spreadcore_green_alien_skin_2 | diffuse 2,048 | standard | |
| titleknown_trans_flag | diffuse 2,048 RGBA | standard, specular 0.027 | AGPL header. |
| trashhunter_black_kameri_fur | diffuse 2,048 | litsphere, specular 0.1, 0.1, 0 | Striped fur. |
| xhado84_middleage_afro_female_special_suit_green | diffuse 2,048 RGBA, plus `.xcf` | standard, specular 0.027 | |
| xhado84_young_asian_female_body_suit_gold | diffuse, normal, bump and "metallic" as specular, all 2,048 | litsphere, specular 0.85, shininess 0.8 | All three extra maps are flat on the face (normal tilt 0.3°, bump a constant 128, metallic 0). They only hold the suit's seams on the body. |
| xhado84_young_asian_female_special_suit_red | diffuse 2,048 RGBA | standard, ambient 0.302, 0.294, 0.235 | |

## Normal, specular and bump maps we could bake

Only two pack skins have maps with useful human detail on the face: Mindfront's **Aksel** and **male African middle-aged** (both skins02, both CC0). Their maps are 2,048 pixels on MakeHuman's layout, like every diffuse picture. So the bake tool `mh_skin_bake` could carry them to our layout with no new work, except that a tangent-space normal map must be re-expressed in our layout's tangent frame (inference).

These numbers are measured over MPFB's region masks, resized to 2,048 and thresholded at 10% (the same masks the skin bake uses). "Tilt" is the angle between the decoded normal and straight out. "Fine" is the angle between each texel's normal and the same map blurred by 4 pixels (about 2 mm), so it measures detail finer than 2 mm.

| Map | Face skin | Lips | Eyelids | Inside of the mouth | Body |
|---|---|---|---|---|---|
| Aksel normal, tilt mean / 95th percentile | 6.7° / 17.7° | 11.3° / 25.0° | 16.2° / 34.6° | 3.8° / 9.3° | 5.7° / 19.4° |
| Aksel normal, fine | 5.9° | 10.1° | 13.4° | 3.2° | 2.8° |
| African normal, tilt mean / 95th percentile | 4.5° / 10.5° | 9.2° / 22.6° | 8.7° / 20.5° | 3.3° / 8.8° | 5.8° / 18.5° |
| African normal, fine | 4.4° | 8.3° | 8.2° | 3.2° | 2.5° |
| Aksel specular, mean grey of 255 (5th to 95th percentile) | 127 (121 to 137) | 127 (110 to 144) | 134 (107 to 164) | 0 | 76 |
| African specular, mean grey (5th to 95th percentile) | 94 (39 to 125) | 102 (9 to 153) | 73 (8 to 138) | 0 | 56 |

What the maps hold, from looking at them (face sheet `<R>/mhskin/out/maps_face_sheet.png`, lips at three times size `<R>/mhskin/out/lips_sheet.png`):
- **Aksel normal.** The face carries a fine skin grain, the eye-socket and lid folds, the nose wings, the lip outline and the lip grain. It also carries features of one person: scars and a bruised, swollen eye on one side. These would show on every head if baked as is.
- **Aksel specular.** It is a flat grey of about 127 over the whole face, lips included. It adds a faint edge at the lip line and the eye openings. So it says "face and lips are equally shiny". It is 0 inside the mouth.
- **African normal.** It is weaker and cleaner on the face, with grain, the lip outline and the lip grain. The lips tilt twice as much as the face skin. This is the cleaner of the two for a face.
- **African specular.** It is the most informative map in the packs. The face skin is mid-grey with a coarse grain. The lips are brighter at their outer edge, with a dark band along the line between the lips. The eye openings are dark. The hairline and beard areas are noisy.
- **Baboon normal and specular** (skins03). They hold fur patterns on the body, and white spots on the eyeballs' area in the specular map. They are not human skin.
- **Grey-skinned normal** (skins03). It is a smooth bake of a sculpted alien head. On the face it holds only broad shapes (fine detail 0.9°). Over the lips and the inside of the mouth it is broken: tilts reach 93° and 162°.
- **Orc normal** (skins03). It holds an orc's wrinkles.
- **Zombie bump** (skins03, 4,096 grey). It is bright on the lips and lids and spotted on the face. It is zombie damage.

No pack holds a roughness, subsurface, displacement or ambient occlusion map for skin (measured: no material names one, and no such file sits in any skin folder).

The normal maps' green-channel convention is not stated. The listing of the African skin says the map "appears inverted" in MakeHuman's viewer with one topology and correct in Blender (read: `skins02.json`). So the green channel must be checked against the mesh before use (not verified).

## The UV layout of the face

These figures are measured on MakeHuman's 2,048 pixel layout with MPFB's masks.

- The face mask covers x 1,494 to 2,034 and y 764 to 1,352, which is 541 by 589 pixels and 254,642 texels.
- The face lies on its side. The chin points to +x and the forehead to −x (measured on the face crops).
- The lips on the face cover x 1,830 to 1,896 and y 1,015 to 1,103, which is 67 by 89 pixels and 4,855 texels. The lip mask has 10 more texels on another island.
- The eyelids mask covers x 1,698 to 1,738 and y 959 to 1,157, with 3,839 texels for both eyes.
- The inside of the mouth is its own island at x 1,536 to 1,903 and y 1,756 to 2,035, with 81,981 texels.
- The skins03 "annotated skin" (`joepal_annotated_skin/AnnotatedSkin.png`, 4,096 pixels, by Joel Palmius) labels every island. It shows the head island on the right with the ears, eyes, nose and lips marked, the "eye sockets" as two islands on the left, the "inside mouth" island at the bottom right, and the helper geometry (tongue, eyelashes, teeth, inner and outer eyeballs) as small islands at the top right. A downsized copy is at `<R>/mhskin/out/annotated_full.png`.

## Lips, eyelids, mouth, teeth, tongue, brows, lashes and eyes

MakeHuman has no separate mesh or material for the lips or the eyelids. Both are part of the body mesh and of the one skin material, so their colour comes only from the skin picture (read: `MH/data/3dobjs/base.obj` groups, measured). The base mesh `base.obj` has 19,158 vertices and 21,334 texture coordinates. Its face groups are `body` (13,378 faces) and helper groups that proxies fit onto: `helper-l-eye` and `helper-r-eye` (70 faces each), `helper-l-eyelashes-1` and `-2` and the same on the right (44 and 48 faces), `helper-upper-teeth` and `helper-lower-teeth` (48 each), `helper-tongue` (224), plus hair, tights, skirt and genital helpers and joint cubes (measured).

The inside of the mouth is part of `body` and of the skin picture. The system skins paint it red: its mean colour on young_caucasian_female is 205, 90, 82 (measured).

Every part below is a proxy (`.mhclo`) fitted to the helper geometry, with its own `.mhmat`. All are in the system pack unless named otherwise (measured from the files).

| Part | Mesh (vertices, faces) | Material | Picture | Notes |
|---|---|---|---|---|
| Eyes, high-poly | 1,064 vertices, 1,020 faces | litsphere with `skinmat_eye.png`, `AdditiveShading 0.5`, ambient 0.11, specular 1, shininess 1, transparent | one of nine iris pictures (blue, bluegreen, brown, brownlight, deepblue, green, grey, ice, lightblue), 1,024 RGBA | With `AdditiveShading 0.5`, the colour is `0.5 × lit × iris × (2 − mean) + 0.5 × (lit + iris)`. This brightens the eye and adds the litsphere's white highlight dots. |
| Eyes, low-poly | 96 vertices, 86 faces | same | same | |
| Eyebrows eyebrow001 to eyebrow012 | 124 vertices, 96 faces each | phong, transparent, backfaceCull off, castShadows off, ambient 1, diffuse 1, specular 0 | one 512 RGBA picture each, also named as `bumpTexture` (ignored) | About 12 to 14% of each picture is opaque. The hair is near black (14, 7, 6). Colour comes only from the picture. |
| Eyelashes01 to 04 | 250 vertices, 184 faces each | phong, transparent, same flags | 512 RGBA | Near black. |
| Teeth teeth_base and teeth_shape01 to 05 | 3,868 vertices, 3,560 faces (base) | phong, ambient 1, diffuse 0.64, specular 0.855, shininess 0.8 | 2,048 RGBA, teeth and gums in one picture | The only part with a strong highlight (exponent 204). |
| Tongue tongue01 | 226 vertices, 224 faces | litsphere `lit_matte.png`, specular 0.031, shininess 0.196, normal switch on without a normal map | 1,024 RGB, mean colour 220, 134, 134 | |
| Mindfront eyebrows 01 to 14 (Eyebrows 01 pack) | strand meshes, 9,468 vertices and 7,101 faces for number 01 | `normalmap` shader, every switch off, diffuse 0 0 0, no picture | none | Geometry hair. They draw flat black in MakeHuman. |
| Mindfront eyelashes 01 to 05 (Eyelashes 01 pack) | strand meshes, 11,088 vertices and 8,316 faces for number 01 | same | none | |

Community items in the asset repository (read: `http://www.makehumancommunity.org/sites/default/files/assets.json`, the database MakeHuman's downloader uses): six "Mind Teeth" sets (CC0), two CC0 tongues ("tongueCC0", "It's a Tongue!"), an "Alpha 8" tongue material (CC0), gold and missing teeth (CC-BY), several eyelash materials by Margaret Toigo (CC0) and Elvaerwyn (CC-BY), and an "SR Anime Upper Eyelid Crease" proxy (CC0). None of them is a lip or eyelid skin asset.

## Makeup

MakeHuman 1.x has no makeup system. A human has one skin material, and the material class says "Use one material per object" (read: `MH/shared/material.py` lines 180 to 187). The format has no layer, mask or blend key (read: the key list above). So every piece of makeup comes in one of three forms.

### Makeup baked into whole-body skins

Margaret Toigo's eight makeup skins are in skins01 and skins02, all CC0 (read: pack listings). Each one is a plain skin with paint added. I matched each to the plain skin closest to it over the body (outside the face), then measured where the two differ by more than 12 levels of 255 (measured, sheet at `<R>/mhskin/out/makeup_sheet.png`).

| Makeup skin | Base it was painted on | Lips (texels changed of 4,865; mean colour before → after) | Eyelids (of 3,839; before → after) | Rest of the face |
|---|---|---|---|---|
| toigo_light_skin_female_ginger_with_makeup | toigo_light_skin_female_ginger, identical outside the makeup | 4,689; 209, 139, 123 → 144, 88, 67 (brown-red lipstick) | 3,139; 182, 129, 106 → 77, 65, 64 (dark shadow) | 14,644 texels of blush in two cheek ovals; 231, 169, 137 → 214, 149, 115 |
| toigo_light_skin_with_makeup | close to system young_caucasian_female2 (body difference 6.6 levels) | 4,626; 205, 131, 120 → 217, 82, 84 (red) | 3,210; 157, 112, 97 → 78, 80, 96 (blue shadow, black liner) | 3,721 texels of pink blush; → 209, 151, 159 |
| toigo_light_skin_female_with_violet_makeup | close to young_caucasian_female2 (6.3) | 4,737; → 142, 83, 106 (violet) | 3,210; → 79, 51, 71 (violet) | 12,582 texels of lilac blush; → 212, 162, 162 |
| toigo_light_skin_with_natural_makeup | close to the Toigo freckles skin (9.9) | 4,692; → 164, 81, 62 | 3,495; → 122, 78, 58 (brown) | blush and a darker overall tone |
| toigo_light_skin_female_bronze_with_makeup | a bronze recolour; nearest is the male bronze skin (19.1), so it was recoloured as a whole | 4,394; → 150, 75, 52 | 3,463; → 76, 65, 42 | the whole face is darker |
| toigo_light_skin_male_with_eyeliner | system young_caucasian_male (2.1), identical outside the makeup | unchanged | 2,094; 163, 111, 88 → 81, 55, 45 (a thin black line) | unchanged |
| toigo_light_skin_male_with_emo_eyes | system young_caucasian_male (2.1) | unchanged | 3,299; → 49, 34, 28 (heavy black) | 1,209 texels just past the lids |
| toigo_light_skin_male_with_goth_makeup | young_caucasian_male (13.6) | 4,845; → 104, 71, 67 (dark) | 3,789; → 75, 57, 52 | the whole face is paler and cooler |

What these show:
- The makeup zones line up exactly with MPFB's lip and eyelid masks. Lipstick covers 95% to 100% of the lip mask's texels. Eye shadow covers 55% to 99% of the eyelid mask's texels and spreads a little past it. So any of these pairs can be turned into a clean makeup layer by subtracting the base (inference).
- The cleanest pairs are ginger against ginger with makeup (identical outside the makeup), and the male eyeliner and emo pair against young_caucasian_male (identical outside the lids). These four give exact makeup layers at MakeHuman's resolution.
- The blush is two soft ovals on the cheekbones, about 7,000 texels each, which is about 1,800 mm² each at 2 pixels per millimetre (inference from the texel count).
- At about 2 pixels per millimetre, eyeliner is 2 to 4 texels wide. It will be soft on our head.

Other makeup skins listed in the community repository (read: `assets.json`), none of them in the packs:
- "Elvs Makeup Recolor1 for YBF skin" by Elvaerwyn, CC-BY. Gold shadow, black liner, burgundy lipstick and blush on the young African female skin. Its picture is 2,048 RGBA. Its material uses the litsphere with `AdditiveShading −0.09` and the African blend colour as `diffuseColor` (downloaded and read: `<R>/mhskin/x/community/elv.mhmat`).
- "Dragon Bodysuit Female White" and "Female Dark" by V0rtex, CC-BY. Full-body tattoos with "permanent make-up on eyebrows, eyelids and lips". The listing says the lips came from a photograph on a blog. That is a third party's photo, so the CC-BY tag may not be the author's to give (inference).
- "Summerglow female skin" by milkman, CC-BY. A tan with "false make up".
- "HarveyG3" by callharvey3d, CC-BY, with tattoos.
- "Middleaged_Caucasion_Female_Skin_Tattooed" by ken1138, CC0. Freckles and tattoos.

### A transparent overlay

"Make-up layer Smokey eyes" by grinsegold (community asset 196, CC0, 2015) is the only overlay. Its listing says it is a "2k alpha texture for overlaying" and to "ignore the mhmat-file" (read: `assets.json`). I downloaded it to `<R>/mhskin/x/community/smokey.png` (2,048 RGBA). It is black paint (mean colour 5, 3, 3 where alpha is above 128) with a soft alpha around both eye openings, 11,352 texels above alpha 0 and 4,966 above half (measured). It sits on MakeHuman's own layout at the eyelids, so it lines up with every skin (measured: face crop `<R>/mhskin/x/community/smokey_face.png`). Its material file only makes a black, fully transparent phong material. MakeHuman cannot stack it on the skin, so it must be composited by hand or in Blender (inference from the format).

### A higher-resolution face

"Makeup Masque" by badwolf (community asset 590, CC0 in the listing) replaces the face's vertices with a proxy of 2,161 vertices and 2,080 faces that has its own UV layout, "rotated and expanded to allow for easier painting" (read: listing and `masque.mhclo`). It hides the face with `delete_verts`. Its texture is a 1,024 proof of concept. A companion asset by jujube says that a skin "scaled up by exactly 158%" lines up with it (read: listing of asset 656, not verified). Its `.mhclo` header says "license AGPL3", copied from the MakeClothes template, while the listing says CC0. It is of no direct use to us, because our head keeps MakeHuman's face vertices (inference).

## Licences

- **MakeHuman's own split.** `MH/LICENSE.md` (read) defines source code as "files that contain program logic", including "python files, bat scripts, shell scripts and glsl shaders", and puts it under AGPL. It defines assets as "any data contributing to the graphical output", including "the base mesh and proxies" and "textures", and releases them under CC0 1.0. So `material.py`, `autoskinblender.py`, the render plugin and every GLSL shader are AGPL. The litspheres, skins, eye, teeth, tongue, brow and lash files are CC0.
- **What AGPL means for us.** kjk is MIT. We may not copy or translate the shaders or the parser into kjk. We may reimplement the ideas and use the numbers written here, such as the 0.495 lookup scale, the `2 − mean` factor, the ethnic colours and the blur levels (inference, not legal advice, consistent with `2026-11-28-open-source-skin-reuse.md`).
- **The litspheres' stamp.** Every litsphere picture carries "(c) MakeHuman, Lic. AGPL" in its corners (measured: contact sheet). It predates the 2020 release of the assets as CC0. The licence file puts textures under CC0 (inference: the stamp is stale). If we used a litsphere, we would crop the corners anyway, because the lookup only reads the disc.
- **Pack listings.** Every item in the six packs I opened is CC0 in its listing: 23 system skins, 11 eyes, 12 eyebrows, 4 eyelashes, 6 teeth, 1 tongue, 23 + 13 + 20 skins, 14 Mindfront eyebrows and 5 Mindfront eyelashes (read: `packs/*.json` in each pack). No listed item is anything else.
- **Material file headers.** These four files start with a header that says AGPL, copied from MakeHuman's 2016 template: `skins01/blindsaypatten_uniform_skin_texture.mhmat`, `skins01/callharvey3d_midtoned_female.mhmat`, `skins02/rehmanpolanski_skin_viking_tattoos.mhmat` and `skins03/titleknown_trans_flag.mhmat` (read). Their listings say CC0. These are settings files we do not need. Their pictures are CC0 by the listing. If in doubt, we take only the pictures, which is what the skin bake already does.
- **System pack and release headers.** The system skins, the default skin, the tongue and the other system parts say "This asset was explicitly released as CC0 in september 2020" (read: `default.mhmat`, `young_caucasian_female.mhmat`, `tongue01.mhclo`, `tongue01.obj`). A 2020 community asset says the "default tongue in makehuman is AGPL" (read: listing of asset 2608). That was true before September 2020 and is no longer true (inference from the headers).
- **Community assets outside the packs.** The asset database holds 189 skins (127 CC0, 62 CC-BY) and 919 materials (778 CC0, 141 CC-BY) (measured: `assets.json`). CC-BY items need credit in the game. Those named in this note as CC-BY are Elvs Makeup Recolor1, both Dragon Bodysuits, Summerglow, HarveyG3, the gold and missing teeth, and Elvaerwyn's eyelashes. Items in the packs were "checked" by the MakeHuman team (read: asset packs page), while items outside them were not.
- **Makeup Masque.** Its listing says CC0 and its `.mhclo` header says AGPL3. We would not use it.

## What our paint can use

### Directly

- **The Mindfront African middle-aged normal map (skins02, CC0).** Bake it onto our layout like the diffuse pictures, and use its face and lip parts as fine relief for the skin and lips. It is the cleanest human normal map in the packs. It gives the lip outline and grain, at about twice the face's relief (9.2° against 4.5° of mean tilt), which is what the lip note asks for ("creases in the light only"). Its tangent frame must be converted to ours, its green channel checked, and its strength started near 0.7 as its author advises.
- **The Mindfront African specular map (skins02, CC0).** Bake it as a starting gloss mask. It gives the lips a brighter outer edge, a dark line between the lips, and dark eye openings. It must be stripped of its beard and hairline noise first.
- **The Toigo makeup pairs (skins01 and skins02, CC0).** Subtract each plain skin from its makeup skin to get exact makeup layers on MakeHuman's layout. The four cleanest are female ginger with makeup, male eyeliner and male emo eyes, against their identical bases. The others need a looser match. The result gives us the zones (lips, eyelids and two cheek ovals) and colours for lipstick, eye shadow, eyeliner and blush.
- **The smokey eyes overlay (community, CC0).** It is already a transparent layer on MakeHuman's layout. It bakes straight onto ours.
- **MPFB's lip, eyelid and face masks.** They line up with every MakeHuman picture, and the makeup skins confirm that their paint stops at the same edges. They are already used by the bake.
- **The annotated skin (skins03, CC0).** It labels every island of MakeHuman's layout. It is useful for any future bake or mask.

### Only as a reference

- **The litsphere's falloff numbers.** The skin darkens toward the silhouette to 0.70, 0.54 and 0.50 of its colour in red, green and blue. That is a measure of how red MakeHuman made the edge, for tuning our own scattering, not something to copy as a picture.
- **The offline render's scattering radii.** Red spreads about 3.4 mm, green about 1.7 mm and blue not at all. MPFB's subsurface radius of 1, 0.2 and 0.1 says the same in another form. These are starting values for a real-time scattering pass.
- **The ethnic colours.** Asian 0.721, 0.568, 0.431, African 0.207, 0.113, 0.066 and Caucasian 0.843, 0.639, 0.517. They are a check for our base tones, not a source, because they were picked by hand.
- **The material values.** Skin specular of 0.02 to 0.06, teeth specular 0.855 with an exponent of 204, and a tongue specular of 0.031 are the only gloss figures MakeHuman offers. They tell us that MakeHuman made skin almost matte and teeth shiny. They are not physically based numbers.
- **The Aksel normal and specular maps.** They hold good lip and lid relief but also one man's scars and a bruised eye. Use them only to compare against, or after masking the injuries out.
- **The other normal and bump maps** (grey-skinned alien, orc, baboon, zombie, gold suit). They are not human skin.
- **The system and community makeup skins under CC-BY.** Usable only with credit, and the Dragon bodysuits' lips came from a third-party photo.

Nothing in MakeHuman gives a roughness map, a subsurface map, a lip-only picture, or any skin or lip detail finer than about 2 pixels per millimetre.

## Files and scripts

- Downloads, all CC0 or official: `<R>/mhskin/dl/` holds `skins03.zip`, `eyebrows01.zip`, `eyelashes01.zip`, the 1.2.0 macOS release zip (422 MB), the 1.3.2 wheel and the community `assets.json`. The system pack, skins01 and skins02 zips were reused from `/private/tmp/claude-501/-Users-david-perso-kjk/b66277bd-15ff-4eda-b427-b67e0075821c/scratchpad/dl/`.
- Unpacked: `<R>/mhskin/x/{sys,skins01,skins02,skins03,eyebrows01,eyelashes01,rel120,pypi,community}`.
- Scripts (run with `uv run --no-project --with pillow --with numpy python -I`): `<R>/mhskin/scripts/inventory.py` (every material file, its keys and its pictures' sizes, output `<R>/mhskin/inv_<pack>.json`), `summ.py`, `litspheres.py`, `maps.py` (normal, specular and bump statistics per region), `lipcrop.py` and `makeup.py` (base matching and makeup zones).
- Pictures: `<R>/mhskin/litspheres_sheet.png`, `<R>/mhskin/out/maps_face_sheet.png`, `<R>/mhskin/out/lips_sheet.png`, `<R>/mhskin/out/makeup_sheet.png`, `<R>/mhskin/out/annotated_full.png`, `<R>/mhskin/x/community/smokey_face.png`.
