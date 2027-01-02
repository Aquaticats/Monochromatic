//! What:
//!     Brings the files a `run-commit` command named with `--pull` back from its machine:
//!     naming each host file,
//!     refusing a folder target before the run,
//!     writing each file whole or not at all,
//!     and saying in one line each file that stayed behind.
//! Why:
//!     The machine is destroyed after this runs,
//!     so a file that arrived half written
//!     cannot be asked for again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-results.ts
//! // package/mvm/cli/src/backend/run-commit/read-what-the-command-left.ts (exitStatusWithWhatCameBack)
//! ```

/// Import the filesystem calls that write a pulled file beside its target.
use std::fs;
/// Import the writer a temporary file is filled through.
use std::io::Write;
/// Import the path types a host folder and its targets are named with.
use std::path::Path;
/// Import the counter that keeps one run's temporary names apart.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The checkout folder inside the guest,
/// copied from `RUN_COMMIT_REPOSITORY_DIR`
/// in `package/mvm/cli/src/backend/run-commit/commit-checkout.ts:36`.
pub const GUEST_CHECKOUT_DIR: &str = "/root/mvm-run-commit/repository";

/// How many times a taken temporary name is retried before the write fails.
const TEMP_NAME_TRIES: u64 = 16;

/// The sequence handing each temporary file in this process its next number.
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The path style a guest uses to name its files.
///
/// What:
///     Two variants:
///     `Posix`,
///     where `/` separates parts,
///     and `Windows`,
///     where `\` and `/` both do.
/// Why:
///     One guest style decides both the host name taken from a named path
///     and the guest path a reader is asked for.
///     What a port does not say is posix,
///     as in today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestPathStyle = 'posix' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuestPathStyle {
    /// `/` separates the parts of a guest path.
    Posix,
    /// `\` or `/` separates the parts of a guest path.
    Windows,
}

/// One named result file and the host name its copy is written to.
///
/// What:
///     `guest_path` is the path as the caller named it inside the guest,
///     and `host_name` its last part alone.
///     Both are owned `String`s,
///     not borrowed `&str`s,
///     because a target outlives the words it was mapped from.
/// Why:
///     The later run that calls this piece holds the targets
///     while it destroys the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitResultTarget = { guestPath: string; hostPath: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultTarget {
    /// The path as the caller named it inside the guest.
    pub guest_path: String,
    /// The file name the host copy is written to under the caller's folder.
    pub host_name: String,
}

/// One named result file that did not come back.
///
/// What:
///     `guest_path` is the path as the caller named it,
///     and `reason` what the reader or the write reported.
///     Both are owned `String`s for the same outliving reason as a target's.
/// Why:
///     The caller speaks one line per failure and turns a clean status to 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitResultFailure = { guestPath: string; reason: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultFailure {
    /// The path as the caller named it.
    pub guest_path: String,
    /// What the copy reported.
    pub reason: String,
}

/// The last part of a guest path in the style the guest uses.
///
/// What:
///     On posix the part after the last `/`;
///     on windows the last non-empty part across both separators,
///     as today's `guestBasenameOf` filters empty parts.
/// Why:
///     Only this part becomes the host file name,
///     so `../escape.txt` lands as `escape.txt` in the caller's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostName = style === 'posix' ? basename(guestPath) : guestPath.split('\\').join('/').split('/').filter(Boolean).at(-1) ?? '';
/// ```
fn host_name_of(
    guest_path: &str,
    style: GuestPathStyle,
) -> String {
    if style == GuestPathStyle::Posix {
        // What: the borrowed last `/`-separated part, copied into an owned `String`.
        // Why:  the caller keeps the target after its own words are gone.
        return guest_path.rsplit('/').next().unwrap_or("").to_owned();
    }
    // What: both separators turned to `/`, split, with empty parts dropped.
    // Why:  `C:\Temp\out.txt` and `C:/Temp/out.txt` name the same last part.
    let unified: String = guest_path.replace('\\', "/");
    let mut last_part: &str = "";
    for part in unified.split('/') {
        if !part.is_empty() {
            last_part = part;
        }
    }
    return last_part.to_owned();
}

/// Map each guest `--pull` path to the host name its copy is written to.
///
/// What:
///     Refuses,
///     in the caller's order and with today's sentence,
///     a path that is empty,
///     ends in a separator,
///     or whose last part is empty,
///     `.` or `..`.
///     The first such path is the refusal.
/// Why:
///     The plan makes this mapping before any machine stands,
///     so a useless name is refused before work is spent on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultTargetsForOs({ guestPaths, style }) { /* throws `run-commit --pull needs a file path, and '${guestPath}' names no file` */ }
/// ```
pub fn result_targets(
    guest_paths: &[String],
    style: GuestPathStyle,
) -> Result<Vec<ResultTarget>, String> {
    let mut targets: Vec<ResultTarget> = Vec::with_capacity(guest_paths.len());
    for guest_path in guest_paths {
        let names_no_file: bool = guest_path.is_empty()
            || guest_path.ends_with('/')
            || ((style == GuestPathStyle::Windows) && guest_path.ends_with('\\'));
        let host_name: String = host_name_of(guest_path.as_str(), style);
        if names_no_file || host_name.is_empty() || (host_name == ".") || (host_name == "..") {
            // What: `Err(...)` constructs the failure variant of `Result`,
            //       wrapping today's refusal sentence as an owned `String`.
            // Why:  the caller prints the refusal as it stands today.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`run-commit --pull needs a file path, and '${guestPath}' names no file`);
            // ```
            return Err(format!(
                "run-commit --pull needs a file path, and '{guest_path}' names no file"
            ));
        }
        targets.push(ResultTarget {
            guest_path: guest_path.clone(),
            host_name,
        });
    }
    // What: `Ok(targets)` constructs the success variant of `Result`,
    //       wrapping the targets in the caller's order.
    // Why:  each named file is pulled in the order it was named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return targets;
    // ```
    return Ok(targets);
}

/// Refuse a target whose host name already stands as a folder.
///
/// What:
///     Reads each target without following a link,
///     and refuses the first that is a folder,
///     with a sentence in the shape of the no-file refusal above.
///     A target that does not stand yet is no refusal.
/// Why:
///     Before the run is the last moment a folder target can be refused
///     without first spending a command and a machine on it.
///     Today's program has no such check and fails only at the write,
///     after the command ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No today equivalent: writeFile to a folder fails EISDIR after the run.
/// ```
pub fn refuse_folder_target(
    host_dir: &Path,
    targets: &[ResultTarget],
) -> Result<(), String> {
    for target in targets {
        let standing = fs::symlink_metadata(host_dir.join(target.host_name.as_str()));
        match standing {
            Ok(found) if found.is_dir() => {
                return Err(format!(
                    "run-commit --pull needs a file path, and '{}' is a folder",
                    target.host_name
                ));
            }
            Ok(_found) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    // What: `Ok(())` constructs the success variant holding no value.
    // Why:  every target may stand as a file when its bytes arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return; // every target may stand
    // ```
    return Ok(());
}

/// The absolute guest path one named result file has inside the checkout.
///
/// What:
///     A posix path starting with `/` stands;
///     any other posix path stands under the checkout folder.
///     A windows path stands when it starts with `\`
///     or holds a drive letter,
///     separator at the third character;
///     any other windows path stands under the checkout folder
///     with `/` turned to `\`.
///     This is today's `resolvedGuestPathOf` unchanged.
/// Why:
///     The reader is asked for one path per named file,
///     and the caller named paths relative to the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolved = absolute ? guestPath : `${repositoryDir}/${guestPath}`; // posix
/// ```
fn resolved_guest_path(
    guest_path: &str,
    guest_checkout_dir: &str,
    style: GuestPathStyle,
) -> String {
    if style == GuestPathStyle::Posix {
        if guest_path.starts_with('/') {
            return guest_path.to_owned();
        }
        return format!("{guest_checkout_dir}/{guest_path}");
    }
    let bytes: &[u8] = guest_path.as_bytes();
    let absolute: bool = guest_path.starts_with('\\')
        || ((bytes.len() > 2) && (bytes[1] == b':') && ((bytes[2] == b'\\') || (bytes[2] == b'/')));
    if absolute {
        return guest_path.to_owned();
    }
    return format!("{guest_checkout_dir}\\{}", guest_path.replace('/', "\\"));
}

/// Write `bytes` under `host_name` in `host_dir`,
/// whole or not at all.
///
/// What:
///     Refuses a symbolic link,
///     a folder or another non-file standing at the target,
///     then writes a fresh temporary file in the same folder,
///     fills it,
///     syncs it,
///     and renames it over the target in one step.
///     An existing file's permissions are copied to the temporary file first,
///     because the rename replaces the file and today's `writeFile` kept them.
///     On any failure the temporary file is removed and the target is untouched.
/// Why:
///     A transfer broken halfway must never leave half a file,
///     and the machine is gone by the time a short file would be noticed.
///     The sync is kept because a power loss after the rename
///     would otherwise lose bytes no machine can give back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writeTempBesideTarget(bytes); await rename(temp, target);
/// // today: await writeFile(target.hostPath, bytes); // truncates in place
/// ```
fn write_whole(
    host_dir: &Path,
    host_name: &str,
    bytes: &[u8],
) -> Result<(), String> {
    let target: std::path::PathBuf = host_dir.join(host_name);
    // What: the permissions an existing regular target holds, when one stands.
    // Why:  the rename replaces that file, so its bits are carried over first.
    let mut kept_permissions: Option<fs::Permissions> = Option::None;
    match fs::symlink_metadata(target.as_path()) {
        Ok(found) => {
            if found.file_type().is_symlink() {
                return Err(format!(
                    "refusing to write through a symbolic link at '{host_name}'"
                ));
            }
            if found.is_dir() {
                return Err(format!("'{host_name}' is a folder"));
            }
            if !found.is_file() {
                return Err(format!("'{host_name}' is not a file"));
            }
            kept_permissions = Some(found.permissions());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    let (mut temporary_file, temporary_path) = create_temporary(host_dir, host_name)?;
    // What: every fallible step from here, so one failure path removes the temporary file.
    // Why:  a removed temporary file is what keeps a broken transfer from standing at all.
    let mut outcome: Result<(), String> = Ok(());
    if let Err(error) = temporary_file.write_all(bytes) {
        outcome = Err(error.to_string());
    }
    if outcome.is_ok()
        && let Err(error) = temporary_file.sync_all()
    {
        outcome = Err(error.to_string());
    }
    if outcome.is_ok()
        && let Some(permissions) = kept_permissions
        && let Err(error) = fs::set_permissions(temporary_path.as_path(), permissions)
    {
        outcome = Err(error.to_string());
    }
    // Close the handle before the rename; some systems refuse to rename an open file.
    drop(temporary_file);
    if outcome.is_ok()
        && let Err(error) = fs::rename(temporary_path.as_path(), target.as_path())
    {
        outcome = Err(error.to_string());
    }
    if outcome.is_err() {
        let _ = fs::remove_file(temporary_path.as_path());
    }
    return outcome;
}

/// Create the next temporary file beside the target,
/// retrying a taken name.
///
/// What:
///     Names the file `.{host_name}.mvm-pull-{process}-{sequence}.tmp`
///     in the host folder and creates it exclusively,
///     up to the small bound of tries above.
/// Why:
///     The rename must stay on one filesystem,
///     and an exclusive create can never write into another run's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // open(temp, 'wx') retried with a fresh name
/// ```
fn create_temporary(
    host_dir: &Path,
    host_name: &str,
) -> Result<(fs::File, std::path::PathBuf), String> {
    for _try in 0..TEMP_NAME_TRIES {
        // What: `fetch_add` takes the next sequence number for this process.
        //       `Ordering::Relaxed` is enough because no other memory depends on it.
        // Why:  two temporary names in one folder must never collide.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sequence = nextSequence++;
        // ```
        let sequence: u64 = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary_path: std::path::PathBuf = host_dir.join(format!(
            ".{host_name}.mvm-pull-{}-{sequence}.tmp",
            std::process::id()
        ));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(temporary_path.as_path())
        {
            Ok(file) => {
                // What: `Ok((file, temporary_path))` wraps the pair as the success variant.
                // Why:  the caller fills the file and later removes or renames that path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { file, tempPath };
                // ```
                return Ok((file, temporary_path));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                continue;
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    return Err(format!(
        "could not create a temporary file beside '{host_name}'"
    ));
}

/// Bring back every named file,
/// answering the ones that did not come.
///
/// What:
///     For each target in the caller's order,
///     asks `read_file` for the bytes
///     at the resolved guest path,
///     then writes them whole under the host name.
///     A reader refusal or a failed write becomes one failure naming the guest
///     path as the caller named it,
///     in that same order,
///     and the rest are still attempted.
///     Today's program pulls in parallel and so can reorder writes
///     to one host name;
///     this piece is sequential,
///     so the later of two names sharing a host name wins.
/// Why:
///     One missing file must not lose the others,
///     and their order must be readable from the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failures = await bringBackRunCommitResults({ pullFile, targets }); // parallel today
/// ```
pub fn bring_back_results<ReadFile: FnMut(&str) -> Result<Vec<u8>, String>>(
    host_dir: &Path,
    targets: &[ResultTarget],
    guest_checkout_dir: &str,
    style: GuestPathStyle,
    read_file: &mut ReadFile,
) -> Vec<ResultFailure> {
    let mut failures: Vec<ResultFailure> = Vec::new();
    for target in targets {
        let resolved: String =
            resolved_guest_path(target.guest_path.as_str(), guest_checkout_dir, style);
        let bytes: Vec<u8> = match read_file(resolved.as_str()) {
            Ok(bytes) => bytes,
            Err(reason) => {
                failures.push(ResultFailure {
                    guest_path: target.guest_path.clone(),
                    reason,
                });
                continue;
            }
        };
        if let Err(reason) = write_whole(host_dir, target.host_name.as_str(), bytes.as_slice()) {
            failures.push(ResultFailure {
                guest_path: target.guest_path.clone(),
                reason,
            });
        }
    }
    // What: `failures` as the tail expression is the function's return value.
    // Why:  the caller speaks the failures and decides the exit status from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return failures;
    // ```
    return failures;
}

/// Say each file that did not come back,
/// and answer the run's status with that taken in.
///
/// What:
///     Speaks `could not bring back {guest}: {reason}` per failure
///     through `log_line`,
///     in order,
///     then answers 1 when failures stand and the command ended 0,
///     else the command's own status unchanged.
/// Why:
///     A successful command whose named file stayed behind
///     must not report success,
///     and a failed command keeps its own status and its own story.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exitStatusWithWhatCameBack({ commandExitCode, failures, rl }) {
///   for (const failure of failures) rl.error(`could not bring back ${failure.guestPath}: ${failure.reason}`);
///   return failures.length > 0 && commandExitCode === 0 ? 1 : commandExitCode;
/// }
/// ```
pub fn exit_status_with_what_came_back(
    command_exit_code: i32,
    failures: &[ResultFailure],
    log_line: &mut dyn FnMut(&str),
) -> i32 {
    for failure in failures {
        log_line(
            format!(
                "could not bring back {}: {}",
                failure.guest_path, failure.reason
            )
            .as_str(),
        );
    }
    if !failures.is_empty() && (command_exit_code == 0) {
        return 1;
    }
    return command_exit_code;
}
