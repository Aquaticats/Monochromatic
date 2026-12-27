//! What:
//! Reads the options of `podman run`,
//! `podman create` and `podman build` after their command words,
//! to find whether the person named a proxy option,
//! a network of the host or none,
//! a runtime,
//! or help,
//! and for `run` and `create` where the image word stands.
//! Why:
//! A word after the image of `podman run` belongs to the container,
//! not to Podman,
//! so the scan stops at the image and never reads a container's own words as Podman options.
//! An unknown option or a missing value leaves the call unreadable,
//! and nothing is changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function scanRunLike(words: string[], start: number, family: CommandFamily): RunLikeScan | undefined
//! export function scanBuild(words: string[], start: number): BuildScan | undefined
//! ```

/// Import the option table and the two arities this scan reads.
use crate::options::{
    CommandFamily,
    OptionArity,
    OptionSpec,
    command_option,
};

/// What one `run` or `create` call's options say,
/// up to its image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunLikeScan {
    /// Whether any option was `--http-proxy`.
    pub saw_http_proxy: bool,
    /// Whether any `--network` value was `host`.
    pub saw_network_host: bool,
    /// Whether the call asked for help before its image.
    pub saw_help: bool,
    /// The position of the image word when the options end at one.
    pub image_index: Option<usize>,
}

/// What one `build` call's options say.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildScan {
    /// Whether any option was `--http-proxy`.
    pub saw_http_proxy: bool,
    /// Whether any `--network` value was `none`.
    pub saw_network_none: bool,
    /// Whether any `--network` value was `host`.
    pub saw_network_host: bool,
    /// Whether any option was `--runtime`.
    pub saw_runtime: bool,
    /// Whether the call asked for help or version before `--`.
    pub saw_help: bool,
}

/// The canonical names this scan watches,
/// one per field.
fn note_canonical(canonical: &str) -> (bool, bool, bool, bool) {
    return (
        canonical == "--http-proxy",
        canonical == "--network",
        canonical == "--runtime",
        canonical == "--help" || canonical == "--version",
    );
}

/// What:
/// `fn scan_run_like(...) -> Option<RunLikeScan>` walks the options of `run` or `create` until the image word,
/// which ends Podman's options.
/// Why:
/// `--env NAME` takes a value and `--rm` does not;
/// mistaking a value for the image would read container words as Podman options and miss a sign.
pub fn scan_run_like(
    words: &[&str],
    start: usize,
    family: CommandFamily,
) -> Option<RunLikeScan> {
    let mut saw_http_proxy: bool = false;
    let mut saw_network_host: bool = false;
    let mut saw_help: bool = false;
    let mut image_index: Option<usize> = None;
    let mut index: usize = start;
    while index < words.len() {
        let word: &str = words[index];
        if word == "--" {
            image_index = if index + 1 < words.len() {
                Some(index + 1)
            } else {
                None
            };
            break;
        }
        if !word.starts_with('-') || word == "-" {
            image_index = Some(index);
            break;
        }
        if word.starts_with("--") {
            let equals: Option<usize> = word.find('=');
            let name: &str = match equals {
                Some(at) => &word[..at],
                None => word,
            };
            let attached: Option<&str> = match equals {
                Some(at) => Some(&word[at + 1..]),
                None => None,
            };
            let spec: OptionSpec = command_option(family, name)?;
            let (proxy, network, _runtime, help) = note_canonical(spec.canonical);
            saw_http_proxy |= proxy;
            saw_help |= help;
            let mut value: Option<&str> = attached;
            let mut next: usize = index + 1;
            if spec.arity == OptionArity::Value && attached.is_none() {
                value = Some(*words.get(index + 1)?);
                next = index + 2;
            }
            if network && value == Some("host") {
                saw_network_host = true;
            }
            index = next;
            continue;
        }
        let bytes: &[u8] = word.as_bytes();
        let mut position: usize = 1;
        let mut next: usize = index + 1;
        while position < bytes.len() {
            if !bytes[position].is_ascii() {
                return None;
            }
            let spelling: String = format!("-{}", char::from(bytes[position]));
            let spec: OptionSpec = command_option(family, &spelling)?;
            let (proxy, network, _runtime, help) = note_canonical(spec.canonical);
            saw_http_proxy |= proxy;
            saw_help |= help;
            if spec.arity == OptionArity::None {
                position += 1;
                continue;
            }
            if spec.arity == OptionArity::OptionalValue {
                position = bytes.len();
                continue;
            }
            let rest: &str = &word[position + 1..];
            let value: &str;
            if !rest.is_empty() {
                value = rest;
            } else {
                value = *words.get(next)?;
                next += 1;
            }
            if network && value == "host" {
                saw_network_host = true;
            }
            position = bytes.len();
        }
        index = next;
    }
    return Some(RunLikeScan {
        saw_http_proxy,
        saw_network_host,
        saw_help,
        image_index,
    });
}

/// What:
/// `pub fn scan_build(words: &[&str], start: usize) -> Option<BuildScan>` walks every option of a `build` call
/// before a literal `--`.
/// Why:
/// Build options are read around the context word,
/// and `--network none`,
/// `--network=none`,
/// `--runtime`,
/// `--http-proxy` and help each change what the quirks do.
pub fn scan_build(
    words: &[&str],
    start: usize,
) -> Option<BuildScan> {
    let mut saw_http_proxy: bool = false;
    let mut saw_network_none: bool = false;
    let mut saw_network_host: bool = false;
    let mut saw_runtime: bool = false;
    let mut saw_help: bool = false;
    let mut index: usize = start;
    while index < words.len() {
        let word: &str = words[index];
        if word == "--" {
            break;
        }
        if !word.starts_with('-') || word == "-" {
            index += 1;
            continue;
        }
        if word.starts_with("--") {
            let equals: Option<usize> = word.find('=');
            let name: &str = match equals {
                Some(at) => &word[..at],
                None => word,
            };
            let attached: Option<&str> = match equals {
                Some(at) => Some(&word[at + 1..]),
                None => None,
            };
            let spec: OptionSpec = command_option(CommandFamily::Build, name)?;
            let (proxy, network, runtime, help) = note_canonical(spec.canonical);
            saw_http_proxy |= proxy;
            saw_runtime |= runtime;
            saw_help |= help;
            let mut value: Option<&str> = attached;
            let mut next: usize = index + 1;
            if spec.arity == OptionArity::Value && attached.is_none() {
                value = Some(*words.get(index + 1)?);
                next = index + 2;
            }
            if network && value == Some("none") {
                saw_network_none = true;
            }
            if network && value == Some("host") {
                saw_network_host = true;
            }
            index = next;
            continue;
        }
        let bytes: &[u8] = word.as_bytes();
        let mut position: usize = 1;
        let mut next: usize = index + 1;
        while position < bytes.len() {
            if !bytes[position].is_ascii() {
                return None;
            }
            let spelling: String = format!("-{}", char::from(bytes[position]));
            let spec: OptionSpec = command_option(CommandFamily::Build, &spelling)?;
            let (proxy, network, runtime, help) = note_canonical(spec.canonical);
            saw_http_proxy |= proxy;
            saw_runtime |= runtime;
            saw_help |= help;
            if spec.arity == OptionArity::None {
                position += 1;
                continue;
            }
            if spec.arity == OptionArity::OptionalValue {
                position = bytes.len();
                continue;
            }
            let rest: &str = &word[position + 1..];
            let value: &str;
            if !rest.is_empty() {
                value = rest;
            } else {
                value = *words.get(next)?;
                next += 1;
            }
            if network && value == "none" {
                saw_network_none = true;
            }
            if network && value == "host" {
                saw_network_host = true;
            }
            position = bytes.len();
        }
        index = next;
    }
    return Some(BuildScan {
        saw_http_proxy,
        saw_network_none,
        saw_network_host,
        saw_runtime,
        saw_help,
    });
}
