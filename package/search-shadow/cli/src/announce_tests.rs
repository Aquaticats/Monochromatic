//! What:
//! Unit tests of the version and help announcements in `announce.rs`:
//! which argument lists count as a request,
//! and the exact added text.
//! Why:
//! The flag table is the part most likely to be wrong (`-h` means help for one tool and "human-readable" for another),
//! so each tool's spelling is written out here independently of the table itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // announce.unit.test.ts
//! describe('announcementFor', () => { ... });
//! ```

/// Imports what is under test.
use crate::announce::{
    Announcement,
    announced_flags,
    announcement_for,
    help_section,
    version_line,
};

/// Imports the list of shadowed names,
/// to prove the flag table covers every one.
use crate::constants::{
    CAPPED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
    SHADOWED_NAMES,
};

/// Imports the owned operating-system text type and the trait that builds one from raw bytes.
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

/// Imports the borrowed path type.
use std::path::Path;

/// What:
/// `fn texts(items: &[&str]) -> Vec<OsString>` declares a helper turning borrowed texts into owned
/// operating-system texts.
/// Why:
/// `announcement_for` takes arguments in the shape the process API gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]) => items;
/// ```
fn texts(items: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('every shadowed name has flags', () => { ... });
/// ```
#[test]
fn every_shadowed_name_has_flags_and_an_unshadowed_name_has_none() {
    for name in SHADOWED_NAMES {
        let maybe_flags = announced_flags(name);
        assert!(maybe_flags.is_some(), "{name} has no announced flags");
        let flags = maybe_flags.expect("checked above");
        assert!(
            flags.version.contains(&"--version"),
            "{name} must announce --version"
        );
        assert!(
            flags.help.contains(&"--help"),
            "{name} must announce --help"
        );
    }
    assert!(announced_flags("search-shadow").is_none());
    assert!(announced_flags("cat").is_none());
}

/// The expected spellings,
/// one row per tool,
/// read off each real tool's own CLI:
/// (name,
/// version flags,
/// help flags).
const EXPECTED: &[(&str, &[&str], &[&str])] = &[
    ("rg", &["--version", "-V"], &["--help", "-h"]),
    ("grep", &["--version", "-V"], &["--help"]),
    ("egrep", &["--version", "-V"], &["--help"]),
    ("fgrep", &["--version", "-V"], &["--help"]),
    ("ugrep", &["--version", "-V"], &["--help", "-?"]),
    ("ug", &["--version", "-V"], &["--help", "-?"]),
    ("ag", &["--version", "-V"], &["--help", "-h"]),
    ("ack", &["--version"], &["--help"]),
    ("find", &["--version", "-version"], &["--help", "-help"]),
    ("fd", &["--version", "-V"], &["--help", "-h"]),
    ("fdfind", &["--version", "-V"], &["--help", "-h"]),
    ("bfs", &["--version", "-version"], &["--help", "-help"]),
    ("tree", &["--version"], &["--help"]),
    ("du", &["--version", "-V"], &["--help"]),
    ("ncdu", &["--version", "-V"], &["--help", "-h", "-?"]),
    ("tokei", &["--version", "-V"], &["--help", "-h"]),
    ("cloc", &["--version"], &["--help"]),
];

/// Every tool recognizes exactly its own flags as a lone argument,
/// and the expected table covers every shadowed name.
#[test]
fn each_tool_recognizes_exactly_its_own_lone_version_and_help_flags() {
    for name in SHADOWED_NAMES {
        let mut listed: bool = false;
        for row in EXPECTED {
            if row.0 == *name {
                listed = true;
            }
        }
        assert!(listed, "{name} is missing from the expected table");
    }
    for (name, version_flags, help_flags) in EXPECTED {
        for flag in *version_flags {
            assert_eq!(
                announcement_for(name, &texts(&[flag])),
                Some(Announcement::Version),
                "{name} {flag}"
            );
        }
        for flag in *help_flags {
            assert_eq!(
                announcement_for(name, &texts(&[flag])),
                Some(Announcement::Help),
                "{name} {flag}"
            );
        }
        // Spellings that look like a request but are not one for this tool.
        for flag in [
            "-h",
            "-V",
            "-?",
            "-v",
            "-version",
            "-help",
            "--versions",
            "--HELP",
        ] {
            let expected_version = version_flags.contains(&flag);
            let expected_help = help_flags.contains(&flag);
            if expected_version || expected_help {
                continue;
            }
            assert_eq!(
                announcement_for(name, &texts(&[flag])),
                None,
                "{name} {flag} must pass through untouched"
            );
        }
    }
}

/// The short flags that mean something else must stay untouched:
/// `du -h` and `tree -h` are human-readable sizes,
/// `grep -h` and `ack -h` are no-filename,
/// `find -V` is an error.
/// `du -V` is not in this list:
/// uutils `du`,
/// Ubuntu 26.04's,
/// prints its version for it.
#[test]
fn short_flags_with_another_meaning_are_not_requests() {
    assert_eq!(announcement_for("du", &texts(&["-h"])), None);
    assert_eq!(announcement_for("tree", &texts(&["-h"])), None);
    assert_eq!(announcement_for("grep", &texts(&["-h"])), None);
    assert_eq!(announcement_for("ack", &texts(&["-h"])), None);
    assert_eq!(announcement_for("ugrep", &texts(&["-h"])), None);
    assert_eq!(announcement_for("cloc", &texts(&["-h"])), None);
    assert_eq!(announcement_for("find", &texts(&["-V"])), None);
}

/// Only a lone flag counts:
/// extra arguments,
/// no arguments and a non-UTF-8 argument all pass through.
#[test]
fn only_a_lone_flag_is_a_top_level_request() {
    assert_eq!(announcement_for("rg", &texts(&["--version", "foo"])), None);
    assert_eq!(announcement_for("rg", &texts(&["foo", "--version"])), None);
    assert_eq!(
        announcement_for("rg", &texts(&["--no-config", "--help"])),
        None
    );
    assert_eq!(announcement_for("rg", &texts(&["--"])), None);
    assert_eq!(announcement_for("rg", &[]), None);
    assert_eq!(
        announcement_for("rg", &[OsString::from_vec(vec![0xff, 0x2d])]),
        None
    );
    assert_eq!(
        announcement_for("search-shadow", &texts(&["--version"])),
        None
    );
}

/// The version line has the exact documented shape.
#[test]
fn the_version_line_names_the_shadow_its_version_the_tool_and_the_real_path() {
    let line = version_line("rg", Path::new("/usr/bin/rg"));
    assert_eq!(
        line,
        format!(
            "search-shadow {}, shadowing rg at /usr/bin/rg\n",
            env!("CARGO_PKG_VERSION")
        )
    );
}

/// A relative real path is made absolute,
/// so the line means the same from any directory.
#[test]
fn a_relative_real_path_is_printed_absolute() {
    let line = version_line("fd", Path::new("bin/fd"));
    assert!(line.contains(" at /"), "{line}");
    assert!(line.ends_with("/bin/fd\n"), "{line}");
}

/// The help section begins with a blank line and the version line,
/// and names what is added per tool group.
#[test]
fn the_help_section_starts_with_the_version_line_and_describes_the_tools_policy() {
    let rg = help_section("rg", Path::new("/usr/bin/rg"));
    assert!(
        rg.starts_with(&format!(
            "\n{}",
            version_line("rg", Path::new("/usr/bin/rg"))
        )),
        "{rg}"
    );
    assert!(rg.ends_with('\n'));
    assert!(
        rg.contains("-r") && rg.contains("--replace") && rg.contains("SEARCH_SHADOW_ALLOW_WIDE=1"),
        "{rg}"
    );

    let grep = help_section("egrep", Path::new("/usr/bin/egrep"));
    assert!(
        grep.contains("recursive search") && grep.contains("SEARCH_SHADOW_ALLOW_WIDE=1"),
        "{grep}"
    );
    assert!(
        grep.contains("exec grep") && grep.contains("runs through this shadow's `grep`"),
        "the egrep family's own script is named: {grep}"
    );
    let plain_grep = help_section("grep", Path::new("/usr/bin/grep"));
    assert!(!plain_grep.contains("exec grep"), "{plain_grep}");

    let find = help_section("bfs", Path::new("/usr/bin/bfs"));
    assert!(find.contains("-maxdepth 3"), "{find}");

    let tree = help_section("tree", Path::new("/usr/bin/tree"));
    assert!(tree.contains("never refuses"), "{tree}");
    assert!(
        !tree.contains("--replace") && !tree.contains("-maxdepth"),
        "{tree}"
    );

    // The cap is the shadow's own and applies to every tool, so every section states it in the same words and figures.
    let cap_line: String = format!(
        "- caps its standard output and its standard error at {} bytes each when that stream is not a terminal: past the cap the real tool is stopped, one line says which stream passed, and the run ends with status {}",
        MAX_OUTPUT_BYTES, CAPPED_EXIT_CODE
    );
    for section in [&rg, &grep, &plain_grep, &find, &tree] {
        assert!(section.contains(&cap_line), "{section}");
    }
}

/// The section a `ncdu` reader gets says the cap never stops that tool,
/// names what bounds an export instead,
/// and does not tell them their output is capped,
/// because it is not.
#[test]
fn the_ncdu_section_says_the_cap_never_stops_it_and_what_bounds_an_export() {
    // What:     `help_section("ncdu", ...)` is the text `ncdu --help` ends with, and the four assertions are the four
    // facts a reader needs: that the run is never capped, that a cut export is not valid, that the number of entries
    // bounds an export, and that the cap's own line is not there.
    // Why:      The owner decided on 2026-12-01 that a run of this name is left uncapped
    // (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    // "Three answers of 2026-12-01T08:32:17-05:00"), so a section that promised a cap would describe a run nobody gets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const section = helpSection('ncdu', Path('/usr/bin/ncdu'));
    // expect(section).toContain('never capped'); expect(section).not.toContain('caps its standard output');
    // ```
    let section: String = help_section("ncdu", Path::new("/usr/bin/ncdu"));
    assert!(section.contains("never capped"), "{section}");
    assert!(
        section.contains("an export cut at a byte count is not a valid one"),
        "the section must say why an export is left whole: {section}"
    );
    assert!(
        section.contains("number of entries it scans bounds an export"),
        "the section must say what bounds an export instead: {section}"
    );
    // What:     `MAX_OUTPUT_BYTES.to_string()` is the figure the section names as what other tools are given, so the
    // shipped constant is what the reader compares an export's size with.
    // Why:      A number written into the text by hand would drift from the shipped cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(section).toContain(String(MAX_OUTPUT_BYTES));
    // ```
    assert!(
        section.contains(&MAX_OUTPUT_BYTES.to_string()),
        "the section must name the figure an export is not held to: {section}"
    );
    assert!(
        !section.contains("caps its standard output"),
        "the ncdu section must not promise a cap: {section}"
    );
}
