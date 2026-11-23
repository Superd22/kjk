//! The tip seen from the front, as a candidate measure: in the level cuts through the tip's height, how far the tip reaches to each
//! side of the midline at each depth behind its front point. Read on KOTOR's own meshes, with the four checks' numbers.
//! Usage: `tip_section <data folder> <out.json>`.
use head_sliders::heads::World;
use head_sliders::measure::{Cut, Surface, NOSE_WINDOW};
use head_sliders::mesh::input::Input;

pub const DEPTHS: [f64; 9] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0];

/// Per depth, how far the skin within that depth of the front reaches to the -x side and to the +x side of the midline (mm).
fn section(s: &Surface, tip_y: f64) -> Option<[Vec<f64>; 2]> {
    let mut out = [vec![0.0; DEPTHS.len()], vec![0.0; DEPTHS.len()]];
    let rows = [-1.0, 0.0, 1.0];
    for dy in rows {
        let cut = Cut { from: -20.0, z: s.front(1, tip_y + dy, 0, -20.0, 161) }.blurred(0.5);
        let mid = cut.index(0.0);
        let front_k = (cut.index(-3.0)..=cut.index(3.0)).filter(|&k| !cut.z[k].is_nan()).max_by(|&a, &b| cut.z[a].total_cmp(&cut.z[b]))?;
        let z0 = cut.z[front_k];
        // the tip's own centre: the middle of the part within 1.5 mm of the front, so a nose set off the frame's midline reads the same
        let reach = |d: f64| {
            let mut l = front_k;
            while l > 0 && !cut.z[l - 1].is_nan() && cut.z[l - 1] >= z0 - d { l -= 1; }
            let mut r = front_k;
            while r + 1 < cut.z.len() && !cut.z[r + 1].is_nan() && cut.z[r + 1] >= z0 - d { r += 1; }
            (l, r)
        };
        let (cl, cr) = reach(1.5);
        let centre = 0.5 * (cut.u(cl) + cut.u(cr));
        let _ = mid;
        for (i, &d) in DEPTHS.iter().enumerate() {
            let (l, r) = reach(d);
            if l == 0 || r + 1 == cut.z.len() { return None; }
            out[0][i] += (centre - cut.u(l)) / rows.len() as f64;
            out[1][i] += (cut.u(r) - centre) / rows.len() as f64;
        }
    }
    Some(out)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let input = Input::open(&std::path::PathBuf::from(&a[1]).join("input"));
    let f = head_sliders::feature::by_key("nose").unwrap();
    let world = World::load(&input, f);
    let mut rows = Vec::new();
    for h in &world.heads {
        let s = Surface::within(&h.kotor_v, &h.kotor_f, &h.frame, &NOSE_WINDOW);
        let tip: [f64; 3] = match serde_json::from_value(h.kotor.marks["tip"].clone()) { Ok(t) => t, Err(_) => { eprintln!("{}: no tip", h.name); continue; } };
        match section(&s, tip[1]) {
            Some([l, r]) => rows.push(serde_json::json!({ "name": h.name, "mod": h.is_mod, "left": l, "right": r })),
            None => eprintln!("{}: the section runs out of the window", h.name),
        }
    }
    std::fs::write(&a[2], serde_json::to_string(&serde_json::json!({ "depths": DEPTHS, "heads": rows })).unwrap()).unwrap();
    eprintln!("{} heads read", rows.len());
}
