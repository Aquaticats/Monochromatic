//! What:
//!     Controls for the output lines and the declared command line.
//! Why:
//!     Both identities,
//!     each failure line and each option are checked without starting the program.

/// Everything in the file under test.
use super::*;
/// What:
///     `Cli` is the option struct of `cli.rs`.
///     Its sibling is the raw argument list clap receives.
/// Why:
///     The parser is exercised through the same struct `main` parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
use crate::cli::Cli;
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
///     `PathBuf` is an owned path.
///     Its sibling `&Path` only borrows one.
/// Why:
///     The parsed paths are owned values the assert compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     Checks that a stable answer prints `stable` and an empty reason after the last tab.
/// Why:
///     The removed example printed this line,
///     and its readers parse the tabs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineFor(stable)).toBe('fs-uuid_abcd-1234\tstable\t');
/// ```
#[test]
fn a_stable_identity_prints_stable_with_an_empty_reason() {
    // `.parse()` reads stored identity text; `.expect()` names the check when the fixture text is refused.
    let value: monochromatic_fs_id::FsId = "fs-uuid_abcd-1234"
        .parse()
        .expect("the listed identity text is valid");
    // `FsIdResolution` is a struct literal; `None` says there is no reason.
    let resolution: FsIdResolution = FsIdResolution {
        value,
        source: monochromatic_fs_id::FsIdSource::FsUuid,
        reason: None,
    };
    assert_eq!(line_for(resolution), "fs-uuid_abcd-1234\tstable\t");
}

/// What:
///     Checks that a runtime answer prints `runtime` and its reason after the last tab.
/// Why:
///     A caller reads why the identity may change at the next reboot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineFor(runtime)).toBe('f-fsid_a281dfd5d0534daf\truntime\tno fs-uuid: none');
/// ```
#[test]
fn a_runtime_identity_prints_runtime_with_its_reason() {
    let value: monochromatic_fs_id::FsId = "f-fsid_a281dfd5d0534daf"
        .parse()
        .expect("the listed identity text is valid");
    // `Some(...)` wraps the reason text; `String::from` makes an owned copy of the borrowed fixture.
    let resolution: FsIdResolution = FsIdResolution {
        value,
        source: monochromatic_fs_id::FsIdSource::FFsid,
        reason: Some(String::from("no fs-uuid: none")),
    };
    assert_eq!(
        line_for(resolution),
        "f-fsid_a281dfd5d0534daf\truntime\tno fs-uuid: none"
    );
}

/// What:
///     Checks that a failure line names the path and the library's error.
/// Why:
///     A script can tell which of several paths failed,
///     even when the error itself names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(errorLineFor('/repo', error)).toBe('fs-id: /repo: filesystems cannot be told apart on freebsd: ...');
/// ```
#[test]
fn a_failure_line_names_the_path_and_the_error() {
    let error: FsIdError = FsIdError::UnsupportedOperatingSystem("freebsd");
    assert_eq!(
        error_line_for(Path::new("/repo"), &error),
        "fs-id: /repo: filesystems cannot be told apart on freebsd: only linux, macos and windows are supported"
    );
}

/// What:
///     Checks that the flag and the positional paths become the fields of `Cli`.
/// Why:
///     `run` reads its choices only from that struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['fs-id', '--no-follow', '/a', '/b'])).toEqual({ noFollow: true, paths: ['/a', '/b'] });
/// ```
#[test]
fn the_no_follow_flag_and_paths_are_read() {
    let cli: Cli = Cli::try_parse_from(["fs-id", "--no-follow", "/a", "/b"])
        .expect("the listed options are valid");
    assert!(cli.no_follow);
    // `vec![...]` builds the growable list the assert compares against.
    assert_eq!(cli.paths, vec![PathBuf::from("/a"), PathBuf::from("/b")]);
}

/// What:
///     Checks that a call without a flag and without a path parses when it has a path,
///     and fails when it has none.
/// Why:
///     `--no-follow` must default to false and a missing path must be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['fs-id', '/a']).noFollow).toBe(false);
/// expect(Cli.tryParseFrom(['fs-id'])).toThrow();
/// ```
#[test]
fn a_path_is_required_and_no_follow_defaults_to_false() {
    let cli: Cli = Cli::try_parse_from(["fs-id", "/a"]).expect("one path is enough");
    assert!(!cli.no_follow);
    assert_eq!(cli.paths, vec![PathBuf::from("/a")]);
    assert!(Cli::try_parse_from(["fs-id"]).is_err());
}
