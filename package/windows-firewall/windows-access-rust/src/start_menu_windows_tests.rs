//! Controls for listing Start menu shortcut targets on a real Windows machine.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `ComApartment` enters the COM apartment shortcut resolution needs.
use crate::com::{
    ComApartment,
    create_in_process,
};
/// `IPersistFile` saves and loads the Shell link object.
use windows::Win32::System::Com::IPersistFile;
/// `IShellLinkW`,
/// `ShellLink` and the common-programs identifier create and target a shortcut.
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms,
    IShellLinkW,
    ShellLink,
};
/// `HSTRING` owns the wide strings passed to COM methods.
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
        let _removed = std::fs::remove_file(&self.path);
    }
}

/// The system tests serialise their Start menu changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// A shortcut added under the common Programs folder is resolved to its target.
#[test]
fn start_menu_lists_the_added_shortcut() {
    let _guard = system_lock();
    let _com = ComApartment::new().expect("entering a COM apartment");
    let root = known_folder(&FOLDERID_CommonPrograms)
        .expect("finding the common Programs folder")
        .expect("this account has a common Programs folder");
    let name = format!("wfwc-build4-{}.lnk", crate::com::next_counter());
    let shortcut_path = root.join(name);
    let _cleanup = ShortcutCleanup {
        path: shortcut_path.clone(),
    };
    let target = std::env::current_exe().expect("this test's executable path");
    let target_text = target.to_string_lossy().to_string();
    let link: IShellLinkW =
        create_in_process(&ShellLink, "CoCreateInstance(ShellLink)").expect("creating ShellLink");
    let wide_target = HSTRING::from(target_text.as_str());
    // SAFETY: the wide target is null-terminated and lives through the call.
    unsafe { link.SetPath(PCWSTR(wide_target.as_ptr())) }.expect("setting the shortcut target");
    let persist: IPersistFile = link.cast().expect("querying IPersistFile");
    let shortcut_text = shortcut_path.to_string_lossy().to_string();
    let wide_shortcut = HSTRING::from(shortcut_text.as_str());
    // SAFETY: the wide path is null-terminated and lives through the call.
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
