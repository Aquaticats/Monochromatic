//! Every pad takes one landing.
//! When the plane that landed there has left,
//! the pad is shut for good.
use bevy::prelude::*;
use gold_inside_out::game::planes::{Kind, Plane, Status, closed_to, fuel_to_pad};
use gold_inside_out::game::shop::Order;
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::terrain::Terrain;
mod common;
use common::Game;

fn open(g: &mut Game) -> usize {
    let land = g.w().resource::<Terrain>().clone();
    return g.w().resource::<Sites>().open_pads(&land)
}
fn used(g: &mut Game, pad: usize) -> bool {
    return g.w().resource::<Sites>().list[pad].used
}
/// Only these pads are still open.
fn leave_open(g: &mut Game, keep: &[usize]) {
    for i in g.pads() {
        if !keep.contains(&i) {
            let l = &mut g.w().resource_mut::<Sites>().list[i];
            (l.mine, l.used) = (true, true);
        }
    }
}

#[test]
fn the_pad_at_home_shuts_when_you_take_off_and_six_are_left() {
    let mut g = Game::whole();
    assert!(!used(&mut g, 0));
    assert_eq!(open(&mut g), 6);
    g.w().resource_mut::<Pilot>().climb = 1.0;
    g.run(0.5);
    assert!(used(&mut g, 0));
    assert_eq!(open(&mut g), 6);
}

#[test]
fn a_pad_stays_open_while_its_plane_stands_there_and_shuts_when_it_leaves() {
    let mut g = Game::new();
    let pad = g.pads()[1];
    let e = g.lead();
    g.land_on(pad);
    assert_eq!((g.mode(), g.gold()), (Mode::Shop, t::pad_gold()));
    assert!(!used(&mut g, pad), "it still stands there");
    assert_eq!(open(&mut g), 5, "but nobody else can land on it");
    g.go();
    g.run(0.5);
    assert!(used(&mut g, pad));
    // Back over it at once: the plane is held above, the shop stays shut, and nothing is paid.
    g.land_on(pad);
    assert_eq!((g.mode(), g.gold()), (Mode::Fly, t::pad_gold()));
    let p = g.plane(e);
    assert!(p.flying() && p.hull > 0.0, "{p:?}");
    // Without fuel nothing holds it: it comes down on a shut pad like anywhere else.
    g.with(e, |plane| (plane.fuel, plane.safe) = (0.0, 0.0));
    g.run(4.0);
    assert_eq!(g.w().resource::<Goals>().planes_lost, 1);
    assert_eq!(g.w().resource::<Goals>().last, Some((Kind::Kestrel, Cause::Fuel)));
}

#[test]
fn a_parked_plane_keeps_its_pad_until_it_flies_again() {
    let mut g = Game::new();
    let first = g.lead();
    let second = g.second(Kind::Tempest);
    let pads = g.pads();
    g.land_on(pads[1]);
    g.w().write_message(Order::FlyOther);
    g.run(0.1);
    assert_eq!(g.lead(), second);
    assert!(!used(&mut g, pads[1]));
    // The other one lands as well. Now both stand, and each keeps its pad.
    g.land_on(pads[2]);
    assert_eq!(g.mode(), Mode::Shop);
    assert_eq!((g.plane(first).status, g.plane(second).status), (Status::Parked(pads[1]), Status::Parked(pads[2])));
    assert_eq!(open(&mut g), 4);
    g.go();
    g.run(0.2);
    assert!(used(&mut g, pads[2]) && !used(&mut g, pads[1]));
}

#[test]
fn no_open_pad_loses_the_game_and_one_is_enough_to_go_on() {
    // One pad for two planes: play goes on, since one of them may still be lost.
    let mut g = Game::new();
    g.second(Kind::Tempest);
    let pads = g.pads();
    leave_open(&mut g, &pads[3..4]);
    g.put(0.0, 230.0, 50.0, 40.0);
    g.run(1.0);
    assert_eq!(g.mode(), Mode::Fly);
    // Landing on it with the other one still in the air: that one has nowhere to go.
    g.land_on(pads[3]);
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Lost);
    assert_eq!(g.w().resource::<Goals>().last.unwrap().1, Cause::NoPad);
    // The same for a single plane, wherever it is.
    let mut single = Game::new();
    single.put(0.0, 230.0, 50.0, 40.0);
    leave_open(&mut single, &[]);
    single.run(0.1);
    assert_eq!((single.mode(), single.w().resource::<Goals>().last), (Mode::Lost, Some((Kind::Kestrel, Cause::NoPad))));
}

#[test]
fn the_last_pad_wins_when_the_work_is_done_and_loses_when_it_is_not() {
    for done in [true, false] {
        let mut g = Game::new();
        let pads = g.pads();
        leave_open(&mut g, &pads[4..5]);
        if done {
            let need = g.w().resource::<Goals>().needed;
            g.w().resource_mut::<Goals>().wrecked = need;
        }
        g.land_on(pads[4]);
        g.run(0.1);
        assert_eq!(g.mode(), if done { Mode::Won } else { Mode::Lost });
    }
}

#[test]
fn a_spare_still_takes_off_from_the_last_pad_when_nobody_is_in_the_air() {
    let mut g = Game::new();
    let pads = g.pads();
    g.land_on(pads[1]);
    g.go();
    g.run(0.5);
    assert!(used(&mut g, pads[1]));
    let up = Upgrades::default();
    g.w().resource_mut::<Hangar>().0.push(Plane::full(Kind::Cinder, &up));
    let who = g.lead();
    g.lose(who);
    g.run(planes::GONE_TIME + 0.2);
    let next_lead = g.lead();
    assert_eq!((g.mode(), g.plane(next_lead).status), (Mode::Shop, Status::Parked(pads[1])));
    g.go();
    g.run(0.5);
    assert_eq!((g.mode(), g.plane(next_lead).flying()), (Mode::Fly, true));
    // But not when there is no pad left to come down on.
    let mut no_pad = Game::new();
    no_pad.w().resource_mut::<Hangar>().0.push(Plane::full(Kind::Cinder, &up));
    leave_open(&mut no_pad, &pads[2..3]);
    let new_lead = no_pad.put(0.0, 230.0, 50.0, 0.0);
    no_pad.lose(new_lead);
    leave_open(&mut no_pad, &[]);
    no_pad.run(planes::GONE_TIME + 0.2);
    assert_eq!((no_pad.mode(), no_pad.w().resource::<Goals>().last.unwrap().1), (Mode::Lost, Cause::NoPad));
}

#[test]
fn whoever_looks_for_a_pad_passes_over_the_shut_ones() {
    let mut g = Game::new();
    let pads = g.pads();
    let land = g.w().resource::<Terrain>().clone();
    let y = land.sites[pads[1]].pos.y - 60.0;
    let closed = |game: &mut Game| {
        let w = game.w();
        let list: Vec<(Plane, u32)> = w.query::<(&Plane, &Body)>().iter(w).map(|(p, b)| return (p.clone(), b.id)).collect();
        assert_eq!(list.len(), 1);
        return closed_to(list[0].1, w.resource::<Sites>(), &land, std::iter::empty())
    };
    let before = closed(&mut g);
    let near = fuel_to_pad(&land, &before, y, 0.0);
    leave_open(&mut g, &pads[3..]);
    let after = closed(&mut g);
    assert!(after.contains(&pads[1]) && after.contains(&pads[2]) && !after.contains(&pads[3]));
    // The warning for low fuel counts the way to an open pad.
    let far = fuel_to_pad(&land, &after, y, 0.0);
    assert!(far > near * 2.0, "{near} and {far}");
}
