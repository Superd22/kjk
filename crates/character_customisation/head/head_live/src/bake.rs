//! A bake: a head built from a record and painted, kept in a folder so that the game shows the same face after a release changes what
//! the sliders do (decisions of 2026-12-05 in Superd22/kjk issue 47). The cache of built heads holds one bake per record key
//! (`record::Record::key`).
//!
//! A bake's folder holds:
//! - `bake.json`: the bake's format version (`FORMAT`), the record it was built from, and the eyeballs' picture's size;
//! - `mesh.bin`: the built head (`Built`) as named arrays (`Arrays`), with the skin's shading zones and thin map;
//! - `skin.png` and `eyes.png`: the painted skin and eyeballs;
//! - `skin_classic.png`, the skin for Classic lighting, when the paint made one;
//! - `skin_dark<step>.png` and `skin_dark<step>_classic.png`, the skin at each of KOTOR's four dark steps of alignment (`DARK_STEPS`).
//!
//! The format version changes when the bake's contents change, for example when a new bone for lip sync or a new picture is added.
//! A bake of another format is not read, and the game builds the head again from its record. That is the one case where a face changes
//! on its own, so the format should change rarely.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::paint::{Painted, Painter, SIZE, ZONE_SIZE};
use crate::record::Record;
use crate::mouth::{Mouth, MouthPart};
use crate::{Arrays, Built, Kit, Lashed, lash::Band, lids::Lids};

/// The bake's format version. Version 2 added the teeth and the tongue, version 3 the tongue's places on its picture, and version 5
/// the tongue's body under its top.
pub const FORMAT: u32 = 5;

const ABOUT: &str = "bake.json";
const MESH: &str = "mesh.bin";
const SKIN: &str = "skin.png";
const EYES: &str = "eyes.png";
const SKIN_CLASSIC: &str = "skin_classic.png";

/// KOTOR's dark steps of alignment, from 1 to 4: the darker head textures the main character wears as their alignment falls
/// (`asset_odyssey::creature::Aligned::step`). Our head wears its skin painted at a Dark Side of a quarter per step.
pub const DARK_STEPS: u8 = 4;

/// The name of the skin's picture at dark step `step`, for Classic lighting when `classic`.
fn dark_name(step: u8, classic: bool) -> String {
    format!("skin_dark{step}{}.png", if classic { "_classic" } else { "" })
}

#[derive(Serialize, Deserialize)]
struct About {
    format: u32,
    record: Record,
    eye_size: u32,
}

/// A head built from a record, and its paint.
pub struct Bake {
    pub record: Record,
    pub built: Built,
    pub painted: Painted,
    /// The skin at each dark step from 1 to `DARK_STEPS`, and its Classic lighting skin when the paint made one. Empty on a bake read
    /// back, whose dark skins stay in their files (`dark_skin`).
    pub dark: Vec<(std::sync::Arc<Vec<u8>>, Option<std::sync::Arc<Vec<u8>>>)>,
}

impl Bake {
    /// The head `record` describes, built from `kit` with the face rig `rig` when there is one and painted by `painter`, with its skin at
    /// each dark step. The bake's record takes the kit's data version, which built it.
    pub fn build(record: &Record, kit: &Kit, rig: Option<&crate::rig::FaceRig>, painter: &mut Painter) -> Bake {
        let values = record.values(&kit.meta);
        let built = match rig {
            Some(rig) => kit.build_rigged(&values, rig),
            None => kit.build(&values),
        };
        Bake::dress(record, kit, painter);
        let painted = painter.paint(kit, built.world.clone());
        let dark = Bake::dark_skins(kit, &built, painter);
        let mut record = record.clone();
        record.data = kit.meta.version;
        Bake { record, built, painted, dark }
    }

    /// Sets `record`'s paint controls, hair groups, hair colour and skin look on `painter`.
    pub fn dress(record: &Record, kit: &Kit, painter: &mut Painter) {
        for (id, value) in record.paint() {
            painter.set_control(id, value);
        }
        if let Some(groups) = head_paint::hair_groups::HairGroups::from_json(&record.hair.to_string()) {
            painter.set_hair_groups(groups);
        }
        painter.set_hair_colour(record.hair_colour());
        painter.set_skin_look(Some(&crate::skin_look::SkinLook::of_record(record, &kit.meta)));
    }

    /// The skin of `built` at each dark step from 1 to `DARK_STEPS`, painted by `painter` as it is dressed (`dress`).
    pub fn dark_skins(kit: &Kit, built: &Built, painter: &mut Painter) -> Vec<(std::sync::Arc<Vec<u8>>, Option<std::sync::Arc<Vec<u8>>>)> {
        let dark = (1..=DARK_STEPS)
            .map(|step| {
                painter.set_dark_side(Some(f32::from(step) / f32::from(DARK_STEPS)));
                let painted = painter.paint(kit, built.world.clone());
                (painted.skin, painted.skin_classic)
            })
            .collect();
        painter.set_dark_side(None);
        dark
    }

    /// The skin of the bake in `folder` at dark step `step`, for Classic lighting when `classic`, as RGBA bytes. None at step 0, or when
    /// the bake has no such skin.
    pub fn dark_skin(folder: &Path, step: u8, classic: bool) -> Option<Vec<u8>> {
        (step > 0).then_some(())?;
        let picture = image::open(folder.join(dark_name(step.min(DARK_STEPS), classic))).ok()?.to_rgba8();
        (picture.width() == SIZE).then(|| picture.into_raw())
    }

    /// Writes the bake into `folder`, made if needed. The files go in under other names first and are renamed into place, the about
    /// file last, so a bake cut short by a crash has no about file and does not read.
    pub fn write(&self, folder: &Path) -> Result<(), String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let fresh = |name: &str| folder.join(format!(".{name}.new"));
        let mut arrays = Arrays::default();
        put_built(&mut arrays, &self.built);
        arrays.put_u8("zones", &self.painted.zones);
        arrays.put_u8("thin", &self.painted.thin);
        arrays.write(&fresh(MESH))?;
        let picture = |rgba: &[u8], width: u32, height: u32, name: &str| {
            image::RgbaImage::from_raw(width, height, rgba.to_vec())
                .ok_or(format!("{name}: {} bytes are not {width} by {height} texels", rgba.len()))?
                .save_with_format(fresh(name), image::ImageFormat::Png)
                .map_err(|e| format!("{name}: {e}"))
        };
        picture(&self.painted.skin, SIZE, SIZE, SKIN)?;
        let eye = self.painted.eye_size;
        picture(&self.painted.eyes, 2 * eye, eye, EYES)?;
        let _ = std::fs::remove_file(folder.join(SKIN_CLASSIC));
        let mut names = vec![MESH, SKIN, EYES];
        if let Some(classic) = &self.painted.skin_classic {
            picture(classic, SIZE, SIZE, SKIN_CLASSIC)?;
            names.push(SKIN_CLASSIC);
        }
        let dark_names: Vec<String> = (1..=DARK_STEPS).flat_map(|step| [dark_name(step, false), dark_name(step, true)]).collect();
        for name in &dark_names {
            let _ = std::fs::remove_file(folder.join(name));
        }
        let mut written = Vec::new();
        for ((skin, classic), step) in self.dark.iter().zip(1..) {
            let name = dark_name(step, false);
            picture(skin, SIZE, SIZE, &name)?;
            written.push(name);
            if let Some(classic) = classic {
                let name = dark_name(step, true);
                picture(classic, SIZE, SIZE, &name)?;
                written.push(name);
            }
        }
        names.extend(written.iter().map(String::as_str));
        let about = About { format: FORMAT, record: self.record.clone(), eye_size: eye };
        std::fs::write(fresh(ABOUT), serde_json::to_vec(&about).map_err(|e| e.to_string())?).map_err(|e| format!("{ABOUT}: {e}"))?;
        names.push(ABOUT);
        for name in names {
            std::fs::rename(fresh(name), folder.join(name)).map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(())
    }

    /// The bake in `folder`. Refused when it is missing, cut short, or of another format than this build's.
    pub fn read(folder: &Path) -> Result<Bake, String> {
        let about = Bake::about(folder)?;
        let arrays = Arrays::read(&folder.join(MESH))?;
        let built = get_built(&arrays)?;
        let rgba = |name: &str| -> Result<Vec<u8>, String> {
            Ok(image::open(folder.join(name)).map_err(|e| format!("{name}: {e}"))?.to_rgba8().into_raw())
        };
        let painted = Painted {
            skin: rgba(SKIN)?.into(),
            eyes: rgba(EYES)?.into(),
            eye_size: about.eye_size,
            zones: arrays.u8s("zones")?.into(),
            thin: arrays.u8s("thin")?.into(),
            skin_classic: folder.join(SKIN_CLASSIC).exists().then(|| rgba(SKIN_CLASSIC)).transpose()?.map(Into::into),
        };
        if painted.skin.len() != (SIZE * SIZE * 4) as usize || painted.zones.len() != (ZONE_SIZE * ZONE_SIZE * 4) as usize {
            return Err("the bake's pictures are not of this build's sizes".into());
        }
        Ok(Bake { record: about.record, built, painted, dark: Vec::new() })
    }

    /// The record of the bake in `folder`, without its mesh and pictures, when the bake is whole and of this build's format.
    pub fn record_in(folder: &Path) -> Result<Record, String> {
        Bake::about(folder).map(|about| about.record)
    }

    fn about(folder: &Path) -> Result<About, String> {
        let about: About = serde_json::from_slice(&std::fs::read(folder.join(ABOUT)).map_err(|e| format!("{ABOUT}: {e}"))?)
            .map_err(|e| format!("{ABOUT}: {e}"))?;
        if about.format != FORMAT {
            return Err(format!("the bake's format is {}, and this build reads {FORMAT}", about.format));
        }
        Ok(about)
    }
}

fn flat3(v: &[[f32; 3]]) -> Vec<f32> {
    v.iter().flatten().copied().collect()
}

fn triples(v: Vec<f32>) -> Vec<[f32; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

fn put_bones(a: &mut Arrays, name: &str, joints: &[[u16; 4]], weights: &[[f32; 4]]) {
    a.put_u32(&format!("{name}.joints"), &joints.iter().flatten().map(|&j| u32::from(j)).collect::<Vec<_>>());
    a.put_f32(&format!("{name}.weights"), &weights.iter().flatten().copied().collect::<Vec<_>>());
}

fn get_bones(a: &Arrays, name: &str) -> Result<(Vec<[u16; 4]>, Vec<[f32; 4]>), String> {
    let joints = a.u32s(&format!("{name}.joints"))?.as_chunks::<4>().0.iter().map(|j| j.map(|x| x as u16)).collect();
    let weights = a.f32s(&format!("{name}.weights"))?.as_chunks::<4>().0.to_vec();
    Ok((joints, weights))
}

fn put_band(a: &mut Arrays, name: &str, (band, joints, weights): &Lashed) {
    a.put_f32(&format!("{name}.positions"), &flat3(&band.positions));
    a.put_f32(&format!("{name}.normals"), &flat3(&band.normals));
    a.put_f32(&format!("{name}.uv"), &band.uv.iter().flatten().copied().collect::<Vec<_>>());
    a.put_u32(&format!("{name}.triangles"), &band.triangles);
    a.put_f32(&format!("{name}.lid_weights"), &band.lid_weights);
    a.put_f32(&format!("{name}.shut"), &flat3(&band.shut));
    a.put_u32(&format!("{name}.skin_at"), &band.skin_at.iter().map(|&v| v as u32).collect::<Vec<_>>());
    a.put_u32(&format!("{name}.first"), &[band.first as u32]);
    put_bones(a, name, joints, weights);
}

fn get_band(a: &Arrays, name: &str) -> Result<Option<Lashed>, String> {
    if !a.has(&format!("{name}.positions")) {
        return Ok(None);
    }
    let band = Band {
        positions: triples(a.f32s(&format!("{name}.positions"))?),
        normals: triples(a.f32s(&format!("{name}.normals"))?),
        uv: a.f32s(&format!("{name}.uv"))?.as_chunks::<2>().0.to_vec(),
        triangles: a.u32s(&format!("{name}.triangles"))?,
        lid_weights: a.f32s(&format!("{name}.lid_weights"))?,
        shut: triples(a.f32s(&format!("{name}.shut"))?),
        skin_at: a.u32s(&format!("{name}.skin_at"))?.into_iter().map(|v| v as usize).collect(),
        first: a.u32s(&format!("{name}.first"))?.first().copied().unwrap_or(0) as usize,
    };
    let (joints, weights) = get_bones(a, name)?;
    Ok(Some((band, joints, weights)))
}

fn put_part(a: &mut Arrays, name: &str, part: &MouthPart) {
    a.put_f32(&format!("{name}.positions"), &flat3(&part.positions));
    a.put_f32(&format!("{name}.normals"), &flat3(&part.normals));
    a.put_f32(&format!("{name}.uv"), &part.uv.iter().flatten().copied().collect::<Vec<_>>());
    a.put_u32(&format!("{name}.triangles"), &part.triangles);
    put_bones(a, name, &part.joints, &part.weights);
}

fn get_part(a: &Arrays, name: &str) -> Result<Option<MouthPart>, String> {
    if !a.has(&format!("{name}.positions")) {
        return Ok(None);
    }
    let (joints, weights) = get_bones(a, name)?;
    Ok(Some(MouthPart {
        positions: triples(a.f32s(&format!("{name}.positions"))?),
        normals: triples(a.f32s(&format!("{name}.normals"))?),
        uv: a.f32s(&format!("{name}.uv"))?.as_chunks::<2>().0.to_vec(),
        triangles: a.u32s(&format!("{name}.triangles"))?,
        joints,
        weights,
    }))
}

fn put_built(a: &mut Arrays, built: &Built) {
    a.put_f64("world", &built.world.iter().flatten().copied().collect::<Vec<_>>());
    a.put_f32("skin", &flat3(&built.skin));
    a.put_f32("skin_normals", &flat3(&built.skin_normals));
    for (eye, shut) in built.shut_normals.iter().enumerate() {
        a.put_u32(&format!("shut{eye}.at"), &shut.iter().map(|(at, _)| *at).collect::<Vec<_>>());
        a.put_f32(&format!("shut{eye}.normals"), &shut.iter().flat_map(|(_, n)| *n).collect::<Vec<_>>());
    }
    put_bones(a, "skin", &built.joints, &built.weights);
    a.put_f32("eyes", &flat3(&built.eyes));
    if let Some(bones) = &built.bones {
        a.put_f32("bones", &flat3(bones));
    }
    a.put_f32("key_scale", &[built.key_scale]);
    if let Some(lids) = &built.lids {
        a.put_f32("lids.positions", &flat3(&lids.positions));
        a.put_f32("lids.normals", &flat3(&lids.normals));
        a.put_u32("lids.triangles", &lids.triangles);
        a.put_u32("lids.first", &[lids.first as u32]);
        a.put_f32("lids.pivots", &flat3(&lids.pivots));
    }
    if let Some(lash) = &built.lash {
        put_band(a, "lash", lash);
    }
    if let Some(skirt) = &built.skirt {
        put_band(a, "skirt", skirt);
    }
    if let Some(mouth) = &built.mouth {
        put_part(a, "teeth", &mouth.teeth);
        if let Some(tongue) = &mouth.tongue {
            put_part(a, "tongue", tongue);
        }
    }
}

fn get_built(a: &Arrays) -> Result<Built, String> {
    let shut = |eye: usize| -> Result<Vec<(u32, [f32; 3])>, String> {
        let at = a.u32s(&format!("shut{eye}.at"))?;
        Ok(at.into_iter().zip(triples(a.f32s(&format!("shut{eye}.normals"))?)).collect())
    };
    let (joints, weights) = get_bones(a, "skin")?;
    let lids = if a.has("lids.positions") {
        let pivots = triples(a.f32s("lids.pivots")?);
        Some(Lids {
            positions: triples(a.f32s("lids.positions")?),
            normals: triples(a.f32s("lids.normals")?),
            triangles: a.u32s("lids.triangles")?,
            first: a.u32s("lids.first")?.first().copied().unwrap_or(0) as usize,
            pivots: [pivots.first().copied().unwrap_or_default(), pivots.get(1).copied().unwrap_or_default()],
        })
    } else {
        None
    };
    Ok(Built {
        world: a.f64s("world")?.as_chunks::<3>().0.to_vec(),
        skin: triples(a.f32s("skin")?),
        skin_normals: triples(a.f32s("skin_normals")?),
        shut_normals: [shut(0)?, shut(1)?],
        joints,
        weights,
        eyes: triples(a.f32s("eyes")?),
        bones: if a.has("bones") { Some(triples(a.f32s("bones")?)) } else { None },
        key_scale: a.f32s("key_scale")?.first().copied().unwrap_or(1.0),
        lids,
        lash: get_band(a, "lash")?,
        skirt: get_band(a, "skirt")?,
        mouth: get_part(a, "teeth")?.map(|teeth| -> Result<Mouth, String> { Ok(Mouth { teeth, tongue: get_part(a, "tongue")? }) }).transpose()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built() -> Built {
        let band = Band {
            positions: vec![[1.0, 2.0, 3.0]],
            normals: vec![[0.0, 0.0, 1.0]],
            uv: vec![[0.5, 0.25]],
            triangles: vec![0, 0, 0],
            lid_weights: vec![0.7],
            shut: vec![[0.0, -1.0, 0.0]],
            skin_at: vec![12],
            first: 1,
        };
        Built {
            world: vec![[0.1, 0.2, 0.3], [0.4, 0.5, 0.6]],
            skin: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
            skin_normals: vec![[0.0, 1.0, 0.0]; 2],
            shut_normals: [vec![(1, [0.0, 0.0, 1.0])], Vec::new()],
            joints: vec![[0, 1, 2, 3]; 2],
            weights: vec![[0.25; 4]; 2],
            eyes: vec![[9.0, 8.0, 7.0]],
            bones: Some(vec![[0.0; 3]; 3]),
            key_scale: 1.25,
            lids: Some(Lids { positions: vec![[1.0; 3]], normals: vec![[0.0, 1.0, 0.0]], triangles: vec![0, 0, 0], first: 1, pivots: [[1.0; 3], [2.0; 3]] }),
            lash: Some((band, vec![[4, 0, 0, 0]], vec![[1.0, 0.0, 0.0, 0.0]])),
            skirt: None,
            mouth: Some(Mouth {
                teeth: MouthPart {
                    positions: vec![[1.0, 2.0, 3.0]; 3],
                    normals: vec![[0.0, 0.0, 1.0]; 3],
                    uv: vec![[0.5, 1.0]; 3],
                    triangles: vec![0, 1, 2],
                    joints: vec![[3, 0, 0, 0]; 3],
                    weights: vec![[1.0, 0.0, 0.0, 0.0]; 3],
                },
                tongue: None,
            }),
        }
    }

    #[test]
    fn a_built_head_reads_back_as_written() {
        let mut first = Arrays::default();
        put_built(&mut first, &built());
        let read = get_built(&first).expect("the arrays read back");
        let mut second = Arrays::default();
        put_built(&mut second, &read);
        assert_eq!(first.0, second.0);
        assert!(read.skirt.is_none());
        assert_eq!(read.mouth.as_ref().map(|m| m.teeth.joints[0]), Some([3, 0, 0, 0]));
        assert!(read.mouth.as_ref().is_some_and(|m| m.tongue.is_none()));
        assert_eq!(read.lash.as_ref().map(|l| l.0.skin_at.clone()), Some(vec![12]));
        assert_eq!(read.key_scale, 1.25);
    }

    #[test]
    fn a_bake_of_another_format_is_not_read() {
        let folder = std::env::temp_dir().join(format!("kjk-bake-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let record = Record::decode(br#"{"format":1,"data":0,"female":false,"start":"","settings":{}}"#).expect("a record");
        let about = serde_json::json!({ "format": FORMAT + 1, "record": record, "eye_size": 4 });
        std::fs::write(folder.join(ABOUT), about.to_string()).expect("the about file");
        assert!(Bake::record_in(&folder).is_err());
        std::fs::remove_dir_all(&folder).ok();
    }
}
