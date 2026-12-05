#!/bin/zsh
# greedy.sh <kept so far, comma separated> <candidate>
S=/private/tmp/claude-501/-Users-david-perso-kjk/c86350fb-5ede-4721-8979-0b8b4354648e/scratchpad/mh
P=/Users/david/perso/kjk/.claude/worktrees/mh-test/crates/character_customisation/tools/python/makehuman_test
cd ~/.claude/tools/likeness-fit
k="$1${1:+,}nose:$2"
out=$S/greedy/$(echo "$k" | md5).json
KEEP="$k" .venv/bin/python -I $P/solve.py nose nose,mh_nose $S/b0_nose $S/resp $S/b_starts $out >/dev/null 2>&1
.venv/bin/python -I -c "import json,numpy as np;d=json.load(open('$out'));print('%.4f'%np.median([s['gap'] for s in d['stats']]), '$2')"
