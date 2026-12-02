use std::sync::atomic::{AtomicU64, Ordering};
static NS: [AtomicU64; 12] = [const { AtomicU64::new(0) }; 12];
pub fn add(i: usize, t: std::time::Instant) { NS[i].fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed); }
pub fn report() -> String {
    const N: [&str; 12] = ["normals", "constrain", "limit", "collide", "separate_pt", "respond", "separate_edges", "skin_targets", "find_tangles", "place_drawn", "advance_total", "wearing_step"];
    N.iter().enumerate().map(|(i, n)| format!("{n}={:.1}ms", NS[i].load(Ordering::Relaxed) as f64 / 1e6)).collect::<Vec<_>>().join(" ") + " COUNTS " + &counts()
}
static C: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
pub fn count(i: usize) { C[i].fetch_add(1, Ordering::Relaxed); }
pub fn count_by(i: usize, n: u64) { C[i].fetch_add(n, Ordering::Relaxed); }
pub fn counts() -> String { (0..8).map(|i| C[i].load(Ordering::Relaxed).to_string()).collect::<Vec<_>>().join(" ") }
