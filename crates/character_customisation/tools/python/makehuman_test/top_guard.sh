#!/bin/zsh
# The solve guard of version 4, section 11.2, for one brow set: solves it at each roughness strength (top_run.sh with BEND), reads the
# faults of each solve on the viewer's own mesh (top_vfaults.py), and gives each head the weakest strength at which it does not fold
# (top_guard.py). Usage: top_guard.sh <scratch dir> <set> [strengths, default 0,100,300,1000]   (env as top_run.sh)
# Writes <scratch>/v_<set>_guard.json (each head's values) and <scratch>/guard_<set>.json (each head's strength).
set -e
S=$1; SET=$2; BS=${3:-0,100,300,1000}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/toptest/data/web/toptest
for B in ${(s:,:)BS}; do
  BEND=$B TAG=${SET}_$B $P/top_run.sh $S $SET ${SETS:-brow,mh_brow,mh_eyes} > $S/run_${SET}_$B.log 2>&1 &
done
wait
for B in ${(s:,:)BS}; do
  (cd ~/.claude/tools/likeness-fit && TOPSET=$SET TOPDIR=$W $PY -I $P/top_vfaults.py $S/r_${SET}_$B/b_s $S/r_${SET}_$B/b0 $S/vf_${SET}_$B.json | head -1) &
done
wait
(cd ~/.claude/tools/likeness-fit && TOPSET=$SET TOPDIR=$W $PY -I $P/top_guard.py $S $SET $BS $S/v_${SET}_guard.json $S/guard_${SET}.json)
