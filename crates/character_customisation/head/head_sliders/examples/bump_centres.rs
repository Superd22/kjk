use head_sliders::heads::World;
use head_sliders::mesh::input::Input;
fn main() {
    let data = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let input = Input::open(&data.join("input"));
    let f = head_sliders::feature::by_key("nose").unwrap();
    let world = World::load(&input, f);
    let b = head_sliders::maker::bumps(f, &world.mesh, &world.zone, &world.base_nose);
    let mut seen = std::collections::BTreeSet::new();
    for (c, p) in b.centres.iter().zip(&b.parts) {
        let key = format!("{:.3},{:.3},{:.3}", c[0], c[1], c[2]);
        if c[0].abs() < 1.0 && seen.insert(key) {
            println!("midline bump {p:6} x {:+.3} y {:+.2} z {:+.2}", c[0], c[1], c[2]);
        }
    }
    println!("{} centres", b.centres.len() / 3);
}
