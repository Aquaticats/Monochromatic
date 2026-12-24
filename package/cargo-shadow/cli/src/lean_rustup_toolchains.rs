//! What:
//! The removal of dated nightly Rust toolchains that no checkout's lock pins,
//! after the grace period.
//! Why:
//! The repository installs a dated nightly per `chromapm:update` and rustup never removes one
//! (20 toolchains of about 2.7 GiB each on 2026-11-04,
//! `doc/planning/lean-build-dirs.md`).
//! A toolchain is kept when any checkout pins it
//! (its toolchain lock's `.tools.rust.version`,
//! in `chromapm.lock.json`,
//! its `.cache` environment record's `RUSTUP_TOOLCHAIN`,
//! in `.cache/chromapm.env.json`,
//! or a `rust-toolchain`/`rust-toolchain.toml` file),
//! when rustup's own settings name it as the default or an override,
//! when a process runs a program from it or has it in its environment,
//! or when it is younger than the grace period.
//! Stable releases and the channel names are never touched.
//! The removal is rustup's own (`rustup toolchain uninstall`),
//! after the identity of the directory is checked once more.
//! What a `rust-toolchain` file pins is what rustup reads from it,
//! in both of the file names rustup reads and in both of its forms,
//! and a pin file that is there and cannot be read as rustup reads it keeps every dated nightly:
//! what a pass could not prove unwanted is kept,
//! and the line that keeps them names the file
//! (`doc/how-rustup-reads-a-pin-file.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function retireNightlies(toolchainsDirectory: string, pinned: Set<string>, ...): Outcome[]
//! ```

/// The streaming log line.
use crate::lean_run_report::emit;
/// What:
/// `mod pins;` declares the reading of the pin files a checkout leaves,
/// in a file of its own because this one has no code line left (`rust/max-lines`,
/// 300).
/// Why:
/// What pins a toolchain is what rustup reads,
/// and that reading is a subject of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pins from './lean_rustup_toolchains/pins.ts'
/// ```
mod pins;

/// Re-exports the pin set the retirement asks about,
/// the read that builds it,
/// the answer a pin of either spelling gives,
/// and the path of rustup's fallback settings file,
/// which the read takes as an input so a test can name its own.
pub use self::pins::{
    Pins,
    pinned_by,
    pinned_name_naming,
};

/// Re-exports the pin scan with its diagnostic rows and the path of rustup's fallback settings file,
/// which the read takes as an input.
pub(crate) use self::pins::{
    fallback_settings_path,
    pins_and_blocked_folders,
};

/// Files,
/// sets,
/// the error kind that tells an absent pin file from an unreadable one,
/// and paths.
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The proof and the identity.
use crate::lean_identity::{
    Deadline,
    Identity,
    identity_of,
};
/// Imports the names this file uses from `crate::lean_proc_scan`.
use crate::lean_proc_scan::{
    ScanReport,
    UnreadTable,
    list_process_table,
    scan_processes,
};
/// Imports the rule the tool counts bytes by.
use crate::lean_removal::allocated_bytes_of;
/// Imports the names this file uses from `crate::lean_sizes`.
use crate::lean_sizes::tree_bytes;
/// Named reads of directory entries.
use crate::lean_text::is_directory;

/// The environment variable that names a toolchain.
pub(crate) const TOOLCHAIN_VARIABLE: &str = "RUSTUP_TOOLCHAIN";

/// One installed toolchain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Installed {
    /// The directory name under `toolchains/` (`nightly-2026-11-07-x86_64-unknown-linux-gnu`).
    pub directory_name: String,
    /// The directory.
    pub path: PathBuf,
}

/// What a retirement did with one toolchain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolchainVerdict {
    /// Kept for this reason.
    Keep(
        /// Why the toolchain is kept.
        String,
    ),
    /// Uninstalled (or in a dry run would be) with these disk bytes.
    Retired {
        /// The disk bytes freed or that would be.
        bytes: u64,
    },
    /// Kept because the process table was not read,
    /// so nothing shows that no process names or uses it.
    /// It is a case of its own because the step says it once and not for each toolchain.
    KeptTableUnread(
        /// What could not be read.
        UnreadTable,
    ),
    /// Not removed,
    /// for this reason.
    Skip(
        /// Why the toolchain was not removed.
        String,
    ),
}

/// Something that uninstalls a toolchain by name.
pub trait Uninstaller {
    /// Uninstalls the toolchain with this directory name.
    fn uninstall(
        &self,
        directory_name: &str,
    ) -> Result<(), String>;
}

/// What:
/// `pub fn dated_nightly_name(directory_name: &str) -> Option<String>` is `nightly-YYYY-MM-DD` for a dated nightly's directory name.
/// Why:
/// Only dated nightlies are candidates;
/// the channel `nightly`,
/// `stable` and numbered releases are not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const datedNightlyName = (dir: string): string | undefined => /^(nightly-\d{4}-\d{2}-\d{2})(-|$)/.exec(dir)?.[1];
/// ```
pub fn dated_nightly_name(directory_name: &str) -> Option<String> {
    let rest: &str = directory_name.strip_prefix("nightly-")?;
    let date: &str = rest.get(..10)?;
    let bytes: &[u8] = date.as_bytes();
    let mut shaped: bool = bytes[4] == b'-' && bytes[7] == b'-';
    for (index, character) in date.chars().enumerate() {
        if index != 4 && index != 7 && !character.is_ascii_digit() {
            shaped = false;
        }
    }
    let after_date: &str = &rest[10..];
    if !shaped || !(after_date.is_empty() || after_date.starts_with('-')) {
        return None;
    }
    return Some(format!("nightly-{date}"));
}

/// What:
/// `fn is_nul(byte: &u8) -> bool` says whether a byte is the NUL that separates environment entries.
/// Why:
/// `/proc/<pid>/environ` is NUL-separated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNul = (byte: number): boolean => byte === 0;
/// ```
fn is_nul(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
/// `fn by_directory_name(left: &Installed, right: &Installed) -> std::cmp::Ordering` orders toolchains by directory name.
/// Why:
/// Reports list them in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byDirectoryName = (a: Installed, b: Installed): number => a.directoryName.localeCompare(b.directoryName);
/// ```
fn by_directory_name(
    left: &Installed,
    right: &Installed,
) -> std::cmp::Ordering {
    return left.directory_name.cmp(&right.directory_name);
}

/// What:
/// `fn named_in_environments(proc_root: &Path) -> HashSet<String>` collects the `RUSTUP_TOOLCHAIN` value of every readable
/// process.
/// Why:
/// A rustup proxy that is about to start the compiler names its toolchain only in its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedInEnvironments(procRoot: string): Set<string> // throws UnreadTable
/// ```
fn named_in_environments(proc_root: &Path) -> Result<HashSet<String>, UnreadTable> {
    let mut named: HashSet<String> = HashSet::new();
    // What: `?` returns the refusal to the caller at once, and otherwise answers the entries.
    // Why: a process missing from a short listing may name any toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = listProcessTable(procRoot) // throws
    // ```
    for entry in list_process_table(proc_root)? {
        if entry.file_name().to_string_lossy().parse::<i32>().is_err() {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path().join("environ")) else {
            continue;
        };
        for pair in bytes.split(is_nul) {
            let text: String = String::from_utf8_lossy(pair).to_string();
            if let Some(value) = text.strip_prefix("RUSTUP_TOOLCHAIN=") {
                named.insert(value.to_string());
            }
        }
    }
    // `Ok(named)` is the success side of the `Result`: the names of a table read whole.
    return Ok(named);
}

/// What:
/// `pub fn installed_toolchains(toolchains: &Path) -> Vec<Installed>` lists the toolchain directories.
/// Why:
/// Candidates come from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const installedToolchains = (toolchains: string): Installed[]
/// ```
pub fn installed_toolchains(toolchains: &Path) -> Vec<Installed> {
    let mut installed: Vec<Installed> = Vec::new();
    if let Ok(entries) = fs::read_dir(toolchains) {
        for entry in entries.flatten() {
            if is_directory(&entry) {
                installed.push(Installed {
                    directory_name: entry.file_name().to_string_lossy().to_string(),
                    path: entry.path(),
                });
            }
        }
    }
    installed.sort_by(by_directory_name);
    return installed;
}

/// What:
/// `pub fn retire_nightlies(installed: &[Installed], pinned: &Pins, proc_root: &Path, own_pid: i32, grace_seconds: i64, now: i64, dry_run: bool, uninstaller: &dyn Uninstaller, deadline: &Deadline, log: &mut Vec<String>) -> Vec<(String, ToolchainVerdict)>`
/// retires every dated nightly that nothing holds.
/// Why:
/// It is the owner's answer "Rust toolchains (Recommended)":
/// nightlies no checkout's lock pins,
/// each after the grace period,
/// and none of them while a pin file this pass could not read may name one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireNightlies(installed: Installed[], pinned: Set<string>, procRoot: string, ownPid: number, graceSeconds: number, now: number, dryRun: boolean, uninstaller: Uninstaller, deadline: Deadline, log: string[]): [string, ToolchainVerdict][]
/// ```
pub fn retire_nightlies(
    installed: &[Installed],
    pinned: &Pins,
    proc_root: &Path,
    own_pid: i32,
    grace_seconds: i64,
    now: i64,
    dry_run: bool,
    uninstaller: &dyn Uninstaller,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> Vec<(String, ToolchainVerdict)> {
    let mut verdicts: Vec<(String, ToolchainVerdict)> = Vec::new();
    let environment_names: Result<HashSet<String>, UnreadTable> = named_in_environments(proc_root);
    for toolchain in installed {
        let Some(short) = dated_nightly_name(&toolchain.directory_name) else {
            continue;
        };
        let verdict: ToolchainVerdict = judge(
            toolchain,
            &short,
            pinned,
            &environment_names,
            proc_root,
            own_pid,
            grace_seconds,
            now,
            dry_run,
            uninstaller,
            deadline,
            log,
        );
        verdicts.push((toolchain.directory_name.clone(), verdict));
    }
    return verdicts;
}

/// What:
/// `fn judge(...) -> ToolchainVerdict` decides and,
/// when nothing holds the toolchain,
/// retires it.
/// Why:
/// One function holds the order of the proofs:
/// pinned,
/// named by a process,
/// young,
/// used by a process,
/// then identity,
/// then removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge(...): ToolchainVerdict
/// ```
fn judge(
    toolchain: &Installed,
    short: &str,
    pinned: &Pins,
    environment_names: &Result<HashSet<String>, UnreadTable>,
    proc_root: &Path,
    own_pid: i32,
    grace_seconds: i64,
    now: i64,
    dry_run: bool,
    uninstaller: &dyn Uninstaller,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> ToolchainVerdict {
    // What: a pin file that could not be read keeps every dated nightly, and the line names the file.
    // Why: such a file may name this one, and a toolchain removed while a checkout uses it costs the download and every rebuild
    // of its trees (High 1 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unread = pinned.unreadReason();
    // if (unread !== undefined) return { keep: unread };
    // ```
    if let Some(why) = pinned.unread_reason() {
        return ToolchainVerdict::Keep(why);
    }
    // What: `pinned_name_naming` answers a pin that names this toolchain under either spelling, with or without its triple, and
    // `named_by` answers the files that wrote it.
    // Why: a pin of `nightly-2026-11-16-x86_64-unknown-linux-gnu` names the folder `nightly-2026-11-16`
    // (Low 2 of the alpha.21 read),
    // and the line named the nightly alone, so a person looking for a `rust-toolchain.toml` left behind in a folder above a gone
    // workspace had to search four kinds of place for it
    // (Low 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pin = pinnedNameNaming(pinned.names, [short, toolchain.directoryName]);
    // if (pin !== undefined) return { keep: `a pin file of a checkout, a workspace, a folder above either, or rustup's settings names it: ${pin}${held}" };
    // ```
    if let Some(pin) = pinned_name_naming(&pinned.names, short, toolchain.directory_name.as_str()) {
        let files: Vec<PathBuf> = pinned.named_by(&pin);
        let held: String = match files.first() {
            Some(file) => format!(", written in {}", file.display()),
            None => String::new(),
        };
        return ToolchainVerdict::Keep(format!(
            "a pin file of a checkout, a workspace, a folder above either, or rustup's settings names it: {pin}{held}"
        ));
    }
    let modified: i64 = match fs::symlink_metadata(&toolchain.path) {
        Ok(metadata) => metadata.mtime(),
        Err(_) => now,
    };
    if now - modified <= grace_seconds {
        return ToolchainVerdict::Keep(format!(
            "installed or changed {} s ago, within the grace period of {grace_seconds} s",
            now - modified
        ));
    }
    // What: `match` opens the `Result` of the environment reading: the names, or the reason there are none.
    // Why: it comes after the grace period, so the step counts only toolchains the process table alone had to clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (environmentNames instanceof UnreadTable) return { keptTableUnread: environmentNames }
    // ```
    let names: &HashSet<String> = match environment_names {
        Ok(found) => found,
        Err(unread) => return ToolchainVerdict::KeptTableUnread(unread.clone()),
    };
    for name in [short, toolchain.directory_name.as_str()] {
        if names.contains(name) {
            return ToolchainVerdict::Keep(format!("a process has {TOOLCHAIN_VARIABLE}={name}"));
        }
    }
    // What: a scan the deadline stopped keeps the toolchain, and the reason says why.
    // Why: the processes it never reached are the uncertain part of the proof, and a retirement that read the part it saw as "no
    // process uses this" would uninstall a toolchain a build is running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scan = scanProcesses(procRoot, [toolchain.path], [], ownPid, deadline); if (scan === undefined) return { keep: 'the deadline passed while scanning the processes, so nothing was retired' };
    // ```
    let Some(answer): Option<Result<ScanReport, UnreadTable>> = scan_processes(
        proc_root,
        &[toolchain.path.as_path()],
        &[],
        own_pid,
        deadline,
    ) else {
        return ToolchainVerdict::Keep(String::from(
            "the deadline passed while scanning the processes, so nothing was retired",
        ));
    };
    // The scan's own listing can fail where the one before it did not.
    let scan: ScanReport = match answer {
        Ok(found) => found,
        Err(unread) => return ToolchainVerdict::KeptTableUnread(unread),
    };
    if let Some(used) = scan.blocks(&toolchain.path) {
        return ToolchainVerdict::Keep(format!(
            "pid {} uses {} as {}",
            used.pid,
            used.path.display(),
            used.how
        ));
    }
    let bytes: u64 = tree_bytes(&toolchain.path, deadline, allocated_bytes_of).bytes;
    if dry_run {
        emit(
            log,
            format!(
                "would retire toolchain {} ({bytes} bytes): no pin file this pass reads names it, no process names or uses it",
                toolchain.directory_name
            ),
        );
        return ToolchainVerdict::Retired {
            bytes,
        };
    }
    let judged: Identity = match identity_of(&toolchain.path) {
        Ok(found) => found,
        Err(error) => return ToolchainVerdict::Skip(error.to_string()),
    };
    // The identity is read again just before rustup is asked to remove the directory.
    if identity_of(&toolchain.path).ok() != Some(judged) {
        return ToolchainVerdict::Skip(String::from(
            "the directory changed identity before the removal",
        ));
    }
    // What: the line says rustup is being asked, and the line that says the toolchain went is printed only once it has.
    // Why: a refusal of the route, or any other failure of `rustup toolchain uninstall`, left a log that said "retiring" for a
    // toolchain nothing had touched (Low 1 of the alpha.20 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // log(`asking rustup to uninstall toolchain ${name} (...)`)
    // ```
    emit(
        log,
        format!(
            "asking rustup to uninstall toolchain {} (device {} inode {}, {bytes} bytes): no pin file this pass reads names it, no process names or uses it, last changed {} s ago; proof: {} ; pinned names considered: {}",
            toolchain.directory_name,
            judged.device,
            judged.inode,
            now - modified,
            scan.describe(),
            pinned.names.len()
        ),
    );
    return match uninstaller.uninstall(&toolchain.directory_name) {
        Ok(()) => {
            emit(
                log,
                format!(
                    "retired toolchain {} ({bytes} bytes)",
                    toolchain.directory_name
                ),
            );
            ToolchainVerdict::Retired {
                bytes,
            }
        }
        Err(reason) => ToolchainVerdict::Skip(reason),
    };
}

/// The tests of the toolchain retirement.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_rustup_toolchains_tests.rs"]
mod lean_rustup_toolchains_tests;
