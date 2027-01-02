//! One price list for both sides.
//! Whoever changes a number finds out here when a plane becomes cheaper than
//! what it is sent to wreck,
//! or a wreck pays more than scrap.
mod common;
use common::*;
use gold_inside_out::game::bot::{Bot, BotPlugin};
use gold_inside_out::game::foes::FoeKind;
use gold_inside_out::game::planes::*;
use gold_inside_out::game::shop::{GEAR, Offer, price_of};
use gold_inside_out::game::*;
use gold_inside_out::tuning as t;
use gold_inside_out::world::buildings::Kind as Built;
use gold_inside_out::world::level::Level;

const SITES: [Built; 14] = [Built::Pad, Built::Spire, Built::Ziggurat, Built::Dome, Built::Vault, Built::Stones, Built::TankWorks, Built::Hangar, Built::Shipyard, Built::MineWorks, Built::Yard, Built::Turret, Built::Obelisk, Built::Wall];
const FOES: [FoeKind; 11] = [FoeKind::Crystal { site: 0 }, FoeKind::Prism { site: 0 }, FoeKind::Tank, FoeKind::Golem, FoeKind::Boat, FoeKind::Mine, FoeKind::Wraith, FoeKind::Scarab, FoeKind::Manta, FoeKind::Seeker, FoeKind::Rival(Kind::Scythe)];

#[test]
fn a_plane_of_yours_costs_more_than_any_factory_and_any_copy_of_it() {
    for k in KINDS {
        let plane = k.craft().price;
        assert!(SITES.iter().all(|&s| return t::site_cost(s) < plane), "{}", k.name());
        assert!(FOES.iter().all(|&f| return t::foe_cost(f) < plane), "{}", k.name());
        // The copies are weaker, but they are planes: dearer than anything else that moves.
        assert!(FOES.iter().all(|&f| return t::foe_cost(f) <= t::foe_cost(FoeKind::Rival(k))));
    }
}

#[test]
fn a_wreck_pays_the_same_small_share_of_what_it_cost_everywhere() {
    let scrap = |cost: u32, pay: u32| assert_eq!(pay * t::SCRAP, cost, "in whole gold, one part in {}", t::SCRAP);
    const { assert!(t::SCRAP >= 2, "never the whole price, nor most of it") };
    for s in SITES {
        match s {
            // Towers are raised for nothing as long as their yard stands, and a pad pays when it is taken.
            Built::Turret => assert_eq!(t::site_stats(s).gold, 0),
            Built::Pad => scrap(t::site_cost(s), t::pad_gold()),
            _ => scrap(t::site_cost(s), t::site_stats(s).gold),
        }
    }
    for f in FOES {
        scrap(t::foe_cost(f), t::foe_gold(f));
    }
}

#[test]
fn everything_else_in_the_shop_makes_sense_beside_the_price_of_a_plane() {
    let mut up = Upgrades::default();
    up.planes[Kind::Kestrel.number()] = Stock::Yours;
    // Mending a wreck is never dearer than a new plane, nor are paint and a full load.
    assert!(t::MEND_PRICE < t::PLANE_PRICE as f32 && t::GOLD_PAINT * 5 < t::PLANE_PRICE);
    for k in KINDS {
        let empty = Plane { hull: 1.0, ..Plane::new(k) };
        assert!(empty.cost(&Load::most(k, &up)) * 2 < k.craft().price, "{}", k.name());
    }
    // One step of anything costs less than a plane.
    assert!(GEAR.iter().chain(&[Offer::Arm(Kind::Kestrel, 0)]).all(|&o| return price_of(&up, o).unwrap() < t::PLANE_PRICE));
}

#[test]
fn the_first_part_of_the_valley_pays_for_a_second_plane() {
    let l = Level::stage_one();
    let pad = l.sites.iter().filter(|s| return s.kind == Built::Pad).map(|s| return s.pos.y).filter(|&y| return y > l.start + 60.0).fold(f32::MAX, f32::min);
    let ruins: u32 = l.sites.iter().filter(|s| return s.pos.y < pad).map(|s| return t::site_stats(s.kind).gold).sum();
    // With its first load, and most of the buildings are enough.
    assert!(ruins as f32 * 0.85 > t::PLANE_PRICE as f32 + 70.0, "{ruins}");
}

/// The computer on a pad with this much gold:
/// what it does there.
fn spends(first: Kind, gold: u32) -> Game {
    let mut g = Game::new();
    g.0.add_plugins(BotPlugin);
    let pad = g.pads()[1];
    let e = g.lead();
    g.with(e, |p| *p = Plane { lead: true, status: p.status, ..Plane::full(first, &Upgrades::default()) });
    let mut up = *g.w().resource::<Upgrades>();
    up.planes[first.number()] = Stock::Yours;
    g.w().insert_resource(up);
    g.land_on(pad);
    g.w().resource_mut::<Wallet>().gold = gold;
    let mut bot = Bot::new();
    bot.pause = 1;
    g.w().insert_resource(bot);
    for _ in 0..60 {
        g.0.update();
        if g.mode() == Mode::Fly {
            break;
        }
    }
    return g
}

#[test]
fn the_computer_buys_a_second_plane_first_and_saves_up_for_it() {
    let mut rich = spends(Kind::Kestrel, t::PLANE_PRICE + 100);
    assert_eq!(rich.count::<Plane>(), 2, "both take off");
    let mut poor = spends(Kind::Kestrel, t::PLANE_PRICE - 100);
    let up = *poor.w().resource::<Upgrades>();
    assert_eq!((poor.count::<Plane>(), up.hull, up.arms), (1, 0, Upgrades::default().arms));
    assert!(poor.gold() >= t::PLANE_PRICE - 150);
}
