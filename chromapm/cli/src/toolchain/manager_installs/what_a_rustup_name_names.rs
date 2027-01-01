//! What:
//! The parts a name `rustup toolchain list` printed is made of,
//! the channel text it stands for,
//! and the directory name rustup resolves a channel to on this host,
//! or nothing when the name is not a toolchain rustup installed for a channel.
//! Why:
//! rustup installs a channel as `<channel>[-<date>]-<host triple>` and prints that name
//! (`PartialToolchainDesc::resolve` and `ToolchainDesc`'s `Display` in rustup's `src/dist/mod.rs`,
//! and `list_toolchains` in `src/cli/common.rs` printing `toolchain.to_string()`),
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
//! The tuple may be partial (`stable-gnu`,
//! `nightly-x86_64-linux`),
//! and rustup fills every part it leaves out from the host tuple
//! (`PartialToolchainDesc::resolve`,
//! which is what `rustup toolchain uninstall`,
//! `rustup which` and `default` all resolve a name with):
//! so two texts that name one toolchain (`stable`,
//! `stable-gnu`,
//! `stable-x86_64-unknown-linux-gnu`) are one toolchain here too,
//! and a channel installed for another target is not the toolchain the channel names on this host
//! (the second-pass read of `0.2.7-alpha.27`,
//! M1,
//! L2 and L4).
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TargetParts = { arch?: string; os?: string; env?: string };
//! export function thePartsAListedToolchainNames(row: string): { channelText: string; target: TargetParts } | undefined;
//! export function theChannelAListedToolchainNames(row: string): string | undefined;
//! export function theDirectoryAChannelResolvesTo(name: string, hostTuple: string): string | undefined;
//! export function theHostTupleRustupPrints(showOutput: string): string | undefined;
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
/// A target tuple rustup read,
/// as the three parts it is made of.
/// Why:
/// Each part rustup's parse leaves out is filled from the host tuple
/// (`PartialToolchainDesc::resolve`),
/// so a name has to be read as the three parts and not as one text:
/// `stable-gnu` and `stable` are the same toolchain only when the missing parts are the host's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetParts = { arch?: string; os?: string; env?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TargetParts {
    /// The CPU architecture,
    /// when the tuple names one.
    pub arch: Option<String>,
    /// The operating system,
    /// when the tuple names one.
    pub os: Option<String>,
    /// The environment,
    /// when the tuple names one.
    pub env: Option<String>,
}

/// What:
/// One toolchain name a listing printed,
/// as the channel text it stands for and the target tuple after it.
/// Why:
/// The record of an install names a channel,
/// and the question "is this install still there" is what the channel resolves to on this host rather than what
/// any row happens to begin with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedName = { channelText: string; target: TargetParts };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListedName {
    /// The channel the name stands for,
    /// with rustup's date when the name carries one.
    pub channel_text: String,
    /// The target tuple after the channel and its date,
    /// which is empty when the name carries none.
    pub target: TargetParts,
}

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
/// The arch,
/// os and env a target tuple in `text` names,
/// or nothing when some word of it is not a name rustup lists.
/// Why:
/// rustup's own tuple parse takes an optional arch,
/// an optional os and an optional env in that order
/// (`PartialTargetTuple::new`),
/// and an os name may itself hold a hyphen (`unknown-linux`),
/// so every way of cutting the words into those three parts has to be tried before the text is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePartsOfATargetTuple(text: string): TargetParts | undefined
/// ```
fn the_parts_of_a_target_tuple(text: &str) -> Option<TargetParts> {
    let pieces: Vec<&str> = text.split('-').collect();
    if pieces.iter().any(|piece| return piece.is_empty()) {
        return None;
    }
    for arch_end in 0..=pieces.len() {
        let arch: Option<String> = (arch_end > 0).then(|| return pieces[..arch_end].join("-"));
        if let Some(named) = &arch
            && !is_a_tuple_part("arch", named)
        {
            continue;
        }
        for os_end in arch_end..=pieces.len() {
            let os: Option<String> =
                (os_end > arch_end).then(|| return pieces[arch_end..os_end].join("-"));
            if let Some(named) = &os
                && !is_a_tuple_part("os", named)
            {
                continue;
            }
            let env: Option<String> =
                (os_end < pieces.len()).then(|| return pieces[os_end..].join("-"));
            if let Some(named) = &env
                && !is_a_tuple_part("env", named)
            {
                continue;
            }
            return Some(TargetParts {
                arch,
                os,
                env,
            });
        }
    }
    return None;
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
    if bytes
        .get(at..)
        .is_some_and(|rest| return rest.starts_with(b"-beta"))
    {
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
/// The channel text rustup settles a version on before it reads it:
/// `1.0` to `1.8` are written with their `.0` patch,
/// and every other channel text stands as it is.
/// Why:
/// Those releases have no v2 manifest and no point releases,
/// so rustup turns `1.8` into `1.8.0` before it reads the channel
/// (`src/dist/mod.rs`,
/// `ParsedToolchainDesc::from_str`,
/// the `match` that rewrites the channel),
/// and the directory it installs under that name is `1.8.0-<tuple>`:
/// without the rewrite a lock naming `1.8` and a listing that printed `1.8.0-…` were two toolchains here
/// (the second-pass read of `0.2.7-alpha.28`,
/// L4).
/// A real `rustup 1.29.3` resolved `1.8` to `1.8.0-x86_64-unknown-linux-gnu` in a throwaway `RUSTUP_HOME`
/// (`rustup which --toolchain 1.8 rustc`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChannelRustupSettlesOn(channel: string): string {
///   return ['1.0','1.1','1.2','1.3','1.4','1.5','1.6','1.7','1.8'].includes(channel) ? `${channel}.0` : channel;
/// }
/// ```
pub(crate) fn the_channel_rustup_settles_on(channel: &str) -> String {
    for two_part in [
        "1.0", "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8",
    ] {
        if channel == two_part {
            return format!("{two_part}.0");
        }
    }
    return channel.to_string();
}

/// What:
/// The channel text and the target tuple a listing row names,
/// or nothing when the row is not a toolchain rustup installed for a channel.
/// Why:
/// rustup's own parse of a toolchain name is `^(channel)(?:-(YYYY-MM-DD))?(?:-(.+))?$`
/// (`src/dist/mod.rs`,
/// `ParsedToolchainDesc::from_str`),
/// so the hyphen before the date or the target is part of the name and the target needs at least one character:
/// `1.80.0linux` and `nightly-` are names rustup refuses outright,
/// which makes them custom toolchains that say nothing about any channel
/// (the second-pass read of `0.2.7-alpha.27`,
/// L3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function thePartsAListedToolchainNames(row: string): ListedName | undefined
/// ```
pub fn the_parts_a_listed_toolchain_names(row: &str) -> Option<ListedName> {
    let length: usize = the_length_of_the_channel(row)?;
    let channel: &str = row.get(..length)?;
    let rest: &str = row.get(length..)?;
    if rest.is_empty() {
        return Some(ListedName {
            channel_text: the_channel_rustup_settles_on(channel),
            target: TargetParts::default(),
        });
    }
    let after: &str = rest.strip_prefix('-')?;
    if after.is_empty() {
        return None;
    }
    if let Some(date) = after.get(..DATE_LENGTH)
        && is_a_date(date)
    {
        let after_the_date: &str = &after[DATE_LENGTH..];
        if after_the_date.is_empty() {
            return Some(ListedName {
                channel_text: format!("{}-{date}", the_channel_rustup_settles_on(channel)),
                target: TargetParts::default(),
            });
        }
        let target: &str = after_the_date.strip_prefix('-')?;
        if target.is_empty() {
            return None;
        }
        return Some(ListedName {
            channel_text: format!("{}-{date}", the_channel_rustup_settles_on(channel)),
            target: the_parts_of_a_target_tuple(target)?,
        });
    }
    return Some(ListedName {
        channel_text: the_channel_rustup_settles_on(channel),
        target: the_parts_of_a_target_tuple(after)?,
    });
}

/// What:
/// The channel text a listing row names:
/// the channel,
/// then the date when the name carries one,
/// and nothing when the row is not a toolchain rustup installed for a channel.
/// Why:
/// The record of an install names a channel,
/// and rustup prints the toolchain it resolved that channel to,
/// so the question "does rustup still list what this row asked for" begins with whether a listed name stands for
/// that same channel text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theChannelAListedToolchainNames(row: string): string | undefined
/// ```
pub fn the_channel_a_listed_toolchain_names(row: &str) -> Option<String> {
    return Some(the_parts_a_listed_toolchain_names(row)?.channel_text);
}

/// What:
/// The toolchain directory rustup resolves `name` to when `host_tuple` is the tuple rustup calls the default host,
/// or nothing when `name` is no channel rustup would resolve.
/// Why:
/// `rustup toolchain uninstall <name>` resolves the name with `cfg.default_host_tuple()`
/// (`src/cli/rustup_mode.rs`,
/// `toolchain_remove`) and removes the one directory that names,
/// so this text is the only thing that decides whether an install the record names is still there:
/// a channel installed for another target resolves to a different directory and is another toolchain
/// (the second-pass read of `0.2.7-alpha.27`,
/// M1 and L2).
/// A custom name resolves to nothing,
/// because rustup keeps a custom toolchain under the name it was linked with and that name has no tuple to fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theDirectoryAChannelResolvesTo(name: string, hostTuple: string): string | undefined {
///   const listed = thePartsAListedToolchainNames(name);
///   if (!listed) return undefined;
///   const host = thePartsOfATargetTuple(hostTuple);
///   if (!host) return undefined;
///   const arch = listed.target.arch ?? host.arch;
///   const os = listed.target.os ?? host.os;
///   const env = listed.target.env ?? host.env;
///   if (!arch || !os) return undefined;
///   return `${listed.channelText}-${arch}-${os}${env ? `-${env}` : ''}`;
/// }
/// ```
pub fn the_directory_a_channel_resolves_to(
    name: &str,
    host_tuple: &str,
) -> Option<String> {
    let listed: ListedName = the_parts_a_listed_toolchain_names(name)?;
    let host: TargetParts = the_parts_of_a_target_tuple(host_tuple)?;
    let arch: String = listed.target.arch.or(host.arch)?;
    // What: whether the name itself named an operating system, which is what decides whether an environment may be
    //  filled in from the host.
    // Why: rustup fills the environment from the host only when the name names no operating system, because a name
    //  that does name one has to be able to say "no environment at all": `stable-linux` is `stable-x86_64-linux` to
    //  rustup, never `stable-x86_64-linux-gnu` (`src/dist/mod.rs`, `PartialToolchainDesc::resolve`, "If OS was
    //  specified, don't default to host environment"; a real `rustup 1.29.3` printed exactly that match in a
    //  throwaway `RUSTUP_HOME`). Reading it the other way kept `stable` for a lock that spells a toolchain no real
    //  rustup installs (the second-pass read of `0.2.7-alpha.28`, L4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namedAnOs = listed.target.os !== undefined;
    // ```
    let named_an_os: bool = listed.target.os.is_some();
    let os: String = listed.target.os.or(host.os)?;
    // What: the environment the name keeps, which the host fills only when the name named no operating system.
    // Why: this is the one expression rustup's `resolve` uses, so the directory this returns is the directory
    //  `rustup toolchain uninstall` resolves the same name to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = namedAnOs ? listed.target.env : (listed.target.env ?? host.env);
    // ```
    let env: Option<String> = if named_an_os {
        listed.target.env
    } else {
        listed.target.env.or(host.env)
    };
    let mut resolved: String = format!("{}-{arch}-{os}", listed.channel_text);
    if let Some(environment) = env {
        resolved.push('-');
        resolved.push_str(&environment);
    }
    return Some(resolved);
}

/// What:
/// The host tuple `rustup show` printed,
/// or nothing when the text holds no such line.
/// Why:
/// `rustup show` writes `Default host: <tuple>` as its first line
/// (`src/cli/rustup_mode.rs`,
/// `show`,
/// which prints `cfg.default_host_tuple()`),
/// and that is the tuple `rustup toolchain uninstall` resolves a channel with,
/// so it is the one answer this crate needs to know which directory a channel names on this machine.
/// A program other than rustup cannot work the tuple out:
/// `uname` does not say `gnu` or `musl`,
/// a host of another C library is the same kernel name,
/// and rustup's settings may name the tuple outright.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theHostTupleRustupPrints(showOutput: string): string | undefined {
///   for (const line of showOutput.split('\n'))
///     if (line.startsWith('Default host: ')) return line.slice('Default host: '.length).trim();
///   return undefined;
/// }
/// ```
pub fn the_host_tuple_rustup_prints(show_output: &str) -> Option<String> {
    for line in show_output.split('\n') {
        let Some(tuple) = line.strip_prefix("Default host: ") else {
            continue;
        };
        let trimmed: &str = tuple.trim();
        if trimmed.is_empty() {
            return None;
        }
        return Some(trimmed.to_string());
    }
    return None;
}

/// What:
/// Whether the toolchain name `name` that `rustup default` printed is the channel `channel` names on this host.
/// Why:
/// `rustup default` prints the resolved directory name (`nightly-2026-10-30-x86_64-unknown-linux-gnu`)
/// while the row names the channel (`nightly-2026-10-30`),
/// and a custom linked toolchain prints its own name (`mine`);
/// so the two are compared by the channel text and the target parts the row spells,
/// never by prefix alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNameMatchesTheChannel(name: string, channel: string): boolean {
///   if (name === channel) return true;
///   const printed = thePartsAListedToolchainNames(name);
///   const asked = thePartsAListedToolchainNames(channel);
///   if (!printed || !asked || printed.channelText !== asked.channelText) return false;
///   return (!asked.target.arch || printed.target.arch === asked.target.arch)
///     && (!asked.target.os || printed.target.os === asked.target.os)
///     && (!asked.target.env || printed.target.env === asked.target.env);
/// }
/// ```
pub fn the_name_matches_the_channel(
    name: &str,
    channel: &str,
) -> bool {
    if name == channel {
        return true;
    }
    let Some(printed) = the_parts_a_listed_toolchain_names(name) else {
        return false;
    };
    let Some(asked) = the_parts_a_listed_toolchain_names(channel) else {
        return false;
    };
    if printed.channel_text != asked.channel_text {
        return false;
    }
    if let Some(arch) = &asked.target.arch
        && printed.target.arch.as_ref() != Some(arch)
    {
        return false;
    }
    if let Some(os) = &asked.target.os
        && printed.target.os.as_ref() != Some(os)
    {
        return false;
    }
    if let Some(env) = &asked.target.env
        && printed.target.env.as_ref() != Some(env)
    {
        return false;
    }
    return true;
}
