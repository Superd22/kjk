//! The head record: what a character's head is made from, as a save keeps it (decisions of 2026-12-05 in Superd22/kjk issue 47).
//!
//! The record holds settings, not the finished head. It holds:
//! - two version numbers: the version of the record's format, and the version of the head data the head was built with
//!   (`Meta::version`), which the cache of built heads uses;
//! - the character's sex, which picks the shared base;
//! - the starting head the player began from, and the head data's starting head its values apply to (`crate::starting`);
//! - every setting as an id and a value: the kit's sliders by their ids (`Slider::id`), the paint's controls under `paint.`, and the
//!   designer's own choices under `look.`;
//! - the hair groups, as `head_paint::hair_groups::HairGroups` writes them, each group's slider values by id.
//!
//! A value whose id this build does not know stays in the record and is ignored, so a slider that a later release brings back finds its
//! value again. A slider whose meaning changes takes a new id, and the old value is then ignored like a removed slider's.
//!
//! The record is stored per seat in a save section (`sim::sections`) with the id `SECTION`, shared with every player. A build without
//! the designer skips the section, and the character shows the KOTOR head its appearance names: the starting head's.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Meta;

/// The record's format version.
pub const FORMAT: u32 = 1;

/// The id of the save section that holds a seat's head record.
pub const SECTION: &str = "kjk:head";

/// The prefix of a paint control's id among the settings.
pub const PAINT: &str = "paint.";

/// A character's head, as its settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// The record's format version (`FORMAT`).
    pub format: u32,
    /// The version of the head data the head was built with (`Meta::version`).
    pub data: u32,
    pub female: bool,
    /// The starting head the player began from: the KOTOR player portrait the design started from, such as `po_pmhc04`. The
    /// character's appearance and portrait come from it, so a build without the designer shows that KOTOR head.
    pub start: String,
    /// The starting head whose kit the settings apply to (`Meta::head`, `crate::starting`), such as `pmha01`, which picks the sex's base
    /// and the head's place. It is empty in a record made before the starting heads, whose head is built from the head data's own kit
    /// as it was then.
    #[serde(default)]
    pub head: String,
    /// Every setting by its id.
    pub settings: BTreeMap<String, f64>,
    /// The hair groups as `head_paint::hair_groups::HairGroups` writes them, or null for none.
    #[serde(default)]
    pub hair: serde_json::Value,
}

/// A record compares equal to itself: its values are never NaN.
impl Eq for Record {}

impl Record {
    /// The record of a head built from the kit `meta` at the kit's values `values` (one per slider, in the kit's order), with the
    /// paint controls `paint` and the designer's own settings `look`, both by id.
    pub fn of_kit(meta: &Meta, values: &[f32], look: &[(&str, f64)], female: bool, start: &str, hair: serde_json::Value) -> Record {
        let mut settings: BTreeMap<String, f64> = meta.sliders.iter().zip(values).map(|(s, v)| (s.id.clone(), f64::from(*v))).collect();
        settings.extend(meta.paint.iter().map(|(id, v)| (format!("{PAINT}{id}"), *v)));
        settings.extend(look.iter().map(|(id, v)| (id.to_string(), *v)));
        Record { format: FORMAT, data: meta.version, female, start: start.to_string(), head: meta.head.clone(), settings, hair }
    }

    /// The kit's values for this record, one per slider: the record's value by the slider's id, or the head's own value for a slider
    /// the record has none for.
    pub fn values(&self, meta: &Meta) -> Vec<f32> {
        meta.sliders.iter().map(|s| self.settings.get(&s.id).map_or(s.value, |v| *v as f32)).collect()
    }

    /// The designer's hair colour, a place in `crate::hair_colour::HAIR_COLOURS`, when the record has one.
    pub fn hair_colour(&self) -> Option<usize> {
        let k = *self.settings.get(crate::hair_colour::LOOK_ID)?;
        (k >= 0.0 && (k as usize) < crate::hair_colour::HAIR_COLOURS.len()).then_some(k as usize)
    }

    /// The paint controls the record sets, by their own ids.
    pub fn paint(&self) -> impl Iterator<Item = (&str, f64)> {
        self.settings.iter().filter_map(|(id, v)| Some((id.strip_prefix(PAINT)?, *v)))
    }

    /// The key of the head built from this record in the cache: a hash of everything the head is built from (the head data's version,
    /// the sex, the starting head, the kit's starting head when the record names one, the settings and the hair), as 32 hex digits. A
    /// record made before the starting heads keeps its key. The format's version is left out: it changes how the
    /// record is written, not the head. So are the portrait's settings (`portrait::PREFIX`): a new portrait keeps the head. Each
    /// setting is hashed at the precision of the sliders, which are `f32`. A record read back from its save section's JSON can differ
    /// in the last digit of an `f64`, and it keeps its key.
    pub fn key(&self) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.data.to_le_bytes());
        hasher.update(&[u8::from(self.female)]);
        hasher.update(&(self.start.len() as u64).to_le_bytes());
        hasher.update(self.start.as_bytes());
        if !self.head.is_empty() {
            hasher.update(&(self.head.len() as u64).to_le_bytes());
            hasher.update(self.head.as_bytes());
        }
        for (id, value) in self.settings.iter().filter(|(id, _)| !id.starts_with(crate::portrait::PREFIX)) {
            hasher.update(&(id.len() as u64).to_le_bytes());
            hasher.update(id.as_bytes());
            hasher.update(&(*value as f32).to_bits().to_le_bytes());
        }
        hasher.update(self.hair.to_string().as_bytes());
        hasher.finalize().to_hex()[..32].to_string()
    }

    /// The record as a save section's bytes: JSON, so that a later build reads it whatever fields it adds.
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("a record is JSON")
    }

    pub fn decode(bytes: &[u8]) -> Result<Record, String> {
        serde_json::from_slice(bytes).map_err(|e| format!("a head record: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Slider, Tab};

    fn slider(tab: &str, name: &str, value: f32) -> Slider {
        Slider { id: crate::id_of(tab, name), tab: tab.into(), name: name.into(), hint: String::new(), unit: String::new(), low: -1.0, high: 1.0, value }
    }

    fn meta(sliders: Vec<Slider>) -> Meta {
        Meta {
            head: "pmhc04".into(),
            set: "test".into(),
            tabs: vec![Tab { key: "mh_chin".into(), title: "Jaw and chin".into(), icon: String::new() }],
            sliders,
            paint: vec![("melanin".into(), 0.02)],
            bones: Vec::new(),
            bone_parents: Vec::new(),
            lids: None,
            lash: None,
            cards: None,
            lips: None,
            version: 7,
        }
    }

    #[test]
    fn a_record_read_back_keeps_its_key() {
        let made = Record::of_kit(&meta(vec![slider("mh_chin", "Width", 0.0)]), &[-0.211_339_71], &[], false, "po_pmhc04", serde_json::Value::Null);
        let mut read = Record::decode(&made.encode()).expect("the record reads back");
        assert_eq!(read.key(), made.key());
        // A value one step off in the last digit of its f64, as JSON can give it back, names the same head.
        let width = read.settings.get_mut("chin.width").expect("the width");
        *width = f64::from_bits(width.to_bits() + 1);
        assert_eq!(read.key(), made.key());
    }

    #[test]
    fn ids_come_from_the_tab_and_the_name() {
        assert_eq!(crate::id_of("mh_chin", "Neck: neck circ"), "chin.neck_neck_circ");
        assert_eq!(crate::id_of("nose", "Position (back / forward)"), "nose.position_back_forward");
        assert_eq!(crate::id_of("mh_eyes", "Size (left)"), "eyes.size_left");
    }

    #[test]
    fn values_follow_ids_not_places() {
        let before = meta(vec![slider("mh_chin", "Width", 0.0), slider("mh_chin", "Height", 0.0)]);
        let record = Record::of_kit(&before, &[0.25, -0.5], &[("look.skin_tone", 3.0)], false, "po_pmhc04", serde_json::Value::Null);
        assert_eq!(record.data, 7);
        assert_eq!(record.paint().collect::<Vec<_>>(), vec![("melanin", 0.02)]);
        // A later kit puts a new slider first, drops Width and keeps Height: Height keeps its value, the new slider takes the head's
        // own value, and Width's value stays in the record.
        let after = meta(vec![slider("mh_chin", "Cleft", 0.3), slider("mh_chin", "Height", 0.0)]);
        assert_eq!(record.values(&after), vec![0.3, -0.5]);
        let read = Record::decode(&record.encode()).expect("the record reads back");
        assert_eq!(read, record);
        assert_eq!(read.settings.get("chin.width"), Some(&0.25));
    }

    #[test]
    fn unknown_ids_and_fields_are_kept_or_skipped() {
        let text = br#"{"format":1,"data":3,"female":true,"start":"po_pfhc01","settings":{"chin.gone":0.5},"hair":null,"later":"a field a later build adds"}"#;
        let record = Record::decode(text).expect("a record with a field this build does not know");
        assert_eq!(record.settings.get("chin.gone"), Some(&0.5));
        assert_eq!(record.values(&meta(vec![slider("mh_chin", "Width", 0.1)])), vec![0.1]);
    }

    #[test]
    fn the_key_follows_what_builds_the_head() {
        let kit = meta(vec![slider("mh_chin", "Width", 0.0)]);
        let a = Record::of_kit(&kit, &[0.25], &[], false, "po_pmhc04", serde_json::Value::Null);
        let mut b = a.clone();
        b.format = 2;
        assert_eq!(a.key(), b.key(), "the format's version does not change the head");
        b.data = 8;
        assert_ne!(a.key(), b.key(), "new head data builds another head");
        let mut c = a.clone();
        c.settings.insert("chin.width".into(), 0.26);
        assert_ne!(a.key(), c.key());
        assert_eq!(a.key().len(), 32);
    }

    #[test]
    fn a_record_names_its_kits_head() {
        let made = Record::of_kit(&meta(vec![]), &[], &[], false, "po_pmhc04", serde_json::Value::Null);
        assert_eq!(made.head, "pmhc04");
        let text = br#"{"format":1,"data":3,"female":true,"start":"po_pfhc01","settings":{},"hair":null}"#;
        let older = Record::decode(text).expect("a record made before the starting heads");
        assert_eq!(older.head, "", "a record made before the starting heads names no kit's head");
        let mut named = older.clone();
        named.head = "pfhc02".into();
        assert_ne!(older.key(), named.key(), "the kit's head builds another head");
    }

    #[test]
    fn a_record_keeps_the_skin_look() {
        use crate::skin_look::{COMPLEXION_ID, LIPS_ID, SLIDER_IDS, SkinLook};
        let meta = meta(vec![]);
        let look = SkinLook { face: "f4".into(), lips: Some("m2".into()), hue: 120.0, colour: 0.75, age: 0.5, ..SkinLook::of_meta(&meta) };
        let mut kept = vec![(COMPLEXION_ID, 3.0), (LIPS_ID, 8.0)];
        kept.extend(SLIDER_IDS.iter().zip(look.sliders()).map(|(id, v)| (*id, f64::from(v))));
        let record = Record::of_kit(&meta, &[], &kept, false, "po_pmhc04", serde_json::Value::Null);
        assert_eq!(SkinLook::of_record(&record, &meta), look);
        let older = Record::of_kit(&meta, &[], &[("look.skin_tone", 3.0)], false, "po_pmhc04", serde_json::Value::Null);
        assert_eq!(SkinLook::of_record(&older, &meta), SkinLook::of_meta(&meta), "a record without a complexion keeps no look");
    }

    #[test]
    fn a_portrait_keeps_the_head_key() {
        let mut record = Record::of_kit(&meta(vec![]), &[], &[("look.skin_tone", 3.0)], false, "po_pmhc04", serde_json::Value::Null);
        let key = record.key();
        let file = crate::portrait::file_name(&record);
        crate::portrait::Choice { pose: 4, ..Default::default() }.write(&mut record);
        assert_eq!(record.key(), key);
        assert_ne!(crate::portrait::file_name(&record), file);
        assert_eq!(crate::portrait::Choice::of(&record).portrait(false, &record.start).pose.clip, "salute");
    }
}
