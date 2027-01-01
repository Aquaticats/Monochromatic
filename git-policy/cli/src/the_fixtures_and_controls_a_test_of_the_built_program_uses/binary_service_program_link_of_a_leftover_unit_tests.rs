//! What:
//!  The state a toolchain update leaves on a machine between two releases of this wrapper:
//!  the manager still holds the commit service's units an earlier release wrote,
//!  their `ExecStart=` names the per-user program link,
//!  and that link names a release folder the update deleted.
//!  A commit runs once.
//! Why:
//!  The link exists so that a unit's text never names a release
//!  (`service_instance.rs`'s `PROGRAM_LINK`,
//!  `doc/planning/git-wrapper-reload-remedy.md`):
//!  the manager starts the release the link names at that moment.
//!  Nothing pointed the link after the layer that wrote unit files was deleted,
//!  so a unit an earlier release left names a program that is gone,
//!  and the manager answers every start of it with `status=203/EXEC`
//!  (`doc/troubleshooting/git-wrapper-leftover-commit-service-unit-names-a-dangling-program-link.md`).
//!  A commit made in that state was refused after the client's ten-second wait,
//!  and the wrapper's rule is that a commit never fails,
//!  which is not a rule about running it again.
//!  So this control asks one thing of one commit:
//!  it lands,
//!  on its first attempt,
//!  served by the program the unit's link leads to.
//!  A stand-in plays the manager,
//!  because a control may start no service manager
//!  (`AGENTS.md` rule `MHX`) and the machine that runs these controls has none to give a throwaway unit to:
//!  it holds the worktree's address,
//!  and it starts the program the unit's `ExecStart=` names on a connection,
//!  as a socket-activated manager does.
//!  The ways it differs from systemd are named where it is written.
//!  A commit that does not land fails this control,
//!  as it did before the round shaped this file,
//!  and its failure carries what each side did:
//!  the client's own sentence,
//!  the length of the attempt,
//!  the service's lines with their times,
//!  the stand-in's record,
//!  and the connections the command's timing record counts.
//!  No line of it names a cause no kept log shows,
//!  and none of it accepts a commit that did not land.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const observed = observe(wrappedCommit(fixture, repo, ['commit', '--message=subject', '--', 'a.txt']));
//! expect(observed.code).toBe(0);
//! ```

use super::binary_support_an_edited_repository_with_a_short_runtime_directory::{
    PATIENCE,
    finish,
    prepared,
    subject,
};
use super::commit::wrapped_commit;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_log::{
    kept_stderr_pipe,
    service_log,
};
use crate::support_fixture_service_start::journal_nobody_listens_at;
use crate::support_observation::{
    Observed,
    observe,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::TIMING_FILE;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    program_link,
    socket_path,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The name of the socket unit file an earlier release wrote,
///  and the name of its service unit file,
///  as one template for every worktree of the account.
/// Why:
///  They are the two files the record's `systemctl --user cat` printed,
///  and the manager's unit of this worktree is the instance the template names
///  (`monochromatic-git-policy-cli@<instance>.service`),
/// which is the unit whose `ExecStart=` cannot be run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SOCKET_UNIT_FILE = 'monochromatic-git-policy-cli@.socket';
/// const THE_SERVICE_UNIT_FILE = 'monochromatic-git-policy-cli@.service';
/// ```
const THE_SOCKET_UNIT_FILE: &str = "monochromatic-git-policy-cli@.socket";
const THE_SERVICE_UNIT_FILE: &str = "monochromatic-git-policy-cli@.service";

/// What:
///  The socket unit's text,
///  as the release that wrote it wrote it,
///  with the lines that unit needs and nothing else.
/// Why:
///  The manager owns this worktree's address for as long as this unit is loaded,
///  which is the whole reason a command of this release cannot bind it,
///  and `ListenStream=` is the line that says so
///  (copied from `doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-unit-text-the-slices-and-the-sessions.txt`,
///  "the socket unit's own text";
///  the comment lines above it in the capture are left out because nothing here reads them).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SOCKET_UNIT_TEXT = '[Unit]\nDescription=Commit service socket of one worktree for the git wrapper\n\n[Socket]\nListenStream=%t/monochromatic-git-policy-cli/%i.sock\nSocketMode=0600\nDirectoryMode=0700\n';
/// ```
const THE_SOCKET_UNIT_TEXT: &str = "[Unit]\nDescription=Commit service socket of one worktree for the git wrapper\n\n[Socket]\nListenStream=%t/monochromatic-git-policy-cli/%i.sock\nSocketMode=0600\nDirectoryMode=0700\n";

/// What:
///  The service unit's text,
///  as the release that wrote it wrote it:
///  the program link its `ExecStart=` names,
///  the instance and state-directory specifiers the manager substitutes,
///  and the `Restart=on-failure` that turned one failed start into five and then a start limit.
/// Why:
///  `ExecStart=` is the line this control is about,
///  and `Restart=` is what the record's journal counted
///  (`status=203/EXEC` five times,
///  then `start-limit-hit`).
///  Copied from that same capture,
///  "the service unit's own text",
///  whose `ExecStart=` line spells `/run/user/1000/monochromatic-git-policy-cli-bin`:
///  the one substitution this file makes puts this fixture's link in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SERVICE_UNIT_TEXT = '[Unit]\nDescription=Commit service of one worktree for the git wrapper\nRequires=monochromatic-git-policy-cli@%i.socket\nAfter=monochromatic-git-policy-cli@%i.socket\n\n[Service]\nExecStart=<the link> monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i\nSyslogIdentifier=monochromatic-git-policy-cli-service\nStateDirectory=monochromatic-git-policy-cli/service/%i\nRestart=on-failure\nKillMode=mixed\nTimeoutStopSec=35\n';
/// ```
const THE_SERVICE_UNIT_TEXT: &str = "[Unit]\nDescription=Commit service of one worktree for the git wrapper\nRequires=monochromatic-git-policy-cli@%i.socket\nAfter=monochromatic-git-policy-cli@%i.socket\n\n[Service]\nExecStart=/run/user/1000/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i\nSyslogIdentifier=monochromatic-git-policy-cli-service\nStateDirectory=monochromatic-git-policy-cli/service/%i\nRestart=on-failure\nKillMode=mixed\nTimeoutStopSec=35\n";

/// What:
///  How many failed starts the manager makes of one unit before it refuses the unit as repeated too quickly.
/// Why:
///  The record's journal holds five `status=203/EXEC` lines and then `start-limit-hit`,
///  so a stand-in that gave up after another number would answer a machine nobody has seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXEC_FAILURES_BEFORE_THE_START_LIMIT = 5;
/// ```
const EXEC_FAILURES_BEFORE_THE_START_LIMIT: usize = 5;

/// What:
///  How often the stand-in looks at its address and at the flag that ends it.
/// Why:
///  It accepts without waiting,
///  so a connection it does not take yet is taken one look later,
///  and a flag the control sets is read in a few milliseconds rather than at the end of a wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOOK_EVERY = 5;
/// ```
const A_LOOK_EVERY: Duration = Duration::from_millis(5);

/// What:
///  A flag that ends the stand-in when it goes out of scope,
///  however the control ends.
/// Why:
///  A stand-in still holding the address after its control panicked keeps the test thread waiting at the
///  scope's end for ever,
///  and the run's own hang guard is five minutes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EndsTheStandIn { constructor(private stop: { value: boolean }) {} dispose() { this.stop.value = true; } }
/// ```
struct EndsTheStandInOnDrop<'flag>(&'flag AtomicBool);

impl Drop for EndsTheStandInOnDrop<'_> {
    /// What:
    ///  `store(true, SeqCst)` writes the flag every thread reads next.
    /// Why:
    ///  the stand-in's loop reads this one flag,
    ///  so writing it is all that ends the stand-in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stop.value = true;
    /// ```
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// What:
///  The program a unit's `ExecStart=` names,
///  and the words after it,
///  as the manager substitutes the specifiers of the file it read.
/// Why:
///  The program is the link this control is about,
///  and the words are the unit's own,
///  so the process the stand-in starts is the process the manager would start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnitsProgram(unit, instance, state): [path, string[]] { const line = readUnit(unit).match(/^ExecStart=(.*)$/m)[1].replaceAll('%i', instance).replaceAll('%S', state); const [program, ...words] = line.split(' '); return [program, words]; }
/// ```
fn the_units_program(
    unit: &Path,
    instance: &str,
    state: &Path,
) -> (PathBuf, Vec<String>) {
    let text: String = std::fs::read_to_string(unit).expect("the unit the earlier release wrote");
    let line: &str = text
        .lines()
        .find(|each| {
            return each.starts_with("ExecStart=");
        })
        .expect("the unit names the program it starts");
    let bound: String = line
        .trim_start_matches("ExecStart=")
        .replace("%i", instance)
        .replace("%S", state.to_str().expect("the state folder is text"));
    let mut words: std::str::SplitWhitespace<'_> = bound.split_whitespace();
    let program: PathBuf = PathBuf::from(words.next().expect("a unit's ExecStart names a program"));
    let rest: Vec<String> = words.map(str::to_string).collect();
    return (program, rest);
}

/// What:
///  One start of a unit:
///  the program its `ExecStart=` names,
///  the words after it,
///  and the address the service is given in place of the socket a manager passes.
/// Why:
///  A start that fails is the manager's `status=203/EXEC`,
///  which is the answer this control is about,
///  and a start that succeeds is this release's service binding the address.
///  A manager passes the listening descriptor to the service it starts;
///  this stand-in names the address with `--path` instead,
///  because a control cannot tell a child its own process number before that child exists,
///  and a service given no address refuses to start.
///  The child is started through `spawn_owned`,
///  so it leads a group of its own and dies with the stand-in's thread however the control ends.
///  Its standard error is handed to it by the control,
///  which gives the service a stream of its own so that a failure carries the service's lines
///  (`support_fixture_service_log.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startTheUnitsProgram = (program, words, address, home, runtime, state, stderr) => spawnOwned(child(program, [...words, '--path', address], { env, stdio: ['ignore', 'ignore', stderr] }));
/// ```
fn start_the_units_program(
    program: &Path,
    words: &[String],
    address: &Path,
    home: &Path,
    runtime: &Path,
    state: &Path,
    stderr: &std::os::fd::OwnedFd,
) -> std::io::Result<Child> {
    let mut command: Command = Command::new(program);
    command
        .args(words)
        .args(["--path", address.to_str().expect("the address is text")]);
    command
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env("XDG_STATE_HOME", state)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG)
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            journal_nobody_listens_at(),
        )
        .env_remove(git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::STREAM_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // What: a copy of the stream this control gave the service, so every attempt says its lines where the control reads them.
        // Why:  the stand-in may start the program more than once, and a stream moved into one start cannot serve the next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdio: ['ignore', 'ignore', stderr.try_clone()]
        // ```
        .stderr(Stdio::from(stderr.try_clone()?))
        .current_dir(home);
    return spawn_owned(&mut command);
}

/// What:
///     `fn a_listener_at(address: &Path) -> UnixListener` listens at a socket file and never waits when it is asked for a connection.
///     A socket file that stands there already is removed first,
///     because a closed listener leaves its file and `bind` refuses a path that exists.
/// Why:
///     The stand-in listens a second time after a start that failed,
///     and both times have to be the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listenerAt(address: string): Server { rmSync(address, { force: true }); return createServer().listen(address); }
/// ```
fn a_listener_at(address: &Path) -> UnixListener {
    match std::fs::remove_file(address) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("the socket file of the stand-in's last listener stays: {error}"),
    }
    let listener: UnixListener =
        UnixListener::bind(address).expect("the stand-in holds the worktree's address");
    listener
        .set_nonblocking(true)
        .expect("the stand-in asks its address without waiting");
    return listener;
}

/// What:
///  A stand-in for the service manager,
///  holding one worktree's address as a socket unit does,
///  and starting the program the unit's `ExecStart=` names on a connection.
/// Why:
///   The manager holds the address,
///  so a command of this release finds it taken and starts no service of its own;
///  what answers a commit is the program the unit's link leads to,
///  which is the whole question this control asks.
///  Every attempt and its answer are written to `record`,
///  in the words the record quotes from the journal,
///  so a failure names what the manager did.
///  After the program starts,
///  the address belongs to it and this thread only keeps the program's group owned
///  until the control ends.
///  A real socket-activated manager hands its listening descriptor to the service it starts,
///  so a connection that was queued before the service ran is accepted by the service itself;
///  this stand-in accepts the one connection that asks for a start,
///  closes it at once,
///  and lets go of the address before it starts the program,
///  because the program asks who holds it and ends itself where somebody does
///  (that failed this control under load on 2026-12-24).
///  A connection that arrives in that window is refused and the client dials again.
///  Where the program cannot be started the stand-in listens again.
///  By this code that costs a client one try and never a whole start wait,
///  which no kept log of a red measures;
///  the difference is kept because a control cannot pass a manager's descriptor to a program it starts:
///  the program is given the address with `--path` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standIn(unit, record, address, ..., stderr) { const listener = bind(address); while (!stop) { const c = accept(listener); try { spawnOwned(unitProgram, stderr); return; } catch (e) { append(record, 'status=203/EXEC'); if (++failures === 5) { append(record, 'start-limit-hit'); return; } } } }
/// ```
fn stand_in_for_the_unit(
    unit: &Path,
    record: &Path,
    address: &Path,
    home: &Path,
    runtime: &Path,
    state: &Path,
    instance: &str,
    stop: &AtomicBool,
    stderr: std::os::fd::OwnedFd,
) {
    let (program, words) = the_units_program(unit, instance, state);
    let mut listener: UnixListener = a_listener_at(address);
    let mut failures: usize = 0;
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        match listener.accept() {
            // What: A connection is what asks a socket-activated manager to start the unit, so the connection is closed and the unit is started.
            // Why:  the connection's bytes are no part of the question, and holding it would keep a client waiting on a stream nobody reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case connected: connection.destroy(); tryStart();
            // ```
            Ok((connection, _)) => {
                drop(connection);
                // The address goes before the start: a program that finds it held ends itself.
                drop(listener);
                match start_the_units_program(
                    &program, &words, address, home, runtime, state, &stderr,
                ) {
                    Ok(child) => {
                        record_a_line(record, "started the program the unit's ExecStart= names");
                        // A `Child` that goes out of scope keeps running: the group this thread owns is what ends it.
                        let _running: Child = child;
                        break;
                    }
                    Err(error) => {
                        failures += 1;
                        record_a_line(record, format!("status=203/EXEC {error}").as_str());
                        if failures >= EXEC_FAILURES_BEFORE_THE_START_LIMIT {
                            record_a_line(record, "start-limit-hit");
                            return;
                        }
                        listener = a_listener_at(address);
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(A_LOOK_EVERY);
            }
            Err(_refused) => return,
        }
    }
    // What: The program's group is this thread's to end, so the thread waits here until the control is over.
    // Why:  a thread that returned now would end the service it started before the commit that needs it was made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (!stop) await sleep(A_LOOK_EVERY);
    // ```
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(A_LOOK_EVERY);
    }
}

/// What:
///  One line of the stand-in manager's record.
/// Why:
///  A control that fails says what the manager did rather than that something was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(record, line + '\n');
/// ```
fn record_a_line(
    record: &Path,
    line: &str,
) {
    use std::io::Write;
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(record)
        .expect("the manager's record");
    let _written: std::io::Result<()> = writeln!(file, "{line}");
}

/// What:
///  What the command's own timing record says the client did to reach the service:
///  the connections it made,
///  how many of them greeted nothing,
///  the whole reach and the start wait,
///  and the outcome the command ended with.
/// Why:
///  A failure that names these numbers says whether a silent address was dialled again or dialled once,
///  and it never guesses about the host;
///  the command writes them itself
///  (`src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_timing_record_line.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReachTheRecordStates(repo): string { const text = readFileSync(join(repo, '.git', TIMING_FILE), 'utf8'); const record = JSON.parse(text.trim().split('\n').at(-1)); return `connectTries=${record.connectTries} refusedConnects=${record.refusedConnects} startWaitMs=${record.startWaitMs} reachMs=${record.reachMs} outcome=${record.outcome}`; }
/// ```
fn the_reach_the_record_states(repo: &Path) -> String {
    let file: PathBuf = repo.join(".git").join(TIMING_FILE);
    // What: the record's whole text, or the sentence that says the command wrote none.
    // Why:  a command that never reached its record must not hide the failure this function explains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readItOrSayItIsAbsent();
    // ```
    let Ok(text) = std::fs::read_to_string(file.as_path()) else {
        return String::from("the command wrote no timing record");
    };
    let Some(last) = text.lines().last() else {
        return String::from("the command's timing record holds no line");
    };
    // What: the last line as JSON, or the line itself when it does not parse.
    // Why:  a record that cannot be read is still evidence, and a panic here would take the failure's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = parseOrQuietAndShown(last);
    // ```
    let Ok(record) = serde_json::from_str::<serde_json::Value>(last) else {
        return format!("the command's timing record is not one JSON line: {last}");
    };
    // What: a whole number the record states under `name`, or nothing.
    // Why:  a field the record does not hold is shown as absent and never read as a zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = (name) => typeof record[name] === 'number' ? record[name] : undefined;
    // ```
    return format!(
        "the command's timing record says: connectTries={:?} refusedConnects={:?} startWaitMs={:?} reachMs={:?} outcome={:?} exitCode={:?}",
        record
            .get("connectTries")
            .and_then(serde_json::Value::as_u64),
        record
            .get("refusedConnects")
            .and_then(serde_json::Value::as_u64),
        record
            .get("startWaitMs")
            .and_then(serde_json::Value::as_u64),
        record.get("reachMs").and_then(serde_json::Value::as_u64),
        record.get("outcome").and_then(serde_json::Value::as_str),
        record.get("exitCode").and_then(serde_json::Value::as_i64)
    );
}

/// What:
///  What one commit's answer came to,
///  in the two states the product itself tells apart:
///  the commit landed,
///  or the product waited its whole start wait at an address that greeted nothing.
///  A third arm holds every other answer,
///  which is neither of those two.
/// Why:
///  The product answers the second state in its own words,
///  so a control that fails can say which state it met instead of leaving a reader to guess from the prose,
///  and it accepts no attempt that did not land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheFirstAttemptAnswered =
///   | { kind: 'landed' }
///   | { kind: 'nothing-answered'; address: string }
///   | { kind: 'something-else' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
enum WhatTheFirstAttemptAnswered {
    /// What:
    ///  The commit landed,
    ///  which the product answers with exit status zero.
    /// Why:
    ///  this is the answer the control wants,
    ///  and it is read as nothing else.
    Landed,
    /// What:
    ///  The product waited its whole start wait at an address that took the connection and greeted nothing,
    ///  and the sentence it printed names the address it waited at.
    /// Why:
    ///  the control's failure prints the state it met,
    ///  with the address the sentence named,
    ///  so a reader knows which wait ran out and where.
    NothingAnswered {
        /// What:
        ///  The address the product's sentence names,
        ///  copied out of that sentence.
        /// Why:
        ///  the failure prints it beside the client's own sentence,
        ///  so a reader compares it with the address the fixture holds without a second read.
        address: String,
    },
    /// What:
    ///  Any other answer of the product.
    /// Why:
    ///  a control that meets one fails and names it,
    ///  and never reads it as either of the two states above.
    SomethingElse,
}

/// What:
///  The sentence the product prints when its start wait runs out,
///  built the way `nothing_answered` builds it
///  (`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/service_messages_of_a_service_that_stopped.rs:65`),
///  with an address this control made up.
/// Why:
///  The reader below reads the product's sentence and not one written to fit it,
///  and the address it names has the shape a worktree's service answers at:
///  a socket below the runtime directory.
///  The address is made up because a red run's own socket path lies in a rented account's home folder,
///  which no file here carries.
///  The seconds in the sentence are the product's own bound at the time this shape was taken,
///  and the reader takes any whole number of them:
///  nothing here compares the number with a bound of the control's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SENTENCE_THE_PRODUCT_PRINTS: string = "Nothing has answered at the commit service's address ...";
/// ```
const THE_SENTENCE_THE_PRODUCT_PRINTS: &str = "Nothing has answered at the commit service's address for this worktree (/run/user/1000/monochromatic-git-policy-cli/one-worktree.sock) for 10 seconds, so this commit was not made: the request was never sent, and nothing of it can land later by itself. Your staged changes and your working files are as they were. Nothing in the repository changed.";

/// What:
///  The address the sentence names,
///  which is the socket a worktree's service answers at.
/// Why:
///  The first unit control reads that very sentence and compares the address it read with this one,
///  so a reader that answered without reading the sentence fails there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ADDRESS_THE_SENTENCE_NAMES: string = "/run/user/1000/monochromatic-git-policy-cli/one-worktree.sock";
/// ```
const THE_ADDRESS_THE_SENTENCE_NAMES: &str =
    "/run/user/1000/monochromatic-git-policy-cli/one-worktree.sock";

/// What:
///  The socket path of another worktree,
///  which is the address the second unit control puts into the same sentence.
/// Why:
///  The reader's decision is the sentence's shape and never one worktree's address,
///  and this is the address that proves it:
///  the sentence is read the same way with another one in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ADDRESS_OF_ANOTHER_WORKTREE: string = "/run/user/1000/monochromatic-git-policy-cli/another-worktree.sock";
/// ```
const THE_ADDRESS_OF_ANOTHER_WORKTREE: &str =
    "/run/user/1000/monochromatic-git-policy-cli/another-worktree.sock";

/// What:
///  How the sentence begins
///  that the product prints when its start wait ran out at an address that greeted nothing.
/// Why:
///  The reader finds the sentence by its own words and by no other part of the answer,
///  and `nothing_answered` writes them
///  (`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/service_messages_of_a_service_that_stopped.rs:65`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SENTENCE_BEFORE_THE_ADDRESS: string = "Nothing has answered at the commit service's address for this worktree (";
/// ```
const THE_SENTENCE_BEFORE_THE_ADDRESS: &str =
    "Nothing has answered at the commit service's address for this worktree (";

/// What:
///  What the product writes between the address and the number of whole seconds it waited.
/// Why:
///  This is where the address ends,
///  so the reader can take the address out of the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SENTENCE_BEFORE_THE_SECONDS: string = ") for ";
/// ```
const THE_SENTENCE_BEFORE_THE_SECONDS: &str = ") for ";

/// What:
///  What the product writes after the number of whole seconds,
///  to the end of its own sentence.
/// Why:
///  The reader takes the seconds from before these words and stops when they are absent,
///  so another sentence that begins the same way is not read as this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SENTENCE_AFTER_THE_SECONDS: string = " seconds, so this commit was not made: ...";
/// ```
const THE_SENTENCE_AFTER_THE_SECONDS: &str = " seconds, so this commit was not made: the request was never sent, and nothing of it can land later by itself.";

/// What:
///  Which of the product's own answers one commit gave.
/// Why:
///  An answer read as the state it is lets a failure say whether the product's start wait ran out
///  or the commit met something else,
///  without a reader having to guess from the prose,
///  and the control still fails on any answer but a landing.
///  Success is one of the two states,
///  and the sentence that names the address and the number of seconds is the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheFirstAttemptAnswered(answered: Observed): WhatTheFirstAttemptAnswered
/// ```
fn what_the_first_attempt_answered(answered: &Observed) -> WhatTheFirstAttemptAnswered {
    // What: `answered.code == Some(0)` asks whether the command's exit status is zero.
    //       `Some(0)` is the present arm of `Option`, holding `0`, and `Option<number>` is TS's `number | undefined`.
    // Why:  a commit the product landed ends with status zero, which is the first of the two states this control reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answered.code === 0) return { kind: 'landed' };
    // ```
    if answered.code == Some(0) {
        // What: `return ...::Landed` hands back the success arm of the enum, which TS writes as a tagged union's member.
        // Why:  a landed commit is read as nothing else, whatever its output holds.
        return WhatTheFirstAttemptAnswered::Landed;
    }
    // What: the answer as text. `std::str::from_utf8` reads bytes as UTF-8 and answers an error for bytes that are not;
    //       `let Ok(text) = ... else { ... }` ends the function here when it answers that error,
    //       and `.as_slice()` lends the vector's bytes without copying them.
    // Why:  the sentence is text the product wrote, and the reader reads text only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string | undefined = decodeUtf8(answered.stderr);
    // if (text === undefined) return { kind: 'something-else' };
    // ```
    let Ok(text) = std::str::from_utf8(answered.stderr.as_slice()) else {
        return WhatTheFirstAttemptAnswered::SomethingElse;
    };
    // What: where the sentence begins, as a byte offset. `find` answers `Some(offset)` for the first place the text occurs
    //       and `None` where it occurs nowhere, and `let Some(...) = ... else` ends the function at `None`.
    // Why:  an answer without that opening is no state of the product this control reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beginsAt: number | undefined = text.indexOf(THE_SENTENCE_BEFORE_THE_ADDRESS);
    // if (beginsAt === undefined) return { kind: 'something-else' };
    // ```
    let Some(begins_at) = text.find(THE_SENTENCE_BEFORE_THE_ADDRESS) else {
        return WhatTheFirstAttemptAnswered::SomethingElse;
    };
    // What: the text after the opening. `&text[from..]` is a slice sharing the same bytes and copying nothing,
    //       and the sum adds the opening's own length so the slice starts where the address starts.
    // Why:  the address and the seconds stand after the opening and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterTheOpening: string = text.slice(beginsAt + THE_SENTENCE_BEFORE_THE_ADDRESS.length);
    // ```
    let after_the_opening: &str = &text[begins_at + THE_SENTENCE_BEFORE_THE_ADDRESS.len()..];
    // What: where the address ends in that slice.
    // Why:  the product writes `) for ` between the address and the number, and nothing else does.
    let Some(address_ends) = after_the_opening.find(THE_SENTENCE_BEFORE_THE_SECONDS) else {
        return WhatTheFirstAttemptAnswered::SomethingElse;
    };
    // What: the address the sentence names, as the slice from the start of `after_the_opening` up to where it ends.
    // Why:  this is the value a control compares with the address it holds, which proves the sentence was read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address: string = afterTheOpening.slice(0, addressEnds);
    // ```
    let address: &str = &after_the_opening[..address_ends];
    // What: the text after the address, from past `) for ` to the end of the slice.
    // Why:  the number of seconds opens it, and the rest of the sentence follows the number.
    let after_the_address: &str =
        &after_the_opening[address_ends + THE_SENTENCE_BEFORE_THE_SECONDS.len()..];
    // What: where the number of seconds ends, which is where the rest of the sentence begins.
    // Why:  the words after that number say this commit was not made,
    //       so they are what tells this sentence from another that happens to start the same way.
    let Some(seconds_end) = after_the_address.find(THE_SENTENCE_AFTER_THE_SECONDS) else {
        return WhatTheFirstAttemptAnswered::SomethingElse;
    };
    // What: the number of whole seconds the product says it waited, as a slice.
    // Why:  the sentence's own number is read here, so the whole sentence is accounted for and no fixed number is typed.
    let seconds: &str = &after_the_address[..seconds_end];
    // What: whether the two parts the sentence must hold are there: a non-empty address and a non-empty run of ASCII
    //       digits. `.is_empty()` answers whether a slice holds no byte, and `.chars().all(...)` walks the characters
    //       asking each whether it is a digit, which answers true for an empty run.
    // Why:  a sentence that names no address or no number is not the product's sentence about a wait that ran out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = [...seconds].every((character) => character >= '0' && character <= '9');
    // if (address === '' || seconds === '' || !digits) return { kind: 'something-else' };
    // ```
    if address.is_empty()
        || seconds.is_empty()
        || !seconds
            .chars()
            .all(|character| return character.is_ascii_digit())
    {
        return WhatTheFirstAttemptAnswered::SomethingElse;
    }
    // What: the state, with the address copied out of the sentence. `String::from` copies a `&str` into the owned
    //       `String` whose borrowed sibling is that `&str`.
    // Why:  the arm outlives this function's borrowing of the answer, so the address must be owned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'nothing-answered', address };
    // ```
    return WhatTheFirstAttemptAnswered::NothingAnswered {
        address: String::from(address),
    };
}

/// What:
///  The state between two releases a toolchain update leaves,
///  and one commit made in it.
/// Why:
///  A commit that is refused there is the defect this control is for,
///  and the wrapper's rule is that a commit never fails,
///  so this control asks one commit to land and reads what served it.
///  One order that gives the product's answer that its start wait ran out was reproduced by a plant:
///  a service bound and ready whose runtime is still being built,
///  its connections unanswered.
///  The five kept reds' own order is not measured,
///  and no kept log of them shows that service at all.
///  So a failure here names what each side did and never which side stalled,
///  and a commit that does not land fails the control.
#[test]
fn a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere() {
    let (fixture, repo, runtime): (Fixture, PathBuf, PathBuf) =
        prepared("program-link-of-a-leftover-unit");
    let instance: String = instance_of(repo.join(".git").as_path());
    // The two files of the release whose units the manager still holds, in the folder it reads them from.
    let units: PathBuf = runtime.join("systemd").join("user");
    std::fs::create_dir_all(units.as_path()).expect("the unit directory");
    assert_eq!(
        format!("{}@.socket", SERVICE_UNIT.current),
        THE_SOCKET_UNIT_FILE,
        "the names this control writes are the names the record's `systemctl --user cat` printed"
    );
    std::fs::write(units.join(THE_SOCKET_UNIT_FILE), THE_SOCKET_UNIT_TEXT)
        .expect("the socket unit");
    let link: PathBuf = program_link(runtime.as_path());
    let service: String = THE_SERVICE_UNIT_TEXT.replace(
        "/run/user/1000/monochromatic-git-policy-cli-bin",
        link.to_str().expect("the link is text"),
    );
    std::fs::write(units.join(THE_SERVICE_UNIT_FILE), service).expect("the service unit");
    // The link a toolchain update leaves behind: it names the release folder that update deleted.
    std::os::unix::fs::symlink(
        fixture
            .root
            .join("releases")
            .join("0.6.1-alpha.61")
            .join("monochromatic-git-policy-cli"),
        link.as_path(),
    )
    .expect("the link the update left dangling");
    let state: PathBuf = fixture.root.join("state");
    std::fs::create_dir_all(state.as_path()).expect("the state folder");
    // The folder a socket unit's `DirectoryMode=` leaves behind, which the manager's socket lives in.
    let sockets: PathBuf = runtime.join(SOCKET_DIRECTORY);
    std::fs::create_dir_all(sockets.as_path()).expect("the socket folder");
    std::fs::set_permissions(sockets.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("a socket folder of the account's own");
    let address: PathBuf = socket_path(runtime.as_path(), instance.as_str());
    let record: PathBuf = fixture.root.join("the-managers-record.txt");
    let stop: AtomicBool = AtomicBool::new(false);
    // What: the service's own standard error, kept in a file beside the fixture and copied to this test's stream, and the
    //       event that says the copy of it has ended.
    // Why:  the service's lines say when it started and when it was ready, which is what a failure carries,
    //       and a panic would lose them with the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { writer, copyEnded } = keptStderrPipe(fixture.root);
    // ```
    let (service_stream, copy_ended): (std::os::fd::OwnedFd, std::sync::mpsc::Receiver<()>) =
        kept_stderr_pipe(fixture.root.as_path()).expect("a pipe for the service's log");
    // What: the one commit and the length it took, taken around that one call. `Duration` is a length of time and
    //       `Instant` is a moment of the monotonic clock.
    // Why:  the control makes one attempt and reads it; the answer's words and its length are what a failure carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, firstTook] = threadScope(() => { startTheStandIn(); const started = now(); const first = aCommit(); return [first, since(started)]; });
    // ```
    let (first, first_took): (Observed, Duration) = std::thread::scope(|scope| {
        scope.spawn(|| {
            stand_in_for_the_unit(
                units.join(THE_SERVICE_UNIT_FILE).as_path(),
                record.as_path(),
                address.as_path(),
                fixture.root.as_path(),
                runtime.as_path(),
                state.as_path(),
                instance.as_str(),
                &stop,
                service_stream,
            );
        });
        let _ends_the_stand_in = EndsTheStandInOnDrop(&stop);
        let started: Instant = Instant::now();
        let mut command: Command = wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--message=subject", "--", "a.txt"],
        );
        command
            .env("XDG_RUNTIME_DIR", runtime.as_path())
            .env("XDG_STATE_HOME", state.as_path());
        let first: Observed = observe(&mut command, b"");
        return (first, started.elapsed());
    });
    // What: the wait for the copy of the service's stream to end, which is what says the file holds all the service wrote.
    // Why:  the service ends with the stand-in's group, and its words are read after that and never raced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copied = await waitFor(copyEnded, PATIENCE);
    // ```
    let _copy_ended: Result<(), std::sync::mpsc::RecvTimeoutError> =
        copy_ended.recv_timeout(PATIENCE);
    let said: String = service_log(fixture.root.as_path());
    let told: String = std::fs::read_to_string(record.as_path()).unwrap_or_default();
    let first_stderr: String = String::from_utf8_lossy(first.stderr.as_slice()).into_owned();
    // What: which of the product's answers this attempt came to, read from the answer itself.
    // Why:  a failure that prints the state it met says whether the product's start wait ran out
    //       or the commit met something else, without a reader having to guess from the prose.
    let answered: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&first);
    // What: what the command's own timing record says the client did to reach the service.
    // Why:  the connections the client made, and how many of them greeted nothing, are what tells a silent address from one
    //       that was never dialled again.
    let reached: String = the_reach_the_record_states(repo.as_path());
    assert_eq!(
        first.code,
        Some(0),
        "a commit lands on its first attempt, and this one came to {:?} after {:.3} s, meeting {answered:?}. \
         The client said:\n{first_stderr}\n{said}the stand-in manager recorded:\n{told}\n{reached}",
        first.code,
        first_took.as_secs_f64()
    );
    assert!(
        !told.contains("203/EXEC"),
        "the unit's program was there, so no start of it failed: {told}"
    );
    assert_eq!(
        told.lines()
            .filter(|line| return line.starts_with("started "))
            .count(),
        1,
        "the manager started the program the unit's link names, once: {told}"
    );
    assert_eq!(
        subject(&fixture, repo.as_path()),
        "subject",
        "the commit the wrapper made is the one HEAD names"
    );
    // What: The program the link names, and the program this fixture's `git` runs, are one file.
    // Why:  the fixture's wrapper is a hard link of this build's executable,
    //       so this names the release that is running without trusting the build folder's path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(realpathSync(link)).toBe(realpathSync(join(fixture.root, 'bin/git')));
    // ```
    assert_eq!(
        std::fs::canonicalize(link.as_path()).expect("the link leads to a program now"),
        std::fs::canonicalize(fixture.root.join("bin").join("git"))
            .expect("the wrapper this fixture runs is there"),
        "the link names the program this fixture runs, which is what a unit's ExecStart= starts"
    );
    finish(&fixture, runtime.as_path());
}

/// What:
///  The sentence the product prints when its start wait runs out is read as that wait's end,
///  with the address that sentence names.
/// Why:
///  The control above fails when a commit does not land,
///  and its failure says which state the answer came to:
///  this reading is that sentence,
///  and this control feeds it the product's own words without a run of the executable.
#[test]
fn the_sentence_the_product_prints_is_read_as_the_start_waits_end() {
    // What: one observed command, built by hand: the exit status the product answers a commit it did not make with,
    //       no standard output, and the product's sentence on standard error.
    //       `Some(1)` is the present arm of `Option` holding `1`; `Vec::new()` is an empty growable byte array;
    //       `.as_bytes()` lends the sentence's bytes and `.to_vec()` copies them into an owned `Vec<u8>`.
    // Why:  the reader takes the answer it is given, so the control states the answer a real run gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = { code: 1, stdout: new Uint8Array(), stderr: new TextEncoder().encode(THE_SENTENCE_THE_PRODUCT_PRINTS) };
    // ```
    let answered: Observed = Observed {
        code: Some(1),
        stdout: Vec::new(),
        stderr: THE_SENTENCE_THE_PRODUCT_PRINTS.as_bytes().to_vec(),
    };
    // What: what the reader answered, and the state this control expects of that sentence.
    // Why:  naming the expected arm is what makes a reader that forgot the sentence fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(whatTheFirstAttemptAnswered(answered)).toEqual({ kind: 'nothing-answered', address: THE_ADDRESS_THE_SENTENCE_NAMES });
    // ```
    let read: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&answered);
    assert_eq!(
        read,
        WhatTheFirstAttemptAnswered::NothingAnswered {
            address: THE_ADDRESS_THE_SENTENCE_NAMES.to_owned(),
        },
        "the sentence a real run met is the product's start wait ending, and it names the address it waited at: {read:?}"
    );
}

/// What:
///  The same sentence with another worktree's address in it is read the same way,
///  and the control reads that address out of the sentence.
/// Why:
///  The reader decides on the sentence's shape and never on one worktree's path,
///  so a run in another worktree meets the same reading.
#[test]
fn the_same_sentence_with_another_worktrees_address_is_read_the_same_way() {
    // What: the product's sentence with the other worktree's address in place of this control's made-up one,
    //       built by `.replace`, which returns a new owned `String`.
    // Why:  the two sentences differ in nothing but that path, which is what this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anotherWorktree = THE_SENTENCE_THE_PRODUCT_PRINTS.replace(THE_ADDRESS_THE_SENTENCE_NAMES, THE_ADDRESS_OF_ANOTHER_WORKTREE);
    // ```
    let another_worktree: String = THE_SENTENCE_THE_PRODUCT_PRINTS.replace(
        THE_ADDRESS_THE_SENTENCE_NAMES,
        THE_ADDRESS_OF_ANOTHER_WORKTREE,
    );
    // What: the same observed command as the first control, holding that sentence instead.
    // Why:  nothing but the address moved, so the answer is the same state.
    let answered: Observed = Observed {
        code: Some(1),
        stdout: Vec::new(),
        stderr: another_worktree.as_bytes().to_vec(),
    };
    // What: what the reader answered for that sentence.
    // Why:  the address it names must be the one this sentence holds, or the reader matched something else.
    let read: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&answered);
    assert_eq!(
        read,
        WhatTheFirstAttemptAnswered::NothingAnswered {
            address: THE_ADDRESS_OF_ANOTHER_WORKTREE.to_owned(),
        },
        "the state is the sentence's and not one worktree's address: {another_worktree}"
    );
}

/// What:
///  A commit that landed is not read as the start wait's end.
/// Why:
///  The reader must not treat every answer as the rare one:
///  the ordinary answer of every whole run is success,
///  and it stays success.
#[test]
fn a_commit_that_landed_is_not_read_as_the_start_waits_end() {
    // What: one observed command whose exit status is zero and whose two streams are empty.
    // Why:  that is the answer of a commit that landed, and it is the answer this control expects to stay success.
    let answered: Observed = Observed {
        code: Some(0),
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    // What: what the reader answered for a commit that landed.
    // Why:  reading this as the start wait's end would name the wrong state in the control's failure.
    let read: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&answered);
    assert_eq!(
        read,
        WhatTheFirstAttemptAnswered::Landed,
        "a commit that landed is the first of the two states"
    );
}
