//! What is shot down keeps going:
//! it falls with the movement it had,
//! turning over,
//! until it meets
//! the land or the water.
use super::foes::FoeKind;
use super::planes::Kind;
use super::scars::Scar;
use super::*;
use crate::maths::Same;
use crate::tuning as t;
use crate::world::terrain::WATER;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Plane(Kind),
    Foe(FoeKind),
}
#[derive(Component, Clone, Copy, Debug)]
pub struct Wreck {
    pub what: What,
    pub vel: Vec3,
    pub turn: Quat,
    /// Turning,
    /// in radians per second around each axis.
    pub spin: Vec3,
    pub size: f32,
    /// The number stamped on it,
    /// if a factory built it.
    pub number: u32,
}
impl Wreck {
    pub fn new(what: What, vel: Vec3, turn: Quat, size: f32) -> Self {
        // It rolls over the way it was going.
        let spin = Vec3::new(-1.1, (vel.x * 0.07).clamp(-3.0, 3.0) + if vel.x < 0.0 { -1.2 } else { 1.2 }, vel.x * -0.012);
        Wreck { what, vel, turn, spin, size, number: 0 }
    }
}

pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, fall.in_set(Step::Last).after(super::planes::warn).before(super::scars::mark));
}

fn fall(mut commands: Commands, time: Res<Time>, terrain: Res<Terrain>, mut wrecks: Query<(Entity, &mut Wreck, &mut Body)>, mut fx: MessageWriter<Fx>, mut scars: MessageWriter<Scar>) {
    let dt = time.delta_secs();
    for e in in_order(wrecks.iter().map(|(e, _, b)| (e, b))) {
        let Ok((_, mut w, mut b)) = wrecks.get_mut(e) else { continue };
        b.prev = b.pos;
        w.vel.z -= t::GRAVITY * 0.8 * dt;
        // Broken wings are a brake.
        let slow = (-0.35 * dt).expo();
        w.vel = Vec3::new(w.vel.x * slow, w.vel.y * slow, w.vel.z);
        b.pos += w.vel * dt;
        let s = w.spin * dt;
        w.turn = (Quat::from_xyzw(s.x * 0.5, s.y * 0.5, s.z * 0.5, 1.0).normalize() * w.turn).normalize();
        let ground = terrain.surface(b.pos.truncate());
        if b.pos.z > ground + w.size * 0.25 {
            continue;
        }
        let at = b.pos.with_z(ground);
        if ground <= WATER {
            fx.write(Fx::Splash { at, size: w.size * 1.1 });
        } else {
            scars.write(Scar::Crater { at, r: w.size * 0.36, burn: w.size * 1.25 });
        }
        fx.write(Fx::Boom { at: at + Vec3::Z * 1.5, size: w.size * 0.9, vel: w.vel.with_z(0.0) * 0.5 });
        commands.entity(e).despawn();
    }
}
