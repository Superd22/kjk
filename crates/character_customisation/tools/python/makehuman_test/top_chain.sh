#!/bin/zsh
# The top of the face's local sliders from start to end (made from jaw_chain.sh): makes the brow set <name> from the base solve's
# leftover (top_add.py), solves without limits on the new sliders, sets their ranges from that solve and repairs their ends, solves with
# those ranges, and reads the faults.
# Usage: top_chain.sh <scratch dir> <name>   (env as top_add.py, such as NPER, and the env of top_solve.py; the base solve is <scratch>/r_mh
# from top_run.sh, BASE names another). The fault places of the solved heads go to <scratch>/faults_<name>.json.
set -e
S=$1; NAME=$2
BASE=${BASE:-r_mh}; SETS=${SETS:-brow,mh_brow,mh_eyes}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/toptest/data/web/toptest
(cd ~/.claude/tools/likeness-fit && TOPSET=t23f TOPDIR=$W $PY -I $P/top_add.py $S/$BASE/b_s $W $NAME >/dev/null)
# PIN_BAR=1 (round 4): every solve holds each head's brow bar at the bar measured on its KOTOR skin (top_barpin.py, top_solve.py's PIN),
# read again on the bar's shape after each top_add.py
pin() { [ "$PIN_BAR" = 1 ] && (cd ~/.claude/tools/likeness-fit && TOPSET=$NAME TOPDIR=$W $PY -I $P/top_barpin.py "Brow bar" $S/pin_$NAME.json) && export PIN="brow:Brow bar=$S/pin_$NAME.json" || true; }
pin
FREE=1 TAG=$NAME $P/top_run.sh $S $NAME $SETS >/dev/null
cp $S/r_$NAME/sol.json $S/sol_${NAME}_free.json
(cd ~/.claude/tools/likeness-fit && RANGES=$S/sol_${NAME}_free.json TOPSET=t23f TOPDIR=$W $PY -I $P/top_add.py $S/$BASE/b_s $W $NAME)
pin
TAG=$NAME $P/top_run.sh $S $NAME $SETS
(cd ~/.claude/tools/likeness-fit && TOPSET=$NAME TOPDIR=$W $PY -I $P/top_faults.py $S/r_$NAME/b_s $S/r_$NAME/b0 $S/faults_$NAME.json)
