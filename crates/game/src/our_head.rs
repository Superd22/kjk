//! Our head in place of a KOTOR head (roadmap A3 of
//! docs/research/2026-11-19-head-roadmap.md). The tool `kjk_head` of the
//! crate `head_live` builds a head as the head viewer builds it, and
//! writes it to `kjk-artifacts/designer-head` in the checkout: `head.json`
//! with its skin and its eyeballs as meshes in a KOTOR head model's space,
//! and their painted pictures. The character designer's view draws it in
//! place of the meshes of the KOTOR head the body wears, so the head hangs
//! on the body's head hook as KOTOR's does. Its vertices hang from the
//! KOTOR head's neck and head bones, by the head viewer's weights, so it
//! turns with the body's clips.
//!
//! The folder also holds the head's kit (`head_live`). While the designer
//! moves its sliders, `follow` builds the head again from the kit at the
//! new values and moves the vertices of our meshes, which keep their bones
//! and their paint. A thread of its own then paints the head's skin and
//! eyeballs again for the new shape (`head_live::paint`), on a GPU device
//! of its own, and `repainted` puts the new pictures on our meshes. While
//! the slider moves, the thread paints only the last shape asked for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use asset_odyssey::model::{MeshIr, SkinIr, invert_rigid, multiply};
use asset_odyssey::texture::{Encoding, TextureFacts, TextureIr};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;
use serde_json::Value;

use crate::viewer::Placed;

/// The folder `kjk_head` writes to, in the checkout this was built from.
pub fn folder() -> PathBuf {
    ui::catalogue::root().join("kjk-artifacts/designer-head")
}

/// The prefix of the names our head's pictures are drawn under, which no
/// KOTOR texture has.
const PREFIX: &str = "kjkhead_";

/// The numbers of `field` of a mesh of `head.json`.
fn numbers(mesh: &Value, field: &str) -> Result<Vec<f32>, String> {
    let list = mesh[field]
        .as_array()
        .ok_or(format!("a mesh has no {field}"))?;
    Ok(list
        .iter()
        .map(|x| x.as_f64().unwrap_or(0.0) as f32)
        .collect())
}

fn picture(path: &Path) -> Result<TextureIr, String> {
    let rgba = image::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .to_rgba8();
    Ok(texture(rgba.width(), rgba.height(), rgba.into_raw()))
}

/// The bones that move our head. The face bones stay where KOTOR's head
/// has them, which is not where our face has its brows and mouth, so the
/// weights the head viewer gives them go to `head_g` until our head's own
/// rig places them (`head_rig`).
const MOVING: [&str; 4] = ["necklwr_g", "neck_g", "hturn_g", "head_g"];

/// The skin of a mesh of `head.json` on the KOTOR head's nodes, in the
/// space of the head model's root at rest.
fn skin(
    mesh: &Value,
    joints: &[usize],
    ir: &asset_odyssey::model::ModelIr,
) -> Result<SkinIr, String> {
    let index = mesh["bone_index"]
        .as_array()
        .ok_or("a mesh has no bone_index")?;
    let weight = numbers(mesh, "bone_weight")?;
    let binds: Vec<_> = (joints.iter())
        .map(|&node| multiply(&invert_rigid(&ir.nodes[node].world), &ir.nodes[0].world))
        .collect();
    let (vertex_joints, vertex_weights) = (index
        .as_chunks::<4>()
        .0
        .iter()
        .zip(weight.as_chunks::<4>().0))
    .map(|(bones, weights)| {
        let mut joint = [0u16; 4];
        let mut share = [0.0f32; 4];
        for k in 0..4 {
            let bone = bones[k].as_u64().unwrap_or(255);
            if bone != 255 {
                joint[k] = bone as u16;
                share[k] = weights[k];
            }
        }
        (joint, share)
    })
    .unzip();
    Ok(SkinIr {
        joints: joints.to_vec(),
        inverse_binds: binds.clone(),
        rest_inverse_binds: binds,
        vertex_joints,
        vertex_weights,
    })
}

/// Our head's meshes put on the head the body wears, the first model hung
/// from the body, in place of its own meshes, and their pictures added to
/// `textures`. Each mesh keeps the first KOTOR mesh's material, sits in the
/// space of the head model's root and hangs from its neck and head bones
/// (`MOVING`). Nothing changes when the folder holds no head.
pub fn put_on(
    folder: &Path,
    models: &mut [Placed],
    textures: &mut BTreeMap<String, TextureIr>,
) -> Result<(), String> {
    let file = folder.join("head.json");
    if !file.exists() {
        return Ok(());
    }
    let head: Value = serde_json::from_slice(
        &std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?,
    )
    .map_err(|e| format!("{}: {e}", file.display()))?;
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
    let joints: Vec<usize> = (head["bones"].as_array().ok_or("head.json has no bones")?)
        .iter()
        .map(|bone| {
            let name = bone.as_str().unwrap_or("");
            let moving = if MOVING.contains(&name) {
                name
            } else {
                "head_g"
            };
            node(moving).unwrap_or(0)
        })
        .collect();
    let mut meshes = Vec::new();
    for mesh in head["meshes"].as_array().ok_or("head.json has no meshes")? {
        let name = mesh["texture"].as_str().ok_or("a mesh has no texture")?;
        let texture = format!("{PREFIX}{}", name.trim_end_matches(".png"));
        if !textures.contains_key(&texture) {
            textures.insert(texture.clone(), picture(&folder.join(name))?);
        }
        let triples = |v: Vec<f32>| v.as_chunks::<3>().0.to_vec();
        let uv: Vec<[f32; 2]> = (numbers(mesh, "uv")?.as_chunks::<2>().0.iter())
            .map(|c| [c[0], 1.0 - c[1]])
            .collect();
        let indices = (mesh["indices"].as_array().ok_or("a mesh has no indices")?)
            .iter()
            .map(|i| i.as_u64().unwrap_or(0) as u32)
            .collect();
        meshes.push(MeshIr {
            node: 0,
            positions: triples(numbers(mesh, "positions")?),
            normals: triples(numbers(mesh, "normals")?),
            uv2: Vec::new(),
            uv1: uv,
            indices,
            texture: Some(texture),
            lightmap: None,
            skinned: true,
            skin: Some(skin(mesh, &joints, &worn.ir)?),
            dangly: None,
            ..template.clone()
        });
    }
    worn.ir.meshes = meshes;
    worn.ir.folded.clear();
    Ok(())
}

/// A mesh of our head, as `put_on` makes it: which one, and the slider
/// values its vertices show (none: the head's own, as written).
#[derive(Component, Debug, Clone)]
pub struct OurHeadPart {
    eyes: bool,
    shown: Option<Vec<f32>>,
}

/// The mesh `part` of a model as our head's, when it is one of `put_on`'s.
pub fn part_of(part: &MeshIr) -> Option<OurHeadPart> {
    match part.texture.as_deref()?.strip_prefix(PREFIX)? {
        "skin" => Some(OurHeadPart {
            eyes: false,
            shown: None,
        }),
        "eyes" => Some(OurHeadPart {
            eyes: true,
            shown: None,
        }),
        _ => None,
    }
}

/// The kit in `folder()`, read once.
fn kit() -> Option<&'static head_live::Kit> {
    static KIT: OnceLock<Option<head_live::Kit>> = OnceLock::new();
    KIT.get_or_init(|| {
        head_live::Kit::read(&folder())
            .inspect_err(|why| warn!(target: "ui", %why, "our head's kit is not read, so its sliders do not move it"))
            .ok()
    })
    .as_ref()
}

/// A mesh of our head: its mesh, its material and which part it is.
pub type Parts = (
    &'static Mesh3d,
    &'static MeshMaterial3d<crate::material::OdysseyMaterial>,
    &'static mut OurHeadPart,
);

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
        let pictures = painter.paint(kit.world(&values));
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        if answer.send(Painted { pictures, ms }).is_err() {
            return;
        }
    }
}

/// Our head's meshes moved to the slider values `wanted` asks for, when
/// they show others: the head built from the kit, its skin's vertices and
/// normals and its eyeballs' vertices, and the bounds that the skin keeps.
/// The paint's thread is asked to paint the new shape.
pub fn follow(
    wanted: Option<&[f32]>,
    parts: &mut Query<Parts>,
    meshes: &mut Assets<Mesh>,
    repaint: &mut Repaint,
) {
    let (Some(wanted), Some(kit)) = (wanted, kit()) else {
        return;
    };
    let mut built = None;
    for (mesh, _, mut part) in parts.iter_mut() {
        if part.shown.as_deref() == Some(wanted) {
            continue;
        }
        let head = built.get_or_insert_with(|| {
            let started = Instant::now();
            let head = kit.build(wanted);
            debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, "our head built again");
            head
        });
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
            continue;
        };
        let (positions, normals) = if part.eyes {
            (head.eyes.clone(), None)
        } else {
            (head.skin.clone(), Some(head.skin_normals.clone()))
        };
        if mesh.count_vertices() != positions.len() {
            continue;
        }
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            VertexAttributeValues::Float32x3(positions),
        );
        if let Some(normals) = normals {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(normals),
            );
        }
        let _ = mesh.generate_skinned_mesh_bounds();
        part.shown = Some(wanted.to_vec());
    }
    if built.is_some() && repaint.asked.as_deref() != Some(wanted) {
        repaint.asked = Some(wanted.to_vec());
        let _ = repaint.ask.send(wanted.to_vec());
    }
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
/// picture replaced by the new skin or the new eyeballs.
pub fn repainted(
    repaint: &Repaint,
    parts: &Query<Parts>,
    materials: &Assets<crate::material::OdysseyMaterial>,
    images: &mut Assets<Image>,
) {
    let Ok(answers) = repaint.answers.lock() else {
        return;
    };
    let Some(painted) = answers.try_iter().last() else {
        return;
    };
    debug!(target: "ui", ms = painted.ms, "our head painted again");
    let size = head_live::paint::SIZE;
    let n = painted.pictures.eye_size;
    let skin = crate::scene::upload(&texture(size, size, painted.pictures.skin));
    let eyes = crate::scene::upload(&texture(2 * n, n, painted.pictures.eyes));
    for (_, material, part) in parts.iter() {
        let Some(base) = materials.get(&material.0).and_then(|m| m.base.clone()) else {
            continue;
        };
        let _ = images.insert(
            &base,
            if part.eyes {
                eyes.clone()
            } else {
                skin.clone()
            },
        );
    }
}
