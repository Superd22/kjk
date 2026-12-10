"""MakeHuman sliders alone, step 2: the start shapes of the three bases, as sets the test page builds with ?mhonly=<set>.

- "mhc0", the control: every head starts from today's shared base (base.bin).
- "mhs0", MakeHuman's own sex bases: the shared base plus MakeHuman's move to its male or female end, with the overall size taken out
  (sex_m.bin and sex_f.bin of the sex-base test's sexbase_prep.py).
- "mhk0", the KOTOR-average bases: the male start is the average of the 32 male heads' free fits, and the female start the average of the
  25 female heads'. A free fit is a built head, so the start is the shared base plus (average fit - the kit's build of the shared base at
  rest), and the kit's build of that start at rest gives the average back. The eye area keeps the shared base's start (the move fades out
  from EYE_FREE to EYE_HOLD mm of the eyeballs' centres, as in the free fit), because the eye curve builds it on every head.

Every set's values are empty: each head is built with MakeHuman's sliders at rest and the eye sliders at today's values.

Usage: python -I starts.py <sets dir> <response dir of prep.py's jobs> <free fit set dir> <sex-base prep dir>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from lib import base, base_eyes, heads
from sexbase_prep import sexes

EYE_HOLD, EYE_FREE = 15.0, 21.0

sets, resp, fits, sexprep = sys.argv[1:5]
f32 = lambda p: np.fromfile(p, np.float32).astype(np.float64).reshape(-1, 3)
b = base()
z = f32(os.path.join(resp, "z.bin"))
names = heads()
sx = sexes()
sex = {h: sx[h] for h in names}
eye_d = np.min([np.linalg.norm(b - e, axis=1) for e in base_eyes()], 0) * 1000
t = np.clip((eye_d - EYE_HOLD) / (EYE_FREE - EYE_HOLD), 0, 1)
keep = (t * t * (3 - 2 * t))[:, None]


def write(name, starts, note):
    d = os.path.join(sets, name)
    os.makedirs(d, exist_ok=True)
    for k, p in starts.items():
        p.astype(np.float32).tofile(os.path.join(d, f"start_{k}.bin"))
    json.dump({"note": note, "sex": sex, "values": {}}, open(os.path.join(d, "mhonly.json"), "w"))


write("mhc0", {"m": b, "f": b}, "the shared base")
write("mhs0", {k: b + f32(os.path.join(sexprep, f"sex_{k}.bin")) for k in "mf"}, "MakeHuman's own sex bases, size taken out")
avg = {}
for k in "mf":
    group = [h for h in names if sex[h] == k]
    avg[k] = np.mean([f32(os.path.join(fits, h + ".bin")) for h in group], 0)
    print(f"{k}: {len(group)} heads, the average lies {1000 * np.linalg.norm(avg[k] - z, axis=1).mean():.2f} mm from the shared base's build on average")
write("mhk0", {k: b + keep * (avg[k] - z) for k in "mf"}, f"the average of each sex's free fits ({fits})")
print("wrote mhc0, mhs0 and mhk0 into", sets)
