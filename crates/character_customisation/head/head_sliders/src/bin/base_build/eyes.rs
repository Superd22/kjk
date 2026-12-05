//! The eye step: each sex's base gets the eye opening of that sex's average KOTOR head, as a smooth change of the skin round the eyes.
//!
//! The bases are averages of free fits to KOTOR's surfaces. KOTOR paints its eye openings instead of modelling them, so a free fit has
//! nothing to follow at the opening, and the bases keep MakeHuman's own opening. Then every head's solve pushes the same eye sliders the
//! same way, often to the ends of their range, and still misses. MakeHuman's eye sliders cannot bring the outer corner both in and
//! back, as KOTOR's lies: the sliders that move it in move it forward as much.
//!
//! The step takes the eye targets of every head of the sex (`targets`) and averages them:
//! - the eyeball's vertices go to KOTOR's eyeball as link 8 of the top of the face sized it: at KOTOR's eyeball's centre, with the
//!   radius that takes it through KOTOR's painted opening (`place`);
//! - each vertex of the opening's edge goes to KOTOR's cleaned painted outline, at the same share of the way from the inner corner to
//!   the outer corner as on the shared base, moved toward the eyeball's centre until it stands off the eyeball as it does on the
//!   shared base.
//!
//! Each eyeball moves as one piece, by the mean of its vertices' moves to their targets. The other vertices within `reach_mm` of an
//! eyeball's centre move freely and smoothly: the step finds the change that brings the edge to its targets while keeping the change's
//! bending (the umbrella Laplacian of the change, squared) small, weighted `bend` against the targets' squared distances. Vertices
//! farther out do not move. The bending also counts on the first ring of them, so the change fades to nothing at `reach_mm` without
//! a kink, which would show as a crease round the eye.


use crate::mesh::*;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

#[derive(Deserialize)]
pub struct Params {
    pub openings: String,
    pub balls: String,
    pub lids: String,
    pub reach_mm: f64,
    /// The reach below each eyeball's centre, when it differs from `reach_mm`: the skin under the lower lid can fade out over a longer
    /// way than the lids and the brow above.
    #[serde(default)]
    pub reach_below_mm: Option<f64>,
    pub bend: f64,
    /// The weight of the base's own bending on the skin below each lower lid, against the squared distances of the edge to its
    /// targets. It fairs out the groove under the lower lid, which shows as a bag (readings 25 and 139).
    pub fair: f64,
    /// The skin that `fair` counts on: from the first to the second distance (head-frame mm) from the nearest vertex of the lower lid,
    /// lower than that vertex, in front of the eyeball's centre, and no more than 2 mm past the opening's ends.
    pub fair_mm: [f64; 2],
    /// How far the opening's edge stands off the eyeball, as a share of its stand-off on the shared base: 1 keeps MakeHuman's, 0 puts
    /// the edge on the eyeball. Seen from the front, the lid between the edge and the eyeball hides the white of the eye.
    pub stand_off: f64,
    /// How far from the eyeball's centre, seen from the front, an edge target may lie, as a share of the eyeball's radius, or 0 for no
    /// limit. The corrections push the corners sideways, and a corner past the eyeball's outline lets the eyeball poke through the
    /// skin beyond it (reading 138). A target past the limit is brought in to it, at the same distance from the eyeball's centre.
    #[serde(default)]
    pub inside: f64,
    /// The corrections of the edge's targets, as `eye_corrections.json` of an earlier run (absolute path), or empty for none.
    #[serde(default)]
    pub corrections: String,
    /// Reading 136's outline dumps of the heads solved on those targets (absolute path and label: files `<this><head>.json`), or empty.
    /// Each edge target then moves further by how far our visible white falls short of KOTOR's outline at that vertex.
    #[serde(default)]
    pub correct_from: String,
    /// Along each lid, from the first share of the way from the inner corner (`share_from_inner_corner`) to the second, the
    /// corrections lose their part that turns the edge's target further back round the eyeball, toward the temple. Reading 136 reads
    /// the white seen through the skin, so where the skin beside the outer corner hides the white, the rounds of corrections push the
    /// outer corner on round the eyeball past KOTOR's (77 degrees against 70). None for no cap.
    #[serde(default)]
    pub corner_fix: Option<[f64; 2]>,
    /// KOTOR's painted outline lies on KOTOR's eyeball sphere, while KOTOR's real surface there (its eyeball cap's flat faces, and its
    /// skin beside the outer corner and under the lower lid) lies 1 to 5 mm further back seen from the front (`kotor_rim_depth`). With
    /// this, each edge target lying in front of KOTOR's surface moves straight back toward it by `share` of the gap, so the opening
    /// keeps its outline seen from the front. None for none.
    #[serde(default)]
    pub rim: Option<Rim>,
    /// Whether each eyeball goes to KOTOR's own eyeball (`kotor_white`'s "ball" in the outlines) instead of link 8's sphere. KOTOR's own
    /// spheres share link 8's centres within 0.06 mm but are 1.4 mm larger at the median (14.3 mm against 12.8 mm).
    #[serde(default)]
    pub own_ball: bool,
    /// David's calls on KOTOR's eye openings (`link8/eye_exceptions.json`), or empty for none: the eye step's mean targets leave out the
    /// heads that are not learned from and the heads with a broken inner corner, and the solve gets no targets on a broken inner corner.
    #[serde(default)]
    pub exceptions: String,
    /// The eyeball size sliders, one per eye, or none.
    #[serde(default)]
    pub size: Option<Size>,
    /// The skin kept outside the eyeball, or none.
    #[serde(default)]
    pub clear: Option<Clear>,
    /// The skin round the outer corner kept back to the corner's depth, or none.
    #[serde(default)]
    pub corner: Option<Corner>,
    /// The lower lid kept thin at its outer part, or none.
    #[serde(default)]
    pub margin: Option<Margin>,
}

/// MakeHuman's lower lid is 2 to 2.5 mm thick from its rim (the first ring of outer skin) to the opening's edge, which lies on the
/// eyeball. The solve holds the rim at KOTOR's skin, and on the heads whose eyeball the fit shrinks, the edge then stands off the
/// eyeball, so the lid's margin shows as a strip of lining under the outer lower lid at three quarters (reading 143). With this, each
/// outer skin vertex next to a lower edge vertex from `from` of the way from the inner corner gets a target `mm` (head-frame mm)
/// further out than that edge vertex's target, along the line from the eyeball's centre: the margin runs straight in from the rim to
/// the eyeball, and the whole lid moves with its edge.
#[derive(Deserialize)]
pub struct Margin {
    pub from: f64,
    pub mm: f64,
    /// The weight of each target against an edge target's.
    pub w: f64,
}

/// KOTOR's real surface behind its painted outline (`Params::rim`).
#[derive(Deserialize)]
pub struct Rim {
    /// The folder of `kotor_rim_depth`'s files, under the likeness data folder.
    pub dir: String,
    /// How much of the gap each target closes, from 0 to 1.
    pub share: f64,
}

/// MakeHuman's lids are thick at the outer corner. When the step pulls the corner back onto KOTOR's painted outline, round the side of
/// the eyeball, the skin next to it stays out at the face's surface: seen from above, it stands 4 to 7 mm in front of the corner as a
/// wall, and the white of the eye seen from the side ends 10 to 15 degrees short of the corner (reading 142). KOTOR's skin runs from its
/// painted corner toward the temple at about the corner's depth. So each skin vertex near the outer corner, seen from the front, and in
/// front of it on the shared base, gets a target at the corner's depth plus `slope` times its distance from the corner seen from the
/// front, and at least `margin_mm` in front of the eyeball. It keeps its place seen from the front, relative to the corner.
#[derive(Deserialize)]
pub struct Corner {
    /// Seen from the front, the target's weight is `w` within the first distance (head-frame mm) of the outer corner and falls
    /// smoothly to nothing at the second.
    pub reach_mm: [f64; 2],
    /// How much deeper the skin may stand in front of the corner per mm away from it, seen from the front.
    pub slope: f64,
    /// How far in front of the eyeball the skin must stay, in head-frame mm.
    pub margin_mm: f64,
    /// The weight of each target against an edge target's.
    pub w: f64,
    /// Above the corner, seen from the front, the weight is full up to the first height (head-frame mm) and falls smoothly to nothing
    /// at the second, so the upper lid above the corner keeps its shape. None for no fade.
    #[serde(default)]
    pub above_mm: Option<[f64; 2]>,
    /// Below the corner, seen from the front, the weight is full down to the first depth (head-frame mm under the corner) and falls
    /// smoothly to nothing at the second, so the rule pulls back the skin beside the corner and leaves the lower lid where the edge
    /// targets put it. None for no fade.
    #[serde(default)]
    pub below_mm: Option<[f64; 2]>,
}

/// With the opening's corners on KOTOR's painted outline, which reaches round the eyeball past its outline seen from the front, the
/// skin past the outer corner ends up inside the eyeball, and the eyeball shows through it (reading 138). `inside` kept the corners in
/// front instead, and so the outer corner fell short of KOTOR's (reading 142).
#[derive(Deserialize)]
pub struct Clear {
    /// How far outside the eyeball the skin must stay, in head-frame mm. A vertex inside that is moved out to twice this.
    pub margin_mm: f64,
    /// The weight of each such target against the edge's squared distances to its targets.
    pub w: f64,
    /// The most rounds of solving again.
    pub rounds: usize,
}

/// No MakeHuman slider sizes the eyeball: its 8 vertices keep their spread. KOTOR's eyeballs run from 0.78 to 1.64 times ours (link 8),
/// so each eye gets a slider that scales the eyeball and its socket about the eyeball's centre.
#[derive(Deserialize)]
pub struct Size {
    /// The slider's range: how much it shrinks the eyeball at its low end and grows it at its high end, as shares of its size.
    pub low: f64,
    pub high: f64,
    /// The movement is full out to the first share of the eyeball's radius from its centre and falls smoothly to nothing at the second,
    /// so the skin round the eyeball grows with it and the eyeball does not poke through.
    pub fall: [f64; 2],
    /// The solve's hold on the slider.
    pub ridge: f64,
    /// Whether the slider moves the skin round the eyeball as `fall` says. Without it, the slider moves the eyeball's own vertices
    /// only: the eyeball is sized to the skin, and the skin never to the eyeball.
    #[serde(default = "yes")]
    pub skin: bool,
}

fn yes() -> bool {
    true
}

/// A point at a share of an arch's length, seen from the front (x and y only).
fn at_share(a: &[P3], share: f64) -> P3 {
    let mut s = vec![0.0];
    for w in a.windows(2) {
        s.push(s.last().unwrap() + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
    }
    let t = share * s.last().unwrap();
    let i = s.partition_point(|&x| x < t).clamp(1, a.len() - 1);
    let f = if s[i] > s[i - 1] { ((t - s[i - 1]) / (s[i] - s[i - 1])).clamp(0.0, 1.0) } else { 0.0 };
    add(a[i - 1], scale(sub(a[i], a[i - 1]), f))
}

/// Every head's corrections of the edge's targets, as { head: { "L": [[x, y, z], ...], "R": ... } } in head-frame mm, one per edge
/// vertex in the order of `lids/lid_edges.json`: the earlier corrections, plus how far KOTOR's outline lies from our visible white at
/// that vertex's lid and share, seen from the front (link 8's `eye_correct.py` did the same on the eye curve).
pub fn corrections<'a>(data: &Path, heads: impl Iterator<Item = &'a String>, p: &Params) -> Value {
    let lids = json(&data.join(&p.lids));
    let prev = if p.corrections.is_empty() { Value::Null } else { json(Path::new(&p.corrections)) };
    Value::Object(
        heads
            .map(|h| {
                // reading 136 leaves out a head it does not read, and that head keeps its earlier corrections
                let file = format!("{}{h}.json", p.correct_from);
                let dump = (!p.correct_from.is_empty() && Path::new(&file).exists()).then(|| json(Path::new(&file)));
                let eye = |key: &str| -> Value {
                    let ed = &lids["eyes"][key];
                    let lid = ed["lid"].as_array().unwrap();
                    let share = ed["share_from_inner_corner"].as_array().unwrap();
                    Value::from(
                        (0..lid.len())
                            .map(|i| {
                                let mut c = if prev.is_null() { [0.0; 3] } else { arr(&prev[h.as_str()][key][i]) };
                                if let Some(d) = &dump {
                                    let l = lid[i].as_str().unwrap();
                                    let line = |k: &str| -> Vec<P3> { d[key][k].as_array().unwrap().iter().map(arr).collect() };
                                    let (k, v) = (at_share(&line(&format!("kotor_{l}")), share[i].as_f64().unwrap()), at_share(&line(l), share[i].as_f64().unwrap()));
                                    c = add(c, [k[0] - v[0], k[1] - v[1], 0.0]);
                                }
                                serde_json::json!(c)
                            })
                            .collect::<Vec<_>>(),
                    )
                };
                (h.clone(), serde_json::json!({ "L": eye("L"), "R": eye("R") }))
            })
            .collect(),
    )
}

/// The slider file of the eyeball size sliders, "Size (left)" and "Size (right)", made on the mean of the two sex bases (full mesh,
/// metres). At +1 every vertex moves by its offset from the eyeball's centre, times the share given by `Size::fall`.
pub fn size_sliders(lids: &Value, m: &[P3], f: &[P3], p: &Size, fr: &Frame) -> Value {
    let mean: Vec<P3> = m.iter().zip(f).map(|(a, b)| scale(add(*a, *b), 0.5)).collect();
    let sliders: Vec<Value> = [("L", "left"), ("R", "right")]
        .iter()
        .map(|&(key, side)| {
            let ring = usizes(&lids["eyes"][key]["eyeball_centre_vertices"]);
            let c = scale(ring.iter().fold([0.0; 3], |s, &v| add(s, mean[v])), 1.0 / ring.len() as f64);
            let radius = 12.3 / 6.907 * (ring.iter().map(|&v| norm(sub(mean[v], c)).powi(2)).sum::<f64>() / ring.len() as f64).sqrt();
            let mut vertices = Vec::new();
            let mut moves = Vec::new();
            for (v, q) in mean.iter().enumerate() {
                let t = ((norm(sub(*q, c)) / radius - p.fall[0]) / (p.fall[1] - p.fall[0])).clamp(0.0, 1.0);
                let w = if p.skin { 1.0 - t * t * (3.0 - 2.0 * t) } else if ring.contains(&v) { 1.0 } else { 0.0 };
                if w > 0.0 {
                    vertices.push(v);
                    moves.extend(scale(sub(*q, c), w));
                }
            }
            serde_json::json!({
                "name": format!("Size ({side})"), "kind": "shape", "zone": "eyes", "unit": "", "low": -p.low, "high": p.high, "ridge": p.ridge,
                "hint": if p.skin { "Larger at +1, smaller at -1. Scales the eyeball and its socket. Made by base_build." } else { "Larger at +1, smaller at -1. Scales the eyeball only. Made by base_build." },
                "keys": [], "vertices": vertices, "moves": moves,
            })
        })
        .collect();
    let mut sliders = sliders;
    // with the eyeball sized to the skin, each eyeball also gets its place in depth, which eyeball_fit sets: at +1 its vertices move
    // 1 mm forward
    if !p.skin {
        let fwd = sub(fr.world([0.0, 0.0, 1.0]), fr.world([0.0; 3]));
        for (key, side) in [("L", "left"), ("R", "right")] {
            let ring = usizes(&lids["eyes"][key]["eyeball_centre_vertices"]);
            let moves: Vec<f64> = ring.iter().flat_map(|_| fwd).collect();
            sliders.push(serde_json::json!({
                "name": format!("Depth ({side})"), "kind": "shape", "zone": "eyes", "unit": "mm", "low": -15.0, "high": 5.0, "ridge": p.ridge,
                "hint": "Forward at +, back at -, in mm. Moves the eyeball only. Made by base_build.",
                "keys": [], "vertices": ring, "moves": moves,
            }));
        }
    }
    serde_json::json!({ "vertex_count": m.len(), "fields": {}, "sliders": sliders })
}

pub fn exceptions(data: &Path, p: &Params) -> Value {
    if p.exceptions.is_empty() { serde_json::json!({ "not_learned": {}, "inner_corner_broken": {} }) } else { json(&data.join(&p.exceptions)) }
}

pub fn json(path: &Path) -> Value {
    serde_json::from_slice(&read_bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

/// One eye's place: our eyeball's centre on the shared base, the side's name in the opening's file, and our eyeball's target centre
/// and its size against the shared base's, in metres in the kit's frame.
///
/// The target is KOTOR's eyeball as link 8 of the top of the face sized it (`balls`, `top_face_v4_inputs/link8/kballs_rim`): at
/// KOTOR's eyeball's centre, with the radius that takes the sphere through KOTOR's painted opening (the mean distance from the centre to
/// the painted outline), as a scale of our 12.3 mm eyeball. Its radius is 0.78 to 1.64 times ours, 1.04 at the median. On a head whose
/// fitted sphere does not follow the painted eye, link 8 took the centre from the other eye (Female C2's left eye).
///
/// With `own` and outlines that carry KOTOR's own eyeball (`kotor_white`'s "ball": the sphere fitted to its eyeball's triangles), the
/// target is that sphere instead.
fn place(base: &[P3], ed: &Value, ball: &Value, opening: &Value, own: bool) -> (P3, &'static str, P3, f64) {
    let ring = usizes(&ed["eyeball_centre_vertices"]);
    let c = scale(ring.iter().fold([0.0; 3], |s, &v| add(s, base[v])), 1.0 / ring.len() as f64);
    let spread = (ring.iter().map(|&v| norm(sub(base[v], c)).powi(2)).sum::<f64>() / ring.len() as f64).sqrt();
    let side = if c[0] > 0.0 { "left" } else { "right" };
    if let (true, Some(b)) = (own, opening[side].get("ball")) {
        // the ring's spread is 6.907 mm on an eyeball of 12.3 mm
        return (c, side, arr(&b["centre"]), b["radius"].as_f64().unwrap() / (12.3 / 6.907 * spread));
    }
    let kb = ball.as_array().unwrap().iter().find(|e| (e["centre"][0].as_f64().unwrap() > 0.0) == (c[0] > 0.0)).unwrap();
    // the ring's spread is 6.907 mm on an eyeball of 12.3 mm
    let size = kb["scale"].as_f64().unwrap() * 6.907e-3 / spread;
    (c, side, arr(&kb["centre"]), size)
}

/// One head's eye targets: (vertex of the full mesh, target point in metres in the kit's frame).
///
/// The eyeball's 8 vertices go to KOTOR's eyeball (`place`), scaled about its centre. Each vertex of the opening's edge goes to KOTOR's
/// painted outline, at the same share of the way from the inner corner to the outer corner as on the shared base, moved along the line
/// to the eyeball's centre until it stands off the eyeball by `stand_off` times its stand-off on the shared base, against the
/// eyeball's radius. So the outline keeps its direction from the eyeball's centre, the corners keep KOTOR's depth (link 8), and the lid
/// cannot sink into the eyeball. With `inside`, a target is then kept within that share of the eyeball's radius of its centre, seen
/// from the front.
pub fn targets(base: &[P3], fr: &Frame, lids: &Value, ball: &Value, opening: &Value, rim: &Value, p: &Params, fix: &Value, skip_inner: bool) -> Vec<(usize, P3)> {
    let mut out = Vec::new();
    for key in ["L", "R"] {
        let ed = &lids["eyes"][key];
        let ring = usizes(&ed["eyeball_centre_vertices"]);
        let (c, side, centre, size) = place(base, ed, ball, opening, p.own_ball);
        let radius = 12.3 / 6.907 * (ring.iter().map(|&v| norm(sub(base[v], c)).powi(2)).sum::<f64>() / ring.len() as f64).sqrt();
        let arch = |l: &str| -> Vec<P3> { opening[side][l].as_array().unwrap().iter().map(arr).collect() };
        for &v in &ring {
            out.push((v, add(centre, scale(sub(base[v], c), size))));
        }
        let shares = ed["share_from_inner_corner"].as_array().unwrap();
        // a head with a broken inner corner (eye_exceptions.json) gets no targets on the inner quarter of its edge
        let skip = if skip_inner { 0.25 } else { 0.0 };
        for (n, ((v, lid), share)) in usizes(&ed["edge"]).into_iter().zip(ed["lid"].as_array().unwrap()).zip(shares).enumerate() {
            if share.as_f64().unwrap() < skip {
                continue;
            }
            let a = arch(lid.as_str().unwrap());
            let mut s = vec![0.0];
            for w in a.windows(2) {
                s.push(s.last().unwrap() + norm(sub(w[1], w[0])));
            }
            let total = *s.last().unwrap();
            let t = share.as_f64().unwrap() * total;
            let i = s.partition_point(|&x| x < t).clamp(1, a.len() - 1);
            let f = if s[i] > s[i - 1] { ((t - s[i - 1]) / (s[i] - s[i - 1])).clamp(0.0, 1.0) } else { 0.0 };
            // the correction, from head-frame mm to the kit's frame
            let on = add(a[i - 1], scale(sub(a[i], a[i - 1]), f));
            let mut fl = arr(&fix[key][n]);
            if let Some(cf) = p.corner_fix {
                let u = ((share.as_f64().unwrap() - cf[0]) / (cf[1] - cf[0])).clamp(0.0, 1.0);
                let r = sub(fr.local(on), fr.local(centre));
                let out_x = (fr.local(base[ed["outer_corner"].as_u64().unwrap() as usize])[0] - fr.local(c)[0]).signum();
                let back = (out_x * r[0]).atan2(r[2]);
                let t = [out_x * back.cos(), 0.0, -back.sin()];
                let k = fl[0] * t[0] + fl[2] * t[2];
                if k > 0.0 {
                    fl = sub(fl, scale(t, k * u * u * (3.0 - 2.0 * u)));
                }
            }
            let fx = sub(fr.world(fl), fr.world([0.0; 3]));
            let d = sub(add(on, fx), centre);
            let reach = radius + p.stand_off * (norm(sub(base[v], c)) - radius);
            let mut q = add(centre, scale(d, size * reach / norm(d)));
            if p.inside > 0.0 {
                let (lc, lq) = (fr.local(centre), fr.local(q));
                let rb = p.inside * norm(sub(fr.local(add(centre, [size * radius, 0.0, 0.0])), lc));
                let (x, y) = (lq[0] - lc[0], lq[1] - lc[1]);
                let side = x.hypot(y);
                if side > rb {
                    let r = norm(sub(lq, lc));
                    q = fr.world([lc[0] + x * rb / side, lc[1] + y * rb / side, lc[2] + (r * r - rb * rb).sqrt()]);
                }
            }
            if let Some(rp) = &p.rim {
                let dl = rim[side][lid.as_str().unwrap()].as_array().unwrap();
                let depth = dl[i - 1].as_f64().unwrap() + f * (dl[i].as_f64().unwrap() - dl[i - 1].as_f64().unwrap());
                let (mut ql, kz) = (fr.local(q), fr.local(add(on, fx))[2] - depth);
                if ql[2] > kz {
                    ql[2] -= rp.share * (ql[2] - kz);
                    q = fr.world(ql);
                }
            }
            out.push((v, q));
        }
    }
    out
}

fn rim_of(data: &Path, p: &Params, h: &str) -> Value {
    p.rim.as_ref().map_or(Value::Null, |r| json(&data.join(&r.dir).join(format!("{h}.json"))))
}

/// One head's targets of the skin round each outer corner (`Corner`): (vertex of the full mesh, target point in metres in the kit's
/// frame, weight). `edge` holds the head's targets from `targets`. The vertices are chosen on the shared base, so every head has the same.
pub fn corner_targets(m: &Mesh, fr: &Frame, lids: &Value, ball: &Value, opening: &Value, p: &Params, edge: &[(usize, P3)]) -> Vec<(usize, P3, f64)> {
    let Some(cp) = &p.corner else { return Vec::new() };
    let mut out = Vec::new();
    for key in ["L", "R"] {
        let ed = &lids["eyes"][key];
        let ring = usizes(&ed["eyeball_centre_vertices"]);
        let (c, _, centre, size) = place(&m.base, ed, ball, opening, p.own_ball);
        let radius = 12.3 / 6.907 * (ring.iter().map(|&v| norm(sub(m.base[v], c)).powi(2)).sum::<f64>() / ring.len() as f64).sqrt();
        let oc = ed["outer_corner"].as_u64().unwrap() as usize;
        let (_, qo) = *edge.iter().find(|(v, _)| *v == oc).expect("the outer corner's target");
        let (bo, lo) = (fr.local(m.base[oc]), fr.local(qo));
        let lc = fr.local(centre);
        let rb = norm(sub(fr.local(add(centre, [size * radius, 0.0, 0.0])), lc)) + cp.margin_mm;
        let skip: Vec<usize> = usizes(&ed["edge"]).into_iter().chain(ring.iter().copied()).map(|v| m.group[v]).collect();
        for (g, &v) in m.first.iter().enumerate() {
            if m.hidden[g] || !m.skin[v] || skip.contains(&g) {
                continue;
            }
            let b = fr.local(m.base[v]);
            let d = (b[0] - bo[0]).hypot(b[1] - bo[1]);
            if d >= cp.reach_mm[1] || b[2] <= bo[2] || norm(sub(b, bo)) > 12.0 {
                continue;
            }
            let (x, y) = (lo[0] + b[0] - bo[0], lo[1] + b[1] - bo[1]);
            let flat = lo[2] + cp.slope * d;
            let off = (x - lc[0]).hypot(y - lc[1]);
            let z = if off < rb { flat.max(lc[2] + (rb * rb - off * off).sqrt()) } else { flat };
            let t = ((d - cp.reach_mm[0]) / (cp.reach_mm[1] - cp.reach_mm[0])).clamp(0.0, 1.0);
            let up = cp.above_mm.map_or(1.0, |a| {
                let u = ((b[1] - bo[1] - a[0]) / (a[1] - a[0])).clamp(0.0, 1.0);
                1.0 - u * u * (3.0 - 2.0 * u)
            });
            let up = up * cp.below_mm.map_or(1.0, |a| {
                let u = ((bo[1] - b[1] - a[0]) / (a[1] - a[0])).clamp(0.0, 1.0);
                1.0 - u * u * (3.0 - 2.0 * u)
            });
            if up > 0.0 {
                out.push((v, fr.world([x, y, z]), cp.w * up * (1.0 - t * t * (3.0 - 2.0 * t))));
            }
        }
    }
    out
}

/// One head's targets of the lower lid's rim (`Margin`): (vertex of the full mesh, target point in metres in the kit's frame, weight).
/// `edge` holds the head's targets from `targets`.
pub fn margin_targets(m: &Mesh, fr: &Frame, lids: &Value, ball: &Value, opening: &Value, p: &Params, edge: &[(usize, P3)]) -> Vec<(usize, P3, f64)> {
    let Some(mp) = &p.margin else { return Vec::new() };
    let mut out = Vec::new();
    for key in ["L", "R"] {
        let ed = &lids["eyes"][key];
        let ring = usizes(&ed["eyeball_centre_vertices"]);
        let (_, _, centre, _) = place(&m.base, ed, ball, opening, p.own_ball);
        let lc = fr.local(centre);
        let edges = usizes(&ed["edge"]);
        let skip: Vec<usize> = edges.iter().chain(ring.iter()).map(|&v| m.group[v]).chain(ed["edge_copies"].as_array().unwrap().iter().flat_map(|pr| usizes(pr)).map(|v| m.group[v])).collect();
        let mut seen: Vec<usize> = Vec::new();
        for ((&v, lid), share) in edges.iter().zip(ed["lid"].as_array().unwrap()).zip(ed["share_from_inner_corner"].as_array().unwrap()) {
            if lid.as_str() != Some("lower") || share.as_f64().unwrap() < mp.from {
                continue;
            }
            let Some(&(_, q)) = edge.iter().find(|(u, _)| *u == v) else { continue };
            let ql = fr.local(q);
            let d = sub(ql, lc);
            let t = add(ql, scale(d, mp.mm / norm(d)));
            for &g in &m.nb[m.group[v]] {
                if m.hidden[g] || !m.skin[m.first[g]] || skip.contains(&g) || seen.contains(&g) {
                    continue;
                }
                seen.push(g);
                out.push((m.first[g], fr.world(t), mp.w));
            }
        }
    }
    out
}

/// Every head's eye targets, as { head: [[vertex, x, y, z], ...] } in metres in the kit's frame, for the solve. The targets of the
/// skin round the outer corners carry their weight as a fifth number.
pub fn all_targets<'a>(m: &Mesh, fr: &Frame, data: &Path, heads: impl Iterator<Item = &'a String>, p: &Params, fix: &Value, exceptions: &Value) -> Value {
    let lids = json(&data.join(&p.lids));
    Value::Object(
        heads
            .map(|h| {
                let ball = json(&data.join(&p.balls).join(format!("{h}.json")));
                let opening = json(&data.join(&p.openings).join(format!("{h}.json")));
                let rim = rim_of(data, p, h);
                let t = targets(&m.base, fr, &lids, &ball, &opening, &rim, p, &fix[h.as_str()], exceptions["inner_corner_broken"].get(h.as_str()).is_some());
                let mut ct = corner_targets(m, fr, &lids, &ball, &opening, p, &t);
                ct.extend(margin_targets(m, fr, &lids, &ball, &opening, p, &t));
                let mut all: Vec<Value> = t.into_iter().map(|(v, q)| serde_json::json!([v, q[0], q[1], q[2]])).collect();
                all.extend(ct.into_iter().map(|(v, q, w)| serde_json::json!([v, q[0], q[1], q[2], w])));
                (h.clone(), Value::from(all))
            })
            .collect(),
    )
}

/// The step on one sex's base (full mesh, metres). Returns the moved base and the root mean square distance to the mean targets before
/// and after, in head-frame mm.
pub fn step(m: &Mesh, fr: &Frame, data: &Path, heads: &[&String], start: &[P3], p: &Params, fix: &Value) -> (Vec<P3>, f64, f64) {
    let lids = json(&data.join(&p.lids));
    // the mean target of each targeted vertex over the sex's heads, in head-frame mm
    let mut sum: Vec<(usize, P3)> = Vec::new();
    let mut csum: Vec<(usize, P3, f64)> = Vec::new();
    for h in heads {
        let ball = json(&data.join(&p.balls).join(format!("{h}.json")));
        let opening = json(&data.join(&p.openings).join(format!("{h}.json")));
        let t = targets(&m.base, fr, &lids, &ball, &opening, &rim_of(data, p, h), p, &fix[h.as_str()], false);
        let mut ct = corner_targets(m, fr, &lids, &ball, &opening, p, &t);
        ct.extend(margin_targets(m, fr, &lids, &ball, &opening, p, &t));
        if sum.is_empty() {
            sum = t.iter().map(|&(v, _)| (v, [0.0; 3])).collect();
            csum = ct.iter().map(|&(v, _, w)| (v, [0.0; 3], w)).collect();
        }
        for (s, (v, q)) in sum.iter_mut().zip(t) {
            assert_eq!(s.0, v);
            s.1 = add(s.1, scale(fr.local(q), 1.0 / heads.len() as f64));
        }
        for (s, (v, q, _)) in csum.iter_mut().zip(ct) {
            assert_eq!(s.0, v);
            s.1 = add(s.1, scale(fr.local(q), 1.0 / heads.len() as f64));
        }
    }
    let n0 = m.first.len();
    let local: Vec<P3> = m.merged(start).iter().map(|q| fr.local(*q)).collect();
    // the known moves: each eyeball as one piece, and nothing beyond reach_mm
    let mut known: Vec<Option<P3>> = vec![None; n0];
    let mut want: Vec<Option<P3>> = vec![None; n0];
    let mut want_w = vec![1.0; n0];
    let mut centres = Vec::new();
    for key in ["L", "R"] {
        let ring: Vec<usize> = usizes(&lids["eyes"][key]["eyeball_centre_vertices"]).into_iter().map(|v| m.group[v]).collect();
        let mv = ring.iter().map(|&g| {
            let (_, t) = sum.iter().find(|(v, _)| m.group[*v] == g).expect("an eyeball target");
            sub(*t, local[g])
        });
        let mv = scale(mv.fold([0.0; 3], add), 1.0 / ring.len() as f64);
        centres.push(scale(ring.iter().fold([0.0; 3], |s, &g| add(s, local[g])), 1.0 / ring.len() as f64));
        for &g in &ring {
            known[g] = Some(mv);
        }
        for v in usizes(&lids["eyes"][key]["edge"]) {
            let (_, t) = sum.iter().find(|(u, _)| *u == v).expect("an edge target");
            want[m.group[v]] = Some(sub(*t, local[m.group[v]]));
        }
    }
    for &(v, t, w) in &csum {
        let g = m.group[v];
        if known[g].is_none() && want[g].is_none() {
            want[g] = Some(sub(t, local[g]));
            want_w[g] = w;
        }
    }
    // the skin below the lower lids, on the shared base
    let mut below = vec![false; n0];
    for (key, c) in ["L", "R"].iter().zip(&centres) {
        let ed = &lids["eyes"][*key];
        let low: Vec<P3> = usizes(&ed["edge"]).into_iter().zip(ed["lid"].as_array().unwrap()).filter(|(_, l)| l.as_str() == Some("lower")).map(|(v, _)| fr.local(m.base[v])).collect();
        let (x0, x1) = low.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[0]), b.max(q[0])));
        for (i, bl) in below.iter_mut().enumerate() {
            let q = fr.local(m.base[m.first[i]]);
            let (d, k) = low.iter().enumerate().map(|(k, l)| (norm(sub(q, *l)), k)).fold((f64::MAX, 0), |a, b| if b.0 < a.0 { b } else { a });
            if d > p.fair_mm[0] && d < p.fair_mm[1] && q[1] < low[k][1] && q[2] > c[2] && q[0] > x0 - 2.0 && q[0] < x1 + 2.0 {
                *bl = true;
            }
        }
    }
    for (i, k) in known.iter_mut().enumerate() {
        let reach = |c: &P3| if local[i][1] < c[1] { p.reach_below_mm.unwrap_or(p.reach_mm) } else { p.reach_mm };
        if k.is_none() && centres.iter().all(|c| norm(sub(local[i], *c)) >= reach(c)) {
            *k = Some([0.0; 3]);
        }
    }
    let free: Vec<usize> = (0..n0).filter(|&i| known[i].is_none()).collect();
    let mut col = vec![usize::MAX; n0];
    for (k, &i) in free.iter().enumerate() {
        col[i] = k;
    }
    // bend * |L d|^2 and |d - want|^2 on the edge: one linear system
    let n = free.len();
    let mut a = nalgebra::DMatrix::<f64>::zeros(3 * n, 3 * n);
    let mut b = nalgebra::DVector::<f64>::zeros(3 * n);
    // the bending counts on the free vertices and on the still vertices next to them, so the change leaves reach_mm without a kink
    let rows: Vec<usize> = (0..n0).filter(|&i| known[i].is_none() || (known[i] == Some([0.0; 3]) && m.nb[i].iter().any(|&j| known[j].is_none()))).collect();
    // below the lower lids, the base's own bending counts too: the row of L at i plus L of the base at i, weighted fair
    let fair_rows: Vec<usize> = (0..n0).filter(|&i| below[i] && known[i].is_none()).collect();
    for (&i, wt, own) in rows.iter().map(|i| (i, p.bend, false)).chain(fair_rows.iter().map(|i| (i, p.fair, true))) {
        let w = 1.0 / m.nb[i].len() as f64;
        // the row of L at i: d_i - w * sum of the neighbours' d, split into free columns and a known constant
        let mut row: Vec<(usize, f64)> = Vec::new();
        let mut cst = [0.0; 3];
        match known[i] {
            Some(d) => cst = d,
            None => row.push((col[i], 1.0)),
        }
        for &j in &m.nb[i] {
            match known[j] {
                Some(d) => cst = sub(cst, scale(d, w)),
                None => row.push((col[j], -w)),
            }
        }
        if own {
            cst = add(cst, sub(local[i], scale(m.nb[i].iter().fold([0.0; 3], |s, &j| add(s, local[j])), w)));
        }
        for &(r, x) in &row {
            for ax in 0..3 {
                for &(c, y) in &row {
                    a[(3 * r + ax, 3 * c + ax)] += wt * x * y;
                }
                b[3 * r + ax] -= wt * x * cst[ax];
            }
        }
    }
    for (i, wv) in want.iter().enumerate() {
        if let (Some(t), c) = (wv, col[i]) {
            if c != usize::MAX {
                for ax in 0..3 {
                    a[(3 * c + ax, 3 * c + ax)] += want_w[i];
                    b[3 * c + ax] += want_w[i] * t[ax];
                }
            }
        }
    }
    // the skin round the eyeball must stay outside it: past a corner that reaches round the eyeball, the plain change leaves the skin
    // inside the eyeball, which then shows through it (reading 138). Each round, every free skin vertex inside the eyeball, plus the
    // margin, gets a target out along the line from the eyeball's centre, and the system is solved again.
    let rings: Vec<Vec<usize>> = ["L", "R"].iter().map(|k| usizes(&lids["eyes"][*k]["eyeball_centre_vertices"]).into_iter().map(|v| m.group[v]).collect()).collect();
    let mut clear: Vec<(usize, P3)> = Vec::new();
    let mut moved = local.clone();
    let rounds = p.clear.as_ref().map_or(0, |c| c.rounds);
    for round in 0..=rounds {
        let (mut a2, mut b2) = (a.clone(), b.clone());
        if let Some(cl) = &p.clear {
            for &(i, t) in &clear {
                let c = col[i];
                for ax in 0..3 {
                    a2[(3 * c + ax, 3 * c + ax)] += cl.w;
                    b2[3 * c + ax] += cl.w * (t[ax] - local[i][ax]);
                }
            }
        }
        let d = solve_by_axis(&a2, &b2);
        let d = nalgebra::DMatrix::from_fn(n, 3, |i, ax| d[3 * i + ax]);
        for (i, q) in moved.iter_mut().enumerate() {
            let dv = match known[i] {
                Some(k) => k,
                None => [d[(col[i], 0)], d[(col[i], 1)], d[(col[i], 2)]],
            };
            *q = add(local[i], dv);
        }
        let Some(cl) = &p.clear else { break };
        if round == rounds {
            break;
        }
        let mut added = 0;
        for ring in &rings {
            let c = scale(ring.iter().fold([0.0; 3], |s, &g| add(s, moved[g])), 1.0 / ring.len() as f64);
            let radius = 12.3 / 6.907 * (ring.iter().map(|&g| norm(sub(moved[g], c)).powi(2)).sum::<f64>() / ring.len() as f64).sqrt();
            for i in 0..n0 {
                if col[i] == usize::MAX || want[i].is_some() || !m.skin[m.first[i]] || m.hidden[i] || moved[i][2] < c[2] {
                    continue;
                }
                let r = sub(moved[i], c);
                let dist = norm(r);
                if dist < radius + cl.margin_mm {
                    let t = add(c, scale(r, (radius + 2.0 * cl.margin_mm) / dist));
                    match clear.iter_mut().find(|e| e.0 == i) {
                        Some(e) => e.1 = add(e.1, sub(t, moved[i])),
                        None => clear.push((i, t)),
                    }
                    added += 1;
                }
            }
        }
        if added == 0 {
            break;
        }
    }
    let rms = |pts: &[P3]| (sum.iter().map(|&(v, t)| norm(sub(pts[m.group[v]], t)).powi(2)).sum::<f64>() / sum.len() as f64).sqrt();
    let (before, after) = (rms(&local), rms(&moved));
    let mut out = start.to_vec();
    for (v, o) in out.iter_mut().enumerate() {
        *o = fr.world(moved[m.group[v]]);
    }
    // vertices that did not move keep their exact positions
    for (v, o) in out.iter_mut().enumerate() {
        if known[m.group[v]] == Some([0.0; 3]) {
            *o = start[v];
        }
    }
    (out, before, after)
}

/// `a.cholesky().solve(b)` for the eye step's system, bit for bit, on one axis's block. The three axes of a vertex never meet in `a`,
/// and their blocks are equal, so nalgebra's factor of the whole matrix holds the factor of one block and exact zeros: each zero term
/// leaves a sum as it is. Its last step sums each dot product in 8 running sums by place in the whole vector, which is copied here.
fn solve_by_axis(a: &nalgebra::DMatrix<f64>, b: &nalgebra::DVector<f64>) -> nalgebra::DVector<f64> {
    let n = a.nrows() / 3;
    let split = (0..3 * n).all(|r| (0..3 * n).all(|c| if r % 3 != c % 3 { a[(r, c)] == 0.0 } else { a[(r, c)].to_bits() == a[(r - r % 3, c - c % 3)].to_bits() }));
    if !split {
        return a.clone().cholesky().expect("the eye step's system").solve(b);
    }
    let l = nalgebra::DMatrix::from_fn(n, n, |r, c| a[(3 * r, 3 * c)]).cholesky().expect("the eye step's system").unpack_dirty();
    let mut out = b.clone();
    for ax in 0..3 {
        let mut x = nalgebra::DVector::from_fn(n, |i, _| b[3 * i + ax]);
        l.solve_lower_triangular_unchecked_mut(&mut x);
        for i in (0..n).rev() {
            // the place in the whole vector: the dot product runs over the rows after 3 i + ax, of which this axis's are every third
            let len = 3 * n - (3 * i + ax) - 1;
            let full = len - len % 8;
            let mut acc = [0.0; 8];
            let mut tail = Vec::new();
            for r in i + 1..n {
                let m = 3 * (r - i) - 1;
                if m < full {
                    acc[m % 8] += l[(r, i)] * x[r];
                } else {
                    tail.push(l[(r, i)] * x[r]);
                }
            }
            let mut dot = 0.0;
            dot += acc[0] + acc[4];
            dot += acc[1] + acc[5];
            dot += acc[2] + acc[6];
            dot += acc[3] + acc[7];
            for t in tail {
                dot += t;
            }
            x[i] = (x[i] - dot) / l[(i, i)];
        }
        for i in 0..n {
            out[3 * i + ax] = x[i];
        }
    }
    out
}
