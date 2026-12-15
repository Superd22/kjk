//! A mesh written anew each frame is freed and allocated again on the GPU
//! each frame, so these quads are placed by a list written in place. The
//! list's unused quads are all at the origin, where none is drawn.
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use crate::material::{OdysseyMaterial, PARTICLE_BYTES};
use crate::model_fx::SprayAssets;
const FIRST_QUADS: usize = 16;
pub(crate) struct QuadList {
    mesh: Handle<Mesh>,
    list: Handle<ShaderBuffer>,
    material: Handle<OdysseyMaterial>,
    quads: usize,
    coloured: bool,
    white: Vec<[f32; 4]>,
}
#[derive(Default)]
pub(crate) struct Quads {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colours: Option<Vec<[f32; 4]>>,
}
impl Quads {
    pub const EMPTY: Quads = Quads {
        positions: Vec::new(),
        uvs: Vec::new(),
        colours: None,
    };
}
impl QuadList {
    pub fn new(
        mut material: OdysseyMaterial,
        coloured: bool,
        assets: SprayAssets,
    ) -> QuadList {
        todo!()
    }
    pub fn drawn(&self) -> (Handle<Mesh>, Handle<OdysseyMaterial>) {
        todo!()
    }
    pub fn write(&mut self, quads: &Quads, assets: SprayAssets) {
        todo!()
    }
}
fn blank(quads: usize, coloured: bool) -> Mesh {
    todo!()
}
