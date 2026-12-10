# Head registration and slider methods

Date: 2026-11-28.

kjk wants to stop building heads from FLAME and MakeHuman plus local sliders, because the results show folds, creases, wrinkled skin and odd in-between faces. The idea under study is different. We would build one smooth base head for men and one for women, of perhaps 3,000 to 6,000 triangles each. We would fit each base head onto every human head in KOTOR 1 and 2. That is about 57 heads, which is about 25 to 30 per sex, and each has a few hundred to about 2,000 triangles. The fits give a dense point-to-point correspondence between all heads of one sex. Named, local sliders would then be taken from the differences between the fitted heads.

The hard rules are these. Every slider is a direct, fixed push of the skin, with no solver at edit time. Any KOTOR head must be reachable from any other by sliders alone. A slider's movement must come from real shapes, which means KOTOR heads or an artist's sculpt, and never from a movement invented by eye. Shipped code is Rust, and Python is fine for light offline glue.

This note covers the proven methods for each step, what shipped games and tools do, and what we could legally and practically use. It ends with a recommended pipeline and a list of open risks.

## How to read the sources

Every claim carries a link. Several PDFs were downloaded and read in full (Blanz and Vetter 1999, Sparse Localized Deformation Components, Tena et al. 2011, Ghafourzadeh et al. 2020, Ye et al. 2024 and the Laplacian ICP paper). For those, the numbers are quoted from the paper itself. The original Amberg et al. paper could not be downloaded, because its host returned an error. Everything said here about that paper comes from its abstract and from later papers that describe it, and each such sentence says so. Claims taken from search summaries, forum posts or modder pages are marked "secondary". Claims that I could not verify are marked "unverified". The section "What I could not find" lists the gaps.

## Short answer

1. The standard way to put one template onto many scans is non-rigid ICP (iterative closest point), either in the optimal-step form of Amberg et al. or in a close relative. Every serious method adds landmarks (hand-picked or detected point pairs) to start the fit in the right place. Published landmark counts range from 11 to about 70 per head.
2. No source I found tests a target that is much coarser than the template. The commercial tools say low-poly targets work but with limited surface accuracy. The practical consequence is that the fit decides the low-frequency shape, and the base head supplies all fine detail.
3. With 25 to 30 samples, plain PCA gives at most 24 to 29 global modes, and none of them is local or nameable. The published answers are region-based PCA (Blanz and Vetter, Tena, Ghafourzadeh) and sparse localized components (SPLOCS). SPLOCS was demonstrated on as few as 55 body scans and on 19 face frames. Both approaches produce sliders that are fixed displacement fields, which matches the "no solver at edit time" rule.
4. Artist sculpts can be added as extra components of the same kind, if they are sculpted on the base head itself, so that correspondence is free.
5. Shipped games rarely publish how they build sliders. The best public documentation is FaceGen's SDK manual, Epic's MetaHuman documentation and the modding documentation of Skyrim. Baldur's Gate 3 chose presets over sliders on purpose.
6. For sliders that each mean one measurable thing, the published precedent is linear regression from measures to shape (Blanz and Vetter 1999, Allen et al. 2003 and 2004, Ghafourzadeh et al. 2020). Regressing all the measures of a zone together keeps them independent, and a fitted table of cross-talk between sliders can correct the rest. With 25 to 30 heads per sex, about 2 or 3 measures per zone are supportable. Section 7 gives the details.
7. The reference code that matters is permissively licensed (SPLOCS under MIT, MeshMonk under Apache-2.0). The popular face models (FLAME, Basel) are research-only, except for one FLAME release under CC BY 4.0. Commercial wrapping tools are paid, and I could not read their terms.

## 1. Registering one template onto low-poly targets

### Optimal-step non-rigid ICP

Amberg, Romdhani and Vetter introduced optimal-step non-rigid ICP at CVPR 2007. The abstract says the method extends ICP to non-rigid deformation while keeping the convergence properties of the original algorithm, and that it loops over a series of decreasing stiffness weights. At each stiffness the optimal deformation for fixed correspondences can be computed exactly and efficiently, and the method handles missing data robustly. See the [paper's listing](https://mlanthology.org/cvpr/2007/amberg2007cvpr-optimal) (abstract only, the PDF was not readable).

A later paper restates the energy used by this family of methods. The template carries one 3 by 4 affine transformation per vertex. The energy has three terms. The distance term pulls each template vertex toward the closest point on the target. The stiffness term penalizes the difference between the transformations of two vertices joined by an edge. The landmark term pulls chosen template vertices toward given target positions, and it helps the fit avoid local minima. See [Ye et al., arXiv 2401.02607](https://arxiv.org/pdf/2401.02607), section 2 (secondary for Amberg, primary for the restatement).

The same affine-per-vertex energy, with sparse markers, was used earlier by Allen, Curless and Popovic to fit a template to 250 body scans from 74 markers ([Allen et al. 2003](https://www.cs.princeton.edu/courses/archive/spr11/cos598A/pdfs/Allen03.pdf)). Amberg et al. later made the solve exact for fixed correspondences.

Two practical points follow from this description.

- The distance term uses the closest point on the target. For a target with a few hundred triangles, that point must be the closest point on a triangle, not the closest vertex. Otherwise the template vertices bunch up at the few target vertices. This is my reading of the formula and I found no paper that tests it.
- The stiffness schedule is what keeps the base head smooth. The first iterations use a high stiffness, so the template moves almost as one affine piece, and later iterations lower it so that local shape can follow the target.

Known failure modes, from the papers that compare against it:

- The method can get stuck in a local minimum when the template and the target differ a lot. Ye et al. say that "the landmarks regulation can avoid falling the local minima to some extent, yet it often does not work in many cases" and propose splitting the template into parts using landmarks, scaling each part with an affine fit, and smoothing the part boundaries before running the fit ([Ye et al.](https://arxiv.org/pdf/2401.02607)). They split the template into two parts with 11 hand-picked landmarks, or into eight parts with the 68 landmarks of the dlib face detector.
- Dai, Pears and Smith state that non-rigid ICP extensions "have problems in over fitting and point sliding" ([arXiv 1803.07973](https://ar5iv.labs.arxiv.org/html/1803.07973), secondary). Point sliding means template vertices drift along the target surface, which damages the correspondence even when the surfaces match.
- Laplacian ICP, a newer variant, reports that it needs a small fraction of the computation time of the classical optimal-step method while giving comparable registration quality on the Headspace dataset of 3D head scans ([Laplacian ICP, FG 2023](https://eprints.whiterose.ac.uk/193520/7/FG2023_68_LICP_ACCEPTED.pdf)). It uses a cotangent-weighted Laplacian so that it "handles variable mesh resolution", and it runs in stages that add more correspondence sets over time. Its landmark sets are 52 landmarks from the dlib detector, 55 landmarks per ear, a symmetry contour, and all remaining vertices.

### Landmarks, how many and where

The sources give these counts.

- Blanz and Vetter built their original correspondence for 200 scans, and the paper says the segmentation only has to be defined once on a reference face ([Blanz and Vetter 1999](https://www.cs.princeton.edu/courses/archive/spring11/cos598A/pdfs/Blanz99.pdf)).
- Ye et al. use 11 hand-picked landmarks for a two-part split or 68 detected landmarks for an eight-part split ([arXiv 2401.02607](https://arxiv.org/pdf/2401.02607)).
- Laplacian ICP uses 52 face landmarks plus 55 per ear, all detected automatically from rendered 2D views and projected onto the nearest target vertex ([FG 2023 paper](https://eprints.whiterose.ac.uk/193520/7/FG2023_68_LICP_ACCEPTED.pdf)).
- One commercial-tool comparison used 33 user-defined landmarks in R3DS Wrap. This comes from a search summary of a research paper, so it is secondary ([search result](https://arxiv.org/pdf/2205.04800)).

I found no source that states a minimum landmark count. The pattern is that eyes, nose, mouth, brows and the jaw outline each get several points, and the face is then fitted with decreasing stiffness. For about 57 heads, hand placement is affordable. A person can place 40 to 70 points once on each base head and once on each KOTOR head.

### As-rigid-as-possible and embedded deformation

Two other families are commonly used for the early, landmark-driven part of a fit.

- As-rigid-as-possible (ARAP) surface modeling by Sorkine and Alexa (SGP 2007) minimizes how far each one-ring neighborhood is from a rigid motion, under positional handle constraints. It alternates a local step, which solves a Procrustes problem per vertex, with a global linear solve. A later paper reports that the result tends to lack tangent continuity at the handles, and that single-point handles produce spikes ([Sorkine and Alexa listing](https://diglib.eg.org/handle/10.2312/SGP.SGP07.109-116), and the [2025 JCGT paper](https://jcgt.org/published/0014/01/10/paper.pdf), both secondary summaries).
- Embedded deformation by Sumner, Schmid and Pauly (SIGGRAPH 2007) puts an affine transformation on each node of a graph that is embedded in the shape, and solves a non-linear minimization for the node values when constraints move ([record](https://history.siggraph.org/?p=115389)).

Both need a solver, but only offline during registration, so they do not break the "no solver at edit time" rule. ARAP or a cotangent Laplacian deformation is a reasonable first stage that moves the base onto the target using the landmarks alone, before ICP takes over.

### How well does it work when the target is much coarser than the template

I found no paper that registers a dense template onto a target with a tenth of its triangles. The closest evidence is this.

- Epic states that the Mesh to MetaHuman tool accepts low-poly meshes, but "surface accuracy is limited". The tool always outputs the standard MetaHuman topology, and a refine step then projects each vertex onto the closest point of the input surface ([Epic, From Custom Mesh](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-from-custom-mesh-tool-in-unreal-engine)).
- Laplacian ICP says its cotangent weights cope with "non-uniformity in 3D mesh resolution and connectivity" ([FG 2023 paper](https://eprints.whiterose.ac.uk/193520/7/FG2023_68_LICP_ACCEPTED.pdf)).

My conclusion, which is an inference and not a published result, is that a coarse target can only pin down the low-frequency shape. The vertices of the base between two target vertices will follow the stiffness term and the base's own shape. That is acceptable for our goal, because the base head supplies lips, eyelids, nostrils and ears in smooth detail. The risk is that real KOTOR features that only exist in a few vertices, such as the exact line of the lips, are placed with an error of about one target triangle. Landmarks on those features reduce this error.

### Commercial and open tools for the fit

- R3DS Wrap, now sold by Faceform, transfers a clean topology onto scans. The user marks corresponding points on both meshes. Faceform lists perpetual prices of $285 (indie, under $100,000 annual revenue), $535 (professional) and $735 (floating), with one year of updates, and says the tool is free for students and schools for non-commercial learning only ([Faceform](https://faceform.com/)). I could not read the end-user license agreement, so whether the outputs may be used in a free open-source mod is unverified. The 2014 launch coverage describes the point-pair workflow ([CG Channel](https://www.cgchannel.com/2014/04/r3ds-releases-wrap)).
- ZWrap is a separate plugin for ZBrush that fits an existing topology to a model. The latest version I found is 2023.06.7 ([Toolfarm listing](https://www.toolfarm.com/?p=47518), secondary). I found no official documentation of its landmark workflow.
- MeshMonk is an open-source registration toolbox for 3D faces. Its repository is licensed under Apache-2.0, is written in C++20, has Python bindings, and offers rigid, non-rigid and pyramid (multi-resolution) registration of mesh to mesh, reading and writing OBJ files. The vendored dependencies are OpenMesh, nanoflann and Eigen ([repository](https://github.com/TheWebMonks/meshmonk)). The 2019 paper reports a 1.26 mm average error against manual landmarks on 41 facial images with 19 landmarks ([Scientific Reports](https://pmc.ncbi.nlm.nih.gov/articles/PMC6465282)). Its input is dense face scans, so how it behaves on coarse targets is unknown.
- A MATLAB implementation of the optimal-step method by Charlie Nash is published under the MIT license. It optionally uses a two-directional distance so that the deformed surface covers more of the target, and it ignores correspondences on target boundaries to handle missing data ([nricp](https://github.com/charlienash/nricp)).

### Improving the template with the fits

Hirshberg, Loper, Rachlin and Black (ECCV 2012) show that registering and modeling can be done together. They minimize one objective that both aligns the scans and learns the model, and they report that this improves robustness to noise and missing data ([paper listing](https://is.mpg.de/publications/hirshberg-eccv-2012)). For kjk, the simple version of this idea is to compute the mean of the first round of fits, make it the new base, and fit again. The authors' method is covered by US patents (for example [US 9,898,848](https://patents.google.com/patent/US9898848)), so we should not copy the full method. The simple mean-and-refit loop is not their method, but I have not checked the patent claims.

## 2. A morphable space from a tiny sample

### What plain PCA gives at this size

Principal component analysis (PCA) finds orthogonal directions of largest variation. With N sample heads it can give at most N minus 1 meaningful directions. With 25 to 30 heads per sex, that is 24 to 29 directions. Each direction usually involves the whole head, which is why such directions are unintuitive to edit. The SPLOCS paper states that principal components "usually have global support on the whole mesh and are therefore unintuitive for artistically meaningful localized editing" ([SPLOCS](https://vcai.mpi-inf.mpg.de/files/splocs.pdf)).

For scale, the classic model used 200 scans (100 men and 100 women) of about 70,000 vertices each ([Blanz and Vetter 1999](https://www.cs.princeton.edu/courses/archive/spring11/cos598A/pdfs/Blanz99.pdf)). FLAME's shape space uses 3,800 head scans ([MPI summary](https://is.mpg.de/publications/flame-2017), secondary). The ICT face model has 100 shape modes in its light version and 200 or more in its full version, from about 200 subjects ([ICT Visual Graphics Lab](https://vgl.ict.usc.edu/Data/ICTFaceModel)). Our sample is about one seventh of the smallest of these, per sex.

### Region-based models

Blanz and Vetter already split the face to get more variety from a small set. They divided it into four independent segments, and the paper notes that the number of distinct faces grows because each segment can be combined independently. The segments only need to be defined once on the reference face, because all faces share its vertex numbering ([Blanz and Vetter 1999](https://www.cs.princeton.edu/courses/archive/spring11/cos598A/pdfs/Blanz99.pdf)).

Tena, De la Torre and Matthews (SIGGRAPH 2011) train a separate PCA model for each of several regions that share boundary vertices. They enforce consistent boundaries with a soft least-squares term, and they determine the regions automatically by spectral clustering on motion capture data. They used 13 regions on motion capture of actors recorded at 120 frames per second with 3 mm markers. They report that the region-based model generalizes better to unseen data than a single PCA model ([paper](https://la.disneyresearch.com/wp-content/uploads/tena-siggraph2011_11.pdf)). Their click-and-drag editing solves a least-squares problem each time the user moves a point, which is a solver at edit time, so we would not use that part. The method is also covered by a Disney patent, [US 8,922,553](https://patents.google.com/patent/US8922553), which is listed as related to the paper. I have not checked its claims.

Ghafourzadeh and colleagues (Graphics Interface 2020, Ubisoft La Forge, Concordia and ETS) build a part-based model from 135 scans, with 19 further scans for validation. The parts are the eyes, nose, mouth, ears and the facial mask. They run a PCA per part and choose eigenvectors greedily, so that each added eigenvector goes to the part where it lowers the average per-vertex error the most. They normalize the error per part so that parts with many vertices do not use most of the eigenvector budget. Parts are blended smoothly into one face. User controls are anthropometric measurements that are mapped to eigenvector weights ([paper](https://graphicsinterface.org/wp-content/uploads/gi2020-3.pdf), read in full). This is the closest published match to a game character editor.

### Sparse localized components (SPLOCS)

Neumann, Varanasi, Wenger, Wacker, Magnor and Theobalt (SIGGRAPH Asia 2013) factor a matrix of aligned meshes X into weights W and sparse components C, so that X is approximately W times C. The key points from the paper ([SPLOCS](https://vcai.mpi-inf.mpg.de/files/splocs.pdf)):

- The regularizer is a group sparsity norm over the displacement vectors, so all three coordinates of a vertex vanish together.
- A spatially varying weight forces each component to have local support. The support is centered on the vertices with the largest displacement and is limited by geodesic distance between a minimum and a maximum.
- Weights are constrained so that the largest weight of each component equals 1. For faces the paper uses non-negative weights, which makes components behave like blendshapes. For body shapes it allows negative weights.
- The user chooses the number of components K, the minimum and maximum geodesic distance, and the strength lambda. The user can also give a mask of vertices, painted by hand, to make a component start from a chosen region.
- On 111 human body scans (Hasler et al. 2009), split into 55 for training and 56 for testing, the method with locality generalized better to new shapes than PCA, clustered PCA (Tena et al., with 13 regions) and sparse PCA without locality.
- On a face sequence of 365 frames, the authors trained on only 19 random frames. SPLOCS reproduced the remaining frames from sparse control points with lower error than PCA or clustered PCA at larger control point counts, although it needs more control points than PCA.
- The authors list limits. The method learns only effects visible in the input. It cannot represent articulated rotations well. Left-right symmetry appears only if it exists in the data.

A reference implementation in Python exists under the MIT license. It needs numpy and scipy, expects aligned meshes with equal topology, and its parameters are edited directly in the source file. The README says it lacks some features of the paper, such as user priors and convergence checks ([SPLOCS repository](https://github.com/tneumann/splocs)).

The sample size for SPLOCS in the paper (55 bodies, 19 faces) is similar to ours. The paper does not test whether the localized components reach every training sample exactly, and I would expect residual error. That is a risk for our rule that every KOTOR head must be reachable (see the open risks).

### Newer approaches

- Gaussian process morphable models (Lüthi, Gerig, Jud and Vetter, TPAMI) define shape variation with a covariance function, not only with samples. Kernel-defined models need no example data, and models can be combined, for example by extending a learned model with a spline model. The paper's abstract says this ([arXiv 1603.07254](https://arxiv.org/abs/1603.07254)). The framework is open source, and its core library is listed as Apache-2.0 while its user interface module is GPL-3.0 ([Scala index](https://index.scala-lang.org/unibas-gravis/scalismo/artifacts/scalismo), secondary, unverified against the repository). This is a useful idea for smoothing the space between samples, but it needs a solver at fit time and not at edit time, and it is written in Scala.
- The MeshMonk and Laplacian ICP papers above show that classical registration is still competitive with learned methods for small data sets. The Laplacian ICP authors say they "revisit the classical approaches, which do not have such requirements and are of high utility in low data volume cases" ([FG 2023 paper](https://eprints.whiterose.ac.uk/193520/7/FG2023_68_LICP_ACCEPTED.pdf)).

I did not find a paper that applies SPLOCS or localized PCA to fewer than 55 static shapes. I treat this as an open risk.

## 3. Local, nameable sliders with bounded ranges

### Making sliders local

Three published routes give local sliders.

1. Define regions by hand on the base head, fit a model per region and blend the regions at their borders (Blanz and Vetter, Ghafourzadeh). The regions have names, such as nose or mouth, so the sliders are named from the start.
2. Let the decomposition find the support (SPLOCS). The components come out local but unnamed, so a person names them after looking at each one. The SPLOCS user mask lets a person guide where a component sits.
3. Combine both. Hand-drawn masks give names and borders, and SPLOCS or per-region PCA gives the shapes inside each mask.

Route 3 matches the kjk decision that supports follow the skin and are shaped to the anatomy. Every component is a fixed displacement field added to the base with a scalar weight, so applying it needs no solver.

### Bounding the ranges

The sources use these rules.

- In SPLOCS the weights of each component are normalized so that the largest value across the training data equals 1. A slider range of 0 to 1 (or minus 1 to 1 when negative weights are allowed) therefore covers exactly what the sample contains ([SPLOCS](https://vcai.mpi-inf.mpg.de/files/splocs.pdf)).
- FaceGen expresses each shape mode in standard deviations of its dataset, and draws random faces from a standard normal distribution. It defines "caricature" as the Mahalanobis distance from the racial mean, with the average sample at 1. Race, gender and age are separate linear offsets, and the manual notes that gender is modeled as unimodal although real distributions are likely bimodal ([FaceGen SDK manual](https://facegen.com/dl/sdk/doc/manual/indepth.html)).
- Ghafourzadeh and colleagues filter anthropometric measurements by their generative power on the data set before they offer them as controls ([paper](https://graphicsinterface.org/wp-content/uploads/gi2020-3.pdf)).

For kjk the same idea works offline. The range of each slider is set from the extremes seen in the fits, optionally with a small margin. Combinations are checked offline, by sampling many slider settings and looking for flipped triangles or very thin triangles, and any setting that fails shortens the range or fixes the slider's shape. Per the kjk decision "fix faults, not ranges", a failing range should lead to a better shaped component first, and only then to a narrower range.

## 4. Going beyond the sample with artist shapes

Three published ideas apply.

- SPLOCS accepts user constraints that decide where a component lives, so an artist can mark the region of a feature that the sample does not cover ([SPLOCS](https://vcai.mpi-inf.mpg.de/files/splocs.pdf)).
- Gaussian process models allow covariance defined without examples, and allow a learned model to be extended by another model ([arXiv 1603.07254](https://arxiv.org/abs/1603.07254)).
- ICT's face model and FaceGen combine a statistical identity space with hand-made controls. ICT has 100 PCA identity modes and 53 hand-made FACS-based expression blendshapes ([search summary of a paper](https://arxiv.org/pdf/2505.22416), secondary, and the [ICT page](https://vgl.ict.usc.edu/Data/ICTFaceModel) for the 53 expression blendshapes).

The simplest version for kjk is this. An artist sculpts directly on the base head, so the sculpt is already in correspondence. The difference between the sculpt and the base is stored as one more fixed displacement field with its own range, which the artist chooses. Data components and artist components are added in the same way. The only open question is overlap. A data component and an artist component may both move the same area, so a user who sets both could exceed the plausible range. The offline combination check above covers this.

## 5. What shipped games and tools do

### MetaHuman

The Blend tool mixes up to three presets. A control point is dragged toward or away from each preset, and the closer it is to a preset, the more that preset's features are blended in. The Blend Space for the head can be Both, Feature or Proportions ([Epic, Blend tool](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-blend-tool-in-unreal-engine)). The page does not describe the underlying model. A 2022 announcement said Mesh to MetaHuman fits the template with automated landmark tracking and matches a best-fit character from the database, but newer documentation does not confirm the database step ([search summary](https://www.metahuman.com/blog/new-release-brings-mesh-to-metahuman-to-unreal-engine-and-much-more), secondary). The output of Mesh to MetaHuman is always the standard topology, with preserved proportions, and low-poly inputs limit the accuracy ([Epic, From Custom Mesh](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-from-custom-mesh-tool-in-unreal-engine)). No landmark count is given.

### FaceGen

FaceGen's shape space is a PCA over a fixed topology. The SDK manual gives 50 symmetric shape modes and 30 asymmetric modes, with magnitudes in standard deviations. It keeps separate racial distributions, and gender and age act as linear offsets ([FaceGen SDK manual](https://facegen.com/dl/sdk/doc/manual/indepth.html)). The manual does not give the number of scans, and I could not confirm which Bethesda games use it from first-party material.

### Skyrim and the Creation Kit

Everything here is secondary (modder documentation and community wikis). Each playable race points to FaceGen data, and a copied race can reuse another race's morphs ([Creation Kit wiki, Race](https://ck.uesp.net/wiki/Race), [tutorial](https://ck.uesp.net/wiki/Tutorial_Creating_a_Playable_Race)). The head morphs are stored in TRI files. A community resource says one file holds the phoneme and expression morphs and another holds one morph per race ([Nexus forum](https://forums.nexusmods.com/topic/13507926-resource-for-creating-vanilla-facegen-sliders-for-custom-races)). The RaceMenu mod exposes TRI morphs as sliders, configured in sliders and morphs ini files, and a Blender add-on imports and exports TRI files with absolute and relative morphs ([RaceMenu-related plugin](https://skyrim.nexusmods.com/mods/36925/), [Blender TRI tools](https://www.nexusmods.com/skyrimspecialedition/mods/72539)). The key point for kjk is that the format stores one displacement per named morph per head, which is the same kind of slider we want. The sources name a female head TRI. I did not verify that a male one exists with the same structure.

### Baldur's Gate 3

Larian chose presets, not sliders, for faces and body types. Lead character artist Alena Dubrovina said scanned faces are very sensitive to small geometry changes, and that heavy reliance on sliders risked "blank and characterless" faces. The game offers four body types and acknowledged that this is an area to improve ([Game Developer interview](https://gamedeveloper.com/art/building-an-inclusive-character-creator-for-the-fantasy-world-of-baldur-s-gate-3), [80.lv summary](https://80.lv/articles/larian-explained-why-there-are-no-face-sliders-in-baldur-s-gate-3)). The article does not say how many heads exist or how variants are authored. This is a useful warning for kjk, because it argues that a small set of good heads can beat a large slider space.

### Mass Effect and Dragon Age

I found no developer talk or official document about the head morph systems of Mass Effect or Dragon Age. The public material is press coverage and modder guides. The Dragon Age Inquisition developers said body shapes vary too much between races, so they limited customization within a race to the face ([Gameranx summary](https://gameranx.com/updates/id/24418/article/dragon-age-3-inquisition-custom-creator-will-let-you-make-an-un-pretty-inquisitor/), secondary). Game Informer reported that Dragon Age The Veilguard has sliders for the forehead, brow, cheeks, jaw, chin, larynx and scalp ([Gamingbolt summary](https://gamingbolt.com/dragon-age-the-veilguard-character-creator-complexions-qunari-horn-materials-and-more-detailed), secondary). A modder page for Dragon Age Origins describes restoring 13 unused morph targets ([Nexus](https://nexusmods.com/dragonage/mods/5807), secondary). That shows the original game also stored sliders as named morph targets.

### Other tools

Reallusion's Character Creator manual has a page on creating head and body morphing sliders ([manual](https://manual.reallusion.com/Character-Creator-4/Content/ENU/4.0/06_Customizing_Morphing_Sliders/Creating-Head-and-Body-Morphing-Sliders.htm)). I did not read it. I also found no GDC Vault talk about face slider authoring.

## 6. Licenses and tooling

| Item | License or terms | Use for kjk |
|---|---|---|
| SPLOCS reference code | MIT ([repository](https://github.com/tneumann/splocs)) | Usable offline as a reference or starting point. The authors ask for citation. |
| MeshMonk | Apache-2.0 ([repository](https://github.com/TheWebMonks/meshmonk)) | Usable offline for registration experiments. |
| nricp (MATLAB) | MIT ([repository](https://github.com/charlienash/nricp)) | Reference for the optimal-step method only. |
| trimesh | MIT ([repository](https://github.com/mikedh/trimesh)) | Offline mesh loading and closest-point queries. |
| libigl | The page lists MPL-2.0 and GPL-3.0 license files ([repository](https://github.com/libigl/libigl)) | Reference for ARAP and Laplacians offline. The license mix needs a check before any code is copied. |
| Open3D | The repository page I read did not show the license (unverified) | Not needed. |
| MakeHuman base mesh and targets | CC0 1.0 for the bundled assets, AGPL 3 for the program code ([LICENSE.md](https://github.com/makehumancommunity/makehuman/blob/master/LICENSE.md)) | Targets can be copied, changed and shipped. Do not copy the program code into kjk. |
| FLAME (academic release) | No commercial use, no redistribution ([license](https://flame.is.tue.mpg.de/modellicense.html)) | Cannot be shipped or redistributed. |
| FLAME 2023 Open | CC BY 4.0, commercial use and redistribution allowed with credit ([license](https://flame.is.tue.mpg.de/modellicense.html)) | Possible as a reference head. |
| Basel Face Model 2017 and 2019 | Non-commercial research only ([BFM 2019 page](https://faces.dmi.unibas.ch/bfm/bfm2019.html)) | Cannot be used. |
| ICT Face Model | The page links a license I could not read, and sells commercial use ([ICT](https://vgl.ict.usc.edu/Data/ICTFaceModel)) | Unverified, avoid. |
| R3DS Wrap (Faceform) | Paid, from $285. Students and schools free for non-commercial use ([Faceform](https://faceform.com/)). The EULA was not read. | Useful for hand checks. Do not depend on it. |
| ZWrap | Paid plugin, terms not read | Same as Wrap. |
| Scalismo core | Listed as Apache-2.0, the UI is GPL-3.0 ([Scala index](https://index.scala-lang.org/unibas-gravis/scalismo/artifacts/scalismo), secondary) | Unlikely to be needed. |

Rust crates, checked against crates.io on 2026-11-28:

| Crate | Version | License | Note |
|---|---|---|---|
| [faer](https://crates.io/crates/faer) | 0.24.4 | MIT | General linear algebra. Sparse solvers are claimed in my memory of its documentation but I did not verify them. |
| [nalgebra-sparse](https://crates.io/crates/nalgebra-sparse) | 0.12.0 | Apache-2.0 | Sparse matrices for nalgebra. |
| [sprs](https://crates.io/crates/sprs) | 0.11.6 | MIT or Apache-2.0 | Sparse matrices. |
| [russell_sparse](https://crates.io/crates/russell_sparse) | 5.6.0 | MIT | Sparse solvers. Whether it links C libraries was not checked. |
| [kiddo](https://crates.io/crates/kiddo) | 6.3.2 | MIT or Apache-2.0 | k-d tree for nearest vertex. |
| [parry3d](https://crates.io/crates/parry3d) | 0.31.1 | Apache-2.0 | Collision library. That it offers closest point on a triangle mesh is from my memory and unverified. |
| [nalgebra](https://crates.io/crates/nalgebra) | 0.35.0 | Apache-2.0 | Linear algebra. |

The shipped part of this plan needs only vector addition, so none of these crates is required at runtime. They matter only if we port the registration or the decomposition to Rust, which the project rule asks for anything heavy to compute.

## 7. Sliders that each mean one measurable thing

David wants every slider to mean one thing a person understands, such as "eyebrow width" or "eyebrow depth", and never a vague "eyebrow shape". The candidate method has three steps. First, define each slider as one measurable feature. Second, measure that feature on every fitted head. Third, regress the shape change onto that measure inside the slider's zone. A regression here means finding the displacement of each vertex that best explains how the vertex moves when the measure changes, in the least-squares sense. This section covers the published precedent, how to keep sliders independent, how many heads are needed, and what to do with the shape that no named slider explains.

### What the papers did

- Blanz and Vetter (1999) define an attribute such as gender, fullness of the face or a hooked nose from a set of faces with hand-assigned labels. The direction is the label-weighted sum of the differences between each face and the mean. The paper states the assumption behind it: the attribute is a linear function of the face, so there is a single best direction for the whole face space. It adds that shape and texture changes "will manipulate a specific attribute while keeping all other attributes as constant as possible" ([Blanz and Vetter 1999](https://www.cs.princeton.edu/courses/archive/spring11/cos598A/pdfs/Blanz99.pdf), section 3.1, read in full). The paper also notes that some attributes, such as the width of the mouth, relate to biophysical measurements, while others, such as femininity, "can hardly be described by numbers". Our sliders are all of the first kind.
- Allen, Curless and Popovic (2003) fit one template to 250 body scans, starting from 74 sparse markers, with one affine transformation per template vertex. This is the same family of fit as the one in section 1. Their section 4.3 then learns a linear mapping M between several controls (height, weight, age, sex) and the PCA weights. The matrix is solved with a pseudoinverse of the feature matrix, and the paper applies the mapping to an existing person by adding the change in controls ([Allen et al. 2003](https://www.cs.princeton.edu/courses/archive/spr11/cos598A/pdfs/Allen03.pdf), read in full). PCA was run separately on the male and female data.
- The companion paper by the same authors shows why several measures must be regressed together. A regression on a single measure, bitragion breadth (head breadth), also made the body taller and larger, so "these edits are not independent". Regressing six measures together removed this: the height stayed the same in every column except the one where it was edited, and the head breadth stayed constant except in its own column ([Allen et al. 2004](https://grail.cs.washington.edu/projects/digital-human/pub/allen04exploring.pdf), read in full).
- Ghafourzadeh et al. (2020) apply the same idea to faces, per part. A mapping matrix is computed by pseudoinverse from anthropometric measurements to the eigenvector weights of each part. They found that using more measurements does not lower the error: with all the measurements of the nose and the facial mask, they got "odd-looking" faces, so they select measurements per part by adding one at a time while the reconstruction improves. Their selected sets have between 8 and 11 measurements for the mouth and the ear. They then edited 135 faces with 1,000 random edits and compared the prescribed value of a measurement with the value measured on the edited mesh. Their part-based model came closest, SPLOCS second and clustered PCA worst ([paper](https://graphicsinterface.org/wp-content/uploads/gi2020-3.pdf), sections 6 and 8, read in full).
- Body Talk (Streuber et al., SIGGRAPH 2016) learns a linear function from crowd ratings of words such as "big" or "pear shape" to body shape parameters, with about 15 raters per body and 30 words or fewer ([MPI page](https://ps.is.tuebingen.mpg.de/publications/streuber-siggraph-2016), secondary). It is relevant only if a feature has no geometric measure. Our sliders have measures, so it is a fallback.

All of these regress onto PCA weights. For kjk the same regression can be done directly on vertex displacements. For each vertex v in the zone, find the vector b_k(v) such that the displacement of v from the base is the sum over the measures k of b_k(v) times the measure value, plus a constant. The set of vectors b_k over the zone is the slider's fixed displacement field. This is a direct push of the skin with no solver at edit time, and it does not lose anything to PCA truncation. I derived this step myself from the Allen equations, and it is not taken from a paper.

### Making sliders independent

The papers give two kinds of independence, and they differ.

1. Independence of the measures. If the regression includes all the measures of a zone at once, the coefficient of one measure is its effect with the others held fixed. Allen et al. 2004 show this working on bodies, as described above. This is the first and most important step. It fails when two measures move together in the sample, for example if every KOTOR head with wide brows also has deep brows. In that case the fit cannot tell the two fields apart. A check I would add, which is standard statistics and not from these papers, is to compute the correlation between every pair of measures in a zone, and to refuse or redefine a pair that correlates above about 0.8.
2. Independence of the result. The regression is only approximate, so after fitting, pushing slider k can still change the measure j a little. This can be measured exactly, because the measures are defined on the base head and can be computed on any displaced copy of it. Push each slider by one unit, measure all the measures, and put the changes into a square table with one row per measure and one column per slider. If this table is not the identity, multiply the stored fields by its inverse. After that, each slider changes its own measure by one unit and the others by zero, to the first order. This correction is my own derivation. It is the same kind of step as the projection onto directions perpendicular to the other directions that image-editing papers use for face attributes in generative networks ([example, arXiv 2004.06904](https://arxiv.org/pdf/2004.06904), secondary), but I found no paper that applies it to a morphable head model.

Ghafourzadeh et al. go the other way on purpose. When the user changes one measurement, the system moves the other measurements by the Pearson correlation seen in the data, so that faces stay realistic ([paper](https://graphicsinterface.org/wp-content/uploads/gi2020-3.pdf), section 6.3). David's rule is the opposite, so we would not copy that part. We can still offer it later as a separate "keep proportions" switch.

Independence is only about the measure. A slider called "eyebrow width" can still move the skin around the brow in a way that a person notices, because the real heads do. The zone mask limits this. The close-up check from the head work rules shows it.

### How many heads each slider needs

I found no paper that states a minimum. The published setups were these.

| Work | Heads or scans | Measures regressed together |
|---|---|---|
| Allen et al. 2004, bodies | 250 scans | 6 |
| Ghafourzadeh et al. 2020, faces | 135 scans, 19 for validation | up to 11 per part |
| Blanz and Vetter 1999, faces | 200 scans | one attribute at a time |

Those are 12 to 40 heads per measure. A common rule of thumb in regression, which is from general statistics and not from these papers, is at least 10 samples per predictor. With 25 to 30 heads per sex, that allows about 2 or 3 measures regressed together in one zone. Three further limits apply.

- The measure must vary across the sample. A slider can only be as wide as the spread of its measure, and a spread smaller than the fitting error of the measure gives noise. For each measure, compare its standard deviation across the heads with the error of re-measuring a head after a re-fit. If the ratio is under about 3, the measure is a poor basis for a slider.
- Each zone should have its own small set of measures. Ghafourzadeh et al. found that the measures that help the nose are not those that help the mouth.
- Pooling the two sexes gives about 57 heads and allows one more measure per zone, with sex as one extra predictor. This only works if the two base heads share the same vertex numbering. That is a design choice, because a shared numbering also lets one slider field be shared by men and women. It is unproven.

Two cheap safeguards apply at any sample size. Use leave-one-out testing: refit without one head, then predict that head's measures from its sliders and compare. Use ridge regression, which shrinks the coefficients toward zero, and compare it against the plain fit.

### What to do with shape that no slider explains

After the regressions, each fitted head keeps a residual, which is the part of its displacement that the named sliders do not explain. The residual can be large when a zone has few measures. There are four ways to handle it, and I recommend using the first three in order.

1. Measure how much is left. Report, per zone and per head, the share of the displacement that the named sliders explain, and the remaining distance in millimetres or in units of the head's width.
2. Look for a missing feature. Run SPLOCS or PCA on the residuals of one zone. If a residual component is large, look at it, and see if a measurable feature describes it, such as "nostril flare" or "lip fullness". If so, define that measure and regress again. This is the loop that Ghafourzadeh et al. use in reverse, when they test measures one at a time against the reconstruction error.
3. Keep what stays as named leftover sliders. If the leftover is still needed to reach a KOTOR head, keep the leading residual components as extra sliders, and name them after what they do once someone has looked at them. Each of them is still a real shape from the data.
4. Do not keep a per-head residual as hidden data. A residual stored for each head and applied when a head's preset is chosen would make each KOTOR head reachable, but it would be a preset, not a slider. The rule that any head is reachable from any other by sliders alone excludes this.

The count of leftover sliders is bounded. Per sex there are at most N minus 1 independent shapes among N heads. If the named sliders take 2 or 3 per zone, the leftovers fill the remaining dimensions of that zone.

### What this section does not cover

- I found no study that tests measure-based regression on fewer than about 100 face shapes.
- I found no study of the cross-talk correction in section "Making sliders independent". It is simple algebra, but it has to be tested on our heads.
- Measures defined from landmarks depend on how well the fit places those landmarks. A measure is only as good as the fit, so the measures should be checked on the fitted head and on the original KOTOR head.

## 8. Reusing MakeHuman targets as artist shapes

The idea is to take the artist-made slider shapes of MakeHuman, which it calls targets, and carry them onto our own base head. A target is a set of vertex offsets from the MakeHuman base mesh. This section covers the license, how to carry a target across, and the risks.

### License of the MakeHuman base mesh and targets

The primary source is the file LICENSE.md in the official repository [makehumancommunity/makehuman](https://github.com/makehumancommunity/makehuman/blob/master/LICENSE.md), read in full through its raw text.

- The program code is under the GNU Affero General Public License, version 3 or later. This covers the Python files, scripts, shaders and the user interface images.
- The assets are released under CC0 1.0 Universal. The file lists the assets as "the base mesh and proxies", "targets and modifiers", textures, clothes, and poses and expressions. It says the intention is "that anyone can do whatever they want with it."
- The project claims no rights over output such as exports to files, saved model files, renderings and screenshots.
- Third-party assets downloaded from the asset repositories keep their own licenses, and the user must check each one.

The community's own FAQ on the license change of 2020 adds that before 2020 the targets and the base mesh were treated as source code under the AGPL, and that recreating them was prohibited. After the change it says "Targets are CC0 no matter how you got hold of them" and that the base mesh and proxies are "considered graphical assets, covered by CC0". It also says the team believes it caught "most places" where the old setup appears, and asks users to report leftovers ([FAQ](https://static.makehumancommunity.org/oldsite/faq/what_changed_regarding_the_license_in_2020.html)). The license page of the community says that all core assets are shared under CC0 ([license page](https://static.makehumancommunity.org/about/license.html)).

Three limits remain.

1. The raw file of a second repository, makehuman-assets, could not be read (the paths I tried returned 404), so I verified the license only in the main repository and in the community pages.
2. The FAQ says some places may still say AGPL. Before shipping a target, check the header or the license file next to the file in the exact release we copy. A target that is not part of the bundled core assets, such as one from a third-party repository, keeps its own license.
3. Older community pages say that targets derived from MakeHuman targets had to be AGPL. The 2020 change replaced that rule. I found the old statement only in a search summary, so I treat it as superseded. I am not a lawyer, and the CC0 text itself is the final authority.

For kjk, a CC0 target can be copied, changed and shipped without attribution. A courtesy credit is still wise, because the project is a community of volunteers.

### Carrying a target onto our base

The two heads need a correspondence. The route is to fit the MakeHuman base head and our base head onto each other with the registration of section 1, in both directions if possible, using landmarks on the shared features. After that, every vertex of our base has a position on the MakeHuman surface (a triangle and barycentric coordinates), and every MakeHuman vertex has one on ours.

Two transfer methods apply.

**Displacement transfer through the correspondence.** For each vertex v of our base, find the matching point on the MakeHuman base, and sample the target's offset there by interpolating the offsets of the triangle's three vertices. The sampled offset is the displacement of v. Three details matter.
- The offset is a vector in MakeHuman's axes. If the two heads differ in orientation or proportion, express it in a local frame (the surface normal and two tangents) at the matching point, and rebuild it in the same local frame on our base. Without this, a target that pushes the cheek outward will push in the wrong direction wherever the surfaces are tilted differently.
- The offset must be scaled to our head. A simple scale uses the ratio between the two heads' sizes, such as the distance between the eye corners or the width of the face. A local scale per zone is more accurate.
- Offsets are sampled, so a target defined on a dense mesh loses detail that is finer than our base's vertex spacing. That is partly the goal (see the risks below).

This method is a plain linear map, so the result is again one fixed displacement field, which keeps the rule of no solver at edit time. Its weakness is that it copies vectors without checking that the surface stays well formed, so large target moves can produce skewed or flipped triangles on our base.

**Deformation transfer (Sumner and Popovic 2004).** Instead of copying vectors, the method copies how each source triangle changes. For each triangle of the source it computes the affine transformation (rotation, scale and skew) that takes the triangle from its original shape to its deformed shape. A correspondence between source and target triangles gives each target triangle its ideal transformation. These ideal transformations disagree at shared vertices, so the method solves one linear least-squares problem for new target vertex positions that match them as closely as possible while staying connected. The matrix is factored once, so each further deformation needs only a back-substitution. The paper says the source and target need not share the same number of vertices, triangles or connectivity, and that the algorithm is designed for the case of "a clear semantic correspondence" between the two meshes. The authors found the correspondence with an iterative closest point fit aided by a few user-selected marker points, then matched triangles by centroid proximity. They say this is similar to the template fitting of Allen et al. ([Sumner and Popovic 2004](https://people.engr.tamu.edu/schaefer/teaching/689_Fall2006/sumner-2004-dtt.pdf), read in full). The paper includes an example that applies scanned facial deformations to a digital character. It states as its most conspicuous limit the need for "gross similarity" between source and target. Two heads are grossly similar, so this holds for us.

The two methods differ in what they preserve. Displacement transfer keeps the absolute shape of the push. Deformation transfer keeps the local change of shape, so it adapts to a target head with other proportions, and it tends to keep triangles well formed. Because it solves a system, it must be run once per target offline. The stored result is again a plain displacement field for our base, so no solver runs at edit time. The method is described in a 2004 paper. I did not check whether a patent covers it, and the transfer of garment draping in one search hit suggests that the idea is used commercially ([search result](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10777022), not read).

My recommendation, from reasoning and not from a paper that compares them on heads, is to try displacement transfer in local frames first, since it is simple and linear, and to switch to deformation transfer for the targets where it produces flipped or stretched triangles. In both cases, apply the transfer only inside the zone that the target is named for (see below).

Where our base is the only mesh, there is a third route that avoids the transfer entirely. Let an artist re-sculpt the shape on our base using the MakeHuman target as a reference. This is slower, but the result is a true artist shape on our topology.

### Risks

1. **Fine realistic detail brings folds back.** MakeHuman targets may carry high-frequency detail that a smoother base cannot carry, and any detail finer than our vertex spacing is either lost or turns into creases. This is the kind of fault that started this whole study. Low-pass the transferred field: smooth the displacement over the base surface with a few Laplacian smoothing steps, or project it onto the lowest modes of the base's Laplacian, and check the result with a fold measure (flipped triangles and the change in triangle area) on the base before accepting a target. The measure should be computed with the target at its full range and at its full range together with other sliders of the same zone.
2. **Targets move more than their named zone.** An artist's target may shift neighboring skin, the neck or the skull slightly, which breaks the rule that each slider means one thing. Multiply each transferred field by the soft zone mask of the slider, which is measured along the skin as the project already decided. Then measure the slider with the method of section 7: apply it, re-measure every other measure, and require the cross-talk to stay near zero.
3. **Scale and proportion differences.** MakeHuman's base head has different proportions from ours and from a KOTOR head, and its targets are sized for its mesh. Scale offsets per zone (see above). Check that one full unit of the slider moves our base by an amount similar to its range in the data-driven sliders, so that the artist sliders and the data sliders are comparable.
4. **Targets may not be anchored to named features.** The slider's meaning must be a measure (section 7). A MakeHuman target is usually named by the artist, such as "nose width", and the transferred shape may not change the measure we define for that name. Compute the measure change after the transfer, and rename the slider if it differs.
5. **Mismatched ranges and negative directions.** MakeHuman modifiers often combine several targets for the two ends of one slider. Check what each end does, and keep only the ends that make sense on our head.
6. **Mixing styles.** Our data-derived sliders come from KOTOR heads, which are stylized low-poly faces, while MakeHuman targets come from a realistic adult body model. A realistic wrinkle or lip detail may look out of place next to KOTOR's smooth faces. This is a visual risk that only a viewer comparison can settle, so every transferred target must be viewed next to the KOTOR original in the viewer before it counts as done.
7. **License drift.** The 2020 FAQ says some places may still say AGPL. Keep a note of the exact release and file of each target we copy.

I did not verify the MakeHuman target file format, its vertex count or how its modifiers combine targets. These facts come from my general knowledge and need a check against the repository before work starts.

## Recommended pipeline for kjk

### Registration

1. Build the two base heads (male and female) with an artist, with clean topology, uv layout, eye sockets and mouth bag, and with the symmetric structure that FaceGen shows to be useful.
2. Clean each KOTOR head. Separate the skin from the eyes, hair and teeth. Close holes. Mark each head's vertex normals and boundary.
3. Place 40 to 70 landmark pairs on every head by hand, once. Cover the outline of the eyes, brows, nose, lips, jaw and ears. Place the same set on the base once. This is within the published range (11 to about 110 points).
4. Fit in stages. First a similarity transform from the landmarks. Then an ARAP or Laplacian deformation driven only by the landmarks. Then optimal-step non-rigid ICP with a decreasing stiffness schedule, using the closest point on the target surface and a two-directional distance, with a high landmark weight in early stages.
5. Keep all fine detail from the base. Do not let stiffness fall as low as it would for a dense scan.
6. Check each fit with numbers and pictures in the kjk viewer. Report the landmark error, the two-directional surface error, the count of flipped triangles and the change in triangle area.
7. After the first round, replace the base with the mean of the fits (the simple form of coregistration), re-fit, and compare. Do not copy the patented joint optimization.
8. Start with MeshMonk (Apache-2.0) to test whether a ready implementation reaches acceptable fits, and write our own optimal-step solver in Python with scipy sparse if it does not. Port to Rust only if the fit loop becomes too slow.

### Model

- Use a hybrid region and sparse model, separately per sex.
- First define named regions by hand on the base (forehead, brows, eyes, nose, cheeks, mouth, chin, jaw, ears, neck), as soft masks measured along the skin.
- Inside and across the masks, learn components with SPLOCS using the paint-a-mask option and non-negative weights for one-sided features (such as a wider nose) and signed weights where the sample shows both directions.
- Define each slider as one measurable feature (section 7). A measure is a distance or an offset between fixed vertices of the base, so it can be computed on every fitted head. Examples are "eyebrow width" and "eyebrow depth". Use at most 2 or 3 measures per zone with 25 to 30 heads.
- Regress the displacement of each vertex in the zone onto all the measures of that zone together, with ridge shrinkage. The result is one fixed displacement field per slider. Then push each slider by one unit, re-measure all the measures, and multiply the fields by the inverse of the resulting cross-talk table so that a slider changes only its own measure.
- Use SPLOCS only on what remains. Run it on the residuals of each zone to find shapes that need a new measure, and keep the leading ones as extra named sliders.
- Name each leftover component by looking at it. Keep the set small, as the project has already decided.
- Each slider is one stored displacement field. At edit time the head is the base plus the sum of weight times field. Nothing is solved.

### Reaching every head

The rule that any KOTOR head can be reached from any other needs an explicit test. After fitting, reconstruct every head from the sliders alone and measure the error per region. If a head is not reached, add components until it is, or add the missing shape as a component taken from that head's fit residual. The set stays data-driven, because each component is a real shape.

### Ranges

Set each range to the min and max of the sample weights, normalized as SPLOCS does, with a small margin chosen by looking at close-ups. Sample many slider combinations offline and check for flipped triangles. Fix the component's shape when a combination fails.

### Artist shapes

MakeHuman's CC0 targets are the first source of artist shapes (section 8). After both base heads are fitted to the MakeHuman base, carry each wanted target over by displacement transfer in local frames, or by deformation transfer where triangles flip, then multiply it by the slider's zone mask, smooth it so that it adds no folds, and measure it with the section 7 measure and the cross-talk table before it is kept. Targets that fail these checks are re-sculpted by an artist on our base.

Artists sculpt directly on the base head. The difference from the base becomes another component with an artist-chosen range. Artist and data components are added the same way. Sculpts are for features the 57 heads cannot show, such as extreme noses or skin folds the user asks for.

### Tools and licenses

Use trimesh, scipy and numpy for offline glue, SPLOCS (MIT) and MeshMonk (Apache-2.0) as references, and Rust only for loading base and fields and adding them. Do not use FLAME (academic), the Basel model or ICT as inputs. FLAME 2023 Open (CC BY 4.0) may serve as a visual reference. Use Wrap only for hand checks, until its license is read.

## Open risks

1. No published result covers fitting a dense template to a target one tenth its size. The fit may place small features with an error of one target triangle. This should be tested first, on five heads.
2. With 25 to 30 heads per sex, localized components may not reproduce every head, which would break the reachability rule. The SPLOCS paper gives no result below 55 static shapes.
3. Pooling both sexes would double the data, but the base heads differ, and the interplay with a per-sex base is unproven.
4. Sparse localized components are not named by the method. Naming and merging them is manual work, and two components can overlap in an area where the user expects one slider.
5. Landmark placement for 57 heads is hand work. It is affordable, but a systematic error in placement will show up in every slider.
6. Point sliding in non-rigid ICP can damage correspondence even when the surface fit is good. A check on landmark residuals and a check on texture position are needed.
7. The Tena region model and the coregistration method are patented (Disney and the Max Planck Society or its partners, by the patent listings). Our plan avoids their interactive solve and their joint optimization, but the patent claims were not read.
8. The licenses of Wrap, ZWrap, ICT and Open3D, were not verified. The MakeHuman asset license was verified in the main repository only (see section 8).
9. Fitting the original ears, eyelids and mouths at low resolution may need extra landmarks, and some KOTOR heads may not have these features at all.
10. Measure-based sliders may be weak or noisy where the 57 KOTOR heads barely differ in a feature, and two measures may move together in the sample so that they cannot be separated. Both need a check per measure before a slider is built.
11. The cross-talk correction is untested in the literature and may amplify noise when two sliders are nearly the same.
12. MakeHuman targets carried onto our base may bring back folds, may move more than their named zone, and may be the wrong size. Each needs the checks in section 8 before it becomes a slider.
13. The license of some MakeHuman files may still say AGPL, as the project's own FAQ admits, so the release and file of each target must be recorded.
14. Plausibility of combined sliders is checked offline by sampling, not at edit time. A combination the sampling misses can still look wrong.

## What I could not find

- The original Amberg et al. paper text, its stiffness schedule and its reported timings.
- Any paper on fitting a template to a coarser target mesh.
- Any minimum landmark count for Wrap or for non-rigid ICP.
- Any GDC or official developer account of the head morph systems of Mass Effect, Dragon Age or Skyrim.
- The license texts of the Wrap end-user agreement and of the free ICT release.
- The raw license file of the makehuman-assets repository, and the file format of MakeHuman targets.
- Any application of SPLOCS to fewer than 55 static shapes.
- Any published minimum number of heads per regressed measure, or any use of measure-based regression on fewer than about 100 face shapes.
