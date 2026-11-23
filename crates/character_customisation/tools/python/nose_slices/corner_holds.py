import json, sys, statistics as st, math
def area(o, D=14.0):
    return sum((b[0] - a[0]) * 0.5 * (a[1] + b[1] + 2 * D) for a, b in zip(o, o[1:]))
for f in sys.argv[1:]:
    d = json.load(open(f))['heads']
    print("==", f.split("/")[-1])
    vals = list(next(iter(d.values()))['at'].keys())
    for x in vals:
        m = {k: [] for k in ['tip', 'wing_low', 'row_width', 'row_y', 'old_row', 'flare', 'tip_width', 'size']}
        for h, r in d.items():
            L, A = r['live'], r['at'][x]
            if not L or not A: continue
            if L.get('tip') and A.get('tip'): m['tip'].append(math.dist(L['tip'], A['tip']))
            for k, kk in [('wing_low', 'wing_low'), ('row_width', 'row_width'), ('row_y', 'row_y'), ('old_row', 'width_at_old_row'), ('flare', 'flare'), ('tip_width', 'tip_width')]:
                if L.get(kk) is not None and A.get(kk) is not None: m[k].append(abs(A[kk] - L[kk]))
            if L.get('wings_outline') and A.get('wings_outline'):
                m['size'].append(abs(math.sqrt(area(A['wings_outline']) / area(L['wings_outline'])) - 1))
        q = lambda v, c=None: f"median {st.median(v):.3f} max {max(v):.3f}" + (f", {sum(y > c for y in v)} heads over {c}" if c else '')
        print(f"  at {x}: tip front point {q(m['tip'], 0.05)}; wing lower edge {q(m['wing_low'], 0.1)}")
        print(f"         widest row width {q(m['row_width'], 0.2)}; its height {q(m['row_y'], 0.99)}; width at live's row {q(m['old_row'], 0.2)}")
        print(f"         flare {q(m['flare'], 0.2)}; tip width {q(m['tip_width'], 0.2)}; wings slice size (share) {q(m['size'], 0.02)}")
