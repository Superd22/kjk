# Eyelash rendering in games

Research note, 2026-12-05. It looks at how games and real-time renderers draw eyelashes, and what could make our lash more see-through, with visible single hairs, while it stays a little stylized. The note ends with five options that fit our band. None of them is ranked. David chooses from videos.

## Summary

Almost every game draws eyelashes as a few thin strips of polygons (called cards) with a picture of hairs on them. The strips follow the lid edge and close with the lid. The hard part is not the shape. The hard part is transparency. A strip whose picture has soft edges must either be sorted against the eye's own see-through layers, or be cut out with a hard edge that flickers.

Games solve this in three ways. Some use a hard cut-out with a dither pattern and let temporal anti-aliasing (TAA) smooth the dither. Unreal and Cyberpunk 2077 do this. Others use alpha to coverage, which turns the picture's alpha into the share of the pixel's multisample samples that the strip covers. Films and the highest-end real-time demos draw each lash as its own thin strand of geometry.

Beside the lash itself, realistic heads add a second, cheap trick. A thin see-through mesh over the eyeball darkens the white of the eye under the upper lid and in the corners. This mesh is often called the "eye occlusion" mesh. It does more for the lash's look at play distance than the lash's own detail, because it gives the lash a shadow on the eye.

Our engine can already do the cheap versions of all of this. MSAA at 4 samples is the default anti-aliasing setting, so alpha to coverage would cost almost nothing on top. Two problems in today's lash stand out. The lash's strand picture has only one mip level, so at play distance it is sampled with no filtering and its strands shimmer. And the shader draws the band's body solid wherever the camera faces it (the `lash_body` term), so the strand picture only shows along the outline.

## Our lash today

The lash is one solid band per eye. It is swept along the front edge of the skin's upper lid. Seen from above, it has the shape of a capsule. Ten sliders shape it: Thickness, Protrusion, Ends, Tilt, Curl, Inner taper, Outer taper, Wing length, Wing lift and Inner start. Each ring of the band hangs from KOTOR's lid bone with the weight the lid edge has there. As the lid closes, the band shrinks toward its root, and when the lid is fully closed each section is at most a thin line. The code is in `crates/character_customisation/head/head_eyes/src/lash.rs`.

Each vertex carries two texture coordinates. The first is its place along the band, measured in widths of the strand picture. The second runs from 0 at the root to 1 at the free edge. The strand density is 5 strands per mm, and one width of the picture holds 8 strands (`head_live::lash`).

The strand picture is 256 by 64 texels. It is drawn by `strands_picture` in `crates/character_customisation/head/head_live/src/bin/kjk_head.rs`. It has three layers of tapered strands, at 8, 11 and 14 strands per width, and the darkest root colour fades to the tip colour.

The game draws the picture as a punch-through texture, the same way KOTOR draws its own hair. A texel is drawn only if its alpha is above 0.35 (`PUNCH_THROUGH_CUT` in `crates/game/src/material.rs`). The band is drawn from both sides. A second strip, the skirt, lies on the lid skin just above the root and blends a soft dark line onto the skin. This is set up in `crates/game/src/our_head.rs`.

The fragment shader adds two terms for our lash, under `OUR_LASH` in `crates/game/src/odyssey.wgsl`. The first is a thin sheen along the strands, in Enhanced lighting only (`lash_sheen`). The second makes the band solid wherever the camera faces it, and leaves only the strands where the camera sees the band edge-on, within 12% of the outline (`lash_body`, `LASH_FRINGE`). So today the band reads as a solid shape with a broken fringe, not as see-through hairs.

### What the game can do today

- **Alpha test (punch-through).** It is used today. It has a hard edge and no sorting problem.
- **Alpha blend.** KOTOR's blended surfaces go into Bevy's transparent pass, which sorts whole meshes by distance, not single triangles.
- **MSAA.** The anti-aliasing setting offers MSAA at 1, 2 or 4 samples. MSAA at 4 samples is the default (`Temporal::default` in `crates/game/src/temporal.rs`).
- **TAA and upscalers.** The setting also offers Bevy's TAA, kjk's own temporal upscaler, and DLSS on RTX cards. With any of these, MSAA is off.
- **Alpha to coverage.** wgpu supports it through `MultisampleState::alpha_to_coverage_enabled`, and Bevy has `AlphaMode::AlphaToCoverage`. The Odyssey material does not turn it on anywhere today. It only works while MSAA is on.
- **Mip maps for our head's pictures.** None. `texture()` in `our_head.rs` uploads one level, and `scene.rs` sets the mip count from the list it is given. Every picture of our head, the lash included, is sampled from its full size at any distance.
- **Order-independent transparency.** None. No weighted blended or per-pixel list method exists in the engine.
- **A hair shader.** None. The hair crate `head_hair` builds a texture atlas with card strips, but there is no Kajiya-Kay or Marschner shading in the game shader. The lash sheen is the only strand-like highlight.
- **Screen-space contact shadows.** The engine has a 6-step screen-space contact shadow (`screen_contact_shadow` in `odyssey.wgsl`). It needs the depth prepass and does not run with MSAA.

## Techniques

### Lash cards

A lash card is a thin strip of polygons with a picture of hairs on it. Most game lashes are two or three cards per lid. The upper lid gets one long card at the root and one or two shorter, more curled cards in front. The lower lid gets one short card. Each card has a hair picture with a transparent background.

Layering works because each card sits at a slightly different tilt and distance from the lid. The viewer then sees hairs cross each other, and the lash looks deeper than one strip. Character Creator by Reallusion builds its lashes this way. Its lash sets are made of upper, lower and accessory pieces, and players raise the density by adding more layers ([Reallusion, HD eyes and eyelashes](https://www.reallusion.com/Character-Creator/hd-eyes-eyelashes.html)).

MetaHuman lashes ship as a groom, which is a set of hair strands. At lower levels of detail Unreal swaps the strands for cards and then for a plain mesh ([MetaHuman levels of detail](https://dev.epicgames.com/documentation/metahuman/controlling-metahuman-levels-of-detail-lods)). Users report that by default the lash cards appear only from level of detail 2 ([forum tutorial](https://forums.unrealengine.com/t/tutorial-how-to-enable-eyelash-hair-cards-for-metahumans/1925492)).

Our band is already a single card with thickness. A card has no thickness. Our band's thickness is what makes it read as a solid shape from the side.

### Alpha blending, alpha test and alpha to coverage

**Alpha blending** gives the softest edges. Its problem is order. A blended surface must be drawn after everything behind it, and before everything in front of it that is also blended. A lash sits right in front of the eye, and the eye often has its own blended layers (a wet film, a cornea, an occlusion mesh). If the engine sorts whole meshes, the lash and the eye can swap order when the camera moves. Scheuermann's 2004 hair talk draws hair cards in passes to hide this. It first draws the opaque part with an alpha test, then the back faces blended, then the front faces blended ([Scheuermann, Hair Rendering and Shading, GDC 2004](https://web.engr.oregonstate.edu/~mjb/cs557/Projects/Papers/HairRendering.pdf)).

**Alpha test** (our punch-through) keeps or drops each pixel whole. It never needs sorting and it writes depth, so shadows and depth effects see it. Its problem is aliasing. A strand thinner than a pixel is drawn in some pixels and missing in the next, and this pattern crawls when the head moves.

**Alpha to coverage** needs MSAA. The GPU turns the pixel's alpha into a mask of its samples. At MSAA 4, an alpha of 0.5 covers 2 of the 4 samples. The result looks like 5 levels of transparency (0, 1, 2, 3 or 4 samples), it writes depth, and it needs no sorting. Foliage and hair in many games use it ([Wikipedia, Alpha to coverage](https://en.wikipedia.org/wiki/Alpha_to_coverage)). It is the closest thing to real transparency with no sorting cost. When MSAA is off, it does nothing, and the surface falls back to a plain alpha test.

### Dithered and hashed alpha

A dithered alpha test compares the alpha against a noise value per pixel instead of a fixed 0.35. A surface at 50% alpha then keeps about half its pixels. TAA blends the kept and dropped pixels over a few frames and the surface looks see-through. Unreal's hair and many Unreal games use this. Cyberpunk 2077 does the same for hair. Players who turn TAA off see grainy hair, and modders change the hair's dither so other anti-aliasing can hide it ([Steam discussion](https://steamcommunity.com/app/1091500/discussions/0/4635988522932728585), [GT Tweaked Dithering for Hair mod](https://www.nexusmods.com/cyberpunk2077/mods/10883)).

Hashed alpha testing is a better noise for this. The noise value comes from a hash of the surface's position in object space, scaled to the pixel's size. The pattern then sticks to the surface and does not swim when the camera moves by less than a pixel. The paper also shows that it keeps thin, far surfaces from vanishing ([Wyman and McGuire, Hashed Alpha Testing, I3D 2017](https://research.nvidia.com/sites/default/files/pubs/2017-02_Hashed-Alpha-Testing/Wyman2017Hashed.pdf)). The test costs a few shader instructions.

For us, a dither only looks good when TAA or an upscaler is on. With MSAA, alpha to coverage does the same job with less noise. The two combine well. The shader can turn the dither on only when MSAA is off.

### Sorting fixes

If we blend, these are the known fixes.

- **Draw the lash last among the head's blended parts.** A fixed draw order between the eye's layers and the lash works when the lash is always in front of the eye, which is true from the front and the side.
- **Two passes.** First an alpha-tested pass at a high cut that writes depth, then a blended pass for the soft edges that only draws where depth is equal or behind. This is the Scheuermann scheme in short.
- **Weighted blended order-independent transparency.** It needs no sorting at all, at the cost of two extra render targets and one composite pass ([McGuire and Bavoil, JCGT 2013](https://jcgt.org/published/0002/02/09/)). It is a large engine change for one small mesh.

### Strand geometry

Real-time demos with the highest quality draw each lash as its own strand. MetaHuman's close-up lashes are a groom of single strands. Unity's Enemies demo drives eyebrows, lashes and stubble with a skin-attachment system on the GPU ([Unity Digital Human package](https://github.com/Unity-Technologies/com.unity.demoteam.digital-human), [Unity, Introducing Enemies](https://unity.com/blog/news/introducing-enemies-the-latest-evolution-in-high-fidelity-digital-humans-from-unity)). Frostbite's strand hair treats the thin-strand visibility as its own problem, next to shading ([Tafuri, Strand-based Hair Rendering in Frostbite, SIGGRAPH 2019](https://www.advances.realtimerendering.com/s2019/hair_presentation_final.pdf)).

A human upper lid has about 90 to 150 lashes, and the lower lid about 70 to 80. As geometry, 120 ribbons of 4 segments each make about 1,000 triangles per eye. That is nothing for any GPU. The cost is not triangles. The cost is that a lash is 0.1 mm wide, so it covers far less than a pixel at play distance and even in many close-ups. A strand that thin aliases badly. Strand renderers fix this by keeping every strand at least one pixel wide and lowering its opacity by the share it would really cover. Frostbite and Unreal's groom renderer both work on this thin-visibility problem.

For a stylized look the ribbons do not need to be real width. A stylized lash can use fewer, thicker hairs, 20 to 40 per upper lid, each one a tapered ribbon. They stay above a pixel wide in close-ups, and become a dark line at distance.

### Shells and fins

Shells are copies of a surface pushed out in steps, each with a slice of the hair picture. Fins are strips stood up along a surface's outline. Both are fur methods. They suit short dense coats, not a single row of long curved hairs. Our band is in effect a set of fins already, since each section stands upright along the lid edge. No game reference found here uses shells for lashes.

### Eye occlusion, tear line and eye edge meshes

Realistic heads add up to three thin meshes around the eye. They are separate from the lash.

- **Eye occlusion mesh.** A thin blended shell over the eyeball, under the lids. It darkens the eye along the upper lid and in the corners, and it can blur the edge between lid and eyeball. Reallusion's manual says it "simulates the shadow cast from the eyelids to prevent over-exposure on the eyeballs" ([Reallusion, Eye occlusion shader](https://manual.reallusion.com/Character-Creator-4/Content/ENU/4.0/15_Digital_Human_Shader/Eyes/Digital-Human-Eye-Occlusion-Shader.htm)). Its settings are split into Blur, two Shadow groups and a Vertex Offset. MetaHuman's material list has an eye shell and an eye occlusion material ([MetaHuman API, teeth and eyes enum](https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/MetaHumanCharacter/EMetaHumanCharacterTeethAndEyesS-)). Users report that the eye occlusion mesh and the lash cards both cause black blobs with ray-traced translucency, which shows how fragile blended layers near the eye are ([forum thread](https://forums.unrealengine.com/t/metahuman-eye-translucency-causing-black-blobs/226338)).
- **Tear line, or lacrimal fluid.** A thin strip along the lower lid where it meets the eyeball. It adds a wet highlight. Reallusion calls it the tear line, and says it emulates the reflections of the tears at the junction between the eyeballs and the eyelids. MetaHuman lists a lacrimal fluid material.
- **Eye edge blur.** Unity's Digital Human package has a custom pass that blurs normals across materials at the tear line, and another pass for a slight blur around the eyelids.

For us, the eye occlusion mesh matters most. A dark soft band on the top of the eyeball reads as the lash's shadow and the lid's shadow together. At play distance, that band is the main thing that makes eyes look set into the head. Our skirt does the same job on the lid skin above the root, but nothing darkens the eyeball itself today.

### Shading

- **Kajiya-Kay.** The classic strand highlight from 1989. The highlight depends on the angle between the strand's direction and the half-way vector between light and eye. Our `lash_sheen` is a version of it.
- **Two shifted highlights.** Scheuermann's 2004 model moves Kajiya-Kay's highlight up and down the strand twice, by shifting the tangent along the normal. The first highlight is white and sharp, the second is tinted and wider. This gives most of the look of Marschner's measured hair model for the price of two Kajiya-Kay terms ([Scheuermann, SIGGRAPH 2004 talk](https://history.siggraph.org/wp-content/uploads/2022/12/2004-Talks-Scheuermann_Practical-Real-Time-Hair-Rendering-and-Shading.pdf)).
- **Marschner.** The measured hair model, with three light paths through the fibre ([Marschner and others, Light Scattering from Human Hair Fibers, 2003](https://cseweb.ucsd.edu/~henrik/papers/hair/)). Unreal uses an approximation of it for all hair ([Karis, Physically Based Hair Shading in Unreal, SIGGRAPH 2016](https://blog.selfshadow.com/publications/s2016-shading-course/karis/s2016_pbs_epic_hair.pdf)). Karis calls his own model an artistic hack derived from photos.

Lashes are dark and small. In practice a game lash needs little more than its dark colour, a faint sheen, and a little light coming through the tips when lit from behind. A full hair model is not worth its cost on a lash.

### Shadows on the eye

The lash and the upper lid shade the top of the eyeball. Three ways exist.

- **Eye occlusion mesh.** Described above. It is a fixed, painted shadow that moves with the lid.
- **Screen-space shadows.** Naughty Dog added screen-space shadows for the eyelashes and eyelids in The Last of Us Part II. They called it brute force, but it costs under a millisecond on a PlayStation 4 even in a close-up, because it only runs on the eyes ([Kotaku](https://kotaku.com/so-much-work-went-into-the-last-of-us-part-iis-eyes-1845162613), [Naughty Dog at SIGGRAPH 2020](https://www.naughtydog.com/blog/naughty_dog_at_siggraph_2020)). The slides of "The Technical Art of The Last of Us Part II" by Waylon Brinck and Qingzhou Tang are linked from that page.
- **Shadow maps.** A shadow map at normal resolution is far too coarse for single lashes. Unreal users report odd ray-traced shadows from lash cards and turn the cast shadow off on the lash material ([forum thread](https://forums.unrealengine.com/t/metahuman-eyelashes-and-rt-shadows/251585)).

For us, the eye occlusion mesh is the cheap and reliable choice. Our contact shadow does not run with MSAA, which is the default setting.

### Lashes at a distance

A lash must fade into a plain dark line at distance without vanishing and without shimmering. Three things matter.

- **Mip maps.** Without a mip chain, a strand picture minified 10 times or more is sampled at random texels each frame and sparkles. Our lash has no mip chain today.
- **Alpha coverage in the mips.** With a plain mip chain, the alpha of thin strands averages down. At a fixed cut of 0.35, the far levels lose most of their texels and the lash vanishes. The fix is to scale each mip level's alpha so that the share of texels above the cut stays the same as in the full-size picture ([Castaño, Computing Alpha Mipmaps](https://www.ludicon.com/castano/blog/articles/computing-alpha-mipmaps/), [Unity, mipMapsPreserveCoverage](https://docs.unity3d.com/ScriptReference/TextureImporter-mipMapsPreserveCoverage.html), [lisyarus, Exploring ways to mipmap alpha-tested textures](https://lisyarus.github.io/blog/posts/exploring-ways-to-mipmap-alpha-tested-textures.html)). Castaño notes that alpha to coverage has the same problem and the same fix.
- **Levels of detail.** MetaHuman switches lash strands to cards and then to a mesh as the face gets smaller on screen. Users report lashes vanishing at some angles and distances, which is this problem going wrong ([forum thread](https://forums.unrealengine.com/t/eyebrows-eyelashes-of-metahuman-disappearing-at-camera-angles-and-distancest/1641739)).

At play distance a KOTOR head is often 40 to 80 pixels tall on a 1080p screen. Our band is then 1 to 3 pixels tall. At that size no strand can show. The lash should read as a dark line of steady weight, and the eye shadow does the rest.

## References by studio and game

| Game or demo | How the lashes are drawn | Source |
|---|---|---|
| MetaHuman (Unreal) | A groom of strands up close. Cards and then a mesh at lower levels of detail. Separate eye shell, eye occlusion and lacrimal fluid materials. | [Levels of detail](https://dev.epicgames.com/documentation/metahuman/controlling-metahuman-levels-of-detail-lods), [API enum](https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/MetaHumanCharacter/EMetaHumanCharacterTeethAndEyesS-) |
| Unity, The Heretic and Enemies | Lashes, brows and stubble attached to the skin on the GPU. Marker-driven occlusion for eyes and teeth. A tear-line normal blur pass and a blur pass round the lids. | [Digital Human package](https://github.com/Unity-Technologies/com.unity.demoteam.digital-human), [Enemies](https://unity.com/demos/enemies) |
| The Last of Us Part II (Naughty Dog) | Screen-space shadows from the lashes and lids onto the eyes, under 1 ms on PlayStation 4. | [Kotaku](https://kotaku.com/so-much-work-went-into-the-last-of-us-part-iis-eyes-1845162613), [SIGGRAPH 2020 slides](https://www.naughtydog.com/blog/naughty_dog_at_siggraph_2020) |
| Cyberpunk 2077 (CD Projekt Red) | Hair uses dithered alpha that relies on TAA. In the vanilla game, male V has lashes drawn in the skin texture, and female V has modelled lashes. | [Cyberpunk modding wiki, eyelashes](https://wiki.redmodding.org/cyberpunk-2077-modding/for-mod-creators-theory/core-mods-explained/archivexl/archivexl-character-creator-additions/ccxl-eyelashes) |
| Frostbite (EA) | Strand hair with its own solution for thin-strand visibility. | [Tafuri 2019](https://www.advances.realtimerendering.com/s2019/hair_presentation_final.pdf), [Frostbite blog](https://www.ea.com/frostbite/news/frostbite-hair-rendering-and-simulation-2) |
| Character Creator (Reallusion) | Lash mesh in upper, lower and accessory layers. Eye occlusion mesh and tear line. | [HD eyes and eyelashes](https://www.reallusion.com/Character-Creator/hd-eyes-eyelashes.html) |
| Ruby demo (ATI, 2004) | Hair cards drawn in an alpha-tested pass and two sorted blended passes, with two shifted Kajiya-Kay highlights. | [Scheuermann slides](https://web.engr.oregonstate.edu/~mjb/cs557/Projects/Papers/HairRendering.pdf) |
| Genshin Impact and anime-style games | No technical source was found. Community shader recreations put the lashes in the eye and face textures, or as part of a solid eye-line mesh, and draw the eyes and brows over the hair. | [URP Genshin shaders (community)](https://github.com/NoiRC256/URPSimpleGenshinShaders) |

No public technical source was found for the lashes of Activision's Call of Duty characters, Guerrilla's Horizon games, Baldur's Gate 3, Black Desert, Dragon's Dogma 2, Mass Effect Andromeda, Fortnite, or Arcane. Their creators' public talks cover skin, eyes and strand hair, but not lashes. The next section lists what their character creators offer.

The following describes stylized games from general knowledge of how they look, not from a technical source. They fall into two groups. Anime-style games such as Genshin Impact draw the upper lash as one solid, sharp shape, usually merged with a dark eye line, with a few spikes at the outer corner. Western stylized games such as Fortnite and Pixar-like films draw a few thick, clumped lashes, or a solid lash shape with a jagged free edge. Both groups avoid see-through hairs. They give the lash a strong silhouette instead.

## How character creators let players change lashes

| Game | Lash options | Mesh or texture |
|---|---|---|
| Character Creator (Reallusion) | 9 natural and 9 cosmetic presets. Length, direction and curvature through sliders, backed by 54 shaping morphs. Open and closed angle. Density by adding layers. Three thickness levels. Root-to-tip colour and sheen. | Mesh, in layers |
| Dragon's Dogma 2 | Lash shape, root colour and tip colour. No length slider was found. | Mesh, chosen by shape |
| Black Desert | Shape, length and colour of the upper and lower eye lines, which include the lashes. | Mostly painted lines with lash shapes |
| inZOI | Several lash styles, a rotation that turns them outward or forward, and a colour wheel. | Mesh, chosen by style |
| The Sims 4 | Lash style from a makeup category, with 3D lash meshes added in 2024. The game added lower lash assets in Lovestruck. | Mesh since 2024, before that texture |
| Cyberpunk 2077 | No lash menu in the vanilla game. Lashes come with the body type. Mods add lash choices. | Texture for male V, mesh for female V |
| Baldur's Gate 3 | Players report a white lash colour paired with white hair. No official list of lash options was found. | Not confirmed |
| MetaHuman Creator | Lash style from a set of grooms, with colour. | Groom of strands |

The pattern is clear. Most creators offer a handful of lash styles plus a colour, and at most one or two shape sliders (length or rotation). Reallusion is the exception, with real sliders for length, curl and density. Root and tip colours are common. No game found here gives a density slider that adds or removes single hairs at run time.

Our 10 sliders already go further than most games on shape. What we lack, against Reallusion and Dragon's Dogma 2, is a density control, a root and tip colour, and a lower lash.

## Options for our band

All five options keep the band's guide, its sliders, its hanging from the lid bone, and its shrinking when the lid closes. They differ in what is drawn along that guide. Option E is an addition that goes with any of the others.

| | A. Band with see-through strands | B. Layered cards | C. Single ribbons | D. Stylized clumps | E. Eye shadow mesh |
|---|---|---|---|---|---|
| What the player sees | Today's band, but see-through between strands, and stable at distance | Two or three layers of hairs crossing each other | Separate hairs, 20 to 120 per lid | A solid lash with a jagged free edge of 8 to 15 points | A soft shadow on the top of the eyeball |
| Transparency | Alpha to coverage, or hashed alpha without MSAA | Same as A | Mostly opaque, alpha to coverage at the tips | Opaque shape, strands painted inside | Blended |
| Extra triangles per eye | None | 2 to 3 times today's | About 300 to 1,000 | Same as today, or up to 2 times | About 100 to 200 |
| Cost on a GTX 1650 | Almost none | Almost none | Small | None | Small |
| How stylized | Little | Little | Least | Most | Not a style choice |

### Option A. Band with see-through strands

This keeps the geometry as it is and changes how the strand picture is drawn.

What changes in our code:
- `strands_picture` in `kjk_head.rs` gets a full mip chain, built with coverage-preserving alpha (Castaño). The thin strands keep the same share of texels above the cut at every level.
- `texture()` in `our_head.rs` uploads the chain instead of one level.
- `lash_body` in `odyssey.wgsl` stops making the band's face solid, or its strength becomes a slider. Without this the strands only show at the outline.
- The lash material turns on alpha to coverage when MSAA is on (in the pipeline's `MultisampleState`, set through `material.rs`). When MSAA is off, the shader uses a hashed alpha test instead of the fixed 0.35 cut.
- The band's thickness, which today makes it a solid slab, may need to drop to near zero along the free edge, so that a hair does not show its side as a solid wall.

Cost on a low-end GPU: no new geometry and no new pass. Alpha to coverage is free with MSAA 4, which is the default. The hashed test is a few instructions.

Risks:
- With MSAA 1 or 2 the see-through look has only 1 or 3 grey levels. With TAA or an upscaler, the hashed pattern relies on the temporal resolve and may show grain in a still close-up.
- A single band can only look as deep as its picture. From the side it still reads as one sheet.
- The blink stays as today, since the geometry does not change.

### Option B. Layered cards

The band becomes two or three thin cards along the same guide. The back card is longest and densest. The front cards are shorter, sparser and curl more. Each has its own strand picture or its own region of one atlas.

What changes in our code:
- `lash::build` in `head_eyes` emits two or three sweeps instead of one, each with its own share of Protrusion, Tilt and Curl. Thickness becomes a gap between layers, or the cards become flat.
- A new density slider could pick how many layers show, as Reallusion does.
- `Band::uv` and the picture atlas in `kjk_head.rs` gain a layer index.
- Everything in option A, so that each card is drawn see-through and stable.

Cost on a low-end GPU: two or three times today's triangles, which is still a few hundred. The overdraw is on a tiny area of the screen.

Risks:
- With alpha to coverage, cards near each other in depth fight for the same samples, and the crossing hairs can look like one grey sheet.
- Each layer must shrink to the closed line on its own when the lid closes, and the layers must not pass through each other during the blink. The rules in `lash.rs` steps 6b to 6d apply to each sweep, which multiplies the cases to check.
- From above, the layers can show as separate sheets.

### Option C. Single ribbons

Each lash is its own tapered ribbon, grown from the lid edge along the guide. A ribbon is 3 to 5 segments long, a few hundredths of a mm to 0.15 mm wide at the root, and narrows to a point. The band's sliders set each ribbon's length, tilt and curl from its place along the lid. A density slider sets the count, and a little random spread per hair breaks up the row.

What changes in our code:
- `lash::build` emits ribbons instead of one sweep. Each ribbon's root takes the lid bone's weight at its place, exactly as the band's rings do now.
- The shrink when the lid closes (`Lash::shut`) applies per ribbon. Each ribbon folds toward its root, so the closed lid shows the same thin line as today.
- The fragment shader keeps a ribbon at least one pixel wide on screen and lowers its alpha by the share it would really cover. This is the usual thin-strand fix. It needs the ribbon's true width per vertex.
- The strand picture is no longer needed. The ribbon's colour runs from root to tip.

Cost on a low-end GPU: 40 ribbons of 4 segments are 320 triangles per eye. 120 ribbons are about 1,000. This is small next to a head. Ribbons with alpha to coverage need no sorting.

Risks:
- Aliasing. Sub-pixel hairs shimmer when the head moves, unless the minimum-width rule and alpha to coverage both work. Without MSAA it falls back to the hashed test and TAA.
- At play distance a row of one-pixel lines can read as a grey smudge instead of a dark line. A level-of-detail switch to option A's band may be needed.
- Each ribbon must clear the eyeball and the lower lid during the blink, like the band's sections do (`lash.rs` step 7). Ribbons tilted down or curled are the hard cases.
- This option needs the most new code in `lash.rs`.

### Option D. Stylized clumps

The band keeps its solid, opaque body, but its free edge is cut into 8 to 15 tapered points, as in Pixar-like and anime-style lashes. The points are geometry, so the silhouette is sharp at any distance and needs no transparency. A fine strand picture inside the body gives texture up close.

What changes in our code:
- `lash::build` shapes the free edge of each section. Between clumps the section is shorter, at a clump's tip it is longer. A clump count slider and a clump sharpness slider set the pattern.
- The band stays alpha tested, or becomes opaque. `lash_body` stays as it is.
- The strand picture gets a mip chain, as in option A, so the inner texture does not shimmer.

Cost on a low-end GPU: none beyond today. The number of sections may double near the free edge to make the points.

Risks:
- It is the most stylized. It answers "individual hairs visible" with clumps, not single hairs, and it is not see-through.
- The points must keep their shape as the band shrinks during the blink, or they collapse into a saw edge on the closed lid.
- Narrow tips alias at distance like any thin geometry, but much less than single hairs.

### Option E. Eye shadow mesh

A thin blended shell over the eyeball, under the lids, as in MetaHuman, Unity's Digital Human and Reallusion. It darkens the top of the white of the eye under the upper lid and lash, and the inner and outer corners. It is not a lash, but it is what makes any lash read as real at play distance. It can be added to any of options A to D.

What changes in our code:
- `head_eyes` builds the shell from the eye opening it already reads (`Edge::opening`), pushed a fraction of a mm out from the eyeball.
- The shell hangs from the lid bones, so its shadow follows the upper lid in the blink. The darkness can follow the lash's Thickness and Protrusion sliders, so a heavy lash casts a heavier shadow.
- A new blended material draws it after the eyeball and before the lash. Its picture is a soft gradient, so mip maps and aliasing do not matter.

Cost on a low-end GPU: one mesh of 100 to 200 triangles and one blended layer on a small part of the screen.

Risks:
- Sorting. It is a blended mesh right between the eyeball and the lash. If the lash is blended too, the draw order must be fixed. With options A to D, the lash writes depth, so the order is safe.
- Unreal users report that this kind of mesh pops through the lids at some settings. It must shrink with the lid like the band does.
- A painted shadow does not move with the light. In strong light from below it is wrong, but KOTOR's lighting rarely shows this.

## Licensing

- **Kajiya-Kay (1989), Marschner and others (2003), and Scheuermann's shifted highlights (2004)** are published methods that games have used for 15 to 35 years. No patent on them was found in this search.
- **An artist-friendly hair shading system.** Disney holds US patent 8,674,988, "System and method for artist friendly controls for hair shading" ([USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8674988)). It covers a specific way of mapping artist controls onto a Marschner-style model. We should not copy that model's control scheme.
- **Hashed alpha testing (NVIDIA research, 2017)** and **weighted blended order-independent transparency (JCGT, 2013)** are published papers. No patent on either was found in this search. This is not a legal search.
- **Alpha to coverage** is a standard GPU feature that wgpu exposes on every backend.
- **Coverage-preserving alpha mip maps** are described in Castaño's blog and built into Unity. They are a few lines of maths, which we write ourselves.
- **MetaHuman** assets and materials are under Epic's own licence. **Reallusion** content is commercial. **Unity's Digital Human package** comes with its own licence file, which was not checked here. We take no mesh, material or code from any of them. Only the ideas described in their public pages are used.

No code was copied for this note.

## Sources

- Castaño, Computing Alpha Mipmaps. https://www.ludicon.com/castano/blog/articles/computing-alpha-mipmaps/
- Cyberpunk 2077 modding wiki, eyelashes. https://wiki.redmodding.org/cyberpunk-2077-modding/for-mod-creators-theory/core-mods-explained/archivexl/archivexl-character-creator-additions/ccxl-eyelashes
- Epic, MetaHuman levels of detail. https://dev.epicgames.com/documentation/metahuman/controlling-metahuman-levels-of-detail-lods
- Epic, MetaHuman teeth and eyes enum. https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/MetaHumanCharacter/EMetaHumanCharacterTeethAndEyesS-
- Epic forums, eye translucency black blobs. https://forums.unrealengine.com/t/metahuman-eye-translucency-causing-black-blobs/226338
- Epic forums, eyelashes and ray-traced shadows. https://forums.unrealengine.com/t/metahuman-eyelashes-and-rt-shadows/251585
- Epic forums, lash cards at level of detail 0. https://forums.unrealengine.com/t/tutorial-how-to-enable-eyelash-hair-cards-for-metahumans/1925492
- Epic forums, lashes vanishing with distance. https://forums.unrealengine.com/t/eyebrows-eyelashes-of-metahuman-disappearing-at-camera-angles-and-distancest/1641739
- Karis, Physically Based Hair Shading in Unreal, SIGGRAPH 2016. https://blog.selfshadow.com/publications/s2016-shading-course/karis/s2016_pbs_epic_hair.pdf
- Kotaku on The Last of Us Part II's eyes. https://kotaku.com/so-much-work-went-into-the-last-of-us-part-iis-eyes-1845162613
- lisyarus, Exploring ways to mipmap alpha-tested textures. https://lisyarus.github.io/blog/posts/exploring-ways-to-mipmap-alpha-tested-textures.html
- Marschner and others, Light Scattering from Human Hair Fibers, 2003. https://cseweb.ucsd.edu/~henrik/papers/hair/
- McGuire and Bavoil, Weighted Blended Order-Independent Transparency, JCGT 2013. https://jcgt.org/published/0002/02/09/
- Naughty Dog at SIGGRAPH 2020, slides. https://www.naughtydog.com/blog/naughty_dog_at_siggraph_2020
- Reallusion, HD eyes and eyelashes. https://www.reallusion.com/Character-Creator/hd-eyes-eyelashes.html
- Reallusion, Eye occlusion shader. https://manual.reallusion.com/Character-Creator-4/Content/ENU/4.0/15_Digital_Human_Shader/Eyes/Digital-Human-Eye-Occlusion-Shader.htm
- Scheuermann, Hair Rendering and Shading, GDC 2004. https://web.engr.oregonstate.edu/~mjb/cs557/Projects/Papers/HairRendering.pdf
- Scheuermann, Practical Real-Time Hair Rendering and Shading, SIGGRAPH 2004. https://history.siggraph.org/wp-content/uploads/2022/12/2004-Talks-Scheuermann_Practical-Real-Time-Hair-Rendering-and-Shading.pdf
- Tafuri, Strand-based Hair Rendering in Frostbite, SIGGRAPH 2019. https://www.advances.realtimerendering.com/s2019/hair_presentation_final.pdf
- Unity, Digital Human package. https://github.com/Unity-Technologies/com.unity.demoteam.digital-human
- Unity, Enemies. https://unity.com/demos/enemies
- Unity, mipMapsPreserveCoverage. https://docs.unity3d.com/ScriptReference/TextureImporter-mipMapsPreserveCoverage.html
- Wikipedia, Alpha to coverage. https://en.wikipedia.org/wiki/Alpha_to_coverage
- Wyman and McGuire, Hashed Alpha Testing, I3D 2017. https://research.nvidia.com/sites/default/files/pubs/2017-02_Hashed-Alpha-Testing/Wyman2017Hashed.pdf
- Character creator pages for inZOI, Dragon's Dogma 2, Black Desert, The Sims 4 and Baldur's Gate 3 were read through game wikis and press: https://thegameswiki.com/inzoi/wiki/face-customization, https://www.videogamer.com/guides/dragons-dogma-2-character-creation-settings, https://www.naeu.playblackdesert.com/en-US/Wiki?wikiNo=5, https://www.curseforge.com/sims4/create-a-sim/eyelashes-part-1-2-and-3/install, https://forums.ea.com/blog/the-sims-game-info-hub-en/summary-of-updates-to-sims%E2%80%99-eye-blinking/13174182
