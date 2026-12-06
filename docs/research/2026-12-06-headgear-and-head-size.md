# Headgear in KOTOR 1 and KOTOR 2, and what a head size slider would break

Date: 2026-12-06. This note answers two questions David asked for the character designer ([Character designer v1.0](https://github.com/Superd22/kjk/issues/46), task [Headgear on custom heads](https://github.com/Superd22/kjk/issues/51)).

1. What headgear exists in the two games, and how is each piece drawn?
2. How bad is it if the player can change the size of the head, or its proportions, with sliders?

## The short answers

**Headgear.** Every piece of headgear a human can wear in both games is one base item, row 44 "Mask" of `baseitems.2da`. KOTOR 1 has 31 such templates and KOTOR 2 has 34. They all draw one of 14 shared models, `i_mask_001` to `i_mask_014`. The model is picked by the item's `ModelVariation`. Both executables hang that model, rigid and unscaled, on a node called `GoggleHook` in the head model. Nothing in either game hides the head, hides the hair, or replaces the head when a mask is worn. No worn item is a helmet that covers the whole head. The helmets seen on Sith troopers, Mandalorians, Republic soldiers and KOTOR 2's Mandalore are part of those characters' own body or head models, and the player can never wear them. The four droid head items (base items 69 to 72) only give stats. A head item is drawn only on a character whose `appearance.2da` row has model type B (a body and a separate head), and only if that head has a `GoggleHook`. Most NPC heads have none. A character drawn as one full model (type F, L or S) never shows its head item, even when one is equipped.

**Head size.** The original engine almost never reads the size of a head. The conversation camera, the head turn toward a speaker, the character creation camera and the combat camera all aim at the body's `camerahook`, which is a fixed point on the body model. Lip sync and blinking move the head's own bones, so they follow a scaled head. Only two things really care about the head's size. The first is headgear. A mask sits on a fixed point of the head with very little room to spare, so a head that grows by 1 to 5% pushes parts of most masks into the skin. The second is the seam at the neck, where the head's neck skin meets the body's collar.

**Verdict.** Changing the head's size is not bad, on one condition. Headgear must hang on a hook that moves with our head's shape, and it must take the same scale as the head. With that rule, a uniform size change fits every mask exactly as well as KOTOR's own heads do. Proportion sliders (a longer face, a wider skull) need more. They need a per-model fit, and the hair under masks that cover it must be hidden. The neck seam needs the scale to fade out before the base of the neck.

## How this was checked

Every claim comes from one of these sources, in this order of trust.

- **The game files.** They were read on the Steam installs of both games with `kjk show`, `kjk ls` and `kjk view` (the release build). A scan read every item template (UTI) and every creature template (UTC) in `chitin.key`, `rims/global.rim` and every module archive of both games. That is 993 UTIs and 1,958 UTCs in KOTOR 1, and 1,198 UTIs and 1,741 UTCs in KOTOR 2. The 14 mask models and 65 player heads were read with the head study's dump tool (`~/.claude/tools/kotor-heads/dump`).
- **A fit reading.** A small Rust program measured how close each mask sits to the skin of each player head. It is described in "How tight the masks fit today".
- **The executables.** The strings of the Mac `KOTOR_Exe` of KOTOR 1 were searched. The KOTOR 2 Mac binary gave no readable strings.
- **The decompilations.** [Odyssey](https://github.com/TeamGizka/Odyssey) at commit `7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2` is a byte-identical rebuild of KOTOR 1's `swkotor.exe` 1.03. [K12](https://github.com/shinyquagsire23/K12) at commit `3cd4a252777c9a335e5c05142a2bb1c1bee7f4be` is a byte-matching decompilation of the Android ports of both games. [reone](https://github.com/seedhartha/reone) at commit `0666aee0e25fc8a6dbf77b7a186350f3b5857711` is a reimplementation. Links below point to these commits.
- **kjk's code and notes.** Files are cited as `path:line`.

## How the games draw headgear

### One base item for every mask

`baseitems.2da` has five rows that fit the head slot (`equipableslots` 0x1). They are the same in both games.

| Row | Label | Who may wear it (`droidorhuman`) | Model class (`itemclass`) | What is drawn |
|---|---|---|---|---|
| 44 | Mask | 1, race Human only | `I_Mask` | `i_mask_NNN`, hung on the head |
| 69 | Droid_Search_Scope_x | 2, droids only | `I_DrdSrcScp` | Nothing on the body |
| 70 | Droid_Motion_Sensors_x | 2, droids only | `I_DrdMtnSen` | Nothing on the body |
| 71 | Droid_Sonic_Sensors_x | 2, droids only | `I_DrdSncSen` | Nothing on the body |
| 72 | Droid_Targeting_Computers | 2, droids only | `I_DrdTrgCom` | Nothing on the body |

The model name is the `itemclass` in lower case, an underscore, and the item's `ModelVariation` written with three digits. A visor with variation 7 draws `i_mask_007`. reone builds the name the same way ([creature.cpp L1234-L1243](https://github.com/seedhartha/reone/blob/0666aee0e25fc8a6dbf77b7a186350f3b5857711/src/libs/game/object/creature.cpp#L1234-L1243)), and so does kjk (`crates/asset_odyssey/src/creature.rs:1237-1250`).

The equip screen hides an item whose `droidorhuman` does not match the character's race (Odyssey [swguiingameequip.cpp L1831-L1848](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/swguiingameequip.cpp#L1831-L1848)). Zaalbar, Hanharr, Kreia, Mandalore and the Handmaiden all have race 6 (Human) in their templates, so the race rule does not stop them. The descriptions that say "not useable by Wookiees" come true another way. Most visors and masks carry the property "Use Limitation: Feat" for an armour proficiency (`itempropdef.2da` row 57, feat 5 "Armour Proficiency Light", 6 "Medium" or 4 "Heavy"). Wookiees have no armour proficiency, so they cannot equip those items. Bands and amplifiers without that property can be equipped by a Wookiee, but they are never drawn on one (see the next sections).

### Where the mask hangs

When a creature's head item changes, KOTOR 1 takes the old item's model off, puts its scale back to 1, and hangs the new item's model on the head model's `GoggleHook` (Odyssey [nwccreatureappearance.cpp L203-L241](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreatureappearance.cpp#L203-L241)). KOTOR 2 does the same (K12 [nwccreatureappearance.cpp L830-L862](https://github.com/shinyquagsire23/K12/blob/3cd4a252777c9a335e5c05142a2bb1c1bee7f4be/src/game/clientcore/nwccreatureappearance.cpp#L830-L862)). The model follows the hook as a child follows its parent. It turns and moves with the head, but it never bends.

The other head hook, `MaskHook`, is not used for items. KOTOR 1's executable does not even contain the string. KOTOR 2's uses it only to hang one scripted visual effect on the head, the "breath" effect (K12 [nwcvisualeffectonobject.cpp L1245-L1288](https://github.com/shinyquagsire23/K12/blob/3cd4a252777c9a335e5c05142a2bb1c1bee7f4be/src/game/clientcore/nwcvisualeffectonobject.cpp#L1245-L1288)). The same function hangs KOTOR's Revan mask effects on `revmask1hook` and `revmask2hook`, which are on the body model, not the head.

If the head model has no `GoggleHook`, the attach finds no node, sets no parent and leaves the model out of the scene (Odyssey [aurmodel.cpp L2666-L2696](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/libsource/AURORA/aurmodel.cpp#L2666-L2696)). The item is worn and gives its stats, but nothing is drawn. kjk does the same (`crates/game/src/viewer.rs:4111-4139`).

### Only characters with a separate head show their mask

The engine hangs a head item only when the appearance row's model type contains B. Types F and L load one full model with no separate head, and the head step returns before any item is hung (Odyssey [nwccreatureappearance.cpp L281-L299](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreatureappearance.cpp#L281-L299) and the letter test at [L741-L766](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreatureappearance.cpp#L741-L766)). kjk follows the same rule, because it hangs headgear only on a separate head (`crates/game/src/viewer.rs:3927-3944`).

### Nothing hides the head or the hair, and nothing is scaled

- No code in either decompilation hides a head mesh or a hair mesh when a mask is worn. A search of Odyssey for "hair" finds only the hair colour field.
- Each mask model is rigid. None of the 14 models has a skinned or dangly mesh. Each has 130 to 470 vertices in one to four meshes.
- `appearance.2da` has the columns `helmet_scale_m` and `helmet_scale_f`, left over from Neverwinter Nights. They are empty in every one of KOTOR 1's 509 rows and KOTOR 2's 671 rows. Neither Odyssey nor K12 reads them. reone parses them under wrong names and never uses them ([appearance.cpp L67-L68](https://github.com/seedhartha/reone/blob/0666aee0e25fc8a6dbf77b7a186350f3b5857711/src/libs/resource/parser/2da/appearance.cpp#L67-L68)).
- Weapons, by contrast, take the row's `weaponscale` (Odyssey [nwcanimbasewield.cpp L320](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwcanimbasewield.cpp#L320)). Head items get no such scale. They are only set back to a scale of 1 when taken off.

### A conversation can hide the head item

A DLG with `UnequipHItem` set hides the head item of the speaker, the listener and the camera's subject for the conversation. KOTOR 1 does this too, not only KOTOR 2. Odyssey reads the flag ([nwsdialog.cpp L1138](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/servercore/nwsdialog.cpp#L1138)), applies it to each line's people ([L1781-L1787](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/servercore/nwsdialog.cpp#L1781-L1787)), and the client takes the model off the hook ([nwcanimbaseheadwield.cpp L393-L427](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwcanimbaseheadwield.cpp#L393-L427)). This settles the "[verify: where K1 acts on it]" in `docs/DIALOGUE.md:522-523`.

### Helmets that are not items

The full helmets of the two games are drawn as part of a character's own model. The player cannot put them on or take them off.

| Who | Game | How the helmet is drawn |
|---|---|---|
| Sith soldiers and troopers (rows 28, 44, 261, 338) | Both | Full body model with the helmet built in (type F, `N_SithSoldier`, `N_SithSoldier02`) |
| Mandalorians (rows 35, 351, 352) | Both | Full body model (type F, `N_Mandalorian`) |
| Mandalore, Canderous in KOTOR 2 (row 462) | KOTOR 2 | Full body model `P_MandaloreBB` (type F). Row 639 "Mandalore_No_Helmet" is a type B row with the bare head `P_Candh03`, used when he takes the helmet off |
| Republic soldiers with helmets (rows 355 and 364) | Both | Type B rows with their own heads `rep_soldier` and `rep_soldier_f`, the helmet modelled into the head. These heads have no `GoggleHook` |
| Masked Onderon soldier (row 607) | KOTOR 2 | Type B row with head `N_OndSoldierH` (head row 146), the mask modelled in |
| Visas Marr (row 457) | KOTOR 2 | Type B row with head `P_VisasH`, whose veil is part of the head model (`neckwear_geo`, `headnew_geo`). It still has a `GoggleHook`, so a worn item hangs over the veil |
| Darth Malak, Darth Revan, Darth Sion, Darth Nihilus, the Sith commandos | Both | Full body models |

## KOTOR 1 headgear

All of these are base item 44. "Model" is the `i_mask` model the item draws. "Needs" lists the use limitation the item carries. Templates are in `chitin.key` unless a module is named.

| Template | Name in game | Model | Needs |
|---|---|---|---|
| `g_i_mask01` | Light-Scan Visor | 001 | Light armour proficiency |
| `g_i_mask02` | Motion Detection Goggles | 002 | Light armour proficiency |
| `g_i_mask03` | Bothan Perception Visor | 007 | Light armour proficiency |
| `g_i_mask04` | Verpine Ocular Enhancer | 005 | Light armour proficiency |
| `g_i_mask05` | Bothan Sensory Visor | 004 | Light armour proficiency |
| `g_i_mask06` | Vacuum Mask | 010 | Medium armour proficiency |
| `g_i_mask07` | Sonic Nullifiers | 003 | Light armour proficiency |
| `g_i_mask08` | Aural Amplifier | 008 | Nothing |
| `g_i_mask09` | Advanced Aural Amplifier | 009 | Nothing |
| `g_i_mask10` | Neural Band | 008 | Nothing |
| `g_i_mask11` | Verpine Headband | 011 | Nothing |
| `g_i_mask12` | Breath Mask | 006 | Medium armour proficiency |
| `g_i_mask13` | Teta's Royal Band | 014 | Nothing |
| `g_i_mask14` | Sith Mask | 013 | Heavy armour proficiency |
| `g_i_mask15` | Stabilizer Mask | 012 | Medium armour proficiency |
| `g_i_mask16` | Interface Band | 011 | Nothing |
| `g_i_mask17` | Demolitions Sensor | 008 | Nothing |
| `g_i_mask18` | Combat Sensor | 009 | Nothing |
| `g_i_mask19` | Stealth Field Enhancer | 007 | Light armour proficiency |
| `g_i_mask20` | Stealth Field Reinforcement | 002 | Light armour proficiency |
| `g_i_mask21` | Interface Visor | 003 | Light armour proficiency |
| `g_i_mask22` | Circlet of Saresh | 014 | Alignment group |
| `g_i_mask23` | Pistol Targetting Optics | 003 | Nothing |
| `g_i_mask24` | Heavy Targetting Optics | 007 | Nothing |
| `g1_i_mask01` | Advanced Bio-Stabilizer Mask | 006 | Light armour proficiency |
| `g1_i_mask02` | Medical Interface Visor | 003 | Light armour proficiency |
| `g1_i_mask03` | Advanced Agent Interface | 005 | Light armour proficiency |
| `geno_visor` | GenoHaradan Visor | 007 | Light armour proficiency |
| `tar08_davikmask` (module `tar_m08aa`) | Davik's Visor | 007 | Nothing |
| `g_band` (module `unk_m41ad`) | Ancient Rakatan Band | 011 | Nothing |
| `kor38b_mask` (module `korr_m38ab`) | Tulak Hord's Mask | 014 | Alignment group |

Two module copies repeat global items. They are `g_i_mask009` in `danm16` (an Aural Amplifier) and `g_i_mask023` in `kas_m25aa` (a Circlet of Saresh). KOTOR 1 uses all 14 models.

KOTOR 1's droid head items are base items 69 to 72. They are `g_i_drdsrcscp001` to `003` (Droid Search Scope Types 1 to 3), `g_i_drdmtnsen001` to `003` (Droid Motion Sensors Types 1 to 3), `g_i_drdsncsen001` to `003` (Droid Sonic Sensors Types 1 to 3) and `g_i_drdtrgcom001` to `006` (Basic, Advanced and Superior Targeting Computer, Sensor Probe, Verpine Demolitions Probe and Bothan Demolitions Probe). They need a droid upgrade feat (feats 78 to 80). Droids are full models, so these items are never drawn on a body.

## KOTOR 2 headgear

KOTOR 2's game text puts a number in braces in front of many names, such as "{06}Sonic Nullifiers". The game leaves text in braces out of its screens (kjk does the same, `crates/ui/src/assets.rs:1123`), so the table leaves the numbers out.

| Template | Name in game | Model | Needs |
|---|---|---|---|
| `a_helmet_01` | Neural Band | 008 | Nothing |
| `a_helmet_02` | Breath Mask | 006 | Nothing |
| `a_helmet_03` | Rakatan Band | 008 | Nothing |
| `a_helmet_04` | Stealth Field Enhancer | 007 | Light armour proficiency |
| `a_helmet_05` | Bothan Perception Visor | 007 | Light armour proficiency |
| `a_helmet_06` | Sonic Nullifiers | 003 | Light armour proficiency |
| `a_helmet_07` | Interface Band | 011 | Nothing |
| `a_helmet_08` | Targeting Visor | 007 | Nothing |
| `a_helmet_09` | Shielding Visor | 010 | Medium armour proficiency |
| `a_helmet_10` | Spacer's Sensor | 009 | Nothing |
| `a_helmet_11` | Regal Visor | 014 | Nothing |
| `a_helmet_12` | Meditation Band | 009 | Nothing |
| `a_helmet_13` | Bothan Sensory Visor | 004 | Light armour proficiency |
| `a_helmet_14` | Arkanian Blinders | 010 | Medium armour proficiency |
| `a_helmet_15` | Combat Sensor | 009 | Nothing |
| `a_helmet_16` | Multi-spectral Target Assessor | 009 | Blaster and blaster rifle specialization |
| `a_helmet_17` | Consciousness Helm | 010 | Medium armour proficiency |
| `a_helmet_18` | Rebreather Mask | 006 | Medium armour proficiency |
| `a_helmet_19` | Das'skar Hunting Mask | 013 | Nothing |
| `a_helmet_20` | Force Mask | 010 | Nothing |
| `a_helmet_21` | Sith Mask | 013 | Heavy armour proficiency |
| `a_helmet_22` | Stabilizer Mask | 012 | Medium armour proficiency |
| `a_helmet_23` | Matukai Meditation Band | 009 | Nothing |
| `a_helmet_24` | Target Assessor | 009 | Nothing |
| `a_helmet_25` | Circlet of Saresh | 014 | Alignment group |
| `a_helmet_26` | Bindo's Band | 008 | Nothing |
| `a_helmet_27` | Enchanced Shielding Visor (the game's spelling) | 010 | Medium armour proficiency |
| `a_helmet_28` | Force Shield | 010 | Nothing |
| `a_helmet_29` | Absorption Visor | 003 | Medium armour proficiency |
| `a_helmet_30` | Force Focusing Visor | 011 | Nothing |
| `100_mask01` (also a copy in `102PER`) | Survey Gear | 008 | Nothing |
| `onderonmotiongog` (module `401DXN`) | Onderon Motion Goggles | 001 | Nothing |
| `mandaloriantacti` (module `401DXN`) | Mandalorian Tactical HUD | 009 | Nothing |
| `mandaloreshelmet` (module `401DXN`) | Mandalore's Helmet | 010 | Race Human |

KOTOR 2 ships the same 14 models with the same shapes. Its own items never use models 002 and 005. "Mandalore's Helmet" is a normal mask item that draws model 010. It is not the helmet Mandalore wears in his full body model. The scan found no creature template that equips it.

KOTOR 2's droid head items are all base item 72. They are `d_tool_01` to `d_tool_15` (from the Droid Motion Tracker to the Droid Micro-Optics), `d_hk47_03` (Droid Assassination Module) and `d_g0t0_02` (Droid Omniscience Unit). They are never drawn on a body.

## The 14 models

The pictures were taken with `kjk view k1 i_mask_NNN --headless`. The extents are measured from `GoggleHook`, which sits at the brow, 87 to 120 mm in front of the head's root and 136 to 154 mm above it on the player heads. The model's "back" is toward the back of the skull and its "down" is toward the chin. A brow-to-chin distance is about 120 to 130 mm.

| Model | Meshes and texture | What it looks like | Width | Reaches back | Reaches down |
|---|---|---|---|---|---|
| 001 | `infragoggles`, texture `i_infragoggle` | Green goggles with two round lenses | 156 mm | 89 mm | 28 mm |
| 002 | `motiongog`, `i_motiongog` | Dark red and black visor that wraps around the eyes | 166 mm | 122 mm | 65 mm |
| 003 | `percvisor`, `i_bpercvisor` | White visor with a strip of blue lights and a fin on top | 196 mm | 161 mm | 32 mm |
| 004 | `ocuenhance`, `i_ocuenhance` | Two red lenses on a frame with an antenna | 154 mm | 93 mm | 24 mm |
| 005 | `bthnsvisor01`, `i_bthnsvisor` | Flat grey visor band | 181 mm | 167 mm | 64 mm |
| 006 | `mask_006`, `i_vacuummsk` | Breathing piece over the nose and mouth | 142 mm | 30 mm | 119 mm |
| 007 | `eareyeprotn`, `i_eareyeprotn` | Black visor band with ear cups | 192 mm | 114 mm | 55 mm |
| 008 | `auralamp`, `i_auralamp` | Band over the head with ear pieces | 208 mm | 164 mm | 18 mm |
| 009 | `auralampadv`, `i_auralamptelti` | The same band with more detail | 208 mm | 164 mm | 18 mm |
| 010 | `mask_09`, `i_neuralband2` | Pale full-face mask with orange lines | 198 mm | 173 mm | 147 mm |
| 011 | `verpineheadband`, `i_verphbnd` | Red and black headband | 184 mm | 149 mm | 56 mm |
| 012 | `mask_07`, `i_sithmask2` | Blue full-face mask with red eyes | 198 mm | 165 mm | 147 mm |
| 013 | `mask_08`, `i_sithmask` | Dark blue, scaled full-face mask | 168 mm | 64 mm | 147 mm |
| 014 | `object09`, `i_tetas_head2` | Gold circlet with pieces down the cheeks | 211 mm | 166 mm | 128 mm |

Models 010, 012 and 013 cover the whole face down to below the chin. Model 006 covers the nose and the mouth. Model 014 runs down both cheeks. Models 003, 005, 008, 009, 010, 011, 012 and 014 reach 149 mm or more behind the brow, which means they wrap over or around the top and back of the skull. A custom head with hair needs to know about those eight.

## Who wears headgear

### Party members

| Party member | Game | Appearance | Head item drawn? |
|---|---|---|---|
| Bastila, Carth, Mission, Juhani, Jolee, Canderous | KOTOR 1 | Type B, heads with `GoggleHook` (Mission's Twi'lek head `p_missionh` has one) | Yes |
| Zaalbar | KOTOR 1 | Type F | Never drawn |
| HK-47, T3-M4 | Both | Type F, race Droid | Only droid items, never drawn |
| Atton, Bao-Dur, Mira, Visas, the Disciple | KOTOR 2 | Type B, heads with `GoggleHook` | Yes |
| The Handmaiden | KOTOR 2 | Type F in her own clothes (row 454). Her armour letters A and J point to row 638, a type B row with the head `P_HandmaidenH` | Only when her armour switches her to row 638 |
| Kreia | KOTOR 2 | Type F | Never drawn |
| Mandalore | KOTOR 2 | Type F with the helmet built in (row 462). Type B with the head `P_Candh03` when he takes the helmet off (row 639) | Only in row 639 |
| Hanharr | KOTOR 2 | Type F | Never drawn |
| G0-T0 | KOTOR 2 | Type F, race Droid | Only droid items, never drawn |

### NPCs that wear headgear

The commoner heads (`comm_a_f`, `comm_w_f`, `comm_a_m`, `comm_a_m2`, `comm_b_m`, `comm_b_m2`, `comm_w_m`, `old_w_m`, `n_tatcomw_m`), the Twi'lek heads, Davik's head `N_DavikH` and the Sith apprentice head `sith_app` have no `GoggleHook`. A mask on any of them is worn for its stats and never drawn.

KOTOR 1 has 33 creature templates with a head item. None of them shows it.

- **Worn but not drawn, because the head has no `GoggleHook`**: Kaeira (`tar11_kaeira`, Light-Scan Visor), Selven (`tar03_selven031`, Neural Band), J'ane (`tat_bounty`, GenoHaradan Visor), the mercenary `tar04_daviktp043` (Aural Amplifier), the Czerka thug `kas_xor3` in `kas_m22aa` (Verpine Headband), Davik Kang (`tar08_davik082`, Davik's Visor), Kandon Ark and his bodyguard (`tar10_kandona001` and `tar10_kandgua003`) and the Sith Governor (`tar09_darkjed001`, Neural Band).
- **Worn but not drawn, because the character is a full model**: Calo Nord (Sonic Nullifiers), the Sith Patrol Leader, the Dark Jedi and Sith troopers of the Star Forge, the Dark Jedi of Manaan, Sherruk, the GenoHaradan hunters `tat_thug2` and `tat_thug3`, the Rodian and Selkath thugs and the Star Forge assault droids. Two more assault droids (`lev40_assaultdrd` and `g_assaultdroi001`) wear droid items.

So in KOTOR 1, only the main character and the party members with a separate head are ever seen wearing headgear.

KOTOR 2 has 56 creature templates with a head item.

- **Drawn**: the mercenaries of Telos and Dantooine that use the player's own appearance rows (`P_MAL_A_MED_02`, `P_MAL_C_LRG_03` and others), such as `g_mandalor006`, `g_mandalor011` to `016`, the `g_merc_az*` melee mercenaries and the `mercgun*` gunners. They wear Shielding Visors and Interface Bands on player heads, so they are the closest thing in the games to a main character's head wearing a mask. Luxa (`n_203_luxa`, Interface Band, head `N_Lala_XuH`) and Dopak (`npc_dopak`, Targeting Visor, head `N_DopakH`) also show theirs.
- **Worn but not drawn, because the head has no `GoggleHook`**: the Telos mercenaries on commoner rows (`g_mandalor002`, `g_mandalor004`, `g_mandalor007`, `g_mandalor008`, `merc_rep1` to `3`), the Mercenary Droidmaster on a Twi'lek row (`g_mandalor010` uses row 366) and the Telos thugs (`g_201thug*`, Stealth Field Enhancers).
- **Worn but not drawn, because the character is a full model**: the Gand findsmen of Nar Shaddaa and the Gran `rod_jekk` (Breath Masks), and a cleaning droid (`droid_maint001`, a droid item).

## How tight the masks fit today

A small Rust program placed each of the 14 masks on the `GoggleHook` of each player head and measured the mask's vertices against the head's skin. It read 30 player heads of KOTOR 1 and 35 of KOTOR 2. For each mask vertex within 25 mm of the skin, it found the nearest skin vertex and the side of the skin the mask vertex is on. It then measured how much the skin could grow outward, around the middle of the head, before it reached the first mask vertex that is still outside. The skin is the largest skinned mesh of the head, which on KOTOR heads also holds the modelled hair. A KOTOR head has about 650 skin vertices, about 10 mm apart, so a single number can be off by a few millimetres. This is a reading. No one has looked at these cases in a picture yet.

| Model | Heads where no vertex is inside the skin (K1 of 30, K2 of 35) | Deepest point inside the skin, median head | Median gap over the skin | Growth before the next part touches, median head |
|---|---|---|---|---|
| 001 | 0, 0 | 3 to 4 mm | 11 mm | 0.9% |
| 002 | 1, 2 | 4 to 6 mm | 15 mm | 1.0 to 1.4% |
| 003 | 3, 5 | 6 to 7 mm | 12 mm | 2.0 to 2.9% |
| 004 | 20, 23 | 0 mm | 13 mm | 2.1 to 2.3% |
| 005 | 0, 0 | 14 to 15 mm | 9 mm | 0.3 to 0.4% |
| 006 | 15, 12 | 0 to 2 mm | 17 mm | 4.2 to 5.0% |
| 007 | 0, 0 | 10 to 12 mm | 14 mm | 1.4 to 1.6% |
| 008 | 1, 4 | 10 to 11 mm | 10 mm | 0.8 to 1.9% |
| 009 | 2, 4 | 10 to 11 mm | 11 mm | 0.9 to 1.8% |
| 010 | 4, 6 | 3 mm | 17 to 18 mm | 2.1 to 2.8% |
| 011 | 0, 2 | 7 to 9 mm | 12 mm | 0.3 to 0.5% |
| 012 | 13, 14 | 1 to 2 mm | 17 to 18 mm | 2.3 to 2.4% |
| 013 | 9, 6 | 2 to 3 mm | 18 mm | 4.5 to 7.1% |
| 014 | 0, 1 | 9 to 10 mm | 10 mm | 0.3 to 0.6% |

Three things follow.

- **KOTOR's own fit is loose.** On most heads, some parts of most masks already sit a few millimetres under the skin or the modelled hair. The worst cases reach 20 to 24 mm, for example model 012 on `pfhb04`. This clipping is part of the original game.
- **There is almost no room to grow.** On the median head, the next part of a mask touches the skin after the head grows by 0.3 to 7%. On a head about 90 mm from its middle to the brow, 1% is about 1 mm. A head made 5% bigger without moving or scaling the mask would push new parts of every model into the skin.
- **The hook is the original's only fitting tool.** Each head carries its own `GoggleHook`, placed by its artist. Over the player heads it moves by 33 mm front to back (87 to 120 mm in front of the head's root) and by 18 mm up and down (136 to 154 mm). One head is placed oddly. KOTOR 1's `pfha01` has its hook 11.6 mm to the left of the middle and turned by 6 degrees, so every mask sits crooked on that face. KOTOR 2's `pfha01` fixes it.

## What reads the head's size in the original engine

| Area | What the original reads | Does a bigger or smaller head change it? | Risk for us |
|---|---|---|---|
| **Headgear** | The head's `GoggleHook`. The mask is rigid and unscaled (above). | Yes. The hook does not move with a slider, and the mask does not scale. | **High** without a fix. **Low** if the hook follows our head and the mask takes the head's scale. |
| **Hair under headgear** | Nothing. KOTOR never hides hair. | Not a size question, but our hair caps and cards are bigger than KOTOR's modelled hair. | **Medium.** Decision 34 already says hide the hair cap and cards under headgear that covers the hair. |
| **A helmet that replaces the head** | None exists as an item. | No. | **None** for the main character. The full-helmet characters are NPC models. |
| **Lip sync** | The speaking head's own `talk` clip, posed by the LIP file's mouth shapes (`docs/research/2026-11-16-head-body-rig-contract.md`, "What lip sync needs"). | The clip moves the head's own bones, so it follows the head. A scaled head needs the clip's offsets scaled too. kjk already does that for our head (`animation_scale` times the rig's `key_scale`, commit `65dba165e` on `character-customisation`). | **Low.** The main character never speaks voiced lines in either game. |
| **Blinks, brows, eye turns** | The body's clips keyed on the head's face bones. | Same as lip sync. | **Low**, already handled by the face rig. |
| **Head turn toward a speaker** | The creature turns `hturn_g` (or the row's `headbone`, empty in every row) toward the other creature's `CAMERAHOOK`, within `head_arc_h` and `head_arc_v` (Odyssey [nwccreature.cpp L4592-L4658](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreature.cpp#L4592-L4658)). | No. `CAMERAHOOK` is on the body model, at a fixed 1.634 m on `pmbam`. | **None.** |
| **Conversation camera** | Each person's height is the body's `CAMERAHOOK` (Odyssey [nwccreatureappearance.cpp L920-L937](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreatureappearance.cpp#L920-L937), read by [swbehaviorcameradialog.cpp L553-L594](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/swbehaviorcameradialog.cpp#L553-L594)), plus the row's `cameraheightoffset`. | No. kjk frames by the same hook, lowered only when the posed head drops below its rest height (`docs/DIALOGUE.md:1156-1166`). | **Low.** A close-up's eye stands at least 0.5 m away with a 55 degree field, so the frame is about 0.5 m tall. The crown sits about 18 cm above `head_g`, so a head 10% bigger, scaled around `head_g`, is about 2 cm taller and still fits. A head 20% bigger may touch the top of a close-up. |
| **Character creation, level-up, portrait and combat cameras** | The body's `CAMERAHOOK` height, as above (Odyssey `swguimainchargen.cpp`, `swguilevelupchargen.cpp`, `swguiportraitchargen.cpp`, `swbehaviorcameracombat.cpp`). | No. | **Low.** The designer may want its own framing for big heads. |
| **Cutscene cameras** | Animated cutscene cameras play fixed paths from the cutscene model's `camerahook`. In-engine cutscenes draw the main character's own creature. | No. A much bigger head could crowd a tight shot framed for a stock head. | **Low** for sizes within about 10%. |
| **The creature's height** | `HEAD_G`'s position above the creature's feet, else the row's height (Odyssey [nwccreatureappearance.cpp L874-L895](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwccreatureappearance.cpp#L874-L895)). | No, as long as the head is scaled around a point at or below `head_g`. `head_g` is a pivot near the jaw, and its position does not change with the head's size. | **None.** |
| **Selection bracket on screen** | The screen rectangle around the head's and the body's bounding boxes, joined (Odyssey [nwcanimbaseheadwield.cpp L431-L449](https://github.com/TeamGizka/Odyssey/blob/7ac4b01a5bb3f88856cf6e1d0a9521cd370abfd2/dev/game/clientcore/nwcanimbaseheadwield.cpp#L431-L449)). | Yes, slightly. The bracket grows with the head. | **None.** It is cosmetic. |
| **Hits and collision** | kjk's sim uses JA's player box and the row's `perspace`, not the KOTOR model (`docs/research/2026-11-16-custom-look-game-impact.md`, "What a different height or shape would do"). | No. | **None.** |
| **Head hits and the blade's head clearance** | kjk reads the body's `headhook` (`crates/game/src/cast.rs:1755`, `crates/asset_ja/src/rig.rs:1890-1895`). | No. A much bigger head could let a blade pass through its edge, because the clearance is fixed at 0.2 m from the head's middle. | **Low.** |
| **Visual effects on the head** | `headconjure` is on the body. `talkdummy` is a pivot on the head. KOTOR 2's breath effect hangs on `maskhook`. | Only the breath effect, which would need `maskhook` to follow the mouth. | **Low.** |
| **First person** | kjk only. It keeps each head model's eyes in the head root's space (`crates/game/src/first_person.rs:150-153`). | Yes, if the scale is set on a Bevy transform after the eyes are read. | **Low.** The cache must take the scale. |
| **The neck seam** | The head model carries the neck skin, skinned to `neck_g` and `necklwr_g`. Its lowest ring must meet the body's collar. | Yes. Scaling the whole head model at its root (the body's `headhook`) also scales the neck ring. | **Medium to high.** A 10% scale makes the ring about 10% wider, which shows as a step or a gap at the collar. |

## What this means for us

### Recommendation

1. **Give our head its own `GoggleHook`, and move it with the sliders.** Today our head keeps the node tree of the KOTOR head it replaces, so its `GoggleHook` stays where that KOTOR head had it, whatever the sliders do (`crates/game/src/our_head.rs` on `character-customisation`, and the note on [issue 51](https://github.com/Superd22/kjk/issues/51)). The face rig already places the face bones on the new shape. The hook should be placed the same way, from a brow landmark on our mesh, as one more bone of the rig.
2. **Give headgear the head's scale.** The hook should carry the uniform part of the head's size, so the mask hanging on it scales with the head. With this rule, a head made bigger or smaller as a whole fits every mask exactly as well as KOTOR's own heads do. This is the one rule that makes a head size slider safe. The original never scales head items, but it also never scales heads, so nothing in the games depends on masks staying at scale 1.
3. **Fit masks to proportion sliders per model, and test at the extremes.** A rigid mask on a moving hook cannot follow a longer face or a wider skull. The 14 models fall into three groups.
   - Small eye pieces (001, 002, 004) sit only around the eyes. A hook that follows the brow keeps them right.
   - Bands and visors that wrap the skull (003, 005, 007, 008, 009, 011, 014) need the skull's width and depth. A scale of the mask along the skull's width and depth, read from our head's skull sliders, would follow it.
   - Face masks (006, 010, 012, 013) need the face's length and the jaw. The cleanest answer is a wrap deform. Each mask vertex keeps an offset from the nearest point of the stock skin and follows that point on our skin, as Dragon's Dogma 2 does for helmets (`docs/research/2026-11-16-character-creation-tech.md`, the Capcom wrap deformer). This also removes the clipping KOTOR already has.
   Issue 51 asks for every model at the extremes of every slider. The fit reading above can become that standing check. It would be run on our head at each slider's ends instead of on the 65 KOTOR heads.
4. **Hide the hair cap and the hair cards under the masks that cover the scalp.** This is decision 34. Models 003, 005, 008, 009, 010, 011, 012 and 014 reach 149 mm or more behind the brow. The other six sit in front of the hair. A per-model table should say which hair parts each model hides. The painted hair stays, as decision 34 says.
5. **Scale the head around `head_g` and fade the scale to nothing at `necklwr_g`.** The head's own rig note already asks for a field that falls to zero near `necklwr_g`, so the neck meets the body (`docs/research/2026-11-16-head-body-rig-contract.md:295`). Scaling the head model at the body's `headhook` would widen the neck ring and break the seam.
6. **Keep the original's rules for who shows headgear.** Only type B rows draw a head item. A head with no `GoggleHook` draws none. A DLG with `UnequipHItem` hides the item in both games. kjk already does all three.

### How big a size range is safe

- With rules 1, 2 and 5, a uniform head size of about plus or minus 10% has no known problem in the original's systems. The cameras, the head turn, lip sync, hits and scripts read no head size.
- Above about 15 to 20%, close-up conversation shots framed by the body's fixed `camerahook` may start to cut the top of a large head. That would need a camera height that follows the head, which the original does not have.
- Without rules 1 and 2, even 1 to 5% of growth pushes new parts of most masks into the skin, on top of the clipping KOTOR already has.

### Open points

- The fit numbers are a reading on KOTOR's low-detail skin. They should be checked once in pictures, in the viewer, on two or three heads, before they are used as a pass or fail line.
- The census of conversations that set `UnequipHItem` was not made. kjk's docs name Dantooine's training spar as one (`docs/DIALOGUE.md:516-521`).
- The KOTOR 2 Mac binary gave no readable strings. KOTOR 2's behaviour here comes from the K12 decompilation of the Android port, which matches the game files read for this note.
