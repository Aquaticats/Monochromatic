//! Start-up:
//! reads the options,
//! opens the window and puts the parts together.
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use bevy::window::{MonitorSelection, PresentMode, WindowMode, WindowResolution};
use gold_inside_out::game::{Body, Goals, Mode, Scroll, Upgrades, Wallet, bot, flight, planes, tape, weapons};
use gold_inside_out::render::{Quality, SmallPictures, Want};
use std::time::Duration;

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

#[derive(Resource, Clone)]
struct Film {
    dir: String,
    /// First and last frame to keep.
    from: u32,
    to: u32,
    every: u32,
    at: u32,
}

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
                match v.as_deref().and_then(|v| v.split_once('x')).and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))) {
                    Some((w, h)) if w >= 320 && h >= 200 => window.resolution = WindowResolution::new(w, h),
                    _ => bad(v),
                }
            }
            "--scale" => {
                let v = args.next();
                match v.as_deref().and_then(|v| v.parse::<f32>().ok()) {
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
                    v => bad(v),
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
                let mut n = || args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                film = Some(Film { dir, from: n(), to: n(), every: n().max(1), at: 0 });
            }
            // For making pictures: --pose x y z frame holds a plane still in the air there from
            // that frame on. With --demo the autopilot plays until then, drawn small to be quick.
            "--pose" => {
                let mut n = || args.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                pose = Some(Pose { at: Vec3::new(n(), n(), n()), from: n() as u32, now: 0, fire: None, rivals: false });
            }
            // For testing: --shop opens the shop on the first pad at once.
            "--shop" => shop = true,
            // For making pictures: --hours 11 sets the clock of the valley that far ahead.
            "--hours" => hours = args.next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0),
            // For testing: --fire -12 with --pose holds the trigger down, and points that many degrees up.
            "--fire" => fire = args.next().and_then(|v| v.parse::<f32>().ok()),
            // For testing: --parade with --pose lines up every enemy, in both paints.
            "--parade" => parade = true,
            // The same with only the enemy's copies of your planes, closer.
            "--rivals" => (parade, rivals) = (true, true),
            // For making pictures: --worn with --pose shows planes of both sides whole, at half and nearly gone.
            "--worn" => worn = true,
            // For making pictures: --left 0.5 keeps every enemy and building at that share of its hull, and
            // raises every tower.
            "--left" => left = args.next().and_then(|v| v.parse::<f32>().ok()),
            // For testing: --with tempest starts with that plane.
            "--with" => with = match args.next().as_deref() {
                Some(v) if planes::KINDS.iter().any(|k| k.name().to_lowercase() == v) => planes::KINDS.into_iter().find(|k| k.name().to_lowercase() == v),
                v => bad(v.map(String::from)),
            },
            // For testing: --gear 3 1 2 starts with the weapon that far, for every plane.
            "--gear" => gear = Some([(); 3].map(|_| args.next().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(3))),
            // For testing: --hurt 0.5 starts with that share of the hull.
            "--hurt" => hurt = args.next().and_then(|v| v.parse::<f32>().ok()),
            // For testing: --used 3 starts with that many pads used up, --gold 900 with that much.
            "--used" => used = args.next().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0),
            "--gold" => gold = args.next().and_then(|v| v.parse::<u32>().ok()),
            "--record" => record = args.next(),
            "--replay" => {
                let v = args.next();
                match v.as_deref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| tape::Tape::read(&s)) {
                    Some(t) => replay = Some(t),
                    None => bad(v),
                }
            }
            "--from" => from = args.next().and_then(|v| v.parse().ok()).unwrap_or(0.0),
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
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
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
            for i in (0..land.sites.len()).filter(|&i| land.sites[i].kind == gold_inside_out::world::buildings::Kind::Pad).take(used) {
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

fn say_end(world: &mut World) {
    let (g, state) = (*world.resource::<Goals>(), tape::digest(world));
    let how = if *world.resource::<State<Mode>>().get() == Mode::Won { "Won" } else { "Lost" };
    println!("{how} after {:.0} s, {} steps, {} planes lost, {} gold left, state {state:016x}", g.seconds, world.resource::<gold_inside_out::game::Clock>().0, g.planes_lost, world.resource::<Wallet>().gold);
}

#[derive(Resource)]
struct Pose {
    at: Vec3,
    from: u32,
    now: u32,
    fire: Option<f32>,
    rivals: bool,
}
fn hold_from(mut commands: Commands, mut p: ResMut<Pose>, mut q: ResMut<Quality>, mut full: Local<f32>) {
    if p.now == 0 {
        *full = q.scale;
        q.scale = if p.from > 0 { 0.2 } else { q.scale };
    }
    p.now += 1;
    if p.now == p.from {
        q.scale = *full;
        commands.remove_resource::<bot::Bot>();
    }
}
fn hold(mut commands: Commands, shots: Query<Entity, With<weapons::Shot>>, p: Res<Pose>, up: Res<Upgrades>, mut planes: Query<(&mut planes::Plane, &mut Body)>, mut scroll: ResMut<Scroll>) {
    if p.now < p.from {
        return;
    }
    for e in shots.iter().filter(|_| p.fire.is_none()) {
        commands.entity(e).despawn();
    }
    for (mut q, mut b) in &mut planes {
        if q.lead {
            q.status = planes::Status::Flying;
            (q.air, q.ahead, q.hull, q.safe) = (flight::Air::default(), 0.0, planes::full_hull(q.kind, &up), 0.0);
            b.jump(p.at);
        }
    }
    *scroll = Scroll { y: p.at.y, prev: p.at.y, ..default() };
}

fn trigger(p: Res<Pose>, mut pilot: ResMut<gold_inside_out::game::Pilot>) {
    if let Some(up) = p.fire.filter(|_| p.now >= p.from) {
        *pilot = gold_inside_out::game::Pilot { guns: true, aim: Some(Vec2::new(0.0, up)), ..default() };
    }
}

/// Planes of both sides around the one that is held still:
/// whole,
/// at half their hull,
/// and nearly gone.
fn line_worn(mut commands: Commands, p: Res<Pose>, up: Res<Upgrades>, mut foes: Query<(Entity, &mut gold_inside_out::game::foes::Foe, &mut Body)>, mut planes: Query<(Entity, &mut planes::Plane, &mut Body), Without<gold_inside_out::game::foes::Foe>>, mut made: Local<Vec<(Entity, Vec3)>>) {
    use planes::Kind as P;
    use gold_inside_out::game::foes::{Foe, FoeKind as K};
    if p.now < p.from.max(4) {
        return;
    }
    const LEFT: [f32; 3] = [1.0, 0.5, 0.08];
    if made.is_empty() {
        let rows = [(K::Rival(P::Scythe), 40.0), (K::Scarab, 66.0)];
        for (k, y) in rows {
            for (i, left) in LEFT.into_iter().enumerate() {
                let at = p.at + Vec3::new((i as f32 - 1.0) * 26.0, y, -2.0);
                let mut f = Foe { yaw: std::f32::consts::PI, ..Foe::new(k) };
                f.hull *= left;
                let id = 900 + made.len() as u32;
                made.push((commands.spawn((f, Body { id, ..Body::at(at) })).id(), at));
            }
        }
        for (kind, y, gold) in [(P::Kestrel, -3.0, false), (P::Kestrel, 18.0, true)] {
            for (i, left) in LEFT.into_iter().enumerate() {
                let at = p.at + Vec3::new((i as f32 - 1.0) * 26.0, y, 0.0);
                let mut q = planes::Plane { gold, status: planes::Status::Parked(0), ..planes::Plane::full(kind, &up) };
                q.hull *= left;
                let id = 40 + made.len() as u32;
                made.push((commands.spawn((q, Body { id, ..Body::at(at) })).id(), at));
            }
        }
    }
    for (e, mut f, mut b) in &mut foes {
        match made.iter().find(|m| m.0 == e) {
            Some(m) => {
                (f.vel, f.lean, f.yaw, f.charge, f.cool) = (Vec3::ZERO, Vec2::ZERO, std::f32::consts::PI, 0.0, 1.0);
                b.jump(m.1);
            }
            None => commands.entity(e).despawn(),
        }
    }
    // The one you fly is out of the picture.
    for (e, mut q, mut b) in &mut planes {
        match made.iter().find(|m| m.0 == e) {
            Some(m) => {
                (q.air, q.status) = (flight::Air::default(), planes::Status::Flying);
                b.jump(m.1);
            }
            None => b.jump(p.at - Vec3::Y * 60.0),
        }
    }
}

/// Every kind of enemy in front of the plane that is held still:
/// as it stood in the valley,
/// and as a factory builds it.
fn line_up(mut commands: Commands, p: Option<Res<Pose>>, mut foes: Query<(Entity, &mut gold_inside_out::game::foes::Foe, &mut Body)>, mut made: Local<Vec<(Entity, Vec3)>>) {
    use gold_inside_out::game::foes::{Foe, FoeKind as K};
    let Some(p) = p.filter(|p| p.now >= p.from.max(4)) else { return };
    if made.is_empty() {
        let kinds = [K::Tank, K::Golem, K::Boat, K::Mine, K::Crystal { site: 0 }, K::Prism { site: 0 }, K::Wraith, K::Scarab, K::Manta, K::Rival(planes::Kind::Tempest), K::Rival(planes::Kind::Cinder)];
        let copies: Vec<K> = planes::KINDS.into_iter().filter(|k| k.copied()).map(K::Rival).collect();
        for (i, k) in copies.iter().copied().enumerate().filter(|_| p.rivals) {
            for plain in [false, true] {
                let at = p.at + Vec3::new((i as f32 - (copies.len() - 1) as f32 * 0.5) * 21.0, if plain { 48.0 } else { 26.0 }, -4.0);
                let f = Foe { number: if plain { 71 + 137 * i as u32 } else { 0 }, yaw: std::f32::consts::PI, ..Foe::new(k) };
                made.push((commands.spawn((f, Body::at(at))).id(), at));
            }
        }
        for (i, k) in kinds.into_iter().enumerate().filter(|_| !p.rivals) {
            for plain in [false, true] {
                let at = p.at + Vec3::new((i % 5) as f32 * 21.0 - if i < 5 { 42.0 } else { 31.0 }, 34.0 + if i < 5 { 0.0 } else { 44.0 } + if plain { 0.0 } else { 22.0 }, -14.0);
                let mut f = Foe { number: if plain { [7, 23, 104, 56, 38, 41, 9, 62, 185, 71, 208][i] } else { 0 }, ..Foe::new(k) };
                f.yaw = std::f32::consts::PI;
                made.push((commands.spawn((f, Body::at(at))).id(), at));
            }
        }
    }
    for (e, mut f, mut b) in &mut foes {
        match made.iter().find(|m| m.0 == e) {
            Some(m) => {
                (f.vel, f.lean, f.yaw, f.charge, f.cool) = (Vec3::ZERO, Vec2::ZERO, std::f32::consts::PI, 0.0, 1.0);
                f.aim = Vec3::new(0.0, -1.0, 0.1).normalize();
                b.jump(m.1);
            }
            None => commands.entity(e).despawn(),
        }
    }
}

fn go(mut next: ResMut<NextState<Mode>>, mut n: Local<u32>) {
    *n += 1;
    if *n > 3 {
        next.set(Mode::Fly);
    }
}

fn shoot_film(mut commands: Commands, mut f: ResMut<Film>, mut exit: MessageWriter<AppExit>, waiting: Query<(), With<Screenshot>>, view: Res<gold_inside_out::render::View>, shots: Query<(&gold_inside_out::game::weapons::Shot, &gold_inside_out::game::Body)>) {
    f.at += 1;
    if f.at >= f.from && f.at <= f.to && (f.at - f.from) % f.every == 0 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{:05}.png", f.dir, f.at)));
        // Where the enemy's shots are in that picture, to measure how well they show.
        let list: Vec<String> = shots.iter().filter(|(s, _)| s.foe).map(|(s, b)| (s, view.project(b.pos))).map(|(s, (p, z))| format!("{:?} {:.4} {:.4} {z:.1}", s.sort, p.x, p.y).replace(", ", ",").replace(" {", "{").replace("{ ", "{").replace(" }", "}").replace(": ", ":")).collect();
        let _ = std::fs::write(format!("{}/{:05}.txt", f.dir, f.at), list.join("\n"));
    }
    if f.at > f.to + 3 && waiting.is_empty() {
        exit.write(AppExit::Success);
    }
}
