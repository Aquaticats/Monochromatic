//! What:
//!  Replay the committed mutation container option fixtures against the Rust modules.
//! Why:
//!  Every captured normal and rejected input from the TypeScript source is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the disk-weight arguments and cgroup support corpus.
#[path = "container_options_fixture_cases/disk_weight.rs"]
mod disk_weight;
/// Replay of the shared container limit corpus.
#[path = "container_options_fixture_cases/limits.rs"]
mod limits;
/// Shared fixture reading and result comparison helpers.
#[path = "container_options_fixture_cases/support.rs"]
mod support;
/// Replay of the systemd-run argument corpus.
#[path = "container_options_fixture_cases/systemd_run.rs"]
mod systemd_run;
/// Replay of the campaign task argument corpus.
#[path = "container_options_fixture_cases/task_arguments.rs"]
mod task_arguments;
/// Replay of the container user namespace corpus.
#[path = "container_options_fixture_cases/user.rs"]
mod user;
