//! What:
//!  Rust tests for the pure assertions of the current
//!  `native-install.unit.test.ts` cases.
//! Why:
//!  The command corpus covers the command runs,
//!  and these tests hold the pure release,
//!  step and lock assertions those current tests also make.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-install.unit.test.ts';
//! ```

/// Import the machine-global lock path and row reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { globalLockPath, globalLockVersion } from './native-install-global-lock.ts';
/// ```
use git_policy_cli_container_tests::installation_global_lock::{
    MachineGlobalEnvironment,
    global_lock_path,
    global_lock_version,
};
/// Import the journal timestamp formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalSince } from './native-install-steps.ts';
/// ```
use git_policy_cli_container_tests::installation_journal_since::journal_since;
/// Import release metadata,
/// version lines and release ordering under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareReleases, releaseAnswersTheRootModes, rootModesFirstRelease, rootModesReleases, rootModesVersionLine, wrapperVersionLine } from './native-install-steps.ts';
/// ```
use git_policy_cli_container_tests::installation_release_version::{
    ROOT_MODES_FIRST_RELEASE,
    ROOT_MODES_RELEASES,
    compare_releases,
    release_answers_the_root_modes,
    root_modes_version_line,
    wrapper_version_line,
};
/// Import the pure step,
/// timing and summary functions under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installSteps, newestTimingLine, stepNameOf, summaryLinesOf, timingReportLine } from './native-install-steps.ts';
/// ```
use git_policy_cli_container_tests::installation_steps::{
    install_steps,
    newest_timing_line,
    step_name_of,
    summary_lines_of,
    timing_report_line,
};
/// Import the JSON value tree for the existing step fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture values
/// ```
use serde_json::Value;
/// Import `Ordering` for release comparison signs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.sign(compareReleases(...))
/// ```
use std::cmp::Ordering;
/// Import `Path` for the existing step fixture location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `version_lines_and_root_mode_floor_match_current_tests` checks the version
///  lines and the root-mode release floor.
/// Why:
///  The current install test names the release lines and every floor answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wrapperVersionLine({ version: '0.6.1-alpha.10' })).toBe('monochromatic-git-policy-cli 0.6.1-alpha.10,');
/// ```
#[test]
fn version_lines_and_root_mode_floor_match_current_tests() {
    assert_eq!(
        wrapper_version_line("0.6.1-alpha.10"),
        "monochromatic-git-policy-cli 0.6.1-alpha.10,"
    );
    assert_eq!(
        root_modes_version_line("0.6.1-alpha.10"),
        "monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10"
    );
    let answers: [(&str, bool); 7] = [
        ("0.6.1-alpha.9", false),
        ("0.6.1-alpha.10", false),
        ("0.6.1-alpha.45", false),
        ("0.6.1-alpha.46", true),
        ("0.6.1-alpha.47", true),
        ("0.6.1", true),
        ("0.7.0-alpha.1", true),
    ];
    for (version, expected) in answers {
        assert_eq!(
            release_answers_the_root_modes(version).expect("the captured release parses"),
            expected,
            "{version}"
        );
    }
    assert!(
        !ROOT_MODES_RELEASES.is_empty(),
        "the release list is not empty"
    );
    assert_eq!(ROOT_MODES_RELEASES[0], ROOT_MODES_FIRST_RELEASE);
    for release in ROOT_MODES_RELEASES {
        assert!(
            release_answers_the_root_modes(release).expect("the list release parses"),
            "{release}"
        );
        assert_eq!(
            compare_releases(release, "0.6.1-alpha.45").expect("the comparison parses"),
            Ordering::Greater,
            "{release}"
        );
    }
    let above_the_list: &str = "0.6.1-alpha.99";
    assert!(release_answers_the_root_modes(above_the_list).expect("the newer release parses"));
    assert!(!ROOT_MODES_RELEASES.contains(&above_the_list));
}

/// What:
///  `release_order_and_invalid_versions_match_current_tests` checks release
///  ordering and the refusal of malformed versions.
/// Why:
///  A rollback orders prereleases by identifiers and refuses text with no
///  release shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Math.sign(compareReleases({ left: older, right: newer }))).toBe(-1);
/// ```
#[test]
fn release_order_and_invalid_versions_match_current_tests() {
    let ascending: [&str; 8] = [
        "0.6.1-alpha.9",
        "0.6.1-alpha.10",
        "0.6.1-alpha.46",
        "0.6.1-alpha.46.beta",
        "0.6.1-beta.1",
        "0.6.1",
        "0.6.2-alpha.1",
        "0.7.0",
    ];
    for pair in ascending.windows(2) {
        let older: &str = pair[0];
        let newer: &str = pair[1];
        assert_eq!(
            compare_releases(older, newer).expect("the pair parses"),
            Ordering::Less,
            "{older} < {newer}"
        );
        assert_eq!(
            compare_releases(newer, older).expect("the pair parses"),
            Ordering::Greater,
            "{newer} > {older}"
        );
        assert_eq!(
            compare_releases(older, older).expect("the release parses"),
            Ordering::Equal,
            "{older}"
        );
    }
    let invalid: [&str; 5] = ["latest", "0.6", "0.6.1-alpha..2", "0.6.x.1", ""];
    for version in invalid {
        let error = release_answers_the_root_modes(version)
            .expect_err("a version with no release shape is refused");
        let quoted: String = serde_json::to_string(version).expect("the version serializes");
        assert!(
            error.message().contains(quoted.as_str()),
            "{version} names what was typed: {}",
            error.message()
        );
    }
}

/// What:
///  `journal_example_moment` reads the captured example moment from the
///  existing installation step fixture.
/// Why:
///  The current test checks the exact captured journal date without a hand
///  written timestamp constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// journalSince({ moment: new Date('2026-11-11T18:37:02.123Z') });
/// ```
fn journal_example_moment() -> i64 {
    // `path` is the existing installation step fixture.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("installation-steps")
        .join("steps.json");
    // `text` reads the fixture's bytes.
    let text: String =
        std::fs::read_to_string(path.as_path()).expect("the step fixture is readable");
    // `fixture` is the parsed fixture tree.
    let fixture: Value = serde_json::from_str(text.as_str()).expect("the step fixture is JSON");
    // `cases` borrows every captured case.
    let cases = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the step fixture holds cases");
    for item in cases {
        if item.get("operation").and_then(Value::as_str) == Some("journal-since")
            && item.get("name").and_then(Value::as_str)
                == Some("journal-since 2026-11-11T18:37:02.123Z")
        {
            return item
                .get("input")
                .and_then(|input| return input.get("unixMilliseconds"))
                .and_then(Value::as_i64)
                .expect("the captured journal moment is a number");
        }
    }
    panic!("the captured journal moment exists");
}

/// What:
///  `summary_timing_journal_and_lock_helpers_match_current_tests` checks the
///  pure summary,
///  timing,
///  journal,
///  global-lock and step-plan assertions of the current test.
/// Why:
///  These branches run without an installer or checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(summaryLinesOf(...)).toEqual([...]);
/// ```
#[test]
fn summary_timing_journal_and_lock_helpers_match_current_tests() {
    let output: String = [
        "resolving cargo:monochromatic-git-policy-cli",
        "moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> 0.6.1-alpha.10",
        "wrote chromapm.lock.json",
    ]
    .into_iter()
    .chain((0..60).map(|_index| return "fetching layer"))
    .collect::<Vec<&str>>()
    .join("\n");
    let markers: Vec<String> = vec![String::from("moved"), String::from("wrote")];
    let summary: Vec<String> = summary_lines_of(output.as_str(), markers.as_slice());
    assert_eq!(
        summary,
        vec![
            String::from(
                "moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> 0.6.1-alpha.10"
            ),
            String::from("wrote chromapm.lock.json"),
        ]
    );
    let every_line: String = (0..60)
        .map(|index| return format!("moved tool {index}"))
        .collect::<Vec<String>>()
        .join("\n");
    let moved_marker: Vec<String> = vec![String::from("moved")];
    assert_eq!(
        summary_lines_of(every_line.as_str(), moved_marker.as_slice()).len(),
        40
    );
    let empty_timing = newest_timing_line("");
    assert_eq!(empty_timing.line, "");
    assert_eq!(empty_timing.count, 0);
    let two_timing = newest_timing_line("{\"a\":1}\n{\"b\":2}\n");
    assert_eq!(two_timing.line, "{\"b\":2}");
    assert_eq!(two_timing.count, 2);
    assert!(timing_report_line(&empty_timing).contains("holds no line yet"));
    assert!(
        timing_report_line(&two_timing)
            .contains("== newest timing line (2 lines in all)\n{\"b\":2}")
    );
    assert_eq!(
        journal_since(journal_example_moment()).expect("the captured moment formats"),
        "2026-11-11 18:37:02 UTC"
    );
    let explicit_config = MachineGlobalEnvironment {
        xdg_config_home: Some(String::from("/x/config")),
        home: Some(String::from("/x/home")),
    };
    assert_eq!(
        global_lock_path(&explicit_config).expect("the explicit config path resolves"),
        "/x/config/monochromatic-dev/toolchain/chromapm.lock.json"
    );
    let home_only = MachineGlobalEnvironment {
        xdg_config_home: None,
        home: Some(String::from("/x/home")),
    };
    assert_eq!(
        global_lock_path(&home_only).expect("the home path resolves"),
        "/x/home/.config/monochromatic-dev/toolchain/chromapm.lock.json"
    );
    let empty_config = MachineGlobalEnvironment {
        xdg_config_home: Some(String::new()),
        home: Some(String::from("/x/home")),
    };
    assert_eq!(
        global_lock_path(&empty_config).expect("the empty config falls back"),
        "/x/home/.config/monochromatic-dev/toolchain/chromapm.lock.json"
    );
    let no_folder = MachineGlobalEnvironment {
        xdg_config_home: None,
        home: None,
    };
    let folder_error = global_lock_path(&no_folder).expect_err("no folder refuses");
    assert!(
        folder_error
            .message()
            .contains("neither XDG_CONFIG_HOME nor HOME")
    );
    assert_eq!(
        global_lock_version(
            "/global/chromapm.lock.json",
            "",
            "cargo:monochromatic-git-policy-cli"
        )
        .expect("empty lock reads"),
        None
    );
    assert_eq!(
        global_lock_version(
            "/global/chromapm.lock.json",
            "{\"tools\":{\"cargo:monochromatic-git-policy-cli\":{\"version\":\"0.6.1-alpha.9\"}}}\n",
            "cargo:monochromatic-git-policy-cli"
        )
        .expect("the row reads"),
        Some(String::from("0.6.1-alpha.9"))
    );
    assert_eq!(
        global_lock_version(
            "/global/chromapm.lock.json",
            "{\"tools\":{}}\n",
            "cargo:monochromatic-git-policy-cli"
        )
        .expect("a missing row reads"),
        None
    );
    let malformed = global_lock_version(
        "/global/chromapm.lock.json",
        "{",
        "cargo:monochromatic-git-policy-cli",
    )
    .expect_err("malformed lock JSON refuses");
    assert!(
        malformed
            .message()
            .contains("not JSON this install can read")
    );
    let steps = install_steps("/repo", "0.6.1-alpha.46");
    assert_eq!(
        steps.iter().map(step_name_of).collect::<Vec<String>>(),
        vec![
            String::from(
                "pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-git-policy-cli"
            ),
            String::from("pants --no-pantsd run //:chromapm.install"),
            String::from(
                "git commit --message=chore(toolchain): monochromatic-git-policy-cli 0.6.1-alpha.46 -- chromapm.lock.json"
            ),
        ]
    );
    assert!(steps.iter().all(|step| return step.repository == "/repo"));
}
