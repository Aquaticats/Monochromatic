//! What the window does with the controller's word on the keyring and the open folder.
//!
//! What:
//! `apply_update` hands one keyring update to the notices:
//! a fact for the shared decider,
//! whether the open folder's levels need the keyring,
//! or that another folder is opening.
//! Why:
//! the decider is told what the keyring answered but not where the open folder keeps its levels,
//! and its notices have to be true for that folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! applyUpdate(window, update);
//! ```

/// Import what the parent module holds,
/// its notice state among it.
use super::*;
/// Import the update type the controller sends.
use music_player::command::Update;

/// What:
/// `apply_update` does what one keyring update asks.
///     `match` picks by the kind of update;
/// `_` takes every other kind.
/// Why:
/// the window's update loop hands the three kinds over in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const applyUpdate = (window: AppWindow, update: Update): void => { switch (update.kind) { ... } };
/// ```
pub(crate) fn apply_update(
    window: &AppWindow,
    update: &Update,
) {
    match update {
        Update::KeystoreEvent(event) => observe_event(window, *event),
        Update::LevelsNeedKeyring(needed) => set_levels_need_keyring(window, *needed),
        Update::AnotherFolderOpened => another_folder_opened(window),
        _ => {}
    }
}

/// What:
/// `set_levels_need_keyring` takes the controller's word on whether the open folder's levels
/// go through the private cache,
/// and brings both keyring notices in line with it.
/// Why:
/// a folder that holds its levels itself needs no keyring,
/// whatever the keyring answered for another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setLevelsNeedKeyring = (window: AppWindow, needed: boolean): void => { ... };
/// ```
fn set_levels_need_keyring(
    window: &AppWindow,
    needed: bool,
) {
    let old = {
        let mut notice = notice_cell().borrow_mut();
        if notice.ui.levels_need_keyring() == needed {
            return;
        }
        let shown = notice.ui.decision();
        notice.ui.set_levels_need_keyring(needed);
        shown
    };
    let (_, next, may_ask) = step(now(), None);
    apply(window, old, next, may_ask);
}

/// What:
/// `another_folder_opened` drops what the decider timed for the folder that was open.
/// Why:
/// "Measuring again" is about the folder whose rows were being measured when the cache started anew,
/// so it must not come for the next folder.
/// Reporting measured rows is the decider's own way of dropping it,
/// and the next step reports the screen's rows again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anotherFolderOpened = (window: AppWindow): void => observeEvent(window, { kind: "rowsChanged", rows: "measured" });
/// ```
fn another_folder_opened(window: &AppWindow) {
    notice_cell()
        .borrow_mut()
        .ui
        .set_rows(truepeak_core::KeystoreScreenRows::Measured);
    observe_event(
        window,
        KeystoreNoticeEvent::RowsChanged(truepeak_core::KeystoreScreenRows::Measured),
    );
}
