"""The scorecard of a set: every live reading of the registry (docs/research/2026-11-27-head-measures-registry.md) that needs only the page's
own builds, run on all 57 heads, with each head's flags. The catalog page shows it next to the pictures.

Usage: python -I scorecard.py <set name> <page URL> [--reference <set name>]
- read57.mjs reads the page's builds into <catalog>/_scorecard/<set name>/ (resumable; a head already read is not read again).
- Each reading runs from the worktree that holds it, read-only, on those builds. The reference (viewer 2's own scorecard set, by default
  viewer2-2026-11-26) is the build that the readings with a reference compare against. Without a reference the set is its own.
- Writes <catalog>/<set name>/scorecard.json: per reading its name, what a person sees when it fails, its script, its mark and the heads it
  flags with why; and the log of every run in <catalog>/_scorecard/<set name>/logs/.
The worktrees are found under the repository's .claude/worktrees (WORKTREES overrides it)."""
import argparse, json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
CAT = os.path.expanduser("~/.claude/tools/likeness-fit-data/catalog")
DATA = os.path.expanduser("~/.claude/tools/likeness-fit-data")
PY = sys.executable
REPO = os.path.abspath(os.path.join(HERE, "../../../../.."))
WT = os.environ.get("WORKTREES") or os.path.join(REPO.split("/.claude/worktrees/")[0], ".claude", "worktrees")
MOUTH = os.path.join(WT, "mh-mouth", "crates/character_customisation/tools/python/makehuman_test")
SKULL = os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test")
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
def readings(b, ref, tmp):
    j = lambda n: os.path.join(tmp, n)
    lab = [f"set={b}"]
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
        dict(n=83, name="Skull silhouettes", zone="skull", see="The skull's outline differs from KOTOR's from the front, the side, behind or above.",
             script="makehuman_test/skull2_measure.py and skull2_report.py", mark="the gap to the nearest other KOTOR head", cwd=SKULL,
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
            w = [f"{k} {x['gap']:.1f} mm" for k, x in parts.items() if x.get("fail")]
            if w:
                out[h] = ", ".join(w)
        return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("name"); ap.add_argument("url"); ap.add_argument("--reference", default="viewer2-2026-11-26")
    ap.add_argument("--only", default="", help="registry numbers to run, comma separated; the others keep their saved results")
    a = ap.parse_args()
    base = os.path.join(CAT, "_scorecard", a.name)
    subprocess.run(["node", os.path.join(HERE, "read57.mjs"), base, a.url], check=True)
    b = os.path.join(base, "builds")
    ref = os.path.join(CAT, "_scorecard", a.reference, "builds")
    if not os.path.exists(os.path.join(ref, "full_tris.bin")):
        raise SystemExit(f"STOP: no scorecard builds for the reference {a.reference}; run its scorecard first")
    tmp = os.path.join(base, "out"); logs = os.path.join(base, "logs")
    os.makedirs(tmp, exist_ok=True); os.makedirs(logs, exist_ok=True)
    card = {"set": a.name, "url": a.url, "reference": a.reference, "readings": []}
    out_dir = os.path.join(CAT, a.name)
    saved = {}
    if a.only and os.path.exists(os.path.join(out_dir, "scorecard.json")):
        saved = {r["n"]: r for r in json.load(open(os.path.join(out_dir, "scorecard.json")))["readings"]}
    only = {int(x) for x in a.only.split(",") if x}
    for r in readings(b, ref, tmp):
        if only and r["n"] not in only:
            if r["n"] in saved:
                card["readings"].append(saved[r["n"]])
            continue
        env = {**os.environ, **r["env"]}
        text = ""
        for cmd in [r["cmd"]] + ([r["then"]] if r.get("then") else []):
            p = subprocess.run([PY, "-I", *cmd], cwd=r["cwd"], env=env, capture_output=True, text=True)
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
        card["readings"].append(row)
        print(f"{r['n']:4d} {r['name']:48s} " + (f"{len(flags)} heads flagged" + (f", {len(row['broken'])} broken" if "broken" in row else "") if ok else "did not run, see " + os.path.join(logs, f"{r['n']}.txt")), flush=True)
    os.makedirs(out_dir, exist_ok=True)
    json.dump(card, open(os.path.join(out_dir, "scorecard.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
