//! Gold paint:
//! sold on the pads,
//! one plane at a time,
//! and it draws the enemy's fire.
use bevy::prelude::*;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{Kind, Plane};
use gold_inside_out::game::shop::{Offer, Order, buy, gild};
use gold_inside_out::game::tape::{Tape, digest};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
mod common;
use common::Game;

const HIGH: f32 = t::CEILING - 22.0;

/// On a pad with this much gold and a spare.
fn shop(gold: u32) -> Game {
    let mut g = Game::new();
    let pad = g.pads()[1];
    g.land_on(pad);
    g.w().resource_mut::<Hangar>().0.push(Plane::full(Kind::Tempest, &Upgrades::default()));
    g.w().resource_mut::<Wallet>().gold = gold;
    return g
}

#[test]
fn gold_paint_is_sold_for_one_plane_at_a_time_and_goes_with_it() {
    let mut g = shop(t::GOLD_PAINT * 2 + t::PLANE_PRICE);
    let e = g.lead();
    g.w().write_message(Order::Gild { slot: 1 });
    g.0.update();
    assert_eq!(g.gold(), t::GOLD_PAINT + t::PLANE_PRICE);
    assert!(g.w().resource::<Hangar>().0[0].gold && !g.plane(e).gold);
    // The same one again: nothing to pay for.
    assert!(!gild(g.w(), 1));
    assert!(gild(g.w(), 0) && g.plane(e).gold);
    assert_eq!(g.gold(), t::PLANE_PRICE);
    assert!(!gild(g.w(), 2), "nobody stands there");
    // A new plane comes plain.
    assert!(buy(g.w(), Offer::Plane(Kind::Scythe)));
    assert!(!g.w().resource::<Hangar>().0[1].gold);
    // Whoever takes off keeps its paint, and so does whoever stays.
    g.w().write_message(Order::TakeOff { first: 1, second: None });
    g.run(0.2);
    let who = g.lead();
    assert_eq!((g.plane(who).kind, g.plane(who).gold), (Kind::Tempest, true));
    assert_eq!(g.w().resource::<Hangar>().0.iter().map(|p| return (p.kind, p.gold)).collect::<Vec<_>>(), [(Kind::Kestrel, true), (Kind::Scythe, false)]);
    // Lost with the plane.
    g.lose(who);
    g.run(planes::GONE_TIME + 0.2);
    assert_eq!(g.w().resource::<Hangar>().0.len(), 1);
}

#[test]
fn without_the_gold_there_is_no_paint() {
    let mut g = shop(t::GOLD_PAINT - 1);
    assert!(!gild(g.w(), 0) && !gild(g.w(), 1));
    assert_eq!(g.gold(), t::GOLD_PAINT - 1);
}

#[test]
fn the_tape_holds_the_paint() {
    let tape = Tape { orders: vec![(3, Order::Gild { slot: 1 })], ..default() };
    assert_eq!(Tape::read(&tape.write()).as_ref(), Some(&tape));
    let mut g = shop(500);
    let plain = digest(g.w());
    g.w().resource_mut::<Hangar>().0[0].gold = true;
    assert_ne!(digest(g.w()), plain);
}

/// Two planes side by side,
/// both in reach.
/// How often each kind of enemy goes for each of them.
fn fight(kind: FoeKind, gold: [bool; 2], seconds: f32) -> ([u32; 2], u64) {
    let mut g = Game::new();
    let a = g.put(-16.0, 1690.0, HIGH, 0.0);
    let b = g.second(Kind::Kestrel);
    let id = |game: &mut Game, e: Entity| return game.w().get::<Body>(e).unwrap().id;
    let ids = [id(&mut g, a), id(&mut g, b)];
    let from = if kind.flies() { vec3(0.0, 1760.0, HIGH) } else { vec3(0.0, 1745.0, 0.0) };
    let at = if kind.flies() { from } else { from.with_z(common::land().surface(from.truncate())) };
    // Missiles come from a manta.
    g.foe(if kind == FoeKind::Seeker { FoeKind::Manta } else { kind }, at);
    let mut n = [0; 2];
    let mut out = 0u64;
    for _ in 0..(seconds * 60.0) as u32 {
        for (e, x, gilded) in [(a, -16.0, gold[0]), (b, 16.0, gold[1])] {
            g.with(e, |p| (p.hull, p.gold, p.fuel, p.ammo, p.bombs, p.air) = (9000.0, gilded, 90.0, 0, 0, default()));
            g.w().get_mut::<Body>(e).unwrap().jump(vec3(x, 1690.0, HIGH));
        }
        g.0.update();
        let w = g.w();
        for (f, body) in w.query::<(&Foe, &Body)>().iter(w) {
            if f.kind == kind && f.age > 1.0 {
                for i in 0..2 {
                    n[i] += (f.mark == ids[i]) as u32;
                }
            }
            for v in [body.pos.x, body.pos.y, body.pos.z] {
                out = (out ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    return (n, out)
}

#[test]
fn enemies_go_for_the_golden_plane_first() {
    let kinds = [FoeKind::Tank, FoeKind::Wraith, FoeKind::Scarab, FoeKind::Manta, FoeKind::Seeker, FoeKind::Rival(Kind::Tempest), FoeKind::Rival(Kind::Scythe), FoeKind::Rival(Kind::Broadside)];
    std::thread::scope(|s| {
        for kind in kinds {
            s.spawn(move || {
                let ((left, _), (right, _)) = (fight(kind, [true, false], 8.0), fight(kind, [false, true], 8.0));
                let share = |n: [u32; 2], i: usize| return n[i] as f32 / (n[0] + n[1]).max(1) as f32;
                println!("{kind:?}: {left:?} with gold on the left, {right:?} with gold on the right");
                assert!(left[0] + left[1] > 60, "{kind:?} went for nobody: {left:?}");
                assert!(share(left, 0) > 0.7 && share(right, 1) > 0.7, "{kind:?}: {left:?} {right:?}");
            });
        }
    });
}

#[test]
fn two_golden_planes_are_like_two_plain_ones() {
    for kind in [FoeKind::Tank, FoeKind::Wraith, FoeKind::Rival(Kind::Broadside)] {
        assert_eq!(fight(kind, [true, true], 5.0), fight(kind, [false, false], 5.0), "{kind:?}");
    }
}
