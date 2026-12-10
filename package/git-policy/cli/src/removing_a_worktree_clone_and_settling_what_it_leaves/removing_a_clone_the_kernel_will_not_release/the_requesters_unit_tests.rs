//! Controls for the unit a removal's own control-group line names:
//!  the unified line is read among the other hierarchies,
//!  its last component must end `.service` or `.scope`,
//!  a name keeps the spelling and the escapes the kernel wrote,
//!  a line that ends at a slice or at no component refuses,
//!  and the unit's tasks are the numbers the kernel lists.
//!  The sentence each refusal prints is `the_refusal_sentences_tests.rs`'s.
//!
//! The control-group texts below are captures of this machine's own files,
//! each named beside the constant that holds it,
//! and the text that is no capture says it is a stand-in where it stands.

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::*;
use std::path::Path;

/// What:
///  This run's own command's control-group file,
///  as it was printed on 2026-11-29 at 05:51:45-05:00.
/// Why:
///  It is the shape a Pi run's every command carries,
///  and the second line is the one a read has to pick out of two.
///  The capture is `keep/arm-cgroup-line-inside-a-capped-scope.txt`,
///  taken outside the scope that capture ran in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_RUNS_OWN_UNIT_LINE = '1:net_cls:/\n0::/user.slice/.../pi-....service\n';
/// ```
const A_RUNS_OWN_UNIT_LINE: &str = "1:net_cls:/\n0::/user.slice/user-1000.slice/user@1000.service/app.slice/pi-zfs-forced-act-round-3-the-requester-is-named-by-its-own-control-group.service\n";

/// What:
///  The unit that capture's unified line names.
/// Why:
///  The control compares the whole name,
///  so a read that cut the line anywhere else fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RUNS_OWN_UNIT = 'pi-zfs-forced-act-round-3-....service';
/// ```
const THE_RUNS_OWN_UNIT: &str =
    "pi-zfs-forced-act-round-3-the-requester-is-named-by-its-own-control-group.service";

/// What:
///  A command under `systemd-run --user --scope` in this run,
///  captured on 2026-11-29 at 05:51:45-05:00 in the same file.
/// Why:
///  A scope is the second ending the design admits,
///  and this is the shape a person is told to run a removal under.
const A_SCOPE_LINE: &str = "0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope\n";

/// What:
///  The control group a Claude Code Bash command was measured in on this machine,
///  captured on 2026-11-28 and quoted by the design ("Under the service manager").
/// Why:
///  It names no unit at all,
///  which is the one shape the design says must refuse.
const A_HARNESS_LINE: &str =
    "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash\n";

/// What:
///  A line whose last component is a slice.
/// Why:
///  A slice is a group other units sit in and not one job's tasks,
///  so it is the shortest proof that an ending check is worth making.
const A_SLICE_LINE: &str =
    "0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice\n";

/// What:
///  A service unit whose name holds a `\x2d` escape and an `@`,
///  captured from this machine's own `app.slice` on 2026-11-29.
/// Why:
///  It is the real spelling a manager holds,
///  so a read that decoded the escape would answer a name no manager has.
const AN_ESCAPED_NAME_LINE: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-chrome\\x2dnkbljeindhmekmppbpgebpjebkjbmfaj\\x2dDefault@autostart.service\n";

/// What:
///  The unit the escaped capture names,
///  byte for byte.
/// Why:
///  The assertion is that the read hands on this text and never a decoded form of it.
const AN_ESCAPED_NAME: &str =
    "app-chrome\\x2dnkbljeindhmekmppbpgebpjebkjbmfaj\\x2dDefault@autostart.service";

/// What:
///  A unit whose name holds an escaped `/` and the two delimiters a name may carry unescaped.
/// Why:
///  `/` is replaced by `-` when systemd escapes a name,
///  so an escaped `/` is text of a name rather than a separator,
///  and a read that split on the escape's letters would cut the name.
const A_NAME_WITH_A_DELIMITER_LINE: &str = "0::/user.slice/service:a-b\\x2fc.service\n";

/// What:
///  The unit that line names.
/// Why:
///  It keeps `:`,
///  `-` and the escaped `/` as one name.
const A_NAME_WITH_A_DELIMITER: &str = "service:a-b\\x2fc.service";

/// What:
///  A path the kernel marked as deleted,
///  which it appends to a path whose control group was removed.
/// Why:
///  The kernel's own documentation prints this shape
///  ("Organizing Processes and Threads"),
///  and it names no unit's tasks any more,
///  so it is a stand-in for a real file only in the sense that no unit on this
///  machine was removed while a process of it still lived.
const A_DELETED_LINE: &str = "0::/user.slice/user-1000.slice/a-removed.service (deleted)\n";

/// What:
///  A unit's `cgroup.procs` text,
///  as this run's own unit answered it on 2026-11-29
///  (`keep/cgroup-procs-sizes-and-the-runs-own-unit.txt`).
/// Why:
///  It is one number per line with a newline after the last,
///  which is the whole format the read has to accept.
const A_TASKS_FILE: &str = "366613\n367517\n499024\n499025\n499026\n";

/// What:
///  What the kernel lists for a unit whose tasks are gone,
///  which is no text at all.
/// Why:
///  An empty list is a list:
///  the unit is named and holds nothing,
///  so the read answers rather than refuses.
const NO_TASKS: &str = "";

/// A service unit's unified line names that unit and its control-group path.
#[test]
fn a_service_unit_line_names_that_unit() {
    let named: TheUnitOfTheLine =
        the_unit_the_line_names(A_RUNS_OWN_UNIT_LINE).expect("the capture names a unit");
    assert_eq!(named.unit, THE_RUNS_OWN_UNIT);
    assert_eq!(
        named.cgroup,
        "/user.slice/user-1000.slice/user@1000.service/app.slice/pi-zfs-forced-act-round-3-the-requester-is-named-by-its-own-control-group.service"
    );
}

/// A scope names its own unit,
/// which is the other ending the design admits.
#[test]
fn a_scope_line_names_that_scope() {
    let named: TheUnitOfTheLine =
        the_unit_the_line_names(A_SCOPE_LINE).expect("the scope names a unit");
    assert_eq!(named.unit, "run-p498459-i546234.scope");
    assert_eq!(
        named.cgroup,
        "/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope"
    );
}

/// A line that ends at a slice names no unit,
/// and the refusal names the component.
#[test]
fn a_line_that_ends_at_a_slice_names_no_unit() {
    assert_eq!(
        the_unit_the_line_names(A_SLICE_LINE),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("agent-work.slice")
        })
    );
}

/// A bare control-group directory names no unit,
/// which is this machine's harness.
#[test]
fn a_directory_that_is_no_unit_names_no_unit() {
    assert_eq!(
        the_unit_the_line_names(A_HARNESS_LINE),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("claude-code-bash")
        })
    );
}

/// The unified line is the one read,
/// whatever other hierarchies the file lists.
#[test]
fn the_unified_line_is_read_among_the_other_hierarchies() {
    let named: TheUnitOfTheLine =
        the_unit_the_line_names(A_RUNS_OWN_UNIT_LINE).expect("the unified line is the second line");
    assert_eq!(named.unit, THE_RUNS_OWN_UNIT);
}

/// A file with no unified line names no unit.
#[test]
fn a_text_with_no_unified_line_names_no_unit() {
    assert_eq!(
        the_unit_the_line_names("1:net_cls:/\n1:name=systemd:/user.slice/x.service\n"),
        Err(NoUnitNamesThisCommand::NoUnifiedLine)
    );
    assert_eq!(
        the_unit_the_line_names(NO_TASKS),
        Err(NoUnitNamesThisCommand::NoUnifiedLine)
    );
}

/// A unified line whose path ends at no component names no unit.
#[test]
fn an_empty_path_names_no_component() {
    assert_eq!(
        the_unit_the_line_names("0::\n"),
        Err(NoUnitNamesThisCommand::NoComponent {
            line: String::from("0::")
        })
    );
    assert_eq!(
        the_unit_the_line_names("0::/\n"),
        Err(NoUnitNamesThisCommand::NoComponent {
            line: String::from("0::/")
        })
    );
}

/// A unit's name is the manager's own spelling:
/// escapes,
/// `:` and `-` stay as written.
#[test]
fn a_units_name_keeps_its_escapes_and_its_delimiters() {
    let escaped: TheUnitOfTheLine =
        the_unit_the_line_names(AN_ESCAPED_NAME_LINE).expect("the escaped name is a unit");
    assert_eq!(escaped.unit, AN_ESCAPED_NAME);
    let delimited: TheUnitOfTheLine =
        the_unit_the_line_names(A_NAME_WITH_A_DELIMITER_LINE).expect("the delimiters are a unit");
    assert_eq!(delimited.unit, A_NAME_WITH_A_DELIMITER);
}

/// A path the kernel marked as deleted names no unit,
/// because its component ends with the kernel's own mark and not with a unit type.
#[test]
fn a_path_the_kernel_marked_deleted_names_no_unit() {
    assert_eq!(
        the_unit_the_line_names(A_DELETED_LINE),
        Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("a-removed.service (deleted)")
        })
    );
}

/// The tasks are the numbers the kernel lists,
/// in its order,
/// and an empty file is a unit that holds no task.
#[test]
fn the_tasks_are_the_numbers_the_kernel_lists() {
    assert_eq!(
        the_tasks_the_kernel_lists(A_TASKS_FILE),
        Some(vec![366613, 367517, 499024, 499025, 499026])
    );
    assert_eq!(the_tasks_the_kernel_lists(NO_TASKS), Some(Vec::new()));
    // The kernel documents that one number may appear twice in one read.
    assert_eq!(the_tasks_the_kernel_lists("7\n7\n"), Some(vec![7, 7]));
}

/// A text that holds a line which is no process number is refused,
/// because the kernel writes nothing else there.
#[test]
fn a_file_that_is_no_list_of_process_numbers_is_refused() {
    assert_eq!(the_tasks_the_kernel_lists("366613\nnot-a-number\n"), None);
    assert_eq!(the_tasks_the_kernel_lists("366613 -1\n"), None);
}

/// What the read answers for this process's own line is what the same text answers,
/// and the unit it names holds this process.
/// Why:
///  This is the host control the design asks for:
///  the file is the real one this process runs under,
///  so a read that worked on injected text alone is shown on the kernel's own.
///  It holds in both worlds a run meets:
///  a host,
/// whose line ends with a unit,
/// and a container,
/// whose line is `0::/`
///  and names no component.
#[test]
fn the_read_answers_for_this_processs_own_line() {
    let text: String = read_plain_text_at(Path::new(OWN_CONTROL_GROUP_LINE), THE_LINE_LIMIT)
        .expect("this process's own control-group file is readable");
    // What: what the same text answers, and what the read of the two real files answers.
    // Why:  the two must agree, and the control names them apart so neither stands for the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromTheText = theUnitTheLineNames(text); const fromTheFile = readTheRequestersUnit();
    // ```
    let from_the_text: Result<TheUnitOfTheLine, NoUnitNamesThisCommand> =
        the_unit_the_line_names(text.as_str());
    let from_the_file: Result<TheRequestersUnit, NoUnitNamesThisCommand> =
        read_the_requesters_unit();
    match (from_the_text, from_the_file) {
        (Ok(named), Ok(read)) => {
            assert_eq!(read.unit, named.unit, "the read names another unit: {text}");
            assert_eq!(
                read.cgroup, named.cgroup,
                "the read names another group: {text}"
            );
            assert!(
                read.tasks.contains(&(std::process::id() as i32)),
                "the unit {} does not hold this process {}: {:?}",
                read.unit,
                std::process::id(),
                read.tasks
            );
        }
        (Err(named), Err(read)) => {
            assert_eq!(read, named, "the two reads disagree: {text}");
        }
        (named, read) => {
            panic!(
                "the text and the read disagree: {text} says {named:?} and the read says {read:?}"
            );
        }
    }
}

//region the control group the command's own file prints (issue 6816)

/// What:
///  A file larger than the bound this command reads answers the read that failed,
///  a text with no unified line answers its own refusal,
///  and a text the kernel would print answers the path it prints.
/// Why:
///  These are the three states the command's own file can be in,
///  and the issue asks a control that drives the read's own failure rather than stating it:
///  a file of `THE_LINE_LIMIT` bytes plus one is past the bound the read is made with,
///  and the message the sentence carries is the one `read_plain_file_with` builds for it
///  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs`,
///  the line that says `it is larger than this command reads`).
///  The control writes its own files,
///  because the kernel answers this machine's own file only one way.
#[test]
fn a_file_past_the_bound_a_text_with_no_unified_line_and_a_kernels_own_line_answer_each_their_own_way()
 {
    let owner: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("the-command-own-group-read");
    // What: one file larger than the bound, filled after the unified line so only the size decides.
    // Why:  the reader refuses any file past its limit before it parses a line of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(path, Buffer.concat([Buffer.from('0::/run-1.scope\n'), Buffer.alloc(THE_LINE_LIMIT)]));
    // ```
    let oversized: std::path::PathBuf = owner.join("an-oversized-cgroup");
    let mut bytes: Vec<u8> = Vec::from("0::/user.slice/user-1000.slice/run-1.scope\n");
    bytes.resize(THE_LINE_LIMIT as usize + 1, b'/');
    std::fs::write(oversized.as_path(), bytes).expect("the control's own oversized file");
    // What: the refusal of a file past the bound, with the reader's own message.
    // Why:  the sentence a person reads quotes it, so the control holds the two together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommandOwnGroupAt(oversized)).toEqual({ kind: 'the-line-could-not-be-read', said: 'it is larger than this command reads' });
    // ```
    assert_eq!(
        the_command_own_group_at(oversized.as_path()),
        Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead {
            said: String::from("it is larger than this command reads"),
        }),
        "a file past the bound is the read that failed, with the reader's own words"
    );
    // What: a text of two other hierarchies and no `0::` line.
    // Why:  the unified hierarchy is the only line whose path is a control-group path in this namespace,
    //  so a text without one names no group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(other, '1:net_cls:/\n2:cpu:/\n'); expect(theCommandOwnGroupAt(other)).toEqual({ kind: 'no-unified-line' });
    // ```
    let other_hierarchies: std::path::PathBuf = owner.join("a-cgroup-with-no-unified-line");
    std::fs::write(other_hierarchies.as_path(), "1:net_cls:/\n2:cpu:/\n")
        .expect("the control's own file of other hierarchies");
    assert_eq!(
        the_command_own_group_at(other_hierarchies.as_path()),
        Err(NoGroupNamesThisCommand::NoUnifiedLine),
        "a text with no unified line names no group"
    );
    // What: a text of the shape the kernel prints, whose path is the group the set spares.
    // Why:  the read answers the path itself and no refusal, which is the half the controls above build a set from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(aKernels, '0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash\n');
    // expect(theCommandOwnGroupAt(aKernels)).toBe('/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash');
    // ```
    let a_kernels: std::path::PathBuf = owner.join("a-kernels-own-cgroup");
    std::fs::write(
        a_kernels.as_path(),
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash\n",
    )
    .expect("the control's own control-group line");
    assert_eq!(
        the_command_own_group_at(a_kernels.as_path()),
        Ok(String::from(
            "/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash"
        )),
        "a text the kernel would print answers the path it printed"
    );
}

//endregion
