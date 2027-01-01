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
/// Import the shared ceiling for one plumbing question a program answers.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
/// Import the program's one warning line and the place it is written.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// Import the shared finder of chromapm for a folder.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
/// Import the bounded wait that captures a program's output.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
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
/// Import the byte-to-`OsString` constructor for a decoded non-UTF-8 path.
use std::os::unix::ffi::OsStringExt;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder and the null standard input.
use std::process::{
    Command,
    Stdio,
};
/// Import reading at most the bytes of CACHEDIR.TAG's signature.
use std::io::Read;
/// Import opening a file without following a symbolic link.
use std::os::unix::fs::OpenOptionsExt;

/// The tag every diagnostic line of this module carries.
const TAG: &str = "worktreeGuardCacheFolders";

/// The file that marks a directory as a cache (https://bford.info/cachedir/).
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
        if let Some(question) = self.question.take() {
            // A bare repository has no worktree root, and its common directory is the folder chromapm answers for.
            let folder: Option<PathBuf> = worktree_root(identity)
                .or_else(|| common_directory(identity))
                .map(|found| return found.to_path_buf());
            let answer: Result<Vec<ToolCacheDirectory>, String> = match folder {
                Some(found) => ask_chromapm_for_cache_folders(
                    found.as_path(),
                    question.environment.as_slice(),
                    &question.start_directory,
                ),
                None => Err(String::from(
                    "this invocation names no folder to ask chromapm about",
                )),
            };
            match answer {
                Ok(directories) => self.directories = directories,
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
///  Ask `chromapm cache-folders --folder <folder>` for the exempt folders of one invocation.
/// Why:
///   Chromapm owns every package manager's cache,
///  store and build folder rule,
///  so the guard names no such folder itself;
///  a missing,
///  old,
///  slow or failing chromapm gives one plain line and no folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askChromapmForCacheFolders(folder: string, environment: [string,string][], startDirectory: StartDirectory): { ok: true; folders: ToolCacheDirectory[] } | { ok: false; line: string };
/// ```
fn ask_chromapm_for_cache_folders(
    folder: &Path,
    environment: &[(OsString, OsString)],
    start_directory: &StartDirectory,
) -> Result<Vec<ToolCacheDirectory>, String> {
    // `.clone()` copies the borrowed start directory into the result the finder takes.
    let start_outcome: Result<PathBuf, String> = start_directory.clone().into_outcome();
    let search_path: Option<OsString> = environment_value(environment, "PATH");
    // `let Some(...) = ... else { ... };` unwraps the program or returns its one line.
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path.as_deref(), &start_outcome)
    else {
        return Err(String::from("chromapm was not found"));
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("cache-folders")
        .arg("--folder")
        .arg(folder)
        .stdin(Stdio::null());
    if let Ok(directory) = start_outcome.as_ref() {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output =
        match output_of_within_bound(&mut command, PLUMBING_STEP_CEILING) {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(String::from("chromapm was not found"));
            }
            Err(error) => {
                return Err(format!(
                    "chromapm cache-folders --folder {} could not be run ({error})",
                    folder.display()
                ));
            }
        };
    if output.status.success() {
        return parse_cache_folders(output.stdout.as_slice()).map_err(|reason| {
            return format!(
                "chromapm cache-folders --folder {} answered: {reason}",
                folder.display()
            );
        });
    }
    if output.status.code() == Some(2) {
        return Err(String::from(
            "chromapm is too old to answer cache-folders; update chromapm and run the command again",
        ));
    }
    let reason: String = first_failure_line(output.stderr.as_slice(), output.stdout.as_slice());
    return Err(format!(
        "chromapm cache-folders --folder {} failed ({}): {reason}",
        folder.display(),
        output.status.code().map_or_else(
            || return String::from("signal"),
            |code| return code.to_string(),
        )
    ));
}

/// What:
///  The first non-empty failure line of one chromapm run,
///  with its line breaks turned into spaces.
/// Why:
///  A person reads one plain line that names chromapm's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstFailureLine = (stderr: Buffer, stdout: Buffer): string => (stderr.trim() || stdout.trim()).replace(/[\r\n]+/g, ' ').trim();
/// ```
fn first_failure_line(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let spelled: String = match String::from_utf8_lossy(stderr).trim().is_empty() {
        true => String::from_utf8_lossy(stdout).into_owned(),
        false => String::from_utf8_lossy(stderr).into_owned(),
    };
    let mut line: String = String::with_capacity(spelled.len());
    for character in spelled.trim().chars() {
        line.push(match character {
            '\n' | '\r' => ' ',
            other => other,
        });
    }
    return line;
}

/// What:
///  The folders of chromapm's tab-separated report,
///  with each path percent-decoded to its bytes.
/// Why:
///  The guard compares folder paths byte for byte through links,
///  and chromapm writes paths as ASCII with the bytes outside its kept set percent-encoded
///  (`package/chromapm/cli/src/toolchain/cache_folders.rs`,
///  `push_percent_encoded`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCacheFolders(answer: Buffer): ToolCacheDirectory[];
/// ```
fn parse_cache_folders(answer: &[u8]) -> Result<Vec<ToolCacheDirectory>, String> {
    if !answer.is_empty() && !answer.ends_with(b"\n") {
        return Err(String::from(
            "the folder list does not end with a line break",
        ));
    }
    let mut directories: Vec<ToolCacheDirectory> = Vec::new();
    for line in answer.split(|byte| return *byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.splitn(3, |byte| return *byte == b'\t');
        let Some(owner) = fields.next() else {
            return Err(String::from("a line holds no owner"));
        };
        let Some(kind) = fields.next() else {
            return Err(String::from("a line holds no kind"));
        };
        let Some(encoded_path) = fields.next() else {
            return Err(String::from("a line holds no folder"));
        };
        if owner.is_empty() || kind.is_empty() || encoded_path.is_empty() {
            return Err(String::from("a line holds an empty owner, kind or folder"));
        }
        let path_bytes: Vec<u8> = decode_percent_encoded_path(encoded_path)?;
        let named_by: String = format!(
            "{} {}",
            String::from_utf8_lossy(owner),
            String::from_utf8_lossy(kind)
        );
        directories.push(ToolCacheDirectory {
            path: PathBuf::from(OsString::from_vec(path_bytes)),
            named_by,
        });
    }
    return Ok(directories);
}

/// What:
///  One percent-encoded path's bytes.
/// Why:
///  Chromapm's report keeps only ASCII letters,
///  digits and `-._~/` literal,
///  and a path may hold any byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decodePercentEncodedPath = (encoded: Buffer): Buffer => { let out = Buffer.alloc(0); for (let i = 0; i < encoded.length;) { if (encoded[i] === 0x25) { out = Buffer.concat([out, Buffer.from([parseInt(encoded.subarray(i + 1, i + 3).toString(), 16)])]); i += 3; } else { out = Buffer.concat([out, encoded.subarray(i, i + 1)]); i += 1; } } return out; };
/// ```
fn decode_percent_encoded_path(encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoded: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < encoded.len() {
        if encoded[index] == b'%' {
            if index + 2 >= encoded.len() {
                return Err(String::from(
                    "a percent sign does not start a two-digit byte",
                ));
            }
            let high: u8 = hex_digit(encoded[index + 1])?;
            let low: u8 = hex_digit(encoded[index + 2])?;
            // `<<` shifts the high nibble four bits left; `|` joins it with the low one.
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(encoded[index]);
            index += 1;
        }
    }
    return Ok(decoded);
}

/// What:
///  One hex digit's value.
/// Why:
///  Chromapm writes uppercase hex,
///  and a hand-written or wrong answer must be refused rather than guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hexDigit = (byte: number): number => { const c = String.fromCharCode(byte); if (/[0-9a-fA-F]/.test(c)) return parseInt(c, 16); throw new Error('not hex'); };
/// ```
fn hex_digit(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => return Ok(byte - b'0'),
        b'a'..=b'f' => return Ok(byte - b'a' + 10),
        b'A'..=b'F' => return Ok(byte - b'A' + 10),
        _ => {
            return Err(String::from(
                "a percent-encoded byte holds a character that is not a hex digit",
            ));
        }
    }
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
