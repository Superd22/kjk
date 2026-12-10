# The head customisation tools

These are the tools that drive the crates in this folder's sibling
`head/`. They live here so that the work is tracked in one place. They are
not part of the mod, and nothing in kjk builds or runs them.

On the machine they were written on, they sit in
`~/.claude/tools/likeness-fit/`, and their data and pictures sit in
`~/.claude/tools/likeness-fit-data/`. The scripts still expect those
folders, so a fresh clone cannot run them without being pointed at the
data first.

## What is here

- `build_wasm.sh` builds one crate for the browser and writes its module
  and its JavaScript glue. `wasm/load.js` is what a page imports to load
  that module and to move typed arrays in and out.
- `viewer2/` is viewer 2, the page that shows a built head next to its
  KOTOR original. `index.html` is the page, `viewer2.js` draws the head,
  `sliders.js` runs the shape sliders, and `paint_live.js` runs the paint.
- `hq/` builds the Likeness HQ status page and the picture sheets, and
  serves them locally. The `template*.html` files are the page layouts.
- `sliders/` prepares the slider inputs and exports them for the browser.
- `paint/` builds the paint picture sheets, and holds the handover notes of
  the paint work.
- `python/` is the older Python pipeline: the FLAME fits, the eye and
  outline fits, the rig preview and the test renderer. Decision 22 and
  decision 53 say that anything that ships, and anything heavy to compute,
  is written in Rust. These scripts stay until they are ported.

## The heads in viewer 2

Viewer 2 shows one set of heads, the newest. There is no choice of sets on
the page. To see an older set, check out an older commit of `viewer2/`.

Every head is made from scratch. It is the base for its sex plus the
movement of each slider at the value solved for that head, and nothing
else. The sliders are MakeHuman's own, and the few that `head_sliders`'
`base_build` adds, such as "Nose tip roundness" and the eyeball sizes. The slider panel moves
those same sliders, and "Set to zero" gives the base for the head's sex.

The sets live in `~/.claude/tools/likeness-fit-data/mhonly/sets/`, which
the served folder links as `sets/`. Two folders make up what viewer 2
shows:

- The solved set, written by `python/makehuman_test/mhonly/scratch.py`. It
  holds `values.json`, which gives each head's sex and slider values and
  names the bases it was solved on (`"start"`), and one `<head>.bin` per
  head, the solved head.
  It may also hold `gaze.json`, each head's iris direction for the live eye
  paint, written by `head_paint`'s `set_gaze` on the set's own eyeballs. The
  paint reads it, and falls back to `eyes/gaze_top23h.json` without it.
- The eyeball pushes, `eyeballs/<head>.bin` in the solved set, written by
  `head_sliders`' `eyeball_lift`. They move each eyeball out to meet its
  lids, which stand off the plain eyeball. The page needs them for every
  head and uses them while the head has its solved values.
- The bases, written by `base_build`. They hold `base.bin`, `start_m.bin`,
  `start_f.bin`, and in `sliders/` the slider files that `base_build`
  changed. Every other slider file comes from the shared slider folder,
  `~/.claude/tools/likeness-fit-data/sliders/web/`.

To load a newer set, write its name in `SET` at the top of
`viewer2/sliders.js`, reload the page, and commit. That is the only step.

The page checks every head it shows. It builds the head from the sliders
at its solved values and compares it with the head the solve wrote. If they
differ by more than 0.01 mm, or a value names a slider that no slider file
has, the page covers itself with a red panel that says why. It never falls
back to an older head. A new set that reads a slider file `sliders.js`
does not list must also add that file to `FEATURES` in `sliders.js`.

The served `viewer2/index.html`, `viewer2.js` and `sliders.js` in
`~/.claude/tools/likeness-fit/hq/viewer2/` are symlinks to this folder in
the worktree `.claude/worktrees/head-paint` (branch
`character-customisation`), so what is committed is what is served. After a
change to `index.html`, run `viewer2/restage.sh`.

## The viewer's reference data

`viewer-data/` holds the 829 MB of KOTOR meshes, textures, eye textures and
bakes that viewer 2 draws, in 4,392 files. `.gitignore` excludes it,
because it is game data and this branch is never merged, so a fresh clone
does not get it.

It lived in a conversation's scratch folder under `/private/tmp` until
2026-11-22, which macOS empties when the machine restarts, and 26 files
hardcode that path. A symlink at the old path points here, so they all keep
working. `git clean -xdf` in this worktree would delete the folder.
`scan/trials-2026-11-18/kotor_viewer_export.py` makes it again from the
game installs, slowly.

## Working on two features at once

`sliders/serve_feature.sh <feature> <worktree>` gives one conversation a
viewer, a browser module and a slider data folder of its own, so that two
conversations in two worktrees do not overwrite each other's work. It takes
the next free port from 8770 upward, and a stack costs about 50 MB because
only that feature's own data is copied and the rest are symlinks.
`build_wasm.sh` takes the worktree as its third argument, or reads
`KJK_WORKTREE`, so each worktree builds its own module.

The whole flow, including what the HQ commits before the conversations
start and what it does at merge time, is the section "Working in parallel on
the head" in `docs/research/2026-11-19-head-roadmap.md`.

## What is deliberately not here

Three files that viewer 2 reads were left out, because they hold game data
or pictures made from it, and `AGENT.md` forbids both.

- `viewer2/kotor_eye_tris.json` lists, per KOTOR head, the triangles of its
  lid pieces and its eyeballs. Those indices come out of KOTOR's own
  meshes.
- `viewer2/thumbs/thumbs.webp` holds the thumbnails of the 57 test heads,
  which are pictures of extracted models.
- The three built `likeness-hq*.html` pages embed renders of KOTOR's heads
  and photographs of real people. Their templates and their builder are
  here, so the pages can be made again.

Viewer 2 will not draw KOTOR's eyes without the first file, and will show
no thumbnails without the second.
