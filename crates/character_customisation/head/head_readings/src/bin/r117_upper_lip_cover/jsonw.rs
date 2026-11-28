//! A JSON writer that keeps the order of keys and prints like Python's `json.dump(..., indent=1)`.

pub enum J {
    Null,
    Num(f64),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn opt(x: Option<f64>) -> J {
        x.map_or(J::Null, J::Num)
    }

    pub fn dump(&self) -> String {
        let mut s = String::new();
        self.write(&mut s, 0);
        s
    }

    fn write(&self, s: &mut String, depth: usize) {
        let pad = |s: &mut String, d: usize| {
            s.push('\n');
            s.push_str(&" ".repeat(d));
        };
        match self {
            J::Null => s.push_str("null"),
            J::Num(x) => s.push_str(&format!("{x:?}")),
            J::Arr(v) if v.is_empty() => s.push_str("[]"),
            J::Arr(v) => {
                s.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    pad(s, depth + 1);
                    x.write(s, depth + 1);
                }
                pad(s, depth);
                s.push(']');
            }
            J::Obj(v) if v.is_empty() => s.push_str("{}"),
            J::Obj(v) => {
                s.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    pad(s, depth + 1);
                    s.push_str(&format!("\"{k}\": "));
                    x.write(s, depth + 1);
                }
                pad(s, depth);
                s.push('}');
            }
        }
    }
}
