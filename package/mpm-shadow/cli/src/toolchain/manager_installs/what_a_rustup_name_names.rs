//! What:
//! The channel a name `rustup toolchain list` printed stands for,
//! or nothing when the name is not a toolchain rustup installed for a channel.
//! Why:
//! rustup installs a channel as `<channel>[-<date>]-<host triple>` and prints that name
//! (`PartialToolchainDesc::resolve` and `ToolchainDesc`'s `Display` in rustup's `src/dist/mod.rs`,
//! and `list_toolchains` in `src/config.rs` printing `toolchain.to_string()`),
//! so a listing row is the toolchain a channel resolves to only when the text after the channel and its date is
//! one of rustup's target tuples.
//! A test that asks whether a row merely begins with `<channel>-` takes a dated nightly for the bare `nightly` and
//! `1.80.0-beta.1` for `1.80.0`,
//! which leaves the row's toolchain removed while the run reports that rustup still lists it
//! (the second-pass read of `0.2.7-alpha.26`,
//! M1).
//! rustup's own parse is the one followed here:
//! a channel of `nightly`,
//! `beta`,
//! `stable` or a version,
//! a `YYYY-MM-DD` date,
//! then a target tuple,
//! and every part of that tuple is a name rustup lists
//! (`src/dist/mod.rs`,
//! `ParsedToolchainDesc`'s regex,
//! and `src/dist/target_tuple.rs`,
//! `PartialTargetTuple::new`).
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theChannelAListedToolchainNames(row: string): string | undefined;
//! ```

/// The parts rustup builds a target tuple out of,
/// one `arch` / `os` / `env` line per name,
/// copied from rustup's `src/dist/target_tuple/known.rs`.
const TARGET_TUPLE_PARTS: &str = include_str!("rustup_target_tuple_parts.txt");

/// The channels rustup knows by name rather than by number.
const NAMED_CHANNELS: [&str; 3] = ["nightly", "beta", "stable"];

/// The number of characters a `YYYY-MM-DD` date takes.
const DATE_LENGTH: usize = 10;

/// What:
/// Whether `name` is one of the arch,
/// os or env names rustup builds a target tuple out of,
/// in the place `part` names.
/// Why:
/// rustup accepts a tuple only when each of its parts is a name it lists,
/// so `beta.1` and a custom toolchain's own words are not a tuple,
/// and a name that carries one is therefore not the toolchain a channel resolves to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isATuplePart(part: 'arch' | 'os' | 'env', name: string): boolean
/// ```
fn is_a_tuple_part(
    part: &str,
    name: &str,
) -> bool {
    for line in TARGET_TUPLE_PARTS.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let Some((kind, listed)) = line.split_once(' ') else {
            continue;
        };
        if kind == part && listed == name {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether `text` is a target tuple:
/// an arch,
/// an os,
/// an arch and an os,
/// or either of those with an env,
/// each being a name rustup lists and each appearing once in that order.
/// Why:
/// rustup's own tuple parse takes an optional arch,
/// an optional os and an optional env in that order
/// (`PartialTargetTuple::new`),
/// so this is what tells a host triple from a custom toolchain's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isATargetTuple(text: string): boolean
/// ```
fn is_a_target_tuple(text: &str) -> bool {
    let pieces: Vec<&str> = text.split('-').collect();
    if pieces.iter().any(|piece| return piece.is_empty()) {
        return false;
    }
    // What: every way of cutting the pieces into arch, os and env in that order, each cut keeping a name whole,
    //  because an os name may itself hold a hyphen (`pc-windows`) and the boundaries are what the parse turns on.
    // Why: rustup accepts the parts in one order only, so the same three names in another order are not a tuple it
    //  would take, and no single fixed cut covers both a one-word and a two-word os.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let archEnd = 0; archEnd <= pieces.length; archEnd++)
    //   for (let osEnd = archEnd; osEnd <= pieces.length; osEnd++)
    //     if (isTupleAt(pieces, archEnd, osEnd)) return true;
    // ```
    for arch_end in 0..=pieces.len() {
        if arch_end > 0 && !is_a_tuple_part("arch", &pieces[..arch_end].join("-")) {
            continue;
        }
        for os_end in arch_end..=pieces.len() {
            if os_end > arch_end && !is_a_tuple_part("os", &pieces[arch_end..os_end].join("-")) {
                continue;
            }
            let env: String = pieces[os_end..].join("-");
            if env.is_empty() || is_a_tuple_part("env", &env) {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// Whether `text` is a `YYYY-MM-DD` date.
/// Why:
/// rustup reads the text between the channel and the target as a date,
/// so a name that carries one is a dated toolchain and stands for the channel with that date,
/// not for the bare channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isADate(text: string): boolean
/// ```
fn is_a_date(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    if bytes.len() != DATE_LENGTH || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        if index != 4 && index != 7 && !byte.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
/// The number of characters a channel starting at the front of `row` takes,
/// or nothing when `row` does not begin with one of rustup's channels.
/// Why:
/// rustup's channel is one of three names or a version with an optional beta tag,
/// and a row that begins with anything else is a custom toolchain,
/// whose name says nothing about any channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLengthOfTheChannel(row: string): number | undefined
/// ```
fn the_length_of_the_channel(row: &str) -> Option<usize> {
    for channel in NAMED_CHANNELS {
        if row == channel || row.starts_with(&format!("{channel}-")) {
            return Some(channel.len());
        }
    }
    return the_length_of_the_version(row);
}

/// What:
/// The number of characters a version takes at the front of `row`,
/// or nothing when it does not begin with one,
/// following rustup's version pattern:
/// one digit of major,
/// a minor that is `0` or has no leading zero,
/// an optional patch of the same shape,
/// and an optional `-beta` with an optional `.[0-9]{1,2}`.
/// Why:
/// `1.80.0-beta.1` is a channel of its own in rustup,
/// so it must not be read as the version `1.80.0` with a suffix,
/// and the same read tells `1.80.0-x86_64-unknown-linux-gnu` from a name that begins with a version and goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLengthOfTheVersion(row: string): number | undefined
/// ```
fn the_length_of_the_version(row: &str) -> Option<usize> {
    let bytes: &[u8] = row.as_bytes();
    if !bytes.first().is_some_and(u8::is_ascii_digit) || bytes.get(1) != Some(&b'.') {
        return None;
    }
    let mut at: usize = 2;
    at += the_length_of_a_number(bytes.get(at..)?, 2)?;
    if bytes.get(at) == Some(&b'.') {
        at += 1 + the_length_of_a_number(bytes.get(at + 1..)?, 1)?;
    }
    if bytes.get(at..).is_some_and(|rest| return rest.starts_with(b"-beta")) {
        at += "-beta".len();
        if bytes.get(at) == Some(&b'.') {
            at += 1 + the_length_of_a_number(bytes.get(at + 1..)?, 1)?;
        }
    }
    return Some(at);
}

/// What:
/// The number of characters of the number `text` begins with,
/// which is `0` alone or a digit between `1` and `9` followed by at most `extra` more digits.
/// Why:
/// rustup's pattern refuses a leading zero and caps each part's width,
/// so a wider or zero-led number is not a channel,
/// and reading it as one would take another name for the channel's toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLengthOfANumber(text: string, extra: number): number | undefined
/// ```
fn the_length_of_a_number(
    text: &[u8],
    extra: usize,
) -> Option<usize> {
    match text.first()? {
        b'0' => return Some(1),
        digit if digit.is_ascii_digit() => {
            let mut length: usize = 1;
            while length <= extra && text.get(length).is_some_and(u8::is_ascii_digit) {
                length += 1;
            }
            return Some(length);
        }
        _ => return None,
    }
}

/// What:
/// The channel text a listing row names:
/// the channel,
/// then the date when the name carries one,
/// and nothing when the row is not a toolchain rustup installed for a channel.
/// Why:
/// The record of an install names a channel,
/// and rustup prints the toolchain it resolved that channel to,
/// so the question "does rustup still list what this row asked for" is whether a listed name stands for that
/// same channel text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theChannelAListedToolchainNames(row: string): string | undefined
/// ```
pub fn the_channel_a_listed_toolchain_names(row: &str) -> Option<String> {
    let length: usize = the_length_of_the_channel(row)?;
    let channel: &str = row.get(..length)?;
    let rest: &str = row.get(length..)?;
    let mut text: String = channel.to_string();
    if let Some(after) = rest.strip_prefix('-')
        && let Some(date) = after.get(..DATE_LENGTH)
        && is_a_date(date)
    {
        text.push('-');
        text.push_str(date);
        let after_the_date: &str = &after[DATE_LENGTH..];
        let target: &str = after_the_date.strip_prefix('-').unwrap_or(after_the_date);
        if target.is_empty() || is_a_target_tuple(target) {
            return Some(text);
        }
        return None;
    }
    let target: &str = rest.strip_prefix('-').unwrap_or(rest);
    if target.is_empty() || is_a_target_tuple(target) {
        return Some(text);
    }
    return None;
}
