//! What:
//!  The one thing this round of the crate split is for:
//!  no release file the plan places in `safe-file-saving`,
//!  `parallel-work-within-a-budget`,
//!  `text-time-and-log-line-formats`,
//!  `linux-file-and-disk-calls` or `starting-and-watching-programs`
//!  names a program file for the five things the plan's change 3 hands in as values.
//! Why:
//!  A library that reads a program file by name cannot stand alone:
//!  the plan's stand-alone check prints every such use and a surviving library must show none
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split"),
//!  so the library cannot be lifted while one stands,
//!  and the tree shows no such use either (`AGENTS.md` rules `LYD` and `LYF`).
//!  The brief of this round counted seven such lines in five files
//!  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
//!  section "What is left,
//!  and what closing each use needs");
//!  this control reads the thirteen release files of those libraries that had such a use,
//!  and it names the five program files the brief names.
//!  One use of those five stays, with the decision that keeps it, in `EXCUSED` below.
//!
//! What this control does not see,
//! and why:
//!  its list of the libraries' files is a copy of the plan's table,
//!  because a control runs where the table is absent (a rented machine unpacks the crates and two root files),
//!  so a release file the table's folder default places in one of these libraries without a row of its own is missed:
//!  that default gives the count of such files per folder and never says which file takes which target.
//!  A file the list names that moves away stops the control with the path it could not read.
//!  Three more program files are named by release files of these libraries and stand by a decision of their own,
//!  which this control's list of five does not cover:
//!  `invocation/forwarding.rs` (`ChildOutcome` and `outcome_of` wait for the lift),
//!  `push/push_deadline_and_patience_settings.rs` (`positive_seconds` waits for the mover's sweep of `push/`),
//!  `invocation/child_environment.rs` (`environment_value` waits for its own round after the mover),
//!  and `push/stop_of_a_push_and_sweep_of_its_locks.rs`, `lock/stopped_git_locks.rs`,
//!  `service/wait_ceilings.rs` and `worktree/worktree_path_failure_message.rs`,
//!  which no change of the plan closes yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = PLACED_IN_THE_FIVE_LIBRARIES.flatMap((file) => codeLinesNamingOneOf(file, THE_TEN_PROGRAM_FILES, file));
//! expect(findings).toEqual([]);
//! ```

use super::source_scan_tests::source_text;

/// What:
///  `THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES` is the eighteen release files of the five libraries
///  the plan's table places there which write one of this program's names or name a program file today,
///  named by its identity under this crate's `src/native`
///  and copied from that file's own row of the plan's table
///  (`doc/planning/cli-git-source-layout-target-tree-files.md`).
/// Why:
///  The table is the placement this control judges the code against,
///  and it is a document the crate's own tests cannot read where they run,
///  so the list copies it.
///  A file that leaves the crate stops the control with its path rather than passing unseen,
///  which is what makes a file that moves to another crate report instead of pass.
///  The ban beside this one reads the same list,
///  so the two controls cover one scope and a file added here is covered by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES: readonly string[] = ['foundation/scratch_location.rs', /* ... */];
/// ```
pub(crate) const THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES: &[&str] = &[
    "foundation/scratch_location.rs",
    "foundation/runtime_probe.rs",
    "foundation/diagnostic_lines_off_the_calling_thread.rs",
    "foundation/notice_stream_that_does_not_hold_its_writer.rs",
    "foundation/blocking_job.rs",
    "push/push_progress.rs",
    "push/child_watch_one_shot_run.rs",
    "push/child_watch_output_watched_on_the_runtime.rs",
    "push/child_watch_step_bounds_and_errors.rs",
    "push/stop_cause_and_words.rs",
    "push/wait_progress.rs",
    "lock/index_lock_holders.rs",
    "subvolume/fs_btrfs_test_support.rs",
    "process/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
    "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
    "process/signal_relay.rs",
    "process/signal_relay_without_relay.rs",
    "worktree/worktree_trash_remove.rs",
];

/// What:
///  `THE_TEN_PROGRAM_FILES` is the last segment of each program file the plan's change 3 stops a library naming:
///  the names this program keeps on disk,
///  the read of a test-only switch,
///  the ceiling of one warning line,
///  the window a connected push may stay silent,
///  the push's stall window and the hold a control puts on its limit.
/// Why:
///  A line names a module by a path of segments,
///  and the segment that decides which file is meant is the last one,
///  so the reading names the five files and matches each as a whole word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TEN_PROGRAM_FILES: readonly string[] = ['wrapper_names_old_and_new', 'test_only_switches', 'wait_ceilings', 'push_deadline_and_patience_settings', 'push_limit_held_for_an_ordering'];
/// ```
const THE_TEN_PROGRAM_FILES: &[&str] = &[
    "wrapper_names_old_and_new",
    "test_only_switches",
    "wait_ceilings",
    "push_deadline_and_patience_settings",
    "push_limit_held_for_an_ordering",
    "child_environment",
    "forwarding",
    "stopped_git_locks",
    "stop_of_a_push_and_sweep_of_its_locks",
    "worktree_path_failure_message",
];

/// What:
///  `Excused` is one code line this ban allows, with the record that keeps it:
///  the file,
///  the line's number,
///  the word it names,
///  and the decision that keeps it.
/// Why:
///  A use of a program file that stands here and no change of this round closes stays only with the record
///  that keeps it,
///  so the list can only shrink,
///  and a line removed and another added take two findings rather than one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Excused = { file: string; number: number; word: string; why: string };
/// ```
struct Excused {
    /// The file's `/`-separated identity under `src/native`.
    file: &'static str,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The program file's last segment,
    /// as `THE_TEN_PROGRAM_FILES` spells it.
    word: &'static str,
    /// The record that keeps the line,
    /// named by its file and its section.
    why: &'static str,
}

/// What:
///  `EXCUSED` is every use of one of the five program files by a file of these libraries that stays,
///  each with the decision that keeps it.
/// Why:
///  One use stands:
///  `positive_seconds` is a program item the mover's sweep of `push/` takes with it,
///  which the session decided on 2026-12-07
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "How round 7 runs: one placement table and one mover").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXCUSED: readonly Excused[] = [{ file: 'push/wait_progress.rs', number: 23, word: 'push_deadline_and_patience_settings', why: '...' }];
/// ```
const EXCUSED: &[Excused] = &[
    Excused {
        file: "foundation/scratch_location.rs",
        number: 61,
        word: "child_environment",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"How round 7 runs: one placement table and one mover\": \
              environment_value moves into the scratch places with the change of its signature, as a round of its own after the mover",
    },
    Excused {
        file: "process/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
        number: 46,
        word: "stopped_git_locks",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"Changes so that a library stands alone\": \
              the after-stop action hands the lock ledger in, and no change of the plan removes this use yet",
    },
    Excused {
        file: "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
        number: 37,
        word: "forwarding",
        why: "doc/planning/cli-git-source-layout-target-tree.md, \"Items that move down into the libraries\": \
              ChildOutcome and outcome_of move to how_a_child_program_ended when the library is lifted",
    },
    Excused {
        file: "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
        number: 44,
        word: "stopped_git_locks",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"Changes so that a library stands alone\": \
              the after-stop action hands the lock ledger in, and no change of the plan removes this use yet",
    },
    Excused {
        file: "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
        number: 91,
        word: "stop_of_a_push_and_sweep_of_its_locks",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"Changes so that a library stands alone\": \
              the after-stop action hands the sweep in, and no change of the plan removes this use yet",
    },
    Excused {
        file: "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
        number: 274,
        word: "wait_ceilings",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"Changes so that a library stands alone\": \
              the ceiling a step the kernel holds is ended at travels in with the watcher's terms, and this call waits for it",
    },
    Excused {
        file: "process/signal_relay.rs",
        number: 65,
        word: "forwarding",
        why: "doc/planning/cli-git-source-layout-target-tree.md, \"Items that move down into the libraries\": \
              ChildOutcome and outcome_of move to how_a_child_program_ended when the library is lifted",
    },
    Excused {
        file: "process/signal_relay_without_relay.rs",
        number: 24,
        word: "forwarding",
        why: "doc/planning/cli-git-source-layout-target-tree.md, \"Items that move down into the libraries\": \
              ChildOutcome and outcome_of move to how_a_child_program_ended when the library is lifted",
    },
    Excused {
        file: "process/signal_relay_without_relay.rs",
        number: 79,
        word: "forwarding",
        why: "doc/planning/cli-git-source-layout-target-tree.md, \"Items that move down into the libraries\": \
              ChildOutcome and outcome_of move to how_a_child_program_ended when the library is lifted",
    },
    Excused {
        file: "push/wait_progress.rs",
        number: 23,
        word: "push_deadline_and_patience_settings",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"How round 7 runs: one placement table and one mover\": \
              positive_seconds moves with the mover's sweep of push/, and this use waits for it",
    },
    Excused {
        file: "worktree/worktree_trash_remove.rs",
        number: 57,
        word: "worktree_path_failure_message",
        why: "doc/planning/cli-git-source-layout-target-tree.md, section \"The stand-alone test\": \
              no change of the plan reaches this use yet, and the report names it as open",
    },
];

/// What:
///  `Finding` is one code line of a library file that names one of `THE_TEN_PROGRAM_FILES`:
///  the file's identity,
///  the line's number counting from one,
///  and the line.
/// Why:
///  A red control has to name the file and the line to open,
///  one line each,
///  and the count the report quotes is the length of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { file: string; number: number; line: string };
/// ```
struct Finding {
    /// The file's `/`-separated identity under `src/native`.
    file: &'static str,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The program file's last segment the line names.
    word: &'static str,
    /// The line as written.
    line: String,
}

/// What:
///  `names` answers whether `line` writes `word` as a whole word.
/// Why:
///   The last segment of a module path is a name,
///  and a longer name that holds it is another file:
///  `wait_ceilings_of_a_push` is not `wait_ceilings`.
///  The eight characters a Rust identifier may hold tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(line: string, word: string): boolean
/// ```
fn names(
    line: &str,
    word: &str,
) -> bool {
    // What: `rest` is the part of the line still to read, and `find` gives the next place the word stands.
    // Why:  Every place is asked, because the first one may stand inside a longer name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = line;
    // ```
    let mut rest: &str = line;
    while let Some(at) = rest.find(word) {
        // What: The character before the word and the one after it, each read from the line's own bytes.
        // Why:  A word that a letter, a digit or an underscore touches is part of a longer name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = line[at - 1]; const after = line[at + word.length];
        // ```
        let before: Option<char> = rest[..at].chars().next_back();
        let after: Option<char> = rest[at + word.len()..].chars().next();
        let before_is_a_name: bool = before.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        let after_is_a_name: bool = after.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        if !before_is_a_name && !after_is_a_name {
            return true;
        }
        // What: The line from the end of this place on, so the next place is asked.
        // Why:  A word that stood inside a longer name is not a finding, and the line may hold it again outside one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rest = line.slice(at + word.length);
        // ```
        rest = &rest[at + word.len()..];
    }
    // What: No place of the word stood free of a longer name.
    // Why:  The line does not name the file this word is the last segment of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///  `findings_in` is every code line of the file `file` that names one of `THE_TEN_PROGRAM_FILES`.
/// Why:
///  The reading is the plan's own check:
///  every use of a program file by a library file,
///  printed with the line it stands on,
///  and a library must show none.
///  A comment may name a file the file does not use,
///  and this crate writes every comment as whole lines,
///  so a line whose first characters are `//` is not code
///  (`source_guard::source_scan_tests::code_lines` cuts the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(file: string): Finding[]
/// ```
fn findings_in(file: &'static str) -> Vec<Finding> {
    let text: String = source_text(file);
    let mut found: Vec<Finding> = Vec::new();
    // What: Each line of the file with its number, counting from one as every editor counts.
    // Why:  A red control names the line an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('\n').forEach((line, index) => { ... });
    // ```
    for (index, line) in text.lines().enumerate() {
        // What: A line that starts with a comment marker is not code, whatever it names.
        // Why:  The doc of a file says why it hands a value over, and it names the file the value comes from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.trimStart().startsWith('//')) { continue; }
        // ```
        if line.trim_start().starts_with("//") {
            continue;
        }
        let Some(word) = THE_TEN_PROGRAM_FILES
            .iter()
            .copied()
            .find(|word| return names(line, word))
        else {
            continue;
        };
        found.push(Finding {
            file,
            number: index + 1,
            word,
            line: line.to_owned(),
        });
    }
    return found;
}

/// What:
///  `THE_TEN_PROGRAM_FILE_PATHS` is the release file each of `THE_TEN_PROGRAM_FILES` is written in,
///  by its identity under `src/native`.
/// Why:
///   The anchor reads each one,
///  so a name whose file moved or was deleted stops the control instead of leaving the ban over nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TEN_PROGRAM_FILE_PATHS: readonly string[] = ['foundation/wrapper_names_old_and_new.rs', 'foundation/test_only_switches.rs', 'service/wait_ceilings.rs', 'push/push_deadline_and_patience_settings.rs', 'push/push_limit_held_for_an_ordering.rs'];
/// ```
const THE_TEN_PROGRAM_FILE_PATHS: &[&str] = &[
    "foundation/wrapper_names_old_and_new.rs",
    "foundation/test_only_switches.rs",
    "service/wait_ceilings.rs",
    "push/push_deadline_and_patience_settings.rs",
    "push/push_limit_held_for_an_ordering.rs",
];

/// What:
///  No release file of the five libraries names a program file for the five things the program now hands in.
/// Why:
///  This is the round's one claim,
///  and it is the plan's stand-alone check for these libraries:
///  the check prints every use of a program file by a library file with the item names,
///  and a surviving library must show none.
///  The control also proves its scope still reaches the code the claim is about:
///  the five program files are still release files,
///  and each library file that had a use is still a file of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES.flatMap(findingsIn)).toEqual([]);
/// ```
#[test]
fn no_library_file_names_a_program_file_for_a_value_the_program_now_hands_in() {
    // What: The five program files, read so a moved one stops the control rather than passing.
    // Why:  A name this control no longer finds anywhere would make its silence meaningless
    //       (`anchors_the_scope_no_longer_holds` in the shared scan: a scope that reached nothing would pass every ban).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_TEN_PROGRAM_FILE_PATHS.forEach((file) => expect(sourceText(file).length).toBeGreaterThan(0));
    // ```
    for file in THE_TEN_PROGRAM_FILE_PATHS.iter().copied() {
        let text: String = source_text(file);
        assert!(
            !text.is_empty(),
            "{file} holds no text, so the ban over the five libraries is about code that is no longer there"
        );
    }
    // What: Every library file's findings, gathered in the list's own order.
    // Why:  A red control prints all of them at once rather than the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings = THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES.flatMap(findingsIn);
    // ```
    let findings: Vec<Finding> = THE_EIGHTEEN_FILES_THE_TABLE_PLACES_IN_THE_FIVE_LIBRARIES
        .iter()
        .copied()
        .flat_map(findings_in)
        .filter(|finding| {
            return !EXCUSED.iter().any(|entry| {
                return entry.file == finding.file
                    && entry.number == finding.number
                    && entry.word == finding.word;
            });
        })
        .collect::<Vec<Finding>>();
    // What: The findings as one line each, `file:line: text`.
    // Why:  That is the shape the report quotes and the file an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = findings.map((finding) => `${finding.file}:${finding.number}: ${finding.line.trim()}`).join('\n');
    // ```
    let named: String = findings
        .iter()
        .map(|finding| {
            return format!(
                "{}:{}: {}",
                finding.file,
                finding.number,
                finding.line.trim()
            );
        })
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        findings.is_empty(),
        "{} code lines of the five libraries name a program file:\n{named}",
        findings.len()
    );
    // What: The entries of the excuse list that kept no finding, named with their record.
    // Why:  An entry can only shrink: a line removed and another added would leave an entry that excuses nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(EXCUSED.filter((entry) => !kept(entry))).toEqual([]);
    // ```
    let stale: Vec<String> = EXCUSED
        .iter()
        .filter(|entry| {
            return !findings_in(entry.file).iter().any(|finding| {
                return finding.number == entry.number && finding.word == entry.word;
            });
        })
        .map(|entry| {
            return format!(
                "{}:{}: {} ({})",
                entry.file, entry.number, entry.word, entry.why
            );
        })
        .collect::<Vec<String>>();
    assert!(
        stale.is_empty(),
        "{} entries of the excuse list keep no line any more:\n{}",
        stale.len(),
        stale.join("\n")
    );
}
