//! The enemy's copies of your planes:
//! the same weapons,
//! their own paint and their own numbers.
use bevy::prelude::*;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{KINDS, Kind};
use gold_inside_out::game::weapons::{Shot, Sort};
use gold_inside_out::game::works::next;
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::buildings::Kind as Built;
mod common;
use common::Game;

const HIGH: f32 = t::CEILING - 22.0;

fn rivals() -> impl Iterator<Item = Kind> {
    return KINDS.into_iter().filter(|k| return k.copied())
}

#[test]
fn a_rival_hurts_a_plane_that_hangs_still_and_glows_before_it_fires() {
    for kind in rivals() {
        let mut g = Game::new();
        let e = g.put(0.0, 600.0, HIGH, 0.0);
        let r = g.foe(FoeKind::Rival(kind), vec3(10.0, 690.0, HIGH));
        g.with(e, |p| p.hull = 100_000.0);
        let (mut first, mut glow, mut dark) = (None, 0.0, 0.0f32);
        for i in 0..60 * 20 {
            g.run(1.0 / 60.0);
            let f = g.w().get::<Foe>(r).unwrap().clone();
            if i % 45 == 0 && std::env::var("SHOW").is_ok() {
                let (a, b) = (g.pos(e), g.pos(r));
                println!("{:.1} s: {:.0?} from you, v {:.0?}, cool {:.1} charge {:.2} burst {} age {:.0}", i as f32 / 60.0, b - a, f.vel, f.cool, f.charge, f.burst, f.age);
            }
            if i % 15 == 0 && std::env::var("MISSILES").is_ok() {
                let me = g.pos(e);
                for (s, b) in g.w().query::<(&Shot, &Body)>().iter(g.w()).filter(|(s, _)| matches!(s.sort, Sort::Missile { .. })).map(|(s, b)| return (*s, *b)).collect::<Vec<_>>() {
                    println!("   missiles in the air at {:.2}: {:.0?} from you, v {:.0?}, {:?}", i as f32 / 60.0, b.pos - me, s.vel, s.sort);
                }
            }
            if f.charge > 0.0 {
                glow += 1.0 / 60.0;
            }
            if first.is_none() && g.plane(e).hull < 100_000.0 {
                first = Some(i as f32 / 60.0);
                dark = glow;
            }
        }
        let harm = (100_000.0 - g.plane(e).hull) / 20.0;
        println!("rival {kind:?}: first hit after {first:?} s, {harm:.1} harm a second");
        assert!(first.is_some_and(|s| return s < 9.0), "{kind:?} {first:?}");
        assert!(dark >= t::RIVAL_CHARGE - 0.05, "{kind:?} glowed {dark} s");
        assert!((2.0..25.0).contains(&harm), "{kind:?} {harm}");
    }
}

#[test]
fn a_rival_is_weaker_than_the_plane_it_copies() {
    for kind in rivals() {
        let (mine, st) = (kind.arm(), t::rival(kind));
        assert!(st.shot_damage < mine.harm(), "{kind:?}");
        let up = Upgrades::default();
        assert!(st.range <= mine.reach(&up).1 + 1.0, "{kind:?}");
        assert!(st.cone <= mine.cone(&up) + 0.01, "{kind:?}");
    }
}

#[test]
fn red_flames_burn_your_plane_and_leave_the_enemy_alone() {
    let mut g = Game::new();
    let e = g.put(0.0, 600.0, HIGH, 0.0);
    let other = g.foe(FoeKind::Golem, vec3(0.0, 625.0, HIGH));
    let hull = g.w().get::<Foe>(other).unwrap().hull;
    for i in 0..30 {
        let sort = Sort::Flame { age: 0.0, burn: 4.0, stay: 3.0, hot: 0, jet: 0 };
        g.w().spawn((Shot { sort, vel: -Vec3::Y * 165.0, damage: 1.0, life: t::FLAME_LIFE, drop: 0.0, lead: false, foe: true }, Body::at(vec3(0.0, 645.0 + i as f32 * 0.1, HIGH))));
    }
    let before = g.plane(e).hull;
    g.run(0.8);
    let p = g.plane(e);
    assert!(p.hull < before - 5.0 && p.burns.on(), "{} of {before}", p.hull);
    let now = p.hull;
    g.run(1.0);
    assert!(g.plane(e).hull < now - 2.0, "it burns on");
    assert_eq!(g.w().get::<Foe>(other).map(|f| return f.hull), Some(hull));
}

#[test]
fn hangars_build_rivals_last_and_those_pay_nothing() {
    let all = |s: f32| return (0..12).flat_map(|n| return next(Built::Hangar, s, n).iter().copied()).collect::<Vec<_>>();
    assert!(!all(t::STRONGEST_FROM + 1.0).iter().any(|k| matches!(k, FoeKind::Rival(_))));
    let late = all(t::RIVALS_FROM + 1.0);
    for kind in rivals() {
        assert!(late.contains(&FoeKind::Rival(kind)), "{kind:?}");
    }
    let f = Foe { number: 3, ..Foe::new(FoeKind::Rival(Kind::Tempest)) };
    assert_eq!(f.gold(), 0);
    assert!(Foe::new(FoeKind::Rival(Kind::Tempest)).gold() > 0);
}

/// The longest stretch in which a copy near your plane neither fires nor gets hurt,
/// over a minute.
fn longest_quiet(kind: Kind, from: Vec3, high: f32, moving: bool) -> (f32, Vec3) {
    let mut g = Game::new();
    let e = g.put(0.0, 1690.0, high, 0.0);
    let r = g.foe(FoeKind::Rival(kind), vec3(from.x, 1690.0 + from.y, (high + from.z).clamp(26.0, t::CEILING)));
    let (mut quiet, mut worst, mut sum) = (0.0f32, (0.0f32, Vec3::ZERO), Vec3::ZERO);
    let mut was = (0, 0);
    for i in 0..60 * 60 {
        let s = i as f32 / 60.0;
        let x = if moving { (s * 0.7).sin() * 34.0 } else { 0.0 };
        g.with(e, |p| (p.hull, p.fuel, p.air) = (9000.0, 90.0, default()));
        g.w().get_mut::<Body>(e).unwrap().jump(vec3(x, 1690.0, high));
        g.0.update();
        let Some(f) = g.w().get::<Foe>(r).cloned() else { break };
        let d = g.pos(r) - g.pos(e);
        if std::env::var("SHOW").is_ok() && i % 30 == 0 && i < 900 {
            println!("{s:.1} s: {d:.0} v {:.0} goal {:.0} cool {:.1} charge {:.2} stale {:.1} side {}", f.vel, f.goal, f.cool, f.charge, f.stale, f.side);
        }
        let now = (f.volleys, f.burst);
        if now != was || f.burst > 0 || d.length() > 130.0 {
            (quiet, sum) = (0.0, Vec3::ZERO);
        } else {
            quiet += 1.0 / 60.0;
            sum += d / 60.0;
            if quiet > worst.0 {
                worst = (quiet, sum / quiet);
            }
        }
        was = now;
    }
    return worst
}

#[test]
fn a_copy_never_hangs_around_without_attacking() {
    // From in front, from behind, from beside and from below, with your plane in the middle and as high as
    // it goes, still and on the move.
    let places = [vec3(10.0, 90.0, 0.0), vec3(-12.0, -45.0, 0.0), vec3(38.0, 5.0, 0.0), vec3(6.0, 30.0, -20.0)];
    std::thread::scope(|s| {
        for kind in rivals() {
            for high in [HIGH, t::CEILING] {
                s.spawn(move || {
                    for from in places {
                        for moving in [false, true] {
                            let (quiet, at) = longest_quiet(kind, from, high, moving);
                            println!("{kind:?} from {from:.0}, you at {high:.0}{}: {quiet:.1} s at {at:.0}", if moving { " and moving" } else { "" });
                            assert!(quiet < 10.0, "{kind:?} from {from}, you at {high}, moving {moving}: {quiet:.1} s without a strike, about {at:.0} from you");
                        }
                    }
                });
            }
        }
    });
}

/// Seconds until your other plane,
/// a Kestrel that flies itself,
/// has shot down a copy that starts there.
fn time_to_beat(kind: Kind, from: Vec3) -> f32 {
    let mut g = Game::new();
    let e = g.put(-46.0, 1690.0, HIGH, 0.0);
    let k = g.second(Kind::Kestrel);
    g.w().get_mut::<Body>(k).unwrap().jump(vec3(10.0, 1690.0, HIGH));
    let r = g.foe(FoeKind::Rival(kind), vec3(10.0 + from.x, 1690.0 + from.y, (HIGH + from.z).clamp(26.0, t::CEILING)));
    for i in 0..60 * 60 {
        // You only watch. The other one has the hull it comes with, and never runs dry.
        g.with(e, |p| (p.hull, p.fuel, p.ammo, p.bombs, p.air) = (140.0, 90.0, 0, 0, default()));
        g.w().get_mut::<Body>(e).unwrap().jump(vec3(-46.0, 1690.0, HIGH));
        g.with(k, |p| (p.fuel, p.ammo) = (60.0, 200));
        g.0.update();
        if g.w().get::<Foe>(r).is_none_or(|f| return f.hull <= 0.0) {
            return i as f32 / 60.0;
        }
        if g.w().get::<gold_inside_out::game::planes::Plane>(k).is_none_or(|p| return !p.flying()) {
            return 99.0;
        }
    }
    return 60.0
}

#[test]
fn a_plane_that_flies_itself_beats_a_copy_from_every_side() {
    let places = [("in front", vec3(0.0, 80.0, 0.0)), ("behind", vec3(0.0, -40.0, 0.0)), ("beside", vec3(26.0, 0.0, 0.0)), ("above", vec3(12.0, 20.0, 20.0))];
    std::thread::scope(|s| {
        for kind in rivals() {
            s.spawn(move || {
                for (name, from) in places {
                    let t = time_to_beat(kind, from);
                    println!("{} from {name}: {t:.1} s", kind.name());
                    assert!(t < 45.0, "a {} that starts {name} is still there after {t:.0} s", kind.name());
                }
            });
        }
    });
}

#[test]
#[ignore = "only to look at one case: set SHOW, KIND, FROM and HIGH"]
fn show_one() -> Result<(), Box<dyn std::error::Error>> {
    let v = |n: &str, or: &str| return std::env::var(n).unwrap_or(or.into());
    let kind = rivals().find(|k| return k.name() == v("KIND", "Scythe")).unwrap();
    let f: Vec<f32> = v("FROM", "-12,-45,0").split(',').map(|x| return x.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
    println!("{:?}", longest_quiet(kind, vec3(f[0], f[1], f[2]), v("HIGH", "56").parse::<f32>()?, !v("MOVING", "").is_empty()));
    return Ok(())
}
