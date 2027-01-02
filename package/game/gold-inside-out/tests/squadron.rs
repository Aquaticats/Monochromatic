//! The five planes that came last:
//! a bomber without a gun,
//! a cannon,
//! a blade,
//! guns on both sides,
//! and
//! homing missiles.
use bevy::prelude::*;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{KINDS, Kind, Plane};
use gold_inside_out::game::sights::{angles_of, between};
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::weapons::{Gun, Shot, Sort};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
mod common;
use common::{Game, land};

const HIGH: f32 = t::CEILING - 12.0;

/// This plane alone in the open air,
/// with nothing to shoot at but what a test adds.
fn alone(kind: Kind, steps: [usize; 3], speed: f32) -> (Game, Entity) {
    let mut g = Game::new();
    let e = g.put(0.0, 600.0, HIGH, speed);
    let mut p = Plane::full(kind, &Upgrades::default());
    let was = g.plane(e);
    (p.lead, p.status, p.safe, p.air, p.ahead) = (true, was.status, 0.0, was.air, 0.0);
    *g.w().get_mut::<Plane>(e).unwrap() = p;
    for s in &mut g.w().resource_mut::<Sites>().list {
        s.fall = Some(1.0);
    }
    g.w().resource_mut::<Upgrades>().arms[kind as usize] = steps;
    return (g, e)
}
/// Hold the guns down for so many steps,
/// pointing there.
fn hold(g: &mut Game, steps: usize, aim: Option<Vec3>) {
    for _ in 0..steps {
        *g.w().resource_mut::<Pilot>() = Pilot { guns: true, aim: aim.map(angles_of), ..default() };
        g.run(1.0 / 60.0);
    }
    *g.w().resource_mut::<Pilot>() = Pilot::default();
}
/// An enemy that a test can hit often,
/// and that stays where it is.
fn dummy(g: &mut Game, at: Vec3) -> Entity {
    let e = g.foe(FoeKind::Mine, at);
    g.w().get_mut::<Foe>(e).unwrap().hull = 10_000.0;
    return e
}
fn harm(g: &mut Game, e: Entity) -> f32 {
    return 10_000.0 - g.w().get::<Foe>(e).map_or(0.0, |f| return f.hull)
}
fn shots(g: &mut Game) -> Vec<Shot> {
    let w = g.w();
    return w.query::<&Shot>().iter(w).copied().collect()
}

#[test]
fn a_longbow_shell_goes_through_a_row_and_loses_force_each_time() {
    let (mut g, _) = alone(Kind::Longbow, [0; 3], 0.0);
    // The first one close by: there is no shortest distance.
    let row: Vec<Entity> = [16.0, 44.0, 72.0, 100.0].iter().map(|d| return dummy(&mut g, vec3(0.0, 600.0 + d, HIGH))).collect();
    hold(&mut g, 1, None);
    g.run(0.8);
    let got: Vec<f32> = row.iter().map(|e| return harm(&mut g, *e)).collect();
    assert_eq!(got[0], t::SLUG_DAMAGE[0]);
    for w in got.windows(2) {
        assert!(w[1] > 0.0 && w[1] < w[0], "{got:?}");
    }
}

#[test]
fn the_kick_of_a_longbow_takes_speed_off_and_more_so_when_it_is_light() {
    let slowed = |empty: bool| {
        let (mut g, e) = alone(Kind::Longbow, [0; 3], 60.0);
        g.with(e, |p| {
            if empty {
                (p.fuel, p.bombs, p.ammo) = (20.0, 0, 1);
            }
        });
        let (mut still, s) = alone(Kind::Longbow, [0; 3], 60.0);
        still.with(s, |p| {
            if empty {
                (p.fuel, p.bombs, p.ammo) = (20.0, 0, 1);
            }
        });
        hold(&mut g, 1, None);
        still.run(1.0 / 60.0);
        return still.plane(s).air.vel.y - g.plane(e).air.vel.y
    };
    let (full, light) = (slowed(false), slowed(true));
    assert!(full > 4.0 && light > full * 1.1, "{full} and {light}");
}

#[test]
fn a_blade_cuts_what_is_close_and_as_high_and_stops_no_shots() {
    let (mut g, e) = alone(Kind::Scythe, [0; 3], 0.0);
    let near = [vec3(0.0, 18.0, 0.0), vec3(16.0, 6.0, 0.0), vec3(-16.0, 6.0, 0.0)].map(|d| return dummy(&mut g, vec3(0.0, 600.0, HIGH) + d));
    let not = [vec3(0.0, 40.0, 0.0), vec3(12.0, 12.0, -16.0), vec3(0.0, -20.0, 0.0)].map(|d| return dummy(&mut g, vec3(0.0, 600.0, HIGH) + d));
    let shot = g.w().spawn((Shot { sort: Sort::Foe { by: Gun::Wraith }, vel: vec3(-30.0, 0.0, 0.0), damage: 1.0, life: 3.0, drop: 0.0, lead: false, foe: true }, Body::at(vec3(14.0, 614.0, HIGH)))).id();
    hold(&mut g, 1, None);
    let pushed = g.plane(e).air.vel.x;
    assert!(pushed.abs() > 1.0, "the swing pushes the plane the other way");
    g.run(t::SWING_TIME);
    for target in near {
        assert_eq!(harm(&mut g, target), t::SWING_HARM[0]);
    }
    for target in not {
        assert_eq!(harm(&mut g, target), 0.0);
    }
    assert!(g.w().get::<Shot>(shot).is_some(), "the shot flies on");
    // Aimed down it reaches lower, up to a point.
    let (mut aimed, _) = alone(Kind::Scythe, [0; 3], 0.0);
    let low = dummy(&mut aimed, vec3(0.0, 618.0, HIGH - 9.0));
    hold(&mut aimed, 1, None);
    aimed.run(1.0);
    assert_eq!(harm(&mut aimed, low), 0.0);
    hold(&mut aimed, 1, Some(vec3(0.0, 18.0, -9.0)));
    aimed.run(1.0);
    assert_eq!(harm(&mut aimed, low), t::SWING_HARM[0]);
}

#[test]
fn side_guns_reach_both_sides_and_nothing_in_front() {
    for side in [-1.0, 1.0] {
        let (mut g, _) = alone(Kind::Broadside, [0; 3], 0.0);
        let beside = dummy(&mut g, vec3(side * 34.0, 600.0, HIGH - 9.0));
        let ahead = dummy(&mut g, vec3(0.0, 640.0, HIGH));
        hold(&mut g, 60, Some(vec3(side * 34.0, 0.0, -9.0)));
        g.run(0.5);
        assert!(harm(&mut g, beside) > t::BROAD_DAMAGE * 3.0, "{}", harm(&mut g, beside));
        assert_eq!(harm(&mut g, ahead), 0.0);
        // Even with the pilot pointing ahead, the guns stay at their stops.
        hold(&mut g, 60, Some(Vec3::Y));
        g.run(0.5);
        assert_eq!(harm(&mut g, ahead), 0.0);
    }
}

#[test]
fn missiles_follow_only_what_the_plane_keeps_in_front() {
    let far = vec3(26.0, 700.0, HIGH);
    // Kept in front: it hits, though the missile starts off straight ahead.
    let (mut g, _) = alone(Kind::Falcon, [0; 3], 0.0);
    let e = dummy(&mut g, far);
    hold(&mut g, 1, Some(vec3(26.0, 100.0, 0.0)));
    assert!(shots(&mut g).iter().any(|s| matches!(s.sort, Sort::Missile { mark, .. } if mark != 0)));
    g.run(2.0);
    assert!(harm(&mut g, e) >= t::MISSILE_DAMAGE[0] * 0.5, "{}", harm(&mut g, e));
    // Lost out of the cone on the way: the missile flies on straight, and misses what moved off.
    let (mut lost, p) = alone(Kind::Falcon, [0; 3], 0.0);
    let lost_foe = dummy(&mut lost, far);
    hold(&mut lost, 1, Some(vec3(26.0, 100.0, 0.0)));
    lost.run(0.1);
    let at = lost.pos(p);
    lost.w().get_mut::<Body>(p).unwrap().jump(at + Vec3::Y * 90.0);
    for i in 0..120 {
        lost.w().get_mut::<Body>(lost_foe).unwrap().jump(far + Vec3::X * (i as f32 * 0.5).min(26.0));
        lost.run(1.0 / 60.0);
    }
    assert_eq!(harm(&mut lost, lost_foe), 0.0);
}

#[test]
fn a_missile_takes_the_movement_of_its_plane_along_and_the_weight_comes_off() {
    let (mut g, e) = alone(Kind::Falcon, [0; 3], 60.0);
    g.with(e, |p| p.air.vel.x = 20.0);
    let was = g.plane(e);
    hold(&mut g, 1, None);
    let s = shots(&mut g)[0];
    assert!(s.vel.y > 60.0 && s.vel.x > 12.0, "{}", s.vel);
    let now = g.plane(e);
    assert_eq!(now.ammo, was.ammo - 1);
    assert!(now.weight() < was.weight());
}

#[test]
fn an_anvil_has_no_gun_and_steers_its_bombs_to_where_you_point() {
    let land = land();
    let (mut g, e) = alone(Kind::Anvil, [0; 3], 20.0);
    let full = g.plane(e);
    assert_eq!(full.ammo, 0);
    // Flat ground to drop them on.
    let spot = |aim: f32| {
        let (mut dropping, dropping_plane) = alone(Kind::Anvil, [0, 0, 3], 20.0);
        let at = dropping.pos(dropping_plane);
        let y = (0..400).map(|i| return 200.0 + i as f32 * 5.0).find(|y| return (-12..=12).all(|k| return land.site_at(vec2(k as f32 * 3.0, y + 20.0)).is_none())).unwrap();
        dropping.w().get_mut::<Body>(dropping_plane).unwrap().jump(at.with_y(y));
        dropping.w().resource_mut::<Scroll>().y = y;
        hold(&mut dropping, 1, Some(vec3(aim, 0.55, -1.0)));
        let w = dropping.w();
        let bomb = w.query::<(Entity, &Shot)>().iter(w).find(|(_, s)| matches!(s.sort, Sort::Bomb { big: 1.., .. })).expect("a bomb").0;
        let mut last = Vec3::ZERO;
        while let Some(b) = dropping.w().get::<Body>(bomb) {
            last = b.pos;
            dropping.run(1.0 / 60.0);
        }
        return last.x
    };
    let (left, mid, right) = (spot(-0.5), spot(0.0), spot(0.5));
    assert!(mid.abs() < 3.0 && left < -8.0 && right > 8.0, "{left} {mid} {right}");
    // Full of bombs it gains speed slowly, empty quickly.
    let gain = |bombs: u32| {
        let (mut gaining, gaining_plane) = alone(Kind::Anvil, [0; 3], 20.0);
        gaining.with(gaining_plane, |p| p.bombs = bombs);
        for _ in 0..60 {
            *gaining.w().resource_mut::<Pilot>() = Pilot { throttle: 1.0, ..default() };
            gaining.run(1.0 / 60.0);
        }
        return gaining.plane(gaining_plane).air.vel.y - 20.0
    };
    let (heavy, light) = (gain(full.bombs), gain(0));
    assert!(light > heavy * 1.25, "{light} and {heavy}");
}

#[test]
fn every_step_of_the_new_planes_changes_what_they_do() {
    // What a second and a half of fire does: shots, their force, their way and speed, what is hit and how hard.
    let look = |kind: Kind, steps: [usize; 3]| {
        let (mut g, e) = alone(kind, steps, 0.0);
        let ring: Vec<Entity> = (0..36).map(|i| return Quat::from_rotation_z(i as f32 * std::f32::consts::FRAC_PI_6) * Vec3::Y).enumerate().map(|(i, d)| return dummy(&mut g, vec3(0.0, 600.0, HIGH) + d * (22.0 + (i / 12) as f32 * 8.0) * if kind == Kind::Falcon { 3.0 } else { 1.0 })).collect();
        let mut said = String::new();
        for i in 0..90 {
            if i % 12 == 8 {
                // Later on they may all have arrived.
                for s in shots(&mut g) {
                    said += &format!("{:.0} ", s.vel);
                }
            }
            let aim = match kind {
                Kind::Anvil => vec3(0.4, 0.4, -1.0),
                Kind::Broadside => vec3(0.5, 1.0, 0.0),
                _ => vec3(1.0, 1.0, 0.0),
            };
            hold(&mut g, 1, Some(aim));
        }
        for s in shots(&mut g) {
            said += &format!("{:?} {:.0} {:.0} ", s.sort, s.damage, s.vel);
        }
        for r in ring {
            said += &format!("{:.0} ", harm(&mut g, r));
        }
        let p = g.plane(e);
        return format!("{said}{} {} {:.2}", p.ammo, p.bombs, p.cool)
    };
    for kind in [Kind::Anvil, Kind::Longbow, Kind::Scythe, Kind::Broadside, Kind::Falcon] {
        for step in 0..3 {
            for k in 1..4 {
                let (mut a, mut b) = ([0; 3], [0; 3]);
                (a[step], b[step]) = (k - 1, k);
                assert_ne!(look(kind, a), look(kind, b), "{kind:?}, {}, step {k}", kind.arm().steps()[step].0);
            }
        }
    }
}

#[test]
fn cones_of_the_whole_squadron_are_as_agreed() {
    let new = Upgrades::default();
    let c = |k: Kind| return k.arm().cone(&new);
    // Longbow almost none, Falcon the widest of those that point ahead.
    assert!(KINDS.into_iter().all(|k| return k == Kind::Longbow || c(k) > c(Kind::Longbow)));
    assert!(c(Kind::Longbow) <= 8.0);
    assert!(KINDS.into_iter().filter(|k| return !k.arm().both()).all(|k| return c(k) <= c(Kind::Falcon)));
    assert!(between(Vec3::Y, Vec3::X) > 89.0);
}
