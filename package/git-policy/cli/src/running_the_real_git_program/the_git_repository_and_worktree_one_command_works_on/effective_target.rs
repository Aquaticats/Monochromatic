//! What:
//!  Classify the worktree an invocation targets for worktree-enforcing policies.
//! Why:
//!  Linked-worktree safeguards discipline a person's repositories,
//!  not the disposable clones a tool keeps in its own cache
//!  or in the directory a build step of that tool was given.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // classifyEffectiveTarget(identity, allowedDirs) === 'linked-worktree'
//! ```

/// Import getenv-style lookup and the resolved repository identity.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    common_directory,
    worktree_root,
};
/// Import where the invocation was started and what it was started with.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// Import the one chromapm cache-folder question and its answer reader.
use crate::waits_logs_names_and_checksums_used_everywhere::asking_chromapm_for_cache_folders::cache_folder_question::{
    CacheFolder,
    cache_folders,
};
/// Import the program's one warning line and the place it is written.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   Cache directories,
///  environment values and chromapm's percent-decoded paths need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env values, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};
/// Import reading at most the bytes of CACHEDIR.TAG's signature.
use std::io::Read;
/// Import opening a file without following a symbolic link.
use std::os::unix::fs::OpenOptionsExt;

/// The tag every diagnostic line of this module carries.
const TAG: &str = "worktreeGuardCacheFolders";

/// The file that marks a directory as a cache (<https://bford.info/cachedir/>).
const CACHEDIR_TAG_NAME: &str = "CACHEDIR.TAG";

/// The first and only bytes a cache directory marker must carry.
const CACHEDIR_TAG_SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

/// What:
///  The four targets worktree policies distinguish.
///       `#[derive(...)]` generates copying,
///  debug printing and `==`.
/// Why:
///   A bare repository or no repository has no worktree to protect;
///  an allowlisted tool cache is exempt;
///  main versus linked decides enforcement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EffectiveTarget = 'outside-worktree' | 'main-worktree' | 'linked-worktree' | 'allowlisted';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectiveTarget {
    /// No worktree:
    ///  outside any repository,
    ///  or a bare repository.
    OutsideWorktree,
    /// The repository's main worktree.
    MainWorktree,
    /// A linked worktree.
    LinkedWorktree,
    /// A repository under a tool-cache directory exempt from enforcement.
    Allowlisted,
}

/// What:
///  One tool cache directory exempt from worktree enforcement,
///  and the owner and kind chromapm named it with.
///  A `struct` is a record with named fields.
/// Why:
///   Chromapm owns the folders a package manager or build tool uses,
///  so a repository is exempt because chromapm named its folder;
///  a person who is told what chromapm called that folder can decide whether it means what they think.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolCacheDirectory = { path: string; namedBy: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCacheDirectory {
    /// The directory,
    ///  with its percent encoding decoded from chromapm's report.
    pub path: PathBuf,
    /// The owner and kind chromapm named it with.
    pub named_by: String,
}

/// What:
///  The tool cache directories the worktree guard exempts,
///  asked of `chromapm cache-folders` at most once when a guarded command needs the answer.
///  `Option<AllowedWorktreeDirsQuestion>` is the unanswered question or nothing once it was asked.
/// Why:
///   An ordinary Git command needs no cache folder,
///  and starting a program on every Git command would pay a process start where nothing is decided;
///  a guarded command asks once and keeps the answer for the policy and its notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedWorktreeDirs = { directories: ToolCacheDirectory[]; question?: { environment: [string,string][]; startDirectory: StartDirectory } };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct AllowedWorktreeDirs {
    /// The folders already known or already answered.
    directories: Vec<ToolCacheDirectory>,
    /// The question to ask chromapm on the first guarded decision that needs the folders.
    question: Option<AllowedWorktreeDirsQuestion>,
}

/// What:
///  The environment and start directory one unanswered cache-folder question reads.
/// Why:
///   Chromapm answers for the environment and folder this invocation names,
///  not for whatever environment another process of the test run happens to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedWorktreeDirsQuestion = { environment: [string,string][]; startDirectory: StartDirectory };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct AllowedWorktreeDirsQuestion {
    /// The invocation's environment,
    /// holding the search path chromapm is found on.
    environment: Vec<(OsString, OsString)>,
    /// Where the invocation started,
    /// for chromapm's relative paths and its own search.
    start_directory: StartDirectory,
}

impl AllowedWorktreeDirs {
    /// What:
    ///  Folders a caller already knows,
    ///  with no chromapm question to ask.
    /// Why:
    ///   Unit checks and direct commands hand in a fixed list,
    ///  and a fixed list must not start chromapm.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const known = (directories: ToolCacheDirectory[]): AllowedWorktreeDirs => ({ directories });
    /// ```
    pub(crate) fn known(directories: Vec<ToolCacheDirectory>) -> AllowedWorktreeDirs {
        return AllowedWorktreeDirs {
            directories,
            question: None,
        };
    }

    /// What:
    ///  The folders of an invocation whose chromapm question waits for the first guarded decision.
    /// Why:
    ///   Every ordinary Git command then starts no chromapm,
    ///  while the first command that needs the exemption asks and keeps the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const asking = (environment: [string,string][], startDirectory: StartDirectory): AllowedWorktreeDirs => ({ directories: [], question: { environment, startDirectory } });
    /// ```
    pub(crate) fn asking(
        environment: Vec<(OsString, OsString)>,
        start_directory: StartDirectory,
    ) -> AllowedWorktreeDirs {
        return AllowedWorktreeDirs {
            directories: Vec::new(),
            question: Some(AllowedWorktreeDirsQuestion {
                environment,
                start_directory,
            }),
        };
    }

    /// What:
    ///  The folders for one repository,
    ///  asking chromapm once and,
    ///  when it cannot answer,
    ///  exempting only a repository below a folder marked by CACHEDIR.TAG.
    /// Why:
    ///   The answer decides whether a guarded form is exempt;
    ///  once asked,
    ///  the same list serves every decision of the invocation.
    ///  A missing,
    ///  old or broken chromapm prints one line,
    ///  and the guard stays on for a repository not below such a marked folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const forRepository = (identity: WorktreeIdentity): ToolCacheDirectory[] => { if (question) { const folder = worktreeRoot(identity) ?? commonDirectory(identity); if (folder) { try { directories = ask(folder) } catch (line) { warn(line + '; guard stays on and uses CACHEDIR.TAG'); const tag = taggedFolderOf(identity); if (tag) directories = [{ path: tag, namedBy: 'CACHEDIR.TAG cache marker' }]; } } question = undefined; } return directories; };
    /// ```
    pub(crate) fn for_repository(
        &mut self,
        identity: &WorktreeIdentity,
    ) -> &[ToolCacheDirectory] {
        // `if let Some(question) = self.question.take()` answers the question once and removes it.
        if matches!(identity, WorktreeIdentity::OutsideWorktree) {
            return self.directories.as_slice();
        }
        if let Some(question) = self.question.take() {
            // A bare repository has no worktree root, and its common directory is the folder chromapm answers for.
            let folder: Option<PathBuf> = match worktree_root(identity) {
                Some(found) => Some(found.to_path_buf()),
                None => match common_directory(identity) {
                    Some(found) => Some(found.to_path_buf()),
                    None => None,
                },
            };
            let search_path: Option<OsString> =
                environment_value(question.environment.as_slice(), "PATH");
            let start_outcome: Result<PathBuf, String> =
                question.start_directory.clone().into_outcome();
            let answer: Result<Vec<CacheFolder>, String> = match folder {
                Some(found) => {
                    cache_folders(found.as_path(), search_path.as_deref(), &start_outcome)
                }
                None => Err(String::from(
                    "this invocation names no folder to ask chromapm about",
                )),
            };
            match answer {
                Ok(folders) => {
                    self.directories = folders.into_iter().map(tool_cache_directory).collect();
                }
                Err(line) => {
                    warn(
                        TAG,
                        format!(
                            "{line}; the guard stays on and exempts only a repository below a folder marked by CACHEDIR.TAG"
                        )
                        .as_str(),
                    );
                    let paths: Vec<&Path> = exempted_repository_paths(identity);
                    if let Some(marked) = tagged_cache_folder_holding(paths.as_slice()) {
                        self.directories.push(ToolCacheDirectory {
                            path: marked,
                            named_by: String::from("CACHEDIR.TAG cache marker"),
                        });
                    }
                }
            }
        }
        return self.directories.as_slice();
    }
}

/// What:
///  One chromapm answer entry as the guard keeps it.
/// Why:
///  The guard uses each folder's path and names it by chromapm's owner and kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolCacheDirectory = (folder: CacheFolder): ToolCacheDirectory => ({ path: folder.path, namedBy: `${folder.owner} ${folder.kind}` });
/// ```
fn tool_cache_directory(folder: CacheFolder) -> ToolCacheDirectory {
    return ToolCacheDirectory {
        path: folder.path,
        named_by: format!("{} {}", folder.owner, folder.kind),
    };
}

/// What:
///  Whether one folder itself carries a regular CACHEDIR.TAG file with the standard signature.
/// Why:
///   A cache directory marks itself without naming a package manager;
///  no link is followed for the tag file,
///  and only its first 43 bytes are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderHasCachedirTag(folder: string): boolean;
/// ```
fn folder_has_cachedir_tag(folder: &Path) -> bool {
    let tag: PathBuf = folder.join(CACHEDIR_TAG_NAME);
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.read(true).custom_flags(libc::O_NOFOLLOW);
    let Ok(file) = options.open(tag.as_path()) else {
        return false;
    };
    let Ok(metadata) = file.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut limited = file.take(CACHEDIR_TAG_SIGNATURE.len() as u64);
    if limited.read_to_end(&mut bytes).is_err() {
        return false;
    }
    return bytes.as_slice() == CACHEDIR_TAG_SIGNATURE;
}

/// What:
///  The nearest folder above every candidate that carries a CACHEDIR.TAG marker,
///  if one such folder holds them all.
/// Why:
///  Both the repository's Git directory and its worktree must lie below the same marked folder,
///  so a checkout placed outside a cache is still the person's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taggedCacheFolderHolding(paths: string[]): string | undefined;
/// ```
fn tagged_cache_folder_holding(paths: &[&Path]) -> Option<PathBuf> {
    let first: &Path = *paths.first()?;
    for ancestor in first.ancestors() {
        if !folder_has_cachedir_tag(ancestor) {
            continue;
        }
        let mut every_path_is_inside: bool = true;
        for path in paths {
            if !path.starts_with(ancestor) {
                every_path_is_inside = false;
                break;
            }
        }
        if every_path_is_inside {
            return Some(ancestor.to_path_buf());
        }
    }
    return None;
}

/// What:
///  The first allowed directory that holds every one of `candidates`,
/// with the owner and kind chromapm named it with.
/// Why:
///   An exemption covers a whole repository,
///  never one directory inside it:
///  a linked worktree keeps its Git directory in the main clone
///  (`<clone>/.git/worktrees/<name>`) and its files wherever they were added,
///  so a Git directory alone would exempt a checkout standing outside the allowed directory
///  and let a guarded form overwrite the work kept there.
///  Each allowed directory is resolved through symbolic links first;
///  a directory that does not exist drops out,
///  and so does an empty candidate list,
///  which every directory would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function matchingAllowedWorktreeDir(candidates: string[], allowedDirs): Promise<ToolCacheDirectory | undefined>;
/// ```
pub fn matching_allowed_worktree_dir<'dirs>(
    candidates: &[&Path],
    allowed_dirs: &'dirs [ToolCacheDirectory],
) -> Option<&'dirs ToolCacheDirectory> {
    // An empty question has no answer: with no path to ask about, every directory would qualify.
    if candidates.is_empty() {
        return None;
    }
    // `for directory in allowed_dirs` borrows each entry in turn.
    for directory in allowed_dirs {
        // What: `if let Ok(resolved) = ...` runs only when the directory could be resolved, and the loop
        //       below asks whether every candidate lies inside it.
        // Why:  A tool that is not installed has no cache directory to compare with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let resolved; try { resolved = await realpath(directory); } catch { continue; }
        // ```
        if let Ok(resolved) = std::fs::canonicalize(directory.path.as_path()) {
            // What: every candidate is asked in turn, so the first one outside stops the question.
            // Why:  A closure would be the same test, and this form keeps the state in the loop's own names.
            let mut every_candidate_is_inside: bool = true;
            for candidate in candidates {
                if !candidate.starts_with(resolved.as_path()) {
                    every_candidate_is_inside = false;
                    break;
                }
            }
            if every_candidate_is_inside {
                return Some(directory);
            }
        }
    }
    return None;
}

/// What:
///  The paths that must all lie inside one allowed directory for a repository's work to be exempt:
///  its Git directory,
/// and the top of its worktree when it has one.
/// Why:
///  These are exactly the places a guarded command overwrites,
/// so a repository is exempt only when both stand inside the directory the variable names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exemptedRepositoryPaths(identity: WorktreeIdentity): string[];
/// ```
fn exempted_repository_paths(identity: &WorktreeIdentity) -> Vec<&Path> {
    // `match` binds the two paths each shape holds; a bare repository and no repository hold at most one.
    return match identity {
        WorktreeIdentity::OutsideWorktree => Vec::<&Path>::new(),
        WorktreeIdentity::BareRepository {
            git_dir,
            ..
        } => vec![git_dir.as_path()],
        WorktreeIdentity::MainWorktree {
            git_dir,
            worktree_root,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            worktree_root,
            ..
        } => vec![git_dir.as_path(), worktree_root.as_path()],
    };
}

/// What:
///  The allowed directory that exempts the whole repository `identity` names,
/// with the variable that named it.
/// Why:
///   The worktree guard protects the person's files,
/// and the exemption exists for a tool's own clone,
///  so both the Git directory and the worktree top must stand inside the same allowed directory;
/// one of them outside means part of the work is the person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function matchingAllowedWorktreeDirForRepository(identity, allowedDirs): Promise<ToolCacheDirectory | undefined>;
/// ```
pub fn matching_allowed_worktree_dir_for_repository<'dirs>(
    identity: &WorktreeIdentity,
    allowed_dirs: &'dirs [ToolCacheDirectory],
) -> Option<&'dirs ToolCacheDirectory> {
    let paths: Vec<&Path> = exempted_repository_paths(identity);
    return matching_allowed_worktree_dir(paths.as_slice(), allowed_dirs);
}

/// What:
///  Map a repository identity to the target worktree policies act on.
/// Why:
///   Bare and absent repositories have no worktree to protect;
///  a repository whose Git directory and worktree top both stand under one allowed tool cache is exempt
///       before main/linked matters,
///  because the exemption covers the tool's own clone and nothing the tool writes elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyEffectiveTarget(identity: WorktreeIdentity, allowedDirs: string[]): EffectiveTarget;
/// ```
pub fn classify_effective_target(
    identity: &WorktreeIdentity,
    allowed_dirs: &[ToolCacheDirectory],
) -> EffectiveTarget {
    // What: `match` on the borrowed identity; `{ .. }` binds nothing and the shape alone decides.
    // Why:  Each shape maps to exactly one target, and the compiler checks none is missed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (identity.kind) { case 'outside-worktree': return 'outside-worktree'; ... }
    // ```
    match identity {
        WorktreeIdentity::OutsideWorktree
        | WorktreeIdentity::BareRepository {
            ..
        } => {
            return EffectiveTarget::OutsideWorktree;
        }
        WorktreeIdentity::MainWorktree {
            ..
        } => {
            if matching_allowed_worktree_dir_for_repository(identity, allowed_dirs).is_some() {
                return EffectiveTarget::Allowlisted;
            }
            return EffectiveTarget::MainWorktree;
        }
        WorktreeIdentity::LinkedWorktree {
            ..
        } => {
            if matching_allowed_worktree_dir_for_repository(identity, allowed_dirs).is_some() {
                return EffectiveTarget::Allowlisted;
            }
            return EffectiveTarget::LinkedWorktree;
        }
    }
}

/// Disposable-directory controls stay out of the release executable.
#[cfg(test)]
#[path = "effective_target_tests.rs"]
mod tests;
