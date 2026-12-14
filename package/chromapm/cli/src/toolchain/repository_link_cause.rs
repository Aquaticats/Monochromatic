//! What:
//! Whether a path under the repository is unreachable because the repository's link to the 860 drive dangles,
//! and the plain message that says so,
//! by asking the installed repository link check (`package/repository-link/check`) once,
//! on a failure path only.
//! Why:
//! After the repository moves to the 860 drive its old path is a link to the copy there.
//! An unreadable lock file or a launcher folder that cannot be made then has one common cause the person can act on
//! (unlock the drive),
//! and the check already words it.
//! The launcher stays fast:
//! nothing here runs unless a read or a write already failed,
//! or an install is about to write under the link,
//! and with no identity file (`~/.config/monochromatic-dev/repository-link.json`) nothing starts.
//! The check program is the one installed outside the repository,
//! so it never dangles itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repository-link-cause.ts
//! export function repositoryLinkVerdict(home: string, path: string, deadlineMs: number): LinkVerdict
//! ```

/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Duration` and `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The identity file the cut-over writes,
/// below the home directory.
pub const IDENTITY_RELATIVE_PATH: &str = ".config/monochromatic-dev/repository-link.json";

/// The installed check program,
/// below the home directory:
/// outside the repository,
/// so it runs when the repository is away.
pub const CHECK_RELATIVE_PATH: &str =
    ".local/share/monochromatic-dev/repository-link/repository-link-check";

/// How long the check program may run before it is killed and the answer is that it did not answer.
/// The check waits five seconds for the drive itself (`package/repository-link/check/src/constants.ts`,
/// `DEFAULT_DEADLINE_SECONDS`),
/// and the owner's rule is "nothing should ever wait forever or indefinitely";
/// this bound is that wait plus the time to start Node,
/// and the second half is measured:
/// `node --eval ''` took 16.907 ms at the median and 24.528 ms at the slowest of 40 starts
/// (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "The figures a later round took for the limits L-9 named"),
/// so ten seconds is twice the check's own five and about six hundred times a Node start.
pub const CHECK_DEADLINE: Duration = Duration::from_secs(10);

/// The homes whose repository the check already said is usable in this process:
/// an install asks for one launcher after another,
/// and starting the check for each would cost a Node start apiece.
/// A not-ready answer is never remembered.
static KNOWN_READY: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// What:
/// How often the wait for the check program looks at it before its deadline.
/// Why:
/// Neither a measurement nor an owner decision names the ten milliseconds themselves:
/// the grain is what the check's wait was written with,
/// and what stands beside it is what the grain costs and what it costs a person,
/// both measured on 2026-11-30
/// (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "The figures a later round took for the limits L-9 named"):
/// one ask is a `waitpid` with `WNOHANG`,
/// measured at 0.45 to 0.56 microseconds an ask over three samples of 2,000 asks,
/// so ten milliseconds is about a hundred asks a second and 0.05 ms of this process's own CPU per second of waiting;
/// and a pause of ten milliseconds really took 10.055 ms at the median and 10.064 ms at the slowest of 100,
/// so the check's 10 s deadline is acted on within a thousandth of itself,
/// a hundredth of a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_POLL = 10; // ms
/// ```
const CHECK_POLL: Duration = Duration::from_millis(10);

/// What:
/// How long the wait keeps asking whether the check program it stopped has gone,
/// before it stops asking and answers that the check did not answer.
/// Why:
/// A stop is a request and not a fact:
/// a program inside an uninterruptible call the kernel put it in acts on `SIGKILL` only when that call returns (`signal(7)`,
/// section "Execution of signal handlers",
/// and `proc_pid_stat(5)` field 3,
/// `D`,
/// "Waiting in uninterruptible disk sleep"),
/// and a wait for its status has no bound of its own (`wait(2)` takes no timeout).
/// The check's own deadline is on a path the check takes when the drive it asks about may be away,
/// which is exactly the state that can hold the program,
/// so a wait for the program itself after the deadline would be the silence the deadline exists to end.
/// Where the figure comes from:
/// it is `THE_BOUND_ON_ENDING_A_PROGRAM`,
/// the runner's bound on the same wait after the same kind of stop,
/// and the sentence under it cites two measurements of this machine's.
/// The first is of the program this wait really holds,
/// the installed check itself,
/// stopped the way this module stops it (`child.kill()`,
/// then the system asked whether it has gone):
/// 2,226 stops of it,
/// measured on 2026-12-01,
/// took 0.2768 ms at the median and 26.1044 ms at the slowest,
/// and two of them were in an uninterruptible wait when they were stopped,
/// one of which took 17.5065 ms;
/// the same harness stopped `sleep` stand-ins 2,900 times beside them,
/// at 0.1552 ms at the median and 1.6462 ms at the slowest.
/// The shipped loop's own figure,
/// asked at the `CHECK_POLL` below,
/// was 10.0853 ms at the median and 12.9341 ms at the slowest of 2,232 stops,
/// and it never spent the bound.
/// The second measurement is of the stand-ins alone,
/// 1,200 stops on 2026-11-30 at 0.1830 ms and 0.1903 ms at the medians
/// and 4.5965 ms and 5.8619 ms at the slowest.
/// The count of stops,
/// the fixture they were taken in,
/// the harness that took them and the commands are in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "The stop of the check program itself,
/// 2,226 stops".
/// What it gives up,
/// and what no bound can do:
/// a stop the kernel answers after 300 ms is reported as unanswered,
/// and a check the kernel is holding in a call that never returns does not end in any bound;
/// this is the point at which this check stops asking,
/// and the sentence says the program may still be there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOUND_ON_ENDING_THE_CHECK = 300; // ms, the runner's own bound on the same wait
/// ```
const THE_BOUND_ON_ENDING_THE_CHECK: Duration = super::runner::THE_BOUND_ON_ENDING_A_PROGRAM;

/// What:
/// What asking the repository link check came to.
/// Why:
/// A caller prints the message of `NotReady`,
/// and goes on for every other answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkVerdict = { kind: 'not-configured' | 'ready' } | { kind: 'not-ready'; message: string } | { kind: 'check-unavailable'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkVerdict {
    /// There is no identity file,
    /// or the path is not under the repository:
    /// nothing was asked.
    NotConfigured,
    /// The check says the repository is usable.
    Ready,
    /// The check says it is not,
    /// or did not answer in time;
    /// this is its plain message.
    NotReady {
        /// The plain message.
        message: String,
    },
    /// The check program could not be started;
    /// this says why.
    CheckUnavailable {
        /// Why the program could not be started.
        why: String,
    },
}

/// The text of one field of the identity file,
/// empty when the file or the field is missing or not text.
fn identity_field(
    home: &Path,
    field: &str,
) -> String {
    let Ok(text) = std::fs::read_to_string(home.join(IDENTITY_RELATIVE_PATH)) else {
        return String::new();
    };
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) else {
        return String::new();
    };
    return match parsed.get(field) {
        Some(serde_json::Value::String(value)) => value.clone(),
        _ => String::new(),
    };
}

/// The path with every link resolved as far as it exists,
/// and the part that does not exist appended with its `.` and `..` segments applied.
/// A link to a drive that is not mounted does not resolve,
/// but a path through it still lies under the repository.
fn resolved_as_far_as_it_exists(path: &Path) -> PathBuf {
    for candidate in path.ancestors() {
        let Ok(real) = std::fs::canonicalize(candidate) else {
            continue;
        };
        let Ok(rest) = path.strip_prefix(candidate) else {
            continue;
        };
        let mut resolved: PathBuf = real;
        for component in rest.components() {
            match component {
                std::path::Component::Normal(name) => resolved.push(name),
                std::path::Component::ParentDir => {
                    resolved.pop();
                }
                std::path::Component::CurDir
                | std::path::Component::RootDir
                | std::path::Component::Prefix(_) => {}
            }
        }
        return resolved;
    }
    return path.to_path_buf();
}

/// What:
/// Whether a path lies under the repository the identity file names:
/// under its link path,
/// under its approved canonical root,
/// or under either with the part that exists resolved.
/// Why:
/// A launcher folder or a lock file is under the repository only by one of its spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// underRepositoryLink(home, path)
/// ```
pub fn under_repository_link(
    home: &Path,
    path: &Path,
) -> bool {
    let resolved: PathBuf = resolved_as_far_as_it_exists(path);
    for field in ["linkPath", "canonicalRoot"] {
        let root: String = identity_field(home, field);
        if root.is_empty() {
            continue;
        }
        let root_path: &Path = Path::new(root.as_str());
        let spelled: bool = path.starts_with(root_path);
        // The link path is resolved through its parent only: the final link is the thing a path goes through.
        let resolved_root: PathBuf = match (root_path.parent(), root_path.file_name()) {
            (Some(parent), Some(name)) => resolved_as_far_as_it_exists(parent).join(name),
            _ => root_path.to_path_buf(),
        };
        if spelled
            || resolved.starts_with(resolved_root.as_path())
            || resolved.starts_with(resolved_as_far_as_it_exists(root_path))
        {
            return true;
        }
    }
    return false;
}

/// Whether the check already said this home's repository is usable in this process.
fn home_is_known_ready(home: &Path) -> bool {
    let Ok(known) = KNOWN_READY.lock() else {
        return false;
    };
    for ready_home in known.iter() {
        if ready_home == home {
            return true;
        }
    }
    return false;
}

/// What:
/// What asking the installed check came to,
/// with the three states its wait can end in kept apart.
/// Why:
/// Only the first is an answer.
/// The other two say the check did not answer and differ in whether its program is still there,
/// and the sentence a person reads has to say which of the two it is:
/// one is a program this command ended,
/// the other is a program the kernel is holding and this command stopped waiting for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheChecksAnswer = { kind: 'answered'; status: ExitStatus } | { kind: 'did-not-answer'; stillThere: boolean };
/// ```
enum TheChecksAnswer {
    /// The check ended inside the deadline.
    Answered(
        /// The status the check exited with.
        std::process::ExitStatus,
    ),
    /// The deadline passed and the stop was sent;
    /// `still_there` says whether the system had still not reported the program gone
    /// `THE_BOUND_ON_ENDING_THE_CHECK` after that stop.
    DidNotAnswer {
        /// Whether the program was still there when this command stopped asking.
        still_there: bool,
    },
}

/// What:
/// Waits for a started check program until the deadline,
/// reads it from the clock `now` hands in,
/// and answers what became of it,
/// ending it and waiting for it under `THE_BOUND_ON_ENDING_THE_CHECK` when the deadline passes.
/// Why:
/// The deadline is the only thing that ends a check that does not answer,
/// and the wait that follows the stop is bounded because a program the kernel is holding does not end in any bound;
/// the clock is a parameter so a control can move it rather than wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForCheck(child: Child, deadline: number, now: () => Instant): TheChecksAnswer
/// ```
fn wait_for_check(
    child: &mut std::process::Child,
    deadline: Duration,
    now: &dyn Fn() -> Instant,
) -> TheChecksAnswer {
    // What:
    // the moment the check's deadline falls,
    // read from the clock handed in.
    // Why:
    // Every reading below is compared with this one,
    // and a control that moves the clock moves this moment with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const giveUpAt = now() + deadline;
    // ```
    let give_up_at: Instant = now() + deadline;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return TheChecksAnswer::Answered(status),
            Ok(None) => {}
            Err(_unknown) => {
                return TheChecksAnswer::DidNotAnswer {
                    still_there: false,
                };
            }
        }
        if now() >= give_up_at {
            return the_wait_after_the_stop(child, now);
        }
        std::thread::sleep(CHECK_POLL);
    }
}

/// What:
/// Sends the stop to a check program that outlived its deadline,
/// asks the system whether it has gone for at most `THE_BOUND_ON_ENDING_THE_CHECK`,
/// and answers which of the two ways that came out.
/// Why:
/// This is the whole of the defect this wait had:
/// the released code sent the stop and then waited for the program with `wait(2)`,
/// which takes no timeout,
/// so a check the kernel was holding held the launcher too,
/// with nothing printed and the person's own program never started.
/// The bound is read before each ask and not after it,
/// so a clock that has already spent the bound answers at once
/// rather than spending one more ask on a program the system has not reported gone.
/// It asks at the same pause the wait above polls at (`CHECK_POLL`),
/// so the 300 ms bound is about thirty asks of the same cost as the poll's,
/// and a person waits a hundredth of a second past the stop before the answer comes.
/// What it does not do:
/// reap the program when the bound runs out.
/// That program is the state the sentence describes,
/// and it ends when the kernel's call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWaitAfterTheStop(child: Child, now: () => Instant): TheChecksAnswer { child.kill(); const asked = now(); for (;;) { if (now() - asked >= THE_BOUND_ON_ENDING_THE_CHECK) return { kind: 'did-not-answer', stillThere: true }; const status = child.tryWait(); if (status !== undefined) return { kind: 'did-not-answer', stillThere: false }; sleep(CHECK_POLL); } }
/// ```
fn the_wait_after_the_stop(
    child: &mut std::process::Child,
    now: &dyn Fn() -> Instant,
) -> TheChecksAnswer {
    // What:
    // the attempt to end the program,
    // whose refusal is dropped.
    // Why:
    // A program that ended between the deadline and this line answers a refusal here,
    // and that is not a failure:
    // the asks below read the status it already gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.kill(); } catch { /* it ended first; the asks below read its status */ }
    // ```
    let _killed = child.kill();
    // What:
    // the moment this command asked the program to end,
    // which is where the bound is measured from.
    // Why:
    // A person's wait is the deadline plus however long the stop took to be answered,
    // and the sentence says the second figure from this moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = now();
    // ```
    let asked: Instant = now();
    loop {
        if now().duration_since(asked) >= THE_BOUND_ON_ENDING_THE_CHECK {
            return TheChecksAnswer::DidNotAnswer {
                still_there: true,
            };
        }
        match child.try_wait() {
            Ok(Some(_status)) => {
                return TheChecksAnswer::DidNotAnswer {
                    still_there: false,
                };
            }
            Ok(None) => {}
            Err(_unknown) => {
                return TheChecksAnswer::DidNotAnswer {
                    still_there: false,
                };
            }
        }
        std::thread::sleep(CHECK_POLL);
    }
}

/// What:
/// Asks the installed repository link check whether the repository is usable,
/// when `path` is under the repository the identity file names.
/// Why:
/// The check words every cause (drive not mounted,
/// folder missing,
/// a real folder in place of the link) once,
/// so no launcher words them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryLinkVerdict(home, path, deadline)
/// ```
pub fn repository_link_verdict(
    home: &Path,
    path: &Path,
    deadline: Duration,
) -> LinkVerdict {
    return repository_link_verdict_with_the_clock_given(home, path, deadline, &Instant::now);
}

/// What:
/// The same verdict,
/// with the clock the wait reads handed in rather than read from the process.
/// Why:
/// The wait's last state,
/// a check the system does not report gone,
/// needs a program the kernel is holding,
/// which no control on this machine can produce,
/// so a control moves the clock instead and reads the sentence this function prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryLinkVerdictWithTheClockGiven(home: string, path: string, deadline: number, now: () => Instant): LinkVerdict
/// ```
fn repository_link_verdict_with_the_clock_given(
    home: &Path,
    path: &Path,
    deadline: Duration,
    now: &dyn Fn() -> Instant,
) -> LinkVerdict {
    if !home.join(IDENTITY_RELATIVE_PATH).is_file() || !under_repository_link(home, path) {
        return LinkVerdict::NotConfigured;
    }
    if home_is_known_ready(home) {
        return LinkVerdict::Ready;
    }
    let program: PathBuf = home.join(CHECK_RELATIVE_PATH);
    let mut child: std::process::Child = match std::process::Command::new(program.as_path())
        .env("HOME", home)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(started) => started,
        Err(error) => {
            return LinkVerdict::CheckUnavailable {
                why: format!(
                    "{} could not be started: {error}",
                    shown_in_a_sentence(&program)
                ),
            };
        }
    };
    // What:
    // what the wait for the check came to,
    // which is either its status or the fact that it did not answer,
    // with whether its program is still there.
    // Why:
    // The three states print different sentences,
    // and the last one is the state a bound cannot remove and words can still describe honestly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = waitForCheck(child, deadline, now);
    // ```
    let answer: TheChecksAnswer = wait_for_check(&mut child, deadline, now);
    // What:
    // the status to judge,
    // or the message that says the check did not answer.
    // Why:
    // A check that did not answer is not a check that said no,
    // so the two are told apart before the status is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status: ExitStatus; if (answer.kind === 'did-not-answer') return { kind: 'not-ready', message: theSentence(answer) }; else status = answer.status;
    // ```
    let status: std::process::ExitStatus = match answer {
        TheChecksAnswer::Answered(status) => status,
        TheChecksAnswer::DidNotAnswer {
            still_there,
        } => {
            // What:
            // the sentence about a check that did not answer,
            // which says whether the program it started is still there.
            // Why:
            // A launcher that says only "did not answer" leaves a person unable to tell a program that ended from one the kernel is holding,
            // and the second is the one that explains why the launcher took as long as it did.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const message = `the repository link check did not answer within ${seconds(deadline)} s, so the state of the repository is unknown` + (still_there ? `, and it was still there ${milliseconds(THE_BOUND_ON_ENDING_THE_CHECK)} ms after this command stopped it: a program the kernel is holding inside a call acts on no signal until that call returns, so it may still be in the process table and ends when that call does` : '');
            // ```
            let still_there_clause: String = match still_there {
                true => format!(
                    ", and it was still there {} ms after this command stopped it: a program the kernel is holding inside \
                     a call acts on no signal until that call returns, so it may still be in the process table and ends \
                     when that call does",
                    THE_BOUND_ON_ENDING_THE_CHECK.as_millis()
                ),
                false => String::new(),
            };
            return LinkVerdict::NotReady {
                message: format!(
                    "the repository link check did not answer within {} s, so the state of the repository is unknown{still_there_clause}",
                    deadline.as_secs_f64()
                ),
            };
        }
    };
    if status.success() {
        if let Ok(mut known) = KNOWN_READY.lock() {
            known.push(home.to_path_buf());
        }
        return LinkVerdict::Ready;
    }
    let mut message: String = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _read = std::io::Read::read_to_string(&mut stderr, &mut message);
    }
    return LinkVerdict::NotReady {
        message: message.trim().to_string(),
    };
}

/// The unit tests of the repository link cause.
#[cfg(test)]
#[path = "repository_link_cause_tests.rs"]
mod tests;
