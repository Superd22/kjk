//! `kjk reshape-walls <module> --materials <file> --out <mod folder>`:
//! gives the rock faces of a module's rooms the shape of their rock
//! (`kjk_game::surface_shape`) and writes each room that has one as
//! `rooms/<room>.glb` in the mod folder, which the game draws in place of
//! KOTOR's faces (`kjk_game::replacement`). The rock and its shape come
//! from the first rock of `surface/materials.toml` that has `shape_*`
//! keys.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use asset_odyssey::module::ModuleIr;
use bevy::math::Vec3;
use kjk_game::modules::ResolverSource;
use kjk_game::surface_shape::{self, Face, Grid, Ground, HeightPicture, RockHeights};
use kjk_game::surface_walls::Materials;
use kjk_game::{model_glb, viewer};
use serde_json::json;
use vfs::resolver::{Resolver, TextureQuality};
use vfs::{DirIndex, Discovery, Game};

pub fn run(discovery: &Discovery, game: &str, module: &str, materials: &Path, out: &Path) -> ExitCode {
    match reshape(discovery, game, module, materials, out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("reshape-walls: {why}");
            ExitCode::FAILURE
        }
    }
}

/// One rock face of a room: the room, the mesh's index, its material name
/// and the face in the game's world.
struct RoomFace {
    room: usize,
    mesh: usize,
    material: String,
    face: Face,
}

fn reshape(discovery: &Discovery, game: &str, module: &str, materials: &Path, out: &Path) -> Result<(), String> {
    let materials = Materials::read(materials)?;
    let rock = materials
        .rocks
        .iter()
        .find(|rock| rock.shape.is_some())
        .ok_or("no rock with shape_* keys")?;
    let shape = rock.shape.ok_or("no shape")?;
    let picture = |path: &PathBuf| {
        image::open(path)
            .map(|p| p.to_rgba8())
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let heights = RockHeights {
        rock: HeightPicture::new(&picture(&rock.picture)?, 256),
        tile: 1.0 / rock.tile_m,
        hex: rock.hex_size,
        turn: if rock.hex { rock.turn } else { -1.0 },
        sharpness: rock.sharpness,
        height_blend: rock.height_blend,
        large: match &rock.macro_picture {
            Some(path) => Some((HeightPicture::new(&picture(path)?, 512), 1.0 / rock.macro_tile_m)),
            None => None,
        },
    };

    let game = Game::from_key(game)
        .filter(|game| *game != Game::JediAcademy)
        .ok_or("use k1 or tsl")?;
    let install = discovery
        .get(game)
        .ok_or_else(|| format!("{}: not found (set {})", game.key(), game.env_var()))?;
    let index = DirIndex::of_install(install).map_err(|e| e.to_string())?;
    let resolver = Resolver::open(game, &index, Some(module), TextureQuality::High).map_err(|e| e.to_string())?;
    let built = ModuleIr::build(module, &ResolverSource(&resolver)).map_err(|e| format!("{module}: {e:?}"))?;
    let rooms: Vec<_> = built.areas.iter().flat_map(|area| area.rooms.iter()).collect();

    let mut irs = Vec::new();
    let mut walk = Vec::new();
    let mut faces: Vec<RoomFace> = Vec::new();
    for (r, room) in rooms.iter().enumerate() {
        let (ir, room_walk) = viewer::room_for_export(&resolver, &room.model)?;
        walk.extend(room_walk);
        let Some(ir) = ir else {
            irs.push(None);
            continue;
        };
        for (i, mesh) in ir.meshes.iter().enumerate() {
            let Some(texture) = mesh.texture.as_deref() else {
                continue;
            };
            if !rock.textures.iter().any(|t| t.eq_ignore_ascii_case(texture))
                || mesh.skin.is_some()
                || mesh.dangly.is_some()
                || mesh.referenced
            {
                continue;
            }
            let world = ir.nodes.get(mesh.node).map_or(asset_odyssey::model::IDENTITY, |n| n.world);
            let at = Vec3::from(room.position);
            faces.push(RoomFace {
                room: r,
                mesh: i,
                material: model_glb::material_name(mesh.texture.as_deref(), mesh.lightmap.as_deref()),
                face: Face {
                    positions: mesh
                        .positions
                        .iter()
                        .map(|p| (Vec3::from(model_glb::transform_point(&world, *p)) + at).to_array())
                        .collect(),
                    normals: mesh.normals.iter().map(|d| model_glb::transform_dir(&world, *d)).collect(),
                    uv1: mesh.uv1.clone(),
                    uv2: mesh.uv2.clone(),
                    indices: mesh.indices.clone(),
                },
            });
        }
        irs.push(Some(ir));
    }
    if faces.is_empty() {
        return Err(format!("{module}: no room face has the rock's textures"));
    }
    let all: Vec<Face> = faces.iter().map(|f| f.face.clone()).collect();
    let edges = Grid::new(surface_shape::rock_edges(&all), shape.fade_m.max(0.05));
    let walk = Grid::new(surface_shape::walk_points(&walk), shape.clear_m.max(0.31));
    let ground = Ground { heights: &heights, edges: &edges, walk: &walk };

    let mut by_room: Vec<Vec<model_glb::GlbMesh>> = (0..rooms.len()).map(|_| Vec::new()).collect();
    let (mut before, mut after) = (0usize, 0usize);
    for f in &faces {
        let shaped = surface_shape::reshape(&f.face, &shape, &ground);
        before += f.face.indices.len() / 3;
        after += shaped.indices.len() / 3;
        let at = Vec3::from(rooms[f.room].position);
        by_room[f.room].push(model_glb::GlbMesh {
            name: format!("kjk:{:03}:shaped", f.mesh),
            material: f.material.clone(),
            extras: json!({"kjk_index": f.mesh, "kjk_shape": true}),
            positions: shaped.positions.iter().map(|p| (Vec3::from(*p) - at).to_array()).collect(),
            normals: shaped.normals,
            uv1: shaped.uv1,
            uv2: shaped.uv2,
            indices: shaped.indices,
        });
    }
    let folder = out.join("rooms");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for (r, meshes) in by_room.iter().enumerate() {
        if meshes.is_empty() {
            continue;
        }
        let name = rooms[r].model.to_ascii_lowercase();
        let bytes = model_glb::write_glb(meshes, json!({"room": name, "kjk_shape": rock.name}));
        let path = folder.join(format!("{name}.glb"));
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        println!("{name}: {} rock meshes, {tris} triangles", meshes.len());
    }
    println!("{module}: {} rock meshes reshaped, {before} triangles before and {after} after", faces.len());
    Ok(())
}
