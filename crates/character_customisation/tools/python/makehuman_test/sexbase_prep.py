"""The sex-base test, step 1: a male and a female base from MakeHuman's own gender control, and the jobs that read each slider's movement.

Today every head starts from one shared base (base.bin), which sits halfway between MakeHuman's male and female heads. Here the male base is
the shared base plus MakeHuman's move from gender 0 to gender 1 (head.Head.macro_weights, at age 0, the young end the first fit used, and
the three regions at a third each), and the female base the move to gender -1. The moves are scaled by MH_SCALE, as package_mh.py does.

MakeHuman's male head is 5.5% larger than its neutral one, and its female head as much smaller. KOTOR's male and female heads are the same
size in the head frame (today's builds differ by -0.5%). So the overall size and place of each move, fitted on the skin, are taken out
(KEEP_SIZE=1 keeps them). What is left is the shape of a male or a female head at the base's size.

Writes into <out dir>: base_m.bin and base_f.bin (4,750 float32 positions, as base.bin), sex_m.bin and sex_f.bin (the moves, the same
layout), run.json (each head's sex, from viewer 2's heads.js), and jobs_resp.json for mhbuild.mjs: every slider of the solve at rest on
pmhc04, then each one at 1 and, when it can go below 0, at -1.

Usage: python -I sexbase_prep.py <out dir> <today's build dir (mhbuild.mjs, for its meta.json)>"""
import json, os, re, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
sys.path.insert(0, LF)
from head import Head
from skull_lib import FSC

HEADS_JS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../viewer2/heads.js")
# the sliders the solve leaves at each head's own value: the eye curve and the lid lifts (constructions, not pushes of the skin), the old
# "Lip shape" tab (only "Mouth opening" shows, and it is held), the skin's smoothing, and the sliders viewer 2 hides
HELD_FEATURES = {"eyes", "lips", "skin"}
HELD_KINDS = {"curve", "named", "proportion", "throat"}
MH_EYES_UNUSED = ["Corner1 (down / up)", "Corner2 (down / up)", "Height1", "Height2", "Height3", "Size", "Push1 (in / out)", "Push2 (in / out)",
                  "Position (down / up)", "Position (in / out)"]
HIDDEN = {("mh_chin", "Jaw drop")} | {("mh_eyes", f"{n} ({s})") for n in MH_EYES_UNUSED for s in ("left", "right")}


def sexes():
    txt = open(need(HEADS_JS)).read()
    sex = {}
    for n in re.findall(r'"(p[fm]h[abc]\d\d|pmba01)"', txt):
        sex[n] = n[1]
    for n, s in re.findall(r'\["(comm_[abw]_[fm]2?)", "[A-Z]", "([fm])"', txt):
        sex[n] = s
    for n in re.findall(r'"(old_[abw]_[fm])"', txt):
        sex[n] = n[-1]
    for n, s in re.findall(r'\["([a-z_0-9]+)", "[^"]+", "([mf])"\]', txt):
        sex[n] = s
    return sex


def solvable(m):
    return not (m["fixed"] or m["feature"] in HELD_FEATURES or m["kind"] in HELD_KINDS or (m["feature"], m["name"]) in HIDDEN)


if __name__ == "__main__":
    out, today = sys.argv[1:3]
    os.makedirs(out, exist_ok=True)
    names = heads()
    sex = sexes()
    missing = [h for h in names if h not in sex]
    if missing:
        raise SystemExit(f"no sex in heads.js for {missing}")
    b = base()
    skin = u8("skin").astype(bool)
    H = Head(os.path.join(DATA, "likeness"))
    regions = (1 / 3, 1 / 3, 1 / 3)
    mid = H.deform(H.macro_weights(0.0, 0.0, regions))
    for key, g in (("m", 1.0), ("f", -1.0)):
        d = (H.deform(H.macro_weights(g, 0.0, regions)) - mid) * MH_SCALE
        if os.environ.get("KEEP_SIZE") != "1":
            c = b[skin].mean(0)
            P = b - c
            s = (d[skin] * P[skin]).sum() / (P[skin] ** 2).sum()
            d = d - s * P
            d = d - d[skin].mean(0)
            print(f"{key}: size {100 * s:+.2f}% taken out")
        print(f"{key}: the move averages {FSC * np.linalg.norm(d[skin], axis=1).mean():.2f} mm on the skin")
        d.astype(np.float32).tofile(os.path.join(out, f"sex_{key}.bin"))
        (b + d).astype(np.float32).tofile(os.path.join(out, f"base_{key}.bin"))
    json.dump({"sex": {h: sex[h] for h in names}}, open(os.path.join(out, "run.json"), "w"), indent=0)
    meta = json.load(open(need(os.path.join(today, "meta.json"))))["meta"]
    jobs = [{"name": "z", "head": "pmhc04", "values": {}}]
    for m in meta:
        if not solvable(m):
            continue
        for v in (1.0, -1.0) if m["low"] < 0 else (1.0,):
            jobs.append({"name": f"j{len(jobs):04d}", "head": "pmhc04", "values": {f"{m['feature']}:{m['name']}": v}, "slider": f"{m['feature']}:{m['name']}", "at": v})
    json.dump(jobs, open(os.path.join(out, "jobs_resp.json"), "w"))
    print(f"{sum(h in sex and sex[h] == 'm' for h in names)} male and {sum(sex[h] == 'f' for h in names)} female heads, {len(jobs) - 1} response jobs")
