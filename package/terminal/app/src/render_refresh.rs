//! Render refresh path:
//!  converts engine snapshots into Slint properties,
//!  and skips a duplicate refresh for the scroll offset just rendered.

/// What:
///      `use std::cell::{Cell, RefCell};` imports a single-slot cell,
///      and a runtime-borrow-checked mutable cell.
///  Sibling `Mutex` is for cross-thread mutation.
/// Why:
///       the refresh path records one rendered scroll offset and mutably borrows the terminal engine.
use std::cell::{
    Cell,
    RefCell,
};
/// What:
///      `use std::rc::Rc;` imports single-thread reference counting.
/// Why:
///       callbacks and test seams share the engine and refresh clock through `Rc`.
use std::rc::Rc;
/// What:
///      `use std::sync::mpsc;` imports Rust's multi-producer single-consumer channel module.
/// Why:
///       the PTY refresh function drains queued `PtyEvent` values the reader thread sent.
use std::sync::mpsc;

/// What:
///      `use anyhow::Result;` imports `anyhow`'s one-parameter application error result alias.
/// Why:
///       refresh callbacks propagate resize,
///       scroll,
///       and snapshot errors through one user-facing channel.
use anyhow::Result;

/// What:
///      `use slint::{Color, SharedString, VecModel};` imports Slint runtime helpers.
/// Why:
///       snapshots become Slint colors,
///       shared strings,
///       and a model-backed cell list.
use slint::{
    Color,
    SharedString,
    VecModel,
};

/// What:
///      `use terminal_app::{...};` imports the library modules this refresh path reads.
/// Why:
///       the binary keeps rendering decisions here while engine and PTY types stay in the library.
use terminal_app::{
    engine::{
        TerminalEngine,
        ViewportGeometry,
    },
    pty::{
        PtyEvent,
        PtySession,
    },
    render::{
        Rgb,
        TerminalSnapshot,
    },
};

/// What:
///      `use crate::slint_generated::{AppWindow, TerminalCell};` imports the generated Slint window and cell struct.
/// Why:
///       the refresh path writes the generated window's properties and builds its cell values.
use crate::slint_generated::{
    AppWindow,
    TerminalCell,
};

/// What:
///      `fn color_from_rgb(rgb: Rgb) -> Color` converts this crate's color record into Slint's runtime color value.
/// Why:
///       Generated Slint structs expect `slint::Color` fields.
fn color_from_rgb(rgb: Rgb) -> Color {
    // What:     `Color::from_rgb_u8(...)` constructs a Slint color from 8-bit
    //           channels. `::` calls an associated function.
    // Why:      Both Ghostty and Slint use byte RGB for this path.
    return Color::from_rgb_u8(rgb.red, rgb.green, rgb.blue);
}

/// What:
///      `fn to_slint_cell(cell: &terminal_app::render::TerminalCell) -> TerminalCell`
///           borrows one engine cell and returns one generated Slint cell.
/// Why:
///       Keep generated-type construction in one place.
fn to_slint_cell(cell: &terminal_app::render::TerminalCell) -> TerminalCell {
    // What:     `TerminalCell { ... }` constructs the Slint-generated struct.
    //           `as i32` narrows `usize` indexes to Slint `int`; `.as_str().into()`
    //           converts owned `String` to `SharedString`.
    // Why:      Slint model values must use Slint's generated field types.
    return TerminalCell {
        row: cell.row as i32,
        col: cell.col as i32,
        text: SharedString::from(cell.text.as_str()),
        foreground: color_from_rgb(cell.foreground),
        background: color_from_rgb(cell.background),
        bold: cell.bold,
        italic: cell.italic,
        inverse: cell.inverse,
        underline: cell.underline,
    };
}

/// What:
///      `fn apply_snapshot(app: &AppWindow, snapshot: TerminalSnapshot)` borrows
///           the Slint window and consumes one owned engine snapshot.
/// Why:
///       One function updates every UI property derived from a render frame.
pub(crate) fn apply_snapshot(
    app: &AppWindow,
    snapshot: TerminalSnapshot,
) {
    // What:     `let cells: Vec<TerminalCell> = ...collect()` maps engine cells to
    //           generated Slint cells and gathers them into a vector.
    // Why:      Slint array properties are backed by Rust models.
    let cells: Vec<TerminalCell> = snapshot.cells.iter().map(to_slint_cell).collect();
    // What:     `Rc::new(VecModel::from(cells)).into()` wraps the vector in a Slint
    //           model. `Rc` is required by Slint's `ModelRc` conversion.
    // Why:      Generated setters expect model-backed arrays, not raw `Vec`s.
    app.set_cells(Rc::new(VecModel::from(cells)).into());
    app.set_total_rows(snapshot.total_rows as i32);
    app.set_scrollback_rows(snapshot.scrollback_rows as i32);
    app.set_viewport_rows(snapshot.viewport_rows as i32);
    app.set_viewport_cols(snapshot.viewport_cols as i32);
    app.set_whole_row_offset(snapshot.whole_row_offset as i32);
    app.set_content_height(snapshot.total_rows as f32 * snapshot.cell_height_px);
    // What:     `format!(...)` builds a status string with row, pixel, and title
    //           data. The title falls back to a demo label when no OSC title exists.
    // Why:      The prototype visibly documents the row/fraction bridge.
    let status = format!(
        "libghostty-vt  {}x{}  scrollback={}  row={}  fractional={:.1}px  {}",
        snapshot.viewport_cols,
        snapshot.viewport_rows,
        snapshot.scrollback_rows,
        snapshot.whole_row_offset,
        snapshot.fractional_px,
        if snapshot.title.is_empty() {
            "interactive PTY shell"
        } else {
            snapshot.title.as_str()
        },
    );
    app.set_status(SharedString::from(status.as_str()));
}

/// What:
///      `const SCROLL_MATCH_EPSILON_PX: f32 = 0.01;` is the pixel tolerance,
///      used to treat a scroll notification as the offset just rendered.
/// Why:
///      Slint's Length round trip can differ by less than a hundredth of a pixel,
///      while a real user scroll moves farther than this.
const SCROLL_MATCH_EPSILON_PX: f32 = 0.01;

/// What:
///      `struct RefreshClock` remembers the pixel offset of the last rendered frame.
/// Why:
///      a programmatic `set_scroll_y` emits `scroll-changed` for an offset already rendered,
///      and skipping that repeat prevents a second full snapshot and model rebuild.
pub(crate) struct RefreshClock {
    /// What:
    ///      `last_rendered_pixel_scroll: Cell<Option<f32>>` stores the last offset.
    /// Why:
    ///      `Cell` allows updating the offset from shared callback closures.
    last_rendered_pixel_scroll: Cell<Option<f32>>,
}

/// What:
///      `impl RefreshClock` provides construction and offset comparisons.
/// Why:
///      both scroll and PTY refresh paths share one remembered render offset.
impl RefreshClock {
    /// What:
    ///      `fn new() -> Self` builds a clock with no rendered offset yet.
    /// Why:
    ///      the first refresh must render rather than match a missing offset.
    pub(crate) fn new() -> Self {
        return Self {
            last_rendered_pixel_scroll: Cell::new(None),
        };
    }

    /// What:
    ///      `fn already_rendered(&self, pixel_scroll: f32) -> bool` checks a pixel offset,
    ///           returning whether it matches the last rendered offset within tolerance.
    /// Why:
    ///      `set_scroll_y` triggers `scroll-changed` for the value just rendered;
    ///      skipping it keeps one change to one rebuild.
    fn already_rendered(
        &self,
        pixel_scroll: f32,
    ) -> bool {
        // What:     `let Some(last) = self.last_rendered_pixel_scroll.get() else { ... };`
        //           extracts the stored offset or returns early when none exists.
        // Why:      no recorded frame means this is the first render.
        let Some(last) = self.last_rendered_pixel_scroll.get() else {
            return false;
        };
        return (last - pixel_scroll).abs() <= SCROLL_MATCH_EPSILON_PX;
    }

    /// What:
    ///      `fn record(&self, pixel_scroll: f32)` remembers the offset just rendered.
    /// Why:
    ///      a later programmatic scroll notification can be compared with this value.
    pub(crate) fn record(
        &self,
        pixel_scroll: f32,
    ) {
        self.last_rendered_pixel_scroll.set(Some(pixel_scroll));
    }
}

/// What:
///      `fn refresh_from_scroll(...) -> Result<()>` handles one Slint pixel-scroll notification,
///  returning `anyhow::Error` on failure.
/// Why:
///       It keeps callback bodies short and testable by inspection.
pub(crate) fn refresh_from_scroll(
    app: &AppWindow,
    engine_cell: &Rc<RefCell<TerminalEngine>>,
    pixel_scroll: f32,
    clock: &RefreshClock,
) -> Result<()> {
    let mut render = apply_snapshot;
    return refresh_from_scroll_with(app, engine_cell, pixel_scroll, clock, &mut render);
}

/// What:
///      `fn refresh_from_scroll_with(...)` is the scroll refresh with an injectable render step.
/// Why:
///      tests count how many snapshots reach the window without changing production rendering.
pub(crate) fn refresh_from_scroll_with<R>(
    app: &AppWindow,
    engine_cell: &Rc<RefCell<TerminalEngine>>,
    pixel_scroll: f32,
    clock: &RefreshClock,
    render: &mut R,
) -> Result<()>
where
    R: FnMut(&AppWindow, TerminalSnapshot),
{
    // What:     `if clock.already_rendered(pixel_scroll) { return Ok(()); }` stops a
    //           notification for the offset already rendered.
    // Why:      programmatic scroll updates otherwise rebuild the whole cell model twice.
    if clock.already_rendered(pixel_scroll) {
        return Ok(());
    }
    // What:     `engine_cell.borrow_mut()` takes a checked mutable borrow from `RefCell`.
    // Why:      The shared `Rc` engine can still be mutated inside callbacks. The cell
    //           parameter carries the container name so the borrow keeps `engine`.
    let mut engine = engine_cell.borrow_mut();
    // What:     `let mapping = engine.set_pixel_scroll(pixel_scroll)?` maps Slint
    //           pixels and scrolls Ghostty's whole-row viewport.
    // Why:      This is the bridge required by the prototype.
    let mapping = engine.set_pixel_scroll(pixel_scroll)?;
    // What:     `let snapshot = engine.snapshot(mapping)?` extracts visible cells.
    // Why:      Slint redraws from owned snapshot data.
    let snapshot = engine.snapshot(mapping)?;
    // What:     `drop(engine)` releases the `RefCell` mutable borrow before setting
    //           UI properties that could trigger callbacks.
    // Why:      Avoid nested mutable borrows if Slint emits another notification.
    drop(engine);
    clock.record(pixel_scroll);
    render(app, snapshot);
    return Ok(());
}

/// What:
///      `fn refresh_from_resize(...) -> Result<()>` handles Slint
///           viewport-size and cell-metric notifications through `anyhow`.
/// Why:
///       Resize support must use the same measured font metrics that Slint uses
///           for cell placement.
pub(crate) fn refresh_from_resize(
    app: &AppWindow,
    engine_cell: &Rc<RefCell<TerminalEngine>>,
    pty: &Rc<RefCell<PtySession>>,
    width_px: f32,
    height_px: f32,
    cell_width_px: f32,
    cell_height_px: f32,
    clock: &RefreshClock,
) -> Result<()> {
    let geometry =
        ViewportGeometry::from_pixels(width_px, height_px, cell_width_px, cell_height_px);
    let mut engine = engine_cell.borrow_mut();
    engine.resize(geometry)?;
    pty.borrow().resize(geometry)?;
    let pixel_scroll = 0.0 - app.get_scroll_y();
    let mapping = engine.set_pixel_scroll(pixel_scroll)?;
    let snapshot = engine.snapshot(mapping)?;
    drop(engine);
    clock.record(pixel_scroll);
    apply_snapshot(app, snapshot);
    return Ok(());
}

/// What:
///      `fn refresh_from_pty_events(...) -> Result<()>` drains PTY reader
///           events and refreshes the Slint model through `anyhow`.
/// Why:
///       The background reader cannot touch `TerminalEngine`,
///  so the UI thread feeds Ghostty from this timer callback.
pub(crate) fn refresh_from_pty_events(
    app: &AppWindow,
    engine_cell: &Rc<RefCell<TerminalEngine>>,
    receiver: &mpsc::Receiver<PtyEvent>,
    clock: &RefreshClock,
) -> Result<()> {
    let mut render = apply_snapshot;
    return refresh_from_pty_events_with(app, engine_cell, receiver, clock, &mut render);
}

/// What:
///      `fn refresh_from_pty_events_with(...)` is the PTY refresh with an injectable render step.
/// Why:
///      tests count how many snapshots reach the window without changing production rendering.
pub(crate) fn refresh_from_pty_events_with<R>(
    app: &AppWindow,
    engine_cell: &Rc<RefCell<TerminalEngine>>,
    receiver: &mpsc::Receiver<PtyEvent>,
    clock: &RefreshClock,
    render: &mut R,
) -> Result<()>
where
    R: FnMut(&AppWindow, TerminalSnapshot),
{
    // What:     `let mut engine = engine_cell.borrow_mut()` takes a checked mutable
    //           borrow of the UI-thread terminal engine. The cell parameter carries the
    //           container name so the borrow keeps the plain `engine` name.
    // Why:      Feeding PTY bytes mutates Ghostty state and render state.
    let mut engine = engine_cell.borrow_mut();
    // What:     `let was_at_bottom = engine.is_at_bottom()?` records whether the
    //           viewport followed the bottom before this tick's PTY output.
    // Why:      Only a bottom-following viewport should be moved to the new bottom.
    let was_at_bottom = engine.is_at_bottom()?;
    // What:     `let mut saw_output = false` tracks whether any bytes arrived.
    // Why:      EOF or error events update status but do not require a snapshot.
    let mut saw_output = false;
    // What:     `let mut reader_message = None` stores the latest reader status.
    // Why:      The status line can show PTY closure or read failure after draining.
    let mut reader_message = None;
    // What:     `for event in receiver.try_iter()` drains all queued PTY events without
    //           blocking the Slint event loop.
    // Why:      One timer tick should coalesce bursts into one render refresh.
    for event in receiver.try_iter() {
        // What:     `match event` branches on output vs reader lifecycle messages.
        // Why:      Output feeds Ghostty; stopped messages update the UI status.
        match event {
            // What:     `PtyEvent::Output(bytes)` moves an owned PTY byte chunk.
            // Why:      Ghostty parses exactly these bytes as terminal output.
            PtyEvent::Output(bytes) => {
                engine.feed(bytes.as_slice())?;
                saw_output = true;
            }
            // What:     `PtyEvent::ReaderStopped(message)` moves a reader status string.
            // Why:      The terminal can tell the user when the shell exits or reading fails.
            PtyEvent::ReaderStopped(message) => {
                reader_message = Some(message);
            }
        }
    }
    // What:     `if !saw_output { ... }` handles ticks with only lifecycle events.
    // Why:      Avoid redundant render extraction when no terminal bytes arrived.
    if !saw_output {
        drop(engine);
        if let Some(message) = reader_message {
            app.set_status(SharedString::from(message.as_str()));
        }
        return Ok(());
    }
    // What:     `let pixel_scroll = if was_at_bottom { ... } else { ... }` computes
    //           the offset to render: the new bottom for a bottom-following view or
    //           Slint's current offset for a user reading history.
    // Why:      New terminal output should follow the prompt only when the user was
    //           already at the prompt.
    let pixel_scroll = if was_at_bottom {
        // What:     `engine.bottom_pixel_scroll()?` computes the pixel offset for the
        //           active bottom viewport with the engine's stored cell height.
        // Why:      New terminal output should keep the prompt visible, and the
        //           engine divides pixel scrolls by that same stored height.
        engine.bottom_pixel_scroll()?
    } else {
        // What:     `0.0 - app.get_scroll_y()` converts Slint's Flickable content-y
        //           into the positive pixel offset used by the engine.
        // Why:      Keeping the current offset leaves the read rows in place.
        0.0 - app.get_scroll_y()
    };
    // What:     `engine.set_pixel_scroll(pixel_scroll)?` syncs Ghostty's whole-row
    //           viewport to the chosen offset.
    // Why:      Slint and Ghostty must agree before rendering the snapshot.
    let mapping = engine.set_pixel_scroll(pixel_scroll)?;
    // What:     `engine.snapshot(mapping)?` extracts visible cells after all PTY output.
    // Why:      One snapshot per timer tick keeps output bursts efficient.
    let snapshot = engine.snapshot(mapping)?;
    // What:     `drop(engine)` releases the mutable engine borrow before UI property sets.
    // Why:      Slint setters may trigger callbacks that need the engine again.
    drop(engine);
    // What:     `clock.record(pixel_scroll)` remembers the offset this frame rendered.
    // Why:      the `set_scroll_y` below emits `scroll-changed` for this same offset,
    //           and the scroll callback must skip that duplicate rebuild.
    clock.record(pixel_scroll);
    // What:     `render(app, snapshot)` updates all render properties.
    // Why:      Slint redraws from the owned cell model.
    render(app, snapshot);
    // What:     `if was_at_bottom { app.set_scroll_y(0.0 - pixel_scroll); }` moves
    //           Slint's Flickable to bottom only for a bottom-following view.
    // Why:      The prompt should stay visible as the shell produces output, while
    //           a reader's history offset stays where it is.
    if was_at_bottom {
        app.set_scroll_y(0.0 - pixel_scroll);
    }
    // What:     `if let Some(message) = reader_message { ... }` applies lifecycle status
    //           after rendering, if one arrived in the same tick.
    // Why:      Shell-exit text should not be overwritten by `apply_snapshot`.
    if let Some(message) = reader_message {
        app.set_status(SharedString::from(message.as_str()));
    }
    // What:     `Ok(())` returns success.
    // Why:      All ready PTY events were handled.
    return Ok(());
}
