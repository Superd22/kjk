//! The can't-break check (`head_check`).
//!
//! - `cant_break run [options]`: builds every setting of `head_check::settings` on each base, in every pose, and runs every detection.
//!   A pair of two sliders that move places far apart takes its faults from each slider alone (`sweep`). With `--no-pairs` it is a
//!   quick sweep of the ends and the random mixes, about a minute for both bases; the full sweep with every pair runs before a merge.
//!   It first checks each base itself, in every pose, against the base with the eyes open. It writes `report.json` (every broken
//!   setting with its faults) and `summary.txt` (what it tried, how many settings each detection flagged, and the worst ones), and a
//!   close-up of the worst fault of each detection on each base (`<base>_<detection>.png`).
//! - `cant_break prove [options]`: each detection on its known broken head, which it must flag, and on the fine heads, where it must
//!   stay quiet. The fine heads are 20 gentle mixes on each base (`settings::gentle`: every slider within a quarter of its range round
//!   neutral), in every pose, read against the base in the same pose. It writes a close-up of each planted fault
//!   (`proof_<base>_<detection>.png`), and of the first fault a detection flags on the gentle mixes at each place on the head
//!   (`gentle_<base>_<detection>_<place>.png`). It also reads
//!   each base in every pose against the base with the eyes open (`base_<base>_<detection>_<pose>.png`), and each kit's own head (the head `kjk_head` wrote it from, a fit to a
//!   KOTOR head) and draws the worst of what it finds (`own_<base>_<detection>.png`), for information: those fits were never passed
//!   as fine, and pmhc04's has a crumpled outer eye corner.
//! - `cant_break try <base number> "<tab>: <slider>=<value>" ... [options]`: every fault of one setting, with a close-up of each
//!   (`try_<n>.png`), and the whole head with every fault tinted (`try_whole.png`). A word `@<setting>`, such as
//!   `"@random mix 8 of the mh_chin sliders"`, starts from that setting of the run, by its name in the report, and prints its values.
//!
//! Options:
//! - `--kits <dir>,<dir>`: the bases' kits, written by `kjk_head` from a female and a male head, by default
//!   `kjk-artifacts/check-f,kjk-artifacts/check-m`. Make them with
//!   `cargo run --release -p head_live --features export --bin kjk_head kjk-artifacts/check-f p_bastilah` and the same with
//!   `kjk-artifacts/check-m pmhc04`.
//! - `--clips <dir>`: the folder of viewer 2's `common.json`, which holds KOTOR's clips, by default viewer 2's served data.
//! - `--feature <tab key>`: only this feature's settings (repeatable). The random mixes of every slider at once are then left out.
//! - `--no-pairs`: only the ends and the random mixes.
//! - `--mixes <n>`: random mixes per feature and of every slider, 20 by default.
//! - `--out <dir>`: where the report goes, by default `kjk-artifacts/cant-break`.

use head_check::settings::{Plan, Setting, settings};
use head_check::{Base, Fault, Head, Kind, Part, detections, faults, par_map, picture};
use serde_json::json;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

struct Options {
    kits: Vec<PathBuf>,
    clips: PathBuf,
    plan: Plan,
    out: PathBuf,
}

fn options(args: &[String]) -> Options {
    let mut o = Options {
        kits: vec!["kjk-artifacts/check-f".into(), "kjk-artifacts/check-m".into()],
        clips: PathBuf::from(head_readings::viewer2::ROOT).join("viewer2/data"),
        plan: Plan { features: Vec::new(), ends: true, pairs: true, mixes: 20 },
        out: "kjk-artifacts/cant-break".into(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().unwrap_or_else(|| panic!("{a} takes a value")).clone();
        match a.as_str() {
            "--kits" => o.kits = value().split(',').map(PathBuf::from).collect(),
            "--clips" => o.clips = value().into(),
            "--feature" => o.plan.features.push(value()),
            "--no-pairs" => o.plan.pairs = false,
            "--mixes" => o.plan.mixes = value().parse().expect("a number of mixes"),
            "--out" => o.out = value().into(),
            _ => panic!("unknown option {a}"),
        }
    }
    o
}

fn bases(o: &Options) -> Vec<Base> {
    let common = head_rig::calibrate::data::Common::read(&o.clips);
    o.kits.iter().map(|k| Base::read(k, &common).unwrap_or_else(|e| panic!("{e}"))).collect()
}

/// The sliders a setting moves off neutral, by name.
fn moved(base: &Base, values: &[f32]) -> BTreeMap<String, f32> {
    let neutral = &base.neutral.values;
    (base.kit.meta.sliders.iter().zip(values).zip(neutral))
        .filter(|((_, v), n)| (*v - *n).abs() > 1e-6)
        .map(|((s, v), _)| (format!("{}: {}", s.tab, s.name), *v))
        .collect()
}

fn fault_json(base: &Base, f: &Fault) -> serde_json::Value {
    json!({
        "detection": f.detection,
        "kind": f.kind.words(),
        "pose": base.poses[f.pose].name,
        "size": f.size,
        "unit": f.unit,
        "at_mm": f.at.map(|x| (x * 100.0).round() / 100.0),
        "place": f.place,
        "what": f.what,
    })
}

fn run(o: &Options) {
    std::fs::create_dir_all(&o.out).expect("the report's folder");
    let all = detections();
    let mut report = Vec::new();
    let mut summary = String::new();
    let _ = writeln!(summary, "The can't-break check\n");
    for d in &all {
        let _ = writeln!(summary, "- {} ({}, {}): {}", d.name(), d.feature().unwrap_or("general"), d.kinds().iter().map(|k| k.words()).collect::<Vec<_>>().join(", "), d.rule());
    }
    for base in bases(o) {
        let list: Vec<Setting> = settings(&base.kit, &o.plan);
        let started = std::time::Instant::now();
        let _ = writeln!(summary, "\nBase {} ({} sliders), poses: {}", base.name, base.kit.meta.sliders.len(), base.poses.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "));
        // the base itself, in every pose, against the base with the eyes open
        let own = faults(&all, &base, &base.neutral, &base.rest);
        for f in &own {
            let name = format!("{}_itself_{}_{}.png", base.name, f.detection.replace(' ', "_"), f.pose);
            picture::close_up(&base, &base.neutral, f).save(o.out.join(name)).expect("a close-up");
        }
        let _ = writeln!(summary, "The base itself: {} faults", own.len());
        for f in &own {
            let _ = writeln!(summary, "  - {} in pose \"{}\", {}: {}", f.detection, base.poses[f.pose].name, f.place, f.what);
        }
        report.push(json!({ "base": base.name, "setting": "the base itself", "faults": own.iter().map(|f| fault_json(&base, f)).collect::<Vec<_>>() }));
        let (found, joined) = sweep(&all, &base, &list, started);
        let broken: Vec<usize> = (0..list.len()).filter(|&i| !found[i].is_empty()).collect();
        let _ = writeln!(
            summary,
            "{} settings tried in {:.0} s, {joined} of them pairs of sliders far apart that took their faults from each slider alone: {} broken",
            list.len(),
            started.elapsed().as_secs_f64(),
            broken.len()
        );
        let mut by_area: Vec<(usize, f64)> = par_map(broken.len(), |k| (broken[k], broken_area(&base, &list[broken[k]].values, &found[broken[k]])));
        by_area.sort_by(|a, b| b.1.total_cmp(&a.1));
        let _ = writeln!(summary, "  The worst heads, by how much of their skin is broken (whole_{}_<n>.png):", base.name);
        for (n, &(i, area)) in by_area.iter().take(WORST_HEADS).enumerate() {
            let _ = writeln!(summary, "    {}. {}: {:.0} cm2 of skin broken, in {} faults", n + 1, list[i].label, area / 100.0, found[i].len());
            let head = base.head(&list[i].values);
            picture::whole_head(&base, &head, &found[i]).save(o.out.join(format!("whole_{}_{}.png", base.name, n + 1))).expect("a whole head");
        }
        for d in &all {
            let hits: Vec<usize> = broken.iter().copied().filter(|&i| found[i].iter().any(|f| f.detection == d.name())).collect();
            let _ = writeln!(summary, "  - {}: {} settings", d.name(), hits.len());
            let worst = hits.iter().flat_map(|&i| found[i].iter().filter(|f| f.detection == d.name()).map(move |f| (i, f))).max_by(|a, b| a.1.size.total_cmp(&b.1.size));
            if let Some((i, f)) = worst {
                let _ = writeln!(summary, "    the worst: {} (pose \"{}\"): {}", list[i].label, base.poses[f.pose].name, f.what);
                let head = base.head(&list[i].values);
                let name = format!("{}_{}.png", base.name, d.name().replace(' ', "_"));
                picture::close_up(&base, &head, f).save(o.out.join(&name)).expect("a close-up");
            }
        }
        let _ = writeln!(summary, "  Settings per detection and place on the head:");
        for d in &all {
            let mut by_place: BTreeMap<&str, usize> = BTreeMap::new();
            for &i in &broken {
                for p in found[i].iter().filter(|f| f.detection == d.name()).map(|f| f.place).collect::<std::collections::BTreeSet<_>>() {
                    *by_place.entry(p).or_default() += 1;
                }
            }
            if !by_place.is_empty() {
                let _ = writeln!(summary, "    - {}: {}", d.name(), by_place.iter().map(|(p, n)| format!("{p} {n}")).collect::<Vec<_>>().join(", "));
            }
        }
        let mut by_kind: BTreeMap<Kind, usize> = BTreeMap::new();
        for &i in &broken {
            for k in found[i].iter().map(|f| f.kind).collect::<std::collections::BTreeSet<_>>() {
                *by_kind.entry(k).or_default() += 1;
            }
        }
        for (k, n) in by_kind {
            let _ = writeln!(summary, "  {n} settings with {}", k.words());
        }
        for &i in &broken {
            report.push(json!({
                "base": base.name,
                "setting": list[i].label,
                "feature": list[i].feature,
                "moved": moved(&base, &list[i].values),
                "faults": found[i].iter().map(|f| fault_json(&base, f)).collect::<Vec<_>>(),
            }));
        }
    }
    std::fs::write(o.out.join("report.json"), serde_json::to_string_pretty(&report).expect("the report")).expect("report.json");
    std::fs::write(o.out.join("summary.txt"), &summary).expect("summary.txt");
    print!("{summary}");
}

/// How far apart, in mm, the places two sliders move must lie, beyond how far each moves them, for a pair of the two to take its
/// faults from each slider alone. Every detection reads the skin within 16 mm of a change: the lumpy skin's mean reaches 8 mm round
/// each side of it.
const APART: f64 = 16.0;
/// The cells, in mm, that a slider's moved places are kept in.
const REACH_CELL: f64 = 4.0;
/// How far a place may move, in mm, and still count as left where it was: a slider moves the rig's bones a little, and the poses then
/// move the whole head by up to a few hundredths of a mm. It is the skin crossings' own floor for skin that moved.
const STILL: f64 = 0.05;

/// Where one slider at one end moves the head: the cells of the base's places with the eyes open that it moves in any pose, how far it
/// moves any of them, and how much of the head it leaves lumpy.
struct Reach {
    cells: Vec<[i32; 3]>,
    far: f64,
    lumpy: f64,
}

fn reach(base: &Base, head: &Head) -> Reach {
    let rest = &base.neutral.poses[0];
    let mut cells = std::collections::BTreeSet::new();
    let mut far = 0.0f64;
    for (now, was) in head.poses.iter().zip(&base.neutral.poses) {
        // the lash bands are read only by the eye detections, which read each eye on its own (`eyes::each_eye`)
        for (a, b, at) in [(&now.skin, &was.skin, &rest.skin), (&now.eyes, &was.eyes, &rest.eyes)] {
            for (i, (p, q)) in a.iter().zip(b).enumerate() {
                let d = head_check::geometry::norm(head_check::geometry::sub(*p, *q));
                if d > STILL {
                    far = far.max(d);
                    cells.insert(at[i].map(|x| (x / REACH_CELL).floor() as i32));
                }
            }
        }
    }
    Reach { cells: cells.into_iter().collect(), far, lumpy: head_check::general::lumpy_area(base, head, &base.neutral) }
}

/// Whether two sliders' reaches lie far enough apart that a pair of them breaks the head as each alone does, and their lumpy skin
/// together stays under the lumpy skin's floor.
fn apart(a: &Reach, b: &Reach) -> bool {
    if a.lumpy + b.lumpy >= head_check::general::LUMPY_AREA {
        return false;
    }
    let need = APART + a.far + b.far;
    if !need.is_finite() || a.cells.len() * b.cells.len() > 4_000_000 {
        return false;
    }
    // two cells whose numbers differ by k along an axis hold places at least k - 1 cells apart along it
    a.cells.iter().all(|p| {
        b.cells.iter().all(|q| {
            let gap = |k: usize| ((p[k] - q[k]).abs() - 1).max(0) as f64 * REACH_CELL;
            (gap(0).powi(2) + gap(1).powi(2) + gap(2).powi(2)).sqrt() > need
        })
    })
}

/// Every setting's faults on `base`. Each slider at one end is built and read first. A pair of two of them whose reaches lie `apart`
/// takes the faults of each alone; every other setting is built and read. The faults, and how many pairs took them from the sliders
/// alone.
fn sweep(all: &[Box<dyn head_check::Detection>], base: &Base, list: &[Setting], started: std::time::Instant) -> (Vec<Vec<Fault>>, usize) {
    let done = std::sync::atomic::AtomicUsize::new(0);
    let tick = || {
        let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if n.is_multiple_of(200) {
            eprintln!("{}: {n} of {} settings, {:.0} s", base.name, list.len(), started.elapsed().as_secs_f64());
        }
    };
    let neutral = &base.neutral.values;
    let moved: Vec<Vec<usize>> = list.iter().map(|s| (0..s.values.len()).filter(|&k| s.values[k] != neutral[k]).collect()).collect();
    let singles: Vec<usize> = (0..list.len()).filter(|&i| moved[i].len() == 1).collect();
    let first: Vec<(Vec<Fault>, Reach)> = par_map(singles.len(), |n| {
        let head = base.head(&list[singles[n]].values);
        let found = faults(all, base, &head, &base.neutral);
        tick();
        (found, reach(base, &head))
    });
    let single_of: std::collections::HashMap<(usize, u32), usize> =
        singles.iter().enumerate().map(|(n, &i)| ((moved[i][0], list[i].values[moved[i][0]].to_bits()), n)).collect();
    let mut out: Vec<Option<Vec<Fault>>> = vec![None; list.len()];
    for (n, &i) in singles.iter().enumerate() {
        out[i] = Some(first[n].0.clone());
    }
    let pending: Vec<usize> = (0..list.len()).filter(|&i| out[i].is_none()).collect();
    let alone: Vec<Option<(usize, usize)>> = par_map(pending.len(), |n| {
        let i = pending[n];
        let single = |k: usize| single_of.get(&(k, list[i].values[k].to_bits())).copied();
        match moved[i][..] {
            [a, b] => single(a).zip(single(b)).filter(|&(a, b)| apart(&first[a].1, &first[b].1)),
            _ => None,
        }
    });
    let (mut rest, mut joined) = (Vec::new(), 0);
    for (i, pair) in pending.into_iter().zip(alone) {
        if let Some((a, b)) = pair {
            out[i] = Some(first[a].0.iter().chain(&first[b].0).cloned().collect());
            joined += 1;
            tick();
        } else {
            rest.push(i);
        }
    }
    let second: Vec<Vec<Fault>> = par_map(rest.len(), |n| {
        let head = base.head(&list[rest[n]].values);
        let found = faults(all, base, &head, &base.neutral);
        tick();
        found
    });
    for (i, found) in rest.into_iter().zip(second) {
        out[i] = Some(found);
    }
    (out.into_iter().map(|f| f.expect("every setting read")).collect(), joined)
}

/// How many of the worst heads the run draws whole.
const WORST_HEADS: usize = 10;

/// How much of a head's skin its faults cover, in mm², with the eyes open: each skin triangle any fault marks, in any pose, once.
fn broken_area(base: &Base, values: &[f32], found: &[Fault]) -> f64 {
    let head = base.head(values);
    let tris: std::collections::BTreeSet<u32> = found.iter().flat_map(|f| f.marks.iter().filter(|m| m.0 == Part::Skin).flat_map(|m| m.1.iter().copied())).collect();
    tris.iter().map(|&t| head_check::geometry::norm(head_check::geometry::area_normal(&base.skin.tri(t, &head.poses[0].skin))) / 2.0).sum()
}

/// How many gentle mixes (`settings::gentle`) the proof reads as fine heads.
const GENTLE_MIXES: usize = 20;

/// Faults on the gentle mixes that David has seen and read as real: the kit's own head, which names the base, the gentle mix's number
/// from 1, and the detection. They are finds, not a failed proof, and the proof lists them.
const CONFIRMED: [(&str, usize, &str); 1] = [
    // 2026-12-04: a thin flap of skin cutting through the neck under the jaw in the force expression
    ("pmhc04", 10, "skin crossings"),
];

fn prove(o: &Options) {
    std::fs::create_dir_all(&o.out).expect("the report's folder");
    let all = detections();
    let mut passed = true;
    for base in bases(o) {
        let own: Head = base.head(&base.kit.meta.values());
        let fine: Vec<Head> = head_check::settings::gentle(&base.kit, GENTLE_MIXES).iter().map(|s| base.head(&s.values)).collect();
        println!("Base {}, its own head {}", base.name, base.kit.meta.head);
        for d in &all {
            let (broken, how) = d.broken(&base);
            let flagged = d.find(&base, &broken, &base.neutral);
            let quiet_base = d.find(&base, &base.neutral, &base.rest);
            let quiet_own = d.find(&base, &own, &base.neutral);
            let loud: Vec<(usize, Vec<Fault>)> = par_map(fine.len(), |i| (i, d.find(&base, &fine[i], &base.neutral))).into_iter().filter(|(_, f)| !f.is_empty()).collect();
            let confirmed = |i: usize| CONFIRMED.iter().any(|&(h, m, n)| h == base.kit.meta.head && m == i + 1 && n == d.name());
            for (i, _) in loud.iter().filter(|(i, _)| confirmed(*i)) {
                println!("    gentle mix {}: a fault David confirmed", i + 1);
            }
            let loud: Vec<(usize, Vec<Fault>)> = loud.into_iter().filter(|(i, _)| !confirmed(*i)).collect();
            let ok = !flagged.is_empty() && loud.is_empty();
            passed &= ok;
            println!("  {} {}", if ok { "PASS" } else { "FAIL" }, d.name());
            println!("    broken ({how}): {}", if flagged.is_empty() { "not flagged".to_string() } else { format!("flagged, {}", flagged[0].what) });
            match loud.first() {
                None => println!("    {GENTLE_MIXES} gentle mixes: quiet"),
                Some((i, f)) => {
                    println!("    {GENTLE_MIXES} gentle mixes: {} flagged, the first gentle mix {} in pose \"{}\": {}", loud.len(), i + 1, base.poses[f[0].pose].name, f[0].what);
                    let _ = (i, f);
                    // the first fault at each place on the head
                    let mut drawn = std::collections::BTreeSet::new();
                    for (i, f) in loud.iter().flat_map(|(i, fs)| fs.iter().map(move |f| (*i, f))) {
                        let place = head_check::place(&base, &fine[i], f);
                        if drawn.insert(place) {
                            let name = format!("gentle_{}_{}_{}.png", base.name, d.name().replace(' ', "_"), place.replace(' ', "_"));
                            picture::close_up(&base, &fine[i], f).save(o.out.join(name)).expect("a close-up");
                        }
                    }
                }
            }
            for (what, found) in [("the base in every pose, against the base with the eyes open (information only)", &quiet_base), (&*format!("the kit's own head {} (information only)", base.kit.meta.head), &quiet_own)] {
                match found.first() {
                    None => println!("    {what}: quiet"),
                    Some(f) => println!("    {what}: flagged {} times, first in pose \"{}\": {}", found.len(), base.poses[f.pose].name, f.what),
                }
            }
            for (pose, _) in base.poses.iter().enumerate() {
                if let Some(f) = quiet_base.iter().filter(|f| f.pose == pose).max_by(|a, b| a.size.total_cmp(&b.size)) {
                    let name = format!("base_{}_{}_{pose}.png", base.name, d.name().replace(' ', "_"));
                    picture::close_up(&base, &base.neutral, f).save(o.out.join(name)).expect("a close-up");
                }
            }
            if let Some(f) = quiet_own.iter().max_by(|a, b| a.size.total_cmp(&b.size)) {
                let name = format!("own_{}_{}.png", base.name, d.name().replace(' ', "_"));
                picture::close_up(&base, &own, f).save(o.out.join(name)).expect("a close-up");
            }
            if let Some(f) = flagged.iter().max_by(|a, b| a.size.total_cmp(&b.size)) {
                let name = format!("proof_{}_{}.png", base.name, d.name().replace(' ', "_"));
                picture::close_up(&base, &broken, f).save(o.out.join(name)).expect("a close-up");
            }
        }
    }
    println!("{}", if passed { "Every detection flags its broken head and stays quiet on the fine heads." } else { "Some detections failed their proof." });
    if !passed {
        std::process::exit(1);
    }
}

fn try_one(o: &Options, words: &[String]) {
    std::fs::create_dir_all(&o.out).expect("the report's folder");
    let all = detections();
    let mut bases = bases(o);
    let base = bases.swap_remove(words[0].parse::<usize>().expect("a base number"));
    let mut values = base.neutral.values.clone();
    for w in &words[1..] {
        if let Some(label) = w.strip_prefix('@') {
            let plan = Plan { features: Vec::new(), ends: false, pairs: false, mixes: o.plan.mixes };
            let found = settings(&base.kit, &plan).into_iter().find(|s| s.label == label).unwrap_or_else(|| panic!("no setting {label}"));
            values = found.values;
            for (s, (v, n)) in base.kit.meta.sliders.iter().zip(values.iter().zip(&base.neutral.values)) {
                if v != n {
                    println!("  {}: {}={v:.2}", s.tab, s.name);
                }
            }
            continue;
        }
        let (name, v) = w.rsplit_once('=').expect("<slider>=<value>");
        let k = (base.kit.meta.sliders.iter()).position(|s| format!("{}: {}", s.tab, s.name) == name).unwrap_or_else(|| panic!("no slider {name}"));
        values[k] = v.parse().expect("a value");
    }
    let head = base.head(&values);
    let found = faults(&all, &base, &head, &base.neutral);
    for (n, f) in found.iter().enumerate() {
        println!("{} in pose \"{}\": {} ({:.2} {})", f.detection, base.poses[f.pose].name, f.what, f.size, f.unit);
        picture::close_up(&base, &head, f).save(o.out.join(format!("try_{n}.png"))).expect("a close-up");
    }
    if found.is_empty() {
        println!("no faults");
    }
    picture::whole_head(&base, &head, &found).save(o.out.join("try_whole.png")).expect("a whole head");
}

/// `time`: on one core, how long each step takes per head on the first base, over every 8th setting of the ends and 4 random mixes
/// per feature and of every slider.
fn time(o: &Options) {
    let all = detections();
    let base = bases(o).swap_remove(0);
    // every 40th setting of the run, so that the time is spread over the settings as the run spreads it
    let list = settings(&base.kit, &o.plan);
    let list: Vec<&Setting> = list.iter().step_by(40).collect();
    let mut spent: BTreeMap<String, f64> = BTreeMap::new();
    let mut add = |what: &str, t: std::time::Instant| *spent.entry(what.to_string()).or_default() += t.elapsed().as_secs_f64() / list.len() as f64;
    for s in &list {
        let t = std::time::Instant::now();
        let head = base.head(&s.values);
        add("1 build and pose", t);
        for d in &all {
            let t = std::time::Instant::now();
            let _ = d.find(&base, &head, &base.neutral);
            add(&format!("3 {}", d.name()), t);
        }
    }
    for (what, secs) in spent {
        println!("{what}: {:.0} ms per head", secs * 1000.0);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprintln!("Usage: cant_break run|prove [--kits <dir>,<dir>] [--clips <dir>] [--feature <tab>] [--no-pairs] [--mixes <n>] [--out <dir>]");
        std::process::exit(2);
    };
    if command == "try" {
        let split = args.iter().position(|a| a.starts_with("--")).unwrap_or(args.len());
        try_one(&options(&args[split..]), &args[1..split]);
        return;
    }
    let o = options(&args[1..]);
    match command.as_str() {
        "run" => run(&o),
        "prove" => prove(&o),
        "time" => time(&o),
        _ => panic!("unknown command {command}"),
    }
}

