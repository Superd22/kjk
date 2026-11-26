#!/bin/zsh
# The solve guard of version 4, section 11.2, for one brow set: solves it at each roughness strength (top_run.sh with BEND), reads the
# faults of each solve on the viewer's own mesh (top_vfaults.py), and gives each head the weakest strength at which it does not fold
# (top_guard.py). Usage: top_guard.sh <scratch dir> <set> [strengths, default 0,100,300,1000]   (env as top_run.sh)
# Writes <scratch>/v_<set>_guard.json (each head's values) and <scratch>/guard_<set>.json (each head's strength).
# Round 5: a strength "<B>c<C>" also sets top_solve.py's CREASE to C. ZONES=1 also reads the fold under the brow (top_v4/fold.py) and the
# crease where the nose meets the brow (top_v4/nasion.py, against today's viewer 2 build OWN, with the landmarks and KOTOR's skin in ZS) on
# each strength, and top_guard.py then also requires no fold and a crease within CREASE_MAX degrees of viewer 2's.
set -e
S=$1; SET=$2; BS=${3:-0,100,300,1000}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/toptest/data/web/toptest
for B in ${(s:,:)BS}; do
  BEND=${B%%c*} CREASE=$([[ $B == *c* ]] && echo ${B#*c} || echo 0) TAG=${SET}_$B $P/top_run.sh $S $SET ${SETS:-brow,mh_brow,mh_eyes} > $S/run_${SET}_$B.log 2>&1 &
done
wait
for B in ${(s:,:)BS}; do
  (cd ~/.claude/tools/likeness-fit && TOPSET=$SET TOPDIR=$W $PY -I $P/top_vfaults.py $S/r_${SET}_$B/b_s $S/r_${SET}_$B/b0 $S/vf_${SET}_$B.json | head -1) &
done
wait
if [ "$ZONES" = 1 ]; then
  for B in ${(s:,:)BS}; do
    R=$S/r_${SET}_$B
    (cd ~/.claude/tools/likeness-fit && $PY -I $P/top_zones.py export $R/b_s $R/obj >/dev/null
     cd $P/../top_v4 && JAW_MESH=$R/obj/{h}.obj $PY -I fold.py $ZS $ZS/lm.json $S/fold_${SET}_$B.json $(ls $R/obj | sed 's/.obj$//') >/dev/null
     $PY -I nasion.py $ZS $S/n_${SET}_$B.json kotor:x:x own:$OWN:bin lab:$R/b_s:bin >/dev/null) &
  done
  wait
fi
(cd ~/.claude/tools/likeness-fit && TOPSET=$SET TOPDIR=$W $PY -I $P/top_guard.py $S $SET $BS $S/v_${SET}_guard.json $S/guard_${SET}.json)
