//! What:
//!  The recording service and real-Git stand-ins for service-death controls.
//! Why:
//!  Service call order,
//!  restart-time claim movement and fixed kept-reference answers replay without a live service or Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = recordingService();
//! const runner = recordingRealGit();
//! ```

/// What:
/// `GitReadTarget` names the repository a real-Git query reads,
/// `RunningRealGit` is the trait this runner implements and `RealGitRun` is its answered run.
/// Why:
/// the fake real-Git runner answers the queries the service-death workload makes through that trait.
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RealGitRun,
    RunningRealGit,
};
/// What:
/// `CapturedBytes` is the newtype that holds the Node Buffer wire bytes,
/// and `ProcessOutcome` is the exit code,
/// signal,
/// streams and duration of one finished command.
/// Why:
/// the fake real-Git runner answers each query in this outcome shape.
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ProcessOutcome,
};
/// What:
/// `COMMIT_OID`,
/// `KEPT_OID`,
/// `KEEP_LINE`,
/// `FakeShared`,
/// `FakeState`,
/// `FakeWorld`,
/// `ServiceCall` and `lock_state`
/// are the shared world record,
/// its recorded call names and the lock helper these stand-ins read.
/// Why:
/// the recording service and runner report their calls and answers into the one world the fake world file defines.
use crate::workload_service_death_fake_world::{
    COMMIT_OID,
    FakeShared,
    FakeState,
    FakeWorld,
    KEEP_LINE,
    KEPT_OID,
    ServiceCall,
    lock_state,
};
/// What:
/// `ServiceDeathService` is the service boundary the workload calls,
/// and `DeathServiceFuture` is the boxed future each of its methods answers with.
/// Why:
/// the recording service stand-in implements this trait so the workload runs without a live service.
use crate::workload_service_death_operations::{
    DeathServiceFuture,
    ServiceDeathService,
};
/// What:
/// `std::fs` gives plain functions to rename and write the claim files;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the restart claim movement renames claimed records into the done folder.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
/// their sibling `String` would lose platform separator handling.
/// Why:
/// the claim movement joins and renames paths under the configured Git directory.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Arc` is the shared-ownership pointer that lets the service and runner share one world;
/// its sibling `Rc` is single-threaded and `Box` would give one owner only.
/// Why:
/// the fake world hands several stand-ins one shared copy of its state.
use std::sync::Arc;
/// What:
/// `MutexGuard` is the held lock that grants access to the guarded fake state;
/// its sibling a raw reference would not keep the lock held.
/// Why:
/// each stand-in method takes this guard from the shared state lock before reading or pushing.
use std::sync::MutexGuard;

/// Recording service stand-in.
pub(crate) struct FakeService {
    /// What:
    /// `shared` is the shared-ownership pointer to the fake world state and event channel;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// the service records each call and reads its configuration from this one world.
    shared: Arc<FakeShared>,
}

/// What:
/// `impl FakeService` holds the private helper that moves claimed work records into the done folder.
/// Why:
/// only the restart path moves claims,
/// and it keeps that file work in one helper here.
impl FakeService {
    /// What:
    /// `move_claimed_to_done(shared)` renames the claimed push and maintenance records into done and writes `{"tries":1}` to each;
    /// it does nothing when the push record is absent.
    /// Why:
    /// the two restart scenarios model a restart that moves outstanding claims before the next work step.
    fn move_claimed_to_done(shared: &FakeShared) -> Result<(), String> {
        let git_dir: PathBuf = {
            let state: MutexGuard<'_, FakeState> = lock_state(shared);
            state.config.git_dir.clone()
        };
        let work: PathBuf = git_dir.join("monochromatic-git-policy-cli").join("work");
        let claimed: PathBuf = work.join("claimed");
        let done: PathBuf = work.join("done");
        let push_id: String =
            crate::concurrent_report_work_record::push_record_id("main", COMMIT_OID);
        let maintenance_id: String = format!("maintenance-{COMMIT_OID}");
        let push_path: PathBuf = claimed.join(push_id.as_str());
        if !push_path.exists() {
            return Ok(());
        }
        for name in [push_id.as_str(), maintenance_id.as_str()] {
            let source: PathBuf = claimed.join(name);
            let target: PathBuf = done.join(name);
            fs::rename(source, target).map_err(|error| return error.to_string())?;
            fs::write(done.join(name), "{\"tries\":1}\n")
                .map_err(|error| return error.to_string())?;
        }
        return Ok(());
    }
}

/// What:
/// `impl ServiceDeathService for FakeService` implements the service boundary methods the workload calls.
/// Why:
/// the workload receives this recording service as a `ServiceDeathService` implementer.
impl ServiceDeathService for FakeService {
    /// What:
    /// `restart(fault)` records a `Restart` call,
    /// optionally logs a test fault line,
    /// answers a refused error when configured and moves claims for the two moving scenarios.
    /// Why:
    /// the service-death controls drive each restart variation through this one method.
    fn restart<'a>(
        &'a self,
        fault: Option<&'a str>,
    ) -> DeathServiceFuture<'a> {
        let mut outcome: Result<(), String> = Ok(());
        let mut should_move_claims: bool = false;
        {
            let mut state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
            state.events.push(ServiceCall::Restart {
                fault: fault.map(str::to_owned),
            });
            if state.config.restart_refused {
                outcome = Err(String::from("restart refused by stand-in"));
            } else if let Some(point) = fault {
                state.log.push_str(
                    format!("monochromatic-git-policy-cli-service: test fault at {point}\n")
                        .as_str(),
                );
                if state.config.scenario == "sigkill-service-after-objects"
                    || state.config.scenario == "sigkill-service-after-intent"
                {
                    state.log.push_str(KEEP_LINE);
                }
            } else {
                let scenario: String = state.config.scenario.clone();
                if scenario == "sigkill-service-offset" {
                    let _sent: bool = self.shared.release.send_replace(true);
                }
                should_move_claims = scenario == "sigkill-service-during-work"
                    || scenario == "sigkill-service-then-idle";
            }
        }
        if should_move_claims {
            outcome = Self::move_claimed_to_done(self.shared.as_ref());
        }
        return Box::pin(async move {
            return outcome;
        });
    }

    /// What:
    /// `restart_after_exit()` records a `RestartAfterExit` call and answers success.
    /// Why:
    /// the after-exit controls assert this call happened after the service exited.
    fn restart_after_exit(&self) -> DeathServiceFuture<'_> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::RestartAfterExit);
        return Box::pin(async {
            return Ok(());
        });
    }

    /// What:
    /// `log()` answers the logged service text recorded so far.
    /// Why:
    /// the controls compare the logged fault and kept-reference lines against the capture.
    fn log(&self) -> String {
        return lock_state(self.shared.as_ref()).log.clone();
    }

    /// What:
    /// `stall()` records a `Stall` call and answers success.
    /// Why:
    /// the controls assert the workload stalling the service was recorded.
    fn stall(&self) -> Result<(), String> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Stall);
        return Ok(());
    }

    /// What:
    /// `resume()` records a `Resume` call and answers success.
    /// Why:
    /// the controls assert the workload resuming the stalled service was recorded.
    fn resume(&self) -> Result<(), String> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Resume);
        return Ok(());
    }

    /// What:
    /// `kill()` records a `Kill` call and answers success.
    /// Why:
    /// the controls assert the workload killing the service was recorded.
    fn kill(&self) -> DeathServiceFuture<'_> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Kill);
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// Build the recording service boundary for one world.
impl FakeWorld {
    /// What:
    /// `service()` builds a `FakeService` pointing at this world's shared state.
    /// Why:
    /// the workload asks the fake world for its recording service instead of spawning one.
    pub(crate) fn service(&self) -> FakeService {
        return FakeService {
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Stand-in real-Git runner over the captured fixed answers.
pub(crate) struct FakeRunner {
    /// What:
    /// `shared` is the shared-ownership pointer to the fake world state and event channel;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// the runner reads the scenario word from this one world.
    shared: Arc<FakeShared>,
}

/// What:
/// `impl RunningRealGit for FakeRunner` answers the fixed real-Git queries the service-death workload makes.
/// Why:
/// the workload receives this runner as a `RunningRealGit` implementer instead of starting Git.
impl RunningRealGit for FakeRunner {
    /// What:
    /// `run(target, args, cwd)` answers the branch list,
    /// kept log line and kept/worktree ref list queries with fixed text,
    /// and refuses any unknown query.
    /// Why:
    /// the after-objects and after-intent controls check kept refs before the move and the others see none.
    fn run<'a>(
        &'a self,
        _target: &'a GitReadTarget,
        args: &'a [String],
        _cwd: &'a Path,
    ) -> impl std::future::Future<Output = Result<RealGitRun, String>> + Send + 'a {
        let scenario: String = {
            let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
            state.config.scenario.clone()
        };
        let arguments: String = args.join(" ");
        return async move {
            let kept_before_move: bool = scenario == "sigkill-service-after-objects"
                || scenario == "sigkill-service-after-intent";
            let stdout: String = if arguments == "rev-list --branches --remotes --tags" {
                format!("{COMMIT_OID}\n")
            } else if arguments == format!("log -1 --format=%s {KEPT_OID}") {
                String::from("e2e victim [E2E-TOKEN-victim]\n")
            } else if arguments
                == "for-each-ref --format=%(refname) %(objectname) refs/worktree/cli-git-service/"
            {
                String::new()
            } else if arguments
                == "for-each-ref --format=%(refname) %(objectname) refs/cli-git/kept/"
            {
                if kept_before_move {
                    format!("refs/cli-git/kept/7 {KEPT_OID}\n")
                } else {
                    String::new()
                }
            } else {
                return Err(format!(
                    "fake real git received an unknown query: {arguments}"
                ));
            };
            let bytes: Vec<u8> = stdout.clone().into_bytes();
            return Ok(RealGitRun {
                outcome: ProcessOutcome {
                    exit_code: 0.0,
                    signal: None,
                    stdout,
                    stderr: String::new(),
                    duration_ms: 0.0,
                },
                stdout_bytes: CapturedBytes(bytes),
            });
        };
    }
}

/// Build the stand-in real-Git runner for one world.
impl FakeWorld {
    /// What:
    /// `runner()` builds a `FakeRunner` pointing at this world's shared state.
    /// Why:
    /// the workload asks the fake world for its real-Git runner instead of real Git.
    pub(crate) fn runner(&self) -> FakeRunner {
        return FakeRunner {
            shared: Arc::clone(&self.shared),
        };
    }
}
