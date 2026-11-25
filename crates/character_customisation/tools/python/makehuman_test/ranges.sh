set -e
cd ~/.claude/tools/likeness-fit
.venv/bin/python -I /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/refresh_jobs.py >/dev/null
.venv/bin/python -I - <<'PYE'
import json
f='/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_starts_mh/meta.json'; m=json.load(open(f))
for x in m['meta']:
  if x['feature']=='nose_add' and not x['fixed']: x['low'],x['high']=-40,40
json.dump(m,open(f,'w'))
PYE
cd /Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test && rm -rf /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose && PORT=8782 QUERY="&starts=base&nadd=1" JOBS=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/jobs_resp.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp >/dev/null && PORT=8782 QUERY="&starts=base&nadd=1" VALUES=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/v_nose0.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose >/dev/null
cd ~/.claude/tools/likeness-fit && WIDE="$WIDE" .venv/bin/python -I /Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test/solve.py nose mh_nose,nose_add /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b0_nose /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/resp /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/b_starts /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/sol_free.json >/dev/null
.venv/bin/python -I - <<'PYE'
import json,numpy as np
v=json.load(open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/sol_free.json'))['values']
f='/Users/david/.claude/tools/likeness-fit/hq/parallel/mhtest/data/web/mhtest/sliders_nose_add.json'; d=json.load(open(f))
for s in d['sliders']:
  if s.get('fixed'): continue
  a=np.array([v[h][f"nose_add:{s['name']}"] for h in v]); lo,hi=a.min(),a.max(); pad=0.15*(hi-lo)
  s['low'],s['high']=round(float(lo-pad),3),round(float(hi+pad),3)
json.dump(d,open(f,'w'))
PYE
.venv/bin/python -I /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/refresh_jobs.py >/dev/null
