# The skin, lip, makeup and eye look in kjk's renderer, a plan (2026-11-30)

This note plans how a from-scratch head paint should be split between the painted colour, painted maps and terms in kjk's head shader.
Since 2026-11-30 heads are judged in kjk, not in the three.js viewer, so the plan is written for kjk's own renderer.
It builds on three reference notes from 2026-11-30 and two earlier ones, and on a reading of kjk's code.

## Summary

kjk draws our head with the same fixed-function material as every KOTOR model.
That material lights the head with a flat ambient term, a Lambert term per lamp, and nothing else.
It has no normal map, no highlight from lamps, no gloss mask and no subsurface scattering.
The head paint already writes a normal and gloss texture beside the colour ("Light from maps"), and kjk's live painter paints with it switched on.
But kjk never reads that texture, so in kjk the head loses most of its painted sheen and relief and gets nothing back.

The plan keeps every colour in the paint: the tone, the colour zones, the blotches, the lip colour, the eyelid colour, the makeup, the iris and the sclera.
It moves the fine relief (pores, skin-cell lines, lip creases, wrinkles) into the painted normal map, and the shine into the painted gloss mask.
It adds four cheap terms to a head shader: a highlight from every lamp with a Fresnel rise, a per-channel "wrap" that softens and reddens the edge between lit and shadowed skin, a repeated pore tile, and a cornea highlight on the eyes.
Each of these costs well under a tenth of a millisecond on the minimum card in a full-screen close-up (estimate).
A real screen-space subsurface pass, a clear coat on the skin and a refracting cornea are not worth it for KOTOR's look.

From MakeHuman and MPFB we bake only CC0 pictures: the skin detail and lip pictures (already baked), MPFB's region masks, the African skin's normal and specular maps as references, the Toigo makeup zones, the smokey eyes overlay and the nine irises.
We re-implement MPFB's ideas and numbers, never its node trees.

The build order starts with the paint that changes the look most (tone and zones, the scattering edge, the lips), then the shine, then the relief, then the eyes and the makeup.
Every step is judged on fixed kjk views, in Classic and in Enhanced lighting, next to a KOTOR head.

## How to read the source marks

- A code path such as `crates/game/src/odyssey.wgsl:2261` is in the worktree `/Users/david/perso/kjk/.claude/worktrees/character-designer-engine`, branch `character-designer-engine`, commit `5fcffa69`. I read these files. I did not build or run anything.
- A note name such as "(mpfb-skin)" points to a note in `/Users/david/perso/kjk/.claude/worktrees/head-paint/docs/research/`. The short names are these.
  - (mpfb-skin) is `2026-11-30-mpfb-skin-materials.md`.
  - (mh-skin) is `2026-11-30-makehuman-skin-materials.md`.
  - (mh-eyes) is `2026-11-30-makehuman-mpfb-eyes.md`.
  - (procedural) is `2026-11-28-procedural-skin-that-reads-as-skin.md`.
  - (lips) is `2026-11-30-lips-makehuman-texture-and-shading.md`.
  - (detail-maps) is `docs/research/2026-11-20-head-detail-maps.md` in the engine worktree. Its line numbers in `odyssey.wgsl` are older than the code I read, so this note gives the current ones.
  - (census) is `docs/research/2026-11-20-kotor-bump-map-census.md` in the engine worktree.
- "Estimate" marks a number I worked out and did not measure. "Proposal" marks a choice I recommend.

## 1. What kjk's renderer can do today for a head

### How our head reaches the screen

- `our_head::put_on` replaces the meshes of the KOTOR head the body wears with our skin and eyeball meshes (`crates/game/src/our_head.rs:112-173`).
- Each of our meshes copies the first KOTOR head mesh as its template, so it takes that mesh's material settings (`our_head.rs:128-133` and `..template.clone()` at `our_head.rs:167`).
- Each mesh gets one picture, the skin or the eyeballs (`our_head.rs:142-146`). It gets no lightmap and no second picture (`our_head.rs:159-163`).
- The vertices carry a position, a normal, one set of texture coordinates and the bone weights. They carry no tangent (`our_head.rs:155-168`). I found no use of `ATTRIBUTE_TANGENT` or `generate_tangents` anywhere in `crates/game/src`.
- While the designer's sliders move, a paint thread repaints the head (`our_head.rs:324-348`). `repainted` swaps the new skin and eye pictures into the material's base texture and nothing else (`our_head.rs:482-512`).

### The material

- Our meshes are drawn by `OdysseyMaterial`, the material of every KOTOR model (`our_head.rs:224`, `crates/game/src/material.rs:955-1016`).
- It binds a parameter block, the colour texture, a lightmap, a cube environment map, a sphere environment map, the light list, the shadow lists, the light probes and a few effect buffers (`material.rs:1056-1093`). There is no binding for a normal map, a gloss map, a detail tile or any second colour texture.
- The shader works on stored, gamma-encoded values, as KOTOR's fixed-function hardware did (`crates/game/src/odyssey.wgsl:1-8`).

### The light a head takes

The fragment shader lights a moving mesh in this order (`odyssey.wgsl:2002-2437`).
1. The ambient. Under Classic lighting it is the area's flat ambient times the material's ambient colour (`odyssey.wgsl:2184`). It does not use the normal.
2. Under Enhanced lighting, a model of an area takes the light probes' light instead (`odyssey.wgsl:2171-2183`). A probe holds six coloured sides, and the shader blends them by the squared normal (`odyssey.wgsl:686-718`). This is the only ambient that uses the normal.
3. Each ordinary lamp adds a plain Lambert term, `max(0, N·L)` times its falloff, its colour and the material's diffuse colour (`odyssey.wgsl:2222-2276`, the facing at `:2261` and the sum at `:2274`). A character's shadow can block it.
4. A fight's light (a bolt, a blade) adds a wrapped term. A surface turned away from it keeps 30% (`COMBAT_WRAP`, `odyssey.wgsl:288` and `:1627-1640`).
5. The sum of ambient and diffuse stops at 1 (`odyssey.wgsl:2284`) and multiplies the colour texture (`odyssey.wgsl:2437`).
6. Screen-space ambient occlusion darkens only the ambient and probe light (`odyssey.wgsl:1369-1390`). It runs only under Enhanced lighting with TAA, DLSS or kjk's upscaler (`docs/RUN.md:34`, `crates/game/src/ambient_occlusion.rs:269`).

### Where the head is judged

- In the character designer, our head stands on KOTOR's own head stage (`cghead_light`) and is lit by that stage's lamps (`crates/game/src/gui_scene.rs:846-916`).
- That stage has no ambient light at all (`Stage::lit` sets the ambient to 0, `gui_scene.rs:217-224`). So in the designer every bit of light on the face comes from lamps, and a normal map would show everywhere.
- The designer's view has its own light list, made with `LightList::of` (`gui_scene.rs:1723-1726`). Its `enhanced` value stays 0, because only the area's list is told the Lighting option (`crates/game/src/rolloff.rs:160-171`). So the designer always draws in Classic lighting, whatever the option says. Any head term that is tied to Enhanced lighting would never show in the designer.
- In an area, the head takes the area's lamps and, under Enhanced lighting, the probes and the ambient occlusion.

### Which shine exists

- The environment map. It is added as `colour + shine × (1 − texel alpha)` (`odyssey.wgsl:2467`), so the colour's alpha is a shine mask. It runs only on a material with an environment map. No human head of KOTOR 1 or 2 names one (census, section 4), so our head, which copies a human head's material, has none.
- The fight lights' highlight. It is a Blinn-Phong term with an exponent of 60 and a gain of 6 (`odyssey.wgsl:302-303`, `:1936-1966`). It runs only under Enhanced lighting and only on a material with an environment map (`odyssey.wgsl:2490-2495`).
- Ordinary lamps give no highlight in any mode. So our head has no highlight from any light, in the designer or in an area.

### The maps the paint already writes, and kjk drops

- The GPU painter writes a second texture while its "Light from maps" layer is on. Its red and green bytes are a tangent-space normal, its blue byte is a gloss mask, and its alpha byte is the mask of a repeated detail tile (`crates/character_customisation/head/head_paint_gpu/shaders/maps.wgsl:1-4`, `head_paint/src/maps.rs:1-6`).
- The normal comes from a height that the wrinkle, lip, eye and pore layers leave behind, turned into a slope by the finish pass (`head_paint_gpu/shaders/finish.wgsl:51-62`).
- A shared detail tile of 8 mm and 512 texels holds furrows and pores as a normal map (`head_paint_gpu/src/tile.rs:9-21`).
- While the maps are on, each layer paints less of its own light into the colour. By default the colour keeps 30% of the painted sheen, 25% of the lips' painted shine, 30% of the light band beside a crease, 80% of a crease's dark line, 15% of a pore's light rim and 35% of the light grains (`head_paint/src/maps.rs:33-51`).
- kjk's live painter paints with every layer on, the maps included (`crates/character_customisation/head/head_live/src/paint.rs:85`, `layers_from(&vec![true; GROUPS.len()])`, and the "maps" group at `head_paint/src/controls.rs:46`).
- But it returns only the colour and the eyeballs (`head_live/src/paint.rs:22-29`, `:86-90`), and `read_maps` is never called. So in kjk the head today has most of its painted shine and relief removed, and no map gives it back. This is the first thing to fix (step 0 below).

### What is missing for a head

| Feature | State in kjk | Where |
|---|---|---|
| Colour texture | Yes, 2,048 texels, about 9 texels per mm on the face | `our_head.rs:495-497`, `head_paint_gpu/src/layers/maps.rs:7-10` |
| Normal map | No binding, no tangents | `material.rs:1056-1093`, `our_head.rs:155-168` |
| A tangent frame from screen derivatives | Yes, but only in the water shader | `odyssey.wgsl:1978-1999` |
| Highlight from lamps | No | `odyssey.wgsl:2222-2276` |
| Gloss or roughness per region | No | |
| Fresnel | No | |
| Subsurface scattering | No. The fight lights' 30% wrap is the only softening | `odyssey.wgsl:288` |
| Clear coat | No | |
| Environment reflection | Yes, masked by the colour's alpha, but no human head uses it | `odyssey.wgsl:2438-2468` |
| Ambient that follows the normal | Only the probes, only under Enhanced | `odyssey.wgsl:686-718` |
| Ambient occlusion | Screen space, Enhanced with a temporal pass only | `ambient_occlusion.rs:269` |
| Linear lighting | No. The light sum is on stored values and stops at 1 | `odyssey.wgsl:2284` |

## 2. The split

### The rules behind the split

These are the rules I used for every layer.
- **Colour belongs in the paint.** Skin, lips and makeup are colour. MPFB's procedural layers that change colour are colour only, and its relief layers are bump only (mpfb-skin, Summary).
- **Relief belongs in the normal map, not in the colour.** MPFB's lip creases only tilt the light and never darken the colour (mpfb-skin, "Lips"). Our old creases were painted into the colour as dark lines, and that is "the main reason our old creases looked harsh" (lips, "Why our lips still look worse").
- **Shine belongs in a gloss mask plus a shader highlight.** Paint cannot make a highlight that moves with the light (procedural, "What paint alone can and cannot do"). A flat painted gloss gives a wet or plastic look.
- **Softness belongs in the shader.** Paint cannot make light scatter (procedural, Summary). The soft, reddened edge between light and shadow is "most of what makes lips look alive" (lips, "Why our lips still look worse").
- **Classic lighting keeps KOTOR's look.** KOTOR's human heads have a colour texture only (census, section 4). So under Classic lighting the head must look right from its colour alone. Proposal: the painter paints the head twice when the mode changes. Under Classic it paints with the maps off, so every layer keeps all of its painted light. Under Enhanced it paints with the maps on. A repaint already runs on its own thread (`our_head.rs:324-348`), so this costs nothing per frame.
- **Detail finer than about 0.5 mm goes to the repeated tile.** The head texture has about 9 texels per mm (`head_paint_gpu/src/layers/maps.rs:7-10`, 0.11 mm per texel). A feature of 0.25 mm, such as MPFB's Enhanced pores, is about 2 texels, which is too small to hold a shape.

### The skin

| Layer | Where | Reason | Numbers |
|---|---|---|---|
| Skin tone | Colour | It is colour at every distance, and it is most of the look in every MPFB skin type. | MPFB adds only a 5% tint toward (1, 0.2, 0.2) in Enhanced (mpfb-skin, "Enhanced"). MakeHuman's ethnic colours are checks, not sources: Asian (0.721, 0.568, 0.431), African (0.207, 0.113, 0.066), Caucasian (0.843, 0.639, 0.517) (mh-skin, "What our paint can use"). |
| Photo detail from MakeHuman skins | Colour | It is the only real skin variation we have. It already reaches our layout as a log ratio to the local mean. | Pictures are 2,048 pixels, about 2 texels per mm on the face (mh-skin, "The UV layout of the face"). |
| Colour zones (red cheeks and nose, yellow forehead, blue-purple eye sockets, blue-grey jaw) | Colour | They read at every distance, so they come first (procedural, "A note on KOTOR's low-resolution look"). | The order of red, then yellow, then blue and purple (procedural, "Recipe for kjk", layer 2). |
| Blotches (colour variation) | Colour | They change colour only. | MPFB moves the face 7% to 18% toward max(colour − 0.5, 0), a deep red, by patches about 2.5 mm across, strength 0.25 (mpfb-skin, "Colour variation"). It should be computed on the rest-pose head so the pattern does not slide when sliders move (mpfb-skin, "What an engine needs", item 7). |
| Spots | Colour | Colour only. | Noise peaks above 0.848, full at 0.916, about 4.5 mm, up to 60% toward the spot colour (mpfb-skin, "Spots"). With a skin picture loaded MPFB's spots are invisible, so they are low priority. |
| Veins | Colour | Colour only. Barely visible at game distance. | Thin lines pull the colour 8% toward blue (0.14, 0.13, 0.50) (mpfb-skin, "Veins"). Keep the default very low (procedural, layer 4). |
| Freckles, moles, blemishes | Colour, and a raised mole in the normal map | Colour reads at every distance. Only a raised mole needs relief. | Freckles under 3 mm, blobs of 0.5 to 1.5 mm radius (procedural, "Freckles"). |
| Unevenness (fine bumps) | Normal map | Relief only in MPFB. | Bumps about 0.5 mm across at strength 0.08 on the face (mpfb-skin, "Unevenness"). At 0.11 mm per texel that is about 4.5 texels, so the head's normal map can hold it. |
| Skin-cell lines (dermal) | Normal map | Relief only in MPFB. | A Voronoi network of cells about 0.8 mm across, grooves at strength 0.1 (mpfb-skin, "Dermal"). About 7 texels per cell, so the head map can hold it. |
| Pores | The repeated detail tile, plus a small dark core in the colour | A pore is 0.25 mm or less, below the head map's reach. Its dark core is a cavity, which flat light cannot make. | MPFB's Enhanced pores are 0.25 mm at strength 0.2 (mpfb-skin, "Enhanced"). Our tile is 8 mm at 0.016 mm per texel with pores 0.05 mm deep (`tile.rs:9-21`). Keep the dark core in the colour, as MetaHuman's lowest level does (detail-maps, "A cavity or occlusion map"). |
| Wrinkles and folds | Normal map for the relief, and a share of the dark line in the colour | A wrinkle's darkness is partly a cavity, partly relief. | Today the colour keeps 80% of a crease's dark line and 30% of its light band under the maps (`head_paint/src/maps.rs:44-45`). |
| Cavity (darkness in dents) | Colour only, kept weak | kjk's flat ambient has no direction to answer to. | No separate cavity map (detail-maps, Recommendation item 4). |
| The edge between lit and shadowed skin | Shader term | Paint cannot make it move with the light. | MakeHuman's lit sphere darkens the rim to 0.70, 0.54 and 0.50 of the colour in red, green and blue, against 0.86, 0.81 and 0.80 at the centre (mh-skin, "The litsphere shader"). MakeHuman's offline render spreads red about 3.4 mm, green 1.7 mm, blue not at all (mh-skin, "Subsurface scattering in the offline render"). MPFB's radius is (1, 0.2, 0.1) (mpfb-skin, "SSS control"). |
| Scattering strength by region (thin skin) | A small painted scatter mask, read by the shader | It is low frequency, so a coarse mask is enough. | MPFB's `sss.png` is about 20% higher on the lips, lids, nose and ears than on the cheeks. Its linear means are face 0.077, lips 0.092, eyelids 0.095, ears 0.086 (mpfb-skin, "The SSS texture"). MPFB's Multilayered weights are face 0.1 and lips 0.2 (mpfb-skin, "Lips"). MetaHuman's scatter map is only 512 pixels (procedural, "What each map contributes"). |
| Skin gloss, and the shinier T-zone | Gloss mask in the maps, read by the shader highlight | It must move with the light. | MPFB uses roughness 0.35 (Multilayered) or 0.45 (Enhanced) on the face (mpfb-skin, "Multilayered" and "Enhanced"). Weyrich's 149 faces are shiniest on the nose, brows, eyelids, lips and forehead, with roughness m from 0.23 to 0.32 (procedural, "What the renderer must do"). Today's defaults are skin 0.2 and T-zone +0.5 (`head_paint/src/maps.rs:35-36`). |
| Skin clear coat | Nothing | MPFB's Enhanced coat is only 0.1 at roughness 0.3, and Multilayered has none (mpfb-skin, "Enhanced" and "Multilayered"). One lobe is enough. | |
| Ears | Colour, plus a higher scatter value | Thin skin glows red against a light. | MPFB's ears use roughness 0.35 and scatter 0.1 with a larger radius multiplier of 0.8 (mpfb-skin, "Ears"). |

### The lips

| Layer | Where | Reason | Numbers |
|---|---|---|---|
| Lip colour | Colour | It is colour. The MakeHuman lip picture already gives it as a log ratio to the skin round the lips, so it follows every tone slider (lips, "What was built"). | The lip mask is about 62 by 84 MakeHuman pixels, U 0.894 to 0.924 and V 0.463 to 0.503 (mpfb-skin, "The region masks"). MPFB's lipstick colour is (0.8, 0.3834, 0.3199) by override (mpfb-skin, "Master colour"). |
| Lip edge with the skin | Colour, and the lip roll in the normal map | The colour change is paint. The roll of the lip catches light. | MPFB's lips mask edge is 2 to 3 MakeHuman pixels, about 1 to 1.5 mm (mpfb-skin, "The region masks"). |
| Mouth line (the dark line between the lips) | Colour and normal map | It is a deep cavity that stays dark in flat light, and it is also a fold. | The African specular map has a dark band along the line between the lips (mh-skin, "Normal, specular and bump maps"). |
| Lip creases | Normal map, with a small dark share in the colour for Classic only | MPFB's creases only tilt the light (mpfb-skin, "Lips"). Painted dark creases looked harsh (lips). | MPFB's creases are vertical grooves about 1.4 mm wide and 1 cm tall, at strength 0.15, inside the lip mask only (mpfb-skin, "What an engine needs", item 5). The African normal map tilts the lips 9.2° on average against 4.5° on the face, about twice as much (mh-skin, "Normal, specular and bump maps"). Proposal: under Enhanced, start the lips' dark crease share near 0.2 and judge it, not today's shared 0.8. |
| Lip grain | Normal map | Relief. | MPFB's lips use unevenness about 0.7 mm at strength 0.1 and no skin-cell lines (mpfb-skin, "Lips"). |
| Lip gloss | Gloss mask, read by the shader highlight | It must move with the light. | MPFB's lips use roughness 0.35 in Enhanced and 0.4 in Multilayered (mpfb-skin, "The lips"). The African specular map is brightest at the lips' outer edge (mh-skin, "What the maps hold"). Mod heads put at most 36% shine on the lips (detail-maps, section 2). Today's default lip gloss is 0.5 (`head_paint/src/maps.rs:37`). |
| Lip softness | Shader scatter term, at twice the face's strength | It is what makes lips look alive (lips). | MPFB's lip scatter weight is 0.2 against 0.1 on the face (mpfb-skin, "Lips"). |
| Wet inner lip | Gloss mask, and an optional sharp second lobe | MPFB has no wetness layer (mpfb-skin, "The lips"), so this is our own. | Proposal only. |

### The eye area and the makeup

| Layer | Where | Reason | Numbers |
|---|---|---|---|
| Eyelid colour | Colour | It is colour, and it works as a built-in eyeshadow control in MPFB. | MPFB's eyelid colour is a brown (0.3467, 0.1912, 0.1356) pulled in by an override slider (mpfb-skin, "The eyelids"). The eyelid mask has 3,839 MakeHuman texels for both eyes (mh-skin, "The UV layout of the face"). |
| Eye-socket blue and purple | Colour | Thin skin over veins is a colour zone (procedural, layer 2). | |
| Eyelid relief (the crease above the lid, bags) | Normal map | It catches the light. | The African normal map tilts the lids 8.7° on average (mh-skin). Today's eye relief default is 2.0 times the base depth (`head_paint/src/maps.rs:42`). |
| Wet lid rims and the pink corner | Gloss mask | They are wet. | Today's default is 0.8 (`head_paint/src/maps.rs:38`). The African specular map is dark at the eye openings (mh-skin), so the open eye is not shiny skin. |
| Lipstick colour | Colour | MPFB's makeup is colour only (mpfb-skin, "Makeup and ink layers"). | Toigo's lipsticks cover 95% to 100% of the lip mask, for example 205, 131, 120 → 217, 82, 84 (mh-skin, "Makeup"). |
| Glossy lipstick, lip gloss product | Gloss mask | MPFB has no gloss for makeup, so kjk must add it (mpfb-skin, item 11). | Proposal. A lipstick amount raises the lips' gloss. |
| Eyeshadow | Colour | Colour only. | Toigo's shadow covers 55% to 99% of the eyelid mask and spreads a little past it (mh-skin, "Makeup"). |
| Eyeliner | Colour, drawn by our own eye paint | At 2 MakeHuman pixels per mm a liner is 2 to 4 pixels wide and will be soft on our head (mh-skin, "Makeup"). Our texture has 9 texels per mm, so we should draw the liner ourselves and take only its place and colour from the pairs. | |
| Blush | Colour | Colour only. | Two soft ovals on the cheekbones, about 7,000 MakeHuman texels and 1,800 mm² each (mh-skin, "Makeup"). |
| Smokey eyes | Colour | A ready CC0 overlay. | Black paint (5, 3, 3) with a soft alpha, 11,352 texels above 0 and 4,966 above half (mh-skin, "A transparent overlay"). |
| Shimmer | Not planned | It needs a sparkle term that KOTOR never had. | |
| Makeup stacking order | Paint order | Foundation lowers pore contrast, then blush, then eyeshadow and liner, then lipstick with a little gloss (procedural, "Makeup"). MPFB applies its ink under its procedural layers and squares the upper layer's alpha by mistake (mpfb-skin, "How the layers stack on the skin"). We should not copy either quirk. | |
| Eyebrows and facial hair | Colour, with less gloss under them | Painted hair. | The gloss under the brows is kept at 20% (`head_paint_gpu/src/layers/maps.rs:11-12`). |

### The eyeball

| Layer | Where | Reason | Numbers |
|---|---|---|---|
| Iris colour and fibres | Colour (the eyeball paint) | Colour. Our procedural iris has 24 sliders and 100 patterns already (mh-eyes, section 6). | MakeHuman's irises are about 11.9 mm wide with a pupil about 3.3 mm wide (mh-eyes, "The textures"). |
| Iris photo detail | Colour, as a brightness detail layer | The nine CC0 irises have more detail than our procedure (mh-eyes, "Could MakeHuman's textures feed our paint"). | Polar grids of about 256 by 64 texels, the angle round the eye and the radius from about 0.032 to 0.116 texture units (mh-eyes). |
| Iris relief | Nothing at first, a bump from the fibre brightness later | MPFB makes a bump of strength 0.3 from the iris brightness (mh-eyes, "The bump, the roughness and the cornea"). At game distance it is invisible. | |
| Iris depth | Optional shader parallax | MakeHuman's pupil sits about 2 to 2.5 mm behind the white's sphere (mh-eyes, "The high-poly eyes"). A sunken iris without refraction looks dark in a game rasteriser (mh-eyes). | A UV offset toward the viewer scaled by about 2.5 mm of depth (mh-eyes, "What else is worth borrowing"). |
| Sclera tint, redness, veins | Colour | Colour. Our paint already has them (mh-eyes, section 6). | MakeHuman's eye white averages 168, 164, 158 near the iris and 153, 144, 135 near the rim (mh-eyes, "The textures"). That rim darkening is baked shading, so do not copy it. |
| Lid shade on the eyeball | Colour, kept | kjk's character shadows come from capsules and tiles, and they will not shade the eyeball under the lid reliably. The painted shade is the safe choice. | Today the paint darkens the top and edges by up to 0.7 (`head_paint_gpu/shaders/eyeball.wgsl:160-163`). |
| Wet shine and the catchlight | Shader highlight with a cornea bulge, and the painted catchlight for Classic only | A painted catchlight cannot move. A highlight from the lamps can. | MPFB's eye has a coat of 0.4 at roughness 0 over a base of 0.05 (mh-eyes, "The bump, the roughness and the cornea"). MakeHuman's cornea bulges 1.1 mm in front of the white (mh-eyes, "The high-poly eyes"). Today the paint draws a fixed catchlight (`eyeball.wgsl:165-168`). |
| Cornea refraction | Nothing | It needs a second blended mesh and real refraction (mh-eyes, "Could MakeHuman's eye mesh replace ours"). | |

## 3. The shader work

### A head material, not a new pipeline

Proposal. Add a flag to `OdysseyParams::flags` for "our head" and one for "our eyes" (`material.rs:95-150`), and add the bindings below to `OdysseyMaterial`.
KOTOR's own models never set the flags, so their look does not change.
The flags must work under Classic lighting too, because the designer always draws in Classic (section 1). Two ways are open, and David should choose.
- The head terms run whenever the flag is set, in Classic and in Enhanced. Then the designer shows the full look, and Classic in an area shows it too.
- The designer's light list takes the Lighting option like the area's list does (`rolloff.rs:160-171`, `gui_scene.rs:1723-1726`), and the head terms run only under Enhanced. Then Classic stays exactly KOTOR's, and the designer shows what the option says.

I recommend the second, because it keeps the rule that Classic is KOTOR's look and still lets the designer show the new look.

### The terms, with their cost

The frame-time figures are estimates. They assume a full-screen dialogue close-up where the head covers about 900 by 700 pixels of a 1,080-line frame, which is about 0.63 million pixels. The GTX 1050 Ti, the minimum card, does about 2 trillion floating-point operations a second. At 30% efficiency, 100 extra operations per pixel over 0.63 million pixels cost about 0.1 ms. At conversation distance the head covers a tenth of that or less.

| Term | What it does | Frame time (estimate) | Work (estimate) | Can KOTOR's look live without it |
|---|---|---|---|---|
| A. Read the maps | Bind the painter's maps texture to the head material, and have `head_live` return it with `read_maps` (`head_paint_gpu/src/painter.rs:426-430`). | One more texture read per pixel, under 0.02 ms. 22.4 MB of memory per head with mips (detail-maps, section 4). | 1 day. A binding, a flag, a readback and an upload in `repainted`. | Yes, but without it the maps are wasted and the colour has lost its light (section 1). |
| B. The normal from the maps | Turn the map's normal into world space and use it for the lamps' Lambert term, the probes and the highlight. Keep the geometric normal for shadow rays (detail-maps, section 4). | About 25 operations and no extra read, under 0.03 ms. | Half a day with a frame from screen derivatives, which the water shader already builds (`odyssey.wgsl:1984-1993`). One day with mikktspace tangents on the head mesh (`Mesh::generate_tangents`, detail-maps, "Tangents"). | Yes. KOTOR's human heads have no bump map (census, section 4). Without it, though, the lip creases and skin-cell lines can only be painted dark, which looked harsh (lips). |
| C. A highlight from every lamp | A Blinn-Phong lobe inside the lamp loop at `odyssey.wgsl:2222-2276`, scaled by the gloss byte, with a Schlick Fresnel of F0 = 0.028 (procedural, "What the renderer must do"). It reuses the shadow visibility already traced for the Lambert term at `odyssey.wgsl:2272`. It is added as linear light after the clamp, the way the fight highlights are (`odyssey.wgsl:2476-2501`). | About 15 operations per lamp. With 4 lamps, about 60, under 0.06 ms. | 1 day. | Mostly yes. KOTOR's original bump pass had a specular term with exponent 16, masked by the colour's alpha, but no human head used it (detail-maps, section 2, and census, section 4). Without it the lips and the T-zone cannot shine with the light. |
| D. Gloss and roughness per region | The gloss byte sets both the highlight's strength and its sharpness. Proposal: map gloss g to a roughness r from 0.5 (g = 0) to 0.3 (g = 1), and use the Blinn-Phong exponent 2 ÷ (r²)² − 2. Roughness 0.45 gives about 47, 0.4 gives about 76, and 0.35 gives about 131 (my arithmetic). | No extra cost beyond C. | Part of C. A second gloss channel only if the lips need their own exponent. | Yes, as C. |
| E. A cheap scattering edge | Replace `max(0, N·L)` on our head by a wrap per colour channel, `saturate((N·L + w) ÷ (1 + w))`, with w = s × (1, 0.2, 0.1), following MPFB's radius ratio. Proposal: s starts at 0.35 on the face, 0.7 on the lips and 0.5 on the ears, read from the scatter mask. Tune it so the rim matches the warm falloff of MakeHuman's lit sphere, 0.81, 0.67 and 0.63 of the centre in red, green and blue (my ratio of the mh-skin numbers). | About 6 operations per lamp, under 0.03 ms. | Half a day, then tuning. | Yes. KOTOR's heads are lit by plain Lambert. But this is the single shader change that most separates skin from clay (lips, procedural). It is the one term I would add even under Classic if David allows it. |
| F. A scatter mask | A coarse per-region value for E. Proposal: put it in the colour's alpha, at 1 for no scatter, and have the head flag stop the alpha from counting as coverage (`odyssey.wgsl:2534`). A 512-texel mask would be enough (procedural, MetaHuman's scatter map). | No extra read. | Half a day in the painter, from the region masks. | Yes, with one shared value instead. |
| G. The detail tile | Read the shared 8 mm tile at the head's UV times the tile's repeat, mask it by the maps' alpha, and blend it with the head's normal by the UDN method (5 operations) or the reoriented method (8) (detail-maps, "A detail normal tile"). One tile covers 8 mm, which is about 73 head texels at 0.11 mm each, so it repeats about 28 times across the 2,048-texel texture (`tile.rs:9-12`, `layers/maps.rs:7-10`). | One read and about 10 operations, under 0.02 ms. 0.7 MB for every head together (detail-maps, section 4). | Half a day. | Yes. At conversation distance a pore is below a pixel (detail-maps, section 3). It shows only in the highlight of a close-up. |
| H. The eye's highlight | On our eyeballs, add a sharp lobe from every lamp, with the normal bent over the iris as if a 1.1 mm bulge sat there (mh-eyes). The painter can write the bulge's height into the eye picture's alpha, and the shader turns it into a slope as the water shader does. Proposal: exponent about 500, Fresnel F0 = 0.02. | The eyes cover a few thousand pixels. Negligible. | 1 day. | Yes. KOTOR's eyes are painted. But a moving glint is the cheapest way to make the eyes look alive in a close-up. |
| I. A second, sharp lobe on the lips | A wet lobe with a high exponent on the inner lip only. | About 10 operations per lamp on the lips only. Negligible. | Half a day. | Yes. MPFB has no wetness layer (mpfb-skin). Add only if the lips look dry after C and E. |
| J. Iris parallax | Shift the iris paint by the view direction in the eye's surface frame, scaled by about 2.5 mm (mh-eyes). | Negligible. | Half a day. | Yes. Add only after a close-up shows the iris painted flat on the ball. |
| K. Mip handling for the maps | Build the maps' smaller levels from averaged normals, and lower the gloss where the averaged normal shortens, so the highlight does not shimmer under TAA. Read the maps with the view's mip bias, as the colour is read (`odyssey.wgsl:2023`). | Negligible. | Half a day. | It is a quality fix that C and G need. |
| Not planned | A screen-space separable scattering pass, as in Jimenez's method. It runs in under 1 ms (procedural, "What the renderer must do"), but kjk lights on stored values and has a linear frame only under a temporal pass (`docs/RUN.md:41`). It needs a mask of skin pixels and two full-screen passes. | About 0.5 to 1 ms on the minimum card, whether a head is on screen or not. | 1 to 2 weeks. | Yes. E gives most of the look at a hundredth of the cost. |
| Not planned | A pre-integrated skin lookup (a 2D table of N·L against curvature). | About 0.05 ms. | 2 to 3 days, plus a curvature value per pixel. | Yes. Try only if E's edge looks too uniform on thin and thick parts. |
| Not planned | A clear coat on the skin, a matcap, a separate cavity or occlusion map, a refracting cornea. | | | Yes. See section 2 and detail-maps, Recommendation item 4. |

All new terms together, in a full close-up, come to about 0.2 ms on the minimum card (estimate). This must be benched with the Vast method before a default is chosen (detail-maps, section 4).

### The paint thread's extra cost

Reading the maps back adds a second 2,048 by 2,048 RGBA readback of 16.8 MB to every repaint, and one more upload (`head_live/src/paint.rs:86`, `our_head.rs:495-498`). This runs on the paint thread, not in the frame. I estimate a few milliseconds more per repaint. It should be measured when built.

## 4. What to reuse from MakeHuman and MPFB

### Licences

- MakeHuman's and MPFB's pictures, masks, meshes and "JSON data with mesh information" are CC0. We may copy, bake and ship them (mpfb-skin, "Licences"; mh-skin, "Licences").
- MakeHuman's GLSL shaders and parser are AGPL. MPFB's Python, its node trees in `data/node_trees/*.json` and its settings file are GPLv3 by the letter. kjk is MIT. So we may only re-implement their ideas and use their numbers as facts (mpfb-skin, "Licences"; mh-skin, "Licences"; mh-eyes, section 7).
- MPFB's lips, ears and nails vertex lists sit in a Python file. We should rebuild them by thresholding the CC0 masks on our mesh (mpfb-skin, "Licences").

### Pictures and masks to bake onto our layout

| Asset | Licence | Use | Notes |
|---|---|---|---|
| The MakeHuman skin pictures, as photo detail | CC0 | Colour, already baked as `paint_skin_detail.png` | `head_live/src/paint.rs:17-18`. |
| The MakeHuman lip pictures | CC0 | Lip colour, already baked as `paint_skin_lips.png` | lips, "What was built". |
| MPFB's masks for the face, lips, eyelids and ears | CC0 | Region blends for gloss, scatter, lip creases and eyelid colour | Re-sample them through the shared mesh, as the lips work does. Threshold at 10%, because their JPEG noise spreads otherwise (mpfb-skin, "The region masks"; lips). Blender decodes them as sRGB, so a 0.5 grey acts as 0.21 there (mpfb-skin). We should choose our own edge widths, about 2 cm for the face and 1 mm for the lips. Leave out the inside-of-the-mouth mask (lips). |
| MPFB's `sss.png` | CC0 | A reference for the scatter mask | It says thin skin scatters about 20% more (mpfb-skin, "The SSS texture"). It has a "MakeHuman.org" credit printed in a corner. Use its ratios, and paint our own mask. |
| Mindfront's male African middle-aged normal map | CC0 | A reference for how strong our painted relief should be, per region, and possibly a lip and face grain layer | Face 4.5°, lips 9.2°, lids 8.7° of mean tilt (mh-skin). Its author advises a strength of 0.7. Its green channel and tangent frame must be checked before baking (mh-skin). |
| Mindfront's African specular map | CC0 | A reference for the gloss mask | Face 94, lips 102, lids 73 of 255 on average. The lips are brighter at the outer edge, with a dark band along the line between the lips. The eye openings are dark. Strip its beard and hairline noise first (mh-skin). |
| Mindfront's Aksel normal and specular maps | CC0 | Comparison only | They carry one man's scars and a bruised eye (mh-skin). |
| The Toigo makeup pairs | CC0 | Zones and colours for lipstick, eyeshadow, eyeliner and blush | Subtract each plain skin from its makeup skin. The cleanest pairs are female ginger with and without makeup, and male eyeliner and male emo eyes against young_caucasian_male (mh-skin, "Makeup"). Use the zones and colours as references. Draw the shapes with our own paint at our resolution. |
| The smokey eyes overlay by grinsegold | CC0 | A ready eyeshadow preset | It lines up with MakeHuman's layout at the eyelids (mh-skin, "A transparent overlay"). |
| The nine eye textures | CC0 | Iris photo detail | Resample each left iris into a polar grid, keep only its brightness detail, and offer it as a "Pattern source" choice (mh-eyes, "Could MakeHuman's textures feed our paint"). The brown iris is too dark to carry detail. |
| The annotated skin by Joel Palmius | CC0 | A map of every island of the layout for future bakes | mh-skin, "The UV layout of the face". |
| MPFB's 13 focus UV maps | CC0 | Not needed | They exist to give makeup more texels (mpfb-skin, "Focus UV maps"). Our paint is procedural and already has 9 texels per mm. |

Do not use the CC-BY makeup skins, the Dragon bodysuits' lips (a third party's photo), the Makeup Masque, the lit spheres, or the non-human normal maps (mh-skin, "Only as a reference").

### Ideas and numbers to re-implement

- MPFB's blotches, spots, veins, unevenness and skin-cell lines, with the scales and strengths in section 2 (mpfb-skin, "The Multilayered groups"). Evaluate them on the rest-pose head in millimetres, not in UV space, so their size does not change from island to island (mpfb-skin, "What the pores and SSS amount to").
- MPFB's lip crease idea. The rest-pose position is stretched 7 times across the mouth, so the noise makes vertical grooves about 1.4 mm wide and 1 cm tall, at strength 0.15 (mpfb-skin, "Lips"). Note that MPFB stretches along the body's X axis, and our head frame may differ.
- MPFB's region roughness and scatter numbers, as starting values (mpfb-skin, "What an engine needs").
- MakeHuman's lit-sphere rim falloff and its offline scattering radii, as tuning targets for the wrap term (mh-skin, "Only as a reference").
- MPFB's procedural eye zones (pupil, inner ring, pattern, band, outer ring) are already covered by our own iris paint (mh-eyes, section 6). Its coat of 0.4 at roughness 0 is the reason for a sharp lobe on the eye.

## 5. A build order

Each step is small enough to judge in kjk with pictures. Every step is judged on the same fixed views, so that steps can be compared.

**The judging views (step 0, set up once).**
- The designer's head stage (`cghead_light`) in a front and a three-quarter view of our head and of the KOTOR head it replaces.
- One area under Enhanced lighting with a lamp to the side of the face, for the edge between light and shadow and for the highlight.
- One dialogue close-up.
- Three heads to start with: one light female, one dark male and Female C2, whose lips are a known problem (lips).
- Each view in Classic and in Enhanced lighting, once the designer follows the option (section 3).

**Step 0. Make kjk show the paint honestly.** Until kjk reads the maps, the live painter should paint with the maps off, so the colour keeps all of its painted light (`head_live/src/paint.rs:85`). This is one switch. Judge the three heads in kjk against viewer 2's picture of the same heads. Then let the designer follow the Lighting option, or decide that head terms run in Classic too (section 3).

The paint steps start from scratch. They change the look most, so they come first.

**Step 1. Tone and colour zones.** Paint the base tone, the MakeHuman photo detail and the colour zones (red, yellow, blue and purple), with nothing else on. This is most of the look at every distance (procedural; mpfb-skin, item 1). Judge on all three heads at conversation distance next to KOTOR.

**Step 2. The scattering edge in the shader (term E).** Add the per-channel wrap with one shared strength. Judge the side-lit area view. The shadow edge should turn warm and soft without the face going flat. Compare with MakeHuman's lit-sphere rim numbers.

**Step 3. The lips' colour, edge and mouth line.** Paint the lip colour from the MakeHuman lip picture, a soft 1 mm edge, and the dark mouth line. No creases yet. Judge close-ups of the three heads, Female C2 first.

**Step 4. Read the maps, and the highlight (terms A, C, D).** Bind the maps, return them from `head_live`, and add the lamp highlight with Fresnel. Paint the gloss mask with skin, T-zone, lips and wet rims only. Judge a head turning under a side lamp. The highlight should slide across the forehead, nose and lips. Tune its strength on the lips against the mod heads' 36% (detail-maps).

**Step 5. The scatter mask (term F).** Paint the coarse scatter mask from the region masks. Lips at twice the face, ears and lids a little higher. Judge the lips and ears against a lamp behind or beside the head.

**Step 6. Blotches.** Add MPFB-style colour variation on the rest-pose head. Judge at middle distance, because this layer reads there (procedural, "Which matters at which distance").

**Step 7. The relief in the normal map (term B, then K).** First the eyelid crease and bags, then the lip creases and lip grain, then the skin-cell lines and the unevenness. Lower each painted dark share as its relief arrives. Judge each part under the side lamp, with the normal map on and off. Compare the tilt per region against the African normal map's 4.5° on the face and about 9° on the lips and lids.

**Step 8. The pore tile (term G).** Turn on the shared tile with its mask, and cut the painted pore rims. Judge only in the close-up, inside the highlight.

**Step 9. The eyes.** First the iris photo detail as a choice beside the procedural patterns. Then the cornea highlight (term H). The painted catchlight stays for Classic only. Judge the close-up with the head turning.

**Step 10. Makeup.** Lipstick colour and gloss first, then eyeshadow, eyeliner and blush, in that stacking order, with the Toigo zones and colours as references and the smokey eyes as a preset. Judge each against its Toigo picture on the same head.

**Step 11. Small colour detail.** Freckles, spots, moles and veins, each with a low default. Judge at close-up only.

**Step 12. Optional terms.** A wet lip lobe (term I) and iris parallax (term J), only if the close-ups ask for them. Then bench everything on the minimum card before choosing defaults.

## What I could not check

- I did not build, run or bench anything, so every frame time and work figure is an estimate.
- I did not read the lamps of KOTOR's `cghead_light` stage, so I do not know how many lamps light the designer's head, or from where.
- I did not check whether the KOTOR head material that our meshes copy is opaque, or whether a colour alpha below 1 would already make our head see-through. Term F assumes a flag that stops the alpha from counting as coverage.
- I did not check how the painter's maps behave at the layout's seams, or whether the screen-derivative frame shows seams there under TAA.
- The wrap values in term E and the gloss-to-roughness mapping in term D are starting points I chose. They come from MPFB's and MakeHuman's numbers but are not measured on our heads.
- The green-channel convention of the Mindfront normal maps is not stated (mh-skin), so their use as a strength reference assumes it can be checked first.
