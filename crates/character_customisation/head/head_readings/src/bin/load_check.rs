//! Viewer 2's load check without a browser. For a set of heads, it checks everything that makes viewer 2 cover itself with its red panel
//! (`fatal` in viewer2.js), from the files the page would fetch:
//! - every file the page fetches for the set and its 57 heads is in the served folder;
//! - every slider value in the set's values.json names a slider that the files in sliders.js's FEATURES hold, and every slider file the
//!   set's bases carry is one that FEATURES lists;
//! - each head built as its sex's base plus each value times its slider's movement lies within 0.01 mm of the head the solve wrote
//!   (`<set>/<head>.bin`), as `check` in sliders.js computes it;
//! - each head's eyeball pushes (`<set>/eyeballs/<head>.bin`) have the size sliders.js's BALL grid needs, or, on a page that fits its
//!   eyeballs to the openings (`EyeballFitter`), each eye's opening gives the fit a hole; and the gaze file the served live paint reads
//!   gives every head its gaze.
//!
//! The set, FEATURES, BALL and the folders are read from the served sliders.js and paint_live.js, so the check follows the page.
//!
//! Usage: `load_check [set] [--root <served folder>] [--heads a,b,c]`. Without a set, it checks the SET that the served sliders.js names.
//! The served folder defaults to viewer 2's (the one port 8765 serves). It prints one line per failure and exits with 1 when the page
//! would fail on any head.

use head_readings::viewer2::{ROOT, Slider, constant, f32s, f64s, features, movement, number_on, served, sparse};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Instant;

// sliders.js's `far > 1e-5`, in metres
const LIMIT: f64 = 1e-5;

struct Report {
    fails: Vec<String>,
    warnings: Vec<String>,
}

impl Report {
    fn fail(&mut self, s: String) {
        self.fails.push(s);
    }
}

fn read(root: &Path, url: &str, r: &mut Report) -> Option<Vec<u8>> {
    match std::fs::read(served(root, url)) {
        Ok(b) => Some(b),
        Err(_) => {
            r.fail(format!("missing: {url} ({})", served(root, url).display()));
            None
        }
    }
}

fn json(root: &Path, url: &str, r: &mut Report) -> Option<Value> {
    let b = read(root, url, r)?;
    match serde_json::from_slice(&b) {
        Ok(v) => Some(v),
        Err(e) => {
            r.fail(format!("not JSON: {url}: {e}"));
            None
        }
    }
}

fn main() {
    let t0 = Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = PathBuf::from(ROOT);
    let (mut set, mut only): (Option<String>, Option<Vec<String>>) = (None, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                root = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            "--heads" => {
                only = Some(args[i + 1].split(',').map(String::from).collect());
                i += 1;
            }
            a if a.starts_with('-') => panic!("usage: load_check [set] [--root <served folder>] [--heads a,b,c]"),
            a => set = Some(a.to_string()),
        }
        i += 1;
    }
    let mut r = Report { fails: Vec::new(), warnings: Vec::new() };
    let sliders_js = String::from_utf8(std::fs::read(served(&root, "sliders.js")).expect("the served folder has no viewer2/sliders.js")).unwrap();
    let paint_js = std::fs::read(served(&root, "paint_live.js")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or(String::new());
    let set = set.unwrap_or_else(|| constant(&sliders_js, "SET").expect("sliders.js names no SET"));
    let sets = constant(&sliders_js, "SETS").unwrap_or("/sets/".into());
    let d = constant(&sliders_js, "D").unwrap_or("/nose/data/".into());
    let cd = constant(&sliders_js, "CD").unwrap_or("/wasm/head_eye_curve/data/".into());
    // a page that fits its eyeballs to the openings has no pushes; each eye's opening must then show a hole for the fit
    let fitted = sliders_js.contains("EyeballFitter");
    let pushes = constant(&sliders_js, "PUSHES").unwrap_or("eyeballs".into());
    let mod_root = constant(&sliders_js, "MOD_ROOT").unwrap_or("/wasm/curve".into());
    let ball_front = number_on(&sliders_js, "const BALL", "front").expect("sliders.js has no BALL front");
    let ball_cols = number_on(&sliders_js, "const BALL", "cols").expect("sliders.js has no BALL cols");
    let feats = features(&sliders_js);
    println!("set {set}, served folder {}", root.display());

    // the page's own files (viewer2.js loadCommon, the live rig and the eye pieces): a missing one shows the red panel
    for u in ["data/common.json", "data/calibration/weights_model.json", "data/calibration/regressor.json", "data/calibration/lips.json", "/wasm/load.js", "/lids/data/lid_edges.json"] {
        read(&root, u, &mut r);
    }
    for (krate, at) in [("head_rig", "/wasm".to_string()), ("head_eyes", mod_root.clone())] {
        for ext in [".js", "_bg.wasm"] {
            read(&root, &format!("{at}/{krate}/{krate}{ext}"), &mut r);
        }
    }
    let common = json(&root, "data/common.json", &mut r);
    let page_heads: Vec<String> =
        common.as_ref().and_then(|c| c["heads"].as_array()).map(|a| a.iter().filter_map(|h| h["name"].as_str().map(String::from)).collect()).unwrap_or(Vec::new());

    // the kit (sliders.js `kit`)
    let Some(values) = json(&root, &format!("{sets}{set}/values.json"), &mut r) else {
        finish(r, t0, 0);
    };
    let bases = values["start"].as_str().unwrap_or("").to_string();
    let base = read(&root, &format!("{sets}{bases}/base.bin"), &mut r).map(|b| f64s(&b));
    let start_m = read(&root, &format!("{sets}{bases}/start_m.bin"), &mut r).map(|b| f32s(&b));
    let start_f = read(&root, &format!("{sets}{bases}/start_f.bin"), &mut r).map(|b| f32s(&b));
    for u in [format!("{d}triangles.bin"), "viewer_map.bin".into(), format!("{cd}group.bin"), format!("{cd}first.bin"), format!("{sets}ears/kit.json")] {
        read(&root, &u, &mut r);
    }
    let (Some(base), Some(start_m), Some(start_f)) = (base, start_m, start_f) else {
        finish(r, t0, 0);
    };
    let vc = start_m.len() / 3;
    if start_f.len() != start_m.len() || base.len() != start_m.len() {
        r.fail(format!("the bases of {bases} do not have the same number of vertices"));
    }
    // a set of bases may hold its own copy of a slider file; the others are the shared ones
    let own = served(&root, &format!("{sets}{bases}/sliders"));
    let mut listed = Vec::new();
    let mut sliders: Vec<Slider> = Vec::new();
    for f in &feats {
        listed.push(own.join(&f.file));
        let url = if own.join(&f.file).exists() { format!("{sets}{bases}/sliders/{}", f.file) } else { format!("{d}{}", f.file) };
        let Some(file) = json(&root, &url, &mut r) else { continue };
        if file["vertex_count"].as_u64() != Some(vc as u64) {
            r.fail(format!("{} is for {} vertices, the bases have {vc}", f.file, file["vertex_count"]));
            continue;
        }
        for s in file["sliders"].as_array().into_iter().flatten() {
            let name = s["name"].as_str().unwrap_or("");
            if f.groups.as_ref().is_some_and(|g| !g.iter().any(|x| Some(x.as_str()) == s["group"].as_str())) {
                continue;
            }
            if s["fixed"].as_bool().unwrap_or(false) || s["kind"].as_str() != Some("shape") || f.hide.iter().any(|h| h == name) {
                continue;
            }
            let Some(up) = movement(&file, s, 1.0, vc) else {
                r.fail(format!("{}: the slider {name} has no movement at +1", f.file));
                continue;
            };
            let mut dn = movement(&file, s, -1.0, vc);
            if let Some(m) = &dn {
                let (mut far, mut size) = (0.0f64, 1e-12f64);
                for k in 0..up.len() {
                    far = far.max((up[k] + m[k]).abs());
                    size = size.max(up[k].abs());
                }
                if far <= 0.02 * size {
                    dn = None;
                }
            }
            sliders.push(Slider { id: format!("{}:{name}", f.key), up: sparse(&up), dn: dn.map(|m| sparse(&m)) });
        }
    }
    // a slider file that the bases carry but FEATURES does not list is one the page never reads
    let mut stack = vec![own.clone()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") && !listed.contains(&p) {
                r.fail(format!("{} is not listed in sliders.js's FEATURES, so the page does not read it", p.strip_prefix(&own).unwrap().display()));
            }
        }
    }
    let at: std::collections::HashMap<&str, usize> = sliders.iter().enumerate().map(|(k, s)| (s.id.as_str(), k)).collect();
    let vals = values["values"].as_object().cloned().unwrap_or(serde_json::Map::new());
    for (h, v) in &vals {
        for key in v.as_object().into_iter().flatten().map(|(k, _)| k) {
            if !at.contains_key(key.as_str()) {
                r.fail(format!("{set}/values.json gives {h} a value of {key}, which no slider file has"));
            }
        }
    }
    if let Some(ears) = json(&root, &format!("{sets}ears/kit.json"), &mut r)
        && ears["ears"].as_array().is_none()
    {
        r.fail(format!("{sets}ears/kit.json lists no ears"));
    }

    // the live paint's gaze file
    let gaze_url = if paint_js.contains("/sets/${HeadSliders.set}/gaze.json") {
        format!("{sets}{set}/gaze.json")
    } else {
        let top = paint_js.split("get(\"top\") || \"").nth(1).and_then(|s| s.split('"').next()).unwrap_or("top23h");
        r.warnings.push(format!(
            "the served paint_live.js reads /nose/data/eyes/gaze_{top}.json, not the set's own gaze ({sets}{set}/gaze.json), so the live paint does not use the set's iris directions"
        ));
        format!("/nose/data/eyes/gaze_{top}.json")
    };
    let gaze = json(&root, &gaze_url, &mut r);

    // every head (viewer2.js loadHead and sliders.js check)
    let heads: Vec<String> = only.unwrap_or_else(|| if page_heads.is_empty() { vals.keys().cloned().collect() } else { page_heads.clone() });
    let push_len = 2 * ball_front * ball_cols;
    let mut worst = (0.0f64, String::new());
    for h in &heads {
        let Some(v) = vals.get(h) else {
            r.fail(format!("{h}: the set {set} has no values for it (\"This head is not in the set\")"));
            continue;
        };
        for u in [format!("data/heads/{h}.json"), format!("{sets}ears/{h}.json")] {
            read(&root, &u, &mut r);
        }
        if !fitted
            && let Some(b) = read(&root, &format!("{sets}{set}/{pushes}/{h}.bin"), &mut r)
            && b.len() / 2 != push_len
        {
            r.fail(format!("{set}/{pushes}/{h}.bin holds {} pushes, not {push_len}", b.len() / 2));
        }
        if gaze.as_ref().is_some_and(|g| g["heads"].get(h).is_none()) {
            r.fail(format!("{h}: {gaze_url} gives it no gaze"));
        }
        let start = match values["sex"][h].as_str() {
            Some("m") => &start_m,
            Some("f") => &start_f,
            _ => {
                r.fail(format!("{set}/values.json gives {h} no sex"));
                continue;
            }
        };
        let Some(want) = read(&root, &format!("{sets}{set}/{h}.bin"), &mut r).map(|b| f32s(&b)) else { continue };
        let mut got: Vec<f64> = start.iter().map(|x| f64::from(*x)).collect();
        let mut solved = vec![0.0; sliders.len()];
        for (key, x) in v.as_object().into_iter().flatten() {
            if let Some(k) = at.get(key.as_str()) {
                solved[*k] = x.as_f64().unwrap_or(0.0);
            }
        }
        for (k, &x) in solved.iter().enumerate() {
            if x == 0.0 {
                continue;
            }
            let s = &sliders[k];
            let (m, a) = match (&s.dn, x < 0.0) {
                (Some(dn), true) => (dn, -x),
                _ => (&s.up, x),
            };
            for &(j, by) in m {
                got[j] += a * by;
            }
        }
        if want.len() != got.len() {
            r.fail(format!("{set}/{h}.bin holds {} vertices, the bases {}", want.len() / 3, got.len() / 3));
            continue;
        }
        if fitted {
            let raw: Vec<[f64; 3]> = want.chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            for (key, e) in head_readings::eyeballs::ellipsoids(&raw).iter().zip(["L", "R"]).map(|(e, k)| (k, e)) {
                if e.cap.iter().all(|&c| c == 1.0) && e.radii[0] == e.radii[2] {
                    r.fail(format!("{h}: the eye {key} shows no opening for the eyeball's fit, so the page draws the plain sphere"));
                }
            }
        }
        let far = got.iter().zip(&want).map(|(g, w)| (g - f64::from(*w)).abs()).fold(0.0, f64::max);
        if far > worst.0 {
            worst = (far, h.clone());
        }
        if far > LIMIT {
            r.fail(format!(
                "{h} built from the sliders lies up to {:.3} mm from the head the solve wrote ({set}/{h}.bin). A slider file changed since the set was solved.",
                far * 1000.0
            ));
        }
    }
    println!("{} heads, {} sliders; the largest gap to the solve's own head is {:.5} mm ({})", heads.len(), sliders.len(), worst.0 * 1000.0, worst.1);
    finish(r, t0, heads.len());
}

fn finish(r: Report, t0: Instant, n: usize) -> ! {
    for w in &r.warnings {
        println!("warning: {w}");
    }
    for f in &r.fails {
        println!("FAIL: {f}");
    }
    let s = t0.elapsed().as_secs_f64();
    if r.fails.is_empty() {
        println!("PASS: all {n} heads would load with no error panel ({s:.1} s)");
        std::process::exit(0);
    }
    println!("FAILED: {} problems ({s:.1} s)", r.fails.len());
    std::process::exit(1);
}
