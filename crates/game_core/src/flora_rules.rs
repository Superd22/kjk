//! The placement rules of an area's flora file (`flora`): small
//! expressions over a tuft's measures, such as
//! `max(0.7 * wet, 0.9 * shade) * group(2, 12, 0.5)`.
//!
//! An expression holds numbers, names, `+ - * /`, brackets and calls. A
//! name is one of the tuft's measures (`MEASURES`) or a value the file
//! defined before it (`vars`). The calls are:
//! - `smooth(a, b, x)`: 0 below `a`, 1 above `b`, a smooth step between
//!   (`a` may be above `b`, for a step down).
//! - `drift(scale, seed)`: a smooth noise from 0 to 1 over the ground,
//!   `scale` metres to a wave.
//! - `group(seed, scale, share)`: 1 where `drift(scale, seed)` lies in its
//!   top `share`, with an edge of 0.12 of the noise's range.
//! - `step(edge, x)`: 0 below `edge`, 1 from it on.
//! - `min(a, b, ...)`, `max(a, b, ...)`, `clamp(x, low, high)`.
use bevy::math::Vec2;
/// The measures every expression can read, in the order `Measures` holds
/// them.
pub const MEASURES: [&str; 8] = [
    "water",
    "obstacle",
    "path",
    "up",
    "light",
    "walk",
    "gate",
    "track",
];
#[derive(Clone, Debug, PartialEq)]
enum Node {
    Number(f32),
    /// A measure (`MEASURES`), or a value defined before, by its slot.
    Slot(usize),
    Add(Box<Node>, Box<Node>),
    Sub(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Neg(Box<Node>),
    Call(Call, Vec<Node>),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Call {
    Smooth,
    Drift,
    Group,
    Step,
    Min,
    Max,
    Clamp,
}
/// A parsed expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr(Node);
/// The names an expression may use: the measures, then the values defined
/// so far.
#[derive(Clone, Debug, Default)]
pub struct Names(Vec<String>);
impl Names {
    pub fn new() -> Names {
        todo!()
    }
    /// Adds a defined value; its slot is returned.
    pub fn define(&mut self, name: &str) -> usize {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
    fn slot(&self, name: &str) -> Option<usize> {
        todo!()
    }
}
impl Expr {
    /// Parses `text` with the names `names` knows.
    pub fn parse(text: &str, names: &Names) -> Result<Expr, String> {
        todo!()
    }
    /// The expression's value, with `slots` holding the measures and the
    /// values defined so far (`Names`'s order).
    pub fn eval(&self, slots: &[f32], at: Vec2) -> f32 {
        todo!()
    }
}
fn eval(node: &Node, slots: &[f32], at: Vec2) -> f32 {
    todo!()
}
/// 0 below `edge0`, 1 above `edge1`, a smooth step between.
pub fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    todo!()
}
/// A smooth noise from 0 to 1 over the ground, `scale_m` metres to a wave.
pub fn drift(p: Vec2, scale_m: f32, seed: u32) -> f32 {
    todo!()
}
fn tokens(text: &str) -> Result<Vec<String>, String> {
    todo!()
}
struct Parser<'a> {
    tokens: &'a [String],
    at: usize,
    names: &'a Names,
}
impl Parser<'_> {
    fn peek(&self) -> Option<&str> {
        todo!()
    }
    fn take(&mut self, token: &str) -> bool {
        todo!()
    }
    fn sum(&mut self) -> Result<Node, String> {
        todo!()
    }
    fn product(&mut self) -> Result<Node, String> {
        todo!()
    }
    fn unary(&mut self) -> Result<Node, String> {
        todo!()
    }
    fn atom(&mut self) -> Result<Node, String> {
        todo!()
    }
}
