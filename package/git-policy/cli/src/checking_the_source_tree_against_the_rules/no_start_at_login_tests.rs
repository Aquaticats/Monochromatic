//! What:
//!  Two guards for the project's own rules about the service manager:
//!  nothing of the wrapper starts at system startup or at login,
//!  and no release file writes a unit file or starts the manager for the commit service.
//! The source this release ships has no `[Install]` section,
//! no `WantedBy=`,
//! `RequiredBy=`,
//! `UpheldBy=`,
//! `Also=`,
//! `Alias=` or `DefaultInstance=` line in a unit it writes,
//! except the root boot gate's own text and the nested-dataset units' text,
//!  which the one-time ZFS setup installs at boot by the owner's cited exception of 2026-11-25
//!  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`;
//!  step 19's accepted design,
//!  `doc/planning/cli-git-zfs-checkout-boot-mount-provider-and-ordering-design.md`),
//!  and every other unit text this release writes still carries none;
//!  never writes a unit text out of a template beside the code,
//!  and starts the manager's program in exactly two places,
//!  each named by its file and its reason (`MAY_HOLD`):
//!  the enhancement's one `systemd-run`,
//!  which runs a command as its own scope beside the caller
//!  (it stands in the program library the wrapper starts its service through,
//!  whose release files this guard reads beside the wrapper's own),
//!  and the earlier release's one `systemctl --user stop` of the unit an earlier release loaded.
//! It asks the manager nothing else (see `no_release_code_names_a_manager_member`).
//! never asks the user manager to enable,
//! link,
//! preset or default anything,
//! and speaks to the manager only with the members on the list below.
//! What this reading does not see,
//! and what a reader therefore checks by hand:
//!  a start whose program is a value rather than a literal
//!  (`Command::new(EXECUTABLE_SYSTEMCTL)`,
//!  whose path `the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/boot_unit_names.rs` holds),
//!  a `member:` whose name is a constant or whose literal a line break separates from its key,
//!  a unit text or an install line that a macro of another file expands to,
//!  and a release file whose name this guard reads as test code
//!  (`testing/`,
//!  `the_fixtures_and_controls_a_test_of_the_built_program_uses/`,
//!  a name ending `_tests.rs` or holding `test_support`),
//!  which `lib.rs` gates with `#[cfg(test)]` today.
//!  The manager's program is read where the call's `(` ends its line and its literal stands on the next one,
//!  and the import that renames the type (`use std::process::Command as Cmd;`) is a finding of its own,
//!  so a start whose type another name spells is refused where that name is brought in.
//!  A literal further than the next code line from the call's `(` is not read.
//!  A comment line between the call's `(` and its literal hides nothing:
//!  the reading joins the next code line,
//!  and a comment line is not one.
//!  A comment is a line whose first characters are `//`,
//!  so a banned text written after code on a line is a finding.
//! Why:
//!  Owner,
//! 2026-11-07:
//! "Were you implying our wrapper or something in it auto starts itself on system startup or user login?
//! It should never do that!
//! Follow Bazel."
//! Then:
//! "Systemd units are fine."
//! The commit service is started by the first command that needs it,
//! and exits after three idle hours,
//! like Bazel's server.
//! A unit with an
//!  `[Install]` section is what `systemctl --user enable` links into a `*.wants` folder that the login session starts,
//! so the guard keeps that out of every other text,
//! and the call that would enable one out of the code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of releaseSources()) expect(codeLines(file).filter(forbidden)).toEqual([]); expect(membersCalled()).toSubsetOf(ALLOWED);
//! ```

use std::path::{
    Path,
    PathBuf,
};

/// The shared scan's text reading,
/// so the import that renames the type of a start is judged by the same rule every other text ban uses.
use super::lines_holding_one_of;

/// The calls that the wrapper may make on the session and system buses include the following.
///  stop one unit,
/// read a unit's object path,
/// read one property of that object,
/// and inspect the system unit file for loading the checkout key.
/// A reload is deliberately absent:
/// it makes the manager read every unit it holds,
/// at a cost that grows with everything else it runs,
/// and nothing of this wrapper may ask for it
/// (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
/// Nothing that enables,
/// links,
/// presets,
/// masks or changes the default target is on it.
/// Neither is a start,
/// a restart or a reset:
/// the commit service is started by the command that needs it,
/// and the only call that changes a unit is the forced removal's stop of a unit
/// that exists
/// (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
/// `:94` to `:100`).
/// `the_client_separates_the_read_of_the_key_service_from_a_stop` holds this list to the client's calls,
/// so a name that stays here holds a call something makes.
const ALLOWED_MEMBERS: &[&str] = &["Get", "GetUnit", "GetUnitFileState", "StopUnit"];

/// What:
///  The members of the user manager the client of the bus asks for:
///  a stop of one unit,
///  a unit's object path,
///  and the one property read of that object that answers the unit's state.
/// Why:
///  The forced removal stops a locked holder's unit through the person's own manager
///  and reads whether that unit is at rest afterwards
///  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
///  "A holder whose copy is locked (V10)");
///  the system manager's key service lookup has a separate control.
///  A member that comes back is a finding of the control below rather than a line a reader has to notice,
///  and the complete list must include the system query as well.
const THE_MEMBERS_A_STOP_NEEDS: &[&str] = &["Get", "GetUnit", "StopUnit"];

/// What:
///  The texts that stand in front of a member the client asks the manager for:
///  the call that sends one method of the manager,
///  and the read of one property of an object it answers the path of.
/// Why:
///  Those two are the whole of what the client asks,
///  and the member is the first quoted text after each of them.
///  A marker that reached nothing is a finding,
///  so a client that stopped asking would fail the control rather than pass it for want of a call.
const THE_MARKERS_BEFORE_A_MEMBER: &[&str] = &["call_manager(", "Some(PROPERTIES_INTERFACE)"];

/// Texts that no release code line may carry:
/// the manager's calls that make a unit start at startup or login,
/// the program
///  that makes them from a shell,
///  the import that brings the type of a start in under another name,
///  the template a unit text is written from,
///  and the two programs a start of the manager is spelled by.
/// The manager's own program is read by `starts_the_manager_s_program` instead of by a text,
/// because a start may spell its path (`Command::new("/usr/bin/systemctl")`).
/// Why `Command as ` is here:
///  `Cmd::new("systemctl")` after `use std::process::Command as Cmd;` starts the same program,
///  and the line that says the name is the import (the alpha.52 read's L2).
/// Why `include_str!("service_units/` is here:
///  a unit file is what this wrapper may not write for the commit service
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`),
///  and a text read out of a template beside the code is the only way one was ever written;
///  the templates and their writer are gone,
/// and a template put back is a finding at its `include_str!`.
/// Why the two program literals are here:
///  a start of the manager is spelled once,
/// as the program's name in a constant or in a lookup,
///  and then started from that value,
///  which `starts_the_manager_s_program` cannot read:
///  the enhancement's scope start names `"systemd-run"` in the program library's `server_start_through_the_service_manager.rs`,
///  and the earlier release's stop looks `"systemctl"` up in `service_server_earlier_release_units_the_stop.rs`.
///  Both are excused by the line they stand on (`MAY_HOLD`),
/// and a third spelling is a finding.
const FORBIDDEN_IN_CODE: &[&str] = &[
    "EnableUnitFiles",
    "LinkUnitFiles",
    "AddDependencyUnitFiles",
    "PresetUnitFiles",
    "SetDefaultTarget",
    "MaskUnitFiles",
    "WantedBy=",
    "RequiredBy=",
    "[Install]",
    "Command as ",
    "include_str!(\"service_units/",
    "\"systemd-run\"",
    "program_on_path(\"systemctl\")",
];

/// What:
///  One justified exception:
///  a file,
///  the text it may carry,
///  the line that use is written on,
///  and why it may.
/// Why:
///  The removal of the link an earlier release made is one use this guard allows,
///  and an entry that named only the file and the text excused a second `.wants` line added beside it.
///  The line is what an entry names:
///  a use swapped for another leaves the line this entry names holding nothing,
///  so the list is reported stale rather than excusing the file.
///  Two of the entries are reports and not enablements:
///  `doctor` says whether a wants link enables ZFS's event daemon,
///  which is a fact about a link that already stands,
///  so it reads the two places such a link is written and writes none
///  (`the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_route_places.rs`,
///  plan step 18's "ZED and service wiring").
///  The guard reads a line and cannot tell a read from a write,
///  which is why the read needs its two entries rather than the rule being widened.
///  The last two entries are the only two starts of the manager's program this release may make,
///  each one program spelled once:
///  the enhancement's own scope start (the program library's `server_start_through_the_service_manager.rs`),
///  and the earlier release's unit stop (`service_server_earlier_release_units_the_stop.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAY_HOLD = [{ file: 'names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs', text: 'sockets.target.wants', line: '.join("sockets.target.wants")', why: 'the link an earlier release made is read and removed, never written' }];
/// ```
struct MayHold {
    /// The release source the use stands in,
    /// as a path below `src`.
    file: &'static str,
    /// The banned text this one use carries.
    text: &'static str,
    /// The whole code line,
    /// trimmed,
    /// that the use is written on.
    line: &'static str,
    /// Why this one use is no write of a unit and no start of the manager.
    why: &'static str,
}

/// The uses this guard excuses,
/// one line each.
const MAY_HOLD: &[MayHold] = &[
    MayHold {
        file: "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs",
        text: ".wants",
        line: ".join(\"sockets.target.wants\")",
        why: "the link an earlier release made into `sockets.target.wants` is read and removed here, and no link is written",
    },
    MayHold {
        file: "the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_route_places.rs",
        text: ".wants",
        line: "\"/etc/systemd/system/multi-user.target.wants/zfs-zed.service\",",
        why: "`doctor` reads whether a wants link that already stands enables ZFS's event daemon; it writes none",
    },
    MayHold {
        file: "the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_route_places.rs",
        text: ".wants",
        line: "\"/etc/systemd/system/zfs.target.wants/zfs-zed.service\",",
        why: "`doctor` reads the link from the ZFS target to its event daemon and writes no link",
    },
    MayHold {
        file: "../../../server-life/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager.rs",
        text: "\"systemd-run\"",
        line: "const PROGRAM: &str = \"systemd-run\";",
        why: "the enhancement's one start of the manager's own scope, which runs the command the wrapper starts beside the caller; owner, 2026-12-03",
    },
    MayHold {
        file: "what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_earlier_release_units_the_stop.rs",
        text: "program_on_path(\"systemctl\")",
        line: "return program_on_path(\"systemctl\");",
        why: "the earlier release's one `systemctl --user stop`, which ends the unit an earlier release loaded for this instance; round C2",
    },
];

/// What:
///  `the_entry_a_line_takes(entries, relative, line, text, taken)` is the index of the entry of `entries`
///  that excuses that line and that text,
///  where no earlier line took it,
///  or nothing where no entry names it.
/// Why:
///  The one rule an excuse is read by,
///  so a control can plant a swapped use and ask the question the guard asks.
///  The list is a parameter and not `MAY_HOLD` alone,
///  because the two guards keep two lists,
///  and an index counted in one list read into the other's `taken` ran off its end.
fn the_entry_a_line_takes(
    entries: &[MayHold],
    relative: &str,
    line: &str,
    text: &str,
    taken: &[bool],
) -> Option<usize> {
    return entries.iter().enumerate().position(|(at, entry)| {
        return !taken[at]
            && entry.file == relative
            && entry.text == text
            && line.trim() == entry.line;
    });
}

/// What:
///  The names the manager is reached by,
///  and the calls that ask it,
///  which no release source outside its own client may write.
/// Why:
///  A file that asks the manager does it through the client's `Bus` and names none of these,
///  so the two files the forced removal's stop lives in are the only ones that spell what the bus is asked,
///  and every other spelling is a second user of a manager this release does not depend on
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
///  `:94` to `:100`).
const FORBIDDEN_MANAGER_NAMES: &[&str] = &[
    "org.freedesktop.systemd1",
    "MANAGER_NAME",
    "MANAGER_INTERFACE",
    "MANAGER_PATH",
    "member: \"",
    "Bus::stop_unit_alone(",
    "Bus::stop_unit(",
    "Bus::active_state(",
    "bus.stop_unit_alone(",
    "bus.stop_unit(",
    "bus.active_state(",
];

/// The uses of those names this release may keep,
/// one line each:
/// the forced removal's stop reads a unit's state and asks its stop,
/// in the file that asks it and in the file that reads the state after the last signal.
const MAY_HOLD_THE_MANAGER: &[MayHold] = &[
    MayHold {
        file: "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/a_service_unit_stopped_through_the_accounts_manager.rs",
        text: "bus.stop_unit(",
        line: "bus.stop_unit(the.unit).map_err(|error| {",
        why: "the forced removal's one stop of the locked holder's unit, which the owner's answer of 2026-11-23 lets the wrapper ask for",
    },
    MayHold {
        file: "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/a_service_unit_stopped_through_the_accounts_manager.rs",
        text: "bus.active_state(",
        line: "let state: Option<String> = match bus.active_state(the.unit) {",
        why: "the same stop reads whether the unit is at rest after the signal it sent, before it calls it stopped",
    },
    MayHold {
        file: "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_units_state_after_the_last_signal.rs",
        text: "bus.active_state(",
        line: "return match bus.active_state(unit) {",
        why: "the same stop's reading of a unit's state after its last signal, which says whether a stop is finished",
    },
];

/// Whether a file is the manager's own client,
/// which this guard's scope leaves out rather than excusing.
/// Why:
///  the client is where a bus is spoken to and where every name of it stands,
///  and the members the client asks for are checked for each manager by
///  `the_client_separates_the_read_of_the_key_service_from_a_stop`;
///  this guard is about the code that asks the manager,
/// not the code that speaks to a bus.
fn is_the_manager_s_own_client(relative: &str) -> bool {
    let name: &str = relative.rsplit('/').next().unwrap_or(relative);
    return name.starts_with("systemd_dbus");
}

/// What:
///  The longest of the texts `texts` this code line carries,
///  or nothing where it carries none.
/// Why:
///  `Bus::stop_unit_alone(` carries `Bus::stop_unit(` as its first characters,
///  so a reading that took the first match would report one use twice,
///  and an entry that excused `stop_unit` would excuse the stop of a unit beside its dependencies.
fn the_longest_text_a_line_carries<'text>(
    line: &str,
    texts: &'text [&'text str],
) -> Option<&'text str> {
    let mut longest: Option<&str> = None;
    for text in texts {
        if !line.contains(text) {
            continue;
        }
        longest = match longest {
            Some(held) if held.len() >= text.len() => Some(held),
            _ => Some(*text),
        };
    }
    return longest;
}

/// Whether this release code line starts the system manager's own program,
/// however the literal is spelled:
/// the bare name,
/// a path that ends in it,
/// or a raw literal.
/// Why:
///  the ban read one literal (`Command::new("systemctl`),
///  so `Command::new("/usr/bin/systemctl").arg("enable")` passed it,
///  and `the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/boot_unit_names.rs` holds the path as `EXECUTABLE_SYSTEMCTL`.
///  A start whose program is a value names no literal here,
///  which this guard's top doc says.
fn starts_the_manager_s_program(line: &str) -> bool {
    let Some(at) = line.find("Command::new") else {
        return false;
    };
    let named: &str = line[at + "Command::new".len()..].trim_start();
    let Some(inside_the_call) = named.strip_prefix('(') else {
        return false;
    };
    let arguments: &str = inside_the_call.trim_start();
    let literal: &str = if let Some(after) = arguments.strip_prefix("r\"") {
        after
    } else if let Some(after) = arguments.strip_prefix('"') {
        after
    } else {
        return false;
    };
    let spelled: &str = literal.split('"').next().unwrap_or("");
    return spelled == "systemctl" || spelled.ends_with("/systemctl");
}

/// What:
///  `fn lines_starting_the_manager_s_program(text: &str) -> Vec<(usize, String)>` lists the code lines of one source
///  that start the manager's own program,
///  each with the number of the line the start is written on,
///  joining a call whose `(` ends its line with the code line after it.
/// Why:
///  A start may put its literal on the line after the call's `(`,
///  and that literal is the only thing that says which program it starts
///  (the alpha.52 read's L2).
///  Only the next code line is joined,
///  which is the line a literal there stands on,
///  and a comment line between the two is no code line,
///  so a literal behind one is read.
///  A literal further down is no reading here,
///  and this guard's top doc says so.
///  A line is joined only where the call's `(` ends it,
///  which is the shape the literal on the next line completes,
///  and a start the next line spells on its own is left to that line's own turn,
///  so one start is one finding
///  (the alpha.53 no-change read's L6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesStartingTheManagerSProgram(text: string): [number, string][]
/// ```
fn lines_starting_the_manager_s_program(text: &str) -> Vec<(usize, String)> {
    let lines: Vec<(usize, &str)> = code_lines(text);
    let mut found: Vec<(usize, String)> = Vec::new();
    for (at, (number, line)) in lines.iter().enumerate() {
        if starts_the_manager_s_program(line) {
            found.push((*number, String::from(*line)));
            continue;
        }
        // What: only a line whose call's `(` ends it can be finished by the next line's literal,
        //       and only a next line that is no start of its own is that literal.
        // Why:  every line was joined with the next one, so a one-line start matched at its own line, again
        //       through the join of the line before it with it, which is two findings for one start
        //       (the alpha.53 no-change read's L6).
        if !line.trim_end().ends_with('(') {
            continue;
        }
        let Some((_, after)) = lines.get(at + 1) else {
            continue;
        };
        if starts_the_manager_s_program(after) {
            continue;
        }
        let joined: String = format!("{line} {after}");
        if starts_the_manager_s_program(joined.as_str()) {
            found.push((*number, joined));
        }
    }
    return found;
}

/// The unit texts the one-time ZFS setup installs under `multi-user.target`,
/// and the only lines they may carry that start a unit at boot:
///  the install section,
///  and the one target line below.
/// The root boot gate reconciles every clone mount after a reboot,
/// and one unit per nested dataset mounts a dataset the boot left unmounted;
/// the owner chose this cited exception on 2026-11-25 over installing the gate without an install section,
///  which would leave every clone worktree an empty folder until a command ran
///  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`;
///  step 19's accepted design,
///  `doc/planning/cli-git-zfs-checkout-boot-mount-provider-and-ordering-design.md`).
/// It is by exact file,
/// never by folder or pattern.
const UNIT_TEXTS_INSTALLED_AT_BOOT: &[&str] = &[
    "the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/boot_gate_unit_text.rs",
    "the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/nested_dataset_unit_text.rs",
];

/// The one target line those unit texts may name.
/// Any other target,
/// and every other install line,
/// stays refused in them too.
const BOOT_TARGET_LINE: &str = "WantedBy=multi-user.target";

/// Whether this release code line is the boot-start exception,
/// given the exact file it sits in:
///  the install section,
///  and the one target line that names `multi-user.target`.
/// Every other install line stays refused in those files too,
/// and both lines stay refused in every other file.
fn is_the_boot_start_exception(
    relative: &str,
    line: &str,
    forbidden: &str,
) -> bool {
    if !UNIT_TEXTS_INSTALLED_AT_BOOT.contains(&relative) {
        return false;
    }
    if forbidden == "[Install]" {
        return true;
    }
    return forbidden == "WantedBy=" && line.contains(BOOT_TARGET_LINE);
}

/// The lines of a unit's text that would make it start at startup or at login (`systemd.unit(5)`,
/// "[Install] Section Options"):
///  the section header and the options that only an install reads.
/// Comment lines are skipped.
pub(crate) fn lines_that_start_at_login(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let lower: String = trimmed.to_ascii_lowercase();
        let install: bool = lower == "[install]"
            || [
                "wantedby=",
                "requiredby=",
                "upheldby=",
                "also=",
                "alias=",
                "defaultinstance=",
            ]
            .iter()
            .any(|key| {
                return lower.starts_with(key);
            });
        if install {
            found.push(trimmed.to_string());
        }
    }
    return found;
}

/// Every file below `root` as a path relative to it,
/// found with a work stack,
/// keeping those whose extension is in `extensions`,
/// and never reading through a link:
/// a `uses` folder holds one link per source folder its code uses
/// (`AGENTS.md`,
/// rule `LYD`),
/// so a link that names a folder below `root` is skipped there,
/// and any other link refuses the walk instead of being skipped silently,
/// because a link this walk passed over would put its target outside the guard.
fn files_below(
    root: &Path,
    extensions: &[&str],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let canonical_root: PathBuf =
        std::fs::canonicalize(root).expect("the walk's own root resolves");
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory)
            .expect("a readable source directory")
            .flatten()
        {
            let path: PathBuf = entry.path();
            // The entry's own type, so a link is seen as a link.
            let kind: std::fs::FileType = entry.file_type().expect("an entry's own type");
            if kind.is_symlink() {
                let target: PathBuf = std::fs::canonicalize(&path).unwrap_or_default();
                let uses_record: bool = directory
                    .file_name()
                    .is_some_and(|name| return name == "uses")
                    && target.starts_with(canonical_root.as_path())
                    && target.is_dir();
                assert!(
                    uses_record,
                    "{} is a symbolic link that is not a `uses` link to a folder below {}; this guard cannot prove what it reads, so it refuses rather than skipping it",
                    path.display(),
                    root.display()
                );
                continue;
            }
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            let extension: String = path
                .extension()
                .map(|text| {
                    return text.to_string_lossy().into_owned();
                })
                .unwrap_or_default();
            if extensions.contains(&extension.as_str()) {
                let relative: &Path = path.strip_prefix(root).expect("a path below the root");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    return found;
}

/// Whether a file is test code by its name,
/// which is how the release sources are told apart here.
fn is_test_file(relative: &str) -> bool {
    let name: &str = relative.rsplit('/').next().unwrap_or(relative);
    return name.ends_with("_tests.rs")
        || name.contains("test_support")
        || relative.starts_with("testing/")
        || relative.starts_with("the_fixtures_and_controls_a_test_of_the_built_program_uses/");
}

/// The source root of this package,
/// `src`.
fn native_root() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
}

/// The sources of the program library the wrapper starts its service through,
/// from this package's `src`.
const THE_PROGRAM_LIBRARY_SOURCES: &str = "../../../starting-and-watching-programs/core-rust/src";

/// The sources of the server life library the start of that server lives in,
/// from this package's `src`.
const THE_SERVER_LIFE_SOURCES: &str = "../../../server-life/core-rust/src";

/// What:
///  Every Rust file the guard over unit writes and manager starts reads:
///  this package's own,
///  then the program library's,
///  each named from this package's `src`.
/// Why:
///  The wrapper's one start of the manager's scope stands in that library,
///  so a reading of the wrapper's files alone would no longer see it,
///  nor a unit write beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rustFilesTheGuardReads = (root: string) => [...filesBelow(root), ...filesBelow(join(root, LIBRARY)).map((f) => join(LIBRARY, f))];
/// ```
fn rust_files_of_the_wrapper_and_its_program_library(root: &Path) -> Vec<String> {
    let mut files: Vec<String> = files_below(root, &["rs"]);
    for sources in [THE_PROGRAM_LIBRARY_SOURCES, THE_SERVER_LIFE_SOURCES] {
        for below in files_below(root.join(sources).as_path(), &["rs"]) {
            files.push(format!("{sources}/{below}"));
        }
    }
    return files;
}

/// The code lines of a text:
/// not blank,
/// not a comment.
fn code_lines(text: &str) -> Vec<(usize, &str)> {
    return text
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let trimmed: &str = line.trim_start();
            return !trimmed.is_empty() && !trimmed.starts_with("//");
        })
        .map(|(index, line)| {
            return (index + 1, line);
        })
        .collect();
}

/// The detector finds each forbidden line in a unit text,
/// so a guard over a unit text cannot pass for want of looking.
#[test]
fn the_detector_finds_every_install_line_and_skips_comments() {
    for bad in [
        "[Install]",
        "WantedBy=default.target",
        "RequiredBy=sockets.target",
        "UpheldBy=x.target",
        "Also=y.socket",
        "Alias=z.service",
        "DefaultInstance=a",
        "  wantedby=sockets.target",
    ] {
        let text: String = format!("[Unit]\nDescription=x\n{bad}\n");
        assert_eq!(lines_that_start_at_login(text.as_str()).len(), 1, "{bad}");
    }
    assert!(lines_that_start_at_login("[Unit]\n# WantedBy=default.target is not written\n; [Install]\n[Socket]\nListenStream=%t/x.sock\n").is_empty());
}

/// The manager's own program is read however its literal is spelled,
/// and a start of another program,
/// a sentence that mentions the program,
/// or the constant that holds its path is none.
#[test]
fn the_manager_s_program_is_read_however_the_literal_spells_it() {
    for planted in [
        "let _ = Command::new(\"systemctl\").arg(\"enable\");",
        "let _ = Command::new(\"/usr/bin/systemctl\").arg(\"enable\");",
        "let _ = Command::new(r\"systemctl\").arg(\"enable\");",
    ] {
        assert!(starts_the_manager_s_program(planted), "{planted}");
    }
    for fine in [
        "let _ = Command::new(git);",
        "let _ = Command::new(\"git\");",
        "let _ = Command::new(EXECUTABLE_SYSTEMCTL).arg(\"enable\");",
        "pub const EXECUTABLE_SYSTEMCTL: &str = \"/usr/bin/systemctl\";",
        "let advice = format!(\"stop it with `systemctl --user stop {unit}` and run again\");",
    ] {
        assert!(!starts_the_manager_s_program(fine), "{fine}");
    }
}

/// A start whose literal stands on the line after its `(` is read,
/// and a start of another program written the same way is not.
/// Why:
///  the literal was read from the call's own line alone,
///  so `Command::new(` with `"systemctl"` on the next line started the manager with no finding
///  (the alpha.52 read's L2).
#[test]
fn the_manager_s_program_is_read_when_its_literal_is_on_the_next_line() {
    for planted in [
        "fn start() {\n    let _ = std::process::Command::new(\n        \"systemctl\",\n    );\n}\n",
        "fn start() {\n    let _ = Command::new(\n        \"/usr/bin/systemctl\",\n    );\n}\n",
        "fn start() {\n    let _ = Command::new(\n        r\"systemctl\",\n    );\n}\n",
    ] {
        assert_eq!(
            lines_starting_the_manager_s_program(planted).len(),
            1,
            "{planted}"
        );
    }
    for fine in [
        "fn start() {\n    let _ = Command::new(\n        git,\n    );\n}\n",
        "fn start() {\n    let _ = Command::new(git);\n    let _ = Command::new(\n        \"git\",\n    );\n}\n",
        "fn ask() {\n    let _ = Command::new(EXECUTABLE_SYSTEMCTL)\n        .arg(\"enable\");\n}\n",
    ] {
        assert!(
            lines_starting_the_manager_s_program(fine).is_empty(),
            "{fine}"
        );
    }
    // What: a comment line between the call's `(` and its literal hides neither the start nor its line.
    // Why:  this guard's top doc said such a literal is not read, and the reading joins the next code line,
    //       which skips the comment and does read it (the alpha.53 no-change read's L3).
    let behind_a_comment: &str = "fn start() {\n    let _ = Command::new(\n        // the manager's own program\n        \"systemctl\",\n    );\n}\n";
    assert_eq!(
        lines_starting_the_manager_s_program(behind_a_comment).len(),
        1,
        "a literal a comment line separates from the call is read, at the call's line: {behind_a_comment}"
    );
}

/// One start of the manager's program is one finding,
/// at the line the start is written on.
/// Why:
///  the guard answered a one-line start three times:
///  the whole-tree reading checked the line itself,
///  the next-line reading found it again,
///  and the line before it matched too,
///  joined with it,
///  so a maintainer saw three findings for one start,
///  one of them numbered a line early and showing two lines of code
///  (the alpha.53 no-change read's L6).
#[test]
fn a_one_line_start_of_the_manager_s_program_is_one_finding() {
    let planted: &str =
        "fn start() {\n    let _ = std::process::Command::new(\"systemctl\").arg(\"enable\");\n}\n";
    let found: Vec<(usize, String)> = lines_starting_the_manager_s_program(planted);
    assert_eq!(found.len(), 1, "one start is one finding: {found:?}");
    assert_eq!(
        found[0].0, 2,
        "the finding is numbered by the line the start is written on"
    );
}

/// A start under another name of the type is a finding where the name is brought in,
/// so `Cmd::new("systemctl")` after `use std::process::Command as Cmd;` is refused,
/// and the type imported under its own name is still no finding.
/// Why:
///  the call spells no `Command::new`,
///  and the import is the one line that says which type the name starts
///  (the alpha.52 read's L2).
#[test]
fn a_start_under_another_name_is_read_where_the_name_is_brought_in() {
    for import in [
        "use std::process::Command as Cmd;\n",
        "use std::process::{Command as Cmd};\n",
    ] {
        let planted: Vec<(String, String)> = vec![(
            String::from("service/planted.rs"),
            format!("fn start() {{\n    {import}    let _ = Cmd::new(\"systemctl\");\n}}\n"),
        )];
        assert_eq!(
            lines_holding_one_of(planted.as_slice(), FORBIDDEN_IN_CODE).len(),
            1,
            "{import}"
        );
    }
    let imported_under_its_own_name: Vec<(String, String)> = vec![(
        String::from("service/planted.rs"),
        String::from("use std::process::Command;\n"),
    )];
    assert!(
        lines_holding_one_of(imported_under_its_own_name.as_slice(), FORBIDDEN_IN_CODE).is_empty(),
        "the type imported under its own name names no other start"
    );
}

/// What:
///  The walk skips a `uses` link that names a folder below its root,
///  and refuses every other link,
///  naming the link it refused.
/// Why:
///  The walk skipped every link,
///  so a symlinked unit template or source was silently outside this guard.
#[test]
fn a_link_that_is_not_a_uses_folder_link_is_refused() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("no-start-at-login-links");
    let sources: PathBuf = root.join("sources");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(&sources).expect("a source folder");
    std::fs::create_dir(&elsewhere).expect("the folder the uses link names");
    std::fs::write(sources.join("inside.service"), "[Unit]\n").expect("a template");
    std::fs::create_dir(sources.join("uses")).expect("the uses folder");
    std::os::unix::fs::symlink(&elsewhere, sources.join("uses").join("elsewhere"))
        .expect("a uses link to a folder below the root");
    assert_eq!(
        files_below(root.as_path(), &["service"]),
        vec![String::from("sources/inside.service")],
        "a uses link to a folder below the root is skipped"
    );
    std::os::unix::fs::symlink(
        sources.join("inside.service"),
        sources.join("linked.service"),
    )
    .expect("a link to a file");
    let refused: Result<Vec<String>, Box<dyn std::any::Any + Send>> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            return files_below(root.as_path(), &["service"]);
        }));
    let message: &str = match &refused {
        Err(payload) => payload.downcast_ref::<String>().map_or("", |text| {
            return text.as_str();
        }),
        Ok(files) => panic!("a link to a file is refused rather than skipped silently: {files:?}"),
    };
    assert!(
        message.contains("linked.service") && message.contains("symbolic link"),
        "the link is named: {message}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  No release source writes a unit file or starts a service manager for the commit service:
///  no release code line enables,
///  links,
///  presets,
///  masks or defaults a unit with the manager,
///  starts the manager's program,
///  writes an install line,
///  or writes a unit text out of a template beside the code.
/// Why:
///  The decision of 2026-11-12 says the wrapper works whole on a machine with no service manager
///  and that no enhancement writes a unit file or asks for a reload
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
///  `:134` to `:143`),
///  so the layer that wrote those files is gone
///  and nothing puts it back without failing here.
///  What the ban reads and what a reader checks by hand is the top doc's list.
///  The lines the two records allow are `MAY_HOLD`'s,
///  and each entry names the line it covers rather than a count of uses,
///  so the list can only shrink.
///  The unit texts the owner's record names may carry their own install section
///  and `WantedBy=multi-user.target`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(releaseCodeLines().filter(forbiddenAndNotExcused)).toEqual([]); expect(staleEntries).toEqual([]);
/// ```
#[test]
fn no_release_code_writes_a_unit_or_starts_a_service_manager() {
    let root: PathBuf = native_root();
    let mut found: Vec<String> = Vec::new();
    let mut excused: Vec<bool> = vec![false; MAY_HOLD.len()];
    for relative in rust_files_of_the_wrapper_and_its_program_library(root.as_path()) {
        if is_test_file(relative.as_str()) {
            continue;
        }
        let text: String =
            std::fs::read_to_string(root.join(relative.as_str())).expect("a source file");
        for (number, line) in code_lines(text.as_str()) {
            for forbidden in FORBIDDEN_IN_CODE {
                let boot_start: bool =
                    is_the_boot_start_exception(relative.as_str(), line, forbidden);
                if !line.contains(forbidden) || boot_start {
                    continue;
                }
                let entry: Option<usize> = the_entry_a_line_takes(
                    MAY_HOLD,
                    relative.as_str(),
                    line,
                    forbidden,
                    excused.as_slice(),
                );
                match entry {
                    Some(at) => excused[at] = true,
                    // What: the line the guard refuses, with the text it carries.
                    // Why:  a reader sees the file, the line and which ban it broke without opening the file.
                    None => found.push(format!("{relative}:{number}: {forbidden}")),
                }
            }
            let wants: bool = line.contains(".wants") || line.contains(".requires");
            if !wants {
                continue;
            }
            let entry: Option<usize> = the_entry_a_line_takes(
                MAY_HOLD,
                relative.as_str(),
                line,
                ".wants",
                excused.as_slice(),
            );
            match entry {
                Some(at) => excused[at] = true,
                None => found.push(format!("{relative}:{number}: a wants or requires folder")),
            }
        }
        for (number, line) in lines_starting_the_manager_s_program(text.as_str()) {
            found.push(format!(
                "{relative}:{number}: a start of the manager's own program: {line}"
            ));
        }
    }
    assert_eq!(found, Vec::<String>::new());
    let mut stale: Vec<String> = Vec::new();
    for (at, entry) in MAY_HOLD.iter().enumerate() {
        if excused[at] {
            continue;
        }
        stale.push(format!(
            "{} ({}) {}: {}",
            entry.file, entry.text, entry.line, entry.why
        ));
    }
    assert!(
        stale.is_empty(),
        "an entry excuses a line that no longer holds it, so the list can only shrink:\n{}",
        stale.join("\n")
    );
    // What: The scope still reaches the code this ban is about: the two unit texts the owner's record names
    //       carry the install lines this guard refuses everywhere else.
    // Why:  a scope that reached nothing would pass every tree, and the boot gate is a unit text written here.
    let boot_gate: String = std::fs::read_to_string(root.join(
        "the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/boot_gate_unit_text.rs",
    ))
    .expect("the boot gate's own unit text");
    assert!(
        boot_gate.contains(BOOT_TARGET_LINE),
        "the anchor of this guard's scope is still a unit text this release writes"
    );
}

/// What:
///  The entry names the line it excuses,
///  in the file it names,
///  and one entry excuses one line.
/// Why:
///  The review of release 0.6.1-alpha.50 found this list excused a file and a text by existence alone
///  (`checking_the_source_tree_against_the_rules/no_start_at_login_tests.rs:108`).
#[test]
fn the_excuse_names_the_line_it_covers() {
    let taken: Vec<bool> = vec![false; MAY_HOLD.len()];
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs",
            "        .join(\"sockets.target.wants\")",
            ".wants",
            taken.as_slice(),
        ),
        Some(0),
        "the line the entry names is the use it excuses"
    );
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs",
            "        .join(\"graphical.target.wants\")",
            ".wants",
            taken.as_slice(),
        ),
        None,
        "a use swapped for another is excused by no entry"
    );
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "service/another_file.rs",
            "        .join(\"sockets.target.wants\")",
            ".wants",
            taken.as_slice(),
        ),
        None,
        "the same line in another file is excused by no entry"
    );
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs",
            "        .join(\"sockets.target.wants\")",
            ".requires",
            taken.as_slice(),
        ),
        None,
        "the same line under another text is excused by no entry"
    );
    let mut one_taken: Vec<bool> = vec![false; MAY_HOLD.len()];
    one_taken[0] = true;
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_server_earlier_release_units.rs",
            "        .join(\"sockets.target.wants\")",
            ".wants",
            one_taken.as_slice(),
        ),
        None,
        "one entry excuses one line"
    );
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "../../../server-life/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager.rs",
            "const PROGRAM: &str = \"systemd-run\";",
            "\"systemd-run\"",
            taken.as_slice(),
        ),
        Some(3),
        "the enhancement's one start is excused at the line that spells its program"
    );
    assert_eq!(
        the_entry_a_line_takes(
            MAY_HOLD,
            "what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_earlier_release_units_the_stop.rs",
            "    return program_on_path(\"systemctl\");",
            "program_on_path(\"systemctl\")",
            taken.as_slice(),
        ),
        Some(4),
        "the earlier release's one stop is excused at the line that looks its program up"
    );
}

/// What:
///  The longest of two texts a line carries is the one it is reported under.
/// Why:
///  `Bus::stop_unit_alone(` carries `Bus::stop_unit(` as its first characters,
///  so the first match would report one use twice
///  and an entry that excused the stop of one unit would excuse the stop of a unit beside its dependencies.
#[test]
fn the_longest_text_a_line_carries_is_the_one_it_is_reported_under() {
    let texts: &[&str] = &["Bus::stop_unit(", "Bus::stop_unit_alone("];
    assert_eq!(
        the_longest_text_a_line_carries("return Bus::stop_unit_alone(self, unit);", texts),
        Some("Bus::stop_unit_alone(")
    );
    assert_eq!(
        the_longest_text_a_line_carries("bus.stop_unit(the.unit)", texts),
        None,
        "a method called on a bus names none of the client's calls"
    );
    assert_eq!(the_longest_text_a_line_carries("let x = 1;", texts), None);
}

/// What:
///  The text a source writes in double quotes right after the end of a marker,
///  or nothing when a name,
///  a number or another call stands between the two.
/// Why:
///  The member a call asks for is the first quoted text of its argument list,
///  and `rustfmt` may put that text on the line after the call's `(`,
///  so the whitespace and the call's own brackets,
///  commas and borrow signs are no obstacle to the reading.
///  Anything else there means the member is held in a name,
///  and this reading cannot say which member it is.
fn the_text_in_quotes_after(marker_end: &str) -> Option<String> {
    let mut rest: &str = marker_end;
    loop {
        rest = rest.trim_start();
        let next: char = rest.chars().next()?;
        if next == '"' {
            let quoted: &str = rest.strip_prefix('"')?;
            return Some(String::from(quoted.split('"').next().unwrap_or("")));
        }
        if matches!(next, '(' | ')' | ',' | '&') {
            rest = rest.trim_start_matches(next);
            continue;
        }
        return None;
    }
}

/// What:
///  `fn the_members_after(source, marker)` answers the quoted member after every place `source` writes `marker`,
///  and one line for each place where a name or a number stands there instead.
/// Why:
///  One control reads every call of the client,
///  and a member it could not read is reported rather than passed over:
///  a call whose member is a constant is exactly the shape this reading cannot follow.
fn the_members_after(
    source: &str,
    marker: &str,
) -> (Vec<String>, Vec<String>) {
    let mut members: Vec<String> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    let mut rest: &str = source;
    while let Some((_, after)) = rest.split_once(marker) {
        match the_text_in_quotes_after(after) {
            Some(member) => members.push(member),
            None => {
                let near: String = after.chars().take(40).collect();
                unreadable.push(format!("{marker}{near}"));
            }
        }
        rest = after;
    }
    return (members, unreadable);
}

/// What:
///  The bus client asks the system manager only for `GetUnitFileState`.
///  The user manager still answers only these calls.
///  `StopUnit`,
///  `GetUnit`,
///  and `Get`,
///  and for no other member.
/// Why:
///  The forced removal's stop is the one act this release asks a manager for,
///  so a start,
///  a restart,
///  a reset and a listen read are calls it makes nowhere,
///  and a member that came back would otherwise be a permission the guard grants to nobody
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
///  `:94` to `:100`;
///  the restart this list lost is the repair `07b4fbbdd6` removed).
///  Scope:
///  the one file `the_programs_a_machine_start_runs_and_the_dataset_it_reads/talking_to_the_per_person_service_manager_over_the_session_bus/systemd_dbus.rs`,
///  read as its code lines
///  (a comment line is no code and holds no call);
///  a call of the manager made from another file is what `no_release_code_names_a_manager_member` refuses,
///  and a call whose member is a constant is reported here as one this reading cannot see.
///  Anchor:
///  `zbus::` and one `call_manager(` with one property read must stand in that file,
///  or the control is reading a file that is no longer the client.
///  Excuses:
///  none,
///  because the list is exact,
///  and neither it nor `ALLOWED_MEMBERS` may name a member the client does not ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(keyServiceLookup).toEqual(['GetUnitFileState']);
/// expect(membersAskedForAStop).toEqual(['Get', 'GetUnit', 'StopUnit']);
/// ```
#[test]
fn the_client_separates_the_read_of_the_key_service_from_a_stop() {
    let text: String = std::fs::read_to_string(native_root().join("the_programs_a_machine_start_runs_and_the_dataset_it_reads/talking_to_the_per_person_service_manager_over_the_session_bus/systemd_dbus.rs"))
        .expect("the manager's client");
    let source: String = code_lines(text.as_str())
        .iter()
        .map(|(_, line)| return *line)
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        source.contains("zbus::"),
        "the file this control reads is no longer the bus client: it names no `zbus::` call"
    );
    // Hold the system query to its own read-only member. A second such
    // query anywhere in the stop paths must still fail their exact list.
    let (before, rest) = source
        .split_once("pub(crate) fn unit_file_is_available(")
        .expect("the system manager query");
    let (lookup, after) = rest
        .split_once("pub fn stop_unit(")
        .expect("the stop methods");
    let stop_calls = format!("{before}\n{after}");
    let mut queried = Vec::new();
    let mut asked: Vec<String> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    for marker in THE_MARKERS_BEFORE_A_MEMBER {
        let (queries, unknown) = the_members_after(lookup, marker);
        queried.extend(queries);
        unreadable.extend(unknown);
        let (members, blind): (Vec<String>, Vec<String>) =
            the_members_after(stop_calls.as_str(), marker);
        assert!(
            !members.is_empty(),
            "the client asks the manager nothing through `{marker}`, so the scope of this control reaches no call"
        );
        asked.extend(members);
        unreadable.extend(blind);
    }
    assert!(
        unreadable.is_empty(),
        "a member the client asks for is held in a name rather than written in quotes, so this control cannot read it:\n{}",
        unreadable.join("\n")
    );
    assert_eq!(
        queried,
        ["GetUnitFileState"],
        "only read the system unit file"
    );
    asked.sort();
    asked.dedup();
    let mut wanted: Vec<String> = THE_MEMBERS_A_STOP_NEEDS
        .iter()
        .map(|member| return String::from(*member))
        .collect();
    wanted.sort();
    assert_eq!(
        asked, wanted,
        "the stop path still asks only for the user manager's stop and state"
    );
    wanted.extend(queried);
    wanted.sort();
    let mut allowed: Vec<String> = ALLOWED_MEMBERS
        .iter()
        .map(|member| return String::from(*member))
        .collect();
    allowed.sort();
    assert_eq!(
        allowed, wanted,
        "the guard's list of the manager's members is the surface this tree has: a name on it that no client asks for, \
         or a member missing from it, is a finding here"
    );
}

/// What:
///  No release source outside the manager's own client names the manager or one of its members:
///  not its bus name,
///  not its interface,
///  not its object path,
///  and not one call of it.
/// Why:
///  Round D1 made every path of the wrapper ask the command's own start (`service_server_start_by_the_wrapper.rs`),
///  so the commit service is started,
///  found,
///  replaced and stopped by the wrapper itself
///  and no commit depends on a manager that is there
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
///  `:94` to `:100`).
///  One stop still asks the manager:
///  the forced removal's locked holder,
///  whose unit the owner's answer of 2026-11-23 lets the wrapper stop
///  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
///  "A holder whose copy is locked (V10)"),
///  and its two files are this guard's whole allow-list.
///  The manager's own client (`service/systemd_dbus*`) is out of this guard's scope rather than excused:
///  it is where a bus is spoken to,
///  it holds every name,
///  and the calls on each bus are checked by one control,
///  `the_client_separates_the_read_of_the_key_service_from_a_stop`.
///  What this reading does not see,
///  and what a reader therefore checks by hand:
///  a member named through a constant of another file,
///  a call a macro expands to,
///  and a file whose name this guard reads as test code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(releaseCodeOutsideTheClient().filter(namesTheManagerAndIsNotExcused)).toEqual([]);
/// ```
#[test]
fn no_release_code_names_a_manager_member() {
    let root: PathBuf = native_root();
    let mut found: Vec<String> = Vec::new();
    let mut excused: Vec<bool> = vec![false; MAY_HOLD_THE_MANAGER.len()];
    for relative in files_below(root.as_path(), &["rs"]) {
        if is_test_file(relative.as_str()) || is_the_manager_s_own_client(relative.as_str()) {
            continue;
        }
        let text: String =
            std::fs::read_to_string(root.join(relative.as_str())).expect("a source file");
        for (number, line) in code_lines(text.as_str()) {
            let Some(named) = the_longest_text_a_line_carries(line, FORBIDDEN_MANAGER_NAMES) else {
                continue;
            };
            let entry: Option<usize> = the_entry_a_line_takes(
                MAY_HOLD_THE_MANAGER,
                relative.as_str(),
                line,
                named,
                excused.as_slice(),
            );
            match entry {
                Some(at) => excused[at] = true,
                None => found.push(format!("{relative}:{number}: {named}")),
            }
        }
    }
    assert_eq!(found, Vec::<String>::new());
    let mut stale: Vec<String> = Vec::new();
    for (at, entry) in MAY_HOLD_THE_MANAGER.iter().enumerate() {
        if excused[at] {
            continue;
        }
        stale.push(format!(
            "{} ({}) {}: {}",
            entry.file, entry.text, entry.line, entry.why
        ));
    }
    assert!(
        stale.is_empty(),
        "an entry excuses a line that no longer holds it, so the list can only shrink:\n{}",
        stale.join("\n")
    );
}

/// Whether this release code line asks the manager to read every unit it holds:
///  the `Reload` and `DaemonReload` members,
///  a `reload` call spelled some other way,
///  and the shell's own `daemon-reload`.
/// A unit text's own `ExecReload=` line is not one of them:
///  it names the line a reload of that one unit runs,
///  and the manager re-reads only that unit
///  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`).
fn asks_the_manager_for_a_reload(line: &str) -> bool {
    // What: the line with every `ExecReload` taken out, so a unit text's own key is not read as a request.
    let outside_a_unit_text: String = line.replace("ExecReload", "");
    // What: the three spellings left are the member, the quoted call and the shell's own reply to a new unit file.
    return outside_a_unit_text.contains("Reload")
        || outside_a_unit_text.contains("\"reload\"")
        || outside_a_unit_text.contains("daemon-reload");
}

/// What:
///  No release code line asks the manager to read every unit it holds,
/// on any path:
/// no `Reload` member,
/// no `DaemonReload`,
/// no `reload` call and no `daemon-reload`.
/// A unit text's own `ExecReload=` line is not such a request:
///  it names the line that reloads that one unit,
///  and the record accepts it beside the gate
///  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`).
/// Why:
///   A reload holds the manager's own event loop for a time that grows with every unit it holds,
/// and on 2026-11-12 one of those,
/// 139,770 ms long,
/// expired the desktop's reply to its window manager and ended the session
/// (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
/// The list above refuses the member;
/// this names the absence wherever it would come back,
/// including a manager of a control's own and a helper that spells the call some other way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(releaseCodeLines().filter(asksTheManagerForAReload)).toEqual([]);
/// ```
#[test]
fn no_release_code_line_makes_the_manager_read_every_unit_it_holds() {
    let root: PathBuf = native_root();
    let mut found: Vec<String> = Vec::new();
    for relative in files_below(root.as_path(), &["rs"]) {
        if is_test_file(relative.as_str()) {
            continue;
        }
        let text: String =
            std::fs::read_to_string(root.join(relative.as_str())).expect("a source file");
        for (number, line) in code_lines(text.as_str()) {
            if asks_the_manager_for_a_reload(line) {
                found.push(format!("{relative}:{number}: {line}"));
            }
        }
    }
    assert_eq!(
        found,
        Vec::<String>::new(),
        "nothing of this wrapper may make the manager read every unit it holds"
    );
    // What: The list the members are checked against is the reason a `Reload` member cannot be added, so it is checked
    //       while the absence is.
    assert!(
        !ALLOWED_MEMBERS.iter().any(|member| {
            return member.contains("Reload");
        }),
        "a reload is no member this wrapper may call: {ALLOWED_MEMBERS:?}"
    );
}

/// What:
///  The boot-start exception is one exact file at a time,
///  and one target line at a time.
/// Why:
///  the owner's exception names the root boot gate and the nested-dataset units,
/// so the same two lines in another release file,
/// and another target in the same file,
/// stay refused,
/// and the list cannot outlive the two texts that need it
///  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`).
#[test]
fn the_boot_start_exception_is_one_file_and_one_target() {
    let elsewhere: &str = "what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/service_instance.rs";
    for file in UNIT_TEXTS_INSTALLED_AT_BOOT {
        let text: String =
            std::fs::read_to_string(native_root().join(file)).expect("a unit text file");
        assert!(
            text.contains("[Install]") && text.contains(BOOT_TARGET_LINE),
            "the exception is still needed in {file}; remove it from the list when the file goes"
        );
        assert!(
            is_the_boot_start_exception(file, "String::from(\"[Install]\")", "[Install]"),
            "{file}"
        );
        assert!(
            is_the_boot_start_exception(
                file,
                "String::from(\"WantedBy=multi-user.target\")",
                "WantedBy="
            ),
            "{file}"
        );
        assert!(
            !is_the_boot_start_exception(
                file,
                "String::from(\"WantedBy=graphical.target\")",
                "WantedBy="
            ),
            "{file}"
        );
        assert!(
            !is_the_boot_start_exception(
                file,
                "String::from(\"RequiredBy=x.target\")",
                "RequiredBy="
            ),
            "{file}"
        );
    }
    assert!(!is_the_boot_start_exception(
        elsewhere,
        "String::from(\"[Install]\")",
        "[Install]"
    ));
    assert!(!is_the_boot_start_exception(
        elsewhere,
        "String::from(\"WantedBy=multi-user.target\")",
        "WantedBy="
    ));
}

/// What:
///  The narrowed reload detector still refuses a manager reload in every spelling,
///  and passes a unit text's own `ExecReload=` line.
/// Why:
///  the record narrows the guard by that one key,
/// so the request the guard exists for has to be shown still refused,
/// and the key that reloads one unit accepted
///  (`doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`).
#[test]
fn the_reload_detector_refuses_every_spelling_of_a_manager_reload() {
    for planted in [
        "member: \"Reload\"",
        "member: \"DaemonReload\"",
        "call(\"reload\")",
        "Command::new(\"systemctl\").arg(\"daemon-reload\")",
        "args([\"daemon-reload\"])",
    ] {
        assert!(asks_the_manager_for_a_reload(planted), "{planted}");
    }
    for a_unit_text_line in [
        "format!(\"ExecReload={reconcile}\")",
        "line.starts_with(\"ExecReload=\")",
        "UnitTextRefusal::MissingLine { line: \"ExecReload=\", unit: BOOT_GATE_UNIT_NAME }",
    ] {
        assert!(
            !asks_the_manager_for_a_reload(a_unit_text_line),
            "{a_unit_text_line}"
        );
    }
}
