//! Start-up:
//! reads the options,
//! opens the window and puts the parts together.
//!
//! What:
//!     The desktop program of the game:
//!     it reads the command line into options,
//!     builds the window and the app with the library's plugins,
//!     adds the systems each option asks for,
//!     and runs the app.
//! Why:
//!     A player starts the game with this program,
//!     and the headless tools and the tests import the library instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main.ts: read the command line, build the app with the options' systems and run it.
//! ```
//!
//! The parts beside this file,
//! each built on the ones before it:
//! `holding_a_plane_still.rs` holds `Pose` and the systems that hold one plane still for pictures;
//! `lining_up_planes_for_pictures.rs` holds `line_worn` and `line_up`,
//! which line planes and enemies up around that plane;
//! `saving_film_frames.rs` holds `Film` and `shoot_film`,
//! which save the frames of `--film`.

/// What:
///     `mod holding_a_plane_still;` declares the part `holding_a_plane_still.rs` beside this file under `src/`.
/// Why:
///     The `Pose` resource of a plane held still,
///     and the systems `hold_from`,
///     `hold` and `trigger` that hold it there and point its guns.
mod holding_a_plane_still;
/// What:
///     `mod lining_up_planes_for_pictures;` declares the part `lining_up_planes_for_pictures.rs` beside this file under `src/`.
/// Why:
///     The systems `line_worn` and `line_up`,
///     which line planes and enemies up around the held plane.
mod lining_up_planes_for_pictures;
/// What:
///     `mod saving_film_frames;` declares the part `saving_film_frames.rs` beside this file under `src/`.
/// Why:
///     The `Film` resource and the `shoot_film` system that save the frames of `--film`.
mod saving_film_frames;

/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the types `Window`,
///     `AppExit`,
///     `State` and `MessageReader`,
///     the resources and queries `Res`,
///     `ResMut`,
///     `Local` and `Query`,
///     the schedule labels `Update`,
///     `Startup`,
///     `First`,
///     `FixedUpdate`,
///     `FixedPostUpdate`,
///     `Last`,
///     `OnEnter` and `OnExit`,
///     the `default()` helper,
///     and the methods that add systems and fix their order,
///     such as `add_systems`,
///     `run_if` and `in_state`.
/// Why:
///     `main` builds the window and the app,
///     and adds the systems each option asks for in one of those schedules,
///     ordered against the rules' steps and each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppExit, First, FixedPostUpdate, FixedUpdate, Last, Local, MessageReader, OnEnter, OnExit, Query, Res, ResMut, Startup, State, Update, Window, default } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `TimeUpdateStrategy` is Bevy's setting for how the clock of the app moves forward:
///     `ManualDuration` makes every frame advance the game clock by exactly the length given.
/// Why:
///     `--film` sets one frame to one thirtieth of a second however long it takes to draw,
///     so the same film comes out on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimeUpdateStrategy } from '@bevy/time';
/// ```
use bevy::time::TimeUpdateStrategy;
/// What:
///     Four names of Bevy's window module:
///     `WindowResolution` is the size of the game's picture in pixels,
///     `PresentMode` says whether drawing waits for the screen,
///     `WindowMode` chooses between a window and full screen,
///     and `MonitorSelection` picks the screen that full screen uses.
/// Why:
///     `main` builds the window from `--size`,
///     `--no-vsync` and `--fullscreen`,
///     and passes it to the library that opens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MonitorSelection, PresentMode, WindowMode, WindowResolution } from '@bevy/window';
/// ```
use bevy::window::{MonitorSelection, PresentMode, WindowMode, WindowResolution};
/// What:
///     These names come from the game's library,
///     `gold_inside_out`:
///     `Mode` is what the player is doing,
///     `Wallet` is the gold in the purse,
///     `Upgrades` is what gold bought,
///     `Goals` is what the run wrecked and needs,
///     `planes` is the module of your planes with `KINDS` and `Plane`,
///     and `tape` is the module of recordings with `Tape`,
///     `Recorder`,
///     `Player`,
///     `skip` and `digest`.
/// Why:
///     `main` starts the game with a plane from `--with`,
///     gear from `--gear`,
///     gold from `--gold`,
///     goes to the flight mode for `--demo` and `--shop`,
///     records and replays a tape,
///     and `say_end` prints the goals,
///     the wallet and the tape's digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Goals, Mode, Upgrades, Wallet } from 'gold_inside_out/game';
/// import * as planes from 'gold_inside_out/game/planes';
/// import * as tape from 'gold_inside_out/game/tape';
/// ```
use gold_inside_out::game::{Goals, Mode, Upgrades, Wallet, planes, tape};
/// What:
///     Two names come from the library's render module:
///     `Want` is the three-way choice for a picture effect (on,
///     off,
///     or decided from the graphics card),
///     and `SmallPictures` is the marker resource that asks for half-size plane pictures.
/// Why:
///     `main` turns `--no-reflections` and `--no-glow` into `Want::Off`,
///     `--all` into `Want::On`,
///     and `--phone` and `--small-pictures` into `SmallPictures`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SmallPictures, Want } from 'gold_inside_out/render';
/// ```
use gold_inside_out::render::{SmallPictures, Want};
/// What:
///     `Duration` is the standard library's length of time in seconds and nanoseconds.
/// Why:
///     `--film` gives `TimeUpdateStrategy::ManualDuration` one frame as a `Duration` of one thirtieth of a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: measured in milliseconds, e.g. 1000 / 30.
/// ```
use std::time::Duration;
/// What:
///     Four names come from the part `src/holding_a_plane_still.rs`:
///     `Pose` is the resource of the plane held still,
///     `hold_from` counts the frames and sets the scale around the held frame,
///     `hold` puts the plane at the pose and `trigger` holds the trigger down.
/// Why:
///     `--pose` and `--fire` build a `Pose` from their values and register the three systems in the schedules they need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pose, hold, holdFrom, trigger } from './holding_a_plane_still';
/// ```
use holding_a_plane_still::{Pose, hold, hold_from, trigger};
/// What:
///     Two names come from the part `src/lining_up_planes_for_pictures.rs`:
///     `line_worn` lines up planes whole,
///     at half hull and nearly gone,
///     and `line_up` lines up every kind of enemy.
/// Why:
///     `--worn` registers `line_worn` and `--parade` and `--rivals` register `line_up`,
///     each after `hold` so the held plane is in place first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lineUp, lineWorn } from './lining_up_planes_for_pictures';
/// ```
use lining_up_planes_for_pictures::{line_up, line_worn};
/// What:
///     Two names come from the part `src/saving_film_frames.rs`:
///     `Film` is the resource of a film to save,
///     and `shoot_film` saves its frames and ends the program after the last.
/// Why:
///     `--film` builds a `Film` from its four values and registers `shoot_film` on the last schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Film, shootFilm } from './saving_film_frames';
/// ```
use saving_film_frames::{Film, shoot_film};

/// What:
///     `const HELP: &str` is the whole help text of the program:
///     its name and what it is,
///     then one line for each option with an example value and what it does.
/// Why:
///     `--help` prints it,
///     and an option the program does not know prints it under the message that names the option,
///     so a person can see every option in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELP = `
/// Gold Inside Out: a faux 3D plane shooter
///   --fullscreen          start in full screen
///   ...`;
/// ```
const HELP: &str = "\
Gold Inside Out: a faux 3D plane shooter

  --fullscreen          start in full screen
  --size 1600x900       size of the window
  --scale 0.75          draw the land at a share of the window size, 0.2 to 2; planes and shots stay sharp
  --no-reflections      leave out reflections in water
  --no-glow             leave out the glow around lights
  --no-steady           do not blend the ground with the frames before
  --small-pictures      half-size plane pictures, for cards with little memory
  --no-closeups         do not draw larger pictures of what is close on a large screen
  --gpu radeon          draw with the graphics card that has this in its name
  --no-vsync            do not wait for the screen
  --no-realtime         do not ask the desktop for real time
  --touch               the controls of the Android app: the mouse is a finger
  --phone               the same, drawn the way a phone gets it
  --computer            the computer flies your plane too; the key C changes that at any time
  --record my.tape      write down the keys you press; the same keys give the same game
  --replay my.tape      watch that game again
  --from 90             with --replay: start this many seconds into it
  --help                show this text
";

/// What:
///     `fn main` is the program's entry point:
///     it reads the command line into one variable per option,
///     builds the window from `--size`,
///     `--no-vsync` and `--fullscreen`,
///     refuses to start on Linux without a Wayland desktop,
///     builds the app with the library's start-up and the picture choices,
///     and adds the systems and resources each option asks for:
///     `--film` and `--pose`,
///     `--worn` and `--parade`,
///     `--shop` and `--demo`,
///     `--left`,
///     `--with`,
///     `--gear`,
///     `--hurt`,
///     `--used` and `--gold`,
///     `--record` and `--replay`,
///     then runs the app until it ends.
/// Why:
///     Every way of starting the game,
///     for playing,
///     for testing a rule or taking a picture,
///     is one command line,
///     and this function turns that line into the app it asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const args = process.argv.slice(2);
///   // parse each option into a variable
///   // build the window and the app, add the systems the options ask for
///   app.run();
/// }
/// ```
fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let (mut quality, mut full, mut auto) = gold_inside_out::settings::load();
    let mut window = Window { title: "Gold Inside Out".into(), name: Some("gold-inside-out".into()), resolution: WindowResolution::new(1280, 720), present_mode: PresentMode::Fifo, ..default() };
    let (mut shop, mut hurt, mut parade, mut rivals, mut fire, mut hours, mut used, mut worn) = (false, None, false, false, None, 0.0, 0, false);
    let (mut gpu, mut memory, mut realtime, mut compare) = (None::<String>, false, true, false);
    let (mut touch, mut plain) = (false, false);
    let mut closeups = None;
    let mut left = None::<f32>;
    let (mut small, mut demo, mut film, mut pose, mut with, mut gold) = (false, false, None, None, None, None);
    let (mut record, mut replay, mut from) = (None, None, 0.0f32);
    let mut gear: Option<[usize; 3]> = None;
    while let Some(a) = args.next() {
        let bad = |v: Option<String>| -> ! {
            eprintln!("I do not understand {a} {}\n\n{HELP}", v.unwrap_or_default());
            std::process::exit(2)
        };
        match a.as_str() {
            "--fullscreen" => full.0 = true,
            "--size" => {
                let v = args.next();
                match v.as_deref().and_then(|size| return size.split_once('x')).and_then(|(w, h)| return Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))) {
                    Some((w, h)) if w >= 320 && h >= 200 => window.resolution = WindowResolution::new(w, h),
                    _ => bad(v),
                }
            }
            "--scale" => {
                let v = args.next();
                match v.as_deref().and_then(|scale| return scale.parse::<f32>().ok()) {
                    Some(s) if (0.2..=2.0).contains(&s) => (quality.scale, quality.auto) = (s, false),
                    _ => bad(v),
                }
            }
            "--no-reflections" => quality.reflections = Want::Off,
            "--no-glow" => quality.glow = Want::Off,
            // For testing: everything on, whatever the card says.
            "--all" => (quality.reflections, quality.glow) = (Want::On, Want::On),
            "--no-steady" => quality.steady = false,
            "--small-pictures" => (small, closeups) = (true, Some(false)),
            "--no-closeups" => closeups = Some(false),
            // For testing and for making pictures: wait for every large picture that is seen.
            "--closeups" => closeups = Some(true),
            "--gpu" => {
                let v = args.next();
                match v {
                    Some(n) if !n.is_empty() => gpu = Some(n),
                    other => bad(other),
                }
            }
            // For testing: how much graphics memory the game has taken after a few seconds.
            "--memory" => memory = true,
            // For testing on a busy computer: four ways of drawing in turn, compared at the end.
            "--compare" => compare = true,
            "--no-realtime" => realtime = false,
            "--no-vsync" => window.present_mode = PresentMode::AutoNoVsync,
            "--computer" => auto.0 = true,
            "--touch" => touch = true,
            // What an Android phone gets: small pictures, and only what every graphics chip can do.
            "--phone" => (touch, plain, small) = (true, true, true),
            // For testing: --demo starts such a flight at once.
            "--demo" => {
                auto.0 = true;
                demo = true;
            }
            // For making pictures: --film folder first-frame last-frame every-nth
            "--film" => {
                let dir = args.next().unwrap_or_default();
                let mut n = || return args.next().and_then(|v| return v.parse().ok()).unwrap_or(0);
                film = Some(Film { dir, from: n(), to: n(), every: n().max(1), at: 0 });
            }
            // For making pictures: --pose x y z frame holds a plane still in the air there from
            // that frame on. With --demo the autopilot plays until then, drawn small to be quick.
            "--pose" => {
                let mut n = || return args.next().and_then(|v| return v.parse().ok()).unwrap_or(0.0);
                pose = Some(Pose { at: Vec3::new(n(), n(), n()), from: n() as u32, now: 0, fire: None, rivals: false });
            }
            // For testing: --shop opens the shop on the first pad at once.
            "--shop" => shop = true,
            // For making pictures: --hours 11 sets the clock of the valley that far ahead.
            "--hours" => hours = args.next().and_then(|v| return v.parse::<f64>().ok()).unwrap_or(0.0),
            // For testing: --fire -12 with --pose holds the trigger down, and points that many degrees up.
            "--fire" => fire = args.next().and_then(|v| return v.parse::<f32>().ok()),
            // For testing: --parade with --pose lines up every enemy, in both paints.
            "--parade" => parade = true,
            // The same with only the enemy's copies of your planes, closer.
            "--rivals" => (parade, rivals) = (true, true),
            // For making pictures: --worn with --pose shows planes of both sides whole, at half and nearly gone.
            "--worn" => worn = true,
            // For making pictures: --left 0.5 keeps every enemy and building at that share of its hull, and
            // raises every tower.
            "--left" => left = args.next().and_then(|v| return v.parse::<f32>().ok()),
            // For testing: --with tempest starts with that plane.
            "--with" => with = match args.next().as_deref() {
                Some(v) if planes::KINDS.iter().any(|k| return k.name().to_lowercase() == v) => planes::KINDS.into_iter().find(|k| return k.name().to_lowercase() == v),
                v => bad(v.map(String::from)),
            },
            // For testing: --gear 3 1 2 starts with the weapon that far, for every plane.
            "--gear" => gear = Some([(); 3].map(|_| return args.next().and_then(|v| return v.parse::<usize>().ok()).unwrap_or(0).min(3))),
            // For testing: --hurt 0.5 starts with that share of the hull.
            "--hurt" => hurt = args.next().and_then(|v| return v.parse::<f32>().ok()),
            // For testing: --used 3 starts with that many pads used up, --gold 900 with that much.
            "--used" => used = args.next().and_then(|v| return v.parse::<usize>().ok()).unwrap_or(0),
            "--gold" => gold = args.next().and_then(|v| return v.parse::<u32>().ok()),
            "--record" => record = args.next(),
            "--replay" => {
                let v = args.next();
                match v.as_deref().and_then(|f| return std::fs::read_to_string(f).ok()).and_then(|s| return tape::Tape::read(&s)) {
                    Some(t) => replay = Some(t),
                    None => bad(v),
                }
            }
            "--from" => from = args.next().and_then(|v| return v.parse().ok()).unwrap_or(0.0),
            "--help" | "-h" => {
                print!("{HELP}");
                return;
            }
            _ => bad(None),
        }
    }
    // What: on Linux neither a Wayland display socket nor a Wayland display name means there is no desktop to open a window on.
    // Why: the game speaks Wayland alone, so it must say so plainly and fail instead of letting winit look for X11.
    #[cfg(target_os = "linux")]
    if !["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
        .iter()
        .any(|name| return std::env::var_os(name).is_some_and(|value| return !value.is_empty()))
    {
        eprintln!(
            "Gold Inside Out needs a Wayland desktop to open its window. Start it from a Wayland session."
        );
        std::process::exit(1);
    }
    if full.0 {
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    }
    if film.is_some() {
        quality.auto = false;
    }
    if replay.is_some() {
        auto.0 = false;
    }
    let mut app = gold_inside_out::start::app(window, quality, full, auto, plain, gold_inside_out::cards::Wanted(gpu), default());
    app.world_mut().resource_mut::<gold_inside_out::render::FrameLook>().shift = hours;
    app.insert_resource(gold_inside_out::realtime::Realtime(realtime && film.is_none()));
    if compare {
        app.insert_resource(gold_inside_out::settings::Compare);
    }
    if memory {
        app.add_systems(Update, |device: Res<bevy::render::renderer::RenderDevice>, mut n: Local<u32>| {
            *n += 1;
            if *n % 12 == 0
                && let Some(r) = device.wgpu_device().generate_allocator_report()
            {
                println!("graphics memory: {} MB in use, {} MB taken", r.total_allocated_bytes >> 20, r.total_reserved_bytes >> 20);
            }
        });
    }
    if small {
        app.insert_resource(SmallPictures);
    }
    if !closeups.unwrap_or(film.is_none() && !plain) {
        app.insert_resource(gold_inside_out::render::closeups::NoCloseups);
    } else if closeups.is_some() {
        app.insert_resource(gold_inside_out::render::closeups::AtOnce);
    }
    if touch {
        app.insert_resource(gold_inside_out::touch::MouseIsFinger);
    }
    if demo {
        app.add_systems(Update, go.run_if(in_state(Mode::Title)));
    }
    if shop {
        app.add_systems(Update, (|mut next: ResMut<NextState<Mode>>, mut n: Local<u32>| {
            *n += 1;
            if *n > 3 {
                next.set(Mode::Shop);
            }
        }).run_if(in_state(Mode::Title)));
    }
    if let Some(p) = pose {
        app.insert_resource(Pose { fire, rivals, ..p }).add_systems(Update, go.run_if(in_state(Mode::Title))).add_systems(FixedPostUpdate, hold).add_systems(First, hold_from).add_systems(FixedUpdate, trigger.after(gold_inside_out::game::Step::Move).before(gold_inside_out::game::Step::Shoot));
    }
    if worn {
        app.add_systems(FixedPostUpdate, line_worn.after(hold));
    }
    if parade {
        app.add_systems(FixedPostUpdate, line_up.after(hold));
    }
    if let Some(n) = left {
        app.add_systems(FixedPostUpdate, (move |mut foes: Query<&mut gold_inside_out::game::foes::Foe>, mut sites: ResMut<gold_inside_out::game::sites::Sites>, mut land: ResMut<gold_inside_out::world::terrain::Terrain>| {
            for mut f in &mut foes {
                f.hull = f.stats().hull * n;
            }
            for (i, s) in sites.list.iter_mut().enumerate() {
                s.hull = gold_inside_out::tuning::site_stats(land.sites[i].kind).hull * n;
                if s.built < 1.0 {
                    s.built = 1.0;
                    land.start_rise(i);
                    land.set_rise(i, 1.0);
                }
            }
        }).after(line_up));
    }
    if let Some(kind) = with {
        app.add_systems(OnExit(Mode::Title), move |world: &mut World| planes::start_in(world, kind));
    }
    if let Some(g) = gear {
        app.add_systems(OnExit(Mode::Title), move |mut up: ResMut<Upgrades>| up.arms = [g; planes::MOST_KINDS]);
    }
    if let Some(n) = hurt {
        app.add_systems(OnExit(Mode::Title), move |mut planes: Query<&mut planes::Plane>| {
            for mut p in &mut planes {
                p.hull *= n;
            }
        });
    }
    if used > 0 {
        app.add_systems(OnExit(Mode::Title), move |mut sites: ResMut<gold_inside_out::game::sites::Sites>, land: Res<gold_inside_out::world::terrain::Terrain>| {
            for i in (0..land.sites.len()).filter(|&i| return land.sites[i].kind == gold_inside_out::world::buildings::Kind::Pad).take(used) {
                (sites.list[i].mine, sites.list[i].used) = (true, true);
            }
        });
    }
    if let Some(n) = gold {
        app.add_systems(OnExit(Mode::Title), move |mut w: ResMut<Wallet>| w.gold = n);
    }
    if record.is_some() || replay.is_some() {
        // The same line from two computers means the same game to the last digit.
        app.add_systems(OnEnter(Mode::Won), say_end).add_systems(OnEnter(Mode::Lost), say_end);
    }
    if let Some(file) = record {
        app.init_resource::<tape::Recorder>().add_systems(Last, (move |rec: Res<tape::Recorder>, mode: Res<State<Mode>>, exit: MessageReader<AppExit>, mut done: Local<usize>| {
            // Written when the game ends or you leave.
            let end = matches!(mode.get(), Mode::Won | Mode::Lost | Mode::Paused) || !exit.is_empty();
            if end && rec.0.steps.len() != *done {
                *done = rec.0.steps.len();
                if let Err(e) = std::fs::write(&file, rec.0.write()) {
                    eprintln!("I could not write {file}: {e}");
                }
            }
        }).in_set(bevy::app::OnAppExitSystems));
    }
    if let Some(t) = replay {
        app.insert_resource(tape::Player::new(t)).add_systems(Startup, (move |world: &mut World| tape::skip(world, (from * 60.0) as u32 + 1)).after(gold_inside_out::game::new_run));
    }
    if let Some(f) = film {
        // Every frame is one thirtieth of a second, however long it takes to draw.
        app.insert_resource(gold_inside_out::settings::SlowMotion).insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 30.0))).insert_resource(f).add_systems(Last, shoot_film);
    }
    app.run();
}

/// What:
///     `say_end` prints one line when the game is won or lost:
///     which of the two it was,
///     the seconds flown,
///     the steps taken,
///     the planes lost,
///     the gold left,
///     and the tape's digest of the state in sixteen hexadecimal digits.
/// Why:
///     `--record` and `--replay` run the same game twice,
///     and two computers that print the same line,
///     digest included,
///     prove the game ended the same to the last digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayEnd(world: World): void {
///   const [g, state] = [world.resource(Goals), tape.digest(world)];
///   const how = world.resource(State<Mode>).get() === Mode.Won ? 'Won' : 'Lost';
///   console.log(`${how} after ${g.seconds} s, ... state ${state}`);
/// }
/// ```
fn say_end(world: &mut World) {
    let (g, state) = (*world.resource::<Goals>(), tape::digest(world));
    let how = if *world.resource::<State<Mode>>().get() == Mode::Won { "Won" } else { "Lost" };
    println!("{how} after {:.0} s, {} steps, {} planes lost, {} gold left, state {state:016x}", g.seconds, world.resource::<gold_inside_out::game::Clock>().0, g.planes_lost, world.resource::<Wallet>().gold);
}

/// What:
///     `go` waits three frames and then asks the state machine to go from the title screen to `Mode::Fly`.
/// Why:
///     `--demo` and `--pose` start a flight without a player pressing a key,
///     and the title screen's startup systems must have run on the first frames before it leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function go(next: NextState<Mode>, n: Local<number>): void {
///   n.value += 1;
///   if (n.value > 3) next.set(Mode.Fly);
/// }
/// ```
fn go(mut next: ResMut<NextState<Mode>>, mut n: Local<u32>) {
    *n += 1;
    if *n > 3 {
        next.set(Mode::Fly);
    }
}
