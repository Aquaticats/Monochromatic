//! The one-shot cached decision asked for a table-hit start:
//! the pending request,
//! its non-blocking poll,
//! and the publication it makes when the answer lands.

/// Import the owned path type of the requested track.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     the request keeps the path after the caller's borrow ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the receiver and the non-blocking error of the answer channel.
/// What:
///     `Receiver` reads the actor's one-shot answer;
///     `TryRecvError` says empty or closed without waiting.
/// Why:
///     the engine loop polls the answer while audio keeps running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a MessagePort with a non-blocking read.
/// ```
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// Import the cached decision type the actor answers with.
/// What:
///     `Decision` is the true-peak level and kind the cache holds for one track.
/// Why:
///     a table-hit start needs its cached peak without opening its page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decision = { gain: number; kind: number; peak: number | null; seconds: number | null };
/// ```
use truepeak_core::Decision;

/// Import the controller whose methods this module extends.
/// What:
///     `Controller` owns the pending request and the peak generation.
/// Why:
///     a stale answer must not overwrite the current track's deck line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Controller } from "./controller";
/// ```
use crate::controller::Controller;

/// What:
///     `PendingStartDecision` pairs a table-hit start's cached decision request with its answer channel and generation.
/// Why:
///     The controller polls the answer without waiting so the deck line still shows the cached peak for a track
///     whose page was never opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingStartDecision = { path: string; generation: number; answer: Receiver<Decision | null> };
/// ```
pub(crate) struct PendingStartDecision {
    /// The track whose cached decision was requested.
    pub(crate) path: PathBuf,
    /// The peak generation that was current when the request was sent.
    pub(crate) generation: u64,
    /// The receiver of the actor's one-shot decision answer.
    pub(crate) answer: Receiver<Option<Decision>>,
}

/// Start-decision methods added to `Controller`.
impl Controller {
    /// What:
    ///     `pub(crate) fn request_start_decision(&mut self, path, generation)` asks the cache actor for one
    ///     table-hit start's cached decision without waiting.
    /// Why:
    ///     The gain table holds only the gain,
    ///     so the deck line needs the cached peak requested by message;
    ///     a busy actor must never delay a start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestStartDecision(path: string, generation: number): void {
    ///   const answer = this.peaks.requestDecisionWithWake(path, Worker.current);
    ///   this.pendingStartDecision = answer ? { path, generation, answer } : null;
    /// }
    /// ```
    pub(crate) fn request_start_decision(
        &mut self,
        path: &std::path::Path,
        generation: u64,
    ) {
        // What:     Queue one path decision lookup and keep its receiver while it waits for the actor.
        // Why:      The controller loop polls the answer later; a closed actor leaves no pending request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = this.peaks.requestDecisionWithWake(path, Worker.current);
        // this.pendingStartDecision = answer ? { path, generation, answer } : null;
        // ```
        match self
            .peaks
            .request_decision_with_wake(path, std::thread::current())
        {
            Some(answer) => {
                self.pending_start_decision = Some(PendingStartDecision {
                    path: path.to_path_buf(),
                    generation,
                    answer,
                });
            }
            None => {
                self.pending_start_decision = None;
                tracing::debug!("start decision lookup skipped because the cache actor is closed");
            }
        }
    }

    /// What:
    ///     `pub(crate) fn poll_start_decision(&mut self) -> bool` takes a landed table-hit decision and publishes
    ///     its measure for the deck line and row.
    /// Why:
    ///     The engine loop calls this without blocking so the peak arrives by message after a fast start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollStartDecision(): boolean {
    ///   const pending = this.pendingStartDecision; if (!pending) return false;
    ///   const result = pending.answer.tryRead();
    ///   if (result.empty) return false;
    ///   this.pendingStartDecision = null;
    ///   if (!result.closed && pending.generation === this.peakGeneration && result.value)
    ///     this.publishDecisionMeasure(pending.path, result.value);
    ///   return true;
    /// }
    /// ```
    pub(crate) fn poll_start_decision(&mut self) -> bool {
        // What:     Borrow the pending request and read its answer without blocking.
        // Why:      The audio loop must keep running while the cache actor is busy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.pendingStartDecision; if (!pending) return false;
        // const answer = pending.answer.tryRead();
        // ```
        let Some(pending) = self.pending_start_decision.as_ref() else {
            return false;
        };
        let answer_decision = match pending.answer.try_recv() {
            Ok(decision) => decision,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                // What:     Forget a closed answer channel.
                // Why:      A closed cache leaves the deck and rows as they are.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pendingStartDecision = null; return true;
                // ```
                self.pending_start_decision = None;
                tracing::debug!("start decision answer channel closed");
                return true;
            }
        };
        // What:     Take the finished request out of the pending slot.
        // Why:      Its answer is ready, so no later poll should apply it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = this.pendingStartDecision; this.pendingStartDecision = null;
        // ```
        let Some(finished) = self.pending_start_decision.take() else {
            return false;
        };
        // What:     Publish the cached decision only when it still belongs to the current track.
        // Why:      A stale answer from a previous start must not overwrite the current deck line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (finished.generation === this.peakGeneration && decision) this.publishDecisionMeasure(finished.path, decision);
        // ```
        if finished.generation == self.peak_generation
            && let Some(decision) = answer_decision
        {
            self.publish_decision_measure(&finished.path, &decision);
        } else if answer_decision.is_none() {
            tracing::debug!(
                path = %finished.path.display(),
                "start decision lookup found no cached decision"
            );
        }
        return true;
    }
}
