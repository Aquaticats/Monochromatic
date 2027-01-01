#![cfg(windows)]
//! What:
//! Checks that the Windows worker holds its own job object and that a child and
//! a grandchild the worker starts both end after the worker exits normally and
//! after it is killed from outside.
//! Why:
//! The owner chose that the worker creates the job object and assigns itself before starting children;
//! only real processes on Windows show both endings clean up.

use monochromatic_empty_home as _;

mod worker_job_object_fixtures;

/// Import the fixture that runs the two ending tests and the helper role.
/// What:
/// `check_worker_ending` starts a worker and its descendants and checks they end;
/// `run_helper_role_from_environment` dispatches the spawned test binary's role.
/// Why:
/// This file names the two tests and holds the helper test entry the fixture spawns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerEnding, checkWorkerEnding, runHelperRoleFromEnvironment } from './worker_job_object_fixtures/mod.ts';
/// ```
use crate::worker_job_object_fixtures::{
    WorkerEnding,
    check_worker_ending,
    run_helper_role_from_environment,
};

/// What:
/// Runs the normal-exit arm of the worker's job-object test.
/// Why:
/// When the worker exits by itself,
/// its job handle closes and must end its child and grandchild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('job object ends child and grandchild when worker exits normally', () => checkWorkerEnding('exits-normally'));
/// ```
#[test]
fn a_worker_holding_its_job_object_ends_its_children_and_grandchildren_when_it_exits_normally() {
    // `check_worker_ending` runs the worker, verifies both descendants are alive, lets it exit normally and checks both end.
    check_worker_ending(WorkerEnding::ExitsNormally);
}

/// What:
/// Runs the killed-worker arm of the worker's job-object test.
/// Why:
/// When the worker is killed from outside,
/// Windows closes its job handle and must end its child and grandchild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('job object ends child and grandchild when worker is killed', () => checkWorkerEnding('killed'));
/// ```
#[test]
fn a_worker_holding_its_job_object_ends_its_children_and_grandchildren_when_it_is_killed() {
    // `check_worker_ending` runs the worker, verifies both descendants are alive, kills it and checks both end.
    check_worker_ending(WorkerEnding::Killed);
}

/// What:
/// The test entry point the fixture's spawned helper processes run with a role variable.
/// Why:
/// One test binary plays the worker,
/// its child and its grandchild in separate processes,
/// and this test does nothing during an ordinary test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('worker and its descendants helper role', () => runHelperRoleFromEnvironment());
/// ```
#[test]
fn worker_and_its_descendants_helper_role() {
    // `run_helper_role_from_environment` returns immediately unless a helper role variable is set.
    run_helper_role_from_environment();
}
