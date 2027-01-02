//! What one step of the trigger does on every plane.
//!
//! What:
//!     `what_pulling_the_trigger_does.rs` holds the system `fire`:
//!     it asks each plane's weapon to fire when the stick shoots or a blade swings,
//!     takes the shots and hits the weapon made,
//!     and drops a bomb when the stick asks for one.
//! Why:
//!     Your plane and the computer's plane fire by the same rules,
//!     so one system reads the stick for every plane of both sides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function fire(commands, time, pilot, wingman, scroll, up, terrain, sites, tally, planes, foes, hits, fx, scars) { /* ... */ }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/weapons.rs` holds:
///     `Gunner` and `Swing` for one trigger pull,
///     `Pilot` and `Wingman` for who holds the stick,
///     and `bomb_start` for how a bomb leaves a moving plane.
/// Why:
///     `fire` fills a `Gunner` with the plane and the ground around it,
///     and hands the weapon's answer to the resources of `src/game/mod.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './index';
/// ```
use super::*;

/// What:
///     `fn fire` steps every plane's trigger once:
///     it asks the plane's weapon to fire when the stick shoots the guns or a blade is swinging,
///     takes the shots and hits the weapon made,
///     and drops a bomb when the stick asks for one and the rack has one.
/// Why:
///     The computer's plane and yours fire by the same rules,
///     and the share of harm a step has over goes to the next shot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fire(commands, time, pilot, wingman, scroll, up, terrain, sites, tally, planes, foes, hits, fx, scars) { /* ... */ }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn fire(
    mut commands: Commands,
    time: Res<Time>,
    pilot: Res<Pilot>,
    wingman: Res<Wingman>,
    scroll: Res<Scroll>,
    up: Res<Upgrades>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    mut tally: ResMut<Tally>,
    mut planes: Query<(Entity, &mut Plane, &Body)>,
    foes: Query<(Entity, &Foe, &Body)>,
    mut hits: MessageWriter<Hit>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
) {
    let dt = time.delta_secs();
    let list: Vec<Aimed> = seen(foes.iter(), scroll.y).iter().map(Aimed::from).collect();
    for e in in_order(planes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut p, b)) = planes.get_mut(e) else { continue };
        // What a step has over goes to the next shot, so that guns fire as fast as their numbers say.
        p.cool = (p.cool - dt).max(-dt);
        p.bomb_cool = (p.bomb_cool - dt).max(0.0);
        if !p.flying() {
            p.swing = Swing::default();
            continue;
        }
        let lead = p.lead;
        let stick = if lead { *pilot } else { wingman.stick };
        let fires = stick.guns && p.gun_ready();
        if fires || p.swing.on() {
            p.barrel = p.barrel.wrapping_add(fires as u32);
            let arm = p.kind.arm();
            let mut g = Gunner {
                id: b.id,
                left: p.ammo,
                racks: up.bombs,
                aim: stick.aim.map(super::sights::way_of),
                cone: arm.cone(&up),
                terrain: &terrain,
                sites: &sites,
                list: &list,
                at: b.pos,
                vel: p.air.vel,
                turn: p.turn(),
                mid: Vec3::Y,
                barrel: p.barrel,
                lead,
                foe: false,
                force: 1.0,
                level: up.of(p.kind),
                dt,
                weight: p.weight(),
                shots: Vec::new(),
                hits: Vec::new(),
                fx: Vec::new(),
                scars: Vec::new(),
                struck: false,
                swing: None,
            };
            if fires {
                let spent = arm.fire(&mut g);
                p.cool = spent.cool + p.cool.min(0.0);
                p.ammo -= spent.shots.min(p.ammo);
                p.bombs -= spent.bombs.min(p.bombs);
                p.bomb_cool = p.bomb_cool.max(if spent.bombs > 0 { spent.cool } else { 0.0 });
                p.fuel = (p.fuel - spent.fuel).max(0.0);
                p.air.vel += spent.kick;
                // Twin guns count twice, a bolt of lightning once.
                if spent.bombs > 0 {
                    tally.side(lead).bombs += 1;
                } else {
                    tally.side(lead).shots += g.shots.len().max(1) as u32;
                }
            }
            if let Some(s) = g.swing.take() {
                p.swing = s;
            }
            if p.swing.on() {
                p.swing.sweep(&mut g);
            }
            for (s, at) in g.shots {
                commands.spawn((s, Body::at(at)));
            }
            hits.write_batch(g.hits);
            fx.write_batch(g.fx);
            scars.write_batch(g.scars);
            tally.side(lead).hits += g.struck as u32;
        }
        if stick.bombs && p.bomb_ready() {
            p.bombs -= 1;
            p.bomb_cool = t::BOMB_GAP[up.bombs];
            tally.side(lead).bombs += 1;
            commands.spawn((Shot { sort: Sort::Bomb { blast: t::BOMB_BLAST[up.bombs], pull: Vec2::ZERO, big: 0 }, vel: bomb_start(p.air.vel), damage: t::BOMB_DAMAGE[up.bombs], life: 6.0, drop: t::GRAVITY, lead, foe: false }, Body::at(b.pos - Vec3::Z * t::RACK)));
        }
    }
}
