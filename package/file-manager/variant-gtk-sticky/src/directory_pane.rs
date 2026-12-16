//! Loading directory pane widget and its worker-read completion on the GTK main context.

/// What:
///  imports the owned path type moved to the worker thread.
/// Why:
///  the worker read owns its copy while the main thread keeps rendering.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  imports the reference-counted pointer.
/// Why:
///  the completion future holds a weak reference so it never keeps the strip alive.
use std::rc::Rc;

/// What:
///  imports GTK widget-extension traits.
/// Why:
///  pane construction and container cleanup use prelude methods.
use gtk4::prelude::*;
/// What:
///  imports the concrete widget types a loading directory pane uses.
/// Why:
///  the placeholder is a vertical box with a focusable loading label.
use gtk4::{
    Box as GtkBox,
    Label,
    Orientation,
    Widget,
    glib,
};

/// What:
///  imports the pane focus-target class name.
/// Why:
///  the loading label must be focusable until the listing arrives.
use crate::constants::FOCUS_TARGET_CLASS;
/// What:
///  imports the worker-thread directory read starter.
/// Why:
///  pane builds must not block the GTK main thread on a directory read.
use crate::directory_read::start_directory_read;
/// What:
///  imports the listing-pane filler.
/// Why:
///  the worker result fills the existing placeholder container.
use crate::pane::fill_listing_pane;
/// What:
///  imports the strip controller state and callbacks.
/// Why:
///  the completion future updates the model and mirrors observable state.
use crate::strip::{
    StripInner,
    close_pane,
    location_of,
    next_generation,
    spawn_from,
    write_state,
};
/// What:
///  imports the location and identity domain types.
/// Why:
///  the completion future checks that the pane still shows the same directory.
use file_manager::types::{
    PaneId,
    PaneLocation,
};

/// What:
///  build a loading directory pane for `id` at `path` and start its worker read.
/// Why:
///  the GTK main thread keeps rendering and handling keys while the read runs;
///  the returned future fills the pane when the worker delivers its snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildDirectoryPane(inner, id, path): Widget {
///   const pane = Box();
///   pane.append(loadingLabel()); // focusable until the list arrives
///   const receiver = startDirectoryRead(path, nextGeneration(inner));
///   spawnLocal(async () => {
///     const result = await receiver.recv();
///     if (paneStillShowsPath(inner, id, path)) fillListingPane(pane, result);
///   });
///   return pane;
/// }
/// ```
pub(crate) fn build_directory_pane(
    inner: &Rc<StripInner>,
    id: PaneId,
    path: &Path,
) -> Widget {
    let generation = next_generation(inner);
    let container = GtkBox::new(Orientation::Vertical, 0);
    container.add_css_class("fm-pane");
    let loading = Label::new(Some("Loading..."));
    loading.set_focusable(true);
    loading.add_css_class(FOCUS_TARGET_CLASS);
    container.append(&loading);
    let widget = container.clone().upcast::<Widget>();
    let owned_path: PathBuf = path.to_path_buf();
    let receiver = start_directory_read(owned_path.clone(), generation);
    let weak = Rc::downgrade(inner);
    glib::spawn_future_local(async move {
        let Ok(result) = receiver.recv().await else {
            return;
        };
        let Some(loaded) = weak.upgrade() else {
            return;
        };
        let still_directory = match location_of(&loaded.state.borrow(), id) {
            Some(PaneLocation::Directory(current)) => current == owned_path,
            _ => false,
        };
        if !still_directory {
            return;
        }
        clear_container(&container);
        match result {
            Ok(snapshot) => {
                let spawn_weak = Rc::downgrade(&loaded);
                let close_weak = Rc::downgrade(&loaded);
                fill_listing_pane(
                    &container,
                    &snapshot,
                    move |entry, force_dup| {
                        if let Some(upgraded) = spawn_weak.upgrade() {
                            spawn_from(&upgraded, id, entry, force_dup);
                        }
                    },
                    move || {
                        if let Some(upgraded) = close_weak.upgrade() {
                            close_pane(&upgraded, id);
                        }
                    },
                );
            }
            Err(error) => {
                tracing::error!(%error, path = %owned_path.display(), "failed to read directory for pane");
                container.append(&Label::new(Some(&format!(
                    "Cannot read {}: {error}",
                    owned_path.display()
                ))));
            }
        }
        if let Some(active) = loaded.state.borrow().active() {
            loaded.layout.focus_widget(active);
        }
        if loaded.root_pane.get() == Some(id) {
            loaded.root_loaded.set(true);
            write_state(&loaded);
        }
    });
    return widget;
}

/// What:
///  remove every child of a pane container before its loaded content is added.
/// Why:
///  the loading placeholder must leave so the pane shows only its listing or error label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearContainer(container) {
///   while (container.firstChild) container.remove(container.firstChild);
/// }
/// ```
fn clear_container(container: &GtkBox) {
    let mut child = container.first_child();
    while let Some(current) = child {
        child = current.next_sibling();
        container.remove(&current);
    }
}
