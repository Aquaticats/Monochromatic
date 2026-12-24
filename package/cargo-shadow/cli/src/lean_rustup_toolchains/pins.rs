//! What:
//! What pins a toolchain:
//! the `rust-toolchain` and `rust-toolchain.toml` files of every registered checkout,
//! its toolchain lock,
//! in `chromapm.lock.json`,
//! its `.cache` environment record,
//! in `.cache/chromapm.env.json`,
//! and rustup's own settings.
//! Why:
//! A toolchain that any of them pins is in use,
//! and what a `rust-toolchain` file pins is what rustup reads from it,
//! in both file names and in both of its forms
//! (`doc/how-rustup-reads-a-pin-file.md`,
//! and High 1 of the second-pass read of `0.1.5-alpha.22`,
//! where the TOML form of the extension-less file stopped being read and a nightly was retired).
//! A pin file that is there and cannot be read as rustup reads it keeps every dated nightly,
//! and the line that keeps them names the file:
//! what a pass could not prove unwanted is kept.
//! It sits in a file of its own because `src/lean_rustup_toolchains.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pinnedBy(checkouts: string[], settings: string): Pins
//! ```

/// What:
/// `use crate::lean_identity::Deadline;` imports the run's deadline.
/// Why:
/// A pin scan stops when the deadline passed and marks its evidence incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
/// `use crate::lean_mounts::{Absence, absence_of};` imports the answer to whether a pin file that is not there may be inside a folder
/// whose file system is not mounted.
/// Why:
/// A pin file read as absent retires the nightly it might name,
/// and an absent file in a folder that holds nothing is no evidence that it pins nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { absenceOf } from '../lean_mounts.ts'
/// ```
use crate::lean_mounts::{
    Absence,
    absence_of,
};
/// What:
/// `use crate::lean_text::read_small_text;` imports the bounded read of a file that waits on nothing.
/// Why:
/// A pin file is a name in a checkout,
/// and a pipe or a device at it must not hold the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSmallText } from '../lean_text.ts'
/// ```
use crate::lean_text::read_small_text;
/// What:
/// `use std::collections::{HashMap, HashSet};` imports the set the pinned names are held in and the map from a name to the files
/// that named it.
/// Why:
/// Membership is the question asked of the set,
/// and the line that keeps a nightly asks the map where the name was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinned = new Map<string, string[]>()
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
/// `use std::io;` imports the error kind that tells an absent pin file from an unreadable one.
/// Why:
/// Only the operating system's own `NotFound` is absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENOENT } from 'node:constants'
/// ```
use std::io;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A checkout and a pin file are both named by paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use toml_edit::DocumentMut;` imports the reader of the TOML form of a pin file.
/// Why:
/// rustup parses such a file as TOML,
/// so this reader does too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml'
/// ```
use toml_edit::DocumentMut;

/// The most bytes of a `rust-toolchain` or `rust-toolchain.toml` file that are read.
/// Why:
/// A `rust-toolchain` file is one line or a handful of them,
/// rustup reads it whole with no bound of its own,
/// and 64 KiB is far longer than any such file and short enough that a file of another kind at the name is refused rather than
/// read.
/// It is a bound of its own rather than the one the records get,
/// because there is no measurement of such a file anywhere near this size:
/// the longest one this repository tracks is under 1 KiB.
const TOOLCHAIN_FILE_BYTES: usize = 64 * 1024;

/// The most bytes of a toolchain lock,
/// a `.cache` environment record and rustup's `settings.toml` that are read,
/// which are the three pin files other tools write rather than a person.
/// Why:
/// One bound of 64 KiB served every pin file,
/// and this repository's own lock is 65,049 bytes at `2026-11-29`,
/// so the first tool entry added to it would have kept every dated nightly for good
/// (Medium 2 of the alpha.23 read).
/// The value is sized from what the file has to hold,
/// measured:
/// the lock was 65,049 bytes for 67 tools at that commit
/// (`git cat-file -s`),
/// which is about 971 bytes a tool,
/// and it grew by 36 bytes when one tool's artifacts changed on 2026-11-28,
/// so 1 MiB holds about a thousand tools,
/// and rustup's `settings.toml` was 103 bytes with no override on 2026-11-29,
/// with about a hundred bytes an override,
/// so 1 MiB holds about ten thousand directories.
/// One lock over the bound in one registered checkout turns the retirement off for every checkout,
/// because the reason is asked of the whole pin set,
/// so the bound is set where the file reaches it rather than where today's copy sits.
const TOOLCHAIN_RECORD_BYTES: usize = 1024 * 1024;

/// What:
/// `fn pin_file_bytes(path: &Path) -> usize` is the most bytes of this pin file that are read.
/// Why:
/// The two `rust-toolchain` names hold a channel or a TOML section and the three records hold one entry per tool or per directory,
/// so one bound cannot be sized for both without either refusing a real record or reading a file of another kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinFileBytes = (path: string): number => ['rust-toolchain', 'rust-toolchain.toml'].includes(basename(path)) ? TOOLCHAIN_FILE_BYTES : TOOLCHAIN_RECORD_BYTES;
/// ```
fn pin_file_bytes(path: &Path) -> usize {
    let name: String = path
        .file_name()
        .map(|found| return found.to_string_lossy().to_string())
        .unwrap_or_default();
    return match name.as_str() {
        "rust-toolchain" | "rust-toolchain.toml" => TOOLCHAIN_FILE_BYTES,
        _ => TOOLCHAIN_RECORD_BYTES,
    };
}

/// What:
/// `mod pin_sources;` declares the directories a pin is read from.
/// Why:
/// rustup reads a pin in four places,
/// and the walk that finds them is a subject of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pinSources from './pins/pin_sources.ts'
/// ```
mod pin_sources;

/// What:
/// Keep the folder counts local to this pass.
/// Why:
/// Callers of `pinned_by` can keep using the public pin set without a reporting field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan } from './pins/pin_scan.ts'
/// ```
mod pin_scan;
/// Share the scanner with the pin readers and their private tests.
pub(super) use self::pin_scan::PinScan;
/// What:
/// `use self::pin_scan::{arm_pin_scan_deadline_after_checks, disarm_pin_scan_deadline};` shares the pin scan's test deadline switch.
/// Why:
/// A control of a scan cut midway through a fixture arms the check count and later disarms it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { armPinScanDeadlineAfterChecks, disarmPinScanDeadline } from './pins/pin_scan.ts'
/// ```
#[cfg(test)]
pub(crate) use self::pin_scan::{
    arm_pin_scan_deadline_after_checks,
    disarm_pin_scan_deadline,
};
/// Imports the three walks the pin set is built with,
/// and the reading of rustup's own settings files.
use self::pin_sources::{
    pins_in,
    pins_in_ancestors_of,
    pins_in_member_directories,
    pins_in_remembered_workspaces,
    pins_in_workspaces_of,
    pins_of_settings,
};

/// Re-exports the path of rustup's fallback settings file,
/// so the pass names it once and a test can hand the read its own.
pub(crate) use self::pin_sources::fallback_settings_path;

/// A name counts as a pin only when it starts with this:
/// a candidate is a dated nightly,
/// so no other spelling can name one.
const NIGHTLY_PREFIX: &str = "nightly-";

/// What a pin file says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum PinFileReading {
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
pub(super) enum PinForm {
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
/// the file each name was read from,
/// and every pin file this pass could not read.
/// Why:
/// A pin file that is there and could not be read may pin any dated nightly,
/// so the toolchains it might have pinned are kept and the line says which file
/// (High 1 of the alpha.22 read).
/// The file a name was read from is kept beside the name,
/// because the line that keeps a nightly for it named the nightly alone and left a person to search four kinds of place for the
/// file that holds it
/// (Low 2 of the second-pass read of `0.1.5-alpha.24`).
pub struct Pins {
    /// The names something pins.
    pub names: HashSet<String>,
    /// The files that named each pin,
    /// in the order they were read.
    pub sources: HashMap<String, Vec<PathBuf>>,
    /// One line for each pin file that is there and could not be read,
    /// naming the file and why,
    /// and one line when the deadline stopped the scan.
    pub files_not_read: Vec<String>,
}

/// What one read of a pin file found.
pub(super) enum PinText {
    /// The file is not there.
    Absent,
    /// The file was read whole.
    Text(
        /// Its whole text.
        String,
    ),
    /// The file is there and could not be read.
    NotRead(
        /// Why it could not be read.
        String,
    ),
}

/// What:
/// `fn pin_file_text(path: &Path, scan: &mut PinScan) -> PinText` reads a pin file,
/// and tells a file that is not there from one that is there and denies the way.
/// Why:
/// A pin file that cannot be read is not a pin file that pins nothing:
/// only the operating system's own `NotFound` is absence,
/// and every other answer keeps the toolchains the file might have pinned.
/// The read waits on nothing and follows a link,
/// so a pipe or a device at a pin file's name cannot hold the pass,
/// and it stops at the length no file of that kind exceeds.
/// A file past that length is read as a file this pass could not read,
/// and the line that keeps every dated nightly for it names the file,
/// its size and the bound,
/// because a bound a real file has outgrown must be a line a person reads rather than a silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinFileText = (path: string): PinText => { try { return { text: readSmallText(path, pinFileBytes(path)) }; } catch (error) { return error.code === 'ENOENT' ? { absent: true } : { notRead: String(error) }; } };
/// ```
pub(super) fn pin_file_text(
    path: &Path,
    scan: &mut PinScan,
) -> PinText {
    if scan.out_of_time() {
        return PinText::NotRead(String::from(
            "the run's deadline passed before this pin file was read",
        ));
    }
    return match read_small_text(path, pin_file_bytes(path)) {
        Ok(text) => PinText::Text(text),
        // What: `absence_of(path)` asks whether a file that is not there may be inside a folder that is not confirmed gone.
        // Why: a pin file of a checkout, a workspace or a build base on a file system that is not mounted answers `NotFound`, and a
        // pin file read as absent retires the nightly it names
        // (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
        // A file whose folder holds anything is inside a folder on a mounted file system, so it is absent there and the answer is
        // absence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) if (error.kind === 'NotFound') => { const absence = absenceOf(path); return absence.kind === 'maybe-not-mounted' ? { notRead: whyNotConfirmed(absence) } : { absent: true }; }
        // ```
        Err(error) if error.kind() == io::ErrorKind::NotFound => match absence_of(path) {
            not_confirmed @ Absence::MaybeNotMounted {
                ..
            } => PinText::NotRead(scan.explain(&not_confirmed)),
            Absence::Present | Absence::Gone => PinText::Absent,
        },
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
pub(super) fn reading_of_rust_toolchain(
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
/// it is read whole,
/// it names nothing,
/// and it pins nothing.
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
/// `fn without_comment(line: &str) -> &str` is a line of a toolchain file up to its comment.
/// Why:
/// A legacy `rust-toolchain` line may carry `# pinned for the gate` after its channel,
/// and a `#` inside the value's quotes is part of the name.
/// rustup reads a legacy line whole,
/// comment and all,
/// and refuses the name that results;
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
/// `pub fn pinned_name_naming(pinned: &HashSet<String>, short: &str, directory_name: &str) -> Option<String>` is a pin that
/// names the toolchain a directory holds.
/// Why:
/// A pin and a toolchain's folder name each may carry the triple or leave it off
/// (`nightly-2026-11-16` and `nightly-2026-11-16-x86_64-unknown-linux-gnu`).
/// The alpha.20 read found the folder spelled long and the pin short;
/// the alpha.21 read found the other direction,
/// where a short folder was retired although a long pin named it
/// (Low 2 of that read).
/// A short pin names the folder whatever its spelling,
/// because rustup reads it as that nightly with any triple.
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
pub fn pinned_name_naming(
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
/// pins.addFrom(name, file); pins.notRead(path, why); pins.unreadReason(): string | undefined
/// ```
impl Pins {
    /// A pin set whose files were all read.
    pub fn from_names(names: &HashSet<String>) -> Pins {
        return Pins {
            names: names.clone(),
            sources: HashMap::new(),
            files_not_read: Vec::new(),
        };
    }

    /// What:
    /// `fn add_from(&mut self, name: &str, file: &Path)` adds a name and the file it was read from.
    /// Why:
    /// The line that keeps a nightly for a pin names the file that holds it,
    /// /// /// so a person finds the pin file left behind by a
    /// workspace without searching every checkout and every ledger
    /// (Low 2 of the second-pass read of `0.1.5-alpha.24`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const addFrom = (name: string, file: string): void => { add(name); if (!sources.has(name)) sources.set(name, []); sources.get(name).push(file); };
    /// ```
    pub(super) fn add_from(
        &mut self,
        name: &str,
        file: &Path,
    ) {
        if !name.starts_with(NIGHTLY_PREFIX) {
            return;
        }
        self.names.insert(name.to_string());
        let held: &mut Vec<PathBuf> = self.sources.entry(name.to_string()).or_default();
        if !held.iter().any(|known| {
            return known == file;
        }) {
            held.push(file.to_path_buf());
        }
    }

    /// What:
    /// `pub fn named_by(&self, name: &str) -> Vec<PathBuf>` is the files that named one pin.
    /// Why:
    /// The keep line names one of them,
    /// and an empty answer means the name came from a caller that had no file to name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namedBy = (name: string): string[] => sources.get(name) ?? [];
    /// ```
    pub fn named_by(
        &self,
        name: &str,
    ) -> Vec<PathBuf> {
        return self.sources.get(name).cloned().unwrap_or_default();
    }

    /// Names a pin file that is there and could not be read.
    pub(super) fn not_read(
        &mut self,
        path: &Path,
        why: &str,
    ) {
        self.files_not_read
            .push(format!("{}: {why}", path.display()));
    }

    /// The reason every dated nightly is kept,
    /// when a pin file or a ledger could not be read.
    pub fn unread_reason(&self) -> Option<String> {
        let first: &String = self.files_not_read.first()?;
        let more: String = match self.files_not_read.len() {
            1 => String::new(),
            count => format!(" (and {} more such file(s))", count - 1),
        };
        return Some(format!(
            "the pins were not read whole, so every dated nightly is kept: {first}{more}"
        ));
    }

    /// What:
    /// `pub fn files_not_read_count(&self) -> usize` is how many pin files and ledgers this pass could not read.
    /// Why:
    /// A pass that retires nothing because it could not read a file prints the same count as one that had nothing to retire,
    /// so the line that counts the nightlies says how many files froze them
    /// (Medium 5 of the second-pass read of `0.1.5-alpha.27`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const filesNotReadCount = (pins: Pins): number => pins.filesNotRead.length;
    /// ```
    pub fn files_not_read_count(&self) -> usize {
        return self.files_not_read.len();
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
/// export function pinnedBy(checkouts: string[], settings: string, base: string | undefined, fallbackSettings: string): Pins
/// ```
pub fn pinned_by(
    checkouts: &[PathBuf],
    settings: &Path,
    base: Option<&Path>,
    fallback_settings: &Path,
) -> Pins {
    return pins_and_blocked_folders(checkouts, settings, base, fallback_settings, None, true).0;
}

/// What:
/// Read the pins and the folders that made a group of checks inconclusive.
/// Why:
/// The command can name every blocker in the same pass without rereading the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pins = new PinScan()
/// readAllPinSources(pins)
/// return pins.finish()
/// ```
pub(crate) fn pins_and_blocked_folders(
    checkouts: &[PathBuf],
    settings: &Path,
    base: Option<&Path>,
    fallback_settings: &Path,
    deadline: Option<&Deadline>,
    writes_records: bool,
) -> (Pins, Vec<String>) {
    let mut pins: PinScan = match deadline {
        Some(limit) => PinScan::bounded(*limit),
        None => PinScan::new(),
    };
    for checkout in checkouts {
        if pins.out_of_time() {
            return pins.finish();
        }
        pins_in(checkout, &mut pins);
        if pins.out_of_time() {
            return pins.finish();
        }
        // What: `pins_in_member_directories(checkout, &mut pins)` reads the pin files of every member directory of a registered
        // checkout.
        // Why: a build of a member runs in the member's directory, where rustup reads a pin file, and the pass reached that
        // directory only through a keyed folder's ledger, so a registered checkout with no keyed folder had its member's pin
        // unread and its nightly retired (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pinsInMemberDirectories(checkout, pins);
        // ```
        pins_in_member_directories(checkout, &mut pins);
    }
    // What: `base` is where the keyed folders are, and it is read for the workspaces their ledgers name.
    // Why: rustup's walk starts at the directory the build runs in, which for a tree of the base is the workspace its ledger
    // names, and a pin there is one the pass could not otherwise know of (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (base !== undefined) pinsInWorkspacesOf(base, pins);
    // ```
    // What: `seen` is the set of workspace roots already read, shared by the two sources of workspaces below.
    // Why: one workspace's files are read once, however many ledgers and entries name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set<string>()
    // ```
    let mut seen: HashSet<PathBuf> = HashSet::new();
    // The records of what each workspace pinned are in the state directory, and only a real run changes them.
    pins.state = crate::lean_progress::state_directory();
    pins.writes_records = writes_records;
    if let Some(found) = base {
        if pins.out_of_time() {
            return pins.finish();
        }
        pins_in_workspaces_of(found, &mut seen, &mut pins);
    }
    // What: the workspaces written down before their build folder was taken, from this tool's state directory.
    // Why: their ledgers are gone. They are read after the ledgers, because an entry is on the disk before its ledger goes,
    // so a run that takes folders beside this one cannot hide a workspace from both readings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pinsInRememberedWorkspaces(stateDirectory(), seen, pins)
    // ```
    if pins.out_of_time() {
        return pins.finish();
    }
    pins_in_remembered_workspaces(
        // `clone()` copies the path, so the scan can be changed while the list is read from it.
        pins.state.clone().as_deref(),
        &mut seen,
        &mut pins,
    );
    // What: every registered checkout's ancestors are read for the pin files rustup's walk reaches above it.
    // Why: a pin in a folder above a checkout selects the toolchain for every build inside that folder,
    // and this pass read the checkout's root alone (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const checkout of checkouts) pinsInAncestorsOf(checkout, pins);
    // ```
    for checkout in checkouts {
        if pins.out_of_time() {
            return pins.finish();
        }
        pins_in_ancestors_of(checkout, &mut pins);
    }
    if pins.out_of_time() {
        return pins.finish();
    }
    match pin_file_text(settings, &mut pins) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.result.not_read(settings, &why),
        PinText::Text(text) => pins_of_settings(&text, &mut pins, settings),
    }
    // What: `fallback_settings` is the settings file rustup reads when the user's has no default toolchain.
    // Why: a default named there selects the toolchain of every build with no pin of its own,
    // so a nightly it names is one nothing may retire
    // (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = pinFileText(fallbackSettings); if ('text' in read) pinsOfSettings(read.text, pins, fallbackSettings); else if ('notRead' in read) pins.notRead(fallbackSettings, read.notRead);
    // ```
    if pins.out_of_time() {
        return pins.finish();
    }
    match pin_file_text(fallback_settings, &mut pins) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.result.not_read(fallback_settings, &why),
        PinText::Text(text) => pins_of_settings(&text, &mut pins, fallback_settings),
    }
    return pins.finish();
}
