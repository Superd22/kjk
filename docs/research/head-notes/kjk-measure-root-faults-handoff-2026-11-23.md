# Handoff for the root fault readings, 2026-11-23

This note starts the next conversation on the head measure system. It works in David's main session, because only David and the main
session work on the nose (memory note "nose-owned-by-david"). Do not ask David before starting. He asked for this work.

## Read first

1. The proposal, version 3: `docs/research/2026-11-23-head-measure-system-proposal-v3.md` in the `measure-system` worktree. Section 3 is
   the vocabulary. Use those words.
2. The pilot note: `docs/research/head-notes/kjk-measure-pilot-2026-11-23.md` in the same worktree. It holds every number of the pilot and
   David's answers.
3. The memory notes "broken-first" and "rating-page-questions".

## The job

This is step 2 of the proposal's section 14.4. Build fault readings that flag all six roots David has failed, before any page goes to him:
pmha04, Terena Adare, old_a_m, Bastila, Zez-Kai Ell and comm_b_m. The root kinks and the local shading already flag pmha04 and Terena Adare,
and the kinks flag old_a_m. Nothing flags the other three yet.

What the pictures show for the three missed heads (`profiles.py`, the pilot's `prof1.png`):
- Bastila: at 6 mm from the middle, KOTOR's skin turns into the brow about 2 mm above the eye line, and ours about 9 mm above it. A dark
  band crosses our root where KOTOR's bridge highlight carries on up.
- comm_b_m: our brow sits 1.5 to 2 mm behind KOTOR's, with no forward bulge.
- Zez-Kai Ell: the whole root profile sits about 2 to 3 mm too low.

David's hypothesis (2026-11-23): "kotor's kinks where the brow meets the root of the nose, we reproduce the kink BUT our brows meet the nose
way higher." The junction reading (`halfrise.py`) found it true at the sides of the root and reversed in the middle. It is not proven.

Then:
- Prove each reading with section 6.1 of the proposal. Its first gate is that it flags every head on the broken list. Its wobble comes
  from moving the slices by 0.5 mm, not from mirror pairs.
- Re-prove the root kinks on KOTOR's own triangles, without the butterfly subdivision.
- Look at every head's close-up yourself before showing David anything. If you see a broken root no reading flags, fix the reading first.
- Then step 3: a page with "This is broken", "Would you pass it?" and "Which one is this?" for the root and the wings (proposal section 7).
- At most two rounds of fixes before David looks again.

## Where things are

- **The pilot's scripts** are copied into `crates/character_customisation/tools/python/measure_pilot/` in the `measure-system` worktree.
  `shootn.mjs` drives viewer 2 on port 8801 headless and writes light, normal and position pictures. `shade.py`, `local.py` and
  `band.py` are the shading readings. `bends.py` and `wingb.py` are the bend matchers. `ident.py` is the identity test. `junction.py` and
  `halfrise.py` read the brow-root junction. `david.py` holds David's 25 verdicts of the afternoon. `answers.txt` and `rate_key.json` hold
  his 21 evening answers and the key from letters to heads. The scripts expect to run from a folder holding a `shots/` folder.
- **The pictures** (all 57 heads, live and rebuilt, light, normals and positions) are in the scratch folder
  `/private/tmp/claude-501/-Users-david-perso-kjk/aeb74b83-11ef-4ece-b72c-61704e093030/scratchpad/shade/shots/`. A reboot can wipe it.
  `all.json` with `node shootn.mjs all.json shots` makes them again in about 30 minutes with four copies running (`CDP_PORT` differs per
  copy). mod_hp_pfha01 renders blank on our side and is left out.
- **The nose tools** are in the `nose-lower` worktree: `crates/character_customisation/tools/python/nose_rebuild/zone*.py` and
  `nose_slices/`. The root slice scripts import `zonecommon.py`, `zone_cuts.py` and `zone_cutscore.py` from there.
- **The data the slice scripts read**: the viewer dumps in
  `/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/` (`rebuild/live.bin`,
  `rebuild3/viewer_e10.bin`, `rebuild3/targets/meta.json`), and KOTOR's meshes in
  `/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/kotor_all/`. If they are gone, the
  nose rebuild note in `nose-lower` gives the commands to make them again.
- **The viewer stack** with the three nose versions: `cd ~/.claude/tools/likeness-fit/hq/parallel/noserebuild/served && python3 -m
  http.server 8801 --bind 127.0.0.1 -d .`. `?nose=live` shows live and `?nose=fitroot` the free-fit root.
- Python runs with `~/.claude/tools/likeness-fit/.venv/bin/python -I`.
- Nothing here is committed. Commit only when David asks.
