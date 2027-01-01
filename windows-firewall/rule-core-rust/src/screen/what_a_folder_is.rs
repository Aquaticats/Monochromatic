//! What:
//!     What a person should know about a folder before deciding on all programs in it:
//!     that it is only a link to another folder,
//!     and that Windows itself is in it.
//! Why:
//!     The number of programs alone does not tell.
//!     Blocking `C:\Windows`,
//!     or an innocent looking link to it,
//!     stops the services through which every other program finds anything on the internet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function whatAFolderIs(typed: WindowsPath, real?: WindowsPath, windowsFolder?: WindowsPath): WhatAFolderIs
//! export function withWhatTheFolderIs(screen: Screen, action: Action, folder: WhatAFolderIs): Screen
//! ```

/// What:
///     `crate::rule::Action` says whether the folder is about to be allowed or blocked.
/// Why:
///     The warning says what happens to Windows,
///     which is the opposite in the two cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from '../rule.ts';
/// ```
use crate::rule::Action;
/// What:
///     `crate::screen::question::confirmation_anyway_question` asks for `y` with the word "anyway".
/// Why:
///     It is the question for `svchost.exe` and `System` too,
///     and a folder with Windows in it is no smaller step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationAnywayQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_anyway_question;
/// What:
///     `crate::screen::{ Line, Screen, Span }` are a line of a screen,
///     the whole screen and a piece of text within a line.
/// Why:
///     The two paths of a link are pieces that must not be cut at the end of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Screen, Span } from './screen.ts';
/// ```
use crate::screen::{
    Line,
    Screen,
    Span,
};
/// What:
///     `crate::windows_path::WindowsPath` is a path compared without regard to the size of letters.
/// Why:
///     `c:\windows` and `C:\Windows` are the same folder and no link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `SERVICES_OF_WINDOWS` is where in the folder of Windows the program lies that runs its services.
/// Why:
///     A folder that holds this program holds what the rest of the PC depends on.
///     A folder of Windows without it,
///     such as the one with the help files,
///     needs no warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICES_OF_WINDOWS = 'System32\\svchost.exe';
/// ```
const SERVICES_OF_WINDOWS: &str = r"System32\svchost.exe";

/// What:
///     `WhatAFolderIs` holds the two facts.
///     `Default` gives a folder with nothing to say about.
/// Why:
///     The command finds them out,
///     and the question says them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAFolderIs = { typed: WindowsPath; leadsTo?: WindowsPath; holdsWindows: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhatAFolderIs {
    /// The folder as the person named it.
    pub typed: WindowsPath,
    /// The folder it leads to when it is a link or lies behind one,
    /// and `None` for an ordinary folder.
    pub leads_to: Option<WindowsPath>,
    /// Whether the program that runs the services of Windows is in it.
    pub holds_windows: bool,
}

/// What:
///     `what_a_folder_is` finds both facts from three paths:
///     what was typed,
///     where it really is and where Windows is.
///     A path that could not be found out is `None`,
///     and then nothing is claimed.
/// Why:
///     Asking Windows for the paths needs Windows,
///     and deciding from them does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAFolderIs(typed: WindowsPath, real?: WindowsPath, windowsFolder?: WindowsPath): WhatAFolderIs
/// ```
pub fn what_a_folder_is(
    typed: &WindowsPath,
    real: Option<WindowsPath>,
    windows_folder: Option<&WindowsPath>,
) -> WhatAFolderIs {
    // `is_some_and` is false for `None` and otherwise asks the closure.
    let holds_windows: bool = windows_folder.is_some_and(|windows| {
        let services: WindowsPath =
            WindowsPath::new(format!(r"{}\{SERVICES_OF_WINDOWS}", windows.as_str()).as_str());
        return services.is_in_folder(real.as_ref().unwrap_or(typed));
    });
    return WhatAFolderIs {
        typed: typed.clone(),
        // `filter` turns `Some` into `None` when the closure says no.
        leads_to: real.filter(|place| return !same_folder(place, typed)),
        holds_windows,
    };
}

/// What:
///     `same_folder` compares two folders without a backslash at their end.
/// Why:
///     `C:\Games\` is the same folder as `C:\Games`,
///     and nobody should read that one is a link to the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFolder(one: WindowsPath, other: WindowsPath): boolean
/// ```
fn same_folder(
    one: &WindowsPath,
    other: &WindowsPath,
) -> bool {
    return one
        .as_str()
        .trim_end_matches('\\')
        .eq_ignore_ascii_case(other.as_str().trim_end_matches('\\'));
}

/// What:
///     `with_what_the_folder_is` adds the facts to the question about a folder.
///     `mut screen` lets the finished screen be changed instead of built again.
/// Why:
///     Most folders have neither,
///     and their question stays as it was accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withWhatTheFolderIs(screen: Screen, action: Action, folder: WhatAFolderIs): Screen
/// ```
pub fn with_what_the_folder_is(
    mut screen: Screen,
    action: Action,
    folder: &WhatAFolderIs,
) -> Screen {
    if folder.holds_windows {
        let warning: &str = if action == Action::Block {
            "  Windows itself is in this folder. Without its services most programs find nothing on the internet."
        } else {
            "  Windows itself is in this folder. Every part of it will be able to use the internet."
        };
        // The last line of the screen is the empty one before the question.
        let before_the_gap: usize = screen.lines.len().saturating_sub(1);
        screen.lines.insert(before_the_gap, Line::plain(warning));
        screen.question = Some(confirmation_anyway_question());
    }
    if let Some(place) = &folder.leads_to {
        screen.lines.insert(
            0,
            Line::new(Vec::from([
                Span::plain("  "),
                Span::unbreakable(folder.typed.as_str()),
                Span::plain(" leads to "),
                Span::unbreakable(place.as_str()),
                Span::plain("."),
            ])),
        );
    }
    return screen;
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     Links and the folder of Windows are only paths here,
///     so the tests need neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `what_a_folder_is.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "what_a_folder_is_tests.rs"]
mod tests;
