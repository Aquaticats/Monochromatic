//! Every kind of plane is as strong as each other:
//! flown by the computer,
//! all by itself,
//! each gets about as
//! much done before it falls.
//! Whoever changes a number of one plane finds out here.
use gold_inside_out::game::{pilot::STYLES, planes::*};
use gold_inside_out::trial::{Squad, average, many};
use gold_inside_out::world::{level::Level, terrain::Terrain};

/// Each kind plays `games` games,
/// and none may be further than `room` from the mean.
/// With new planes no game is
/// like another,
/// and chance alone moves a kind by up to a third in 24 games,
/// by up to a fifth in 48.
/// `anvil` is the room for that one:
/// since the computer sees every shot coming,
/// planes that clear their own sky
/// live much longer alone,
/// and an Anvil can't hurt what flies.
/// Its numbers are as they were when all pilots flew
/// less well and all eight were level.
/// Whoever makes it better,
/// or its pilot,
/// can take this away.
fn all_get_as_much_done(up: usize, games: usize, room: f32, anvil: f32) {
    let land = Terrain::grow(&Level::stage_one());
    let jobs: Vec<_> = KINDS.iter().flat_map(|k| return (0..games).map(move |g| return (*k, Squad::read(&format!("{}/-", k.name())).unwrap(), STYLES, g as f32 * 7.0))).collect();
    let got = many(&land, &jobs, up);
    let done: Vec<f32> = got.chunks(games).map(|l| return average(&l.iter().map(|g| return g.done()).collect::<Vec<_>>())).collect();
    let mean = average(&done);
    let list = KINDS.iter().zip(&done).map(|(k, d)| format!("{} {:.2}", k.name(), d / mean)).collect::<Vec<_>>().join(", ");
    println!("{mean:.3}: {list}");
    for (k, l) in KINDS.iter().zip(got.chunks(games)) {
        println!("{} won {} of {games} and wrecked {:.1}", k.name(), l.iter().filter(|g| return g.won).count(), average(&l.iter().map(|g| return g.wrecked as f32).collect::<Vec<_>>()));
    }
    assert!(KINDS.iter().zip(&done).all(|(k, d)| return (d / mean - 1.0).abs() < if *k == Kind::Anvil { anvil } else { room }), "{list}");
}

#[test]
#[ignore = "plays 384 games, about twenty minutes: use the test.balance target"]
fn new_planes_are_as_strong_as_each_other() {
    all_get_as_much_done(0, 48, 0.25, 0.45);
}

#[test]
#[ignore = "plays 192 games, some minutes: use the test.balance target"]
fn planes_with_every_upgrade_are_as_strong_as_each_other() {
    all_get_as_much_done(3, 24, 0.25, 0.25);
}

#[test]
fn they_all_cost_the_same() {
    assert!(KINDS.iter().all(|k| return k.craft().price == Kind::Kestrel.craft().price));
}
