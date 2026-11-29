//! What:
//! What pins a toolchain:
//! the `rust-toolchain` and `rust-toolchain.toml` files of every registered checkout,
//! its `toolchain.lock.json`,
//! its `.cache/toolchain.env.json`,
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
/// `use crate::lean_rustup_toolchains::TOOLCHAIN_VARIABLE;` imports the variable a checkout's environment file names its toolchain
/// in.
/// Why:
/// The environment file is a pin of the same kind as a pin file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN'
/// ```
use crate::lean_rustup_toolchains::TOOLCHAIN_VARIABLE;
/// What:
/// `use crate::lean_text::read_small_text;
/// What:
/// `use crate::lean_build_trees::directories_of;` imports the listing of a folder's subfolders.
/// Why:
/// The keyed folders of the base are found by three listings of subfolders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { directoriesOf } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::directories_of;
/// What:
/// `use crate::lean_keyed_folder::{KEYED_DIRECTORY, read_ledger};` imports the name of the folder the keyed build folders are under
/// and the read of the record that names their workspace.
/// Why:
/// rustup's walk starts at the workspace a keyed folder was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYED_DIRECTORY, readLedger } from '../lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    read_ledger,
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
/// `use std::collections::HashSet;` imports the set the pinned names are held in.
/// Why:
/// Membership is the only question asked of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinned = new Set<string>()
/// ```
use std::collections::HashSet;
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

/// The most bytes of `toolchain.lock.json`, `.cache/toolchain.env.json` and rustup's `settings.toml` that are read,
/// which are the three pin files other tools write rather than a person.
/// Why:
/// One bound of 64 KiB served every pin file,
/// and this repository's own `toolchain.lock.json` is 65,049 bytes at `2026-11-29`,
/// so the first tool entry added to it would have kept every dated nightly for good
/// (Medium 2 of the alpha.23 read).
/// The value is sized from what the file has to hold, measured:
/// the lock was 65,049 bytes for 67 tools at that commit
/// (`git cat-file -s`), which is about 971 bytes a tool,
/// and it grew by 36 bytes when one tool's artifacts changed on 2026-11-28,
/// so 1 MiB holds about a thousand tools,
/// and rustup's `settings.toml` was 103 bytes with no override on 2026-11-29,
/// with about a hundred bytes an override, so 1 MiB holds about ten thousand directories.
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

/// A name counts as a pin only when it starts with this:
/// a candidate is a dated nightly,
/// so no other spelling can name one.
const NIGHTLY_PREFIX: &str = "nightly-";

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
/// `fn pin_file_text(path: &Path) -> PinText` reads a pin file,
/// and tells a file that is not there from one that is there and denies the way.
/// Why:
/// A pin file that cannot be read is not a pin file that pins nothing:
/// only the operating system's own `NotFound` is absence,
/// and every other answer keeps the toolchains the file might have pinned.
/// The read waits on nothing and follows a link,
/// so a pipe or a device at a pin file's name cannot hold the pass,
/// and it stops at the length no file of that kind exceeds.
/// A file past that length is read as a file this pass could not read,
/// and the line that keeps every dated nightly for it names the file, its size and the bound,
/// because a bound a real file has outgrown must be a line a person reads rather than a silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinFileText = (path: string): PinText => { try { return { text: readSmallText(path, pinFileBytes(path)) }; } catch (error) { return error.code === 'ENOENT' ? { absent: true } : { notRead: String(error) }; } };
/// ```
fn pin_file_text(path: &Path) -> PinText {
    return match read_small_text(path, pin_file_bytes(path)) {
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
    pins_in_directory(checkout, pins);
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
            "a pin file this pass could not read may name any dated nightly, so every dated nightly is kept until that file is read: {first}{more}"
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
    base: Option<&Path>,
) -> Pins {
    let mut pins: Pins = Pins::from_names(&HashSet::new());
    for checkout in checkouts {
        pins_in(checkout, &mut pins);
    }
    // What: `base` is where the keyed folders are, and it is read for the workspaces their ledgers name.
    // Why: rustup's walk starts at the directory the build runs in, which for a tree of the base is the workspace its ledger
    // names, and a pin there is one the pass could not otherwise know of (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (base !== undefined) pinsInWorkspacesOf(base, pins);
    // ```
    if let Some(found) = base {
        pins_in_workspaces_of(found, &mut pins);
    }
    // What: every registered checkout's ancestors are read for the pin files rustup's walk reaches above it.
    // Why: a pin in a folder above a checkout selects the toolchain for every build inside that folder,
    // and this pass read the checkout's root alone (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const checkout of checkouts) pinsInAncestorsOf(checkout, pins);
    // ```
    for checkout in checkouts {
        pins_in_ancestors_of(checkout, &mut pins);
    }
    match pin_file_text(settings) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(settings, &why),
        PinText::Text(text) => pins_of_settings(&text, &mut pins, settings),
    }
    // What: `fallback_settings_path()` is the settings file rustup reads when the user's has no default toolchain.
    // Why: a default named there selects the toolchain of every build with no pin of its own,
    // so a nightly it names is one nothing may retire
    // (Medium 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = process.env.RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS ?? '/etc/rustup/settings.toml'; const read = pinFileText(fallback); if ('text' in read) pinsOfSettings(read.text, pins, fallback); else if ('notRead' in read) pins.notRead(fallback, read.notRead);
    // ```
    let fallback: PathBuf = fallback_settings_path();
    match pin_file_text(&fallback) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(&fallback, &why),
        PinText::Text(text) => pins_of_settings(&text, &mut pins, &fallback),
    }
    return pins;
}

/// What:
/// `fn fallback_settings_path() -> PathBuf` is where rustup looks for the settings file it falls back to.
/// Why:
/// rustup reads `RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS` when it is set and `/etc/rustup/settings.toml` otherwise
/// (`src/config.rs:322` and `:376-386` of `rustup` `c2a1d19eb11d`),
/// so the pass reads the same name rather than a copy of the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fallbackSettingsPath = (): string => process.env.RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS ?? '/etc/rustup/settings.toml';
/// ```
fn fallback_settings_path() -> PathBuf {
    return std::env::var_os("RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            return PathBuf::from("/etc/rustup/settings.toml");
        });
}

/// What:
/// `fn pins_in_ancestors_of(checkout: &Path, pins: &mut Pins)` reads the two pin file names of every folder above a checkout,
/// up to the root,
/// and adds the names they pin.
/// Why:
/// rustup walks from the directory the build runs in up to the root
/// (`src/config.rs:694-808` of `rustup` `c2a1d19eb11d`),
/// so a `rust-toolchain` file in a folder above a checkout selects the toolchain for every build under it,
/// and a pass that read only the checkout's own root retired the nightly it names
/// (Medium 1 of the alpha.23 read).
/// What it cannot reach is said where the pin set is described.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInAncestorsOf(checkout: string, pins: Pins): void
/// ```
fn pins_in_ancestors_of(
    checkout: &Path,
    pins: &mut Pins,
) {
    // What: `checkout.ancestors().skip(1)` walks from the checkout's parent to `/`, which is the part of rustup's walk the
    // checkout's own root does not cover.
    // Why: the root itself is read by `pins_in`, and reading it twice would put its unreadable files in the answer twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const above of ancestorsOf(checkout).slice(1)) pinsInDirectory(above, pins, ['rust-toolchain', 'rust-toolchain.toml']);
    // ```
    for above in checkout.ancestors().skip(1) {
        pins_in_directory(above, pins);
    }
}

/// What:
/// `fn pins_in_workspaces_of(base: &Path, pins: &mut Pins)` reads the pin files of the workspace every keyed folder of the base
/// records, and of every folder above it.
/// Why:
/// The build that wrote a keyed folder ran in the workspace its ledger names,
/// and rustup read that folder and its ancestors when it did,
/// so a pin in the workspace's own folder is one this pass could not otherwise know of.
/// An unreadable ledger leaves a workspace nothing names, which is the state the trees pass keeps for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInWorkspacesOf(base: string, pins: Pins): void
/// ```
fn pins_in_workspaces_of(
    base: &Path,
    pins: &mut Pins,
) {
    // What: `directories_of(base.join(KEYED_DIRECTORY))` lists one folder per toolchain, and the loop below stops at the shard and
    // the key, which is where a keyed folder is.
    // Why: walking the base any deeper would read every tree's files, and a keyed folder's ledger is at its root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const toolchain of directoriesOf(join(base, KEYED_DIRECTORY))) for (const shard of directoriesOf(toolchain)) for (const tree of directoriesOf(shard)) pinsInDirectory(tree, pins);
    // ```
    for toolchain in directories_of(&base.join(KEYED_DIRECTORY)) {
        for shard in directories_of(&toolchain) {
            for tree in directories_of(&shard) {
                // What: `read_ledger(tree)` is the workspace root the folder was made for, and a folder with no readable record names
                // none.
                // Why: the pin files are read where the build ran, which the record is the only evidence of.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const root = readLedger(tree); if (root === undefined) continue; pinsInDirectory(root, pins); for (const above of ancestorsOf(root).slice(1)) pinsInDirectory(above, pins);
                // ```
                let Some(root) = read_ledger(&tree) else {
                    continue;
                };
                pins_in_directory(&root, pins);
                pins_in_ancestors_of(&root, pins);
            }
        }
    }
}

/// What:
/// `fn pins_in_directory(directory: &Path, pins: &mut Pins)` reads the two pin file names of one folder,
/// and names every one it could not read.
/// Why:
/// The two names are read the same way in the three places rustup's walk reaches them,
/// so the reading is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInDirectory(directory: string, pins: Pins): void
/// ```
fn pins_in_directory(
    directory: &Path,
    pins: &mut Pins,
) {
    for (name, form) in [
        ("rust-toolchain", PinForm::Both),
        ("rust-toolchain.toml", PinForm::Toml),
    ] {
        let path: PathBuf = directory.join(name);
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
/// `fn pins_of_settings(text: &str, pins: &mut Pins, file: &Path)` adds what rustup's own settings file pins:
/// its `default_toolchain` and the toolchain of every directory override.
/// Why:
/// The file is TOML and rustup reads it as TOML,
/// while this reader split each line at its first `=`,
/// so an override keyed by a directory whose name holds `=` was read as the rest of a key and its nightly looked unpinned
/// (Medium 1 of the alpha.23 read).
/// A file that is not TOML is a file the pass could not read,
/// and every dated nightly is kept for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsOfSettings(text: string, pins: Pins, file: string): void
/// ```
fn pins_of_settings(
    text: &str,
    pins: &mut Pins,
    file: &Path,
) {
    let Ok(document) = text.parse::<DocumentMut>() else {
        pins.not_read(file, "it is not the TOML rustup reads its settings as");
        return;
    };
    if let Some(default) = document
        .get("default_toolchain")
        .and_then(toml_edit::Item::as_str)
    {
        pins.add(default);
    }
    let Some(overrides) = document.get("overrides").and_then(toml_edit::Item::as_table_like) else {
        return;
    };
    for (_, value) in overrides.iter() {
        if let Some(name) = value.as_str() {
            pins.add(name);
        }
    }
}
