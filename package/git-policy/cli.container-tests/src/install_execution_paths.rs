//! What:
//!  Checkout lookup,
//!  Node-compatible path resolution,
//!  and the captured install timings.
//! Why:
//!  The install resolves a named checkout or finds the nearest folder above the
//!  caller whose `.git` is a directory,
//!  and its step and journal bounds must stay the captured values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { gateRepositoryOf } from './native-gate-paths.ts';
//! const defaultToolchainStepDeadlineSeconds = 1_800;
//! ```

/// Import the refusal type for an unreadable marker path or missing checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the machine-global environment record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type MachineGlobalEnvironment = { XDG_CONFIG_HOME?: string; HOME?: string };
/// ```
use crate::installation_global_lock::MachineGlobalEnvironment;
/// Import `Path` and `PathBuf` for checkout and path normalization work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve, join } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  `DEFAULT_TOOLCHAIN_STEP_DEADLINE_SECONDS` is one toolchain step's bound when
///  the command line names none.
/// Why:
///  The captured default gives a slow download or compile time and never leaves
///  a step unbounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultToolchainStepDeadlineSeconds = 1_800;
/// ```
pub const DEFAULT_TOOLCHAIN_STEP_DEADLINE_SECONDS: u64 = 1_800;

/// What:
///  `JOURNAL_DEADLINE_MILLISECONDS` is the bound for reading one sample
///  commit's service journal.
/// Why:
///  A local journal read answers in milliseconds and must still have a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journalDeadlineMilliseconds = 60_000;
/// ```
pub const JOURNAL_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `JOURNAL_START_MARGIN_MILLISECONDS` is how far before the sample commit the
///  journal read starts.
/// Why:
///  The margin keeps the commit's whole service work inside the journal range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journalStartMarginMilliseconds = 2_000;
/// ```
pub const JOURNAL_START_MARGIN_MILLISECONDS: i64 = 2_000;

/// What:
///  `PathKind` says whether one path is missing,
///  a folder,
///  or something else.
///  Its siblings would be booleans for directory and existence,
///  which cannot name the unreadable error branch.
/// Why:
///  The checkout lookup follows only folder `.git` markers and treats missing
///  parents as the end of the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'missing' | 'folder' | 'other';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// What:
    /// `Missing` means the path is absent or a parent is not a folder.
    /// Why:
    ///  The search walks past a missing marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'missing'
    /// ```
    Missing,
    /// What:
    /// `Folder` means the path exists and is a directory.
    /// Why:
    ///  Only a folder `.git` marks the main checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'folder'
    /// ```
    Folder,
    /// What:
    /// `Other` means the path exists and is not a folder.
    /// Why:
    ///  A worktree's `.git` file is not a main checkout marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'other'
    /// ```
    Other,
}

/// What:
///  `resolve_path` resolves `text` against `working_directory` the way Node's
///  `path.resolve` does for POSIX paths.
///  Its sibling `PathBuf::join` leaves `.` and `..` segments in the result.
/// Why:
///  Captured install plans and recorded Git calls name normalized checkout paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(workingDirectory: string, text: string): string {
///   return resolve(workingDirectory, text);
/// }
/// ```
pub fn resolve_path(
    working_directory: &Path,
    text: &str,
) -> PathBuf {
    // What: `candidate` holds the borrowed option text as a path.
    // Why:  Absolute text ignores the working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidate = text;
    // ```
    let candidate: &Path = Path::new(text);
    // What:
    //  `joined` is either the absolute candidate or the working directory with
    //  the relative candidate appended (sibling `PathBuf` allocation always).
    // Why:
    //  Node resolves a relative path from the working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = isAbsolute(text) ? candidate : join(workingDirectory, candidate);
    // ```
    let joined: PathBuf = if candidate.is_absolute() {
        // What: `to_path_buf()` copies the borrowed candidate into an owned path.
        // Why:  Normalization below consumes an owned path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // candidate
        // ```
        candidate.to_path_buf()
    } else {
        // What: `join` appends the relative candidate to the working directory.
        // Why:  Relative checkout options resolve against the caller's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // join(workingDirectory, candidate)
        // ```
        working_directory.join(candidate)
    };
    // What: `normalized` owns the path with `.` and `..` segments resolved.
    // Why:
    //  The captured path strings are lexically normalized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalized = path.normalize(joined);
    // ```
    let mut normalized: PathBuf = PathBuf::new();
    // What: `for` walks each path component once.
    // Why:  Lexical normalization is one linear pass and needs no filesystem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const component of joined.split('/')) { ... }
    // ```
    for component in joined.components() {
        // What: `match` handles the root, dot, parent and normal components.
        // Why:  Each component has one normalization rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (component.kind) { ... }
        // ```
        match component {
            Component::RootDir => {
                // What: `.push("/")` sets the filesystem root.
                // Why:  An absolute input keeps one leading slash.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized = '/';
                // ```
                normalized.push("/");
            }
            Component::CurDir => {
                // What: A `.` component changes nothing.
                // Why:  Node's resolve drops dot segments.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
            }
            Component::ParentDir => {
                // What: `.pop()` removes the previous normal segment.
                // Why:  Node resolves a parent segment lexically.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized = dirname(normalized);
                // ```
                normalized.pop();
            }
            Component::Normal(part) => {
                // What: `.push(part)` appends one ordinary segment.
                // Why:  The normalized path keeps every remaining name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized = join(normalized, part);
                // ```
                normalized.push(part);
            }
            Component::Prefix(prefix) => {
                // What: `.push` keeps a platform prefix if one ever appears.
                // Why:  Linux has no prefix component and the branch is exhaustive.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized += prefix.as_os_str();
                // ```
                normalized.push(prefix.as_os_str());
            }
        }
    }
    // What: `normalized` returns the resolved absolute path.
    // Why:
    //  Captured checkout paths are absolute and normalized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return normalized;
    // ```
    return normalized;
}

/// What:
///  `path_kind_of` tells whether one path is missing,
///  a folder or another entry.
/// Why:
///  The checkout search needs to tell a folder `.git` from a worktree's file
///  and from an absent marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathKindOf({ path }): Promise<PathKind> { ... }
/// ```
pub fn path_kind_of(path: &Path) -> Result<PathKind, InstallationGateError> {
    // What: `metadata` follows symlinks and reports what the path is.
    // Why:
    //  The captured stat follows a link and asks whether it is a directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = await stat(path);
    // ```
    return match std::fs::metadata(path) {
        Ok(entry) => {
            // What: `is_dir()` distinguishes a folder from any other entry.
            // Why:  Only a folder `.git` identifies the main checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return entry.isDirectory() ? 'folder' : 'other';
            // ```
            if entry.is_dir() {
                // What: `Ok(Folder)` reports the directory marker.
                // Why:  The checkout search accepts it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 'folder';
                // ```
                Ok(PathKind::Folder)
            } else {
                // What: `Ok(Other)` reports a present non-folder entry.
                // Why:  A `.git` file belongs to a linked worktree, not a main checkout.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 'other';
                // ```
                Ok(PathKind::Other)
            }
        }
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::NotADirectory =>
        {
            // What: `Ok(Missing)` treats an absent path or non-folder parent as absent.
            // Why:  Node's captured `isMissingPathError` accepts ENOENT and ENOTDIR.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'missing';
            // ```
            Ok(PathKind::Missing)
        }
        Err(error) => {
            // What:
            //  `Err` wraps the captured refusal naming the unreadable path and
            //  the OS error text.
            // Why:
            //  A permission or I/O error leaves what the path is unknown.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the path ${path} could not be looked at, so what it is stays unknown: ${String(error)}`);
            // ```
            Err(InstallationGateError::new(format!(
                "the path {} could not be looked at, so what it is stays unknown: {error}",
                path.display()
            )))
        }
    };
}

/// What:
///  `repository_holding_checkout` finds the nearest folder above `from` whose
///  `.git` is a folder.
///  Its sibling `gateWorktreePath` computes a worktree path rather than finding
///  a checkout.
/// Why:
///  A gate command started inside any folder of a checkout finds that checkout
///  without asking Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repositoryHoldingCheckout({ from }): Promise<CheckoutSearch> {
///   const folder = resolve(from);
///   if ((await pathKindOf({ path: join(folder, '.git') })) === 'folder') return { kind: 'found', checkout: folder };
///   const above = resolve(folder, '..');
///   if (above === folder) return { kind: 'none' };
///   return await repositoryHoldingCheckout({ from: above });
/// }
/// ```
pub fn repository_holding_checkout(from: &Path) -> Result<Option<PathBuf>, InstallationGateError> {
    // What: `folder` owns the resolved starting folder.
    // Why:  The walk compares parents against absolute paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let folder = resolve(from);
    // ```
    let mut folder: PathBuf = resolve_path(from, ".");
    // What: `loop` walks up one folder per iteration.
    // Why:
    //  The captured recursion is linear over parents and a loop uses no stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What: `marker` is the `.git` path inside the current folder.
        // Why:  Only a folder `.git` marks the main checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const marker = join(folder, '.git');
        // ```
        let marker: PathBuf = folder.join(".git");
        // What: `kind` is what the marker path is.
        // Why:
        //  The search stops when the marker is a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = await pathKindOf({ path: marker });
        // ```
        let kind: PathKind = path_kind_of(marker.as_path())?;
        if kind == PathKind::Folder {
            // What: `Ok(Some(folder))` returns the checkout found.
            // Why:  The nearest folder with a folder `.git` is the main checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'found', checkout: folder };
            // ```
            return Ok(Some(folder));
        }
        // What: `parent` is the optional folder above this one.
        // Why:  The root folder has no parent and ends the walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const above = folder === '/' ? undefined : dirname(folder);
        // ```
        let parent: Option<PathBuf> = match folder.parent() {
            Some(above) if above != folder.as_path() => {
                // What: `Some` carries the parent path owned.
                // Why:  The walk moves one folder up.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // above
                // ```
                Some(above.to_path_buf())
            }
            _ => {
                // What: `None` ends the walk at the filesystem root.
                // Why:  No folder above remains.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // undefined
                // ```
                None
            }
        };
        let Some(above) = parent else {
            // What: `Ok(None)` reports that no folder above holds a checkout.
            // Why:  The caller refuses a caller outside every checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'none' };
            // ```
            return Ok(None);
        };
        // What: `folder` now holds the parent folder.
        // Why:  The next iteration looks for its marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folder = above;
        // ```
        folder = above;
    }
}

/// What:
///  `checkout_repository_of` resolves the checkout from the named option or the
///  folder tree.
/// Why:
///  A dry run and a real install must agree on the checkout they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function gateRepositoryOf({ environment, named, from = process.cwd() }): Promise<string> {
///   const fromOption = named ?? environment.GIT_POLICY_GATE_REPOSITORY;
///   if (fromOption !== undefined && fromOption !== '') return resolve(fromOption);
///   const found = await repositoryHoldingCheckout({ from });
///   if (found.kind === 'found') return found.checkout;
///   throw new NativeGateError(...);
/// }
/// ```
pub fn checkout_repository_of(
    named: Option<&str>,
    from: &Path,
) -> Result<PathBuf, InstallationGateError> {
    // What:
    //  `named_value` is the nonempty named checkout text (sibling
    //  `Option<String>` would clone it).
    // Why:
    //  The captured native-install passes an empty environment, so the option
    //  alone wins before the folder search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromOption = named;
    // ```
    let named_value: Option<&str> = match named {
        Some(value) if !value.is_empty() => {
            // What: `Some(value)` keeps a nonempty named checkout.
            // Why:  An empty option falls through to the folder search.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // value
            // ```
            Some(value)
        }
        _ => {
            // What: `None` means no usable checkout option was given.
            // Why:  The folder tree chooses the checkout instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // undefined
            // ```
            None
        }
    };
    if let Some(text) = named_value {
        // What: `Ok(resolve_path(from, text))` returns the resolved option path.
        // Why:  The option may be relative to the caller's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return resolve(fromOption);
        // ```
        return Ok(resolve_path(from, text));
    }
    // What: `resolved_from` is the caller's absolute starting folder.
    // Why:  The refusal names it and the search starts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedFrom = resolve(from);
    // ```
    let resolved_from: PathBuf = resolve_path(from, ".");
    match repository_holding_checkout(resolved_from.as_path())? {
        Some(found) => {
            // What: `Ok(found)` returns the checkout found above the caller.
            // Why:  A command started inside a worktree or package finds its main checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return found.checkout;
            // ```
            return Ok(found);
        }
        None => {
            // What: `Err` wraps the captured missing-checkout refusal.
            // Why:  Nothing named a checkout and no folder above holds `.git`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`no folder above ${resolvedFrom} holds a .git folder, so the checkout a gate worktree belongs to is unknown; pass --repository <path> or set GIT_POLICY_GATE_REPOSITORY.`);
            // ```
            return Err(InstallationGateError::new(format!(
                "no folder above {} holds a .git folder, so the checkout a gate worktree belongs to is unknown; pass --repository <path> or set GIT_POLICY_GATE_REPOSITORY.",
                resolved_from.display()
            )));
        }
    }
}

/// What:
///  `environment_value` returns the last value of one variable in an explicit
///  environment list.
///  Its sibling `std::env::var` reads this process's environment instead.
/// Why:
///  Tests pass a disposable environment while the binary passes its own pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentValue(environment, name): string | undefined {
///   return environment.findLast(([key]) => key === name)?.[1];
/// }
/// ```
pub fn environment_value<'a>(
    environment: &'a [(String, String)],
    name: &str,
) -> Option<&'a str> {
    // What: `.iter().rev()` walks the pairs from the end so later pairs win.
    // Why:
    //  A child command applies later environment assignments last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, value] of environment.toReversed()) if (key === name) return value;
    // ```
    for (key, value) in environment.iter().rev() {
        if key == name {
            // What: `Some(value.as_str())` lends the found value.
            // Why:  The caller reads it without cloning.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Some(value.as_str());
        }
    }
    // What: `None` means the variable is absent.
    // Why:
    //  An absent folder variable falls through to the captured default or refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  `machine_global_environment_from` builds the captured lock-path environment
///  from explicit pairs,
///  keeping only nonempty folders.
/// Why:
///  The machine-global repair reads only the config home and home folder named
///  by the run's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineGlobalEnvironment(): MachineGlobalEnvironment { ... }
/// ```
pub fn machine_global_environment_from(
    environment: &[(String, String)]
) -> MachineGlobalEnvironment {
    // What:
    //  `nonempty` returns a cloned value only when the variable is present and
    //  nonempty.
    // Why:
    //  The captured reader treats an empty folder name as unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonempty = (name) => {
    //   const value = process.env[name];
    //   return value !== undefined && value !== '' ? value : undefined;
    // };
    // ```
    let nonempty = |name: &str| -> Option<String> {
        return match environment_value(environment, name) {
            Some(value) if !value.is_empty() => Some(value.to_owned()),
            _ => None,
        };
    };
    // What:
    //  `MachineGlobalEnvironment { .. }` returns both folder fields, each
    //  absent or nonempty.
    // Why:
    //  The lock path reader chooses config home first and home second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { XDG_CONFIG_HOME: nonempty('XDG_CONFIG_HOME'), HOME: nonempty('HOME') };
    // ```
    return MachineGlobalEnvironment {
        xdg_config_home: nonempty("XDG_CONFIG_HOME"),
        home: nonempty("HOME"),
    };
}
