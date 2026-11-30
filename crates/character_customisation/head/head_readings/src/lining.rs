//! Viewer 2 draws the lids' lining behind the eyeball. The lining is the skin that is not outer skin, as reading 138 counts it: each
//! vertex that is hidden or lies on an opening's edge or its copies. Viewer 2 draws each lining vertex `LINING_BIAS` mm further from the
//! camera along its line of sight, so it keeps its place on the screen, and the eyeball covers any lining that lies less than that in front
//! of it. A triangle between a lining vertex and outer skin gets its share of the move, so the outer skin is never moved. With
//! `LINING_LOWER=1`, only the lining whose nearest edge vertex lies on a lower lid or at a corner moves.

use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

/// How far each vertex of a head at positions `p` is drawn back, in mm (0 for outer skin), from env `LINING_BIAS`. None without it.
pub fn bias(p: &[[f64; 3]]) -> Option<Vec<f64>> {
    let mm: f64 = std::env::var("LINING_BIAS").ok()?.parse().ok()?;
    let lower_only = std::env::var("LINING_LOWER").is_ok_and(|v| v == "1");
    let lids = crate::io::json(&data().join("lids/lid_edges.json"));
    let group: Vec<usize> = crate::io::u32s(&data().join("sliders/input/group.bin")).iter().map(|&g| g as usize).collect();
    let hidden = crate::io::u8s(&data().join("sliders/input/hidden.bin"));
    let ids = |v: &serde_json::Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect() };
    // each edge vertex's group, and whether it lies on a lower lid or at a corner
    let mut edge: Vec<(usize, bool)> = Vec::new();
    let mut on_edge = vec![false; hidden.len()];
    for k in ["L", "R"] {
        let e = &lids["eyes"][k];
        for (v, l) in ids(&e["edge"]).into_iter().zip(e["lid"].as_array().unwrap()) {
            let corner = v == e["inner_corner"].as_u64().unwrap() as usize || v == e["outer_corner"].as_u64().unwrap() as usize;
            edge.push((v, corner || l.as_str() == Some("lower")));
            on_edge[group[v]] = true;
        }
        for pair in e["edge_copies"].as_array().unwrap() {
            for v in ids(pair) {
                on_edge[group[v]] = true;
            }
        }
    }
    Some(
        (0..p.len())
            .map(|v| {
                let g = group[v];
                if hidden[g] == 0 && !on_edge[g] {
                    return 0.0;
                }
                if !lower_only {
                    return mm;
                }
                let d2 = |e: usize| (0..3).map(|a| (p[e][a] - p[v][a]).powi(2)).sum::<f64>();
                let near = edge.iter().min_by(|a, b| d2(a.0).total_cmp(&d2(b.0))).unwrap();
                if near.1 { mm } else { 0.0 }
            })
            .collect(),
    )
}
