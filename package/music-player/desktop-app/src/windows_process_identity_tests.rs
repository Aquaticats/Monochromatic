//! Asks Windows which id this test process has after the player named it.
//! It needs no signed-in desktop and stores nothing.

use super::*;

/// What:
///     The Windows function that answers the id a process has given itself,
///     and `CoTaskMemFree`,
///     which gives back the memory of the answer.
/// Why:
///     The test reads what Windows holds,
///     not what the player meant to set.
use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::GetCurrentProcessExplicitAppUserModelID};

/// The id Windows holds for this process is the one the player's notifications use.
#[test]
fn windows_holds_the_players_id_for_this_process() {
    name_this_process();
    // SAFETY: the call takes nothing and answers a terminated text that is read once and then freed.
    let held = unsafe {
        let text = GetCurrentProcessExplicitAppUserModelID().expect("the process has no id");
        let held = text.to_string().expect("the id is not UTF-16");
        CoTaskMemFree(Some(text.as_ptr().cast()));
        held
    };
    assert_eq!(held, crate::identity::WINDOWS_APP_USER_MODEL_ID);
}
