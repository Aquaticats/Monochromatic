//! Handing out the harm shots did to the enemy's machines.
//!
//! What:
//!     `hurting_the_foes.rs` holds the system `hurt_foes`:
//!     it reads every hit of this step,
//!     takes the harm off the enemy machines it lands on,
//!     tears down those whose hull is gone,
//!     and pays their gold.
//! Why:
//!     Shots,
//!     bursts and fire all report the same `Hit` messages,
//!     so one system takes them off the enemy's hull and counts what it killed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hurtFoes(commands, hits, foes, goals, wallet, tally, fx, scars) { /* ... */ }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/weapons.rs` holds:
///     `Foe` for the machine that takes the harm,
///     `Hit` and `Lit` for what the hits say,
///     and `Goals`,
///     `Wallet` and `Tally` for what a kill pays.
/// Why:
///     `hurt_foes` takes the harm off each `Foe` it read,
///     adds the gold to `Wallet` and leaves a wreck or a burn behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './index';
/// ```
use super::*;

/// Hand out damage to the enemy's machines.
pub fn hurt_foes(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    mut foes: Query<(Entity, &mut Foe, &Body)>,
    mut goals: ResMut<Goals>,
    mut wallet: ResMut<Wallet>,
    mut tally: ResMut<Tally>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
) {
    /// What:
    ///     `enum How` says how a hit was dealt:
    ///     by one shot,
    ///     by a burst,
    ///     or by fire.
    /// Why:
    ///     A burst counts a bomb hit and a shot lights the enemy's flash,
    ///     and fire does neither.
    #[derive(PartialEq)]
    enum How {
        /// A shot of yours hit it.
        Shot,
        /// It was caught in a burst.
        Blast,
        /// It is burning and takes harm over time.
        Fire,
    }
    let mut deal: Vec<(Entity, f32, bool, How)> = Vec::new();
    for h in hits.read() {
        match *h {
            Hit::Foe { who, amount, lead, .. } => deal.push((who, amount, lead, How::Shot)),
            Hit::Scorch { what: Lit::Foe(who), amount, lead } => deal.push((who, amount, lead, How::Fire)),
            Hit::Blast { at, radius, amount, lead } => {
                for e in in_order(foes.iter().map(|(e, _, b)| return (e, b))) {
                    let (_, f, b) = foes.get(e).expect("every enemy in this blast came from the foes query, so it is still there");
                    let d = (b.pos.distance(at) - f.stats().size * 0.6).max(0.0);
                    if d < radius {
                        deal.push((e, amount * (1.0 - 0.55 * d / radius), lead, How::Blast));
                    }
                }
            }
            _ => {}
        }
    }
    for (who, amount, lead, how) in deal {
        let Ok((_, mut f, b)) = foes.get_mut(who) else { continue };
        if f.hull <= 0.0 {
            continue;
        }
        f.hull -= amount;
        if how != How::Fire {
            f.flash = 1.0;
        }
        if how == How::Blast {
            tally.side(lead).bomb_hits += 1;
        }
        if f.hull > 0.0 {
            continue;
        }
        let st = f.stats();
        commands.entity(who).despawn();
        if f.kind == super::foes::FoeKind::Seeker {
            fx.write(Fx::Boom { at: b.pos, size: 2.6, vel: f.vel * 0.4 });
            continue;
        }
        if f.kind.flies() {
            tally.flyers += 1;
            tally.flyer_seconds += f.age;
        }
        tally.side(lead).machines += 1;
        goals.foes += 1;
        let gold = f.gold();
        if gold > 0 {
            wallet.gold += gold;
            wallet.earned += gold;
            fx.write(Fx::Coins { at: b.pos, gold });
        }
        fx.write(Fx::Boom { at: b.pos, size: st.size * 0.95, vel: f.vel });
        if f.kind.flies() {
            // It keeps going, and falls.
            commands.spawn((Wreck { number: f.number, ..Wreck::new(What::Foe(f.kind), f.vel, Quat::from_rotation_z(f.yaw) * Quat::from_rotation_x(f.lean.x) * Quat::from_rotation_y(f.lean.y), st.size) }, Body::at(b.pos)));
        } else {
            // A wreck near the ground burns it.
            scars.write(Scar::Burn { at: b.pos, r: st.size * 1.25, heat: 1.0 });
        }
    }
}
