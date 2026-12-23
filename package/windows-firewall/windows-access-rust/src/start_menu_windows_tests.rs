//! Controls for listing Start menu shortcut targets on a real Windows machine.

/// What:
///     `use super::*;` pulls every name of `start_menu_windows.rs` into this test module,
///     including `start_menu_programs` and `known_folder`,
///     and any private helper.
/// Why:
///     The test lists Start menu programs and asks for the common Programs folder through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as startMenuWindows from './start_menu_windows.ts';
/// ```
use super::*;

/// What:
///     `crate::com::{ ComApartment, create_in_process }` sets up COM:
///     `ComApartment` enters one COM apartment,
///     and `create_in_process` creates one COM object inside it.
/// Why:
///     `ShellLink` is a COM object,
///     so the test needs an apartment on this thread
///     and a call that builds the object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI COM initialization and CoCreateInstance.
/// ```
use crate::com::{
    ComApartment,
    create_in_process,
};
/// What:
///     `windows::Win32::System::Com::IPersistFile` is the COM interface that saves an object to a file.
/// Why:
///     A Shell link is written to its `.lnk` file through this interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI COM interface IPersistFile.
/// ```
use windows::Win32::System::Com::IPersistFile;
/// What:
///     `windows::Win32::UI::Shell::{ FOLDERID_CommonPrograms, IShellLinkW, ShellLink }`
///     are the identifier of the common Programs folder,
///     the Shell link object interface and its COM class.
/// Why:
///     The test creates a link in the common Programs folder and sets its target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI Shell link object and common Programs folder identifier.
/// ```
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms,
    IShellLinkW,
    ShellLink,
};
/// What:
///     `windows::core::{ HSTRING, Interface, PCWSTR }` own and lend the wide COM strings:
///     `HSTRING` owns one UTF-16 text,
///     `PCWSTR` lends a null-terminated pointer to it,
///     and `Interface::cast` asks a COM object for another of its interfaces.
/// Why:
///     The COM calls take wide string pointers,
///     and the link object must be queried as `IPersistFile` before it can save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string helpers and COM interface cast.
/// ```
use windows::core::{
    HSTRING,
    Interface,
    PCWSTR,
};

/// Deletes the shortcut this test created when the test ends or panics.
struct ShortcutCleanup {
    /// File path of the shortcut this test saved.
    path: std::path::PathBuf,
}

impl Drop for ShortcutCleanup {
    fn drop(&mut self) {
        // The shortcut holds only this test's target; a remove failure cannot
        // be returned from Drop, so the result is held and ignored.
        // `&self.path` lends the saved path to the remove call.
        let _removed = std::fs::remove_file(&self.path);
    }
}

/// The system tests serialise their Start menu changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    // `.lock()` blocks until no other test holds the shared mutex;
    // `.unwrap_or_else(|poisoned| return poisoned.into_inner())` recovers the guard after a panic.
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// A shortcut added under the common Programs folder is resolved to its target.
#[test]
fn start_menu_lists_the_added_shortcut() {
    // `let _guard = ...` holds the shared test lock until the function returns.
    let _guard = system_lock();
    // `ComApartment::new()` initializes COM on this thread;
    // `.expect("...")` unwraps the `Result` and panics with the message on failure.
    let _com = ComApartment::new().expect("entering a COM apartment");
    // Two `.expect(...)` calls unwrap two layers: the lookup must succeed
    // and this account must have a common Programs folder.
    let root = known_folder(&FOLDERID_CommonPrograms)
        .expect("finding the common Programs folder")
        .expect("this account has a common Programs folder");
    // `format!("...{}", ...)` builds a unique file name from the process-wide counter.
    let name = format!("wfwc-build4-{}.lnk", crate::com::next_counter());
    // `.join(name)` appends the file name to the folder path.
    let shortcut_path = root.join(name);
    // `ShortcutCleanup { path: shortcut_path.clone() }` moves a copy of the path into the guard
    // and `.clone()` keeps the original for the code below.
    let _cleanup = ShortcutCleanup {
        path: shortcut_path.clone(),
    };
    let target = std::env::current_exe().expect("this test's executable path");
    // `.to_string_lossy().to_string()` copies the path into owned text,
    // replacing any non-Unicode part.
    let target_text = target.to_string_lossy().to_string();
    // What:     `create_in_process(&ShellLink, "...")` creates the COM object named by `ShellLink`,
    //           and `.expect("...")` unwraps the `Result` into the `IShellLinkW` interface.
    // Why:      A saved Shell link is the only Start menu shortcut Windows lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = createInProcess(ShellLink, 'CoCreateInstance(ShellLink)');
    // ```
    let link: IShellLinkW =
        create_in_process(&ShellLink, "CoCreateInstance(ShellLink)").expect("creating ShellLink");
    // `HSTRING::from(...)` copies the target path into the owned wide string COM reads.
    let wide_target = HSTRING::from(target_text.as_str());
    // SAFETY: the wide target is null-terminated and lives through the call.
    unsafe { link.SetPath(PCWSTR(wide_target.as_ptr())) }.expect("setting the shortcut target");
    // `.cast()` queries the link object for its `IPersistFile` interface;
    // `.expect("...")` unwraps that query.
    let persist: IPersistFile = link.cast().expect("querying IPersistFile");
    let shortcut_text = shortcut_path.to_string_lossy().to_string();
    let wide_shortcut = HSTRING::from(shortcut_text.as_str());
    // SAFETY: the wide path is null-terminated and lives through the call.
    // `true` asks the save to remember the file, which the second parameter of `Save` means.
    unsafe { persist.Save(PCWSTR(wide_shortcut.as_ptr()), true) }.expect("saving the shortcut");
    let expected = target_text.to_lowercase();
    let programs = start_menu_programs().expect("listing Start menu programs");
    assert!(
        programs
            .iter()
            .any(|path| return path.to_lowercase() == expected),
        "saved shortcut target missing from {programs:?}"
    );
}
