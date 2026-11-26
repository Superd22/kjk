#!/bin/zsh
# The skull's local sliders from start to end: makes the set <name> from the base solve's leftover (skull_add.py), solves without limits
# on the new sliders, makes the set again with its ranges from that solve, and solves with those ranges.
# Usage: skull_chain.sh <scratch dir> <name>   (env as skull_add.py and skull_solve.py; BASE, the base solve's run name, mh by default;
# SETS, the solve's sets, mh_head,mh_cheeks,skull_add by default)
set -e
S=$1; NAME=$2
BASE=${BASE:-mh}; SETS=${SETS:-mh_head,mh_cheeks,skull_add}
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=~/.claude/tools/likeness-fit/hq/parallel/skulltest/data/web/skulltest
(cd ~/.claude/tools/likeness-fit && $PY -I $P/skull_add.py $S/r_$BASE/b_s $W $NAME >/dev/null)
FREE=1 SKULLSET=$NAME $P/skull_run.sh $S ${NAME}_free $SETS >/dev/null
(cd ~/.claude/tools/likeness-fit && RANGES=$S/r_${NAME}_free/sol.json $PY -I $P/skull_add.py $S/r_$BASE/b_s $W $NAME)
SKULLSET=$NAME $P/skull_run.sh $S $NAME $SETS
cp $S/r_$NAME/v_sol.json $W/values_$NAME.json
