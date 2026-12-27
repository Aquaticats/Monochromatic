//! The ban on copying a file with the kernel's file-to-file copy:
//! no release source outside the named places below calls `std::fs::copy` or `std::io::copy`
//! between two files.
//! What:
//!  `lines_calling_one_of` reads every code line of the release tree that calls `fs::copy` or `io::copy`,
//!  and `lines_no_entry_excuses` refuses every one that no entry of `MAY_HOLD` names with its reason.
//! Why:
//!  `std::io::copy` between two files and `std::fs::copy` use `copy_file_range` on Linux,
//!  which ZFS answers with a block clone;
//!  with `zfs_bclone_wait_dirty` set a source written in a write round that has not synced yet
//!  makes the call wait for that round.
//!  On 2026-12-25 one 323.8 s write round held four commits because the landing copied the live index that way.
//!  A small file that may have just been written goes through
//!  `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs`'s
//!  `copy_file_bytes_by_reading_and_writing`,
//!  which reads and writes the bytes and asks the kernel for no clone.
//! Gotcha:
//!  A call a macro expands to or a glob import brings into scope without writing its name is not read;
//!  the scan reads one line at a time,
//! so a call whose name and `(` a line break separates is not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(linesNoEntryExcuses(linesCallingOneOf(sources, ['fs::copy', 'io::copy']), MAY_HOLD)).toEqual([]);
//! expect(entriesThatMatchNothing(linesCallingOneOf(sources, ['fs::copy', 'io::copy']), MAY_HOLD)).toEqual([]);
//! ```

use super::{
    MayHold,
    entries_that_match_nothing,
    lines_calling_one_of,
    lines_no_entry_excuses,
    release_sources_under,
};

/// The two kernel-copy calls this ban reads,
/// as the scan names them:
/// `fs::copy` is the last segment of `std::fs::copy` and of a bare `fs::copy`,
/// and `io::copy` is the last segment of `std::io::copy` and of a bare `io::copy`.
const FILE_COPY_CALLS: &[&str] = &["fs::copy", "io::copy"];

/// The places that may still call one of them,
/// each entry naming the one line and why that copy stays.
/// Why:
///  A copy of ignored files into a new worktree intentionally asks for a block clone or fills the
///  staged copy that the clone request made,
/// and the subvolume conversion tries its clone first and
///  keeps its byte fallback;
/// the sink copy writes no destination file;
///  none of them is a copy on the way of an ordinary commit or landing.
const MAY_HOLD: &[MayHold] = &[
    MayHold {
        file: "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs",
        text: "io::copy",
        line: "let copied: std::io::Result<u64> = std::io::copy(&mut reader, &mut writer);",
        why: "Fallback after the filesystem refused the clone of an ignored file into a new worktree; that copy wants a block clone and is not on a commit or landing path.",
    },
    MayHold {
        file: "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_publish_file.rs",
        text: "io::copy",
        line: "std::io::copy(&mut input, output).map_err(raw_failure_of)?;",
        why: "Fills the unpublished file of an ignored file copy into a new worktree from its stage; not on a commit or landing path.",
    },
    MayHold {
        file: "converting_the_main_checkout/subvolume_sync_copy_one_entry.rs",
        text: "io::copy",
        line: "std::io::copy(&mut input, &mut output),",
        why: "Fallback bytes copy of the main-checkout conversion after its clone request was refused; not on an ordinary commit or landing path.",
    },
    MayHold {
        file: "combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_worktree_watch_index.rs",
        text: "io::copy",
        line: "std::io::copy(&mut self.reader.by_ref().take(count), &mut std::io::sink()).ok()?;",
        why: "Discards bytes into the sink; its destination is not a file, so the kernel makes no block clone.",
    },
];

/// The findings of the ban over the release sources it names:
/// each line of one of those sources that calls a file-to-file copy and no entry excuses,
/// with messages for entries that no call answers.
fn findings_of(
    sources: &[(String, String)],
    may_hold: &[MayHold],
) -> Vec<String> {
    let holding = lines_calling_one_of(sources, FILE_COPY_CALLS);
    let mut findings: Vec<String> = lines_no_entry_excuses(holding.as_slice(), may_hold);
    findings.extend(entries_that_match_nothing(holding.as_slice(), may_hold));
    return findings;
}

/// No release source outside the named places calls `std::fs::copy` or `std::io::copy`,
/// and no excuse outlives the line it names.
#[test]
fn no_release_file_copies_a_file_with_the_kernels_file_copy_outside_the_named_places() {
    let sources: Vec<(String, String)> =
        release_sources_under(&[""]).expect("the crate's release sources");
    assert!(
        !sources.is_empty(),
        "the scan must read the release sources to refuse anything"
    );
    let findings: Vec<String> = findings_of(sources.as_slice(), MAY_HOLD);
    assert!(
        findings.is_empty(),
        "copying a file with `std::fs::copy` or `std::io::copy` makes ZFS wait for a write round when the source was just written; use `copy_file_bytes_by_reading_and_writing` in `plain_file.rs`, or name the place and its reason in `MAY_HOLD`:\n{}",
        findings.join("\n")
    );
}

/// The scan finds a planted call and an excuse covers only the line it names,
/// so a rule that stopped reading or a list that stopped being compared fails here rather than passing every tree.
#[test]
fn a_planted_file_copy_call_is_a_finding_and_its_named_line_excuses_only_it() {
    let sources: Vec<(String, String)> = vec![
        (
            String::from("planted.rs"),
            String::from(
                "pub fn one(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<u64> {\n    return std::fs::copy(a, b);\n}\npub fn two(a: &mut std::fs::File, b: &mut std::fs::File) -> std::io::Result<u64> {\n    return std::io::copy(a, b);\n}\n",
            ),
        ),
        (
            String::from("commented.rs"),
            String::from(
                "// A comment naming std::fs::copy(a, b) or std::io::copy(a, b) makes no call.\npub fn quiet() -> usize {\n    return copy_file_bytes_by_reading_and_writing;\n}\n",
            ),
        ),
    ];
    let unmoved: Vec<String> = findings_of(sources.as_slice(), &[]);
    assert_eq!(
        unmoved.len(),
        2,
        "both planted calls are findings: {unmoved:?}"
    );
    let excuse: &[MayHold] = &[MayHold {
        file: "planted.rs",
        text: "fs::copy",
        line: "return std::fs::copy(a, b);",
        why: "The planted call this control excuses.",
    }];
    let excused: Vec<String> = findings_of(sources.as_slice(), excuse);
    assert_eq!(
        excused.len(),
        1,
        "the entry covers only its own line: {excused:?}"
    );
    assert!(
        excused[0].contains("planted.rs:5 (io::copy)"),
        "the second call is the finding left: {:?}",
        excused[0]
    );
}
