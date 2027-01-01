//! What:
//!  Controls on the `/proc/<pid>/fd` scan:
//!  the name a holder is reported under,
//!  which is that process's own `comm` file with the whitespace at its ends removed,
//!  and the absence from the scan's own source of a text helper the plan folds into the program.
//! Why:
//!  The scan reports a holder the way the kernel names it,
//!  and the trimming it does decided which crate this file may be lifted into:
//!  the JavaScript-shaped trim it used kept this library naming a file of the program,
//!  and the owner answered that text identical to JavaScript output is not needed.
//!  The answer is recorded in `doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The owner's words and the rules that bind this".
//!  A process's name is not JavaScript's text:
//!  the kernel keeps fifteen bytes of whatever name the process set,
//!  and writes one line feed after them,
//!  so what a name can hold decides which whitespace the scan may remove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(names_the_scan_reports({ 'git\n': 'git' })).toEqual({ git: 'git' });
//! ```

use super::*;
use crate::which_programs_are_running_and_since_when::holder_scan_evidence::Holder;
use crate::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
/// The two numbers a descriptor's open file is known by,
/// which this file's stand-in `/proc` answers.
use crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::the_file_a_descriptor_holds_open::OpenedFile;
/// The disposable folder a control writes its own process table under,
/// and the one helper that writes a stand-in process's name.
/// The file is named rather than the re-export,
/// because this file follows the scan into its library,
/// and the re-export's own file is placed in the program.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    saying_its_program_is,
};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::path::PathBuf;

/// The text helpers `text-time-and-log-line-formats` holds that the plan folds into the program,
/// which the standard library's own calls close:
/// `str::trim` for the trimming a JavaScript `String.prototype.trim` did,
/// and `serde_json` for a JSON record.
/// The plan gives those uses to `str::trim`,
/// `str::parse` and `serde_json`
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
/// section "Round 5's rest:
/// what the split's command counts,
/// and what closes each part").
/// The guard `source_guard::no_lifted_library_file_names_a_program_text_helper_tests` names the same two helpers,
/// and this control reads its own subject rather than that guard's reading of the plan,
/// which places no file of this folder.
const THE_TEXT_HELPERS_THE_PLAN_FOLDS_INTO_THE_PROGRAM: &[&str] = &["js_text", "json_record"];

/// No code line of the process scan names a text helper the plan folds into the program.
///
/// What it covers:
///  the scan's own source,
///  read whole at compile time with `include_str!`,
///  and only its code lines:
///  a line whose first characters are `//` is that file's own words about a helper,
///  and no use,
///  which is how `source_guard::source_scan_tests::code_lines` cuts the text it reads.
/// Excuses:
///  none,
///  because the library this file's scan is placed in becomes a package of its own,
///  and "A surviving library must show none".
///  The sentence is the plan's:
///  `doc/planning/cli-git-source-layout-target-tree.md`,
///  section "The crate split".
/// Anchored by:
///  `fn trimmed(` and `"comm"` still standing in the text this control read,
///  so a file that stopped being the scan fails here instead of passing over nothing;
///  by the list of helpers being non-empty,
///  so a list emptied by an edit cannot pass for a tree with no use;
///  and by that list still naming `js_text`,
///  which is the use this round cleared.
/// What it cannot see:
///  a name a macro expanded outside this file brings in,
///  a helper reached under another spelling,
///  which is a renamed import or a glob import,
///  and the log line of this file,
///  which names `diagnostic_log`,
///  another module of the same folded crate that the `tracing` round takes.
#[test]
fn the_process_scan_names_no_file_the_plan_places_in_the_program() {
    let source: &str = include_str!("proc_fd_holder_scan.rs");
    // The two lines that prove the text read is the scan this control is about, and not a file that replaced it.
    assert!(
        source.contains("fn trimmed(") && source.contains("\"comm\""),
        "the text read holds no `fn trimmed(` or no `comm`, so it is not the process scan"
    );
    assert!(
        THE_TEXT_HELPERS_THE_PLAN_FOLDS_INTO_THE_PROGRAM.contains(&"js_text"),
        "the helpers this control reads name no `js_text`, so a reading of {} names proves nothing about the use this round cleared",
        source.lines().count()
    );
    let mut found: Vec<String> = Vec::<String>::new();
    for (index, line) in source.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for helper in THE_TEXT_HELPERS_THE_PLAN_FOLDS_INTO_THE_PROGRAM {
            if line.contains(helper) {
                found.push(format!(
                    "proc_fd_holder_scan.rs:{} names `{helper}`",
                    index + 1
                ));
            }
        }
    }
    assert!(
        found.is_empty(),
        "{} code line(s) of the process scan name a text helper the plan folds into the program, and the library this file is placed in cannot carry one: {}",
        found.len(),
        found.join("; ")
    );
}

/// The scan reports a holder's name with only the whitespace a process's name can carry removed.
///
/// What it covers:
///  the name a holder is reported under,
///  read through `scan_proc_fd_holders_with`,
///  which is the door a caller outside this file uses,
///  over a stand-in `/proc` this control writes:
///  the line feed the kernel writes after a name goes,
///  a leading space goes,
///  a space inside a name stays,
///  a name of the fifteen bytes the kernel keeps comes back whole,
///  and the two characters JavaScript's `trim` and Rust's disagree about answer as this round decided:
///  `U+FEFF` stays,
///  because it is no whitespace to Rust's text type,
///  and `U+0085` goes,
///  because it is.
/// Excuses:
///  none;
///  every case is a name a process can be given,
///  and the two differing characters are named below.
#[test]
fn a_holders_process_name_loses_only_the_whitespace_a_name_can_carry() {
    let root: PathBuf = fixture("proc-fd-holder-scan-names");
    let held: PathBuf = root.join("held");
    std::fs::write(held.as_path(), b"").expect("the file the holders have open");
    let identity: std::fs::Metadata =
        std::fs::metadata(held.as_path()).expect("the file's identity");
    // The mount number a stand-in descriptor record names: the scan compares the inode the record names with the file's
    //  own numbers, and a folder of links under one fixture has no mount of its own.
    let mount: u64 = 40;
    let table: PathBuf = root.join("proc");
    // Each stand-in process: its number, the name its `comm` file is given, and the name the scan must report.
    let cases: &[(u32, &str, &str)] = &[
        // The line feed the kernel writes after a name is removed.
        (101, "git", "git"),
        // A leading space is removed.
        (102, " git", "git"),
        // A space inside a name is kept.
        (103, "a b", "a b"),
        // Fifteen bytes are all the kernel keeps, and the scan keeps all fifteen.
        (104, "fifteenbytes123", "fifteenbytes123"),
        // U+FEFF, the byte order mark, is no whitespace to Rust's text type, so a name ending in it keeps it.
        (105, "probe\u{feff}", "probe\u{feff}"),
        // U+0085, the next-line character, is whitespace to Rust's text type, so a name ending in it loses it.
        (106, "probe\u{0085}", "probe"),
    ];
    for (pid, given, _reported) in cases {
        let process: PathBuf = table.join(pid.to_string());
        describe_a_holder(process.as_path(), mount, identity.ino(), held.as_path());
        saying_its_program_is(table.as_path(), *pid, given);
    }
    let evidence: HolderEvidence = scan_proc_fd_holders_with(
        table.as_path(),
        identity.dev(),
        identity.ino(),
        7,
        WhoCountsAsHolder::AnyoneWithItOpen,
        the_file_the_link_names,
    );
    for (pid, given, reported) in cases {
        let holder: Option<&Holder> = evidence
            .holders
            .iter()
            .find(|candidate| return candidate.pid == i64::from(*pid));
        let found: Option<&str> = holder.and_then(|one| return one.command.as_deref());
        assert_eq!(
            found,
            Some(*reported),
            "the name {given:?} a process was given came back as {found:?}, and the whole evidence is {evidence:?}"
        );
    }
    remove(root.as_path());
}

/// Write one stand-in process holding `held` open as descriptor 3,
/// the way `/proc/<pid>` describes one:
/// a descriptor record naming the file's inode,
/// and a link to the file itself.
/// The record's four lines are the shape a real `fdinfo` file holds,
/// copied from the one `lock/index_lock_holders_tests.rs` writes for the same reason.
fn describe_a_holder(
    process: &Path,
    mount: u64,
    inode: u64,
    held: &Path,
) {
    let records: PathBuf = process.join("fdinfo");
    std::fs::create_dir_all(records.as_path()).expect("descriptor records");
    std::fs::write(
        records.join("3"),
        format!("pos:\t0\nflags:\t0100002\nmnt_id:\t{mount}\nino:\t{inode}\n"),
    )
    .expect("one descriptor record");
    let descriptors: PathBuf = process.join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("descriptor directory");
    std::os::unix::fs::symlink(held, descriptors.join("3"))
        .expect("the descriptor's link to the file it holds");
}

/// The file a descriptor's link names,
/// which is what a stand-in `/proc` of links can answer,
/// and what a judgment of a real one never reads.
fn the_file_the_link_names(
    process: &Path,
    fd: &std::ffi::OsStr,
) -> std::io::Result<OpenedFile> {
    let opened: std::fs::Metadata = std::fs::metadata(process.join("fd").join(fd))?;
    return Ok(OpenedFile {
        device: opened.dev(),
        inode: opened.ino(),
    });
}
