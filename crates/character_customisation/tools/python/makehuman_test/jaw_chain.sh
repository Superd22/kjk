#!/bin/zsh
# The jaw's local sliders from start to end: makes the set <name> from the base solve's leftover (jaw_add.py), solves without limits on
# the new sliders, sets their ranges from that solve and repairs their ends, solves with those ranges, and reads the faults.
# Usage: jaw_chain.sh <scratch dir> <name>   (env as jaw_add.py, such as NPER and FAULTS, and BEND for jaw_solve.py; the base solve is
# <scratch>/r_v4zi from jaw_run.sh). The fault places of the solved heads go to <scratch>/faults_<name>.json.
set -e
S=$1; NAME=$2
# BASE: the base solve's folder name in the scratch dir (r_v4zi by default); SETS: the solve's sets
BASE=${BASE:-r_v4zi}; SETS=${SETS:-jaw,mh_chin,mh_neck}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/jawtest/data/web/jawtest
(cd ~/.claude/tools/likeness-fit && $PY -I $P/jaw_add.py $S/$BASE/b_s $S/b_own $W $NAME >/dev/null)
FREE=1 $P/jaw_run.sh $S $NAME $SETS >/dev/null
cp $S/r_$NAME/sol.json $S/sol_${NAME}_free.json
(cd ~/.claude/tools/likeness-fit && RANGES=$S/sol_${NAME}_free.json $PY -I $P/jaw_add.py $S/$BASE/b_s $S/b_own $W $NAME)
$P/jaw_run.sh $S $NAME $SETS
(cd ~/.claude/tools/likeness-fit && JAWSET=$NAME JAWDIR=$W $PY -I $P/jaw_faults.py $S/r_$NAME/b_s $S/r_$NAME/b0 $S/faults_$NAME.json)
