//! What:
//!  Kill of a committing agent at the instant its commit landed.
//! Why:
//!  The harness waits for the branch to move,
//!  freezes the service the moment the branch moves and kills the still-alive agent in its exchange with the service,
//!  so the kill does not race the agent's exit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { killWhenLanded } from './landing-kill-fixture.ts';
//! ```

/// Import the branch-move wait result and bounded poll function.
/// What:
///     `BranchMoveWait` is `moved`,
/// `settled` or `timeout`,
/// and `wait_for_branch_move_with` polls the loose branch reference.
/// Why:
///     The landing kill delegates its branch observation to the existing work-record wait rather than duplicating polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForBranchMove } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::{
    POLL_MILLISECONDS,
    RECORD_TIMEOUT_MS,
};
/// What:
///  `BranchMoveWait` is the outcome of waiting for a branch to move,
///  and `wait_for_branch_move_with` waits for that move with an injected clock.
///  Its sibling `wait_for_branch_move` in the same module is the same wait with the real clock.
/// Why:
///  the kill check below waits until the killed commit moved the branch or its bound ran out,
///  using the timeout and poll pause this module imports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForBranchMove } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record_wait::{
    BranchMoveWait,
    wait_for_branch_move_with,
};

/// Import the work-record repository view.
/// What:
///     `WorkRecordRepository` borrows the common directory and branch used for loose ref reads.
/// Why:
///     The branch tip reader takes that view rather than the full scenario repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { commonDir: repository.commonDir, branch: repository.branch }
/// ```
use crate::concurrent_report_work_record::WorkRecordRepository;

/// Import the live scenario repository record.
/// What:
///     `ScenarioRepository` supplies the Git common directory and branch of the landed commit.
/// Why:
///     The landing kill observes the live repository's branch tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the scenario service type for its stall method.
/// What:
///     `ScenarioService` can freeze the scenario's own commit service with `SIGSTOP`.
/// Why:
///     Freezing the service keeps the victim alive while the branch already moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository.service.stall();
/// ```
use crate::concurrent_service::ScenarioService;

/// Import the started attempt type for its kill method.
/// What:
///     `StartedAttempt` exposes `running().is_settled()` and async `kill()`.
/// Why:
///     The victim is the started commit whose process group is killed after the stall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::StartedAttempt;

/// Import boxed future and pin types for the injectable kill boundary.
/// What:
///     `Future` is a value that resolves later and `Pin<Box<_>>` owns it on the heap for awaiting (siblings `Rc` and `Arc`).
/// Why:
///     A trait method returning an async kill needs one object-safe future type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// victim.kill(): Promise<void>
/// ```
use std::future::Future;
/// What:
///  `Pin` fixes a value at its address in memory,
///  so a future holding a borrowed reference can be polled without moving it.
///  Its sibling `Box` alone moves the value when it is moved,
///  which a self-referencing future cannot survive.
/// Why:
///  the trait method below returns a boxed pinned future so the kill can be awaited through a trait object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS engines move their promises freely; Rust needs Pin for this.
/// ```
use std::pin::Pin;

/// Import the duration type for the wait bound.
/// What:
///     `Duration` carries milliseconds for the branch wait deadline and poll pause.
/// Why:
///     Production uses the work-record constants while controls can shorten the timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RECORD_TIMEOUT_MS; POLL_MILLISECONDS
/// ```
use std::time::Duration;

/// What:
///  One agent's commit kill boundary.
/// Why:
///  The landing kill reads settlement and kills the victim through this typed seam,
///  so production reaches `StartedAttempt` while controls can record calls without signalling a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { running: { isSettled(): boolean }; kill(): void }
/// ```
pub trait LandingKillVictim: Send + Sync {
    /// What:
    ///  Report whether the victim's process settled.
    /// Why:
    ///  The branch-move wait ends as settled when the victim exits before the branch moves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// victim.running.isSettled()
    /// ```
    fn is_settled(&self) -> bool;

    /// What:
    ///  Kill the victim and report a signalling refusal.
    /// Why:
    ///  The TypeScript `kill()` throws a missing proof or signal failure to the scenario.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// victim.kill()
    /// ```
    fn kill(&self) -> LandingKillFuture<'_>;
}

/// What:
///  The boxed future a victim kill returns.
/// Why:
///  The trait stays object safe while the scenario awaits the kill inline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<void>
/// ```
pub type LandingKillFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// What:
///  What the landing kill needs from the scenario commit service.
/// Why:
///  Production reaches `ScenarioService::stall` while controls can record or refuse the stall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository.service
/// ```
pub trait LandingKillService: Send + Sync {
    /// What:
    ///  Freeze the service process.
    /// Why:
    ///  A frozen service leaves the victim blocked in its exchange instead of letting it exit first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.stall()
    /// ```
    fn stall(&self) -> Result<(), String>;
}

/// What:
///  Adapt the real started attempt to the kill boundary.
/// Why:
///  Scenario workloads pass their started attempts directly without wrapping them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// victim.kill()
/// ```
impl LandingKillVictim for StartedAttempt {
    /// What:
    ///  Read settlement from the running process handle.
    /// Why:
    ///  The attempt's running handle exposes the same callback the TypeScript fixture passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// victim.running.isSettled()
    /// ```
    fn is_settled(&self) -> bool {
        return self.running().is_settled();
    }

    /// What:
    ///  Await the attempt's own kill behavior.
    /// Why:
    ///  A settled attempt keeps its real outcome and an unsettled one kills its process group.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// victim.kill()
    /// ```
    fn kill(&self) -> LandingKillFuture<'_> {
        return Box::pin(async move {
            return StartedAttempt::kill(self).await;
        });
    }
}

/// What:
///  Adapt the real scenario service to the stall boundary.
/// Why:
///  Scenario repositories own the real service and callers pass it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository.service.stall()
/// ```
impl LandingKillService for ScenarioService {
    /// What:
    ///  Delegate freezing to the scenario service's own stall method.
    /// Why:
    ///  The service pins its child through its pidfd and reports a missing or unproven process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.stall()
    /// ```
    fn stall(&self) -> Result<(), String> {
        return ScenarioService::stall(self);
    }
}

/// What:
///  Wait for the branch to move,
///  freeze the service,
///  and kill the agent.
/// Why:
///  The caller resumes the service after the victim is killed at the landed instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arrival = await killWhenLanded({ context, victim, from });
/// ```
///
/// # Errors
///  Returns the branch read error,
///  the service stall error or the victim kill error.
pub async fn kill_when_landed<V, S>(
    repository: &ScenarioRepository,
    service: &S,
    victim: &V,
    from: &str,
) -> Result<BranchMoveWait, String>
where
    S: LandingKillService + ?Sized,
    V: LandingKillVictim + ?Sized,
{
    // What: Use the shipped work-record timeout and poll pause.
    // Why:  The TypeScript wait polls every millisecond for at most sixty seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // deadline = Date.now() + RECORD_TIMEOUT_MS; ticks(POLL_MILLISECONDS)
    // ```
    let timeout: Duration = Duration::from_millis(RECORD_TIMEOUT_MS);
    let poll: Duration = Duration::from_millis(POLL_MILLISECONDS);
    return kill_when_landed_with(repository, service, victim, from, timeout, poll).await;
}

/// What:
///  Wait for a landing with explicit wait bounds.
/// Why:
///  Controls exercise the timeout and poll paths quickly without changing production behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killWhenLanded with the wait bounds passed to waitForBranchMove
/// ```
pub async fn kill_when_landed_with<V, S>(
    repository: &ScenarioRepository,
    service: &S,
    victim: &V,
    from: &str,
    timeout: Duration,
    poll: Duration,
) -> Result<BranchMoveWait, String>
where
    S: LandingKillService + ?Sized,
    V: LandingKillVictim + ?Sized,
{
    // What: Borrow the work-record view of the scenario repository's branch reference.
    // Why:  The existing branch-tip reader works from the common directory and branch name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { commonDir: repository.commonDir, branch: repository.branch }
    // ```
    let work_repository: WorkRecordRepository<'_> = WorkRecordRepository {
        git_dir: repository.git_dir.as_path(),
        common_dir: repository.common_dir.as_path(),
        branch: repository.branch.as_str(),
    };
    // What: Wait for the branch tip to differ from the pre-start tip or the victim to settle.
    // Why:  A moved branch means the commit landed even if the victim has not yet exited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = await waitForBranchMove({ repository, from, running: victim.running });
    // ```
    let arrival: BranchMoveWait = {
        let settled = || return victim.is_settled();
        let is_settled: &dyn Fn() -> bool = &settled;
        wait_for_branch_move_with(&work_repository, from, is_settled, timeout, poll)
            .map_err(|error| return error.to_string())?
    };
    // What: Freeze the service before killing the victim.
    // Why:  The victim is still alive in its exchange with the service while the branch already moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // service.stall();
    // ```
    service.stall()?;
    // What: Kill the victim through its own kill boundary.
    // Why:  A settled attempt ignores the kill while an in-flight victim is killed at the landed instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // victim.kill();
    // ```
    victim.kill().await?;
    // What: Return the arrival outcome the wait observed.
    // Why:  The scenario expects the victim reached its landed point exactly when the branch moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arrival;
    // ```
    return Ok(arrival);
}

/// What:
///  Captured-fixture controls for landing kills.
/// Why:
///  The cases replay arrival states,
///  call ordering and rejection paths with recording stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // landing_kill_cases.json controls
/// ```
#[cfg(test)]
#[path = "scenario_arrival_barrier_landing_kill_tests.rs"]
mod tests;
