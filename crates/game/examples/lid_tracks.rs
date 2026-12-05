//! Prints, for each model named, the clips of its supermodel chain that key the lid bones: the clip's length and the turn of `eyellid`
//! and `eyerlid` from rest at every key. Usage: `lid_tracks <k1|tsl> <model>...` with `CLIPS=pause1,tlknorm` to pick clips.

use std::collections::BTreeMap;

use asset_odyssey::model::ModelIr;
use vfs::resolver::{Resolver, TextureQuality};
use vfs::{DirIndex, Game};

fn main() {
    let mut args = std::env::args().skip(1);
    let game = Game::from_key(&args.next().expect("game")).expect("k1 or tsl");
    let discovery = vfs::discover(|var| std::env::var(var).ok());
    let install = discovery.get(game).expect("install");
    let index = DirIndex::of_install(install).expect("index");
    let resolver = Resolver::base(game, &index, TextureQuality::Low).expect("resolver");
    let wanted: Option<Vec<String>> = std::env::var("CLIPS")
        .ok()
        .map(|s| s.split(',').map(String::from).collect());
    for name in args {
        let Some(model) = kjk_game::viewer::model(&resolver, &name).expect("model read") else {
            println!("{name}: no model");
            continue;
        };
        println!(
            "== {name} supermodel {:?} nodes {}",
            model.supermodel,
            model.nodes.len()
        );
        for n in &model.nodes {
            if std::env::var("NODES").is_ok() || n.name.to_ascii_lowercase().contains("lid") {
                println!(
                    "   node {} animated {} rest {:?}",
                    n.name, n.animated, n.rotation
                );
            }
        }
        let mut cache: BTreeMap<String, Option<ModelIr>> = BTreeMap::new();
        let mut chain = vec![model.clone()];
        let mut seen = vec![model.name.to_ascii_lowercase()];
        let mut next = model.supermodel.clone();
        while let Some(s) = next
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty() && s != "null" && !seen.contains(s))
        {
            seen.push(s.clone());
            let parent = cache
                .entry(s.clone())
                .or_insert_with(|| kjk_game::viewer::model(&resolver, &s).ok().flatten());
            let Some(parent) = parent.clone() else { break };
            next = parent.supermodel.clone();
            chain.push(parent);
        }
        for m in &chain {
            for clip in &m.animations {
                if let Some(w) = &wanted
                    && !w.contains(&clip.name)
                {
                    continue;
                }
                let lids: Vec<_> = clip
                    .tracks
                    .iter()
                    .filter(|t| t.node.to_ascii_lowercase().ends_with("lid"))
                    .collect();
                if lids.is_empty() {
                    continue;
                }
                println!(
                    "  {}::{} length {:.2}s root {:?} events {:?}",
                    m.name, clip.name, clip.length, clip.root, clip.events
                );
                for t in lids {
                    let rest = model
                        .node(&t.node)
                        .map(|n| n.rotation)
                        .unwrap_or([0.0, 0.0, 0.0, 1.0]);
                    let keys: Vec<String> = t
                        .orientations
                        .iter()
                        .map(|(time, q)| {
                            let d = (0..4).map(|k| q[k] * rest[k]).sum::<f32>().abs().min(1.0);
                            format!("{time:.2}:{:.1}", 2.0 * d.acos().to_degrees())
                        })
                        .collect();
                    println!(
                        "    {} pos {} ori {}: {}",
                        t.node,
                        t.positions.len(),
                        t.orientations.len(),
                        keys.join(" ")
                    );
                    let q = |q: [f32; 4]| bevy::math::Quat::from_xyzw(q[0], q[1], q[2], q[3]);
                    let open = q(t.orientations[0].1);
                    let peak = t
                        .orientations
                        .iter()
                        .map(|(_, k)| open.inverse() * q(*k))
                        .max_by(|a, b| {
                            a.angle_between(bevy::math::Quat::IDENTITY)
                                .total_cmp(&b.angle_between(bevy::math::Quat::IDENTITY))
                        })
                        .unwrap();
                    let (axis, angle) = peak.to_axis_angle();
                    println!(
                        "      open {:?} closed from open: {:.1} deg about {:.3?}",
                        t.orientations[0].1,
                        angle.to_degrees(),
                        axis
                    );
                }
            }
        }
    }
}
