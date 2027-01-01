//! What:
//!     Controls for escaping,
//!     the output lines and the declared command line.
//! Why:
//!     Both identities,
//!     every failure line and each option are checked without starting the program.

/// What:
///     Every item in `main.rs`,
///     including its imports of the library types and `Cli`.
/// Why:
///     These controls test the parent file's functions and types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as main from './main.ts';
/// ```
use super::*;
/// What:
///     The line formatters beside `main.rs`.
/// Why:
///     Their output is compared with exact expected strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { errorLineFor, lineFor, writeErrorLineFor } from './output_lines.ts';
/// ```
use crate::output_lines::{
    error_line_for,
    line_for,
    write_error_line_for,
};
/// What:
///     The escaping helpers beside `main.rs`.
/// Why:
///     Paths with controls and non-UTF-8 bytes are checked through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapedPath, escapedText } from './text_escaping.ts';
/// ```
use crate::text_escaping::{
    escaped_path,
    escaped_text,
};
/// What:
///     `Parser` gives `Cli::try_parse_from`,
///     which parses a listed argument list.
/// Why:
///     Tests read options without touching the process's own arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs({ args, allowPositionals: true });
/// ```
use clap::Parser;
/// What:
///     The library's answer and error types.
/// Why:
///     The line tests build both of them for exact output checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    FsIdResolution,
};
/// What:
///     `OsStr` is borrowed text in the operating system's own form,
///     where its sibling `OsString` owns it.
/// Why:
///     A Unix test builds a path whose bytes are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
#[cfg(unix)]
use std::ffi::OsStr;
/// What:
///     `OsStrExt` adds `OsStr::from_bytes` on Unix.
/// Why:
///     The non-UTF-8 path fixture cannot be written as a Rust string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Uint8Array.
/// ```
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt as _;
/// What:
///     Borrowed paths and `PathBuf`,
///     an owned path.
/// Why:
///     The line functions borrow a path and the fixture errors own one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     One stable resolution with a fixture identity.
/// Why:
///     It exercises the stable arm of `line_for`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stableResolution(): FsIdResolution { return { value: 'fs-uuid_fixture', source: 'fs-uuid', reason: undefined }; }
/// ```
fn stable_resolution() -> FsIdResolution {
    // `.parse()` reads stored identity text; `.expect()` names the check when the fixture text is refused.
    let value: monochromatic_fs_id::FsId = "fs-uuid_fixture"
        .parse()
        .expect("the listed identity text is valid");
    // `FsIdResolution` is a struct literal; `None` says there is no reason.
    return FsIdResolution {
        value,
        source: monochromatic_fs_id::FsIdSource::FsUuid,
        reason: None,
    };
}

/// What:
///     One runtime resolution with a fixture identity and reason.
/// Why:
///     It exercises the runtime arm of `line_for`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeResolution(reason: string): FsIdResolution { return { value: 'f-fsid_fixture', source: 'f-fsid', reason }; }
/// ```
fn runtime_resolution(reason: &str) -> FsIdResolution {
    let value: monochromatic_fs_id::FsId = "f-fsid_fixture"
        .parse()
        .expect("the listed identity text is valid");
    // `Some(...)` wraps the owned reason text.
    return FsIdResolution {
        value,
        source: monochromatic_fs_id::FsIdSource::FFsid,
        reason: Some(String::from(reason)),
    };
}

/// What:
///     Checks that `escaped_text` escapes each control form and leaves ordinary text alone.
/// Why:
///     One record must stay one line and two different texts must not print the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(escapedText('a\\b\tc\nd\re\u0001f\u007fg\u0085h\u2028')).toBe('a\\\\b\\tc\\nd\\re\\x01f\\x7fg\\u{85}h\\u{2028}');
/// ```
#[test]
fn escaped_text_escapes_backslash_controls_and_line_separators() {
    assert_eq!(
        escaped_text("a\\b\tc\nd\re\u{1}f\u{7f}g\u{85}h\u{2028}"),
        "a\\\\b\\tc\\nd\\re\\x01f\\x7fg\\u{85}h\\u{2028}"
    );
}

/// What:
///     Checks that a path whose bytes are not UTF-8 prints each invalid byte as `\xNN`.
/// Why:
///     Two different Unix paths must never print the same path field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(escapedPath(new Uint8Array([98, 97, 100, 45, 255, 45, 110, 97, 109, 101]))).toBe('bad-\\xff-name');
/// ```
#[cfg(unix)]
#[test]
fn a_non_utf8_path_prints_each_invalid_byte_as_hex() {
    let raw: &OsStr = OsStr::from_bytes(b"bad-\xff-name");
    assert_eq!(escaped_path(Path::new(raw)), "bad-\\xff-name");
}

/// What:
///     Checks that a stable answer prints its path and ends with a tab for the empty reason.
/// Why:
///     A script reads four tab-separated fields,
///     and the last is empty for a stable identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineFor('/repo', stable)).toBe('/repo\tfs-uuid_fixture\tstable\t');
/// ```
#[test]
fn a_stable_identity_prints_its_path_and_an_empty_reason() {
    assert_eq!(
        line_for(Path::new("/repo"), stable_resolution()),
        "/repo\tfs-uuid_fixture\tstable\t"
    );
}

/// What:
///     Checks that a runtime answer escapes its path and reason and keeps four fields.
/// Why:
///     A reason from a failed program may hold line breaks and tabs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineFor('/repo\tx', runtime)).toBe('/repo\\tx\tf-fsid_fixture\truntime\tfirst\\nline\\ttab');
/// ```
#[test]
fn a_runtime_identity_escapes_its_path_and_reason() {
    assert_eq!(
        line_for(
            Path::new("/repo\tx"),
            runtime_resolution("first\nline\ttab")
        ),
        "/repo\\tx\tf-fsid_fixture\truntime\tfirst\\nline\\ttab"
    );
}

/// What:
///     Checks that an `Unresolved` failure prints one line,
///     names the path once and escapes both failure messages.
/// Why:
///     The library error can carry program output with line breaks,
///     and the path must not appear twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(errorLineFor('/repo\tx', unresolved)).toBe('fs-id: cannot tell which filesystem holds /repo\\tx: first line\\nsecond\\tline; no runtime\\r');
/// ```
#[test]
fn an_unresolved_failure_prints_one_line_with_the_path_once() {
    let error: FsIdError = FsIdError::Unresolved {
        path: PathBuf::from("/repo\tx"),
        stable_failure: String::from("first line\nsecond\tline"),
        runtime_failure: String::from("no runtime\r"),
    };
    let line: String = error_line_for(Path::new("/repo\tx"), &error);
    assert_eq!(
        line,
        "fs-id: cannot tell which filesystem holds /repo\\tx: first line\\nsecond\\tline; no runtime\\r"
    );
    assert_eq!(line.matches("/repo").count(), 1);
}

/// What:
///     Checks that a `Path` failure names the path once and escapes the system message.
/// Why:
///     The library message names the path already,
///     so the command must not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(errorLineFor('/repo\tx', pathError)).toBe('fs-id: cannot read the path /repo\\tx: disk\\tfull');
/// ```
#[test]
fn a_path_failure_names_the_path_once_and_escapes_the_system_error() {
    let error: FsIdError = FsIdError::Path {
        path: PathBuf::from("/repo\tx"),
        source: std::io::Error::other("disk\tfull"),
    };
    let line: String = error_line_for(Path::new("/repo\tx"), &error);
    assert_eq!(line, "fs-id: cannot read the path /repo\\tx: disk\\tfull");
    assert_eq!(line.matches("/repo").count(), 1);
}

/// What:
///     Checks that an unsupported system names the path and escapes the error text.
/// Why:
///     This error does not name a path itself,
///     so the command supplies the input path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(errorLineFor('/repo', error)).toBe('fs-id: /repo: filesystems cannot be told apart on freebsd: ...');
/// ```
#[test]
fn an_unsupported_system_failure_names_the_path_and_error() {
    let error: FsIdError = FsIdError::UnsupportedOperatingSystem("freebsd");
    assert_eq!(
        error_line_for(Path::new("/repo"), &error),
        "fs-id: /repo: filesystems cannot be told apart on freebsd: only linux, macos and windows are supported"
    );
}

/// What:
///     Checks that a stdout write failure prints one escaped line naming the stream.
/// Why:
///     A full disk is reported on stderr rather than panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(writeErrorLineFor('standard output', error)).toBe('fs-id: cannot write standard output: disk full\\nnow');
/// ```
#[test]
fn a_write_failure_line_escapes_the_system_error() {
    let error: std::io::Error = std::io::Error::other("disk full\nnow");
    assert_eq!(
        write_error_line_for("standard output", &error),
        "fs-id: cannot write standard output: disk full\\nnow"
    );
}

/// What:
///     Checks that the renamed flag and the positional paths become the fields of `Cli`.
/// Why:
///     `run` reads its choices only from that struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['fs-id', '--no-canonicalize', '/a', '/b'])).toEqual({ noCanonicalize: true, paths: ['/a', '/b'] });
/// ```
#[test]
fn the_no_canonicalize_flag_and_paths_are_read() {
    let cli: Cli = Cli::try_parse_from(["fs-id", "--no-canonicalize", "/a", "/b"])
        .expect("the listed options are valid");
    assert!(cli.no_canonicalize);
    // `vec![...]` builds the growable list the assert compares against.
    assert_eq!(cli.paths, vec![PathBuf::from("/a"), PathBuf::from("/b")]);
}

/// What:
///     Checks that a missing flag defaults to false,
///     one path is enough,
///     and no path or the retired flag is refused.
/// Why:
///     The old name must not stay as an alias for the new behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['fs-id', '/a']).noCanonicalize).toBe(false);
/// expect(Cli.tryParseFrom(['fs-id'])).toThrow();
/// expect(Cli.tryParseFrom(['fs-id', '--no-follow', '/a'])).toThrow();
/// ```
#[test]
fn a_path_is_required_no_follow_is_gone_and_no_canonicalize_defaults_to_false() {
    let cli: Cli = Cli::try_parse_from(["fs-id", "/a"]).expect("one path is enough");
    assert!(!cli.no_canonicalize);
    assert_eq!(cli.paths, vec![PathBuf::from("/a")]);
    assert!(Cli::try_parse_from(["fs-id"]).is_err());
    assert!(Cli::try_parse_from(["fs-id", "--no-follow", "/a"]).is_err());
}
