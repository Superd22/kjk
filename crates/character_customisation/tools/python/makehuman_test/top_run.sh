#!/bin/zsh
# The top of the face's port to the MakeHuman method: builds one brow set's movements and rest heads on the test stack, solves the 56
# heads from the shared base with the chosen sets, builds the solved heads and reads them (top_solve.py). Made from jaw_run.sh.
# Usage: top_run.sh <scratch dir> <brow set in toptest/> [solve sets, default brow,mh_brow,mh_eyes]
# env PORT (the test stack, 8786), EYES (top_eyes.py's values, default <scratch>/eyes_base.json), LIFTS (top_lift.py's values of the lids'
# lift, kept in every build and not solved here), FREE=1 and the other env of top_solve.py.
set -e
S=$1; SET=$2; SETS=${3:-brow,mh_brow,mh_eyes}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/toptest/data/web/toptest
export PORT=${PORT:-8786}
EYES=${EYES:-$S/eyes_base.json}
TAG=${TAG:-$SET}
Q="&mh=forehead,eyes&topset=$SET"
R=$S/r_$TAG; mkdir -p $R
cd $P && QUERY=$Q node mhbuild.mjs $R/t0 pmhc04 >/dev/null
# one job per slider end of the brow set and MakeHuman's two tabs, built on pmhc04 with its eyes placed and every slider of the sets at
# rest, and the rest builds of every head with its eyes placed
(cd ~/.claude/tools/likeness-fit && $PY -I - $R $EYES ${LIFTS:-} <<'PYEOF'
import json, sys
R, eyes_f = sys.argv[1:3]
eyes = json.load(open(eyes_f))
# LIFTS: each head's lift of the lids' edges (top_lift.py), kept at rest in every build
if len(sys.argv) > 3:
    lifts = json.load(open(sys.argv[3]))
    eyes = {h: {**e, **lifts.get(h, {})} for h, e in eyes.items()}
m = json.load(open(f"{R}/t0/meta.json"))["meta"]
rest = {}
for x in m:
    f = x["feature"]
    if (f == "brow" or f.startswith("mh_")) and not x["fixed"] and x["kind"] != "curve":
        rest[f"{f}:{x['name']}"] = x["zero"] or 0
base = {**rest, **eyes["pmhc04"]}
jobs = [{"name": "j0000", "head": "pmhc04", "values": base, "label": "zero"}]
for x in m:
    f = x["feature"]
    if not (f == "brow" or f.startswith("mh_")) or x["fixed"] or x["kind"] == "curve": continue
    for v in ((1,) if f == "brow" or x["low"] >= 0 else (-1, 1)):
        jobs.append({"name": f"j{len(jobs):04d}", "head": "pmhc04", "values": {**base, f"{f}:{x['name']}": v}, "label": f"{f}__{x['name']}__{v}"})
json.dump(jobs, open(f"{R}/jobs_resp.json", "w"))
json.dump({h: {**rest, **e} for h, e in eyes.items()}, open(f"{R}/v_rest.json", "w"))
PYEOF
)
rm -rf $R/resp $R/b0 $R/b_s
QUERY=$Q JOBS=$R/jobs_resp.json node mhbuild.mjs $R/resp >/dev/null
FULL=1 QUERY=$Q VALUES=$R/v_rest.json node mhbuild.mjs $R/b0 >/dev/null
cd ~/.claude/tools/likeness-fit
TOPSET=$SET TOPDIR=$W $PY -I $P/top_solve.py $SETS $R/b0 $R/resp $R/sol.json | tail -4
$PY -I -c "
import json
z = json.load(open('$R/v_rest.json')); v = json.load(open('$R/sol.json'))['values']
json.dump({h: {**z[h], **x} for h, x in v.items()}, open('$R/v_sol.json', 'w'))"
cd $P && FULL=1 QUERY=$Q VALUES=$R/v_sol.json node mhbuild.mjs $R/b_s >/dev/null
cd ~/.claude/tools/likeness-fit && TOPSET=$SET TOPDIR=$W $PY -I $P/top_solve.py read $R/b_s $R/read.json
cp $R/v_sol.json $W/values_$TAG.json
