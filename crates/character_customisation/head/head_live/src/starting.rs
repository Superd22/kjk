//! The starting heads: the fitted KOTOR player heads the designer starts from (`skin_look::PAINTED_FACES`). A starting head is a base
//! chosen by its sex, plus its slider values and its paint's values.
//!
//! The head data holds one kit (`Kit`), exported for one head (`Meta::head`, Bastila on the woman's base). Its sliders' movements serve
//! every starting head. Each sex has a base mesh of its own: the woman's is the kit's own, and the man's was exported for one man
//! (`Table::man`).
//!
//! The table of starting heads is two files in the head data's folder:
//! - `TABLE` gives each head its sex, its slider values and its paint's values by id, and its hair groups with its fitted brow;
//! - `SHAPES` holds the man's base mesh, and each head's place on its KOTOR head model (`Kit::to_kotor`), its bones' places before the
//!   face rig moves them (`Kit::rig_base`), the ellipsoids of its eyeballs fitted to its eye openings (`eyeballs`), and the vertices of
//!   its base mesh that the neck's hold moved for it, so that the neck's end sits on its KOTOR head's ring (`kjk_head`'s `hold_neck`).
//!
//! The slider movements were faded toward the neck of the kit's own head, so a starting head's neck below the jaw line can lie up to
//! a few mm from where `kjk_head` puts it. The face, the eyeballs and the neck's end are where it puts them.
//!
//! The tool `starting_heads` writes the table from the heads `kjk_head` exports.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Arrays, Kit, Meta};

/// The table's values and its shapes, in the head data's folder.
pub const TABLE: &str = "starting_heads.json";
pub const SHAPES: &str = "starting_heads.bin";

/// A starting head: its sex, its values and its place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartingHead {
    /// The KOTOR head it is fitted to, such as `pmha01`.
    pub head: String,
    pub female: bool,
    /// Each slider's value by the slider's id. The lip sliders are left out: the head takes its KOTOR head's lips
    /// (`lips::PRESETS`).
    pub sliders: BTreeMap<String, f32>,
    /// Each paint control's value by the control's id (`Meta::paint`).
    pub paint: BTreeMap<String, f64>,
    /// Its hair groups with its brow fitted to its KOTOR head's, as `crate::HAIR_GROUPS` holds them, or null for none.
    #[serde(default)]
    pub hair: serde_json::Value,
    /// The move from viewer 2's frame into its KOTOR head model's space, a point's and a normal's (`Kit::to_kotor`).
    #[serde(skip)]
    pub to_kotor: [f32; 12],
    #[serde(skip)]
    pub normal_to_kotor: [f32; 9],
    /// Each bone's place and turn before the face rig moves it, seven numbers per bone (`Kit::rig_base`).
    #[serde(skip)]
    pub rig_base: Vec<f32>,
    /// The ellipsoids of its eyeballs in viewer 2's frame, "L" then "R", as `eyeballs::numbers` writes them.
    #[serde(skip)]
    pub eyeballs: [Vec<f64>; 2],
    /// The vertices of its base mesh that differ from its sex's base, each with its place: the neck held on its KOTOR head's ring.
    #[serde(skip)]
    pub neck: Vec<(u32, [f32; 3])>,
}

/// The table of starting heads.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Table {
    pub about: String,
    pub heads: Vec<StartingHead>,
    /// The man's base (`SHAPES`).
    #[serde(skip)]
    pub man: Base,
}

/// A base: the base mesh of a sex, as the kit exported for the head `head` holds it (`Kit::start`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Base {
    pub head: String,
    pub start: Vec<f32>,
}

impl Table {
    /// The table in the head data's folder `folder`.
    pub fn read(folder: &Path) -> Result<Table, String> {
        let path = folder.join(TABLE);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut table: Table = serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let a = Arrays::read(&folder.join(SHAPES))?;
        let name = String::from_utf8(a.u8s("man.head")?).map_err(|e| format!("{SHAPES}: {e}"))?;
        table.man = Base { head: name, start: a.f32s("man.start")? };
        for start in &mut table.heads {
            let h = &start.head;
            start.to_kotor = a.f32s(&format!("{h}.to_kotor"))?.try_into().map_err(|_| format!("{h}'s to_kotor is not 12 numbers"))?;
            start.normal_to_kotor = a.f32s(&format!("{h}.normal_to_kotor"))?.try_into().map_err(|_| format!("{h}'s normal_to_kotor is not 9 numbers"))?;
            start.rig_base = a.f32s(&format!("{h}.rig_base"))?;
            let balls = a.f64s(&format!("{h}.eyeballs"))?;
            let (left, right) = balls.split_at(balls.len() / 2);
            start.eyeballs = [left.to_vec(), right.to_vec()];
            let places = a.f32s(&format!("{h}.neck"))?;
            start.neck = a.u32s(&format!("{h}.neck_at"))?.into_iter().zip(places.as_chunks::<3>().0).map(|(v, p)| (v, *p)).collect();
        }
        Ok(table)
    }

    /// The starting head fitted to the KOTOR head `head`, such as `pmha01`.
    pub fn head(&self, head: &str) -> Option<&StartingHead> {
        self.heads.iter().find(|start| start.head.eq_ignore_ascii_case(head))
    }

    /// The starting head of the KOTOR player portrait `portrait`, such as `po_pmha1` (`lips::head_of_portrait`), when it has one.
    pub fn of_portrait(&self, portrait: &str) -> Option<&StartingHead> {
        self.head(&crate::lips::head_of_portrait(portrait))
    }

    /// Writes the table into the head data's folder `folder`: its values one line per field of each head, and its shapes.
    pub fn write(&self, folder: &Path) -> Result<(), String> {
        let line = |value: serde_json::Value| value.to_string();
        let heads: Vec<String> = (self.heads.iter())
            .map(|start| {
                let value = serde_json::to_value(start).map_err(|e| e.to_string())?;
                let fields: Vec<String> = (value.as_object().ok_or("a starting head is not an object")?.iter())
                    .map(|(key, value)| format!("      {}: {}", line(key.as_str().into()), line(value.clone())))
                    .collect();
                Ok(format!("    {{\n{}\n    }}", fields.join(",\n")))
            })
            .collect::<Result<_, String>>()?;
        let text = format!("{{\n  \"about\": {},\n  \"heads\": [\n{}\n  ]\n}}\n", line(self.about.as_str().into()), heads.join(",\n"));
        let path = folder.join(TABLE);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut a = Arrays::default();
        a.put_u8("man.head", self.man.head.as_bytes());
        a.put_f32("man.start", &self.man.start);
        for start in &self.heads {
            let h = &start.head;
            a.put_f32(&format!("{h}.to_kotor"), &start.to_kotor);
            a.put_f32(&format!("{h}.normal_to_kotor"), &start.normal_to_kotor);
            a.put_f32(&format!("{h}.rig_base"), &start.rig_base);
            a.put_f64(&format!("{h}.eyeballs"), &start.eyeballs.concat());
            a.put_u32(&format!("{h}.neck_at"), &start.neck.iter().map(|(v, _)| *v).collect::<Vec<_>>());
            a.put_f32(&format!("{h}.neck"), &start.neck.iter().flat_map(|(_, p)| *p).collect::<Vec<_>>());
        }
        a.write(&folder.join(SHAPES))
    }
}

impl Meta {
    /// The kit's words and numbers for the starting head `start`: its name, its slider values where it gives one, and its paint's
    /// values, in the kit's order of the paint's controls.
    pub fn starting(&self, start: &StartingHead) -> Meta {
        let mut meta = self.clone();
        meta.head = start.head.clone();
        for slider in &mut meta.sliders {
            if let Some(&value) = start.sliders.get(&slider.id) {
                slider.value = value;
            }
        }
        meta.paint = (self.paint.iter())
            .map(|(id, own)| (id.clone(), start.paint.get(id).copied().unwrap_or(*own)))
            .chain(start.paint.iter().filter(|(id, _)| !self.paint.iter().any(|(own, _)| own == *id)).map(|(id, v)| (id.clone(), *v)))
            .collect();
        meta
    }
}

impl Kit {
    /// The kit of the starting head `start` of `table`, made from this kit, which holds the woman's base. It shares this kit's
    /// movements.
    pub fn starting(&self, table: &Table, start: &StartingHead) -> Result<Kit, String> {
        let base = if start.female { &self.start } else { &table.man.start };
        if base.len() != self.start.len() {
            return Err(format!("the base of {} has {} vertices, the kit {}", start.head, base.len() / 3, self.start.len() / 3));
        }
        let [left, right] = [0, 1].map(|e| crate::eyeballs::ellipsoid(&start.eyeballs[e]));
        let ellipsoids = [left.ok_or(format!("{}'s left eyeball is not an ellipsoid", start.head))?, right.ok_or(format!("{}'s right eyeball is not an ellipsoid", start.head))?];
        let mut kit = self.clone();
        kit.start.clone_from(base);
        for &(v, place) in &start.neck {
            let at = 3 * v as usize;
            kit.start.get_mut(at..at + 3).ok_or(format!("{}'s neck moves vertex {v}, which the base lacks", start.head))?.copy_from_slice(&place);
        }
        kit.meta = self.meta.starting(start);
        (kit.to_kotor, kit.normal_to_kotor) = (start.to_kotor, start.normal_to_kotor);
        kit.rig_base.clone_from(&start.rig_base);
        let world = kit.world(&kit.meta.values());
        let centres = kit.eye_centres.clone().map(|ring| ring.into_iter().map(|v| v as usize).collect());
        let balls = crate::eyeballs::eyeballs(&ellipsoids, &world, &centres);
        kit.eyes = balls.points.iter().map(|p| kit.point(*p)).collect();
        kit.first_eye = balls.first;
        kit.eye_normals = balls.normals.iter().flat_map(|n| kit.normal(*n)).collect();
        kit.eye_uv = balls.uv;
        kit.eye_triangles = balls.triangles;
        kit.eyeball_centres = ellipsoids.iter().flat_map(|e| kit.point(e.centre)).collect();
        kit.eyeball_radii = ellipsoids.iter().flat_map(|e| e.radii.map(|r| r as f32)).collect();
        kit.own_eyes = [kit.eye(&world, 0), kit.eye(&world, 1)];
        Ok(kit)
    }
}
