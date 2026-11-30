# Face texture generation, state of the art in late 2026

This note was researched on 2026-11-28 for kjk's head paint track, which is part C of the roadmap (`2026-11-19-head-roadmap.md`).
It asks how the best current work, in research and in shipped games, makes the whole texture of a character's face from a small set of controls.
It then says which of that work could help kjk's designer reach the look of KOTOR's 14 player heads.

The nine earlier notes on face paint are not repeated here.
They already cover pigment models (Jimenez 2010, Alotaibi and Smith 2017), the Basel, FLAME, AlbedoMM and FFHQ-UV colour models, Worley and Poisson pores, the measured pore and grain statistics, the Graham and Nagano microstructure scans, the Weiss graph wrinkles, lip and eye measurements, eye makeup in creators, painted facial hair and the detail-map options for kjk's renderer.
This note starts after them.
Where it touches the same ground, it says what is new.

Every claim carries a link.
"Read" means I read the page or the abstract myself.
"Search summary" means I only saw a search engine's summary of the page, so the claim is unconfirmed.
"Vendor claim" means the source is the company that sells or ships the thing.
A sentence with "I infer" or "probably" is my own reasoning and not a fact from a source.

## Terms used in this note

- **Albedo** is the colour of a surface with no lighting in it.
- **A UV texture** is an image laid over a mesh through a map from the surface to the flat picture.
- **Melanin** and **haemoglobin** are the two pigments that give skin most of its colour. Melanin is brown. Haemoglobin is red.
- **A power spectrum** says how much of an image's contrast sits at each size of detail. A smooth image has little power at small sizes.
- **A histogram** says how many pixels have each brightness.
- **Sliced Wasserstein distance** is a number that says how different two sets of values are. It is built by projecting both sets onto many random lines and comparing them one line at a time.
- **A signed distance field (SDF)** stores, for every pixel, the distance to the nearest edge of a shape. The distance is negative inside the shape.
- **A latent code** is the short list of numbers that a trained generator turns into an image.
- **LoRA** is a way to adapt a large trained model by training only a small set of extra weights.
- **KOTOR** here means the 14 player heads that kjk's paint targets.

## Summary

- **Nothing that learns from photographs or scans can ship in kjk, and none of it matches KOTOR's look.** The learned face models of 2025 and 2026 make photographic, high resolution skin. Their licences are non-commercial or unstated, and none of them has code that a Rust game could run. They are useful as reading, not as parts.
- **The most useful newer work is old and small.** Texture statistics matching, histogram-preserving blending, signed distance stamps and pigment separation are all cheap, all run in a shader, and all fit a slider. Their best use for kjk is to make the paint match KOTOR's own statistics.
- **The problem we have is a matching problem.** David finds our skin too wrinkly and our pores too big. Pushing the existing sliders does not reach KOTOR's look. That means the layers cannot make KOTOR's smooth, low contrast statistics, even at their extremes. The best fix is to measure KOTOR's statistics per face region and to fit the layers to them, as the inverse procedural material work of Shi and colleagues does.
- **Shipped creators almost all choose scanned or painted images and expose a few knobs.** MetaHuman, Dragon Age: The Veilguard and The Sims 4 pick from authored complexions. Baldur's Gate 3 is the one creator with a documented pigment-map shader. Almost nothing about the other creators' texture internals is public.
- **Our ranking, in short.** First comes statistics matching of the paint to KOTOR, with a spectral smoothness slider. Second comes pigment maps taken from KOTOR's own textures. Third comes a signed distance stamp layer for small sharp shapes. Fourth comes one age driver across all layers. Fifth comes a tiny-exemplar grain blend. Sixth comes regional gloss values. The last section gives the reasons and the risks.

## 1. Classic procedural layers

### What it is

A procedural face layer is a function of position on the head that returns a colour or a height change.
It is built from noise, from masks that follow regions of the face, and from distances to landmarks.
The earlier notes cover the pore, grain, fold, lip, eye and facial hair layers of kjk in depth.

### Best current results

- **A fully procedural skin generator from film work.** At SIGGRAPH 2024, Klintberg and Haapaoja presented a Houdini tool that generates skin textures with no scanned input. Its pores and wrinkles respond to the stretch and compression of the current animation frame. The page names no maps and no timings ([SIGGRAPH history entry, read](https://history.siggraph.org/?p=160660)).
- **A procedural skin material with published settings.** The VISAGE paper of November 2026 builds a procedural skin normal map to augment its training data. The pore layer is Perlin noise at scale 350. The wrinkle layer is Voronoi distance-to-edge texture with stretched coordinates. A low frequency Perlin layer at scale 5 adds soft unevenness. An age factor between 0 and 1 sets the wrinkle weight from 0.05 to 0.75 and the bump strength from 0.25 to 1.60. Five skin types map to a roughness between 0.65 (very dry) and 0.25 (oily) ([VISAGE, appendix B.1, read](https://arxiv.org/html/2611.04712)). The paper says the roughness is generated and not measured, so these numbers are a prior and not a measurement.
- **Open source slider precedent.** MB-Lab for Blender exposes skin melanin, hue, saturation, value, oil, bump, freckles, veins, subsurface amount and blush as sliders on a shader that mixes texture maps with procedural nodes ([MB-Lab Skin Editor docs, read](https://mb-lab-docs.readthedocs.io/en/latest/skin_editor.html)). I did not check the project's licence. It is useful as a list of slider names that other people already settled on.
- **Wrinkles from mesh tension.** A 2022 paper gathers wrinkle albedo and displacement from expression scans, keyed by how much each part of the mesh is stretched or squeezed. At synthesis time it produces wrinkles for expressions that were not in the scans ([arXiv 2210.03529, abstract read](https://arxiv.org/abs/2210.03529)). The abstract does not say whether it runs in real time.

### Cost and live use

All of these are cheap per pixel, and they run in a compute or fragment shader.
kjk already bakes its layers on the GPU, so this family needs nothing new.

### How it maps to sliders

Each layer has an amount, a size and a region.
The age factor in VISAGE shows a useful pattern.
One slider can set several layer amounts together, each through its own range.

### What it misses for kjk

Noise based layers have the statistics of noise.
KOTOR's textures were painted by hand at low resolution, so their statistics are different.
Procedural layers alone cannot be tuned to match them by eye.
That is the point of the next two sections.

## 2. Texture synthesis by example and statistics matching

### What it is

These methods make new texture from a small sample so that the new texture has the same statistics as the sample.
They are the bridge between a hand-painted look and a procedural one.

### Best current results

- **Random phase synthesis.** Galerne, Gousseau and Morel randomize the Fourier phase of a sample, which keeps its power spectrum and gives a new random microtexture of the same kind ([IPOL article, read from a search summary](https://ipol.im/pub/art/2011/ggm_rpn/article.pdf)). It copies the size of detail in a sample exactly, but not its shapes.
- **Histogram-preserving blending.** Heitz and Neyret turn texture values into a Gaussian distribution, blend three tiles with a variance-preserving blend, and turn the result back. This avoids the grey, washed out look of plain blending. The authors report it is more than 20 times faster than earlier procedural noise methods, with three texture fetches per pixel ([Heitz and Neyret 2018, search summary](https://hal.archives-ouvertes.fr/LJK/hal-01824773v1)).
- **A game-ready version.** Deliot and Heitz turned that method into a shader that works with only a lookup table and three samples per fragment. Unity's prototype was built for tileable stochastic textures, such as rust and bark, and is not under active development ([Unity blog, read](https://unity.com/blog/engine-platform/procedural-stochastic-texturing-in-unity)). Burley's later paper simplifies the preprocessing ([JCGT 2019, search summary](https://www.jcgt.org/published/0008/04/02/paper-lowres.pdf)).
- **A better loss for matching statistics.** Heitz and colleagues replace the usual Gram matrix loss with the sliced Wasserstein distance, because the Gram matrix captures only the main directions of the feature distribution ([CVPR 2021, search summary](https://arxiv.org/abs/2006.07229v4)). It needs a pretrained image network for its features.
- **Pyramid texture analysis of skin.** Tsumura and colleagues used Heeger and Bergen's pyramid method to change skin texture for aging and cosmetics ([SIGGRAPH 2003, search summary](https://www.mi.tj.chiba-u.jp/~tsumura/Tsumura/papers/siggraph2003.htm)).

### Cost and live use

Heitz and Neyret's blend is three fetches per pixel, so it is cheap enough for a live bake.
Random phase synthesis is one Fourier transform. A transform is not hard in Rust, and it can run once per head or once per slider change on the CPU.
Sliced Wasserstein fitting is an offline training step.

### How it maps to sliders

A spectrum is controlled by a few numbers.
The first is the slope, which says how fast power falls with detail size.
The second is the cut-off, which is the smallest size that appears.
The third is the total amount.
Those are three clean sliders, and they are the right control for "smoother skin", which is what David asked for.

### Sources of risk

A sample is needed for the by-example methods.
If the sample were cut from KOTOR's textures, shipping it is a rights question that I did not research.
I infer that kjk can read the player's own install at run time, but that is a decision for the maintainer.
The spectrum method needs no sample at run time, because three numbers per region are enough.

## 3. Pigment models and skin tone

### What it is

Skin colour is made from the amounts of melanin and haemoglobin, plus smaller terms.
The earlier note gives the physics.
This section adds ways to get the pigment maps and how a shipped game uses them.

### Best current results

- **Separating pigments from a photo.** Tsumura and colleagues remove shading with a colour vector analysis in the optical density domain, and then use independent component analysis to pull a haemoglobin map and a melanin map out of the shading-free image. Their synthesized changes from tanning and alcohol matched real photographs ([SIGGRAPH 2003, search summary](https://www.mi.tj.chiba-u.jp/~tsumura/Tsumura/papers/siggraph2003.htm)). The same group later controlled the melanin texture over a continuous range using the melanin map.
- **Pigment maps in production research.** Ubisoft LaForge's head generator takes a single melanin scalar from the artist for skin tone, and it was trained on artist-curated melanin and haemoglobin maps from a commercial tool, with 892 light-stage scans ([arXiv 2505.04387, read](https://arxiv.org/html/2505.04387v1)).
- **Pigment maps in a shipped game.** Baldur's Gate 3's skin shader blends four maps: haemoglobin, melanin, vein and yellowing. Larian's lead character artist says it replaced a "multiply color" approach that handled fair and deep skin badly ([80.lv interview, read, vendor claim](https://80.lv/articles/creating-characters-for-baldur-s-gate-3/)). The same interview lists an ID mask, an RGB mask, a skin colour and a gradient map as the four customization methods.
- **Skin colour sliders as the vendors name them.** MetaHuman uses a two-axis skin tone picker (U and V), a roughness slider, and freckle and accent controls ([MetaHuman skin material tools, read, vendor documentation](https://dev.epicgames.com/documentation/metahuman/skin-material-tools?lang=en-US)).

### Cost and live use

A per-pixel pigment mix is a lookup. It is trivial live.
The ICA step is offline.

### How it maps to sliders

Two pigment amounts give the tone.
A third axis for yellowing and a fourth for veins give the finer variation Larian uses.
All four are sliders, and none needs a texture the player picks.

### What it adds for kjk

The roadmap already chose pigments for the base tone (decision 26).
What is new is the offline step.
If the 14 KOTOR textures are separated into melanin and haemoglobin maps with Tsumura's method, then the paint can be fitted in pigment space.
I infer this is easier to fit than raw colour, because each slider then moves one pigment.

## 4. Inverse procedural fitting

### What it is

The method turns a picture of a material into a procedural graph with the right parameters.
It is the technique that answers "our sliders cannot reach KOTOR's look".

### Best current results

MATch (Shi and colleagues, SIGGRAPH Asia 2020) makes procedural material graphs differentiable.
It picks the best of 88 graphs for a photo, and then adjusts the graph's parameters by gradient descent until a style loss between the render and the photo is small ([MATch project page, search summary](https://match.csail.mit.edu/)).
I found no 2025 or 2026 work that does this for faces.
I infer the method carries over, because kjk's paint is a graph of layers with numeric settings.

### Cost and live use

The fitting is offline.
It only produces numbers.
At run time the game uses the fitted defaults and ranges as before.

### How it maps to sliders

The fit tells us two things.
First, it gives the best setting of every slider for each KOTOR head.
Second, it shows which statistics no setting can reach.
That second result is the one that decides whether a new layer is needed.

### Risk

A gradient needs differentiable layers.
kjk's layers are in Rust and WGSL, so a gradient-free search, such as a few thousand evaluations per head, is the practical choice.
I did not measure that cost.

## 5. Parametric learned texture models

### What it is

These are statistical or generative models that make a face texture from a short code, usually with labels such as age, gender and ethnicity.

### Best current results

- **A GAN distilled from diffusion output.** The 2025 paper "Bringing Diversity from Diffusion Models to Semantic-Guided Face Asset Generation" builds about 44,000 textured faces from Stable Diffusion portraits, normalizes them to albedo, and trains a StyleGAN2 based generator that takes age, gender, ethnicity and a random code. The base geometry and albedo take 0.014 seconds per face, and a full asset with a 4K albedo, specular and displacement takes under 3 minutes on one A6000 GPU. The paper releases no code or model and states no licence for the dataset ([arXiv 2504.15259, read](https://arxiv.org/html/2504.15259v2)). The authors' own limits are a small 200-person scan target for albedo and bias inherited from the diffusion model.
- **An artist-controllable head generator.** Ubisoft LaForge, York University and the Vector Institute generate head geometry and PBR textures. Textures come from a StyleGAN2 generator conditioned on the geometry code. The artist controls skin tone through one melanin scalar and edits wrinkles and facial hair on one high frequency map with ordinary image tools. Models train at 256 and 512 pixels, and a super-resolution network raises the output to 4096 pixels. A head takes about 3 minutes. The paper mentions no code. Its stated limits are unnatural wrinkles and folds in some subjects, correlated factors in the latent space and a small artist-curated tone dataset ([arXiv 2505.04387, read](https://arxiv.org/html/2505.04387v1)).
- **The older morphable colour models.** AlbedoMM, the Basel colour model, the FLAME texture space and FFHQ-UV are in the earlier note. Their licences remain the barrier ([earlier note, this repo](2026-11-19-procedural-face-paint.md)).

### Cost and live use

Even the fastest is a GAN with millions of weights.
A small network in Rust is possible, because the Burn framework has a wgpu backend that runs on Vulkan, Metal, DirectX and WebGPU and imports ONNX models ([Burn docs, search summary](https://docs.rs/crate/burn/latest)).
I did not find any shipped game that runs a neural face texture generator in the player's session.

### How it maps to sliders

The slider is a direction in the latent space.
Latent directions are entangled, as the Ubisoft authors admit.
The repo rule that every slider's movement comes from an artist shape or David's words, and not from a model's invention, rules this out by itself.

### Verdict

None of these suits kjk.
They make photographic skin, and KOTOR is not photographic.
Their rights are unclear.
The one thing worth taking is the control design of the Ubisoft paper: one melanin number, and one editable high frequency map.

## 6. Diffusion based UV texture generation

### What it is

A diffusion model makes the UV texture, often with a mesh or an image as a condition.

### Best current results

- **FaceRiff (SIGGRAPH Asia 2026).** It adapts SDXL with LoRA adapters and uses UV normal maps as conditioning, so that one model gives a mesh, an albedo and a displacement map from a text prompt. It trained on 2,049 scans of about 350 people on one GPU, updating under 3% of the backbone weights. The authors report lighting-free albedo and pore-scale displacement, and a blind study with 45 industry professionals that preferred it over DreamFace. No code is linked, and the paper is under CC BY-NC-ND 4.0 ([arXiv 2611.21867, abstract read](https://arxiv.org/abs/2611.21867)). That licence covers the paper, not an implementation.
- **DreamFace (SIGGRAPH 2023).** It combines a generic latent diffusion model with a texture diffusion model in UV space and optimizes displacement and normals with score distillation sampling ([arXiv 2304.03117, abstract read](https://arxiv.org/abs/2304.03117)). Whether code is released was not stated on the page.
- **VISAGE (November 2026).** A diffusion model with 7.2 million parameters predicts per-vertex albedo and roughness on any head mesh, with no UV map. It cut the FID on the NPHM set by 42.7% against the strongest baseline. Speed and code are not stated ([arXiv 2611.04712, abstract read](https://arxiv.org/abs/2611.04712)).
- **Others, from search summaries only.** AvatarTex (arXiv 2511.06721) fills the missing part of a single-image UV texture. PromptAvatar (arXiv 2603.04307) uses separate texture and geometry diffusion models and reports under 10 seconds per avatar. UltrAvatar (CVPR 2024) fine-tunes diffusion on UV diffuse maps ([search summaries](https://arxiv.org/pdf/2401.11078)). The earlier note covers UV-IDM, Relightify and FreeUV.
- **Texture sliders from text.** TexSliders defines an edit direction from short text prompts in CLIP image embedding space and projects it to keep the texture's identity and tileability ([arXiv 2405.00672, search summary](https://arxiv.org/abs/2405.00672)). It is the closest research match to "texture sliders", and it is built on general materials and not on faces.

### Cost and live use

Every item needs a diffusion model.
The cheapest quoted figure is "under 10 seconds" from a search summary.
None runs in a game session in Rust.
None is trained on KOTOR-style textures, and all produce more detail than KOTOR has.

### How it maps to sliders

Text, an image or a latent code.
Not a named, bounded slider.

### Verdict

Use them as papers to read, not as parts.
One narrow use is offline, as a source of reference pictures for what a wrinkle or a makeup style looks like.
That use would not touch the shipped game.

## 7. Neural texture spaces and runtime decoders

### What it is

A texture is stored as a small latent grid and a small network, and each pixel is decoded when it is sampled.

### Best current results

NVIDIA's RTX Neural Texture Compression stores all maps of a material together, up to 16 channels.
For a 2K material with albedo, normal, roughness, metalness and occlusion, the README gives 2.5 MB on disk against 12 MB for block compression, with PSNR of 40 to 50 dB for many materials.
Each texel needs a small MLP run, which the README calls significantly more expensive than a typical pixel shader and "very slow" on minimum-spec hardware.
The fast path uses cooperative vector extensions, and the DirectX 12 path says not to ship products using it.
The Vulkan paths and the non-cooperative DirectX 12 paths are said to be fine to ship ([RTXNTC README, read, vendor documentation](https://raw.githubusercontent.com/NVIDIA-RTX/RTXNTC/main/README.md)).

### Verdict for kjk

It compresses textures that already exist.
It does not generate a face.
kjk's face texture is 2,048 pixels at most and is baked once, so memory is not the problem.
I recommend nothing here.

## 8. Wrinkles and age

### What it is

Age needs wrinkle lines, pore elongation and a change of tone.
The earlier notes treat folds and wrinkles as two things (roadmap decision 54).

### Best current results

- **Age as a blend of images in shipped games.** MetaHuman's face texture index "sets wrinkle density and appearance on the face" and can be narrowed by a filter on wrinkle density, stubble, freckles and moles ([MetaHuman skin tools, read](https://dev.epicgames.com/documentation/metahuman/skin-material-tools?lang=en-US)). The earlier note records the same for Skyrim and Baldur's Gate 3.
- **Age as several weights from one factor.** VISAGE's age factor drives wrinkle weight and bump strength together (section 1).
- **Strain driven detail.** Klintberg and Haapaoja and the 2022 mesh-tension paper both key detail to how much the surface is stretched (sections 1 and 8). The earlier note already has Nagano's measurement of microstructure under stretch.
- **Learned aging of 3D faces.** I only saw search summaries of 3D-STD (arXiv 2312.16881), which splits shape and texture for lifespan aging. I did not read it ([search summary](https://arxiv.org/pdf/2312.16881)).

### What it means for "too wrinkly"

The Ubisoft authors report unnatural wrinkles and folds as the failure of their learned model.
VISAGE's bump range starts at 0.25 and wrinkle weight at 0.05, so even an age of zero has some detail there.
I infer that our default is too wrinkly because the wrinkle layer sits at a fixed strength, and not because the layer is wrong.
A matching step against KOTOR (section 2) would show this with numbers.

## 9. Roughness, specular and subsurface colour

### What it is

These are the maps that make skin shine or look soft under light.

### Best current results

- **A measured base for specular statistics.** Weyrich and colleagues measured geometry, reflectance and scattering of 149 people of different age, gender and race, split the data into an analytic reflectance function, a diffuse albedo map and a diffuse subsurface term, and report that the parameters vary with age, gender, skin type and sweat or makeup ([Harvard VCG page, search summary](https://vcg.seas.harvard.edu/publications/20060730-analysis-of-human-faces-using-a-measurement-based-skin-reflectance-model); [MERL copy](https://www.merl.com/publications/docs/TR2006-071.pdf)). I could not open the PDF in full, so I did not extract the regional numbers.
- **MetaHuman's map set.** The baked face has base colour, a packed specular, roughness, metallic and fuzz map, a normal map, a 512 by 512 scatter map and a 256 by 256 normal for distant levels ([MetaHuman materials and textures, read, vendor documentation](https://dev.epicgames.com/documentation/metahuman/metahuman-materials-and-textures)). All adjustments are exposed as global material values.
- **Roughness from skin type.** VISAGE maps five skin types to a roughness between 0.65 and 0.25 (section 1).
- **kjk's own plan.** The detail map note in this repo recommends a gloss mask in the colour texture's alpha channel and a highlight from the area lights, with no extra texture ([`2026-11-20-head-detail-maps.md`](2026-11-20-head-detail-maps.md)).

### How it maps to sliders

Oil and dryness is one slider, as in MB-Lab's "Skin Oil" and MetaHuman's "Roughness".
The regional pattern (shiny forehead and nose, matte cheek) would be fixed, with the slider scaling it.

### Subsurface colour

KOTOR has no subsurface shading, so the red glow of lit skin has to be in the colour.
The roadmap already has a note on this question ("the skin's colour under light").
I found no new source that changes it.

## 10. Lips, eye area, makeup, tattoos and blemishes

### Lips, eye area and brows

The earlier notes cover these in depth.
I found no newer primary work on procedural lips or eye sockets.
Dragon Age: The Veilguard lists more than 30 makeup options with intensity and colour, and that is the control design that the earlier note already has ([Game Informer, search summary](https://gameinformer.com/exclusive/2024/06/13/a-deep-dive-into-dragon-age-the-veilguards-expansive-character-creator)).

### Makeup transfer

AvatarMakeup (July 2025) transfers makeup from one reference photo to a FLAME-bound avatar by averaging diffusion outputs into a global 256 by 256 UV makeup map, and then refining it. It needs an optimization run per avatar, and the authors say the map's resolution limits fine detail ([arXiv 2507.02419, read](https://arxiv.org/html/2507.02419v2)). No licence for code is stated.
I infer that this is the wrong direction for kjk.
The fixed layer stack with colour, amount and one shape slider from the earlier eye makeup note is simpler and gives bounded sliders.

### Small sharp shapes

Valve's signed distance field method stores a distance field made from a high resolution shape in a low resolution texture. A plain alpha test then gives sharp edges when it is magnified, and screen-space derivatives give antialiasing ([Green, SIGGRAPH 2007, search summary](https://cdn.akamai.steamstatic.com/apps/valve/2007/SIGGRAPH2007_AlphaTestedMagnification.pdf)).
This suits tattoos, scars, moles, lip lines and small marks.
It also suits makeup shapes whose edge must stay sharp, such as a liner wing.
A 64 by 64 field can draw such a shape at any size on a 2,048 pixel face.
That addresses the finding in the project notes that the existing paint cannot make small sharp shapes.

### Freckles and blemishes

MetaHuman's freckles have four sliders (density, strength, saturation and tone shift), and they work only after a freckle pattern is chosen. The accents have redness, saturation and lightness and are always symmetrical ([MetaHuman skin tools, read](https://dev.epicgames.com/documentation/metahuman/skin-material-tools?lang=en-US)).
MB-Lab's freckles are procedural with a texture mask limiting their coverage ([MB-Lab docs, read](https://mb-lab-docs.readthedocs.io/en/latest/skin_editor.html)).
Nothing newer than the earlier notes changes the advice.

## 11. How shipped game character creators do it

The earlier note has a table of the games. This table adds what is new and says what stays unknown.

| Game or tool | What the player controls | What is known of the texture method | Source |
|---|---|---|---|
| MetaHuman Creator (Unreal Engine) | Skin tone picker, face texture index with a filter on wrinkles, stubble, freckles and moles, roughness, freckle sliders, accent redness | The albedo is synthesized in the cloud by a "texture synthesizer" that takes a skin UV and a high frequency map index. Normal and cavity maps are assigned directly. The algorithm is not published, and the API pages do not say if it is neural | [Skin tools](https://dev.epicgames.com/documentation/metahuman/skin-material-tools?lang=en-US), [synthesizer API, search summary](https://dev.epicgames.com/documentation/en-us/unreal-engine/API/Plugins/MetaHumanCoreTechLib/FMetaHumanFaceTextureSynthesizer) |
| Baldur's Gate 3 | Presets for faces, skin colour, freckles, makeup, tattoos, scars | Four pigment maps blended in one shader, ID and RGB masks for colour, shared head UVs stretched at the nose and eyes. Larian chose presets and no face sliders because small changes made faces look bland | [80.lv](https://80.lv/articles/creating-characters-for-baldur-s-gate-3/), [Game Developer](https://gamedeveloper.com/art/building-an-inclusive-character-creator-for-the-fantasy-world-of-baldur-s-gate-3), vendor claims |
| Dragon Age: The Veilguard | Complexions, undertones, melanin, more than 30 makeup options, scars, tattoos | Not published. BioWare's public technical talk is about hair, not skin | [Game Informer](https://gameinformer.com/exclusive/2024/06/13/a-deep-dive-into-dragon-age-the-veilguards-expansive-character-creator), [Microsoft developer article](https://developer.microsoft.com/en-us/games/articles/2024/12/bioware-dragon-age-the-veilguard-strand-hair-technology/), both search summaries |
| inZOI | Colour pickers, intensity sliders for makeup with gloss and colour wheel, freckles and beauty marks in the blush menu. A text-to-texture tool makes clothing patterns | Not published. A guide says it is built on MetaHuman technology in Unreal Engine 5. Krafton says its texture generation uses models trained on company-owned and copyright-free assets. I found no GDC talk | [PC Gamer, search summary](https://www.pcgamer.com/games/life-sim/inzoi-character-studio-tips), secondary, and Krafton's statement as reported there, a vendor claim |
| The Sims 4 and Project Rene | Sims 4 has 35 skin tones. EA's Project Rene playtests so far had no character creator | Nothing public on the Project Rene skin method. EA says character customization has not been shared | [EA, Project Rene playtesting](https://www.ea.com/en-gb/news/project-rene-playtesting-the-next-generation-of-the-sims), search summary |
| Black Desert | Skin colour and shine, eyeliner, blush, lips, brows, tattoos with placement and opacity | Not published. A guide gives a 0 to 100 matte-to-radiant scale, which I could not confirm | [Official wiki](https://www.naeu.playblackdesert.com/Wiki?wikiNo=5), [search summary](https://www.gamepressure.com/blackdesert/character-creation/z18711) |
| Cyberpunk 2077 | Skin tone, skin type, blemishes, makeup, freckles, tattoos | The earlier note records one set of albedo textures per complexion, and makeup and tattoos as separate head meshes, from a modding wiki. I found no CD Projekt talk on the creator | [Redmodding wiki](https://wiki.redmodding.org/cyberpunk-2077-modding/for-mod-creators/references-lists-and-overviews/cheat-sheet-head), secondary |

What I infer from this table.
- Every creator I could check chooses authored images and lets the player scale or switch them.
- Only Baldur's Gate 3 has a documented pigment shader, and its own artist calls it one of the most advanced shaders in the game.
- Nobody publishes the blend maths. A kjk design would have to be its own.
- No shipped creator generates face texture with a learned model while the player plays.
- Larian's shared-UV note is useful to us. The nose and eye regions needed more texture area, which matches the roadmap's finding about our own layout.

## 12. What this means for kjk

The ideas are ranked by how much I expect each to close the gap to KOTOR, per unit of work and risk.

### 1. Fit the paint to KOTOR's statistics, per face region, with a smoothness control

**What it is.** Measure each KOTOR head's texture in a few regions (forehead, cheek, nose, chin, lips, eye socket). For each region, record the power spectrum, the brightness histogram and the contrast of the colour channels. Then fit the settings of each paint layer so that kjk's output matches those numbers, using the search idea of MATch with a gradient-free optimizer.

**Why.** The problem David describes is that no setting of the current sliders reaches KOTOR's look. This method answers whether that is a range problem or a missing-layer problem. It also yields the defaults.

**What it replaces or adds.** It adds an offline fitting tool in Rust and a measurement report. It also adds a spectral smoothness control to the grain and pore layers, with three sliders for slope, smallest detail size and amount. It replaces hand-set defaults.

**Risks.** The measures need proving on the 14 targets first, as the roadmap's rule on measures says. KOTOR's texture has baked shading and compression noise in it, so the spectrum has to be taken after removing the baked light. The fit may show that KOTOR's grain is not stationary noise, in which case a new layer is required.

### 2. Pigment maps cut from KOTOR's own textures

**What it is.** Separate each of the 14 targets into a melanin map and a haemoglobin map with Tsumura's optical density and independent component method. Use the maps as the target for the base tone and the regional tints, and add Baldur's Gate 3's yellowing and vein maps as the third and fourth axes.

**Why.** Each slider then moves one pigment, and the fit in idea 1 gets easier. Larian and Ubisoft both ship or study a pigment pipeline, which lowers the doubt about the approach.

**What it replaces or adds.** It adds an offline analysis step. It changes the base tone fit from raw colour to pigment amounts.

**Risks.** KOTOR's textures are painted, not photographed. The method assumes real skin optics, so the separated maps may not be clean. I infer this and did not test it. The fix is to test on one head first and view the maps in viewer 2.

### 3. A signed distance stamp layer for small sharp shapes

**What it is.** A small library of shape fields, each 64 by 64 pixels or smaller. The paint places them on the face by 3D position, size and angle, and draws them with a sharp edge. They serve tattoos, scars, moles, beauty marks, lip lines and liner wings.

**Why.** The project notes say the paint needs small sharp shapes and cannot make them now. The method is from 2007, costs one texture fetch, and works in a compute shader.

**What it replaces or adds.** It adds a decal-like layer (roadmap layer 7). It can replace hand-drawn stencils.

**Risks.** Someone has to author the shape fields, and the repo's rule on slider authoring says the shapes must come from an artist or from David's words. The shape sets are bounded, so the sliders choose among them.

### 4. One age driver for several layers, with joint ranges

**What it is.** A single age slider sets the wrinkle weight, the bump strength, the pore elongation, the under-eye darkness and the skin tone shift together. Each layer has its own range, as VISAGE's age factor does for wrinkle weight (0.05 to 0.75) and bump (0.25 to 1.6). The folds stay independent of age, as decision 54 says.

**Why.** MetaHuman and the Bethesda games control age through one choice. The player wants one "older or younger" control, and it keeps the layers consistent.

**What it replaces or adds.** It adds a driver on top of the existing layers. It does not add new layers.

**Risks.** The numbers from VISAGE belong to a normal map for training data, not to KOTOR's low contrast textures, so the ranges need fitting (idea 1). The age slider must not invent wrinkle movement by eye.

### 5. A histogram-preserving grain blend

**What it is.** Cover the face with a small grain tile and blend three shifted copies with Heitz and Neyret's operator, so that large areas do not repeat and the contrast does not wash out.

**Why.** It is cheap and may give a more hand-painted look than noise. It is the only family here that produces structure that noise does not.

**What it replaces or adds.** It could replace the two octaves of Perlin grain that the pore note found.

**Risks.** It needs a tile. If the tile comes from KOTOR's textures, shipping it is a rights question. If the tile comes from our own pore layer, the gain over the pore layer is small. I would only build it after idea 1 shows what the grain needs.

### 6. Regional gloss values

**What it is.** A fixed regional pattern for the gloss mask (more on the forehead and nose, less on the cheeks), scaled by an oil slider, with the actual numbers taken from Weyrich and colleagues' measured statistics.

**Why.** It makes the lighting plan of the detail map note concrete.

**What it replaces or adds.** It adds numbers to a layer that is already planned.

**Risks.** I did not extract Weyrich's regional numbers. KOTOR's lighting has no specular on most heads, so the gain may be small.

### Not recommended

- **Learned or diffusion face texture generators.** They make photographic skin and have non-commercial or unstated licences, and none has code that kjk could run. The sliders would be latent directions, which the repo does not allow.
- **Neural texture compression and run-time neural decoders.** They solve a memory problem we do not have, and the fast path depends on one vendor's extensions.
- **Text-driven texture sliders such as TexSliders.** The directions come from a model and not from an artist, and the method is built for general materials.

### What I could not confirm

- **MetaHuman's synthesizer.** Epic's documentation names the class and the high frequency index. It does not say what the algorithm is.
- **Weyrich's regional specular numbers.** The PDF was too large for my fetch tool, so I only read search summaries.
- **The licences of FaceRiff, Ubisoft's head generator and the 2025 GAN paper.** I read only the paper pages. Their code and data terms are not stated.
- **inZOI, The Sims 4, Project Rene and Black Desert internals.** No primary technical source exists that I could find.
- **Search summaries.** The claims marked "search summary" are not yet checked against the papers.
