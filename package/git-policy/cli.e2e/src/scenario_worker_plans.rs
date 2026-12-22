//! What:
//!  Public entry point for the scenario helper port.
//! Why:
//!  Scenario definitions and the parent runtime can import the repository option helpers and
//!  worker plans from one module path matching `scenario-helper-fixture.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import {
//!   seedTexts, workerPaths, repositoryOptions, disjointPlans, rewritePaths,
//!   startWorkers, finishAll, runDisjointWorkers, runSequentialWorkers,
//! } from './scenario-helper-fixture';
//! ```

/// What:
///  Re-export repository option defaults and seed text synthesis.
/// Why:
///  `repositoryOptions` and `seedTexts` live beside the option override record.
pub use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    SEED_TEXT_BYTES,
    repository_options,
    seed_texts,
};
/// What:
///  Re-export worker plans,
///  rewrites,
///  starts,
///  finishes and scenario run helpers.
/// Why:
///  Scenario workloads call these functions through one stable module name.
pub use crate::scenario_worker_plans_workers::{
    ScenarioWorkerPlansError,
    WorkerPlan,
    disjoint_plans,
    finish_all,
    rewrite_paths,
    run_disjoint_workers,
    run_sequential_workers,
    start_workers,
    worker_paths,
};
