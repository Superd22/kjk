"""Summary of a wingpower run: wings plain and shape-only gaps per head, medians, better and worse by more than the wobble, every
measure that pays a quarter of a mark or more with pass before and after, and every slice's median."""
import json, sys, statistics as st
d = json.load(open(sys.argv[1])); H = d['heads']; lv = d['levels']; wi = lv.index('wings')
W = 0.19
rows, errs = [], []
for h, r in H.items():
    if 'error' in r: errs.append(h); continue
    rows.append((h, r))
print('run', sys.argv[1].split('/')[-1], 'mode', d['mode'], 'free', d['free'], 'heads', len(rows), 'errors', errs)
pl0 = [r['live_slices'][wi] for _, r in rows]; pl1 = [r['slices'][wi] for _, r in rows]
sh0 = [r['live_shapes'][wi]['gap'] for _, r in rows]; sh1 = [r['shapes'][wi]['gap'] for _, r in rows]
print(f"wings plain median {st.median(pl0):.2f} -> {st.median(pl1):.2f}; better by > {W}: {sum(b < a - W for a, b in zip(pl0, pl1))}, worse: {sum(b > a + W for a, b in zip(pl0, pl1))}")
print(f"wings shape median {st.median(sh0):.2f} -> {st.median(sh1):.2f}; better by > {W}: {sum(b < a - W for a, b in zip(sh0, sh1))}, worse: {sum(b > a + W for a, b in zip(sh0, sh1))}")
for li, k in enumerate(lv):
    a = [r['live_slices'][li] for _, r in rows if r['live_slices'][li] == r['live_slices'][li] and r['slices'][li] == r['slices'][li]]
    b = [r['slices'][li] for _, r in rows if r['live_slices'][li] == r['live_slices'][li] and r['slices'][li] == r['slices'][li]]
    print(f"   slice {k:13} plain median {st.median(a):.2f} -> {st.median(b):.2f}")
pays = []
for h, r in rows:
    for w in r['worse']:
        if w['share_of_mark'] is not None and w['share_of_mark'] >= 0.25:
            before = w['live'] <= w['mark']; after = w['now'] == w['now'] and w['now'] <= w['mark']
            pays.append((h, w['measure'], w['live'], w['now'], w['mark'], w['share_of_mark'], before, after))
print('measures paying a quarter of a mark or more:', len(pays), 'on', len({p[0] for p in pays}), 'heads; crossing pass to fail:', sum(p[6] and not p[7] for p in pays))
for p in sorted(pays, key=lambda p: -p[5]):
    print(f"   {p[0]:22} {p[1]:18} {p[2]:.2f} -> {p[3]:.2f} (mark {p[4]:.2f}, {p[5]:.2f} of a mark) {'passed' if p[6] else 'failed'} before, {'passes' if p[7] else 'fails'} now")
if len(sys.argv) > 2:
    print('per head: plain live -> now | shape live -> now | scale | values')
    for h, r in sorted(rows, key=lambda x: -x[1]['live_slices'][wi]):
        mv = {k.replace('Tip corner place', 'place').replace('Tip corner', 'corner').replace('Wing shoulder', 'shoulder').replace('Upper wing width', 'upper'): round(v[1], 2) for k, v in r['moved'].items()}
        print(f"   {h:22} {r['live_slices'][wi]:.2f} -> {r['slices'][wi]:.2f} | {r['live_shapes'][wi]['gap']:.2f} -> {r['shapes'][wi]['gap']:.2f} | {r['shapes'][wi]['scale']:.2f} | share {r['share']} {mv}")
