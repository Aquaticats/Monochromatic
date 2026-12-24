//! What each system calls the place a deleted file goes:
//! "trash" on Linux,
//! "Trash" as macOS writes it in
//! English,
//! "Recycle Bin" on Windows.
//! Every word of the player a person reads takes it from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // systemTrashName.ts: trashName(system), moveToTrashLabel(system)
//! ```

/// What:
///     `pub enum System` is a value that is exactly one of these three;
///     `#[derive(..)]` writes "copy it",
///     "print it" and "compare it" for it.
/// Why:
///     The words are picked by a value,
///     so a test on Linux can ask for each system's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type System = 'linux' | 'mac' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum System {
    /// Linux and every other system that follows the freedesktop.org desktop rules.
    Linux,
    /// macOS.
    Mac,
    /// Windows.
    Windows,
}

/// What:
///     `pub const THIS_SYSTEM` is fixed while the program is built;
///     `cfg!(..)` is true or false for the system
///     it is built for.
/// Why:
///     The running player uses the words of its own system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_SYSTEM: System = process.platform === 'win32' ? 'windows' : process.platform === 'darwin' ? 'mac' : 'linux';
/// ```
pub const THIS_SYSTEM: System = if cfg!(windows) {
    System::Windows
} else if cfg!(target_os = "macos") {
    System::Mac
} else {
    System::Linux
};

/// What:
///     `pub const fn trash_name(system) -> &'static str` answers a text built into the program (`&'static str`);
///     `match` picks one per case.
/// Why:
///     A sentence says "the {name}".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashName = (system: System): string => ({ linux: 'trash', mac: 'Trash', windows: 'Recycle Bin' })[system];
/// ```
pub const fn trash_name(system: System) -> &'static str {
    return match system {
        System::Linux => "trash",
        System::Mac => "Trash",
        System::Windows => "Recycle Bin",
    };
}

/// What:
///     `pub const fn move_to_trash_label(system)` is the whole wording of the track menu's last row.
/// Why:
///     The menu keeps texts built into the program,
///     so the row is written out for each system here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moveToTrashLabel = (system: System): string => `Move to ${trashName(system)}`;
/// ```
pub const fn move_to_trash_label(system: System) -> &'static str {
    return match system {
        System::Linux => "Move to trash",
        System::Mac => "Move to Trash",
        System::Windows => "Move to Recycle Bin",
    };
}

/// Tests of each system's words,
/// in `system_trash_name_tests.rs`.
#[cfg(test)]
#[path = "system_trash_name_tests.rs"]
mod tests;
