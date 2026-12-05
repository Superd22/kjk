#!/bin/zsh
# MakeHuman sliders alone: solves the 57 heads on one base in two passes and writes the built heads as a fit set the test page shows.
# Usage: run.sh <work dir> <sets dir> <base set: mhc|mhs|mhk>   (PORT: the test stack; prep.py, its jobs and starts.py ran before)
# <work dir> holds prep/ and resp/ (prep.py and its jobs) and gets b/<set>/ (the kit's builds of each pass).
set -e
HERE=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python
W=$1; S=$2; B=$3
cd $HERE/..
for s in ${B}0; do [[ -f $W/b/$s/pmhc04.bin ]] || QUERY="&mhonly=$s" node mhbuild.mjs $W/b/$s > /dev/null; done
MATCH_MM=20 $PY -I mhonly/solve.py $W/prep $W/resp $S/${B}0 $W/b/${B}0 $S/${B}1 | tail -1
QUERY="&mhonly=${B}1" node mhbuild.mjs $W/b/${B}1 > /dev/null
MATCH_MM=12 $PY -I mhonly/solve.py $W/prep $W/resp $S/${B}1 $W/b/${B}1 $S/${B}2 | tail -1
QUERY="&mhonly=${B}2" node mhbuild.mjs $W/b/${B}2 > /dev/null
# the fit set: the kit's builds at the last pass's values, with the report the page reads for its list of heads
mkdir -p $S/$B
cp $W/b/${B}2/*.bin $S/$B/
$PY -I -c "import json,sys; l=json.load(open(sys.argv[1]+'/log.json')); json.dump({'heads':[{'head':h,'gap_mm':g} for h,g in sorted(l[-1]['gap'].items())]},open(sys.argv[2]+'/report.json','w'),indent=0)" $S/${B}2 $S/$B
echo "set $B: $(ls $S/$B/*.bin | wc -l | tr -d ' ') heads"
