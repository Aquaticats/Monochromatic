//! What:
//!  The control that refuses a test-only source of this crate that hands a child the streams of the process running the
//!  tests,
//!  with the sites that stay and why each does.
//! Why:
//!   On 2026-11-14 this machine's user journal held twelve lines of services saying their release at start,
//!  written by debug builds in two agents' worktrees,
//!  in units that were those agents' transient scopes.
//!  A service decides where its lines go from its own standard error
//!  (`journald_native_the_sink.rs`):
//!  a stream whose device and inode `$JOURNAL_STREAM` names is the journal,
//!  and every line of it leaves as a datagram for `/run/systemd/journal/socket`,
//!  so a run of the suite under a unit put a throwaway fixture's words into a record every session of this machine
//!  shares.
//!  A disposable `HOME` and `XDG_RUNTIME_DIR` move neither the socket nor the stream,
//!  and `std::process::Command` inherits all three streams where a start sets none,
//!  so the rule is written as the token every such start spells.
//!
//! Scope:
//!  every file the module tree classifies as compiled for tests only
//!  (`classified_sources`),
//!  which is the classification `test_children_owned_tests.rs` reads.
//!  A file would be missed by moving out of that classification,
//!  and a release file is outside this scan:
//!  a stream a release start gives its child is the command's own business and not a fixture's.
//!  The anchor below keeps the scope over the two files a fixture's service is started from.
//!
//! Excuses:
//!  a site that stays is one entry of `STAYS` with its file,
//!  the code line it is written on,
//!  and the reason.
//!  An entry no line of its file holds is a finding,
//!  so the list can only shrink,
//!  and a second line written exactly like an excused one needs an entry of its own.
//!
//! What it does not cover:
//!  a start that sets no stream at all,
//!  which inherits by `std::process::Command`'s default.
//!  The one support every fixture service is started through is held by the third control below,
//!  which reads its own file for the stream it gives,
//!  and a start written anywhere else that sets no stream is what a reader has to check.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of testOnlySources()) expect(linesHoldingCode(file, 'Stdio::inherit')).toEqual(stays(file));
//! ```

use super::blocking_code_off_the_runtime_tests::read_the_code_of;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::classified_sources;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};

/// The text that hands a child one of the streams the process running the tests was given.
const THE_RUNS_STREAMS: &str = "Stdio::inherit";

/// One site that stays,
/// with the reason it may hand its child the run's streams.
struct MayHold {
    /// The file that holds it,
    /// `/`-separated and relative to `src`.
    file: &'static str,
    /// The code line that holds it,
    /// as the file writes it,
    /// without the indentation around it.
    text: &'static str,
    /// Why this child may have the run's streams.
    why: &'static str,
}

/// The sites the tree still holds.
/// Why each is not moved:
///  none of them is a service and none can become one.
///  A service's words are what the incident held,
///  and a child that runs one named test of this binary or one launcher of a guest arm writes none.
const STAYS: &[MayHold] = &[
    MayHold {
        file: "starting_our_own_push_and_clearing_the_locks_before_it/push_patience_tests.rs",
        text: "standard_output: Stdio::inherit(),",
        why: "the disk-wait probe is this test binary running one named test, and a measurement reads its output on the \
              terminal rather than in a fixture",
    },
    MayHold {
        file: "starting_our_own_push_and_clearing_the_locks_before_it/push_patience_tests.rs",
        text: "standard_error: Stdio::inherit(),",
        why: "the same probe: a panic of the named test reaches the run's own output, which is where a person reads it, \
              and no service is started by it",
    },
    MayHold {
        file: "the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls_tests.rs",
        text: "standard_error: std::process::Stdio::inherit(),",
        why: "the middle of the parent-death arm is this test binary running one named test, and its report of what it \
              could not do is read on the run's own output",
    },
    MayHold {
        file: "the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_holder_scan_guest_tests.rs",
        text: ".stderr(Stdio::inherit())",
        why: "the guest arm's `unshare` launcher reports a namespace it could not make, which a guest run's log is the \
              only place to read, and the script it runs holds a task and starts no service",
    },
];

/// The files a fixture's service is started from,
/// which the scope must keep reaching.
/// Why:
///  This happens to be the place the token is absent from now,
/// and the absence is the whole rule:
///  a guard whose scope no longer held these files would pass a tree that started a service on the run's stream.
const ANCHORS: &[&str] = &[
    "the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_start.rs",
    "the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_services_of_the_worktrees.rs",
];

/// The one support that hands a fixture's service its streams.
const THE_SERVICE_SUPPORT: &str = "the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_start.rs";

/// What:
///  The code lines of `text` that hold the token,
///  with the number of the line each is on.
/// Why:
///  A comment or a string that names the token is no start,
///  and this crate writes both in the prose that explains the rule.
///  Masking keeps every character's place,
/// so a finding names the line a person reads.
fn lines_holding_the_token(text: &str) -> Vec<(usize, String)> {
    let Ok(read) = read_the_code_of(text) else {
        return Vec::new();
    };
    let mut found: Vec<(usize, String)> = Vec::new();
    for (index, line) in read.masked.iter().enumerate() {
        if line.contains(THE_RUNS_STREAMS) {
            found.push((index + 1, line.trim().to_owned()));
        }
    }
    return found;
}

/// What:
///  Every test-only source of this crate,
///  by its path relative to `src`;
/// its text.
fn test_only_sources() -> Vec<(String, String)> {
    let classified = classified_sources(source_root().as_path(), real_roots().as_slice())
        .expect("the module tree of this crate");
    return classified
        .into_iter()
        .filter(|file| {
            return file.test_only;
        })
        .filter_map(|file| {
            let text: String =
                std::fs::read_to_string(source_root().join(file.path.as_str())).ok()?;
            return Some((file.path, text));
        })
        .collect();
}

/// What:
///  The findings of the token over one listing of sources,
///  as `<path>:<line>: <the code line>`,
///  and the entries that took none of them.
fn findings(
    sources: &[(String, String)],
    stays: &[MayHold],
) -> (Vec<String>, Vec<String>) {
    let mut found: Vec<String> = Vec::new();
    let mut used: Vec<bool> = vec![false; stays.len()];
    for (path, text) in sources {
        if path
            == "checking_the_source_tree_against_the_rules/no_test_service_is_handed_the_runs_streams_tests.rs"
        {
            continue;
        }
        for (number, line) in lines_holding_the_token(text.as_str()) {
            let excuse = stays.iter().position(|entry| {
                return entry.file == path.as_str() && entry.text == line.as_str();
            });
            match excuse {
                Some(index) => used[index] = true,
                None => found.push(format!("{path}:{number}: {line}")),
            }
        }
    }
    let unused: Vec<String> = stays
        .iter()
        .zip(used)
        .filter(|(_entry, taken)| {
            return !taken;
        })
        .map(|(entry, _taken)| {
            return format!(
                "{}: `{}` was excused because {}, and no line of that file holds it now",
                entry.file, entry.text, entry.why
            );
        })
        .collect();
    return (found, unused);
}

/// What:
///  No test-only source hands a child the streams the run was given,
///  but the sites listed with their reasons.
/// Why:
///  A service started with the run's standard error writes into the journal wherever that stream is the journal,
///  which is how a throwaway fixture's service said its release into this machine's journal on 2026-11-14.
/// The fix sends the reader to the two facts that close it,
///  in that order.
#[test]
fn no_test_source_hands_a_child_the_streams_of_the_run() {
    let sources: Vec<(String, String)> = test_only_sources();
    assert!(
        sources.len() > 500,
        "the module tree listed {} test-only sources, which is too few to be this crate",
        sources.len()
    );
    let (found, unused) = findings(sources.as_slice(), STAYS);
    assert_eq!(
        found,
        Vec::<String>::new(),
        "a control's child would write wherever the run's standard error points, the journal included: give it a stream \
         of its own (`Stdio::null()` for a child whose streams nothing reads, or `kept_stderr_pipe` for a service whose \
         words a control reads), or state here why this child may have the run's"
    );
    assert_eq!(
        unused,
        Vec::<String>::new(),
        "an entry of `STAYS` takes no line of its file, so the site it excused moved or went: remove the entry"
    );
}

/// What:
///  The scan reports a line that hands a child the run's streams and takes no comment or string for one.
/// Why:
///  A guard that reports nothing has to be shown able to report something (`AGENTS.md`,
///  rule `GFP`),
/// and a guard that read prose would report the paragraph explaining the rule.
#[test]
fn the_scan_reports_a_start_and_reads_no_prose() {
    let planted: Vec<(String, String)> = vec![
        (
            String::from("a/planted.rs"),
            String::from(
                "// Stdio::inherit() here is prose\nlet mut c = Command::new(\"x\");\nc.stderr(Stdio::inherit());\n",
            ),
        ),
        (
            String::from("a/quiet.rs"),
            String::from("// a comment naming Stdio::inherit\nlet quiet = Stdio::null();\n"),
        ),
    ];
    let (found, unused) = findings(planted.as_slice(), STAYS);
    assert_eq!(
        found,
        vec![String::from("a/planted.rs:3: c.stderr(Stdio::inherit());")],
        "the scan reads the code line and no prose"
    );
    assert_eq!(
        unused.len(),
        STAYS.len(),
        "a planted listing takes no entry"
    );
}

/// What:
///  The scope reaches the files a fixture's service is started from,
///  and the one support every such start goes through gives its child a stream of its own.
/// Why:
///  The token is absent from those files today,
///  and its absence with a support that set no stream would be the same
///  leak:
///  `std::process::Command` inherits what a start does not set.
///  So the support's own file is read for the two facts that close both roads,
///  and this control fails rather than leaving the absence to mean nothing.
#[test]
fn the_support_every_fixture_service_is_started_through_gives_it_a_stream_of_its_own() {
    let sources: Vec<(String, String)> = test_only_sources();
    for anchor in ANCHORS.iter().copied() {
        assert!(
            sources.iter().any(|(path, _text)| {
                return path.as_str() == anchor;
            }),
            "the scope no longer reaches {anchor}, so this guard would pass a tree that started a service on the run's \
             stream"
        );
    }
    let (_path, support) = sources
        .iter()
        .find(|(path, _text)| {
            return path.as_str() == THE_SERVICE_SUPPORT;
        })
        .expect("the support that starts every fixture's service");
    assert!(
        support.contains("the_stream_a_fixture_service_writes_to()"),
        "the support that starts every fixture's service no longer hands it a stream of its own, and a start that sets \
         none inherits the run's"
    );
    assert!(
        support.contains("TEST_SOCKET_VARIABLE"),
        "the support no longer points a fixture service's own entries away from this machine's journal socket"
    );
}
