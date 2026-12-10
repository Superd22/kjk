"""The one command of the comparison catalog: shoots a set on a viewer 2 page, reads its numbers, and adds it to the browsable page.

Usage: python -I catalog.py <set name> <page URL> [--reference <set name>] [--heads all | head,head,...]
- <set name> names the folder under ~/.claude/tools/likeness-fit-data/catalog/. An existing folder is never overwritten: the run stops.
- <page URL> is viewer 2 (http://127.0.0.1:8765/viewer2/index.html) or a test stack's link with its query. The head and the hair are set by
  the command; every other part of the query is kept.
- --reference names the set shown as "viewer 2" next to a test set, so a test set shows KOTOR, viewer 2 and the set side by side. Without it,
  the set is its own reference (the run of viewer 2 itself).
- --heads defaults to the 20 heads of the standing list; "all" runs the 57.
Env SHOOT_GPU=1 runs Chrome on the real GPU (see cdp.mjs). The page is served by serve.sh."""
import argparse, datetime, json, os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
CAT = os.path.expanduser("~/.claude/tools/likeness-fit-data/catalog")
# The 14 player heads first (pfhb04 is "Female B4" in the viewer and pmba01 is "Male B1"), then the six named heads.
DEFAULT = ["pfha02", "pfha05", "pfha06", "pfhb04", "pfhc02", "pmba01", "pmha01", "pmha02", "pmha04", "pmha05", "pmha06", "pmhc01", "pmhc03",
           "pmhc04", "p_bastilah", "p_kreiah", "p_joleeh", "sith_app", "comm_a_f", "comm_w_m"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("name"); ap.add_argument("url")
    ap.add_argument("--reference"); ap.add_argument("--heads", default="")
    ap.add_argument("--title", default="")
    a = ap.parse_args()
    py = sys.executable
    sys.path.insert(0, os.path.join(HERE, "readings"))
    from lib import heads as all_heads
    hs = all_heads() if a.heads == "all" else (a.heads.split(",") if a.heads else DEFAULT)
    out = os.path.join(CAT, a.name)
    if os.path.exists(out):
        raise SystemExit(f"STOP: {out} exists; catalogs are never overwritten, pick a new set name")
    ref = os.path.join(CAT, a.reference) if a.reference else None
    if ref and not os.path.exists(os.path.join(ref, "set.json")):
        raise SystemExit(f"STOP: no reference set {a.reference}")
    os.makedirs(out)
    missing = [h for h in hs if not os.path.exists(os.path.join(CAT, "_kotor", f"{h}.json"))]
    if missing:
        subprocess.run([py, "-I", os.path.join(HERE, "kotor_prep.py"), CAT, *missing], check=True)
    subprocess.run(["node", os.path.join(HERE, "shoot.mjs"), out, a.url, *hs], check=True)
    subprocess.run([py, "-I", os.path.join(HERE, "readout.py"), out, *([ref] if ref else [])], check=True)
    subprocess.run([py, "-I", os.path.join(HERE, "gaps", "coronal_strip.py"), out, *([ref] if ref else [])], check=True)
    done = [h for h in hs if os.path.exists(os.path.join(out, h, "numbers.json"))]
    gpu = all(json.load(open(os.path.join(out, h, "shot.json"))).get("gpu") for h in done)
    meta = {"name": a.name, "title": a.title or a.name, "url": a.url, "reference": a.reference, "heads": done,
            "date": datetime.datetime.now().strftime("%Y-%m-%d %H:%M"), "gpu": gpu, "shoot_gpu": bool(os.environ.get("SHOOT_GPU"))}
    json.dump(meta, open(os.path.join(out, "set.json"), "w"), indent=1)
    index()
    print(f"catalog {a.name}: {len(done)} of {len(hs)} heads in {out}")


def index():
    """Lists every set for the page, newest first, and puts the page at the catalog's root."""
    sets = []
    for d in sorted(os.listdir(CAT)):
        f = os.path.join(CAT, d, "set.json")
        if os.path.exists(f):
            sets.append(json.load(open(f)))
    sets.sort(key=lambda s: s["date"], reverse=True)
    json.dump(sets, open(os.path.join(CAT, "sets.json"), "w"), indent=1)
    shutil.copy(os.path.join(HERE, "index.html"), os.path.join(CAT, "index.html"))


if __name__ == "__main__":
    if sys.argv[1:] == ["--index"]:
        index()
    else:
        main()
