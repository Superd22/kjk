"""MakeHuman sliders alone, step 1: the sliders of the test and the jobs that read each one's movement through viewer 2's own kit.

A head of this test is a base for its sex plus MakeHuman's own sliders. There are no local sliders, no fixed bases and no constructions.
The sliders are every MakeHuman target that viewer 2's sets load: the features whose name starts with "mh_", and the nose's 21 MakeHuman
sliders (feature "nose", kind "shape"). Left out are the ears (masked out of the fit and the measures), "Jaw drop" (it opens the mouth)
and the 20 eye sliders viewer 2 hides. The eyes and their eye curve stay as they are today.

The jobs build pmhc04 with every slider at rest and the fixed bases switched off (?fixedoff=all), then each slider alone at 1 and, when it
can go below 0, at -1. Run them with mhbuild.mjs (JOBS=<out>/jobs.json QUERY=&fixedoff=all).

Usage: python -I prep.py <out dir> <meta.json of any mhbuild.mjs run on the test stack>
Writes <out>/sliders.json (key, low, high) and <out>/jobs.json."""
import json, os, sys

HIDDEN_EYES = ["Corner1 (down / up)", "Corner2 (down / up)", "Height1", "Height2", "Height3", "Size", "Push1 (in / out)", "Push2 (in / out)",
               "Position (down / up)", "Position (in / out)"]
HIDDEN = {("mh_chin", "Jaw drop")} | {("mh_eyes", f"{n} ({s})") for n in HIDDEN_EYES for s in ("left", "right")}


def makehuman(m):
    if m["fixed"] or m["kind"] != "shape" or (m["feature"], m["name"]) in HIDDEN or m["feature"] == "mh_ears":
        return False
    return m["feature"].startswith("mh_") or m["feature"] == "nose"


if __name__ == "__main__":
    out, meta_file = sys.argv[1:3]
    os.makedirs(out, exist_ok=True)
    meta = json.load(open(meta_file))["meta"]
    sliders = [{"key": f"{m['feature']}:{m['name']}", "low": m["low"], "high": m["high"]} for m in meta if makehuman(m)]
    jobs = [{"name": "z", "head": "pmhc04", "values": {}}]
    for s in sliders:
        for v in (1.0, -1.0) if s["low"] < 0 else (1.0,):
            jobs.append({"name": f"j{len(jobs):04d}", "head": "pmhc04", "values": {s["key"]: v}, "slider": s["key"], "at": v})
    json.dump(sliders, open(os.path.join(out, "sliders.json"), "w"), indent=0)
    json.dump(jobs, open(os.path.join(out, "jobs.json"), "w"))
    print(f"{len(sliders)} MakeHuman sliders, {len(jobs) - 1} response jobs")
