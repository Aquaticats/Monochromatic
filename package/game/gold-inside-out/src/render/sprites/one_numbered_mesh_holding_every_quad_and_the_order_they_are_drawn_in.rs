//! One mesh whose corners carry the quad number,
//! the entity that draws it,
//! and the depth sort that turns this frame's quads into the shader's buffer.
//!
//! What:
//!     `quad_mesh` builds a mesh with four corners and two triangles for every possible sprite,
//!     numbered in the third position coordinate,
//!     `spawn` creates the entity that draws that mesh with the sprite material,
//!     and `send` sorts the frame's quads far to near and writes them into the shader buffer.
//! Why:
//!     The sprite shader draws every quad from one mesh by reading the quad list by number,
//!     so the mesh numbering and the sort order that fills the list belong together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Build the numbered quad mesh, spawn it, and sort/send quads to the shader each frame.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Commands`,
///     `Handle`,
///     `Mesh`,
///     `Res`,
///     `ResMut`,
///     `Assets`,
///     `Local`,
///     `Vec3`,
///     `Mesh2d` and `MeshMaterial2d`.
/// Why:
///     `quad_mesh` builds a `Mesh`,
///     `spawn` takes a `Commands` and a mesh handle,
///     and `send` is a Bevy system whose parameters are resource guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Commands, Handle, Mesh, Res, ResMut, Assets, Local, Vec3, Mesh2d, MeshMaterial2d } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAssetUsages` says whether a mesh is kept on the processor side,
///     on the card,
///     or both.
/// Why:
///     The quad mesh is only read by the graphics card,
///     so its corners and indices are not kept on the processor side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderAssetUsages } from 'bevy';
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     `NoFrustumCulling` lets a mesh be drawn even when its bounds fall outside the camera's view.
/// Why:
///     The sprite mesh covers the whole picture by its shader rather than its bounds,
///     so Bevy must not cull it away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NoFrustumCulling } from 'bevy';
/// ```
use bevy::camera::visibility::NoFrustumCulling;
/// What:
///     `Indices` names the index buffer type and `PrimitiveTopology` chooses how the indices group into shapes.
/// Why:
///     `quad_mesh` builds a triangle list from a `u32` index buffer so each sprite is two triangles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Indices, PrimitiveTopology } from 'bevy';
/// ```
use bevy::mesh::{Indices, PrimitiveTopology};
/// What:
///     `Mesh` is Bevy's mesh asset holding vertex attributes and indices.
/// Why:
///     `quad_mesh` returns a `Mesh` to draw every sprite quad with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mesh } from 'bevy';
/// ```
use bevy::mesh::Mesh;
/// What:
///     `ShaderBuffer` is Bevy's handle type for a buffer of plain structs that a shader reads.
/// Why:
///     `send` writes the sorted quad list into the buffer whose handle `Stage::quads` holds,
///     through `Assets<ShaderBuffer>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShaderBuffer } from 'bevy';
/// ```
use bevy::render::storage::ShaderBuffer;
/// What:
///     `Stage` is the renderer's resource holding the sprite and quad handles,
///     and `View` is the camera above the valley that the depth sort measures from.
/// Why:
///     `send` needs `stage.quads` to find the buffer to overwrite and `view.pos` and `view.fwd` to measure depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stage, View } from '../mod.ts';
/// ```
use crate::render::{Stage, View};
/// What:
///     `WORLD_LAYER` is the visibility layer that the world camera sees the sprite mesh on.
/// Why:
///     `spawn` puts the sprite entity on that layer so only the world camera draws it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORLD_LAYER = RenderLayers.layer(1);
/// ```
use crate::render::WORLD_LAYER;
/// What:
///     `MAX_SPRITES` is the most quads drawn at once,
///     `SHOT` is the quad kind number of enemy shots,
///     `Quad` is the block one sprite fills,
///     `Sprites` is the resource holding this frame's list and
///     `SpriteMaterial` is the material the mesh is drawn with.
/// Why:
///     `quad_mesh` sizes the mesh by `MAX_SPRITES`,
///     `spawn` takes a `SpriteMaterial` handle,
///     and `send` reads and clears `Sprites` and passes `Quad` blocks to the shader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_SPRITES, SHOT, Quad, Sprites, SpriteMaterial } from '../sprites.ts';
/// ```
use super::{MAX_SPRITES, Quad, SHOT, SpriteMaterial, Sprites};

/// One mesh of numbered corners;
/// the shader looks the rest up by number.
pub fn quad_mesh() -> Mesh {
    let mut pos = Vec::with_capacity(MAX_SPRITES * 4);
    let mut idx = Vec::with_capacity(MAX_SPRITES * 6);
    for i in 0..MAX_SPRITES as u32 {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            pos.push([x, y, i as f32]);
        }
        let b = i * 4;
        idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    return Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_indices(Indices::U32(idx))
}

/// What:
///     `spawn` creates the one entity that draws the sprite mesh with the sprite material on the world layer.
/// Why:
///     Every quad in the frame comes from that single mesh and one draw call,
///     so the game spawns it once at startup.
pub fn spawn(commands: &mut Commands, mesh: Handle<Mesh>, mat: Handle<SpriteMaterial>) {
    commands.spawn((Mesh2d(mesh), MeshMaterial2d(mat), NoFrustumCulling, WORLD_LAYER));
}

/// Sort far to near and hand the quads to the shader.
pub fn send(mut sprites: ResMut<Sprites>, view: Res<View>, stage: Res<Stage>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut order: Local<Vec<(f32, u32)>>) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    order.clear();
    let depth = |p: Vec3| return (p - view.pos).dot(view.fwd);
    // Machines and planes: solid things that a shot may pass behind.
    let solid: Vec<(Vec3, f32, f32)> = sprites.list.iter().filter(|q| return q.par.x == 0.0 && q.pos.w > 4.0).map(|q| return (q.pos.truncate(), q.pos.w, depth(q.pos.truncate()))).collect();
    for (i, q) in sprites.list.iter().enumerate() {
        let long = matches!(q.par.x as u32, 3 | 5 | 7);
        let mid = q.pos.truncate() + if long { q.rot.truncate() * 0.5 } else { Vec3::ZERO };
        let z = depth(mid);
        // Behind the camera or lost in the haze.
        if z < 4.0 || z > 560.0 {
            continue;
        }
        if q.par.x == SHOT {
            // Enemy fire is drawn over smoke and explosions, but behind any plane or machine that is
            // in front of it.
            let to = (mid - view.pos) / z;
            let front = solid.iter().filter(|(p, r, d)| return *d < z - r * 0.4 && ((p - view.pos) / *d - to).length() < (r + q.pos.w) / *d).map(|s| return s.2).fold(0.0, f32::max);
            order.push((if front > 0.0 { front + 0.01 } else { z * 0.001 - 100.0 }, i as u32));
            continue;
        }
        // Light goes on top of solid things at the same distance.
        let nudge = match q.par.x as u32 {
            0 => 0.0,
            6 => -6.0,
            _ => -q.pos.w * 0.5,
        };
        order.push((z + nudge, i as u32));
    }
    order.sort_unstable_by(|a, b| return b.0.total_cmp(&a.0));
    let skip = order.len().saturating_sub(MAX_SPRITES);
    let mut out: Vec<Quad> = order[skip..].iter().map(|&(_, i)| return sprites.list[i as usize]).collect();
    if out.is_empty() {
        out.push(Quad::default());
    }
    if let Some(mut b) = buffers.get_mut(&stage.quads) {
        *b = ShaderBuffer::from(out);
    }
    sprites.list.clear();
}
