#!/bin/zsh
# The jaw's port to the MakeHuman method: builds one jaw set's movements and rest heads on the test stack, solves every head from the
# shared base with that set and MakeHuman's chin and neck, builds the solved heads and reads them (jaw_solve.py).
# Usage: jaw_run.sh <scratch dir> <jaw set in jawtest/, or v4zi> [solve sets, default jaw,mh_chin,mh_neck]
# env PORT (the test stack, 8782), POSE (today's build with ?starts=own, default <scratch>/b_own), FREE=1 for jaw_solve.py, and MH, the
# MakeHuman tabs to load (chin,neck by default), and MHSET, the MakeHuman tabs' slider set (viewer 2's ?mhset=).
set -e
S=$1; SET=$2; SETS=${3:-jaw,mh_chin,mh_neck}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/jawtest/data/web/jawtest
export PORT=${PORT:-8782}
POSE=${POSE:-$S/b_own}
MH=${MH:-chin,neck}${MHSET:+&mhset=$MHSET}
if [[ $SET == v4zi ]]; then Q="&mh=$MH"; ENVS=(); else Q="&mh=$MH&jawset=$SET"; ENVS=(JAWSET=$SET JAWDIR=$W); fi
R=$S/r_$SET; mkdir -p $R
cd $P && QUERY=$Q node mhbuild.mjs $R/t0 pmhc04 >/dev/null
# one job per slider end of the jaw set, MakeHuman's chin and its neck, and every slider of them at rest for the rest builds
(cd ~/.claude/tools/likeness-fit && $PY -I - $R <<'EOF'
import json, sys
R = sys.argv[1]
m = json.load(open(f"{R}/t0/meta.json"))["meta"]
jobs, rest = [{"name": "j0000", "head": "pmhc04", "values": {}, "label": "zero"}], {}
for x in m:
    f = x["feature"]
    if not (f == "jaw" or f.startswith("mh_")) or x["fixed"]: continue
    rest[f"{f}:{x['name']}"] = x["zero"] or 0
    for v in ((1,) if f == "jaw" or x["low"] >= 0 else (-1, 1)):
        jobs.append({"name": f"j{len(jobs):04d}", "head": "pmhc04", "values": {f"{f}:{x['name']}": v}, "label": f"{f}__{x['name']}__{v}"})
json.dump(jobs, open(f"{R}/jobs_resp.json", "w")); json.dump({"*": rest}, open(f"{R}/v_rest.json", "w"))
EOF
)
rm -rf $R/resp $R/b0 $R/b_s
QUERY=$Q JOBS=$R/jobs_resp.json node mhbuild.mjs $R/resp >/dev/null
QUERY=$Q VALUES=$R/v_rest.json node mhbuild.mjs $R/b0 >/dev/null
cd ~/.claude/tools/likeness-fit
env $ENVS POSE=$POSE FREE=${FREE:-} $PY -I $P/jaw_solve.py $SETS $R/b0 $R/resp $R/sol.json | tail -3
$PY -I -c "
import json
z = json.load(open('$R/v_rest.json'))['*']; v = json.load(open('$R/sol.json'))['values']
json.dump({h: {**z, **x} for h, x in v.items()}, open('$R/v_sol.json', 'w'))"
cd $P && QUERY=$Q VALUES=$R/v_sol.json node mhbuild.mjs $R/b_s >/dev/null
cd ~/.claude/tools/likeness-fit && env $ENVS POSE=$POSE $PY -I $P/jaw_solve.py read $R/b_s
[[ $SET == v4zi ]] || cp $R/v_sol.json $W/values_$SET.json
