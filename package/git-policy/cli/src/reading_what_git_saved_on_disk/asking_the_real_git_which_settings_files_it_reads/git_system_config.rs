//! What:
//!  The system configuration file that one real Git executable reads when `GIT_CONFIG_SYSTEM` is not set,
//!  learned once per executable identity and cached beside the `git version` cache.
//! Why:
//!  Git compiles the path in (`ETC_GITCONFIG`,
//! `/etc/gitconfig` for a build with prefix `/usr`,
//! and under the prefix
//!  for any other build,
//! resolved against the executable's own location in a runtime-prefix build),
//! so no reader may
//!  assume `/etc/gitconfig`.
//!  `git var GIT_CONFIG_SYSTEM` prints the path the executable would read,
//! with the environment's own overrides
//!  removed from its start,
//! so the path is a property of the executable's bytes and location,
//! which the identity of
//!  `git_version_cache` captures.
//!  An executable without an identity (a script,
//! a shim) or an answer that is not an absolute path is unknown,
//! and
//!  the readers then leave the question to Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const path = cached(identity, 'git-system-config') ?? (await run(realGit, ['var', 'GIT_CONFIG_SYSTEM'])); // undefined: unknown
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    FORWARD_TARGET_VARIABLE,
    environment_value,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::{
    BinaryIdentity,
    binary_identity,
    cache_directory,
    read_cached_text,
    store_cached_text,
};
use crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config_asking::ask_git_var_explaining;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The kind of the cache file that holds the compiled-in system configuration path.
pub const SYSTEM_CONFIG_KIND: &str = "git-system-config";

/// The kind of the cache file that holds the compiled-in system attributes path.
pub const SYSTEM_ATTRIBUTES_KIND: &str = "git-system-attributes";

/// The longest path the cache keeps and the question accepts.
const PATH_LIMIT: usize = 4096;

/// What:
///  The path text `git var GIT_CONFIG_SYSTEM` printed,
/// when it is one absolute path on one line.
/// Why:
///   Any other output (nothing,
/// a relative path,
/// several lines) is not a fact the readers can use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = stdout.endsWith('\n') && !stdout.slice(0, -1).includes('\n') && isAbsolute(stdout.slice(0, -1)) ? stdout.slice(0, -1) : undefined;
/// ```
pub fn parse_path_line(stdout: &[u8]) -> Option<PathBuf> {
    let line: &[u8] = stdout.strip_suffix(b"\n")?;
    if line.is_empty() || line.len() > PATH_LIMIT || line.contains(&b'\n') || line.contains(&0) {
        return None;
    }
    let path: PathBuf = PathBuf::from(std::str::from_utf8(line).ok()?);
    return if path.is_absolute() { Some(path) } else { None };
}

/// Start the executable at `real_git` with `var GIT_CONFIG_SYSTEM` and the environment's overrides removed.
fn ask_git(real_git: &Path) -> Option<Vec<u8>> {
    return ask_git_var(real_git, "GIT_CONFIG_SYSTEM");
}

/// Start the executable at `real_git` with `var GIT_ATTR_SYSTEM` and the environment's overrides removed.
fn ask_git_attributes(real_git: &Path) -> Option<Vec<u8>> {
    return ask_git_var(real_git, "GIT_ATTR_SYSTEM");
}

/// Start the executable at `real_git` with `var <variable>` and the environment's overrides removed.
fn ask_git_var(
    real_git: &Path,
    variable: &str,
) -> Option<Vec<u8>> {
    // What:     the answer, or nothing with the reason it gave nothing said in the wrapper's diagnostics.
    // Why:      `Option` cannot carry a reason, and issue 6540's failure could name no cause at all.
    let asked: Result<Vec<u8>, String> = ask_git_var_explaining(real_git, variable);
    if let Err(reason) = asked.as_ref() {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn("ask_git_var", reason.as_str());
    }
    return asked.ok();
}

/// What:
///  The system configuration path of the executable at `real_git`:
/// from the cache when the identity matches,
///  otherwise from `ask`,
/// recorded for the next start.
/// Why:
///   The question runs once per executable;
/// `ask` is a parameter so a control can count the starts and give a Git
///  whose prefix is not `/usr`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = (await readCache(dir, identity, kind)) ?? (await ask(realGit)); // undefined: unknown
/// ```
pub fn system_config_of(
    real_git: &Path,
    cache: Option<&Path>,
    ask: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Option<PathBuf> {
    return learned_path(real_git, cache, SYSTEM_CONFIG_KIND, ask);
}

/// What:
///  The system attributes file of the executable at `real_git`,
/// learned like the system configuration path.
/// Why:
///   `GIT_CONFIG_SYSTEM` moves the configuration file and nothing else:
/// the attributes file is at `$(prefix)/etc/gitattributes`
///  of that build,
/// which only the executable itself reports (`git var GIT_ATTR_SYSTEM`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = (await readCache(dir, identity, 'git-system-attributes')) ?? (await run(realGit, ['var', 'GIT_ATTR_SYSTEM'])); // undefined: unknown
/// ```
pub fn system_attributes_of(
    real_git: &Path,
    cache: Option<&Path>,
    ask: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Option<PathBuf> {
    return learned_path(real_git, cache, SYSTEM_ATTRIBUTES_KIND, ask);
}

/// A path the executable at `real_git` reports for itself,
/// cached under `kind` for its identity.
fn learned_path(
    real_git: &Path,
    cache: Option<&Path>,
    kind: &str,
    ask: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Option<PathBuf> {
    let identity: BinaryIdentity = binary_identity(real_git)?;
    if let Some(directory) = cache
        && let Some(text) = read_cached_text(directory, &identity, kind)
        && let Some(path) = parse_path_line(&[text.as_slice(), b"\n"].concat())
    {
        return Some(path);
    }
    let answered: Vec<u8> = ask(real_git)?;
    let path: PathBuf = parse_path_line(answered.as_slice())?;
    // The identity is taken again after the start, so an executable replaced during it is never recorded under the old one.
    if let Some(directory) = cache
        && binary_identity(real_git).as_ref() == Some(&identity)
    {
        store_cached_text(
            directory,
            &identity,
            kind,
            path.as_os_str().as_encoded_bytes(),
        );
    }
    return Some(path);
}

/// What:
///  `variables` with the forward-target variable added for `real_git` when the variables do not name one.
/// Why:
///   The wrapper process learns the system configuration path from the real Git named by that variable.
///  The environment `entry.rs` builds always carries it,
/// but a resident process (the service) and callers that hold only a
///  Git path and a bare overlay do not,
/// and without it every read there would decline;
/// the caller knows the Git it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = { [FORWARD_TARGET]: realGit, ...variables }; // the variables win when they name one
/// ```
pub fn with_real_git(
    variables: &[(OsString, OsString)],
    real_git: &Path,
) -> Vec<(OsString, OsString)> {
    let mut named: Vec<(OsString, OsString)> = variables.to_vec();
    if environment_value(variables, FORWARD_TARGET_VARIABLE).is_none() {
        named.push((
            OsString::from(FORWARD_TARGET_VARIABLE),
            real_git.as_os_str().to_os_string(),
        ));
    }
    return named;
}

/// What:
///  The system configuration path the Git a child would run reads,
/// learned from the forward-target variable the wrapper
///  puts in every child's environment.
/// Why:
///   `None` (no variable,
/// no identity,
/// no answer) makes the readers decline whenever the system file would be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = systemConfigFor(env); // undefined: unknown
/// ```
pub fn system_config_for(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    let target: OsString = environment_value(variables, FORWARD_TARGET_VARIABLE)?;
    return system_config_of(
        Path::new(&target),
        cache_directory(variables).as_deref(),
        &ask_git,
    );
}

/// What:
///  The system configuration path the callers of a reader learn before they build its scope,
///  or nothing when the environment says no such file is read.
/// Why:
///   The gate decides whether a real Git starts at all,
///  so it sits here,
///  beside the ask,
///  and not at each of the ten callers:
///  a caller that cannot ask passes `None` without a start.
///  A reader never asks this itself;
///  it is handed the answer
///  (`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
///  question 3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = readsTheCompiledInSystemFile(env) ? systemConfigFor(env) : undefined;
/// ```
pub(crate) fn system_default_for(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    if !crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::reads_the_compiled_in_system_file(variables) {
        return None;
    }
    return system_config_for(variables);
}

/// What:
///  The system attributes path the callers of a content decision learn before they build its environment,
///  or nothing when the environment says no such file is read.
/// Why:
///   `GIT_ATTR_NOSYSTEM` is a boolean whose bad value also closes the gate,
///  so a caller that cannot learn a path hands `None` and starts no Git at all;
///  the decision then reads the same two facts it read before,
///  and never asks this question itself
///  (`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
///  question 6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = readsTheSystemAttributesFile(env) ? systemAttributesFor(env) : undefined;
/// ```
pub(crate) fn system_attributes_default_for(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    if !reads_the_system_attributes_file(variables) {
        return None;
    }
    return system_attributes_for(variables);
}

/// What:
///  Whether the Git these variables name reads its system attributes file.
/// Why:
///   `GIT_ATTR_NOSYSTEM` is a boolean like `GIT_CONFIG_NOSYSTEM`,
///  and a value it cannot parse is the third answer:
///  Git refuses rather than reading or ignoring the file,
///  so no path is learned and none is started.
///  `crate::system_attributes_from` reads the same value for the decision's own gate,
///  so the two answers agree for every spelling a control hands them
///  (`worktree_clean_content_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = parseBool(env.GIT_ATTR_NOSYSTEM) === false;
/// ```
fn reads_the_system_attributes_file(variables: &[(OsString, OsString)]) -> bool {
    // What: the last setting of `GIT_ATTR_NOSYSTEM`, which is the one a child would run with.
    // Why:  a later entry of a list overrides an earlier one, as it does for a child's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = [...variables].reverse().find(([name]) => name === 'GIT_ATTR_NOSYSTEM')?.[1];
    // ```
    let mut switch: Option<&OsString> = None;
    for (name, value) in variables.iter().rev() {
        if name == "GIT_ATTR_NOSYSTEM" {
            switch = Some(value);
            break;
        }
    }
    // What: whether that value turns the file off, read the way Git reads a boolean.
    // Why:  absent and empty are false, and a value Git cannot parse is unknown, which starts nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const disabled = switch === undefined || switch === '' ? false : parseBool(switch);
    // ```
    let disabled: Option<bool> = match switch {
        None => Some(false),
        Some(value) if value.is_empty() => Some(false),
        Some(value) => {
            crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::parse_bool(Some(value.as_encoded_bytes()))
        }
    };
    return disabled == Some(false);
}

/// What:
///  The system attributes path the Git a child would run reads,
/// learned from the forward-target variable.
/// Why:
///   `None` (no variable,
/// no identity,
/// no answer) makes the content decision refuse whenever that file would be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = systemAttributesFor(env); // undefined: unknown
/// ```
pub fn system_attributes_for(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    let target: OsString = environment_value(variables, FORWARD_TARGET_VARIABLE)?;
    return system_attributes_of(
        Path::new(&target),
        cache_directory(variables).as_deref(),
        &ask_git_attributes,
    );
}

#[cfg(test)]
#[path = "git_system_config_tests.rs"]
mod tests;
