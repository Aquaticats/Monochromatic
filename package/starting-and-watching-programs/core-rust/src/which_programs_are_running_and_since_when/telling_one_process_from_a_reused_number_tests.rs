//! Controls for birth identities:
//!  the `/proc` parser,
//!  the inspector formatting the incumbent uses on macOS and Windows,
//!  and live processes on this host.

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `try_wait`,
///  which only looks).
/// Why:
///  The control kills its `sleep` and then reaps it,
///  so the reap takes the crate's stop bound rather than no end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child-waited-for-within-a-ceiling.ts'
/// ```
#[cfg(target_os = "linux")]
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (sibling a reader might expect:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work).
/// Why:
///  The sleeper here is killed by the control and then reaped,
///  which is the state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping.ts'
/// ```
#[cfg(target_os = "linux")]
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;

/// A `/proc/<pid>/stat` line with the given command and state,
///  start tick 8423337.
fn stat_line(
    command: &str,
    state: &str,
) -> String {
    return format!(
        "4242 ({command}) {state} 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 8423337 \
         1000 100 18446744073709551615 1 1 0 0 0 0 0 0 0 0 0 0 17 3 0 0 0 0 0\n"
    );
}

/// The start tick follows the last `)`,
///  whatever the command name holds.
#[test]
fn the_start_tick_follows_the_last_parenthesis() {
    assert_eq!(
        linux_identity_from_stat(stat_line("git", "S").as_str()),
        Ok(Some(String::from("linux:8423337")))
    );
    assert_eq!(
        linux_identity_from_stat(stat_line("a) b (c) d", "R").as_str()),
        Ok(Some(String::from("linux:8423337")))
    );
    assert_eq!(
        linux_identity_from_stat(stat_line("", "D").as_str()),
        Ok(Some(String::from("linux:8423337")))
    );
}

/// Where the two whitespace sets disagree,
///  and that neither reader of this module can meet either character.
///
/// What:
///  JavaScript's `String.prototype.trim` cuts `U+FEFF` and keeps `U+0085`;
///  Rust's own trim keeps the first and cuts the second.
///  This control passes each reader a record that ends with one of the two,
///  and the shape of the text its producer really writes.
/// Why:
///  The same input must read the same way before and after this round moved the readers onto the standard library.
///  `/proc/<pid>/stat` is the kernel's:
///  it writes the state letter and the fields after it as ASCII
///  (`proc(5)`,
///  `/proc/pid/stat`),
///  and this reader takes field 1 and field 20 of that record,
///  so the trim's only reach on a disagreeing character is the far end of the record,
///  past every field it reads.
///  `command_identity` reads what `ps -o lstart=` or PowerShell printed,
///  and both print ASCII:
///  a C-locale date and a count of .NET ticks.
///  So neither can carry either character where the reader reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linuxIdentityFromStat('4242 (git) S ... 8423337 1000 100 \uFEFF')).toEqual('linux:8423337');
/// expect(commandIdentity('darwin', Buffer.from('  Fri Sep 26 10:00:00 2026 \n'))).toBe('darwin:Fri Sep 26 10:00:00 2026');
/// ```
#[test]
fn a_record_ending_in_a_character_the_sets_disagree_about_reads_the_same_tick() {
    // A record whose far end carries U+FEFF, which the JavaScript set cut and Rust's keeps.
    let ended_with_a_byte_order_mark: &str =
        "4242 (git) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 8423337 1000 100\u{feff}";
    // A record whose far end carries U+0085, which the JavaScript set kept and Rust's cuts.
    let ended_with_a_next_line: &str =
        "4242 (git) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 8423337 1000 100\u{85}";
    for record in [ended_with_a_byte_order_mark, ended_with_a_next_line] {
        assert_eq!(
            linux_identity_from_stat(record),
            Ok(Some(String::from("linux:8423337"))),
            "the tick is read past the trim of the record's end, so neither set reaches it"
        );
    }
    // What the `ps -o lstart=` inspector certainly prints: ASCII, padded with spaces and ended by a newline.
    assert_eq!(
        command_identity("darwin", b"  Fri Sep 26 10:00:00 2026 \n"),
        Some(String::from("darwin:Fri Sep 26 10:00:00 2026"))
    );
    assert_eq!(
        command_identity("win32", b"638000000000000000\r\n"),
        Some(String::from("win32:638000000000000000"))
    );
    assert_eq!(command_identity("darwin", b" \n"), None);
}

/// Zombie and dead processes have no identity.
#[test]
fn exited_states_have_no_identity() {
    assert_eq!(
        linux_identity_from_stat(stat_line("git", "Z").as_str()),
        Ok(None)
    );
    assert_eq!(
        linux_identity_from_stat(stat_line("git", "X").as_str()),
        Ok(None)
    );
    assert_eq!(
        linux_identity_from_stat(stat_line("git", "z").as_str()),
        Ok(Some(String::from("linux:8423337")))
    );
}

/// A record without a `)`,
///  without enough fields,
///  or with an empty start field is malformed.
#[test]
fn malformed_records_are_refused() {
    assert_eq!(
        linux_identity_from_stat("4242 git S 1 2 3"),
        Err(MalformedStat)
    );
    assert_eq!(
        linux_identity_from_stat("4242 (git) S 1 2 3"),
        Err(MalformedStat)
    );
    assert_eq!(linux_identity_from_stat("4242 (git)"), Err(MalformedStat));
    assert_eq!(linux_identity_from_stat(")"), Err(MalformedStat));
    // A double space leaves an empty piece where the start tick should be.
    let gap: String = stat_line("git", "S").replace(" 8423337", "  8423337");
    assert_eq!(linux_identity_from_stat(gap.as_str()), Err(MalformedStat));
}

/// Exactly 20 fields after the command name is the shortest record that has a start tick.
#[test]
fn the_twentieth_field_is_the_start_tick() {
    let mut fields: Vec<String> = Vec::new();
    for number in 3..=22 {
        fields.push(number.to_string());
    }
    let line: String = format!("1 (x) {}", fields.join(" "));
    assert_eq!(
        linux_identity_from_stat(line.as_str()),
        Ok(Some(String::from("linux:22")))
    );
    let short: String = format!("1 (x) {}", fields[..19].join(" "));
    assert_eq!(linux_identity_from_stat(short.as_str()), Err(MalformedStat));
}

/// Inspector output becomes `<prefix>:<trimmed>`,
///  and whitespace alone is no identity.
#[test]
fn inspector_output_is_prefixed_and_trimmed() {
    assert_eq!(
        command_identity("darwin", b"Mon Oct  6 16:34:01 2026\n"),
        Some(String::from("darwin:Mon Oct  6 16:34:01 2026"))
    );
    assert_eq!(
        command_identity("win32", b"\r\n638950000000000000\r\n"),
        Some(String::from("win32:638950000000000000"))
    );
    assert_eq!(command_identity("darwin", b" \n\t"), None);
    assert_eq!(command_identity("darwin", b""), None);
    assert_eq!(
        command_identity("x", b"a\xffb"),
        Some(String::from("x:a\u{fffd}b"))
    );
}

/// The inspector command lines are exactly the incumbent's.
#[test]
fn inspector_arguments_are_the_incumbents() {
    assert_eq!(
        darwin_identity_arguments(42),
        ["-o", "lstart=", "-p", "42"].map(String::from).to_vec()
    );
    assert_eq!(
        windows_identity_arguments(42),
        [
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-Process -Id 42).StartTime.ToUniversalTime().Ticks"
        ]
        .map(String::from)
        .to_vec()
    );
}

/// Running an inspector reads its trimmed output;
///  a failing or missing one means absent.
#[cfg(unix)]
#[test]
fn inspectors_run_in_the_c_locale() {
    let printed: Vec<String> = vec![
        String::from("-c"),
        String::from("printf ' %s \\n' \"$LC_ALL\""),
    ];
    assert_eq!(
        inspector_identity("sh", printed.as_slice(), "probe"),
        Some(String::from("probe:C"))
    );
    assert_eq!(inspector_identity("false", &[], "probe"), None);
    assert_eq!(
        inspector_identity("/nonexistent/inspector", &[], "probe"),
        None
    );
    let blank: Vec<String> = vec![String::from("-c"), String::from("printf '  '")];
    assert_eq!(inspector_identity("sh", blank.as_slice(), "probe"), None);
}

/// This process has an identity,
///  and it is computed once.
#[cfg(target_os = "linux")]
#[test]
fn the_current_process_has_a_stable_identity() {
    let own: String = current_birth_identity().expect("own identity");
    assert!(own.starts_with("linux:"));
    assert_eq!(current_birth_identity().expect("again"), own);
    assert_eq!(
        process_birth_identity(i64::from(std::process::id())).expect("probe"),
        Some(own)
    );
}

/// A running child has an identity;
///  once it exits and is reaped it has none,
///  and while it is an unreaped zombie it has none either.
#[cfg(target_os = "linux")]
#[test]
fn children_lose_their_identity_when_they_exit() {
    let mut running: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new("sleep").arg("30"),
    )
    .expect("start sleep");
    let pid: i64 = i64::from(running.id());
    let identity: String = process_birth_identity(pid)
        .expect("probe running")
        .expect("a running child has an identity");
    assert!(identity.starts_with("linux:"));
    assert!(signal_probe(pid).expect("signal probe"));
    running.kill().expect("kill");
    // Until `wait`, the killed child is a zombie: it keeps its PID but has no identity.
    let mut zombie: bool = false;
    let waiting: std::time::Instant = std::time::Instant::now();
    while !zombie && waiting.elapsed() < monochromatic_waiting_in_tests::A_HANG {
        let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        zombie = stat.contains(") Z ");
        if !zombie {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    assert!(zombie, "the killed child became a zombie");
    assert_eq!(process_birth_identity(pid).expect("probe zombie"), None);
    // What: `wait_within(running, STOP_GRACE)` collects the killed child under the crate's stop grace, and the assertion
    //  judges that it was reaped.
    // Why:  a child the kernel will not release must fail here by name rather than hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(running, STOP_GRACE).expect('reap');
    // ```
    wait_within(running, STOP_GRACE).expect("reap");
    assert_eq!(process_birth_identity(pid).expect("probe reaped"), None);
    assert!(!signal_probe(pid).expect("signal probe reaped"));
}

/// PIDs that cannot name a process are not signalable.
#[cfg(unix)]
#[test]
fn impossible_pids_are_not_signalable() {
    assert!(!signal_probe(0).expect("zero"));
    assert!(!signal_probe(-1).expect("negative"));
    assert!(!signal_probe(i64::from(i32::MAX) + 1).expect("beyond pid_t"));
    assert!(signal_probe(i64::from(std::process::id())).expect("own"));
}

/// A process of another account is reported,
///  not judged.
#[cfg(target_os = "linux")]
#[test]
fn another_accounts_process_is_an_error_or_signalable() {
    // PID 1 belongs to the container's init or the host's; an unprivileged test sees `EPERM`.
    match signal_probe(1) {
        Ok(signalable) => assert!(signalable),
        Err(error) => assert_eq!(error.raw_os_error(), Some(libc::EPERM)),
    }
}

/// A missing process record is absent;
///  an unreadable path is an error with the PID named.
#[cfg(target_os = "linux")]
#[test]
fn missing_records_are_absent() {
    assert_eq!(
        process_birth_identity(i64::from(i32::MAX)).expect("probe"),
        None
    );
    assert_eq!(process_birth_identity(-7).expect("negative"), None);
}

/// Every failure names the process or the platform.
#[test]
fn failures_are_described() {
    assert_eq!(
        ProcessIdentityError::MalformedStat {
            pid: 7
        }
        .to_string(),
        "the Linux process record of PID 7 is malformed"
    );
    assert_eq!(
        ProcessIdentityError::Io {
            pid: 7,
            error: std::io::Error::from(std::io::ErrorKind::PermissionDenied)
        }
        .to_string(),
        "the process record of PID 7 could not be read: permission denied"
    );
    assert_eq!(
        ProcessIdentityError::UnsupportedPlatform.to_string(),
        "this platform has no process birth identity source"
    );
    assert_eq!(
        ProcessIdentityError::CurrentUnavailable.to_string(),
        "the birth identity of the current process is unavailable"
    );
}

/// A record that cannot be read says the process is gone only when it is missing or the process exited during the read;
/// a refusal,
/// a record that is a directory,
/// and any other failure say nothing about the process,
/// and reading them as "gone" would let a lock of a running service be taken.
#[cfg(target_os = "linux")]
#[test]
fn only_a_missing_record_or_an_exit_during_the_read_says_the_process_is_gone() {
    use super::record_is_gone;
    assert!(record_is_gone(&std::io::Error::from(
        std::io::ErrorKind::NotFound
    )));
    assert!(record_is_gone(&std::io::Error::from_raw_os_error(
        libc::ENOENT
    )));
    assert!(record_is_gone(&std::io::Error::from_raw_os_error(
        libc::ESRCH
    )));
    for refusal in [
        libc::EACCES,
        libc::EPERM,
        libc::EISDIR,
        libc::EIO,
        libc::EMFILE,
        libc::EINTR,
    ] {
        assert!(
            !record_is_gone(&std::io::Error::from_raw_os_error(refusal)),
            "errno {refusal} says nothing about the process"
        );
    }
    assert!(!record_is_gone(&std::io::Error::from(
        std::io::ErrorKind::PermissionDenied
    )));
    assert!(!record_is_gone(&std::io::Error::other("something else")));
}

/// A record that is missing or whose process exited during the read is an exited process;
/// a refusal and an I/O error are errors naming the process,
/// and a record that reads is parsed.
#[cfg(target_os = "linux")]
#[test]
fn a_failure_to_read_the_record_is_an_exit_only_when_it_says_so() {
    use super::linux_identity_read_by;
    let failing = |code: i32| {
        return move |_: String| -> std::io::Result<Vec<u8>> {
            return Err(std::io::Error::from_raw_os_error(code));
        };
    };
    assert_eq!(
        linux_identity_read_by(4242, failing(libc::ENOENT)).expect("gone is not an error"),
        None
    );
    assert_eq!(
        linux_identity_read_by(4242, failing(libc::ESRCH)).expect("gone is not an error"),
        None
    );
    for code in [libc::EACCES, libc::EIO, libc::EISDIR] {
        match linux_identity_read_by(4242, failing(code)) {
            Err(ProcessIdentityError::Io {
                pid,
                error,
            }) => {
                assert_eq!(pid, 4242);
                assert_eq!(error.raw_os_error(), Some(code));
            }
            other => panic!("errno {code} must be an error naming the process, got {other:?}"),
        }
    }
    let seen_path = std::cell::RefCell::new(String::new());
    let read = linux_identity_read_by(4242, |path| {
        *seen_path.borrow_mut() = path;
        return Ok(stat_line("git", "S").into_bytes());
    });
    assert_eq!(
        read.expect("a record that reads"),
        Some(String::from("linux:8423337"))
    );
    assert_eq!(seen_path.borrow().as_str(), "/proc/4242/stat");
}
