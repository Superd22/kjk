cd /Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test
~/.claude/tools/likeness-fit/.venv/bin/python -I - <<'PYE'
import json
m=json.load(open('/Users/david/.claude/tools/likeness-fit/hq/parallel/mhtest/data/web/mhtest/sliders_nose_add.json'))['sliders']
jobs=[{"name":"zero","head":"pmhc04","values":{},"label":"zero","zone":"nose"}]
for x in m:
  if x.get('fixed'): continue
  for end,v in (('low',x['low']),('high',x['high'])):
    jobs.append({"name":f"n{len(jobs):03d}","head":"pmhc04","values":{f"nose_add:{x['name']}":v},"label":f"nose_add__{x['name']}__{end}","zone":"nose"})
json.dump(jobs,open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/jobs_nadd_ends.json','w'))
PYE
rm -rf /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/nadd_ends; PORT=8782 QUERY="&starts=base&nadd=1" JOBS=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/jobs_nadd_ends.json node mhbuild.mjs /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/nadd_ends >/dev/null && cd ~/.claude/tools/likeness-fit && .venv/bin/python -I /Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test/ends.py /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/jobs_nadd_ends.json /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/nadd_ends /private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/ends_nadd.json >/dev/null && .venv/bin/python -I -c "
import json
for x in json.load(open('/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh/ends_nadd.json')): print(f\"{x['label'][10:]:24s} {list(x['values'].values())[0]:6.2f} crease {x['crease']:4.0f} at {x['crease_at'][:10]:10s} turned {x['turned']} peak {x['peak']:.1f} outside {x['outside']:.2f} asym {x['asym']:.2f}\")"
