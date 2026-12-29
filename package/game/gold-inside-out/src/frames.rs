//! Watches how evenly the frames come.
//! The automatic settings go by these numbers,
//! the game's clock
//! is evened out with them,
//! and when the game closes they are told in a few plain lines,
//! so that two
//! computers can be compared.
use crate::game::Mode;
use crate::game::planes::{Plane, Status};
use crate::game::sites::Sites;
use crate::render::{Extras, Quality, ScreenCamera, SmallPictures, WorldCamera, between_bars};
use crate::settings::SlowMotion;
use bevy::app::{OnAppExitSystems, RunFixedMainLoopSystems};
use bevy::core_pipeline::{Core2d, Core2dSystems, core_2d::main_opaque_pass_2d, core_2d::main_transparent_pass_2d};
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::renderer::{FlushCommands, PendingCommandBuffers, ViewQuery, RenderAdapterInfo, RenderContext, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue};
use bevy::render::view::window::prepare_windows;
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};
use bevy::time::{TimeSystems, TimeUpdateStrategy};
use bevy::window::{Monitor, OnMonitor, PresentMode, PrimaryWindow};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Parts of the processor's work for a frame that are timed on their own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The steps of the game itself.
    Rules,
    /// Getting the land ready for the graphics card.
    Land,
    /// Its shadows.
    Shadows,
    /// Working out what is to be seen.
    Picture,
}
const PARTS: [&str; 4] = ["the rules", "the land's map", "its shadows", "the picture"];
static SPENT: [AtomicU64; PARTS.len()] = [const { AtomicU64::new(0) }; PARTS.len()];

/// Time from here to the end of its life counts for a part.
pub struct Span(Part, Instant);
pub fn span(p: Part) -> Span {
    Span(p, Instant::now())
}
impl Drop for Span {
    fn drop(&mut self) {
        SPENT[self.0 as usize].fetch_add(self.1.elapsed().as_nanos() as u64, Relaxed);
    }
}

/// Milliseconds that went into a part since this was asked last.
/// For measuring without a window.
pub fn spent(p: Part) -> f32 {
    SPENT[p as usize].swap(0, Relaxed) as f32 / 1e6
}

/// What the graphics card does for a frame,
/// one after the other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Land,
    Blend,
    Things,
    Glow,
    Finish,
    /// The card waits until the desktop lets go of the picture that comes next.
    /// No work,
    /// so it is no part of the sum.
    Held,
}
const STAGES: [&str; 5] = ["land", "blending the land", "planes, shots and smoke", "glow", "last touches and display"];

/// Where the time between two pictures goes on the thread that draws,
/// one after the other.
/// Nothing is left out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Leg {
    /// Writing down what the card is to do.
    Orders,
    /// Giving that to the card's driver.
    Driver,
    /// Giving the finished picture to the screen.
    Show,
    /// Waiting for the game to be done with its half.
    Game,
    /// Taking over what the game has worked out.
    Hand,
    /// Waiting for a picture to draw on.
    /// The desktop gives them back when it has shown them,
    /// and the card
    /// has to be done with them too.
    Free,
}
const LEGS: [&str; 6] = ["orders for the card", "the card's driver", "giving the picture to the screen", "waiting for the game", "taking over from the game", "waiting for a free picture"];

/// One frame.
/// All times in milliseconds.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub n: u32,
    /// Since the frame before.
    pub gap: f32,
    /// The processor's two halves,
    /// which work at the same time:
    /// the game,
    /// and the orders for the graphics card.
    pub game: f32,
    pub orders: f32,
    parts: [f32; PARTS.len()],
    /// The gap,
    /// by what the drawing thread did in it.
    legs: [f32; LEGS.len()],
    /// Between the last frame's half of the game and this one:
    /// the window's own events.
    window: f32,
    /// The longest that a thread which only sleeps got no turn in the gap.
    /// Then the whole computer stood still.
    still: f32,
    /// When the card was given its orders,
    /// and when it says that it began.
    /// The two clocks have nothing in common.
    asked: f64,
    began: f64,
    /// The graphics card,
    /// by stage,
    /// once it has told.
    stages: [f32; STAGES.len() + 1],
    pub known: bool,
    /// The valley is on the screen and moves,
    /// with the window in front.
    pub moves: bool,
    /// The same in flight.
    pub flies: bool,
    /// Which way of drawing was being tried,
    /// when several are compared.
    way: u8,
}
impl Frame {
    pub fn processor(&self) -> f32 {
        self.game.max(self.orders)
    }
    pub fn card(&self) -> f32 {
        self.stages[..STAGES.len()].iter().sum()
    }
    pub fn stage(&self, s: Stage) -> f32 {
        self.stages[s as usize]
    }
}

/// The frames of this session,
/// the last ones only if it was very long.
struct Log {
    list: Vec<Frame>,
    next: usize,
}
/// Twenty minutes at 60 frames a second.
const MOST: usize = 72_000;
/// A frame is finished in three places:
/// the game,
/// the thread that draws,
/// and the card,
/// frames later.
static LOG: Mutex<Log> = Mutex::new(Log { list: Vec::new(), next: 0 });
fn log() -> std::sync::MutexGuard<'static, Log> {
    LOG.lock().unwrap_or_else(|e| e.into_inner())
}
impl Log {
    fn add(&mut self, f: Frame) {
        if self.list.capacity() < MOST {
            // All the room at once: growing it later would hold up a frame.
            self.list.reserve_exact(MOST);
        }
        if self.list.len() < MOST {
            self.list.push(f);
        } else {
            self.list[self.next % MOST] = f;
        }
        self.next += 1;
    }
    /// The newest first.
    fn back(&self) -> impl Iterator<Item = &Frame> {
        let (new, old) = self.list.split_at(if self.list.len() < MOST { self.list.len() } else { self.next % MOST });
        new.iter().rev().chain(old.iter().rev())
    }
    fn card(&mut self, n: u32, began: f64, stages: [f32; STAGES.len() + 1]) {
        // It is one of the last few.
        for k in 1..=8 {
            let Some(i) = self.next.checked_sub(k).map(|i| i % MOST) else { return };
            if self.list[i].n == n {
                (self.list[i].stages, self.list[i].began, self.list[i].known) = (stages, began, true);
                return;
            }
        }
    }
    /// The oldest first.
    fn all(&self) -> Vec<Frame> {
        let mut v: Vec<Frame> = self.back().copied().collect();
        v.reverse();
        v
    }
}

/// For testing:
/// PLANE_FRAMES=90 closes the game after so many seconds,
/// and counts frames without the window in front too.
fn test_seconds() -> Option<f32> {
    static S: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::var("PLANE_FRAMES").ok()?.parse().ok())
}
fn close_after(time: Res<Time<bevy::time::Real>>, mut exit: MessageWriter<AppExit>) {
    if test_seconds().is_some_and(|s| time.elapsed_secs() > s) {
        exit.write(AppExit::Success);
    }
}

/// Microseconds since the program began,
/// for clocks that several threads read.
fn micros() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// Things that happened,
/// with the frame they happened in.
/// They may have to do with a frame that came late.
static NOTES: Mutex<Vec<(u32, &'static str)>> = Mutex::new(Vec::new());
static AT: AtomicU32 = AtomicU32::new(0);
/// See [`Frame::way`].
/// 0 is none.
pub static WAY: AtomicU32 = AtomicU32::new(0);
pub const WAYS: [&str; 5] = ["", "full picture, with real time", "light picture, with real time", "full picture, without real time", "light picture, without real time"];
pub fn note(what: &'static str) {
    let mut n = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    if n.len() < 20_000 {
        n.push((AT.load(Relaxed), what));
    }
}

/// A thread that does nothing but sleep a little over and over.
/// When it wakes up late,
/// the whole computer was held up.
static WOKE: AtomicU64 = AtomicU64::new(0);
static OVERSLEPT: AtomicU64 = AtomicU64::new(0);
const NAP: u64 = 4000;
/// How long programs on this computer have waited for the processor and for the disk,
/// in microseconds since it was
/// switched on,
/// second by second.
/// Linux counts that.
static QUEUES: Mutex<Vec<[u64; 3]>> = Mutex::new(Vec::new());
fn watch_the_computer() {
    let waited = |what: &str| -> Option<u64> { std::fs::read_to_string(format!("/proc/pressure/{what}")).ok()?.lines().next()?.rsplit_once("total=")?.1.parse().ok() };
    let (mut looks, mut k) = (true, 0u32);
    loop {
        let from = micros();
        std::thread::sleep(Duration::from_micros(NAP));
        let to = micros();
        OVERSLEPT.fetch_max((to - from).saturating_sub(NAP), Relaxed);
        WOKE.store(to, Relaxed);
        k += 1;
        if looks && k.is_multiple_of(250) {
            match (waited("cpu"), waited("io")) {
                (Some(cpu), Some(io)) => {
                    let mut q = QUEUES.lock().unwrap_or_else(|e| e.into_inner());
                    if q.len() < 7200 {
                        q.push([to, cpu, io]);
                    }
                }
                _ => looks = false,
            }
        }
    }
}

/// The frame that the game is at,
/// and when it began.
#[derive(Resource, Clone, Copy)]
struct Now(Frame, Instant);
/// When the drawing thread took over the last frame.
static HANDED: AtomicU64 = AtomicU64::new(0);

fn begin(mut now: ResMut<Now>) {
    *now = Now(Frame { n: now.0.n.wrapping_add(1), window: micros().saturating_sub(HANDED.load(Relaxed)) as f32 / 1000.0, ..default() }, Instant::now());
    AT.store(now.0.n, Relaxed);
    for p in &SPENT {
        p.store(0, Relaxed);
    }
}
fn end(mut now: ResMut<Now>, mode: Option<Res<State<Mode>>>, windows: Query<&Window, With<PrimaryWindow>>) {
    now.0.game = now.1.elapsed().as_secs_f32() * 1000.0;
    let front = windows.iter().any(|w| w.focused) || test_seconds().is_some();
    now.0.moves = front && mode.as_ref().is_some_and(|m| matches!(m.get(), Mode::Fly | Mode::Title));
    now.0.way = WAY.load(Relaxed) as u8;
    now.0.flies = front && mode.is_some_and(|m| *m.get() == Mode::Fly);
    for (to, p) in now.0.parts.iter_mut().zip(&SPENT) {
        *to = p.load(Relaxed) as f32 / 1e6;
    }
}

/// Writes down what happens in the game.
fn look_around(mode: Option<Res<State<Mode>>>, planes: Query<&Plane>, sites: Option<Res<Sites>>, mut had: Local<(Option<Mode>, usize, usize)>) {
    let Some(mode) = mode.map(|m| *m.get()) else { return };
    let up = planes.iter().filter(|p| p.status == Status::Flying).count();
    let pads = sites.map_or(0, |s| s.list.iter().filter(|s| s.mine).count());
    let flew = had.0 == Some(Mode::Fly) && mode == Mode::Fly;
    if had.0 != Some(mode) {
        note(match mode {
            Mode::Title => "the title came up",
            Mode::Fly => "flying went on",
            Mode::Shop => "a pad's screen opened",
            Mode::Paused => "it was paused",
            Mode::Won | Mode::Lost => "the game was over",
        });
    } else if flew && pads > had.2 {
        note("a plane landed");
    } else if flew && up > had.1 {
        note("a plane took off");
    } else if flew && up < had.1 {
        note("a plane was lost or landed");
    }
    *had = (Some(mode), up, pads);
}

/// What the drawing thread knows of its frame.
#[derive(Resource)]
struct Drawn {
    f: Frame,
    /// When the game was done with this frame.
    done: Instant,
    /// The end of the last leg,
    /// and the legs since the last picture came free.
    mark: Instant,
    legs: [f32; LEGS.len()],
    /// The same of this frame alone,
    /// for its orders.
    orders: f32,
    /// The first picture has come free.
    runs: bool,
}
impl Drawn {
    /// From the last mark to `now` it was this.
    fn leg(&mut self, l: Leg, now: Instant) {
        let ms = now.saturating_duration_since(self.mark).as_secs_f32() * 1000.0;
        self.legs[l as usize] += ms;
        if matches!(l, Leg::Orders | Leg::Driver) {
            self.orders += ms;
        }
        self.mark = self.mark.max(now);
    }
}
fn take(main: Res<MainWorld>, mut d: ResMut<Drawn>) {
    if let Some(now) = main.get_resource::<Now>() {
        d.f = now.0;
        d.done = now.1 + Duration::from_secs_f32(now.0.game / 1000.0);
    }
}
fn draw_begins(mut d: ResMut<Drawn>) {
    crate::realtime::i_am(crate::realtime::Who::Draw);
    HANDED.store(micros(), Relaxed);
    let done = d.done;
    d.leg(Leg::Game, done);
    d.leg(Leg::Hand, Instant::now());
    d.orders = 0.0;
}
fn wait_begins(mut d: ResMut<Drawn>) {
    d.leg(Leg::Orders, Instant::now());
}
fn wait_ends(mut d: ResMut<Drawn>) {
    d.leg(Leg::Free, Instant::now());
    let legs = std::mem::take(&mut d.legs);
    if d.runs {
        d.f.gap = legs.iter().sum();
        d.f.legs = legs;
        // It may still be asleep.
        let still = OVERSLEPT.swap(0, Relaxed).max(micros().saturating_sub(WOKE.load(Relaxed)).saturating_sub(NAP));
        d.f.still = if WOKE.load(Relaxed) == 0 { 0.0 } else { still as f32 / 1000.0 };
    }
    d.runs = true;
}
/// Everything but the last touches goes to the card at once.
/// They need the window's picture,
/// and the card
/// waits with all that is given to it together until the desktop has let go of that.
fn give_early(_: ViewQuery<(), With<ScreenCamera>>, mut d: ResMut<Drawn>, watch: Option<ResMut<Watch>>, device: Res<RenderDevice>, mut all: ParamSet<(ResMut<PendingCommandBuffers>, FlushCommands)>) {
    if let Some(mut w) = watch {
        let mut e = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        w.stamp(&mut e, Stage::Held);
        all.p0().push_encoder(e, "all but the last touches");
    }
    d.leg(Leg::Orders, Instant::now());
    d.f.asked = micros() as f64 / 1000.0;
    all.p1().flush();
    d.leg(Leg::Driver, Instant::now());
}
fn give(mut d: ResMut<Drawn>) {
    d.leg(Leg::Orders, Instant::now());
}
fn draw_ends(mut d: ResMut<Drawn>, watch: Option<ResMut<Watch>>, cache: Res<PipelineCache>, mut makes: Local<bool>) {
    d.leg(Leg::Driver, Instant::now());
    d.f.orders = d.orders;
    log().add(d.f);
    if let Some(mut w) = watch {
        w.read(d.f.n);
    }
    let now = cache.waiting_pipelines().next().is_some();
    if now && !*makes {
        note("new programs were made for the card");
    }
    *makes = now;
}
fn shown(mut d: ResMut<Drawn>) {
    d.leg(Leg::Show, Instant::now());
}

/// Time stamps between the stages of what the graphics card does.
#[derive(Resource)]
pub struct Watch {
    set: wgpu::QuerySet,
    buffer: wgpu::Buffer,
    /// Results on their way back.
    /// The number is 0 while one is free.
    back: Vec<(wgpu::Buffer, Arc<AtomicU32>)>,
    /// Which of them this frame uses.
    now: Option<usize>,
    /// The stages that this frame's stamps begin.
    stamps: Vec<Stage>,
    /// Milliseconds in a tick.
    tick: f32,
}
const STAMPS: u32 = 16;
impl Watch {
    fn new(device: &RenderDevice, queue: &RenderQueue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            return None;
        }
        let d = device.wgpu_device();
        let buffer = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: Some("frame times"), size: STAMPS as u64 * 8, usage, mapped_at_creation: false });
        Some(Watch {
            set: d.create_query_set(&wgpu::QuerySetDescriptor { label: Some("frame times"), ty: wgpu::QueryType::Timestamp, count: STAMPS }),
            buffer: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            back: (0..6).map(|_| (buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ), Arc::default())).collect(),
            now: None,
            stamps: Vec::new(),
            tick: queue.get_timestamp_period() / 1e6,
        })
    }
    /// From here on the card works on this.
    pub fn stamp(&mut self, e: &mut wgpu::CommandEncoder, s: Stage) {
        if self.now.is_some() && self.stamps.len() + 1 < STAMPS as usize {
            e.write_timestamp(&self.set, self.stamps.len() as u32);
            self.stamps.push(s);
        }
    }
    fn read(&mut self, n: u32) {
        let stamps = std::mem::take(&mut self.stamps);
        let Some(i) = self.now.take().filter(|_| !stamps.is_empty()) else { return };
        let (buffer, busy) = &self.back[i];
        busy.store(1, Relaxed);
        let (from, busy, tick) = (buffer.clone(), busy.clone(), self.tick);
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            if r.is_ok() {
                if let Ok(bytes) = from.slice(..).get_mapped_range() {
                    let at = |i: usize| u64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap());
                    let mut sum = [0.0; STAGES.len() + 1];
                    for (k, s) in stamps.iter().enumerate() {
                        sum[*s as usize] += at(k + 1).saturating_sub(at(k)) as f32 * tick;
                    }
                    log().card(n, at(0) as f64 * tick as f64, sum);
                }
                from.unmap();
            }
            busy.store(0, Relaxed);
        });
    }
}
fn watch_begins(watch: Option<ResMut<Watch>>) {
    if let Some(mut w) = watch {
        w.stamps.clear();
        w.now = w.back.iter().position(|b| b.1.load(Relaxed) == 0);
    }
}
fn watch_ends(watch: Option<Res<Watch>>, device: Res<RenderDevice>, mut all: ResMut<PendingCommandBuffers>) {
    let Some(w) = watch else { return };
    if let Some(i) = w.now.filter(|_| !w.stamps.is_empty()) {
        let n = w.stamps.len() as u32;
        let mut e = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        e.write_timestamp(&w.set, n);
        e.resolve_query_set(&w.set, 0..n + 1, &w.buffer, 0);
        e.copy_buffer_to_buffer(&w.buffer, 0, &w.back[i].0, 0, (n as u64 + 1) * 8);
        all.push_encoder(e, "frame ends");
    }
}

fn world_begins(_: ViewQuery<(), With<WorldCamera>>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    if let Some(mut w) = watch {
        w.stamp(ctx.command_encoder(), Stage::Things);
    }
}
fn glow_begins(_: ViewQuery<(), With<WorldCamera>>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    if let Some(mut w) = watch {
        w.stamp(ctx.command_encoder(), Stage::Glow);
    }
}

/// The value that this share of a list stays below.
pub fn below(list: &mut [f32], share: f32) -> f32 {
    if list.is_empty() {
        return 0.0;
    }
    let i = ((list.len() - 1) as f32 * share).round() as usize;
    *list.select_nth_unstable_by(i, f32::total_cmp).1
}

/// Why a frame came late.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The game's own work on the processor.
    Game,
    Orders,
    /// What the card has to do for the game.
    Card,
    /// The card began late:
    /// it was busy with other programs,
    /// or with moving memory.
    Busy,
    /// The desktop held on to its pictures,
    /// though card and processor had time.
    Screen,
    /// The window's own events.
    Window,
    /// The whole computer stood still.
    Still,
}
const WHYS: [(Why, &str); 7] = [
    (Why::Game, "the game's own work"),
    (Why::Orders, "orders for the card"),
    (Why::Card, "the card's work for the game"),
    (Why::Busy, "the card busy with something else"),
    (Why::Screen, "the screen or the desktop"),
    (Why::Window, "the window's events"),
    (Why::Still, "the whole computer standing still"),
];
/// How much later than usual the card began with a frame,
/// if that can be told.
fn waited(list: &[Frame], i: usize) -> f32 {
    let lag = |f: &Frame| (f.known && f.asked > 0.0).then_some(f.began - f.asked);
    let Some(own) = lag(&list[i]) else { return 0.0 };
    // The two clocks drift apart slowly, so it goes by the frames around it.
    let near = &list[i.saturating_sub(150)..(i + 150).min(list.len())];
    (own - near.iter().filter_map(lag).fold(f64::MAX, f64::min)) as f32
}
/// `list[i]` came late,
/// and this is how long everything usually takes.
fn why(list: &[Frame], i: usize, beat: f32, usual: &[f32; LEGS.len()]) -> Why {
    let f = &list[i];
    let over = f.gap - beat;
    if f.still > over * 0.5 {
        return Why::Still;
    }
    let more = |l: Leg| f.legs[l as usize] - usual[l as usize];
    let own = [Leg::Orders, Leg::Driver, Leg::Game, Leg::Hand];
    let l = own.into_iter().chain([Leg::Show, Leg::Free]).max_by(|a, b| more(*a).total_cmp(&more(*b))).unwrap();
    match l {
        Leg::Game if f.window > f.game => Why::Window,
        Leg::Game | Leg::Hand => Why::Game,
        Leg::Orders => Why::Orders,
        // It waits until pictures drawn before are shown, and those had to be finished first.
        Leg::Driver | Leg::Show | Leg::Free => {
            let near = i.saturating_sub(4)..i;
            let card = near.clone().map(|k| list[k].card()).fold(0.0, f32::max);
            // It has to be long enough to make up for a good part of the wait.
            if card > beat * 0.8 && card > over * 0.4 {
                Why::Card
            } else if near.map(|k| waited(list, k)).fold(0.0, f32::max) > over * 0.4 {
                Why::Busy
            } else if l == Leg::Driver {
                Why::Orders
            } else {
                Why::Screen
            }
        }
    }
}
/// How long each leg usually takes.
fn usual_legs<'a>(list: impl Iterator<Item = &'a Frame> + Clone) -> [f32; LEGS.len()] {
    std::array::from_fn(|k| below(&mut list.clone().map(|f| f.legs[k]).collect::<Vec<_>>(), 0.5))
}
fn is_late(f: &Frame, beat: f32) -> bool {
    f.gap > beat * 1.5
}

/// Where the screen had to show a picture again because the next one was not there,
/// and for how many of its beats.
/// A frame that comes late and is made up for by the next ones is none of these:
/// the pictures wait in a short row.
fn repeats(list: &[Frame], beat: f32) -> Vec<(usize, u32)> {
    let mut out = Vec::new();
    // How far behind the frames are, in beats, since the first one.
    let mut behind = Vec::with_capacity(list.len());
    let mut sum = 0.0;
    for f in list {
        sum += if f.flies { f.gap / beat - 1.0 } else { 0.0 };
        behind.push(sum);
    }
    let mut base = 0.0;
    for i in 0..list.len() {
        let low = behind[i..(i + 5).min(behind.len())].iter().copied().fold(f32::MAX, f32::min);
        if low > base + 0.6 {
            let n = (low - base).round().max(1.0);
            out.push((i, n as u32));
            base += n;
        }
        // The screen's beat is never quite the number it says.
        base += (behind[i] - base).clamp(-0.5, 0.5) * 0.02;
    }
    out
}

/// How the last frames went,
/// for the automatic settings.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Reading {
    /// How many frames there were.
    pub frames: u32,
    /// Share of them that came late,
    /// without those that a smaller picture would not have helped.
    pub late: f32,
    /// How long the card takes for a frame,
    /// counted in beats of the screen,
    /// if it tells.
    /// Three in four take less.
    pub card: Option<f32>,
}
/// `list` is in order.
/// All of it counts.
fn reading(list: &[Frame], beat: f32) -> Reading {
    let usual = usual_legs(list.iter());
    let late = (0..list.len()).filter(|&i| is_late(&list[i], beat) && matches!(why(list, i, beat, &usual), Why::Card | Why::Busy | Why::Screen)).count();
    let mut card: Vec<f32> = list.iter().filter(|f| f.known).map(|f| f.card()).collect();
    let n = list.len().max(1);
    Reading { frames: list.len() as u32, late: late as f32 / n as f32, card: (card.len() * 3 > n).then(|| below(&mut card, 0.75) / beat) }
}
/// The frames since number `from`,
/// as long as the valley was on the screen all the time.
pub fn since(from: u32, beat: f32) -> Option<Reading> {
    let mut v: Vec<Frame> = log().back().take(600).take_while(|f| f.n.wrapping_sub(from) < u32::MAX / 2).copied().collect();
    v.reverse();
    v.iter().all(|f| f.moves).then(|| reading(&v, beat))
}
/// The number of the newest frame.
pub fn newest() -> u32 {
    log().back().next().map_or(0, |f| f.n)
}

/// Milliseconds between two pictures of the screen that the window is on.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Beat(pub Option<f32>);
fn find_beat(mut beat: ResMut<Beat>, monitors: Query<&Monitor>, windows: Query<Option<&OnMonitor>, With<PrimaryWindow>>) {
    let on = windows.iter().next().flatten();
    if let Some(m) = on.and_then(|o| monitors.get(o.0).ok()).or_else(|| monitors.iter().next())
        && let Some(r) = m.refresh_rate_millihertz.filter(|r| *r > 20_000)
    {
        beat.0 = Some(1e6 / r as f32);
    }
}

/// Turns the ragged times at which frames begin into the even ones at which the screen shows them.
/// The processor starts a frame a little early or late,
/// but the screen shows every picture for a
/// whole number of its beats.
/// Movement that goes by the ragged times trembles.
#[derive(Default, Debug)]
pub struct Even {
    at: Option<f64>,
    /// How far frames are from whole beats on average,
    /// in beats.
    off: f64,
}
impl Even {
    /// `now` and `beat` in seconds.
    /// Gives the time to show.
    pub fn step(&mut self, now: f64, beat: f64) -> f64 {
        let Some(at) = self.at else {
            self.at = Some(now);
            return now;
        };
        let gone = (now - at) / beat;
        let whole = gone.round().max(1.0);
        let off = gone - whole;
        self.off += (off.abs().min(1.0) - self.off) * 0.04;
        // After a long wait, or when the screen does not keep to its beat, the plain time is right.
        let to = if gone > 12.0 || off.abs() > 1.6 || self.off > 0.22 {
            // Never back.
            now.max(at)
        } else {
            // The screen's beat is never quite the number it says: follow it slowly.
            at + (whole + off * 0.04) * beat
        };
        self.at = Some(to);
        to
    }
}
#[derive(Resource)]
struct EvenClock(Even, Instant);
fn even_out(mut e: ResMut<EvenClock>, beat: Res<Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut how: ResMut<TimeUpdateStrategy>) {
    let waits = windows.iter().next().is_some_and(|w| matches!(w.present_mode, PresentMode::Fifo | PresentMode::AutoVsync));
    let (Some(beat), true) = (beat.0, waits) else {
        if matches!(*how, TimeUpdateStrategy::ManualInstant(_)) {
            *how = TimeUpdateStrategy::Automatic;
        }
        return;
    };
    let start = e.1;
    let to = e.0.step(start.elapsed().as_secs_f64(), beat as f64 / 1000.0);
    *how = TimeUpdateStrategy::ManualInstant(start + Duration::from_secs_f64(to));
}

/// What is told about a session.
pub struct Told {
    pub beat: Option<f32>,
    pub card: String,
    pub window: UVec2,
    pub full: bool,
    /// The drawing size now,
    /// the least and the most of it,
    /// and how often it changed.
    pub size: [f32; 3],
    pub changes: u32,
    pub auto: bool,
    /// Everything else that was on or off.
    pub with: String,
    /// What happened,
    /// with the frame.
    pub notes: Vec<(u32, &'static str)>,
    /// See [`QUEUES`].
    pub computer: Vec<[u64; 3]>,
}
impl Told {
    /// How much of the time around a frame some program had to wait for the processor and for the disk.
    fn queues(&self, f: &Frame) -> Option<[f32; 2]> {
        // The system adds it up every two seconds.
        let (from, to) = ((f.asked as u64 * 1000).saturating_sub(f.gap as u64 * 1000 + 2_000_000), f.asked as u64 * 1000 + 2_000_000);
        let a = self.computer.iter().rev().find(|q| q[0] <= from).or(self.computer.first())?;
        let b = self.computer.iter().find(|q| q[0] >= to).or(self.computer.last())?;
        (b[0] > a[0]).then(|| [1, 2].map(|k| (b[k] - a[k]) as f32 / (b[0] - a[0]) as f32))
    }
}
/// The lines for the end.
pub fn tell(list: &[Frame], told: &Told) -> String {
    let count: Vec<usize> = (0..list.len()).filter(|&i| list[i].flies && list[i].gap > 0.0).collect();
    if count.len() < if test_seconds().is_some() { 5 } else { 60 } {
        return String::new();
    }
    let f: Vec<&Frame> = count.iter().map(|&i| &list[i]).collect();
    let mut gaps: Vec<f32> = f.iter().map(|f| f.gap).collect();
    let all: f32 = gaps.iter().sum();
    let usual = below(&mut gaps, 0.5);
    let beat = told.beat.unwrap_or(usual);
    let mut ways = String::new();
    let late: Vec<usize> = count.iter().copied().filter(|&i| is_late(&list[i], beat)).collect();
    let known = f.iter().filter(|f| f.known).count() * 2 > f.len();
    let share = |n: usize| format!("{:.1}%", n as f32 * 100.0 / f.len() as f32);
    let mut s = format!("How the frames came, for comparing computers:\nFrames: {} in {}:{:02} of flying, {:.1} a second", f.len(), all as u32 / 60000, all as u32 / 1000 % 60, f.len() as f32 / all * 1000.0);
    s += &told.beat.map_or(". The screen does not say how fast it is.".into(), |b| format!(" on a {:.0} Hz screen.", 1000.0 / b));
    s += &format!("\nLate: {} ({})", late.len(), share(late.len()));
    let legs = usual_legs(f.iter().copied());
    let again = repeats(list, beat);
    let beats = |only: &dyn Fn(&Frame) -> bool| again.iter().filter(|(i, _)| only(&list[*i])).map(|a| a.1).sum::<u32>();
    if told.beat.is_some() {
        let n = beats(&|_| true);
        s = s.replacen("\nLate:", &format!("\nShown again because the next picture was not there: {n} times ({:.1}% of the screen's beats).\nLate:", n as f32 * 100.0 / (all / beat)), 1);
    }
    for (w, name) in WAYS.iter().enumerate().skip(1) {
        let own: Vec<&Frame> = f.iter().copied().filter(|f| f.way as usize == w).collect();
        let time: f32 = own.iter().map(|f| f.gap).sum::<f32>() / 60_000.0;
        if time > 0.02 {
            let mut card: Vec<f32> = own.iter().filter(|f| f.known).map(|f| f.card()).collect();
            let mut cpu: Vec<f32> = own.iter().map(|f| f.processor()).collect();
            let c = below(&mut card, 0.5);
            ways += &format!("\n- {name}: shown again {:.0} times a minute, late {:.0}, card {c:.1} ms, processor {:.1} and one in a hundred {:.1}.", beats(&|f| f.way as usize == w) as f32 / time, own.iter().filter(|f| is_late(f, beat)).count() as f32 / time, below(&mut cpu, 0.5), below(&mut cpu, 0.99));
        }
    }
    if !late.is_empty() {
        let mut of: Vec<(usize, &str)> = WHYS.iter().map(|(w, name)| (late.iter().filter(|&&i| why(list, i, beat, &legs) == *w).count(), *name)).filter(|w| w.0 > 0).collect();
        of.sort_by_key(|w| std::cmp::Reverse(w.0));
        s += &format!(": {}.", of.iter().map(|(n, name)| format!("{name} {n}")).collect::<Vec<_>>().join(", "));
        // When they came, in pieces of half a minute of flying.
        let mut when = vec![0; (all / 30_000.0) as usize + 1];
        let (mut t, mut at) = (0.0, vec![0.0; list.len()]);
        for &i in &count {
            t += list[i].gap;
            at[i] = t;
            when[((t / 30_000.0) as usize).min((all / 30_000.0) as usize)] += is_late(&list[i], beat) as u32;
        }
        s += &format!("\nLate in each half minute: {}.", when.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
        let mut worst = late.clone();
        worst.sort_by(|a, b| list[*b].gap.total_cmp(&list[*a].gap));
        s += "\nThe longest:";
        for &i in worst.iter().take(5) {
            let f = &list[i];
            let name = WHYS.iter().find(|w| w.0 == why(list, i, beat, &legs)).unwrap().1;
            let mut l: Vec<(f32, &str)> = f.legs.iter().copied().zip(LEGS).filter(|l| l.0 > beat * 0.2).collect();
            l.sort_by(|a, b| b.0.total_cmp(&a.0));
            s += &format!("\n- {:.0} ms at {}:{:04.1}: {name} ({}", f.gap, at[i] as u32 / 60000, at[i] / 1000.0 % 60.0, l.iter().map(|(ms, l)| format!("{l} {ms:.0}")).collect::<Vec<_>>().join(", "));
            if f.legs[Leg::Game as usize] > beat * 0.5 {
                let rest = f.game - f.parts.iter().sum::<f32>();
                let most = f.parts.iter().copied().zip(PARTS).chain([(rest, "the rest of the game"), (f.window, "the window's events")]).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                s += &format!(", there most of it {} {:.0}", most.1, most.0);
            }
            if known {
                let near = i.saturating_sub(4)..i;
                s += &format!("; the card worked {:.0}, began {:.0} late and waited {:.0} for the desktop", near.clone().map(|k| list[k].card()).fold(0.0, f32::max), near.clone().map(|k| waited(list, k)).fold(0.0, f32::max), near.map(|k| list[k].stage(Stage::Held)).fold(0.0, f32::max));
            }
            s += &format!("; a sleeping thread woke {:.0} late", f.still);
            if let Some(q) = told.queues(f) {
                s += &format!("; around then programs waited for the processor {:.0}% and for the disk {:.0}% of the time", q[0] * 100.0, q[1] * 100.0);
            }
            s += ")";
            // What happened in the last second and a half before it.
            let before: Vec<&str> = told.notes.iter().filter(|n| f.n.wrapping_sub(n.0) < 90).map(|n| n.1).collect();
            if !before.is_empty() {
                let mut seen = Vec::new();
                before.iter().rev().for_each(|b| if !seen.contains(b) { seen.push(*b) });
                s += &format!(", just after: {}", seen.join(", "));
            }
            s += ".";
        }
    } else {
        s += ".";
    }
    if !ways.is_empty() {
        s += &format!("\nCompared, ten seconds of each over and over:{ways}");
    }
    s += &format!("\nWhere the time between two pictures usually goes: {}.", legs.iter().zip(LEGS).map(|(ms, l)| format!("{l} {ms:.1}")).collect::<Vec<_>>().join(", "));
    if let (Some(a), Some(b)) = (told.computer.first(), told.computer.last())
        && b[0] > a[0]
    {
        let part = |k: usize| (b[k] - a[k]) as f32 / (b[0] - a[0]) as f32 * 100.0;
        s += &format!("\nThe rest of the computer: some program waited for the processor {:.0}% of the time, and for the disk {:.0}%.", part(1), part(2));
    }
    let two = |x: &dyn Fn(&Frame) -> f32, only: &dyn Fn(&Frame) -> bool| {
        let mut v: Vec<f32> = f.iter().filter(|f| only(f)).map(|f| x(f)).collect();
        format!("{:.1} ms a frame, and the slowest in a hundred {:.1}", below(&mut v, 0.5), below(&mut v, 0.99))
    };
    let part = |x: &dyn Fn(&Frame) -> f32, only: &dyn Fn(&Frame) -> bool| {
        let mut v: Vec<f32> = f.iter().filter(|f| only(f)).map(|f| x(f)).collect();
        below(&mut v, 0.5)
    };
    s += &format!("\nProcessor: {}: ", two(&|f| f.processor(), &|_| true));
    s += &(0..PARTS.len()).map(|k| format!("{} {:.1}", PARTS[k], part(&|f| f.parts[k], &|_| true))).chain([format!("orders for the card {:.1}", part(&|f| f.orders, &|_| true))]).collect::<Vec<_>>().join(", ");
    s += ".";
    if known {
        s += &format!("\nGraphics card: {}: ", two(&|f| f.card(), &|f| f.known));
        s += &(0..STAGES.len()).map(|k| format!("{} {:.1}", STAGES[k], part(&|f| f.stages[k], &|f| f.known))).collect::<Vec<_>>().join(", ");
        s += ".";
    } else {
        s += "\nGraphics card: it does not tell how long it takes.";
    }
    let share = |x: f32| (x * 100.0).round();
    let drawn = between_bars(told.window).1;
    let bars = if drawn == told.window { String::new() } else { format!(", between bars, so the picture is {}x{}", drawn.x, drawn.y) };
    s += &format!("\nDrawn by {} in {} of {}x{}{bars}, the land at {}% of that size", told.card, if told.full { "a full screen" } else { "a window" }, told.window.x, told.window.y, share(told.size[0]));
    s += &match (told.auto, told.changes) {
        (true, 0) => " (automatic, it never changed)".into(),
        (true, n) => format!(" (automatic, from {}% to {}%, changed {n} times)", share(told.size[1]), share(told.size[2])),
        (false, _) => " (set by hand)".into(),
    };
    s += &format!(", {}.", told.with);
    s
}

#[derive(Default)]
struct Sizes {
    last: Option<f32>,
    least: f32,
    most: f32,
    changes: u32,
    /// Seconds,
    /// and how many of them each extra was there.
    seconds: f32,
    extras: [f32; 2],
}
#[allow(clippy::too_many_arguments)]
fn say(exit: MessageReader<AppExit>, mut sizes: Local<Sizes>, q: Res<Quality>, (x, time): (Res<Extras>, Res<Time<bevy::time::Real>>), small: Option<Res<SmallPictures>>, card: Option<Res<RenderAdapterInfo>>, beat: Res<Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut window: Local<(UVec2, bool)>) {
    if sizes.last != Some(q.scale) {
        (sizes.least, sizes.most) = if sizes.last.is_none() { (q.scale, q.scale) } else { (sizes.least.min(q.scale), sizes.most.max(q.scale)) };
        sizes.changes += sizes.last.is_some() as u32;
        sizes.last = Some(q.scale);
    }
    sizes.seconds += time.delta_secs();
    sizes.extras[0] += x.glow * time.delta_secs();
    sizes.extras[1] += x.water * time.delta_secs();
    // The window may be gone by the time the game closes.
    if let Some(w) = windows.iter().next() {
        *window = (w.physical_size(), w.mode != bevy::window::WindowMode::Windowed);
    }
    if exit.is_empty() {
        return;
    }
    let card = card.map_or("an unknown card".into(), |c| if c.driver_info.is_empty() { format!("{} ({})", c.name, c.backend) } else { format!("{} ({}, {} {})", c.name, c.backend, c.driver, c.driver_info) });
    let had = |what: &str, i: usize| format!("{what} {:.0}% of the time", sizes.extras[i] / sizes.seconds.max(0.01) * 100.0);
    let on = |b: bool, what: &str| format!("{} {what}", if b { "with" } else { "without" });
    #[cfg(not(target_os = "android"))]
    let larger = crate::render::closeups::say();
    #[cfg(target_os = "android")]
    let larger = String::new();
    let with = [on(q.steady, "steady ground"), on(q.smooth_edges, "smooth edges"), had("glow", 0), had("water reflections", 1), if small.is_some() { "small pictures".into() } else { "full pictures".to_string() }, larger, crate::realtime::say()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    let told = Told { beat: beat.0, card, window: window.0, full: window.1, size: [q.scale, sizes.least, sizes.most], changes: sizes.changes, auto: q.auto, with, notes: std::mem::take(&mut *NOTES.lock().unwrap_or_else(|e| e.into_inner())), computer: QUEUES.lock().unwrap_or_else(|e| e.into_inner()).clone() };
    let text = tell(&log().all(), &told);
    if test_seconds().is_some() {
        let all = log().all();
        println!("{} frames, {} in flight, {} with the card known, last {:?}", all.len(), all.iter().filter(|f| f.flies).count(), all.iter().filter(|f| f.known).count(), all.last());
        if let Ok(to) = std::env::var("PLANE_DUMP") {
            let lines: Vec<String> = all.iter().map(|f| format!("{} {} {} {} {} {} {:?}", f.n, f.flies as u8, f.gap, f.game, f.window, f.card(), f.legs).replace(['[', ']', ','], "")).collect();
            let _ = std::fs::write(to, lines.join("\n"));
        }
    }
    if !text.is_empty() {
        println!("\n{text}");
    }
}

#[derive(Resource)]
struct RulesAt(Instant);
fn rules_begin(mut at: ResMut<RulesAt>) {
    at.0 = Instant::now();
}
fn rules_end(at: Res<RulesAt>) {
    SPENT[Part::Rules as usize].fetch_add(at.0.elapsed().as_nanos() as u64, Relaxed);
}

pub struct FramesPlugin;
impl Plugin for FramesPlugin {
    fn build(&self, app: &mut App) {
        let now = Instant::now();
        app.insert_resource(Now(Frame::default(), now))
            .insert_resource(RulesAt(now))
            .insert_resource(EvenClock(Even::default(), now))
            .init_resource::<Beat>()
            .add_systems(First, (begin, find_beat, even_out.run_if(not(resource_exists::<SlowMotion>))).chain().before(TimeSystems))
            .add_systems(Update, close_after)
            .add_systems(Last, (say.in_set(OnAppExitSystems), look_around, end).chain())
            .add_systems(RunFixedMainLoop, (rules_begin.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop), rules_end.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop)));
    }
    fn finish(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        let watch = Watch::new(render.world().resource::<RenderDevice>(), render.world().resource::<RenderQueue>());
        if let Some(w) = watch {
            render.insert_resource(w);
        }
        let now = Instant::now();
        let _ = std::thread::Builder::new().name("watch".into()).spawn(watch_the_computer);
        render
            .insert_resource(Drawn { f: default(), done: now, mark: now, legs: default(), orders: 0.0, runs: false })
            .add_systems(ExtractSchedule, take)
            .add_systems(Render, (draw_begins.before(RenderSystems::ExtractCommands), wait_begins.before(prepare_windows).in_set(RenderSystems::PrepareViews), wait_ends.after(prepare_windows).in_set(RenderSystems::PrepareViews), shown.in_set(RenderSystems::PostCleanup)))
            .add_systems(RenderGraph, (watch_begins.in_set(RenderGraphSystems::Begin), (watch_ends, give).chain().after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit), draw_ends.in_set(RenderGraphSystems::Finish)))
            .add_systems(
                Core2d,
                (give_early.before(main_opaque_pass_2d).in_set(Core2dSystems::Prepass), world_begins.before(main_opaque_pass_2d).in_set(Core2dSystems::MainPass), glow_begins.after(main_transparent_pass_2d).after(Core2dSystems::MainPass).before(Core2dSystems::EarlyPostProcess).before(Core2dSystems::PostProcess)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEAT: f32 = 1000.0 / 60.0;
    fn frame(n: u32) -> Frame {
        // The card's clock runs a little differently.
        let asked = n as f64 * BEAT as f64 + 5.0;
        Frame { n, gap: BEAT, game: 3.0, orders: 2.0, legs: [2.0, 0.5, 0.2, 1.0, 0.3, BEAT - 4.0], window: 0.1, still: 0.1, asked, began: asked * 1.0001 + 7000.5, parts: [1.0, 0.5, 0.0, 1.0], stages: [6.0, 0.5, 1.5, 0.4, 0.6, 3.0], known: true, moves: true, flies: true, way: 0 }
    }

    #[test]
    fn the_lines_name_what_came_late_and_why() {
        let told = Told { beat: Some(BEAT), card: "A card (Vulkan)".into(), window: UVec2::new(3840, 2160), full: true, size: [0.75, 0.6, 1.0], changes: 3, auto: true, with: "with glow".into(), notes: vec![(280, "a plane landed")], computer: Vec::new() };
        let mut list: Vec<Frame> = (0..6000).map(frame).collect();
        assert_eq!(tell(&list[..20], &told), "");
        let gap = |f: Frame, leg: Leg, ms: f32| {
            let mut f = f;
            f.gap += ms;
            f.legs[leg as usize] += ms;
            f
        };
        list[100] = Frame { game: 41.0, parts: [2.0, 38.0, 0.0, 1.0], ..gap(list[100], Leg::Game, 33.3) };
        // The card needs too long for one frame, and that shows two later.
        list[198].stages[0] = 16.0;
        list[200] = gap(list[200], Leg::Free, 16.7);
        list[300] = gap(list[300], Leg::Free, 67.0);
        // The card had time and began late.
        list[498].began += 40.0;
        list[500] = gap(list[500], Leg::Free, 33.0);
        list[600] = Frame { still: 300.0, ..gap(list[600], Leg::Orders, 310.0) };
        // Not flying: a long wait there is no matter.
        list[400] = Frame { flies: false, ..gap(list[400], Leg::Free, 900.0) };
        let s = tell(&list, &told);
        println!("{s}");
        for line in [
            "Frames: 5999 in 1:40 of flying, 59.7 a second on a 60 Hz screen.",
            "Late: 5 (0.1%): the game's own work 1, the card's work for the game 1, the card busy with something else 1, the screen or the desktop 1, the whole computer standing still 1.",
            "Shown again because the next picture was not there: 28 times (0.5% of the screen's beats).",
            "Late in each half minute: 5, 0, 0, 0.",
            "- 327 ms at 0:10.5: the whole computer standing still (orders for the card 312, waiting for a free picture 13; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 300 late).",
            "- 84 ms at 0:05.1: the screen or the desktop (waiting for a free picture 80; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 0 late), just after: a plane landed.",
            "- 50 ms at 0:01.7: the game's own work (waiting for the game 34, waiting for a free picture 13, there most of it the land's map 38; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 0 late).",
            "- 50 ms at 0:08.5: the card busy with something else (waiting for a free picture 46; the card worked 9, began 40 late and waited 3 for the desktop; a sleeping thread woke 0 late).",
            "Where the time between two pictures usually goes: orders for the card 2.0, the card's driver 0.5, giving the picture to the screen 0.2, waiting for the game 1.0, taking over from the game 0.3, waiting for a free picture 12.7.",
            "Processor: 3.0 ms a frame, and the slowest in a hundred 3.0: the rules 1.0, the land's map 0.5, its shadows 0.0, the picture 1.0, orders for the card 2.0.",
            "Graphics card: 9.0 ms a frame, and the slowest in a hundred 9.0: land 6.0, blending the land 0.5, planes, shots and smoke 1.5, glow 0.4, last touches and display 0.6.",
            "Drawn by A card (Vulkan) in a full screen of 3840x2160, the land at 75% of that size (automatic, from 60% to 100%, changed 3 times), with glow.",
        ] {
            assert!(s.lines().any(|l| l == line), "{line}");
        }
        // What the automatic settings hear of the same: the processor's fault is not the card's.
        let r = reading(&list[90..210], BEAT);
        assert_eq!((r.frames, (r.late * 120.0).round() as u32), (120, 1));
        assert!((r.card.unwrap() - 9.0 / BEAT).abs() < 0.01);
    }

    #[test]
    fn a_late_picture_that_is_made_up_for_is_not_shown_again() {
        // A screen of 59.9 Hz that says 60, and frames that come up to a third of a beat early or late.
        let mut list: Vec<Frame> = (0..9000).map(|n| Frame { gap: BEAT * 60.0 / 59.9 + if n % 2 == 0 { 5.0 } else { -5.0 }, ..frame(n) }).collect();
        assert_eq!(repeats(&list, BEAT), []);
        // Thirteen milliseconds late, and the next two that much sooner.
        (list[1000].gap, list[1001].gap, list[1002].gap) = (BEAT + 13.0, BEAT - 7.0, BEAT - 6.0);
        assert_eq!(repeats(&list, BEAT), []);
        // One beat without a picture, and four of them.
        list[4000].gap += BEAT;
        list[7000].gap += BEAT * 4.0;
        assert_eq!(repeats(&list, BEAT).iter().map(|r| r.1).collect::<Vec<_>>(), [1, 4]);
    }

    /// Runs the clock over frames that are shown for so many beats each and begin up to `rag` beats
    /// off.
    /// Gives the steps in beats.
    fn steps(shown: impl Iterator<Item = u32>, rag: f64, beat: f64, said: f64) -> Vec<f64> {
        let (mut e, mut t, mut seed) = (Even::default(), 0.0, 7u32);
        let mut out = vec![e.step(0.0, said)];
        for n in shown {
            t += n as f64 * beat;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let r = (seed >> 8) as f64 / 16_777_216.0 - 0.5;
            out.push(e.step(t + r * 2.0 * rag * beat, said));
        }
        out.windows(2).map(|w| (w[1] - w[0]) / beat).collect()
    }

    #[test]
    fn ragged_frames_get_an_even_clock() {
        let beat = 1.0 / 60.0;
        // Frames that begin up to a fifth of a beat early or late move the picture by whole beats.
        let v = steps((0..2000).map(|_| 1), 0.2, beat, beat);
        assert!(v[100..].iter().all(|s| (s - 1.0).abs() < 0.02), "{:?}", v[100..].iter().fold(0.0f64, |a, s| a.max((s - 1.0).abs())));
        // A screen of 59.94 Hz that says 60: the clock does not run away.
        let v = steps((0..60_000).map(|_| 1), 0.1, 1.0 / 59.94, beat);
        assert!((v.iter().sum::<f64>() - 60_000.0).abs() < 0.6);
        // Every third frame shown twice as long.
        let v = steps((0..3000).map(|i| 1 + (i % 3 == 0) as u32), 0.2, beat, beat);
        assert!((0..3000).skip(100).all(|i| (v[i] - 1.0 - (i % 3 == 0) as u32 as f64).abs() < 0.02));
        // A long wait goes by at once, and time never goes back.
        let v = steps((0..200).map(|i| if i == 100 { 90 } else { 1 }), 0.2, beat, beat);
        assert!(v[100] > 88.0 && v.iter().all(|s| *s >= 0.0));
    }

    #[test]
    fn a_screen_without_a_beat_gets_the_plain_time() {
        // As with a screen that shows each picture whenever it is done: 21 ms apart, not whole beats.
        let (mut e, beat) = (Even::default(), 1.0 / 60.0);
        let t: Vec<f64> = (0..400).map(|i| e.step(i as f64 * 0.021, beat)).collect();
        assert!(t.windows(2).skip(200).all(|w| (w[1] - w[0] - 0.021).abs() < 1e-6));
    }
}
