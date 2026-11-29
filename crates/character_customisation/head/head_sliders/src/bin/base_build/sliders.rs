//! MakeHuman's slider files as the solve reads them (`mhonly/scratch.py`), and the test of single sliders at full value.
//!
//! A slider's movement at +1 or -1 is the mix of its file's fields that its key at that value names, on the 4,750 vertices, in metres in
//! the kit's frame. A slider without keys moves its own vertices by its value times its moves.

use crate::mesh::*;
use serde_json::Value;
use std::path::Path;

pub struct Slider {
    pub key: String,
    pub low: f64,
    pub high: f64,
    /// the movement at +1 and at -1
    pub up: Vec<P3>,
    pub dn: Option<Vec<P3>>,
}

/// The sparse movement `vertices`, `moves` of a field or a slider, added `w` times into `out`.
fn add_moves(out: &mut [P3], o: &Value, w: f64) {
    let v = o["vertices"].as_array().expect("vertices");
    let mv = o["moves"].as_array().expect("moves");
    for (i, j) in v.iter().enumerate() {
        let j = j.as_u64().unwrap() as usize;
        for a in 0..3 {
            out[j][a] += w * mv[3 * i + a].as_f64().unwrap();
        }
    }
}

fn movement(d: &Value, s: &Value, value: f64, n: usize) -> Option<Vec<P3>> {
    let mut out = vec![[0.0; 3]; n];
    let keys = s["keys"].as_array().map(|k| k.as_slice()).unwrap_or(&[]);
    if keys.is_empty() {
        add_moves(&mut out, s, value);
        return Some(out);
    }
    let hit = keys.iter().find(|k| k["value"].as_f64() == Some(value))?;
    for (f, w) in hit["fields"].as_array().unwrap().iter().zip(hit["weights"].as_array().unwrap()) {
        add_moves(&mut out, &d["fields"][f.as_u64().unwrap() as usize], w.as_f64().unwrap());
    }
    Some(out)
}

/// The sliders of one file that the solve uses: of the nose's file only the groups "makehuman" and "base" (the sliders base_build adds), and no fixed slider, no slider that is
/// not a shape, and not the chin's "Jaw drop".
pub fn load(d: &Value, prefix: &str) -> Vec<Slider> {
    let n = d["vertex_count"].as_u64().expect("vertex_count") as usize;
    let mut out = Vec::new();
    for s in d["sliders"].as_array().expect("sliders") {
        let name = s["name"].as_str().unwrap();
        if (prefix == "nose" && !matches!(s["group"].as_str(), Some("makehuman" | "base")))
            || s["fixed"].as_bool() == Some(true)
            || s["kind"].as_str() != Some("shape")
            || (prefix == "mh_chin" && name == "Jaw drop")
        {
            continue;
        }
        out.push(Slider {
            key: format!("{prefix}:{name}"),
            low: s["low"].as_f64().unwrap(),
            high: s["high"].as_f64().unwrap(),
            up: movement(d, s, 1.0, n).expect("a slider's movement at +1"),
            dn: movement(d, s, -1.0, n),
        });
    }
    out
}

pub fn read(path: &Path) -> Value {
    serde_json::from_slice(&read_bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every slider at each end of its range, as (name, full mesh), on `base`.
pub fn ends(sl: &[Slider], base: &[P3]) -> Vec<(String, Vec<P3>)> {
    let mut out = Vec::new();
    for s in sl {
        for (value, mv, scale_by) in [(s.high, &s.up, s.high), (s.low, s.dn.as_ref().unwrap_or(&s.up), if s.dn.is_some() { -s.low } else { s.low })] {
            if value == 0.0 {
                continue;
            }
            out.push((format!("{} at {value:+}", s.key), base.iter().zip(mv).map(|(b, m)| add(*b, scale(*m, scale_by))).collect()));
        }
    }
    out
}

/// One reading's values on every slot of a build, read from its `OUT` file.
fn values(bin: &Path, dirs: &[(String, std::path::PathBuf)], heads: &[String], out: &Path) -> Vec<Vec<f64>> {
    let o = std::process::Command::new(bin)
        .args(dirs.iter().map(|(l, d)| format!("{l}={}", d.display())))
        .env("OUT", out)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
    assert!(o.status.success(), "{} failed: {}", bin.display(), String::from_utf8_lossy(&o.stderr));
    let j = read(out);
    dirs.iter().map(|(l, _)| heads.iter().map(|h| j["values"][l][h].as_f64().unwrap_or(f64::NAN)).collect()).collect()
}

/// The test of single sliders: every mesh of `meshes` (name, full mesh in metres) is read by readings 134 and 135. The meshes are
/// written into builds of the 57 heads, one mesh per head's slot, under `dir`. Returns each mesh's (reading 134, reading 135).
pub fn probe(readings: &Path, heads: &[String], meshes: &[(String, Vec<P3>)], dir: &Path) -> Vec<(f64, f64)> {
    let mut dirs = Vec::new();
    for (b, chunk) in meshes.chunks(heads.len()).enumerate() {
        let d = dir.join(format!("b{b}"));
        std::fs::create_dir_all(&d).expect("probe dir");
        for (i, h) in heads.iter().enumerate() {
            let p = &chunk[i.min(chunk.len() - 1)].1;
            let bytes: Vec<u8> = p.iter().flat_map(|q| q.iter().flat_map(|&v| (v as f32).to_le_bytes())).collect();
            std::fs::write(d.join(format!("{h}.bin")), bytes).expect("probe head");
        }
        dirs.push((format!("b{b}"), d));
    }
    let index: serde_json::Map<String, Value> = meshes.iter().enumerate().map(|(i, (n, _))| (n.clone(), serde_json::json!(format!("b{}/{}.bin", i / heads.len(), heads[i % heads.len()])))).collect();
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&index).unwrap()).expect("probe index");
    let r134 = values(&readings.join("r134_corner_fold"), &dirs, heads, &dir.join("r134.json"));
    let r135 = values(&readings.join("r135_corner_pocket"), &dirs, heads, &dir.join("r135.json"));
    (0..meshes.len()).map(|i| (r134[i / heads.len()][i % heads.len()], r135[i / heads.len()][i % heads.len()])).collect()
}

/// The prefix of a slider file's names in the solve's values (`mhonly/scratch.py`).
pub fn prefix(f: &str) -> String {
    match f {
        "mouth/sliders_mhnfi.json" => "mh_mouth".into(),
        "nose/sliders_nb2.json" => "nose".into(),
        _ => f.trim_start_matches("mh/sliders_").trim_end_matches(".json").into(),
    }
}
