import json, random, base64, io, sys
from PIL import Image
shots = "shots"
heads = open("heads.txt").read().split()
suspects = ["n_dorakh", "old_b_m", "comm_b_m", "pmha06", "n_jedimalek", "pmhc03", "pmhc04", "p_bastilah"]
edges = ["p_handmaidenbb", "mod_kenobi", "sith_app", "p_kreiah"]
rng = random.Random(7)
rest = [h for h in heads if h not in suspects + edges]
picked = suspects + edges + rng.sample(rest, 12)
rng.shuffle(picked)
letters = [chr(65 + i) for i in range(len(picked))]
views = [("front", "Front"), ("three", "Three quarters"), ("profile", "Profile"), ("below", "Below"), ("threebelow", "Three quarters below")]
def img(path):
    im = Image.open(path).convert("RGB")
    im = im.resize((280, int(280 * im.height / im.width)))
    b = io.BytesIO(); im.save(b, "JPEG", quality=78)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()
cards = []
for l, h in zip(letters, picked):
    cards.append({"l": l, "k": [img(f"{shots}/{h}_kotor_{v}_light.png") for v, _ in views], "o": [img(f"{shots}/{h}_ours_{v}_light.png") for v, _ in views]})
json.dump({l: h for l, h in zip(letters, picked)}, open("page_key.json", "w"), indent=0)
tpl = open("page_tpl.html").read()
open("jaw_page.html", "w").write(tpl.replace("__CARDS__", json.dumps(cards)).replace("__VIEWS__", json.dumps([n for _, n in views])))
print(len(cards), "cards")
