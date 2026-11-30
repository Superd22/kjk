# Lips: MakeHuman's painted lips, MakeHuman's shading, and the mouth's height (2026-11-30)

David asked for two things about the lips. First, our lips sit too high on some heads, most of all on Female C2. Second, and more
important to him, the lip paint looked ugly, and he asked whether MakeHuman's textures or shader could be reused. This note gives what
was built, what MakeHuman and MPFB actually offer, and what is left to do. David also said that the work must start being judged in
the engine rather than in three.js, or it will drift. That is the first item under "What is next".

## What was built

### MakeHuman's painted lips as the lip colour (branch lips-mh, commit 7c1a3866)

Our head mesh is MakeHuman's own head, so MakeHuman's skin pictures already line up with our lips. Until now the skin bake
(`mh_skin_bake`) left the lips out of the skin detail, and our lip shader painted the lips from scratch.

- The bake now also writes `<skin>_lips.png` for every baked skin. Over MPFB's lips mask, each texel holds the lips' linear colour as a
  log2 ratio to the skin round the lips (the same local mean the skin detail uses, which leaves the lips out). The colour therefore
  follows every skin tone slider. The light MakeHuman painted into the lips is kept, because it is part of how the lips look. The
  picture fades to neutral 1 mm past the mask, and it stays neutral further than 40 mm from MakeHuman's mouth landmark.
- MPFB's masks are JPEG pictures. Their faint noise spread the lip colour over the whole head until the masks were thresholded at 10%.
  MPFB's inside-of-the-mouth mask is left out, because it covers hidden mouth pieces far from the lips in our layout.
- The GPU painter has a second skin texture binding (31) for the lips picture, and `set_lips_texture` in the browser module. Until a
  picture is given, the binding holds one texel with alpha 0, and the lip paint is exactly as before.
- The lip paint has a new slider, "Texture lips" (0 to 1, default 1). It blends from our computed lip colour to the texture's lips.
  As it rises, our painted fine lines, liner, light rim and mottling fade out, and the creases keep 40% of their depth. The texture is too
  coarse to carry creases, and without any the lips looked like plastic. The mouth line, the shadows, the gloss and the lipstick act at
  any value.
- The pores and the other skin layers now stop at the texture's lip edge, and not at our painted border, which can lie 2 mm further out.
  Before this, a pale band with no pores showed under the lower lip.
- The even skin ("Texture" 8) has no painted lips, so the page gives it the young light skin's lips.
- The page script (`paint_live.js`) loads `/paint/skins/<skin>_lips.png` for the same skin as "Texture detail" picks.

Pictures from 2026-11-30, today's lips against the new ones on Female A5, Male A2 and Female C2:
`/private/tmp/claude-501/-Users-david-perso-kjk/964a84c6-5d47-432a-b181-520b7b65cd64/scratchpad/close_compare2.png`. The 14 player heads
next to KOTOR: `/private/tmp/claude-501/-Users-david-perso-kjk/964a84c6-5d47-432a-b181-520b7b65cd64/scratchpad/p14/sheet.png`.

### Reading 145, the mouth's height (branch head-readings, commit cc747da0)

`r145_mouth_height <build dir>` compares the height of our line between the lips with KOTOR's, in the middle of the mouth, in the head's
frame. KOTOR's line comes from the scorecard's file of KOTOR's lips (`makehuman_test/mouth/values/lips_kotor.json`). Ours comes from the
lip paint's opening curves on the build. A head is flagged when the two differ by more than 2 mm.

On viewer 2's set x9s (the solved heads in `mhonly/sets/x9s`):
- Female C2's line sits 9.9 mm too high, the worst of the 57 heads. Her nose base is at KOTOR's height, so her upper lip is too short.
- 25 heads are off by more than 2 mm, and 20 of them are too high. The median is 1.1 mm too high.
- Other large ones: old_w_m 8.0 mm too high, Canderous and Mastkavarh each 8.7 mm too low, Kreia's upper lip fine (0.4 mm).
- The solve barely moved Female C2's mouth. All her mouth sliders are near zero ("Position (down / up)" is -0.025). The sliders can reach
  further, so the fault is that the solve does not pull the mouth's height toward KOTOR's.

The landmark finder of the skull readings (`geom::landmarks`) was tried first and picks the wrong points on many of these heads. Do not
use it for the mouth's height.

## What MakeHuman and MPFB offer for skin and lips

Read from the MPFB2 repository (master, commit d9648f3, 2026-11-26), the MakeHuman 1.x repository, and the skins01 and skins02 packs. `R`
stands for `https://github.com/makehumancommunity/mpfb2/blob/master/src/mpfb`.

### MakeHuman 1.x

- Each skin is one colour picture of the whole body, 2,048 pixels square. The face mask covers about 470 × 520 pixels and the lips mask
  about 64 × 88 pixels, about 2 pixels per millimetre.
- Its viewer uses a litsphere (a matcap): the view-space normal looks up a picture of a lit ball, and the result is the shading times
  the diffuse times (2 − the shading's mean) (`makehuman/data/shaders/glsl/litsphere_fragment_shader.txt`). "autoBlendSkin" blends three
  litspheres by ethnicity.
- The skin files' `sssEnabled` and `sssRScale` 5, `sssGScale` 2.5, `sssBScale` 1 are not used by the viewer. Only the offline OpenGL
  render uses them: it bakes a light map, blurs it by those scales and multiplies it into the colour
  (`makehuman/plugins/4_rendering_opengl/mh2opengl.py:60-80`).
- No skin has its own lip picture. No skin is larger than 2,048. Only mindfront_aksel_skin and mindfront_skin_male_african_middleage
  (skins02) have a normal map, both with a specular map, and flower-angel_red_head_skin (skins01) has a specular map. No skin has a
  roughness, subsurface or bump map.

### MPFB2's skin materials

The list is in `R/ui/apply_assets/assetlibrary/properties/skin_type.json`.

- **GameEngine** (`R/entities/nodemodel/v2/materials/nodewrappergameengine.py`): diffuse, alpha and normal into a Principled BSDF.
- **MakeSkin**, the default (`R/data/node_trees/makeskin.json`): a Principled BSDF fed by every texture an .mhmat file can name. Nothing
  procedural, every region alike.
- **Enhanced and Enhanced + SSS** (`R/data/node_trees/enhanced_skin.json`): a red tint (1, 0.2, 0.2) mixed in at 0.05, brightness and
  contrast, a coat of 0.1 at roughness 0.3, and pores. Subsurface scattering uses `R/data/textures/sss.png` at 0.2, radius
  (1, 0.2, 0.1) × 0.1. Regions are copies of the material assigned by vertex groups, with values in
  `R/data/settings/enhanced_settings.default.json`. The lips' copy has roughness 0.35 (body 0.45), pore scale 1000 (body 2500), pore
  strength 0.15 (body 0.20).
- **Multilayered** (`R/entities/nodemodel/v2/materials/nodewrapperskin.py`): the only type driven by the mpfb_*.jpg masks. One shader
  per region (body, face, ears, lips and others), blended by Mix Shader nodes whose factors are the masks
  (`nodewrappermpfbbodysectionsrouter.py`). The colour comes from the diffuse picture. Each region has an override colour, off by
  default.

The lips in the Multilayered type (`R/entities/nodemodel/v2/composites/nodewrappermpfblips.py`):
- Colour: the diffuse picture. The override colour (0.8, 0.383, 0.320) is off by default.
- Roughness 0.4. The face uses 0.35, so the lips are not glossier than the face.
- Subsurface scattering: random walk (skin), weight 0.2 (face 0.1), radius (1, 0.2, 0.1) × 1.0, IOR 1.4, anisotropy 0.8.
- Creases: a Noise texture on object coordinates, stretched 7 times across the mouth (X), scale 10 divided by the character's scale
  factor, detail 4, distortion 2. A ramp maps it to bump height (1 at 0, 1 at 0.45, 0.4 at 0.7, 0 at 1), at bump strength 0.15. The
  creases only tilt the light. They never darken the colour.
- Unevenness: a Noise texture at scale 150 divided by the scale factor, detail 3, distortion 1.5, bump strength 0.1.
- No spots, veins, colour variation or skin cells on the lips.

The face in the Multilayered type (`nodewrappermpfbface.py`), every scale divided by the scale factor
(`nodewrappermpfbcharacterinfo.py`): roughness 0.35, subsurface 0.1, unevenness scale 200 at 0.08, skin-cell lines from a Voronoi
distance to edge at scale 120 (edges below 0.05 to 0.1, inverted bump at 0.1, `nodewrappermpfbskinnormaldermal.py`), spots scale 22 at
0.6 (ramp 0.848 to 0.916), veins 0.08, colour variation scale 40 at 0.25. The eyelid mask mixes the face toward (0.266, 0.080, 0.027).
The body: unevenness 150 at 0.1, cell lines 70 at 0.15, colour variation 35 at 0.25. The ears: unevenness 250, cell lines 150.

Nothing in MPFB2 gives the lips their own picture, a roughness map, a wetness layer or a normal map. All its lip detail is procedural.

### Licences

MPFB2's code is GPLv3, and its assets (textures, masks, meshes, targets) are CC0 (`LICENSE.md`). The node trees are JSON, some of it
inside Python files, and the licence does not say which side they fall on, so treat them as code. Writing the same ideas and numbers in
our own shaders is fine. Copying the code is not. MakeHuman 1.x's shaders are AGPL3, and its .mhmat files and textures are CC0.

## Why our lips still look worse than MPFB's

- Viewer 2 draws the head with three.js's `MeshStandardMaterial` at roughness 0.85, with no subsurface scattering. Light falls off like
  clay, with no soft, reddened edge where light turns to shadow. That edge is most of what makes lips look alive.
- Our creases are painted into the colour as dark lines. MPFB's only tilt the light, so they show where the light catches them and
  vanish elsewhere. This is the main reason our old creases looked harsh.

## What is next

1. **See the heads in the engine.** David said on 2026-11-30 that the work must start being judged in kjk rather than three.js, or it
   will drift. Roadmap item A3 ("Our head in kjk") is not started. Shading work in particular (items 3 and 4 below) belongs in the
   engine's head material, not in viewer 2.
2. **The mouth's height.** Make the solve pull the line between the lips toward KOTOR's height, re-solve, and check reading 145 on the
   57 heads and the side views of Female C2.
3. **Subsurface scattering on the skin.** A cheap real-time version: soften and redden the edge between light and shadow, with red
   travelling furthest (MPFB's radius 1, 0.2, 0.1), and the lips at twice the face's strength (0.2 against 0.1).
4. **Creases in the light only.** Move the lip creases into the normal map ("Light from maps" already carries the lips' relief) and out
   of the colour, using MPFB's stretched-noise idea as a guide.
5. **Lip roughness.** A separate lip value through the gloss mask. MPFB uses 0.4 on the lips and 0.35 on the face.
