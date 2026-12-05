# Procedural skin that reads as skin

Date: 2026-11-28.
This note asks how to build a procedural face texture that looks like real skin to a viewer.
It does not ask how to match any particular game.
An earlier run on 2026-11-28 (`2026-11-28-face-texture-sota.md`) drifted into matching KOTOR's statistics, so this note leaves that framing out on purpose.

## How to read the source marks

- **(read)** means I opened the page or the PDF myself and read the passage I cite.
- **(search summary)** means I only saw a search engine's summary of the page, so treat the claim as unconfirmed.
- **(abstract)** means I read only the abstract or the listing of the work.
- **(inference)** means the sentence is my own reasoning and no source states it.
- **(proposal)** means the sentence is a design suggestion for kjk.

Papers I downloaded and read as text are in `/private/tmp/claude-501/-Users-david-perso-kjk/7eb0bf3a-5618-4049-821b-39e5248ed085/scratchpad/dl/`.

## Terms

- **Albedo** is the colour of the skin with no lighting in it.
- **A normal map** stores the direction the surface faces at each pixel.
- **A cavity map** is a greyscale map that is dark inside small dents such as pores and creases.
- **A pore** is the visible opening of a hair follicle or a sweat gland.
- **A furrow** is a fine groove in the skin. The fine furrows between pores form a network.
- **Langer lines** are the directions of skin tension that Karl Langer found on cadavers. **Relaxed skin tension lines** are the same idea measured on living people by Borges.
- **Worley noise** (also called cellular or Voronoi noise) gives, at each point, the distance to the nearest of many scattered feature points. F1 is the distance to the nearest point and F2 is the distance to the second nearest point.
- **Subsurface scattering** is light that enters the skin, spreads inside it, and leaves a short distance away from where it entered.
- **Melanin** is the brown pigment of skin. **Haemoglobin** is the red pigment of blood.
- **A flow field** is a direction stored at each point of the skin. Here it says which way the fine furrows run.

## Summary

- **Skin reads as skin because of a few large effects, and pores are only one of them.** The large effects are the colour zones of the face, the soft colour variation inside each zone, the way light spreads inside the skin, and the shine that differs by region. Pores and fine furrows matter, but only when the viewer is close.
- **The colour zones come from what lies under the skin.** Blood vessels make some areas red. Bone close to the surface makes other areas yellow. Veins and thin skin make the eye corners, the eye sockets and the shaved beard area blue or purple. Artists paint these zones first and let them show through the skin colour on top ([3D Artist's Handbook, read](https://sidney-eliot.github.io/3d-artists-handbook/texturing/skin-texturing), [001AGT tutorial on 80.lv, read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)).
- **Pores are not round dots, and the fine furrows connect them.** Micro wrinkles begin and end at pores, and they run along the skin's tension direction ([Weiss et al. 2023, read](https://studios.disneyresearch.com/app/uploads/2023/07/GraphBasedSynthesisForSkinMicroWrinkles.pdf)). A texture with round pores on isotropic noise does not look like skin.
- **Paint cannot make light scatter and cannot make a glint.** The soft look of skin comes from subsurface scattering in the renderer ([GPU Gems 3, chapter 14, read](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-14-advanced-techniques-realistic-real-time-skin)). The sparkling glints of skin come from microscopic bumps that a normal map must carry ([Graham et al. 2013, read](https://vgl.ict.usc.edu/Research/Microgeometry/Measurement_Based_Synthesis_of_Facial_Microgeometry.pdf)). Paint can only suggest both.
- **The research methods split into three families.** The first copies detail from measured exemplars (Graham 2013). The second simulates a pore and furrow graph (Weiss 2023 and the Weta patent). The third builds a few layers of noise and masks by hand (Substance, Blender, Houdini tools). Only the third family is cheap enough to run per pixel in a compute shader, and the second can be approximated by it.
- **Artists build a face in a fixed order.** They paint the subdermal colours, then the skin colour, then the fine detail, then the roughness and scattering maps, then the imperfections ([Pluralsight, read](https://www.pluralsight.com/resources/blog/software-development/texturing-realistic-skin-tips-techniques-painting-believable-skin), [001AGT, read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)). This order maps well onto a layer stack with sliders.
- **The proposed kjk stack has twelve layers.** It starts with pigment and colour zones, adds mottling, then a flow-stretched pore and furrow network, and then roughness and cavity companions. Facial hair, makeup and blemishes go on top. The last section lists every layer with its technique and its sliders.

## Where the earlier notes fall short of "looks like skin"

I skimmed the section headings and summaries of the earlier notes and did not reread them in full.

- `2026-11-19-procedural-skin-detail.md` and `2026-11-20-pores-and-grain.md` cover pores, grain and furrows in depth. They already conclude that pores and furrows form one network that is stretched along the flow. This note adopts that conclusion and does not repeat it.
- Those two notes treat the problem as detail geometry painted into colour. They say little about the colour structure of a face, which is the first thing a viewer reads.
- `2026-11-20-head-detail-maps.md` covers normal, cavity and gloss maps for the KOTOR renderer. It does not say which map matters at which viewing distance.
- `2026-11-19-procedural-face-paint.md` and the roadmap list "skin tone with broad regional tints" as one layer. No note says which zones are red, yellow or blue, or how to build the soft blotchy variation inside a zone.
- `2026-11-28-face-texture-sota.md` ranks ideas by how well they match KOTOR's statistics. That ranking says little about what makes skin look real.

## What makes skin read as skin

### Colour comes from layers under the surface

The 3D Artist's Handbook describes the skin as painted over a subdermal layer.
The subdermal layer holds the colour of blood, bone and veins.
The handbook paints it in this order: dark blood red first, then yellow (with white on the forehead), then blue and purple used "very lightly and sparingly".
It says the subdermal colours should stay slightly visible under the skin colour ([3D Artist's Handbook, read](https://sidney-eliot.github.io/3d-artists-handbook/texturing/skin-texturing)).
The Pluralsight article agrees that the subdermal layer holds veins and blood, should be very faint, and may only show in some areas ([Pluralsight, read](https://www.pluralsight.com/resources/blog/software-development/texturing-realistic-skin-tips-techniques-painting-believable-skin)).

Two sources name the colour zones of a face.

| Zone | Colour | Source |
|---|---|---|
| Centre of the face and areas with strong blood flow | Reddish | 001AGT, read |
| Upper face, near bone | Yellowish | 001AGT, read |
| Eye corners, nose, lips | Blueish or purplish | 001AGT, read |
| Eye circles and the corner of the nose | Darker red | 001AGT, read |
| Small areas very close to bone | Greenish | 001AGT, read |
| Forehead, around the eyes, nose bridge, chin, part of the jawline, earlobes | Yellower, because the bone is close | Handbook, read |
| Under the eyes (both sexes), the whole lower jaw (men), around the mouth (women) | Bluer, from veins | Handbook, read |
| Centre of the lips, a small blob under the eyes | Purple accents | Handbook, read |

The sources for this table are [the 001AGT tutorial on 80.lv](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters) and [the 3D Artist's Handbook](https://sidney-eliot.github.io/3d-artists-handbook/texturing/skin-texturing).

Reallusion's Skin Gen splits the redness into three layers.
The upper face layer covers the forehead, the upper eyelids and the nose tip.
The mid face layer covers the nose wings, the cheeks and the upper eyelids.
The lower face layer covers the chin, the philtrum, the ears and the neck.
Each layer has its own colour, opacity, blur, expansion and contrast, and all three share one redness mask ([Reallusion manual, read](https://manual.reallusion.com/Character-Creator-5/Content/ENU/5.0/05-HD-Character/Blending-Redness-to-Face.htm)).
The manual's example colours are `#A52D1D` and `#7F3E68`, which are a red and a purple.

One measured result needs a caveat.
A colorimeter study of four ethnic groups found that, among the forehead, cheek, back of hand and inner arm, the forehead has the highest redness value (a\*) and the inner arm the lowest.
The same study found that facial redness is almost the same across the four groups, and that differences between people are mostly in yellowness (b\*) ([Xiao et al. 2017, read](https://eprints.whiterose.ac.uk/id/eprint/100718/7/Xiao_et_al-2017-Skin_Research_and_Technology.pdf)).
The study measures the mean colour of one spot, and artists paint local blushing on the cheeks and nose.
So the two do not contradict each other, but the measurement does not support a rule that "cheeks are the reddest zone" as an average.
I found no study that measured forehead, cheek, nose, chin and ear in one population ([search summary](https://pmc.ncbi.nlm.nih.gov/articles/PMC5664382/table/tab3)).
The zone table above therefore comes from artists' practice and not from measurement (inference).

### Colour varies softly inside every zone

The 001AGT tutorial puts a "BnW Spots 1" procedural texture on a fill layer over each colour mask, multiplies it in, and adjusts its intensity and density.
This breaks up each colour zone so that it is not a smooth gradient ([001AGT, read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)).
That is the practical meaning of mottling in an artist's workflow.
A painted mask sets where a colour lives, and a noise sets how unevenly it sits there.

The pigment model behind these colours is old and well tested.
Tsumura and colleagues showed in 1999 that the colour variation of a face photograph can be explained by two pigments, melanin and haemoglobin, whose amounts vary independently across the face.
They also showed that changing the two amounts re-synthesises believable faces ([Tsumura et al. 1999, search summary](https://www.mi.tj.chiba-u.jp/~tsumura/Tsumura/papers/JOSA99_ICA.htm)).
This supports building the base tone from a melanin amount and a haemoglobin amount, which the roadmap already does.

### Pores and furrows

Dermatology and graphics research agree on the structure.
Pores are the nodes of a network, and the fine furrows are the links between neighbouring pores.
Weiss et al. say that micro wrinkles "begin and end at pore locations" and that the skin's flow lines set the preferred direction ([Weiss et al. 2023, read](https://studios.disneyresearch.com/app/uploads/2023/07/GraphBasedSynthesisForSkinMicroWrinkles.pdf)).
The earlier notes give the measured spacing, size and elongation of pores by face region, so I do not repeat those numbers.

Skin tension lines matter for the direction.
Langer found his lines on cadavers, and Borges later showed that relaxed skin tension lines in living people differ from them.
On the face the two sets often run at right angles to each other ([search summary of Wikipedia and DermNet](https://en.wikipedia.org/wiki/Relaxed_skin_tension_lines)).
Wrinkle lines (Kraissl lines) do not always follow tension lines, particularly on the chin, the nose bridge and beside the eyes ([search summary](https://en.wikipedia.org/wiki/Skin_line)).
Weiss et al. model the direction with an orientation probability P[θ; v] at each node, and they estimate the primary flow from a coarse displacement map by taking 128 by 128 pixel crops and high-pass filtering them with a Gaussian of σ = 1 pixel ([Weiss et al. 2023, read](https://studios.disneyresearch.com/app/uploads/2023/07/GraphBasedSynthesisForSkinMicroWrinkles.pdf)).
For a game character a hand-authored flow field is enough (proposal).
It would run roughly horizontally across the forehead, in arcs around the eyes, and obliquely down the cheeks.
I could not find a primary source that states those directions for each region, so the field's shape must be checked against reference photographs (inference).

### What each map contributes

| Map | What it carries | What it cannot carry |
|---|---|---|
| Albedo | Colour zones, mottling, pore darkening, freckles, hair, makeup | Highlights that move with the light |
| Normal | The shape of pores and furrows, and the glints they cause | Colour |
| Cavity | Darkening inside pores and creases, which gives depth when the light is flat | Direction of light |
| Roughness (or specular) | Where the skin is shiny, such as the nose, the forehead and the lips | Fine detail, if it is too low in resolution |
| Subsurface or scatter | Softness, the red glow at thin parts such as ears and nostrils | Surface texture |

MetaHuman shows how a shipped pipeline splits these maps.
Its baked face has a base colour map that already contains skin accents, makeup and freckles.
It has a combined specular, roughness, metallic and fuzz map, a base normal map, and a small 256 by 256 normal map for distant levels of detail.
Its scatter map is baked at only 512 by 512, which tells us that scattering needs little resolution ([MetaHuman materials and textures, read](https://dev.epicgames.com/documentation/metahuman/metahuman-materials-and-textures)).

### Which matters at which distance

This part is my inference from the sources and from pixel sizes.

- **Far away (the face is about 100 pixels tall or less).** The viewer reads the value structure of the face. The dark eye sockets, the lips, the brows, the beard area and the overall tone carry the look. Pores are far below one pixel and do not matter.
- **Middle distance (a half-body shot).** The colour zones, the mottling and the soft redness of the cheeks, nose and ears carry the look. Stubble reads as a grey-blue shadow and not as dots. Cavity and roughness start to matter.
- **Close (a close-up of the face).** Pores, fine furrows, freckles and small blemishes are visible. Graham et al. argue that missing microstructure is a reason digital humans look uncanny in close-ups ([Graham et al. 2013, read](https://vgl.ict.usc.edu/Research/Microgeometry/Measurement_Based_Synthesis_of_Facial_Microgeometry.pdf)).
- **Very close.** Only here do the micro glints of the specular lobes matter, and only a normal map can make them.

The 001AGT author says that "real-life skin is greatly imperfect" and that the imperfections complete the texture, but gives no ranking of steps ([001AGT, read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)).
No source I found ranks the effects by distance, so the ranking above is mine.

## Techniques

Each technique below gives its recipe, its cost, whether it can run live in a GPU compute shader, and how it maps to sliders.

### 1. Constrained exemplar synthesis (Graham et al. 2013)

**Source.** [Graham et al., Measurement-Based Synthesis of Facial Microgeometry (read)](https://vgl.ict.usc.edu/Research/Microgeometry/Measurement_Based_Synthesis_of_Facial_Microgeometry.pdf).

**Recipe.**
1. The authors scan small skin patches at about 10 micrometres per pixel. Each patch covers less than one square centimetre. The capture aperture is 24 mm by 16 mm. They scan the forehead, temple, cheek, nose and chin.
2. They scan the whole face at lower resolution. The scan has a 4096 by 4096 displacement map that shows pores, wrinkles and creases at the millimetre scale.
3. An artist splits the face map into forehead, temples, nose, cheeks and chin. The regions overlap so that they blend linearly.
4. For each region they run an "image analogy". They blur the exemplar patch A′ to get A, which looks like the coarse scan B. They then synthesise the detailed result B′ so that B′ relates to B as A′ relates to A.
5. A weight α sets how much the match to the fine exemplar counts against the match to the coarse scan. A value near 0.5 worked well.
6. They run the search in several resolution levels, with a 5 by 5 pixel window at 4K and a 13 by 13 window at 16K. They reduce the search space with principal component analysis, which made it about three times faster.
7. They also copy the matching specular albedo pixels from the exemplar, so the 16K specular map comes free.
8. They fit two Beckmann lobes to each patch for the shine. At the microstructure scale the lobes have a roughness m1 of 0.10 to 0.175 and a roughness m2 of 0.05 to 0.125, and the weight w of the first lobe is 0.50 to 0.90.

**What the paper shows.** With the microstructure added, the specular reflection "is broken up" and shows "isolated glints" far from the main highlight. Without it, the highlight is a smooth blob. A patch taken from a different person still gave a plausible result, so exemplars can be shared between faces.

**Cost.** The synthesis is an offline nearest-neighbour search. The paper does not give a timing.

**Live in a compute shader.** No. The search is not a per-pixel function. A shipped version would run the synthesis once, offline, and store a few small tileable patches.

**Slider mapping.** The method has no natural sliders, because the exemplar patch is the "slider". The sliders would be a choice among shipped patches and a strength per region (proposal).

**Use for kjk.** The idea of region-specific exemplars with overlapping blends is useful. The scanned data is not available to us. The paper supplies measured data on the scanned patches from USC at `vgl.ict.usc.edu`, but I did not check its licence.

### 2. Skin deformation filter (Nagano et al. 2015)

**Source.** [Nagano et al., Skin Microstructure Deformation with Displacement Map Convolution (read)](https://vgl.ict.usc.edu/Research/SkinStretch/skinstretch_SIG15p.pdf).

**Recipe.**
1. Measure real skin patches at 10 micrometre resolution while they are stretched and compressed in different directions.
2. Observe that stretched skin becomes smoother and shinier along the stretch, and compressed skin becomes rougher along the compression.
3. Reproduce this by blurring the displacement map along the direction of stretch and sharpening it along the direction of compression. The amount of blur or sharpening is chosen so that the normal distribution matches the measured one.
4. Run the filter on the GPU when the face deforms.

**Cost.** One directional convolution per pixel. The authors say it runs on a GPU at interactive speed. The USC site offers GLSL code under a non-commercial licence ([search summary](https://vgl.ict.usc.edu/Software/SkinStretchShaderGLSL)).

**Live in a compute shader.** Yes, but it needs a high-resolution displacement map, which kjk's paint does not have.

**Slider mapping.** In kjk the idea carries over in a simpler way. The head sliders stretch the face mesh. The stretch at each point of the UV map can lengthen the pores along the stretch and soften them, and shorten and sharpen them where the skin is compressed (proposal). This keeps the paint believable when a slider reshapes a face, and the stretch amount needs no slider of its own.

### 3. Pore and furrow graph (Weiss et al. 2023, the Weta patent, Poremaker)

**Sources.**
- [Weiss et al., Graph-Based Synthesis for Skin Micro Wrinkles (read)](https://studios.disneyresearch.com/app/uploads/2023/07/GraphBasedSynthesisForSkinMicroWrinkles.pdf).
- [Weta patent US 11,055,911, procedurally generated microdetail (read, first 100,000 characters)](https://patents.google.com/patent/US11055911).
- [Poremaker for Houdini on 80.lv (read)](https://80.lv/articles/a-houdini-tool-for-procedural-pores-and-micro-wrinkles).

**Recipe from Weiss et al.**
1. Sample the pore positions with Poisson-disk sampling in UV space, with an average distance αd between 0.001 and 0.05 in the paper's units. Where the UV map is squashed, the distance is corrected by an approximate geodesic distance.
2. Make several levels. Each finer level starts with the nodes of the coarser level and adds new nodes between them.
3. Connect every node to its k nearest neighbours. The edges are candidate wrinkles.
4. Give each node a probability for the angle of an outgoing edge. The probability comes from the flow field, which has a primary orientation (αθ) and an uniformity (αs).
5. Carve the wrinkles by walking from node to node many times. Each walk deposits depth on an edge. The choice of the next edge rewards continuing in a straight line, penalises similar angles, and penalises crossing edges that already exist.
6. Turn the edge weights into a displacement map with shape functions drawn in a shader. Pores get extra geometry where wrinkles meet, and the pores can be skewed along the flow.
7. Add perturbation noise to the wrinkles and a final noise layer.

Table 1 of the paper lists 19 parameters per level, including pore distance, primary orientation, orientation uniformity, wrinkle width in [0.1, 0.6], pore width in [0.01, 0.5], deposit strength in [0.3, 0.9] and pore skew in [0, 1].

**Recipe from the Weta patent.** The patent describes a pipeline that takes a coarse model, colour textures and "microstructure parameters". The parameters are pore density, pore depth, pore size, pore shape and pore distribution, and they can vary by face region and can be probability distributions. An artist may draw flow lines on the surface, which set "directions that micro-wrinkles will take". Each microstructure is linked to its nearby neighbours by curved lines in a connect-the-dots pattern, and the lines become furrows. The patent gives no millimetre values.

**Recipe from Poremaker.** The artist draws guide curves, and the pore direction follows them. The tool is based on the Weta workflow for Gemini Man. The article gives no further steps.

**Cost.** The simulation is offline in the paper.

**Live in a compute shader.** The full simulation is not, but a per-pixel approximation is. The earlier note `2026-11-20-pores-and-grain.md` already proposes it. It scatters nodes on a 3D grid, measures distances in a metric stretched along the flow, draws short furrows between each pixel's nearest nodes, and draws visible pores on a share of the nodes. That is my technique 4 below.

**Slider mapping.** The paper's own parameters make good sliders: pore distance (density), pore width (size), wrinkle width, deposit strength (depth), orientation uniformity (how aligned the furrows are), pore skew (elongation) and perturbation strength (how irregular the furrows are). A flow angle offset per region is also useful (proposal).

### 4. Anisotropic cellular noise along a flow field

This is the cheap family that can run per pixel.

**Sources for the pieces.**
- Ishii et al. (1993) divided the skin into polygons by hierarchical Voronoi division and drew each polygon edge as a furrow. Wu et al. did the same with a hierarchical Delaunay triangulation. Both ignored the local direction of wrinkles, which Bando et al. then added ([Bando et al., search summary of the related-work passage](https://web.media.mit.edu/~bandy/wrinkle/PG02wrinkle.pdf)).
- Bando et al. carve fine wrinkles as furrows along a user-specified direction field on the mesh, and model large wrinkles separately by their shape ([Bando et al., read](https://web.media.mit.edu/~bandy/wrinkle/PG02wrinkle.pdf)).
- A Blender Artists thread about a procedural pore shader uses a Voronoi texture for the pore distribution. Commenters mention a Voronoi scale around 150 and a bump strength of 0.5 ([Blender Artists, read, partial](https://blenderartists.org/t/procedural-skin-pore-texture-in-eevee/1289021)).
- Another thread says plain noise as bump looked unrealistic and that real skin looks more like a leather pattern than noise ([Blender Artists, search summary](https://blenderartists.org/t/procedural-skin-texturing/1167816)).

**Recipe (proposal, assembled from the pieces above).**
1. Take the 3D position of the pixel on the head. Rotate it into a frame where one axis follows the flow field.
2. Scale the position along the flow axis by a factor of about 1 divided by the elongation, so that distances along the flow are shorter.
3. Compute Worley noise at the pore scale. The F1 distance, thresholded and softened, gives the pores. A pore's long axis then lies along the flow.
4. Compute F2 minus F1 at the same scale. This is small along the borders between cells, so it draws a network of lines. Raise it to a power to thin the lines.
5. Add a second, coarser Worley layer at about three times the cell size to draw the larger furrow family. This follows the "hierarchical" idea of Ishii et al. and the multiple levels of Weiss et al.
6. Multiply the line network by a mask that fades the lines out near the pores' neighbours with the lowest hash values, so that some cells have no visible lines (proposal, to avoid a regular lattice).
7. Multiply every layer by a regional density map.
8. Combine the pores and the lines into a height value. Use the height for the cavity map, for a dark and slightly red tint in the albedo, and for the roughness.

**Cost.** Two to three Worley evaluations per pixel in 3D, which is a few dozen hash calls.

**Live in a compute shader.** Yes.

**Slider mapping.** The sliders are pore density, pore size, elongation, line strength, line sharpness, irregularity, the two scales, and a density per region.

**Limit.** The real furrow spacing on an adult cheek is 0.24 to 0.28 mm, according to the earlier note, so at a normal texture size the network can only be drawn at an exaggerated scale.

### 5. Reaction-diffusion

**Sources.** [Turk, Generating Textures on Arbitrary Surfaces Using Reaction-Diffusion (search summary)](https://history.siggraph.org/?p=120598) and [Witkin and Kass, Reaction-Diffusion Textures (search summary)](https://history.siggraph.org/?p=120599).

**What they do.** Two chemicals diffuse at different speeds and react, which gives stable spots and stripes. Witkin and Kass add anisotropic and non-uniform diffusion, so the pattern can follow a direction field.

**What I could not find.** No source I found uses reaction-diffusion for human pores, freckles or mottling. A Southampton report asks whether it suits animal skin patterns ([search summary](https://southampton.ac.uk/~drn1e09/ug/morphogenesis/Report.pdf)), and that is all.

**Cost.** It needs many iterations over the whole texture.

**Live in a compute shader.** It can run in a compute shader, but it is an iterative simulation. It is a poor fit for a slider that must respond immediately.

**Verdict.** Do not use it for pores. It might make a good source of clustered patterns for freckles or for mottling. A cheaper noise does the same job, so it has a low priority (inference).

### 6. The Klintberg and Haapaoja generator (SIGGRAPH 2024)

**Source.** [SIGGRAPH history archive entry (abstract, read)](https://history.siggraph.org/?p=160660).

**What the source says.** It is a Houdini surface operator in the studio's VFX pipeline. It generates and visualises skin fully procedurally, offers many ways to change the look, and can drive pores and wrinkles from the stretch and compression of the current frame.

**What it does not say.** The abstract gives no layers, no noise types, no maps and no way of making masks. The reference list includes work on blue noise, displacement map convolution and skin micro wrinkle synthesis. That suggests the generator draws on Nagano et al. and Weiss et al. (inference). I found no public paper, code or video, so there is no recipe to report ([search summary](https://dblp.org/db/conf/siggraph/siggraph2024talks)).

**Slider mapping.** The one reported idea worth taking is the link between stretch and pore appearance, which is technique 2.

### 7. Substance Designer and Substance Painter

**What I found.**
- The 001AGT tutorial uses Substance Painter with Texturing XYZ's multi-channel face texture. It drives the detail from three displacement levels, and it builds the colour from fill layers with masks and procedural breakup ([001AGT, read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)). Its roughness is "about 0.4", with a curvature-based mask, high-roughness fills to remove shine and low-roughness fills around the eyes, mouth and nose tip.
- Substance Source's Skin Micro Details are procedural materials that work like brushes. They cover freckles, moles, acne, scratches and stubble. The artist can still change shape, size, colour and blending after painting ([Substance 3D Magazine, read](https://magazine.substance3d.com/substance-source-and-magdalena-dadela-skin-micro-details/)).
- A Substance Designer interview says Gaetan Lassagne builds skin patterns mostly with the Fx-Map node ([80.lv, search summary](https://80.lv/articles/gaetan-lassagne-substance-designer-interview/?amp=1)).

**What I could not find.** I found no primary, step-by-step Substance Designer graph for human facial pores. The 80.lv and ArtStation results were about creature skin or tiled materials. The Texturing XYZ company's own workflow pages did not come up, and the 80.lv article is by a customer who uses their maps.

**Live in a compute shader.** The ideas port directly, because Designer graphs are made of noise, blur, level and blend nodes. The graphs themselves are not usable in Rust.

**Slider mapping.** The 001AGT fill-layer structure is a ready-made list of sliders. It has a colour, an opacity, a breakup density and a breakup intensity per zone.

### 8. Blender procedural skin shaders

**What I found.** The praised Blender shaders are mostly commercial or hard to inspect. An 80.lv story says Eugenio Pignataro released a free shader with procedural pores, but it does not show the node tree ([80.lv, read](https://80.lv/articles/free-procedural-skin-shader-for-blender)). The commercial Easy Skin Shader lists freckles and pores, and Procedural Skin Details lists pores, micro wrinkles and milia ([search summary](https://superhivemarket.com/products/procedural-skin-details/docs)). I could not read their recipes.

A Blender Artists post about the Project Tuuli skin shader says it mixes procedural albedo through hand-painted masks, and that for rendering nothing beats baking everything into one albedo map ([search summary](https://blenderartists.org/t/project-tuuli/1228581/18)).

MB-Lab's skin shader exposes melanin, hue, saturation, value, oil, bump, freckles, veins, subsurface amount and blush as sliders ([MB-Lab docs, quoted in the earlier run](https://mb-lab-docs.readthedocs.io/en/latest/skin_editor.html)).

**Use for kjk.** The slider list of MB-Lab is a good check that we have not forgotten a control (veins, oil and blush).

### 9. Houdini tools

**What I found.** Poremaker (guide curves set the direction, from Weta's Gemini Man workflow), SkinGen (a commercial SOP inspired by the same Weta work), and PoreFX (reconstructs pores, furrows and wrinkles from capture data, with a grooming brush when data is missing) ([80.lv, read](https://80.lv/articles/this-tool-creates-hyperrealistic-skin-you-will-want-in-your-pipeline), [SkinGen listing, search summary](https://flippednormals.com/product/skingen-for-houdini-procedural-skin-texture-creation-tool-42130)). All three confirm that the working method in production is "draw a few flow curves and let the tool fill in the pores", which matches technique 3.

### 10. Older real-time work

Haro, Guenter and Essa (2001) built skin normal maps from physical measurements and grew them over a face with texture-synthesis techniques, in real time on consumer hardware ([abstract](https://rd.springer.com/chapter/10.1007/978-3-7091-6242-2_5)). It is the ancestor of Graham's method and gives no recipe I could read.

## How artists layer a face

Two artist sources describe a full order.
The 001AGT tutorial is for a real-time character in Substance Painter, and the Pluralsight article is a general guide.
The Texturing XYZ company's own documentation did not turn up, so these are second-hand uses of their maps.

The 001AGT order is as follows ([read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)).
1. Project the displacement detail (three levels) and bake it.
2. Fix the displacement around the nose tip and mouth with a height-only material.
3. Set the roughness to white while painting colour, and add a brownish neutral colour fill.
4. Add masked colour fills for the zones, with a dirt brush at low opacity and flow.
5. Put a spot procedural over each colour mask, multiplied, for breakup.
6. Build the roughness from a general value, a curvature mask, and fills for dry and oily areas.
7. Build the scattering map, with a fill for the nose tip and mouth.
8. Add imperfections last, as freckles, cracks, blackheads and moles painted through a soft brush with colour turned off for the height-only parts.
9. Add the eyes and the lashes.

The Pluralsight order is subtle bump and pores first, small imperfections, the subdermal layer, the diffuse colour, the specular, and then the translucency ([read](https://www.pluralsight.com/resources/blog/software-development/texturing-realistic-skin-tips-techniques-painting-believable-skin)).
The article contradicts itself slightly, because it puts the subdermal layer before the diffuse and also says to do bump first.

The 3D Artist's Handbook adds the order inside the colour step: red, then yellow, then blue and purple, with details last ([read](https://sidney-eliot.github.io/3d-artists-handbook/texturing/skin-texturing)).

**Which steps can be procedural (inference, based on the sources).**
- Colour zones are masks made from landmarks, so they are procedural. The three-zone redness of Skin Gen is a mask with a blur, an expansion and a contrast.
- Breakup is a noise, so it is procedural.
- Pores and furrows are procedural by technique 4.
- Roughness is a curvature mask and regional fills, so it can be procedural.
- Imperfections are the part that artists place by hand, and a slider-driven version needs a seeded random placement with a density map.

## Lighting versus paint

### What the renderer must do

- **Subsurface scattering.** Without it, "a detailed scan renders as an unrealistic, hard, dry-looking appearance", and specular and normal detail do not fix this. The chapter uses a sum of Gaussians per colour channel for the diffusion profile, and red spreads much farther than green or blue ([GPU Gems 3, chapter 14, read](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-14-advanced-techniques-realistic-real-time-skin)). Jimenez et al.'s separable method does the same with two one-dimensional passes at under one millisecond per frame ([search summary](https://history.siggraph.org/?p=72447)).
- **Specular.** About 6 per cent of the light reflects off the oily outer layer without being coloured, and the specular colour should stay white. The chapter uses a Kelemen and Szirmay-Kalos model with a Fresnel F0 of 0.028 and a roughness texture ([GPU Gems 3, read](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-14-advanced-techniques-realistic-real-time-skin)).
- **Two lobes.** Graham et al. found that two Beckmann lobes fit skin well ([read](https://vgl.ict.usc.edu/Research/Microgeometry/Measurement_Based_Synthesis_of_Facial_Microgeometry.pdf)). At the microstructure scale the roughness is lower and varies less from patch to patch than at the mesostructure scale. This agrees with the theory that at fine scale the geometry itself produces the apparent roughness.
- **Regional shine.** Weyrich et al. measured 149 faces in ten regions. The highest specular scale values appear on the nose, eyebrows, eyelids, lips and forehead. The nose has the smallest roughness because it lacks small wrinkles. Regions with facial hair give noisy values, and the red part of the lips varies a lot ([Weyrich et al. 2006, read](https://cdfg.csail.mit.edu/pdf/journal/2006-weyrich-analysis-of-human-faces-using-a-measurement-based-skin.pdf)). Across the regions, the plot of Figure 15 spans roughly 0.23 to 0.32 for the roughness m and 0.18 to 0.34 for the specular scale (read from the figure axes).
- **Stretch.** Nagano et al. show that stretched skin gets smoother and shinier, and compressed skin gets rougher ([read](https://vgl.ict.usc.edu/Research/SkinStretch/skinstretch_SIG15p.pdf)).

### The albedo and the scattering

The GPU Gems chapter says the diffuse colour can be applied before the blur (soft colour, lost stubble detail), after the blur (sharp detail, no colour bleeding), or split with a square root on each side.
A mix of 0.5 is "the most physically plausible" ([GPU Gems 3, read](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-14-advanced-techniques-realistic-real-time-skin)).
This tells a texture painter that the albedo should hold slightly less contrast than the final look, because the renderer will blur some of it.

### What paint alone can and cannot do

- **Paint can** carry the colour zones, the mottling, the redness, the freckles, the hair, the makeup and a baked cavity darkening.
- **Paint can fake** a little softness. It can lower the contrast of fine detail and shift the colour of the dark areas towards red, because scattered light turns shadow edges reddish (inference from the red-spreads-farthest result).
- **Paint cannot** make light move through the thin ears and nostrils, and it cannot make a highlight that changes with the viewing angle. It also cannot make the isolated glints that Graham et al. describe. A flat painted gloss map gives a uniform wet or plastic look instead.
- **Paint alone is a trap if it is baked with light.** If shading is baked into the albedo, the renderer's own lighting then doubles it. The Pluralsight article warns that too much specular quickly looks like plastic ([read](https://www.pluralsight.com/resources/blog/software-development/texturing-realistic-skin-tips-techniques-painting-believable-skin)).

## Secondary features

### Stubble and beard shadow

- **Technique, as practised.** Substance Source's stubble generator lets the artist layer stubble colours and rotate the hair direction ([Substance 3D Magazine, read](https://magazine.substance3d.com/substance-source-and-magdalena-dadela-skin-micro-details/)). A 3D Artist's Handbook says the lower jaw of a man is bluer from the veins and the beard roots ([read](https://sidney-eliot.github.io/3d-artists-handbook/texturing/skin-texturing)).
- **Recipe (proposal).** First tint the beard region (the cheeks below the cheekbones, the jaw, the chin, the upper lip and the neck) with a blue-grey, using a soft mask. This is the beard shadow and it reads at a middle distance. Then add the stubble itself as very small dark dots from a Poisson or hashed point set. The dot density falls off towards the edges of the region, and the dots lean along the hair direction as short strokes. The earlier note says follicles sit 0.3 to 0.5 mm apart, which is 2 to 4 pixels. At that size each dot is about one pixel, so the dots add grain more than they add individual hairs.
- **Sliders.** Beard shadow strength, stubble density, stubble length (the stroke length), stubble colour, and a grey amount that mixes in white hairs.

### Eyebrows

- **Technique, as practised.** Baldur's Gate 3 paints eyebrows into a mask channel of the head texture, according to the earlier note `2026-11-18-painted-facial-hair.md`. Other games use separate meshes.
- **Recipe (proposal).** Draw the brow as many short strokes in a band whose centre line is a curve from the head's landmarks. Give each stroke a direction that starts angled upward at the inner end and turns to follow the curve, and make strokes thinner and lighter at the ends. Hash the stroke positions so that the brow is not a smooth mask. A smooth mask reads as a painted line, and strokes read as hair.
- **Sliders.** Thickness, length, arch, tilt, gap between the brows, density, colour and a stroke irregularity.

### Makeup

The earlier note `2026-11-20-eye-makeup-in-creators.md` covers eyeliner, eyeshadow and the eye region in detail.
Its main advice is to store each effect as a mask plus a colour, blend with a fixed order, and give each effect a colour, an amount and one shape slider.
Skin Gen uses the same structure of a mask, a colour and an opacity, and offers the Normal, Multiply, Overlay and Softlight blend modes ([Reallusion manual, read](https://manual.reallusion.com/Character-Creator-5/Content/ENU/5.0/05-HD-Character/Blending-Redness-to-Face.htm)).
For blush, the Skin Gen redness zones double as blush: the cheeks and the nose in the mid face layer, with colour `#A52D1D`-like reds.
My additions (proposal) are to apply foundation first so that it slightly reduces pore contrast, then blush, then eyeshadow and liner, then lipstick, and to give lipstick a small amount of gloss through the roughness map.

### Freckles

- **Biology.** Freckles (ephelides) appear on sun-exposed skin, especially the nose and cheeks. They are usually under 3 mm across. The colour comes from melanin that collects in the keratinocytes, with no extra melanocytes ([DermNet and a 2014 review, search summary](https://pubmed.ncbi.nlm.nih.gov/24517859/)). Solar lentigines are larger and sharper, and appear in middle age.
- **Technique, as practised.** Magdalena Dadela layers several sets of dots and sprayed spots, with varied size and opacity, and tints some freckles red ([Substance 3D Magazine, read](https://magazine.substance3d.com/substance-source-and-magdalena-dadela-skin-micro-details/)). MetaHuman has four freckle sliders: density, strength, saturation and tone shift (from the earlier note).
- **Recipe (proposal).** Place freckle centres with a hashed Poisson set. Multiply their density by a sun map, which is high on the nose bridge, the upper cheeks and the forehead, and low on the lips and around the eyelids. Make clusters by multiplying the density by a low-frequency noise. Draw each freckle as a soft, slightly irregular blob with a radius from 0.5 to 1.5 mm, and give the blob a noisy edge. Blend by multiply with a brown that is darker than the local skin, so the pores stay visible through the freckle.
- **Sliders.** Density, size, contrast, redness of the brown, cluster amount and sun-map strength.

### Moles, scars and blemishes

- **Moles.** The Substance generator lets the artist change the colour, the unevenness of the edge and the height ([read](https://magazine.substance3d.com/substance-source-and-magdalena-dadela-skin-micro-details/)). A mole is one stamp (proposal): a darker, round shape with a slightly noisy edge, placed by a seed, with a size and a colour. A raised mole needs a normal map to read from the side.
- **Scars.** A scar is a thin, slightly lighter and smoother stripe with a short line of bumpy dots along it. The earlier run proposed signed distance stamps for small sharp shapes, which fits scars well ([Green 2007, search summary](https://cdn.akamai.steamstatic.com/apps/valve/2007/SIGGRAPH2007_AlphaTestedMagnification.pdf)).
- **Blemishes.** The Substance artist adds light acne spotting on the chin and keeps scratches rare and faded. The 001AGT tutorial adds skin cracks, blackheads and moles last, through a mask painted with a soft brush ([read](https://80.lv/articles/001agt-tutorial-skin-texturing-for-real-time-characters)). My proposal is a small red-brown dot with a soft halo, placed by a seed in the T-zone and on the chin and jaw, with a slider for count and one for redness.

## Recipe for kjk

This is the proposed layer stack for kjk's skin.
Each layer is evaluated per pixel from the head's 3D position and landmarks, and baked into the texture by the existing GPU compute pass.
Every layer has an "amount" slider that can switch it off, so the viewer can compare with and without each layer, as the roadmap asks.

1. **Pigment base.**
   - *Technique.* Mix a melanin colour and a haemoglobin colour in optical density, as in the two-pigment model of Tsumura et al.
   - *Sliders.* Melanin amount, haemoglobin (redness) amount, yellowness, overall lightness.

2. **Subdermal colour zones.**
   - *Technique.* Blurred masks from the landmarks, painted in the artists' order of red, then yellow, then blue and purple. The zones are: red on the cheeks, nose, ears and chin; yellow on the forehead, nose bridge and chin; blue-purple under the eyes, at the eye corners and in the lip centre; and blue-grey on the jaw for men. The masks follow the three-layer structure of Skin Gen (upper, mid and lower face), each with a blur, an expansion and a contrast.
   - *Sliders.* One strength per zone (forehead yellow, cheek and nose red, ear red, eye socket blue-purple, jaw blue-grey), plus a shared softness.

3. **Mottling.**
   - *Technique.* Low-frequency 3D noise in two octaves at about 1 to 3 cm and 3 to 8 mm, multiplied into the zone strengths, as the 001AGT spot procedural is multiplied over each zone. Keep the noise slightly stretched along the flow field.
   - *Sliders.* Mottling amount, mottling scale, and mottling redness.

4. **Veins and thin-skin hints.**
   - *Technique.* A few thin, faint blue lines from a ridged noise, masked to the temples, the eyelids and the nose sides, where the skin is thin.
   - *Sliders.* Vein strength and vein scale. Keep the default very low, because the sources say to use the blue "very lightly and sparingly".

5. **Pores and furrow network.**
   - *Technique.* Technique 4: anisotropic Worley noise along the flow field, with F1 for pores and F2 minus F1 for the furrow lines, two scales, and a regional density map. The result goes to the albedo (a dark and slightly red core with a faint light rim), to the cavity map and to the roughness.
   - *Sliders.* Density, size, elongation, depth, furrow strength, furrow sharpness, irregularity, flow angle offset, and a density per region (forehead, nose, cheeks, chin). The earlier note `2026-11-20-pores-and-grain.md` has the measured region values.

6. **Stretch response.**
   - *Technique.* Technique 2: lengthen and soften pores where the UV map is stretched by the head sliders, and shorten and sharpen them where it is compressed.
   - *Sliders.* None. It is automatic. A global "stretch response" strength can be added if it looks too strong.

7. **Age and broad creases.**
   - *Technique.* One age slider scales the furrow strength, the large crease depth, the under-eye darkness and the mottling, each through its own range. The large creases are handled by the earlier notes.
   - *Sliders.* Age.

8. **Cavity and shading companions.**
   - *Technique.* A cavity map from the pore and furrow height, applied to the albedo as a gentle multiply so that flat lighting still shows depth, and kept as a separate map when the renderer can use it. Keep the baked cavity weak, because the renderer will add its own shading.
   - *Sliders.* Cavity strength.

9. **Roughness and scatter companions.**
   - *Technique.* A regional roughness map with a base near 0.4 (the 001AGT value), shinier on the nose, forehead and eyelids and rougher on the cheeks and in the furrows, following the order Weyrich et al. measured. A low-resolution scatter or thickness map that is brighter at the ears, nostrils and lips (MetaHuman's scatter map is 512 by 512).
   - *Sliders.* Oiliness (lowers roughness on the T-zone), lip gloss, and scatter amount.

10. **Facial hair.**
    - *Technique.* The beard shadow tint, stubble dots, and brow strokes as described above.
    - *Sliders.* Beard shadow, stubble density, stubble length, hair colour, grey amount, brow thickness, brow arch, brow density.

11. **Makeup.**
    - *Technique.* Mask-and-colour layers in a fixed order: foundation, blush, eyeshadow, liner, lipstick. Details are in `2026-11-20-eye-makeup-in-creators.md`.
    - *Sliders.* A colour, an amount and one shape slider for each effect.

12. **Imperfections.**
    - *Technique.* Seeded placement with density maps for freckles (sun map), moles (stamps), blemishes (T-zone and jaw) and scars (signed distance stamps).
    - *Sliders.* Freckle density, size and cluster amount. Mole count and size. Blemish count and redness. Scar choice, length and position.

**What to build first (proposal).**
Layers 2, 3 and 5 are where I expect the largest gain in "looks like skin", because they supply the colour structure and the oriented pore network that the earlier notes lack.
Layers 8 and 9 follow, because they let the renderer treat the skin differently from plastic.
The check for every layer is the one the project already uses: view it on the head next to a reference photograph, in the viewer, with the layer switched on and off.

## A note on KOTOR's low-resolution look

KOTOR's face textures are small, and their detail was painted or baked by hand.
At that size a pore is about one to four pixels wide, so the pore layer should be drawn as soft texture and not as crisp shapes, and the lines of the furrow network should be drawn at the larger scale of the second family.
The colour zones, the mottling and the beard shadow work at any resolution, which is a reason to build them first.
None of this changes the layer order above.

## What I could not find

- The Klintberg and Haapaoja talk has no public paper or code, so its recipe is unknown.
- I found no primary, step-by-step Substance Designer graph for facial pores, and the Pignataro Blender shader's node tree was not in the pages I could read.
- I found no study that measures the colour of forehead, cheek, nose, chin and ear in one population.
- I found no primary source for the flow direction of each facial region, only the general facts about Langer, Borges and Kraissl lines.
- I found no source that ranks skin effects by viewing distance.
- I did not check the licences of the USC skin patch data, the USC shader code, or any Blender shader.
