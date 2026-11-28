//! Reading 121, female heads that read as male in clay (`compare_catalog/gaps/female_cues.py`).
//!
//! Usage: `r121_female_cues <label=build dir> ...`, env `LOWLIP` (the json of reading 120 on the same set), `OUT` (json), and
//! `KOTOR_CACHE_DIR` to read KOTOR's cache from somewhere other than `<catalog>/_kotor`. When the cache of KOTOR's outlines is missing,
//! the outlines are read from KOTOR's bald references and not written back.

#[path = "../lowlip_common/mod.rs"]
mod common;
mod skull;

use common::stats::{fixed, median, nanmean, nanstd, signed};
use common::{Frame, J};
use head_readings::io;
use skull::{Outline, Skull, Y0};
use std::collections::HashMap;
use std::path::PathBuf;

const FEMALE: [&str; 23] = [
    "comm_a_f",
    "comm_a_f2",
    "comm_b_f",
    "comm_w_f",
    "old_a_f",
    "old_b_f",
    "old_w_f",
    "pfha02",
    "pfha05",
    "pfha06",
    "pfhb04",
    "pfhc02",
    "p_bastilah",
    "p_kreiah",
    "p_handmaidenbb",
    "mod_hp_pfha01",
    "mod_hp_pfhb02",
    "mod_jaesa",
    "mod_meetra",
    "mod_tcs_bastila",
    "mod_improved_bastila",
    "mod_exile_canon",
    "n_dodonnah",
];
const MALE: [&str; 31] = [
    "comm_a_m",
    "comm_b_m",
    "comm_w_m",
    "old_a_m",
    "old_b_m",
    "old_w_m",
    "pmba01",
    "pmha01",
    "pmha02",
    "pmha04",
    "pmha05",
    "pmha06",
    "pmhc01",
    "pmhc03",
    "pmhc04",
    "p_carthh",
    "p_baodurh",
    "p_joleeh",
    "sith_app",
    "mod_keanu",
    "mod_kenobi",
    "mod_kyle_katarn",
    "mod_layne",
    "mod_narve_canderous",
    "n_admoffh",
    "n_dorakh",
    "n_hussef",
    "n_mastkavarh",
    "n_traskh",
    "n_zezkaiellh",
    "n_zherronh",
];

fn kotor_dir() -> PathBuf {
    std::env::var("KOTOR_CACHE_DIR")
        .map_or_else(|_| common::catalog().join("_kotor"), PathBuf::from)
}

/// The jaw's half-width 15 mm over the chin's bottom, and the lower lip's fullness, both over the face's height from the eyes to the chin's bottom.
fn cues(head: &str, outline: &Outline, lip_mid: Option<f64>) -> (f64, f64) {
    let landmarks = io::json(&kotor_dir().join(format!("{head}.json")));
    let mm = &landmarks["mm"];
    let eyes = mm["eyes"][1].as_f64().expect("eyes");
    let line = mm["lip line"][1].as_f64().expect("lip line");
    let chin_bottom = mm["chin bottom"]
        .get(1)
        .and_then(|v| v.as_f64())
        .unwrap_or(line - 45.0);
    let half = outline.half();
    let mut at = (chin_bottom + 15.0 - Y0).round_ties_even() as i64;
    if at < 0 {
        at += half.len() as i64;
    }
    let height = eyes - chin_bottom;
    (
        half[at as usize] / height,
        lip_mid.map_or(f64::NAN, |m| m / height),
    )
}

fn join_flags(f: &[(String, String)]) -> String {
    f.iter()
        .map(|(h, w)| format!("{h} ({w})"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn main() {
    let frame = Frame::load();
    let names: Vec<&str> = FEMALE.iter().chain(MALE.iter()).copied().collect();
    let skull = Skull::load();
    let cache = kotor_dir().join("jaw_neck_kotor.json");
    let outlines: HashMap<&str, Outline> = if cache.exists() {
        let all = common::json_tolerant(&cache);
        names
            .iter()
            .map(|&h| (h, Outline::from_json(&all["outlines"][h])))
            .collect()
    } else {
        names
            .iter()
            .copied()
            .zip(common::par_map(&names, |h| skull.kotor_outline(&frame, h)))
            .collect()
    };
    let lowlip = common::json_tolerant(&kotor_dir().join("lowlip_full_kotor.json"));
    let middle = |c: &serde_json::Value| -> Option<f64> {
        let cell = &c["0.0"];
        if cell.is_null() {
            None
        } else {
            cell["round"].as_f64()
        }
    };
    let kc: HashMap<&str, (f64, f64)> = names
        .iter()
        .map(|&h| (h, cues(h, &outlines[h], middle(&lowlip["columns"][h]))))
        .collect();
    let jaws: Vec<f64> = names.iter().map(|h| kc[h].0).collect();
    let lips: Vec<f64> = names.iter().map(|h| kc[h].1).collect();
    let (mj, sj, mp, sp) = (nanmean(&jaws), nanstd(&jaws), nanmean(&lips), nanstd(&lips));
    let score =
        |j: f64, p: f64| (-(j - mj) / sj + if p.is_nan() { 0.0 } else { (p - mp) / sp }) / 2.0;
    let ks: HashMap<&str, f64> = names
        .iter()
        .map(|&h| (h, score(kc[h].0, kc[h].1)))
        .collect();
    let male_mid = median(&MALE.iter().map(|h| ks[h]).collect::<Vec<_>>());
    let female_kotor = median(&FEMALE.iter().map(|h| ks[h]).collect::<Vec<_>>());
    println!(
        "KOTOR: female median {}, male median {}",
        signed(female_kotor, 2),
        signed(male_mid, 2)
    );
    let mut out: Vec<(String, J)> = vec![
        (
            "kotor".into(),
            J::obj(names.iter().map(|&h| (h, J::Num(ks[h]))).collect()),
        ),
        ("mark".into(), J::Num(male_mid)),
    ];
    let lo = common::json_tolerant(&PathBuf::from(std::env::var("LOWLIP").expect("env LOWLIP")));
    for arg in std::env::args().skip(1) {
        let (lab, dir) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(dir);
        let built = common::par_map(&FEMALE, |h| skull.build_outline(&frame, &dir, h));
        let (mut rows, mut flags, mut scores) = (Vec::new(), Vec::new(), Vec::new());
        for (&h, outline) in FEMALE.iter().zip(&built) {
            let ours = lo[lab].get(h).map(|r| &r["columns"]["0.0"]);
            let lip = ours.map_or(0.0, |c| {
                if c.is_null() {
                    0.0
                } else {
                    c["round"].as_f64().expect("round")
                }
            });
            let (j, p) = cues(h, outline, Some(lip));
            let s = score(j, p);
            scores.push(s);
            let (kj, kp) = kc[h];
            rows.push((
                h.to_string(),
                J::obj(vec![
                    ("score", J::Num(s)),
                    ("kotor", J::Num(ks[h])),
                    ("jaw", J::Num(j)),
                    ("lip", J::Num(p)),
                    ("kotor jaw", J::Num(kj)),
                    ("kotor lip", J::Num(kp)),
                ]),
            ));
            if s < male_mid {
                flags.push((
                    h.to_string(),
                    format!(
                        "reads as male: score {} against KOTOR's {} (KOTOR's typical male head {}); jaw {} against {}, lower lip {} against {}",
                        signed(s, 2),
                        signed(ks[h], 2),
                        signed(male_mid, 2),
                        fixed(j, 3),
                        fixed(kj, 3),
                        fixed(p, 3),
                        fixed(kp, 3)
                    ),
                ));
            }
        }
        println!(
            "{lab}: female median {} (KOTOR's {})",
            signed(median(&scores), 2),
            signed(female_kotor, 2)
        );
        println!("  {} heads flagged: {}", flags.len(), join_flags(&flags));
        out.push((lab.to_string(), J::obj(rows)));
        out.push((
            format!("{lab}/flags"),
            J::obj(flags.into_iter().map(|(h, w)| (h, J::Str(w))).collect()),
        ));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        std::fs::write(&path, J::Obj(out).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
