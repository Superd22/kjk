"""The first page for David on the top of the face: one card per head, KOTOR's head above ours in viewer 2's light, from the front, three
quarters, the profile and above, with "This is broken" first and a pass question for the eyes, the brows and the forehead.
Usage: `page.py <shots dir> "<heads>" <out.html> <key.json>`. The order of the cards is shuffled, and the key maps each letter to its head."""
import json, random, base64, io, sys, os
from PIL import Image
shots, heads, out, key = sys.argv[1], sys.argv[2].split(), sys.argv[3], sys.argv[4]
rng = random.Random(7)
heads = heads[:]
rng.shuffle(heads)
letters = [chr(65 + i) for i in range(len(heads))]
views = [("front", "Front"), ("three", "Three quarters"), ("profile", "Profile"), ("above", "Above")]
def img(path):
    im = Image.open(path).convert("RGB")
    im = im.resize((300, int(300 * im.height / im.width)))
    b = io.BytesIO(); im.save(b, "JPEG", quality=80)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()
cards = [{"l": l, "k": [img(f"{shots}/{h}_kotor_{v}_light.png") for v, _ in views], "o": [img(f"{shots}/{h}_ours_{v}_light.png") for v, _ in views]}
         for l, h in zip(letters, heads)]
json.dump({l: h for l, h in zip(letters, heads)}, open(key, "w"), indent=0)
tpl = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "page_tpl.html")).read()
open(out, "w").write(tpl.replace("__CARDS__", json.dumps(cards)).replace("__VIEWS__", json.dumps([n for _, n in views])))
print(len(cards), "cards")
