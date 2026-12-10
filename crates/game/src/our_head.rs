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
//!
//! Each fitted starting head has a kit of its own, made from the shipped kit and the table of starting heads
//! (`head_live::starting`) the first time it is shown, and kept (`kit_of`). A portrait with no fitted head shows the shipped kit's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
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

/// The names of the teeth's picture and the tongue's
/// (`head_live::mouth::picture`).
const TEETH: &str = "teeth";
const TONGUE: &str = "tongue";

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

/// The facts of the band's picture, kept by `hair_picture` so that
/// `relashed` paints the wisps again with them, and the mascara, lower
/// density and hair colour the wisps shown were painted for, when
/// `relashed` painted them.
static LASH_PAINT: Mutex<Option<(TextureFacts, Option<(f64, f64, usize)>)>> = Mutex::new(None);

/// The strips' picture of wisps (`head_live::lash::wisp_picture`) with the
/// mascara and the lower strip's density `(mascara, lower)`, with its
/// smaller pictures.
fn wisps(root: [u8; 3], tip: [u8; 3], (mascara, lower): (f64, f64), facts: &TextureFacts) -> TextureIr {
    let picture = head_live::lash::wisp_picture([512, 256], root, tip, mascara, lower);
    let mut out = texture(512, 256, picture);
    out.mips = mips(512, 256, std::mem::take(&mut out.mips[0]));
    out.facts = facts.clone();
    out
}

/// The picture of the lash `style` (`head_live::Kit::lash_style`): the
/// strips' wisps or the single hairs (`head_live::lash::hair_picture`), in
/// the colours of the band's strands' picture `band`: its opaque texels'
/// mean in the bottom quarter (the root), and a third of the way from there
/// to their mean in the top quarter (the free edge).
fn hair_picture(
    band: &TextureIr,
    style: Option<head_live::lash::Style>,
    hair: Option<usize>,
) -> TextureIr {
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
            *paint = Some((band.facts.clone(), None));
        }
        let (root, tip) = hair.map_or((root, tip), |hair| {
            head_live::hair_colour::lash_colours(hair, card.mascara)
        });
        return wisps(root, tip, (card.mascara, card.lower_density), &band.facts);
    }
    let mut out = texture(16, 64, head_live::lash::hair_picture([16, 64], root, tip));
    out.facts = band.facts.clone();
    out
}

/// The lash's picture of wisps painted again in the colours of the hair
/// colour `hair` (`head_live::hair_colour::lash_colours`, which
/// `KJK_HEAD_HAIR_COLOUR` replaces for a test), when it, or the mascara or
/// lower density of the designer's values `wanted`, changes.
pub fn relashed(
    wanted: &[f32],
    hair: usize,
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
    let Some((facts, shown)) = paint.as_mut() else {
        return;
    };
    let hair = head_live::paint::settings::var("KJK_HEAD_HAIR_COLOUR")
        .and_then(|name| head_live::hair_colour::named(&name))
        .unwrap_or(hair);
    let now = (card.mascara, card.lower_density, hair);
    if shown.is_some_and(|(mascara, lower, colour)| {
        (card.mascara - mascara).abs() < 1e-3 && (card.lower_density - lower).abs() < 1e-3 && colour == hair
    }) {
        return;
    }
    *shown = Some(now);
    let (root, tip) = head_live::hair_colour::lash_colours(hair, card.mascara);
    let picture = crate::scene::upload(&wisps(root, tip, (card.mascara, card.lower_density), facts));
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
/// The meshes are built from the kit of the starting head `head`
/// (`kit_of`), and their pictures are read from `folder`. Nothing changes
/// when the folder holds no kit.
pub fn put_on(
    folder: &Path,
    head: &str,
    models: &mut [Placed],
    textures: &mut BTreeMap<String, TextureIr>,
) -> Result<(), String> {
    if !folder.join("kit.json").exists() {
        return Ok(());
    }
    let kit = kit_of(head).ok_or("our head's kit is not read")?;
    let values = kit.meta.values();
    if let Some(worn) = models.iter().find(|model| model.hook.is_some()) {
        crate::headgear_fit::note_kotor(&worn.ir);
    }
    // Each view the designer asks for wears the kit's pictures, read once.
    static PICTURES: Mutex<BTreeMap<std::path::PathBuf, TextureIr>> = Mutex::new(BTreeMap::new());
    dress(models, kit, kit_meshes(head)?, (None, &values, None, 0), textures, |name| {
        let path = folder.join(name);
        if let Some(known) = PICTURES.lock().ok().and_then(|known| known.get(&path).cloned()) {
            return Ok(known);
        }
        let read = picture(&path)?;
        if let Ok(mut known) = PICTURES.lock() {
            known.insert(path, read.clone());
        }
        Ok(read)
    })
}

/// The head of a seat's bake (`head_live::bake`), from the cache folder
/// `folder`, put on the head the body wears as `put_on` puts the kit's on.
/// The head's face bones move to where the bake's rig placed them, and its
/// clips' offsets take the rig's scale, as `follow` moves them in the
/// designer. Its pictures are the bake's paint, named with the bake's key,
/// so that each seat's head keeps its own: the skin (the one baked for
/// Classic lighting when that lighting is on and the bake has it), the
/// eyeballs, and the skin's zone map and thin skin's map, which the skin's
/// material binds (`maps_of`). The lash's pictures are the kit's. At
/// `dark_step` above 0 the skin is the bake's skin at that dark step of
/// alignment, when the bake has it (`head_live::bake::DARK_STEPS`).
pub fn put_on_baked(
    folder: &Path,
    dark_step: u8,
    models: &mut [Placed],
    textures: &mut BTreeMap<String, TextureIr>,
) -> Result<(), String> {
    let bake = head_live::bake::Bake::read(folder)?;
    let kit = kit_of(&bake.record.head).ok_or("our head's kit is not read")?;
    let key = (folder.file_name())
        .and_then(|name| name.to_str())
        .ok_or("the bake's folder has no name")?
        .to_string();
    // Each dark step's pictures take names of their own, so a body dressed again for a new step does not keep the step before's.
    let key = match dark_step {
        0 => key,
        step => format!("{key}d{step}"),
    };
    let worn = (models.iter_mut())
        .find(|model| model.hook.is_some())
        .ok_or("the body wears no head")?;
    crate::headgear_fit::note_kotor(&worn.ir);
    if let Some(bones) = &bake.built.bones {
        let places: Vec<(String, Vec3)> = (kit.meta.bones.iter().zip(bones))
            .map(|(name, place)| (name.to_ascii_lowercase(), Vec3::from_array(*place)))
            .filter(|(name, _)| placed_by_rig(name))
            .collect();
        moved_bones(&mut worn.ir, &places);
        worn.ir.animation_scale *= bake.built.key_scale;
    }
    let painted = bake.painted;
    let side = head_live::paint::ZONE_SIZE;
    let n = painted.eye_size;
    let classic = !crate::rolloff::enhanced_in_shaders();
    let skin = match painted.skin_classic {
        Some(skin) if classic => skin,
        _ => painted.skin,
    };
    let skin = head_live::bake::Bake::dark_skin(folder, dark_step, classic)
        .or_else(|| head_live::bake::Bake::dark_skin(folder, dark_step, false))
        .unwrap_or_else(|| Arc::unwrap_or_clone(skin));
    let size = head_live::paint::SIZE;
    let mut pictures = BTreeMap::from([
        ("skin", texture(size, size, skin)),
        ("eyes", texture(2 * n, n, Arc::unwrap_or_clone(painted.eyes))),
    ]);
    textures.insert(
        name_of(ZONES_NAME, Some(&key)),
        texture(side, side, Arc::unwrap_or_clone(painted.zones)),
    );
    textures.insert(
        name_of(THIN_NAME, Some(&key)),
        texture(side, side, Arc::unwrap_or_clone(painted.thin)),
    );
    let values = bake.record.values(&kit.meta);
    let hair = head_live::paint::settings::var("KJK_HEAD_HAIR_COLOUR")
        .and_then(|name| head_live::hair_colour::named(&name))
        .or(bake.record.hair_colour());
    let meshes = kit.meshes_of(bake.built)?;
    let teeth = head_live::skin_look::SkinLook::of_record(&bake.record, &kit.meta).teeth;
    dress(models, kit, meshes, (Some(&key), &values, hair, teeth), textures, |name| match pictures
        .remove(name.trim_end_matches(".png"))
    {
        Some(picture) => Ok(picture),
        None => picture(&self::folder().join(name)),
    })
}

/// The nodes of `ir` that `places` names (by name, in the head model's
/// space) moved there, and every node's world taken again.
fn moved_bones(ir: &mut ModelIr, places: &[(String, Vec3)]) {
    let mut worlds: Vec<Mat4> = Vec::with_capacity(ir.nodes.len());
    for node in &mut ir.nodes {
        let parent = node
            .parent
            .and_then(|p| worlds.get(p).copied())
            .unwrap_or(Mat4::IDENTITY);
        let name = node.name.to_ascii_lowercase();
        if let Some((_, place)) = places.iter().find(|(bone, _)| *bone == name) {
            node.translation = parent.inverse().transform_point3(*place).to_array();
        }
        let local = Mat4::from_rotation_translation(
            Quat::from_array(node.rotation),
            Vec3::from_array(node.translation),
        );
        let world = parent * local;
        node.world = world.transpose().to_cols_array_2d();
        worlds.push(world);
    }
}

/// `meshes` put on the head the body in `models` wears, in place of its
/// own meshes, each with its picture named by `key` (`name_of`), read by
/// `read` from the mesh's picture's file name when `textures` lacks it.
/// The lash is drawn in the style of the kit's values `values`, and in the
/// colours of the hair colour `hair` when there is one.
fn dress(
    models: &mut [Placed],
    kit: &head_live::Kit,
    meshes: Vec<head_live::HeadMesh>,
    (key, values, hair, teeth): (Option<&str>, &[f32], Option<usize>, usize),
    textures: &mut BTreeMap<String, TextureIr>,
    mut read: impl FnMut(&str) -> Result<TextureIr, String>,
) -> Result<(), String> {
    let style = kit.lash_style(values);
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
    let mut graft = meshes.iter().find(|mesh| mesh.name == "skin").and_then(|skin| graft(&worn.ir, skin));
    // the graft's skin wears the kit folder's `graft.png` when it has one: the KOTOR head's own texture in our skin's colours
    if let (Some(graft), Ok(picture)) = (graft.as_mut(), read("graft.png")) {
        textures.insert(GRAFT_TEXTURE.into(), picture);
        for mesh in graft.patch.iter_mut().filter(|mesh| mesh.skin.is_some()) {
            mesh.texture = Some(GRAFT_TEXTURE.into());
        }
    }
    let mut dressed = Vec::new();
    let mut our_skin = None;
    for mesh in meshes {
        let name = mesh.picture;
        let kind = name.trim_end_matches(".png");
        let named = name_of(kind, key);
        // the teeth and the tongue wear a picture file of the kit's folder when it has one: the teeth that `teeth` names
        // (`head_live::skin_look::TEETH`), or `teeth_<name>.png` while `KJK_HEAD_TEETH` names one, as a test
        let file = match kind {
            TEETH => Some(std::env::var("KJK_HEAD_TEETH").map_or_else(|_| head_live::skin_look::teeth_picture(teeth), |kinds| format!("{TEETH}_{kinds}.png"))),
            TONGUE => Some(name.to_string()),
            _ => None,
        };
        let from_file = file.as_ref().and_then(|file| read(file).ok());
        let tints: Option<Vec<[f32; 4]>> = match kind {
            TONGUE => Some(mesh.uv.iter().map(|c| head_live::mouth::tongue_tint(c[1])).collect()),
            TEETH if from_file.is_some() => {
                let jaw = kit.meta.bones.iter().position(|bone| bone.eq_ignore_ascii_case("f_jaw_g"));
                Some(mesh.uv.iter().zip(&mesh.joints).map(|(c, joints)| head_live::mouth::teeth_tint(*c, jaw == Some(usize::from(joints[0])))).collect())
            }
            _ => None,
        };
        if let (Some(tints), Ok(mut shades)) = (tints, MOUTH_SHADES.lock()) {
            shades.insert(named.clone(), Arc::new(tints));
        }
        if let Some(mut picture) = from_file.filter(|_| !textures.contains_key(&named)) {
            picture.facts.two_sided = true;
            // the teeth's pictures leave the gaps between the teeth's tips clear, and the mouth shows through them
            if kind == TEETH {
                picture.facts.alpha = true;
                picture.facts.blending = asset_odyssey::texture::Blending::PunchThrough;
            }
            textures.insert(named.clone(), picture);
        }
        if !textures.contains_key(&named) {
            let mut picture = match head_live::mouth::picture(name) {
                Some((width, height, rgba)) => {
                    let mut made = texture(width, height, rgba);
                    made.mips = mips(width, height, std::mem::take(&mut made.mips[0]));
                    made.facts.two_sided = true;
                    made
                }
                None => read(name)?,
            };
            if kind == LASH && style.is_some() {
                picture = hair_picture(&picture, style, hair);
            }
            // the lash's strands are cut out where their alpha is low, as
            // KOTOR's hair is, and drawn from both sides; the skirt blends
            match kind {
                LASH => {
                    picture.facts.alpha = true;
                    picture.facts.blending = asset_odyssey::texture::Blending::PunchThrough;
                    picture.facts.two_sided = true;
                }
                SKIRT => picture.facts.alpha = true,
                _ => {}
            }
            textures.insert(named.clone(), picture);
        }
        let uv: Vec<[f32; 2]> = mesh.uv.iter().map(|c| [c[0], 1.0 - c[1]]).collect();
        if mesh.name == "skin" {
            our_skin = Some(dressed.len());
        }
        let skin = skin(&mesh, &joints, &worn.ir);
        let indices = match &graft {
            Some(graft) if mesh.name == "skin" => graft.kept.clone(),
            _ => mesh.triangles,
        };
        dressed.push(MeshIr {
            node: 0,
            positions: mesh.positions,
            normals: mesh.normals,
            uv2: Vec::new(),
            uv1: uv,
            indices,
            texture: Some(named),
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
    let grafted = graft.is_some();
    dressed.extend(graft.into_iter().flat_map(|graft| graft.patch));
    // Our skin's own lips are cut out, and the lip part is drawn in their place (`lip_part::on_our_head`). A head whose part
    // cannot be built keeps its skin whole.
    if let (Some(at), false) = (our_skin, grafted) {
        match lips_of(kit, &worn.ir, &dressed[at], values) {
            Ok((kept, mut patch, shade, source)) => {
                // the part wears the skin's picture under a name of its own, so that it is not taken for the skin
                let named = name_of(PATCH, key);
                if let (Some(skin), Ok(mut shades)) = (dressed[at].texture.clone(), MOUTH_SHADES.lock()) {
                    shades.insert(skin, Arc::new(shade.skin));
                    shades.insert(named.clone(), Arc::new(shade.patch));
                }
                if let Some(picture) = dressed[at].texture.as_ref().and_then(|skin| textures.get(skin)).cloned() {
                    textures.insert(named.clone(), picture);
                }
                patch.texture = Some(named);
                // `follow` builds the designer's head's part again on each new shape, from what is kept here
                if let (None, Ok(mut kept)) = (key, LIP_SOURCE.lock()) {
                    *kept = Some(source);
                }
                dressed[at].indices = kept;
                dressed.push(patch);
            }
            Err(why) => warn!(target: "ui", %why, "the lip part is not built, so our head keeps its own lips"),
        }
    }
    worn.ir.meshes = dressed;
    worn.ir.folded.clear();
    Ok(())
}

/// The mouth's bones and the bones that carry them, which `KJK_HEAD_KEEP_MOUTH_BONES` leaves where the worn KOTOR head has them, for
/// a test. A bone left out of the rig's places keeps its place in its parent, so every bone above the mouth's is left too.
const MOUTH_BONES: [&str; 12] =
    ["necklwr_g", "neck_g", "hturn_g", "head_g", "talkdummy", "f_um_g", "f_lmc_g", "f_rmc_g", "f_jaw_g", "f_llm_g", "f_rlm_g", "f_tonguetip_g"];

/// Whether bone `name` goes to where our rig places it.
fn placed_by_rig(name: &str) -> bool {
    !(MOUTH_BONES.contains(&name) && std::env::var_os("KJK_HEAD_KEEP_MOUTH_BONES").is_some())
}

/// A test's graft: our skin's triangles without our mouth, and the worn KOTOR head's own mouth to draw there.
struct Graft {
    kept: Vec<u32>,
    patch: Vec<MeshIr>,
}

/// How far from the line between the mouth corners, seen from the front, our skin is cut away for a graft, and how far the KOTOR
/// head's own skin is kept, in metres.
const GRAFT_HOLE: f32 = 0.0095;
const GRAFT_PATCH: f32 = 0.0135;
/// How far the graft stands out of the KOTOR head's own skin, so that it shows over our skin where the two overlap, in metres.
const GRAFT_PROUD: f32 = 0.001;
const GRAFT_TEXTURE: &str = "graft_mouth";

/// While `KJK_HEAD_GRAFT` is set, as a test: the worn KOTOR head's own mouth in place of ours. Its skin's triangles whose corners all
/// lie within `GRAFT_PATCH` of the line between our mouth's corners are kept with its teeth, on its own bones and in its own
/// texture. Our skin loses the triangles whose corners all lie within `GRAFT_HOLE` of that line, and the inside of our mouth.
fn graft(worn: &ModelIr, skin: &head_live::HeadMesh) -> Option<Graft> {
    std::env::var_os("KJK_HEAD_GRAFT")?;
    let lips: serde_json::Value = serde_json::from_slice(&std::fs::read(folder().join("rig_lips.json")).ok()?).ok()?;
    let at = |list: &str, k: usize| Some(Vec3::from_array(*skin.positions.get(lips[list][k].as_u64()? as usize)?));
    let (a, b) = (at("corners", 0)?, at("corners", 1)?);
    let (across, width) = ((b - a).normalize(), (b - a).length());
    let mut depth = across.cross(Vec3::Z).normalize();
    if depth.dot(at("upperEdge", 0)? - a) < 0.0 {
        depth = -depth;
    }
    // how far a point is from the line seen from the front, where it is along the line, and how far in front of it
    let place = |p: Vec3| {
        let r = p - a;
        let off = r - across * r.dot(across).clamp(0.0, width);
        ((off - depth * off.dot(depth)).length(), r.dot(across) / width, off.dot(depth))
    };
    let cut = |p: &[f32; 3]| {
        let (far, along, front) = place(Vec3::from_array(*p));
        // past the corners the KOTOR head has no triangle small enough to be kept whole, so our skin stays there
        let hole = if (0.02..0.98).contains(&along) { GRAFT_HOLE } else { 0.004 };
        if front > -0.006 { far < hole } else { front > -0.07 && far < 0.02 && (0.03..0.97).contains(&along) }
    };
    let kept: Vec<u32> = (skin.triangles.as_chunks::<3>().0.iter())
        .filter(|t| !t.iter().all(|&i| cut(&skin.positions[i as usize])))
        .flatten()
        .copied()
        .collect();
    let mut patch = Vec::new();
    for mesh in &worn.meshes {
        let node = &worn.nodes[mesh.node];
        if node.name.to_ascii_lowercase().starts_with("teeth") {
            patch.push(mesh.clone());
        }
        if mesh.skin.is_none() || mesh.positions.len() < 200 {
            continue;
        }
        let world = Mat4::from_cols_array_2d(&node.world).transpose();
        let inside: Vec<bool> = (mesh.positions.iter())
            .map(|p| {
                let (far, _, front) = place(world.transform_point3(Vec3::from_array(*p)));
                far < GRAFT_PATCH && front > -0.07
            })
            .collect();
        let indices: Vec<u32> =
            (mesh.indices.as_chunks::<3>().0.iter()).filter(|t| t.iter().all(|&i| inside[i as usize])).flatten().copied().collect();
        info!(target: "ui", ours = (skin.triangles.len() - kept.len()) / 3, theirs = indices.len() / 3, "a KOTOR mouth grafted on our head");
        let positions = (mesh.positions.iter().zip(&mesh.normals))
            .map(|(p, n)| (Vec3::from_array(*p) + GRAFT_PROUD * Vec3::from_array(*n)).to_array())
            .collect();
        patch.push(MeshIr { indices, positions, ..mesh.clone() });
    }
    Some(Graft { kept, patch })
}

/// The name of the zone map's picture and of the thin skin's map's, for
/// a bake's head (`name_of`).
const ZONES_NAME: &str = "zones";
const THIN_NAME: &str = "thin";

/// The texture name of our head's picture `kind` (`skin`, `eyes`, `lash`
/// and so on): `kjkhead_skin` for the designer's head, and
/// `kjkhead_skin@KEY` for the head of the bake whose key is `KEY`.
fn name_of(kind: &str, key: Option<&str>) -> String {
    match key {
        Some(key) => format!("{PREFIX}{kind}@{key}"),
        None => format!("{PREFIX}{kind}"),
    }
}

/// The picture `texture` names, when it is one of our head's: its kind
/// and its bake's key, none for the designer's head.
fn kind_of(texture: &str) -> Option<(&str, Option<&str>)> {
    let rest = texture.strip_prefix(PREFIX)?;
    Some(match rest.split_once('@') {
        Some((kind, key)) => (kind, Some(key)),
        None => (rest, None),
    })
}

/// The zone map's and the thin skin's map's texture names of the skin
/// picture `texture` of a bake's head. The designer's head has none: its
/// paint gives its material those maps (`repainted`).
pub fn maps_of(texture: &str) -> Option<(String, String)> {
    let ("skin", Some(key)) = kind_of(texture)? else {
        return None;
    };
    Some((
        name_of(ZONES_NAME, Some(key)),
        name_of(THIN_NAME, Some(key)),
    ))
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
    /// The upper and lower teeth, which hang from `head_g` and `f_jaw_g`
    /// and keep their own picture.
    Teeth,
    /// The tongue, which hangs from `f_tonguetip_g` and `f_jaw_g` and
    /// keeps its own picture.
    Tongue,
    Patch,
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
    /// The root node of the head model it hangs from (`OurHeadModel`), so
    /// that each head's lash follows its own lids.
    model: Option<Entity>,
    /// Whether it is a cached head's (`put_on_baked`), which the designer's
    /// sliders and paint leave alone.
    baked: bool,
}

/// Whether `texture` is the name of our head's skin picture.
pub fn is_skin(texture: &str) -> bool {
    kind_of(texture).is_some_and(|(kind, _)| kind == "skin" || kind == PATCH)
}

/// The kind of the lip part's mesh (`lip_part::on_our_head`): the lip part and the skin along its rim.
const PATCH: &str = "patch";

/// What a lip part is built from: the head model, our skin's mesh on it, the lips' landmarks (`rig_lips.json`), the lip numbers
/// a test picture asks for (`KJK_VIEW_LIPS`) and our own lips.
type LipSource = (ModelIr, MeshIr, serde_json::Value, serde_json::Value, Arc<crate::lip_part::OurLips>);

/// What the designer's head's lip part is built from again when the head's shape changes.
static LIP_SOURCE: Mutex<Option<LipSource>> = Mutex::new(None);

/// Our own lips as the kit's folder keeps them (`lips.json`), read once.
fn kept_lips() -> Option<Arc<crate::lip_part::OurLips>> {
    static LIPS: OnceLock<Option<Arc<crate::lip_part::OurLips>>> = OnceLock::new();
    LIPS.get_or_init(|| {
        crate::lip_part::OurLips::read(&folder().join("lips.json"))
            .inspect_err(|why| warn!(target: "ui", %why, "our lips are not read, so each head finds its own, which takes seconds"))
            .ok()
            .map(Arc::new)
    })
    .clone()
}

/// The lips as each face's picture paints them (`lip_outline.json` in the kit's folder), read once.
fn painted_lips() -> Option<&'static crate::lip_part::Outlines> {
    static LIPS: OnceLock<Option<crate::lip_part::Outlines>> = OnceLock::new();
    LIPS.get_or_init(|| {
        crate::lip_part::Outlines::read(&folder().join("lip_outline.json"))
            .inspect_err(|why| warn!(target: "ui", %why, "the painted lips' outlines are not read, so the lip part takes our skin's paint as it lies"))
            .ok()
    })
    .as_ref()
}

/// The painted lips of the face that our head of `kit` wears, and the mean of every face's.
fn worn_lips(kit: &head_live::Kit) -> Option<(&'static crate::lip_part::Outline, &'static crate::lip_part::Outline)> {
    let all = painted_lips()?;
    Some((all.of(&head_live::paint::face(kit)), all.mean()))
}

/// Our skin's mesh `dressed` in the shape and with the skin weights of `head`.
fn skin_of(dressed: &MeshIr, head: &head_live::Built) -> Option<MeshIr> {
    let mut skin = dressed.clone();
    (skin.positions, skin.normals) = (head.skin.clone(), head.skin_normals.clone());
    let bound = skin.skin.as_mut()?;
    (bound.vertex_joints, bound.vertex_weights) = (head.joints.clone(), head.weights.clone());
    Some(skin)
}

/// The lip numbers the head's slider `values` of `kit` ask for (`head_live::lips`), with the numbers of `asked` over them.
fn wanted_lips(kit: &head_live::Kit, values: &[f32], asked: &serde_json::Value) -> serde_json::Value {
    let mut wanted = head_live::lips::of(&kit.meta, values).map_or(serde_json::Value::Null, crate::lip_part::wanted_of);
    if let (Some(wanted), Some(asked)) = (wanted.as_object_mut(), asked.as_object()) {
        wanted.extend(asked.clone());
    }
    if wanted.is_null() { asked.clone() } else { wanted }
}

/// The lip part of our skin's mesh `skin` on the head model `worn`, with the lips the slider `values` ask for: our skin's triangles to
/// keep, the part's mesh, and what both were built from. A picture can ask for other lip numbers with `KJK_VIEW_LIPS`, which names a
/// file of them.
/// While `KJK_HEAD_LIPS_OUT` names a file, our lips are found again on the kit's own head and kept there, which is how
/// `lips.json` is made.
fn lips_of(kit: &head_live::Kit, worn: &ModelIr, skin: &MeshIr, values: &[f32]) -> Result<(Vec<u32>, MeshIr, crate::lip_part::MouthShade, LipSource), String> {
    let read = |path: PathBuf| -> Result<serde_json::Value, String> {
        serde_json::from_slice(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))
    };
    let landmarks = read(folder().join("rig_lips.json"))?;
    let asked = match std::env::var_os("KJK_VIEW_LIPS") {
        Some(numbers) => read(numbers.into())?,
        None => serde_json::Value::Null,
    };
    let out = std::env::var_os("KJK_HEAD_LIPS_OUT").map(PathBuf::from);
    let lips = match kept_lips().filter(|_| out.is_none()) {
        Some(lips) => lips,
        None => {
            let own = skin_of(skin, &built(kit, &kit.meta.values())).ok_or("our skin follows no bones")?;
            let lips = crate::lip_part::our_lips(worn, &own, &landmarks, painted_lips().map(crate::lip_part::Outlines::mean))?;
            if let Some(out) = out {
                lips.write(&out)?;
            }
            Arc::new(lips)
        }
    };
    let started = Instant::now();
    let (kept, patch, shade) = crate::lip_part::on_our_head(worn, skin, &landmarks, &wanted_lips(kit, values, &asked), &lips, worn_lips(kit))?;
    debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, "our head's lip part built");
    Ok((kept, patch, shade, (ModelIr { meshes: Vec::new(), animations: Vec::new(), ..worn.clone() }, skin.clone(), landmarks, asked, lips)))
}

/// The lip part of the designer's head of `kit` in the shape `head`, with the lips the slider `values` ask for: our skin's triangles
/// to keep and the part's mesh.
fn lip_part_of(kit: &head_live::Kit, head: &head_live::Built, values: &[f32]) -> Option<(Vec<u32>, MeshIr, crate::lip_part::MouthShade)> {
    let source = LIP_SOURCE.lock().ok()?;
    let (model, dressed, landmarks, asked, lips) = source.as_ref()?;
    let skin = skin_of(dressed, head)?;
    let started = Instant::now();
    let built = crate::lip_part::on_our_head(model, &skin, landmarks, &wanted_lips(kit, values, asked), lips, worn_lips(kit)).inspect_err(|why| warn!(target: "ui", %why, "the lip part is not built")).ok();
    debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, "our head's lip part built again");
    built
}

/// The colours that darken the inside of our heads' mouths (`lip_part::MouthShade`), under the name of the picture of the mesh
/// they belong to: a head's skin, or its lip part.
static MOUTH_SHADES: std::sync::Mutex<BTreeMap<String, Arc<Vec<[f32; 4]>>>> = std::sync::Mutex::new(BTreeMap::new());

/// The colours of the vertices of the mesh of our head that wears the picture `texture`, when it is a skin or a lip part.
pub fn mouth_shade(texture: &str) -> Option<Arc<Vec<[f32; 4]>>> {
    MOUTH_SHADES.lock().ok()?.get(texture).cloned()
}

/// Whether `texture` is the name of our head's lash's strands' picture.
pub fn is_lash(texture: &str) -> bool {
    kind_of(texture).is_some_and(|(kind, _)| kind == LASH)
}

/// The mesh `part` of a model as our head's, when it is one of `put_on`'s
/// or `put_on_baked`'s, hung from the model whose root node is `model`.
pub fn part_of(part: &MeshIr, model: Option<Entity>) -> Option<OurHeadPart> {
    let (kind, key) = kind_of(part.texture.as_deref()?)?;
    let kind = match kind {
        "skin" => Kind::Skin,
        "eyes" => Kind::Eyes,
        "lids" => Kind::Lids,
        LASH => Kind::Lash,
        SKIRT => Kind::Skirt,
        TEETH => Kind::Teeth,
        TONGUE => Kind::Tongue,
        PATCH => Kind::Patch,
        _ => return None,
    };
    Some(OurHeadPart {
        kind,
        shown: None,
        band: None,
        normals: None,
        closed: [0.0; 2],
        model,
        baked: key.is_some(),
    })
}

/// A kit our heads are built from, with its face rig and its meshes at its own values.
struct Started {
    kit: head_live::Kit,
    rig: Option<head_live::rig::FaceRig>,
    meshes: OnceLock<Result<Vec<head_live::HeadMesh>, String>>,
}

/// The kit in `folder()` and its face rig, read once.
fn shipped() -> Option<&'static Started> {
    static SHIPPED: OnceLock<Option<Started>> = OnceLock::new();
    SHIPPED
        .get_or_init(|| {
            let kit = head_live::Kit::read(&folder())
                .inspect_err(|why| warn!(target: "ui", %why, "our head's kit is not read, so its sliders do not move it"))
                .ok()?;
            let rig = head_live::rig::FaceRig::read(&folder(), &kit)
                .inspect_err(|why| warn!(target: "ui", %why, "our head's face rig is not read, so its face bones stay KOTOR's"))
                .ok();
            Some(Started { kit, rig, meshes: OnceLock::new() })
        })
        .as_ref()
}

/// The table of starting heads in `folder()`, read once.
fn table() -> Option<&'static head_live::starting::Table> {
    static TABLE: OnceLock<Option<head_live::starting::Table>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            head_live::starting::Table::read(&folder())
                .inspect_err(|why| warn!(target: "ui", %why, "the starting heads are not read, so every head starts from the shipped kit's"))
                .ok()
        })
        .as_ref()
}

/// The kit of the starting head `head` (`head_live::starting`), made the first time it is asked for and kept, or the shipped kit for
/// a head the table does not have, such as the shipped kit's own or none.
fn started(head: &str) -> Option<&'static Started> {
    let own = shipped()?;
    let Some((table, start)) = table().and_then(|table| Some((table, table.head(head)?))) else {
        return Some(own);
    };
    static STARTED: Mutex<BTreeMap<String, &'static Started>> = Mutex::new(BTreeMap::new());
    let mut made = STARTED.lock().ok()?;
    if let Some(started) = made.get(&start.head) {
        return Some(started);
    }
    let begun = Instant::now();
    let kit = own.kit.starting(table, start).inspect_err(|why| warn!(target: "ui", %why, "a starting head's kit is not made, so it shows the shipped kit's")).ok()?;
    let rig = own.rig.as_ref().map(|rig| rig.for_kit(&kit));
    info!(target: "ui", head = %start.head, female = start.female, ms = begun.elapsed().as_secs_f64() * 1000.0, "a starting head's kit made");
    let started: &'static Started = Box::leak(Box::new(Started { kit, rig, meshes: OnceLock::new() }));
    made.insert(start.head.clone(), started);
    Some(started)
}

/// The shipped kit.
pub(crate) fn kit() -> Option<&'static head_live::Kit> {
    shipped().map(|own| &own.kit)
}

/// The kit of the starting head `head` (`started`).
pub(crate) fn kit_of(head: &str) -> Option<&'static head_live::Kit> {
    started(head).map(|started| &started.kit)
}

/// The starting head of the KOTOR player portrait `portrait`, or the shipped kit's own head when the portrait has no fitted head.
pub fn head_of_portrait(portrait: &str) -> String {
    (table().and_then(|table| table.of_portrait(portrait)).map(|start| start.head.clone()))
        .or_else(|| kit().map(|kit| kit.meta.head.clone()))
        .unwrap_or_default()
}

/// The meshes of the kit of `head` at its own values (`head_live::Kit::meshes`), and the teeth and the tongue of the head built at
/// those values with its face rig, built once: each view the designer asks for puts them on.
fn kit_meshes(head: &str) -> Result<Vec<head_live::HeadMesh>, String> {
    let started = started(head).ok_or("our head's kit is not read".to_string())?;
    started
        .meshes
        .get_or_init(|| {
            let kit = &started.kit;
            let mut meshes = kit.meshes()?;
            if started.rig.is_some() {
                let rigged = kit.meshes_of(built(kit, &kit.meta.values()))?;
                meshes.extend(
                    (rigged.into_iter())
                        .filter(|mesh| matches!(mesh.name, "teeth" | "tongue")),
                );
            }
            Ok(meshes)
        })
        .clone()
}

/// Our head built from `kit` at slider values `values`, with the kit's face rig when it reads (`face_rig_of`).
pub(crate) fn built(kit: &head_live::Kit, values: &[f32]) -> head_live::Built {
    match face_rig_of(&kit.meta.head) {
        Some(rig) => kit.build_rigged(values, rig),
        None => kit.build(values),
    }
}

/// The face rig of the kit of the starting head `head`.
pub(crate) fn face_rig_of(head: &str) -> Option<&'static head_live::rig::FaceRig> {
    started(head)?.rig.as_ref()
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
    /// Whether it wears a cached head (`OurHeadPart::baked`).
    baked: bool,
    /// How the headgear on its hook fits its shape (`headgear_fit`).
    pub gear: Option<crate::headgear_fit::Gear>,
}

/// `placed`'s nodes as our head's model, when its meshes are ours.
pub fn model_of(placed: &Placed, nodes: &[Entity]) -> Option<OurHeadModel> {
    let parts: Vec<OurHeadPart> = (placed.ir.meshes.iter())
        .filter_map(|mesh| part_of(mesh, None))
        .collect();
    let skin = (placed.ir.meshes.iter())
        .find(|mesh| part_of(mesh, None).is_some_and(|part| part.kind == Kind::Skin))
        .map(|mesh| {
            let points = |list: &[[f32; 3]]| list.iter().map(|p| Vec3::from_array(*p)).collect();
            (points(&mesh.positions), points(&mesh.normals))
        });
    (!parts.is_empty()).then(|| OurHeadModel {
        gear: crate::headgear_fit::gear_of(&placed.ir, skin),
        baked: parts.iter().any(|part| part.baked),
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
    /// The entity of its node `node`.
    pub fn node(&self, node: Option<usize>) -> Option<Entity> {
        self.nodes.get(node?).copied()
    }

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

/// A paint done on the paint's thread: its pictures, how long it took,
/// and the number of the ask it answers.
struct Painted {
    pictures: head_live::paint::Painted,
    ms: f64,
    ask: u64,
}

/// An ask of the paint's thread: its number, the starting head whose kit
/// paints it (`kit_of`), the slider values and the hair.
type Ask = (u64, String, Vec<f32>, Hair);

/// The paint's thread: where to ask it for a paint, what it answers, the
/// values last asked for, and the number of the last ask. Each ask takes
/// the next number.
#[derive(Resource)]
pub struct Repaint {
    ask: Sender<Ask>,
    answers: Mutex<Receiver<Painted>>,
    /// The starting head, the slider values and the hair last asked for.
    asked: Option<(String, Vec<f32>, Hair)>,
    asks: u64,
    shown: Mutex<Option<ShownSkin>>,
    /// The number of the ask whose paint is on our head, and how many
    /// render frames had been drawn (`warmup::Compiled::frames`) when its
    /// pictures were last put on.
    put_on: Option<(u64, u64)>,
    /// Whether a head the view has just put on waits for the last paint's
    /// pictures (`follow`).
    dress: bool,
    /// The head last built, its starting head and the slider values it was
    /// built at, which a head the view puts on again at those values takes
    /// without a build.
    built: Option<(String, Vec<f32>, std::sync::Arc<head_live::Built>)>,
    /// The kind of teeth the designer's look asks for (`head_live::skin_look::TEETH`), and the kind our head wears, None until it is
    /// known.
    teeth: usize,
    teeth_shown: Option<usize>,
}

/// The designer's hair colour (`head_live::hair_colour::HAIR_COLOURS`), its
/// hair groups, as the JSON of `head_live::HAIR_GROUPS`, empty to keep the
/// kit's own, and the look of its painted skin, None to keep the kit's own.
pub type Hair = (usize, String, Option<head_live::skin_look::SkinLook>);

/// The last paint put on our head: the skin, and its Classic lighting
/// version when the paint made one, so the skin can follow a change of the
/// lighting option, the eyeballs and the skin's maps, so a head the view
/// puts on again can wear them at once, and the ask it answered.
struct ShownSkin {
    skin: Image,
    classic: Option<Image>,
    classic_on: bool,
    eyes: Image,
    zones: Handle<Image>,
    thin: Handle<Image>,
    ask: u64,
}

/// The look `hair` as the paint takes it: without the teeth, which `repainted` puts on without a paint.
fn painted_look(hair: &Hair) -> Hair {
    let mut painted = hair.clone();
    if let Some(look) = painted.2.as_mut() {
        look.teeth = 0;
    }
    painted
}

/// The kind of teeth the designer's look `hair` asks for, or the one `KJK_VIEW_TEETH` names by its place in
/// `head_live::skin_look::TEETH`, for a test picture.
fn teeth_of(hair: &Hair) -> usize {
    std::env::var("KJK_VIEW_TEETH").ok().and_then(|kind| kind.parse().ok()).unwrap_or_else(|| hair.2.as_ref().map_or(0, |look| look.teeth))
}

impl Default for Repaint {
    fn default() -> Repaint {
        let (ask, asks) = channel::<Ask>();
        let (answer, answers) = channel();
        std::thread::Builder::new()
            .name("our head's paint".into())
            .spawn(move || paint_thread(&asks, &answer))
            .expect("the paint's thread");
        Repaint {
            ask,
            answers: Mutex::new(answers),
            asked: None,
            asks: 0,
            shown: Mutex::new(None),
            put_on: None,
            dress: false,
            built: None,
            teeth: 0,
            teeth_shown: None,
        }
    }
}

impl Repaint {
    /// Asks the paint's thread to paint the head of the starting head
    /// `head` at `values`, with `hair`.
    fn send(&mut self, head: &str, values: &[f32], hair: &Hair) {
        self.asks += 1;
        self.asked = Some((head.to_string(), values.to_vec(), hair.clone()));
        let _ = self.ask.send((self.asks, head.to_string(), values.to_vec(), hair.clone()));
    }

    /// Whether the last ask was of `head`, `values` and `hair`.
    fn asked_for(&self, head: &str, values: &[f32], hair: &Hair) -> bool {
        self.asked.as_ref().is_some_and(|(k, v, h)| k == head && v.as_slice() == values && h == hair)
    }

    /// Paints a head the view has just put on, which wears the kit's
    /// pictures. When the last ask was of `head`, `values` and `hair`, the
    /// head wears its paint, at once when it has come (`repainted`), else
    /// when it comes. Otherwise this asks for a paint.
    fn dress_new(&mut self, head: &str, values: &[f32], hair: &Hair) {
        // a head the view puts on wears the default teeth (`dress`)
        self.teeth_shown = Some(0);
        self.teeth = teeth_of(hair);
        let hair = &painted_look(hair);
        if !self.asked_for(head, values, hair) {
            self.send(head, values, hair);
            return;
        }
        let asks = self.asks;
        self.dress = (self.shown.get_mut().ok())
            .and_then(|shown| shown.as_ref())
            .is_some_and(|shown| shown.ask == asks);
    }

    /// Asks for a paint when `head`, `values` or `hair` differ from the
    /// last ask.
    fn follow(&mut self, head: &str, values: &[f32], hair: &Hair) {
        self.teeth = teeth_of(hair);
        let hair = &painted_look(hair);
        if !self.asked_for(head, values, hair) {
            self.send(head, values, hair);
        }
    }

    /// Asks for the head at the values last asked for to be painted again,
    /// as the head's test settings have changed
    /// (`head_live::paint::settings`).
    pub fn again(&mut self) {
        if let Some((head, values, hair)) = self.asked.clone() {
            self.send(&head, &values, &hair);
        }
    }

    /// Whether the paint of the last ask is on our head and has been drawn:
    /// two render frames have ended since its pictures were put on, so the
    /// render frame that took them has ended too, and no pipeline is left
    /// to compile, such as the skin's after a change of its shader's
    /// settings.
    pub fn drawn(&self, compiled: &crate::warmup::Compiled) -> bool {
        self.put_on.is_some_and(|(ask, frames)| {
            ask == self.asks && compiled.frames() >= frames + 2 && compiled.quiet_now()
        })
    }
}

/// The designer's last paint, with the starting head, the slider values and the hair it was painted for, so that its Accept bakes
/// the head it shows (`designer_paint`).
static LAST_PAINT: Mutex<Option<(String, Vec<f32>, Hair, head_live::paint::Painted)>> = Mutex::new(None);

/// The designer's last paint, when it was painted for `record`'s head: its starting head, its sliders, its hair colour and its hair
/// groups, and the paint controls at the starting head's own values, as the designer's paint sets none, and its skin's look.
pub(crate) fn designer_paint(record: &head_live::record::Record) -> Option<head_live::paint::Painted> {
    let kit = kit_of(&record.head)?;
    let last = LAST_PAINT.lock().ok()?.take()?;
    let (head, values, (colour, groups, look), painted) = &last;
    let hair = serde_json::from_str::<serde_json::Value>(groups).unwrap_or(serde_json::Value::Null);
    let same = kit_of(head).is_some_and(|painted_by| std::ptr::eq(painted_by, kit))
        && *values == record.values(&kit.meta)
        && record.hair_colour() == Some(*colour)
        && (groups.is_empty() || hair == record.hair)
        && record.paint().all(|(id, value)| kit.meta.paint.iter().any(|(own, v)| own == id && *v == value))
        && look.as_ref().is_none_or(|look| *look == head_live::skin_look::SkinLook { teeth: 0, ..head_live::skin_look::SkinLook::of_record(record, &kit.meta) });
    same.then(|| painted.clone())
}

/// The designer's last paint let go, once the designer's view is gone.
pub(crate) fn forget_designer_paint() {
    if let Ok(mut last) = LAST_PAINT.lock() {
        *last = None;
    }
}

/// Paints each shape asked for, the last of those waiting, until kjk ends.
/// The painter is made at the first ask, and made again for the kit of
/// each other starting head asked for.
fn paint_thread(asks: &Receiver<Ask>, answer: &Sender<Painted>) {
    let mut painter: Option<(&'static head_live::Kit, head_live::paint::Painter)> = None;
    let mut groups = String::new();
    while let Ok((mut ask, mut head, mut values, mut hair)) = asks.recv() {
        while let Ok(newer) = asks.try_recv() {
            (ask, head, values, hair) = newer;
        }
        let Some(kit) = kit_of(&head) else {
            continue;
        };
        if painter.as_ref().is_none_or(|(painting, _)| !std::ptr::eq(*painting, kit)) {
            groups.clear();
            painter = head_live::paint::Painter::new(kit, &folder())
                .inspect_err(|why| warn!(target: "ui", %why, "our head's paint is not made, so it keeps its first paint"))
                .ok()
                .map(|made| (kit, made));
        }
        let Some((_, painter)) = painter.as_mut() else {
            continue;
        };
        let started = Instant::now();
        painter.set_hair_colour(Some(hair.0));
        painter.set_skin_look(hair.2.as_ref());
        if !hair.1.is_empty() && hair.1 != groups && painter.set_hair_groups_json(&hair.1) {
            groups = hair.1.clone();
        }
        let pictures = painter.paint(kit, kit.world(&values));
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        if let Ok(mut last) = LAST_PAINT.lock() {
            *last = Some((head, values, hair, pictures.clone()));
        }
        if answer.send(Painted { pictures, ms, ask }).is_err() {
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
/// new shape. A head the view has just put on wears the kit's pictures, so
/// it takes the paint of the values last painted again (`dress_new`).
pub fn follow(
    head_of: &str,
    wanted: Option<&[f32]>,
    hair: &Hair,
    (parts, models, transforms): (
        &mut Query<Parts>,
        &mut Query<(&mut OurHeadModel, Option<&mut Animator>)>,
        &mut Query<&mut Transform>,
    ),
    (meshes, binds): (&mut Assets<Mesh>, &mut Assets<SkinnedMeshInverseBindposes>),
    repaint: &mut Repaint,
) {
    let (Some(wanted), Some(kit)) = (wanted, kit_of(head_of)) else {
        return;
    };
    if parts
        .iter()
        .all(|(_, _, part, _)| part.baked || part.shown.as_deref() == Some(wanted))
    {
        repaint.follow(head_of, wanted, hair);
        return;
    }
    let new = (parts.iter()).any(|(_, _, part, _)| !part.baked && part.shown.is_none());
    let head = match repaint.built.as_ref().filter(|(built_of, values, _)| built_of == head_of && values.as_slice() == wanted) {
        Some((_, _, head)) => head.clone(),
        None => {
            let started = Instant::now();
            let head = std::sync::Arc::new(built(kit, wanted));
            debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, "our head built again");
            repaint.built = Some((head_of.to_string(), wanted.to_vec(), head.clone()));
            head
        }
    };
    let mut worlds: Vec<(Entity, Mat4)> = Vec::new();
    if let Some(bones) = &head.bones {
        let places: Vec<(String, Vec3)> = (kit.meta.bones.iter().zip(bones))
            .map(|(name, place)| (name.to_ascii_lowercase(), Vec3::from_array(*place)))
            .filter(|(name, _)| placed_by_rig(name))
            .collect();
        for (mut model, mut animator) in models.iter_mut().filter(|(model, _)| !model.baked) {
            let (locals, model_worlds) = model.placed(&places);
            let brow = places.iter().find(|(name, _)| name == "f_mdbrw_g").map(|(_, place)| *place);
            if let (Some(gear), Some(brow)) = (model.gear.as_mut(), brow) {
                gear.shape = Some(crate::headgear_fit::Shape {
                    skin: head.skin.iter().map(|p| Vec3::from_array(*p)).collect(),
                    normals: head.skin_normals.iter().map(|n| Vec3::from_array(*n)).collect(),
                    brow,
                    parent: gear.parent.and_then(|p| model_worlds.get(p).copied()).unwrap_or(Mat4::IDENTITY),
                });
                gear.fitted = false;
            }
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
    let lips = (parts.iter().any(|(_, _, part, _)| part.kind == Kind::Patch)).then(|| lip_part_of(kit, &head, wanted)).flatten();
    for (mesh, _, mut part, skinned) in parts.iter_mut() {
        if part.baked || part.shown.as_deref() == Some(wanted) {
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
            Kind::Teeth | Kind::Tongue => {
                mouth_part(&head, part.kind).map_or(Vec::new(), |p| p.positions.clone())
            }
            Kind::Patch => {
                if let Some((_, patch, shade)) = &lips {
                    let n = patch.positions.len();
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, VertexAttributeValues::Float32x3(patch.positions.clone()));
                    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, VertexAttributeValues::Float32x3(patch.normals.clone()));
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, VertexAttributeValues::Float32x2(patch.uv1.clone()));
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0f32; 2]; n]);
                    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shade.patch.clone());
                    if let Some(bound) = &patch.skin {
                        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(bound.vertex_joints.clone()));
                        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, bound.vertex_weights.clone());
                    }
                    mesh.insert_indices(bevy::mesh::Indices::U32(patch.indices.clone()));
                    let _ = mesh.generate_skinned_mesh_bounds();
                }
                part.shown = Some(wanted.to_vec());
                continue;
            }
        };
        let lashed = match part.kind {
            Kind::Lash => head.lash.as_ref(),
            Kind::Skirt => head.skirt.as_ref(),
            _ => None,
        };
        // The shape sets how many vertices a lash band has, so the band is
        // drawn anew when their count changes.
        if let Some((band, _, _)) = lashed
            && mesh.count_vertices() != positions.len()
        {
            let n = positions.len();
            let uv: Vec<[f32; 2]> = band.uv.iter().map(|c| [c[0], 1.0 - c[1]]).collect();
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0f32; 2]; n]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; n]);
            mesh.insert_indices(bevy::mesh::Indices::U32(band.triangles.clone()));
        }
        if mesh.count_vertices() != positions.len() && lashed.is_none() {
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
        if let Some(p) = mouth_part(&head, part.kind) {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                VertexAttributeValues::Float32x3(p.normals.clone()),
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, p.weights.clone());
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
            if let Some((kept, _, shade)) = &lips {
                mesh.insert_indices(bevy::mesh::Indices::U32(kept.clone()));
                if shade.skin.len() == mesh.count_vertices() {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shade.skin.clone());
                }
            }
        }
        let _ = mesh.generate_skinned_mesh_bounds();
        part.shown = Some(wanted.to_vec());
    }
    if new {
        repaint.dress_new(head_of, wanted, hair);
    } else {
        repaint.follow(head_of, wanted, hair);
    }
}

/// The teeth or the tongue of `head`, when `kind` is one of them and the
/// head has them.
fn mouth_part(head: &head_live::Built, kind: Kind) -> Option<&head_live::mouth::MouthPart> {
    let mouth = head.mouth.as_ref()?;
    match kind {
        Kind::Teeth => Some(&mouth.teeth),
        Kind::Tongue => mouth.tongue.as_ref(),
        _ => None,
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
    let mut each: Vec<(Option<Entity>, [f32; 2])> = Vec::new();
    for model in models.iter() {
        let mut shares = [0.0f32; 2];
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
            shares[e] =
                (rest.inverse() * transform.rotation).angle_between(Quat::IDENTITY) / closing;
        }
        each.push((model.nodes.first().copied(), shares));
    }
    for (mesh, _, mut part, _) in parts.iter_mut() {
        let Some(&(_, shares)) = (each.iter())
            .find(|(root, _)| part.model.is_some() && *root == part.model)
            .or(each.first())
        else {
            continue;
        };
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
    repaint: &mut Repaint,
    parts: &Query<Parts>,
    materials: &mut Assets<crate::material::OdysseyMaterial>,
    images: &mut Assets<Image>,
    frames: u64,
) {
    // the teeth the designer's look asks for, from their picture file in the kit's folder
    if repaint.teeth_shown.is_some_and(|shown| shown != repaint.teeth) {
        let file = head_live::skin_look::teeth_picture(repaint.teeth);
        match picture(&folder().join(&file)) {
            Ok(teeth) => {
                let teeth = crate::scene::upload(&teeth);
                for (_, material, _, _) in parts.iter().filter(|(_, _, part, _)| !part.baked && part.kind == Kind::Teeth) {
                    if let Some(base) = materials.get(&material.0).and_then(|m| m.base.clone()) {
                        let _ = images.insert(&base, teeth.clone());
                    }
                }
            }
            Err(why) => warn!(target: "ui", %why, file, "the teeth's picture is not read"),
        }
        repaint.teeth_shown = Some(repaint.teeth);
    }
    let (Ok(answers), Ok(shown)) = (repaint.answers.get_mut(), repaint.shown.get_mut()) else {
        return;
    };
    let classic_now = !crate::rolloff::enhanced_in_shaders();
    let Some(painted) = answers.try_iter().last() else {
        if repaint.dress
            && let Some(shown) = shown.as_ref()
        {
            repaint.dress = false;
            let skin = match &shown.classic {
                Some(classic) if shown.classic_on => classic,
                _ => &shown.skin,
            };
            put_paint(parts, (materials, images), (skin, &shown.eyes), (&shown.zones, &shown.thin));
            repaint.put_on = Some((shown.ask, frames));
            return;
        }
        // Classic lighting takes the skin baked for it (`head_paint::classic`),
        // so a change of the lighting option puts the other skin on.
        if let Some(shown) = shown.as_mut()
            && let Some(classic) = &shown.classic
            && shown.classic_on != classic_now
        {
            shown.classic_on = classic_now;
            let skin = if classic_now { classic.clone() } else { shown.skin.clone() };
            for (_, material, part, _) in parts.iter().filter(|(_, _, part, _)| !part.baked) {
                if matches!(part.kind, Kind::Skin | Kind::Lids)
                    && let Some(base) = materials.get(&material.0).and_then(|m| m.base.clone())
                {
                    let _ = images.insert(&base, skin.clone());
                }
            }
            if let Some((_, at)) = repaint.put_on.as_mut() {
                *at = frames;
            }
        }
        return;
    };
    debug!(target: "ui", ms = painted.ms, "our head painted again");
    let ask = painted.ask;
    let size = head_live::paint::SIZE;
    let n = painted.pictures.eye_size;
    let skin_plain = crate::scene::upload(&texture(size, size, Arc::unwrap_or_clone(painted.pictures.skin)));
    let skin_classic =
        (painted.pictures.skin_classic).map(|rgba| crate::scene::upload(&texture(size, size, Arc::unwrap_or_clone(rgba))));
    let skin = match &skin_classic {
        Some(classic) if classic_now => classic.clone(),
        _ => skin_plain.clone(),
    };
    let eyes = crate::scene::upload(&texture(2 * n, n, Arc::unwrap_or_clone(painted.pictures.eyes)));
    let side = head_live::paint::ZONE_SIZE;
    let zones = images.add(crate::scene::upload(&texture(
        side,
        side,
        Arc::unwrap_or_clone(painted.pictures.zones),
    )));
    let thin = images.add(crate::scene::upload(&texture(
        side,
        side,
        Arc::unwrap_or_clone(painted.pictures.thin),
    )));
    repaint.put_on = Some((ask, frames));
    repaint.dress = false;
    put_paint(parts, (materials, images), (&skin, &eyes), (&zones, &thin));
    *shown = Some(ShownSkin {
        skin: skin_plain,
        classic: skin_classic,
        classic_on: classic_now,
        eyes,
        zones,
        thin,
        ask,
    });
}

/// A paint's pictures put on our head's meshes: each mesh's picture
/// replaced by the skin or the eyeballs, and the skin's material given the
/// zone map and thin skin's map.
fn put_paint(
    parts: &Query<Parts>,
    (materials, images): (&mut Assets<crate::material::OdysseyMaterial>, &mut Assets<Image>),
    (skin, eyes): (&Image, &Image),
    (zones, thin): (&Handle<Image>, &Handle<Image>),
) {
    for (_, material, part, _) in parts.iter().filter(|(_, _, part, _)| !part.baked) {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let Some(base) = material.base.clone() else {
            continue;
        };
        let picture = match part.kind {
            Kind::Eyes => eyes.clone(),
            Kind::Skin | Kind::Lids | Kind::Patch => skin.clone(),
            Kind::Lash | Kind::Skirt | Kind::Teeth | Kind::Tongue => continue,
        };
        let _ = images.insert(&base, picture);
        if matches!(part.kind, Kind::Skin | Kind::Patch) {
            material.lightmap = Some(zones.clone());
            material.sphere_envmap = Some(thin.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cached_head_names_its_own_pictures() {
        let skin = name_of("skin", Some("0123abcd"));
        assert!(is_skin(&skin));
        assert!(is_lash(&name_of(LASH, Some("0123abcd"))));
        assert_eq!(
            maps_of(&skin),
            Some(("kjkhead_zones@0123abcd".into(), "kjkhead_thin@0123abcd".into()))
        );
        assert_ne!(skin, name_of("skin", Some("ffff0000")));
        // The designer's head takes its maps from its paint, not by name.
        assert!(is_skin(&name_of("skin", None)));
        assert_eq!(maps_of(&name_of("skin", None)), None);
        assert_eq!(maps_of(&name_of("eyes", Some("0123abcd"))), None);
    }
}
