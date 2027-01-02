//! Everything that has a hull shows how much of it is left,
//! and showing it changes nothing in the game.
use bevy::prelude::*;
use gold_inside_out::game::bot::Bot;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::planes::{KINDS, Kind, Plane};
use gold_inside_out::game::sites::Sites;
use gold_inside_out::game::wrecks::{What, Wreck};
use gold_inside_out::game::*;
use gold_inside_out::render::marks::{Stuff, stuff};
use gold_inside_out::render::sprites::ALL;
use gold_inside_out::render::{BuildingLook, FrameLook, Pic, Sprites, View};
use gold_inside_out::show::{ShowPlugin, plane_pic};
use gold_inside_out::world::buildings::Kind as Built;
use gold_inside_out::world::terrain::Terrain;
mod common;
use common::Game;

/// Every kind of enemy.
/// A new one does not compile here until it is in the list.
fn enemies() -> Vec<FoeKind> {
    let mut list = vec![FoeKind::Crystal { site: 4 }, FoeKind::Tank, FoeKind::Boat, FoeKind::Wraith, FoeKind::Scarab, FoeKind::Mine, FoeKind::Prism { site: 1 }, FoeKind::Golem, FoeKind::Manta, FoeKind::Seeker];
    list.extend(KINDS.into_iter().filter(|k| return k.copied()).map(FoeKind::Rival));
    for k in &list {
        match k {
            FoeKind::Crystal { .. } | FoeKind::Tank | FoeKind::Boat | FoeKind::Wraith | FoeKind::Scarab | FoeKind::Mine | FoeKind::Prism { .. } | FoeKind::Golem | FoeKind::Manta | FoeKind::Seeker | FoeKind::Rival(_) => {}
        }
    }
    return list
}

/// The picture is worked out too,
/// but nobody draws it.
fn show(app: &mut App) {
    app.init_resource::<Sprites>().init_resource::<View>().init_resource::<FrameLook>().init_resource::<gold_inside_out::input::Pointer>().add_plugins(ShowPlugin);
}
fn shown(mut g: Game) -> Game {
    show(&mut g.0);
    return g
}
/// What is in the picture of the next frame:
/// every picture of something with a hull,
/// and its marks from 0 to 31.
fn pictures(g: &mut Game) -> Vec<(Pic, u32)> {
    g.w().resource_mut::<Sprites>().list.clear();
    g.0.update();
    let list = &g.w().resource::<Sprites>().list;
    return list.iter().filter(|q| return q.par.x == 0.0).map(|q| return q.par.y as u32).map(|c| return (ALL[c as usize & 63], c >> 17 & 31)).filter(|p| return stuff(p.0) != Stuff::None).collect()
}

#[test]
fn every_enemy_shows_its_harm_from_the_first_hit_on() {
    for kind in enemies() {
        let mut last = 0;
        for (left, least) in [(1.0, 0), (0.985, 1), (0.75, 7), (0.5, 15), (0.25, 23), (0.04, 29)] {
            let mut g = shown(Game::new());
            g.put(0.0, 230.0, 40.0, 0.0);
            let e = g.foe(kind, vec3(10.0, 290.0, 30.0));
            let hull = kind.stats().hull * left;
            g.w().get_mut::<Foe>(e).unwrap().hull = hull;
            let ours = plane_pic(Kind::Kestrel);
            // A manta may drop a seeker, a whole one.
            let list: Vec<_> = pictures(&mut g).into_iter().filter(|p| return p.0 != ours && (p.0 != Pic::Seeker || kind == FoeKind::Seeker)).collect();
            assert!(!list.is_empty(), "{} is not in the picture", kind.name());
            for (pic, marks) in &list {
                // All parts of it, the gun of a tank as well.
                assert_eq!(*marks, list[0].1, "{}: {pic:?}", kind.name());
                assert!(*marks >= least && (*marks == 0) == (left == 1.0), "{} with {left} of its hull has marks {marks}", kind.name());
            }
            assert!(left == 1.0 || list[0].1 > last, "{} looks the same with {left} as before", kind.name());
            last = list[0].1;
        }
    }
}

#[test]
fn every_plane_of_yours_and_every_wreck_shows_its_harm() {
    for kind in KINDS {
        let mut g = shown(Game::new());
        let e = g.put(0.0, 230.0, 40.0, 0.0);
        g.with(e, |p| *p = Plane { status: p.status, lead: true, ..Plane::full(kind, &Upgrades::default()) });
        assert_eq!(pictures(&mut g), [(plane_pic(kind), 0)]);
        g.with(e, |p| p.hull *= 0.95);
        assert_eq!(pictures(&mut g), [(plane_pic(kind), 2)]);
        g.w().spawn((Wreck::new(What::Plane(kind), Vec3::Y * 20.0, Quat::IDENTITY, 8.0), Body::at(vec3(0.0, 300.0, 40.0))));
        assert!(pictures(&mut g).contains(&(plane_pic(kind), 31)), "{kind:?}");
    }
}

#[test]
fn every_building_with_a_hull_shows_its_harm_from_the_first_hit_on() {
    let mut g = shown(Game::new());
    let kinds: Vec<Built> = g.w().resource::<Terrain>().sites.iter().map(|s| return s.kind).collect();
    // The first tower of a yard is up, the others are not there yet.
    let up = kinds.iter().position(|k| return *k == Built::Turret).unwrap();
    g.w().resource_mut::<Sites>().list[up].built = 1.0;
    let mut last = vec![0.0; kinds.len()];
    for left in [1.0, 0.985, 0.75, 0.5, 0.25, 0.04] {
        for (s, k) in g.w().resource_mut::<Sites>().list.iter_mut().zip(&kinds) {
            s.hull = gold_inside_out::tuning::site_stats(*k).hull * left;
        }
        g.0.update();
        let look = g.w().resource::<BuildingLook>();
        for (i, k) in kinds.iter().enumerate() {
            let harm = look.0[i].harm;
            if *k == Built::Pad || *k == Built::Turret && i != up {
                assert_eq!(harm, 0.0, "{k:?}");
                continue;
            }
            assert!((harm - (1.0 - left)).abs() < 1e-4 && (harm > last[i] || left == 1.0), "{k:?} with {left} of its hull shows {harm}");
            last[i] = harm;
        }
    }
}

#[test]
fn the_picture_changes_nothing_in_the_game() {
    let play = |with: bool| {
        let mut g = Game::whole();
        if with {
            show(&mut g.0);
        }
        g.w().insert_resource(Bot::new());
        g.run(45.0);
        let harmed = g.w().resource::<Sites>().list.iter().filter(|s| return s.fall.is_some()).count();
        assert!(harmed > 0, "nothing was hit");
        return tape::digest(g.w())
    };
    assert_eq!(play(false), play(true));
}
