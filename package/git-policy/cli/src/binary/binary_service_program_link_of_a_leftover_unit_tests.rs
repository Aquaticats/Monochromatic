//! What:
//!  The state a toolchain update leaves on a machine between two releases of this wrapper:
//!  the manager still holds the commit service's units an earlier release wrote,
//!  their `ExecStart=` names the per-user program link,
//!  and that link names a release folder the update deleted.
//!  A commit runs,
//!  and where the product's own start wait ran out before that commit was served,
//!  the same commit runs once more,
//!  which the product's own advice says is safe.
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
//!  served by the program the unit's link leads to,
//!  and where the product's own start wait ended that attempt,
//!  the second attempt lands.
//!  A stand-in plays the manager,
//!  because a control may start no service manager
//!  (`AGENTS.md` rule `MHX`) and the machine that runs these controls has none to give a throwaway unit to:
//!  it holds the worktree's address,
//!  and it starts the program the unit's `ExecStart=` names on a connection,
//!  as a socket-activated manager does.
//!  The one way it differs from systemd is named where it is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const first = observe(wrappedCommit(fixture, repo, ['commit', '--message=subject', '--', 'a.txt']));
//! const again = isTheStartWaitsEnd(first) ? observe(wrappedCommit(fixture, repo, [...])) : undefined;
//! expect((again ?? first).code).toBe(0);
//! ```

use super::binary_support_an_edited_repository_with_a_short_runtime_directory::{
    finish,
    prepared,
    subject,
};
use super::commit::wrapped_commit;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::{
    journal_nobody_listens_at,
    the_stream_a_fixture_service_writes_to,
};
use crate::support_observation::{
    Observed,
    observe,
};
use crate::test_process_owner::spawn_owned;
use git_policy_cli::foundation::wrapper_names_old_and_new::SERVICE_UNIT;
use git_policy_cli::service::service_instance::{
    SOCKET_DIRECTORY,
    instance_of,
    program_link,
    socket_path,
};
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startTheUnitsProgram = (program, words, address, home, runtime, state) => spawnOwned(child(program, [...words, '--path', address], { env, stdio: 'null' }));
/// ```
fn start_the_units_program(
    program: &Path,
    words: &[String],
    address: &Path,
    home: &Path,
    runtime: &Path,
    state: &Path,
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
        .env("GIT_CONFIG_GLOBAL", "/nonexistent-global-config")
        .env(
            git_policy_cli::service::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            journal_nobody_listens_at(),
        )
        .env_remove(git_policy_cli::service::journald_native_the_sink::STREAM_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(the_stream_a_fixture_service_writes_to())
        .current_dir(home);
    return spawn_owned(&mut command);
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standIn(unit, record, address, ...) { const listener = bind(address); while (!stop) { const c = accept(listener); try { spawnOwned(unitProgram); return; } catch (e) { append(record, 'status=203/EXEC'); if (++failures === 5) { append(record, 'start-limit-hit'); return; } } } }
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
) {
    let (program, words) = the_units_program(unit, instance, state);
    let listener: UnixListener =
        UnixListener::bind(address).expect("the stand-in holds the worktree's address");
    listener
        .set_nonblocking(true)
        .expect("the stand-in asks its address without waiting");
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
                match start_the_units_program(&program, &words, address, home, runtime, state) {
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
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(A_LOOK_EVERY);
            }
            Err(_refused) => return,
        }
    }
    // The program holds the address now, so the listener goes: nothing else may hold it.
    drop(listener);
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
///  One commit through this fixture's wrapper,
///  in the short runtime directory the control made and the state folder the stand-in's unit names.
/// Why:
///  The control makes that commit a second time when the first attempt spent the product's start wait,
///  and two copies of these lines would drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommit(fixture: Fixture, repo: Path, runtime: Path, state: Path): Observed
/// ```
fn a_commit(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    state: &Path,
) -> Observed {
    // What: the wrapper's own command for one commit of `a.txt`, under the commit bound the helpers state.
    // Why:  the wrapper is the program under test here, and the bound is the control's own patience.
    let mut command: Command = wrapped_commit(
        fixture,
        repo,
        &["commit", "--message=subject", "--", "a.txt"],
    );
    // What: the runtime directory the wrapper looks for a service in, and the state folder the unit's `%S` names.
    // Why:  both make the wrapper reach the address the stand-in holds, which is the state this control is about.
    command
        .env("XDG_RUNTIME_DIR", runtime)
        .env("XDG_STATE_HOME", state);
    // What: `observe` runs the command under its own bound and answers its status and both streams.
    // Why:  the answer's words are what the control reads, so nothing of either stream is dropped.
    return observe(&mut command, b"");
}

/// What:
///  What one commit's answer came to,
///  in the two states the product itself tells apart:
///  the commit landed,
///  or the product waited its whole start wait at an address that greeted nothing.
///  A third arm holds every other answer,
///  which is neither of those two.
/// Why:
///  The product answers the second state in its own words and adds its own advice to run the commit again,
///  so a control that reads which state it met reads the product's answer and not a failure of it.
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
    ///  the control reads that answer as the product's own words and not as a failed assertion,
    ///  and keeps the address so it can compare the one the sentence named with the one its fixture holds.
    NothingAnswered {
        /// What:
        ///  The address the product's sentence names,
        ///  copied out of that sentence.
        /// Why:
        ///  a control compares the address it read with the one its fixture holds,
        ///  which proves the sentence was read.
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
///  The sentence the product printed when its start wait ran out,
///  copied from the red run of 2026-12-08 at commit `81945fcb44`
///  (a whole run of the executable's target,
///  1,562 tests,
///  this one 10.622 s),
///  with that run's own worktree address in it.
/// Why:
///  The reader below must read the sentence a real run met and not one written to fit it:
///  `nothing_answered` builds that sentence
///  (`src/landing/service_messages_of_a_service_that_stopped.rs:65`),
///  whose format holds these words exactly,
///  and the seconds in it are the bound that run's product held.
///  Nothing here makes the reader depend on that number:
///  any number of whole seconds reads the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_START_WAITS_SENTENCE_A_REAL_RUN_MET: string = "Nothing has answered at the commit service's address ...";
/// ```
const THE_START_WAITS_SENTENCE_A_REAL_RUN_MET: &str = "Nothing has answered at the commit service's address for this worktree (/home/ubuntu/temp/agent/rn-3157690-0/monochromatic-git-policy-cli/06816f42d6f7f94720597dc83782ff07.sock) for 10 seconds, so this commit was not made: the request was never sent, and nothing of it can land later by itself. Your staged changes and your working files are as they were. Nothing in the repository changed.";

/// What:
///  The address the sentence a real run met names,
///  which is that run's socket path for its worktree.
/// Why:
///  The first unit control reads that very sentence and compares the address it read with this one,
///  so a reader that answered without reading the sentence fails there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ADDRESS_A_REAL_RUN_NAMED: string = "/home/ubuntu/temp/agent/rn-3157690-0/monochromatic-git-policy-cli/06816f42d6f7f94720597dc83782ff07.sock";
/// ```
const THE_ADDRESS_A_REAL_RUN_NAMED: &str = "/home/ubuntu/temp/agent/rn-3157690-0/monochromatic-git-policy-cli/06816f42d6f7f94720597dc83782ff07.sock";

/// What:
///  The socket path another worktree of another red run of that day held,
///  which is the address the second unit control puts into the same sentence.
/// Why:
///  The control's decision is the sentence's shape and never one worktree's address,
///  and this is the address that proves it:
///  the sentence is read the same way with another one in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ADDRESS_OF_ANOTHER_WORKTREE: string = "/home/ubuntu/temp/agent/rn-1388013-0/monochromatic-git-policy-cli/f1df7d575e2cf4aed2af4fe64475a0d3.sock";
/// ```
const THE_ADDRESS_OF_ANOTHER_WORKTREE: &str = "/home/ubuntu/temp/agent/rn-1388013-0/monochromatic-git-policy-cli/f1df7d575e2cf4aed2af4fe64475a0d3.sock";

/// What:
///  How the sentence begins
///  that the product prints when its start wait ran out at an address that greeted nothing.
/// Why:
///  The reader finds the sentence by its own words and by no other part of the answer,
///  and `nothing_answered` writes them
///  (`src/landing/service_messages_of_a_service_that_stopped.rs:65`).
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
///  A whole run under load can meet the product's own answer that its start wait ended with nothing answering,
///  and an answer read as the state it is keeps that run from failing on the product's true words.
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
///  and the commits made in it.
/// Why:
///  A commit that is refused there is the defect this control is for,
///  and the wrapper's rule is that a commit never fails,
///  so this control asks one commit to land and reads what served it.
///  A whole run under load meets the product's own answer instead now and then:
///  its start wait ran out at the address before the service it started greeted,
///  and then the control makes the same commit once more,
///  because the product's own third step says that is safe,
///  and asks that second attempt to land.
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
    // What: the first commit, how long it took, the state its answer came to, and the commit made again when that state
    //       was the spent start wait. `Duration` is a length of time and `Instant` is a moment of the monotonic clock.
    // Why:  the second attempt is a fact the control reads and not an assumption,
    //       and both attempts must be over before the stand-in's thread ends, so all four leave the scope together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, firstTook, answered, again] = threadScope(() => { startTheStandIn(); const first = aCommit(); const took = since(t0); const answered = whatTheFirstAttemptAnswered(first); const again = answered.kind === 'nothing-answered' ? aCommit() : undefined; return [first, took, answered, again]; });
    // ```
    let (first, first_took, answered, again): (
        Observed,
        Duration,
        WhatTheFirstAttemptAnswered,
        Option<Observed>,
    ) = std::thread::scope(|scope| {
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
            );
        });
        let _ends_the_stand_in = EndsTheStandInOnDrop(&stop);
        // What: the moment the first commit starts and the length it took, taken around that one call.
        // Why:  the control says what it measured, and never how long the product's bound ought to be.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = now(); const first = aCommit(...); const firstTook = since(started);
        // ```
        let started: Instant = Instant::now();
        let first: Observed =
            a_commit(&fixture, repo.as_path(), runtime.as_path(), state.as_path());
        let first_took: Duration = started.elapsed();
        // What: what the first attempt answered, read once, and the commit made again when that answer is the product's
        //       spent start wait.
        // Why:  the product's own third step says running the same commit again is safe,
        //       so the control makes that attempt while the stand-in still holds the address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answered = whatTheFirstAttemptAnswered(first);
        // const again = answered.kind === 'nothing-answered' ? aCommit(...) : undefined;
        // ```
        let answered: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&first);
        let again: Option<Observed> = match answered {
            WhatTheFirstAttemptAnswered::NothingAnswered {
                ..
            } => {
                let second: Observed =
                    a_commit(&fixture, repo.as_path(), runtime.as_path(), state.as_path());
                Some(second)
            }
            WhatTheFirstAttemptAnswered::Landed | WhatTheFirstAttemptAnswered::SomethingElse => {
                None
            }
        };
        return (first, first_took, answered, again);
    });
    let told: String = std::fs::read_to_string(record.as_path()).unwrap_or_default();
    let first_stderr: String = String::from_utf8_lossy(first.stderr.as_slice()).into_owned();
    // What: which of the product's two answers the first attempt gave, with the commit made again when it was the
    //       second of them.
    // Why:  the state the product's words name is read as that state and not as a failed assertion,
    //       the state success is read as it always was,
    //       and any other answer fails here with its own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (answered.kind) { case 'nothing-answered': assertSecondAttemptLanded(); break; case 'landed': assertFirstLanded(); break; default: assertFirstLanded(); }
    // ```
    match (answered, again) {
        (
            WhatTheFirstAttemptAnswered::NothingAnswered {
                address: named,
            },
            Some(second),
        ) => {
            // What: whether the address the sentence names is the one this control's stand-in held.
            // Why:  a sentence about another worktree's address is no answer about the state this control made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assertEquals(named, address.toString());
            // ```
            assert_eq!(
                named,
                address
                    .to_str()
                    .expect("the address the stand-in holds is text"),
                "the sentence names this worktree's own address, which is the one the stand-in held"
            );
            // What: the second attempt's answer, which is the commit the control's claim rests on once the first
            //       attempt spent the product's start wait.
            // Why:  a first attempt the product refused with its own true words leaves the commit unmade and the
            //       working files as they were, and it is the second attempt that must land.
            let second_stderr: String =
                String::from_utf8_lossy(second.stderr.as_slice()).into_owned();
            assert_eq!(
                second.code,
                Some(0),
                "the first attempt spent the product's own start wait at {named}: the control measured {:.3} s, and the \
                 product's own words say the request was never sent and nothing changed, and that running the same commit \
                 again is safe. The second attempt came to {:?}: {second_stderr}\nthe stand-in manager recorded:\n{told}",
                first_took.as_secs_f64(),
                second.code
            );
        }
        (WhatTheFirstAttemptAnswered::Landed, _) => {
            assert_eq!(
                first.code,
                Some(0),
                "a commit lands on its first attempt, and this one came to {:?}: {first_stderr}\nthe stand-in manager recorded:\n{told}",
                first.code
            );
        }
        (_, _) => {
            assert_eq!(
                first.code,
                Some(0),
                "the first attempt came to an answer this control reads as neither of the product's two states: {first_stderr}\nthe stand-in manager recorded:\n{told}"
            );
        }
    }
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
///  The sentence the product prints when its start wait ran out is read as that wait's end,
///  with the address that sentence names.
/// Why:
///  A whole run of the executable meets that sentence under load,
///  and the control above must read it as the product's answer rather than as a failed assertion.
///  This control is that decision without a run:
///  it feeds the reader the sentence a real run met.
#[test]
fn the_sentence_a_real_run_met_is_read_as_the_start_waits_end() {
    // What: one observed command, built by hand: the exit status the red runs answered with,
    //       no standard output, and the product's sentence on standard error.
    //       `Some(1)` is the present arm of `Option` holding `1`; `Vec::new()` is an empty growable byte array;
    //       `.as_bytes()` lends the sentence's bytes and `.to_vec()` copies them into an owned `Vec<u8>`.
    // Why:  the reader takes the answer it is given, so the control states the answer a real run gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = { code: 1, stdout: new Uint8Array(), stderr: new TextEncoder().encode(THE_START_WAITS_SENTENCE_A_REAL_RUN_MET) };
    // ```
    let answered: Observed = Observed {
        code: Some(1),
        stdout: Vec::new(),
        stderr: THE_START_WAITS_SENTENCE_A_REAL_RUN_MET.as_bytes().to_vec(),
    };
    // What: what the reader answered, and the state this control expects of that sentence.
    // Why:  naming the expected arm is what makes a reader that forgot the sentence fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(whatTheFirstAttemptAnswered(answered)).toEqual({ kind: 'nothing-answered', address: THE_ADDRESS_A_REAL_RUN_NAMED });
    // ```
    let read: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&answered);
    assert_eq!(
        read,
        WhatTheFirstAttemptAnswered::NothingAnswered {
            address: THE_ADDRESS_A_REAL_RUN_NAMED.to_owned(),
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
    // What: the captured sentence with the other worktree's address in place of the captured one,
    //       built by `.replace`, which returns a new owned `String`.
    // Why:  the two sentences differ in nothing but that path, which is what this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anotherWorktree = THE_START_WAITS_SENTENCE_A_REAL_RUN_MET.replace(THE_ADDRESS_A_REAL_RUN_NAMED, THE_ADDRESS_OF_ANOTHER_WORKTREE);
    // ```
    let another_worktree: String = THE_START_WAITS_SENTENCE_A_REAL_RUN_MET.replace(
        THE_ADDRESS_A_REAL_RUN_NAMED,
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
    // Why:  reading this as the start wait's end would make the control above run a second commit for nothing.
    let read: WhatTheFirstAttemptAnswered = what_the_first_attempt_answered(&answered);
    assert_eq!(
        read,
        WhatTheFirstAttemptAnswered::Landed,
        "a commit that landed is the first of the two states"
    );
}
