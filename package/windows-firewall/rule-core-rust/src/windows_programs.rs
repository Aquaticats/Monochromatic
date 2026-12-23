//! What:
//!     Recognizing the programs that are Windows itself rather than one ordinary program file:
//!     `svchost.exe`,
//!     which runs many Windows services,
//!     and `System`,
//!     the core of Windows that opens shared folders and looks for other PCs.
//! Why:
//!     One place decides both names,
//!     so every command,
//!     screen and service call agrees which program is Windows itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type WindowsProgramRole = 'ordinary' | 'shared_service_host' | 'windows_itself';
//! export function windowsProgramRole(path: WindowsPath): WindowsProgramRole
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The classifier reads the path text and compares names without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `SYSTEM_PROGRAM_NAME` is the exact text Windows reports as the program of its core.
/// Why:
///     A person types `System` and Windows names its rule's program `System`,
///     while a real file called `System` or `system.exe` somewhere stays an ordinary program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_PROGRAM_NAME = "System";
/// ```
const SYSTEM_PROGRAM_NAME: &str = "System";
/// What:
///     `SHARED_SERVICE_HOST_FILE_NAME` is the file name of the program that runs many Windows services.
/// Why:
///     Allowing `svchost.exe` allows every service it hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_SERVICE_HOST_FILE_NAME = "svchost.exe";
/// ```
const SHARED_SERVICE_HOST_FILE_NAME: &str = "svchost.exe";

/// What:
///     `WindowsProgramRole` says what a refused program is:
///     an ordinary program file,
///     `svchost.exe`,
///     which runs many Windows services,
///     or `System`,
///     the core of Windows itself.
///     Its sibling is a bare bool,
///     which would not tell these two special programs apart.
/// Why:
///     Every caller needs its own part of this answer and no caller repeats the spelling of either name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowsProgramRole = 'ordinary' | 'shared_service_host' | 'windows_itself';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsProgramRole {
    /// A usual program file with its own path in a folder.
    Ordinary,
    /// `svchost.exe`,
    /// which runs many Windows services at once.
    SharedServiceHost,
    /// `System`,
    /// the core of Windows itself,
    /// reported without a file path.
    WindowsItself,
}

/// What:
///     `windows_program_role` classifies one refused program path.
/// Why:
///     Commands,
///     screens and the service ask this one function instead of checking names themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsProgramRole(path: WindowsPath): WindowsProgramRole
/// ```
pub fn windows_program_role(path: &WindowsPath) -> WindowsProgramRole {
    // `.as_str()` borrows the path text without copying it for the exact comparison below.
    let text: &str = path.as_str();
    // What: `text.eq_ignore_ascii_case(...)` compares the whole text without regard to letter case.
    // Why: Only the bare word System, with no folder and no extension, is Windows itself;
    //      a file called C:\Tools\System or System.exe stays an ordinary program.
    if text.eq_ignore_ascii_case(SYSTEM_PROGRAM_NAME) {
        // `WindowsProgramRole::WindowsItself` says this refused program is the core of Windows.
        return WindowsProgramRole::WindowsItself;
    }
    // `file_name()` gives the last path part or `None` for an empty path.
    let name: Option<&str> = path.file_name();
    // What: `if let Some(part) = name && ...` runs when the path has a last part that is svchost.exe.
    // Why: svchost.exe may sit in any folder and still runs many Windows services.
    if let Some(part) = name
        && part.eq_ignore_ascii_case(SHARED_SERVICE_HOST_FILE_NAME)
    {
        // `WindowsProgramRole::SharedServiceHost` says this file runs many Windows services.
        return WindowsProgramRole::SharedServiceHost;
    }
    // Every other path is an ordinary program file.
    return WindowsProgramRole::Ordinary;
}

/// What:
///     `is_shared_service_host` says whether a path is `svchost.exe`.
/// Why:
///     Allowing that one file allows every Windows service it hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSharedServiceHost(path: WindowsPath): boolean
/// ```
pub fn is_shared_service_host(path: &WindowsPath) -> bool {
    // `==` compares the small enum value, which is `Copy`.
    return windows_program_role(path) == WindowsProgramRole::SharedServiceHost;
}

/// What:
///     `is_windows_itself` says whether a path is `System`,
///     the core of Windows.
/// Why:
///     Screens explain it,
///     and no file,
///     signature or folder is looked up for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWindowsItself(path: WindowsPath): boolean
/// ```
pub fn is_windows_itself(path: &WindowsPath) -> bool {
    // `==` compares the small enum value, which is `Copy`.
    return windows_program_role(path) == WindowsProgramRole::WindowsItself;
}

/// What:
///     `windows_itself` is the place under which Windows names its core:
///     the word `System` and no path.
/// Why:
///     A person may decide on it before anything of it was stopped,
///     and the rule in Windows needs exactly this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const windowsItself = (): WindowsPath => new WindowsPath(SYSTEM_PROGRAM_NAME);
/// ```
pub fn windows_itself() -> WindowsPath {
    return WindowsPath::new(SYSTEM_PROGRAM_NAME);
}

/// What:
///     `is_never_asked_about` says whether a refusal of this program never opens a pop-up question.
/// Why:
///     Windows services and Windows itself stop for reasons no answer for one program should guess at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNeverAskedAbout(path: WindowsPath): boolean {
///   return windowsProgramRole(path) !== 'ordinary';
/// }
/// ```
pub fn is_never_asked_about(path: &WindowsPath) -> bool {
    // `matches!` is true for both special roles and false for an ordinary program.
    return matches!(
        windows_program_role(path),
        WindowsProgramRole::SharedServiceHost | WindowsProgramRole::WindowsItself
    );
}

/// What:
///     `mod tests` declares the sidecar test file `windows_programs_tests.rs` beside this file.
/// Why:
///     The classifier checks run on Linux without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `windows_programs_tests.rs` beside `windows_programs.rs`.
/// ```
#[cfg(test)]
#[path = "windows_programs_tests.rs"]
mod tests;
