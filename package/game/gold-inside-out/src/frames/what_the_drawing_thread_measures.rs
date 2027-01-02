//! What:
//!     What the drawing thread measures about its own frame:
//!     the wait for the game,
//!     the hand-over,
//!     the orders for the card,
//!     the card's driver,
//!     the wait for a free picture and the showing,
//!     and the graphics card's own time stamps between the stages of a frame.
//! Why:
//!     The time between two pictures is split into these legs on the drawing thread,
//!     and the card's begin time and stage times explain the frames that come late.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The drawing thread's frame record (Drawn) and the card's timestamp watch (Watch).
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the resource and query handles `Res` and `ResMut`,
///     the local `Local`,
///     the `Resource` derive,
///     `With`,
///     `ParamSet` for the two command-buffer resources given together,
///     and the math types.
/// Why:
///     The systems here are Bevy systems whose arguments are those handles,
///     and `Drawn` and `Watch` are Bevy resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, ResMut, Local, With, ParamSet } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::render::MainWorld;` brings `MainWorld`,
///     the main game world as the drawing thread sees it.
/// Why:
///     The drawing thread reads the game's `Now` resource from `MainWorld` at the hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MainWorld } from '@bevy/render';
/// ```
use bevy::render::MainWorld;
/// What:
///     `PipelineCache` is Bevy's cache of the programs the graphics card runs,
///     which tells whether new ones are still being made.
/// Why:
///     `draw_ends` notes when new programs were made,
///     because that is why a frame came late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PipelineCache } from '@bevy/render/render_resource';
/// ```
use bevy::render::render_resource::PipelineCache;
/// What:
///     Five names from Bevy's renderer come in:
///     `FlushCommands` and `PendingCommandBuffers` are the command lists that wait for the card,
///     `ViewQuery` queries the view being drawn,
///     `RenderDevice` is the graphics card as the renderer sees it,
///     `RenderQueue` is the queue that receives the card's commands,
///     and `RenderContext` gives the command encoder of the current pass.
/// Why:
///     `give_early` flushes the command lists and stamps a stage,
///     and `world_begins`,
///     `glow_begins` and `watch_ends` stamp the card at their stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FlushCommands, PendingCommandBuffers, RenderContext, RenderDevice, RenderQueue, ViewQuery } from '@bevy/render/renderer';
/// ```
use bevy::render::renderer::{FlushCommands, PendingCommandBuffers, RenderContext, RenderDevice, RenderQueue, ViewQuery};
/// What:
///     `ScreenCamera` marks the camera that draws the screen's picture,
///     and `WorldCamera` marks the camera that draws the valley.
/// Why:
///     `give_early` runs for the screen camera's view and stamps the early part of the card's work,
///     while `world_begins` and `glow_begins` run for the world camera's view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenCamera, WorldCamera } from '../render';
/// ```
use crate::render::{ScreenCamera, WorldCamera};
/// What:
///     `Arc` is a reference-counted pointer that several owners may share and that frees its value when the last one lets go.
/// Why:
///     Each of the six timestamp buffers carries a shared busy flag that the card's callback clears after the map is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS objects are shared by reference already; no Arc is needed.
/// ```
use std::sync::Arc;
/// What:
///     `AtomicU32` is a 32-bit number that several threads may read and write without a lock,
///     and `Relaxed` is the memory ordering that only keeps each thread's own operations in order.
/// Why:
///     The busy flag of a timestamp buffer is one such number shared between the map callback and the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Single-threaded JS needs no atomic flag; a plain number would do.
/// ```
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
/// What:
///     `Instant` is a monotonic point in time,
///     and `Duration` is a length of time.
/// Why:
///     Every leg is the time between two `Instant`s,
///     and `take` adds the game's time to its start as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() for Instant; a number of milliseconds for Duration.
/// ```
use std::time::{Duration, Instant};
/// What:
///     Four names come from the timing vocabulary in `what_a_frame_is_timed_in`:
///     `Frame` is one frame's numbers,
///     `Leg` names the six legs of the drawing thread,
///     `LEGS` is their count,
///     `Stage` names the card's stages,
///     and `STAGES` is the card's stage count for the stage sums.
/// Why:
///     The drawing thread fills in a `Frame`'s legs and asks a card timestamps per `Stage`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frame, Leg, LEGS, Stage, STAGES } from './what_a_frame_is_timed_in';
/// ```
use super::what_a_frame_is_timed_in::{Frame, Leg, LEGS, STAGES, Stage};
/// What:
///     Eight names come from `what_the_game_records_while_it_runs`:
///     `log` gives the frame log,
///     `note` writes an event,
///     `micros` gives microseconds since the program began,
///     `Now` is the game's frame number and start,
///     `HANDED` is when the drawing thread took over,
///     and `WOKE`,
///     `OVERSLEPT` and `NAP` are the sleeping thread's wake data.
/// Why:
///     The drawing thread reads the game's frame from `Now`,
///     adds its frame to the log,
///     records its hand-over in `HANDED`,
///     and notes the late wake of a sleeping thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HANDED, NAP, log, micros, note, Now, OVERSLEPT, WOKE } from './what_the_game_records_while_it_runs';
/// ```
use super::what_the_game_records_while_it_runs::{HANDED, NAP, Now, OVERSLEPT, WOKE, log, micros, note};

/// What the drawing thread knows of its frame.
#[derive(Resource)]
pub(super) struct Drawn {
    /// The frame that the game handed over.
    pub(super) f: Frame,
    /// When the game was done with this frame.
    pub(super) done: Instant,
    /// The end of the last leg,
    /// and the legs since the last picture came free.
    pub(super) mark: Instant,
    /// The milliseconds of each leg since the last picture came free.
    pub(super) legs: [f32; LEGS.len()],
    /// The same of this frame alone,
    /// for its orders.
    pub(super) orders: f32,
    /// The first picture has come free.
    pub(super) runs: bool,
}
/// What:
///     `impl Drawn` closes one leg of the drawing thread's time and adds it to that leg's sum and to the orders sum when it is an ordering leg.
/// Why:
///     The drawing thread passes several fixed points in a frame,
///     and each one marks the end of one leg and the start of the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Drawn {
///   export function leg(d: Drawn, l: Leg, now: number): void;
/// }
/// ```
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
/// What:
///     `take` copies the game's frame number and start into the drawing thread's record when the game has handed a frame over.
/// Why:
///     The drawing thread runs separately and reads the game's `Now` resource at the hand-over,
///     from which it knows when the game was done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(main: MainWorld, d: Drawn): void {
///   const now = main.getResource(Now);
///   if (now) { d.f = now.frame; d.done = now.start + now.frame.game; }
/// }
/// ```
pub(super) fn take(main: Res<MainWorld>, mut d: ResMut<Drawn>) {
    if let Some(now) = main.get_resource::<Now>() {
        d.f = now.0;
        d.done = now.1 + Duration::from_secs_f32(now.0.game / 1000.0);
    }
}
/// What:
///     `draw_begins` starts the drawing thread's frame:
///     it asks the desktop for real time for the drawing thread,
///     records the hand-over moment,
///     closes the wait for the game and the hand-over legs and clears the orders sum.
/// Why:
///     The wait for the game ends when the game's half of the frame is done and the drawing thread takes over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawBegins(d: Drawn): void {
///   HANDED = micros(); d.leg(Leg.Game, d.done); d.leg(Leg.Hand, now()); d.orders = 0;
/// }
/// ```
pub(super) fn draw_begins(mut d: ResMut<Drawn>) {
    crate::realtime::i_am(crate::realtime::Who::Draw);
    HANDED.store(micros(), Relaxed);
    let done = d.done;
    d.leg(Leg::Game, done);
    d.leg(Leg::Hand, Instant::now());
    d.orders = 0.0;
}
/// What:
///     `wait_begins` closes the orders leg just before the card is given its work.
/// Why:
///     Writing down what the card is to do is its own leg of the gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitBegins(d: Drawn): void { d.leg(Leg.Orders, now()); }
/// ```
pub(super) fn wait_begins(mut d: ResMut<Drawn>) {
    d.leg(Leg::Orders, Instant::now());
}
/// What:
///     `wait_ends` closes the free-picture leg,
///     takes the legs collected since the last picture came free as the frame's gap and legs,
///     and records how long the sleeping thread woke late when it runs past the first picture.
/// Why:
///     A frame's time between two pictures is known when the card has freed the picture and the next one can be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitEnds(d: Drawn): void {
///   d.leg(Leg.Free, now());
///   const legs = take(d.legs);
///   if (d.runs) { d.f.gap = sum(legs); d.f.legs = legs; d.f.still = ...; }
///   d.runs = true;
/// }
/// ```
pub(super) fn wait_ends(mut d: ResMut<Drawn>) {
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
pub(super) fn give_early(_: ViewQuery<(), With<ScreenCamera>>, mut d: ResMut<Drawn>, watch: Option<ResMut<Watch>>, device: Res<RenderDevice>, mut all: ParamSet<(ResMut<PendingCommandBuffers>, FlushCommands)>) {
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
/// What:
///     `give` closes the orders leg right before the rest of the card's work is given.
/// Why:
///     The last touches are given later in the frame,
///     and the orders leg covers both giving steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function give(d: Drawn): void { d.leg(Leg.Orders, now()); }
/// ```
pub(super) fn give(mut d: ResMut<Drawn>) {
    d.leg(Leg::Orders, Instant::now());
}
/// What:
///     `draw_ends` closes the driver leg,
///     copies this frame's orders time,
///     adds the frame to the log,
///     asks the card watch to read its timestamps,
///     and notes when new programs were made for the card.
/// Why:
///     At the end of the render graph the frame's drawing work is done and the frame number is final.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawEnds(d: Drawn, watch: Watch | null, cache: PipelineCache): void {
///   d.leg(Leg.Driver, now()); d.f.orders = d.orders; log().add(d.f);
///   watch?.read(d.f.n); if (cache.waitingPipelines().hasNext()) note("new programs ...");
/// }
/// ```
pub(super) fn draw_ends(mut d: ResMut<Drawn>, watch: Option<ResMut<Watch>>, cache: Res<PipelineCache>, mut makes: Local<bool>) {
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
/// What:
///     `shown` closes the show leg,
///     the time between the card's work and the picture being shown.
/// Why:
///     Giving the finished picture to the screen is the last leg of the gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shown(d: Drawn): void { d.leg(Leg.Show, now()); }
/// ```
pub(super) fn shown(mut d: ResMut<Drawn>) {
    d.leg(Leg::Show, Instant::now());
}
/// Time stamps between the stages of what the graphics card does.
#[derive(Resource)]
pub struct Watch {
    /// The query set the card writes its stage time stamps into.
    set: wgpu::QuerySet,
    /// The buffer that holds the resolved time stamps of one frame.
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
/// What:
///     `STAMPS` is how many time stamps a frame may write at most,
///     counting the one at the very start.
/// Why:
///     The query set and buffer are made once with this fixed size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAMPS = 16;
/// ```
const STAMPS: u32 = 16;
/// What:
///     `impl Watch` makes the card's timestamp query set and buffers,
///     stamps a stage at a point in the card's commands,
///     and reads the resolved stamps back into the frame log.
/// Why:
///     The card's own times along its stages explain a late frame that the processor cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Watch {
///   export function create(device: RenderDevice, queue: RenderQueue): Watch | null;
///   export function stamp(w: Watch, e: CommandEncoder, s: Stage): void;
///   export function read(w: Watch, n: number): void;
/// }
/// ```
impl Watch {
    /// What:
    ///     `Watch::new` creates the timestamp query set and the copy buffers when the card supports timestamp queries inside encoders,
    ///     and returns none when it does not.
    /// Why:
    ///     Without the card's support no stage times can be read,
    ///     and the report says so instead of showing zeros.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(device: RenderDevice, queue: RenderQueue): Watch | null {
    ///   if (!supportsTimestamps(device)) return null;
    ///   return { set: ..., buffer: ..., back: [...], now: null, stamps: [], tick: ... };
    /// }
    /// ```
    pub(super) fn new(device: &RenderDevice, queue: &RenderQueue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            return None;
        }
        let d = device.wgpu_device();
        let buffer = |usage| return d.create_buffer(&wgpu::BufferDescriptor { label: Some("frame times"), size: STAMPS as u64 * 8, usage, mapped_at_creation: false });
        return Some(Watch {
            set: d.create_query_set(&wgpu::QuerySetDescriptor { label: Some("frame times"), ty: wgpu::QueryType::Timestamp, count: STAMPS }),
            buffer: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            back: (0..6).map(|_| return (buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ), Arc::default())).collect(),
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
    /// What:
    ///     `read` takes this frame's stages and asks the card to copy their time stamps back into a free buffer,
    ///     then sums each stage's ticks into milliseconds and gives them to the frame log.
    /// Why:
    ///     The card answers asynchronously,
    ///     so the copy is mapped on a callback and the buffer stays busy until it is done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(w: Watch, n: number): void {
    ///   const stamps = take(w.stamps); const i = w.now?.valueOf(); if (!stamps.length || i == null) return;
    ///   buffer.mapAsync(READ).then(bytes => log().card(n, at(0) * tick, sumStages(bytes, stamps, tick)));
    /// }
    /// ```
    fn read(&mut self, n: u32) {
        let stamps = std::mem::take(&mut self.stamps);
        let Some(i) = self.now.take().filter(|_| return !stamps.is_empty()) else { return };
        let (buffer, busy) = &self.back[i];
        busy.store(1, Relaxed);
        let (from, busy_flag, tick) = (buffer.clone(), busy.clone(), self.tick);
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            if r.is_ok() {
                if let Ok(bytes) = from.slice(..).get_mapped_range() {
                    let at = |index: usize| return u64::from_le_bytes(bytes[index * 8..index * 8 + 8].try_into().expect("a card timestamp is eight bytes"));
                    let mut sum = [0.0; STAGES.len() + 1];
                    for (k, s) in stamps.iter().enumerate() {
                        sum[*s as usize] += at(k + 1).saturating_sub(at(k)) as f32 * tick;
                    }
                    log().card(n, at(0) as f64 * tick as f64, sum);
                }
                from.unmap();
            }
            busy_flag.store(0, Relaxed);
        });
    }
}
/// What:
///     `watch_begins` clears the last frame's stages and picks a free result buffer for this frame.
/// Why:
///     A frame's time stamps must start empty,
///     and one of the six buffers has its busy flag at zero when it is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchBegins(w: Watch | null): void {
///   if (w) { w.stamps = []; w.now = w.back.findIndex(b => b.busy === 0); }
/// }
/// ```
pub(super) fn watch_begins(watch: Option<ResMut<Watch>>) {
    if let Some(mut w) = watch {
        w.stamps.clear();
        w.now = w.back.iter().position(|b| return b.1.load(Relaxed) == 0);
    }
}
/// What:
///     `watch_ends` writes the final time stamp of the frame,
///     resolves the query set into the frame buffer and copies it into the chosen result buffer.
/// Why:
///     The card's stamps are only readable after the commands that take them run,
///     so the resolve and copy are added at the end of the card's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchEnds(w: Watch | null, device: RenderDevice, all: PendingCommandBuffers): void {
///   if (!w || !w.now || !w.stamps.length) return;
///   // encode writeTimestamp, resolveQuerySet and copyBufferToBuffer, then push the encoder
/// }
/// ```
pub(super) fn watch_ends(watch: Option<Res<Watch>>, device: Res<RenderDevice>, mut all: ResMut<PendingCommandBuffers>) {
    let Some(w) = watch else { return };
    if let Some(i) = w.now.filter(|_| return !w.stamps.is_empty()) {
        let n = w.stamps.len() as u32;
        let mut e = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        e.write_timestamp(&w.set, n);
        e.resolve_query_set(&w.set, 0..n + 1, &w.buffer, 0);
        e.copy_buffer_to_buffer(&w.buffer, 0, &w.back[i].0, 0, (n as u64 + 1) * 8);
        all.push_encoder(e, "frame ends");
    }
}

/// What:
///     `world_begins` stamps the stage where the valley's things are drawn.
/// Why:
///     Everything a frame draws in the world starts with this stage of the card's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worldBegins(watch: Watch | null, ctx: RenderContext): void {
///   watch?.stamp(ctx.commandEncoder(), Stage.Things);
/// }
/// ```
pub(super) fn world_begins(_: ViewQuery<(), With<WorldCamera>>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    if let Some(mut w) = watch {
        w.stamp(ctx.command_encoder(), Stage::Things);
    }
}
/// What:
///     `glow_begins` stamps the stage where the glow of bright things is added.
/// Why:
///     The glow pass is its own stage of the card's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function glowBegins(watch: Watch | null, ctx: RenderContext): void {
///   watch?.stamp(ctx.commandEncoder(), Stage.Glow);
/// }
/// ```
pub(super) fn glow_begins(_: ViewQuery<(), With<WorldCamera>>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    if let Some(mut w) = watch {
        w.stamp(ctx.command_encoder(), Stage::Glow);
    }
}
