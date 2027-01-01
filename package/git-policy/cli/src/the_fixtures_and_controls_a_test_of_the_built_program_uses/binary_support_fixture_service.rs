//! What:
//!  The fixture of a binary-level control and the resident service process it may start,
//! with the groups of helper processes that die with the test thread.
//! Why:
//!  The fixture and its service are one lifecycle:
//! the fixture owns the service and stops it when it is dropped,
//! so they live together in a file that depends on the limits file and on the readiness checks,
//! which say when a service is at work and when it serves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = fixture(); const service = startFixtureService(fixture);
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::{
    keeping_the_fixtures,
    settle_fixture,
};
use crate::support_resource_limits::ServiceLaunch;
/// Ending the programs that run from a fixture's folder,
/// from this test program's own support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endTheProgramsRunningFrom } from './binary_support_fixture_ends_started_services';
/// ```
use crate::support_fixture_ends_started_services::end_the_programs_running_from;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// What:
///  The one file this crate names by its old place under `src/native/testing`,
///  which the crate split's round 10 lifted into the test-folders library.
/// Why:
///  This target reaches it as another crate does,
///  so it holds no copy of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testAlive from 'monochromatic-disposable-test-folders/…/test_alive';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive;

/// One disposable directory with a `bin/git` link to the wrapper.
pub struct Fixture {
    /// Canonical fixture root.
    pub root: PathBuf,
    /// The wrapper path every link and hard link in this fixture points at:
    ///  a hard link of the built executable,
    /// so no control may write to it.
    pub wrapper: PathBuf,
    /// The commit service of this fixture,
    /// started by the first wrapped command.
    pub service: std::sync::Mutex<Option<FixtureService>>,
    /// Variables the fixture's service starts with besides its fixed ones:
    /// what the user manager's environment would hold.
    pub service_environment: std::sync::Mutex<Vec<(OsString, OsString)>>,
    /// How the fixture's services are started when a fault control needs more than the plain program.
    pub service_launch: std::sync::Mutex<ServiceLaunch>,
    /// The folders this fixture's sockets stand in,
    /// named and owned here,
    /// removed when the fixture goes.
    pub socket_folders: std::sync::Mutex<crate::support_socket_folders::SocketFolders>,
}

/// How a fixture's service ended,
/// or that it did not.
/// Why an event and not a line:
///  the state a control names is that this process ended,
/// by itself,
/// with this status;
/// a line the service wrote about it arrives through a copy thread of its own and says only what the service claimed.
pub enum ServiceEnd {
    /// It ended by itself,
    /// with this status.
    Ended(std::process::ExitStatus),
    /// It still ran when the bound passed.
    StillRunning,
    /// The fixture held no service for this worktree,
    /// so nothing could end.
    NotServed,
}

/// The commit services of one fixture,
/// one per worktree as in production,
/// stopped with the fixture.
/// Clones are handles to the same services,
/// so the fixture and a control that started a service hold that one service.
#[derive(Clone)]
pub struct FixtureService {
    /// The running service of each worktree,
    /// by the worktree's own Git directory.
    ///  It is `pub(super)` so the sibling file that starts this fixture's services reads it.
    pub(crate) children:
        std::sync::Arc<std::sync::Mutex<std::collections::HashMap<PathBuf, Child>>>,
    /// The end of the channel of every copy of a service's stream this fixture started,
    /// so a read of the log can wait for the copy instead of the clock.
    ///  It is `pub(super)` so the sibling file that starts this fixture's services reads it.
    pub(crate) log_copies: std::sync::Arc<std::sync::Mutex<Vec<std::sync::mpsc::Receiver<()>>>>,
    /// What:
    ///  The worktrees whose service the command starts itself,
    ///  so the fixture's stop retires whatever answers at their addresses.
    /// Why:
    ///  A service a command started answers under this fixture's runtime directory as well,
    ///  and a stop that left it listening would keep the worktree served by a service the fixture did not start.
    ///  It is `pub(super)` so the sibling file that starts this fixture's services reads it.
    pub(crate) started_by_the_command: std::sync::Arc<std::sync::Mutex<Vec<PathBuf>>>,
    /// How long a start waits for an ended service's address to fall silent.
    /// A control that shows the wait's fault gives a shorter one here.
    pub(crate) patience_for_silence: std::time::Duration,
    /// The runtime directory the wrapper finds the services' sockets in.
    pub runtime: PathBuf,
    /// The last handle to the service ends its children and removes its runtime directory.
    _lifetime: std::sync::Arc<FixtureServicesLifetime>,
}

/// What holds a fixture's services until the last handle to them goes.
/// Why:
///  A control and the fixture share one service,
///  so a handle dropped while another stands must end nothing.
struct FixtureServicesLifetime {
    /// The running service of each worktree,
    /// which the last handle ends.
    children: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<PathBuf, Child>>>,
    /// The runtime directory the last handle removes.
    runtime: PathBuf,
}

impl Drop for FixtureServicesLifetime {
    fn drop(&mut self) {
        if let Ok(mut children) = self.children.lock() {
            for child in children.values_mut() {
                kill_with_everything_it_started(child);
            }
        }
        let _removed = std::fs::remove_dir_all(&self.runtime);
    }
}

/// Ends a service and the processes of its group:
/// the tracer in front of it,
/// if any,
/// and the Git it started.
/// A tracer that is killed does not take the traced program with it,
/// so ending only the child would leave a service running.
/// The child is asked to end first,
/// because a tracer that is killed outright loses the part of its log it has not written yet,
/// and a control reads
///  that log;
/// what is still there after a short wait is killed.
pub fn kill_with_everything_it_started(child: &mut Child) {
    let group: i32 = -i32::try_from(child.id()).expect("a process ID fits");
    // SAFETY: `kill` takes two integers and touches no memory of this process.
    unsafe {
        libc::kill(
            child.id().try_into().expect("a process ID fits"),
            libc::SIGTERM,
        )
    };
    let asked: std::time::Instant = std::time::Instant::now();
    while child.try_wait().is_ok_and(|status| {
        return status.is_none();
    }) && asked.elapsed() < std::time::Duration::from_secs(2)
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // SAFETY: as above.
    unsafe { libc::kill(group, libc::SIGKILL) };
    let _killed = child.kill();
    // What: the reap is bounded by `REAPING`, the window a command this harness ended is given to be reaped.
    // Why:  `Child::wait` has no bound of its own, and a reap that never comes must fail this stop by name.
    let began: std::time::Instant = std::time::Instant::now();
    while child
        .try_wait()
        .expect("a service's child can be asked whether it ended")
        .is_none()
    {
        if began.elapsed() >= crate::support_observation_bound::REAPING {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

impl FixtureService {
    /// What:
    ///  Makes the handle of a fixture's services in `runtime`,
    ///  with `patience_for_silence` as the bound a start waits for an ended address.
    /// Why:
    ///  The fields of a handle are shared through reference counts,
    ///  and only this constructor makes the lifetime that ends them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const service = fixtureService(runtime, SOCKET_RELEASE_PATIENCE);
    /// ```
    pub(crate) fn in_runtime(
        runtime: PathBuf,
        patience_for_silence: std::time::Duration,
    ) -> FixtureService {
        let children: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<PathBuf, Child>>> =
            std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));
        let lifetime: std::sync::Arc<FixtureServicesLifetime> =
            std::sync::Arc::new(FixtureServicesLifetime {
                children: std::sync::Arc::clone(&children),
                runtime: runtime.clone(),
            });
        return FixtureService {
            children,
            log_copies: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            started_by_the_command: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            patience_for_silence,
            runtime,
            _lifetime: lifetime,
        };
    }

    /// What:
    ///  Waits,
    ///  bounded,
    ///  for every copy of a service's stream this fixture started to end,
    ///  and answers whether they all did.
    /// Why:
    ///   A copy runs on a thread of its own,
    ///  and the file holds what a service wrote only once that thread has written it.
    /// The pipe closes when the last service holding it ends,
    /// so a copy whose service ended always ends,
    /// and the wait is the event a deciding read needs rather than a sleep of a guessed length.
    ///  The answer is the whole meaning of the call:
    /// `true` says every copy of the service's words has ended,
    ///  so a read that decides anything may trust the file.
    /// A copy that has not ended before the bound stays here for the next wait,
    /// and so does one whose copier is gone without a word,
    /// because "nothing left to wait for" is not "everything ended";
    /// only a copy whose end was received is forgotten.
    ///  One wait runs at a time,
    /// so a second caller cannot find the copies taken out and answer for them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const settled = service.awaitCopies(10_000); // every copyEnded arrived; a give-up leaves the rest queued
    /// ```
    /// What:
    ///  Records the end of a copy of a service's stream that a control started itself,
    ///  so that one wait sees every copy of this fixture's words.
    /// Why:
    ///   A control that judges this wait holds a copy open on purpose,
    /// so it starts the pipe itself,
    /// and a wait that saw only the copies the fixture started would not be waiting for the one the control made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.recordACopy(copyEnded); // the wait now sees the copy the control holds open
    /// ```
    pub fn record_a_log_copy(
        &self,
        when_the_copy_ends: std::sync::mpsc::Receiver<()>,
    ) {
        self.log_copies
            .lock()
            .expect("the fixture's log copies")
            .push(when_the_copy_ends);
    }

    pub fn settle_the_service_log(
        &self,
        bound: std::time::Duration,
    ) -> bool {
        // The lock is held for the whole wait: a caller that found the copies taken out would answer that every copy
        // ended while this one is still waiting for it.
        let mut copies = self.log_copies.lock().expect("the fixture's log copies");
        let began: std::time::Instant = std::time::Instant::now();
        loop {
            let reached: Result<(), std::sync::mpsc::RecvTimeoutError> = {
                let Some(ended) = copies.first() else {
                    return true;
                };
                ended.recv_timeout(bound.saturating_sub(began.elapsed()))
            };
            match reached {
                // This copy ended, and its end is the only thing a wait may forget.
                Ok(()) => {
                    let _ended = copies.remove(0);
                }
                // A copy that has not ended, or whose copier is gone without a word, is not an end: it stays for the
                // next wait, and the answer is that not every copy ended.
                Err(_) => return false,
            }
        }
    }
}

/// How long a copy of a service's stream may take to end once the services holding it have ended:
/// the pipe closes with the last of them,
/// so a copy that has not ended by this bound means something still holds the stream,
/// and the read that waited says the log it sees may be incomplete.
pub(crate) const SERVICE_LOG_END_BOUND: std::time::Duration = std::time::Duration::from_secs(10);

/// What:
///  Waits,
///  bounded,
///  for every copy of a service's stream this fixture started to end,
///  and answers whether they all did.
/// Why:
///  A copy runs on a thread of its own,
///  so `SERVICE_LOG_FILE` holds what a service wrote only once that thread has written it;
/// a read that decides anything calls this first,
/// which is the event and not a sleep of a guessed length.
/// The services whose streams are waited for must have ended:
/// the copy of a running service's stream ends only when it does.
pub fn settle_the_service_log(
    fixture: &Fixture,
    bound: std::time::Duration,
) -> bool {
    let service = fixture.service.lock().expect("the fixture's service lock");
    return service.as_ref().is_none_or(|services| {
        return services.settle_the_service_log(bound);
    });
}

/// What:
///  Waits,
///  bounded,
///  for the service of a worktree or of its own Git directory to end,
///  and answers how it ended.
/// Why:
///   A control whose subject is a service that ends reads that end as the event it is:
///  the child's own exit status,
/// never a line the service wrote about itself,
/// which arrives through a copy thread and says only what the service claimed.
///  The bound is the control's,
///  and a service still running when it passes is one that did not end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = await serviceEndOf(fixture, repo, 10_000); // { kind: 'ended', status } | 'still-running' | 'not-served'
/// ```
pub fn wait_for_the_service_to_end(
    fixture: &Fixture,
    worktree_or_its_git_dir: &Path,
    bound: std::time::Duration,
) -> ServiceEnd {
    // The services are recorded by the worktree's own Git directory, which is what `serve` keys them by.
    let named_git_dir: PathBuf = worktree_or_its_git_dir.join(".git");
    let own_git_dir: PathBuf = if named_git_dir.exists() {
        named_git_dir
    } else {
        worktree_or_its_git_dir.to_path_buf()
    };
    let key: PathBuf = std::fs::canonicalize(own_git_dir.as_path()).unwrap_or(own_git_dir);
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let reached: Option<Option<std::process::ExitStatus>> = {
            let service = fixture.service.lock().expect("the fixture's service lock");
            let Some(services) = service.as_ref() else {
                return ServiceEnd::NotServed;
            };
            let mut children = services.children.lock().expect("the fixture's services");
            children.get_mut(&key).map(|child| {
                return child.try_wait().ok().flatten();
            })
        };
        match reached {
            None => return ServiceEnd::NotServed,
            Some(Some(status)) => return ServiceEnd::Ended(status),
            Some(None) => {}
        }
        if began.elapsed() > bound {
            return ServiceEnd::StillRunning;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
/// A fixture goes away however its test ends:
/// a panic unwinds through this too.
impl Drop for Fixture {
    fn drop(&mut self) {
        // The service goes first, and it is stopped here rather than at the end of this function:
        // it writes into the fixture, and a look of it that outlived the tree removal would report a repository that is
        // gone, which is what the two service lines of issue 6345's journal were.
        // A binding that begins with an underscore lives to the end of the function, which is after the tree goes.
        let stopped: Option<FixtureService> = match self.service.lock() {
            Ok(mut service) => service.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
        drop(stopped);
        // Then the commit services a wrapped command started itself: they are no child of this process and their
        // working folder is `/`, so they are found by the program they run, the wrapper in this fixture's folder.
        // A process that survives this stays unsaid here, because a panic while unwinding would end the test run.
        let _still_running: Vec<i32> = end_the_programs_running_from(self.root.as_path());
        // Then whatever product code started here and a failed control never ended (a hook that waits with one `sleep`).
        end_processes_working_in(self.root.as_path());
        settle_fixture(self.root.as_path(), keeping_the_fixtures());
        // Then the folders this control's sockets stood in, which are this fixture's own and nobody else's.
        if let Ok(folders) = self.socket_folders.lock() {
            for folder in folders.made_folders() {
                settle_fixture(folder.as_path(), keeping_the_fixtures());
            }
        }
    }
}

use test_alive::end_processes_working_in;
