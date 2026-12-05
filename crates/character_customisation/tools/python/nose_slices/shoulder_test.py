"""The wing shoulder test of round 6: the solve with and without Wing shoulder (c3_free.json, c2_free.json in the folder it runs from),
on the 10 KOTOR heads with a concave shoulder 70% to 90% of the way out, and on the others."""
import json, statistics as st, sys, os
os.environ['TURN'] = '12'
sys.path.insert(0, '/Users/david/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_slices')
from breaks import breaks as br, half
SH = ['n_admoffh', 'n_daraalah', 'n_hussef', 'n_jedimalek', 'n_mastkavarh', 'n_terenaadareh', 'old_b_f', 'p_baodurh', 'p_joleeh', 'pmha04']
a = json.load(open('c3_free.json'))['heads']; b = json.load(open('c2_free.json'))['heads']
wi = 6
def has_shoulder(o):
    n = 0
    for side in (0, 1):
        n += any(t < 0 and 0.7 <= f < 0.9 for f, t, z in br(half(o, side)))
    return n
print('head                    live | without shoulder | with shoulder (plain, then shape) | shoulder value | sides with a shoulder: KOTOR live without with')
for group, names in [('shoulder heads', SH), ('other heads', [h for h in a if h not in SH])]:
    d0, d1 = [], []
    for h in names:
        ra, rb = a[h], b[h]
        if group == 'shoulder heads':
            o = ra['outlines']
            print(f"{h:22} {ra['live_slices'][wi]:.2f} | {rb['slices'][wi]:.2f} {rb['shapes'][wi]['gap']:.2f} | {ra['slices'][wi]:.2f} {ra['shapes'][wi]['gap']:.2f} | {ra['moved'].get('Wing shoulder', [0, 0])[1]:5.2f} | {has_shoulder(o['kotor'])} {has_shoulder(o['live'])} {has_shoulder(b[h]['outlines']['kept'])} {has_shoulder(o['kept'])}")
        d0.append(rb['shapes'][wi]['gap']); d1.append(ra['shapes'][wi]['gap'])
    print(f"{group}: shape median without {st.median(d0):.3f}, with {st.median(d1):.3f}; heads gaining more than 0.05 mm from the shoulder {sum(x - y > 0.05 for x, y in zip(d0, d1))} of {len(d0)}, more than the wobble 0.19: {sum(x - y > 0.19 for x, y in zip(d0, d1))}")
