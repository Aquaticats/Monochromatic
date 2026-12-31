//! The folder picker on the window thread.
//!
//! What:
//! `show` makes the picker's data for the list the window holds,
//! while the picker is on screen,
//! or for a large list once the window has rested,
//! once per list and name size;
//! the pane then asks `drawn` for the rows in view.
//! Why:
//! the picker names every folder of the library,
//! so a large library is made ready on another thread
//! while the window keeps drawing the list it had.

/// The held build and its poll.
use std::cell::RefCell;
/// The channel a finished build comes back on.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
    channel,
};
/// Imports the shared handles that say which list was built from,
/// without keeping it.
use std::sync::{
    Arc,
    Weak,
};

/// The pages of a list,
/// whose labels are the folder names.
use music_player::page_index::PageIndex;
/// Frees an old list off the window's thread.
use music_player::prepared_track_list::free_elsewhere;
/// The setting of the folder name size.
use music_player::text_size::TextElement;
/// Gives the window handle its `global` accessor and weak form.
use slint::ComponentHandle;

/// Imports the model wrapper and the guards of the screen state.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the window and the types its picker properties hold.
use crate::{
    AppWindow,
    FolderRailCell,
    PickerLayout,
};

/// Making a large list ready while the picker is closed.
mod ahead;
/// Everything the picker knows about one list.
mod data;
/// The pane's questions about the list it draws.
mod drawn;
/// Where every row sits.
mod flow;
/// The width of each name.
mod widths;

/// The list as the screen state holds it,
/// for the list keys.
pub(crate) use self::data::PickerData;

/// The most folders a list is made ready for while the window waits.
/// A larger one is made on another thread,
/// so the window never waits for it;
/// up to this size a picker that has just opened shows its names in the same frame.
/// Measured:
/// see `measure_what_the_folder_picker_costs`.
const INLINE_FOLDERS: usize = 256;

/// How often the window looks for a finished build.
const POLL: std::time::Duration = std::time::Duration::from_millis(8);

/// Which list the picker's data was made from.
#[derive(Clone, Debug, Default)]
pub struct PickerBuilt {
    /// The names of that list;
    /// a weak handle keeps its address from being taken by a later list.
    of: Weak<Vec<String>>,
    /// The scaled pixel size of a folder name it was measured at,
    /// stored as its `f32` bits so a change of the system text scale rebuilds the widths.
    size: u32,
}

/// Two records are the same when they were built from the same list at the same size.
impl PartialEq for PickerBuilt {
    /// Compares which list and size each was built from.
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        return self.of.ptr_eq(&other.of) && self.size == other.size;
    }
}

/// What a build needs,
/// all of it owned so it can move to another thread.
struct Order {
    /// The pages of the list,
    /// when the screen state already has them.
    pages: Option<Arc<PageIndex>>,
    /// The names of the list.
    names: Arc<Vec<String>>,
    /// Measures the names.
    widths: widths::NameWidths,
    /// The width,
    /// heading height and name height to break the lines at ahead of the pane asking.
    lines_at: Option<(f32, f32, f32)>,
}

/// A finished build.
type Made = (Arc<PickerData>, Option<Arc<flow::Flow>>);

/// The build running on another thread and which list it is for.
type Pending = Option<(PickerBuilt, Receiver<Made>)>;

thread_local! {
    /// The build running on another thread and which list it is for.
    static PENDING: RefCell<Pending> = const { RefCell::new(None) };
    /// Looks for the finished build while one is pending.
    static POLLER: &'static slint::Timer = Box::leak(Box::new(slint::Timer::default()));
}

/// This thread's poll timer.
fn poller() -> &'static slint::Timer {
    return POLLER.with(Clone::clone);
}

/// Makes the data of one list.
fn make(mut order: Order) -> Made {
    let started = std::time::Instant::now();
    let pages: Arc<PageIndex> = match order.pages {
        Some(pages) => pages,
        None => Arc::new(PageIndex::build(&order.names)),
    };
    let data = PickerData::build(&pages, &mut order.widths);
    let mut lines: Option<Arc<flow::Flow>> = None;
    if let Some((line_width, heading_height, name_height)) = order.lines_at {
        let rows = flow::Rows {
            widths: &data.widths,
            rows: &data.rows,
        };
        lines = Some(Arc::new(flow::Flow::new(
            rows,
            line_width,
            heading_height,
            name_height,
        )));
    }
    tracing::debug!(
        rows = data.rows.len(),
        total_ms = started.elapsed().as_millis(),
        "the folder picker was built"
    );
    return (Arc::new(data), lines);
}

/// True while the picker is drawn:
/// always on the two-pane layout,
/// and as the open overlay on the folded one.
pub(crate) fn on_screen(app: &AppWindow) -> bool {
    return app.get_unfolded() || read_screen().picker_open;
}

/// True while a list is being made ready on another thread.
#[cfg(test)]
pub(crate) fn building() -> bool {
    return PENDING.with_borrow(Option::is_some);
}

/// Brings the window's picker up to the shown list and folder.
/// While the picker is closed nothing is shown,
/// and a large list is made ready once the window has rested.
pub(crate) fn show(app: &AppWindow) {
    if !on_screen(app) {
        ahead::make_ahead(app);
        return;
    }
    ahead::stop_resting();
    let (wanted, built): (PickerBuilt, bool) = wanted_now();
    if !built {
        build(app, wanted);
    }
    mark_current(app);
}

/// Which data the picker should have now,
/// and whether it has it.
fn wanted_now() -> (PickerBuilt, bool) {
    let state = read_screen();
    let saved: f32 = f32::from(state.text_sizes.get(TextElement::FolderName));
    let scaled: f32 = crate::ui_text_scale::scaled_px_at_factor(saved);
    let wanted = PickerBuilt {
        of: Arc::downgrade(&state.names),
        size: scaled.to_bits(),
    };
    let built: bool = state.picker_built == wanted;
    return (wanted, built);
}

/// The held list:
/// its pages when the screen state has them,
/// its names,
/// and how many folders it has at most.
/// It costs the same at any size.
fn held_list() -> (Option<Arc<PageIndex>>, Arc<Vec<String>>, usize) {
    let state = read_screen();
    let mut pages: Option<Arc<PageIndex>> = None;
    if state.page_index.covered() == state.names.len() {
        pages = Some(Arc::clone(&state.page_index));
    }
    // Without the pages every track may be a folder of its own.
    let folders: usize = match &pages {
        Some(held) => held.page_count(),
        None => state.names.len(),
    };
    return (pages, Arc::clone(&state.names), folders);
}

/// Circles the rail cell of the shown folder.
fn mark_current(app: &AppWindow) {
    let state = read_screen();
    let cell: &str = state.shown_names.cell_of(&state.shown_folder).unwrap_or("");
    app.set_current_cell(cell.into());
}

/// Makes the data of the held list,
/// here for a small one and on another thread for a large one.
/// One thread runs at a time:
/// a list that arrives meanwhile is made when it has finished.
fn build(
    app: &AppWindow,
    wanted: PickerBuilt,
) {
    let (pages, names, folders) = held_list();
    // One thread at a time: copying the fonts for a build that cannot start yet would be paid at every projection.
    if folders > INLINE_FOLDERS && PENDING.with_borrow(Option::is_some) {
        return;
    }
    let order = Order {
        pages,
        names,
        widths: widths::NameWidths::new(f32::from_bits(wanted.size)),
        lines_at: None,
    };
    if folders <= INLINE_FOLDERS {
        // A list still being made is older than this one, so what it sends is dropped.
        finish_pending(app);
        install(app, make(order), wanted);
        return;
    }
    let name_height: f32 = flow::name_height_for_scaled_px(f32::from_bits(wanted.size));
    let ahead = Order {
        lines_at: drawn::last_asked().map(|(line_width, heading_height, _name_height)| {
            return (line_width, heading_height, name_height);
        }),
        ..order
    };
    let (send, receive) = channel::<Made>();
    let spawned = std::thread::Builder::new()
        .name("folder-picker".to_string())
        .spawn(move || {
            // The window may no longer want it, which drops the receiving end.
            let _unwanted = send.send(make(ahead));
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "no thread for the folder picker, which keeps the list it had");
        return;
    }
    PENDING.set(Some((wanted, receive)));
    app.global::<PickerLayout>().set_pending(true);
    let window = app.as_weak();
    poller().start(slint::TimerMode::Repeated, POLL, move || {
        if let Some(shown) = window.upgrade() {
            take_finished(&shown);
        }
    });
}

/// Forgets the pending build and stops looking for it.
fn finish_pending(app: &AppWindow) {
    PENDING.set(None);
    poller().stop();
    app.global::<PickerLayout>().set_pending(false);
}

/// What the pending build sends,
/// waited for.
#[cfg(test)]
fn blocked_for(
    pending: &Option<(PickerBuilt, Receiver<Made>)>
) -> Option<(PickerBuilt, Option<Made>)> {
    let (wanted, receive) = pending.as_ref()?;
    return Some((wanted.clone(), receive.recv().ok()));
}

/// What a build sent and which list it was for.
#[cfg(test)]
pub(crate) type Sent = Option<(PickerBuilt, Option<Made>)>;

/// Waits for the build that is running,
/// if one is.
#[cfg(test)]
pub(crate) fn wait_for_build() -> Sent {
    return PENDING.with_borrow(blocked_for);
}

/// Shows what a build sent,
/// as the poll would,
/// so a test counts what showing it costs apart from how long it took.
#[cfg(test)]
pub(crate) fn show_built(
    app: &AppWindow,
    sent: Sent,
) {
    if let Some((wanted, made)) = sent {
        take(app, wanted, made);
    }
}

/// What the other thread's whole build of the held list takes with lines `line_width` wide,
/// and what one more breaking of the lines takes at each of `widths`,
/// which is what the window's thread pays for a new width.
#[cfg(test)]
pub(crate) fn time_the_build(
    line_width: f32,
    widths_asked: &[f32],
) -> (std::time::Duration, Vec<std::time::Duration>) {
    let state = read_screen();
    let saved: f32 = f32::from(state.text_sizes.get(TextElement::FolderName));
    let scaled: f32 = crate::ui_text_scale::scaled_px_at_factor(saved);
    let name_height: f32 = flow::name_height_for_scaled_px(scaled);
    let order = Order {
        pages: Some(Arc::clone(&state.page_index)),
        names: Arc::clone(&state.names),
        widths: widths::NameWidths::new(scaled),
        lines_at: Some((line_width, 38.0, name_height)),
    };
    drop(state);
    let started = std::time::Instant::now();
    let (data, _lines) = make(order);
    let build = started.elapsed();
    let mut passes: Vec<std::time::Duration> = Vec::with_capacity(widths_asked.len());
    for width in widths_asked {
        let rows = flow::Rows {
            widths: &data.widths,
            rows: &data.rows,
        };
        let pass = std::time::Instant::now();
        let lines = std::hint::black_box(flow::Flow::new(rows, *width, 38.0, name_height));
        passes.push(pass.elapsed());
        drop(lines);
    }
    return (build, passes);
}

/// Waits for the builds that are running and shows them.
#[cfg(test)]
pub(crate) fn finish_building(app: &AppWindow) {
    while building() {
        show_built(app, wait_for_build());
    }
}

/// What the pending build has sent,
/// `None` while it runs,
/// and no list when its thread ended without one.
fn received(
    pending: &Option<(PickerBuilt, Receiver<Made>)>
) -> Option<(PickerBuilt, Option<Made>)> {
    let (wanted, receive) = pending.as_ref()?;
    return match receive.try_recv() {
        Ok(made) => Some((wanted.clone(), Some(made))),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some((wanted.clone(), None)),
    };
}

/// Shows a build that has finished,
/// then starts on the newest list if that is another one.
fn take_finished(app: &AppWindow) {
    let finished = PENDING.with_borrow(received);
    let Some((wanted, made)) = finished else {
        return;
    };
    take(app, wanted, made);
}

/// Shows what a finished build sent,
/// `None` when its thread ended without sending.
fn take(
    app: &AppWindow,
    wanted: PickerBuilt,
    made: Option<Made>,
) {
    finish_pending(app);
    match made {
        Some(finished) => install(app, finished, wanted),
        None => {
            tracing::error!("the folder picker's thread ended without a list");
            // Asked for again only when the list or the size changes.
            write_screen().picker_built = wanted;
        }
    }
    show(app);
    crate::ui_lists::sync_rings(app);
}

/// Hands a finished list to the window:
/// the rail cells,
/// and the data the name rows are answered from.
fn install(
    app: &AppWindow,
    (data, lines): Made,
    wanted: PickerBuilt,
) {
    let mut cells: Vec<FolderRailCell> = Vec::with_capacity(data.cells.len());
    for cell in &data.cells {
        cells.push(FolderRailCell {
            key: cell.key.as_str().into(),
            label: cell.label.as_str().into(),
            section_start: cell.section_start,
        });
    }
    app.set_rail_cells(model_of(cells));
    let (old_drawn, old_lines) = drawn::hold(Arc::clone(&data), lines);
    let old_shown = {
        let mut state = write_screen();
        state.picker_built = wanted;
        std::mem::replace(&mut state.shown_names, data)
    };
    // Freeing a large list takes as long as walking it, so another thread does it.
    if old_shown.name_count() > INLINE_FOLDERS {
        free_elsewhere((old_drawn, old_lines, old_shown));
    }
    drawn::announce(app);
}
