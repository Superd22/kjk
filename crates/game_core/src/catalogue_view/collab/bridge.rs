//! The agent bridge: a state file the catalogue keeps up to date, a command
//! file it reads, and a log of every change with its source (docs/UI-LOOP.md,
//! "Working with the catalogue"). An agent uses them on a catalogue that is
//! open in a window without touching the window.
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;
use ui::catalogue::why;
use serde_json::{Value, json};
/// How often the command file is looked at, in seconds.
const POLL: f32 = 0.1;
pub struct Bridge {
    /// This catalogue's entry among the pointers, removed when it exits.
    pointer: PathBuf,
    pub state: PathBuf,
    pub commands: PathBuf,
    pub log: PathBuf,
    started: Instant,
    /// How far into the command file the catalogue has read.
    offset: u64,
    /// How many commands it has read.
    pub read: u64,
    waited: f32,
    /// What the last command did, as the state file says it.
    pub last: Value,
    /// Lines written to the log so far.
    logged: u64,
}
impl Bridge {
    /// The three files in `folder`, empty, and a pointer to them in
    /// `pointers`, a file named for this process. A pointer of a process
    /// that is gone is removed, as a crash leaves it.
    pub fn open(folder: &Path, pointers: &Path) -> Result<Bridge, String> {
        todo!()
    }
    /// One line of the log: the change, where it came from and its details.
    pub fn log(&mut self, source: &str, change: &str, detail: Value) {
        todo!()
    }
    /// The command lines written since the last look, at most every
    /// `POLL` seconds. A last line without its newline is left for the next
    /// look, and a file that became shorter is read from its start.
    pub fn new_commands(&mut self, dt: f32) -> Vec<String> {
        todo!()
    }
    /// `state` written whole, so that a reader never sees half of it.
    pub fn write_state(&self, state: &Value) {
        todo!()
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        todo!()
    }
}
/// The pointers in `pointers` whose process is not running any more, taken
/// away.
fn forget_dead(pointers: &Path) {
    todo!()
}
/// The agent's command lines, numbered from the first the bridge read, and
/// which of them run this frame. The screens are drawn after the frame's
/// commands, so a `save` that comes after another command or a reload in
/// the same frame waits for the next frame, with the lines after it.
/// Otherwise its replay would be compared with the frame drawn before the
/// commands.
#[derive(Default)]
pub struct Queue {
    held: Vec<(u64, String)>,
    undrawn: bool,
}
impl Queue {
    /// The lines that run this frame: those held from the last frame, then
    /// `new`, the first of which is line `first`. `reloaded` says that a
    /// story was staged again this frame before the commands.
    pub fn due(
        &mut self,
        first: u64,
        new: Vec<String>,
        reloaded: bool,
    ) -> Vec<(u64, String)> {
        todo!()
    }
    /// The screens drawn after every line that ran.
    pub fn drawn(&mut self) {
        todo!()
    }
}
/// The queue in frames of a model catalogue, where a step changes the
/// screens and a frame draws them after its commands. Every save must find
/// the screens drawn after every step before it, and every line must run
/// once, in the order it came.
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
