//! What:
//!  The arguments and environment that make a commit open the suite's scripted editor.
//! Why:
//!  The wrapper runs real Git during commit preparation,
//!  and Git opens the editor named by `GIT_EDITOR`;
//!  the suite passes `-e` and the repository's scripted editor program,
//!  with an optional trailer flag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './editor-attempt-fixture.ts': editorOptions({ repository, trailer })
//! ```

/// What:
///  `OsString` is an owned text value in the operating system's own string form,
///  which on Unix keeps the raw bytes of a path or argument.
///  Its sibling `String` is guaranteed UTF-8 and cannot hold a path byte sequence the system accepts.
/// Why:
///  `editor_options` below builds the `GIT_EDITOR` value from a path's own bytes,
///  so the editor program path reaches Git exactly as the suite wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS strings are UTF-16; Node passes them to the OS as-is.
/// ```
use std::ffi::OsString;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  `editor_options` below borrows the repository's scripted editor program path and
///  copies its bytes into the environment value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// What:
///  The trailer environment variable name the scripted editor reads.
/// Why:
///  The editor appends `E2E-Editor-Checked: yes` only when this word is `1`.
pub const EDITOR_TRAILER_VARIABLE: &str = "E2E_EDITOR_TRAILER";

/// What:
///  The Git editor environment variable name Git reads.
/// Why:
///  Real Git starts the editor named in `GIT_EDITOR` while preparing a commit.
pub const GIT_EDITOR_VARIABLE: &str = "GIT_EDITOR";

/// What:
///  The argument that asks Git to edit the commit message.
/// Why:
///  The suite's editor is opened only for a commit that asks for an editor.
pub const EDIT_AND_OPEN_MESSAGE_ARGUMENT: &str = "-e";

/// What:
///  The value that turns the scripted editor's trailer on.
/// Why:
///  The TypeScript editor compares `E2E_EDITOR_TRAILER` with the exact text `1`.
pub const EDITOR_TRAILER_ENABLED_VALUE: &str = "1";

/// What:
///  Arguments and environment additions of a commit that opens the scripted editor.
/// Why:
///  `startAttempt` spreads these onto the wrapper invocation,
///  and a typed record keeps argument order and environment pairs explicit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorOptions {
    /// What:
    ///  Extra wrapper arguments to pass before the commit paths.
    pub extra_arguments: Vec<String>,
    /// What:
    ///  Environment variables to add to the attempt's environment.
    pub environment: Vec<(String, OsString)>,
}

/// What:
///  Build the commit option and editor environment for one attempt.
/// Why:
///  A commit that asks Git for an editor passes `-e` and `GIT_EDITOR`;
///  with the trailer flag it also sets `E2E_EDITOR_TRAILER=1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return {
///   extraArgs: ['-e'],
///   env: {
///     GIT_EDITOR: repository.scriptedEditorProgram,
///     ...(trailer ? { E2E_EDITOR_TRAILER: '1' } : {}),
///   },
/// };
/// ```
pub fn editor_options(
    scripted_editor_program: &Path,
    trailer: bool,
) -> EditorOptions {
    let mut environment: Vec<(String, OsString)> = vec![(
        GIT_EDITOR_VARIABLE.to_owned(),
        scripted_editor_program.as_os_str().to_os_string(),
    )];
    if trailer {
        environment.push((
            EDITOR_TRAILER_VARIABLE.to_owned(),
            OsString::from(EDITOR_TRAILER_ENABLED_VALUE),
        ));
    }
    return EditorOptions {
        extra_arguments: vec![EDIT_AND_OPEN_MESSAGE_ARGUMENT.to_owned()],
        environment,
    };
}
