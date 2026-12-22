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

use crate::concurrent_git_read_target::{
    GitReadTarget,
    RealGitRun,
    RunningRealGit,
};
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ProcessOutcome,
};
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
use crate::workload_service_death_operations::{
    DeathServiceFuture,
    ServiceDeathService,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::MutexGuard;

/// Recording service stand-in.
pub(crate) struct FakeService {
    shared: Arc<FakeShared>,
}

impl FakeService {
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

impl ServiceDeathService for FakeService {
    fn restart<'a>(&'a self, fault: Option<&'a str>) -> DeathServiceFuture<'a> {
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
                    format!(
                        "monochromatic-git-policy-cli-service: test fault at {point}\n"
                    )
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
        return Box::pin(async move { return outcome; });
    }

    fn restart_after_exit(&self) -> DeathServiceFuture<'_> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::RestartAfterExit);
        return Box::pin(async { return Ok(()); });
    }

    fn log(&self) -> String {
        return lock_state(self.shared.as_ref()).log.clone();
    }

    fn stall(&self) -> Result<(), String> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Stall);
        return Ok(());
    }

    fn resume(&self) -> Result<(), String> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Resume);
        return Ok(());
    }

    fn kill(&self) -> DeathServiceFuture<'_> {
        lock_state(self.shared.as_ref())
            .events
            .push(ServiceCall::Kill);
        return Box::pin(async { return Ok(()); });
    }
}

/// Build the recording service boundary for one world.
impl FakeWorld {
    pub(crate) fn service(&self) -> FakeService {
        return FakeService {
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Stand-in real-Git runner over the captured fixed answers.
pub(crate) struct FakeRunner {
    shared: Arc<FakeShared>,
}

impl RunningRealGit for FakeRunner {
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
                return Err(format!("fake real git received an unknown query: {arguments}"));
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
    pub(crate) fn runner(&self) -> FakeRunner {
        return FakeRunner {
            shared: Arc::clone(&self.shared),
        };
    }
}
