//! What:
//! The removal of dated nightly Rust toolchains that no checkout's lock pins,
//! after the grace period.
//! Why:
//! The repository installs a dated nightly per `toolchain:update` and rustup never removes one
//! (20 toolchains of about 2.7 GiB each on 2026-11-04,
//! `doc/planning/lean-build-dirs.md`).
//! A toolchain is kept when any checkout pins it
//! (`toolchain.lock.json` `.tools.rust.version`,
//! `.cache/toolchain.env.json` `RUSTUP_TOOLCHAIN`,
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
/// Files,
/// sets,
/// the error kind that tells an absent pin file from an unreadable one,
/// and paths.
use std::{
    collections::HashSet,
    fs,
    io,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The bounded read of a pin file that waits on nothing and follows a link.
use crate::lean_text::read_small_text;
/// The reader of the TOML form of a pin file.
use toml_edit::DocumentMut;

/// The proof and the identity.
use crate::lean_identity::{
    Deadline,
    Identity,
    identity_of,
};
/// Imports the names this file uses from `crate::lean_proc_scan`.
use crate::lean_proc_scan::{
    ScanReport,
    scan_processes,
};
/// Imports the rule the tool counts bytes by.
use crate::lean_removal::allocated_bytes_of;
/// Imports the names this file uses from `crate::lean_sizes`.
use crate::lean_sizes::tree_bytes;
/// Named reads of directory entries.
use crate::lean_text::is_directory;

/// The environment variable that names a toolchain.
const TOOLCHAIN_VARIABLE: &str = "RUSTUP_TOOLCHAIN";

/// The most bytes of a toolchain pin file that are read.
/// Why:
/// A `rust-toolchain` file is one line or a handful of them,
/// rustup reads it whole with no bound of its own,
/// and 64 KiB is far longer than any such file and short enough that a file of another kind at the name is refused rather than
/// read.
const PIN_FILE_BYTES: usize = 64 * 1024;

/// A name counts as a pin only when it starts with this:
/// a candidate is a dated nightly, so no other spelling can name one.
const NIGHTLY_PREFIX: &str = "nightly-";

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

/// What a pin file says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PinFileReading {
    /// The toolchain name the file pins.
    Pinned(
        /// The name,
        /// as the file writes it.
        String,
    ),
    /// The file was read whole and names no toolchain,
    /// so it pins nothing.
    Nothing,
    /// The file is there and this tool could not read it as rustup reads it,
    /// so nothing it might pin is ruled out.
    NotRead {
        /// Why it could not be read.
        why: String,
    },
}

/// Which of the two file names a pin file is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PinForm {
    /// `rust-toolchain`,
    /// which rustup reads as a single line naming the channel or as the TOML form.
    Both,
    /// `rust-toolchain.toml`,
    /// which rustup reads as TOML only,
    /// even when it holds one line.
    Toml,
}

/// What:
/// `pub struct Pins` is every toolchain name the checkouts and rustup's settings pin,
/// and every pin file this pass could not read.
/// Why:
/// A pin file that is there and could not be read may pin any dated nightly,
/// so the toolchains it might have pinned are kept and the line says which file
/// (High 1 of the alpha.22 read).
pub struct Pins {
    /// The names something pins.
    pub names: HashSet<String>,
    /// One line for each pin file that is there and could not be read,
    /// naming the file and why.
    pub files_not_read: Vec<String>,
}

/// What one read of a pin file found.
enum PinText {
    /// The file is not there.
    Absent,
    /// The file was read whole.
    Text(String),
    /// The file is there and could not be read.
    NotRead(String),
}

/// What:
/// `fn pin_file_text(path: &Path) -> PinText` reads a pin file,
/// and tells a file that is not there from one that is there and denies the way.
/// Why:
/// A pin file that cannot be read is not a pin file that pins nothing:
/// only the operating system's own `NotFound` is absence,
/// and every other answer keeps the toolchains the file might have pinned.
/// The read waits on nothing and follows a link,
/// so a pipe or a device at a pin file's name cannot hold the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinFileText = (path: string): PinText => { try { return { text: readSmallText(path, PIN_FILE_BYTES) }; } catch (error) { return error.code === 'ENOENT' ? { absent: true } : { notRead: String(error) }; } };
/// ```
fn pin_file_text(path: &Path) -> PinText {
    return match read_small_text(path, PIN_FILE_BYTES) {
        Ok(text) => PinText::Text(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => PinText::Absent,
        Err(error) => PinText::NotRead(error.to_string()),
    };
}

/// What:
/// `fn reading_of_rust_toolchain(text: &str, form: PinForm) -> PinFileReading` is what rustup reads from a `rust-toolchain` or a
/// `rust-toolchain.toml` file.
/// Why:
/// What pins a toolchain is what rustup reads,
/// and rustup reads these files two ways
/// (`rust-lang/rustup` `03b443ad7504c455b276ba7234c8d256cb775082`,
/// `src/config.rs:811-833` and `:1302-1315`):
/// a `rust-toolchain` file of one line is that whole line as the channel,
/// any other file is TOML whose `[toolchain] channel` is the name,
/// and `rust-toolchain.toml` is TOML even when it holds one line.
/// The TOML form of an extension-less `rust-toolchain` is the pin the alpha.22 release stopped reading,
/// so a nightly pinned that way was retired although its workspace exists
/// (High 1 of the alpha.22 read).
/// Two readings err toward keeping:
/// a legacy line's trailing comment is cut away rather than made part of the name,
/// and a `channel` that is there and is not a string keeps every dated nightly rather than none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readingOfRustToolchain = (text: string, form: PinForm): PinFileReading => form === PinForm.Both && text.split('\n').length === 1 ? { pinned: withoutComment(text.trim()).trim() } : readingOfToml(text);
/// ```
fn reading_of_rust_toolchain(
    text: &str,
    form: PinForm,
) -> PinFileReading {
    // What: rustup reads a file of one line as the channel itself, and every other file as TOML (`(1, ParseMode::Both)` in
    // `parse_override_file`, `config.rs:817-820`).
    // Why: the one-line form is the legacy `rust-toolchain` file every checkout wrote before the TOML form existed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (form === PinForm.Both && text.split('\n').length === 1) { const channel = withoutComment(text.trim()).trim(); return channel === '' ? { nothing: true } : namedOrPath(channel); }
    // ```
    if form == PinForm::Both && text.lines().count() == 1 {
        let channel: &str = without_comment(text.trim()).trim();
        if channel.is_empty() {
            return PinFileReading::Nothing;
        }
        return named_or_path(channel);
    }
    return reading_of_toml(text);
}

/// What:
/// `fn named_or_path(channel: &str) -> PinFileReading` is a channel name,
/// or nothing when the line names a toolchain directory instead.
/// Why:
/// rustup reads an absolute path in the legacy form as a toolchain directory and not as a channel
/// (`config.rs:88-105`),
/// so such a line pins no nightly under any name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedOrPath = (channel: string): PinFileReading => channel.startsWith('/') ? { nothing: true } : { pinned: channel };
/// ```
fn named_or_path(channel: &str) -> PinFileReading {
    if channel.starts_with('/') {
        return PinFileReading::Nothing;
    }
    return PinFileReading::Pinned(channel.to_string());
}

/// What:
/// `fn reading_of_toml(text: &str) -> PinFileReading` is the `[toolchain] channel` of a pin file's TOML form.
/// Why:
/// rustup parses the file into `OverrideFile`,
/// which holds one `toolchain` section with an optional `channel`
/// (`config.rs:45-86`),
/// and a `channel` it cannot parse is an error that leaves the workspace with no toolchain from that file.
/// A file that is TOML and names no channel is a file whose channel is commented out or whose toolchain is a directory:
/// it is read whole, it names nothing, and it pins nothing.
/// A file that is not TOML,
/// or whose `channel` is not a string,
/// may have named a nightly this reader could not see,
/// so every dated nightly is kept and the line names the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readingOfToml = (text: string): PinFileReading => { try { const doc = parseToml(text); const channel = doc.toolchain?.channel; return typeof channel === 'string' ? namedOrPath(channel) : { nothing: true }; } catch { return { notRead: 'it is not the TOML form rustup reads' }; } };
/// ```
fn reading_of_toml(text: &str) -> PinFileReading {
    let Ok(document) = text.parse::<DocumentMut>() else {
        return PinFileReading::NotRead {
            why: String::from("it is not TOML, and a file of more than one line is the TOML form"),
        };
    };
    let Some(section) = document.get("toolchain") else {
        return PinFileReading::Nothing;
    };
    let Some(table) = section.as_table_like() else {
        return PinFileReading::NotRead {
            why: String::from("its `toolchain` key is not a table"),
        };
    };
    let Some(channel) = table.get("channel") else {
        return PinFileReading::Nothing;
    };
    let Some(name) = channel.as_str() else {
        return PinFileReading::NotRead {
            why: String::from("its `channel` is not a string"),
        };
    };
    return named_or_path(name);
}

/// What:
/// `fn pins_in(checkout: &Path, pins: &mut Pins)` adds the toolchain names a checkout pins,
/// and names every pin file it could not read.
/// Why:
/// A checkout that has not re-run the install still uses the older nightly its environment file names,
/// and a pin file that is there and cannot be read may name any nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsIn(checkout: string, pins: Pins): void
/// ```
fn pins_in(
    checkout: &Path,
    pins: &mut Pins,
) {
    let lock: PathBuf = checkout.join("toolchain.lock.json");
    match pin_file_text(&lock) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(&lock, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(version) = value
                    .pointer("/tools/rust/version")
                    .and_then(serde_json::Value::as_str)
                {
                    pins.add(version);
                }
            }
            Err(error) => pins.not_read(&lock, &error.to_string()),
        },
    }
    let environment_file: PathBuf = checkout.join(".cache").join("toolchain.env.json");
    match pin_file_text(&environment_file) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(&environment_file, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(name) = value
                    .get(TOOLCHAIN_VARIABLE)
                    .and_then(serde_json::Value::as_str)
                {
                    pins.add(name);
                }
            }
            Err(error) => pins.not_read(&environment_file, &error.to_string()),
        },
    }
    for (name, form) in [
        ("rust-toolchain", PinForm::Both),
        ("rust-toolchain.toml", PinForm::Toml),
    ] {
        let path: PathBuf = checkout.join(name);
        let text: String = match pin_file_text(&path) {
            PinText::Absent => continue,
            PinText::NotRead(why) => {
                pins.not_read(&path, &why);
                continue;
            }
            PinText::Text(found) => found,
        };
        match reading_of_rust_toolchain(&text, form) {
            PinFileReading::Pinned(channel) => pins.add(&channel),
            PinFileReading::Nothing => {}
            PinFileReading::NotRead {
                why,
            } => pins.not_read(&path, &why),
        }
    }
}

/// What:
/// `fn without_comment(line: &str) -> &str` is a line of a toolchain file up to its comment.
/// Why:
/// A legacy `rust-toolchain` line may carry `# pinned for the gate` after its channel,
/// and a `#` inside the value's quotes is part of the name.
/// rustup reads a legacy line whole, comment and all, and refuses the name that results;
/// this reader cuts the comment away instead,
/// which keeps a toolchain nothing pins rather than retiring one a checkout meant to pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutComment = (line: string): string => { let quoted = false; for (let i = 0; i < line.length; i += 1) { const c = line[i]; if (c === '"' || c === "'") quoted = !quoted; if (c === '#' && !quoted) return line.slice(0, i); } return line; };
/// ```
fn without_comment(line: &str) -> &str {
    let mut quoted: bool = false;
    for (index, character) in line.char_indices() {
        if character == '"' || character == '\'' {
            quoted = !quoted;
            continue;
        }
        if character == '#' && !quoted {
            return &line[..index];
        }
    }
    return line;
}

/// What:
/// `pub(crate) fn pinned_name_naming(pinned: &HashSet<String>, short: &str, directory_name: &str) -> Option<String>` is a pin that
/// names the toolchain a directory holds.
/// Why:
/// A pin and a toolchain's folder name each may carry the triple or leave it off
/// (`nightly-2026-11-16` and `nightly-2026-11-16-x86_64-unknown-linux-gnu`).
/// The alpha.20 read found the folder spelled long and the pin short;
/// the alpha.21 read found the other direction, where a short folder was retired although a long pin named it
/// (Low 2 of that read).
/// A short pin names the folder whatever its spelling, because rustup reads it as that nightly with any triple.
/// A pin that carries a triple names a folder spelled with a triple only word for word:
/// `nightly-2026-11-16-aarch64-apple-darwin` leaves the folder `nightly-2026-11-16-x86_64-unknown-linux-gnu` unpinned.
/// It does name a folder spelled short,
/// and that errs toward keeping:
/// the triple a short folder holds is whatever this host resolves the plain name to,
/// which this reader does not ask rustup,
/// so a pin of another triple keeps the short folder here
/// (Low 2 of the alpha.22 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinnedNameNaming = (pinned: Set<string>, short: string, directoryName: string): string | undefined => { for (const pin of pinned) { if (pin === short || pin === directoryName) return pin; if (directoryName === short && pin.startsWith(short) && pin[short.length] === '-') return pin; } };
/// ```
pub(crate) fn pinned_name_naming(
    pinned: &HashSet<String>,
    short: &str,
    directory_name: &str,
) -> Option<String> {
    for pin in pinned {
        // What: a pin equal to either spelling, or a pin longer than the short name while the folder is spelled short.
        // Why: the three cases are the ones rustup itself reads as one toolchain, and a pin of one triple is not a pin of another
        // (Low 2 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pin === short || pin === directoryName) return pin;
        // if (directoryName === short && pin.startsWith(short) && pin[short.length] === '-') return pin;
        // ```
        if pin == short || pin == directory_name {
            return Some(pin.clone());
        }
        if directory_name == short
            && let Some(after) = pin.strip_prefix(short)
            && after.starts_with('-')
        {
            return Some(pin.clone());
        }
    }
    return None;
}

/// What:
/// What:
/// `impl Pins` records a pin and a file that could not be read,
/// and answers the sentence that keeps every nightly when one could not.
/// Why:
/// One place adds a name and one place says why every dated nightly is kept,
/// so a caller cannot read half a pin set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pins.add(name); pins.notRead(path, why); pins.unreadReason(): string | undefined
/// ```
impl Pins {
    /// A pin set whose files were all read.
    pub fn from_names(names: &HashSet<String>) -> Pins {
        return Pins {
            names: names.clone(),
            files_not_read: Vec::new(),
        };
    }

    /// Adds a name,
    /// when it can name a dated nightly.
    fn add(
        &mut self,
        name: &str,
    ) {
        if name.starts_with(NIGHTLY_PREFIX) {
            self.names.insert(name.to_string());
        }
    }

    /// Names a pin file that is there and could not be read.
    fn not_read(
        &mut self,
        path: &Path,
        why: &str,
    ) {
        self.files_not_read
            .push(format!("{}: {why}", path.display()));
    }

    /// The reason every dated nightly is kept,
    /// when a pin file could not be read.
    pub fn unread_reason(&self) -> Option<String> {
        let first: &String = self.files_not_read.first()?;
        let more: String = match self.files_not_read.len() {
            1 => String::new(),
            count => format!(" (and {} more such file(s))", count - 1),
        };
        return Some(format!(
            "a pin file this pass could not read may name any dated nightly, so this one is kept: {first}{more}"
        ));
    }
}

/// What:
/// `pub fn pinned_by(checkouts: &[PathBuf], settings: &Path) -> Pins` is every toolchain name some checkout pins,
/// plus the default and the overrides in rustup's settings file,
/// and every pin file that could not be read.
/// Why:
/// All of the names are kept,
/// and a pin file that could not be read keeps every dated nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pinnedBy(checkouts: string[], settings: string): Pins
/// ```
pub fn pinned_by(
    checkouts: &[PathBuf],
    settings: &Path,
) -> Pins {
    let mut pins: Pins = Pins::from_names(&HashSet::new());
    for checkout in checkouts {
        pins_in(checkout, &mut pins);
    }
    match pin_file_text(settings) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(settings, &why),
        PinText::Text(text) => {
            for line in text.lines() {
                if let Some((_, value)) = line.split_once('=') {
                    pins.add(value.trim().trim_matches('"'));
                }
            }
        }
    }
    return pins;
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
/// function namedInEnvironments(procRoot: string): Set<string>
/// ```
fn named_in_environments(proc_root: &Path) -> HashSet<String> {
    let mut named: HashSet<String> = HashSet::new();
    let Ok(entries) = fs::read_dir(proc_root) else {
        return named;
    };
    for entry in entries.flatten() {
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
    return named;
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
    let environment_names: HashSet<String> = named_in_environments(proc_root);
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
    environment_names: &HashSet<String>,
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
    // What: `pinned_name_naming` answers a pin that names this toolchain under either spelling, with or without its triple.
    // Why: a pin of `nightly-2026-11-16-x86_64-unknown-linux-gnu` names the folder `nightly-2026-11-16`
    // (Low 2 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pin = pinnedNameNaming(pinned.names, [short, toolchain.directoryName]);
    // if (pin !== undefined) return { keep: `a checkout's lock or rustup's settings pin ${pin}` };
    // ```
    if let Some(pin) = pinned_name_naming(&pinned.names, short, toolchain.directory_name.as_str()) {
        return ToolchainVerdict::Keep(format!("a checkout's lock or rustup's settings pin {pin}"));
    }
    for name in [short, toolchain.directory_name.as_str()] {
        if environment_names.contains(name) {
            return ToolchainVerdict::Keep(format!("a process has {TOOLCHAIN_VARIABLE}={name}"));
        }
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
    let scan: ScanReport = scan_processes(proc_root, &[toolchain.path.as_path()], &[], own_pid);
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
                "would retire toolchain {} ({bytes} bytes): no checkout's lock pins it, no process names or uses it",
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
            "asking rustup to uninstall toolchain {} (device {} inode {}, {bytes} bytes): no checkout's lock pins it, no process names or uses it, last changed {} s ago; proof: {} ; pinned names considered: {}",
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
