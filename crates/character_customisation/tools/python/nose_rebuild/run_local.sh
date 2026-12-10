# run.sh <tag> : design (env as set) -> package -> dump -> readings. Writes sliders_<tag>.json and page_<tag>.json in the stack.
set -e
tag=$1
N=/Users/david/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python
R=/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3; W=/private/tmp/claude-501/-Users-david-perso-kjk/a8cfb3f8-cfbc-4f83-bca8-f38969d59391/scratchpad/n
WEB=~/.claude/tools/likeness-fit/hq/parallel/noserebuild/data/web/nose; PY=~/.claude/tools/likeness-fit/.venv/bin/python
export EYE_NEAR=10 TOP=${TOP:-10} TOP_FADE=${TOP_FADE:-4} RIM_DOWN=1 BRIDGE_WIDE=1 EYE_FADE=${EYE_FADE:-3} CLEAN=1 FULL_ZONE=1 CURATED=curated_r5.json
export GLOBALS=${GLOBALS-z} RADIUS=${RADIUS:-1.6} ALS=${ALS:-3} MU=${MU:-0.05} EXTRA=${EXTRA-Upper side width:2631:0,Upper side depth:2477:2}
cd $N/nose_rebuild
$PY -I design_local.py $R $W/$tag.npz | grep -v "^  [A-Z]" | sed -n 1,6p
KEEP_ROOT="Root place,Root width" $PY -I package_local.py $R $W/$tag.npz $WEB/sliders_r4_root.json $WEB/page_r4_root.json $WEB/sliders_$tag.json $WEB/page_$tag.json > /dev/null
cd $N/nose_slices
STACK=noserebuild MODULE=curve_nopass NOSE_SLIDERS=nose/sliders_$tag.json NOSE_PAGE=nose/page_$tag.json node dump.mjs $W/$tag.bin > /dev/null
cd $W/../w
$PY -I evalbuilds.py $W/ev_$tag.json $tag=$W/$tag.bin 2>&1 | grep -v "Warn\|nanmean\|nanmedian\|warn"
