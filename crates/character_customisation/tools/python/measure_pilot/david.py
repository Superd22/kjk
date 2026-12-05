V = {"mod_meetra": 0, "mod_jaesa": 0, "n_terenaadareh": 2, "comm_w_f": 0, "comm_a_f2": 1, "mod_kenobi": 0, "comm_b_m": 0,
     "mod_improved_bastila": 0, "mod_layne": 1, "mod_tcs_bastila": 1, "sith_app": 0, "pmha04": 2, "comm_a_f": 1,
     "mod_narve_canderous": 1, "pmhc01": 0, "n_zherronh": 0, "p_bastilah": 1, "pmba01": 1, "p_kreiah": 0, "old_a_m": 2,
     "pfhb04": 1, "p_joleeh": 1, "mod_exile_canon": 0, "p_baodurh": 0, "pfha02": 1}
KINKS = {"mod_meetra": .05, "mod_jaesa": 0, "n_terenaadareh": 2.04, "comm_w_f": .6, "comm_a_f2": .48, "mod_kenobi": .02, "comm_b_m": 1.84,
         "mod_improved_bastila": .4, "mod_layne": 1.45, "mod_tcs_bastila": 1.89, "sith_app": .03, "pmha04": 3.41, "comm_a_f": 0,
         "mod_narve_canderous": 1.52, "pmhc01": .04, "n_zherronh": .76, "p_bastilah": .12, "pmba01": 2.36, "p_kreiah": .01, "old_a_m": 2.56,
         "pfhb04": 2.72, "p_joleeh": .82, "mod_exile_canon": .06, "p_baodurh": 2.21, "pfha02": .13}
from scipy.stats import spearmanr
import numpy as np
def rho(scores):
    hs = [h for h in V if h in scores and scores[h] is not None and np.isfinite(scores[h])]
    r = spearmanr([scores[h] for h in hs], [V[h] for h in hs])[0]
    # bootstrap range
    rng = np.random.default_rng(0); bs = []
    for _ in range(1000):
        s = rng.choice(hs, len(hs))
        a = [scores[h] for h in s]; b = [V[h] for h in s]
        if np.std(a) > 0 and np.std(b) > 0: bs.append(spearmanr(a, b)[0])
    return r, np.percentile(bs, 5), np.percentile(bs, 95)
