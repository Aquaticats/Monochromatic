//! What flying costs:
//! wings carry a plane for nothing,
//! and an engine that has to carry it drinks.
//! And
//! that the warnings about it come in time.
use bevy::prelude::*;
use gold_inside_out::game::bot::Bot;
use gold_inside_out::game::foes::Foe;
use gold_inside_out::game::planes::{Kind, fuel_to_pad, thirst};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;

mod common;
use common::Game;

/// A game with the computer at the stick and no enemies.
fn calm() -> Game {
    let mut g = Game::whole();
    let w = g.w();
    let foes: Vec<Entity> = w.query_filtered::<Entity, With<Foe>>().iter(w).collect();
    for e in foes {
        w.despawn(e);
    }
    w.resource_mut::<works::Works>().list.clear();
    w.insert_resource(Bot::new());
    return g
}

#[test]
fn cruising_costs_least_and_hanging_still_or_flying_backwards_most() {
    let all: Vec<f32> = (t::SPEED_MIN as i32..=t::SPEED_MAX as i32).map(|v| return v as f32).collect();
    let least = all.iter().copied().min_by(|a, b| return thirst(*a).total_cmp(&thirst(*b))).unwrap();
    println!("cheapest at {least}: {:.2} a second, still {:.2}, tail first {:.2}, as fast as it goes {:.2}", thirst(least), thirst(0.0), thirst(t::SPEED_MIN), thirst(t::SPEED_MAX));
    assert!((36.0..50.0).contains(&least), "{least}");
    // It takes more to hold a plane up than to push it as hard as it goes.
    assert!(thirst(0.0) > thirst(least) * 1.8 && thirst(0.0) > thirst(t::SPEED_MAX) * 1.5);
    // Backwards is a hover with a push, so nothing is dearer.
    assert!(all.iter().all(|v| return thirst(*v) <= thirst(t::SPEED_MIN)));
    assert!((-30..0).all(|v| return thirst(v as f32) > thirst(v as f32 + 1.0)));
    // The slower it gets below a cruise, the more the engine has to carry.
    assert!((11..least as i32).all(|v| return thirst(v as f32) > thirst(v as f32 + 1.0)));
}

#[test]
fn every_plane_pays_for_the_speed_it_flies_at_whoever_holds_the_stick() {
    for speed in [0.0, t::SPEED_MIN, t::WINGS_ALL, 70.0] {
        let mut g = Game::new();
        let a = g.put(0.0, 1200.0, t::CEILING - 6.0, speed);
        let b = g.second(Kind::Tempest);
        // Both of them long enough at that speed: the other one keeps up with you.
        g.run(3.0);
        let was = [a, b].map(|e| return (g.plane(e).fuel, 0.0f32));
        let mut sums = was;
        for _ in 0..120 {
            for (e, s) in [a, b].into_iter().zip(&mut sums) {
                s.1 += thirst(g.plane(e).air.vel.y) / 60.0;
            }
            g.run(1.0 / 60.0);
        }
        for (e, s) in [a, b].into_iter().zip(sums) {
            let gone = s.0 - g.plane(e).fuel;
            assert!((gone - s.1).abs() < 0.01, "at {speed}: {gone} and not {}", s.1);
        }
        assert!((sums[0].1 - thirst(speed) * 2.0).abs() < 0.05, "at {speed}: {}", sums[0].1);
    }
}

/// From everywhere in the valley,
/// forward and tail first:
/// whoever turns for a pad at the last warning still
/// gets there and down with the engine running.
#[test]
fn the_last_warning_leaves_enough_to_land() {
    let land = common::land();
    let mut least = f32::MAX;
    for (speed, first) in [(0.0, 200.0), (60.0, 230.0), (t::SPEED_MIN, 260.0)] {
        let mut y = first;
        while y < 2530.0 {
            let mut g = calm();
            let e = g.put(0.0, y, 50.0, speed);
            g.w().resource_mut::<Wallet>().gold = 100;
            let need = fuel_to_pad(&land, &[], y, 0.0);
            g.with(e, |p| p.fuel = need * 1.15);
            for _ in 0..60 * 40 {
                g.0.update();
                if g.mode() != Mode::Fly {
                    break;
                }
            }
            let left = g.plane(e).fuel;
            assert!(g.mode() == Mode::Shop && left > 0.0, "from {y} at {speed}: {:?} with {left} of {}", g.mode(), need * 1.15);
            least = least.min(left / need);
            y += 90.0;
        }
    }
    println!("at worst {:.0}% of it was left", least * 100.0);
}
