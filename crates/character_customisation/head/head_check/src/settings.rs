//! The slider settings the check tries on each base (issue 58, point 5): every slider at both ends with the others at neutral, every
//! pair of sliders within a feature at their ends, and a fixed batch of random mixes that is the same on every run.
//!
//! Neutral is the sex's base: 0 for a slider that moves the head, a new head's value for a lash slider, and the kit's own value for a
//! lip slider. A feature is a tab of the
//! panel (`head_live::Tab`).

use head_live::Kit;

/// One setting: what it is, the feature it belongs to, and a value per slider.
#[derive(Clone)]
pub struct Setting {
    pub label: String,
    pub feature: String,
    pub values: Vec<f32>,
}

/// The base's values: 0 for each slider that moves the head, a new head's value for each lash slider, and the kit's own lips.
pub fn neutral(kit: &Kit) -> Vec<f32> {
    let mut v = vec![0.0f32; kit.meta.sliders.len()];
    if let Some(first) = kit.meta.lash {
        for (k, s) in head_eyes::lash::SLIDERS.iter().enumerate() {
            v[first + k] = s.4 as f32;
        }
    }
    if let Some(first) = kit.meta.lips {
        for k in first..first + head_live::lips::SLIDERS.len() {
            v[k] = kit.meta.sliders[k].value;
        }
    }
    v
}

/// A small fixed random number generator, so that the random mixes are the same on every run and every machine.
pub struct Mixer(u64);

impl Mixer {
    pub fn new(seed: u64) -> Mixer {
        Mixer(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// A number from 0 to 1 (splitmix64).
    pub fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64
    }
}

/// What to try.
pub struct Plan {
    /// Only these features' sliders, or every feature when empty.
    pub features: Vec<String>,
    pub ends: bool,
    pub pairs: bool,
    /// How many random mixes of each feature's sliders, and how many of every slider at once.
    pub mixes: usize,
}

pub fn settings(kit: &Kit, plan: &Plan) -> Vec<Setting> {
    let base = neutral(kit);
    let sliders = &kit.meta.sliders;
    let wanted = |tab: &str| plan.features.is_empty() || plan.features.iter().any(|f| f == tab);
    let tabs: Vec<&str> = kit.meta.tabs.iter().map(|t| t.key.as_str()).filter(|t| wanted(t)).collect();
    let of = |tab: &str| (0..sliders.len()).filter(|&k| sliders[k].tab == tab).collect::<Vec<_>>();
    let end = |k: usize, high: bool| if high { sliders[k].high } else { sliders[k].low };
    let word = |high: bool| if high { "high" } else { "low" };
    let mut out = Vec::new();
    for tab in &tabs {
        let ks = of(tab);
        if plan.ends {
            for &k in &ks {
                for high in [false, true] {
                    let mut v = base.clone();
                    v[k] = end(k, high);
                    out.push(Setting { label: format!("{} at its {} end", sliders[k].name, word(high)), feature: tab.to_string(), values: v });
                }
            }
        }
        if plan.pairs {
            for (n, &a) in ks.iter().enumerate() {
                for &b in &ks[n + 1..] {
                    for (ha, hb) in [(false, false), (false, true), (true, false), (true, true)] {
                        let mut v = base.clone();
                        v[a] = end(a, ha);
                        v[b] = end(b, hb);
                        out.push(Setting {
                            label: format!("{} at its {} end and {} at its {} end", sliders[a].name, word(ha), sliders[b].name, word(hb)),
                            feature: tab.to_string(),
                            values: v,
                        });
                    }
                }
            }
        }
    }
    let mut mix = |name: &str, feature: &str, ks: &[usize], seed: u64, n: usize| {
        let mut r = Mixer::new(seed);
        for m in 0..n {
            let mut v = base.clone();
            for &k in ks {
                v[k] = sliders[k].low + (sliders[k].high - sliders[k].low) * r.draw() as f32;
            }
            out.push(Setting { label: format!("random mix {} of {name}", m + 1), feature: feature.to_string(), values: v });
        }
    };
    for tab in &tabs {
        let seed = tab.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        mix(&format!("the {tab} sliders"), tab, &of(tab), seed, plan.mixes);
    }
    if plan.features.is_empty() {
        mix("every slider", "all", &(0..sliders.len()).collect::<Vec<_>>(), 0, plan.mixes);
    }
    out
}

/// How far from neutral a gentle mix moves each slider, as a share of the distance to its end.
pub const GENTLE: f32 = 0.25;

/// `n` fixed random mixes of every slider within `GENTLE` of its range round neutral: the fine heads each detection must stay quiet
/// on.
pub fn gentle(kit: &Kit, n: usize) -> Vec<Setting> {
    let base = neutral(kit);
    let mut r = Mixer::new(99);
    (0..n)
        .map(|m| {
            let values = (kit.meta.sliders.iter().zip(&base))
                .map(|(s, &b)| {
                    let t = r.draw() as f32 * 2.0 - 1.0;
                    b + GENTLE * t * if t < 0.0 { b - s.low } else { s.high - b }
                })
                .collect();
            Setting { label: format!("gentle mix {}", m + 1), feature: "all".into(), values }
        })
        .collect()
}
