//! What the weapons do:
//! bullets that bounce,
//! lightning that jumps,
//! and pilots that make use of it.
use bevy::prelude::*;
use gold_inside_out::game::arms::Look;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::Kind;
use gold_inside_out::game::sights::angles_of;
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::think::seen;
use gold_inside_out::game::weapons::{Shot, Sort};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::terrain::{Terrain, WATER};
mod common;
use common::{Game, land};

const HIGH: f32 = t::CEILING - 12.0;

fn bullet(g: &mut Game, at: Vec3, vel: Vec3, left: u8, keep: f32) -> Entity {
    return g.w().spawn((Shot { sort: Sort::Bolt { left, done: 0, keep, last: 0 }, vel, damage: 10.0, life: 0.9, drop: 0.0, lead: true, foe: false }, Body::at(at))).id()
}
/// Nothing but enemies to shoot at.
fn no_buildings(g: &mut Game) {
    for s in &mut g.w().resource_mut::<Sites>().list {
        s.fall = Some(1.0);
    }
}
fn arms(g: &mut Game, kind: Kind, steps: [usize; 3]) {
    g.w().resource_mut::<Upgrades>().arms[kind as usize] = steps;
}

#[test]
fn bullets_glance_off_water_and_land_and_lose_force() {
    let land = land();
    // Open water, and a meadow without walls.
    let spots: Vec<Vec2> = (0..600).map(|i| return Vec2::new(((i * 7) % 90) as f32 - 45.0, 200.0 + i as f32 * 3.0)).filter(|p| return land.site_at(*p).is_none()).collect();
    let wet = *spots.iter().find(|p| return (0..20).all(|k| return land.surface(**p + Vec2::Y * k as f32 * 3.0) <= WATER)).unwrap();
    let dry = *spots.iter().find(|p| return (0..20).all(|k| { let q = **p + Vec2::Y * k as f32 * 3.0; return land.surface(q) > WATER + 0.5 && (land.surface(q) - land.surface(**p)).abs() < 1.5 && land.site_at(q).is_none() })).unwrap();
    for p in [wet, dry] {
        let mut g = Game::new();
        g.put(0.0, p.y - 60.0, HIGH, 0.0);
        let e = bullet(&mut g, p.extend(land.surface(p) + 6.0), vec3(0.0, 180.0, -60.0), 1, 0.5);
        g.run(0.25);
        let s = *g.w().get::<Shot>(e).expect("it bounced");
        assert!(matches!(s.sort, Sort::Bolt { left: 0, done: 1, .. }));
        assert_eq!(s.damage, 5.0);
        assert!(s.vel.z > -10.0 && s.vel.y > 100.0, "{}", s.vel);
        // The second time it is spent.
        let mut bounced = Game::new();
        bounced.put(0.0, p.y - 60.0, HIGH, 0.0);
        let bounced_shot = bullet(&mut bounced, p.extend(land.surface(p) + 6.0), vec3(0.0, 180.0, -60.0), 0, 0.5);
        bounced.run(0.25);
        assert!(bounced.w().get_entity(bounced_shot).is_err());
    }
    // Straight down into the water there is nothing to glance off.
    let mut g = Game::new();
    g.put(0.0, wet.y - 60.0, HIGH, 0.0);
    let e = bullet(&mut g, wet.extend(WATER + 6.0), vec3(0.0, 60.0, -170.0), 3, 0.5);
    g.run(0.25);
    assert!(g.w().get_entity(e).is_err());
}

#[test]
fn a_bullet_hits_one_enemy_and_goes_on_to_the_next() {
    let mut g = Game::new();
    g.put(-40.0, 600.0, HIGH, 0.0);
    let a = g.foe(FoeKind::Scarab, vec3(0.0, 660.0, HIGH));
    let hull = |game: &mut Game, e: Entity| return game.w().get::<Foe>(e).unwrap().hull;
    let before = hull(&mut g, a);
    // A little left of the middle: it leaves to the left.
    let e = bullet(&mut g, vec3(-4.0, 640.0, HIGH), vec3(0.0, 200.0, 0.0), 2, 0.8);
    g.run(5.0 / 60.0);
    assert!(hull(&mut g, a) < before);
    let s = *g.w().get::<Shot>(e).expect("it goes on");
    assert!(s.vel.x < -20.0, "{}", s.vel);
    let at = g.pos(e);
    let b = g.foe(FoeKind::Scarab, at + s.vel * 0.12);
    let second_before = hull(&mut g, b);
    g.run(0.25);
    assert!((second_before - hull(&mut g, b) - 8.0).abs() < 0.01, "the second hit has the force that was left");
}

#[test]
fn own_bullets_never_hurt_own_planes() {
    for left in [0, 4] {
        let mut g = Game::new();
        let lead = g.put(0.0, 600.0, HIGH, 0.0);
        let second = g.second(Kind::Tempest);
        g.with(second, |p| p.safe = 0.0);
        let hull = (g.plane(lead).hull, g.plane(second).hull);
        for who in [lead, second] {
            let at = g.pos(who);
            for way in [Vec3::Y, Vec3::X, Vec3::NEG_Y, Vec3::NEG_Z] {
                bullet(&mut g, at - way * 12.0, way * 200.0, left, 0.9);
            }
        }
        g.run(0.3);
        assert_eq!((g.plane(lead).hull, g.plane(second).hull), hull);
    }
}

#[test]
fn every_step_changes_what_the_weapon_does() {
    // Kestrel: more bullets at once, more bounces, more force.
    let volley = |steps: [usize; 3]| {
        let mut g = Game::new();
        g.put(0.0, 600.0, HIGH, 0.0);
        arms(&mut g, Kind::Kestrel, steps);
        *g.w().resource_mut::<Pilot>() = Pilot { guns: true, ..default() };
        g.run(1.0 / 60.0);
        let w = g.w();
        return w.query::<&Shot>().iter(w).copied().collect::<Vec<_>>()
    };
    let bounces = |s: &Shot| if let Sort::Bolt { left, .. } = s.sort { return left } else { return 0 };
    for k in 1..4 {
        assert_eq!(volley([k, 0, 0]).len(), volley([k - 1, 0, 0]).len() + 1);
        assert!(bounces(&volley([0, k, 0])[0]) > bounces(&volley([0, k - 1, 0])[0]));
        assert!(volley([0, 0, k])[0].damage > volley([0, 0, k - 1])[0].damage);
    }
    // Tempest: a row of enemies, each within a jump of the next.
    let struck = |steps: [usize; 3], apart: f32| {
        let mut g = Game::new();
        let e = g.put(0.0, 600.0, HIGH, 0.0);
        g.with(e, |p| p.kind = Kind::Tempest);
        no_buildings(&mut g);
        arms(&mut g, Kind::Tempest, steps);
        let row: Vec<Entity> = (0..7).map(|i| return g.foe(FoeKind::Scarab, vec3(0.0, 645.0 + i as f32 * apart, HIGH))).collect();
        *g.w().resource_mut::<Pilot>() = Pilot { guns: true, ..default() };
        g.run(2.0 / 60.0);
        return row.into_iter().filter(|each| return g.w().get::<Foe>(*each).unwrap().hull < t::SCARAB.hull).count()
    };
    for k in 0..4 {
        assert_eq!(struck([k, 0, 0], 20.0), t::ARC_JUMPS[k] as usize);
    }
    assert_eq!(struck([3, 0, 0], 32.0), 1, "too far to jump");
    assert_eq!(struck([3, 0, 3], 32.0), t::ARC_JUMPS[3] as usize);
    let strikes = |fast: usize| {
        let mut g = Game::new();
        let e = g.put(0.0, 600.0, HIGH, 0.0);
        g.with(e, |p| p.kind = Kind::Tempest);
        arms(&mut g, Kind::Tempest, [0, fast, 0]);
        let was = g.plane(e).ammo;
        for _ in 0..180 {
            *g.w().resource_mut::<Pilot>() = Pilot { guns: true, ..default() };
            g.run(1.0 / 60.0);
        }
        return was - g.plane(e).ammo
    };
    for k in 1..4 {
        assert!(strikes(k) > strikes(k - 1), "step {k}");
    }
}

/// Where the pilot would point the guns now.
fn choice(g: &mut Game) -> Option<Vec3> {
    let w = g.w();
    let (p, at) = w.query::<(&planes::Plane, &Body)>().iter(w).find(|(p, _)| return p.lead).map(|(p, b)| return (p.clone(), b.pos)).unwrap();
    let list = seen(w.query::<(Entity, &Foe, &Body)>().iter(w), w.resource::<Scroll>().y);
    let look = Look { p: &p, at, up: w.resource::<Upgrades>(), terrain: w.resource::<Terrain>(), sites: w.resource::<Sites>(), foes: &list, flying: Vec::new(), falling: Vec::new(), chased: Vec::new(), thrifty: false, spare: true, prime: None, grip: None, mate: None };
    return p.kind.arm().pick(&look)
}

#[test]
fn pilots_shoot_around_cover_with_bullets_that_bounce() {
    let land = land();
    let (mut found, mut hurt) = (0, 0);
    for i in 0..260 {
        let y = 180.0 + i as f32 * 9.0;
        let x = ((i * 37) % 80) as f32 - 40.0;
        let low = Vec2::new(x * 0.7, y + 75.0);
        let foe = low.extend(land.surface(low) + 3.0);
        let at = Vec2::new(x, y).extend(land.surface(Vec2::new(x, y)).max(12.0) + 9.0);
        if land.site_at(low).is_some() || think::clear(&land, at, foe, 6.0) {
            continue;
        }
        let mut g = Game::new();
        no_buildings(&mut g);
        g.put(at.x, at.y, at.z, 0.0);
        arms(&mut g, Kind::Kestrel, [0, 3, 3]);
        let f = g.foe(FoeKind::Crystal { site: 0 }, foe);
        let Some(way) = choice(&mut g) else { continue };
        found += 1;
        let before = g.w().get::<Foe>(f).map(|target| return target.hull);
        for _ in 0..30 {
            *g.w().resource_mut::<Pilot>() = Pilot { guns: true, aim: Some(angles_of(way)), ..default() };
            g.run(1.0 / 60.0);
        }
        g.run(0.6);
        hurt += (g.w().get::<Foe>(f).map(|target| return target.hull) < before) as u32;
    }
    println!("{found} shots around cover, {hurt} of them hit");
    assert!(found >= 5 && hurt * 10 >= found * 6, "{hurt} of {found}");
}
