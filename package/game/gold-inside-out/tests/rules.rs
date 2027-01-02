//! The rules,
//! checked without a window.
use bevy::prelude::*;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::flight::{Air, Frame, weight};
use gold_inside_out::game::planes::{KINDS, Kind, Load, MOST_KINDS, Plane, Status, full_hull, touches};
use gold_inside_out::game::scars::Scar;
use gold_inside_out::game::shop::{self, Offer, Order, buy, price_of};
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::weapons::{Gun, Shot, Sort};
use gold_inside_out::game::works::Works;
use gold_inside_out::game::wrecks::Wreck;
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::buildings::Kind as Built;
use gold_inside_out::world::level::{Level, river_x};
use gold_inside_out::world::terrain::{Terrain, WATER};
mod common;
use common::{Game, land};

#[test]
fn flying_into_a_tower_ends_the_plane_and_flying_over_it_does_not() {
    let mut g = Game::new();
    let (_, top) = g.site_top(Built::Spire);
    let e = g.put(top.x, top.y - 50.0, top.z - 15.0, 40.0);
    g.run(1.6);
    assert_eq!(g.plane(e).status, Status::Lost);

    let mut high = Game::new();
    let high_plane = high.put(top.x, top.y - 50.0, top.z + 6.0, 40.0);
    high.run(2.5);
    assert_eq!(high.plane(high_plane).status, Status::Flying);
    assert_eq!(high.plane(high_plane).hull, t::KESTREL.hull);
}

#[test]
fn a_plane_crashes_when_it_flies_too_low_over_land_and_water() {
    for (x, y) in [(40.0, 420.0), (20.0, 230.0)] {
        let mut g = Game::new();
        let ground = g.w().resource::<Terrain>().surface(vec2(x, y));
        let e = g.put(x, y, ground + 12.0, 0.0);
        g.run(0.3);
        assert_eq!(g.plane(e).status, Status::Flying, "12 units up is safe");
        g.w().resource_mut::<Pilot>().climb = -1.0;
        g.run(1.5);
        assert_eq!(g.plane(e).status, Status::Lost, "diving into the ground at {x}, {y}");
    }
}

#[test]
fn the_crash_height_matches_the_land() {
    let land = land();
    let q = Quat::IDENTITY;
    let mut checked = 0;
    for i in 0..400 {
        let p = vec2(((i * 37) % 110) as f32 - 55.0, 160.0 + i as f32 * 5.9);
        // The highest point under any part of the plane.
        let mut top = 0.0f32;
        for a in -11..=11 {
            for b in -11..=11 {
                top = top.max(land.surface(p + vec2(a as f32, b as f32)));
            }
        }
        // Pads are for landing; their rim does not count.
        if land.sites.iter().any(|s| return s.kind == Built::Pad && s.pos.distance(p) < s.r * 1.3 + 10.0) {
            continue;
        }
        assert!(!touches(&land, p.extend(top + 2.0), q), "clear of everything at {p}");
        assert!(touches(&land, p.extend(land.surface(p) - 1.0), q), "inside the land at {p}");
        checked += 1;
    }
    assert!(checked > 280, "{checked}");
}

#[test]
fn shots_wear_a_plane_down() {
    let mut g = Game::new();
    let e = g.put(0.0, 230.0, 40.0, 0.0);
    for n in 1..=3 {
        let at = g.pos(e);
        g.w().spawn((Shot { sort: Sort::Foe { by: Gun::Tank }, vel: -Vec3::Y * 70.0, damage: 10.0, life: 3.0, drop: 0.0, lead: false, foe: true }, Body::at(at + Vec3::Y * 20.0)));
        g.run(0.6);
        assert_eq!(g.plane(e).hull, t::KESTREL.hull - 10.0 * n as f32);
    }
    // One that passes well above does nothing.
    let at = g.pos(e);
    g.w().spawn((Shot { sort: Sort::Foe { by: Gun::Tank }, vel: -Vec3::Y * 70.0, damage: 10.0, life: 3.0, drop: 0.0, lead: false, foe: true }, Body::at(at + vec3(0.0, 20.0, 9.0))));
    g.run(0.6);
    assert_eq!(g.plane(e).hull, t::KESTREL.hull - 30.0);
}

#[test]
fn a_wrecked_building_loses_height_pays_gold_and_can_be_flown_over() {
    let mut g = Game::new();
    let (i, top) = g.site_top(Built::Spire);
    let before = g.w().resource::<Terrain>().solid(top.truncate() + vec2(4.0, 0.0));
    g.w().write_message(Hit::Site { site: i, amount: 1000.0, at: top, way: Vec3::Y, lead: true });
    g.run(t::FALL_TIME + 0.4);
    let after = g.w().resource::<Terrain>().solid(top.truncate() + vec2(4.0, 0.0));
    assert!(after < before * 0.45, "from {before} to {after}");
    assert!(!g.w().resource::<Sites>().standing(i));
    assert_eq!(g.w().resource::<Wallet>().gold, t::site_stats(Built::Spire).gold);
    assert_eq!(g.w().resource::<Goals>().wrecked, 1);
    // The height that was deadly before is free now.
    let e = g.put(top.x, top.y - 50.0, top.z - 15.0, 40.0);
    g.run(2.5);
    assert_eq!(g.plane(e).status, Status::Flying);
    // The changed part of the map was handed on for drawing.
    assert!(!g.w().resource::<Terrain>().changed.is_empty());
}

#[test]
fn each_weapon_brings_a_building_down() {
    for kind in KINDS {
        let mut g = Game::new();
        let (i, top) = g.site_top(Built::Spire);
        // From as far as it reaches with some room to spare: in front, beside it, or right above it.
        let far = kind.arm().reach(&Upgrades::default()).1.min(90.0) * 0.8;
        let r = g.w().resource::<Terrain>().sites[i].r;
        let from = match kind {
            Kind::Anvil => vec3(0.0, -4.0, 16.0),
            Kind::Scythe => vec3(if top.x > 0.0 { -1.0 } else { 1.0 } * (r + 9.0), 0.0, -12.0),
            Kind::Broadside => vec3(if top.x > 0.0 { -1.0 } else { 1.0 } * (r + 30.0), 0.0, 4.0),
            _ => vec3(0.0, -far, -20.0),
        };
        let at = top + from;
        let e = g.put(at.x, at.y, at.z, 0.0);
        g.with(e, |p| *p = Plane { status: p.status, lead: true, ..Plane::full(kind, &Upgrades::default()) });
        for _ in 0..60 * 12 {
            // Anvil's bombs would fall straight down: it needs no aim here. Side guns want a side.
            let aim = (kind == Kind::Broadside).then(|| return gold_inside_out::game::sights::angles_of(-from));
            *g.w().resource_mut::<Pilot>() = Pilot { guns: true, aim, ..default() };
            g.run(1.0 / 60.0);
        }
        assert!(!g.w().resource::<Sites>().standing(i), "{kind:?}");
    }
}

#[test]
fn a_bomb_lands_where_the_mark_says() {
    let mut g = Game::new();
    let e = g.put(0.0, 440.0, 50.0, 45.0);
    // Climbing and turning: the bomb takes all of that along.
    g.with(e, |p| p.air.vel = vec3(24.0, 45.0, 14.0));
    g.w().resource_mut::<Pilot>().bombs = true;
    g.run(1.0 / 60.0);
    // The plane moves first, then the bomb leaves it.
    let p = g.plane(e);
    let from = g.pos(e) - Vec3::Z * t::RACK;
    let mark = gold_inside_out::game::weapons::bomb_spot(g.w().resource::<Terrain>(), from, gold_inside_out::game::weapons::bomb_start(p.air.vel), Vec2::ZERO);
    g.w().resource_mut::<Pilot>().bombs = false;
    let mut last = Vec3::ZERO;
    for _ in 0..240 {
        g.0.update();
        let w = g.w();
        let Some(b) = w.query_filtered::<&Body, With<Shot>>().iter(w).next() else { break };
        last = b.pos;
    }
    assert!(last.distance(mark) < 2.5, "fell at {last}, mark at {mark}");
}

#[test]
fn landing_takes_the_pad_and_opens_the_shop_and_nothing_is_free() {
    let mut g = Game::new();
    let pad = g.pads()[1];
    let e = g.lead();
    g.with(e, |p| (p.hull, p.fuel, p.ammo, p.bombs) = (20.0, 30.0, 100, 3));
    g.land_on(pad);
    assert_eq!(g.mode(), Mode::Shop);
    let p = g.plane(e);
    assert_eq!(p.status, Status::Parked(pad));
    assert_eq!((p.hull, p.ammo, p.bombs), (20.0, 100, 3));
    assert!(p.fuel < 30.0 && p.fuel > 25.0);
    assert!(g.w().resource::<Sites>().list[pad].mine);
    assert_eq!(g.w().resource::<Checkpoint>().0, pad);
    assert_eq!(g.gold(), t::pad_gold());
    // And away again.
    g.w().write_message(Order::TakeOff { first: 0, second: None });
    g.run(2.0);
    assert_eq!(g.mode(), Mode::Fly);
    assert_eq!(g.plane(e).status, Status::Flying);
}

#[test]
fn coming_in_too_fast_skids_first() {
    let mut g = Game::new();
    let pad = g.pads()[1];
    let s = g.w().resource::<Terrain>().sites[pad];
    let e = g.put(s.pos.x, s.pos.y - 11.0, s.base + s.tall + t::GEAR + 0.2, 60.0);
    g.w().resource_mut::<Pilot>().climb = -1.0;
    g.run(0.2);
    let p = g.plane(e);
    assert_eq!(p.status, Status::Flying);
    assert!(p.hull < t::KESTREL.hull);
    assert!(g.w().resource::<Scroll>().speed < 55.0);
}

#[test]
fn back_stops_then_flies_tail_first() {
    let mut g = Game::new();
    g.put(0.0, 230.0, 60.0, 40.0);
    // A loaded plane needs longer.
    let w = {
        let e = g.lead();
        g.plane(e).weight()
    };
    assert!(w > 1.5);
    g.w().resource_mut::<Pilot>().throttle = -1.0;
    g.run(40.0 / t::BRAKE);
    assert!(g.w().resource::<Scroll>().speed > 10.0);
    g.run(40.0 / t::BRAKE * (w - 1.0) + 0.1);
    assert_eq!(g.w().resource::<Scroll>().speed, 0.0, "hangs still first");
    g.run(3.0);
    let s = *g.w().resource::<Scroll>();
    assert_eq!(s.speed, t::SPEED_MIN);
    g.w().resource_mut::<Pilot>().throttle = 1.0;
    g.run(9.0);
    let top = g.w().resource::<Scroll>().speed;
    assert!(top > t::SPEED_MAX * 0.95 && top <= t::SPEED_MAX, "{top}");
}

#[test]
fn the_plane_stays_on_the_screen() {
    let mut g = Game::new();
    let e = g.put(0.0, 230.0, 60.0, 0.0);
    g.w().resource_mut::<Pilot>().steer = 1.0;
    g.w().resource_mut::<Pilot>().climb = 1.0;
    g.run(4.0);
    let p = g.pos(e);
    assert_eq!((p.x, p.z), (t::edge(t::CEILING), t::CEILING));
    // The whole wing is still in the picture.
    let view = gold_inside_out::render::View::at(g.w().resource::<Scroll>().y - t::behind(t::CEILING), 9.0 / 16.0);
    let (tip, _) = view.project(p + Vec3::X * t::PLANE_SIZE * 0.94);
    assert!(tip.x < 1.04 && tip.y < 1.0, "wing tip at {tip}");
}

#[test]
fn two_planes_need_two_pads_to_win() {
    let mut g = Game::new();
    let first = g.lead();
    let second = g.second(Kind::Tempest);
    let pads = g.pads();
    let need = g.w().resource::<Goals>().needed;
    g.w().resource_mut::<Goals>().wrecked = need;
    g.land_on(pads[1]);
    assert_eq!(g.mode(), Mode::Shop, "one plane down is not a win");
    g.w().write_message(Order::FlyOther);
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Fly);
    assert!(g.plane(second).lead);
    assert_eq!(g.plane(first).status, Status::Parked(pads[1]));

    // The same pad is taken: the second plane cannot set down there.
    g.land_on(pads[1]);
    assert_eq!(g.mode(), Mode::Fly);
    assert_eq!(g.plane(second).status, Status::Flying);

    // Its own pad ends the stage.
    g.land_on(pads[2]);
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Won);
}

#[test]
fn one_plane_wins_only_after_enough_buildings() {
    let mut g = Game::new();
    let pads = g.pads();
    g.land_on(pads[1]);
    assert_eq!(g.mode(), Mode::Shop);
    g.w().write_message(Order::TakeOff { first: 0, second: None });
    g.run(0.2);
    let need = g.w().resource::<Goals>().needed;
    g.w().resource_mut::<Goals>().wrecked = need;
    g.land_on(pads[2]);
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Won);
}

#[test]
fn a_spare_takes_off_from_the_last_pad_and_the_valley_stays_as_it_is() {
    let mut g = Game::new();
    g.second(Kind::Cinder);
    g.w().resource_mut::<Wallet>().gold = 5000;
    // What is bought waits on the ground, first bought first.
    assert!(buy(g.w(), Offer::Plane(Kind::Tempest)));
    assert!(buy(g.w(), Offer::Plane(Kind::Broadside)));
    let kinds = |game: &mut Game| return game.w().resource::<Hangar>().0.iter().map(|p| return p.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&mut g), [Kind::Tempest, Kind::Broadside]);
    assert_eq!(g.count::<Plane>(), 2, "never more than two in the air");
    // One building is down already, and the ground near it is burnt.
    let (spire, top) = g.site_top(Built::Spire);
    g.w().write_message(Hit::Site { site: spire, amount: 1000.0, at: top, way: Vec3::Y, lead: true });
    g.run(t::FALL_TIME + 0.4);
    let burnt = g.w().resource::<Terrain>().scars.burnt;
    let gold = g.gold();
    let pad = g.pads()[3];
    g.w().insert_resource(Checkpoint(pad));
    g.put(0.0, 230.0, 60.0, 0.0);
    for _ in 0..2 {
        let who = g.lead();
        g.lose(who);
    }
    assert_eq!(g.w().resource::<Goals>().planes_lost, 2);
    g.run(planes::GONE_TIME + 0.2);
    // The spare stands on the pad with the shop open, as it was bought: whole and empty.
    assert_eq!(g.mode(), Mode::Shop);
    let e = g.lead();
    let p = g.plane(e);
    assert_eq!((p.status, p.kind, p.load()), (Status::Parked(pad), Kind::Tempest, Load { hull: t::TEMPEST.hull as u32, fuel: 0, ammo: 0, bombs: 0 }));
    assert_eq!(g.count::<Plane>(), 1);
    assert_eq!(kinds(&mut g), [Kind::Broadside]);
    // Losing planes costs nothing but the planes, and what was wrecked stays wrecked.
    assert_eq!(g.gold(), gold);
    assert_eq!(g.w().resource::<Goals>().wrecked, 1);
    assert!(!g.w().resource::<Sites>().standing(spire));
    assert!(g.w().resource::<Terrain>().scars.burnt >= burnt);
    // Nobody leaves with an empty tank. With some fuel both can go.
    g.go();
    assert_eq!(g.mode(), Mode::Shop);
    let some = Load { hull: 100, fuel: 40, ammo: 50, bombs: 2 };
    for slot in 0..2 {
        g.w().write_message(Order::Load { slot, load: some });
    }
    g.w().write_message(Order::TakeOff { first: 0, second: Some(1) });
    g.run(0.5);
    assert_eq!(g.mode(), Mode::Fly);
    assert!(g.w().resource::<Hangar>().0.is_empty());
    assert_eq!(g.count::<Plane>(), 2);
    assert!(g.plane(e).flying());
    let w = g.w();
    assert!(w.query::<&Plane>().iter(w).all(|plane| return plane.flying() && plane.fuel > 38.0 && plane.ammo == 50));
}

#[test]
fn losing_every_plane_you_own_loses_the_game() {
    let mut g = Game::new();
    g.w().resource_mut::<Wallet>().gold = 5000;
    g.put(0.0, 230.0, 60.0, 0.0);
    let who = g.lead();
    g.lose(who);
    assert_eq!(g.mode(), Mode::Fly, "a moment to see it happen");
    g.run(planes::GONE_TIME + 0.2);
    // Gold does not help any more: only planes count.
    assert_eq!(g.mode(), Mode::Lost);
    assert_eq!(g.w().resource::<Goals>().last, Some((Kind::Kestrel, Cause::Shots)));
    // A new game starts from the beginning, with a full plane and no gold.
    new_run(g.w());
    g.w().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Fly);
    let e = g.lead();
    let p = g.plane(e);
    assert_eq!((p.kind, p.status, p.load()), (Kind::Kestrel, Status::Parked(0), Load::most(Kind::Kestrel, &Upgrades::default())));
    assert_eq!(g.gold(), 0);
    assert!(g.w().resource::<Hangar>().0.is_empty());
}

// --- What a pad sells --------------------------------------------------------------------------

/// A plane with little left stands on a pad,
/// and you have this much gold.
fn on_pad_with(gold: u32) -> (Game, Entity) {
    let mut g = Game::new();
    let e = g.lead();
    g.with(e, |p| (p.hull, p.fuel, p.ammo, p.bombs) = (60.0, 20.0, 100, 4));
    let pad = g.pads()[1];
    g.land_on(pad);
    g.with(e, |p| p.fuel = 20.0);
    g.w().resource_mut::<Wallet>().gold = gold;
    return (g, e)
}

#[test]
fn everything_on_board_costs_gold_and_pays_nothing_back() {
    let (mut g, e) = on_pad_with(1000);
    let hull = t::KESTREL.hull;
    let full = Load { hull: hull as u32, fuel: 100, ammo: 420, bombs: 16 };
    let bill = (80.0 * t::FUEL_PRICE + 320.0 * t::KESTREL.shot_price + 12.0 * t::BOMB_PRICE + (hull - 60.0) / t::KESTREL.hull * t::MEND_PRICE - 0.001).ceil() as u32;
    assert_eq!(g.plane(e).cost(&full), bill);
    assert!(shop::load(g.w(), 0, full));
    assert_eq!(g.gold(), 1000 - bill);
    assert_eq!(g.plane(e).load(), full);
    // Bombs left behind pay nothing, and cost again next time.
    assert!(shop::load(g.w(), 0, Load { bombs: 2, ..full }));
    assert_eq!(g.gold(), 1000 - bill);
    assert_eq!(g.plane(e).bombs, 2);
    assert!(shop::load(g.w(), 0, full));
    assert_eq!(g.gold(), 1000 - bill - (14.0 * t::BOMB_PRICE).ceil() as u32);
    // No more than fits.
    assert!(shop::load(g.w(), 0, Load { hull: 900, fuel: 900, ammo: 9000, bombs: 900 }));
    assert_eq!(g.plane(e).load(), full);
}

#[test]
fn without_the_gold_nothing_is_loaded() {
    let (mut g, e) = on_pad_with(10);
    let was = g.plane(e).load();
    assert!(!shop::load(g.w(), 0, Load { fuel: 100, ..was }));
    assert_eq!((g.gold(), g.plane(e).load()), (10, was));
    // The suggestion never costs more than you have, and starts with fuel.
    for gold in [0, 3, 10, 40, 90, 200, 1000] {
        g.w().resource_mut::<Wallet>().gold = gold;
        let list = shop::here(g.w());
        let l = shop::fill(&list, &[0], &Upgrades::default(), gold, 1.0);
        assert!(list[0].cost(&l[0]) <= gold, "{gold}");
        assert!(gold < 3 || l[0].fuel > was.fuel);
        assert!(shop::load(g.w(), 0, l[0]));
        g.with(e, |p| *p = Plane { hull: 60.0, fuel: 20.0, ammo: 100, bombs: 4, ..p.clone() });
    }
}

#[test]
fn planes_keep_their_own_shots_and_you_choose_who_flies() {
    let (mut g, e) = on_pad_with(3000);
    assert!(buy(g.w(), Offer::Plane(Kind::Tempest)));
    assert!(buy(g.w(), Offer::Plane(Kind::Cinder)));
    // Load the first spare. The other two stay as they are.
    let l = Load { hull: t::TEMPEST.hull as u32, fuel: 60, ammo: 200, bombs: 8 };
    let before = g.gold();
    assert!(shop::load(g.w(), 1, l));
    assert_eq!(before - g.gold(), (60.0 * t::FUEL_PRICE + 200.0 * t::TEMPEST.shot_price + 8.0 * t::BOMB_PRICE).ceil() as u32);
    assert_eq!(g.plane(e).load(), Load { hull: 60, fuel: 20, ammo: 100, bombs: 4 });
    // Fly the Tempest and leave the Kestrel. Its shots stay with it.
    g.w().write_message(Order::TakeOff { first: 1, second: None });
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Fly);
    let p = g.plane(e);
    assert_eq!((p.kind, p.ammo, p.bombs), (Kind::Tempest, 200, 8));
    let left: Vec<(Kind, Load)> = g.w().resource::<Hangar>().0.iter().map(|kept| return (kept.kind, kept.load())).collect();
    assert_eq!(left, [(Kind::Kestrel, Load { hull: 60, fuel: 20, ammo: 100, bombs: 4 }), (Kind::Cinder, Load { hull: t::CINDER.hull as u32, fuel: 0, ammo: 0, bombs: 0 })]);
    // On the next pad both come along; the one without fuel cannot.
    let pad = g.pads()[2];
    g.land_on(pad);
    g.w().write_message(Order::TakeOff { first: 0, second: Some(2) });
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Shop, "a dry plane does not take off");
    g.w().write_message(Order::TakeOff { first: 1, second: Some(0) });
    g.run(0.1);
    let lead = g.lead();
    assert_eq!(g.plane(lead).kind, Kind::Kestrel);
    assert_eq!(g.count::<Plane>(), 2);
}

const GUNS: Offer = Offer::Arm(Kind::Kestrel, 0);
/// Upgrades of one weapon only.
fn steps(kind: Kind, s: [usize; 3]) -> [[usize; 3]; MOST_KINDS] {
    let mut all = [[0; 3]; MOST_KINDS];
    all[kind as usize] = s;
    return all
}

fn owned(kinds: &[Kind]) -> [Stock; MOST_KINDS] {
    let mut all = [Stock::ForSale; MOST_KINDS];
    kinds.iter().for_each(|k| all[k.number()] = Stock::Yours);
    return all
}

#[test]
fn the_shop_sells_what_it_says() {
    let mut g = Game::new();
    g.w().resource_mut::<Wallet>().gold = t::PRICE_ARM[0] + t::PRICE_HULL[0];
    assert!(buy(g.w(), GUNS));
    assert!(buy(g.w(), Offer::Hull));
    assert!(!buy(g.w(), GUNS), "no gold left");
    assert_eq!(g.gold(), 0);
    assert_eq!(*g.w().resource::<Upgrades>(), Upgrades { planes: owned(&[Kind::Kestrel]), arms: steps(Kind::Kestrel, [1, 0, 0]), hull: 1, ..default() });
    let e = g.lead();
    assert_eq!(g.plane(e).hull, t::KESTREL.hull * (1.0 + t::HULL_STEP));
    g.w().resource_mut::<Wallet>().gold = 100_000;
    while buy(g.w(), GUNS) {}
    assert_eq!(g.w().resource::<Upgrades>().of(Kind::Kestrel), [3, 0, 0]);
    // A gun without a plane is not for sale. So every kind first, each once: that is all there are.
    assert!(!buy(g.w(), Offer::Arm(Kind::Tempest, 0)));
    for k in KINDS {
        assert_eq!(buy(g.w(), Offer::Plane(k)), k != Kind::Kestrel, "{k:?}");
        assert!(!buy(g.w(), Offer::Plane(k)), "a second {k:?}");
    }
    assert_eq!(g.w().resource::<Hangar>().0.len(), shop::MOST_SPARES);
    // Every kind has steps of its own, all at the same prices.
    assert_eq!(g.w().resource::<Upgrades>().of(Kind::Tempest), [0, 0, 0]);
    for (kind, i) in KINDS.into_iter().flat_map(|k| return (0..3).map(move |i| return (k, i))).filter(|x| return *x != (Kind::Kestrel, 0)) {
        for price in t::PRICE_ARM {
            let was = g.gold();
            assert!(buy(g.w(), Offer::Arm(kind, i)));
            assert_eq!(was - g.gold(), price);
        }
        assert!(!buy(g.w(), Offer::Arm(kind, i)));
    }
    // Bigger tanks hold more and are heavier when full, but come empty.
    let was = g.plane(e).load();
    let heavy = g.plane(e).weight();
    assert!(buy(g.w(), Offer::Stores));
    assert_eq!(g.plane(e).load(), was);
    let up = *g.w().resource::<Upgrades>();
    let most = Load::most(Kind::Kestrel, &up);
    assert_eq!((most.fuel, most.ammo, most.bombs), (125, 525, 20));
    assert!(shop::load(g.w(), 0, most));
    assert!(g.plane(e).weight() > heavy + 0.1);
    assert_eq!(full_hull(Kind::Kestrel, &up), t::KESTREL.hull * (1.0 + t::HULL_STEP));
}

#[test]
fn a_lost_plane_is_gone_for_good() {
    let (mut g, first) = on_pad_with(3000);
    assert!(buy(g.w(), Offer::Plane(Kind::Falcon)));
    g.w().write_message(Order::TakeOff { first: 0, second: None });
    g.run(0.1);
    assert_eq!(g.mode(), Mode::Fly);
    g.lose(first);
    g.run(planes::GONE_TIME + 0.2);
    assert_eq!(g.mode(), Mode::Shop);
    // Neither the plane nor anything for its gun, however much gold there is.
    assert_eq!(price_of(g.w().resource::<Upgrades>(), Offer::Plane(Kind::Kestrel)), None);
    assert!(!buy(g.w(), Offer::Plane(Kind::Kestrel)) && !buy(g.w(), GUNS) && !buy(g.w(), Offer::Plane(Kind::Falcon)));
    // The others still stand in the shop, but only a plane that you own keeps you in the game.
    let falcon = g.lead();
    let full = Load::most(Kind::Falcon, g.w().resource::<Upgrades>());
    assert!(shop::load(g.w(), 0, full));
    g.w().write_message(Order::TakeOff { first: 0, second: None });
    g.run(0.1);
    assert!(g.gold() >= Kind::Tempest.craft().price);
    g.lose(falcon);
    g.run(planes::GONE_TIME + 0.2);
    assert_eq!(g.mode(), Mode::Lost);
}

// --- Stuck on the ground ------------------------------------------------------------------------

/// Land with an empty tank on a pad you already hold.
fn land_dry(g: &mut Game, gold: u32) {
    let pad = g.pads()[1];
    g.w().resource_mut::<Wallet>().gold = gold;
    let s = g.w().resource::<Terrain>().sites[pad];
    let e = g.put(s.pos.x, s.pos.y - 4.0, s.base + s.tall + 4.0, 12.0);
    g.with(e, |p| p.fuel = 0.0);
    g.run(1.5);
}

#[test]
fn no_gold_and_an_empty_tank_lose() {
    // The only plane left is a spare without fuel, on the pad, with nothing to buy fuel with.
    let spare = |gold: u32| {
        let mut g = Game::new();
        g.w().resource_mut::<Hangar>().0.push(Plane::new(Kind::Cinder));
        g.w().resource_mut::<Wallet>().gold = gold;
        g.put(0.0, 230.0, 60.0, 0.0);
        let who = g.lead();
        g.lose(who);
        g.run(planes::GONE_TIME + 0.2);
        return g
    };
    let mut g = spare(0);
    assert_eq!(g.mode(), Mode::Lost);
    assert_eq!(g.w().resource::<Goals>().last, Some((Kind::Cinder, Cause::Broke)));
    // Less than the smallest sale of fuel is as good as nothing.
    let step = (t::FUEL_STEP as f32 * t::FUEL_PRICE).ceil() as u32;
    assert_eq!(spare(step - 1).mode(), Mode::Lost);
    let mut with_step = spare(step);
    assert_eq!(with_step.mode(), Mode::Shop);
    // The shop does not take the gold you need for fuel.
    with_step.w().resource_mut::<Wallet>().gold = t::PRICE_ARM[0] + 1;
    assert!(!buy(with_step.w(), GUNS));
}

#[test]
fn a_dry_landing_does_not_lose_when_something_can_go_on() {
    // Every landing is the first one on its pad, and the pad pays first.
    let mut g = Game::new();
    land_dry(&mut g, 0);
    assert_eq!((g.mode(), g.gold()), (Mode::Shop, t::pad_gold()));
    // Another plane is in the air: fly that one.
    let mut two_planes = Game::new();
    let second = two_planes.second(Kind::Tempest);
    land_dry(&mut two_planes, 0);
    assert_eq!(two_planes.mode(), Mode::Shop);
    two_planes.w().write_message(Order::FlyOther);
    two_planes.run(0.1);
    assert_eq!((two_planes.mode(), two_planes.lead()), (Mode::Fly, second));
    // A spare has fuel.
    let mut spare_plane = Game::new();
    spare_plane.w().resource_mut::<Hangar>().0.push(Plane::full(Kind::Cinder, &Upgrades::default()));
    land_dry(&mut spare_plane, 0);
    assert_eq!(spare_plane.mode(), Mode::Shop);
    spare_plane.w().write_message(Order::TakeOff { first: 1, second: None });
    spare_plane.run(0.1);
    let lead = spare_plane.lead();
    assert_eq!((spare_plane.mode(), spare_plane.plane(lead).kind), (Mode::Fly, Kind::Cinder));
    // And the landing that wins still wins.
    let mut winner = Game::new();
    let need = winner.w().resource::<Goals>().needed;
    winner.w().resource_mut::<Goals>().wrecked = need;
    land_dry(&mut winner, 0);
    assert_eq!(winner.mode(), Mode::Won);
}

#[test]
fn low_fuel_is_said_once_and_early_enough() {
    // From every place in the valley: after the first warning there is fuel to reach a pad and to
    // look for a good moment, after the second one just enough.
    let land = land();
    let mut y = 150.0;
    while y < 2530.0 {
        let need = planes::fuel_to_pad(&land, &[], y, 0.0);
        assert!(need < 25.0, "{need} at {y}");
        y += 10.0;
    }
    let mut g = Game::new();
    let e = g.put(0.0, 500.0, 60.0, 0.0);
    let first = planes::fuel_to_pad(&land, &[], 500.0, 0.0) * t::LOW_FUEL + t::LOW_ROOM;
    g.with(e, |p| p.fuel = first + 0.6);
    let mut said = Vec::new();
    // Hanging still it is not long from one to the other.
    for _ in 0..60 * 15 {
        g.0.update();
        said.extend(g.w().resource_mut::<Messages<Fx>>().drain().filter_map(|f| if let Fx::Low { what, lead: true, .. } = f { return Some(what) } else { return None }));
    }
    assert_eq!(said, [Short::Fuel, Short::FuelNow]);
}

// --- Momentum and weight ------------------------------------------------------------------------

fn frame(weight: f32, engine: bool) -> Frame {
    return Frame::new(&t::KESTREL, weight, 0, engine)
}
fn air(v: Vec3) -> Air {
    return Air { vel: v, hold: v.y, still: 0.0 }
}

#[test]
fn loads_weigh_as_much_as_on_a_real_mustang() {
    let c = &t::KESTREL;
    let full = |f: f32, a: u32, b: u32| return weight(c, f, a, b);
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.001, "{a} {b}");
    near(full(0.0, 0, 0), 1.0);
    near(full(100.0, 0, 0), 1.21);
    near(full(0.0, 420, 0), 1.08);
    near(full(0.0, 0, 16), 1.26);
    near(full(100.0, 420, 16), 1.55);
    // The same engine speeds a full plane up about a third more slowly.
    let k = frame(1.55, true).push() / frame(1.0, true).push();
    assert!((0.60..0.70).contains(&k), "{k}");
    // Dropping bombs shows at once, and so does burning fuel.
    let mut g = Game::new();
    let e = g.put(0.0, 230.0, 55.0, 30.0);
    let before = g.plane(e).weight();
    g.w().resource_mut::<Pilot>().bombs = true;
    g.run(0.1);
    let after = g.plane(e).weight();
    assert!((before - after - 0.26 / 16.0).abs() < 0.001, "{before} {after}");
    // Time to 50 from a standstill.
    let time = |w: f32| {
        let f = frame(w, true);
        let (mut a, pace) = (Air::default(), f.pace(1.0 / 60.0));
        return (0..600).find(|_| {
            f.step(&mut a, &Pilot { throttle: 1.0, ..default() }, &pace);
            return a.vel.y >= 50.0
        }).unwrap() as f32 / 60.0
    };
    let (light, heavy) = (time(1.0), time(1.55));
    assert!((1.0..1.4).contains(&light) && (1.5..2.1).contains(&heavy), "{light} {heavy}");
}

#[test]
fn climbing_costs_speed_and_diving_gains_it() {
    let f = frame(1.4, true);
    let pace = f.pace(1.0 / 60.0);
    let after = |climb: f32| {
        let mut a = air(Vec3::Y * 50.0);
        for _ in 0..60 {
            f.step(&mut a, &Pilot { climb, ..default() }, &pace);
        }
        return a.vel.y
    };
    let (up, level, down) = (after(1.0), after(0.0), after(-1.0));
    assert!(up < level - 4.0 && down > level + 8.0, "{up} {level} {down}");
    // Nothing starts or stops at once: after a tenth of a second a plane has not yet half its speed to the side.
    let mut a = air(Vec3::Y * 40.0);
    for _ in 0..6 {
        f.step(&mut a, &Pilot { steer: 1.0, throttle: 1.0, ..default() }, &pace);
    }
    assert!(a.vel.x > 5.0 && a.vel.x < t::STEER_SPEED * 0.5, "{}", a.vel.x);
    assert!(a.vel.y < 44.0);
}

#[test]
fn a_fast_high_plane_glides_much_farther_than_a_slow_low_one() {
    let f = frame(1.1, false);
    let reach = |z: f32, v: f32| return f.reach(z, air(Vec3::Y * v), 4.0);
    let (best, worst, cruise) = (reach(t::CEILING, t::SPEED_MAX), reach(14.0, 20.0), reach(35.0, 46.0));
    println!("glides: high and fast {best:.0}, at 35 and 46 fast {cruise:.0}, low and slow {worst:.0}");
    assert!(best > 3.0 * worst && best > 450.0, "{best} {worst}");
    assert!(cruise > 1.5 * worst && cruise < best);
}

#[test]
fn without_fuel_the_sum_of_speed_and_height_never_grows() {
    let f = frame(1.3, false);
    let pace = f.pace(1.0 / 60.0);
    // Sticks thrown about in every way.
    for case in 0..240u32 {
        let k = |n: u32| return ((case.wrapping_mul(2654435761).rotate_left(n)) % 1000) as f32 / 1000.0;
        let mut a = air(vec3(k(3) * 80.0 - 40.0, k(7) * 120.0 - 30.0, k(11) * 50.0 - 25.0));
        let mut z = 200.0f32;
        let mut last = a.vel.length_squared() * 0.5 + t::GRAVITY * z;
        for i in 0..360u32 {
            let wave = |s: f32| return ((i as f32 * 0.05 * (1.0 + s) + case as f32 + s * 9.0) as i32 % 3 - 1) as f32;
            f.step(&mut a, &Pilot { steer: wave(0.3), climb: wave(0.9), throttle: wave(0.1), ..default() }, &pace);
            z += a.vel.z / 60.0;
            let now = a.vel.length_squared() * 0.5 + t::GRAVITY * z;
            assert!(now <= last + 0.02, "case {case}, step {i}: {last} to {now}, {a:?}");
            last = now;
        }
    }
}

#[test]
fn a_plane_too_slow_to_fly_drops_its_nose_and_catches_itself() {
    let f = frame(1.0, false);
    let pace = f.pace(1.0 / 60.0);
    let mut a = air(Vec3::Y * 5.0);
    let mut fell = 0.0f32;
    for _ in 0..300 {
        // Pulling up does not help.
        f.step(&mut a, &Pilot { climb: 1.0, ..default() }, &pace);
        fell = fell.min(a.vel.z);
    }
    assert!(fell < -8.0, "{fell}");
    for _ in 0..240 {
        f.step(&mut a, &Pilot::default(), &pace);
    }
    assert!(a.vel.y > f.stall() && a.vel.z > -9.0, "{a:?}");
}

#[test]
fn a_plane_without_fuel_can_still_land() {
    let mut g = Game::new();
    let pad = g.pads()[1];
    let s = g.w().resource::<Terrain>().sites[pad];
    let e = g.put(s.pos.x, s.pos.y - 150.0, s.base + s.tall + 17.0, 40.0);
    g.with(e, |p| (p.fuel, p.ammo, p.bombs) = (0.0, 0, 0));
    *g.w().resource_mut::<Pilot>() = Pilot { guns: true, bombs: true, throttle: 1.0, ..default() };
    g.run(0.5);
    assert_eq!(g.count::<Shot>(), 0, "nothing to fire");
    assert!(g.w().resource::<Scroll>().speed < 40.0, "the throttle does nothing");
    // Pull up to lose speed, then let it sink onto the pad.
    for _ in 0..60 * 12 {
        let d = s.pos.y - g.pos(e).y;
        let v = g.w().resource::<Scroll>().speed;
        *g.w().resource_mut::<Pilot>() = Pilot { climb: if d < 30.0 && v > 17.0 { 0.45 } else { 0.0 }, ..default() };
        g.0.update();
        if g.mode() != Mode::Fly {
            break;
        }
    }
    assert_eq!(g.mode(), Mode::Shop, "at {} with {:?}", g.pos(e), g.plane(e));
    assert_eq!(g.plane(e).fuel, 0.0);
}

#[test]
fn the_other_plane_glides_to_a_pad_without_fuel_and_waits_there() {
    let mut g = Game::new();
    let first = g.lead();
    let second = g.second(Kind::Tempest);
    let pad = g.pads()[1];
    let s = g.w().resource::<Terrain>().sites[pad];
    g.put(20.0, s.pos.y - 160.0, 50.0, 30.0);
    g.w().get_mut::<Body>(second).unwrap().jump(vec3(-10.0, s.pos.y - 210.0, 48.0));
    g.with(second, |p| {
        p.fuel = 0.0;
        p.air = air(Vec3::Y * 46.0);
    });
    // You hold still high above the pad meanwhile.
    g.w().get_mut::<Plane>(first).unwrap().safe = 1000.0;
    for _ in 0..60 * 16 {
        let v = g.w().resource::<Scroll>().speed;
        let y = g.pos(first).y;
        *g.w().resource_mut::<Pilot>() = Pilot { throttle: if y > s.pos.y - 20.0 && v > 0.0 { -1.0 } else { 0.0 }, ..default() };
        g.0.update();
    }
    let at = g.pos(second);
    assert!(g.plane(second).flying(), "{:?} at {at}", g.plane(second).status);
    assert!(at.truncate().distance(s.pos) < s.r && at.z < s.base + s.tall + t::GEAR + 0.5, "at {at}, pad at {}", s.pos);
    // Take over, and it is landed.
    g.w().resource_mut::<Pilot>().swap = true;
    g.run(0.2);
    assert_eq!(g.mode(), Mode::Shop);
    assert_eq!(g.plane(second).status, Status::Parked(pad));
}

#[test]
fn everything_fired_keeps_the_movement_of_who_fired_it() {
    let own = vec3(30.0, 45.0, -12.0);
    let mut g = Game::new();
    let e = g.put(0.0, 230.0, 50.0, 45.0);
    g.with(e, |p| p.air = air(own));
    *g.w().resource_mut::<Pilot>() = Pilot { guns: true, bombs: true, steer: 1.0, ..default() };
    g.run(1.0 / 60.0);
    let plane_vel = g.plane(e).air.vel;
    let w = g.w();
    let shots: Vec<Shot> = w.query::<&Shot>().iter(w).copied().collect();
    assert_eq!(shots.len(), 2);
    for s in shots {
        let rest = s.vel - plane_vel;
        match s.sort {
            Sort::Bolt { .. } => assert!((rest.length() - t::BOLT_SPEED).abs() < 1.5 && rest.x.abs() < 3.0, "{rest}"),
            _ => assert!(rest.x.abs() < 0.1 && rest.y.abs() < 0.1 && rest.z < 0.0 && rest.z > -8.0, "{rest}"),
        }
    }
    // An enemy flyer's shots as well.
    let mut foe_shot = Game::new();
    foe_shot.put(0.0, 230.0, 34.0, 40.0);
    let f = foe_shot.foe(FoeKind::Wraith, vec3(4.0, 300.0, 36.0));
    for _ in 0..300 {
        let vel = foe_shot.w().get::<Foe>(f).map(|foe| return foe.vel);
        foe_shot.0.update();
        let world = foe_shot.w();
        if let Some(s) = world.query::<&Shot>().iter(world).next().copied() {
            let now = world.get::<Foe>(f).unwrap().vel;
            assert!(((s.vel - now).length() - t::WRAITH.shot_speed).abs() < 1.0 || ((s.vel - vel.unwrap()).length() - t::WRAITH.shot_speed).abs() < 1.0);
            return;
        }
    }
    panic!("it never fired");
}

#[test]
fn machines_need_time_to_start_and_to_stop() {
    let mut g = Game::new();
    let e = g.put(19.0, 1130.0, 45.0, 0.0);
    g.w().get_mut::<Plane>(e).unwrap().safe = 1000.0;
    let l = Level::stage_one();
    let road = l.roads.iter().min_by(|a, b| return (a.a.y - 1200.0).abs().total_cmp(&(b.a.y - 1200.0).abs())).unwrap();
    let z = g.w().resource::<Terrain>().surface(road.a) + 1.5;
    let tank = g.foe(FoeKind::Tank, road.a.extend(z));
    let mut last = Vec3::ZERO;
    let mut fastest = 0.0f32;
    for _ in 0..60 * 20 {
        g.0.update();
        let v = g.w().get::<Foe>(tank).unwrap().vel;
        let jump = (v - last).length() * 60.0;
        assert!(jump <= t::TANK.speed * 2.0 / t::TANK.lag + 0.5, "from {last} to {v}");
        fastest = fastest.max(v.length());
        last = v;
    }
    assert!(fastest > t::TANK.speed * 0.6, "{fastest}");
}

#[test]
fn what_is_shot_down_keeps_going_while_it_falls() {
    let mut g = Game::new();
    g.put(0.0, 230.0, 50.0, 0.0);
    let f = g.foe(FoeKind::Scarab, vec3(-20.0, 330.0, 40.0));
    g.run(0.8);
    let (at, vel) = (g.pos(f), g.w().get::<Foe>(f).unwrap().vel);
    g.w().write_message(Hit::Foe { who: f, amount: 1000.0, at, lead: true });
    g.run(0.1);
    let w = g.w();
    let (e, wreck) = w.query::<(Entity, &Wreck)>().iter(w).map(|(e, found)| return (e, *found)).next().expect("a wreck");
    assert!((wreck.vel.truncate() - vel.truncate()).length() < 6.0, "{} {vel}", wreck.vel);
    // It may still have been climbing.
    g.run(1.2);
    let now = g.pos(e);
    assert!(now.z < at.z - 3.0, "{now} from {at}");
    // It ends on the ground.
    g.run(3.0);
    assert_eq!(g.count::<Wreck>(), 0);
    // The same goes for your own plane.
    let who = g.lead();
    g.with(who, |p| p.air = air(vec3(20.0, 50.0, 0.0)));
    g.lose(who);
    let world = g.w();
    let v = world.query::<&Wreck>().iter(world).next().expect("your wreck").vel;
    assert!(v.y > 40.0 && v.x > 10.0, "{v}");
}

#[test]
fn every_enemy_of_a_kind_has_the_same_numbers_wherever_it_stands() {
    let mut app = App::new();
    app.insert_resource(land()).add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin, RulesPlugin));
    app.update();
    let w = app.world_mut();
    let list: Vec<(FoeKind, f32)> = w.query::<&Foe>().iter(w).map(|f| return (f.kind, f.hull)).collect();
    assert!(list.len() > 40);
    for (kind, hull) in &list {
        assert_eq!(*hull, kind.stats().hull, "{kind:?}");
        // The numbers belong to the kind alone, not to its place.
        for (other, _) in list.iter().filter(|(o, _)| return o.name() == kind.name()) {
            assert!(std::ptr::eq(kind.stats(), other.stats()) || kind.stats() == other.stats());
        }
    }
}

// --- Two planes ---------------------------------------------------------------------------------

#[test]
fn the_other_plane_takes_over_and_a_parked_one_waits() {
    // In the air: control passes straight on.
    let mut g = Game::new();
    let first = g.lead();
    let second = g.second(Kind::Tempest);
    g.put(0.0, 230.0, 60.0, 0.0);
    g.lose(first);
    assert!(g.plane(second).lead);
    assert!(g.w().get_entity(first).is_err() || g.plane(first).status == Status::Lost);

    // On a pad: the shop opens there, and the flight goes on.
    let mut on_pad = Game::new();
    let parked = on_pad.lead();
    let flier = on_pad.second(Kind::Tempest);
    let pad = on_pad.pads()[1];
    on_pad.land_on(pad);
    on_pad.w().write_message(Order::FlyOther);
    on_pad.run(0.1);
    on_pad.put(0.0, 1500.0, 70.0, 0.0);
    on_pad.lose(flier);
    on_pad.run(planes::GONE_TIME + 0.4);
    assert_eq!(on_pad.lead(), parked);
    assert_eq!(on_pad.plane(parked).status, Status::Parked(pad));
    assert_eq!(on_pad.mode(), Mode::Shop);
    let y = on_pad.w().resource::<Terrain>().sites[pad].pos.y;
    assert!((on_pad.w().resource::<Scroll>().y - y).abs() < 2.0);
    on_pad.go();
    assert_eq!(on_pad.mode(), Mode::Fly);

    // With everything wrecked and the last plane in the air gone, the parked one has won.
    let mut wrecked = Game::new();
    let other = wrecked.second(Kind::Tempest);
    let last_pad = wrecked.pads()[1];
    let need = wrecked.w().resource::<Goals>().needed;
    wrecked.w().resource_mut::<Goals>().wrecked = need;
    wrecked.land_on(last_pad);
    wrecked.w().write_message(Order::FlyOther);
    wrecked.run(0.1);
    wrecked.lose(other);
    wrecked.run(planes::GONE_TIME + 0.4);
    assert_eq!(wrecked.mode(), Mode::Won);
}

#[test]
fn tab_swaps_planes_and_the_other_follows_clear_of_the_land() {
    let mut g = Game::new();
    let first = g.lead();
    let second = g.second(Kind::Tempest);
    g.put(0.0, 160.0, 56.0, 40.0);
    g.w().resource_mut::<Pilot>().swap = true;
    g.run(0.1);
    assert!(g.plane(second).lead && !g.plane(first).lead);
    // Fly half the stage high up at changing speeds; the other plane must never touch the land, and
    // keep up.
    g.with(second, |p| p.safe = 1000.0);
    let mut far = 0.0f32;
    for i in 0..60 * 30 {
        g.w().resource_mut::<Pilot>().throttle = if (i / 60) % 5 == 4 { -0.4 } else { 0.1 };
        g.0.update();
        let (p, q) = (g.pos(first), g.plane(first).turn());
        assert!(!touches(g.w().resource::<Terrain>(), p, q), "follower at {p}");
        assert!(g.plane(first).flying());
        if i > 300 {
            let lead = g.pos(second).y;
            far = far.max((g.pos(first).y - lead).abs());
        }
    }
    assert!(far < 75.0, "it fell {far} behind");
}

#[test]
fn a_mine_goes_off_near_a_plane_and_a_bolt_clears_it() {
    let mut g = Game::new();
    let e = g.put(0.0, 230.0, 40.0, 0.0);
    g.foe(FoeKind::Mine, vec3(3.0, 236.0, 41.0));
    g.run(0.2);
    let h = g.plane(e).hull;
    assert!(h < t::KESTREL.hull && h > 0.0, "hull {h}");
    let mut shot_down = Game::new();
    let shot_plane = shot_down.put(0.0, 230.0, 40.0, 0.0);
    shot_down.foe(FoeKind::Mine, vec3(2.0, 300.0, 44.0));
    shot_down.w().resource_mut::<Pilot>().guns = true;
    shot_down.run(2.0);
    assert_eq!(shot_down.plane(shot_plane).hull, t::KESTREL.hull);
    assert_eq!(shot_down.count::<Foe>(), 0);
}

#[test]
fn the_level_makes_sense() {
    let l = Level::stage_one();
    let land = land();
    for r in &l.roads {
        for k in 0..=20 {
            let p = r.a.lerp(r.b, k as f32 / 20.0);
            assert!(land.surface(p) > WATER + 0.2, "tank in the water at {p}");
            assert!(land.site_at(p).is_none(), "tank in a building at {p}");
        }
    }
    for b in &l.beats {
        for k in 0..=20 {
            let y = b.from + (b.to - b.from) * k as f32 / 20.0;
            let p = vec2(river_x(y), y);
            assert!(land.solid(p) < WATER, "boat on land at {p}");
        }
    }
    for m in &l.mines {
        let spot = gold_inside_out::game::foes::mine_spot(&land, *m);
        assert!(spot.z > land.surface(spot.truncate()) + 5.0 && spot.z < t::CEILING, "mine at {spot}, land {}", land.surface(spot.truncate()));
    }
    for (i, s) in land.sites.iter().enumerate() {
        assert!(s.pos.x.abs() < t::EDGE + 2.0, "out of reach: {:?} at {}", s.kind, s.pos);
        for q in &land.sites[i + 1..] {
            assert!(s.pos.distance(q.pos) > s.r + q.r - if s.kind == Built::Wall { s.r * 0.6 } else { 0.0 }, "{:?} and {:?} overlap near {}", s.kind, q.kind, s.pos);
        }
        if s.kind == Built::Pad {
            // The way in from the front is open at a low height.
            for k in 0..=12 {
                let p = s.pos - Vec2::Y * (s.r + k as f32 * 2.0);
                assert!(land.surface(p) < s.base + s.tall + 9.0, "pad {i} is walled in at {p}");
            }
        }
    }
    // Every ridge leaves a gap that a plane with a third to spare fits through, low down.
    for r in &l.ridges {
        let x = river_x(r.y);
        for y in -40..=40 {
            let at = vec2(x, r.y + y as f32);
            let need = t::PLANE_SIZE * 0.94 * 1.35;
            for k in -4..=4 {
                let p = vec2(river_x(at.y) + need * k as f32 / 4.0, at.y);
                assert!(land.surface(p) < 34.0, "the pass at {} is blocked at {p}: {}", r.y, land.surface(p));
            }
        }
    }
    let goals = land.sites.iter().filter(|s| return t::site_stats(s.kind).goal).count() as u32;
    assert!(goals > t::WRECKS_TO_WIN);
}

#[test]
fn a_bomb_leaves_a_crater_that_stays_and_a_new_game_mends_it() {
    let mut g = Game::new();
    let whole = g.w().resource::<Terrain>().h.clone();
    // A dry, flat spot with nothing built on it.
    let at = {
        let land = g.w().resource::<Terrain>();
        (200..900)
            .flat_map(|y| return (-40..40).map(move |x| return vec2(x as f32, y as f32)))
            .find(|&p| {
                let z = land.solid(p);
                return z > WATER + 3.5 && land.sites.iter().all(|s| return s.pos.distance(p) > s.reach() + 25.0) && (0..12).all(|k| {
                    let q = p + Vec2::from_angle(k as f32 * 0.52) * 9.0;
                    return (land.solid(q) - z).abs() < 1.2
                })
            })
            .expect("a flat spot")
    };
    let before = g.w().resource::<Terrain>().solid(at);
    let dark = |game: &mut Game| {
        let land = game.w().resource::<Terrain>();
        let c = land.col[(at.y * 2.0) as usize * 1024 + ((at.x + 256.0) * 2.0) as usize];
        return c[0] as u32 + c[1] as u32 + c[2] as u32
    };
    let light = dark(&mut g);
    g.w().write_message(Scar::Crater { at: at.extend(before), r: 5.0, burn: 11.0 });
    g.run(0.2);
    let after = g.w().resource::<Terrain>().solid(at);
    assert!(after < before - 1.5, "from {before} to {after}");
    assert!(dark(&mut g) * 10 < light * 7, "from {light} to {}", dark(&mut g));
    // A second bomb digs less, and never through the bottom of the world.
    for _ in 0..12 {
        g.w().write_message(Scar::Crater { at: at.extend(after), r: 5.0, burn: 11.0 });
        g.run(0.1);
    }
    let deepest = g.w().resource::<Terrain>().solid(at);
    assert!(deepest > before - 8.0, "{deepest}");
    // The land far away is untouched.
    let land = g.w().resource::<Terrain>();
    let row = |v: &Vec<u16>, y: f32| return v[(y * 4.0) as usize * 2048..(y * 4.0 + 1.0) as usize * 2048].to_vec();
    assert!(row(&land.h, at.y + 40.0) == row(&whole, at.y + 40.0));
    gold_inside_out::game::new_run(g.w());
    assert!(g.w().resource::<Terrain>().h == whole, "a new game starts on a whole valley");
}

#[test]
fn working_out_heights_again_changes_nothing_by_itself() {
    // Craters and burnt trees rebuild a block of the map; the rest of the block must come out the same.
    let mut g = Game::new();
    let mut land = g.w().resource::<Terrain>().clone();
    let before = land.h.clone();
    for (x, y) in [(-30.0, 300.0), (6.0, 392.0), (40.0, 580.0), (-20.0, 660.0), (0.0, 1862.0), (28.0, 1690.0), (50.0, 2200.0)] {
        land.reshape(vec2(x - 14.0, y - 14.0), vec2(x + 14.0, y + 14.0), true);
    }
    let worst = land.h.iter().zip(&before).map(|(a, b)| return a.abs_diff(*b)).max().unwrap();
    assert!(worst <= 1, "off by {worst} steps of 1/256");
}

#[test]
fn trees_burn_and_stay_burnt() {
    let mut g = Game::new();
    let land = g.w().resource::<Terrain>();
    let tree = land.trees().iter().copied().find(|t| return t.shape == 1 && t.p.y > 250.0 && t.p.x.abs() < 45.0).unwrap();
    let tall = land.solid(tree.p) - tree.z;
    g.w().write_message(Scar::Burn { at: tree.p.extend(tree.z), r: 3.4, heat: 0.9 });
    g.run(0.1);
    let burnt_land = g.w().resource::<Terrain>();
    let left = burnt_land.solid(tree.p + vec2(tree.r * 0.6, 0.0)) - tree.z;
    assert!(left < tall * 0.45, "{left} of {tall} is left beside the trunk");
    assert_eq!(burnt_land.scars.burnt as usize, burnt_land.trees().iter().filter(|t| return t.state != gold_inside_out::world::scars::TreeState::Whole).count());
}

#[test]
fn factories_build_from_the_start_wherever_you_are_until_they_are_wrecked() {
    let mut g = Game::with_factories();
    let e = g.put(0.0, 200.0, 60.0, 0.0);
    g.with(e, |p| p.safe = 1e6);
    let made = |game: &mut Game| return game.w().resource::<Works>().list.iter().map(|w| return w.made).sum::<u32>();
    g.run(t::BUILD_TANK * t::FIRST_BUILT + 1.0);
    // Even the tank works at the far end of the valley has built its first one.
    let l = g.w().resource::<Works>().clone();
    for w in &l.list {
        let kind = g.w().resource::<Terrain>().sites[w.site].kind;
        if matches!(kind, Built::TankWorks | Built::Hangar | Built::MineWorks | Built::Yard) {
            assert!(w.made > 0, "{kind:?}");
        }
    }
    assert!(g.count::<Foe>() > 5);
    // Wreck them all: nothing new comes.
    for w in &l.list {
        g.w().write_message(Hit::Site { site: w.site, amount: 1e5, at: Vec3::ZERO, way: Vec3::Y, lead: true });
    }
    g.run(3.0);
    let n = made(&mut g);
    g.run(120.0);
    assert_eq!(made(&mut g), n);
}

#[test]
fn a_factory_waits_while_too_many_of_its_machines_live() {
    let mut g = Game::with_factories();
    let e = g.put(0.0, 200.0, 60.0, 0.0);
    g.with(e, |p| p.safe = 1e6);
    for w in &mut g.w().resource_mut::<Works>().list {
        w.made = 20;
    }
    for _ in 0..5 {
        g.run(60.0);
        let w = g.w();
        let mut of = std::collections::BTreeMap::new();
        for f in w.query::<&Foe>().iter(w) {
            if let Some(m) = f.maker {
                *of.entry(m).or_insert(0) += 1;
            }
        }
        assert!(of.values().all(|&n| return n <= t::MOST_BUILT + 1), "{of:?}");
    }
}

#[test]
fn water_stops_tanks_and_land_stops_boats() {
    let mut g = Game::with_factories();
    let stage = Level::stage_one();
    for r in stage.roads.iter().chain(&stage.walks) {
        let z = g.w().resource::<Terrain>().surface(r.a) + 1.5;
        g.foe(if r.a.y > 1300.0 { FoeKind::Golem } else { FoeKind::Tank }, r.a.extend(z));
    }
    for b in &stage.beats {
        g.foe(FoeKind::Boat, vec2(river_x(b.from), b.from).extend(WATER + 1.0));
    }
    // You fly the whole valley up and down again, and they come after you.
    let e = g.put(0.0, 200.0, 75.0, 0.0);
    g.with(e, |p| p.safe = 1e6);
    let mut moved = 0.0f32;
    for step in 0..60 * 100 {
        if step % 60 == 0 {
            let y = 200.0 + 2200.0 * (1.0 - ((step as f32 / 60.0) / 50.0 - 1.0).abs());
            g.put(20.0, y, 75.0, 0.0);
            g.with(e, |p| p.safe = 1e6);
        }
        g.0.update();
        if step % 10 != 0 {
            continue;
        }
        let w = g.w();
        let list: Vec<(FoeKind, Vec3, Vec3)> = w.query::<(&Foe, &Body)>().iter(w).map(|(f, b)| return (f.kind, b.pos, f.vel)).collect();
        let land = w.resource::<Terrain>();
        for (kind, at, vel) in list {
            let h = land.surface(at.truncate());
            match kind {
                FoeKind::Tank | FoeKind::Golem => {
                    assert!(h > WATER + 0.1, "{kind:?} in the water at {at}");
                    moved = moved.max(vel.length());
                }
                FoeKind::Boat => assert!(h <= WATER + 0.3, "boat on land at {at}"),
                _ => {}
            }
        }
    }
    assert!(moved > 5.0);
}

/// Break one of these,
/// built by nobody or by a factory.
/// Gives the gold it paid,
/// and what was said to have paid.
fn broken(kind: FoeKind, number: u32) -> (u32, u32) {
    let mut g = Game::new();
    g.put(0.0, 230.0, 50.0, 0.0);
    let at = vec3(30.0, 330.0, 40.0);
    let who = g.w().spawn((Foe { number, ..Foe::new(kind) }, Body::at(at))).id();
    g.w().write_message(Hit::Foe { who, amount: 1e5, at, lead: true });
    let mut said = 0;
    for _ in 0..6 {
        g.0.update();
        said += g.w().resource_mut::<Messages<Fx>>().drain().map(|f| if let Fx::Coins { gold, .. } = f { return gold } else { return 0 }).sum::<u32>();
    }
    return (g.gold(), said)
}
#[test]
fn breaking_pays_unless_a_factory_made_it() {
    use FoeKind::*;
    for kind in [Tank, Golem, Boat, Mine, Wraith, Scarab, Manta, Crystal { site: 1 }, Prism { site: 1 }] {
        let pay = t::foe_gold(kind);
        assert!(pay > 0, "{kind:?}");
        assert_eq!(broken(kind, 0), (pay, pay), "{kind:?}");
        assert_eq!(broken(kind, 12), (0, 0), "{kind:?} from a factory");
    }
    assert_eq!(broken(Seeker, 0), (0, 0));
}

#[test]
fn what_a_factory_makes_wears_a_number_and_nothing_else_does() {
    let mut g = Game::whole();
    let count = |game: &mut Game| {
        let w = game.w();
        return w.query::<&Foe>().iter(w).map(|f| return f.number).collect::<Vec<u32>>()
    };
    let first = count(&mut g);
    assert!(first.len() > 40 && first.iter().all(|&n| return n == 0));
    // Nobody takes off: the factories work on, and only what they make is new.
    g.run(100.0);
    let mut made: Vec<u32> = count(&mut g).into_iter().filter(|&n| return n > 0).collect();
    let all = g.w().resource::<Works>().count;
    made.sort();
    let len = made.len();
    made.dedup();
    assert!(len > 8 && made.len() == len, "every one has a number of its own");
    assert!(*made.last().unwrap() <= all);
    let zero = count(&mut g).into_iter().filter(|&n| return n == 0).count();
    assert!(zero <= first.len(), "a machine without a number appeared");
}
