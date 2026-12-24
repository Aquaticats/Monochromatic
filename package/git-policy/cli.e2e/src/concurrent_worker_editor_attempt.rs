//! What:
//!  The editor options that drive a worker commit attempt.
//! Why:
//!  `editor-attempt-fixture.ts` returns `-e` and the editor environment,
//!  and a worker attempt takes a text environment map;
//!  this module reuses `commit_helper_editor_attempt` and converts its values at the worker boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './editor-attempt-fixture.ts': editorOptions({ repository, trailer })
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::commit_helper_editor_attempt::editor_options;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::Path;

/// What:
///  Extra arguments and environment additions for a worker commit attempt.
/// Why:
///  `start_attempt` accepts one argument vector and one complete environment map,
///  so the editor options are carried as typed values rather than loose pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { extraArgs: readonly string[]; env: Readonly<Record<string, string>> }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerEditorAttempt {
    /// Extra wrapper arguments to pass before the commit selection.
    pub extra_arguments: Vec<String>,
    /// Environment variables to add to the attempt environment.
    pub environment: BTreeMap<String, String>,
}

/// What:
///  Build the worker's editor arguments and environment additions.
/// Why:
///  The TypeScript scenario spreads `editorOptions` onto `startAttempt`;
///  reusing the captured editor helper keeps one source for `-e`,
///  `GIT_EDITOR` and the optional trailer flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { extraArgs, env } = editorOptions({ repository, trailer });
/// ```
pub fn editor_attempt_for_worker(
    scripted_editor_program: &Path,
    trailer: bool,
) -> Result<WorkerEditorAttempt, String> {
    let options = editor_options(scripted_editor_program, trailer);
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in options.environment {
        let text = match value.into_string() {
            Ok(text) => text,
            Err(_) => {
                return Err(format!(
                    "the editor environment value for {name} is not UTF-8"
                ));
            }
        };
        environment.insert(name, text);
    }
    return Ok(WorkerEditorAttempt {
        extra_arguments: options.extra_arguments,
        environment,
    });
}
