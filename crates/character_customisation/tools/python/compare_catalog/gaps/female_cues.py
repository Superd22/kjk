"""Whether a female head reads as female in clay, by the two shape cues that tell KOTOR's female heads from its male heads (David's fault d,
2026-11-27: "our females don't really look like females without paint").

What a person sees when it fails: in clay, a female head of ours looks male, where KOTOR's same head looks female.

Four cues were tried on KOTOR's own heads, 23 female and 31 male (n_daraalah, n_terenaadareh and n_jedimalek are left out, as their sex is
not known here). Each was scored by how often a female head lies on the female side of a male head (1.0 is full separation, 0.5 none):
- the brow ridge in front of the nose's root (middle profile): 0.52, no separation, so the brow is not a cue in KOTOR's meshes;
- the chin's place in front of the line between the lips: 0.64;
- the lower jaw's taper (half-width 15 mm over the chin's bottom over the half-width 30 mm under the eyes): 0.84;
- the lower jaw's half-width 15 mm over the chin's bottom, over the face's height from the eyes to the chin's bottom: 0.95;
- the lower lip's fullness in the middle (lowlip_full.py), over the face's height: 0.84.
The score is the mean of the last two, each standardised over KOTOR's 54 heads: a narrow lower jaw and a full lower lip read female. On
KOTOR it separates female from male at 0.93. KOTOR's typical male head scores -0.47 and its typical female head +0.65.

A female head is flagged when its score falls under KOTOR's typical male head (-0.47): it then reads as male, by these cues, where its
KOTOR head does not. The heights come from KOTOR's own landmarks, and the jaw is read from jaw_neck.py's front outline (ears out, the
world's orientation). It needs lowlip_full.py's json of the same set (env LOWLIP).

Usage: python -I female_cues.py <label=build dir> ...   env LOWLIP (lowlip_full.py's json), OUT (json)"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_neck import *

FEMALE = ["comm_a_f", "comm_a_f2", "comm_b_f", "comm_w_f", "old_a_f", "old_b_f", "old_w_f", "pfha02", "pfha05", "pfha06", "pfhb04", "pfhc02",
          "p_bastilah", "p_kreiah", "p_handmaidenbb", "mod_hp_pfha01", "mod_hp_pfhb02", "mod_jaesa", "mod_meetra", "mod_tcs_bastila",
          "mod_improved_bastila", "mod_exile_canon", "n_dodonnah"]
MALE = ["comm_a_m", "comm_b_m", "comm_w_m", "old_a_m", "old_b_m", "old_w_m", "pmba01", "pmha01", "pmha02", "pmha04", "pmha05", "pmha06", "pmhc01",
        "pmhc03", "pmhc04", "p_carthh", "p_baodurh", "p_joleeh", "sith_app", "mod_keanu", "mod_kenobi", "mod_kyle_katarn", "mod_layne",
        "mod_narve_canderous", "n_admoffh", "n_dorakh", "n_hussef", "n_mastkavarh", "n_traskh", "n_zezkaiellh", "n_zherronh"]


def cues(h, outline, lip_mid):
    """The jaw's half-width 15 mm over the chin's bottom and the lower lip's fullness, both over the face's height (eyes to chin's bottom)."""
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    e, line = L["eyes"][1], L["lip line"][1]
    cb = L["chin bottom"][1] if L.get("chin bottom") else line - 45
    W = half(outline)
    return float(W[int(round(cb + 15 - YS[0]))] / (e - cb)), (np.nan if lip_mid is None else lip_mid / (e - cb))


def main():
    names = FEMALE + MALE
    K = kotor_side(heads())["outlines"]
    LK = json.load(open(os.path.join(CAT, "_kotor", "lowlip_full_kotor.json")))["columns"]
    mid = lambda c: None if not c or not c["0.0"] else c["0.0"]["round"]
    kc = {h: cues(h, K[h], mid(LK.get(h))) for h in names}
    J = np.array([kc[h][0] for h in names]); P = np.array([kc[h][1] for h in names])
    mj, sj, mp, sp = np.nanmean(J), np.nanstd(J), np.nanmean(P), np.nanstd(P)
    score = lambda j, p: float((-(j - mj) / sj + (0.0 if np.isnan(p) else (p - mp) / sp)) / 2)
    ks = {h: score(*kc[h]) for h in names}
    male_mid = float(np.median([ks[h] for h in MALE]))
    print(f"KOTOR: female median {np.median([ks[h] for h in FEMALE]):+.2f}, male median {male_mid:+.2f}")
    out = {"kotor": ks, "mark": male_mid}
    LO = json.load(open(os.environ["LOWLIP"]))
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        from multiprocessing import Pool
        with Pool(8) as pool:
            O = dict(zip(FEMALE, pool.starmap(build_one, [(d, h) for h in FEMALE])))
        R, flags = {}, {}
        for h in FEMALE:
            c = LO[lab][h]["columns"]["0.0"] if h in LO[lab] else None
            # no lower lip crest found in our middle profile: the lip is flat there
            j, p = cues(h, O[h], 0.0 if c is None else c["round"])
            s = score(j, p)
            R[h] = {"score": s, "kotor": ks[h], "jaw": j, "lip": p, "kotor jaw": kc[h][0], "kotor lip": kc[h][1]}
            if s < male_mid:
                flags[h] = (f"reads as male: score {s:+.2f} against KOTOR's {ks[h]:+.2f} (KOTOR's typical male head {male_mid:+.2f}); "
                            f"jaw {j:.3f} against {kc[h][0]:.3f}, lower lip {p:.3f} against {kc[h][1]:.3f}")
        out[lab] = R
        print(f"{lab}: female median {np.median([R[h]['score'] for h in R]):+.2f} (KOTOR's {np.median([ks[h] for h in FEMALE]):+.2f})")
        print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({w})" for h, w in flags.items()))
        out[lab + "/flags"] = flags
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()
