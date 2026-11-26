#!/bin/zsh
# The skull's solve on the test stack: builds one slider end at a time and every head with the solved sets at rest, solves every head
# (skull_solve.py), builds the solved heads and reads them (skull_measure.py).
# Usage: skull_run.sh <scratch dir> <run name> <solve sets, e.g. mh_head,mh_cheeks>
# env MH (MakeHuman tabs to load, default head,cheeks), SKULLSET (a set made by skull_add.py), and the env of skull_solve.py. SKULL_QUERY=""
# builds on viewer 2's default, where the skull's tab and MakeHuman's head shape and cheeks are loaded already (sets mh_head,mh_cheeks,skull).
# The old tabs "Throat and skull" (its skull sliders) and "Cheekbones and cheeks" rest unless they are solved.
set -e
S=$1; NAME=$2; SETS=$3
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
export PORT=${PORT:-8788}
Q=${SKULL_QUERY-"&mh=${MH:-head,cheeks}${SKULLSET:+&skullset=$SKULLSET}"}
R=$S/r_$NAME; mkdir -p $R
cd $P && QUERY=$Q node mhbuild.mjs $R/t0 pmhc04 >/dev/null
(cd ~/.claude/tools/likeness-fit && $PY -I - $R $SETS <<'PYEOF'
import json, sys
R, sets = sys.argv[1], sys.argv[2].split(",")
m = json.load(open(f"{R}/t0/meta.json"))["meta"]
jobs, rest = [{"name": "j0000", "head": "pmhc04", "values": {}, "label": "zero"}], {}
for x in m:
    f = x["feature"]
    if x["fixed"]: continue
    old_skull = f == "skull" and x["name"] in ("Skull width", "Skull length", "Skull height", "Crown place")
    if f in sets or old_skull or f == "cheeks" or f.startswith("mh_head") or f.startswith("mh_cheeks") or f == "skull_add":
        rest[f"{f}:{x['name']}"] = x["zero"] or 0
    if f not in sets: continue
    for v in ((1,) if not f.startswith("mh_") else (-1, 1)):
        jobs.append({"name": f"j{len(jobs):04d}", "head": "pmhc04", "values": {f"{f}:{x['name']}": v}, "label": f"{f}__{x['name']}__{v}"})
json.dump(jobs, open(f"{R}/jobs_resp.json", "w")); json.dump({"*": rest}, open(f"{R}/v_rest.json", "w"))
PYEOF
)
rm -rf $R/resp $R/b0 $R/b_s
QUERY=$Q JOBS=$R/jobs_resp.json node mhbuild.mjs $R/resp >/dev/null
QUERY=$Q VALUES=$R/v_rest.json FULL=1 node mhbuild.mjs $R/b0 >/dev/null
cd ~/.claude/tools/likeness-fit
$PY -I $P/skull_solve.py $SETS $R/b0 $R/resp $R/sol.json | tail -n 2
$PY -I -c "
import json
z = json.load(open('$R/v_rest.json'))['*']; v = json.load(open('$R/sol.json'))['values']
json.dump({h: {**z, **x} for h, x in v.items()}, open('$R/v_sol.json', 'w'))"
cd $P && QUERY=$Q VALUES=$R/v_sol.json FULL=1 node mhbuild.mjs $R/b_s >/dev/null
cd ~/.claude/tools/likeness-fit && $PY -I $P/skull_measure.py $R/b_s $R/m_s.json
