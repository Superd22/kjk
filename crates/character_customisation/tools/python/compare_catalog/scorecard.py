"""The scorecard of a set: every live reading of the registry (docs/research/2026-11-27-head-measures-registry.md) that needs only the page's
own builds, run on all 57 heads, with each head's flags. The catalog page shows it next to the pictures.

Usage: python -I scorecard.py <name> [page URL] [--set <solved set>] [--raw] [--reference <name>]
- Without a page URL, the builds are made from the solved set's own files (mhonly/sets/<set>; --set, else <name> when it is a set, else
  the set viewer 2 shows) by the Rust command scorecard_builds, byte for byte as viewer 2 builds them, and reading 119 reads the iris with
  r119_iris_read, with no browser. --raw builds the heads as the solve wrote them, without the page's filled ear flaps, as full.py did.
  Readings 117, 127 and 118 still draw in a page (the live paint's lip colour and the rig's lip-sync shapes). page_reads.mjs reads both
  in one pass, with several Chromes that each load the page once and switch heads inside it, and it starts before the other readings.
  The scorecard serves a copy of viewer 2's folder showing the set on a port of its own and stops it at the end, so no server has to be
  running.
- With a page URL, read57.mjs reads that page's builds into <catalog>/_scorecard/<name>/ (resumable; a head already read is not read
  again), and every page read runs on that page.
- Each reading runs from the worktree that holds it, read-only, on those builds. The reference (viewer 2's own scorecard set, by default
  viewer2-2026-11-26) is the build that the readings with a reference compare against. Without a reference the set is its own.
- Writes <catalog>/<set name>/scorecard.json: per reading its name, what a person sees when it fails, its script, its mark and the heads it
  flags with why; and the log of every run in <catalog>/_scorecard/<set name>/logs/.
The worktrees are found under the repository's .claude/worktrees (WORKTREES overrides it)."""
import argparse, json, os, re, subprocess, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
CAT = os.path.expanduser("~/.claude/tools/likeness-fit-data/catalog")
DATA = os.path.expanduser("~/.claude/tools/likeness-fit-data")
PY = sys.executable
# The readings run as the Rust binaries of head_readings (built with cargo build --release -p head_readings), each named after the script it
# replaced; a script with no binary still runs in Python
RUST_BIN = os.path.join(os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../..")), "target", "release")
RUST = {"side_outline.py": "r105_side_outline", "turn34.py": "r106_turn34", "back_slices.py": "r107_back_slices", "jaw_neck.py": "r109_jaw_neck",
        "skull3_earyaw.py": "r111_ear_turn", "skull_peak.py": "r114_skull_peak", "skull_top.py": "r115_skull_top", "skin_rough.py": "r116_skin_rough",
        "iris_table.py": "r119_iris", "lowlip_full.py": "r120_lowlip_full", "female_cues.py": "r121_female_cues", "cheek_band.py": "r122_cheek_band",
        "coronal.py": "r124_coronal_sections", "cheek_bend.py": "r125_cheek_bend", "lowlip_reach.py": "r126_lowlip_reach", "nose_bumps.py": "r128_nose_bumps",
        "top_bags.py": "r25_bags", "top_pad.py": "r26_pad", "top_rough.py": "r27_top_rough", "top_browbar.py": "r28_browbar",
        "mouth_slit.py": "r52_mouth_slit", "mouth_mline.py": "r53_mouth_mline", "mouth_purse.py": "r54_mouth_purse", "mouth_lowlip.py": "r55_lowlip_profile",
        "mouth_skin.py": "r58_upper_lip_skin", "mouth_box.py": "r59_nose_box", "mouth_bump.py": "r60_corner_bumps", "skull_measure.py": "r78_skull_measure",
        "skull_report.py": "r78_skull_report", "eyes_check.py": "r8_eyes_check", "skull2_measure.py": "r83_skull2_measure",
        "skull2_report.py": "r83_skull2_report", "mouth_jawear.py": "r90_jaw_ear_crease", "upper_cover.py": "r117_upper_lip_cover",
        "lower_cover.py": "r127_lower_lip_cover", "mouth_open.py": "r118_lips_shut_bmp", "eye_height": "r131_eye_height", "lowlip_sunk": "r132_lowlip_sunk",
        "lip_crumple": "r133_lip_crumple", "corner_fold": "r134_corner_fold", "corner_pocket": "r135_corner_pocket",
        "eye_likeness": "r136_eye_likeness", "eye_crumple": "r137_eye_crumple", "eye_inside": "r138_eye_inside",
        "bags_below_lid": "r139_bags_below_lid", "bulge_below_lid": "r141_bulge_below_lid", "outer_corner_reach": "r142_outer_corner_reach",
        "lid_piece_fit": "r144_lid_piece_fit"}
REPO = os.path.abspath(os.path.join(HERE, "../../../../.."))
WT = os.environ.get("WORKTREES") or os.path.join(REPO.split("/.claude/worktrees/")[0], ".claude", "worktrees")
MOUTH = os.path.join(WT, "mh-mouth", "crates/character_customisation/tools/python/makehuman_test")
SKULL = os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test")
FOLD = os.path.join(WT, "head-fold-1127", "crates/character_customisation/tools/python/makehuman_test")
# skin-smooth-2 carries skin_rough.py with the zone "under the eye" (reading 116)
SKIN = os.path.join(WT, "skin-smooth-2", "crates/character_customisation/tools/python/makehuman_test")
IRIS = os.path.join(WT, "eyes-iris-centre", "crates/character_customisation/tools/python/makehuman_test")
LIPS11 = os.path.join(DATA, "makehuman_test/mouth/upper_lip_11/scripts")
# KOTOR's rows of skin_rough.py, read once (KOTOR_FROM), since KOTOR's own skin does not change between sets
SKIN_KOTOR = os.path.join(DATA, "makehuman_test/skin2/readings/rough_kotor_v2.json")
KLIPS = os.path.join(DATA, "makehuman_test/mouth/values/lips_kotor.json")
R1 = os.path.join(DATA, "makehuman_test/skull/readings")
R2 = os.path.join(DATA, "makehuman_test/skull2/readings")
HEADS = json.load(open(os.path.join(HERE, "heads57.json")))


def flagged_line(text):
    """The heads named after the last "heads flagged:" of a reading's printout, with what the printout says of each."""
    i = text.rfind("heads flagged:")
    if i < 0:
        return None
    line = text[i + len("heads flagged:"):].split("\n")[0]
    out = {}
    for part in re.split(r";\s*|,\s*(?=[a-z_0-9]+ \()", line):
        m = re.match(r"\s*([a-z_0-9]+)\s*(.*)", part)
        if m and m.group(1) in HEADS:
            out[m.group(1)] = m.group(2).strip().strip("()") or "flagged"
    return out


# Each reading: its registry number, name, zone, what a person sees when it fails, its script, its mark, how to run it, and how to read its flags.
def readings(b, ref, tmp, url, base=None, sexbase=None, offline_set=None):
    j = lambda n: os.path.join(tmp, n)
    lab = [f"set={b}"]
    rs = readings_list(b, ref, tmp, url, base, sexbase, j, lab)
    if offline_set:
        # reading 119 reads the set's files: r119_iris_read draws each eye as the page draws it, with the live paint and with the eye texture
        exe = os.path.join(RUST_BIN, "r119_iris_read")
        for r in rs:
            if r["n"] == 119:
                r["pre"] = ["sh", "-c", f'rm -f "$1" "$2" && "{exe}" "$1" "$3" --mode live >/dev/null && "{exe}" "$2" "$3" --mode texture >/dev/null',
                            "-", j("../iris_live.json"), j("../iris_texture.json"), offline_set]
                r["pre_env"] = {}
                r["script"] = "head_readings r119_iris_read and r119_iris (no browser)"
    return rs


def readings_list(b, ref, tmp, url, base, sexbase, j, lab):
    # readings 117, 127 and 118 share one page read: page_reads.mjs reads the lip cover and the lip-sync shapes of every head in one pass
    PAGE_READS = ["node", os.path.join(HERE, "page_reads.mjs"), url, j("../lipcover"), j("../lipsync")]
    return [
        dict(n=105, name="Side outline and the face's place", zone="whole face", see="Seen from the side, our face sits lower, higher, further back or further forward than KOTOR's, or a part of the outline has another shape.",
             script="compare_catalog/gaps/side_outline.py", mark="off: 3 mm for the place, and per part the gap to the nearest other KOTOR head; broken: 5 mm for the place, and per part KOTOR's 90th percentile of that gap",
             cwd=os.path.join(HERE, "gaps"), cmd=["side_outline.py", *lab], env={"OUT": j("side_outline.json")}, parse="gap", out="side_outline.json"),
        dict(n=106, name="Three-quarter outline and the skull's turn to the back", zone="skull", see="Turned three quarters, our skull's outline bulges or falls in where KOTOR's turns from the side of the head into its back, or its top or nape sits elsewhere.",
             script="compare_catalog/gaps/turn34.py", mark="off: per part, the gap to the nearest other KOTOR head, at least 1 mm; broken: KOTOR's 90th percentile of that gap",
             cwd=os.path.join(HERE, "gaps"), cmd=["turn34.py", *lab], env={"OUT": j("turn34.json")}, parse="gap", out="turn34.json"),
        dict(n=107, name="The back of the head in level slices", zone="skull", see="From above or from behind, the back of our head behind the ears, the back of the skull low down, or the nape is wider, narrower, flatter or rounder than KOTOR's.",
             script="compare_catalog/gaps/back_slices.py", mark="off: per height and part, the gap to the nearest other KOTOR head, at least 1 mm; broken: KOTOR's 90th percentile of that gap",
             cwd=os.path.join(HERE, "gaps"), cmd=["back_slices.py", *lab], env={"OUT": j("back_slices.json")}, parse="gap", out="back_slices.json"),
        dict(n=109, name="The neck from the side", zone="neck", see="Seen from the side, our neck is thicker or thinner than KOTOR's.",
             script="compare_catalog/gaps/jaw_neck.py", mark="off: the gap to the nearest other KOTOR head, at least 1 mm; broken: KOTOR's 90th percentile of that gap",
             cwd=os.path.join(HERE, "gaps"), cmd=["jaw_neck.py", *lab], env={"OUT": j("jaw_neck.json")}, parse="gap", out="jaw_neck.json"),
        dict(n=111, name="Ear turn", zone="ears", see="Seen from the front, our ear shows its bowl where KOTOR's shows its edge: the ear turns toward the front.",
             script="makehuman_test/skull3_earyaw.py (mh-skull-2)", mark="10 degrees further toward the front than the head's KOTOR ears (KOTOR's median, 9.8, where hair hides them)",
             cwd=SKULL, cmd=["skull3_earyaw.py", b, j("yaw.json")], env={}, parse="yaw"),
        dict(n=8, name="Eye check", zone="eyes", see="A head goes cross-eyed, or its eye openings and its whole face move up or down against viewer 2.",
             script="makehuman_test/eyes_check.py (copy in compare_catalog/readings)", mark="1.0 mm, 2 degrees",
             cwd=os.path.join(HERE, "readings"), cmd=["eyes_check.py", f"reference={ref}/../eyes:{ref}", f"set={b}/../eyes:{b}"], env={}, parse="FLAG"),
        dict(n=58, name="Skin over the upper lip", zone="mouth", see="Creases and lumps in the skin between the nose and the upper lip.",
             script="makehuman_test/mouth_skin.py (copy in compare_catalog/readings)", mark="1.3 times viewer 2 and 2 degrees more",
             cwd=os.path.join(HERE, "readings"), cmd=["mouth_skin.py", ref, *lab], env={"OUT": j("skin.json")}, parse="line", out="skin.json"),
        dict(n=52, name="Slit at rest", zone="mouth", see="The slit between the lips is lopsided, open, or the lips pass through each other.",
             script="makehuman_test/mouth_slit.py", mark="lopsided 1.0 mm, open 0.6 mm, overlap 0.3 mm", cwd=MOUTH, cmd=["mouth_slit.py", ref, *lab], env={"OUT": j("slit.json")}, parse="line", out="slit.json"),
        dict(n=53, name="The M from the front", zone="mouth", see="The line between the lips shows an M from the front.",
             script="makehuman_test/mouth_mline.py", mark="1.2 mm", cwd=MOUTH, cmd=["mouth_mline.py", ref, *lab], env={"KLIPS": KLIPS, "OUT": j("mline.json"), "LIMIT": "1.2"}, parse="line", out="mline.json"),
        dict(n=54, name="Pursed lips", zone="mouth", see="The lips stand out in front of corners that fall back too far.",
             script="makehuman_test/mouth_purse.py", mark="2 mm", cwd=MOUTH, cmd=["mouth_purse.py", KLIPS, ref, *lab], env={"OUT": j("purse.json")}, parse="line", out="purse.json"),
        dict(n=55, name="Lower lip in profile", zone="mouth", see="Seen from the side, the lower lip is a round bulge as far forward as the upper lip, where KOTOR's is tucked under it.",
             script="makehuman_test/mouth_lowlip.py", mark="a score over 3", cwd=MOUTH, cmd=["mouth_lowlip.py", KLIPS, *lab], env={"OUT": j("lowlip.json")}, parse="line", out="lowlip.json"),
        dict(n=59, name="Lumps under the nose", zone="mouth", see="A block stands out of the groove under the nose, with steps at its sides.",
             script="makehuman_test/mouth_box.py", mark="the script's LIMIT", cwd=MOUTH, cmd=["mouth_box.py", ref, *lab], env={}, parse="line"),
        dict(n=60, name="Lumps at the mouth's corners", zone="mouth", see="A small lump above the upper lip near a corner.",
             script="makehuman_test/mouth_bump.py", mark="0.35 mm and 0.15 mm over KOTOR and viewer 2", cwd=MOUTH, cmd=["mouth_bump.py", KLIPS, ref, *lab], env={"OUT": j("bump.json")}, parse="line", out="bump.json"),
        dict(n=90, name="Crease under the ear", zone="ears", see="A dark crease runs from under the ear toward the jaw.",
             script="makehuman_test/mouth_jawear.py", mark="30 degrees of growth over the shared base", cwd=MOUTH, cmd=["mouth_jawear.py", *lab], env={}, parse="line"),
        dict(n=25, name="Bags under the eyes", zone="eyes", see="A trough under each eye, 5 to 15 mm below the lid, reads as bags.",
             script="makehuman_test/top_bags.py", mark="0.5 mm deeper than KOTOR", cwd=MOUTH, cmd=["top_bags.py", j("bags.json"), *lab], env={}, parse="bags"),
        dict(n=26, name="Pad under the lower lid", zone="eyes", see="A soft pad bulges under the lower lid.",
             script="makehuman_test/top_pad.py", mark="0.3 mm over KOTOR's", cwd=MOUTH, cmd=["top_pad.py", j("pad.json"), *lab], env={}, parse="pad"),
        dict(n=27, name="Roughness of the top of the face", zone="brows", see="Small creases and lumps that look like wrinkles on the brow, glabella, forehead or lids.",
             script="makehuman_test/top_rough.py", mark="1.5 times both KOTOR and viewer 2 (the lids: viewer 2 only)", cwd=MOUTH,
             cmd=["top_rough.py", j("rough.json"), f"reference={ref}", *lab], env={}, parse="rough"),
        dict(n=28, name="Brow bar sharpness", zone="brows", see="The hard bar of KOTOR's brow goes soft.",
             script="makehuman_test/top_browbar.py", mark="10 degrees softer than KOTOR", cwd=MOUTH, cmd=["top_browbar.py", j("browbar.json"), *lab], env={}, parse="browbar"),
        dict(n=78, name="Outline from above at six heights, and bulges", zone="skull", see="Seen from above, the cheek or the side of the face bulges or narrows, or the skull balloons at the temples, over the ear, on the top, at the back or below the ear.",
             script="makehuman_test/skull_measure.py and skull_report.py", mark="off: the gap to the nearest other KOTOR head, at least 1 mm; broken: KOTOR's 90th percentile of that gap", cwd=SKULL,
             cmd=["skull_measure.py", b, j("m_set.json")], then=["skull_report.py", os.path.join(R1, "m_kotor.json"), os.path.join(R1, "m_pairs.json"), f"set={j('m_set.json')}"],
             env={"JSON": j("m_rep.json")}, parse="skull"),
        dict(n=114, name="Peak at the top of the skull", zone="skull", see="The top of the head comes to a point, from the front or the side, where KOTOR's dome is round.",
             script="makehuman_test/skull_peak.py (head-fold-1127)", mark="1.5 mm over the head's KOTOR peak", cwd=FOLD,
             cmd=["skull_peak.py", FOLD, j("peak.json"), *lab], env={}, parse="line"),
        dict(n=115, name="Height of the skull's top", zone="skull", see="The top of the head sits higher or lower than KOTOR's. It reads only the highest point, not the dome's shape.",
             script="compare_catalog/readings/skull_top.py (the top part of makehuman_test/skull4_tops.py on mh-skull-2)", mark="broken: 5 mm either way",
             cwd=os.path.join(HERE, "readings"), cmd=["skull_top.py", SKULL, *lab], env={"OUT": j("top.json")}, parse="top"),
        dict(n=116, name="Skin roughness of the whole head", zone="whole head", see="Shallow dents, ridges and creases that look like wrinkles, where KOTOR's skin is smooth.",
             script="makehuman_test/skin_rough.py (skin-smooth-2)", mark="the broad size (7 mm): 1.3 times KOTOR's 75th percentile in the zone; the fine size is reported, not flagged, because the shared base alone reads over its mark",
             cwd=SKIN, cmd=["skin_rough.py", j("skin_rough.json"), *lab], env={"KOTOR_FROM": SKIN_KOTOR}, parse="skinrough"),
        dict(n=117, name="Lip colour on the upper lip", zone="mouth", see="A band the colour of bare skin runs along the upper lip under the painted border.",
             script="upper_lip_11/scripts/upper_cover.py (mh-mouth-11), page read page_reads.mjs (as lipread.mjs)", mark="under 85% of the band from the slit to the lip's top edge",
             pre=PAGE_READS, pre_done=j("../lipcover"), pre_env={"SHOOT_GPU": "1"},
             cwd=LIPS11, cmd=["upper_cover.py", j("cover.json"), f"set={j('../lipcover')}:{b}"], env={}, parse="cover"),
        dict(n=127, name="Lip colour on the lower lip", zone="mouth", see="The lip colour stops short of the lower lip's bottom edge, so the lower part of a full lower lip looks like bare skin.",
             script="compare_catalog/gaps/lower_cover.py, page read page_reads.mjs (as reading 117)", mark="under 85% of the band from the slit to the lower lip's bottom edge",
             pre=PAGE_READS, pre_done=j("../lipcover"), pre_env={"SHOOT_GPU": "1"},
             cwd=os.path.join(HERE, "gaps"), cmd=["lower_cover.py", j("lower_cover.json"), f"set={j('../lipcover')}:{b}"], env={}, parse="lower_cover"),
        dict(n=118, name="Lips shut in B M P", zone="mouth", see="In lip sync, the lips stay apart in B M P, where they should close.",
             script="makehuman_test/mouth_open.py (mh-mouth), page read page_reads.mjs (as mouth_open_read.mjs) at rest and in shapes 3 and 11", mark="over 1 mm open in the middle of the mouth in B M P",
             pre=PAGE_READS, pre_done=j("../lipcover"), pre_env={"SHAPES": "rest,shape:3,shape:11", "SHOOT_GPU": "1"},
             cwd=MOUTH, cmd=["mouth_open.py", j("../lipsync"), f"set={j('../lipsync')}"], env={"OUT": j("open.json")}, parse="bmp"),
        dict(n=119, name="Iris in its opening", zone="eyes", see="Seen from the front, the iris sits off the middle of its eye opening where KOTOR's sits in the middle of its own: the head looks cross-eyed or wall-eyed.",
             script="makehuman_test/iris_read.mjs and iris_table.py (eyes-iris-centre), page read with the live paint and with the eye texture",
             mark="broken: the iris centre more than 0.06 of the opening's width from the head's own KOTOR, with the live paint or with the eye texture",
             # iris_read.mjs resumes, so a page read that already holds every head only opens Chrome and closes it
             pre=["sh", "-c", 'node iris_read.mjs "$1" "$3" && node iris_read.mjs "$2" "$3$4skin=baked"', "-", j("../iris_live.json"), j("../iris_texture.json"), url, "&" if "?" in url else "?"],
             pre_env={"SHOOT_GPU": "1"},
             cwd=IRIS, cmd=["iris_table.py", j("../iris_live.json"), f"texture={j('../iris_texture.json')}"], env={"OUT": j("iris.json")}, parse="iris"),
        dict(n=120, name="Lower lip fullness", zone="mouth", see="Seen from the side or at three quarters, the lower lip is flatter or fuller than KOTOR's round roll.",
             script="compare_catalog/gaps/lowlip_full.py", mark="off: the gap to the nearest other KOTOR head, at least 1 mm; broken: the median gap between two KOTOR heads",
             cwd=os.path.join(HERE, "gaps"), cmd=["lowlip_full.py", *lab], env={"OUT": j("lowlip_full.json")}, parse="gap", out="lowlip_full.json"),
        dict(n=121, name="Female heads that read as male in clay", zone="whole face", see="In clay, a female head of ours looks male, where KOTOR's same head looks female.",
             script="compare_catalog/gaps/female_cues.py (after reading 120)", mark="a score under KOTOR's typical male head (narrow lower jaw and full lower lip)",
             cwd=os.path.join(HERE, "gaps"), cmd=["female_cues.py", *lab], env={"LOWLIP": j("lowlip_full.json"), "OUT": j("female_cues.json")}, parse="female"),
        dict(n=126, name="Lower lip's forward reach", zone="mouth", see="From the side, the lower lip stands out about as far as the upper lip, where KOTOR's sits tucked behind it, or it sinks too far behind.",
             script="compare_catalog/gaps/lowlip_reach.py", mark="off: the gap to the nearest other KOTOR head, at least 1 mm; broken: the median gap between two KOTOR heads (1.2 mm)",
             cwd=os.path.join(HERE, "gaps"), cmd=["lowlip_reach.py", *lab], env={"OUT": j("lowlip_reach.json")}, parse="gap", out="lowlip_reach.json"),
        dict(n=122, name="Cheek and the back of the jaw beside the mouth", zone="cheeks", see="From the front or from above, the cheek and the back of the jaw beside the mouth are fuller or thinner than KOTOR's.",
             script="compare_catalog/gaps/cheek_band.py", mark="off: per side and band, the gap to the nearest other KOTOR head, at least 1 mm; broken: the median gap between two KOTOR heads",
             cwd=os.path.join(HERE, "gaps"), cmd=["cheek_band.py", *lab], env={"OUT": j("cheek_band.json")}, parse="gap", out="cheek_band.json"),
        dict(n=124, name="Coronal sections", zone="whole face", see="Cut at one depth and seen from the front, our head is narrower or wider than KOTOR's at some height, for example the cheek and the back of the jaw beside the lips.",
             script="compare_catalog/gaps/coronal.py", mark="off: per part, the gap to the nearest other KOTOR head, at least 1 mm; broken: the median gap between two KOTOR heads",
             cwd=os.path.join(HERE, "gaps"), cmd=["coronal.py", *lab], env={"OUT": j("coronal.json")}, parse="gap", out="coronal.json"),
        dict(n=125, name="Bend of the lower cheek from the front", zone="cheeks", see="From the front, the outline of the cheek from under the cheekbone to the jaw's corner bulges outward where KOTOR's is hollow, or the reverse.",
             script="compare_catalog/gaps/cheek_bend.py", mark="broken: a bend of the other sign than KOTOR's where KOTOR's is beyond its own left-right noise, or a bend gap over KOTOR's 90th percentile of that noise",
             cwd=os.path.join(HERE, "gaps"), cmd=["cheek_bend.py", *lab], env={"OUT": j("cheek_bend.json")}, parse="bend"),
        dict(n=128, name="Ridge across the nose's tip and notch at its root", zone="nose", see="Seen from below, a ridge runs across the tip of the nose, bent into a V on a narrow tip; or at three quarters, a sharp notch at the root of the nose makes the bridge under it look like a bump.",
             script="compare_catalog/gaps/nose_bumps.py", mark="off: the gap from the head's KOTOR target to its nearest other KOTOR target; broken: the median gap between two KOTOR targets (1.75 mm for the tip, 0.10/mm for the root)",
             cwd=os.path.join(HERE, "gaps"), cmd=["nose_bumps.py", *lab], env={"OUT": j("nose_bumps.json")}, parse="gap", out="nose_bumps.json"),
        dict(n=131, name="Eyes' height against KOTOR's", zone="eyes", see="The eyes sit higher or lower in the face than KOTOR's eyes do.",
             script="head_readings r131_eye_height", mark="off: the eyeballs' centres more than 2 mm higher or lower than KOTOR's; broken: more than 5 mm",
             cwd=HERE, cmd=["eye_height", f"set={b}/.."], env={"OUT": j("eye_height.json")}, parse="eyeh", out="eye_height.json"),
        dict(n=132, name="Lower lip sunk behind the upper lip", zone="mouth", see="The lower lip folds up behind the upper lip, so the upper lip looks pulled up and thin over a mouth with no lower lip.",
             script="head_readings r132_lowlip_sunk", mark="off: the lower lip's front more than 3 mm further behind the upper lip's crest than on KOTOR's head; broken: more than 5 mm",
             cwd=HERE, cmd=["lowlip_sunk", f"set={b}"], env={"OUT": j("lowlip_sunk.json")}, parse="sunk", out="lowlip_sunk.json"),
        dict(n=133, name="Crumpled skin round the mouth", zone="mouth", see="Small dents and lumps on the lips and on the skin over the upper lip, and a wavy line between the lips, show as dark marks a few millimetres wide.",
             script="head_readings r133_lip_crumple", mark="the part of the head's change from the shared base that moves the skin in or out beyond its neighbours, 0.25 mm (root mean square round the mouth)",
             cwd=HERE, cmd=["lip_crumple", f"set={b}"], env={"OUT": j("lip_crumple.json"), **({"BASE": base} if base else {})}, parse="line", out="lip_crumple.json"),
        dict(n=134, name="Folded skin at the mouth corners", zone="mouth", see="A small dark notch at a corner of the mouth, or a faint fold on the lower lip beside it.",
             script="head_readings r134_corner_fold", mark="the length of skin edges within 4 mm of a corner where the skin turns away from the camera and back, seen from the front and from 35 degrees to each side, 0.5 mm",
             cwd=HERE, cmd=["corner_fold", f"set={b}"], env={"OUT": j("corner_fold.json")}, parse="line", out="corner_fold.json"),
        dict(n=135, name="Pocket at the mouth corners", zone="mouth", see="Seen at three quarters, a corner of the mouth ends in a small dark pocket with a white tip.",
             script="head_readings r135_corner_pocket", mark="the area within 2.5 mm of a corner that lies more than 0.75 mm below the depth map closed with a square of half-width 0.75 mm, seen from the front and from 35 degrees to each side, 0.5 mm²",
             cwd=HERE, cmd=["corner_pocket", f"set={b}"], env={"OUT": j("corner_pocket.json")}, parse="line", out="corner_pocket.json"),
        dict(n=136, name="Eye openings against KOTOR's", zone="eyes", see="The white of the eye that shows is placed, sized, tilted or shaped unlike KOTOR's painted opening, seen from the front.",
             script="head_readings r136_eye_likeness", mark="off: the mean distance between the outline of our visible white and KOTOR's cleaned painted outline, seen from the front, over 1 mm; broken: over 2 mm",
             cwd=HERE, cmd=["eye_likeness", f"set={b}{PUSH}"], env={"OUT": j("eye_likeness.json")}, parse="eyelike", out="eye_likeness.json"),
        dict(n=137, name="Crumpled skin round the eyes", zone="eyes", see="Small dents, creases and lumps on the lids and under the eye show as dark lines a few millimetres long, and the eye can look like a slit.",
             script="head_readings r137_eye_crumple", mark="the part of the head's change from its base that moves the skin in or out beyond its neighbours, 0.2 mm (root mean square within 18 mm of the eyeballs)",
             cwd=HERE, cmd=["eye_crumple", f"set={b}"], env={"OUT": j("eye_crumple.json"), **({"SEXBASE": sexbase} if sexbase else {"BASE": base} if base else {})}, parse="line", out="eye_crumple.json"),
        dict(n=138, name="Eyeball through the skin", zone="eyes", see="The white of the eyeball pokes out through the skin, as a tail beside the outer corner or a bulge through the lower lid.",
             script="head_readings r138_eye_inside", mark="the area where the eyeball lies more than 0.1 mm in front of the outer skin, outside the opening, seen from the front and from 35 degrees to each side, 0.5 mm²",
             cwd=HERE, cmd=["eye_inside", f"set={b}{PUSH}"], env={"OUT": j("eye_inside.json")}, parse="line", out="eye_inside.json"),
        dict(n=139, name="Bags under the eyes, below the lower lid", zone="eyes", see="A bag or a fold under the eye, seen in profile.",
             script="head_readings r139_bags_below_lid", mark="the median over 26 slices of the deepest trough in the profile from 1.5 mm under the lower lid down to 28 mm under the eyes' line, deeper than KOTOR's by 0.5 mm",
             cwd=HERE, cmd=["bags_below_lid", j("bags_below_lid.json"), f"set={b}"], env={}, parse="line"),
        dict(n=141, name="Bulge under the lower lid", zone="eyes", see="A rounded ridge under the lower lid with a soft groove and rings of shading under it, like a bag.",
             script="head_readings r141_bulge_below_lid", mark="the mean over the slices under the middle 60% of each opening of how far the skin stands forward of the straight line from the lid's edge to the cheek 12 mm under it, larger than KOTOR's by 0.3 mm",
             cwd=HERE, cmd=["bulge_below_lid", j("bulge_below_lid.json"), f"set={b}{PUSH}"], env={}, parse="line"),
        dict(n=142, name="Outer corner's reach round the eyeball", zone="eyes", see="Seen from the side, the white of the eye stops short of KOTOR's at the outer corner.",
             script="head_readings r142_outer_corner_reach", mark="the angle round the eyeball's centre, seen from above, that the opening's outer corner reaches back toward the temple, short of KOTOR's painted corner by 10 degrees",
             cwd=HERE, cmd=["outer_corner_reach", j("outer_corner_reach.json"), f"set={b}{PUSH}"], env={}, parse="line"),
        dict(n=144, name="Lid piece fit and the pocket behind the upper lid", zone="eyes", see="At three quarters, a dark band between the white and the upper lid, a black slit beside the white, or a flap of lid piece past the corner.",
             script="head_readings r144_lid_piece_fit", mark="the opening's upper edge running more than 5.5 mm up the eyeball behind the lid's rim, or more than 3 mm² of hole (no skin, or the back of the skin) within 3 mm of the white, with viewer 2's lid pieces and lining rule",
             cwd=HERE, cmd=["lid_piece_fit", f"set={b}{PUSH}"], env={"OUT": j("lid_piece_fit.json"), **({"SEXBASE": sexbase} if sexbase else {})}, parse="line", out="lid_piece_fit.json"),
        dict(n=83, name="Skull silhouettes", zone="skull", see="The skull's outline differs from KOTOR's from the front, the side, behind or above.",
             script="makehuman_test/skull2_measure.py and skull2_report.py", mark="the gap to the nearest other KOTOR head; the top's height by skull2_report.py's proportion mark", cwd=SKULL,
             cmd=["skull2_measure.py", b, j("q_set.json")], then=["skull2_report.py", os.path.join(R2, "q_kotor3.json"), f"set={j('q_set.json')}"],
             env={"CSV": j("q_rep.json")}, parse="skull2"),
    ]


def parse(r, text, tmp, ref_is_set):
    p = r["parse"]
    j = lambda n: json.load(open(os.path.join(tmp, n)))
    if p == "gap":
        return {h: ", ".join(v["flags"]) for h, v in j(r["out"])["set"].items() if v["flags"]}
    if p == "line":
        said = flagged_line(text)
        if r.get("out"):
            # the printout can list only the first heads; the json lists them all
            d = j(r["out"])
            names = d["flagged"]["set"] if "flagged" in d else d["set"]
            return {h: (said or {}).get(h, "flagged") for h in names}
        return said
    if p == "FLAG":
        out = {}
        for line in text.split("\n"):
            m = re.match(r"\s+([a-z_0-9]+)\s+FLAG vs \w+: (.*)", line)
            if m:
                out[m.group(1)] = m.group(2)
        return out
    if p == "yaw":
        d, K = j("yaw.json"), json.load(open(os.path.join(DATA, "makehuman_test/skull3/yaw_kotor.json")))
        kmed = float(sorted((v["left"] + v["right"]) / 2 for v in K.values())[len(K) // 2])
        out = {}
        for h, v in d.items():
            k = (K[h]["left"] + K[h]["right"]) / 2 if h in K else kmed
            bad = [f"{s} ear {v[s]:.0f} degrees against KOTOR's {k:.0f}" for s in ("left", "right") if v[s] - k > 10]
            if bad:
                out[h] = ", ".join(bad)
        return out
    if p == "iris":
        out = {}
        for lab, heads in j("iris.json").items():
            for h, why in heads.items():
                out[h] = (out[h] + "; " if h in out else "") + f"{'live paint' if lab == 'live' else 'eye texture'}: {why}"
        return out
    if p == "sunk":
        d = j("lowlip_sunk.json")["set"]
        return {h: f"lower lip sunk {v['gap']:.1f} mm further than KOTOR's" for h, v in d.items() if v["gap"] is not None and v["gap"] > 3.0}
    if p == "eyeh":
        d = j("eye_height.json")["set"]
        return {h: f"eyes {abs(v):.1f} mm {'higher' if v > 0 else 'lower'} than KOTOR's" for h, v in d.items() if abs(v) > 2.0}
    if p == "eyelike":
        d = j("eye_likeness.json")["set"]
        return {h: f"lid lines {v['gap']:.2f} mm from KOTOR's" for h, v in d.items() if v["gap"] > 1.0}
    if p == "bend":
        return {h: ", ".join(w) for h, w in j("cheek_bend.json")["set/flags"].items()}
    if p == "female":
        return j("female_cues.json")["set/flags"]
    if p == "top":
        d = j("top.json")["set"]
        return {h: f"top {'higher' if v > 0 else 'lower'} by {abs(v):.1f} mm" for h, v in d.items() if abs(v) > 5}
    if p == "skinrough":
        d = j("skin_rough.json")
        zs, rows = d["zones"], d["rows"]
        out = {}
        for size in ("broad_med",):
            for k, z in enumerate(zs):
                v = [r["kotor"][size][k] for r in rows.values() if r["kotor"][size][k] is not None]
                if len(v) <= 5:
                    continue
                m = 1.3 * float(np.percentile(v, 75))
                for h, r in rows.items():
                    x = r["set"][size][k]
                    if x is not None and x > m:
                        kk = r["kotor"][size][k]
                        out.setdefault(h, []).append(f"{z} {x:.2f} degrees (mark {m:.2f}" + ("" if kk is None else f", KOTOR {kk:.2f}") + ")")
        return {h: "; ".join(w) for h, w in out.items()}
    if p == "cover":
        d = j("cover.json")["set"]
        return {h: f"{v['edge']['mean']:.0%} covered, worst column {v['edge']['worst']:.0%}" for h, v in d.items() if v["edge"]["mean"] is not None and v["edge"]["mean"] < 0.85}
    if p == "lower_cover":
        d = j("lower_cover.json")["set"]
        return {h: f"{v['mean']:.0%} covered, worst column {v['worst']:.0%}" for h, v in d.items() if v["mean"] is not None and v["mean"] < 0.85}
    if p == "bmp":
        d = j("open.json")["set"]
        return {h: f"{v['shape:11']['open']:.1f} mm open in B M P (at rest {v['rest']['open']:.1f})" for h, v in d.items() if v["shape:11"]["open"] > 1.0}
    if p == "bags":
        d = j("bags.json")
        return {h: f"trough {v['set']:.2f} mm against KOTOR's {v['kotor']:.2f}" for h, v in d.items() if v.get("set") is not None and v.get("kotor") is not None and v["set"] > v["kotor"] + 0.5}
    if p == "pad":
        d = j("pad.json")
        return {h: f"bump {v['set'][0]:.2f} mm against KOTOR's {v['kotor'][0]:.2f}" for h, v in d.items() if v["set"][0] is not None and v["kotor"][0] is not None and v["set"][0] > v["kotor"][0] + 0.3}
    if p == "rough":
        d = j("rough.json")
        out = {}
        for h, v in d["rows"].items():
            bad = []
            for k, z in enumerate(d["zones"]):
                zn = z if isinstance(z, str) else z[0]
                s, kk, rf = v["set"][k], v["kotor"][k], v["reference"][k]
                if s is None:
                    continue
                lid = "lid" in zn
                if s > 1.5 * rf and (lid or s > 1.5 * kk):
                    bad.append(f"{zn} {s:.1f} (viewer 2 {rf:.1f}, KOTOR {kk:.1f})")
            if bad:
                out[h] = "; ".join(bad)
        return out
    if p == "browbar":
        d = j("browbar.json")["rows"]
        return {h: f"sharp turn {v['set']['sharp']:.0f} degrees against KOTOR's {v['kotor']['sharp']:.0f}" for h, v in d.items() if v["set"]["sharp"] is not None and v["kotor"]["sharp"] - v["set"]["sharp"] >= 10}
    if p == "skull":
        d = j("m_rep.json")["set"]
        out = {}
        for h, v in d.items():
            w = ([f"outline from above at the {', '.join(v['fails'])}"] if v.get("fails") else []) + ([f"bulge at the {', '.join(v['bulge_fails'])}"] if v.get("bulge_fails") else [])
            if w:
                out[h] = "; ".join(w)
        return out
    if p == "skull2":
        d = j("q_rep.json")["rows"]["set"]
        out = {}
        for h, parts in d.items():
            w = [f"{k} {x['gap']:.1f} mm" for k, x in parts.items() if isinstance(x, dict) and x.get("fail")]
            # the outline parts skip KOTOR's filled skull, so a top that lies on a bald reference's fill is read only by the top's height
            # among the proportions (the widths there are not trusted, registry reading 84)
            if parts.get("props_fail", {}).get("top"):
                w.append(f"top's height {parts['props']['top']:+.1f} mm")
            if w:
                out[h] = ", ".join(w)
        return out


SETS = os.path.join(DATA, "mhonly", "sets")
# with no browser, readings 136, 138, 141, 142 and 144 read the pushed eyeballs viewer 2 draws, from the set's own push folder
PUSH = ""
# a copy of the served folder can stand in for it (VIEWER_ROOT), for a set whose slider files the served page does not list yet
VIEWER = os.environ.get("VIEWER_ROOT", "/private/tmp/claude-501/-Users-david-perso-kjk/10035d93-2b63-4fbe-8d90-9e81fd5ef380/scratchpad/viewer-local")


def own_page(set_name, tmp):
    """A copy of viewer 2's served folder that shows the set: symlinks to every file, and a copy of sliders.js with its SET changed, served
    by a server of the scorecard's own on a free port. Returns the page's URL and the server, which the caller stops."""
    import socket, time
    root = os.path.join(tmp, "page")
    if os.path.lexists(root):
        subprocess.run(["rm", "-rf", root], check=True)
    os.makedirs(os.path.join(root, "viewer2"))
    for f in os.listdir(VIEWER):
        if f != "viewer2":
            os.symlink(os.path.join(VIEWER, f), os.path.join(root, f))
    for f in os.listdir(os.path.join(VIEWER, "viewer2")):
        if f != "sliders.js":
            os.symlink(os.path.join(VIEWER, "viewer2", f), os.path.join(root, "viewer2", f))
    js = open(os.path.join(VIEWER, "viewer2", "sliders.js")).read()
    js = re.sub(r'const SET = "[^"]*";', f'const SET = "{set_name}";', js, count=1)
    open(os.path.join(root, "viewer2", "sliders.js"), "w").write(js)
    with socket.socket() as sk:
        sk.bind(("127.0.0.1", 0))
        port = sk.getsockname()[1]
    server = subprocess.Popen([sys.executable, "-m", "http.server", str(port), "--bind", "127.0.0.1", "--directory", root], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(100):
        try:
            socket.create_connection(("127.0.0.1", port), 0.2).close()
            break
        except OSError:
            time.sleep(0.1)
    return f"http://127.0.0.1:{port}/viewer2/index.html?hair=none", server


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("name"); ap.add_argument("url", nargs="?"); ap.add_argument("--reference", default="viewer2-2026-11-26")
    # the solved set the builds are made from, when no page URL is given
    ap.add_argument("--set")
    ap.add_argument("--raw", action="store_true")
    # the shared base the set's heads are built on, when it is not sliders/input/base.bin (reading 133 reads each head's change from it)
    ap.add_argument("--base")
    # the folder of the sex bases the set's heads are built on (start_m.bin, start_f.bin and mhonly.json; reading 137 reads each head's
    # change from its own sex's base)
    ap.add_argument("--sexbase")
    ap.add_argument("--only", default="", help="registry numbers to run, comma separated; the others keep their saved results")
    a = ap.parse_args()
    base = os.path.join(CAT, "_scorecard", a.name)
    server = None
    offline = not a.url
    if offline:
        served_set = re.search(r'const SET = "([^"]*)";', open(os.path.join(VIEWER, "viewer2", "sliders.js")).read()).group(1)
        set_name = a.set or (a.name if os.path.isdir(os.path.join(SETS, a.name)) else served_set)
        global PUSH
        if os.path.isdir(os.path.join(SETS, set_name, "eyeballs")):
            PUSH = ":" + os.path.join(SETS, set_name, "eyeballs")
        subprocess.run([os.path.join(RUST_BIN, "scorecard_builds"), base, set_name, "--root", VIEWER, *(["--raw"] if a.raw else [])], check=True)
        a.url, server = own_page(set_name, base)
        print(f"builds of the set {set_name} written with no browser; readings 117, 127 and 118 read the scorecard's own page {a.url}")
    else:
        subprocess.run(["node", os.path.join(HERE, "read57.mjs"), base, a.url], check=True)
    b = os.path.join(base, "builds")
    ref = os.path.join(CAT, "_scorecard", a.reference, "builds")
    if not os.path.exists(os.path.join(ref, "full_tris.bin")):
        raise SystemExit(f"STOP: no scorecard builds for the reference {a.reference}; run its scorecard first")
    tmp = os.path.join(base, "out"); logs = os.path.join(base, "logs")
    os.makedirs(tmp, exist_ok=True); os.makedirs(logs, exist_ok=True)
    card = {"set": a.name, "url": a.url, "reference": a.reference, "readings": []}
    if offline:
        card["solved_set"] = set_name
        card["url"] = f"no browser (builds from mhonly/sets/{set_name}{', raw' if a.raw else ''})"
    out_dir = os.path.join(CAT, a.name)
    saved = {}
    if a.only and os.path.exists(os.path.join(out_dir, "scorecard.json")):
        saved = {r["n"]: r for r in json.load(open(os.path.join(out_dir, "scorecard.json")))["readings"]}
    only = {int(x) for x in a.only.split(",") if x}
    todo = []
    for r in readings(b, ref, tmp, a.url, a.base, a.sexbase, set_name if offline else None):
        if only and r["n"] not in only:
            if r["n"] in saved:
                card["readings"].append(saved[r["n"]])
            continue
        todo.append(r)
    # the readings run SCORE_JOBS at a time (6 by default). Two kinds wait: readings that share a page read ("pre_done") run one after
    # the other, so the read is made once, and a reading whose env names another reading's output file waits for that reading
    import threading
    from concurrent.futures import ThreadPoolExecutor
    locks = {r["pre_done"]: threading.Lock() for r in todo if r.get("pre_done")}
    made = {os.path.join(tmp, r["out"]): threading.Event() for r in todo if r.get("out")}

    def run(r):
        for v in r["env"].values():
            if v in made and v != os.path.join(tmp, r.get("out") or ""):
                made[v].wait()
        lock = locks.get(r.get("pre_done"))
        try:
            if lock:
                lock.acquire()
            return one(r)
        finally:
            if lock:
                lock.release()
            if r.get("out") and os.path.join(tmp, r["out"]) in made:
                made[os.path.join(tmp, r["out"])].set()

    def one(r):
        env = {**os.environ, **r["env"]}
        text = ""
        # a page read is skipped once it holds all 57 heads (mouth_open_read.mjs does not resume)
        done = r.get("pre_done") and os.path.isdir(r["pre_done"]) and len(os.listdir(r["pre_done"])) >= len(HEADS)
        if r.get("pre") and not done:
            p = subprocess.run(r["pre"], cwd=r["cwd"], env={**env, **r.get("pre_env", {})}, capture_output=True, text=True)
            text += p.stdout[-2000:] + p.stderr[-2000:]
            if p.returncode != 0:
                text += f"\nscorecard: the page read failed (exit {p.returncode})"
                open(os.path.join(logs, f"{r['n']}.txt"), "w").write(text)
                return {k: r[k] for k in ("n", "name", "zone", "see", "script", "mark")} | {"ran": False, "flags": {}}
        for cmd in [r["cmd"]] + ([r["then"]] if r.get("then") else []):
            exe = os.path.join(RUST_BIN, RUST.get(os.path.basename(cmd[0]), ""))
            # skull_peak.py and skull_top.py take the folder of their scripts first, which the binaries do not take
            args = cmd[2:] if os.path.basename(cmd[0]) in ("skull_peak.py", "skull_top.py") else cmd[1:]
            run_cmd = [exe, *args] if os.path.basename(cmd[0]) in RUST and os.path.exists(exe) else [PY, "-I", *cmd]
            p = subprocess.run(run_cmd, cwd=r["cwd"], env=env, capture_output=True, text=True)
            text += f"[ran {os.path.basename(run_cmd[0])}]\n"
            text += p.stdout + p.stderr
        open(os.path.join(logs, f"{r['n']}.txt"), "w").write(text)
        try:
            flags = parse(r, text, tmp, ref == b)
        except Exception as e:
            flags = None
            text += f"\nscorecard: could not read the flags ({e})"
        ok = flags is not None
        row = {k: r[k] for k in ("n", "name", "zone", "see", "script", "mark")} | {"ran": ok, "flags": flags or {}}
        if ok and r["parse"] == "gap":
            # the outline readings also give the broken mark (gaps/marks.py) and, per part, the median gap and how many heads are off and broken
            d = json.load(open(os.path.join(tmp, r["out"])))
            row["broken"] = {h: ", ".join(v["broken"]) for h, v in d["set"].items() if v["broken"]}
            row["parts"] = d["set/summary"]
        if ok and r["n"] in BROKEN_FLAGS:
            row["broken"] = dict(flags)
        if ok and r["n"] == 136:
            d = json.load(open(os.path.join(tmp, "eye_likeness.json")))["set"]
            row["broken"] = {h: w for h, w in flags.items() if d[h]["gap"] > 2.0}
        if ok and r["n"] == 132:
            d = json.load(open(os.path.join(tmp, "lowlip_sunk.json")))["set"]
            row["broken"] = {h: w for h, w in flags.items() if d[h]["gap"] > 5.0}
        if ok and r["n"] == 131:
            d = json.load(open(os.path.join(tmp, "eye_height.json")))["set"]
            row["broken"] = {h: w for h, w in flags.items() if abs(d[h]) > 5.0}
        return row

    try:
        # a reading that waits for another's page read holds a thread while it waits, so each one gets a thread more
        waiting = len([r for r in todo if r.get("pre_done")]) - len(locks)
        with ThreadPoolExecutor(int(os.environ.get("SCORE_JOBS", "6")) + waiting) as pool:
            # the page reads take longest, so they start first
            futures = {id(r): pool.submit(run, r) for r in sorted(todo, key=lambda r: not r.get("pre"))}
            for r, row in ((r, futures[id(r)].result()) for r in todo):
                card["readings"].append(row)
                ok, flags = row["ran"], row["flags"]
                print(f"{r['n']:4d} {r['name']:48s} " + (f"{len(flags)} heads flagged" + (f", {len(row['broken'])} broken" if "broken" in row else "") if ok else "did not run, see " + os.path.join(logs, f"{r['n']}.txt")), flush=True)
    finally:
        if server:
            server.terminate()
    missed = [r["n"] for r in card["readings"] if not r["ran"]]
    if missed:
        print(f"STOP: readings {', '.join(map(str, missed))} did not run; their logs are in {logs}", flush=True)
    card["broken_heads"] = broken_heads(card)
    os.makedirs(out_dir, exist_ok=True)
    json.dump(card, open(os.path.join(out_dir, "scorecard.json"), "w"), indent=1)
    open(os.path.join(out_dir, "summary.txt"), "w").write(summary(card))
    print("summary:", os.path.join(out_dir, "summary.txt"))


# The readings whose single mark already means "broken". The outline readings carry their own broken mark (gaps/marks.py). Every other
# reading's flag is "off" only.
BROKEN_FLAGS = {115, 119, 121, 125}


def broken_heads(card):
    """The heads that some reading calls broken, the most broken first: per head, each such reading's number, name and what it says."""
    by = {}
    for r in card["readings"]:
        for h, why in r.get("broken", {}).items():
            by.setdefault(h, []).append({"n": r["n"], "name": r["name"], "why": why})
    return [{"head": h, "count": len(v), "readings": v} for h, v in sorted(by.items(), key=lambda kv: (-len(kv[1]), kv[0]))]


def summary(card):
    """The set's scorecard as plain text, ready to paste into a report: the broken heads first, then each reading's flagged heads."""
    L = [f"Scorecard of the set {card['set']} ({card['url']}), all 57 heads.", ""]
    bh = card["broken_heads"]
    withb = [r for r in card["readings"] if "broken" in r]
    L.append(f"Broken heads: {len(bh)} of 57. A head is broken when a reading with a broken mark puts it past that mark. The readings with a "
             "broken mark are " + ", ".join(f"{r['n']} ({r['name']})" for r in withb) + ".")
    L.append("")
    L.append("In short, the most broken first (head: the readings that call it broken):")
    for b in bh:
        L.append(f"- {b['head']}: " + ", ".join(str(x["n"]) for x in b["readings"]))
    L += ["", "Per reading, the broken heads:"]
    for r in withb:
        L.append(f"- Reading {r['n']} ({r['name']}), {len(r['broken'])} heads: " + (", ".join(sorted(r["broken"])) or "none"))
    L += ["", "Every broken head with what each reading says:"]
    for b in bh:
        L.append(f"- {b['head']}, broken in {b['count']} reading{'s' if b['count'] > 1 else ''}: " + "; ".join(f"reading {x['n']} ({x['name']}): {x['why']}" for x in b["readings"]))
    L += ["", "Heads flagged per reading (the reading's own mark, which reads likeness or a fault):"]
    for r in card["readings"]:
        if not r["ran"]:
            L.append(f"- Reading {r['n']} ({r['name']}) did not run.")
            continue
        f = r["flags"]
        L.append(f"- Reading {r['n']} ({r['name']}): {len(f)} heads flagged" + (f", {len(r['broken'])} broken" if "broken" in r else "") + "." + (" " + "; ".join(f"{h}: {w}" for h, w in sorted(f.items())) if f else ""))
    return "\n".join(L) + "\n"


if __name__ == "__main__":
    if sys.argv[1:2] == ["--summary"]:
        # rewrites the broken heads and summary.txt of sets already scored: scorecard.py --summary <set name> ...
        for name in sys.argv[2:]:
            f = os.path.join(CAT, name, "scorecard.json")
            card = json.load(open(f))
            card["broken_heads"] = broken_heads(card)
            json.dump(card, open(f, "w"), indent=1)
            open(os.path.join(CAT, name, "summary.txt"), "w").write(summary(card))
    else:
        main()
