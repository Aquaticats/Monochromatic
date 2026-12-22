//! What:
//!  Shared support for the scenario preparation captured-case controls.
//! Why:
//!  The setup and staging queue tests share one disposable repository builder,
//!  recording stand-ins and fixture normalization.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test support for scenario-setup-fixture.ts and staging-one-at-a-time-fixture.ts
//! ```

/// Include the existing disposable command harness.
/// What:
///     `DisposableCommandHarness` runs exact Git commands through the shared supervisor.
/// Why:
///     Reusing it keeps setup and assertion Git calls on the package's process library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from '../concurrent_repository_fixture_support/concurrent_repository_command_harness.ts';
/// ```
#[path = "../concurrent_repository_fixture_support/concurrent_repository_command_harness.rs"]
pub mod disposable_command_harness;

/// Expose the disposable repository metadata and environment builders.
/// What:
///     This module carries the worker repository trait adapter,
///     directory layout and fixed environment maps.
/// Why:
///     Setup cases share one isolated context shape with the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as repository from './repository.ts';
/// ```
#[path = "repository.rs"]
pub mod repository;

/// Expose real Git setup and fact-reading helpers.
/// What:
///     These functions initialize disposable repositories and read heads,
///     messages,
///     index blobs and tracked paths.
/// Why:
///     Every positive setup case checks real repository effects as well as records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as gitFixtures from './git-fixtures.ts';
/// ```
#[path = "git_fixtures.rs"]
pub mod git_fixtures;

/// Expose normalized captured record types and fixture helpers.
/// What:
///     Invocation and ledger shapes match the committed corpus.
/// Why:
///     One normalization keeps actual and expected records comparable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as records from './records.ts';
/// ```
#[path = "records.rs"]
pub mod records;

/// Expose recording command and process stand-ins.
/// What:
///     The stand-ins delegate to real Git or replay captured exits.
/// Why:
///     Tests pin exact invocations and deterministic failure state transitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as standIns from './stand-ins.ts';
/// ```
#[path = "stand_ins.rs"]
pub mod stand_ins;

/// Expose setup fixture readers and shared assertions.
/// What:
///     These helpers parse the scenario setup corpus and compare recorded state.
/// Why:
///     Seed,
///     amend and staging controls share one parser and comparison shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as setupFixtures from './setup_fixtures.ts';
/// ```
#[path = "setup_fixtures.rs"]
pub mod setup_fixtures;

/// Include the captured constants control.
/// What:
///     This test checks the hook event list,
///     trace change cap and hook disable arguments.
/// Why:
///     Constant drift changes commit setup and replay planning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './setup-constants-cases.ts';
/// ```
#[path = "setup_constants_cases.rs"]
pub mod setup_constants_cases;

/// Include the captured seed trace paths controls.
/// What:
///     These tests replay empty seeds,
///     exact staged bytes,
///     push effects and the rejected Git state.
/// Why:
///     Trace seeding prepares the replay window before workload commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './setup-seed-cases.ts';
/// ```
#[path = "setup_seed_cases.rs"]
pub mod setup_seed_cases;

/// Include the captured amend base controls.
/// What:
///     These tests replay the token-free base commit and the rejected missing path.
/// Why:
///     Amend scenarios depend on the returned base commit and its pushed state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './setup-amend-cases.ts';
/// ```
#[path = "setup_amend_cases.rs"]
pub mod setup_amend_cases;

/// Include the captured partial staging controls.
/// What:
///     These tests replay staged index bytes,
///     tail bytes and a failing wrapper add.
/// Why:
///     Index commit scenarios need the staged blob distinct from the worktree tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './setup-staging-cases.ts';
/// ```
#[path = "setup_staging_cases.rs"]
pub mod setup_staging_cases;

/// Include the captured staging queue controls.
/// What:
///     These tests replay the ordering and failure-release cases of the staging queue.
/// Why:
///     The queue must serialize commands and release the next turn after a throw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './staging-queue-cases.ts';
/// ```
#[path = "staging_queue_cases.rs"]
pub mod staging_queue_cases;
