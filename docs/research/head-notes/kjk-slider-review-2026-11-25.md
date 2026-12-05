# Review of the head slider work, 2026-11-25

This note records a review that David asked for on 2026-11-25 at night. It says what was asked, how the review was done, what it found, what David decided, and what comes next. It serves part B of the roadmap (`../2026-11-19-head-roadmap.md`), steps B2, B3 and B5.

Three appendix notes hold the detail:
- `kjk-slider-review-roadblocks-2026-11-25.md` is the catalog of 86 roadblocks, each with its root cause.
- `kjk-slider-review-makehuman-2026-11-25.md` is what MakeHuman is in our system today, and what its sliders measured.
- `kjk-slider-review-road-to-game-2026-11-25.md` is what stands between today's sliders and a head in the game.

The test that follows from the review is briefed in `../head-briefs/brief-makehuman-slider-test.md`.

## What David asked

David's words on 2026-11-25:

> I keep hitting roadblocks after roadblocks after roadblocks. I think our technique for measurements and trying to replicate KOTOR's likeness as a proof the system works is on the right track. But the slider creation to match those likeness still scares me: i'm afraid i'll keep hitting problem after problem after problem no matter how many of them i fix. So I wonder, is it worth it bringing back makehuman? would starting from a base that already have sliders make it better? Or keep doing what i'm doing ? or something else ?

## How the review was done

The review can be done again the same way.

1. David's own messages were taken out of every transcript of the kjk project, with `~/.claude/tools/kjk-transcripts/user_messages.py`. Its README gives the two commands. The head conversations from 2026-11-16 to 2026-11-25 came to about 250 KB once each message was cut to 2,500 characters, and the lead read them whole from 2026-11-19 on.
2. The lead read the roadmap's 81 decisions and sections 4, 9 and 10 of the version 4 proposal (`../2026-11-24-head-measure-system-proposal-v4.md`).
3. Three read-only research passes ran on Opus, one per appendix note. Each was told to cite a file and line for every claim and to recommend nothing.
4. The lead answered David, David replied, and the decisions below were recorded.

## The answer in short

MakeHuman should not come back as the base, because it already is the base. Our head is MakeHuman's mesh of 4,750 vertices laid onto FLAME's average head.

MakeHuman's sliders are worth testing as the source of our sliders' shapes. An artist decided, for each of its 180 sliders, which skin moves and which stays. That is the judgement David does not trust a model to make.

Carrying on exactly as before is not right either. Three faults in how the sliders were being built and proven would have kept producing roadblocks. They are listed under "The four structural findings".

## What the review found

### MakeHuman

The detail and the sources are in the MakeHuman appendix.

- The base head is MakeHuman's head, cut from MakeHuman's body and wrapped onto FLAME 2023's average head. The triangles are still MakeHuman's.
- MakeHuman's 180 sliders are on disk in `~/.claude/tools/likeness-fit-data/likeness/` (`head.json` and `targets.bin`). They are indexed on the same 4,750 vertices as our base. That file holds 194 sliders, and the other 14 are our own early eye controls. Earlier notes that say "194 MakeHuman sliders" mean this set of 194.
- A MakeHuman shape adds to our base vertex by vertex, in the same axes and in metres. MakeHuman's head is larger than our base, so its offsets are multiplied by about 0.96.
- On the 57 KOTOR heads, with each slider kept inside its normal range, the set of 194 left 1.00 mm on the face. FLAME's 300 raw shapes left 0.70 mm. Our own named sliders of that time left about 1.9 mm. So MakeHuman's were the closest set a person could use.
- MakeHuman's gaps were widest on the forehead (1.62 mm), the brows (1.49 mm) and the chin (1.40 mm).
- That fit was harsh on MakeHuman. It had no pull toward small values, and it let the decrease and the increase side of one slider be on together. How MakeHuman's sliders feel, and whether they crease at their ends, was never checked.
- MakeHuman's sliders for the shape of the head tie the face to the skull's height. In a fit that cannot see the skull under KOTOR's hair, they made pointed skulls.
- MakeHuman is thin where KOTOR is special. It has 3 brow sliders, 4 forehead sliders and 8 for the chin and jaw. It has 17 pairs for the eyes, 21 for the nose, 22 for the mouth and 11 pairs for the ears.
- MakeHuman's raw head is exactly mirror-symmetrical. The wrap onto FLAME broke that, and mirror pairs now sit a median of 1.37 mm apart. This is the cause behind decisions 78 and 79. The vertex numbers still hold the mirror pairs, so the symmetry could be restored.
- David rejected MakeHuman's sliders once, on 2026-11-17, when an optimiser had set them to match scanned heads: "sliders look either horrible or like caricatures".

### The roadblocks by cause

The catalog has 86 rows from 2026-11-19 to 2026-11-25. The classes are defined in the roadblocks appendix.

| Cause | Rows | Would MakeHuman's own sliders have removed it? |
|---|---|---|
| The KOTOR reference or the measure was misleading | 28 | No. Paint, modelled hair and low-poly facets are KOTOR's. |
| The base mesh | 11 | No. The mesh is already MakeHuman's. |
| The slider's shape came from a data fit | 11 | Partly. |
| A slider built by hand had the wrong support, fade or kind of movement | 8 | Partly. |
| A part generated by code, such as the eye opening, the lid piece and the blink | 8 | No. |
| The fitting or the smoothing step | 7 | No. |
| The way of working | 6 | No. |
| Old data or old code still running under new work | 3 | Only by a clean restart. |
| A bug in a tool | 2 | No. |
| Cause not found | 2 | Unknown. |

So 19 of the 86 roadblocks came from how a slider's shape was made. Those 19 are the part David fears, and they are the part an artist's shapes could change.

### Time per feature under version 4

- The nose took 4 conversations and about 10.6 hours, and David validated it.
- The jaw, the chin and the throat took 7 conversations and about 13.5 hours. The work is paused before link 10 (the solve, the guards and the variety).
- The top of the face has taken at least 7 conversations and about 23 hours. Link 9 (the sliders) is reopened.

Each feature has taken longer than the one before, and each has stopped at an earlier link. The features also grew in size, so the trend per unit of work is unclear. It is not getting faster.

### The four structural findings

1. **Each head hides a start shape.** A preset in viewer 2 is a per-head start shape (`starts_all.bin`) plus slider values. The start shape is the head's earlier fit with its feature zones taken out. With every slider at rest, the 57 heads still differ by up to 20 mm. A player never gets a start shape. So today's presets do not prove what the sliders can reach from one shared base. The top of the face found this on 2026-11-25 (`kjk-top-face-v4-2026-11-24.md`, "Where the V starts"). Decision 47 and section 10 item 3 of version 4 already forbade it, and nothing checked it.
2. **Every slider is tied to this mesh.** A slider is a table of offsets per vertex number (`head_sliders/src/set.rs`). The mesh that ships is not chosen. The working mesh has grown to 8,275 skin vertices on the top of the face, and KOTOR's faces have about 500.
3. **No slider-made head has been in the game.** No crate outside `crates/character_customisation/` uses a head crate. Decision 52 asked for one head in kjk before more shape polish, and it was neither done nor retired.
4. **Features have never been checked together.** No run has put every feature's sliders at their ends on one head, or read pairs of sliders from two features, or read the seams between features.

### David's fear over time

The same fear came back about every two days, and each time the method changed.

| Date | David's words | What changed |
|---|---|---|
| 2026-11-17 | "aren't we just showing: 'sliders are not the answer'?" | FLAME's shapes replaced MakeHuman's sliders. |
| 2026-11-19 | "we're never gonna get the eyes right", "we still don't have sliders" | Named sliders per feature, with the nose first. |
| 2026-11-20 | "it's been rework after reworks after reworks" | The eye audit, then the eye curve. |
| 2026-11-21 | "we keep trying stufff that don't" | Measures before judges, and the measures and sliders guide. |
| 2026-11-23 | "i keep having 10 loops on noses" | The measure system, versions 2 to 4, and the local nose. |
| 2026-11-25 | "roadblocks after roadblocks after roadblocks" | This review. |

## What David decided on 2026-11-25

The lead proposed three changes. David answered each.

1. **No start shapes.** David: "it's a BIG BIG miss on my part that i did not catch in v4 that we were fitting each heads. It's a HARD requirement for me that we can reach for example male A3's face by moving slider when we have something that looks like male A4". This is roadmap decision 82.
2. **The engine step does not come first.** The lead proposed taking one head into kjk before any new feature. David: "i don't care, we've already proven that would work / it doesn't scare me". Decision 52 is retired by decision 84. Finding 2 above stays true and is accepted for now.
3. **Who designs a slider's movement.** The lead proposed that sliders be designed first and fitted second. David: "this is the part that scares me as fuck. Models are not amazing at vision, they don't really know what a brow edge is, or how it's supposed to move, or what should draw along and what shouldn't". This is roadmap decision 83.

The lead's first answer judged MakeHuman as a base and as a way to fit KOTOR closely, and said no. David's third answer showed that this missed the point. His fear is about who decides what a slider drags along. MakeHuman's shapes hold that decision, made by an artist, for 180 sliders. So the answer changed to a test.

## What comes next

One test, before any more slider work. Its brief is `../head-briefs/brief-makehuman-slider-test.md`.

- All 57 heads are built from the shared base and slider values only.
- Three slider sets are scored per feature with version 4's readings. They are ours, MakeHuman's, and both together.
- MakeHuman's sliders go into viewer 2 as a tab, and David plays with them.
- The nose is the control, because David validated our nose. The mouth is the trial, because the lips have not been through version 4.

## What the test will not settle

- MakeHuman has few sliders for the brows, the forehead, the chin and the jaw. New sliders will still be needed there. They would be built as the nose was: David says the movement in one sentence, and the model builds the geometry.
- The eye opening, the lid piece and the blink stay our own constructions. They are still the largest open risk in the head shape work, and no slider set changes that.
- Something must carry what the start shapes carry today, which is each head's shape outside the feature zones. The test measures how large that is. It does not build the sliders for it.
- The mesh that ships is still not chosen.

## Where the lasting copies are

- This note and its three appendix notes are in `docs/research/head-notes/` on the branch `character-customisation`.
- The transcript reader is `~/.claude/tools/kjk-transcripts/user_messages.py`, with a README.
- The scripts that measured MakeHuman's symmetry and its fit per zone are in `~/.claude/tools/likeness-fit/scan/trials-2026-11-25-makehuman/`. The repository tracks a copy in `crates/character_customisation/tools/python/makehuman_review/`.
- The decisions are 82, 83 and 84 in the roadmap, and the version 4 proposal is amended in sections 9.2, 10 and 16.
