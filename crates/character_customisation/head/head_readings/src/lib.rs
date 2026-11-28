//! The standing readings of the head scorecard. Each reading is its own binary in `src/bin/` (a file, or a folder with `main.rs` and its
//! own modules), so readings are added without touching shared files. This library holds only the file loaders every reading needs.

pub mod io;
