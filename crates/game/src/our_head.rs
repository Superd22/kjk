//! Our head in place of a KOTOR head (roadmap A3 of
//! docs/research/2026-11-19-head-roadmap.md). The game ships the head's
//! data in `data/head` (`head_live::FOLDER`): the head's kit, which the
//! tool `kjk_head` of the crate `head_live` exports from the head viewer,
//! and the pictures of the head painted at its own values. `put_on` builds
//! the skin, the eyeballs and the lash from the kit (`head_live::Kit::meshes`),
//! in a KOTOR head model's space. The character designer's view draws them
//! in place of the meshes of the KOTOR head the body wears, so the head
//! hangs on the body's head hook as KOTOR's does. Its vertices hang from
//! the KOTOR head's bones, by the head viewer's weights, so it turns with
//! the body's clips.
//!
//! While the designer moves its sliders, `follow` builds the head again from the kit at the
//! new values and moves the vertices of our meshes, which keep their bones
//! and their paint, and the face rig places the face bones on the new
//! shape and gives the face its weights (`head_live::rig`), so KOTOR's
//! clips move its brows, its mouth, its jaw and its eyes. A thread of its own then paints the head's skin and
//! eyeballs again for the new shape (`head_live::paint`), on a GPU device
//! of its own, and `repainted` puts the new pictures on our meshes. While
//! the slider moves, the thread paints only the last shape asked for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use asset_odyssey::anim::AnimationIr;
use asset_odyssey::model::{MeshIr, ModelIr, SkinIr, invert_rigid, multiply};
use asset_odyssey::texture::{Encoding, TextureFacts, TextureIr};
use bevy::asset::uuid_handle;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;

use crate::scene::Animator;

use crate::viewer::Placed;

/// The folder our head is read from (`ui::catalogue::designer_head`).
pub fn folder() -> PathBuf {
    ui::catalogue::designer_head()
}

/// The prefix of the names our head's pictures are drawn under, which no
/// KOTOR texture has.
const PREFIX: &str = "kjkhead_";

/// The names of the lash's strands' picture and its skirt's (`kjk_head`).
const LASH: &str = "lash";
const SKIRT: &str = "lashskirt";

/// The skirt's mesh alpha: under 1, so that the skirt blends by its
/// picture's alpha (`material::surface`).
const SKIRT_ALPHA: f32 = 0.999;

/// Our head's skin's shading zones (`head_live::paint::zone_map`), which
/// its material binds in place of a lightmap (`OdysseyMaterial::our_skin`)
/// until the first paint gives the material its own (`repainted`). It holds
/// a single texel with no zone.
pub const ZONES: Handle<Image> = uuid_handle!("6e1d4b82-3f97-4a5c-8d20-b7c9e4f1a365");

/// The stand-in zone map: one texel with no zone.
pub fn no_zones() -> Image {
    crate::scene::upload(&texture(1, 1, vec![0; 4]))
}

/// Where our head's skin is thin, the ears (`head_live::paint::thin_map`),
/// which its material binds in place of a flat env map
/// (`OdysseyMaterial::our_skin`) until the first paint gives the material
/// its own. It holds a single texel of skin that is not thin, as the
/// stand-in zone map does.
pub const THIN: Handle<Image> = uuid_handle!("732d2f3f-881e-4062-8025-6e5e2425b346");

fn picture(path: &Path) -> Result<TextureIr, String> {
    let rgba = image::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .to_rgba8();
    Ok(texture(rgba.width(), rgba.height(), rgba.into_raw()))
}

/// Whether our head's lash is drawn as strands with soft cut edges (single
/// hairs or strips of wisps) in place of the band: `KJK_LASH` asks for one,
/// or the kit has the card sliders.
pub fn strands() -> bool {
    head_live::lash::hair_look().is_some() || kit().is_some_and(|kit| kit.meta.cards.is_some())
}

/// The colours of the lash's root and tip, and the facts of the band's
/// picture, kept by `hair_picture` so that `relashed` paints the wisps again
/// in them, and the mascara the wisps shown were painted with.
static LASH_PAINT: Mutex<Option<([u8; 3], [u8; 3], TextureFacts, f64)>> = Mutex::new(None);

/// The strips' picture of wisps (`head_live::lash::wisp_picture`) with the
/// mascara `mascara`, with its smaller pictures.
fn wisps(root: [u8; 3], tip: [u8; 3], mascara: f64, facts: &TextureFacts) -> TextureIr {
    let mut out = texture(512, 128, head_live::lash::wisp_picture([512, 128], root, tip, mascara));
    out.mips = mips(512, 128, std::mem::take(&mut out.mips[0]));
    out.facts = facts.clone();
    out
}

/// The picture of the lash `style` (`head_live::Kit::lash_style`): the
/// strips' wisps or the single hairs (`head_live::lash::hair_picture`), in
/// the colours of the band's strands' picture `band`: its opaque texels'
/// mean in the bottom quarter (the root), and a third of the way from there
/// to their mean in the top quarter (the free edge).
fn hair_picture(band: &TextureIr, style: Option<head_live::lash::Style>) -> TextureIr {
    let (w, h) = (band.width as usize, band.height as usize);
    let mean = |rows: std::ops::Range<usize>| {
        let mut sum = [0.0f64; 3];
        let mut count = 0.0;
        for j in rows {
            for i in 0..w {
                let t = &band.mips[0][4 * (j * w + i)..4 * (j * w + i) + 4];
                if t[3] > 128 {
                    (0..3).for_each(|k| sum[k] += f64::from(t[k]));
                    count += 1.0;
                }
            }
        }
        sum.map(|c| (c / f64::max(count, 1.0)).round() as u8)
    };
    let (root, tip) = (mean(3 * h / 4..h), mean(0..h / 4));
    // the band's free edge is pale: the hairs keep most of the root's colour
    let tip = [0, 1, 2].map(|k| ((f64::from(root[k]) * 2.0 + f64::from(tip[k])) / 3.0).round() as u8);
    if let Some(head_live::lash::Style::Cards(card)) = style {
        if let Ok(mut paint) = LASH_PAINT.lock() {
            *paint = Some((root, tip, band.facts.clone(), card.mascara));
        }
        return wisps(root, tip, card.mascara, &band.facts);
    }
    let mut out = texture(16, 64, head_live::lash::hair_picture([16, 64], root, tip));
    out.facts = band.facts.clone();
    out
}

/// The lash's picture of wisps painted again when the designer's values
/// `wanted` give the lash another mascara.
pub fn relashed(
    wanted: &[f32],
    parts: &Query<Parts>,
    materials: &Assets<crate::material::OdysseyMaterial>,
    images: &mut Assets<Image>,
) {
    let Some(head_live::lash::Style::Cards(card)) = kit().and_then(|kit| kit.lash_style(wanted)) else {
        return;
    };
    let Ok(mut paint) = LASH_PAINT.lock() else {
        return;
    };
    let Some((root, tip, facts, shown)) = paint.as_mut() else {
        return;
    };
    if (card.mascara - *shown).abs() < 1e-3 {
        return;
    }
    *shown = card.mascara;
    let picture = crate::scene::upload(&wisps(*root, *tip, card.mascara, facts));
    for (_, material, part, _) in parts.iter() {
        if part.kind == Kind::Lash
            && let Some(base) = materials.get(&material.0).and_then(|m| m.base.clone())
        {
            let _ = images.insert(&base, picture.clone());
        }
    }
}

/// The RGBA picture `rgba`, `width` by `height`, and each half-size picture
/// below it down to 1 texel tall, each texel the mean of four.
fn mips(width: u32, height: u32, rgba: Vec<u8>) -> Vec<Vec<u8>> {
    let mut out = vec![rgba];
    let (mut w, mut h) = (width as usize, height as usize);
    while w > 1 && h > 1 {
        let last = out.last().unwrap();
        let (nw, nh) = (w / 2, h / 2);
        let mut next = Vec::with_capacity(nw * nh * 4);
        for j in 0..nh {
            for i in 0..nw {
                for k in 0..4 {
                    let at = |x: usize, y: usize| u32::from(last[4 * (y * w + x) + k]);
                    let sum = at(2 * i, 2 * j) + at(2 * i + 1, 2 * j) + at(2 * i, 2 * j + 1) + at(2 * i + 1, 2 * j + 1);
                    next.push(((sum + 2) / 4) as u8);
                }
            }
        }
        out.push(next);
        (w, h) = (nw, nh);
    }
    out
}

/// The skin of a mesh of our head on the KOTOR head's nodes, in the space
/// of the head model's root at rest.
fn skin(mesh: &head_live::HeadMesh, joints: &[usize], ir: &ModelIr) -> SkinIr {
    let binds: Vec<_> = (joints.iter())
        .map(|&node| multiply(&invert_rigid(&ir.nodes[node].world), &ir.nodes[0].world))
        .collect();
    SkinIr {
        joints: joints.to_vec(),
        inverse_binds: binds.clone(),
        rest_inverse_binds: binds,
        vertex_joints: mesh.joints.clone(),
        vertex_weights: mesh.weights.clone(),
    }
}

/// Our head's meshes put on the head the body wears, the first model hung
/// from the body, in place of its own meshes, and their pictures added to
/// `textures`. Each mesh keeps the first KOTOR mesh's material, sits in the
/// space of the head model's root and hangs from the head's bones by name.
/// The meshes are built from the kit (`kit`), and their pictures are read
/// from `folder`. Nothing changes when the folder holds no kit.
pub fn put_on(
    folder: &Path,
    models: &mut [Placed],
    textures: &mut BTreeMap<String, TextureIr>,
) -> Result<(), String> {
    if !folder.join("kit.json").exists() {
        return Ok(());
    }
    let kit = kit().ok_or("our head's kit is not read")?;
    let style = kit.lash_style(&kit.meta.values());
    let worn = (models.iter_mut())
        .find(|model| model.hook.is_some())
        .ok_or("the body wears no head")?;
    let template = worn
        .ir
        .meshes
        .first()
        .cloned()
        .ok_or("the head has no mesh")?;
    let node =
        |name: &str| (worn.ir.nodes.iter()).position(|node| node.name.eq_ignore_ascii_case(name));
    let joints: Vec<usize> = (kit.meta.bones.iter())
        .map(|bone| node(bone).unwrap_or(0))
        .collect();
    let mut meshes = Vec::new();
    for mesh in kit.meshes()? {
        let name = mesh.picture;
        let texture = format!("{PREFIX}{}", name.trim_end_matches(".png"));
        if !textures.contains_key(&texture) {
            let mut picture = picture(&folder.join(name))?;
            if texture.strip_prefix(PREFIX) == Some(LASH) && style.is_some() {
                picture = hair_picture(&picture, style);
            }
            // the lash's strands are cut out where their alpha is low, as
            // KOTOR's hair is, and drawn from both sides; the skirt blends
            match texture.strip_prefix(PREFIX) {
                Some(LASH) => {
                    picture.facts.alpha = true;
                    picture.facts.blending = asset_odyssey::texture::Blending::PunchThrough;
                    picture.facts.two_sided = true;
                }
                Some(SKIRT) => picture.facts.alpha = true,
                _ => {}
            }
            textures.insert(texture.clone(), picture);
        }
        let uv: Vec<[f32; 2]> = mesh.uv.iter().map(|c| [c[0], 1.0 - c[1]]).collect();
        let skin = skin(&mesh, &joints, &worn.ir);
        meshes.push(MeshIr {
            node: 0,
            positions: mesh.positions,
            normals: mesh.normals,
            uv2: Vec::new(),
            uv1: uv,
            indices: mesh.triangles,
            texture: Some(texture),
            lightmap: None,
            skinned: true,
            skin: Some(skin),
            dangly: None,
            // a mesh alpha under 1 blends the skirt by its picture's alpha
            // and the lash's strips by theirs, so that their wisps fade out
            // softly instead of being cut
            alpha: if name == head_live::SKIRT_PICTURE
                || (name == head_live::LASH_PICTURE
                    && matches!(style, Some(head_live::lash::Style::Cards(_))))
            {
                SKIRT_ALPHA
            } else {
                template.alpha
            },
            ..template.clone()
        });
    }
    worn.ir.meshes = meshes;
    worn.ir.folded.clear();
    Ok(())
}

/// Clip `clip` as our head plays it on the KOTOR head `ir`. Each lid bone
/// turns from its rest as the clip turns it from its first key, and the
/// clip's widest turn is made the turn that closes our lids
/// (`head_live::skin_lids::CLIP_TURN_DEG`). KOTOR's female clips close
/// their lids with a turn of 16 to 22 degrees, the male ones with 33 to 34,
/// and a woman's lid bones rest a few degrees off the clips' open key.
/// A clip whose lids turn by less than 5 degrees keeps its turns.
pub fn closing_lids(clip: &AnimationIr, ir: &ModelIr) -> AnimationIr {
    let mut clip = clip.clone();
    for track in &mut clip.tracks {
        let Some(node) = (ir.nodes.iter())
            .find(|node| node.name.eq_ignore_ascii_case(&track.node))
            .filter(|_| {
                ["eyellid", "eyerlid"]
                    .iter()
                    .any(|lid| track.node.eq_ignore_ascii_case(lid))
            })
        else {
            continue;
        };
        let Some(&(_, [x, y, z, w])) = track.orientations.first() else {
            continue;
        };
        let open = Quat::from_xyzw(x, y, z, w).inverse();
        let [x, y, z, w] = node.rotation;
        let rest = Quat::from_xyzw(x, y, z, w);
        let turns: Vec<Quat> = (track.orientations.iter())
            .map(|&(_, [x, y, z, w])| open * Quat::from_xyzw(x, y, z, w))
            .collect();
        let widest = (turns.iter())
            .map(|turn| turn.angle_between(Quat::IDENTITY))
            .fold(0.0, f32::max);
        let by = if widest.to_degrees() < 5.0 {
            1.0
        } else {
            (head_live::skin_lids::CLIP_TURN_DEG as f32).to_radians() / widest
        };
        for ((_, key), turn) in track.orientations.iter_mut().zip(turns) {
            let (axis, angle) = turn.to_axis_angle();
            *key = (rest * Quat::from_axis_angle(axis, angle * by)).to_array();
        }
    }
    clip
}

/// Which mesh of our head a mesh is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Skin,
    Eyes,
    /// The upper lid pieces, which hang from the lid bones and wear the
    /// skin's paint.
    Lids,
    /// The lash bands, which hang from the lid bones, get shorter as the
    /// lids close (`blink`) and keep their own picture of strands.
    Lash,
    /// The strips on the lids' skin above the bands' roots, which blend
    /// the bands into the skin.
    Skirt,
}

/// A mesh of our head, as `put_on` makes it: which one, and the slider
/// values its vertices show (none: the head's own, as written).
#[derive(Component, Debug, Clone)]
pub struct OurHeadPart {
    kind: Kind,
    shown: Option<Vec<f32>>,
    /// The lash bands as last built, and how far each eye's lid was closed
    /// when their vertices were last moved (`blink`).
    band: Option<head_live::lash::Band>,
    /// The skin's normals open, and per eye the normals its lid's vertices
    /// take closed (`head_live::Built::shut_normals`), which `blink` blends
    /// between as the lids close.
    normals: Option<(Vec<[f32; 3]>, head_live::skin_lids::ShutNormals)>,
    closed: [f32; 2],
}

/// Whether `texture` is the name of our head's skin picture.
pub fn is_skin(texture: &str) -> bool {
    texture.strip_prefix(PREFIX) == Some("skin")
}

/// Whether `texture` is the name of our head's lash's strands' picture.
pub fn is_lash(texture: &str) -> bool {
    texture.strip_prefix(PREFIX) == Some(LASH)
}

/// The mesh `part` of a model as our head's, when it is one of `put_on`'s.
pub fn part_of(part: &MeshIr) -> Option<OurHeadPart> {
    let kind = match part.texture.as_deref()?.strip_prefix(PREFIX)? {
        "skin" => Kind::Skin,
        "eyes" => Kind::Eyes,
        "lids" => Kind::Lids,
        LASH => Kind::Lash,
        SKIRT => Kind::Skirt,
        _ => return None,
    };
    Some(OurHeadPart {
        kind,
        shown: None,
        band: None,
        normals: None,
        closed: [0.0; 2],
    })
}

/// The kit in `folder()`, read once.
pub(crate) fn kit() -> Option<&'static head_live::Kit> {
    static KIT: OnceLock<Option<head_live::Kit>> = OnceLock::new();
    KIT.get_or_init(|| {
        head_live::Kit::read(&folder())
            .inspect_err(|why| warn!(target: "ui", %why, "our head's kit is not read, so its sliders do not move it"))
            .ok()
    })
    .as_ref()
}

/// The kit's face rig, read once.
pub(crate) fn face_rig() -> Option<&'static head_live::rig::FaceRig> {
    static RIG: OnceLock<Option<head_live::rig::FaceRig>> = OnceLock::new();
    RIG.get_or_init(|| {
        head_live::rig::FaceRig::read(&folder(), kit()?)
            .inspect_err(|why| warn!(target: "ui", %why, "our head's face rig is not read, so its face bones stay KOTOR's"))
            .ok()
    })
    .as_ref()
}

/// A mesh of our head: its mesh, its material, which part it is and its
/// bones.
pub type Parts = (
    &'static Mesh3d,
    &'static MeshMaterial3d<crate::material::OdysseyMaterial>,
    &'static mut OurHeadPart,
    Option<&'static SkinnedMesh>,
);

/// The head model our head's meshes hang from: its node entities, each
/// node's name, parent and rest place and turn, and its clips' scale. The
/// face rig moves the rest places of its face bones (`follow`).
#[derive(Component)]
pub struct OurHeadModel {
    nodes: Vec<Entity>,
    names: Vec<String>,
    parents: Vec<Option<usize>>,
    rest: Vec<(Vec3, Quat)>,
    scale: f32,
}

/// `placed`'s nodes as our head's model, when its meshes are ours.
pub fn model_of(placed: &Placed, nodes: &[Entity]) -> Option<OurHeadModel> {
    placed
        .ir
        .meshes
        .iter()
        .any(|mesh| part_of(mesh).is_some())
        .then(|| OurHeadModel {
            nodes: nodes.to_vec(),
            names: placed
                .ir
                .nodes
                .iter()
                .map(|n| n.name.to_ascii_lowercase())
                .collect(),
            parents: placed.ir.nodes.iter().map(|n| n.parent).collect(),
            rest: (placed.ir.nodes.iter())
                .map(|n| {
                    (
                        Vec3::from_array(n.translation),
                        Quat::from_array(n.rotation),
                    )
                })
                .collect(),
            scale: placed.ir.animation_scale,
        })
}

impl OurHeadModel {
    /// Each node's rest place, with the bones the rig places (`places`,
    /// by name, in the head model's space) moved there, and each node's
    /// rest world. The nodes come after their parents.
    fn placed(&self, places: &[(String, Vec3)]) -> (Vec<Vec3>, Vec<Mat4>) {
        let mut locals = Vec::with_capacity(self.rest.len());
        let mut worlds: Vec<Mat4> = Vec::with_capacity(self.rest.len());
        for (i, &(rest, turn)) in self.rest.iter().enumerate() {
            let parent = self.parents[i]
                .and_then(|p| worlds.get(p).copied())
                .unwrap_or(Mat4::IDENTITY);
            let local = match places.iter().find(|(name, _)| *name == self.names[i]) {
                Some((_, place)) => parent.inverse().transform_point3(*place),
                None => rest,
            };
            worlds.push(parent * Mat4::from_rotation_translation(turn, local));
            locals.push(local);
        }
        (locals, worlds)
    }
}

/// A paint done on the paint's thread: its pictures, and how long it took.
struct Painted {
    pictures: head_live::paint::Painted,
    ms: f64,
}

/// The paint's thread: where to ask it for a paint, what it answers, and
/// the values last asked for.
#[derive(Resource)]
pub struct Repaint {
    ask: Sender<Vec<f32>>,
    answers: Mutex<Receiver<Painted>>,
    asked: Option<Vec<f32>>,
    shown: Mutex<Option<ShownSkin>>,
}

/// The last skin put on our head, and its Classic lighting version when the
/// paint made one, so the skin can follow a change of the lighting option.
struct ShownSkin {
    skin: Image,
    classic: Option<Image>,
    classic_on: bool,
}

impl Default for Repaint {
    fn default() -> Repaint {
        let (ask, asks) = channel::<Vec<f32>>();
        let (answer, answers) = channel();
        std::thread::Builder::new()
            .name("our head's paint".into())
            .spawn(move || paint_thread(&asks, &answer))
            .expect("the paint's thread");
        Repaint {
            ask,
            answers: Mutex::new(answers),
            asked: None,
            shown: Mutex::new(None),
        }
    }
}

/// Paints each shape asked for, the last of those waiting, until kjk ends.
/// The painter is made at the first ask.
fn paint_thread(asks: &Receiver<Vec<f32>>, answer: &Sender<Painted>) {
    let mut painter = None;
    while let Ok(mut values) = asks.recv() {
        while let Ok(newer) = asks.try_recv() {
            values = newer;
        }
        let Some(kit) = kit() else {
            continue;
        };
        if painter.is_none() {
            painter = head_live::paint::Painter::new(kit, &folder())
                .inspect_err(|why| warn!(target: "ui", %why, "our head's paint is not made, so it keeps its first paint"))
                .ok();
        }
        let Some(painter) = painter.as_mut() else {
            continue;
        };
        let started = Instant::now();
        let pictures = painter.paint(kit, kit.world(&values));
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        if answer.send(Painted { pictures, ms }).is_err() {
            return;
        }
    }
}

/// Our head moved to the slider values `wanted` asks for, when it shows
/// others: the head built from the kit with its face rig, its skin's
/// vertices, normals and weights, its eyeballs' vertices, and the bounds
/// that the skin keeps. The face bones move to where the rig places them,
/// in the model and in its clip, whose offsets take the rig's scale, and
/// the meshes' binds follow them. The paint's thread is asked to paint the
/// new shape.
pub fn follow(
    wanted: Option<&[f32]>,
    (parts, models, transforms): (
        &mut Query<Parts>,
        &mut Query<(&OurHeadModel, Option<&mut Animator>)>,
        &mut Query<&mut Transform>,
    ),
    (meshes, binds): (&mut Assets<Mesh>, &mut Assets<SkinnedMeshInverseBindposes>),
    repaint: &mut Repaint,
) {
    let (Some(wanted), Some(kit)) = (wanted, kit()) else {
        return;
    };
    if parts
        .iter()
        .all(|(_, _, part, _)| part.shown.as_deref() == Some(wanted))
    {
        return;
    }
    let started = Instant::now();
    let head = match face_rig() {
        Some(rig) => kit.build_rigged(wanted, rig),
        None => kit.build(wanted),
    };
    debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, "our head built again");
    let mut worlds: Vec<(Entity, Mat4)> = Vec::new();
    if let Some(bones) = &head.bones {
        let places: Vec<(String, Vec3)> = (kit.meta.bones.iter().zip(bones))
            .map(|(name, place)| (name.to_ascii_lowercase(), Vec3::from_array(*place)))
            .collect();
        for (model, mut animator) in models.iter_mut() {
            let (locals, model_worlds) = model.placed(&places);
            for (i, local) in locals.iter().enumerate() {
                if !places.iter().any(|(name, _)| *name == model.names[i]) {
                    continue;
                }
                if let Ok(mut transform) = transforms.get_mut(model.nodes[i]) {
                    transform.translation = *local;
                }
                if let Some(animator) = animator.as_mut() {
                    animator.rest_at(model.nodes[i], *local, model.scale * head.key_scale);
                }
            }
            let root = model_worlds.first().copied().unwrap_or(Mat4::IDENTITY);
            worlds.extend(
                model
                    .nodes
                    .iter()
                    .zip(&model_worlds)
                    .map(|(e, w)| (*e, w.inverse() * root)),
            );
        }
    }
    for (mesh, _, mut part, skinned) in parts.iter_mut() {
        if part.shown.as_deref() == Some(wanted) {
            continue;
        }
        if let Some(skinned) = skinned
            && !worlds.is_empty()
        {
            let new: Vec<Mat4> = (skinned.joints.iter())
                .map(|joint| {
                    worlds
                        .iter()
                        .find(|(e, _)| e == joint)
                        .map_or(Mat4::IDENTITY, |(_, bind)| *bind)
                })
                .collect();
            let _ = binds.insert(
                &skinned.inverse_bindposes,
                SkinnedMeshInverseBindposes::from(new),
            );
        }
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
            continue;
        };
        let positions = match part.kind {
            Kind::Eyes => head.eyes.clone(),
            Kind::Skin => head.skin.clone(),
            Kind::Lids => head
                .lids
                .as_ref()
                .map_or(Vec::new(), |lids| lids.positions.clone()),
            Kind::Lash => head
                .lash
                .as_ref()
                .map_or(Vec::new(), |(band, _, _)| band.positions.clone()),
            Kind::Skirt => head
                .skirt
                .as_ref()
                .map_or(Vec::new(), |(skirt, _, _)| skirt.positions.clone()),
        };
        if mesh.count_vertices() != positions.len() {
            continue;
        }
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            VertexAttributeValues::Float32x3(positions),
        );
        if let (Kind::Lids, Some(lids)) = (part.kind, &head.lids) {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(lids.normals.clone()),
            );
        }
        let lashed = match part.kind {
            Kind::Lash => head.lash.as_ref(),
            Kind::Skirt => head.skirt.as_ref(),
            _ => None,
        };
        if let Some((band, joints, weights)) = lashed {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(band.normals.clone()),
            );
            // the strips' density spreads their wisps along the lid
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                VertexAttributeValues::Float32x2(band.uv.iter().map(|c| [c[0], 1.0 - c[1]]).collect()),
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(joints.clone()),
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights.clone());
            part.band = Some(band.clone());
            part.closed = [0.0; 2];
        }
        if part.kind == Kind::Skin {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(head.skin_normals.clone()),
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(head.joints.clone()),
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, head.weights.clone());
            part.normals = Some((head.skin_normals.clone(), head.shut_normals.clone()));
            part.closed = [0.0; 2];
        }
        let _ = mesh.generate_skinned_mesh_bounds();
        part.shown = Some(wanted.to_vec());
    }
    if repaint.asked.as_deref() != Some(wanted) {
        repaint.asked = Some(wanted.to_vec());
        let _ = repaint.ask.send(wanted.to_vec());
    }
}

/// How far each eye's lid bone has turned toward closing, as a share of
/// the turn that closes our lids (`closing_lids`): the angle between its
/// rest and its turn now. `KJK_VIEW_BLINK=<seconds>` first turns both lid
/// bones through one blink of that length after another, for pictures of
/// the blink. The lash bands' vertices then move by those shares
/// (`head_live::lash::Band::at`), before the bones turn them, and the
/// skin's lids take their closed normals by them (`lid_normals`).
pub fn blink(
    parts: &mut Query<Parts>,
    models: &Query<&OurHeadModel>,
    transforms: &mut Query<&mut Transform>,
    meshes: &mut Assets<Mesh>,
    seconds: f32,
) {
    let closing = (head_live::skin_lids::CLIP_TURN_DEG as f32).to_radians();
    let forced = blink_length().map(|length| {
        let t = (seconds / length).fract();
        (1.0 - (std::f32::consts::TAU * t).cos()) / 2.0
    });
    let mut shares = [0.0f32; 2];
    for model in models.iter() {
        let (_, worlds) = model.placed(&[]);
        for (e, lid) in ["eyellid", "eyerlid"].into_iter().enumerate() {
            let Some(i) = model.names.iter().position(|n| n == lid) else {
                continue;
            };
            let Ok(mut transform) = transforms.get_mut(model.nodes[i]) else {
                continue;
            };
            let rest = model.rest[i].1;
            if let Some(share) = forced {
                // the lids close by a turn about the head model's +X axis,
                // down at the front
                let parent = model.parents[i]
                    .and_then(|p| worlds.get(p))
                    .map_or(Quat::IDENTITY, |w| w.to_scale_rotation_translation().1);
                let turn = Quat::from_axis_angle(Vec3::X, -share * closing);
                transform.rotation = parent.inverse() * turn * parent * rest;
            }
            shares[e] = (rest.inverse() * transform.rotation).angle_between(Quat::IDENTITY) / closing;
        }
    }
    for (mesh, _, mut part, _) in parts.iter_mut() {
        if (0..2).all(|e| (part.closed[e] - shares[e]).abs() < 1e-4) {
            continue;
        }
        let attribute = match (part.kind, &part.band, &part.normals) {
            (Kind::Lash, Some(band), _) => (
                Mesh::ATTRIBUTE_POSITION,
                VertexAttributeValues::Float32x3(band.at(shares)),
            ),
            (Kind::Skin, _, Some((open, shut))) if shut.iter().any(|l| !l.is_empty()) => (
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(lid_normals(open, shut, shares)),
            ),
            _ => continue,
        };
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
            continue;
        };
        if mesh.count_vertices() != attribute.1.len() {
            continue;
        }
        mesh.insert_attribute(attribute.0, attribute.1);
        part.closed = shares;
    }
}

/// The skin's normals with each eye's lid closed by its share of
/// `shares`: the lid's vertices turn from their open normals in `open`
/// toward their closed ones in `shut`, so that the closed lid is lit as
/// the skin it has become rather than as the open lid turned down.
fn lid_normals(
    open: &[[f32; 3]],
    shut: &head_live::skin_lids::ShutNormals,
    shares: [f32; 2],
) -> Vec<[f32; 3]> {
    let mut out = open.to_vec();
    for (list, share) in shut.iter().zip(shares) {
        for &(i, closed) in list {
            let Some(normal) = out.get_mut(i as usize) else {
                continue;
            };
            *normal = Vec3::from_array(*normal)
                .lerp(Vec3::from_array(closed), share.clamp(0.0, 1.0))
                .normalize_or_zero()
                .to_array();
        }
    }
    out
}

/// The length of one blink `KJK_VIEW_BLINK` asks for, in seconds.
fn blink_length() -> Option<f32> {
    static LENGTH: OnceLock<Option<f32>> = OnceLock::new();
    *LENGTH.get_or_init(|| {
        std::env::var("KJK_VIEW_BLINK")
            .ok()?
            .parse()
            .ok()
            .filter(|s: &f32| *s > 0.0)
    })
}

/// An RGBA picture as a texture.
fn texture(width: u32, height: u32, rgba: Vec<u8>) -> TextureIr {
    TextureIr {
        width,
        height,
        encoding: Encoding::Rgba8,
        mips: vec![rgba],
        cube: false,
        frames: 1,
        facts: TextureFacts::default(),
        faces: Vec::new(),
        frame_mips: Vec::new(),
    }
}

/// The paint's thread's last answer put on our head's meshes: each mesh's
/// picture replaced by the new skin or the new eyeballs, and the skin's
/// material given the new zone map and thin skin's map. Those two are new
/// pictures each time: a material keeps the pictures it was first bound
/// with until it changes.
pub fn repainted(
    repaint: &Repaint,
    parts: &Query<Parts>,
    materials: &mut Assets<crate::material::OdysseyMaterial>,
    images: &mut Assets<Image>,
) {
    let (Ok(answers), Ok(mut shown)) = (repaint.answers.lock(), repaint.shown.lock()) else {
        return;
    };
    let classic_now = !crate::rolloff::enhanced_in_shaders();
    let Some(painted) = answers.try_iter().last() else {
        // Classic lighting takes the skin baked for it (`head_paint::classic`),
        // so a change of the lighting option puts the other skin on.
        if let Some(shown) = shown.as_mut()
            && let Some(classic) = &shown.classic
            && shown.classic_on != classic_now
        {
            shown.classic_on = classic_now;
            let skin = if classic_now { classic.clone() } else { shown.skin.clone() };
            for (_, material, part, _) in parts.iter() {
                if matches!(part.kind, Kind::Skin | Kind::Lids)
                    && let Some(base) = materials.get(&material.0).and_then(|m| m.base.clone())
                {
                    let _ = images.insert(&base, skin.clone());
                }
            }
        }
        return;
    };
    debug!(target: "ui", ms = painted.ms, "our head painted again");
    let size = head_live::paint::SIZE;
    let n = painted.pictures.eye_size;
    let skin_plain = crate::scene::upload(&texture(size, size, painted.pictures.skin));
    let skin_classic = painted.pictures.skin_classic.map(|rgba| crate::scene::upload(&texture(size, size, rgba)));
    let skin = match &skin_classic {
        Some(classic) if classic_now => classic.clone(),
        _ => skin_plain.clone(),
    };
    *shown = Some(ShownSkin { skin: skin_plain, classic: skin_classic, classic_on: classic_now });
    let eyes = crate::scene::upload(&texture(2 * n, n, painted.pictures.eyes));
    let side = head_live::paint::ZONE_SIZE;
    let zones = images.add(crate::scene::upload(&texture(
        side,
        side,
        painted.pictures.zones,
    )));
    let thin = images.add(crate::scene::upload(&texture(
        side,
        side,
        painted.pictures.thin,
    )));
    for (_, material, part, _) in parts.iter() {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let Some(base) = material.base.clone() else {
            continue;
        };
        let picture = match part.kind {
            Kind::Eyes => eyes.clone(),
            Kind::Skin | Kind::Lids => skin.clone(),
            Kind::Lash | Kind::Skirt => continue,
        };
        let _ = images.insert(&base, picture);
        if part.kind == Kind::Skin {
            material.lightmap = Some(zones.clone());
            material.sphere_envmap = Some(thin.clone());
        }
    }
}
