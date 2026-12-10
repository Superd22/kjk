//! The standing readings of the head scorecard. Each reading is its own binary in `src/bin/` (a file, or a folder with `main.rs` and its
//! own modules), so readings are added without touching shared files. This library holds the file loaders every reading needs, and viewer 2's way of building
//! a head from a set's files (`viewer2`).

pub mod eyeballs;
pub mod io;
pub mod lining;
pub mod viewer2;
