# MakeHuman and MPFB2 eyes

Date: 2026-11-30.

This note documents the eyes of MakeHuman 1.x and of MPFB2, its Blender add-on.
It covers the eyeball meshes, the textures, the materials and shaders, the eyebrows and eyelashes, and the licences.
It ends with a comparison with our own eyeballs and says what we could reuse.
It extends the notes `docs/research/2026-11-20-procedural-iris.md`, `docs/research/2026-11-20-eye-region-appearance.md` and `docs/research/2026-11-19-eyelids-and-lashes.md`, which do not mention MakeHuman's eyes.

Every claim carries a mark.
**(read)** means a file or page was opened, and its path or URL is given.
**(inference)** means our own reasoning or our own measurement script.
**(not verified)** means the claim could not be confirmed.

## Summary

MakeHuman has two eye meshes and nine eye textures.
The high-poly eyes have 532 vertices per eye in two layers.
The inner layer is the eyeball with a sunken, cone-shaped iris.
The outer layer is a clear cornea shell that bulges 1.1 mm in front of the white.
The low-poly eyes are a plain sphere of 48 vertices per eye.
All nine textures are 1024 by 1024 pixels and hold colour only, with no normal, roughness or specular map.
They share one painted eye white, and only the iris changes between them.

MakeHuman 1.x draws the eyes with a "lit sphere" shader, which is a matcap.
MPFB2 can draw them with a procedural Blender node tree.
That tree paints a pupil, a two-colour iris pattern from Voronoi cells, a dark ring at the iris edge and a flat white.
It has no veins, no sclera tint and no parallax, and it relies on the separate cornea shell for real refraction in Cycles.

Our painted eyeball already does more than MPFB's procedural eye.
MakeHuman's eye mesh cannot replace ours, because it is a fixed sphere about 1.3 times our eyeball's size and it is not fitted to the eye opening.
The one thing worth taking is the iris detail of the nine CC0 textures.
They could feed our iris paint as a "photo detail" layer, the way MakeHuman's skin textures now feed our skin paint.
The textures and meshes are CC0 and may be copied as data.
MPFB2's Python code is GPLv3, and its node tree file is best treated as code, so we should re-implement its ideas and not copy it.

## Where the files are

- The MakeHuman system assets pack was already downloaded by an earlier session to `/private/tmp/claude-501/-Users-david-perso-kjk/b66277bd-15ff-4eda-b427-b67e0075821c/scratchpad/dl/sys.zip`. Its source is `https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip`. **(read)** `dl/sys.html` in that folder.
- The eye, eyebrow and eyelash folders were extracted to `/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research/eyes-mh/sys/`.
- MPFB2 was cloned to `/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research/eyes-mh/mpfb2/`. The commit read is `d9648f3257a0b9712281d466245f30d656250154` of 2026-11-26, add-on version 2.0.18. **(read)** `git log`, `src/mpfb/blender_manifest.toml`.
- MakeHuman 1.x was cloned to `/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research/eyes-mh/makehuman/`. The commit read is `a8bc2d54ff0ac92e78ff71431b1023eda42bf482` of 2024-06-26. **(read)** `git log`.
- The measurement scripts are in `/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research/eyes-scripts/`. A readable dump of MPFB's eye node tree is `eyes-mh/tree.txt`, and pictures are in `eyes-mh/views/`.

Paths below are relative to these folders: `sys/` for the asset pack, `mpfb2/` and `makehuman/` for the clones.

## 1 MakeHuman's eye meshes

### Units and attachment

MakeHuman's base mesh measures 1 unit as 1 decimetre.
MPFB2 creates a human at a scale of 0.1, so that 1 Blender unit is 1 metre. **(read)** `mpfb2/src/mpfb/ui/new_human/newhuman/operators/createhuman.py`, `.../properties/scale_factor.json`.
The default body is 16.66 units tall, which is 1.666 m. **(read and inference)** the bounding box of `mpfb2/src/mpfb/data/3dobjs/base.obj`.
All millimetres below assume 1 unit is 1 dm.

The base mesh holds a hidden helper eyeball for each eye, in the vertex groups `helper-l-eye` and `helper-r-eye`. **(read)** `mpfb2/src/mpfb/data/mesh_metadata/basemesh_vertex_groups.json`.
These helpers use base vertices 14598 to 14738. **(read)** the vertex lists of both `.mhclo` files.
Every eye mesh is a proxy (a `.mhclo` file) bound to these helper vertices.
MakeHuman places each proxy vertex at a weighted mix of three helper vertices plus an offset.
The offset is scaled per axis by the ratio of two base-mesh distances to the distance written in the file (`x_scale`, `y_scale`, `z_scale`). **(read)** `makehuman/makehuman/shared/proxy.py`, functions `getCoords` and `getMatrix`.
So MakeHuman's eye sliders, which move the helper eyeball, also move and resize the eye mesh. **(inference)**

The eyeballs turn with the bones `eye.L` and `eye.R`, which weight 142 vertices each in MPFB's default rig. **(read)** `mpfb2/src/mpfb/data/rigs/standard/weights.default.json`.
MPFB2 can add eye helper bones for aiming the eyes. **(read)** `mpfb2/src/mpfb/entities/rigging/righelpers/eyehelpers/eyehelpers.py`.
In MakeHuman the gaze is a turn of the eyeball mesh, and the texture stays fixed on the ball. **(inference)**

### The high-poly eyes

The high-poly eyes are `sys/eyes/high-poly/high-poly.obj`, named "HighPolyEyes" in the `.mhclo`, with brown as their default material. **(read)** `sys/eyes/high-poly/high-poly.mhclo`.
The file has 1064 vertices, 808 texture coordinates, 1064 normals and 1020 faces, and every face is a quad. **(read and inference)** counted with `objinfo.py`.
It has no groups, no objects and no material names inside.
The layers are separate pieces of the mesh and are told apart only by their texture coordinates. **(inference)**

Each eye has two pieces. **(inference)** connected parts found by `objinfo.py` and `shell.py`.

| Piece | Vertices | Quads | Reaches from the front | Texture coordinates |
|---|---|---|---|---|
| Inner layer, the eyeball (white, iris and pupil) | 276 | 265 | 0 to 113 degrees | A disc round the eye's centre on the texture |
| Outer layer, the cornea shell | 256 | 245 | 0 to 118 degrees | A small disc in the texture's corner, from u 0.88 to 0.99 and v 0.01 to 0.12 |

Neither piece is closed at the back.
The last 62 to 67 degrees round the back pole are missing, and they would be hidden in the socket. **(inference)**

After fitting to the default body, the two layers have these shapes. **(inference)** `fit.py`, which repeats MakeHuman's own fitting.
The distances are from the helper eyeball's centre.

- The white of the inner layer is close to a sphere of radius 14.4 to 14.8 mm.
- The iris of the inner layer is sunken, like a shallow cone with the pupil at its bottom. The pupil's edge lies 12.4 mm in front of the centre, and the iris's outer edge loop lies 13.3 mm in front of it, 5.4 mm off the axis. So the pupil sits about 1 mm deeper than the iris's edge, and about 2 to 2.5 mm behind the place where the sphere of the white would be.
- The cornea shell follows the white about 0.2 to 0.4 mm outside it over most of the ball. In front of the iris it bulges out to 16.0 mm from the centre on the axis. That is about 1.1 mm in front of the white's sphere and 3.6 mm in front of the pupil.
- The mesh has a vertex loop at the pupil's edge, about 1.5 to 1.8 mm off the axis, and one at the iris's edge, about 5.4 mm off the axis.

The helper eyeball itself, and so the low-poly eye, is a sphere of radius 14.95 mm. **(inference)** sphere fit of `helper-l-eye` in `base.obj`.
A real eyeball has a radius of about 12 mm, so MakeHuman's eyeball is about 1.25 times too large, while its iris is close to real size. **(inference)** the 12 mm comes from `docs/research/2026-11-20-procedural-iris.md`.

The texture coordinates of the inner layer are close to a view from the front. **(inference)** a linear fit of u and v on x, y and z in `shell.py` leaves errors under 0.03.
Near the iris, the distance on the texture from the eye's centre grows almost in step with the distance off the axis, at about 0.0195 texture units per mm. **(inference)** `fit.py`.
Toward the side of the ball, the texture distance grows more slowly. It reaches 0.248 at 90 degrees from the front and 0.272 at the back edge.
The left eye (the character's left, on the base mesh's positive x side) is centred on the texture at (0.295, 0.3). The right eye is centred at (0.705, 0.7). **(read)** the node `MpfbEyeConstants` in `mpfb2/src/mpfb/entities/nodemodel/v2/composites/nodewrappermpfbeyeconstants.py` names them "Left eye coord" and "Right eye coord", and **(inference)** the mesh's own coordinates agree.

### The low-poly eyes

The low-poly eyes are `sys/eyes/low-poly/low-poly.obj`, named "Low-Poly". **(read)**
The file has 96 vertices, 96 texture coordinates and 86 quads, so 48 vertices and 43 quads per eye. **(read and inference)** `objinfo.py`.
Each eye is an exact sphere of radius 14.96 mm with rings at 11, 22, 45, 67, 90 and 112 degrees from the front, 8 vertices per ring. **(inference)** `shell.py`.
The front ring is capped by 3 quads.
There is no cornea, no sunken iris and no back cap.
Its `.mhclo` maps each vertex straight onto one helper vertex, so the low-poly eye is the helper eyeball itself. **(read)** `sys/eyes/low-poly/low-poly.mhclo`.
Its texture coordinates are a plain front view, with u about 1.83 times x, and they use the same eye centres as the high-poly eyes. **(inference)**

## 2 The eye materials and textures

### The materials

There are nine `.mhmat` files in `sys/eyes/materials/`, one per texture. **(read)**
They are the same apart from their name and texture, except that `green.mhmat` has a shininess of 0.99 and not 1.0. **(read)** compared with `diff`.
The brown one holds these settings. **(read)** `sys/eyes/materials/brown.mhmat`.

- Ambient colour 0.11, diffuse colour 1.0, specular colour 1.0, shininess 1.0, emissive colour 0, opacity 1.0 and translucency 0.
- Transparent on, alpha to coverage on, back faces culled, shadows cast and received.
- The shader is `data/shaders/glsl/litsphere`, with additive shading 0.5 and the lit sphere texture `data/litspheres/skinmat_eye.png`.
- The shader settings turn on the diffuse texture, transparency and ambient occlusion, and turn off normal, bump, displacement, vertex colours and specular maps.

The only texture is `diffuseTexture`.

### The textures

All nine textures are PNG images of 1024 by 1024 pixels in RGBA with 8 bits per channel. **(read)** `file`.
Each texture shows both eyeballs as discs seen from the front, at the two centres given above. **(read)** the picture `eyes-mh/views/brown_512.png`.
Each eyeball disc is about 0.285 texture units in radius, which is 292 pixels.
A plain grey background fills the rest.
A white disc in the bottom right corner, about 0.056 texture units in radius, is fully transparent: its alpha is 0. **(inference)** `texinfo.py`.
That corner is where the cornea shell's texture coordinates fall, so the cornea is drawn as a clear layer. **(inference)**
No other pixel is transparent.

The textures hold only colour.
The eye white carries thin red veins, a faint blue-grey tint near the iris and a darker band toward the rim of the disc, which reads as baked shading. **(read)** the picture `brown_512.png`.
The iris looks like a photograph or a detailed painting, with radial fibres, a darker outer ring and a dark pupil. **(read)** the picture `eyes-mh/views/blue_iris_crop.png`.
There is no painted catchlight in the blue iris. **(read)** same picture.

The eye white is the same in all nine textures.
Outside a radius of 0.14 texture units, green differs from blue in 7 of 229,872 sampled pixels, grey in 937 and brown in 3,845. **(inference)** `texdiff.py`.
So the nine textures are one eye white with nine irises pasted in.

| Texture | Iris mean colour (sRGB, 0 to 255) | Pupil radius (texture units) | Iris radius (texture units) |
|---|---|---|---|
| `blue_eye.png` | 41, 79, 93 | 0.035 | 0.116 |
| `bluegreen_eye.png` | 108, 163, 148 | 0.031 | 0.116 |
| `brown_eye.png` | 68, 14, 3 | not measurable, the iris is too dark | 0.123 |
| `brownlight_eye.png` | 101, 75, 38 | 0.034 | 0.116 |
| `deepblue_eye.png` | 55, 53, 86 | 0.036 | 0.116 |
| `green_eye.png` | 53, 89, 50 | 0.033 | 0.117 |
| `grey_eye.png` | 128, 143, 133 | 0.031 | 0.117 |
| `ice_eye.png` | 118, 153, 130 | 0.031 | 0.117 |
| `lightblue_eye.png` | 92, 144, 165 | 0.032 | 0.116 |

These values come from **(inference)** `texstats.py`, which averages rings round the left eye's centre.
The pupil and iris radii are where the brightness jumps, so they are rough to about 0.003.
The eye white averages 168, 164, 158 near the iris and 153, 144, 135 near the rim in every texture.
The brown iris is a dark, strongly red brown and would look reddish under a neutral light. **(inference)**
At 0.0195 texture units per mm, an iris radius of 0.116 is about 5.9 mm, so an iris about 11.9 mm wide, and a pupil radius of 0.032 is about 3.3 mm wide. **(inference)**

The MakeHuman code repository ships only `brown_eye.png`.
The other eight came with the system assets pack. **(read)** `makehuman/makehuman/data/eyes/materials/`.
The asset pack page notes a 2023-07-17 update "to include missing eye textures". **(read)** `https://static.makehumancommunity.org/assets/assetpacks.html`, saved as `dl/assetpacks.html`.
No separate eye texture pack is listed there. **(read)** same page.
The pack's index lists all nine eye materials and both eye meshes with the licence CC0 and the author "makehuman_system". **(read)** `sys/packs/makehuman_system_assets.json`.
Each `.obj`, `.mhclo` and `.mhmat` file also says in its header that it "was explicitly released as CC0 in september 2020". **(read)**

## 3 MakeHuman 1.x's eye shading

MakeHuman 1.x draws the eyes with its lit sphere shader. **(read)** `brown.mhmat`, and `makehuman/makehuman/data/shaders/glsl/litsphere_fragment_shader.txt` with its vertex shader.
A lit sphere is a matcap.
The shader looks up a colour in a 256 by 256 picture of a lit ball, using the surface's normal in view space.
The texture position is the normal's x and y times 0.495, plus 0.5.
The picture for eyes, `makehuman/makehuman/data/litspheres/skinmat_eye.png`, is a dark brown ball with five soft white spots and one small sharp spot. **(read)** the picture.
The spots act as reflections of lights, so they give the eye its catchlights. **(inference)**

The colour is computed in two parts, with the additive shading A set to 0.5 for the eyes. **(read)** the shader.

1. The multiplied part is (1 − A) × shading × diffuse × (2 − mean of shading's red, green and blue).
2. The added part is A × (shading + diffuse).
3. The result is the sum of both parts. Its alpha is the texture's alpha.
4. If an ambient occlusion map is set, the colour is multiplied by it.

So with A at 0.5, half of the colour is the texture lit by the matcap and half is the texture plus the matcap's spots.
There are no lights, no Fresnel term and no refraction.
The shading turns with the camera, not with the scene's lights. **(read)** the shader's own description.
The shader files are AGPL3 code. **(read)** their headers and `makehuman/LICENSE.md`.

## 4 MPFB2's eye materials

### Three choices

MPFB2 offers three eye materials. **(read)** `mpfb2/src/mpfb/ui/new_human/randomize/properties/eyes_material_type.json`.

- "GameEngine (PBR)" is a plain Principled BSDF fed by the `.mhmat` diffuse texture, its alpha and an optional normal map. **(read)** `mpfb2/src/mpfb/entities/nodemodel/v2/materials/nodewrappergameengine.py`.
- "MakeSkin (PBR)" builds a Principled BSDF from the `.mhmat` file. **(read)** `mpfb2/src/mpfb/entities/material/makeskinmaterial.py` and `mpfb2/src/mpfb/data/node_trees/makeskin.json`. The texture's alpha goes to the Principled alpha, which makes the cornea shell clear. The eye `.mhmat` files set no roughness, so the default of 0.7 applies. **(read)** `mpfb2/src/mpfb/entities/material/mhmatkeys.py`. The shininess value is not mapped to anything. **(inference)** it is missing from the list `_NODE_SOCKET_VALUES`.
- "Procedural" loads the node tree `mpfb2/src/mpfb/data/node_trees/procedural_eyes.json` onto the eyes, replacing all their materials. MPFB sets the material's blend mode to BLEND and turns on "show transparent back". **(read)** `mpfb2/src/mpfb/services/humanservice.py`, lines 627 to 639.

User presets of the procedural eye are saved as JSON settings files, and the default preset is `mpfb2/src/mpfb/data/settings/eye_settings.default.json`. **(read)**
MPFB recognises a procedural eye material by a group node with an input named `IrisSection4Color`. **(read)** `mpfb2/src/mpfb/services/materialservice.py`, function `identify_material`.

### The inputs of the procedural eye

The material is one group node, `EnhancedEye`, feeding the material output. **(read)** `procedural_eyes.json`, dumped to `eyes-mh/tree.txt`.
Its 22 inputs have these defaults, which are the same in the default preset. **(read)** both files.
Colours are linear RGB, as Blender stores them, and the sRGB values in brackets are our conversion. **(inference)**

| Input | Default | What it does |
|---|---|---|
| `PupilSize` | 0.3 | The pupil's radius as a share of the iris's radius |
| `IrisToEyeWhiteRelation` | 0.39 | The iris's radius as a share of the eyeball disc's radius on the texture |
| `IrisSection1End` | 0.1 | The end of the inner ring, as a share of the width from the pupil's edge to the iris's edge |
| `IrisSection2End` | 0.8 | The end of the patterned zone, on the same scale |
| `IrisSection3End` | 0.85 | The start of the outer ring, on the same scale |
| `IrisMajorColor` | 0.184, 0.485, 0.913 (sRGB 119, 185, 245, a light blue) | The light colour of the pattern |
| `IrisMinorColor` | 0.114, 0.159, 0.407 (sRGB 95, 111, 171, a dull blue) | The dark colour of the pattern, the inner ring and the band before the outer ring |
| `IrisSection4Color` | 0.056, 0.056, 0.117 (sRGB 67, 67, 96, a dark navy) | The colour of the outer ring |
| `PupilColor` | black | The pupil |
| `EyeWhiteColor` | white, 1.0 | The eye white, one flat colour |
| `IrisFeatureScale` | 16.9 | The Voronoi cell scale of the pattern |
| `IrisClockwiseMult` | 3.5 | A stretch of the pattern along one axis of its input |
| `IrisRadialMult` | 0.3 | An offset that sets how much light colour the pattern shows |
| `IrisBumpStrength` | 0.3 | The strength of the bump made from the colours' brightness |
| `InnerLayerRoughness` | 0.05 | The roughness of the eyeball layer outside the pupil |
| `OuterLayerRoughness` | 0.0 | The roughness of the cornea shell |
| `OuterLayerTransmission` | 1.0 | The transmission of the cornea shell |
| `OuterLayerColor` | white | The base colour of the cornea shell |
| `OuterLayerIOR` | 1.33 | The index of refraction of the whole surface |
| `OuterLayerAlpha` | 1.0 | The alpha of the whole surface |
| `Clearcoat` | 0.4 | The coat weight of the whole surface |
| `Clearcoat Roughness` | 0.0 | The coat roughness of the whole surface |

### How the tree finds the eye on the texture

The tree works only from the texture coordinates (u, v), so it depends on MakeHuman's eye layout. **(read)** the groups `CenterCoordinates`, `DistanceFromCenter` and `EyeCoordinateInfo`.

1. The two eye centres are fixed at (0.705, 0.7) and (0.295, 0.3). The eyeball disc's radius is fixed at 0.285.
2. The tree measures the distance d from (u, v) to each centre.
3. A point is "in range" if it lies within 0.285 of either centre. The in-range flag is the sum of the two tests, so it is 1 on an eyeball disc and 0 elsewhere.
4. The tree keeps the distance to the centre whose disc holds the point, and divides it by 0.285. This normalised distance n is 0 at the eye's centre and 1 at the disc's edge. Outside both discs n is 0.
5. The position within the iris is p = n / 0.39, clamped to 0 to 1. So p is 0 at the centre, 1 at the iris's edge, and stays at 1 on the eye white.

The cornea shell's coordinates lie in the texture's corner, more than 0.6 from both centres, so the whole cornea shell is "out of range". **(inference)** from the distances in `layers.py`.
This is how one material gives the inner layer and the cornea shell different settings.
With the defaults, the iris's radius is 0.39 × 0.285 = 0.111 texture units and the pupil's radius is 0.3 × 0.111 = 0.033. **(inference)**
These match the painted textures, whose iris radius is about 0.116 and pupil radius about 0.032. **(inference)**

### The angle coordinate for the pattern

The group `RadiatingFromCoord` builds the pattern's input vector for each eye. **(read)**

1. It computes a = arctan((centre u − u) / (centre v − v)), using the one-argument arctangent.
2. It builds the vector (a, v, 0). The second value is the raw v coordinate, not the distance from the centre.
3. It sets a "close" flag when the point lies within a fixed distance of that centre.

The input vector is the sum of both eyes' vectors, each multiplied by its own "close" flag. **(read)** `DistanceFromCenter`.

The fixed distance for "close" is not stored in the file. **(read)** MPFB saves node values by socket name, and a Math node's three inputs are all named "Value", so only one value per Math node survives. `mpfb2/src/mpfb/services/nodeservice.py`, functions `get_node_info` and `update_node_with_settings_from_dict`.
The unlinked second input of that comparison therefore keeps Blender's default for a new Math node, which we believe is 0.5. **(inference)**
With 0.5, part of each iris is also "close" to the other eye's centre, which lies about 0.57 away. There the two vectors add, which changes the pattern but does not break it. **(inference)**
The one-argument arctangent jumps from +90 to −90 degrees where v crosses the eye's centre. This may leave a horizontal seam in the pattern on each side of the pupil. **(inference)** It was not visible in our own evaluation of the tree. **(inference)** `mpfb_eye_sim.py`, picture `eyes-mh/views/mpfb_sim.png`.

### The iris colour, step by step

The group `IrisMain` paints the iris. **(read)**
Let q be the position from the pupil's edge to the iris's edge: q = (p − 0.3) / (1 − 0.3), clamped to 0 to 1. **(read)** `IrisNormalizedRange`, a `NormalizeForRange` group with its maximum stored as 1.
A four-way switch on q picks one of four zones. **(read)** `IrisSectionsColorSwitch`, a `FourSectionSwitch` group.

1. The inner ring, for q below 0.1. The colour blends from the pupil colour at q = 0 to the minor colour at q = 0.1. **(read)** `IrisInnermostRing`. This gives a soft dark edge round the pupil.
2. The pattern, for q from 0.1 to 0.8. **(read)** `IrisMain`.
   1. The input vector is multiplied by (1, 3.5, 1), so the v part is stretched by `IrisClockwiseMult`.
   2. A Voronoi texture with scale 16.9 and randomness 1 gives its distance output f. The file does not store the Voronoi node's feature, metric or dimensions, so Blender's defaults apply, which we believe are F1, Euclidean and 3D. **(inference)**
   3. A radial weight w = (p − 0.1) / (0.8 − 0.1) is clamped to 0 to 1. It uses p, not q, which looks like an oversight but changes little. **(inference)**
   4. The pattern value is s = f × (w + 0.3), clamped to 0 to 1.
   5. A ramp turns s into colour. It is the minor colour below 0.55, a linear blend from minor to major between 0.55 and 0.65, and the major colour above 0.65. **(read)** `IrisSection2ColorRamp`, a `ThreeSectionRamp` group with stops at 0.55 and 0.65.
   6. Since f is largest along the edges of the Voronoi cells, the light major colour forms a network of cell edges. Since w grows outward, that network covers more of the outer iris than of the inner iris. **(inference)**
3. A plain band, for q from 0.8 to 0.85, in the minor colour. **(read)**
4. The outer ring, for q from 0.85 to 1. Let b = (q − 0.85) / 0.15. The colour blends from the minor colour to the navy border colour over the first third of b, stays navy over the middle third, and blends from navy to the eye white over the last third. **(read)** `IrisBorder`, a `ThreeSectionRamp` with stops at 0.33 and 0.66.

The whole material then picks its base colour with three switches. **(read)** `EnhancedEye`.

1. Inside the pupil, where p is below `PupilSize`, the colour is `PupilColor`.
2. Inside the iris, where n is at most 0.39, the colour is the iris colour above.
3. On the rest of the eyeball disc, the colour is `EyeWhiteColor`, flat white by default.
4. On the cornea shell, which is out of range, the colour is `OuterLayerColor`.

### The bump, the roughness and the cornea

The tree makes a bump from the brightness of its colours. **(read)** `EnhancedEye` and `IrisMain`.

- In the pupil the height is the brightness of the pupil colour.
- In the iris the height is the brightness of a second ramp of the same pattern value s, with softer stops at 0.2 and 0.9. Its inner ring and outer ring use the brightness of their own colours. This switch ends its second and third zones both at 0.8, so its outer-ring zone starts at 0.8. Between 0.8 and 0.85 the outer ring still has the minor colour, so the height there is the same as in the colour switch.
- On the eye white the height is the brightness of the white.
- On the cornea shell the height is the brightness of `OuterLayerColor`.
- A Bump node with strength `IrisBumpStrength` (0.3) and distance 1.0 turns the height into the surface normal.

So the light fibres stand out above the dark ones. **(inference)**

The other Principled BSDF inputs are set as follows. **(read)** `EnhancedEye`.

- Roughness is 1.0 in the pupil, so the pupil gives no reflection. It is `InnerLayerRoughness` (0.05) on the rest of the eyeball and `OuterLayerRoughness` (0.0) on the cornea shell.
- Transmission is 0 on the eyeball and `OuterLayerTransmission` (1.0) on the cornea shell, so the cornea is clear glass.
- The index of refraction is 1.33 everywhere. The coat weight is 0.4 and the coat roughness is 0 everywhere. The alpha is 1.0.
- Subsurface, metallic and sheen stay at 0.

In Cycles, the clear cornea shell bends the light that reaches the sunken iris, so the iris shifts and magnifies with the view as in a real eye. **(inference)** from the transmission, the index of 1.33 and the 3.6 mm gap between the cornea and the pupil.
In EEVEE that only works if screen-space refraction is turned on, and MPFB sets only the blend mode. **(inference)** a search of `humanservice.py`, `materialservice.py` and `importhuman.py` found no refraction setting. **(not verified)** in Blender itself.

### What the procedural eye does not have

- No veins, redness, tint or shading on the eye white, which is one flat colour. **(read)**
- No collarette, crypts or furrows. The only structure is the Voronoi network and the two rings. **(read)**
- No limbal ring width or softness inputs. The ring's place is set by `IrisSection3End`, and its width is the rest of the iris. **(read)**
- No parallax or refraction in the shader. Depth comes only from the mesh and from Cycles' refraction through the cornea shell. **(read)**
- No different colour per eye, because both eyes share one material. **(inference)**
- No use of the eye textures. The procedural material ignores them. **(read)**

MPFB2's folder `src/mpfb/data/uv_layers/` holds files named `eyes_narrow_solid`, `eyes_wide_cross_split` and similar. **(read)** They are texture layouts of the skin round the eyes for MPFB's makeup tool, not of the eyeball. **(read)** `mpfb2/src/mpfb/ui/create_assets/makeup/makeuppanel.py`.

## 5 Eyebrows and eyelashes

The system pack has 12 eyebrows and 4 eyelash sets. **(read)** `sys/eyebrows/`, `sys/eyelashes/` and `sys/packs/makehuman_system_assets.json`.

- Each eyebrow is a strip of 124 vertices and 96 faces, bound to the skin as a proxy. **(read and inference)** counted. The 12 files have different shapes, because their checksums differ. **(inference)**
- Each eyelash set has 250 vertices and 184 faces. **(read and inference)**
- Every eyebrow and eyelash texture is a 512 by 512 RGBA PNG whose alpha cuts out the hairs. **(read)** `file`.
- Every eyebrow and eyelash material uses diffuse colour 1, specular colour 0, shininess 0.5, transparency on and back-face culling off, with MakeHuman's phong shader. **(read)** the `.mhmat` files.
- All are CC0, by "makehuman_system". **(read)** the pack index and the file headers.

The asset pack page also lists "Eyebrows 01" and "Eyelashes 01" by Mindfront as high-resolution sets, under "Mesh assets shared under CC0". **(read)** `dl/assetpacks.html`. Neither pack was downloaded or checked. **(not verified)**
The existing note `2026-11-19-eyelids-and-lashes.md` covers our own lash strip, so this note does not compare lashes further.

## 6 How these compare with our eyeballs

### Our eyeballs today

- Our eyeball is a grid of rings round the eye's forward axis. It has 147 front rings 0.75 degrees apart and 7 back rings, with 240 points per ring, so 36,960 points per eye. **(read)** `crates/character_customisation/head/head_eyes/src/ball.rs`.
- Its shape is an ellipsoid whose three radii are fitted to each eye opening whenever the head changes. Its centre is the mean of the eye's 8 eyeball-centre vertices. **(read)** `head_eyes/src/ellipsoid.rs`.
- Its default radius is 12.3 mm. **(read)** `head_eyes/src/piece.rs`, `EYEBALL_RADIUS`.
- The paint is procedural, on the GPU, at 512 by 512 pixels per eye. **(read)** `head_paint/src/eyeball.rs`, `EYE_PIXELS`, and `head_paint_gpu/shaders/eyeball.wgsl`.
- The paint is mapped by each point's place seen from the front, and gaze moves the painted iris across the ball. **(read)** `ellipsoid.rs` and the gaze sliders in `head_paint/src/eyeball.rs`.
- The paint has 24 sliders. They cover the iris hue, lightness and strength, the iris size, the fibres, 100 patterns, the outer ring and its width, a second colour round the pupil with a collarette, the pupil size, clouding, the white's tint and redness with veins, lid shading, a painted catchlight, gaze and a second eye's hue. **(read)** `head_paint/src/eyeball.rs`, `SLIDERS`.
- Viewer 2 draws the eyeball as one opaque surface with roughness 0.4, with no cornea layer and no normal map. **(read)** `crates/character_customisation/tools/viewer2/sliders.js`, line 326.

### Sizes side by side

| Measure | MakeHuman high-poly eye | Our eyeball |
|---|---|---|
| Eyeball radius | 14.4 to 14.95 mm | 12.3 mm by default, then fitted per head as an ellipsoid |
| Eyeball radius divided by the RMS size of the 8 eye joint vertices | 14.95 / 6.45 = 2.32 | 12.3 / 6.907 = 1.78 |
| Iris width | about 11.9 mm, painted | 11.8 mm by default, a slider from 8 to 15 mm |
| Pupil width | about 3.3 mm, painted, about 0.28 of the iris | a slider, 0.32 of the iris by default |
| Cornea | a separate clear shell, 1.1 mm proud of the white | none |
| Iris surface | sunken cone, pupil about 2 to 2.5 mm behind the white's sphere | painted on the ball's surface |
| Iris radius in texture pixels | about 117 | about 123 at 11.8 mm |
| Points per eye | 532 | 36,960 |

The joint vertices are the 8 vertices of MakeHuman's `joint-l-eye` group, which we believe are our "8 eyeball-centre vertices". **(inference)** both are groups of 8 at the eye's centre, and their RMS size is 6.45 mm in `base.obj` against 6.907 mm in our code. The two sizes differ, so the match is **(not verified)**.
Measured against the same joints, MakeHuman's eyeball is about 1.3 times the size of ours. **(inference)**
The iris detail of a MakeHuman texture has about the same pixel size as our paint. **(inference)**

### Could MakeHuman's eye mesh replace ours

No. **(inference)**

- It is a sphere bound to the helper eyeball. It follows MakeHuman's eye sliders, but it is not fitted to the opening, so the gap between lids and white that our ellipsoid fit closes would come back.
- It is about 1.3 times our eyeball's size, so it would poke through the lids or sit too far back on most heads.
- Its sunken iris needs real refraction through the cornea to look right. In a game rasteriser without refraction, a sunken iris looks dark and too small when seen from the side.
- Its cornea shell needs a second, blended draw with sorting against the lids and lashes.
- Its gaze turns the mesh with a bone. Our gaze slides the paint, which keeps the fitted ellipsoid still.
- With 532 points per eye it is far coarser than our 36,960, and the coarse shape is not what limits us.

### Could MakeHuman's textures feed our paint

Yes, as detail, with some work. **(inference)**

The nine irises are the one part of MakeHuman's eyes with more detail than our procedure.
They are CC0, about the same resolution as our paint, and centred at known places.
We could use them the way we now use MakeHuman's skin textures, as a "photo detail" layer over our own colour.

1. A bake tool in Rust reads each texture's left iris round (0.295, 0.3).
2. It resamples the iris into a polar grid, with the angle round the eye and the radius from the pupil's edge (about 0.032) to the iris's edge (about 0.116). This makes the detail independent of the painted pupil size.
3. It keeps only the brightness detail by dividing out the ring's mean colour, so our hue, lightness and strength sliders still set the colour.
4. Our eyeball shader reads that grid with our own pupil and iris radii, and blends it over the procedural fibres by a new slider.
5. The nine irises become nine choices of a "Pattern source" slider next to our 100 procedural patterns.

The cost would be a one-off bake of nine small images, of about 256 by 64 pixels each in polar form, one texture binding and a few lines in `eyeball.wgsl`.
The risks are three. The brown iris is too dark to carry much detail. The irises may have a baked light direction. The two irises in one texture are not exact copies of each other, so we would pick one per texture. **(inference)** `lr.py` found no shift of up to 4 pixels that makes them match.
The shared eye white could feed vein detail in the same way, but its baked rim darkening would need removing first, and our veins are already procedural. **(inference)**

### What else is worth borrowing

These are ideas, not code. **(inference)**

- A bump from the iris pattern's brightness, as MPFB does, would give the fibres some relief under moving light. In a game shader we would compute it from our own fibre value in the fragment shader.
- A cornea highlight without a cornea mesh. A shader can bend the normal over the iris disc as if a bulge of about 1.1 mm sat there. That makes the reflection of a light slide across the iris as the head turns, which replaces our fixed painted catchlight in the engine.
- A cheap fake of the iris depth. A small parallax offset of the iris paint toward the viewer, scaled by about 2.5 mm of depth, imitates what MakeHuman gets from a sunken iris and a refracting cornea.
- A clear coat. MPFB uses a coat of 0.4 with roughness 0 over a base of roughness 0.05, while we use one roughness of 0.4. A wet eye needs a sharp, low-roughness reflection. KOTOR's look may still want ours softer.

## 7 Licences

- MakeHuman 1.x splits its licence in two. Its code, which includes Python files, scripts and GLSL shaders, is AGPL version 3 or later. Its assets are CC0 1.0. Assets include "the base mesh and proxies", "targets and modifiers", "textures" and "clothes (any MHCLO-based asset)". **(read)** `makehuman/LICENSE.md`.
- MPFB2 uses the same split, with GPL version 3 or later for code. Its assets are CC0 1.0. Code includes "python files, shell scripts and configuration files". Assets also include "rigs, poses and expressions" and "JSON data with mesh information". **(read)** `mpfb2/LICENSE.md`, `mpfb2/LICENSE.CODE.md` and `mpfb2/LICENSE.ASSETS.md`. The add-on's manifest says `SPDX:GPL-3.0-or-later`. **(read)** `mpfb2/src/mpfb/blender_manifest.toml`.
- The eye meshes, the nine eye textures and the eye materials are CC0. Each file says so in its header, and the pack index says so too. **(read)**
- The eyebrows and eyelashes of the system pack are CC0. **(read)**

What we may reuse as data, copied into our repository, is the following. **(inference)** from the licences above.

- The eye meshes (`high-poly.obj`, `low-poly.obj` and their `.mhclo` files).
- The nine eye textures and the eye `.mhmat` files.
- The eyebrow and eyelash meshes and textures.
- The base mesh's helper and joint vertex groups, as JSON data with mesh information.

What we may only re-implement is the following. **(inference)**

- MakeHuman's lit sphere shader, which is AGPL code.
- MPFB2's Python, which is GPL code.
- MPFB2's `procedural_eyes.json`. It is a node graph, which is program logic, and the licence names "configuration files" as code. It is not mesh information. We should treat it as GPLv3 to be safe. Its ideas and maths, as written out in this note, may be re-implemented in our own shader.
- The lit sphere picture `skinmat_eye.png` is listed as an asset by type, being an image that affects the graphical output, so it is likely CC0. **(not verified)** whether MakeHuman counts it as a user interface image, which would make it AGPL. We have no use for it.

CC0 asks for no credit, but crediting MakeHuman for any texture detail we ship would match how the project credits other sources. **(inference)**

## What could not be confirmed

- Blender's default value of an unlinked Math node input, which we believe is 0.5, and the Voronoi node's default feature, metric and dimensions, which we believe are F1, Euclidean and 3D. MPFB's file does not store them.
- Whether MPFB's eyes refract in EEVEE without extra settings.
- Whether the horizontal seam from the one-argument arctangent shows in Blender. Our own evaluation of the tree did not show it, but it used a different Voronoi hash.
- Whether our 8 eyeball-centre vertices are MakeHuman's `joint-l-eye` group. If they are not, the 1.3 size ratio changes.
- The Mindfront "Eyebrows 01" and "Eyelashes 01" packs were not downloaded.
- Whether the irises in the nine textures are photographs or paintings, and whether they carry a baked light direction.
