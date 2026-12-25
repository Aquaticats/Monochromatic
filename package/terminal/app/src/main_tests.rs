// What:     Unit tests for the Slint wiring in `main.rs`, pulled in by
//           `#[cfg(test)] #[path = "main_tests.rs"] mod tests;`.
// Why:      The window callbacks and PTY refresh bridge live in the binary.
//           The software renderer lets the real `AppWindow` run without a display.

// What:     `use std::cell::RefCell;` imports the runtime-checked mutable cell.
// Why:      The test records viewport callbacks behind a shared reference.
use std::cell::RefCell;
// What:     `use std::rc::Rc;` imports the single-thread reference-counted pointer.
// Why:      Slint callbacks own their closures and need a shared event log.
use std::rc::Rc;
// What:     `use std::sync::mpsc;` imports the channel module.
// Why:      `refresh_from_pty_events` takes the same receiver the reader thread uses.
use std::sync::mpsc;
// What:     `use std::time::Duration;` imports a time span for the platform signature.
// Why:      Slint's default platform clock returns a duration.
use std::time::Duration;

// What:     `use slint::platform::software_renderer::{...};` imports the
//           in-memory window and its buffer mode.
// Why:      The tests draw the real window without an X or Wayland display.
use slint::platform::software_renderer::{
    MinimalSoftwareWindow,
    RepaintBufferType,
};
// What:     `use slint::platform::{Platform, WindowAdapter};` imports the
//           platform trait and its window adapter interface.
// Why:      The test installs one platform per test thread.
use slint::platform::{
    Platform,
    WindowAdapter,
};
// What:     `use slint::{ComponentHandle, PlatformError, Rgb8Pixel};` imports
//           the component traits, platform error type and software pixel.
// Why:      Building, sizing and drawing the generated window needs them.
use slint::{
    ComponentHandle,
    PlatformError,
    Rgb8Pixel,
};

// What:     `use super::{AppWindow, refresh_from_pty_events};` imports the
//           generated window and the PTY refresh bridge from `main.rs`.
// Why:      These are the units under test.
use super::{
    AppWindow,
    RefreshClock,
    refresh_from_pty_events,
};
use crate::render_refresh::{
    apply_snapshot,
    refresh_from_pty_events_with,
    refresh_from_scroll_with,
};
// What:     `use terminal_app::engine::{TerminalEngine, ViewportGeometry};`
//           imports the terminal engine and geometry record from the library.
// Why:      The tests build an engine beside the window and feed it PTY output.
use terminal_app::engine::{
    TerminalEngine,
    ViewportGeometry,
};
// What:     `use terminal_app::pty::PtyEvent;` imports the PTY event enum.
// Why:      The refresh bridge reads these events from the channel.
use terminal_app::pty::PtyEvent;
// What:     `use terminal_app::scroll::{...};` imports the default cell metrics.
// Why:      The tests use the package's default cell size instead of a magic number.
use terminal_app::scroll::{
    DEFAULT_CELL_HEIGHT_PX,
    DEFAULT_CELL_WIDTH_PX,
};

/// What:
///      `struct SoftwarePlatform` is the test platform with one shared software window.
/// Why:
///      Slint requires a platform to create the generated `AppWindow`.
struct SoftwarePlatform {
    // What:     `window: Rc<MinimalSoftwareWindow>` is the shared in-memory window.
    // Why:      Both the platform and the test hold it.
    window: Rc<MinimalSoftwareWindow>,
}

/// What:
///      `impl Platform for SoftwarePlatform` gives Slint its software window.
/// Why:
///      The trait is the hook Slint calls when `AppWindow::new()` runs.
impl Platform for SoftwarePlatform {
    /// What:
    ///      `fn create_window_adapter` returns a clone of the shared window adapter.
    /// Why:
    ///      The generated window draws into the in-memory window.
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        // What:     `return Ok(self.window.clone());` clones the counted pointer
        //           and wraps it in the success result.
        // Why:      Cloning an `Rc` shares the same window.
        return Ok(self.window.clone());
    }

    /// What:
    ///      `fn duration_since_start` returns a fixed zero duration.
    /// Why:
    ///      These tests do not depend on animations or timers.
    fn duration_since_start(&self) -> Duration {
        // What:     `return Duration::ZERO;` returns the zero span.
        // Why:      A still clock makes layout results independent of build speed.
        return Duration::ZERO;
    }
}

/// What:
///      `fn window_with_app(...)` installs the software platform,
///      builds the window and sizes it to the requested logical pixels.
/// Why:
///      Each test thread installs its own platform and starts with a fresh window.
fn window_with_app(
    width: f32,
    height: f32,
) -> (AppWindow, Rc<MinimalSoftwareWindow>) {
    // What:     `let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);`
    //           allocates the in-memory window.
    // Why:      A fresh buffer per frame avoids leftover pixels.
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    // What:     `slint::platform::set_platform(...)` installs the test platform
    //           on this test thread.
    // Why:      `AppWindow::new()` needs a platform before it creates a window.
    slint::platform::set_platform(Box::new(SoftwarePlatform {
        window: window.clone(),
    }))
    .expect("no platform is installed yet on this thread");
    // What:     `let app = AppWindow::new().expect(...)` builds the generated window.
    // Why:      Every test drives the real markup.
    let app = AppWindow::new().expect("the window builds on the software renderer");
    // What:     `u32::try_from(...).unwrap_or(1)` converts a test size to Slint's
    //           physical pixel type with a harmless fallback.
    // Why:      `PhysicalSize` takes `u32`, while the helper takes `f32`.
    let width_px = u32::try_from(width as u64).unwrap_or(1);
    let height_px = u32::try_from(height as u64).unwrap_or(1);
    // What:     `app.window().set_size(...)` sizes the window before showing it.
    // Why:      Layout must see the same size the test will draw.
    app.window()
        .set_size(slint::PhysicalSize::new(width_px, height_px));
    // What:     `app.show()` asks the platform to show the window.
    // Why:      Layout and timers run only after the window is shown.
    app.show().expect("the window shows");
    // What:     `return (app, window);` hands both the component and its adapter back.
    // Why:      The tests draw frames through the adapter.
    return (app, window);
}

/// What:
///      `fn settle_layout(...)` draws the window twice so pending layout and property callbacks have run.
/// Why:
///      Slint computes layout during a render pass.
fn settle_layout(
    window: &MinimalSoftwareWindow,
    width: usize,
    height: usize,
) {
    // What:     `let mut pixels = vec![...; width * height];` allocates a scratch
    //           pixel buffer for the renderer.
    // Why:      The software renderer writes into this buffer.
    let mut pixels = vec![Rgb8Pixel::default(); width * height];
    // What:     `for _ in 0..2 { ... }` draws two passes.
    // Why:      The first pass builds lazy layout state and the second settles it.
    for _ in 0..2 {
        // What:     `slint::platform::update_timers_and_animations();` flushes
        //           pending timers and property effects.
        // Why:      Layout callbacks run through Slint's event processing.
        slint::platform::update_timers_and_animations();
        // What:     `window.request_redraw();` marks a frame due.
        // Why:      `draw_if_needed` skips a window that is not marked.
        window.request_redraw();
        // What:     `window.draw_if_needed(...)` renders the frame into `pixels`.
        // Why:      Rendering runs the layout pass that computes derived properties.
        window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width);
        });
    }
}

#[test]
fn pty_output_keeps_a_history_viewport() -> anyhow::Result<()> {
    // What:     `let (app, window) = window_with_app(...)` builds a 240 by 104
    //           window whose 32 px header leaves 72 px for four 18 px rows.
    // Why:      The viewport geometry and window height must agree for the bottom clamp.
    let (app, window) = window_with_app(240.0, 32.0 + 4.0 * DEFAULT_CELL_HEIGHT_PX);
    // What:     `let geometry = ViewportGeometry { ... }` describes the engine grid.
    // Why:      The engine starts at four rows and twelve columns.
    let geometry = ViewportGeometry {
        cols: 12,
        rows: 4,
        cell_width_px: DEFAULT_CELL_WIDTH_PX,
        cell_height_px: DEFAULT_CELL_HEIGHT_PX,
    };
    // What:     `let mut engine = TerminalEngine::new(geometry, 100)?;` creates the engine.
    // Why:      The test feeds output through the same engine the app owns.
    let mut engine = TerminalEngine::new(geometry, 100)?;
    // What:     `engine.feed(b"...")?` writes twelve lines of history.
    // Why:      The test needs scrollback rows above the four-row active area.
    engine.feed(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight\r\nnine\r\nten\r\neleven\r\ntwelve\r\n")?;
    // What:     `engine.set_pixel_scroll(36.0)?` moves the viewport two rows up.
    // Why:      A reader in scrollback has a positive pixel offset.
    let _ = engine.set_pixel_scroll(36.0)?;
    // What:     `app.set_scroll_y(-36.0)` places Slint's Flickable at the same offset.
    // Why:      The bridge reads Slint's scroll position for a history viewport.
    app.set_scroll_y(-36.0);
    settle_layout(&window, 240, 104);
    // What:     `let engine_cell = Rc::new(RefCell::new(engine));` puts the engine
    //           behind the shared cell the callbacks use.
    // Why:      `refresh_from_pty_events` expects the shared cell type.
    let engine_cell = Rc::new(RefCell::new(engine));
    // What:     `let (sender, receiver) = mpsc::channel();` creates the PTY channel.
    // Why:      The refresh bridge drains `PtyEvent` values from it.
    let (sender, receiver) = mpsc::channel();
    // What:     `sender.send(PtyEvent::Output(...))` queues one new line of output.
    // Why:      This is the event that used to yank the viewport to the bottom.
    sender
        .send(PtyEvent::Output(b"thirteen\r\n".to_vec()))
        .expect("send one PTY output event");
    // What:     `refresh_from_pty_events(&app, &engine_cell, &receiver)?` runs the
    //           same bridge the timer callback runs.
    // Why:      It must render new output without moving a history viewport.
    refresh_from_pty_events(&app, &engine_cell, &receiver, &RefreshClock::new())?;
    settle_layout(&window, 240, 104);
    // What:     `assert!((app.get_scroll_y() + 36.0).abs() < 0.01)` checks the
    //           Flickable offset stayed at the reader's position.
    // Why:      A yanked viewport would set scroll_y to the negative bottom offset.
    assert!(
        (app.get_scroll_y() + 36.0).abs() < 0.01,
        "scroll_y was {}",
        app.get_scroll_y(),
    );
    // What:     `assert_eq!(app.get_whole_row_offset(), 2)` checks the rendered
    //           viewport top row stayed two rows up.
    // Why:      A bottom jump would set the whole-row offset to the scrollback end.
    assert_eq!(app.get_whole_row_offset(), 2);
    return Ok(());
}

#[test]
fn pty_output_bottom_scroll_uses_engine_cell_height() -> anyhow::Result<()> {
    // What:     `let (app, window) = window_with_app(240.0, 32.0 + 2.0 * 10.0)`
    //           builds a window whose active area is two ten-pixel rows.
    // Why:      The engine cell height differs from Slint's default 18 px.
    let (app, window) = window_with_app(240.0, 32.0 + 2.0 * 10.0);
    // What:     `let geometry = ViewportGeometry { ... }` uses a ten-pixel cell height.
    // Why:      This makes the old Slint-height calculation observably different.
    let geometry = ViewportGeometry {
        cols: 12,
        rows: 2,
        cell_width_px: DEFAULT_CELL_WIDTH_PX,
        cell_height_px: 30.0,
    };
    // What:     `let mut engine = TerminalEngine::new(geometry, 100)?;` creates the engine.
    // Why:      The test needs an engine holding the ten-pixel metric.
    let mut engine = TerminalEngine::new(geometry, 100)?;
    // What:     `engine.feed(...)?` writes lines that create scrollback.
    // Why:      The bottom offset is nonzero only when scrollback exists.
    engine.feed(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n")?;
    // What:     `let engine_cell = Rc::new(RefCell::new(engine));` shares the engine.
    // Why:      The refresh bridge borrows it through the shared cell.
    let engine_cell = Rc::new(RefCell::new(engine));
    // What:     `let (sender, receiver) = mpsc::channel();` creates the PTY channel.
    // Why:      The bridge drains output events from it.
    let (sender, receiver) = mpsc::channel();
    // What:     `sender.send(PtyEvent::Output(...))` queues one more line.
    // Why:      Output at the active bottom recomputes the bottom offset.
    sender
        .send(PtyEvent::Output(b"seven\r\n".to_vec()))
        .expect("send one PTY output event");
    settle_layout(&window, 240, 92);
    // What:     `refresh_from_pty_events(&app, &engine_cell, &receiver)?` runs the bridge.
    // Why:      It computes the bottom offset and writes Slint's scroll_y.
    refresh_from_pty_events(&app, &engine_cell, &receiver, &RefreshClock::new())?;
    settle_layout(&window, 240, 92);
    // What:     `let scrollback_rows = engine_cell.borrow().scrollback_rows()?;` reads
    //           the engine's scrollback count after the output.
    // Why:      The expected bottom is that count times the engine cell height.
    let scrollback_rows = engine_cell.borrow().scrollback_rows()?;
    // What:     `let expected = -(scrollback_rows as f32 * 30.0);` computes the
    //           bottom pixel offset with the engine's own cell height.
    // Why:      The old code multiplied by Slint's 18 px height instead.
    let expected = -(scrollback_rows as f32 * 30.0);
    // What:     `assert!((app.get_scroll_y() - expected).abs() < 0.01)` checks
    //           the Flickable landed at the engine-derived bottom.
    // Why:      Two different cell heights would land on a different row.
    assert!(
        (app.get_scroll_y() - expected).abs() < 0.01,
        "scroll_y was {}, expected {}",
        app.get_scroll_y(),
        expected,
    );
    return Ok(());
}

#[test]
fn cell_metric_change_notifies_viewport_resized() -> anyhow::Result<()> {
    // What:     `let (app, window) = window_with_app(600.0, 400.0)` builds a window
    //           whose dimensions do not change during the test.
    // Why:      Only the derived cell metrics will change.
    let (app, window) = window_with_app(600.0, 400.0);
    // What:     `let events = Rc::new(RefCell::new(Vec::new()));` creates a shared
    //           list of callback arguments.
    // Why:      The callback runs on the Slint thread and the test reads after.
    let events = Rc::new(RefCell::new(Vec::new()));
    // What:     `let events_for_callback = Rc::clone(&events);` keeps a second owner.
    // Why:      The closure must own its reference to the list.
    let events_for_callback = Rc::clone(&events);
    // What:     `app.on_viewport_resized(move |width, height, cell_width, cell_height| ...)`
    //           records each emitted resize notification.
    // Why:      The test checks the callback fires when cell metrics change.
    app.on_viewport_resized(move |width, height, cell_width, cell_height| {
        events_for_callback
            .borrow_mut()
            .push((width, height, cell_width, cell_height));
    });
    settle_layout(&window, 600, 400);
    // What:     `let initial_width = app.get_effective_cell_width();` reads the
    //           measured cell width before the change.
    // Why:      The test proves the metric actually changed.
    let initial_width = app.get_effective_cell_width();
    // What:     `events.borrow_mut().clear();` drops the startup notifications.
    // Why:      Only the notifications caused by the metric change matter.
    events.borrow_mut().clear();
    // What:     `app.set_terminal_font_size(28.0);` doubles the font size.
    // Why:      The hidden probe's preferred width and so the cell width change
    //           while the terminal rectangle keeps its size.
    app.set_terminal_font_size(28.0);
    settle_layout(&window, 600, 400);
    // What:     `assert!(app.get_effective_cell_width() > initial_width)` proves
    //           the derived width changed.
    // Why:      A test that changed nothing would not guard the trigger.
    assert!(app.get_effective_cell_width() > initial_width);
    // What:     `assert!(!events.borrow().is_empty())` checks the callback fired.
    // Why:      Without the derived-property trigger no notification is sent.
    assert!(
        !events.borrow().is_empty(),
        "changing the font metric must emit viewport-resized",
    );
    // What:     `let last = *events.borrow().last().expect(...)` reads the last event.
    // Why:      The callback must carry the new cell width.
    let last_width_event = *events.borrow().last().expect("one resize event");
    assert!((last_width_event.2 - app.get_effective_cell_width()).abs() < 0.01);
    // What:     `events.borrow_mut().clear();` resets for the height check.
    // Why:      The next trigger is independent.
    events.borrow_mut().clear();
    // What:     `app.set_cell_height(36.0);` changes the other derived metric.
    // Why:      The terminal rectangle width and height stay unchanged.
    app.set_cell_height(36.0);
    settle_layout(&window, 600, 400);
    // What:     `assert_eq!(app.get_effective_cell_height(), 36.0)` proves the
    //           derived height took the new value.
    // Why:      The trigger must follow that change.
    assert_eq!(app.get_effective_cell_height(), 36.0);
    // What:     `assert!(!events.borrow().is_empty())` checks the callback fired.
    // Why:      Without the cell-height trigger no notification is sent.
    assert!(
        !events.borrow().is_empty(),
        "changing the cell height must emit viewport-resized",
    );
    // What:     `let last = *events.borrow().last().expect(...)` reads the last event.
    // Why:      The callback must carry the new cell height.
    let last_height_event = *events.borrow().last().expect("one resize event");
    assert!((last_height_event.3 - 36.0).abs() < 0.01);
    return Ok(());
}

#[test]
fn one_terminal_change_rebuilds_the_cells_once() -> anyhow::Result<()> {
    use std::cell::Cell;
    use terminal_app::render::TerminalSnapshot;

    let (app, window) = window_with_app(240.0, 32.0 + 4.0 * DEFAULT_CELL_HEIGHT_PX);
    let geometry = ViewportGeometry {
        cols: 12,
        rows: 4,
        cell_width_px: DEFAULT_CELL_WIDTH_PX,
        cell_height_px: DEFAULT_CELL_HEIGHT_PX,
    };
    let mut engine = TerminalEngine::new(geometry, 100)?;
    engine.feed(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight\r\n")?;
    let engine_cell = Rc::new(RefCell::new(engine));
    let clock = Rc::new(RefreshClock::new());
    let rebuilds = Rc::new(Cell::new(0usize));

    let weak = app.as_weak();
    let scroll_engine = Rc::clone(&engine_cell);
    let scroll_clock = Rc::clone(&clock);
    let scroll_rebuilds = Rc::clone(&rebuilds);
    app.on_scroll_changed(move |pixel_scroll| {
        if let Some(upgraded_window) = weak.upgrade() {
            let mut render = |target_app: &AppWindow, snapshot: TerminalSnapshot| {
                scroll_rebuilds.set(scroll_rebuilds.get() + 1);
                apply_snapshot(target_app, snapshot);
            };
            let _ = refresh_from_scroll_with(
                &upgraded_window,
                &scroll_engine,
                pixel_scroll,
                &scroll_clock,
                &mut render,
            );
        }
    });

    let (sender, receiver) = mpsc::channel();
    sender
        .send(PtyEvent::Output(b"nine\r\n".to_vec()))
        .expect("send one PTY output event");
    let pty_rebuilds = Rc::clone(&rebuilds);
    let mut render = |target_app: &AppWindow, snapshot: TerminalSnapshot| {
        pty_rebuilds.set(pty_rebuilds.get() + 1);
        apply_snapshot(target_app, snapshot);
    };
    refresh_from_pty_events_with(&app, &engine_cell, &receiver, &clock, &mut render)?;
    settle_layout(&window, 240, 32 + 4 * 18);
    assert_eq!(
        rebuilds.get(),
        1,
        "one output tick must rebuild the cell model once",
    );

    rebuilds.set(0);
    app.set_scroll_y(0.0);
    settle_layout(&window, 240, 32 + 4 * 18);
    assert_eq!(
        rebuilds.get(),
        1,
        "one user scroll must rebuild the cell model once",
    );
    return Ok(());
}
