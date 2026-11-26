#!/bin/zsh
# The old chain's zone readings on builds of the top of the face (top_zones.py): the V, the crease at the top of the nose and the fold
# under the brow. Usage: top_zones.sh <work dir> own=<today's viewer 2 build> <label=build dir> ...   (the builds made with FULL=1;
# KOTOR is added, and the crease is compared with the build labelled own)
set -e
Wd=$1; shift
P=${0:A:h}; PY=~/.claude/tools/likeness-fit/.venv/bin/python; T4=$P/../top_v4
mkdir -p $Wd/zs $Wd/fold
for l in k0 k1all k2all; do ln -sfn ~/.claude/tools/likeness-fit-data/jaw_v4_scratch/$l $Wd/zs/$l; done
ln -sfn ~/.claude/tools/likeness-fit-data/top_face_v4_inputs/link4/lm.json $Wd/zs/lm.json
VR=(kotor:x:x); NR=(kotor:x:x); LABS=()
for a in $@; do
  lab=${a%%=*}; d=${a#*=}; LABS+=$lab; VR+=$lab:$d:bin; NR+=$lab:$d:bin
  (cd ~/.claude/tools/likeness-fit && $PY -I $P/top_zones.py export $d $Wd/fold/mesh_$lab >/dev/null)
  (cd $T4 && JAW_MESH=$Wd/fold/mesh_$lab/{h}.obj $PY -I fold.py $Wd/zs $Wd/zs/lm.json $Wd/fold/$lab.json $(ls $Wd/fold/mesh_$lab | sed 's/.obj$//') >/dev/null) &
done
(cd $T4 && VF_DOWN=1 $PY -I vfront.py $Wd/zs $Wd/v.json $VR >/dev/null) &
(cd $T4 && $PY -I nasion.py $Wd/zs $Wd/n.json $NR >/dev/null) &
wait
cd ~/.claude/tools/likeness-fit && $PY -I $P/top_zones.py summary $Wd/v.json $Wd/n.json $Wd/fold $LABS
