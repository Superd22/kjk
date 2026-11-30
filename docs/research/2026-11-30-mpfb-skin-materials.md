# MPFB2's skin, lip and makeup materials, the complete reference (2026-11-30)

This note documents every skin-related material, node tree, setting, mask and texture in MPFB2, MakeHuman's plugin for Blender. It is
written so that the kjk head paint can be rebuilt from scratch without opening MPFB. It extends three earlier notes in
`docs/research/`: `2026-11-30-lips-makehuman-texture-and-shading.md`, `2026-11-28-open-source-skin-reuse.md` and
`2026-11-28-procedural-skin-that-reads-as-skin.md`. Where this note corrects one of them, it says so.

## Summary

MPFB2 offers five skin types. GameEngine and MakeSkin are plain texture materials with nothing procedural. Enhanced adds a 5% red tint, a
thin clear coat and fine bump noise ("pores") on top of the skin picture, and Enhanced + SSS adds a faint subsurface scattering driven by
the shipped `sss.png`. Multilayered is the only type with regions. It builds one shader for the body, the face, the ears, the lips, the
nails, the aureolae and the genitals, and blends them with the shipped greyscale region masks. Its procedural layers are colour
blotches, sparse dark spots, thin blue veins, a fine bump "unevenness", a Voronoi network of skin-cell grooves, and on the lips a
vertically stretched crease bump. All of these detail layers are bump or colour only. None of them darkens the lips' creases.

Four findings change how the earlier notes read MPFB. First, Enhanced's pores are a Noise texture in UV space, not a Voronoi texture.
Second, with a skin picture loaded, the Multilayered spots and the eyelid colour have no visible effect, because their target colour
is the skin picture itself. Third, the Enhanced + SSS weight is only about 0.015 to 0.02 once `sss.png` is decoded, so its scattering
is very faint. Fourth, MPFB has a real makeup system, called ink layers. An ink layer is a painted RGBA picture on its own UV map, and
MPFB ships 13 such "focus" UV maps (lips, eyelids, eye areas, face, neck, scalp), but no painted makeup pictures. Makeup is colour
only, with no gloss or relief.

Nothing in MPFB uses age, sex or ethnicity to change the skin. Skin colour comes only from which skin picture is loaded, plus a few
tint controls.

## How to read the source marks

- **(read)** means I opened the file and the claim comes from it. Paths are relative to the root of the MPFB2 clone.
- **(inference)** means my own reasoning from what I read, for example a value computed from two read values.
- **(not verified)** means I could not confirm it, for example Blender's runtime behaviour that the repository does not state.

The clone is MPFB2 `master` at commit `d9648f3257a0b9712281d466245f30d656250154` (2026-11-26), in
`/private/tmp/claude-501/-Users-david-perso-kjk/6020d044-1910-41bf-b745-60c246496dbf/scratchpad/research/mpfb2-src`. I read the files
and ran no code from it. I measured the pictures with my own scripts outside the clone. In the paths below, `R/` means `src/mpfb/`.

## Terms

- A **node** is one operation in Blender's shader graph, for example a noise texture or a mix.
- A **group** (or composite) is a saved sub-graph used as one node. MPFB's groups are named `Mpfb...`, for example `MpfbLips`.
- **Principled BSDF** is Blender's standard physically based surface. It has a base colour, a roughness, a normal, a clear coat
  ("Coat Weight" and "Coat Roughness") and subsurface scattering inputs ("Subsurface Weight", "Radius", "Scale", "IOR", "Anisotropy").
  The effective scattering distance per colour channel is the radius times the scale (not verified, Blender behaviour).
- A **Mix** node with factor f returns A × (1 − f) + B × f. MPFB's Mix nodes clamp the factor to 0..1 (read:
  `R/entities/nodemodel/v2/primitives/nodewrappershadernodemix.py`, `clamp_factor` True).
- A **Bump** node turns a height value into a tilted normal. Its "Strength" sets how much the normal tilts. "Invert" flips the relief.
  Its defaults are strength 1, distance 1, no invert (read: `R/entities/nodemodel/v2/primitives/nodewrappershadernodebump.py`).
- The **scale factor** is how many Blender units one decimetre of the human is. The default "Meter" scale makes it 0.1 (read:
  `R/ui/new_human/randomize/characterbuilder.py:35`, `_SCALE_BY_FACTOR = {"METER": 0.1, ...}`). The scale is applied to the mesh, so
  object coordinates are in metres (read: `R/services/objectservice.py:848-849`, `transform_apply(scale=True)`).
- **Object coordinates** are the mesh's own 3D position. All Multilayered noise uses them, so its patterns are 3D and ignore the UV
  layout (read: every `link("Texture Coordinate", "Object", ...)` in the composites).
- A **noise scale** S on object coordinates in metres gives features about 1/S metres across (inference, from how Blender's Perlin
  noise works). So "scale 400" means blotches about 2.5 mm across.
- **ValueRamp3** (`MpfbValueRamp3`) is a 4-stop piecewise-linear ramp. It has a value at 0, a value at position P1, a value at
  position P2 and a value at 1. It interpolates linearly between them and clamps each segment to 0..1 (read:
  `R/entities/nodemodel/v2/composites/nodewrappermpfbvalueramp3.py`). Its defaults are 1 at 0, 1 at 0.45, 0.4 at 0.7 and 0 at 1.
  One quirk: an input exactly equal to P1 or P2 gives 0, because the segments test "less than" and "greater than" (inference).

## Blender defaults that MPFB relies on

MPFB only sets the inputs it changes. Everything else keeps the defaults in its own primitive wrappers (read:
`R/entities/nodemodel/v2/primitives/`).

| Node | Default inputs |
|---|---|
| Principled BSDF | Base colour 0.8 grey, roughness 0.5, IOR 1.45, metallic 0, specular IOR level 0.5, coat weight 0, coat roughness 0.03, coat IOR 1.5, subsurface weight 0, radius (1, 0.2, 0.1), scale 0.05, subsurface IOR 1.4, anisotropy 0, method `RANDOM_WALK` |
| Noise texture | 3D, normalised, scale 5, detail 2, roughness 0.5, lacunarity 2, distortion 0 |
| Voronoi texture | 3D, F1, Euclidean, scale 5, randomness 1, detail 0 |
| Wave texture | Bands along X, sine profile, scale 5, distortion 0, detail 2, detail scale 1, detail roughness 0.5, phase 0 |
| Bump | Strength 1, distance 1, not inverted |
| Map Range | Linear, clamped, from 0..1 to 0..1 |

## The five skin types

The list is `R/ui/apply_assets/assetlibrary/properties/skin_type.json` (read). The "New human" panel has the same five plus "No skin" and
"From preset" (read: `R/ui/new_human/newhuman/properties/override_skin_model.json`). The importer from MakeHuman offers Enhanced,
Enhanced with SSS and Plain (read: `R/ui/new_human/importerpresets/properties/skin_material_type.json`).

| Key | Label | Default where | Built by |
|---|---|---|---|
| GAMEENGINE | GameEngine (PBR) | No | `R/entities/nodemodel/v2/materials/nodewrappergameengine.py` |
| MAKESKIN | MakeSkin (PBR) | Asset library default | `R/entities/material/makeskinmaterial.py` with `R/data/node_trees/makeskin.json` |
| ENHANCED | Enhanced | Importer default | `R/entities/material/enhancedskinmaterial.py` with `R/data/node_trees/enhanced_skin.json` |
| ENHANCED_SSS | Enhanced + SSS | `set_character_skin` default | Same as Enhanced, with the SSS nodes switched on |
| LAYERED | Multilayered | No | `R/entities/nodemodel/v2/materials/nodewrapperskin.py` and the composites |

The dispatch is in `HumanService.set_character_skin` (read: `R/services/humanservice.py:781-925`). There are no other skin types.

### GameEngine

GameEngine is a single Principled BSDF fed by the skin picture (read: `nodewrappergameengine.py:130-163`).

| Node | Settings | Feeds |
|---|---|---|
| DiffuseTexture (image) | The .mhmat `diffuseTexture`, sRGB | Its colour goes to Base Color. |
| AlphaMapTexture (image) | The same `diffuseTexture` picture | Its alpha goes to Alpha. |
| NormalMapTextue (image, name misspelt in MPFB) | The .mhmat `normalmapTexture`, Non-Color | Normal Map node, then Normal. |
| Principled BSDF | Blender defaults, then .mhmat values | Material output Surface. |

Each texture node is only created when the .mhmat names that file. The base colour default becomes the .mhmat `diffuseColor`. The
roughness becomes the .mhmat `roughness`. If the .mhmat only has `shininess`, the roughness becomes 1 − shininess, and a shininess
above 0.92 is treated as a bad legacy value and replaced by 0.3, which gives roughness 0.7 (read:
`R/entities/nodemodel/v2/materials/abstractmaterialwrapper.py:36-54`). There are no regions, no masks and nothing procedural.

### MakeSkin

MakeSkin is the default in the asset library. It is a Principled BSDF fed by every texture an .mhmat can name (read: `makeskin.json`
and `makeskinmaterial.py`). Each node is only created when its condition is true.

| Node | Created when | Settings | Feeds |
|---|---|---|---|
| Principled BSDF | Always | Base colour = .mhmat `diffuseColor` (default 0.5 grey), roughness 0.7, IOR 1.45, coat 0, sheen 0, subsurface 0, transmission 0, emission black | Material output, or the opacity mix |
| diffuseTexture | .mhmat has `diffuseTexture` | sRGB | Colour to diffuseIntensity Color2. Alpha to Principled Alpha. |
| diffuseIntensity (MixRGB) | Same | Color1 = `diffuseColor`, Color2 = 0.5 grey, Fac 1.0 | Base Color |
| aoTexture and aoMix (MixRGB, Multiply, Fac 1) | `aomapTexture` | Non-Color | aoMix = diffuseIntensity × AO, to Base Color |
| normalmapTexture and normalmap | `normalmapTexture` | Non-Color, strength 1 | Normal to the bump node's Normal |
| bumpmapTexture and bumpmap | `bumpmapTexture` (the bump node also when only a normal map exists) | Non-Color, bump strength 1, distance 1 | Principled Normal |
| roughnessmapTexture | `roughnessmapTexture` | Non-Color | Roughness |
| specularmapTexture and specularInvert (1 − x) | `specularmapTexture` | Non-Color | Roughness = 1 − specular |
| metallicmapTexture | `metallicmapTexture` | Non-Color | Metallic |
| transmissionmapTexture | `transmissionmapTexture` | Non-Color | Transmission Weight |
| subsTexture | `subsurfaceStrengthMapTexture` | Non-Color | Subsurface Weight |
| emcTexture, emsTexture | `emissionColorMapTexture`, `emissionStrengthMapTexture` | sRGB, Non-Color | Emission Color, Emission Strength |
| displacementmapTexture and displacementmap | `displacementmapTexture` | Non-Color, midlevel 0.5, scale 1 | Material output Displacement |
| opacitymapTexture, transparent, opacityMix | `opacitymapTexture` | Non-Color | Mix of a Transparent BSDF and the Principled by the opacity value |

A few behaviours follow from the wiring.
- The diffuseIntensity factor is fixed at 1.0, so with a picture loaded the base colour is the picture alone. The `diffuseColor` only
  shows when there is no picture (inference from the template values).
- When an AO map exists, both diffuseIntensity and aoMix are linked to Base Color. Blender keeps only one link per input, so the later
  AO link wins (inference, not verified in Blender). The same applies to the roughness map and the specular map, where the specular
  link comes later.
- On load, the template has placeholders only for file names and `diffuseColor`. The .mhmat values `roughness`, `bumpmapIntensity`,
  `normalmapIntensity`, `displacementMapIntensity`, `metallic`, `ior` and the SSS keys are not applied (read: the placeholder list of
  `makeskin.json`, and `_NODE_SOCKET_VALUES` in `makeskinmaterial.py`, which is only used when writing an .mhmat back out). The roughness
  is therefore always 0.7 unless a map is given (inference).
- `subsurfaceColorMapTexture` only produces a warning, because Blender 4 dropped the subsurface colour input (read: `_WARN_BL4_NAMES`).

MakeSkin is the only type besides Multilayered that supports makeup (see "Makeup and ink layers").

### Enhanced and Enhanced + SSS

Both types use one node group built from `R/data/node_trees/enhanced_skin.json` (read). `EnhancedSkinMaterial` fills the template's
placeholders (read: `R/entities/material/enhancedskinmaterial.py`). The group has these inputs.

| Input | Default | Notes |
|---|---|---|
| colorMixIn | (1, 0.2, 0.2) | A red tint |
| colorMixInStrength | 0.05 | 5% of the tint is mixed in |
| Roughness | 0.45 | The template default is 0.5, and the skin tweak sets 0.45 |
| Brightness | 0 | |
| Contrast | 0 | |
| Clearcoat | 0.1 | Goes to Coat Weight |
| Clearcoat Roughness | 0.3 | Goes to Coat Roughness |
| Pore scale | 2500 | Noise scale in UV units |
| Pore detail | 2 | |
| Pore distortion | 1 | |
| Pore strength | 0.2 | Bump strength |
| SSS strength | 0.2 | Only with SSS |
| SSS radius scale | 0.1 | Only with SSS. It is 1 at decimetre scale and 10 at centimetre scale. |
| SSS radius R, G, B | 1, 0.2, 0.1 | Only with SSS |

The graph inside the group works in four chains.

1. **Colour.** The diffuse picture (sRGB, sampled on UV) goes into a MixRGB with colorMixIn at factor colorMixInStrength. The result
   goes through a Bright/Contrast node and into Base Color. The picture's alpha goes to Alpha. With the defaults, the skin is the
   picture moved 5% toward (1, 0.2, 0.2).
2. **Specular.** Roughness goes straight to the Principled. The coat weight is 0.1 and the coat roughness 0.3.
3. **Pores.** A Noise texture on the **UV** coordinates, at scale 2500, detail 2, distortion 1 and Blender's default roughness 0.5, goes
   into a colour ramp from black at 0.2 to white at 0.5. The ramp's output is the height of a Bump node at strength 0.2. The bump's
   input normal comes from a Normal Map node fed by the .mhmat normal map, which is flat when there is none. The bump's normal goes to
   the Principled. This corrects the 2026-11-28 reuse note, which took MPFB's documentation to mean a Voronoi texture.
4. **Subsurface (Enhanced + SSS only).** `sss.png` (sampled on UV, sRGB) times "SSS strength" gives Subsurface Weight. The radius is
   (R, G, B) times "SSS radius scale", so (0.1, 0.02, 0.01) at the default scale. Subsurface Scale is not linked, so it keeps the
   default 0.05. The SSS inputs and nodes are only created when the type is ENHANCED_SSS (read: the `"create": "$has_sss"` flags).

What the pores and SSS amount to (inference).
- The pore noise lives in UV space. On MakeHuman's layout, the face mask is about 470 pixels of a 2,048 picture, or 0.23 of the UV
  square, for a face about 15 cm wide. Scale 2500 then gives features about 0.25 mm across on the face. The pore size changes from one
  UV island to another, and the noise can show seams where islands meet.
- `sss.png` is sampled as sRGB, so its stored values of about 0.30 decode to about 0.075 in linear. I measured a linear mean of 0.077 on
  the face, 0.092 on the lips, 0.095 on the eyelids and 0.086 on the ears (my script, over the >50% masks). The Subsurface Weight is
  therefore about 0.015 on the face and 0.018 on the lips. That is very faint scattering.
- The effective scattering distance is the radius times 0.05, so 5 mm for red, 1 mm for green and 0.5 mm for blue (not verified, it
  assumes Blender multiplies radius by scale).

**Regions in Enhanced.** Enhanced has no masks. `MaterialService.create_and_assign_material_slots` copies the material once for each of
the vertex groups `nipple`, `lips`, `fingernails`, `toenails`, `ears` and `genitals`, and assigns each copy to its group (read:
`R/services/materialservice.py:427-460`). Everything else, including the whole face, uses the body copy. The settings file then sets
each copy's group inputs, matching the copy by the part of its name after the first dot (read: `R/services/humanservice.py:879-925`).
The vertex groups come from `R/entities/socketobject/_extra_vertex_groups.py`, merged into the base mesh groups (read:
`R/services/objectservice.py:884-895`). On the full base mesh, `lips` has 418 vertices, `ears` 626, `nipple` 96, `fingernails` 168,
`toenails` 270 and `genitals` 0 (my count of the lists). A region boundary is therefore a hard edge along mesh faces, with no blending.

### The settings file for Enhanced

The file is `R/data/settings/enhanced_settings.default.json` (read). It is copied to the user's config folder on first use and can be
replaced by saved presets named `enhanced_settings.<name>.json` (read: `R/ui/presets/enhancedsettings/operators/`). There are no other
shipped presets. Every value is listed here. The Brightness and Contrast are 0, the Pore detail is 2, the Pore distortion is 1, and the
Clearcoat is 0.1 at roughness 0.3 in every slot.

| Slot | Roughness | Pore scale | Pore strength | colorMixIn | colorMixInStrength |
|---|---|---|---|---|---|
| body (also the face) | 0.45 | 2500 | 0.20 | (1, 0.2, 0.2) | 0.05 |
| ears | 0.45 | 2500 | 0.20 | (1, 0.2, 0.2) | 0.05 |
| lips | 0.35 | 1000 | 0.15 | (1, 0.2, 0.2) | 0.05 |
| nipple | 0.45 | 1000 | 0.20 | (1, 0.2, 0.2) | 0.05 |
| genitals | 0.45 | 2500 | 0.20 | (1, 0.2, 0.2) | 0.05 |
| fingernails | 0.25 | 2500 | 0 | (1, 1, 1) | 0.15 |
| toenails | 0.25 | 2500 | 0 | (1, 1, 1) | 0.15 |

The file has no SSS values, so every slot keeps the template's SSS defaults. The lips are slightly glossier than the face (0.35 against
0.45), and their pores are 2.5 times larger and a little weaker.

### Multilayered

Multilayered is the material `NodeWrapperSkin` (read: `R/entities/nodemodel/v2/materials/nodewrapperskin.py:471-523`). It is built by
`MaterialService.create_v2_skin_material` (read: `R/services/materialservice.py:266-337`). It has these top-level nodes.

| Node name | Group | Inputs it sets |
|---|---|---|
| colorgroup | MpfbSkinMasterColor | SkinColor (0.71, 0.45, 0.32), AureolaeColor (0.6975, 0.3997, 0.3149), LipsColor (0.8, 0.3834, 0.3199) |
| bodygroup | MpfbBody | ColorVariationStrength 0.25, ColorVariationScaleMultiplier 35 |
| facegroup | MpfbFace | ColorVariationStrength 0.25, ColorVariationScaleMultiplier 40 |
| earsgroup | MpfbEars | None |
| lipsgroup | MpfbLips | None |
| aureolaegroup | MpfbAureolae | None |
| genitalsgroup | MpfbGenitals | None |
| fingernailsgroup, toenailsgroup | MpfbNails | None |
| masternormal | Normal Map node | Strength 1 |
| BodySectionsRouter | MpfbBodySectionsRouter | Its output goes to the material's Surface |
| DiffuseTexture (added when the .mhmat has one) | Image, sampled on UV | Its colour goes to colorgroup's DiffuseTexture input |

The connections are as follows (read).
- The master colour group sends SkinColor to the body, the face and the ears. It sends LipsColor to the lips, EyelidColor to the face,
  SpotColor and VeinColor to the body, the face and the ears, NavelCenterColor to the body, AureolaeColor to the aureolae,
  GenitalsColor to the genitals, and the nail colours to the nails.
- masternormal's Normal goes to every region group's Normal input. When the .mhmat has a normal map, an image node is created and fed
  into masternormal (read: `materialservice.py:144-211`). Otherwise the normal map node is flat.
- Each region group outputs one BSDF to the router.

When there is no diffuse picture, `DiffuseTextureStrength` is set to 0, so the master colours are used as flat colours. When there is
one, it is set to 1 (read: `materialservice.py:291-330`).

Values can be overridden per group when a human is loaded from a preset (read: `humanservice.py:848-854`, the `slot_overrides` keyed
`color`, `body`, `face`, `ears`, `lips`, `aureolae`, `genitals`, `fingernails`, `toenails`). Multilayered gets no material copies; all
regions live in one material.

## The Multilayered groups, one by one

Every group below is read from `R/entities/nodemodel/v2/composites/nodewrapper<name>.py`. "Defaults" means the group's own input
defaults. "Used" means the value the Multilayered material actually feeds it, when that differs. Ranges are the socket's min and max.

### Master colour (MpfbSkinMasterColor)

This group decides the base colour of every region and applies the makeup ink. It holds ten copies of `MpfbColorLayerMixer`, one per
colour output.

| Input | Default | Range |
|---|---|---|
| DiffuseTexture | (0.807, 0.5647, 0.4342) | Colour |
| DiffuseTextureStrength | 1.0 (set to 0 or 1 by the material builder) | 0..1 |
| InkLayerColor | (0.0119, 0, 1) | Colour |
| InkLayerStrength | 0 | 0..1 |
| SkinColor, SkinOverride | (0.71, 0.45, 0.32), 0 | Override 0..1 |
| AureolaeColor, AurolaeOverride | (0.6975, 0.3997, 0.3149), 0 | 0..1 |
| NavelCenterColor, NavelCenterOverride | (0.3467, 0.1912, 0.1356), 0 | 0..1 |
| LipsColor, LipsOverride | (0.8, 0.3834, 0.3199), 0 | 0..1 |
| FingernailsColor, FingernailsOverride | (1, 0.7206, 0.6135), 0 | 0..1 |
| ToenailsColor, ToenailsOverride | (1, 0.7231, 0.6105), 0 | 0..1 |
| SpotColor, SpotOverride | (0.0762, 0.0137, 0.003), 0 | 0..1 |
| EyelidColor, EyelidOverride | (0.3467, 0.1912, 0.1356), 0 | 0..1 |
| GenitalsColor, GenitalsOverride | (0.6795, 0.3608, 0.3062), 0.5 | 0..1 |
| VeinColor | (0.1413, 0.1301, 0.5029) | Colour |

The colour layer mixer (`MpfbColorLayerMixer`) does two steps for each output (read: `nodewrappermpfbcolorlayermixer.py`).
1. f = clamp(DefaultColorStrength − MixinOverrideStrength, 0, 1). The base result is MixinColor × (1 − f) + DefaultColor × f.
2. The final result is base × (1 − OverlayStrength) + OverlayColor × OverlayStrength.

The master colour wires every mixer the same way, except the veins. DefaultColor is the diffuse picture. DefaultColorStrength is
DiffuseTextureStrength. MixinColor is the region's colour. MixinOverrideStrength is the region's override. The overlay is the ink.

What this means for each case (inference).
- With a skin picture and no overrides, every region's colour is the picture itself. The region colours above do nothing.
- An override slider of 0.3 pulls that region 30% toward its flat colour. For the lips this is the only lipstick control in the
  material. GenitalsOverride defaults to 0.5, the only override that is on by default.
- With no picture, every region is its flat colour.
- The vein mixer uses VeinColor for both its default and its mixin colour, so the vein colour is always the blue (0.1413, 0.1301,
  0.5029), with or without a picture.
- The ink overlay is applied to every output, including the spot and vein colours, before any procedural layer.

### Body sections router (MpfbBodySectionsRouter)

The router blends the region shaders with the masks, in a fixed order (read: `nodewrappermpfbbodysectionsrouter.py`). It starts from
the body shader. Then, for each region in turn, a Mix Shader blends the result so far toward that region's shader, with the region's
mask as the factor. The order is aureolae, face, lips, fingernails, toenails, ears, genitals. A later region wins over an earlier one,
so the lips sit on top of the face, and the ears on top of everything before them.

Each mask factor comes from a `MpfbSystemValueTexture...` group. It samples its `mpfb_*.jpg` picture on the UV map and converts it to a
grey value with an RGB-to-BW node (read: `nodewrappermpfbsystemvaluetexture.py`). The mask's grey value is the factor directly, with no
threshold. Because the router mixes whole shaders, the masks blend the colour, the roughness, the normal and the subsurface settings
together (inference, from how a Mix Shader works).

### Skin (MpfbSkin), the shared stack for the body, the face and the ears

`MpfbSkin` chains five layer groups and an SSS group. It outputs Color, Roughness, Normal and the five SSS values.
- Colour order: SkinColor → colour variation → veins → spots → Color.
- Normal order: Normal → unevenness → dermal → Normal.
- Roughness passes through unchanged.

Its own defaults are listed below. The body, face and ears pass all of their inputs through, so their own defaults are what counts.

| Input | MpfbSkin default | Body | Face | Ears |
|---|---|---|---|---|
| Roughness | 0.5 | 0.35 | 0.35 | 0.35 |
| SSSWeight | 0 | 0.1 | 0.1 | 0.1 |
| SSSRadiusMultiplyer | 0.5 | 0.7 | 0.5 | 0.8 |
| SSSRadius X, Y, Z | 1, 0.2, 0.1 | 1, 0.2, 0.1 | 1, 0.2, 0.1 | 1, 0.2, 0.1 |
| SSSIor | 1.4 | 1.4 | 1.4 | 1.4 |
| SSSAnisotropy | 0 | 0.8 | 0 | 0 |
| SpotStrength | 0.6 | 0.6 | 0.6 | 0.6 |
| SpotScaleMultiplier | 20 | 20 | 22 | 21 |
| SpotDetail, Distortion, Roughness | 1, 0, 0 | same | same | same |
| SpotValley, SpotPeak | 0.848, 0.916 | same | same | same |
| UnevennessScaleMultiplier | 150 | 150 | 200 | 250 |
| UnevennessBumpStrength | 0.1 | 0.1 | 0.08 | 0.1 |
| UnevennessDetail, Distortion, Roughness | 3, 1.5, 0 | same | same | same |
| DermalScaleMultiplier | 70 | 70 | 120 | 150 |
| DermalBumpStrength | 0.15 | 0.15 | 0.1 | 0.1 |
| SmallVein, LargeVeinScaleMultiplier | 1.1, 0.6 | same | same | same |
| VeinStrength | 0.08 | 0.08 | 0.08 | 0.1 |
| ColorVariationStrength | 0.15 | 0.25 (set by the material) | 0.25 (set by the material) | 0.15 |
| ColorVariationScaleMultiplier | 30 | 35 (set by the material) | 40 (set by the material) | 30 |
| ColorVariationBrightness | −0.5 | −0.5 | −0.5 | −0.5 |
| ColorVariationDetail, Distortion, Roughness | 1, 0.5, 0 | same | same | same |

Ranges (read): the strengths and the roughness are 0..1. Detail is 0..15. Distortion is −1000..1000. SpotValley is 0..0.99 and SpotPeak
0.01..1. The scale multipliers are roughly 0..1000 or −10000..10000, depending on the group.

Each region group feeds MpfbSkin's outputs into its own Principled BSDF, with `subsurface_method` set to `RANDOM_WALK_SKIN`. There is no
coat in Multilayered, so the coat weight stays 0 (read: no Coat link in the region groups). One difference: the ears group does not
link SSSScale, so its Principled keeps Blender's default Subsurface Scale of 0.05 instead of 0.1 × 0.8 = 0.08 (read: no "SSSScale" link
in `nodewrappermpfbears.py`).

### Colour variation (MpfbSkinColorVariation)

This layer adds soft darker blotches (read: `nodewrappermpfbskincolorvariation.py`).
1. scale = ColorVariationScaleMultiplier ÷ scale factor. On the face, 40 ÷ 0.1 = 400 per metre, so blotches about 2.5 mm across
   (inference).
2. n = Noise(object position, scale, detail = ColorVariationDetail 1, distortion 0.5, roughness 0).
3. dark = Bright/Contrast(colour, brightness = −0.5, contrast 0). For contrast 0 this is max(colour − 0.5, 0) in linear values
   (not verified, Blender's formula). For the default skin (0.71, 0.45, 0.32), dark is (0.21, 0, 0), a deep red.
4. out = mix(colour, dark, n × ColorVariationStrength).

The noise is mostly between 0.3 and 0.7, so the face moves 7% to 18% toward the deep red, by patches (inference). This acts on colour
only.

### Veins (MpfbSkinVeins)

This layer draws thin blue lines (read: `nodewrappermpfbskinveins.py`).
1. Small veins: a Wave texture (bands along X, sine) on object coordinates rotated by a Mapping node, at scale SmallVeinScaleMultiplier
   ÷ scale factor (1.1 ÷ 0.1 = 11 per metre), distortion 20, detail 3, detail scale 4. The rotation is a Combine XYZ with Z = 90 fed
   into the Mapping's rotation, which Blender reads in radians, so the actual angle is 90 radians, about 117 degrees (inference, a
   probable bug).
2. Large veins: a Wave texture on unrotated object coordinates, at scale 0.6 ÷ 0.1 = 6 per metre, distortion 15, detail 2, detail
   scale 4, detail roughness 0.4, phase 0.5.
3. Each wave is cut to its peaks. The small one becomes 1 where it is above 0.99, the large one where it is above 0.995. The two are
   joined with a maximum. The result is a hard 0 or 1 line mask.
4. out = mix(colour, VeinColor, mask × VeinStrength). With 0.08, a vein moves the colour 8% toward blue.

The strong distortion turns the wave bands into wandering lines. Colour only.

### Spots (MpfbSkinSpot)

This layer adds sparse small spots (read: `nodewrappermpfbskinspot.py`).
1. scale = SpotScaleMultiplier ÷ scale factor. On the face 22 ÷ 0.1 = 220 per metre, so about 4.5 mm (inference).
2. n = Noise(object position, scale, detail 1, distortion 0, roughness 0).
3. m = ValueRamp3(n) with 0 at 0, 0 at SpotValley 0.848, 1 at SpotPeak 0.916, 1 at 1. Only the noise's rare peaks above 0.848 make a
   spot, and the spot ramps fully in by 0.916.
4. out = mix(colour, SpotColor, m × SpotStrength), so up to 60% toward the spot colour.

With a skin picture loaded, SpotColor from the master colour is the picture itself. A spot then only pulls the colour back to the
untouched picture, undoing the colour variation and veins at that point. The dark brown spots only appear with no picture, or with
SpotOverride above 0 (inference from the master colour wiring).

### Unevenness (MpfbSkinNormalUnevenness)

This layer is a fine bump (read: `nodewrappermpfbskinnormalunevenness.py`). The height is Noise(object position, scale = multiplier ÷
scale factor, detail 3, distortion 1.5, roughness 0). A Bump node at UnevennessBumpStrength tilts the incoming normal. On the face the
scale is 2000 per metre, so features about 0.5 mm across, at strength 0.08 (inference for the size). Normal only.

### Dermal, the skin-cell lines (MpfbSkinNormalDermal)

This layer carves a network of fine grooves like the lines between skin cells (read: `nodewrappermpfbskinnormaldermal.py`).

| Input | Default | Range |
|---|---|---|
| DermalScaleMultiplier | 70 | −10000..10000 |
| DermalBumpStrength | 0.15 | 0..1 |
| DermalValley | 0.05 | 0..1 |
| DermalPeak | 0.1 | 0..1 |

1. d = Voronoi distance to edge (object position, scale = multiplier ÷ scale factor). On the face, 1200 per metre, so cells about
   0.8 mm across (inference).
2. h = ValueRamp3(d) with 1 at 0, 1 at 0.05, 0 at 0.1, 0 at 1. h is 1 within 0.05 of a cell edge and fades to 0 by 0.1.
3. An inverted Bump node at DermalBumpStrength turns h into grooves along the cell edges.

MpfbSkin does not pass DermalValley or DermalPeak, so these defaults always apply. Normal only.

### SSS control (MpfbSSSControl)

| Input | Default | Range |
|---|---|---|
| SSSWeight | 0 | 0..1 |
| SSSScaleMultiplier | 0.5 | 0.001..100 |
| SSSRadiusX, Y, Z | 1, 0.2, 0.1 | |
| SSSIor | 1.4 | 0..10 |
| SSSAnisotropy | 0 | 0..1 |

It outputs the weight, the IOR and the anisotropy unchanged. It combines the radius into a vector. Its SSSScale output is scale factor
× SSSScaleMultiplier (read: `nodewrappermpfbssscontrol.py`). The Principled's Subsurface Scale is therefore 0.05 on the face (0.1 × 0.5),
0.07 on the body, 0.1 on the lips and 0.05 on the ears (the last by Blender's default, see above). With radius (1, 0.2, 0.1), the face
scatters red about 5 cm, green 1 cm and blue 0.5 cm, and the lips twice as far (not verified, Blender's radius × scale rule). These
distances are much larger than in Enhanced + SSS, but the weight is only 0.1 or 0.2.

### Character info (MpfbCharacterInfo)

This group reads six object properties with Attribute nodes (read: `nodewrappermpfbcharacterinfo.py`). They are `MPFB_GEN_scale_factor`,
`MPFB_HUM_gender`, `MPFB_HUM_age`, `MPFB_HUM_height`, `MPFB_HUM_weight` and `MPFB_HUM_muscle`. Only `scale_factor` is used anywhere in
the skin. No group reads age, sex, height, weight or muscle (read: a search of every composite's links).

### Face (MpfbFace)

The face passes its inputs to an MpfbSkin and feeds a Principled BSDF (read: `nodewrappermpfbface.py`). Before MpfbSkin, one Mix node
blends SkinColor toward EyelidColor with the eyelid mask (`MpfbSystemValueTextureEyelids`, `mpfb_eyelids.jpg`) as the factor. The face's
own EyelidColor default is (0.2664, 0.0802, 0.0273), but the master colour's EyelidColor output replaces it. All its numbers are in the
MpfbSkin table above.

### Lips (MpfbLips)

The lips do not use MpfbSkin. They have no colour variation, no veins, no spots and no skin-cell lines (read: `nodewrappermpfblips.py`).

| Input | Default | Range |
|---|---|---|
| LipsColor | (0.5, 0, 0.0022), replaced by the master colour's LipsColor | Colour |
| LipsCreaseScale | 10 | −10000..10000 |
| LipsCreaseStretch | 7 | 0.1..20 |
| LipsCreaseStrength | 0.15 | 0..1 |
| LipsRoughness | 0.4 | 0..1 |
| SSSWeight | 0.2 | |
| SSSRadiusMultiplyer | 1.0 | |
| SSSRadiusX, Y, Z | 1, 0.2, 0.1 | |
| SSSIor | 1.4 | |
| SSSAnisotropy | 0.8 | 0..1 |
| UnevennessScaleMultiplier | 150 | |
| UnevennessBumpStrength | 0.1 | 0..1 |
| UnevennessDetail, Distortion, Roughness | 3, 1.5, 0 | |
| Normal | from masternormal | |

The graph does five things.
1. **Colour.** LipsColor goes straight to Base Color. With a skin picture it is the picture.
2. **Roughness.** LipsRoughness, 0.4, goes straight to Roughness. The face uses 0.35, so in Multilayered the lips are slightly less
   glossy than the face. This is the reverse of Enhanced, where the lips are 0.35 and the face 0.45.
3. **Unevenness.** A MpfbSkinNormalUnevenness at scale 150 ÷ 0.1 = 1500 per metre and strength 0.1 tilts the master normal.
4. **Creases.** The object position is multiplied by (LipsCreaseStretch, 1, 1), so (7, 1, 1). A Noise texture samples it at scale
   LipsCreaseScale ÷ scale factor, so 100 per metre, with detail 4, distortion 2 and Blender's default roughness 0.5. Along X, the
   side-to-side axis of the body, the noise runs 7 times faster than along Y and Z. The noise features are therefore about 1.4 mm wide
   and 1 cm tall and deep, which makes vertical crease lines (inference; X is left-right for MakeHuman in Blender, not verified). The
   noise goes through the default ValueRamp3: 1 up to 0.45, down to 0.4 at 0.7, and down to 0 at 1. That height drives a Bump at
   LipsCreaseStrength 0.15, applied on top of the unevenness normal. Where the noise peaks, the height drops, so the peaks become
   grooves (inference).
5. **Subsurface.** SSS weight 0.2, radius (1, 0.2, 0.1), scale 0.1 × 1.0 = 0.1, IOR 1.4, anisotropy 0.8, method `RANDOM_WALK_SKIN`.

The 2026-11-30 lips note said the creases are "stretched 7 times across the mouth". More exactly, the X coordinate is multiplied by 7,
so the features are 7 times narrower side to side, which gives vertical lines.

### Ears (MpfbEars)

The ears are an MpfbSkin with their own numbers: roughness 0.35, unevenness 250, cell lines 150 at 0.1, veins 0.1, spots 21, colour
variation 0.15 at 30, SSS 0.1 with multiplier 0.8 but no scale link (read: `nodewrappermpfbears.py`).

### Body and navel (MpfbBody, MpfbSkinNavel)

The body is an MpfbSkin with the numbers in the table, plus a navel group in front of it (read: `nodewrappermpfbbody.py`,
`nodewrappermpfbskinnavel.py`). The navel group measures the UV distance to a fixed navel point at UV (0.3806, 0.5634) from
`MpfbBodyConstants`. Within NavelWidthMultiplier × 0.001 of it, it darkens the colour toward NavelCenterColor and adds a bump.
NavelColorStrength is 0.7, the width multiplier 11, and the bump strength 0.1.

### The parts below the head

These are listed for completeness. They do not touch the head.
- **Nails** (`nodewrappermpfbnails.py`): a Principled with NailsColor, NailsRoughness 0.2, NailsMetallic 0, SSS 0.1 at multiplier 1.0.
  No procedural layers.
- **Aureolae** (`nodewrappermpfbaureolae.py`): colour variation 0.3 at scale 70, a noise bump at scale 100 ÷ scale factor, and a
  Voronoi "wart" bump at scale 40 ÷ scale factor, randomness 0.4, strength 0.25. Roughness 0.45, SSS 0.1 at multiplier 0.6.
- **Genitals** (`nodewrappermpfbgenitals.py`): colour noise toward (0.3679, 0, 0.0004) at factor 0.5 and scale 400, bump noise at scale
  200 and strength 0.1, roughness 0.2, SSS 0. These two scales are not divided by the scale factor.

### UV landmarks in MpfbBodyConstants

The group also holds two mouth corners and their midpoint, in UV (read: `nodewrappermpfbbodyconstants.py`). The right mouth corner is
(0.91, 0.465), the left (0.91, 0.502), and the mouth centre (0.91, 0.4835). The nipples are at (0.3252, 0.699) and (0.4358, 0.699). No
skin group uses the mouth points. They agree with the lips mask below, which shows that MakeHuman's UV layout lays the mouth along V
(inference).

### Helper groups not used by the skin

`MpfbAdditiveRange2/3`, `MpfbColorRamp2/3/4`, `MpfbColorRouter2..5`, `MpfbShaderRouter2..5`, `MpfbValueRamp1/2/4`, `MpfbMassAdd`,
`MpfbNormalizeValue`, `MpfbWithinDistanceOfEither` and `MpfbEyeConstants` are not used by any skin group, except `MpfbValueRamp2` inside
the aureolae (read: my search of which groups each composite creates). They serve the procedural eyes and general tools.

## The region masks

All ten masks are greyscale JPEG pictures, 2,048 × 2,048, in `R/data/textures/` (read: their JPEG headers). Each is white on the
region and black elsewhere, on MakeHuman's own UV layout. I measured them by converting them to BMP and counting pixels with my own
script. Pixel rows are counted from the top. To get Blender's V coordinate, use V = 1 − row ÷ 2048.

| Mask | File size | Pixels above 50% | Box of the pixels above 50% (columns, rows) | Pixels between 10% and 90% | Used by |
|---|---|---|---|---|---|
| mpfb_face.jpg | 36 KB | 194,718 | 1530–1999, 799–1317 | 110,374 | Router (face shader) |
| mpfb_lips.jpg | 21 KB | 4,210 | 1832–1893, 1017–1100 | 1,200 | Router (lips shader) |
| mpfb_eyelids.jpg | 23 KB | 2,489 | 1702–1733, 964–1152 | 2,387 | Face group (eyelid colour) |
| mpfb_ears.jpg | 19 KB | 15,550 | 1687–1797, 715–1403 | 1,289 | Router (ears shader) |
| mpfb_inside-mouth.jpg | 20 KB | 77,438 | 1540–1899, 1760–2031 | 8,608 | Nothing |
| mpfb_aureolae.jpg | 17 KB | 1,199 | 652–907, 604–630 | 806 | Router |
| mpfb_fingernails.jpg | 18 KB | 1,302 | 831–1471, 1876–2024 | 434 | Router |
| mpfb_toenails.jpg | 18 KB | 413 | 50–746, 1927–2024 | 198 | Router |
| mpfb_genitals.jpg | 23 KB | 20,770 | 65–200, 1282–1504 | 8,282 | Router |
| mpfb_crotch.jpg | 25 KB | 52,527 above 10% | 30–807, 1138–1475 | 8,417 | Nothing |

What the masks look like (read: my 400-pixel crops of the head area, and the counts above).
- **Face.** A soft round blob over the face, about 470 by 520 pixels. Its edge is wide and feathered. The 10% outline is about 36 pixels
  outside the 50% outline, and 110,000 of its 255,000 lit pixels are partial. In the router this gives a soft change from body to face
  values across roughly 2 cm of skin (inference from about 2 pixels per millimetre).
- **Lips.** A small, nearly hard-edged shape, 62 by 84 pixels, so U 0.894–0.924 and V 0.463–0.503. The edge is about 2 to 3 pixels
  wide. The mask has faint JPEG noise far from the lips, which is why the 2026-11-30 work had to threshold it at 10%.
- **Eyelids.** Two small, mostly soft ovals stacked one above the other, about 32 pixels wide and 190 pixels tall in total. Which lids
  they cover, and whether both eyes share them in the UV layout, I could not confirm (not verified).
- **Ears.** A tall strip, 111 by 689 pixels.
- **Inside of the mouth** and **crotch.** Shipped, but no node in MPFB reads them (read: the only users of the system textures are the
  router and the face). The 2026-11-30 lips note also found that the inside-mouth mask covers mouth pieces far from the lips in our
  layout.

The masks are sampled on UV and used as plain factors. There is no blur, threshold or gamma step (read:
`nodewrappermpfbsystemvaluetexture.py`). The image node is set to sRGB, so Blender decodes the grey values as sRGB before the factor
is used (inference). A mask value of 0.5 in the file then becomes about 0.21 as a factor, which makes every soft edge narrower than
it looks (inference, not verified in Blender).

Our head uses its own texture layout. To reuse the masks, each must be re-sampled from MakeHuman's UV into our layout through the shared
mesh, the same way the 2026-11-30 work already does for the lips (inference).

## The SSS texture

`R/data/textures/sss.png` is a 2,048 × 2,048 RGBA PNG of 1.4 MB (read: its header). The red, green and blue channels are equal, and the
alpha is fully opaque (my measurement). Its 8-bit values run from 69 to 123, with a mean of 77, so it is a flat mid-dark grey with
slightly lighter areas (my measurement). Looking at it, the lighter areas are the nose, the lips, the eye area and the ears, and there is
a small "MakeHuman.org" credit printed in the lower right corner (read: my 512-pixel view).

Only Enhanced + SSS reads it, as the per-texel Subsurface Weight multiplied by "SSS strength" 0.2 (read: `enhanced_skin.json`). After
sRGB decoding, the linear means are 0.077 on the face, 0.092 on the lips, 0.095 on the eyelids and 0.086 on the ears (my measurement
over each mask). It therefore says that thin skin (lips, lids, nose, ears) scatters about 20% more than the cheeks. Multilayered does
not use it.

MPFB ships no other skin texture. There is no pore picture, no normal map, no roughness map and no cavity map (read: the listing of
`R/data/textures/`).

## How MPFB reads a MakeHuman .mhmat file

MPFB knows 26 colour, texture and intensity keys, 4 SSS keys and a set of flags (read: `R/entities/material/mhmatkeys.py`). Keys are
matched without regard to case (read: `R/entities/material/mhmaterial.py:138-153`). The table says which input each key reaches in
each skin type. A dash means the key is ignored by that type on load.

| .mhmat key | GameEngine | MakeSkin | Enhanced | Multilayered |
|---|---|---|---|---|
| diffuseTexture | Base Color and Alpha | Base Color and Alpha | Base Color (after tint) and Alpha | Master colour's DiffuseTexture |
| diffuseColor | Base Color when no picture | Base Color when no picture | – | – |
| diffuseIntensity | – | – (only written out) | – | – |
| normalmapTexture | Normal Map, then Normal | Normal Map, then bump, then Normal | Normal Map, then pore bump | masternormal, then every region |
| normalmapIntensity | – | – | – | – |
| bumpmapTexture | – | Bump height | – | – |
| bumpmapIntensity | – | – | – | – |
| displacementmapTexture | – | Material Displacement | – | – |
| specularmapTexture | – | Roughness = 1 − value | – | – |
| roughnessmapTexture | – | Roughness | – | – |
| metallicmapTexture | – | Metallic | – | – |
| transmissionmapTexture | – | Transmission Weight | – | – |
| opacitymapTexture | – | Transparent mix | – | – |
| aomapTexture | – | Multiplies the base colour | – | – |
| emissionColorMapTexture, emissionStrengthMapTexture | – | Emission | – | – |
| subsurfaceStrengthMapTexture | – | Subsurface Weight | – | – |
| subsurfaceColorMapTexture | – | Warning only | – | – |
| roughness, shininess | Roughness | – | – | – |
| metallic, ior | – | – | – | – |
| sssEnabled, sssRScale, sssGScale, sssBScale | – | – (only written out) | – | – |
| litsphereTexture, autoBlendSkin | – | – | – | – |

Sources (read): `nodewrappergameengine.py`, `abstractmaterialwrapper.py`, `makeskinmaterial.py:99-160`, `makeskin.json`,
`enhancedskinmaterial.py:50-80`, `materialservice.py:291-330`. MakeHuman's litsphere (matcap) shading and its ethnic litsphere blend
are not implemented in any MPFB material. `litsphereTexture` is only a key that the MakeSkin authoring tool can read and write (read:
`R/ui/create_assets/makeskin/makeskinpanel.py:79-80`). As the 2026-11-30 note found, the stock MakeHuman skins mostly have only a
diffuse picture, so in practice the diffuse picture is the only map that matters.

## Skin colour, ethnicity and age

MPFB has no melanin or haemoglobin model and no ethnic blend in its materials (read: a search for melanin, ethnic and the race names in
the material code; the only "Melanin" is on the hair shader). Skin colour comes from four places.
1. **Which skin picture is loaded.** The randomiser picks a skin file by matching labels in its name (read:
   `R/services/randomizationservice.py:640-700`). The race label is the race whose weight is above 0.5, or none for a mixed character.
   The age label is one of baby, child, young, middleage and old. The sex label also counts. When no skin matches, the filters are
   dropped one at a time, age first, then race, then sex.
2. **Enhanced's tint, brightness and contrast** (colorMixIn, colorMixInStrength, Brightness, Contrast), per region slot.
3. **Multilayered's master colours and overrides.** SkinColor with SkinOverride, and one colour and override per region.
4. **Makeup ink**, described below.

Age does not change the skin. `MpfbCharacterInfo` exposes age, sex, weight, muscle and height to the shader, but no node uses them (read:
see "Character info"). There are no wrinkles, no age spots tied to age, and no change of roughness or scattering with age.

## The lips and the eyelids in detail

This section gathers what the sections above say about the two features that matter most to David.

### The lips

| Property | GameEngine and MakeSkin | Enhanced | Enhanced + SSS | Multilayered |
|---|---|---|---|---|
| Region | None, the lips are body | Material copy on the `lips` vertex group, hard edge | Same | `mpfb_lips.jpg` mask, edge about 2 to 3 px |
| Colour | Skin picture | Skin picture, 5% toward (1, 0.2, 0.2) | Same | Skin picture, or LipsColor (0.8, 0.3834, 0.3199) by LipsOverride |
| Roughness | 0.7 (MakeSkin) or .mhmat | 0.35 (face 0.45) | Same | 0.4 (face 0.35) |
| Coat | 0 | 0.1 at roughness 0.3 | Same | 0 |
| Fine bump | None | Noise in UV, scale 1000, strength 0.15 | Same | Unevenness, about 0.7 mm features, strength 0.1 |
| Creases | None | None | None | Vertical noise grooves, strength 0.15 |
| Subsurface | 0 | 0 | About 0.018, red 5 mm | 0.2, red about 10 cm, anisotropy 0.8 |
| Skin-cell lines, blotches, veins, spots | None | None | None | None |

What the lips do not have anywhere in MPFB (read): a picture of their own, a roughness or gloss map, a wetness layer, a normal map, a
darkening of the creases, a lip-line or liner, or a separate colour for the inner (wet) and outer (dry) lip. The lips' "life" in MPFB
comes from the skin picture's paint, the stronger subsurface scattering, and the crease bump catching the light.

### The eyelids

- In GameEngine, MakeSkin and Enhanced, the eyelids are ordinary skin. Enhanced gives them the body values (roughness 0.45, pores 2500).
- In Multilayered, the eyelids belong to the face shader. The only eyelid-specific step is the eyelid mask mixing the colour toward
  EyelidColor. With a skin picture and EyelidOverride 0, EyelidColor is the picture itself, so the eyelids look exactly like the
  picture (inference from the master colour wiring). With no picture, the eyelids become the master's EyelidColor (0.3467, 0.1912,
  0.1356), a darker brown than the skin (0.71, 0.45, 0.32). Raising EyelidOverride pulls the painted lids toward that brown, which works
  as a built-in eyeshadow control.
- The eyelids get the face's roughness 0.35, its unevenness, its skin-cell lines and its SSS 0.1. There is no separate thin-skin
  scattering for the lids in Multilayered. Only Enhanced + SSS gets slightly more scattering there through `sss.png` (0.095 against
  0.077).
- For makeup, MPFB ships the eyelid focus UV maps described in the next section.

## Makeup and ink layers

David asked for the makeup in the same depth. MPFB's makeup is called "MakeUp" in the interface and works with "ink layers" (read:
`docs/ui/create_assets/makeup.md`, `docs/ui/presets/makeuppresets.md`, and the code below).

### What an ink layer is

An ink layer is one RGBA picture and one UV map. The picture holds the makeup colour, and its alpha says where and how much. The UV map
says how the picture is placed on the mesh. An ink layer is saved as a small JSON file with three keys, `name`, `focus` and
`image_name`, next to its PNG picture (read: `R/ui/create_assets/makeup/operators/writeink.py:75-95`,
`test/testdata/materials/test_ink_layer.json`). An empty `focus` means the mesh's normal UV map.

Only MakeSkin and Multilayered materials accept ink layers (read: `MaterialService.add_focus_nodes`, `R/services/materialservice.py:816-857`).
The "Create ink" tool itself only accepts MakeSkin (read: `R/ui/create_assets/makeup/operators/createink.py`). Loading a saved ink
layer from the library works on both (read: `R/ui/apply_assets/assetlibrary/operators/loadlibraryink.py`). Ink is not visible on a
proxy mesh, only on the base mesh.

### Focus UV maps

A focus UV map is a second UV map that spreads one small region over the whole 0..1 square, so that a picture of normal size gets a very
high resolution on that region. MPFB ships 13 of them in `R/data/uv_layers/` (read). Each file is gzipped JSON. Its keys are face numbers
of the base mesh, and each value maps a loop number to a (U, V) pair (read: `MeshService.add_uv_map_from_dict`,
`R/services/meshservice.py:220-262`). Every loop not in the file keeps its normal UV multiplied by 0.01, which squeezes the rest of the
body into the bottom-left corner of the picture (read: the same function). The makeup picture's corner must therefore stay transparent
(inference).

| Focus file | Faces | U range | V range |
|---|---|---|---|
| lips_solid | 394 | 0.007–0.985 | 0.016–0.994 |
| lips_horizontal_split | 380 | 0.016–0.988 | 0.060–0.906 |
| eyelids_solid | 672 | 0.010–0.991 | 0.078–0.968 |
| eyelids_horizontal_split | 672 | 0.031–0.991 | 0.014–0.980 |
| eyes_narrow_solid | 790 | 0.011–0.985 | 0.289–0.740 |
| eyes_narrow_bottom_split | 790 | 0.052–0.913 | 0.006–0.990 |
| eyes_narrow_cross_split | 790 | 0.009–0.992 | 0.101–0.957 |
| eyes_wide_solid | 1,020 | 0.007–0.993 | 0.242–0.790 |
| eyes_wide_cross_split | 1,020 | 0.015–0.985 | 0.071–0.933 |
| face_solid | 1,970 | 0.010–0.990 | 0.100–0.941 |
| neck_front_split | 392 | 0.018–0.986 | 0.295–0.671 |
| neck_back_split | 392 | 0.013–0.989 | 0.310–0.691 |
| scalp_solid | 520 | 0.035–0.983 | 0.014–0.990 |

"Solid" maps lay the region out as one piece. "Split" maps cut it, for example the lips into an upper and a lower piece, or the eye area
into quarters (inference from the names, not verified by drawing them). On a 4,096-pixel ink picture, `lips_solid` gives the lips about
4,000 pixels across, against about 62 pixels in the normal 2,048 skin picture, so about 65 times more detail (inference).

### Creating and painting a layer

"Create ink" adds a new layer with an empty picture of 1,024, 2,048, 4,096 (the default), 8,192 or 16,384 pixels square, filled with
white at alpha 0 (read: `createink.py`, `R/ui/create_assets/makeup/properties/resolution.json`). The user then paints it in Blender's
texture paint mode. MPFB has no procedural makeup, no lipstick or eyeliner shapes, and no makeup sliders. "Write ink layer" saves the
picture and its JSON to the user's `ink_layers` folder.

### How the layers stack on the skin

The mixing group is `MpfbAlphaMixer` (read: `nodewrappermpfbalphamixer.py`). Its inputs are BackgroundColor, UpperLayerColor and
UpperLayerAlpha, and LowerLayerColor and LowerLayerAlpha, all defaulting to 0.5 grey or 0 alpha. Its math, step by step:
1. X = mix(Background, Lower, LowerAlpha).
2. Y = mix(X, Upper, UpperAlpha).
3. ResultingColor = mix(X, Y, UpperAlpha). This equals X + UpperAlpha² × (Upper − X), so the upper layer's alpha is applied squared
   (inference from the algebra, probably unintended).
4. ResultingAlpha = clamp(LowerAlpha + UpperAlpha, 0, 1).

In a **MakeSkin** material (read: `materialservice.py:560-676`):
- The first layer cuts the link from diffuseIntensity to Base Color. A mixer "inkLayer1mix" takes diffuseIntensity as Background and
  layer 1's picture as Lower. Its result goes to Base Color.
- The second layer's picture goes to inkLayer1mix's Upper.
- From the third layer on, a new mixer is inserted. It takes the previous top picture as Lower, the new picture as Upper and
  diffuseIntensity as Background. Its result and alpha feed the previous mixer's Upper.
- Each picture has its own UV Map node, named `inkLayer<n>uv`, which selects the focus UV map.

The makeup replaces the base colour where its alpha is 1 and blends where it is partial. It is applied after the skin colour and before
lighting. It changes nothing but the base colour.

In a **Multilayered** material (read: `materialservice.py:678-814`):
- The mixers are built the same way, with the skin picture as Background, or the master SkinColor when there is none.
- The final mixer's colour goes to the master colour's InkLayerColor, and its alpha to InkLayerStrength.
- Inside the master colour, every region mixer overlays the ink at InkLayerStrength. The ink therefore lands under every procedural
  layer. Colour variation, veins and spots are drawn on top of the makeup, and the region's roughness, bump and SSS stay as they were.
- Because the ink colour already contains the background blended by alpha, and the overlay then uses the alpha again, a single layer
  shows as skin × (1 − a) + a × (background × (1 − a) + ink × a). Partial alpha therefore looks weaker than it would in a normal "over"
  blend (inference from the algebra).

Removing all makeup deletes every `inkLayer*` node and reconnects the skin colour (read: `materialservice.py:969-1000`).

### Makeup presets

A makeup preset is a file `makeup.<name>.json` in the user's config folder. It holds a JSON list of ink layer asset names. Loading it
removes all ink layers and loads the listed ones in order (read: `docs/ui/presets/makeuppresets.md`,
`R/ui/presets/makeuppresets/operators/loadpresets.py`). MPFB ships no makeup preset.

### Shipped makeup pictures and their licences

MPFB ships no painted ink layer, no makeup picture and no makeup preset (read: a search of the clone for ink and makeup files; the only
ink JSON is a test file that points at a test picture). The asset pack page lists no makeup, tattoo or overlay pack. Its only material
packs are Skins 01, 02 and 03, all CC0 (read, web: `https://static.makehumancommunity.org/assets/assetpacks.html`). The 13 focus UV
maps are the only makeup data MPFB ships. They are "JSON data with mesh information", which MPFB's licence counts as CC0 assets
(inference from `LICENSE.md`).

## Licences

`LICENSE.md` sets the split (read).
- **Code** is "files that contain program logic", which "includes python files, shell scripts and configuration files". It is GPLv3
  (`LICENSE.CODE.md`, read). MakeHuman itself uses AGPL for code. MPFB chose GPLv3 to match Blender.
- **Assets** are "any data contributing to the output from MPFB", listed as the base mesh and proxies, targets and modifiers, textures,
  clothes, rigs, poses and expressions, and "JSON data with mesh information". They are CC0 1.0 (`LICENSE.ASSETS.md`, read).
- **Output** such as exports, renders and "graphical data generated via scripting or plugins" carries no claim from the MakeHuman team.

What this means for kjk, file by file (inference, not legal advice).

| MPFB material | Class | What kjk may do |
|---|---|---|
| `mpfb_*.jpg` masks, `sss.png` | Textures, CC0 | Copy, resample and ship them. |
| `data/uv_layers/*.json.gz` focus maps | JSON mesh data, CC0 | Copy and convert them. |
| `data/mesh_metadata/basemesh_vertex_groups.json` | JSON mesh data, CC0 | Copy it. |
| `entities/socketobject/_extra_vertex_groups.py` (the lips, ears and nails vertex lists) | A Python file, so GPLv3 by the letter, although it is only data | Rebuild the lists ourselves, for example by thresholding the CC0 masks on our mesh. |
| Node groups in `entities/nodemodel/v2/**/*.py` | Python, GPLv3 | Re-implement the ideas in our own shader code. Do not copy or translate the code. |
| `data/node_trees/*.json` | Configuration files, GPLv3 by the letter | Same as the node groups. |
| `data/settings/enhanced_settings.default.json` | A configuration file, GPLv3 by the letter | Use its numbers as facts in our own code, as the earlier notes decided. Do not ship the file. |
| A skin baked or rendered by MPFB | Output, no claim | Free to use, since the skins themselves are CC0. |

The earlier notes treat the node trees as code. This note agrees, and adds that the default settings file and the extra vertex lists
are code by the same rule. Plain numbers such as "roughness 0.4" are facts and can be written into our own shader (inference; the
earlier notes made the same call).

## What an engine needs to reproduce each layer

This list is sorted by how much each layer changes the look of a head at game distance, largest first. The ranking is my judgement
(inference). For each layer it says what kjk needs.

1. **The painted skin colour.** This is most of the look in every MPFB type. The engine needs the MakeHuman skin picture (CC0)
   resampled into our layout, which the 2026-11-30 work already does for the face and lips. MPFB adds only a 5% red tint (Enhanced) or
   nothing (Multilayered) on top.
2. **Subsurface scattering.** It gives the soft, reddened edge between light and shadow. The engine needs a skin diffusion or
   wrap-lighting model with a red radius five times the green and ten times the blue (1, 0.2, 0.1), and a per-region weight. MPFB's
   Multilayered weights are body 0.1, face 0.1, ears 0.1 and lips 0.2. A per-texel thickness map like `sss.png` can modulate it, but its
   range is small (about 20% more on the lips, lids, nose and ears).
3. **Per-region roughness and specular.** The engine needs a roughness value or map with at least the face, the lips and the ears as
   separate values, blended by the masks. MPFB's numbers are face 0.35, lips 0.4 and ears 0.35 in Multilayered, or face 0.45 and lips
   0.35 with a 0.1 clear coat at roughness 0.3 in Enhanced. A specular level of 0.5 (IOR about 1.45) is the default in both.
4. **Fine surface relief in the normal only.** The engine needs a normal-map layer that tilts the light and never darkens the colour.
   MPFB's face has three parts. The first is noise bumps about 0.5 mm across at strength 0.08. The second is a Voronoi network of
   grooves along cells about 0.8 mm across at strength 0.1. The third is a flat base normal map if the skin has one. These scales need
   a texel density of several texels per millimetre, or a tiled detail normal map, to show.
5. **The lip creases.** The engine needs a lip normal layer of vertical grooves, about 1.4 mm wide and 1 cm tall, at strength 0.15, only
   inside the lips mask. This is the main lip-specific detail in MPFB. It is relief only, never colour.
6. **Soft region blending with the masks.** The engine needs the face, lips, ears and eyelids masks resampled to our layout, used as
   blend factors between per-region values. The face edge is wide (about 2 cm) and the lips edge hard (about 1 mm).
7. **Colour variation blotches.** The engine needs a 3D noise in rest-pose position, about 2.5 mm features on the face and 2.9 mm on the
   body, that moves the colour up to 25% toward max(colour − 0.5, 0). It should be computed on the rest-pose mesh, so that the pattern
   does not slide when sliders change the shape (inference: Blender's object coordinates move with shape keys, not verified).
8. **Veins.** The engine needs a thin-line mask from distorted waves, at about 9 cm and 17 cm wavelengths, pulling the colour 8% toward
   blue (0.14, 0.13, 0.50). On a face at game distance this is barely visible.
9. **Spots.** The engine needs sparse noise peaks (above 0.848, full at 0.916), about 4.5 mm on the face, pulling the colour up to 60%
   toward a spot colour. With a skin picture loaded, MPFB's spots are invisible, so they matter only for flat-colour skins.
10. **Eyelid tint.** The engine needs the eyelid mask and an eyelid colour with an override slider. It has no effect on painted skins
    unless the override is raised, so it is really a makeup control.
11. **Makeup ink layers.** The engine needs per-region RGBA makeup pictures on high-density focus UV maps, blended over the base colour
    before lighting, under the procedural colour layers. MPFB's makeup is colour only. If kjk wants glossy lipstick or shimmer, it must
    add roughness and normal channels that MPFB does not have. MPFB ships the CC0 focus maps but no makeup pictures, so any makeup
    content has to be painted or generated by us.
12. **Everything MPFB does not do.** Age, sex and ethnicity never change MPFB's skin shading. Skin tone comes only from the chosen
    picture and tint sliders. If kjk wants age wrinkles, melanin-based tone or blood-flow redness, those must come from our own work,
    not from MPFB.

## What I could not verify

- Blender's runtime behaviour in a few places: that radius × scale gives the scattering distance, that a later link replaces an
  earlier link on the same input, that the masks are decoded as sRGB before use, and that object coordinates follow shape keys. I did
  not run Blender.
- Which eyelids the two blobs of `mpfb_eyelids.jpg` cover, and whether both eyes share them in MakeHuman's UV layout.
- The exact shape of the "split" focus UV maps. I only measured their ranges.
- The exact feature sizes of Blender's noise, which I estimated as 1 ÷ scale.
