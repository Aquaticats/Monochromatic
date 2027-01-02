//! Guns turn only so far,
//! whoever holds the stick,
//! and holes in the hull let the fuel out.
use bevy::prelude::*;
use gold_inside_out::game::arms::Stance;
use gold_inside_out::game::bot::Bot;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{KINDS, Kind, MOST_KINDS, Plane, full_hull, leak, thirst};
use gold_inside_out::game::sights::{between, limit, way_of};
use gold_inside_out::game::weapons::{Gun, Shot, Sort};
use gold_inside_out::game::wing::Wingman;
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::buildings::Kind as Built;
use std::collections::BTreeSet;
mod common;
use common::Game;

const HIGH: f32 = t::CEILING - 12.0;

fn own(s: &Shot) -> bool {
    return !s.foe && matches!(s.sort, Sort::Bolt { .. } | Sort::Flame { .. } | Sort::Slug { .. } | Sort::Ball { .. } | Sort::Missile { .. })
}

/// Shoot once at these angles,
/// and give the ways the shots went as the plane sees them.
fn volley(kind: Kind, aim: Option<Vec2>, speed: f32) -> Vec<Vec3> {
    let mut g = Game::new();
    let e = g.put(0.0, 600.0, HIGH, speed);
    g.with(e, |p| p.kind = kind);
    // Without anything to chase a missile leaves the way you point, as every shot does.
    for s in &mut g.w().resource_mut::<gold_inside_out::game::sites::Sites>().list {
        s.fall = Some(1.0);
    }
    *g.w().resource_mut::<Pilot>() = Pilot { guns: true, aim, ..default() };
    g.run(1.0 / 60.0);
    let vel = g.plane(e).air.vel;
    let w = g.w();
    return w.query::<&Shot>().iter(w).filter(|s| return own(s)).map(|s| return (s.vel - vel).normalize()).collect()
}

#[test]
fn guns_go_where_you_point_and_stop_at_the_edge_of_their_cone() {
    // Those whose shots leave straight ahead. The others have tests of their own.
    for kind in [Kind::Kestrel, Kind::Cinder, Kind::Longbow, Kind::Falcon] {
        let cone = kind.arm().cone(&Upgrades::default());
        for (x, y) in [(0.0, 0.0), (5.0, 3.0), (-9.0, -6.0), (0.0, cone - 0.5), (40.0, 0.0), (-80.0, 30.0), (10.0, -85.0), (170.0, 0.0)] {
            for speed in [0.0, 60.0] {
                let ask = way_of(Vec2::new(x, y));
                let want = limit(ask, Vec3::Y, cone);
                let shots = volley(kind, Some(Vec2::new(x, y)), speed);
                assert!(!shots.is_empty(), "{kind:?} did not fire");
                for s in shots {
                    assert!(between(s, Vec3::Y) <= cone + 1.0, "{kind:?} at {x} {y}: {} degrees from ahead", between(s, Vec3::Y));
                    // Burning fuel leaves two nozzles that point at each other, and flutters.
                    let loose = if kind == Kind::Cinder { 5.5 } else { 1.2 };
                    assert!(between(s, want) < loose, "{kind:?} at {x} {y}: {} degrees off", between(s, want));
                }
            }
        }
    }
}

/// Does lightning strike something at this angle,
/// with these upgrades?
fn strikes(deg: Vec2, far: f32, reach: usize) -> bool {
    let mut g = Game::new();
    let e = g.put(0.0, 600.0, HIGH, 0.0);
    g.with(e, |p| p.kind = Kind::Tempest);
    g.w().resource_mut::<Upgrades>().arms[Kind::Tempest as usize] = [0, 0, reach];
    let nose = g.pos(e) + Vec3::Y * 0.88 * t::PLANE_SIZE;
    let f = g.foe(FoeKind::Wraith, nose + way_of(deg) * far);
    let before = g.w().get::<Foe>(f).unwrap().hull;
    *g.w().resource_mut::<Pilot>() = Pilot { guns: true, aim: Some(deg), ..default() };
    g.run(1.0 / 60.0);
    g.run(1.0 / 60.0);
    return g.w().get::<Foe>(f).is_none_or(|foe| return foe.hull < before)
}

#[test]
fn lightning_starts_short_and_narrow_and_grows_with_upgrades() {
    // To the side and up count the same.
    for way in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        assert!(strikes(way * 8.0, 40.0, 0));
        assert!(!strikes(way * 26.0, 40.0, 0), "too wide {way}");
        assert!(strikes(way * 26.0, 40.0, 3), "not wide enough {way}");
    }
    assert!(!strikes(Vec2::ZERO, 70.0, 0), "too far");
    assert!(strikes(Vec2::ZERO, 70.0, 3), "not far enough");
}

#[test]
fn cones_differ_as_agreed() {
    let (new, full) = (Upgrades::default(), Upgrades { arms: [[3; 3]; MOST_KINDS], ..default() });
    let c = |k: Kind, up: &Upgrades| return k.arm().cone(up);
    assert!(c(Kind::Tempest, &new) < c(Kind::Kestrel, &new));
    // Straight ahead, Tempest and Falcon end up the widest; side guns and bombs have cones of their own.
    let ahead = |k: &Kind| return !k.arm().both() && *k != Kind::Anvil;
    let least = c(Kind::Tempest, &full).min(c(Kind::Falcon, &full));
    assert!(KINDS.into_iter().filter(ahead).all(|k| return matches!(k, Kind::Tempest | Kind::Falcon) || c(k, &full) < least));
}

/// Whole games flown by the computer:
/// nobody ever shoots outside its cone.
fn everyone_keeps_to_the_cone(late: f32, second: Kind) {
    let mut g = Game::whole();
    let mut bot = Bot::with(&std::iter::once(second).chain(KINDS).collect::<Vec<_>>());
    bot.late = late;
    g.w().insert_resource(bot);
    let mut known: BTreeSet<Entity> = BTreeSet::new();
    let land = common::land();
    let (mut mine, mut theirs, mut turned, mut copies) = (0, 0, 0, 0);
    let mut lead = None;
    for _ in 0..60 * 170 {
        g.0.update();
        if matches!(g.mode(), Mode::Won | Mode::Lost) {
            break;
        }
        let w = g.w();
        let up = *w.resource::<Upgrades>();
        let (pilot, wing) = (*w.resource::<Pilot>(), w.resource::<Wingman>().stick);
        let planes: Vec<(Plane, Vec3)> = w.query::<(&Plane, &Body)>().iter(w).map(|(p, b)| return (p.clone(), b.pos)).collect();
        let foes: Vec<(FoeKind, Vec3, Vec3, Vec3)> = w.query::<(&Foe, &Body)>().iter(w).map(|(f, b)| return (f.kind, b.pos, f.vel, f.nose())).collect();
        let all: Vec<(Entity, Shot, Vec3)> = w.query::<(Entity, &Shot, &Body)>().iter(w).map(|(e, s, b)| return (e, *s, b.prev)).collect();
        // The step in which the planes change places does not say who fired.
        let first = w.query::<(Entity, &Plane)>().iter(w).find(|(_, p)| return p.lead).map(|x| return x.0);
        let swapped = std::mem::replace(&mut lead, first) != first;
        for (e, s, from) in &all {
            if !known.insert(*e) || swapped {
                continue;
            }
            if matches!(s.sort, Sort::Bolt { done: 1.., .. }) {
                continue; // It has glanced off something in the very step that fired it.
            }
            if own(s) {
                let Some((p, _)) = planes.iter().find(|(p, _)| return p.lead == s.lead) else { continue };
                let cone = p.kind.arm().cone(&up);
                // A shot moves in the same step that fires it, so its fall counts a little.
                let way = s.vel - p.air.vel;
                let mid = p.kind.arm().mid(&Stance { terrain: &land, at: *from, vel: p.air.vel, nose: Vec3::Y, to: Some(way) });
                // The kick of a cannon has already changed the plane's own movement, and a missile has turned for one step already.
                let give = match p.kind {
                    Kind::Longbow => 3.0,
                    Kind::Falcon => 6.0,
                    _ => 1.6,
                };
                assert!(between(way, mid) <= cone + give, "{:?} fired {} degrees off", p.kind, between(way, mid));
                let stick = if s.lead { pilot } else { wing };
                turned += stick.aim.is_some_and(|a| return a.length() > 1.0) as u32;
                mine += 1;
            } else if s.foe && matches!(s.sort, Sort::Flame { .. } | Sort::Slug { .. } | Sort::Ball { .. } | Sort::Missile { .. }) {
                // The enemy's copies of our planes.
                let by = |k: &FoeKind| matches!((s.sort, k), (Sort::Flame { .. }, FoeKind::Rival(Kind::Cinder)) | (Sort::Slug { .. }, FoeKind::Rival(Kind::Longbow)) | (Sort::Ball { .. }, FoeKind::Rival(Kind::Broadside)) | (Sort::Missile { .. }, FoeKind::Rival(Kind::Falcon)));
                let Some(f) = foes.iter().filter(|f| return by(&f.0)).min_by(|a, b| return a.1.distance(*from).total_cmp(&b.1.distance(*from))) else { continue };
                let (FoeKind::Rival(kind), true) = (f.0, f.1.distance(*from) < t::PLANE_SIZE * 1.4) else { continue };
                let way = s.vel - f.2;
                let mid = kind.arm().mid(&Stance { terrain: &land, at: *from, vel: f.2, nose: f.3, to: Some(way) });
                let loose = if kind == Kind::Cinder { 7.0 } else { 3.5 };
                assert!(between(way, mid) <= t::rival(kind).cone + loose, "rival {kind:?} fired {} degrees off", between(way, mid));
                copies += 1;
            } else if let Sort::Foe { by } = s.sort {
                let (kind, st) = match by {
                    Gun::Wraith => (FoeKind::Wraith, t::WRAITH),
                    Gun::Scarab => (FoeKind::Scarab, t::SCARAB),
                    _ => continue,
                };
                let fan = if kind == FoeKind::Scarab { t::FAN * 2.0 } else { 0.0 };
                // Several can fly close together: one of them must be able to fire like that. With none
                // near, it was shot down in the same step.
                let Some(off) = foes.iter().filter(|f| return f.0 == kind && f.1.distance(*from) < st.size + 3.0).map(|f| return between(s.vel - f.2, f.3)).min_by(f32::total_cmp) else { continue };
                assert!(off <= st.cone + fan + 3.0, "{by:?} fired {off} degrees off");
                theirs += 1;
            }
        }
        known.retain(|e| return all.iter().any(|a| return a.0 == *e));
    }
    assert!(mine > 200 && turned > 100, "{mine} shots, {turned} of them turned");
    println!("{mine} shots of ours, {turned} turned, {theirs} by their flyers, {copies} by their copies of our planes");
}
#[test]
fn computer_pilots_and_enemy_planes_keep_to_their_cones() {
    everyone_keeps_to_the_cone(0.0, Kind::Cinder);
}
#[test]
fn computer_pilots_and_enemy_planes_keep_to_their_cones_with_side_guns() {
    everyone_keeps_to_the_cone(0.0, Kind::Broadside);
}
#[test]
fn computer_pilots_and_enemy_planes_keep_to_their_cones_with_missiles() {
    everyone_keeps_to_the_cone(0.0, Kind::Falcon);
}
#[test]
fn computer_pilots_and_enemy_planes_keep_to_their_cones_in_a_late_game() {
    everyone_keeps_to_the_cone(50.0, Kind::Tempest);
}

// --- Leaks ----------------------------------------------------------------------------------------

/// Fuel gone after ten seconds of hovering with this share of the hull.
fn gone_in_ten(part: f32) -> f32 {
    let mut g = Game::new();
    let e = g.put(0.0, 600.0, HIGH, 0.0);
    g.with(e, |p| p.hull *= part);
    let before = g.plane(e).fuel;
    g.run(10.0);
    return before - g.plane(e).fuel
}

#[test]
fn the_worse_the_damage_the_faster_the_fuel_runs_out() {
    let whole = gone_in_ten(1.0);
    assert!((whole - thirst(0.0) * 10.0).abs() < 0.1, "a whole plane leaks: {whole}");
    let (scratch, half, wreck) = (gone_in_ten(0.9) - whole, gone_in_ten(0.5) - whole, gone_in_ten(0.1) - whole);
    println!("ten seconds: a scratch {scratch}, half the hull {half}, nearly wrecked {wreck}");
    assert!(scratch > 0.0 && scratch < 0.3);
    assert!(half > scratch * 10.0 && wreck > half * 2.5);
    // A scratched plane still flies nearly as long as a whole one.
    let up = Upgrades::default();
    let mut p = Plane::full(Kind::Kestrel, &up);
    p.hull -= t::GOLEM.shot_damage;
    assert!(leak(&p, &up) < thirst(60.0) * 0.03);
}

#[test]
fn a_parked_plane_keeps_its_fuel_and_repairs_stop_the_leak() {
    let mut g = Game::new();
    let e = g.lead();
    g.with(e, |p| p.hull *= 0.3);
    let before = g.plane(e).fuel;
    g.run(5.0);
    assert_eq!(g.plane(e).fuel, before);
    let up = Upgrades::default();
    let mut p = g.plane(e);
    assert!(leak(&p, &up) > t::LEAK_SAID);
    p.hull = full_hull(p.kind, &up);
    assert_eq!(leak(&p, &up), 0.0);
}

#[test]
fn a_leak_is_said_once_and_the_low_fuel_warning_comes_earlier() {
    let warned = |part: f32| {
        let mut g = Game::new();
        let e = g.put(0.0, 560.0, HIGH, 0.0);
        g.with(e, |p| p.hull *= part);
        let (mut leaks, mut at) = (0, None);
        for _ in 0..60 * 140 {
            g.0.update();
            let fuel = g.plane(e).fuel;
            for f in g.w().resource_mut::<Messages<Fx>>().drain() {
                if let Fx::Low { what, .. } = f {
                    leaks += (what == Short::Leak) as u32;
                    if what == Short::Fuel && at.is_none() {
                        at = Some(fuel);
                    }
                }
            }
            if at.is_some() {
                break;
            }
        }
        return (leaks, at.expect("no warning"))
    };
    let (none, early) = (warned(1.0), warned(0.3));
    assert_eq!((none.0, early.0), (0, 1));
    assert!(early.1 > none.1 * 1.2, "{} against {}", early.1, none.1);
}

#[test]
fn the_other_plane_stops_fighting_and_lines_up_with_a_pad_when_it_runs_dry() {
    let mut g = Game::new();
    let land = common::land();
    let mut pads: Vec<_> = land.sites.iter().filter(|s| return s.kind == Built::Pad).copied().collect();
    pads.sort_by(|a, b| return a.pos.y.total_cmp(&b.pos.y));
    // The pad farthest to one side, with no other one just before it.
    let s = *pads.windows(2).filter(|w| return w[1].pos.y - w[0].pos.y > 290.0).map(|w| return &w[1]).max_by(|a, b| return a.pos.x.abs().total_cmp(&b.pos.x.abs())).unwrap();
    g.put(0.0, s.pos.y - 280.0, 50.0, 20.0);
    let e = g.second(Kind::Tempest);
    g.run(1.0);
    println!("{:?}", g.plane(e).status);
    g.with(e, |p| (p.hull, p.fuel) = (p.hull * 0.25, 14.0));
    for _ in 0..5 {
        g.run(1.0);
        println!("{:?} {:?} fuel {}", g.pos(e), g.plane(e).status, g.plane(e).fuel);
    }
    let at = g.pos(e);
    assert!(g.plane(e).flying());
    assert!((at.x - s.pos.x).abs() < 14.0, "at {at}, the pad is at {}", s.pos);
}
