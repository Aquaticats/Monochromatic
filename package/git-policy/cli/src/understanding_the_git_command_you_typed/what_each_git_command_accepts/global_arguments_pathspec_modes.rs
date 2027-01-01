//! What:
//!  The pathspec-mode options of a global prefix:
//!  which of them the caller wrote,
//!  what the prefix is without them,
//!  and the two request methods that set and apply a request's own pathspecs.
//! Why:
//!  A mode the caller chose governs the caller's own pathspecs and never one the wrapper generated,
//! and a generated pathspec must reach Git without a mode that would redirect it.
//!  The scan reads the value a separated-value option consumes as a value,
//! so a directory that spells a mode option is still that directory.
//!  It is kept out of `global_arguments.rs` so each file stays inside the line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pathspecModeOptions(['-C', 'dir', '--icase-pathspecs']); // ['--icase-pathspecs']
//! withoutPathspecModeOptions(['-C', 'dir', '--icase-pathspecs']); // ['-C', 'dir']
//! ```

/// The option list that knows a value-taking global from a flag,
/// which the pathspec-mode scan reads to skip a value.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_the_option_tables::takes_value;
/// The pathspec-mode variables a request with its own pathspecs removes.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::conflict_side_modes::MODE_VARIABLES;
/// The request whose pathspecs the two methods below declare and apply.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
/// `OsString` is owned operating-system text.
use std::ffi::OsString;

/// What:
///  The caller's global prefix without the options that set a pathspec mode.
/// Why:
///   A mode the caller chose governs the caller's own pathspecs,
/// never a pathspec the wrapper generated:
///  under `--icase-pathspecs` the wrapper's `:(top,literal)a.txt` matches `A.txt` too,
///  under `--literal-pathspecs` it names a file that is not there,
///  and the two together make Git refuse every pathspec.
///  A value a separated-value option consumes is kept,
///  so a directory that spells a mode option is still that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutPathspecModeOptions = (prefix: string[]) => prefix.filter((token, index) => isValue(prefix, index) || !MODE_OPTIONS.includes(token));
/// ```
pub fn without_pathspec_mode_options(global_prefix: &[OsString]) -> Vec<OsString> {
    let mut kept: Vec<OsString> = Vec::with_capacity(global_prefix.len());
    // True while the token being visited is the value of the separated-value option before it.
    let mut is_value: bool = false;
    for token in global_prefix {
        if is_value {
            is_value = false;
            kept.push(token.clone());
            continue;
        }
        is_value = takes_value(token.as_encoded_bytes());
        if is_value || !is_pathspec_mode_option(token.as_encoded_bytes()) {
            kept.push(token.clone());
        }
    }
    return kept;
}

/// What:
///  The caller's pathspec-mode options,
/// in the order the caller wrote them.
/// Why:
///   A private index start runs without the caller's global prefix (`GitRequest::without_prefix`),
/// so the caller's own pathspecs reach Git without the mode the caller chose:
///  `--noglob-pathspecs commit -- 'st*r.txt'` then stages the untracked `stxr.txt`,
///  and `--icase-pathspecs commit -- a.txt` misses a staged `A.TXT`.
///  A mode the caller set as a variable is already in the environment of every private start;
/// the mode written as an option is forwarded by this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathspecModeOptions = (prefix: string[]) => prefix.filter((token) => MODE_OPTIONS.includes(token));
/// ```
pub fn pathspec_mode_options(global_prefix: &[OsString]) -> Vec<OsString> {
    let mut kept: Vec<OsString> = Vec::new();
    // True while the token being visited is the value of the separated-value option before it, so a directory that spells a
    // mode option is still that directory and not a mode.
    let mut is_value: bool = false;
    for token in global_prefix {
        if is_value {
            is_value = false;
            continue;
        }
        is_value = takes_value(token.as_encoded_bytes());
        if !is_value && is_pathspec_mode_option(token.as_encoded_bytes()) {
            kept.push(token.clone());
        }
    }
    return kept;
}

/// What:
///  Whether Git reads this token as a global option that sets a pathspec mode.
/// Why:
///   `conflict_side_modes::MODE_OPTIONS` names those five options for the conflict-side guard,
/// and this file reads the same list rather than keeping a second one that could disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPathspecModeOption = (token: string) => MODE_OPTIONS.includes(token);
/// ```
fn is_pathspec_mode_option(token: &[u8]) -> bool {
    for option in crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::conflict_side_modes::MODE_OPTIONS {
        if token == option.as_bytes() {
            return true;
        }
    }
    return false;
}

/// The two request methods that need the maps and scans of this folder.
impl GitRequest {
    /// What:
    ///  This request with its pathspecs declared the wrapper's own:
    /// every pathspec-mode variable is removed from its environment and,
    /// when it forwards the caller's global options,
    /// every option that sets a mode is left out of them.
    /// Why:
    ///   A pathspec the wrapper writes is the wrapper's own,
    /// so no mode the caller set may change which paths it selects:
    ///  with `GIT_ICASE_PATHSPECS=1`,
    /// `:(top,literal)a.txt` matches `A.txt` too,
    ///  and `git reset` or `git rm` then changes an entry the batch never selected.
    ///  No option turns case-insensitive matching off:
    /// measured against Git 2.56.0,
    /// `--no-icase-pathspecs` is an unknown global.
    ///  Git also refuses two modes at once:
    /// `GIT_LITERAL_PATHSPECS=1` beside `GIT_ICASE_PATHSPECS=1` stops it with
    ///  "global 'literal' pathspec setting is incompatible with all other global pathspec settings",
    /// and `GIT_GLOB_PATHSPECS=1` beside `GIT_NOGLOB_PATHSPECS=1` with
    ///  "global 'glob' and 'noglob' pathspec settings are incompatible".
    ///  `GIT_ICASE_PATHSPECS=1` alone makes `git ls-tree` refuse every pathspec
    ///  ("pathspec magic not supported by this command:
    /// 'icase'").
    ///  A mode the caller wrote as a global option reaches a generated pathspec no more than a variable does,
    ///  so `full_arguments` drops those options here.
    pub fn own_pathspecs(mut self) -> Self {
        self.own_pathspecs = true;
        for name in MODE_VARIABLES {
            self.unset.push(OsString::from(name));
        }
        return self;
    }

    /// What:
    ///  The complete argument list Git receives:
    /// the caller's global options,
    /// then this request's own.
    /// Why:
    ///   One place decides which of the caller's globals reach a start,
    ///  so no route can forget that a generated pathspec must not run under a mode the caller chose.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fullArguments = (request: GitRequest, prefix: string[]) => [...(request.withoutPrefix ? [] : request.ownPathspecs ? withoutPathspecModeOptions(prefix) : prefix), ...request.arguments];
    /// ```
    pub fn full_arguments(
        &self,
        global_prefix: &[OsString],
    ) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        if !self.without_prefix {
            if self.own_pathspecs {
                arguments.extend(without_pathspec_mode_options(global_prefix));
            } else {
                arguments.extend(global_prefix.iter().cloned());
            }
        }
        arguments.extend(self.repository_selection.iter().cloned());
        arguments.extend(self.arguments.iter().cloned());
        return arguments;
    }
}
