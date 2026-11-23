#!/bin/zsh
# shootall.sh <out dir> <heads comma list>: masks bare (with texture) and with lids, for each head, 6 heads per call.
S=/private/tmp/claude-501/-Users-david-perso-kjk/f67bafb9-e4f0-4837-a6b9-19a12907134f/scratchpad
OUT=$1; HL=(${(s:,:)2})
mkdir -p $OUT
for ((i=1; i<=${#HL}; i+=6)); do
  B=(${HL[$i,$((i+5))]})
  { echo "const HEADS=[\"${(j:",":)B}\"];"; cat <<'J'
eval(await (await fetch("http://127.0.0.1:8776/em.js?" + Date.now())).text());
const out = { files: {}, meta: {} };
for (const h of HEADS) for (const lids of [false, true]) { const m = await window.emShoot(h, { tex: !lids, lids }); Object.assign(out.files, m.files); delete m.files; out.meta[h + "_" + m.tag] = m; }
return out;
J
  } > $S/tools/_b.js
  node $S/tools/cdp.mjs - $S/tools/_b.js $OUT/_tmp > /dev/null 2>$OUT/_err.txt || { cat $OUT/_err.txt | grep -v "^    at" | head; exit 1; }
  mv $OUT/_tmp/*.png $OUT/; python3 -c "import json,sys; a=json.load(open('$OUT/_tmp/result.json'))['meta']; p='$OUT/meta.json'; import os; m=json.load(open(p)) if os.path.exists(p) else {}; m.update(a); json.dump(m,open(p,'w'))"
  echo "done ${B}"
done
