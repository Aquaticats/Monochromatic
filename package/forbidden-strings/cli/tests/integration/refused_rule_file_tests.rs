//! What:
//!  The rule files the built scanner refuses to load,
//!  and the neighbouring forms it goes on loading.
//! Why:
//!  Each refused form holds a rule that can match nothing its author meant,
//!  and a scan that runs with it passes every file for that rule without saying so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refused-rule-file.test.ts: exit 2 with a line number and no rule text, or findings by rule name
//! ```

/// What:
///     `std::fs` is the standard library's file system module.
/// Why:
///     Each test writes its rules and target files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///     The harness of this suite:
///     the path of the built scanner,
///     a process factory with its own cache root,
///     and a fresh directory per label.
/// Why:
///     A test runs the real binary and never the developer's cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BIN, Command, uniqueTmp } from '../integration.ts';
/// ```
use crate::{
    BIN,
    Command,
    unique_tmp,
};

// Rule files the scanner refuses, each with the line it must name. The word QQQHIDDEN stands for the
// sensitive content a private rule file may hold.
#[test]
fn a_refused_rule_file_exits_2_naming_the_line_and_never_the_rule() {
    // What:     An array of tuples: (label, rules text, words the error must carry).
    // Why:      Both refusals go through the same checks below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: Array<[string, string, string]> = [...];
    // ```
    let cases = [
        (
            "shared-section",
            "==> qqq-first <==\n/QQQHIDDEN[0-9]/\nQQQHIDDEN_APPENDED\n",
            "line 2: a '/PATTERN/FLAGS' line is not alone",
        ),
        (
            "plain-space",
            "==> qqq-first <==\n/QQQHIDDEN spaced/\n",
            "line 2: a plain space",
        ),
        (
            "plain-text-lines",
            "==> qqq-first <==\nQQQHIDDEN_FIRST\nQQQHIDDEN_APPENDED\n",
            "line 3: the section opened at line 1 holds several lines of plain text",
        ),
        (
            "raw-tab",
            "==> qqq-first <==\n/QQQHIDDEN\ttabbed/\n",
            "line 2: a raw tab",
        ),
        (
            "comment-after-pattern",
            "==> qqq-first <==\n/QQQHIDDEN/ # QQQHIDDEN note\n",
            "line 2: a comment after the closing '/'",
        ),
    ];
    for (label, text, reason) in cases {
        let dir = unique_tmp(label);
        let rules = dir.join("rules.txt");
        fs::write(&rules, text).expect("write rules");
        let target = dir.join("target.txt");
        fs::write(&target, "QQQHIDDEN_APPENDED\n").expect("write target");

        // The scan and the eager compile both load the file.
        let scan = Command::configured(BIN)
            .args(["--rules"])
            .arg(&rules)
            .arg(&target)
            .output()
            .expect("spawn scan");
        let compile = Command::configured(BIN)
            .args(["compile-rules", "--rules"])
            .arg(&rules)
            .output()
            .expect("spawn compile-rules");

        for output in [scan, compile] {
            // What:     `from_utf8_lossy` reads bytes as text, replacing what is not UTF-8.
            // Why:      The assertions search the two output streams as strings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stderr: string = new TextDecoder().decode(output.stderr);
            // ```
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(2), "{label}: {stderr}");
            assert!(stderr.contains(reason), "{label}: {stderr}");
            assert!(!stderr.contains("QQQHIDDEN"), "{label}: {stderr}");
            assert!(!stdout.contains("QQQHIDDEN"), "{label}: {stdout}");
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

// The ways to write a space to match, and a verbatim pattern of several lines, load and find their lines.
#[test]
fn written_spaces_and_a_verbatim_pattern_of_several_lines_load_and_match() {
    let dir = unique_tmp("allowed-forms");
    let rules = dir.join("rules.txt");
    fs::write(
        &rules,
        concat!(
            "==> qqq-class-space <==\n",
            "/alpha[ ]one/\n",
            "==> qqq-escaped-space <==\n",
            "/beta\\ two/\n",
            "==> qqq-verbatim <==\n",
            "# laid out for reading\n",
            "gam ma\n",
            "[0-9]\n",
            "==> qqq-long-literal <==\n",
            "(?:delta-first-half)\n",
            "delta-second-half\n",
        ),
    )
    .expect("write rules");
    let target = dir.join("target.txt");
    fs::write(
        &target,
        "alpha one\nbeta two\ngamma3\ndelta-first-halfdelta-second-half\n",
    )
    .expect("write target");

    let output = Command::configured(BIN)
        .args(["--rules"])
        .arg(&rules)
        .arg(&target)
        .output()
        .expect("spawn scan");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    for finding in [
        "target.txt:1 rule=qqq-class-space",
        "target.txt:2 rule=qqq-escaped-space",
        "target.txt:3 rule=qqq-verbatim",
        "target.txt:4 rule=qqq-long-literal",
    ] {
        assert!(stderr.contains(finding), "{finding}: {stderr}");
    }
    let _ = fs::remove_dir_all(&dir);
}
