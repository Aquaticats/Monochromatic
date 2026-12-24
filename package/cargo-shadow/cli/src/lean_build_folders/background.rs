//! What:
//! The jobs a run's mechanism step started to remove build folders in the background.
//! Why:
//! The whole-folder step sets folders aside and returns so Podman and the other steps run without waiting
//! for thousands of folder deletions;
//! the run joins every job after its mechanisms and prints their final collections.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class BackgroundRemovals { add(job: FolderRemovalJob): void; finish(): FolderJobResult[] }
//! ```

/// The job handle and its result.
use super::removal_job::{
    FolderJobResult,
    FolderRemovalJob,
};
/// The mutex holding the jobs.
use std::sync::Mutex;

/// What:
/// The background removal jobs of one run.
/// Why:
/// One registry is held by the run context so every mechanism step can add a job,
/// and the run joins them all at the end.
#[derive(Default)]
pub struct BackgroundRemovals {
    /// The jobs started by this run.
    jobs: Mutex<Vec<FolderRemovalJob>>,
}

/// What a background registry does.
impl BackgroundRemovals {
    /// What:
    /// `pub fn new() -> BackgroundRemovals` makes an empty registry.
    /// Why:
    /// A run makes one at its start,
    /// and a control of one mechanism makes its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): BackgroundRemovals { return new BackgroundRemovals() }
    /// ```
    pub fn new() -> BackgroundRemovals {
        return BackgroundRemovals {
            jobs: Mutex::new(Vec::new()),
        };
    }

    /// What:
    /// `pub fn add(&self, job: FolderRemovalJob)` adds one started job to this run.
    /// Why:
    /// The mechanism returns its early summary and the run joins the job at its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(job: FolderRemovalJob): void { this.jobs.push(job) }
    /// ```
    pub fn add(
        &self,
        job: FolderRemovalJob,
    ) {
        self.jobs
            .lock()
            .expect("background job list is not poisoned")
            .push(job);
    }

    /// What:
    /// `pub fn finish(&self) -> Vec<FolderJobResult>` joins every job and answers their final results in order.
    /// Why:
    /// A run that reaches its deadline gets a job that stopped starting new deletions;
    /// the result names what was left in the trash rather than counting it removed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): FolderJobResult[] { const jobs = this.jobs.splice(0); return jobs.map((job) => job.finish()) }
    /// ```
    pub fn finish(&self) -> Vec<FolderJobResult> {
        let jobs: Vec<FolderRemovalJob> = {
            let mut guard = self
                .jobs
                .lock()
                .expect("background job list is not poisoned");
            std::mem::take(&mut *guard)
        };
        let mut results: Vec<FolderJobResult> = Vec::with_capacity(jobs.len());
        for job in jobs {
            results.push(job.finish());
        }
        return results;
    }
}
