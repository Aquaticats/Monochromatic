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

/// The most bytes of a toolchain pin file that are read.
/// Why:
/// A `rust-toolchain` file is one line or a handful of them,
/// rustup reads it whole with no bound of its own,
/// and 64 KiB is far longer than any such file and short enough that a file of another kind at the name is refused rather than
/// read.
const PIN_FILE_BYTES: usize = 64 * 1024;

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
