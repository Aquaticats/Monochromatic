//! Fire:
//! Cinder's flame,
//! what it lights,
//! and how far that spreads.
use bevy::prelude::*;
use gold_inside_out::game::blaze::{Blaze, CELL, Light, Lit};
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{Kind, Plane};
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::weapons::{Shot, Sort};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::terrain::{Terrain, WATER};
mod common;
use common::{Game, land};

const HIGH: f32 = t::CEILING - 12.0;

/// A game with a Cinder of yours in the air.
fn cinder(x: f32, y: f32, z: f32, speed: f32) -> (Game, Entity) {
    let mut g = Game::new();
    let e = g.lead();
    let w = g.w();
    let old = w.get::<Plane>(e).unwrap().clone();
    let new = Plane { status: old.status, lead: true, ..Plane::full(Kind::Cinder, &Upgrades::default()) };
    *w.get_mut::<Plane>(e).unwrap() = new;
    g.put(x, y, z, speed);
    return (g, e)
}
fn puffs(g: &mut Game) -> Vec<Vec3> {
    let w = g.w();
    return w.query::<(&Shot, &Body)>().iter(w).filter(|(s, _)| matches!(s.sort, Sort::Flame { .. })).map(|(_, b)| return b.pos).collect()
}
/// A dry meadow with this much of the same around it.
fn meadow(land: &Terrain, wide: i32) -> Vec2 {
    return (0..4000)
        .map(|i| return Vec2::new(((i * 13) % 100) as f32 - 50.0, 220.0 + i as f32 * 0.45))
        .find(|p| return (-wide..=wide).all(|x| return (-wide..=wide).all(|y| return land.tinder(*p + Vec2::new(x as f32, y as f32) * CELL, CELL * 0.5).0 > 0.6)))
        .expect("a meadow")
}
/// Set the ground on fire at one spot,
/// and let it burn out.
/// Gives back the squares that burnt and the time.
fn burn_out(g: &mut Game, at: Vec2, sticky: usize) -> (u32, f32) {
    g.w().resource_mut::<Upgrades>().arms[Kind::Cinder as usize][2] = sticky;
    g.w().write_message(Light { what: Lit::Ground(at), more: 9.0, stay: 0.0, rate: 0.0, lead: true });
    g.run(0.1);
    let mut time = 0.1;
    while !g.w().resource::<Blaze>().list.is_empty() && time < 60.0 {
        g.run(0.5);
        time += 0.5;
    }
    return (g.w().resource::<Blaze>().count, time)
}

#[test]
fn a_flame_reaches_farther_ahead_of_a_slow_plane() {
    let mut reach = Vec::new();
    for speed in [0.0, 60.0] {
        let (mut g, e) = cinder(0.0, 600.0, HIGH, speed);
        g.w().resource_mut::<Pilot>().guns = true;
        g.w().resource_mut::<Pilot>().throttle = 0.0;
        g.run(1.2);
        let at = g.pos(e);
        let far = puffs(&mut g).into_iter().map(|p| return p.y - at.y).fold(0.0, f32::max);
        reach.push(far);
    }
    assert!((50.0..75.0).contains(&reach[0]), "{reach:?}");
    assert!(reach[1] < reach[0] - 8.0 && reach[1] > 25.0, "{reach:?}");
}

#[test]
fn the_flame_burns_the_fuel_of_the_engine_and_nothing_is_kept_back_for_you() {
    let (mut g, e) = cinder(0.0, 600.0, HIGH, 0.0);
    let before = g.plane(e).fuel;
    g.run(2.0);
    let idle = before - g.plane(e).fuel;
    g.w().resource_mut::<Pilot>().guns = true;
    let idle_fuel = g.plane(e).fuel;
    g.run(2.0);
    let fired = idle_fuel - g.plane(e).fuel;
    assert!((fired - idle - 2.0 * t::FLAME_FUEL).abs() < 0.6, "{idle} {fired}");
    assert_eq!(g.plane(e).ammo, 0);
    // Down to the last drop.
    g.w().get_mut::<Plane>(e).unwrap().fuel = 1.0;
    g.run(1.0);
    assert_eq!(g.plane(e).fuel, 0.0);
    g.run(1.0);
    assert!(puffs(&mut g).is_empty());
}

#[test]
fn what_the_flame_touched_burns_on_without_it() {
    let (mut g, _) = cinder(0.0, 600.0, HIGH, 0.0);
    let foe = g.foe(FoeKind::Golem, vec3(0.0, 640.0, HIGH));
    g.w().resource_mut::<Pilot>().guns = true;
    for _ in 0..60 {
        g.run(1.0 / 60.0);
        // Hold it there.
        if let Some(mut b) = g.w().get_mut::<Body>(foe) {
            b.jump(vec3(0.0, 640.0, HIGH));
        }
    }
    g.w().resource_mut::<Pilot>().guns = false;
    g.run(1.0);
    let f = g.w().get::<Foe>(foe).unwrap().clone();
    assert!(f.burns.on());
    g.run(1.0);
    let later = g.w().get::<Foe>(foe).unwrap().clone();
    let lost = f.hull - later.hull;
    assert!((lost - t::FLAME_BURN[0]).abs() < 1.0 || !later.burns.on() && lost > 1.0, "{lost}");
    g.run(t::FLAME_STAY[0] + 0.5);
    let end = g.w().get::<Foe>(foe).unwrap().clone();
    assert!(!end.burns.on());
    g.run(1.0);
    assert_eq!(g.w().get::<Foe>(foe).unwrap().hull, end.hull);
}

#[test]
fn fire_spreads_over_a_meadow_and_dies_down() {
    let land = land();
    let at = meadow(&land, 4);
    let mut g = Game::new();
    g.put(-60.0, at.y - 60.0, HIGH, 0.0);
    let (count, time) = burn_out(&mut g, at, 0);
    assert!((3..60).contains(&count), "{count} squares");
    assert!((3.0..40.0).contains(&time), "{time} s");
    // The black ground stays, and does not burn again.
    let (again, _) = burn_out(&mut g, at, 0);
    assert_eq!(again, count);
    // Exactly the same the next time.
    let mut h = Game::new();
    h.put(-60.0, at.y - 60.0, HIGH, 0.0);
    assert_eq!(burn_out(&mut h, at, 0), (count, time));
    // Sticky fire goes farther.
    let mut sticky = Game::new();
    sticky.put(-60.0, at.y - 60.0, HIGH, 0.0);
    let (far, _) = burn_out(&mut sticky, at, 3);
    assert!(far > count * 2, "{count} and {far} squares");
}

#[test]
fn water_and_stone_do_not_burn() {
    let land = land();
    let wet = (0..600).map(|i| return Vec2::new(((i * 7) % 90) as f32 - 45.0, 200.0 + i as f32 * 3.0)).find(|p| return land.solid(*p) < WATER - 0.5).unwrap();
    let pad = land.sites[0].pos;
    for p in [wet, pad] {
        let mut g = Game::new();
        g.put(0.0, p.y + 200.0, HIGH, 0.0);
        assert_eq!(burn_out(&mut g, p, 3).0, 0);
    }
}

#[test]
fn burning_ground_hurts_tanks_and_the_walls_beside_it() {
    let land = land();
    let at = meadow(&land, 3);
    let mut g = Game::new();
    g.put(-60.0, at.y - 60.0, HIGH, 0.0);
    let tank = g.foe(FoeKind::Tank, at.extend(land.surface(at) + 3.0));
    let hull = t::TANK.hull;
    g.w().write_message(Light { what: Lit::Ground(at), more: 9.0, stay: 0.0, rate: 0.0, lead: true });
    g.run(1.5);
    let now = g.w().get::<Foe>(tank).map_or(0.0, |f| return f.hull);
    assert!(now < hull - 4.0, "{now} of {hull}");
    // A building with grass at its foot.
    let (i, spot) = land
        .sites
        .iter()
        .enumerate()
        .filter(|(_, s)| return t::site_stats(s.kind).goal)
        .find_map(|(i, s)| return (0..64).map(|k| return s.pos + Vec2::from_angle(k as f32 * 0.098) * (s.r + 2.0)).find(|p| return land.tinder(*p, CELL * 0.5).0 > 0.9).map(|p| return (i, p)))
        .unwrap();
    let mut near_wall = Game::new();
    near_wall.put(-60.0, spot.y - 60.0, HIGH, 0.0);
    let before = near_wall.w().resource::<Sites>().list[i].hull;
    for k in 0..12 {
        near_wall.w().write_message(Light { what: Lit::Ground(spot + Vec2::from_angle(k as f32 * 0.52) * CELL), more: 9.0, stay: 0.0, rate: 0.0, lead: true });
    }
    near_wall.run(3.0);
    let (hull_after, count) = (near_wall.w().resource::<Sites>().list[i].hull, near_wall.w().resource::<Blaze>().count);
    assert!(hull_after < before - 5.0, "{:?}: {hull_after} of {before}, {count} squares burnt", land.sites[i]);
}

#[test]
fn a_cinder_that_flies_itself_keeps_fuel_for_the_way_home() {
    let mut g = Game::new();
    let e = g.second(Kind::Cinder);
    // Far from any building that it could be after.
    g.put(0.0, 1690.0, HIGH, 0.0);
    let to = g.pos(e);
    g.foe(FoeKind::Golem, to + Vec3::Y * 40.0);
    g.w().get_mut::<Plane>(e).unwrap().fuel = 14.0;
    g.run(1.0);
    assert!(puffs(&mut g).is_empty());
    g.w().get_mut::<Plane>(e).unwrap().fuel = 150.0;
    let mut fired = false;
    for _ in 0..240 {
        g.run(1.0 / 60.0);
        fired |= !puffs(&mut g).is_empty();
    }
    assert!(fired);
}
