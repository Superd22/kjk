//! The can't-break check (the map "Character designer v1.0", issue 84, as decided in issue 58).
//!
//! It builds heads with the game's own code (`head_live::Kit::build_rigged`) on the female and the male base, at the slider settings
//! of `settings`, poses each one (`pose`), and runs every detection on every pose. A head is broken only in the five ways `Kind`
//! lists. A head that only looks wrong is ugly, not broken, and the check does not look for it.
//!
//! A detection looks for one or more of the five kinds in its own way. The general ones (`general`) read the whole skin and the
//! parts. A feature adds its own detections where the general ones miss a fault, in its own module (`eyes`), and lists them in
//! `detections`. Every detection must flag a known broken head of its own making (`Detection::broken`) and stay quiet on fine heads
//! before it counts: `cant_break prove` runs that proof.
//!
//! A head is read against the base it was built on, in the same pose: a fault the base already has in that pose is the base's, and is
//! reported once, on the base, against the base with the eyes open.

pub mod eyes;
pub mod general;
pub mod geometry;
pub mod neck;
pub mod picture;
pub mod pose;
pub mod settings;

use geometry::{Topology, V3};
use head_live::{Built, Kit};
use pose::{Pose, Posed, Poser};
use serde::Serialize;

/// The five ways a head can be broken. The list grows only if a new way turns up, and only with David's yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub enum Kind {
    Folding,
    SkinThroughSkin,
    Tearing,
    PartThrough,
    SpikeOrCrease,
}

impl Kind {
    pub fn words(self) -> &'static str {
        match self {
            Kind::Folding => "skin that folds over itself",
            Kind::SkinThroughSkin => "skin that passes through skin",
            Kind::Tearing => "skin that tears or stretches",
            Kind::PartThrough => "one part poking through another",
            Kind::SpikeOrCrease => "a spike or a crease",
        }
    }
}

/// The meshes of a head that a fault can be marked on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Part {
    Skin,
    Eyes,
    Lash,
}

/// One fault on one head in one pose.
#[derive(Clone, Debug, Serialize)]
pub struct Fault {
    pub detection: &'static str,
    pub kind: Kind,
    /// The pose's place in `Base::poses`.
    pub pose: usize,
    /// How bad it is, in `unit`: the detection's own measure, which its threshold reads.
    pub size: f64,
    pub unit: &'static str,
    /// Where it is, in mm in the KOTOR head model's space (+Y forward, +Z up, the character's left at -X), in that pose.
    pub at: V3,
    /// Where on the head it is (`place`), filled in by `faults`.
    pub place: &'static str,
    /// The triangles to highlight in a close-up, per part.
    #[serde(skip)]
    pub marks: Vec<(Part, Vec<u32>)>,
    pub what: String,
}

/// A head built at one setting, in every pose.
pub struct Head {
    pub values: Vec<f32>,
    pub built: Built,
    pub poses: Vec<Posed>,
    pub memo: general::Memo,
    pub eye_memo: eyes::Memo,
    /// A fault planted on the eyes for a known broken head, None on every head the check builds.
    pub eye_plant: Option<eyes::Plant>,
}

/// Each eye detection's faults on an eye, by the detection's name, the eye and the eye's state (`eyes::each_eye`).
pub type EyeCache = std::collections::HashMap<(&'static str, usize, u64), Vec<Fault>>;

/// One base: its kit, the faces each head takes, the skin's topology, and the base itself built and posed.
pub struct Base {
    pub name: String,
    pub kit: Kit,
    pub rig: head_live::rig::FaceRig,
    pub poses: Vec<Pose>,
    pub skin: Topology,
    pub eyes: Topology,
    /// The head's vertices near each eye on the base (`eyes::near`).
    pub eye_near: [Vec<u32>; 2],
    /// Per skin group, the groups within `general::CRUMPLE_RINGS` edges of it.
    pub crumple_rings: Vec<Vec<u32>>,
    /// Per skin group, the groups within `general::LUMP_RADIUS` mm of it on the base with the eyes open, itself included.
    pub lump_near: Vec<Vec<u32>>,
    /// Each eye detection's faults on an eye, by the eye's state (`eyes::each_eye`).
    pub eye_cache: std::sync::Mutex<EyeCache>,
    /// The base at its neutral values, and the base with every pose at rest with the eyes open, which the base is read against.
    pub neutral: Head,
    pub rest: Head,
}

impl Base {
    /// The base of the kit in `folder`, posed with the clips in `common`.
    pub fn read(folder: &std::path::Path, common: &head_rig::calibrate::data::Common) -> Result<Base, String> {
        let kit = Kit::read(folder)?;
        let rig = head_live::rig::FaceRig::read(folder, &kit)?;
        let name = folder.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        let values = settings::neutral(&kit);
        let built = kit.build_rigged(&values, &rig);
        let poser = Poser::new(&kit);
        let poses = poser.poses(common, &built);
        let n = kit.viewer_map.len();
        // a vertex of the drawn mesh is its head vertex, or the midpoint of an edge between two
        let mut ids: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
        let group = (0..built.skin.len())
            .map(|i| {
                let key = if i < n {
                    (kit.viewer_map[i], u32::MAX)
                } else {
                    let [a, b] = kit.edges[i - n].map(|v| kit.viewer_map[v as usize]);
                    (a.min(b), a.max(b))
                };
                let next = ids.len() as u32;
                *ids.entry(key).or_insert(next)
            })
            .collect();
        let skin = Topology::new(kit.triangles.as_chunks::<3>().0.to_vec(), group);
        let eyes = Topology::plain(kit.eye_triangles.as_chunks::<3>().0.to_vec(), built.eyes.len());
        let posed: Vec<Posed> = poses.iter().map(|p| poser.pose(&built, p)).collect();
        let rest = Head { values: values.clone(), built: kit.build_rigged(&values, &rig), poses: vec![posed[0].clone(); posed.len()], memo: Default::default(), eye_memo: Default::default(), eye_plant: None };
        let eye_near = eyes::near(&kit, &built.world);
        let crumple_rings = skin.rings(general::CRUMPLE_RINGS);
        let at = |g: u32| posed[0].skin[skin.first[g as usize] as usize];
        let lump_near = (skin.rings(general::LUMP_REACH).into_iter().enumerate())
            .map(|(g, near)| near.into_iter().filter(|&h| geometry::norm(geometry::sub(at(h), at(g as u32))) <= general::LUMP_RADIUS).collect())
            .collect();
        let neutral = Head { values, built, poses: posed, memo: Default::default(), eye_memo: Default::default(), eye_plant: None };
        Ok(Base { name, kit, rig, poses, skin, eyes, eye_near, crumple_rings, lump_near, eye_cache: Default::default(), neutral, rest })
    }

    /// The head at `values`, built and posed.
    pub fn head(&self, values: &[f32]) -> Head {
        let built = self.kit.build_rigged(values, &self.rig);
        let poser = Poser::new(&self.kit);
        let poses = self.poses.iter().map(|p| poser.pose(&built, p)).collect();
        Head { values: values.to_vec(), built, poses, memo: Default::default(), eye_memo: Default::default(), eye_plant: None }
    }

    /// The tab of slider `k`.
    pub fn tab(&self, k: usize) -> &str {
        &self.kit.meta.sliders[k].tab
    }
}

/// A way of detecting one or more of the five kinds of broken.
pub trait Detection: Sync {
    fn name(&self) -> &'static str;
    /// The feature that added it (a tab's key, as `head_live::Tab::key`), or None for a general detection.
    fn feature(&self) -> Option<&'static str>;
    /// The kinds it detects.
    fn kinds(&self) -> &'static [Kind];
    /// What it measures and when it flags, in a sentence or two for the report.
    fn rule(&self) -> &'static str;
    /// The faults of `head` read against `against`, the base in the same poses.
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault>;
    /// A known broken head that the detection must flag: one fault planted on the base, and how it was planted.
    fn broken(&self, base: &Base) -> (Head, &'static str);
}

/// Every detection, the general ones first and then each feature's.
pub fn detections() -> Vec<Box<dyn Detection>> {
    let mut out = general::detections();
    out.extend(eyes::detections());
    out.extend(neck::detections());
    out
}

/// Every fault of `head` against `against`, from every detection, each with its place on the head.
pub fn faults(all: &[Box<dyn Detection>], base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
    let mut out: Vec<Fault> = all.iter().flat_map(|d| d.find(base, head, against)).collect();
    for f in &mut out {
        f.place = place(base, head, f);
    }
    out
}

/// How far under the mouth's corners a fault must be to be on the neck, in mm: below the chin's front.
const NECK_BELOW_MOUTH: f64 = 40.0;

/// How near a face bone a fault must be to take its name, in mm.
const NEAR_BONE: f64 = 25.0;

/// Where on the head a fault is: near an eye, the nose or the mouth (by the face bones the head's rig places), on an ear (more than
/// 62 mm to the side of the head's middle), on the neck (more than `NECK_BELOW_MOUTH` under the mouth's corners), or elsewhere. A fault in a pose that moves the head is placed where its triangles are at
/// rest.
pub fn place(base: &Base, head: &Head, f: &Fault) -> &'static str {
    let skin: Vec<u32> = f.marks.iter().filter(|m| m.0 == Part::Skin).flat_map(|m| m.1.iter().copied()).collect();
    let at = if skin.is_empty() || base.poses[f.pose].keys.is_none() {
        f.at
    } else {
        let pts = &head.poses[0].skin;
        let mids: Vec<V3> = skin.iter().map(|&t| { let q = base.skin.tri(t, pts); [0, 1, 2].map(|k| (q[0][k] + q[1][k] + q[2][k]) / 3.0) }).collect();
        mids.iter().copied().max_by_key(|&c| mids.iter().filter(|m| geometry::norm(geometry::sub(**m, c)) < 3.0).count()).unwrap_or(f.at)
    };
    let Some(bones) = &head.built.bones else { return "elsewhere" };
    let bone = |name: &str| base.kit.meta.bones.iter().position(|b| b == name).map(|i| bones[i].map(|x| f64::from(x) * pose::MM));
    let mid = |a: &str, b: &str| bone(a).zip(bone(b)).map(|(p, q)| [0, 1, 2].map(|k| (p[k] + q[k]) / 2.0));
    let marks = [
        ("left eye", bone("eyela")),
        ("right eye", bone("eyera")),
        ("nose", mid("f_lns_g", "f_rns_g")),
        ("mouth", mid("f_lmc_g", "f_rmc_g")),
    ];
    let nearest = marks.iter().filter_map(|(n, p)| p.map(|p| (*n, geometry::norm(geometry::sub(at, p))))).min_by(|a, b| a.1.total_cmp(&b.1));
    match nearest {
        Some((name, d)) if d < NEAR_BONE => name,
        _ if at[0] > 62.0 => "right ear",
        _ if at[0] < -62.0 => "left ear",
        _ if crate::neck::mouth_height(base, head).is_some_and(|m| at[2] < m - NECK_BELOW_MOUTH) => "neck",
        _ => "elsewhere",
    }
}

/// `job` on each of `0..n`, on every core, in order.
pub fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let out = job(i);
                    *slots[i].lock().expect("a slot") = Some(out);
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().expect("a slot").expect("a result")).collect()
}
