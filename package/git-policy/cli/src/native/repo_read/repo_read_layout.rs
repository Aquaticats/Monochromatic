//! What:
//!  The repository location that `git rev-parse --path-format=absolute --is-bare-repository --git-dir --git-common-dir
//!  --show-toplevel --show-prefix` prints,
//! found from the file system without a Git process.
//! Why:
//!  Every wrapped command asks for it,
//! and it is the only extra Git start of most forwarded commands.
//!  The reader walks up from the directory looking for `.git`,
//! checks what Git checks for the plain layouts
//!  (a valid `HEAD`,
//! the objects and refs directories,
//! files ref storage,
//! a known object format,
//! the owner of every
//!  path,
//! no `core.bare` that is true and no `core.worktree` in any scope),
//! and returns `None` for everything else,
//! which
//!  sends the caller to Git:
//! a bare repository,
//! `GIT_*` variables,
//! a symbolic link,
//! another file system,
//! reftable,
//! an
//!  unknown extension,
//! a submodule that sets `core.worktree`.
//!  With `extensions.worktreeConfig` on,
//! the worktree's own `config.worktree` is read too,
//! as Git reads it
//!  (`Documentation/config/extensions.adoc`;
//! `read_and_verify_repository_format` in `setup.c` of Git 2.56.0):
//!  its `core.bare` overrides the common file's,
//! its entries are checked like the common file's,
//! and its includes are
//!  scanned and never interpreted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layout: RepoLayout | undefined = readLayout({ globalPrefix, overlay }); // undefined: ask Git
//! ```

use crate::private_storage::read_regular_file;
use crate::repo_read_config_scan::{
    ScopeEnvironment,
    discovery_key,
    entries_avoid_keys,
    outer_scopes_avoid_keys,
};
use crate::repo_read_config_text::{
    CONFIG_TEXT_LIMIT,
    ConfigEntry,
    parse_config_text,
};
use crate::repo_read_config_typed::{
    entries_are_accepted,
    environment_is_accepted,
    outer_scopes_are_accepted,
};
pub(crate) use crate::repo_read_layout_disk_and_directory_facts::start_directory;
use crate::repo_read_layout_disk_and_directory_facts::{
    device_of,
    has_git_directory_entries,
    has_git_directory_entries_split,
    owned_by_current_user,
    small_file,
    start_directory_after_every_option,
};
pub use crate::repo_read_layout_environment_rules::{
    WRAPPER_ENVIRONMENT_PREFIX,
    env_config_avoids,
};
pub(crate) use crate::repo_read_layout_environment_rules::{
    effective_environment,
    environment_is_plain,
};
pub use crate::repo_read_layout_git_entry_and_head::dot_git_target;
use crate::repo_read_layout_git_entry_and_head::head_is_valid;
use crate::repo_read_layout_repository_format::{
    WORKTREE_CONFIG_NAME,
    format_of,
    without_false_bare,
    worktree_entries,
};
pub use crate::repo_read_object_format::ObjectFormat;
use crate::the_switch_that_turns_the_answers_off::enabled;
/// The repository shape Git answered for this invocation.
use crate::worktree_identity::WorktreeIdentity;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Where one worktree and its repository are,
/// as Git reports them with absolute paths.
/// Why:
///   One value answers the location,
/// the Git paths and the object format queries of a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepoLayout = { gitDir: string; commonDir: string; worktreeRoot: string; prefix: Uint8Array; objectFormat: 'sha1' | 'sha256' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoLayout {
    /// The real path of the worktree's Git directory.
    pub git_dir: PathBuf,
    /// The real path of the directory that holds the objects and the shared refs.
    pub common_dir: PathBuf,
    /// The real path of the worktree's top level.
    pub worktree_root: PathBuf,
    /// The start directory below the top level,
    /// with a trailing `/`,
    /// or empty at the top level.
    pub prefix: Vec<u8>,
    /// The object hash of the repository.
    pub object_format: ObjectFormat,
}

/// What:
///  The start directory below the worktree top,
///  with a trailing `/`,
/// or nothing when the start directory is not below it.
/// Why:
///   Git prints the prefix of the directory its command starts in,
/// and two callers build it here: the walk-up reader that found the worktree,
///  and the reader that is handed the directory names Git answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prefixBelow(start: string, worktree: string): Uint8Array | undefined;
/// ```
fn prefix_below(
    start: &Path,
    worktree: &Path,
) -> Option<Vec<u8>> {
    let relative: &Path = start.strip_prefix(worktree).ok()?;
    let mut prefix: Vec<u8> = Vec::new();
    for component in relative.components() {
        prefix.extend_from_slice(component.as_os_str().as_encoded_bytes());
        prefix.push(b'/');
    }
    return Some(prefix);
}

/// What:
///  Check the discovered Git directory and build the layout.
/// Why:
///   Everything beyond the plain layout returns `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(start: string, worktree: string, gitDir: string, fromFile: boolean): RepoLayout | undefined;
/// ```
fn finish(
    start: &Path,
    worktree: &Path,
    entry: (PathBuf, bool),
    scope: &ScopeEnvironment,
    typed: bool,
) -> Option<RepoLayout> {
    let (target, from_file) = entry;
    let git_dir: PathBuf = std::fs::canonicalize(target).ok()?;
    let dot_git: PathBuf = worktree.join(".git");
    let owners_ok: bool = owned_by_current_user(worktree)
        && owned_by_current_user(git_dir.as_path())
        && (!from_file || owned_by_current_user(dot_git.as_path()));
    if !owners_ok {
        return None;
    }
    let common_dir: PathBuf =
        match crate::common_directory_of_a_git_directory::bytes_named(git_dir.as_path()) {
            // Git strips every trailing carriage return and line feed here too (`get_common_dir_noenv` in `path.c`).
            Ok(Some(bytes)) => std::fs::canonicalize(
                git_dir.join(
                    String::from_utf8(bytes)
                        .ok()?
                        .trim_end_matches(['\r', '\n']),
                ),
            )
            .ok()?,
            // No `commondir` file leaves the Git directory its own common directory.
            Ok(None) => git_dir.clone(),
            // The name holds something this command cannot read as a plain file, so nothing here decides what the repository is
            //  and the caller asks Git.
            Err(_refused) => return None,
        };
    if git_dir.join("reftable").exists()
        || common_dir.join("reftable").exists()
        || !has_git_directory_entries_split(&git_dir, &common_dir)
    {
        return None;
    }
    let config_bytes: Vec<u8> = read_regular_file(
        common_dir.join("config").as_path(),
        CONFIG_TEXT_LIMIT as u64,
    )
    .ok()?;
    let entries: Vec<ConfigEntry> = parse_config_text(config_bytes.as_slice())?;
    let (object_format, worktree_config): (ObjectFormat, bool) = format_of(entries.as_slice())?;
    let worktree_path: PathBuf = git_dir.join(WORKTREE_CONFIG_NAME);
    let per_worktree: Vec<ConfigEntry> = worktree_entries(git_dir.as_path(), worktree_config)?;

    // The repository's own file carries `bare = false` after `init`; that spelling is the plain layout. With the
    // per-worktree file on, the last `core.bare` of the two files decides, and a `true` there is a bare repository.
    let [discoverable, worktree_discoverable] =
        without_false_bare([entries.as_slice(), per_worktree.as_slice()])?;
    let local_ok: bool = entries_avoid_keys(
        discoverable.as_slice(),
        common_dir.join("config").as_path(),
        scope.home.as_deref(),
        0,
        &discovery_key,
    )? && entries_avoid_keys(
        worktree_discoverable.as_slice(),
        worktree_path.as_path(),
        scope.home.as_deref(),
        0,
        &discovery_key,
    )?;
    if !local_ok || !outer_scopes_avoid_keys(scope, &discovery_key)? {
        return None;
    }
    // Git types many keys for every command and fails, or warns, on a value that does not fit; the readers leave
    // such a repository to Git, which words its own failure.
    // The callers that ask for no typed proof need the structure of the layout and no diagnostic about values:
    //  they do not rely on an earlier command having validated every value (see `read_layout_after_success`).
    let typed_ok: bool = !typed
        || (entries_are_accepted(
            entries.as_slice(),
            common_dir.join("config").as_path(),
            scope.home.as_deref(),
            0,
        )? && entries_are_accepted(
            per_worktree.as_slice(),
            worktree_path.as_path(),
            scope.home.as_deref(),
            0,
        )? && outer_scopes_are_accepted(scope)?);
    if !typed_ok {
        return None;
    }
    let head: String = small_file(git_dir.join("HEAD").as_path())?;
    if !head_is_valid(head.as_str(), object_format) {
        return None;
    }
    let prefix: Vec<u8> = prefix_below(start, worktree)?;
    return Some(RepoLayout {
        git_dir,
        common_dir,
        worktree_root: worktree.to_path_buf(),
        prefix,
        object_format,
    });
}

/// What:
///  The layout of the repository a command run with `global_prefix` and `overlay` starts in,
///  or `None` when Git must be asked.
/// Why:
///   This is the one entry point the callers use;
/// it never errors,
/// because "cannot tell" and "not a repository" both
///  mean "ask Git",
/// which words the failure itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayout(globalPrefix, overlay); // undefined: ask Git
/// ```
pub fn read_layout(
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> = effective_environment(overlay);
    if !environment_is_plain(variables.as_slice()) || !environment_is_accepted(variables.as_slice())
    {
        return None;
    }
    let start: PathBuf = start_directory(global_prefix)?;
    return walk_up(start.as_path(), &scope_of(variables.as_slice()), true);
}

/// What:
///  The read with its environment injected:
/// the variables Git would see and the configuration scope facts.
/// Why:
///   The controls run in a process whose own environment and home they must not depend on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutWith(start, variables, scope); // undefined: ask Git
/// ```
pub fn read_layout_with(
    start: &Path,
    variables: &[(OsString, OsString)],
    scope: &ScopeEnvironment,
) -> Option<RepoLayout> {
    if !environment_is_plain(variables) || !environment_is_accepted(variables) {
        return None;
    }
    return walk_up(std::fs::canonicalize(start).ok()?.as_path(), scope, true);
}

/// What:
///  The same read for a command run in `directory` without global options.
/// Why:
///   The transaction Git requests name their directory and leave the invocation's global options out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutIn(directory, overlay); // undefined: ask Git
/// ```
pub fn read_layout_in(
    directory: &Path,
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> = effective_environment(overlay);
    return read_layout_with(
        directory,
        variables.as_slice(),
        &scope_of(variables.as_slice()),
    );
}

/// What:
///  The layout for a caller that follows a Git command that exited with status 0 and needs the structure of the repository
///  but not a diagnostic about its configuration values.
/// Why:
///   `read_layout_in` leaves a repository to Git when any configuration value is one Git types for every command and the
///  reader cannot prove it accepts (a key such as `diff.dirstat` is one).
/// That proof guards the wording of a failure Git would give for a malformed value,
/// and a caller that follows a command that succeeded,
/// or that needs no valid configuration,
/// has none to give.
/// This is not a certificate that every value is valid:
/// the files are read again,
/// not the snapshot the earlier command saw,
/// and a successful command types only the keys it consults.
/// The structure checks (owner,
/// object format,
///  `core.bare`,
/// `core.worktree`,
/// reftable,
/// `HEAD`) still apply,
/// because they decide whether the files mean what the reader takes them to mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutAfterSuccess(directory, overlay); // undefined: the files are not a plain layout
/// ```
pub fn read_layout_after_success(
    directory: &Path,
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> = effective_environment(overlay);
    if !environment_is_plain(variables.as_slice()) {
        return None;
    }
    return walk_up(
        std::fs::canonicalize(directory).ok()?.as_path(),
        &scope_of(variables.as_slice()),
        false,
    );
}

/// What:
///  The layout for a caller that follows a successful command and holds the environment and the configuration scope itself.
/// Why:
///   The merges from objects read `attr.tree` with the variables their Git children get,
/// which the process environment alone does
///  not say (the service adds an overlay);
/// the controls give a hermetic scope the same way `read_layout_with` takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutAfterSuccessWith(start, variables, scope); // undefined: ask Git
/// ```
pub fn read_layout_after_success_with(
    start: &Path,
    variables: &[(OsString, OsString)],
    scope: &ScopeEnvironment,
) -> Option<RepoLayout> {
    if !environment_is_plain(variables) {
        return None;
    }
    return walk_up(std::fs::canonicalize(start).ok()?.as_path(), scope, false);
}

/// What:
///  The layout for a caller that runs after a Git command succeeded that was given the same global options and environment,
///  for a command that starts where `global_prefix` says.
/// Why:
///   The two query-driven LFS pushes plan their upload through Git queries first,
/// and read the layout only once those queries exited with status 0
/// (an interactive push may hold settings read earlier),
/// so the diagnostic the typed proof guards has been Git's to give;
/// the files are read again,
/// and a plan that cannot be narrowed is still pushed by `git-lfs` and Git.
/// They take `-C` options like `read_layout`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutAfterSuccessFor(globalPrefix, overlay); // undefined: the files are not a plain layout
/// ```
pub fn read_layout_after_success_for(
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> = effective_environment(overlay);
    if !environment_is_plain(variables.as_slice()) {
        return None;
    }
    let start: PathBuf = start_directory(global_prefix)?;
    return walk_up(start.as_path(), &scope_of(variables.as_slice()), false);
}

/// What:
///  The layout of the repository an invocation already located,
///  built from the two directory names and the worktree top Git answered,
///  for a command line the walk-up reader declines.
/// Why:
///   A command line that names its repository with `--git-dir`,
/// `--work-tree`,
/// `-c` or a `GIT_` variable leaves `start_directory` no directory to walk from,
///  and a `-c` can move the worktree (`core.worktree`) in a way no walk over the command line can follow.
///  The location Git answered already holds both directories and the worktree top,
///  resolved once for this very command line,
///  so the object format is the only fact left,
/// and it is read from the common directory's own configuration file,
///  the file Git reads it from (`read_repository_format` in `setup.c`).
///  Nothing here checks the structure the walk-up reader checks:
/// a repository Git located needs no second opinion on its owner,
///  its `HEAD`, or its extensions,
/// and an object format this reader cannot read leaves the caller to Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = layoutFromIdentity(identity, globalPrefix, overlay); // undefined: not a worktree, or a configuration this reader cannot read
/// ```
pub(crate) fn layout_from_identity(
    identity: &WorktreeIdentity,
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let (git_dir, common_dir, worktree_root): (&PathBuf, &PathBuf, &PathBuf) = match identity {
        WorktreeIdentity::MainWorktree {
            git_dir,
            common_dir,
            worktree_root,
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            common_dir,
            worktree_root,
        } => (git_dir, common_dir, worktree_root),
        // A bare repository and a directory inside a Git directory have no worktree for a pass to write.
        _ => return None,
    };
    let config_bytes: Vec<u8> = read_regular_file(
        common_dir.join("config").as_path(),
        CONFIG_TEXT_LIMIT as u64,
    )
    .ok()?;
    let entries: Vec<ConfigEntry> = parse_config_text(config_bytes.as_slice())?;
    let (object_format, _worktree_config): (ObjectFormat, bool) = format_of(entries.as_slice())?;
    let start: PathBuf = start_directory_after_every_option(global_prefix)?;
    // A command that runs outside the worktree it names has no prefix: Git printed an empty `--show-prefix` for one run
    //  from a folder beside the worktree, with the worktree named by `--work-tree` and by `GIT_WORK_TREE` alike
    //  (`doc/the-word-pass-in-a-layout-the-command-line-names-2026-11-30.md`).
    let prefix: Vec<u8> =
        prefix_below(start.as_path(), worktree_root.as_path()).unwrap_or_default();
    return Some(RepoLayout {
        git_dir: git_dir.clone(),
        common_dir: common_dir.clone(),
        worktree_root: worktree_root.clone(),
        prefix,
        object_format,
    });
}

/// What:
///  The configuration scope facts of one environment,
///  with the system file's path learned from the Git those variables name.
/// Why:
///   Every reader of this file builds the scope the same way,
///  and the ask has to happen before the scope is built:
///  a scope reader that asked would start Git,
///  which is what the call change removes.
///  The caller's gate is the ask's own gate,
///  and an environment that reads no system file starts no Git here either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scope = scopeOf(variables); // systemDefaultFor(variables) inside
/// ```
fn scope_of(variables: &[(OsString, OsString)]) -> ScopeEnvironment {
    return ScopeEnvironment::from_variables(
        variables,
        crate::git_system_config::system_default_for(variables),
    );
}

/// Walk from `start` to the root looking for the first `.git`,
/// as Git does,
/// and build the layout there.
pub(crate) fn walk_up(
    start: &Path,
    scope: &ScopeEnvironment,
    typed: bool,
) -> Option<RepoLayout> {
    let mut directory: PathBuf = start.to_path_buf();
    loop {
        if let Some(entry) = dot_git_target(directory.as_path())? {
            return finish(start, directory.as_path(), entry, scope, typed);
        }
        if has_git_directory_entries(directory.as_path()) {
            return None;
        }
        let parent: PathBuf = directory.parent()?.to_path_buf();
        if device_of(parent.as_path())? != device_of(directory.as_path())? {
            return None;
        }
        directory = parent;
    }
}

/// What:
///  The absolute path `git rev-parse --path-format=absolute --git-path <name>` prints for the names this reader knows
///  in a repository whose worktree owns its Git directory.
/// Why:
///   A linked worktree splits names between its own directory and the common one by a table in Git;
///  those answers stay with Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitPath = (layout, name) => layout.gitDir === layout.commonDir && KNOWN.has(name) ? join(layout.gitDir, name) : undefined;
/// ```
pub fn git_path(
    layout: &RepoLayout,
    name: &str,
) -> Option<PathBuf> {
    const KNOWN: &[&str] = &[
        "index",
        "objects",
        "HEAD",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "cli-git-transactions",
        "packed-refs",
        "config",
    ];
    if layout.git_dir != layout.common_dir || !KNOWN.contains(&name) {
        return None;
    }
    let path: PathBuf = layout.git_dir.join(name);
    // With `--path-format=absolute` Git prints the target of a link, so a linked name is left to Git.
    if let Ok(metadata) = std::fs::symlink_metadata(path.as_path())
        && metadata.file_type().is_symlink()
    {
        return None;
    }
    return Some(path);
}

#[cfg(test)]
#[path = "repo_read_layout_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "repo_read_layout_worktree_tests.rs"]
mod worktree_tests;
