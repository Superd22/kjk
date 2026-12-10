"""Splits the turned triangles of a solved jaw set into those below the ears (the skin behind the back of the jaw, where today's build with
the old start shapes also folds) and those everywhere else, with jaw_faults.py's mesh and readings.

Usage: python -I jaw_faultsplit.py <this folder> <scratch dir> <set>   (reads <scratch>/r_<set>/b_s and b0; env JAWSET, JAWDIR)"""
import sys, numpy as np
P, S, SET = sys.argv[1:4]
sys.argv = ['x', f'{S}/r_{SET}/b_s', f'{S}/r_{SET}/b0']
sys.path.insert(0, P)
exec(open(f'{P}/jaw_faults.py').read().split('rows, bad = [], set()')[0])
c = ref[FT].mean(1)
ear = (np.abs(c[:, 0]) > 58) & (c[:, 1] > -62) & (c[:, 1] < -38) & (c[:, 2] > -95) & (c[:, 2] < -50)
te = to = he = ho = 0
for h in heads():
    n = normals(build(f'{S}/r_{SET}/b_s', h)); t = (n * n_base).sum(1) < 0
    te += (t & ear).sum(); to += (t & ~ear).sum(); he += (t & ear).any(); ho += (t & ~ear).any()
print(f"{SET}: turned below the ears {te} on {he} heads; elsewhere {to} on {ho} heads")
