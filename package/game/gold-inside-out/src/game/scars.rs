//! Marks that fights leave on the valley.
//! Shots,
//! bombs,
//! wrecks and falling towers ask for them
//! here,
//! and they are made a few at a time,
//! so a busy moment never holds up a frame.
use super::*;
use crate::tuning as t;
use crate::world::terrain::WATER;
use std::collections::VecDeque;

#[derive(Message, Clone, Copy, Debug)]
pub enum Scar {
    /// Black ground out to `r`.
    /// `heat` from 0 to 1;
    /// trees burn from 0.3.
    Burn { at: Vec3, r: f32, heat: f32 },
    /// A crater of radius `r` in ground burnt out to `burn`.
    Crater { at: Vec3, r: f32, burn: f32 },
    /// Dead ground around a building that comes down.
    Ash { site: usize },
}

#[derive(Resource, Default)]
pub struct Waiting(VecDeque<Scar>);

pub fn plug(app: &mut App) {
    app.add_message::<Scar>().init_resource::<Waiting>().add_systems(FixedUpdate, mark.in_set(Step::Last));
}

/// Drop what still waits,
/// for a new game.
pub fn forget(world: &mut World) {
    world.insert_resource(Waiting::default());
    if let Some(mut m) = world.get_resource_mut::<Messages<Scar>>() {
        m.clear();
    }
}

pub fn mark(mut asks: MessageReader<Scar>, mut waiting: ResMut<Waiting>, mut terrain: ResMut<Terrain>, mut blaze: ResMut<super::blaze::Blaze>, mut fx: MessageWriter<Fx>) {
    waiting.0.extend(asks.read().copied());
    // Work done this step: a crater costs far more than a burn.
    let mut left = 5;
    while left > 0 {
        let Some(s) = waiting.0.pop_front() else { break };
        match s {
            Scar::Burn { at, r, heat } => {
                left -= if r > 9.0 { 4 } else { 1 };
                if at.z > terrain.surface(at.truncate()) + r + 4.0 {
                    continue;
                }
                terrain.burn(at.truncate(), r, heat);
                if heat >= 0.5 {
                    blaze.spend(at.truncate(), r * 0.75);
                }
            }
            Scar::Crater { at, r, burn } => {
                left -= 5;
                blaze.spend(at.truncate(), burn * 0.75);
                let ground = terrain.surface(at.truncate());
                if ground <= WATER || at.z > ground + r * 1.5 {
                    // Over water, or too high to dig.
                    terrain.burn(at.truncate(), burn, 0.9)
                } else {
                    terrain.blast(at.truncate(), r, r * t::CRATER_DEEP, burn)
                }
            }
            Scar::Ash { site } => {
                left -= 2;
                for (p, r) in terrain.ash(site) {
                    waiting.0.push_back(Scar::Burn { at: p.extend(0.0), r, heat: 0.95 });
                }
            }
        }
    }
    // Trees burn down one after the other.
    if terrain.scars.kindling() {
        for _ in 0..2 {
            if let Some(l) = terrain.burn_down() {
                fx.write(Fx::Burn { at: l.at, tall: l.tall });
            }
        }
    }
}
