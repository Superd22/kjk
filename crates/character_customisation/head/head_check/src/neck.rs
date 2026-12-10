//! The neck's own detection: the seam with the body.
//!
//! The neck's bottom edge sits on the ring where KOTOR's bodies attach, and the export keeps every slider from moving it
//! (`head_shape::neck`). If it moves anyway, a gap opens at the collar, or the neck sinks into the body. The face rig weights each
//! new shape again, so a pose could move the edge even when the sliders do not.

use crate::geometry::{V3, norm, sub};
use crate::{Base, Detection, Fault, Head, Kind, Part, pose};

/// How far a vertex of the neck's bottom edge may stand from where the base has it in the same pose, in mm.
const SEAM_SLIP: f64 = 0.5;

/// The groups of the skin's open edge below the mouth: the neck's bottom edge, which sits on the body.
pub fn seam(base: &Base) -> Vec<u32> {
    let rest = &base.neutral.poses[0].skin;
    let mouth = mouth_height(base, &base.neutral);
    (0..base.skin.open.len() as u32)
        .filter(|&g| base.skin.open[g as usize] && base.skin.first[g as usize] != u32::MAX)
        .filter(|&g| mouth.is_none_or(|m| rest[base.skin.first[g as usize] as usize][2] < m))
        .collect()
}

/// The height of the middle of the mouth's corners, in mm, from the face bones the head's rig places.
pub fn mouth_height(base: &Base, head: &Head) -> Option<f64> {
    let bones = head.built.bones.as_ref()?;
    let bone = |name: &str| base.kit.meta.bones.iter().position(|b| b == name).map(|i| f64::from(bones[i][2]) * pose::MM);
    Some((bone("f_lmc_g")? + bone("f_rmc_g")?) / 2.0)
}

pub fn detections() -> Vec<Box<dyn Detection>> {
    vec![Box::new(Seam)]
}

struct Seam;

impl Detection for Seam {
    fn name(&self) -> &'static str {
        "neck off the body"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::Tearing]
    }
    fn rule(&self) -> &'static str {
        "A vertex of the neck's bottom edge, which sits on the body, more than 0.5 mm from where the base has it in the same pose. A gap then opens at the collar, or the neck sinks into the body. One fault per pose, however much of the edge moved. The base itself is not read against its pose with the eyes open, since a pose turns the head and the edge with it."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let edge = seam(base);
        let mut out = Vec::new();
        // the base read against itself with the eyes open: a pose turns the head, and the edge with it, as the body's ring turns
        if std::ptr::eq(against, &base.rest) {
            return out;
        }
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let slips: Vec<(u32, f64)> = (edge.iter())
                .map(|&g| {
                    let v = base.skin.first[g as usize] as usize;
                    (g, norm(sub(now.skin[v], was.skin[v])))
                })
                .filter(|(_, d)| *d > SEAM_SLIP)
                .collect();
            let Some(&(worst, size)) = slips.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
            let moved: std::collections::HashSet<u32> = slips.iter().map(|s| s.0).collect();
            let marks: Vec<u32> = (base.skin.triangles.iter().enumerate())
                .filter(|(_, t)| t.iter().any(|&v| moved.contains(&base.skin.group[v as usize])))
                .map(|(t, _)| t as u32)
                .collect();
            let at: V3 = now.skin[base.skin.first[worst as usize] as usize];
            out.push(Fault {
                detection: self.name(),
                kind: Kind::Tearing,
                pose: p,
                size,
                unit: "mm",
                at,
                place: "",
                marks: vec![(Part::Skin, marks)],
                what: format!("{} of the neck's {} edge vertices off the body, the furthest by {size:.1} mm", slips.len(), edge.len()),
            });
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let edge = seam(base);
        let lifted: std::collections::HashSet<u32> = edge.iter().copied().step_by(2).collect();
        for p in &mut head.poses {
            for (v, &g) in base.skin.group.iter().enumerate() {
                if lifted.contains(&g) {
                    p.skin[v][2] += 3.0;
                }
            }
        }
        (head, "every other vertex of the neck's bottom edge lifted 3 mm off the body")
    }
}
