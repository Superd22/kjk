set -e
P=/Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test; PY=~/.claude/tools/likeness-fit/.venv/bin/python; W=~/.claude/tools/likeness-fit/hq/parallel/mhtest/data/web/mhtest; t=mh_nose+add
[[ -n "$SKIP_MAKE" ]] || ( cd ~/.claude/tools/likeness-fit && $PY -I $P/nose_add.py /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh $W/sliders_nose_add.json ${NEW:-4} )
cd $P && rm -rf /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose && PORT=8782 QUERY="&starts=base&nadd=1" JOBS=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/jobs_resp.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp >/dev/null && PORT=8782 QUERY="&starts=base&nadd=1" VALUES=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_nose0.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose >/dev/null
cd ~/.claude/tools/likeness-fit && $PY -I $P/solve.py nose mh_nose,nose_add /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_starts /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/sol_nose_$t.json | tail -1
cd $P && $PY -I -c "
import json
z=json.load(open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_nose0.json'))['*']; v=json.load(open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/sol_nose_$t.json'))['values']
json.dump({h:{**z,**x} for h,x in v.items()},open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_sol_nose_$t.json','w'))" && cp /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_sol_nose_$t.json $W/nose_$t.json
rm -rf /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_sn_$t && PORT=8782 QUERY="&starts=base&nadd=1" VALUES=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_sol_nose_$t.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_sn_$t >/dev/null && $PY -I cat57.py /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_sn_$t /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/d_sn_${t}_face.bin face /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_starts >/dev/null
cd ../nose_owed_checks && $PY -I readings.py /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/d_sn_${t}_face.bin /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/r_sn_${t}_face.npz /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/rc >/dev/null 2>&1
cd ~/.claude/tools/likeness-fit && $PY -I - <<'PYEOF'
import sys,json,numpy as np
sys.path.insert(0,'/Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test')
from lib import *
S='/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh'
Z=zones(); T=tris(); skin=u8('skin').astype(bool)
NT=T[skin[T].all(1)&(Z[T]=='nose').any(1)]
z0=f32(f'{S}/resp/j0000.bin')
def nrm(V): n=np.cross(V[NT[:,1]]-V[NT[:,0]],V[NT[:,2]]-V[NT[:,0]]); return n/(np.linalg.norm(n,axis=1,keepdims=True)+1e-15)
n0=nrm(z0)
r=np.load(f'{S}/r_sn_mh_nose+add_face.npz'); tu=[int(((nrm(f32(f'{S}/b_sn_mh_nose+add/{h}.bin'))*n0).sum(1)<0).sum()) for h in heads()]
print(f"kinks>0.38 {int((r['kinks']>0.38).sum())} trough>0.15 {int((r['trough']>0.15).sum())} nearest {int((r['rank']==1).sum())} in3 {int((r['rank']<=3).sum())} turned {sum(tu)} ({sum(t>0 for t in tu)}) place {np.median(r['place']):.2f} gap {np.median(r['gap']):.2f} shade {np.median(r['shade']):.1f}")
PYEOF
