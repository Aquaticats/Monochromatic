//! Controls of the start a commit makes:
//! a worktree with no route starts nothing,
//! a command that already made the service exist asks nothing more,
//! and a start that never greets is worded with the file the service's output went to.

use super::*;
use std::path::PathBuf;

/// A folder of this test's own,
/// short enough for a socket path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(home, 'temp/agent', `cs-${process.pid}-${name}`);
/// ```
fn folder(name: &str) -> PathBuf {
    let home: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory for the short folder"));
    let directory: PathBuf = home
        .join("temp/agent")
        .join(format!("cs-{}-{name}", std::process::id()));
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a folder short enough for a socket path");
    return directory;
}

/// A host whose server is a program that runs and exits without binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = { runtimeDir: root, stateDir: join(root, 'state'), serviceBinary: '/bin/true', git: '/usr/bin/git', instance: '3f9a', gitDir: join(root, 'repo/.git') };
/// ```
fn a_host(root: &std::path::Path) -> ServiceHost {
    return ServiceHost {
        runtime_dir: root.to_path_buf(),
        state_dir: root.join("state"),
        service_binary: PathBuf::from("/bin/true"),
        git: PathBuf::from("/usr/bin/git"),
        instance: String::from("3f9a"),
        git_dir: root.join("repo").join(".git"),
        named_runtime_dir: Some(root.to_path_buf()),
        bus_address: None,
    };
}

/// A commit in a worktree with no route is not a start.
#[test]
fn a_worktree_with_no_route_starts_nothing() {
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    let provisioned: bool =
        make_the_service_exist(None, false, &mut timing).expect("no route is not a failure");
    assert!(!provisioned, "nothing was made exist");
    assert_eq!(timing, std::time::Duration::ZERO, "nothing is timed");
}

/// A command that already made the service exist asks nothing more.
#[test]
fn a_service_already_made_is_not_made_again() {
    let root: PathBuf = folder("already-made");
    let host: ServiceHost = a_host(root.as_path());
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    assert!(
        make_the_service_exist(Some(&host), true, &mut timing)
            .expect("an already made service starts nothing"),
        "the service is there"
    );
    assert_eq!(timing, std::time::Duration::ZERO);
    assert!(!host.server().log().exists(), "no server was started");
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}

/// What:
///  A start that sends no greeting fails the commit with words that name the program the start ran,
///  the limit on open files this command holds,
///  and the file the service's output went to.
/// Why:
///  The one failure left on the commit path is a service the wrapper started that never came up;
///  the message is what sends a person to the only record of why,
///  and a program that cannot open the files it needs to load is refused before it writes anything of its own,
///  so the person is told the program and the number they would have to raise.
///  The host's program here is `/bin/true`,
///  which runs and exits without binding:
///  this control is about what the words say,
///  and not about a program of this build that cannot load.
#[test]
fn a_start_that_sends_no_greeting_names_its_program_its_limit_and_its_log() {
    let root: PathBuf = folder("no-greeting");
    let host: ServiceHost = a_host(root.as_path());
    let log: PathBuf = host.server().log();
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    let refused: crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop =
        make_the_service_exist(Some(&host), false, &mut timing)
            .expect_err("a server that never greets fails the commit");
    let said: String = match refused {
        crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop::Client(failure) => {
            crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure)
        }
        other => {
            panic!("a start that did not greet stops the commit with a client failure: {other:?}")
        }
    };
    assert!(said.contains("this commit was not made"), "{said}");
    // What: the program the start ran, which the person can run themselves; `server()` builds the same start this test's host
    //       hands the commit, so the path asserted here is the one the start really ran.
    // Why:  a message that names no program leaves them with a log file they cannot act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain(host.server().program)
    // ```
    assert!(
        said.contains(host.server().program.display().to_string().as_str()),
        "the message names the program this command starts: {said}"
    );
    // What: `ulimit -n` is the shell's own command for the limit on open files, and a program that cannot load at that
    //       limit never reaches its first line.
    // Why:  the person is owed the command that prints and raises the number rather than a cause they cannot check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain('ulimit -n')
    // ```
    assert!(
        said.contains("ulimit -n"),
        "the message names the limit on open files this command holds: {said}"
    );
    assert!(
        said.contains(log.display().to_string().as_str()),
        "the message names the log: {said}"
    );
    assert!(timing > std::time::Duration::ZERO, "the start is timed");
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}

/// What:
///  A boot identifier this machine is not in:
///  thirty-two lowercase hexadecimal digits,
///  the spelling a boot ID is written in.
/// Why:
///  A note outlives a reboot where the runtime directory is the account's home fallback,
///  and the process number and start tick of the boot that ended can be a live process of this boot's,
///  so the boot part is the one fact that tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT = '00000000000000000000000000000001';
/// ```
const ANOTHER_BOOT: &str = "00000000000000000000000000000001";

/// What:
///  A service that answered nothing is replaced by nothing when its note names another boot,
///  and the command says which boot the note names.
/// Why:
///  The replacement is a commit's own remedy for a service frozen inside itself,
///  and a note of another boot names a process that cannot be that service:
///  ending the number it holds would end a stranger of this boot,
///  so nothing is ended,
///  nothing is started over it,
///  and the reason is written where a person reads a commit's warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(note, `${sleeper.pid} ${birth}#${ANOTHER_BOOT}\n`); const entries = captureEntries(() => replaced = replaceTheStoppedService(server)); expect(replaced).toBe(false); expect(entries.some((e) => e.message.includes('another boot'))).toBe(true);
/// ```
#[test]
fn a_note_of_another_boot_replaces_nothing_and_says_so() {
    let root: PathBuf = folder("another-boot");
    let host: ServiceHost = a_host(root.as_path());
    // `server()` is the start this commit would make for that worktree: its address, folder, instance and program.
    let server: ServerToStart = host.server();
    std::fs::create_dir_all(server.directory().as_path()).expect("the instance's folder");
    // `spawn_owned_quiet` starts a child this thread's fixtures end, with the three streams nobody reads.
    let mut service: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(
            std::process::Command::new("/bin/sleep").arg("120"),
        )
        .expect("a process to name");
    // `id()` is the number the note names, and `try_from` keeps it in the width a note is written in.
    let pid: i32 = i32::try_from(service.id()).expect("a process number");
    // What: the birth identity the kernel reports for that process now.
    // Why:  a note whose identity is not the process's own would name nothing, and the control would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const birth = processBirthIdentity(pid); // 'linux:8423337'
    // ```
    let birth: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
        .expect("a readable process record")
        .expect("the process this control started is alive");
    // What: the note of this instance, beside the address, naming a live process of this boot in another boot.
    // Why:  the number and the start tick are a live process's own, so only the boot part refuses the signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(server.directory, '3f9a'); writeFileSync(note, `${pid} ${birth}#${ANOTHER_BOOT}\n`);
    // ```
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        server.directory().as_path(),
        server.instance.as_str(),
    );
    std::fs::write(
        note.as_path(),
        format!("{pid} {birth}#{ANOTHER_BOOT}\n").as_str(),
    )
    .expect("the note of another boot");
    // What: `entries_of` runs the replacement with the service's own log captured on this thread.
    // Why:  the reason a person is owed is written through the service's log, and this reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let replaced; const entries = captureEntries(() => { replaced = replaceTheStoppedService(server); });
    // ```
    let mut replaced: Option<bool> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        replaced = Some(replace_the_stopped_service(&server));
    });
    assert_eq!(
        replaced,
        Some(false),
        "a note of another boot is no service this command may replace"
    );
    assert!(
        entries
            .iter()
            .any(|entry| return entry.message.contains("another boot")),
        "the command says which boot the note names: {entries:?}"
    );
    // What: the process the note named, read from the kernel after the replacement answered.
    // Why:  nothing was signalled, so the number still names the process of the birth the note held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(processBirthIdentity(pid)).toBe(birth);
    // ```
    let born: Option<String> =
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
            .expect("a readable process record");
    assert_eq!(
        born,
        Some(birth),
        "the process the note names is still the one the note named"
    );
    assert!(
        note.exists(),
        "the note of another boot is left where it is"
    );
    // `kill` and `wait_within` end the child this control started, and the removal takes its folder.
    let _killed = service.kill();
    let _waited = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        service,
        std::time::Duration::from_secs(30),
    );
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}
