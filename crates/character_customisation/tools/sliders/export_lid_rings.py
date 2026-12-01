"""Writes the rings of skin round each eye of our head, with how far MakeHuman's eye closing shape moves each of them down.

MakeHuman's skin round the eye is a grid: rings that run round the opening, crossed by spokes that run away from it. Ring 0 is the edge
of the opening on the eyeball (`lid_edges.json`), ring 3 is the front edge of the lids, and the rings after it climb the lid. The closing
shapes are MakeHuman's expression units `eye-left-closure` and `eye-right-closure` (CC0), which lower the upper lid onto the lower one on
MakeHuman's own head.

Usage: python3 -I export_lid_rings.py <mpfb2 repo> <lid_edges.json> <out.txt>

The file is what `head_eyes::lid_close` reads: a line `eye L` or `eye R` ("L" is the character's left, at +x), then one line per spoke
in `lid_edges.json`'s order round the opening. A spoke's line starts with `u` (upper lid) or `l` (lower lid) and has one word per ring:
the vertex's copies among our head's 4,750 vertices (numbered as `export_mh.py` numbers them), joined by commas, then a colon and how
far down the closing shape moves it, in mm.
"""
import gzip, json, os, sys

repo, edges, out = sys.argv[1], sys.argv[2], sys.argv[3]
data = os.path.join(repo, "src", "mpfb", "data")
CUT_Y, RINGS = 5.3, 10
verts, grp, groups = [], None, {}
for line in open(os.path.join(data, "3dobjs", "base.obj")):
    if line.startswith("v "):
        verts.append([float(x) for x in line.split()[1:4]])
    elif line.startswith("g "):
        grp = line.split()[1]
    elif line.startswith("f "):
        toks = [t.split("/") for t in line.split()[1:]]
        groups.setdefault(grp, []).append([(int(t[0]) - 1, int(t[1]) - 1 if len(t) > 1 and t[1] else -1) for t in toks])
split, new_of, count, faces = {}, {}, 0, []
for f in groups["body"]:
    if all(verts[v][1] > CUT_Y for v, _ in f):
        for key in f:
            if key not in split:
                split[key] = count
                new_of.setdefault(key[0], []).append(count)
                count += 1
        faces.append([v for v, _ in f])
old_of = {i: v for (v, _), i in split.items()}
beside = {}
for f in faces:
    for a, b in zip(f, f[1:] + f[:1]):
        beside.setdefault(a, set()).add(b)
        beside.setdefault(b, set()).add(a)
lines = []
for side, name in (("L", "left"), ("R", "right")):
    eye = json.load(open(edges))["eyes"][side]
    down = {}
    for line in gzip.open(os.path.join(data, "targets", "expression", "units", "caucasian", f"eye-{name}-closure.target.gz"), "rt"):
        if line.startswith("#") or not line.strip():
            continue
        p = line.split()
        down[int(p[0])] = -float(p[2]) * 100
    rings = [[old_of[i] for i in eye["edge"]]]
    seen = set(rings[0])
    for k in range(RINGS - 1):
        ring = []
        for v in rings[-1]:
            free = [u for u in beside[v] if u not in seen]
            assert k == 0 or len(free) == 1, (side, k, v, free)
            # the edge has skin on both sides: the lids in front of it, the socket behind it
            ring.append(max(free, key=lambda u: verts[u][2]) if k == 0 else free[0])
        seen.update(ring)
        rings.append(ring)
    lines.append(f"eye {side}")
    for s, lid in enumerate(eye["lid"]):
        words = [",".join(str(i) for i in new_of[ring[s]]) + f":{max(down.get(ring[s], 0.0), 0.0):.2f}" for ring in rings]
        lines.append(lid[0] + " " + " ".join(words))
    moved = sum(1 for ring in rings for v in ring if down.get(v, 0.0) > 0)
    print(f"{side}: the closing shape lowers {moved} vertices of the first {RINGS} rings", file=sys.stderr)
open(out, "w").write("\n".join(lines) + "\n")
