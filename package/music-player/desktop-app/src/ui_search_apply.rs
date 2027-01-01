//! Applying Search answers to the window,
//! in place.
//!
//! What:
//! `apply_answer` takes one answer from the Search service on the window thread,
//! drops it when a newer query exists,
//! and updates the one rows model so only rows that changed are rewritten.
//! A refresh of the shown query keeps the first visible row where it is (`ui_search_anchor`);
//! a new query shows from the top.
//! Why:
//! D111 requires results to update in place while a scan adds tracks:
//! the query,
//! the caret,
//! the scroll position
//! and the row about to be tapped must not change because the library grew.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function applyAnswer(win: AppWindow, a: Answer) { if (a.sequence !== latest) return; syncRows(model, view.rows); anchor(a.refresh); }
//! ```

/// Imports the cell that holds the row model on the window thread.
use std::cell::RefCell;
/// Imports the shared ownership type that shares the model with the window.
use std::rc::Rc;

/// Imports the answer type that arrives from the service.
use music_player::search_service::SearchAnswer;
/// Imports the result type and kind that rows are built from.
use search_core::search_results::{
    SearchResult,
    SearchResultKind,
};
/// Imports the model trait and the model types of the window.
use slint::{
    ComponentHandle,
    Model,
    ModelRc,
    VecModel,
};

/// Imports the model builder and the state accessors of the screen.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the row height,
/// the anchor calculation and the result key.
use crate::ui_search_anchor::{
    anchored_offset,
    result_key,
    search_row_height_px,
};
/// Imports the two-line wrapping of a Search name and folder.
use crate::ui_search_layout::wrap_name;
/// Imports the piece,
/// row and view types and the view builder.
use crate::ui_search_model::{
    SearchRowView,
    SearchView,
    Segment,
    search_view_of,
};
/// Imports the window and the generated search row types.
use crate::{
    AppWindow,
    SearchRow,
    SearchSegment,
};

/// What:
///      `pub struct SearchUi`.
///  What the window thread remembers about the Search page between answers.
/// Why:
///       Staleness,
/// tap resolution and anchoring all compare against the last applied answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchUi {
    /// Sequence number of the newest query sent to the service;
    /// older answers are dropped.
    pub sequence: u64,
    /// Results of the last applied answer;
    /// a tap resolves its position in this list.
    pub results: Vec<SearchResult>,
    /// Rows of the last applied answer,
    /// to find which rows changed.
    pub rows: Vec<SearchRowView>,
    /// The query the shown rows answer,
    /// or `None` before any answer.
    pub shown_query: Option<String>,
    /// Height of each shown row at the last layout,
    /// so the scroll anchor knows each row's place when the list re-ranks.
    pub row_heights: Vec<f32>,
    /// The pane width and font sizes the shown rows were wrapped at,
    /// so a resize or text scale change rewraps them.
    pub layout_key: Option<(u32, u32, u32)>,
}

thread_local! {
    /// The one rows model of the Search page;
    /// answers edit it instead of replacing it.
    static ROWS: RefCell<Option<Rc<VecModel<SearchRow>>>> = const { RefCell::new(None) };
}

/// What:
/// `install_rows_model` creates the rows model and hands it to the window.
/// Why:
/// replacing the model on every answer would rebuild every row and reset the list;
/// one model edited in place does not.
pub(crate) fn install_rows_model(window: &AppWindow) {
    let model: Rc<VecModel<SearchRow>> = Rc::new(VecModel::default());
    window.set_search_rows(ModelRc::from(Rc::clone(&model)));
    ROWS.set(Some(model));
}

/// What:
/// `search_segment` converts a text piece to the window struct.
/// Why:
/// the window draws emphasized pieces on a tint.
fn search_segment(piece: &crate::ui_search_model::Segment) -> SearchSegment {
    return SearchSegment {
        text: piece.text.as_str().into(),
        emphasized: piece.emphasized,
    };
}

/// What:
/// `search_text_width` gives the width one Search result line has for its text at the window's present size.
/// Why:
/// the line break is measured against the same content width `search.slint` gives the title and folder.
fn search_text_width(window: &AppWindow) -> f32 {
    let logical_width: f32 = window.window().size().width as f32 / window.window().scale_factor();
    let logical_height: f32 = window.window().size().height as f32 / window.window().scale_factor();
    let answer = crate::ui_fold::answer_of(window);
    let split: f32 = music_player::fold::pane_split_x(
        &answer,
        logical_width,
        logical_height,
        logical_width / 2.0,
    );
    let clearance: f32 = music_player::fold::upright_crease(&answer, logical_width, logical_height)
        .map(|fold| return music_player::fold::crease_half_clearance(&fold))
        .unwrap_or(0.0);
    let page_width: f32 = if window.get_unfolded() {
        logical_width - split
    } else {
        logical_width
    };
    return (page_width - clearance.max(16.0) - 48.0 - 16.0).max(1.0);
}

/// What:
/// `search_layout_key` names the pane width and line sizes the shown rows were wrapped at.
/// Why:
/// a change of either needs every row wrapped again.
fn search_layout_key(window: &AppWindow) -> (u32, u32, u32) {
    let body_large: f32 = crate::ui_text_scale::scaled_px_at_factor(16.0);
    let body_medium: f32 = crate::ui_text_scale::scaled_px_at_factor(14.0);
    return (
        search_text_width(window).to_bits(),
        body_large.to_bits(),
        body_medium.to_bits(),
    );
}

/// What:
/// `piece_text` lends the text of one line piece.
/// Why:
/// joining a line's pieces needs each one's text without copying it.
fn piece_text(piece: &Segment) -> &str {
    return piece.text.as_str();
}

/// What:
/// `joined_text` joins the pieces of one raw line into the whole text.
/// Why:
/// the tooltip and the line wrapping need the name whole.
fn joined_text(pieces: &[Segment]) -> String {
    return pieces.iter().map(piece_text).collect();
}

/// What:
/// `segments_model` converts the pieces of one line to the window's model.
/// Why:
/// the window draws each piece so a match can have its fill.
fn segments_model(pieces: &[Segment]) -> ModelRc<SearchSegment> {
    if pieces.is_empty() {
        return model_of(Vec::<SearchSegment>::new());
    }
    return model_of(pieces.iter().map(search_segment).collect());
}

/// What:
/// `row_height` gives the height of one laid-out Search row.
/// Why:
/// the scroll anchor and the layout key keep one height per shown row.
fn row_height(laid: &(SearchRow, f32)) -> f32 {
    return laid.1;
}

/// What:
/// `search_row` converts one row view,
/// paired with the window,
/// to the window struct and its height.
/// Why:
/// the pure model has no Slint types,
/// and the row's own wrapped lines give the list and the anchor its height.
fn search_row((row, window): (&SearchRowView, &AppWindow)) -> (SearchRow, f32) {
    let width: f32 = search_text_width(window);
    let body_large: f32 = crate::ui_text_scale::scaled_px_at_factor(16.0);
    let body_medium: f32 = crate::ui_text_scale::scaled_px_at_factor(14.0);
    let title_full: String = joined_text(&row.title);
    let parent_full: String = joined_text(&row.parent);
    let title = wrap_name(&title_full, &row.title, body_large, width);
    let parent = if row.has_parent {
        wrap_name(&parent_full, &row.parent, body_medium, width)
    } else {
        crate::ui_search_layout::WrappedName {
            first: Vec::new(),
            second: Vec::new(),
            cut: false,
        }
    };
    let title_lines: usize = if title.second.is_empty() { 1 } else { 2 };
    let parent_lines: usize = if row.has_parent {
        if parent.second.is_empty() { 1 } else { 2 }
    } else {
        0
    };
    let height: f32 = search_row_height_px(title_lines, parent_lines);
    return (
        SearchRow {
            kind: row.kind,
            title_first: segments_model(&title.first),
            title_second: segments_model(&title.second),
            title_cut: title.cut,
            title_full: title_full.as_str().into(),
            parent_first: segments_model(&parent.first),
            parent_second: segments_model(&parent.second),
            parent_cut: parent.cut,
            parent_full: parent_full.as_str().into(),
            has_parent: row.has_parent,
            current: row.current,
            playing: row.playing,
            spoken: row.spoken.as_str().into(),
            index: row.index,
        },
        height,
    );
}

/// What:
/// `sync_rows` makes the model equal to `new_rows`,
/// rewriting only rows that differ unless the layout changed.
/// Why:
/// an untouched row keeps its widgets,
/// so the list does not flicker or jump on a refresh.
fn sync_rows(
    old_rows: &[SearchRowView],
    new_rows: &[SearchRowView],
    laid: &[(SearchRow, f32)],
    rewrite_all: bool,
) {
    let Some(model) = ROWS.with(std::cell::RefCell::clone).into_inner() else {
        tracing::warn!("the Search rows model was not installed");
        return;
    };
    for (position, row) in new_rows.iter().enumerate() {
        if position < model.row_count() {
            if rewrite_all || old_rows.get(position) != Some(row) {
                model.set_row_data(position, laid[position].0.clone());
            }
        } else {
            model.push(laid[position].0.clone());
        }
    }
    while model.row_count() > new_rows.len() {
        model.remove(model.row_count() - 1);
    }
}

/// What:
/// `current_result_row` gives the row whose result names the current track,
/// or none when the current song has no result row.
/// Why:
/// a library read again can give the song a new number while the shown results still hold the old one,
/// so the song is recognized by its library name first and its number breaks a tie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentResultRow(results, currentIndex, currentName, names): number | undefined { ... }
/// ```
fn current_result_row(
    results: &[SearchResult],
    current_index: Option<usize>,
    current_name: &str,
    names: &[String],
) -> Option<usize> {
    // The `?` operator returns `None` from this function at once when no song is current.
    let index: usize = current_index?;
    // A walked list can set the index before a name arrives; the name tells songs apart after renumbering.
    let name: &str = if current_name.is_empty() {
        names.get(index).map(String::as_str).unwrap_or("")
    } else {
        current_name
    };
    // An empty name cannot match a result.
    if name.is_empty() {
        return None;
    }
    // Remember the first row with the same name in case no row has the same number too.
    let mut by_name: Option<usize> = None;
    for (position, result) in results.iter().enumerate() {
        // A folder result never names a track.
        if result.kind != SearchResultKind::Track {
            continue;
        }
        // A different library name is a different song.
        if result.name_in_library != name {
            continue;
        }
        // The same number and name is the current song even when duplicate names exist.
        if result.index_in_library == Some(index) {
            return Some(position);
        }
        if by_name.is_none() {
            by_name = Some(position);
        }
    }
    return by_name;
}

/// What:
/// `project_playback` updates the Search rows whose current or playing flag changed.
/// Why:
/// a song change or a play/pause message must move the bar,
/// the soft fill and the spoken state without rebuilding the list,
/// moving its scroll or ring,
/// or touching the keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectPlayback(app: AppWindow): void {
///   if (route !== Search) return;
///   const row = currentResultRow(results, currentIndex, trackName, names);
///   for each row position changed: setRowData(position, { ...row, current, playing });
/// }
/// ```
pub(crate) fn project_playback() {
    // Collect the changed positions and release the state borrow before touching the window.
    let changed: Vec<(usize, bool, bool)> = {
        // Borrow the screen state to change the rows it remembers.
        let mut state = write_screen();
        // Leave other pages untouched; no visible Search row needs an update unless Search is open with rows.
        if state.route != crate::ui_screen_view::Route::Search || state.search_ui.rows.is_empty() {
            return;
        }
        // The row that should carry the mark now.
        let desired: Option<usize> = current_result_row(
            &state.search_ui.results,
            state.current_index,
            state.track_name.as_str(),
            state.names.as_slice(),
        );
        // Whether the current song plays now.
        let playing: bool = state.playing;
        // A result and its row share one position.
        let result_count: usize = state.search_ui.results.len();
        // At most the row that stops and the row that starts change.
        let mut changes: Vec<(usize, bool, bool)> = Vec::with_capacity(2);
        for (position, row) in state.search_ui.rows.iter_mut().enumerate() {
            // A row beyond the results has no song to mark.
            if position >= result_count {
                break;
            }
            // Only the current result carries both flags.
            let current: bool = desired == Some(position);
            let row_playing: bool = current && playing;
            if row.current != current || row.playing != row_playing {
                row.current = current;
                row.playing = row_playing;
                changes.push((position, current, row_playing));
            }
        }
        changes
    };
    // Nothing changed means no model access is needed.
    if changed.is_empty() {
        return;
    }
    // Take the installed rows model that the window draws.
    let Some(model) = ROWS.with(std::cell::RefCell::clone).into_inner() else {
        tracing::warn!("the Search rows model was not installed");
        return;
    };
    for (position, current, playing) in changed {
        // Read the model row before changing its two flags.
        let Some(mut row) = model.row_data(position) else {
            continue;
        };
        if row.current == current && row.playing == playing {
            continue;
        }
        row.current = current;
        row.playing = playing;
        model.set_row_data(position, row);
    }
}

/// What:
/// `relayout` wraps the shown Search rows again after the pane width or the text scale changed.
/// Why:
/// the rows were broken for the old width and font size,
/// and the list measures the rows it is given.
pub(crate) fn relayout(window: &AppWindow) {
    let rows: Vec<SearchRowView> = read_screen().search_ui.rows.clone();
    if rows.is_empty() {
        return;
    }
    let laid: Vec<(SearchRow, f32)> = rows
        .iter()
        .zip(std::iter::repeat(window))
        .map(search_row)
        .collect();
    let heights: Vec<f32> = laid.iter().map(row_height).collect();
    let Some(model) = ROWS.with(std::cell::RefCell::clone).into_inner() else {
        tracing::warn!("the Search rows model was not installed");
        return;
    };
    for (position, (row, _height)) in laid.into_iter().enumerate() {
        if position < model.row_count() {
            model.set_row_data(position, row);
        }
    }
    let mut state = write_screen();
    state.search_ui.row_heights = heights;
    state.search_ui.layout_key = Some(search_layout_key(window));
}

/// What:
/// `show_view` writes the status block and the rows of a view and remembers them.
/// Why:
/// both the immediate empty-query state and service answers end here.
pub(crate) fn show_view(
    window: &AppWindow,
    view: SearchView,
    query: &str,
    anchor: bool,
) {
    let (old_rows, old_keys, old_heights, old_layout): (
        Vec<SearchRowView>,
        Vec<String>,
        Vec<f32>,
        Option<(u32, u32, u32)>,
    ) = {
        let state = read_screen();
        (
            state.search_ui.rows.clone(),
            state.search_ui.results.iter().map(result_key).collect(),
            state.search_ui.row_heights.clone(),
            state.search_ui.layout_key,
        )
    };
    let new_keys: Vec<String> = view.results.iter().map(result_key).collect();
    let layout_key: (u32, u32, u32) = search_layout_key(window);
    let laid: Vec<(SearchRow, f32)> = view
        .rows
        .iter()
        .zip(std::iter::repeat(window))
        .map(search_row)
        .collect();
    let new_heights: Vec<f32> = laid.iter().map(row_height).collect();
    let offset_px: f32 = -window.get_search_scroll_y();
    sync_rows(&old_rows, &view.rows, &laid, old_layout != Some(layout_key));
    window.set_search_status_title(view.status_title.as_str().into());
    window.set_search_status_detail(view.status_detail.as_str().into());
    let target: f32 = if anchor {
        anchored_offset(&old_keys, &old_heights, &new_keys, &new_heights, offset_px)
    } else {
        0.0
    };
    if anchor && (target - offset_px).abs() > f32::EPSILON {
        window.set_search_anchor_offset(target);
        window.set_search_anchor_tick(window.get_search_anchor_tick() + 1);
    }
    {
        let mut state = write_screen();
        state.search_ui.results = view.results;
        state.search_ui.rows = view.rows;
        state.search_ui.shown_query = Some(query.to_string());
        state.search_ui.row_heights = new_heights;
        state.search_ui.layout_key = Some(layout_key);
        // The highlighted result is the first one for a new query, stays where it is when the list is refreshed in place
        // (clamped to the list), and is none when there is no result.
        let count = state.search_ui.results.len();
        state.search_ring = match (count, state.search_ring) {
            (0, _) => None,
            (_, Some(ring)) if anchor => Some(ring.min(count - 1)),
            _ => Some(0),
        };
    }
    let search_ring = read_screen().search_ring;
    window.set_search_ring(match search_ring {
        Some(row) => i32::try_from(row).unwrap_or(-1),
        None => -1,
    });
    // The state line says that this answer is on screen: the end-to-end run waits for it instead of pausing for a guessed time.
    crate::ui_state_log::emit(window, "search-answer");
}

/// What:
/// `apply_answer` applies one service answer on the window thread.
/// Why:
/// see the module description.
/// An answer to an older query is dropped,
/// so a slow ranking never overwrites a newer one.
pub(crate) fn apply_answer(
    window: &AppWindow,
    answer: SearchAnswer,
) {
    let (sequence, current_index, playing) = {
        let state = read_screen();
        (state.search_ui.sequence, state.current_index, state.playing)
    };
    if answer.sequence != sequence {
        tracing::debug!(
            answer = answer.sequence,
            newest = sequence,
            "dropped an answer to an older query"
        );
        return;
    }
    let apply_started: std::time::Instant = std::time::Instant::now();
    let view: SearchView = search_view_of(&answer.state, current_index, playing, answer.complete);
    let same_query: bool = {
        let state = read_screen();
        state.search_ui.shown_query.as_deref() == Some(answer.query.as_str())
    };
    let in_place: bool = answer.refresh && same_query;
    tracing::debug!(
        sequence = answer.sequence,
        refresh = answer.refresh,
        in_place,
        known = answer.known_tracks,
        complete = answer.complete,
        rows = view.rows.len(),
        "applying a search answer"
    );
    show_view(window, view, &answer.query, in_place);
    tracing::debug!(
        sequence = answer.sequence,
        apply_ms = apply_started.elapsed().as_millis(),
        "applied a search answer"
    );
}
