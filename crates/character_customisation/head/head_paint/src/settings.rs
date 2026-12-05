//! The head's test settings: the `KJK_HEAD_*` values that tests of the head's paint and shape read. Each is read from the environment as
//! before, unless the settings file sets it. The settings file is the one `KJK_HEAD_SETTINGS` names, or the one a test switches to
//! (`use_file`). It holds one `KEY=VALUE` line per setting, and blank lines and lines starting with `#` are skipped. A program that
//! draws the head, such as kjk, reads the file again each frame (`reload`) and paints the head again when it changes, so that one launch
//! can take pictures of many settings.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

#[derive(Default)]
struct File {
    /// Whether `KJK_HEAD_SETTINGS` was looked at.
    started: bool,
    path: Option<PathBuf>,
    /// The file's text at its last read, or `None` when it could not be read.
    text: Option<String>,
    values: Vec<(String, String)>,
    /// How many times the values have changed.
    version: u64,
}

static FILE: Mutex<File> = Mutex::new(File {
    started: false,
    path: None,
    text: None,
    values: Vec::new(),
    version: 0,
});

impl File {
    fn start(&mut self) {
        if !self.started {
            self.started = true;
            self.path = std::env::var_os("KJK_HEAD_SETTINGS").map(PathBuf::from);
            self.read();
        }
    }

    /// Reads the file again. Whether its values changed.
    fn read(&mut self) -> bool {
        let text = self
            .path
            .as_ref()
            .and_then(|path| std::fs::read_to_string(path).ok());
        if text == self.text {
            return false;
        }
        let values = parse(text.as_deref().unwrap_or(""));
        self.text = text;
        let changed = values != self.values;
        self.values = values;
        self.version += u64::from(changed);
        changed
    }
}

fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect()
}

/// The setting `key`: the settings file's value when it sets one, else the environment's.
pub fn var(key: &str) -> Option<String> {
    let mut file = FILE.lock().unwrap_or_else(PoisonError::into_inner);
    file.start();
    match file.values.iter().rev().find(|(k, _)| k == key) {
        Some((_, value)) => Some(value.clone()),
        None => std::env::var(key).ok(),
    }
}

/// Reads the settings file again. Whether any of its values changed since the last read.
pub fn reload() -> bool {
    let mut file = FILE.lock().unwrap_or_else(PoisonError::into_inner);
    file.start();
    file.read()
}

/// Makes `path` the settings file from now on, in place of the one `KJK_HEAD_SETTINGS` names, and reads it. Whether any value changed.
pub fn use_file(path: PathBuf) -> bool {
    let mut file = FILE.lock().unwrap_or_else(PoisonError::into_inner);
    file.start();
    file.path = Some(path);
    file.read()
}

/// How many times the settings file's values have changed, by `reload` or by `use_file`.
pub fn version() -> u64 {
    let mut file = FILE.lock().unwrap_or_else(PoisonError::into_inner);
    file.start();
    file.version
}

/// Whether a settings file is in use, so that a program need not read it each frame without one.
pub fn in_use() -> bool {
    let mut file = FILE.lock().unwrap_or_else(PoisonError::into_inner);
    file.start();
    file.path.is_some()
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn lines_are_keys_and_values() {
        let text = "# a comment\n\nKJK_HEAD_PAINT=skin_light_shade=1.3,lip_red=0.2\nKJK_HEAD_CLASSIC=\n  KJK_HEAD_PITS = ,,0.1,,1 \n";
        assert_eq!(
            parse(text),
            [
                (
                    "KJK_HEAD_PAINT".to_string(),
                    "skin_light_shade=1.3,lip_red=0.2".to_string()
                ),
                ("KJK_HEAD_CLASSIC".to_string(), String::new()),
                ("KJK_HEAD_PITS".to_string(), ",,0.1,,1".to_string()),
            ]
        );
    }
}
