//! Putting the valley's machines in place,
//! clearing the air and touching a plane.
//!
//! What:
//!     `muster` spawns every machine that belongs to the valley at the start of a run,
//!     `clear_air` removes the shots and seekers flying at your plane when another takes over,
//!     and `touch` settles mines that went off,
//!     seekers that arrive and planes that fly into a machine.
//! Why:
//!     A run needs its machines placed before they act,
//!     and a change of plane or a collision must take effect at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function muster(world); function clearAir(world); function touch(commands, foes, planes, hits, fx, tally);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe`,
///     its kinds `FoeKind`,
///     its body `Body`,
///     the plane `Plane`,
///     the helpers `foot`,
///     `f_at`,
///     `perch`,
///     `mine_spot` and `around`,
///     the world resources `Stage`,
///     `Terrain`,
///     `Tally`,
///     the works `works::open`,
///     the navigation `Nav` and the sites `Sites`,
///     the messages `Fx` and `Hit`,
///     the weapons `Shot`,
///     `Sort` and `hull_near`,
///     and the tuning table `t`.
/// Why:
///     Placing and touching read the whole valley and write the same messages as every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// Place everything that belongs to the land.
pub fn muster(world: &mut World) {
    let stage = world.resource::<super::Stage>();
    let flyers = stage.0.flyers.clone();
    let (roads, walks, beats, mines, eyes) = (stage.0.roads.clone(), stage.0.walks.clone(), stage.0.beats.clone(), stage.0.mines.clone(), stage.0.eyes_from);
    let sites = world.resource::<Terrain>().sites.clone();
    world.insert_resource(super::works::open(&sites));
    world.insert_resource(super::nav::Nav::default());
    for (i, s) in sites.iter().enumerate() {
        let kind = match s.kind {
            Built::Spire => FoeKind::Crystal { site: i },
            Built::Obelisk if s.pos.y > eyes => FoeKind::Prism { site: i },
            _ => continue,
        };
        world.spawn((Foe::new(kind), Body::at(perch(s, kind))));
    }
    let place = |ecs: &mut World, p: Vec2, kind: FoeKind| {
        let z = ecs.resource::<Terrain>().surface(p) + foot(kind);
        let mut f = Foe::new(kind);
        f.goal = p;
        ecs.spawn((f, Body::at(p.extend(z))));
    };
    for r in roads {
        place(world, r.a, FoeKind::Tank);
    }
    for r in walks {
        place(world, r.a, FoeKind::Golem);
    }
    for b in beats {
        let y = (b.from + b.to) * 0.5;
        let mut f = Foe::new(FoeKind::Boat);
        f.goal = Vec2::new(river_x(y), y);
        world.spawn((f, Body::at(f_at(y))));
    }
    for (x, y, kind) in flyers {
        let mut f = Foe::new(kind);
        f.yaw = PI;
        f.goal = Vec2::new(x, y);
        f.rest = ((y - t::ALARM.0) / t::ALARM.1).max(0.0);
        let at = Vec3::new(x, y, around(world.resource::<Terrain>(), Vec2::new(x, y)) + 18.0);
        world.spawn((f, Body::at(at)));
    }
    for m in mines {
        let spot = mine_spot(world.resource::<Terrain>(), m);
        world.spawn((Foe::new(FoeKind::Mine), Body::at(spot)));
    }
}

/// Remove what is flying at you,
/// when another plane of yours takes over.
pub fn clear_air(world: &mut World) {
    let shots: Vec<Entity> = world.query_filtered::<Entity, With<Shot>>().iter(world).collect();
    let seekers: Vec<Entity> = world.query::<(Entity, &Foe)>().iter(world).filter(|(_, f)| return f.kind == FoeKind::Seeker).map(|(e, _)| return e).collect();
    for e in shots.into_iter().chain(seekers) {
        world.despawn(e);
    }
}

/// Mines that went off,
/// seekers that arrive,
/// and planes that fly into machines.
pub fn touch(mut commands: Commands, foes: Query<(Entity, &Foe, &Body)>, planes: Query<(Entity, &Plane, &Body)>, mut hits: MessageWriter<Hit>, mut fx: MessageWriter<Fx>, mut tally: ResMut<Tally>) {
    let mine = in_order(planes.iter().filter(|(_, p, _)| return p.flying()).map(|(e, _, b)| return (e, b)));
    for e in in_order(foes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, f, b)) = foes.get(e) else { continue };
        if f.hull < 0.0 {
            // A mine that felt a plane.
            for &who in &mine {
                let d = planes.get(who).expect("every plane in this touch came from the planes query, so it is still there").2.pos.distance(b.pos);
                if d < t::MINE_BLAST {
                    hits.write(Hit::Plane { who, amount: t::MINE.shot_damage * (1.0 - 0.5 * d / t::MINE_BLAST), cause: Cause::Shots });
                }
            }
            commands.entity(e).despawn();
            continue;
        }
        let st = f.stats();
        for &who in &mine {
            let (_, p, pb) = planes.get(who).expect("every plane in this touch came from the planes query, so it is still there");
            if p.safe > 0.0 {
                continue;
            }
            if f.kind == FoeKind::Seeker {
                if hull_near(p, pb.pos, b.pos) || hull_near(p, pb.pos, (b.pos + b.prev) * 0.5) {
                    hits.write(Hit::Plane { who, amount: st.shot_damage, cause: Cause::Shots });
                    fx.write(Fx::Boom { at: b.pos, size: 3.6, vel: p.air.vel });
                    tally.foe_hits += 1;
                    commands.entity(e).despawn();
                    break;
                }
            } else if pb.pos.distance(b.pos) < st.size * st.hit * 0.62 + t::PLANE_SIZE * 0.42 {
                hits.write(Hit::Plane { who, amount: f32::INFINITY, cause: Cause::Ram });
                hits.write(Hit::Foe { who: e, amount: 1000.0, at: b.pos, lead: p.lead });
                fx.write(Fx::Boom { at: b.pos, size: st.size, vel: (p.air.vel + f.vel) * 0.5 });
            }
        }
    }
}
