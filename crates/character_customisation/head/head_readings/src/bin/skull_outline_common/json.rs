//! JSON the way the Python scripts wrote and read it: numbers that are NaN are written as the bare word NaN, objects keep the order they
//! were built in, and a file that holds NaN is read with it as null.
#![allow(dead_code)]

use head_readings::io;
use serde_json::Value;
use std::path::Path;

pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
    Floats(Vec<f64>),
    Bools(Vec<bool>),
    Strs(Vec<String>),
    Points(Vec<[f64; 3]>),
}

impl J {
    pub fn obj(items: Vec<(&str, J)>) -> J {
        J::Obj(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    pub fn write(&self, out: &mut String) {
        match self {
            J::Null => out.push_str("null"),
            J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            J::Num(x) => num(*x, out),
            J::Str(s) => string(s, out),
            J::Arr(a) => list(a.iter(), out, |x, o| x.write(o)),
            J::Floats(a) => list(a.iter(), out, |x, o| num(*x, o)),
            J::Bools(a) => list(a.iter(), out, |x, o| o.push_str(if *x { "true" } else { "false" })),
            J::Strs(a) => list(a.iter(), out, |x, o| string(x, o)),
            J::Points(a) => list(a.iter(), out, |p, o| list(p.iter(), o, |x, o| num(*x, o))),
            J::Obj(items) => {
                out.push('{');
                for (i, (k, v)) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    string(k, out);
                    out.push_str(": ");
                    v.write(out);
                }
                out.push('}');
            }
        }
    }

    pub fn save(&self, path: &Path) {
        let mut s = String::new();
        self.write(&mut s);
        std::fs::write(path, s).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

fn list<T>(items: impl Iterator<Item = T>, out: &mut String, mut f: impl FnMut(T, &mut String)) {
    out.push('[');
    for (i, x) in items.enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        f(x, out);
    }
    out.push(']');
}

fn num(x: f64, out: &mut String) {
    if x.is_nan() {
        out.push_str("NaN");
    } else if x.is_infinite() {
        out.push_str(if x > 0.0 { "Infinity" } else { "-Infinity" });
    } else {
        out.push_str(&format!("{x:?}"));
    }
}

fn string(s: &str, out: &mut String) {
    out.push_str(&serde_json::to_string(s).unwrap());
}

/// A JSON file written by Python, with NaN read as null.
pub fn load(path: &Path) -> Value {
    let text = String::from_utf8(io::u8s(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display())).replace("NaN", "null");
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A number, NaN for null.
pub fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// An array of numbers, with NaN for null.
pub fn floats(v: &Value) -> Vec<f64> {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}")).iter().map(f).collect()
}

pub fn bools(v: &Value) -> Vec<bool> {
    v.as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect()
}

pub fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect()
}
