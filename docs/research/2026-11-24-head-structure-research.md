# How professional systems split the head

This note was written on 2026-11-24. It answers three questions for the chin, jaw and throat work. The first question is how professional head systems divide the head into editable regions and blend the seams. The second is whether any of them keep the back of the head fixed or attach the face to the neck at an adjustable angle. The third is which anthropometric landmarks define the chin, jaw, ear and neck, and how they are found on 3D heads.

The structure being tested is the one David is considering. It has a "face" region from the forehead down to the chin and back to just in front of the ears. That region is attached to the throat and neck at an adjustable angle. The back of the head is always identical, and the ears slide over the skin.

Every claim below links to the source that owns it. Where a source could not be read, or where the only evidence is a community forum, the text says so. The last section, "What this means for our head", gives the conclusions.

Some words used throughout:
- **Face region** is the part of a head model that a system lets the user shape statistically or with sliders.
- **Seam** is the line where two regions of the mesh meet.
- **Soft tissue landmark** is a point on the skin. A hard tissue landmark is a point on the bone.

## 1. FLAME

FLAME is the head model of the Max Planck Institute. It is the closest published example of a head and neck with an articulated neck and jaw.

### Joints

The model has four joints. The paper says that FLAME "uses standard vertex based linear blend skinning (LBS) with corrective blendshapes, with N = 5023 vertices, K = 4 joints (neck, jaw, and eyeballs)". The paper also says that each pose vector holds "K + 1 rotation vectors", which is "one three-dimensional rotation vector per joint plus the global rotation". The source is section 3 of the [FLAME paper](https://download.is.tue.mpg.de/flame/flame_paper.pdf).

The paper states why the neck is in the model. It says "we model the head and neck together. This allows the head to rotate relative to the neck and we learn pose-dependent blendshapes to capture how the neck deforms during rotation." It names "the protrusion of neck tendons during rotation" as an effect that the corrective shapes capture. The same paper says the model has "pose-dependent blendshapes for the jaw and neck".

The joint positions are not fixed. The paper says "different face shapes imply different joint locations", so a joint regression matrix computes each joint from the mesh vertices. The jaw and neck joints therefore move when the head shape changes.

### Code

The [FLAME_PyTorch code](https://raw.githubusercontent.com/soubhiksanyal/FLAME_PyTorch/master/flame_pytorch/flame.py) sets `self.NECK_IDX = 1`. It creates a neck pose of shape `[batch_size, 3]` that is zero and not trainable. It builds the full pose with `torch.cat([pose_params[:, :3], neck_pose, pose_params[:, 3:], eye_pose], dim=1)`. The first three values are the global rotation, then comes the neck, then the remaining pose values, then the eyes.

The code has no separately named jaw parameter. The jaw is therefore inside `pose_params[:, 3:]`. That is an inference from the joint order, because the code does not say it. I did not read the kinematic tree itself, so I cannot say from the code alone which joint is the parent of the jaw.

### What FLAME holds fixed

FLAME does not hold the back of the head fixed. Its shape space covers the whole head and neck, and the shape basis is learned by PCA over registrations of full heads. The paper says that "FLAME models the face, full head, and neck".

The training code does treat the back of the head differently from the face. Section 5 of the paper says "we use higher coupling weights for the back of the head, back of the neck, and the eyeballs". The reason it gives is that scan noise is "significantly higher in hair regions". A high coupling weight keeps those vertices close to the model. The paper also says that "a high coupling weight prevents the registration from effectively capturing the motion" in regions such as the forehead, so the face region gets a low weight of 3.0 and all other vertices get 30.0.

The head rotation sequences were registered so that "only the vertices in the neck region are allowed to leave the model space", while "all other vertices stay in model space". The paper says this adds robustness when the head is turned and the face is partly hidden.

### Known problems at the boundary

The paper reports three problems that bear on our question. The first is that the region where the registration changes from face to non-face settings causes a small error. It says the "transition between the face and non-face part causes a slightly enlarged error at the boundary of the mask, noticeable at the forehead".

The second is missing data. The paper says that regions of higher distance "are mostly caused by missing data (at the neck, below the chin, or at the ears)".

The third is a limit the authors state themselves. They write that using a rigid stabilization method could improve the separation of shape and pose, "but this would require a significant amount of work" because "reasoning about the underlying skull is needed". So FLAME does not model the skull or the jaw bone. Its jaw is a rotation joint on a skin surface.

## 2. The Basel and Blanz and Vetter morphable models

Blanz and Vetter built the first widely used 3D morphable face model. The [1999 SIGGRAPH paper](https://www.cs.princeton.edu/courses/archive/spring11/cos598A/pdfs/Blanz99.pdf) describes two choices that matter here.

The first is the region split. The paper says the expressiveness of the model "can be increased by dividing faces into independent subregions that are morphed independently, for example into eyes, nose, mouth and a surrounding region". It adds that "a complete 3D face is generated by computing linear combinations for each segment separately and blending them at the borders according to an algorithm proposed for images". The blending algorithm is cited to an image method, which is the Burt and Adelson pyramid blend. That attribution to the pyramid method comes from a patent that cites the paper, so I did not confirm it in the paper's text.

The second is the crop. The authors cut each scan with "a vertical cut behind the ears, a horizontal cut to remove the shoulders". They state that the model "is restricted to the face area" and that "the missing part of the head can be automatically replaced by a standard hair style or a hat". The back of the head is therefore not modelled at all in that model. It is replaced by a standard part.

## 3. FaceGen

FaceGen is a statistical face generator and SDK for 3D heads. Its SDK manual states its region rules plainly. All quotes come from the [FaceGen SDK in-depth manual](https://facegen.com/dl/sdk/doc/manual/indepth.html).

- The shape model is "statistically defined only over the face region".
- The face region "covers from about half-way up the forehead to just below where the chin meets the neck" and "does not include the ears".
- "Shape modification in areas outside of this face region are just extrapolations from the face region shape statistics."
- "There are no specific controls for the ears, neck or back of the head."
- The colour model is "constrained to force the colour around the middle of the neck and below to be constant, for simpler integration".
- The detail texture covers the region "from about half-way up the forehead", around "in front of the ears, and down to the neck just below the jaw".
- "The Aqua model set, however has a SAM for the face area (including the eyes) and a SAM for the back of the head."

FaceGen is the closest match to the user's idea in one respect. Its edited region ends at mid forehead, just below the chin and in front of the ears, which is almost exactly the face region the user describes. It differs in two ways. The parts outside the region are extrapolated from the face, so they are not fixed. The ears have no controls at all.

## 4. MetaHuman

MetaHuman is Epic's character system. Its documentation describes the head and the body as separate parts joined at the neck.

### Head and body split

The [MetaHuman DNA page](https://dev.epicgames.com/documentation/metahuman/metahuman-dna-rig-definition-and-rig-operation) says that exporting from a modelling tool produces "a character's head and body as separate DNA files". Three joints named `FACIAL_C_Neck1Root`, `FACIAL_C_Neck2Root` and `FACIAL_C_FacialRoot` "need to be matched to the body at all times". The body rig owns the joints `neck_01`, `neck_02` and `head`.

The [DNA calibration repository](https://github.com/EpicGames/MetaHuman-DNA-Calibration) says that `neck_01`, `neck_02` and `FACIAL_C_FacialRoot` are the joints "used for connecting head with body" and that they should not be removed or renamed.

The DNA page also lists the regions of the face rig. It defines them through joint groups for the forehead, eyes and eyelids, eye corners, cheeks, nose, lips, jaw, tongue and teeth. It names the jaw line among the "volume joints" that are placed automatically, and it names the skull, jaw and chin among the volume joints that are not placed automatically. The page does not list the ears as a region.

### Adjustable neck angle

The [Head Transform page](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-head-transform-tool-in-unreal-engine) lists a head parameter called Align Neck to Body. It "realigns the neck to the body to keep a seamless transition after you edit the head". The [Head Sculpt page](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-head-sculpt-tool-in-unreal-engine) lists the same control. MetaHuman therefore edits the head and then re-aligns the neck, instead of letting the user set a neck angle.

### Seam handling

The [From Custom Mesh page](https://dev.epicgames.com/documentation/metahuman/metahuman-creator-from-custom-mesh-tool-in-unreal-engine) describes the seam in the most detail. It says that with separate head and body meshes, "the head and body parts must align closely in the neck seam area". It says "large differences between head and body proportions produce a poor neck seam" and that "smaller gaps blend nicely". Its Advanced Features tab has "Apply Neck Seam Smoothing" and "Seam Rings", which is "the number of rings around the neck seam to apply smoothing over".

### What I could not find

The MetaHuman pages I read do not say which parts of the skull or the ears are fixed. They do not describe how the ears or the back of the head behave when the face is sculpted. The Head Sculpt page describes only the eye area in detail. I did not find a primary source on how Mesh to MetaHuman treats the ears.

## 5. The Liverpool York Head Model

The Liverpool York Head Model is the only published statistical model I found that models the cranium and the face together and then tests holding one fixed. The paper is [Dai, Pears, Smith and Duncan, 2019](https://eprints.whiterose.ac.uk/152781/8/Dai2019_Article_StatisticalModelingOfCraniofac.pdf), trained on the Headspace scans of 1,212 people.

The paper says that "the cranium and neck region dominate the face in terms of surface area, yet are largely devoid of distinctive features". It says this makes correspondence difficult and "risks sacrificing quality of correspondence in the face area".

Its flexibility experiment is the most useful result for us. The authors "largely fix the shape of the cranium and reconstruct the full head from that shape, while permitting the shape of the face to vary". They report that "most variation occurs over the chin region, which may have a wide range of forms (shapes and sizes) for a given cranium". They explain it with this sentence. "Perhaps this is unsurprising, as the jaw is distant from the cranium and is a separate bone."

The reverse also works. Reconstructing from the face only gives a cranium whose "principal variation" is "from high/short to low/long". The authors say this "offers a way to augment existing face models with a cranium".

On the ears, the paper says the template has to be adapted to each scan before registration. It says the template has to have "the same size and position of local facial parts (e.g. eyes, nose, mouth and ears) as the scan". It adds landmarks "around the ear region to better control template adaptation, otherwise the final template around the ear region will be poor for many subjects". It uses three non-collinear ear landmarks for ear alignment. A companion thesis, which I only saw in a search summary, reports building a separate ear model and merging it with the head model.

## 6. Character Creator, Headshot and the games

I looked for primary documentation on Character Creator 4, Headshot, Black Desert Online, Skyrim, Fallout 4, The Sims 4 and Cyberpunk 2077. I found almost none that describes how the head is divided.

### Character Creator 4 and Headshot

The [Headshot manual](https://manual.reallusion.com/Headshot_Plugin/ENU/3.0/07-Shape-Adjustment/Blending-Morph-1400-and-Embedded-Sliders.htm) says only that the Headshot node has "more than 1000 sliders". It does not describe how they are grouped, and it does not describe neck handling. A [Reallusion magazine article](https://magazine.reallusion.com/2022/03/01/) lists an expression morph set with Jaw, Head, Neck and Ear groups. That article is about the expression set, not about identity shape. I could not verify how the identity sliders divide the head.

### Skyrim and Fallout 4

I found no official Bethesda document on face regions. The evidence is community modding forums, so it is weaker.
- Modders report that a Skyrim head is a separate mesh from the body, with the neck shape stored as a morph in the head's TRI file. They trace neck seams to weight mismatches between head and body and to skin tone differences. See the [Nexus thread on 3D modelling](https://forums.nexusmods.com/topic/8015938-le-3d-modeling-in-blender-279) and the [Nexus thread on a neck seam issue](https://forums.nexusmods.com/topic/7283406-le-neck-seam-issue).
- Modders report that Fallout 4 uses "a bunch of bones" for most facial customization, and that the face texture record covers only the front half of the head. They report that the rear of the head uses the body textures by default, which is "a common source of the neck seam". See the [Nexus Fallout 4 mod page 67559](https://www.nexusmods.com/fallout4/mods/67559) and the [Nexus thread on unique face textures](https://forums.nexusmods.com/topic/7827103-why-unique-face-texture-dont-show-on-unique-player-and-follower-mods-etc-and-how-to-fix-it).

These reports are consistent with a design where the face is a separate, customised surface and the rest of the head is a standard surface. I could not confirm that from a Bethesda source.

### Black Desert Online, The Sims 4 and Cyberpunk 2077

I found no developer talk or technical document for any of these three. The only Black Desert material was press coverage, for example [this Engadget item](https://www.engadget.com/2014/04/22/black-deserts-character-creation-profiled-in-video/). It says nothing about regions or seams. I make no claim about how these games divide the head.

## 7. Clinical region splits on 3D photographs

Clinical 3D photography has a clear, published way to cut the face from the neck. [Buitenhuis and colleagues, 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9736147) split 3D photographs into right face, left face, submental and neck regions with planes built from landmarks. Their table says this about the planes.
- The face and submental regions are split by a plane through the left and right otobasion inferius and the soft tissue pogonion.
- The submental and neck regions are split by a plane through the left and right otobasion inferius and the soft tissue hyoid point.
- The back of the face is cut by a "head posterior" plane through the left and right otobasion inferius and one otobasion superius.

This is a useful reference for our boundary, because it places the lower edge of the face at the ear's lowest attachment and the chin, and it places the back edge at the ear's attachment.

## 8. Landmark definitions

Farkas's book, Anthropometry of the Head and Face (1994), is the standard source for the soft tissue landmarks. The book is not freely available, so I could not quote it directly. The definitions below come from papers that cite it and reproduce its wording. Each paper says which landmarks it takes from Farkas. Where the wording differs between papers, both are given.

### Chin

- **Pogonion.** "The most anterior midpoint of the chin." This wording is in [Al-baker and colleagues, 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742), which says that its landmarks are "defined by (Farkas, 1994)" except two that it marks. A second paper says "the most protrusive anterior sagittal midline point of the chin" ([El Minawi and colleagues, 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9116947)).
- **Gnathion.** "Midline point on the inferior border of the mandible" ([Al-baker 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742)). Another paper says "the lowest median landmark on the inferior aspect of the mandible" ([El Minawi 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9116947)).
- **Menton.** The Nobel Biocare help page, [DTX Studio 3D cephalometric landmarks](https://helpfiles.dtxstudio.com/Help/d3d046fb-52e8-4b33-9f51-d3fd98ca3ed4/2.1/EN/3D_cephalometric_soft_tissue_landmarks.htm), defines soft tissue gnathion as "the most inferior midpoint on the soft tissue contour of the chin" and lists it as "(or menton)". So the soft tissue chin bottom is called gnathion in Farkas's scheme, and menton is the name for the same place on the bone. I did not find a separate Farkas wording for menton.
- **Sublabiale.** "Midpoint along the inferior margin of the cutaneous lower lip (labiomental sulcus)" ([Al-baker 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742)). The DTX page says "the most posterior midpoint on the labiomental soft tissue contour".

### Jaw

- **Gonion.** "The most lateral point on the soft tissue contour of each mandibular angle located at the intersection of the tangent lines of the posterior border and the inferior border of the margin of the lower face" ([Al-baker 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742)). The Buitenhuis table gives a different construction, which is "the most posterior inferior point of the soft tissue over the angle of the mandible", and adds that it "can also be constructed by bisecting the angle formed by the intersection of the mandibular plane and ramus of the mandible" ([Buitenhuis 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9736147)). El Minawi gives "the inferior aspect of the mandible at its most acute point (the mandibular angle)".

The three wordings do not name the same point. One says most lateral, one says most posterior and inferior, and one says most acute. This is the first sign that gonion is not a precise place on the skin.

### Ear

- **Subaurale.** "The most inferior point of the lobule of the auricle" ([El Minawi 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9116947)). That paper pairs it with superaurale, "the most superior point of the helix of the auricle", to measure ear height.
- **Otobasion inferius.** "The most inferior point on the earlobe, located at the attachment of the ear to the face" ([Buitenhuis 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9736147)). That paper rates its precision as good to very good, which means 0.5 to 1 mm or better. The difference from subaurale is that subaurale is on the free edge of the lobe and otobasion inferius is where the lobe joins the cheek.
- **Tragion.** I did not obtain Farkas's own wording. Buitenhuis defines the tragus as the "cartilage prominence of the external ear, in front of the concha". Al-baker uses the tragus to define Camper's plane, which "passes through right and left tragus and subnasale landmarks". One search summary quoted tragion as "the notch above the tragus", but I could not open that table, so I do not rely on it.

### Neck

- **Cervical point.** I could not confirm a Farkas definition. A search summary quoted a table that defines it as the "intersection point of neck and chin region", but I could not read that table. I also could not read the ISO 7250 text, which would define the related point cervicale at the seventh cervical vertebra. I make no claim on these two.
- The neck points I could confirm come from Buitenhuis. The soft tissue hyoid point is "the soft tissue midpoint at the transition between head and neck". Their neck superior, middle and inferior points lie "following skin tension lines". The DTX page defines a second chin point, soft tissue gnathion prime, as a point on the chin contour that its page places at the neck and throat junction.

## 9. Locating landmarks automatically

### What the sources say

Four approaches appear in the sources I read.

1. **Fixed template correspondence.** FLAME and the Liverpool York Head Model register one template mesh to every scan. A landmark is then a vertex index on that template. FLAME defines 49 face landmarks on its template by hand ([FLAME paper](https://download.is.tue.mpg.de/flame/flame_paper.pdf), section 4.2). The Liverpool York model defines landmarks once on the template, then transfers them to every scan, and it adds three ear landmarks ([Dai 2019](https://eprints.whiterose.ac.uk/152781/8/Dai2019_Article_StatisticalModelingOfCraniofac.pdf)).
2. **Neural networks on patches or points.** [Al-baker and colleagues, 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742) place 37 landmarks, including gonion, pogonion and gnathion, with patch based convolutional networks. [Berends and colleagues](https://arxiv.org/pdf/2309.10472v1.pdf) use a two stage mesh network with a rough pass, a realignment, a template fit and a refined pass. They place only ten landmarks (eye corners, nasion, nose tip, alares and mouth corners) and none on the jaw.
3. **Geometric construction.** Buitenhuis defines gonion by a construction, which is the bisector of the angle between the mandibular plane and the ramus.
4. **Planes from other landmarks.** The face, submental and neck planes in section 7 are built from landmarks that are themselves easier to find, such as the otobasion inferius and the pogonion.

### Why gonion is hard

The sources agree that soft tissue gonion is the weakest landmark.

- Buitenhuis rates soft tissue gonion "poor", which they define as more than 3 mm of deviation, and cite four earlier studies for that rating. They say that distances through gonion had the lowest reliability in their own study ([Buitenhuis 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9736147)).
- Al-baker's network placed 37 landmarks with an overall error of 0.83 mm. "The results for the left gonion exhibited the largest discrepancy between the automated and manual landmarking, with a mean error of 1.61 mm and a standard deviation of 1.05 mm" ([Al-baker 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC11602742)).
- A reader can see why from the definitions. The point is the corner of a smooth curve, and the three definitions in section 8 choose three different points on that curve. I found no source that explains the cause in terms of muscle or fat over the angle. That explanation is my inference.

## What this means for our head

### Does any professional system do what David describes?

No system I found does all four parts together. The parts exist separately.

- A face region that ends at mid forehead, just below the chin and in front of the ears is exactly FaceGen's statistical region. FaceGen leaves the ears, the neck and the back of the head without controls, and extrapolates them from the face.
- A face that is edited while the cranium stays the same is shown by the Liverpool York model. Fixing the cranium leaves most of the remaining variation at the chin. The authors explain that "the jaw is distant from the cranium and is a separate bone". This is the best published support for the idea.
- A neck that is re-aligned after the head is edited is MetaHuman's Align Neck to Body. MetaHuman also keeps head and body as separate rigs joined at matched neck joints. It re-aligns the neck. I found no control where the user sets the neck angle.
- A head that rotates on a neck joint with learned corrective shapes is FLAME. It does not fix the back of the head, but it regularises the back of the head and neck heavily during training.
- A back of the head that is replaced by a standard part is the approach of the Blanz and Vetter model, and of the Aqua set in FaceGen, which has a separate back of the head model.

I found no system with ears that slide over the skin. The professional systems either leave the ears out of the edited region or fit them as a separate model afterwards.

My search for games was weak. I found no primary source for Black Desert, The Sims 4, Cyberpunk 2077 or Character Creator 4 on this question, so this note cannot say that they do not do it.

### What do they do at the ears and at the jaw's back edge?

At the ears, every system I read avoids the problem. Blanz and Vetter cut the scan behind the ears. FaceGen excludes the ears from the face region and gives them no controls. FLAME reports missing scan data at the ears. The Liverpool York model needs extra ear landmarks and, according to its thesis, a separate ear model.

At the jaw's back edge, the ramus and the gonial angle, I found no source that describes how any system handles it. This is a gap in my search. What I can say is that the face region of FaceGen ends "just below where the chin meets the neck" and "in front of the ears", so the ramus lies at the edge of that region or just outside it. The clinical neck planes in section 7 put the lower boundary of the face at the line from the ear's lower attachment to the pogonion, which also passes near the ramus.

### Where would a seam between a face region and a fixed back of the head cause trouble?

This part is my inference from the sources above. It is not stated by any of them.

1. **At the jaw's corner and the ramus.** The jaw corner is where the jawline turns up toward the ear. A fixed back of the head and a movable face region would meet near this line. If the sliders move the gonion backward, outward or down, the seam would have to move or stretch. Gonion is also the least reliable landmark, so any rule that places the seam relative to it will be poorly defined.
2. **In front of the ear and at the temple.** FLAME shows an enlarged error at the boundary where its face settings change to its non-face settings, noticeable at the forehead. A seam in front of the ear and across the temple would have the same trouble, because the skin must stay continuous while the face region moves.
3. **At the ears.** If the ears slide over the skin, their base must stay on the surface of both regions. Every system I read avoids this edge. Ears also have the most landmarks needed to place them, since the Liverpool York model had to add them to avoid a poor template there.
4. **Under the jaw and at the throat.** If the face region turns on the neck at an adjustable angle, the throat is stretched between the chin and the neck. MetaHuman needs head and body to align closely at the neck seam and warns that large differences give "a poor neck seam". Our angle control would create that difference on purpose.
5. **At the cranium and the face together.** The Liverpool York model shows the cranium and the face are only loosely tied, which makes a fixed back of the head statistically reasonable. The same model shows that the chin varies most. A fixed back with a moving jaw is therefore in line with the data, as long as the seam stays well above the jaw's corner and does not cut through it.

A short version of the argument for the structure is that FaceGen and the Liverpool York model both support a face region with a fixed or weakly coupled cranium. The argument against is that no professional system I found solves the ear and the ramus, and that is exactly where this structure puts its seam.
