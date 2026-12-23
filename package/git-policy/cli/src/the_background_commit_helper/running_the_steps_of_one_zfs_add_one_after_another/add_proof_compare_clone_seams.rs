//! What:
//!  The points a test can stop the comparison clone's cleanup between the compare record
//!  and the handler's answer and after it.
//! Why:
//!  A killed command leaves whatever stood at the last point it reached,
//!  and a host test stops at each point and runs the next cleanup to prove that state clears itself.
//!  The release uses no stop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = TheReleaseRun; // stop_at returns okay at every point
//! ```

/// What:
///  One point of the comparison clone's unmount and cleanup a test may stop at.
/// Why:
///  Each point names the durable state that stands when the command is killed there,
///  so one control arm per point can prove the next command clears that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompareCloneSeam = 'staging-claim-stands' | 'plan-stands' | 'request-written' | 'handler-answered' | 'staging-cleaned' | 'handler-record-ended' | 'recovery-slot-removed' | 'clone-destroyed';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CompareCloneSeam {
    /// The staging claim and its folder stand before the plan is written.
    StagingClaimStands,
    /// The destruction plan stands before the unmount intent is written.
    PlanStands,
    /// The unmount request was written and waits for the handler.
    RequestWritten,
    /// The handler answered the unmount request before the plan or claim is cleaned.
    HandlerAnswered,
    /// The staging claim and its folder were cleaned after the answer.
    StagingCleaned,
    /// The handler's slot record ended after the unmount.
    HandlerRecordEnded,
    /// The private recovery slot folder was removed.
    RecoverySlotRemoved,
    /// The compare clone was destroyed before the compare-clone record is removed.
    CloneDestroyed,
}

/// What:
///  A stopping point a cleanup run may consult.
/// Why:
///  The release answers okay at every point,
///  while a host control returns a refusal at one point to model the process ending there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheCompareCloneRun { stopAt(point: CompareCloneSeam): void }
/// ```
pub(super) trait TheCompareCloneRun {
    /// Stop at this point,
    /// or go on.
    fn stop_at(
        &self,
        point: CompareCloneSeam,
    ) -> Result<(), String>;
}

/// What:
///  The release's answer,
///  which never stops.
/// Why:
///  A production command must run every point,
///  and this value lets the same code carry no test branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseRun = { stopAt: () => {} };
/// ```
pub(super) struct NoCompareCloneStop;

impl TheCompareCloneRun for NoCompareCloneStop {
    fn stop_at(
        &self,
        _point: CompareCloneSeam,
    ) -> Result<(), String> {
        return Ok(());
    }
}
