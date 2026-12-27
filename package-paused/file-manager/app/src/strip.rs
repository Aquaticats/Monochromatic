//! Pane-strip controller:
//!  mutates the pane model and delegates GTK layout to `layout.rs`.
//!
//! The controller owns the pure `PaneStripState`,
//!  directory-read generation,
//!  and thumbnail service.
//! It turns row activations into model mutations,
//!  then hands a placement snapshot to `StripLayout`.
//! Horizontal reveal,
//!  static canvases,
//!  app-owned vertical scrolling,
//!  and lane sticky offsets live behind that layout interface.

/// What:
///  imports the single-slot cell used for the directory-read generation.
/// Why:
///  directory panes get monotonically increasing snapshot generations.
use std::cell::{
    Cell,
    RefCell,
};
/// What:
///  imports the hash-map container.
/// Why:
///  each pane remembers the latest directory-read generation that may fill its widget.
use std::collections::HashMap;
/// What:
///  imports the borrowed path type.
/// Why:
///  the root pane and directory reads take paths by reference.
use std::path::Path;
/// What:
///  imports the reference-counted pointer.
/// Why:
///  the controller shares one `StripInner` with row-activation closures via `Weak` handles.
use std::rc::Rc;

/// What:
///  imports the GTK widget-extension traits.
/// Why:
///  pane builders upcast their concrete widgets to `Widget`.
use gtk4::prelude::*;
/// What:
///  imports concrete GTK fallback widget types.
/// Why:
///  a missing pane or failed directory read degrades to a label widget.
use gtk4::{
    Label,
    Widget,
};

/// What:
///  imports the layout adapter and its placement snapshot type.
/// Why:
///  this controller delegates GTK reconciliation and scrolling to a deep layout module.
use crate::layout::{
    PanePlacement,
    PaneWidgetBuilder,
    StripLayout,
};
/// What:
///  imports the pane-strip state machine.
/// Why:
///  this module mutates spawn/dedup/close state and reads pane locations.
use crate::model::PaneStripState;
/// What:
///  imports the preview pane builder.
/// Why:
///  a preview pane renders a thumbnail or typed icon;
///  directory panes build their loading placeholder in `directory_pane`.
use crate::pane::build_preview_pane;
/// What:
///  imports thumbnail service and image-detection helper.
/// Why:
///  preview panes need the service;
///  autopreview branches on `is_image`.
use crate::thumbs::{
    Thumbnails,
    is_image,
};
/// What:
///  imports entry,
///  id,
///  and location domain types.
/// Why:
///  activating an entry maps it to a `PaneLocation` and returns a stable `PaneId`.
use crate::types::{
    FileEntry,
    PaneId,
    PaneLocation,
};

/// What:
///  shared controller state captured by GTK closures.
/// Why:
///  row activation needs to mutate the model,
///  reconcile the layout,
///  and scroll to the result;
///      closures hold weak references so they never keep the strip alive accidentally.
pub(crate) struct StripInner {
    /// Deep GTK layout adapter for pane placement and scrolling.
    pub(crate) layout: Rc<StripLayout>,
    /// The pane-strip state machine.
    pub(crate) state: RefCell<PaneStripState>,
    /// Monotonic directory-read generation.
    generation: Cell<u64>,
    /// Latest directory-read generation per pane,
    ///  so an older worker result cannot fill a pane after a newer read starts.
    directory_reads: RefCell<HashMap<PaneId, u64>>,
    /// Off-thread thumbnail decoder plus bounded cache,
    ///  shared by preview panes.
    thumbs: Thumbnails,
}

/// What:
///  owning handle to a built strip.
/// Why:
///  the activation closures hold only `Weak<StripInner>`,
///  so this strong handle must outlive the window or spawning would silently stop working.
pub struct StripController {
    /// The shared inner state.
    inner: Rc<StripInner>,
}

/// What:
///  public surface for constructing the strip,
///  exposing its root widget,
///  and driving verification hooks.
/// Why:
///  callers build a strip,
///  place its widget,
///  and keep the handle alive;
///  all interaction flows through the controller.
impl StripController {
    /// What:
    ///  build a strip rooted at `root`,
    ///  render its root pane,
    ///  and return the controller.
    /// Why:
    ///  the root directory opens in column 0;
    ///  reconciliation creates the first column and pane.
    pub fn new(root: &Path) -> Self {
        let layout = StripLayout::new();
        let inner = Rc::new(StripInner {
            layout,
            state: RefCell::new(PaneStripState::new()),
            generation: Cell::new(0),
            directory_reads: RefCell::new(HashMap::new()),
            thumbs: Thumbnails::start(),
        });
        inner
            .state
            .borrow_mut()
            .open_root(PaneLocation::Directory(root.to_path_buf()));
        reconcile(&inner);
        crate::keys::install_column_nav(&inner);
        return Self {
            inner,
        };
    }

    /// What:
    ///  clone the root widget to place in the window.
    /// Why:
    ///  the concrete GTK root lives behind `StripLayout` so callers do not depend on it.
    pub fn widget(&self) -> Widget {
        return self.inner.layout.widget();
    }

    /// What:
    ///  programmatically spawn the first sub-directory's child pane from the root,
    ///  then close it.
    /// Why:
    ///  exercises the real activation -> spawn -> reconcile -> close path for unattended verification;
    ///  gated behind the autospawn env var by the caller.
    pub fn autospawn_first_dir_for_test(&self) {
        let inner = &self.inner;
        let Some((root_id, path)) = root_directory(inner) else {
            return;
        };
        let generation = next_generation(inner);
        let receiver = crate::directory_read::start_directory_read(path, generation);
        let weak = Rc::downgrade(inner);
        // What:     `glib::spawn_future_local(async move { ... });` schedules the completion
        //           on the GTK main context without blocking that context.
        // Why:      the read runs on its worker thread while the window stays responsive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnLocal(async () => { const result = await receiver.recv(); ... });
        // ```
        gtk4::glib::spawn_future_local(async move {
            // What:     `let Ok(snapshot) = receiver.recv().await else { return; };` waits
            //           asynchronously for the worker's snapshot and exits when the worker failed.
            // Why:      no blocking wait runs on the GTK main thread.
            let Ok(result) = receiver.recv().await else {
                return;
            };
            let Some(upgraded) = weak.upgrade() else {
                return;
            };
            let Ok(snapshot) = result else {
                return;
            };
            for entry in &snapshot.entries {
                if entry.path.is_dir()
                    && let Some(child) = spawn_from(&upgraded, root_id, entry, false)
                {
                    close_pane(&upgraded, child);
                    break;
                }
            }
        });
    }

    /// What:
    ///  programmatically spawn a preview pane for the first image file in the start directory.
    /// Why:
    ///  exercises the real activation -> preview -> off-thread decode -> cache path for unattended verification;
    ///  gated behind the autopreview env var by the caller.
    pub fn autopreview_first_image_for_test(&self) {
        let inner = &self.inner;
        let Some((root_id, path)) = root_directory(inner) else {
            return;
        };
        let generation = next_generation(inner);
        let receiver = crate::directory_read::start_directory_read(path, generation);
        let weak = Rc::downgrade(inner);
        // What:     `glib::spawn_future_local(async move { ... });` schedules the completion
        //           on the GTK main context without blocking that context.
        // Why:      the read runs on its worker thread while the window stays responsive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnLocal(async () => { const result = await receiver.recv(); ... });
        // ```
        gtk4::glib::spawn_future_local(async move {
            // What:     `let Ok(snapshot) = receiver.recv().await else { return; };` waits
            //           asynchronously for the worker's snapshot and exits when the worker failed.
            // Why:      no blocking wait runs on the GTK main thread.
            let Ok(result) = receiver.recv().await else {
                return;
            };
            let Some(upgraded) = weak.upgrade() else {
                return;
            };
            let Ok(snapshot) = result else {
                return;
            };
            for entry in &snapshot.entries {
                if !entry.path.is_dir()
                    && is_image(&entry.path)
                    && spawn_from(&upgraded, root_id, entry, false).is_some()
                {
                    break;
                }
            }
        });
    }
}

/// What:
///  the active root pane's id and directory path,
///  if the active pane is a directory.
/// Why:
///  shared setup for the autospawn/autopreview test helpers.
fn root_directory(inner: &Rc<StripInner>) -> Option<(PaneId, std::path::PathBuf)> {
    let state = inner.state.borrow();
    let id = state.active()?;
    match location_of(&state, id) {
        Some(PaneLocation::Directory(path)) => return Some((id, path)),
        _ => return None,
    }
}

/// What:
///  a clone of pane `id`'s location,
///  or nothing when the pane is not live.
/// Why:
///  callers release the state borrow before building widgets from the location.
fn location_of(
    state: &PaneStripState,
    id: PaneId,
) -> Option<PaneLocation> {
    return Some(state.pane(id)?.location.clone());
}

/// What:
///  pane `id`'s column,
///  or nothing when the pane is not live.
/// Why:
///  a spawn focuses the column of the pane it just created.
fn column_of(
    state: &PaneStripState,
    id: PaneId,
) -> Option<usize> {
    return Some(state.pane(id)?.column);
}

/// What:
///  mint and record the next directory-read generation.
/// Why:
///  the counter only increases,
///  so each read gets a higher generation than the last.
fn next_generation(inner: &Rc<StripInner>) -> u64 {
    let generation = inner.generation.get() + 1;
    inner.generation.set(generation);
    return generation;
}

/// What:
///  mint a generation and record it as pane `id`'s latest directory read.
/// Why:
///  completion compares against this value so an older read cannot replace a newer one.
pub(crate) fn register_directory_read(
    inner: &Rc<StripInner>,
    id: PaneId,
) -> u64 {
    let generation = next_generation(inner);
    inner.directory_reads.borrow_mut().insert(id, generation);
    return generation;
}

/// What:
///  whether a worker result may fill pane `id` at `path` for `generation`.
/// Why:
///  a closed pane,
///  a pane showing another folder,
///  or a superseded read must leave the current widget untouched.
pub(crate) fn directory_read_is_current(
    inner: &Rc<StripInner>,
    id: PaneId,
    path: &Path,
    generation: u64,
) -> bool {
    let latest_generation = inner.directory_reads.borrow().get(&id).copied();
    let state = inner.state.borrow();
    return directory_read_applies(&state, latest_generation, id, path, generation);
}

/// What:
///  pure decision behind [`directory_read_is_current`].
/// Why:
///  keeping it free of GTK lets the generation and location rules unit-test directly.
pub(crate) fn directory_read_applies(
    state: &PaneStripState,
    latest_generation: Option<u64>,
    id: PaneId,
    path: &Path,
    generation: u64,
) -> bool {
    if latest_generation != Some(generation) {
        return false;
    }
    let Some(PaneLocation::Directory(current)) = location_of(state, id) else {
        return false;
    };
    return current == path;
}

/// What:
///  reconcile layout to the current pane-state snapshot.
/// Why:
///  after any model mutation,
///  GTK placement updates through one narrow `StripLayout` interface.
fn reconcile(inner: &Rc<StripInner>) {
    let mut placements = Vec::new();
    for pane in inner.state.borrow().panes() {
        placements.push(PanePlacement {
            id: pane.id,
            column: pane.column,
            row: pane.row,
            parent: pane.parent,
        });
    }
    inner.layout.reconcile(placements, inner);
}

/// What:
///  lets the layout build missing pane widgets through the strip's state.
/// Why:
///  `reconcile` takes the strip as data instead of a closure that captured it.
impl PaneWidgetBuilder for Rc<StripInner> {
    /// What:
    ///  build the widget for pane `id` from its location.
    /// Why:
    ///  forwards to `build_pane_widget`,
    ///  which owns the per-location construction.
    fn build_widget(
        &self,
        id: PaneId,
    ) -> Widget {
        return build_pane_widget(self, id);
    }
}

/// What:
///  build the widget for pane `id` from its location.
/// Why:
///  a directory becomes a listing pane wired to spawn;
///  a preview becomes a thumbnail pane;
///  a missing pane degrades to a label.
fn build_pane_widget(
    inner: &Rc<StripInner>,
    id: PaneId,
) -> Widget {
    let location = location_of(&inner.state.borrow(), id);
    match location {
        Some(PaneLocation::Directory(path)) => {
            return crate::directory_pane::build_directory_pane(inner, id, &path);
        }
        Some(PaneLocation::Preview(path)) => {
            let close_weak = Rc::downgrade(inner);
            return build_preview_pane(&inner.thumbs, &path, move || {
                if let Some(upgraded) = close_weak.upgrade() {
                    close_pane(&upgraded, id);
                }
            })
            .upcast::<Widget>();
        }
        None => return Label::new(Some("(missing pane)")).upcast::<Widget>(),
    }
}

/// What:
///  spawn a child pane from `source` for the activated `entry`,
///  reconcile,
///  reveal it,
///  and return the new pane id,
///  or nothing when `source` has closed;
///  `force_duplicate` skips dedup to mint a fresh pane.
/// Why:
///  a directory (following symlinks) spawns a listing,
///  anything else a preview;
///  dedup-and-focus lives in the model,
///  so a revisit focuses the existing pane unless Ctrl forced a duplicate.
pub(crate) fn spawn_from(
    inner: &Rc<StripInner>,
    source: PaneId,
    entry: &FileEntry,
    force_duplicate: bool,
) -> Option<PaneId> {
    let location = if entry.path.is_dir() {
        PaneLocation::Directory(entry.path.clone())
    } else {
        PaneLocation::Preview(entry.path.clone())
    };
    let Some(spawned) = inner
        .state
        .borrow_mut()
        .spawn_child(source, location, force_duplicate)
    else {
        tracing::warn!(
            source = source.0,
            entry = %entry.path.display(),
            "skipping spawn from a closed parent pane"
        );
        return None;
    };
    if let Some(column) = column_of(&inner.state.borrow(), spawned) {
        inner.layout.set_focused_column(column);
    }
    reconcile(inner);
    inner.layout.scroll_to_pane(spawned);
    tracing::info!(
        source = source.0,
        spawned = spawned.0,
        entry = %entry.path.display(),
        panes = inner.state.borrow().len(),
        columns = inner.state.borrow().column_count(),
        "spawned child pane"
    );
    return Some(spawned);
}

/// What:
///  close pane `id` and reconcile so its widget leaves and the tree re-lays-out.
/// Why:
///  explicit close is the only way a pane dies;
///  layout reconciliation drops the widget.
pub(crate) fn close_pane(
    inner: &Rc<StripInner>,
    id: PaneId,
) {
    inner.state.borrow_mut().close(id);
    inner.directory_reads.borrow_mut().remove(&id);
    reconcile(inner);
    tracing::info!(
        closed = id.0,
        panes = inner.state.borrow().len(),
        "closed pane"
    );
}

/// Unit tests for the directory-read generation rules.
#[cfg(test)]
#[path = "strip_tests.rs"]
mod tests;
