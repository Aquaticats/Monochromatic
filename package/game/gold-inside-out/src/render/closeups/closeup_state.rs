//! The state of every large picture on the card.
//!
//! What:
//!     The marker resources `AtOnce` and `NoCloseups`,
//!     the per-picture record `One`,
//!     the layer place `Spot` and layer contents `Sheet`,
//!     the `Closeups` resource with its place allocator and shader codes,
//!     the drawing counter and `say` summary.
//! Why:
//!     The frame system and the render-card upload read and write one shared record
//!     of which large pictures exist and where they sit on the layers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Closeups { views: One[]; layers: Sheet[]; ... }
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     `SIDE` and `first` from `picture_grid`,
///     `bytes` from `picture_memory`,
///     `Bench` from `background_painting`,
///     and the Bevy resource and handle types.
/// Why:
///     The layer count starts from `first(PICTURES.len())`,
///     the place allocator compares sides with `SIDE`,
///     and the summary divides the layer count by the byte size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SIDE, first } from './picture_grid';
/// import { bytes } from './picture_memory';
/// import type { Bench } from './background_painting';
/// ```
use super::*;

/// Draw every picture that is seen before the frame goes on,
/// for films and for tests.
#[derive(Resource)]
pub struct AtOnce;
/// The small pictures are enough.
#[derive(Resource)]
pub struct NoCloseups;

/// What:
///     `One` is the state of one picture slot in `Closeups::views`:
///     how much it is wanted,
///     whether it is seen,
///     what side length it needs and has,
///     whether a drawing is under way,
///     where it sits and how much it shows.
/// Why:
///     The allocator and the frame system keep all per-picture values in one parallel array indexed by picture number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type One = {
///   want: number; seen: boolean; need: number; side: number; making: boolean;
///   at: Spot | undefined; shows: number; slab: Vec2;
/// };
/// ```
#[derive(Clone, Copy, Default)]
pub(super) struct One {
    /// How much a large picture of this side would show.
    /// Fades while the side is out of sight.
    pub(super) want: f32,
    /// What:
    ///     `seen` is true when this view is one of the three nearest views of a plane in sight this frame.
    /// Why:
    ///     A picture that is seen is kept even when its space is wanted by another picture.
    pub(super) seen: bool,
    /// Side of the picture that is needed,
    /// and of the one that is there.
    pub(super) need: usize,
    /// What:
    ///     `side` is the side length of the picture that is on the card,
    ///     or zero when none is there.
    /// Why:
    ///     The frame system compares it with `need` to decide whether a larger one must be drawn.
    pub(super) side: usize,
    /// What:
    ///     `making` is true while a background job is drawing this picture.
    /// Why:
    ///     A view is queued only once until its drawing returns.
    pub(super) making: bool,
    /// What:
    ///     `at` is where this picture sits on a layer,
    ///     or `None` while it has no place.
    /// Why:
    ///     Clearing this picture's place and encoding it for the shader both start from this record.
    pub(super) at: Option<Spot>,
    /// How much of it shows already,
    /// 0 to 1.
    pub(super) shows: f32,
    /// What:
    ///     `slab` holds the smallest and largest depth values of the picture's non-empty surface points.
    /// Why:
    ///     The shader needs its back and front to shade the picture in depth.
    pub(super) slab: Vec2,
}
/// A layer,
/// or a quarter of one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Spot {
    /// What:
    ///     `layer` is the index of the texture layer this place is on.
    /// Why:
    ///     The upload and the shader address the layer by this number.
    pub(super) layer: usize,
    /// What:
    ///     `quarter` is the index of the quarter of a half-size layer,
    ///     or `None` when the whole layer is used.
    /// Why:
    ///     Four small pictures share one layer,
    ///     and each one must write its own corner.
    pub(super) quarter: Option<usize>,
}
/// What is on a layer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Sheet {
    /// One whole layer.
    Whole(/** The picture number that fills the layer or `None` while empty. */Option<usize>),
    /// A layer split into four quarters.
    Four(/** The picture number in each of the four quarters or `None`. */[Option<usize>; 4]),
}
/// What:
///     `Closeups` is the Bevy resource that owns the large-picture textures and shader table,
///     the per-picture states and the layer contents,
///     and the background drawing queue.
/// Why:
///     The frame system,
///     the render-card upload and the cleanup all share one record of the pictures
///     so that places,
///     textures and shader codes stay in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Closeups {
///   colour: Handle<Image>; faces: Handle<Image>; glow: Handle<Image>; depth: Handle<Image>;
///   table: Handle<ShaderBuffer>; views: One[]; layers: Sheet[]; asked: number; threads: number;
///   bench: Arc<Bench>;
/// }
/// ```
#[derive(Resource)]
pub struct Closeups {
    /// What:
    ///     `colour` is the texture holding every colour mip level of every picture on the layers.
    /// Why:
    ///     The sprite shader samples the large picture colour from it.
    pub(super) colour: Handle<Image>,
    /// What:
    ///     `faces` is the texture holding every surface orientation mip level.
    /// Why:
    ///     The sprite shader uses it to light the large picture.
    pub(super) faces: Handle<Image>,
    /// What:
    ///     `glow` is the texture holding every surface glow mip level.
    /// Why:
    ///     The sprite shader adds glow from it.
    pub(super) glow: Handle<Image>,
    /// What:
    ///     `depth` is the texture holding every surface depth mip level.
    /// Why:
    ///     The sprite shader uses it for depth shading and to match the large picture to the small one.
    pub(super) depth: Handle<Image>,
    /// What:
    ///     `table` is the shader storage buffer with one encoded `UVec2` per picture.
    /// Why:
    ///     The shader reads each picture's layer,
    ///     quarter,
    ///     show amount and depth bounds from this buffer.
    pub(super) table: Handle<ShaderBuffer>,
    /// What:
    ///     `views` is one `One` record per picture in the picture table,
    ///     in picture number order.
    /// Why:
    ///     The frame system indexes it by picture number to update and query each view.
    pub(super) views: Vec<One>,
    /// None as long as there are no large pictures.
    pub(super) layers: Vec<Sheet>,
    /// How wide the game was when room for them was last looked for.
    pub(super) asked: u32,
    /// What:
    ///     `threads` is how many background threads draw large pictures for this run.
    /// Why:
    ///     The frame system queues no more than this many drawings at once,
    ///     and it is zero when pictures are drawn all at once or none are drawn.
    pub(super) threads: usize,
    /// What:
    ///     `bench` is the shared queue and finished list of the background drawing threads.
    /// Why:
    ///     The frame system queues jobs and drains finished pictures through this handle,
    ///     and dropping the last handle stops the threads.
    pub(super) bench: Arc<Bench>,
}
/// What:
///     `impl Default for Closeups` creates the resource with one empty `One` per picture,
///     no layers yet,
///     no threads and a default queue.
/// Why:
///     Bevy inserts the resource before the first frame and before any textures exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('Closeups default', () => { ... });
/// ```
impl Default for Closeups {
    /// What:
    ///     `fn default` builds an empty `Closeups` whose `views` list has one default `One` per picture in the table.
    /// Why:
    ///     Bevy needs the resource at startup before the window size and the card memory are known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultCloseups(): Closeups {
    ///   return new Closeups(undefined, ..., Array.from({ length: first(PICTURES.length) }, () => defaultOne()));
    /// }
    /// ```
    fn default() -> Self {
        let views = vec![One::default(); first(PICTURES.len())];
        return Closeups { colour: default(), faces: default(), glow: default(), depth: default(), table: default(), views, layers: Vec::new(), asked: 0, threads: 0, bench: default() }
    }
}
/// What:
///     `impl Closeups` holds the place allocator,
///     the layer bookkeeping and the shader code encoding for the large pictures.
/// Why:
///     Choosing a place and updating the layers must agree on which quarters are free and which picture uses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Closeups {
///   spot(side: number, want: number): Spot | undefined;
///   clear(v: number): void;
///   put(view: number, side: number, at: Spot): void;
///   static code(v: One): UVec2;
///   static missing(v: One): boolean;
/// }
/// ```
impl Closeups {
    /// The place for a picture of this size that shows this much:
    /// an empty one,
    /// or one whose picture shows much less.
    pub(super) fn spot(&self, side: usize, want: f32) -> Option<Spot> {
        let free = |slot: Option<usize>| match slot {
            None => return Some(-1.0),
            Some(taken) => return (!self.views[taken].seen && self.views[taken].want < want * 0.5).then_some(self.views[taken].want),
        };
        let whole = |layer: usize| return Spot { layer, quarter: None };
        let mut best: Option<(f32, Spot)> = None;
        let mut offer = |least: Option<f32>, at: Spot| {
            if let Some(w) = least
                && best.is_none_or(|b| return w < b.0)
            {
                best = Some((w, at));
            }
        };
        for (l, sheet) in self.layers.iter().enumerate() {
            match *sheet {
                Sheet::Whole(v) => offer(free(v), whole(l)),
                // All four have to go for a large one.
                Sheet::Four(four) if side == SIDE => offer(four.into_iter().map(free).try_fold(-1.0f32, |a, b| return Some(a.max(b?))), whole(l)),
                Sheet::Four(four) => {
                    for (q, v) in four.into_iter().enumerate() {
                        // Rather a gap here than an empty layer.
                        offer(free(v).map(|w| if v.is_none() { return -2.0 } else { return w }), Spot { layer: l, quarter: Some(q) });
                    }
                }
            }
        }
        return best.map(|(_, at)| if side == SIDE || at.quarter.is_some() { return at } else { return Spot { quarter: Some(0), ..at } })
    }
    /// What:
    ///     `fn clear` takes picture `v` off its layer and resets its shown amount and side,
    ///     turning a layer whose four quarters all became empty back into an empty whole layer.
    /// Why:
    ///     Replacing a picture must release its old place and keep the layer list compact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function clear(c: Closeups, v: number): void {
    ///   const at = c.views[v].at; if (!at) return;
    ///   c.views[v].shows = 0; c.views[v].side = 0;
    ///   // empty the whole layer or the quarter and collapse an all-empty Four into a Whole
    /// }
    /// ```
    fn clear(&mut self, v: usize) {
        let Some(at) = self.views[v].at.take() else { return };
        (self.views[v].shows, self.views[v].side) = (0.0, 0);
        match (&mut self.layers[at.layer], at.quarter) {
            (Sheet::Four(four), Some(q)) => four[q] = None,
            (sheet, _) => *sheet = Sheet::Whole(None),
        }
        if self.layers[at.layer] == Sheet::Four([None; 4]) {
            self.layers[at.layer] = Sheet::Whole(None);
        }
    }
    /// Put a new picture there;
    /// what was there goes.
    pub(super) fn put(&mut self, view: usize, side: usize, at: Spot) {
        let shows = if self.views[view].at.is_some() { self.views[view].shows } else { 0.0 };
        self.clear(view);
        let old: Vec<usize> = match (self.layers[at.layer], at.quarter) {
            (Sheet::Whole(v), _) => v.into_iter().collect(),
            (Sheet::Four(four), Some(q)) => four[q].into_iter().collect(),
            (Sheet::Four(four), None) => four.into_iter().flatten().collect(),
        };
        for v in old {
            self.clear(v);
        }
        let sheet = &mut self.layers[at.layer];
        match at.quarter {
            None => *sheet = Sheet::Whole(Some(view)),
            Some(q) => {
                let mut four = if let Sheet::Four(f) = *sheet { f } else { [None; 4] };
                four[q] = Some(view);
                *sheet = Sheet::Four(four);
            }
        }
        let v = &mut self.views[view];
        (v.at, v.side, v.shows) = (Some(at), side, shows);
        COUNT[1].fetch_add(1, Relaxed);
    }
    /// For the shader:
    /// one more than the layer,
    /// one more than the quarter from bit 9 on,
    /// and how much shows from bit 16 on.
    /// Then its back and front.
    pub(super) fn code(v: &One) -> UVec2 {
        let deep = |z: f32| return ((z.clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u32;
        return v.at.map_or(UVec2::ZERO, |s| return UVec2::new((s.layer as u32 + 1) | s.quarter.map_or(0, |q| return q as u32 + 1) << 9 | ((v.shows * 255.0) as u32) << 16, deep(v.slab.x) | deep(v.slab.y) << 16))
    }
    /// What:
    ///     `fn missing` returns true when picture `v` needs a larger side than the one it has
    ///     and no background drawing for it is under way.
    /// Why:
    ///     The frame system queues a drawing only for a view that is missing its needed size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function missing(v: One): boolean {
    ///   return v.need > v.side && !v.making;
    /// }
    /// ```
    pub(super) fn missing(v: &One) -> bool {
        return v.need > v.side && !v.making
    }
}
/// What:
///     `impl Drop for Closeups` sets the stop flag of the drawing queue and wakes every background thread.
/// Why:
///     Dropping the resource must end the worker loops instead of leaving them waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropCloseups(c: Closeups): void {
///   c.bench.jobs.lock().stop = true;
///   c.bench.more.notifyAll();
/// }
/// ```
impl Drop for Closeups {
    /// What:
    ///     `fn drop` marks the shared job queue as stopped and notifies all waiting drawing threads.
    /// Why:
    ///     The worker loops only check the stop flag after being woken from the condition variable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// c.bench.jobs.lock().stop = true;
    /// c.bench.more.notifyAll();
    /// ```
    fn drop(&mut self) {
        self.bench.jobs.lock().expect("the close-up job queue lock is only held while marking it stopped").1 = true;
        self.bench.more.notify_all();
    }
}

/// For the lines at the end:
/// how many layers there are,
/// and how many pictures were drawn.
pub(super) static COUNT: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// What:
///     `fn say` returns the one-line summary of the close-up feature:
///     `"no larger pictures up close"` when no layer was made,
///     otherwise the number of drawn pictures and the megabytes the layers take.
/// Why:
///     The end-of-game lines tell the player how much the close-ups cost and did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function say(): string {
///   const [room, made] = COUNT;
///   return room === 0 ? 'no larger pictures up close' : `${made} larger pictures drawn for up close (${Math.floor(room * bytes() / 1_000_000)} MB)`;
/// }
/// ```
pub fn say() -> String {
    let [room, made] = [0, 1].map(|i| return COUNT[i].load(Relaxed));
    if room == 0 { return "no larger pictures up close".into() } else { return format!("{made} larger pictures drawn for up close ({} MB)", room * bytes() / 1_000_000) }
}
