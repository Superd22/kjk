# Handoff for the measure pilot, 2026-11-23

This note hands the next conversation everything it needs to run a short pilot of the measure system, and then to write version 3 of
the proposal. The conversation that wrote it ran out of room.

## What the next conversation does

1. Read this note, then the proposal version 2 and the three reviews of version 2 (paths below).
2. Run the pilot of the section "The pilot".
3. Write version 3 of the proposal from what the pilot shows and from the reviews of version 2.
4. Report to David with pictures, one feature at a time (the nose). Do not ask David before starting. He asked for the pilot.

## Where things are

All in the `measure-system` worktree, `/Users/david/perso/kjk/.claude/worktrees/measure-system`, not committed:
- Proposal version 1: `docs/research/2026-11-23-head-measure-system-proposal.md`.
- Proposal version 2: `docs/research/2026-11-23-head-measure-system-proposal-v2.md`. Its section 2 is the vocabulary. Use those words.
- Six reviews of version 1: `docs/research/measure-system-reviews/review-1-…` to `review-6-…`.
- Three reviews of version 2: `docs/research/measure-system-reviews/v2-review-1-opus.md`, `v2-review-2-opus.md` and
  `v2-review-3-fable.md`. Read all three in full before writing version 3.

The nose tools and notes are in the `nose-lower` worktree, `/Users/david/perso/kjk/.claude/worktrees/nose-lower`, not committed:
- The nose rebuild note: `docs/research/head-notes/kjk-nose-rebuild-2026-11-23.md`. Its sections "The zone measures, first version" and
  "Calibration result" hold the root-top kink reading, its proof, the pass marks and the stage table.
- The nose slices note: `docs/research/head-notes/kjk-nose-slices-2026-11-23.md`. Rounds 5 and 6 hold the bend reading `breaks.py` on
  the wing and the sliders "Tip corner" and "Tip corner place".
- Python tools: `crates/character_customisation/tools/python/nose_rebuild/zone*.py`. They read slices (`zone_cuts.py`,
  `zone_cutscore.py`), draw slice sheets with kinks (`zone_cutsheet.py`), and draw clay close-ups (`zone_clay.py`).
- Rust tool: `crates/character_customisation/head/head_sliders/src/bin/zone_kotor.rs`. It writes KOTOR's hairless meshes as .obj files.
  `ZONE_ALL=1` keeps every triangle, which is needed because the `kotor_skin` mask cuts the inner eye corners. Build it with
  `CARGO_TARGET_DIR=target-nosetip cargo build --release -p head_sliders --bin zone_kotor` from the `nose-lower` worktree, with the pinned
  toolchain's bin first on the PATH (memory note "cargo-path").
- Python runs with `~/.claude/tools/likeness-fit/.venv/bin/python -I`.

Data, in scratch folders under `/private/tmp`, which a reboot can wipe:
- `/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3/` holds the viewer dumps of
  the three nose versions: `viewer_e10.bin` (the rebuilt version served on port 8801), `viewer_k10.bin` (the root taken from the free fit),
  and `e10.npz` with the free fits, targets and slider fields. Live's dump is `../rebuild/live.bin`. `targets/meta.json` gives the frame
  and the head order.
- `/private/tmp/claude-501/-Users-david-perso-kjk/c59ede31-7e99-45db-9108-520e181220e2/scratchpad/zone/` holds `kotor_all/` (KOTOR
  meshes from `zone_kotor` with every triangle), `kotor_cuts.pkl`, `cuts3.npz` (the slice readings of live, rebuilt and free-fit root),
  the rating images in `rate/`, and `calib_key.json`.
- If they are gone, rebuild them. The nose rebuild note gives the exact commands for the dumps. `zone_kotor` rewrites `kotor_all/` in a
  second.

The viewer stack with the three nose versions is `~/.claude/tools/likeness-fit/hq/parallel/noserebuild/served`, started with
`python3 -m http.server 8801 --bind 127.0.0.1 -d .` from that folder. `?nose=live` shows live and `?nose=fitroot` the free-fit root.
Headless close-ups come from `crates/character_customisation/tools/python/nose_slices/shoot.mjs` (in `nose-lower`), with
`headViewer2.noseCloseUp(0.075, yaw, pitch, 0.05)` framing the root.

## David's decisions in this conversation

- **Sliders are strictly model A** (2026-11-23). Every slider is a fixed, direct push of the skin. No solver runs when a player edits.
  Anything a slider keeps still must come from its own movement. Solvers run offline only, for presets and for proving power. This
  overrides roadmap decision 42. Memory note "sliders-direct-model-a".
- **The likeness question** on rating pages is "Same / Close / Different", shown next to KOTOR, per part where it matters, with some
  deliberately mismatched pairs (ours against a different KOTOR head) so the scale has a real "Different" end. David agreed on 2026-11-23.
- **Zone measures come first.** David on 2026-11-23: "we need good zone measures first, otherwise we will never be able to create good
  sliders." If local sliders reach KOTOR less closely, that names a missing slider, it does not justify tangled ones.
- **Rating pages are short.** One line of text, close-ups only, no charts. David on 2026-11-23: "don't be too verbose there, i don't get
  wha you're asking me". Build them as an artifact (the 2026-11-23 page was made by a Sonnet sub-agent).

## David's verdicts so far, the pilot's test data

### The blind rating of 2026-11-23 (rebuilt version, root between the inner eye corners)

The question was "is our skin between the inner corners of the eyes broken, a bit off or fine, compared with KOTOR's". The page showed
close-ups only: KOTOR and ours from the front and from three quarters. The heads, their letters, the root-top kink score (summed over 13
slices) and David's verdict:

| Letter | Head | Kinks | David |
|---|---|---|---|
| A | mod_meetra | 0.05 | fine |
| B | mod_jaesa | 0.00 | fine |
| C | n_terenaadareh | 2.04 | broken |
| D | comm_w_f | 0.60 | fine |
| E | comm_a_f2 | 0.48 | a bit off |
| F | mod_kenobi | 0.02 | fine |
| G | comm_b_m | 1.84 | fine |
| H | mod_improved_bastila | 0.40 | fine |
| I | mod_layne | 1.45 | a bit off |
| J | mod_tcs_bastila | 1.89 | a bit off |
| K | sith_app | 0.03 | fine |
| L | pmha04 | 3.41 | broken |
| M | comm_a_f | 0.00 | a bit off |
| N | mod_narve_canderous | 1.52 | a bit off |
| O | pmhc01 | 0.04 | fine |
| P | n_zherronh | 0.76 | fine |
| Q | p_bastilah | 0.12 | a bit off |
| R | pmba01 | 2.36 | a bit off |
| S | p_kreiah | 0.01 | fine |
| T | old_a_m | 2.56 | broken |
| U | pfhb04 | 2.72 | a bit off |
| V | p_joleeh | 0.82 | a bit off |
| W | mod_exile_canon | 0.06 | fine |
| X | p_baodurh | 2.21 | fine |
| Y | pfha02 | 0.13 | a bit off |

The kinks column is the nose-plus-root-top sum used to pick the heads. The root-top kinks alone agreed with David at a rank correlation of
0.70. Root-top shape (a distance after a shift) agreed at 0.29, place at 0.19, nose kinks at 0.22, and a coarse 2 mm bend reading at 0.51.
This page rated cleanliness, not likeness. The heads were chosen as the 10 worst, 10 best and 5 middle by kinks, which inflates the
agreement.

Known misses: Bastila (Q), Commoner A female (M) and pfha02 (Y) were "a bit off" with kinks near zero. They show a soft, shallow
horizontal dip across the root at the level of the inner corners. David then said "that might be fine tbf". Earlier the same day he called
Bastila's crease "really really bad" (14:38) and "a lil crease" (14:44). His view is mixed. Bastila is the head he most wants right.

### Other verdicts, all from 2026-11-23

- "it is way way way better than before" (the rebuilt nose, at first sight).
- "on the shape itself, the nose are great. But bastilla still shows a lil crease, pmha04 tho is completely broken, not just a crease"
  (14:44). This separates shape from cleanliness on the same heads.
- "this zone in between the inner corners of the eyes on the nose is by far the worse across all faces, but it's completely fucked on
  pmha04 & old_a_m. But again, it's bad on most faces."
- pmha04 has "a literal crater at the top of his nose" (14:48). Terena Adare has it too.
- "aren't we missing a couple curve? our curve has one control, kotor seems to have 3. Again, the goal isn't just how far are we in area,
  it's in SHAPE" (11:54, about the nose wing slice at the tip).
- Dorak: "the end of his nostril as seen from the top go back up higher than the part in between the nostrils" (14:21).
- Kreia and Bastila "have fucking dimples near the tip" (2026-11-22, 20:57).
- The tips look "asymetrical in most of our nose where its perfectly simetrical in kotor" (2026-11-22, 22:43).

## The pilot

Goal: find out, on data David has already judged, whether the likeness readings of version 2 see what he sees, before any more tools or
any slider work. All three reviews of version 2 asked for exactly this. Keep it small. Two or three rounds at most, then report.

1. **Shading reading (version 2, section 6.2), on the root and the wing.** Render live, the rebuilt version and KOTOR from the front and
   three quarters, hair off, writing normals instead of colour, through viewer 2. Line them up and read the angle between our normals and
   KOTOR's per part. Check it against the table above and against the named faults: does it rank pmha04, old_a_m and Terena Adare worst,
   does it see Bastila's band and the dimples, and does it rate Bao-Dur (X) and comm_b_m (G) fine where the kinks did not?
2. **Bend matcher with per-head realness (version 2, section 6.1, corrected by the v2 reviews).** Port `breaks.py`'s bend reading to the
   root slices and the wing slice. Decide whether a bend is real per head, by whether it survives the game's smoothing, not by a vote
   across heads. A vote would throw away Jolee's shoulder and the Male C3 nose kink. Count missing, misplaced and extra bends. Check
   whether it sees David's "one control against three" on the wing, and the notch into old_a_m's inner corners.
3. **Coarse surface type (version 2, section 6.3), only if 1 and 2 leave Bastila's band unseen.**
4. **The identity test**, which version 2 dropped by mistake: is our pmha04 nose nearer KOTOR's pmha04 nose than any other KOTOR head's,
   by the likeness readings? It is the cheapest direct answer to "is our nose pmha04's nose".
5. **A short likeness rating page.** About 15 to 20 heads, half drawn at random, a few mismatched pairs, "Same / Close / Different" next
   to KOTOR, for the nose root and the wing. Use David's answers to see which likeness reading agrees with him.

Report what agrees with David and what does not, with pictures. Then write version 3.

## What version 3 must fix (from the three reviews of version 2)

- An absolute likeness question ("Same / Close / Different", decided above) in place of the "which is closer" pair alone, so a likeness
  pass mark exists.
- Per-head realness of bends, not a vote across heads.
- Structure terms in every solve, the coverage check and the residual analysis, not only vertex distances. Round 6 built "Tip corner" from
  bends and then solved it in millimetres.
- Curve controls as a slider method. David asked for them on 2026-11-17, 2026-11-20 and 2026-11-23, and the eye curve is the one thing he
  called "really really good".
- The fault bar for "done" measured against the mesh ceiling, because the free fits themselves have 13 root tops a bit off.
- A guard with a fixed baseline and a drift check, not only a pass-mark crossing.
- The identity test back.
- Model A everywhere, and decision 42 amended.
- No "David plays: make Bastila's nose". David: "i'm very very bad at copying", and decision 48 says he does not copy faces.
- A cheaper path: the reviews estimate eight agent-days of tooling before the nose's first full run. Cut to what the pilot proves.
- Factual fixes: there are not two decisions 78 (no roadmap copy has all of 76 to 79); David's 2026-11-18 19:56 message asked for a
  millimetre threshold; the `zone_kotor.rs` path; the wing's curve "can already express KOTOR's wing" per the slices note; David rated 25
  heads in about two minutes with one question each.
- Words still used in two senses in version 2 (listed in the v2 reviews): fit, fold, hold, measure, zone, value, proof, kink, residual.

## Rules that apply

- Read the measures guide `docs/research/2026-11-21-head-measures-and-sliders-guide.md` before building a reading.
- Only David and the main session work on the nose (memory note "nose-owned-by-david").
- Show, do not claim: pictures in viewer 2's light, hair off, KOTOR beside ours. Never say something works from numbers alone.
- Heavy work in Rust. Sub-agents only for research, review and judging.
- Writing rules of the repository's `CLAUDE.md`: plain full sentences, one fact per sentence.
