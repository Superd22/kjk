# Character designer

The character designer lets a player make their character's head, and the game then plays with that head. These are the words the map [Character designer v1.0](https://github.com/Superd22/kjk/issues/46), its tickets and the head work use.

## Language

**Feature**:
One area of the head's shape: Mouth and lips, Eyes, Nose, Jaw and chin, Skull and cheeks, Brow and forehead, or Ears. The Eyes feature is the eye opening, the lids and the lash.
_Avoid_: Zone, part

**Paint**:
The skin itself and its natural colours: tone, texture, smoothness, age and wrinkles, freckles and moles, and the lips' natural colour.
_Avoid_: Texture, skin layer

**Eye look**:
How the eyeball looks: the iris's pattern and colour, the white of the eye, the eye's shading and the catchlight.
_Avoid_: Eye paint, eye shading

**Makeup**:
What a character puts on their face: eyeliner, eye shadow, lipstick and blush.
_Avoid_: Cosmetics

**Marking**:
A scar or a tattoo, placed at a set spot on the face.
_Avoid_: Decal

**Hair group**:
A stroke or a filled area of hair on a grid, shaped by dragging points, with its own sliders. Scalp hair and facial hair are both made of hair groups. A stubble and a brow are hair groups too. They have no points, and their own sliders place them on the face.
_Avoid_: Brush stroke

**Hairstyle**:
The hair groups on the scalp and the 3D hair built from them.
_Avoid_: Hair mesh

**Head record**:
The saved values of one head: its sliders, paint, eye look, hair groups, makeup and markings.
_Avoid_: Kit, preset

**Slider id**:
The name a head record stores a setting's value by, such as `chin.width`. The player never sees it, and it never changes once it has shipped. [Declaring a slider](SLIDERS.md) says how ids are formed and what changes with a new slider.
_Avoid_: Slider key, slider index

**Starting head**:
One of the 8 heads per sex a player starts from in the designer.
_Avoid_: Preset head, base head

**Custom head in play**:
A head made in the designer working everywhere in the game: saves, dialogue, cutscenes, headgear and co-op.
_Avoid_: The system

**Style check**:
Judging whether our heads look like they belong in KOTOR, against KOTOR's own faces. A KOTOR face is never a target to copy.
_Avoid_: Likeness

**Broken**:
A head with skin that folds over itself, skin that passes through skin, skin that tears or stretches, one part poking through another, or spikes and creases. A head that only looks wrong, such as crossed eyes, is ugly, not broken.
_Avoid_: Monster, fault (for looks problems)

**Can't-break check**:
The standing test that builds heads across the sliders' ranges and looks for broken heads. Features add their own ways of detecting the same kinds of broken.
_Avoid_: Fault checks, the frame
