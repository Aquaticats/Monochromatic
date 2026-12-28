//! What:
//!  The two looks the commit service runs beside its other work:
//!  the look through the clones adds set aside,
//!  and the tries to settle unfinished adds.
//! Why:
//!  A look mostly makes a second clone and walks two trees,
//!  which took 18 and 45 minutes inside an add (issue 7310).
//!  Awaited inside the repository's upkeep it held back the build-folder fill,
//!  the relink,
//!  the sweep and the trash of every other worktree of that repository.
//!  Running each look on its own thread lets the service's other work go on,
//!  while the service stays alive for the look and ends it cleanly when told to stop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startTheLooksBesideTheService(commonDir, realGit, busy);
//! ```

/// Import the look through the clones adds set aside.
/// What:
///  `settle_the_live_proof_refused_clones` runs the look and answers the lines it logs.
/// Why:
///  The service calls the live look on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleTheLiveProofRefusedClones } from './the_live_settling_proof_refused_clones';
/// ```
use crate::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::the_live_settling_proof_refused_clones::settle_the_live_proof_refused_clones;
/// Import the tries to settle unfinished adds.
/// What:
///  `settle_the_unfinished_adds_no_command_waits_for` makes one try per unfinished add and answers its lines.
/// Why:
///  The service calls these tries on their own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleTheUnfinishedAddsNoCommandWaitsFor } from './unfinished_add_attempts';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::unfinished_add_attempts::settle_the_unfinished_adds_no_command_waits_for;
/// Import the service's own log writers.
/// What:
///  `log` writes what happened and `warn` what went wrong.
/// Why:
///  Nobody waits for a look,
/// so its lines and refusals go to the service log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, warn } from './service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// Import the stop notice of the service's work.
/// What:
///  `begin_unfinished_work` counts a look as work the shutdown waits for and refuses it after a stop,
///  and `is_stopping` tells a running look that the stop was recorded.
/// Why:
///  The service must stay alive while a look runs and end it cleanly when told to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beginUnfinishedWork, isStopping } from './stop-of-the-service-noticed-by-its-children';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    begin_unfinished_work,
    is_stopping,
};
/// Import the shared lock.
/// What:
///  `Mutex` lets the service's threads share one value and change it one at a time.
/// Why:
///  The list of looks that run now is read and changed by every thread that starts or ends one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutex guards shared state.
/// ```
use std::sync::Mutex;
/// Import the shared count of work in flight.
/// What:
///  `Arc` shares an owned value between threads and `AtomicUsize` changes a number they may share.
/// Why:
///  The service's busy count is shared with its serving loop,
/// and no lock is needed for one addition or subtraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references and atomic integers.
/// ```
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import borrowed and owned paths.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  A thread outlives the call that starts it,
/// so it owns its paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The looks this module starts.
/// What:
///  An `enum` is a value that is one of the listed names.
/// Why:
///  Each look has its own thread name,
/// its own log words and its own right to run per repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookKind = 'given-up-clones' | 'unfinished-adds';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LookKind {
    /// The look through the clones adds set aside.
    GivenUpClones,
    /// The tries to settle unfinished adds.
    UnfinishedAdds,
}

impl LookKind {
    /// The name this look's right to run is kept under,
    /// and its hold point names.
    #[cfg(test)]
    fn name(self) -> &'static str {
        return match self {
            LookKind::GivenUpClones => "given-up-clones",
            LookKind::UnfinishedAdds => "unfinished-adds",
        };
    }

    /// The name its thread carries in a process listing.
    fn thread_name(self) -> &'static str {
        return match self {
            LookKind::GivenUpClones => "refused-clone",
            LookKind::UnfinishedAdds => "unfinished-add",
        };
    }

    /// The words the service's log puts before a line this look answers.
    fn what(self) -> &'static str {
        return match self {
            LookKind::GivenUpClones => "the proof-refused clone settle",
            LookKind::UnfinishedAdds => "the unfinished add settle",
        };
    }

    /// The words naming this look to the service's shutdown count.
    fn work_description(self) -> &'static str {
        return match self {
            LookKind::GivenUpClones => "the look through the set-aside clones",
            LookKind::UnfinishedAdds => "the tries to settle unfinished adds",
        };
    }

    /// Run this look and hand back its log lines.
    fn run(
        self,
        common_dir: &Path,
        real_git: &Path,
    ) -> Vec<String> {
        return match self {
            LookKind::GivenUpClones => settle_the_live_proof_refused_clones(common_dir),
            LookKind::UnfinishedAdds => {
                settle_the_unfinished_adds_no_command_waits_for(common_dir, real_git)
            }
        };
    }

    /// The fault point a control holds this look at before it does any work.
    #[cfg(test)]
    fn hold_point(
        self,
        common_dir: &Path,
    ) -> String {
        return format!("{}:{}", self.name(), common_dir.display());
    }
}

/// What:
///  The looks that run now in this process,
///  one entry for each kind of look and repository.
/// Why:
///  Two looks of one kind for one repository would ask the disk twice as much.
///
/// Lock kept:
///  The registry keeps the pairs of look kind and repository whose thread is alive,
///  in memory only;
///  a thread notes its pair before it starts and removes it when it ends,
///  and under the lock a pair is looked up,
///  added or removed with nothing touching a disk.
///  It covers no work itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runningLooks: [LookKind, string][] = [];
/// ```
static RUNNING_LOOKS: Mutex<Vec<(LookKind, PathBuf)>> = Mutex::new(Vec::new());

/// The looks asked for while one of the same kind and repository runs:
/// each runs once more when the running look ends.
static LOOKS_WANTED: Mutex<Vec<(LookKind, PathBuf)>> = Mutex::new(Vec::new());

/// What:
///  The right of one look of one kind for one repository to run.
/// Why:
///  It is given back when the look's thread ends,
///  a panic included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LookIsRunning { drop() { removePair(); } }
/// ```
struct LookIsRunning {
    /// The kind of look the right belongs to.
    kind: LookKind,
    /// The repository the look belongs to.
    repository: PathBuf,
    /// Whether the right is still held.
    holding: bool,
}

impl LookIsRunning {
    fn finish_or_run_again(
        &mut self,
        stopping: bool,
    ) -> bool {
        let mut running: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
            RUNNING_LOOKS.lock().expect("the look registry");
        let mut wanted: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
            LOOKS_WANTED.lock().expect("the wanted looks");
        if !stopping
            && let Some(index) = wanted.iter().position(|(kind, path)| {
                return *kind == self.kind && path.as_path() == self.repository.as_path();
            })
        {
            wanted.remove(index);
            return true;
        }
        running.retain(|(kind, path)| {
            return *kind != self.kind || path.as_path() != self.repository.as_path();
        });
        wanted.retain(|(kind, path)| {
            return *kind != self.kind || path.as_path() != self.repository.as_path();
        });
        self.holding = false;
        return false;
    }

    fn end_now(&mut self) {
        let mut running: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
            RUNNING_LOOKS.lock().expect("the look registry");
        let mut wanted: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
            LOOKS_WANTED.lock().expect("the wanted looks");
        running.retain(|(kind, path)| {
            return *kind != self.kind || path.as_path() != self.repository.as_path();
        });
        wanted.retain(|(kind, path)| {
            return *kind != self.kind || path.as_path() != self.repository.as_path();
        });
        self.holding = false;
    }
}

impl Drop for LookIsRunning {
    fn drop(&mut self) {
        if self.holding {
            self.end_now();
        }
    }
}

/// What:
///  Take the right to run one look of one kind for one repository,
///  or nothing when one already runs;
///  an ask while one runs makes it look once more.
/// Why:
///  A second look of the same kind for the same repository never starts beside the first,
///  and the running look does not miss work asked for while it ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beginALook(kind, repository): LookIsRunning | undefined
/// ```
fn begin_a_look(
    kind: LookKind,
    repository: &Path,
) -> Option<LookIsRunning> {
    let mut running: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
        RUNNING_LOOKS.lock().expect("the look registry");
    let already: bool = running.iter().any(|(known, path)| {
        return *known == kind && path.as_path() == repository;
    });
    if already {
        let mut wanted: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
            LOOKS_WANTED.lock().expect("the wanted looks");
        if !wanted
            .iter()
            .any(|(known, path)| return *known == kind && path.as_path() == repository)
        {
            wanted.push((kind, repository.to_path_buf()));
        }
        return None;
    }
    let mut wanted: std::sync::MutexGuard<'_, Vec<(LookKind, PathBuf)>> =
        LOOKS_WANTED.lock().expect("the wanted looks");
    wanted.retain(|(known, path)| return *known != kind || path.as_path() != repository);
    running.push((kind, repository.to_path_buf()));
    return Some(LookIsRunning {
        kind,
        repository: repository.to_path_buf(),
        holding: true,
    });
}

/// What:
///  The service's busy count raised by one while a look runs,
///  and given back when the look ends,
///  a panic included.
/// Why:
///  A service with nothing else to do must not exit idle while a look still works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheLookKeepsTheServiceAlive { drop() { busy--; } }
/// ```
struct TheLookKeepsTheServiceAlive {
    /// The count this value raised by one,
    /// when the service gave one.
    busy: Option<Arc<AtomicUsize>>,
}

impl TheLookKeepsTheServiceAlive {
    /// Raise the count by one when there is one.
    fn raising(busy: Option<&Arc<AtomicUsize>>) -> TheLookKeepsTheServiceAlive {
        if let Some(counter) = busy {
            counter.fetch_add(1, Ordering::SeqCst);
        }
        return TheLookKeepsTheServiceAlive {
            busy: busy.cloned(),
        };
    }
}

impl Drop for TheLookKeepsTheServiceAlive {
    fn drop(&mut self) {
        if let Some(counter) = self.busy.as_ref() {
            counter.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// What:
///  Start the look through the set-aside clones and the tries at unfinished adds
///  for one repository,
///  each on a thread of its own unless that kind of look already runs for it.
/// Why:
///  Upkeep returns at once,
///  so the repository's relink,
///  prewarm,
///  sweep and trash go on
///  while the looks read the disk at lowered priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const kind of ['given-up-clones', 'unfinished-adds']) startOneLook(kind, commonDir, realGit, busy);
/// ```
pub(crate) fn start_the_looks_beside_the_service(
    common_dir: &Path,
    real_git: &Path,
    busy: Option<Arc<AtomicUsize>>,
) -> bool {
    let _given_up_started: bool =
        start_one_look(LookKind::GivenUpClones, common_dir, real_git, busy.as_ref());
    let unfinished_started: bool = start_one_look(
        LookKind::UnfinishedAdds,
        common_dir,
        real_git,
        busy.as_ref(),
    );
    return unfinished_started;
}

/// What:
///  Start one kind of look on its own thread,
///  counted as work in flight and keeping the service alive while it runs.
/// Why:
///  Each look is a synchronous job that may start Git and may last many minutes,
///  so no worker of the runtime and no place of the blocking pool may carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startOneLook(kind, commonDir, realGit, busy) { /* spawn a thread, or skip when one runs */ }
/// ```
fn start_one_look(
    kind: LookKind,
    common_dir: &Path,
    real_git: &Path,
    busy: Option<&Arc<AtomicUsize>>,
) -> bool {
    if is_stopping() {
        return false;
    }
    // What: the right to be the only look of this kind for this repository, or nothing when one runs.
    // Why: two looks would ask twice as much of the disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = beginALook(kind, commonDir); if (!running) return false;
    // ```
    let Some(mut look_right) = begin_a_look(kind, common_dir) else {
        return false;
    };
    let Ok(work) = begin_unfinished_work(false, kind.work_description()) else {
        look_right.end_now();
        return false;
    };
    let kept_alive: TheLookKeepsTheServiceAlive = TheLookKeepsTheServiceAlive::raising(busy);
    let common: PathBuf = common_dir.to_path_buf();
    let git: PathBuf = real_git.to_path_buf();
    let started = std::thread::Builder::new()
        .name(String::from(kind.thread_name()))
        .spawn(move || {
            let mut running: LookIsRunning = look_right;
            let _kept_alive: TheLookKeepsTheServiceAlive = kept_alive;
            let _work = work;
            loop {
                // Nobody waits for this look, so it yields the processor to everybody else.
                // SAFETY: `setpriority` takes plain numbers and changes only the calling thread's scheduling.
                let _lowered: libc::c_int =
                    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, UPKEEP_NICENESS) };
                #[cfg(test)]
                tests::note_a_look_reached(kind, common.as_path());
                #[cfg(test)]
                tests::wait_while_a_control_holds(kind.hold_point(common.as_path()).as_str());
                if is_stopping() {
                    running.end_now();
                    return;
                }
                let lines: Vec<String> = kind.run(common.as_path(), git.as_path());
                for line in lines {
                    log(format!("{}: {line}", kind.what()).as_str());
                }
                if !running.finish_or_run_again(is_stopping()) {
                    break;
                }
            }
        });
    if started.is_err() {
        warn(format!("the system refused a thread for {}", kind.what()).as_str());
        return false;
    }
    return true;
}

/// The lowest scheduling priority Linux gives a thread.
const UPKEEP_NICENESS: libc::c_int = 19;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_work_looks_beside_the_drain_tests.rs"]
mod tests;
