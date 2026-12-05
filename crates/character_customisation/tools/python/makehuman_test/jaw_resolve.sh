#!/bin/zsh
# Solves an already built jaw set again with other solve settings (env as jaw_solve.py, such as BEND, BEND_AT, BEND_AT_W, MH_KEEP), builds
# the solved heads and reads their gap and faults, without rebuilding the sliders' movements.
# Usage: jaw_resolve.sh <scratch dir> <set> <tag> [sets, default jaw,mh_chin,mh_neck,mh_asym]   (env MH: the MakeHuman tabs, chin,neck,asym)
set -e
S=$1; SET=$2; TAG=$3; SETS=${4:-jaw,mh_chin,mh_neck,mh_asym}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/jawtest/data/web/jawtest
R=$S/r_$SET
(cd ~/.claude/tools/likeness-fit && JAWSET=$SET JAWDIR=$W POSE=$S/b_own $PY -I $P/jaw_solve.py $SETS $R/b0 $R/resp $R/sol_$TAG.json | tail -1 >/dev/null
 $PY -I -c "
import json
z = json.load(open('$R/v_rest.json'))['*']; v = json.load(open('$R/sol_$TAG.json'))['values']
json.dump({h: {**z, **x} for h, x in v.items()}, open('$R/v_sol_$TAG.json', 'w'))")
rm -rf $R/bs_$TAG; cd $P && PORT=8782 QUERY="&mh=${MH:-chin,neck,asym}&jawset=$SET" VALUES=$R/v_sol_$TAG.json node mhbuild.mjs $R/bs_$TAG >/dev/null
cd ~/.claude/tools/likeness-fit && JAWSET=$SET JAWDIR=$W POSE=$S/b_own $PY -I $P/jaw_solve.py read $R/bs_$TAG
JAWSET=$SET JAWDIR=$W $PY -I $P/jaw_faults.py $R/bs_$TAG $R/b0 $S/faults_${SET}_$TAG.json | head -1
