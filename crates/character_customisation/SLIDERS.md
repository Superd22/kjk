# Declaring a slider

A head record stores every setting of a head by an id (`head_live::record`). The player never sees the id. This guide says where each kind of setting is declared, how its id is formed, which rules an id follows, and what else must change when a setting is added. It applies to every feature that adds sliders: the shape features, the eye look, the mouth, the hair groups, the makeup and the markings.

The rules come from the decisions of 2026-12-05 in [The head record](https://github.com/Superd22/kjk/issues/47).

## Where a setting is declared

There are six kinds of settings today. Each is declared in its own place.

| Setting | Declared in | Stored in the record as |
|---|---|---|
| A shape slider of a feature | The feature's slider file in viewer 2 (`tools/viewer2`), exported into the shipped head data `data/head/kit.json` by `kjk_head` | Its id, such as `chin.width` |
| A lash slider | `head_eyes::lash::SLIDERS`, which `kjk_head` adds under the Eyes tab | Its id, such as `eyes.lash_curl` |
| A lip slider | `head_live::lips::SLIDERS`, which reading the kit adds under the Mouth tab | `lips.` and its name, such as `lips.upper_lip_height` |
| A paint control | `head_paint::controls::controls()`, each with its own `id` | `paint.` and its id, such as `paint.melanin` |
| A hair group slider | `head_paint::hair_groups::GROUP_SLIDERS` | Inside each hair group, by its id, such as `length_mm` |
| The designer's own colours and skin sliders | `CHOICE_IDS` and `SKIN_IDS` in `crates/ui/src/screens/designer_modern/sliders.rs` | `look.` and its name, such as `look.skin_tone` |

A later feature with settings of its own, such as the makeup or the markings, declares them in a list of its own with an id for each, as the paint controls do. It gives them a prefix of its own, such as `makeup.` or `marking.`, so that no id of one feature can be taken for another's.

## How an id is formed

An id is written in lower case letters, digits and underscores, and a dot separates its parts. The first part names the feature and the rest names the setting.

A shape slider takes its id from its slider file when the file gives one in an `"id"` field. Otherwise `kjk_head` makes the id from the slider's tab and name the first time it exports the slider (`head_live::id_of`). The id is the tab's key without `mh_`, then a dot, then the name in lower case, with every run of other characters than letters and digits made one underscore. `kjk_head` then writes the id into the shipped kit, where it stays.

| Tab | Name | Id |
|---|---|---|
| `mh_chin` | Width | `chin.width` |
| `mh_chin` | Neck: neck circ | `chin.neck_neck_circ` |
| `mh_eyes` | Size (left) | `eyes.size_left` |
| `nose` | Position (back / forward) | `nose.position_back_forward` |

A slider of the left side and the same slider of the right side are two sliders, so they have two ids, ending in `_left` and `_right`.

A paint control, a hair group slider and a designer setting have an id written by hand in their list. Follow the same form: `melanin`, `length_mm`, `look.hair_colour`.

## The rules of an id

- An id never changes once a slider has shipped. A save from an older release finds its values by it.
- A slider renamed for the player keeps its id. For a shape slider, the made id would follow the new name, so give the slider an `"id"` field with its old id in its slider file before exporting. `kjk_head` prints the name and id of every slider that is gone from the export, so a forgotten `"id"` shows.
- A slider whose meaning changes gets a new id. That includes a range that doubles, a direction that flips, or a slider that now moves another part of the face. Give it a new name, or an `"id"` field with a new id. The value saved under the old id is then ignored, as a removed slider's is. There are no conversion steps between versions.
- An id that is no longer used is retired, and no other slider may take it. When a slider is removed, or takes a new id, `kjk_head` adds its old id to `data/head/retired_slider_ids.txt`. It refuses to export a slider whose id is on that list. If `kjk_head` retired an id only because a slider was renamed without its `"id"` field, add the field and take the id off the list in the same commit.
- A record keeps the value of a slider that is gone, and the game ignores it. If a later release brings the slider back under the same id, the value is found again.

The same rules hold for the paint controls, the hair group sliders and the designer's own settings. Their ids are written by hand, and no tool retires them, so never change one and never give a removed setting's id to a new one. When in doubt, look in the list's git history.

## What else changes when a slider is added

1. **The export.** A new shape slider reaches the game only through `kjk_head`, which writes the shipped head data. Run `cargo run --release -p head_live --features export --bin kjk_head` with no folder argument, and commit `data/head` with the slider.
2. **The head data's version.** `kjk_head` raises the version in `data/head/kit.json` by one whenever the export changes a file. Do not raise it by hand. A head built before keeps its cached face, because the cache of built heads is keyed by the version a record names.
3. **The can't-break check.** The check (`head_check`) builds every shape slider at both ends by itself. A slider whose neutral value is not 0, as the lash sliders' are, must be added to `head_check::settings::neutral`. Then run `cant_break` and look at what it reports before the slider ships.
4. **A paint control.** Add it to `head_paint::controls::controls()` with its id and its default. The test `every_number_of_the_recipe_has_one_control_with_a_unique_id` counts the controls, so raise its count.
5. **A hair group slider.** Add it at the end of `GROUP_SLIDERS` with a default. A hair group saved before reads the default for it.
6. **A designer setting.** Add its id to `CHOICE_IDS` or `SKIN_IDS`, in the order of the choices or sliders it names.

## Hair groups and paint layers

A hair group's sliders are not among the record's settings. Each hair group in the record holds its own slider values by id, as `{"length_mm": 3.0, "density": 0.9, …}`. A group saved before 2026-12-05, with its values as a plain list in the order of `GROUP_SLIDERS`, still reads. A value whose id no slider has is kept in the group (`HairGroup::unknown`) and written back.

A paint layer has no list of its own. Its sliders are paint controls, declared in `head_paint::controls::controls()`, and the record stores each under `paint.` and its id.

## The tests that guard the ids

These tests fail when two settings share an id:

- `shipped_sliders_have_one_id_each` in `head/head_live/tests/shipped.rs`. It checks that every slider of the shipped kit has an id written in `kit.json`, that no two share one, that none takes a retired id, and, with the feature `paint`, that no paint control's id is a slider's. Run it with `cargo test -p head_live --features paint --test shipped`.
- `no_two_group_sliders_share_an_id` in `head_paint::hair_groups`.
- `every_number_of_the_recipe_has_one_control_with_a_unique_id` in `head_paint::controls`.
- `look_ids_are_unique` in the designer's `sliders` module.

`kjk_head` also stops an export in which two sliders share an id.
