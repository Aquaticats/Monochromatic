//! What:
//!  Concurrent commit workloads of the editor,
//!  configured hook,
//!  SSH signing and checker baselines.
//! Why:
//!  The Rust catalog runner and its fixture controls need the same scenario repository options and
//!  actual commit work as the two TypeScript baseline modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { BASELINE_EDITOR_SCENARIOS } from './scenario-baseline-editor-fixture.ts';
//! import { BASELINE_HOOK_SCENARIOS } from './scenario-baseline-hook-fixture.ts';
//! ```

/// Import scenario context and expectation types.
/// What:
///     `ScenarioContext` carries the repository,
/// ledger and seeded source,
///     and `Expectations` is the ordered expectation list a workload returns.
/// Why:
///     These are the typed boundary between the catalog runner and this workload module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};

/// Import the live scenario repository and option records.
/// What:
///     `RepositoryOptions` is the option record repository creation consumes,
/// and `ScenarioRepository` is the live repository the workload acts in.
/// Why:
///     The public entry points match the requested repository option and run signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
};

/// Import the process boundary used to start wrapper Git and answer real-Git queries.
/// What:
///     `ConcurrentWorkerProcess` is the typed trait for starts,
/// byte reads and checked output.
/// Why:
///     Workload controls substitute a deterministic stand-in while production uses the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;

/// Import the seeded random generator.
/// What:
///     `SeededRandom` derives repository seed file bytes and workload rewrites.
/// Why:
///     The repository options depend on the caller's exact scenario fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;

/// Import the shared scenario names.
/// What:
///     The five names are the only scenarios this module accepts.
/// Why:
///     Repository option and workload dispatch reject every other name explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = BASELINE_EDITOR_SCENARIOS.concat(BASELINE_HOOK_SCENARIOS).map((entry) => entry.name);
/// ```
use self::workload_editors_and_hooks_scenario_names::{
    CHECKER_POSITIVE_CONTROL_SCENARIO,
    EDITOR_TRAILER_SCENARIO,
    HOOKS_CONFIG_SCENARIO,
    SIGKILL_AFTER_LANDING_SCENARIO,
    SSH_SIGNING_SCENARIO,
};

/// What:
///  Scenario names this module implements in report order.
/// Why:
///  Rejections list every valid name and tests check dispatch coverage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['baseline-editor-trailer', 'baseline-sigkill-after-landing', 'baseline-hooks-config', 'baseline-ssh-signing', 'baseline-checker-positive-control']
/// ```
pub const SCENARIO_NAMES: [&str; 5] = [
    EDITOR_TRAILER_SCENARIO,
    SIGKILL_AFTER_LANDING_SCENARIO,
    HOOKS_CONFIG_SCENARIO,
    SSH_SIGNING_SCENARIO,
    CHECKER_POSITIVE_CONTROL_SCENARIO,
];

/// What:
///  Build the reject message for an unknown scenario name.
/// Why:
///  Every caller that passes an unsupported name gets the same actionable diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown scenario ${name}; known scenarios: ${names.join(', ')}`);
/// ```
pub(crate) fn unknown_scenario_message(name: &str) -> String {
    return format!(
        "unknown scenario {name} for workload_editors_and_hooks; known scenarios: {}",
        SCENARIO_NAMES.join(", ")
    );
}

/// What:
///  Build the repository options of one assigned baseline scenario.
/// Why:
///  The catalog runner calls this with the scenario name and its exact repository fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random)
/// ```
///
/// # Errors
///  Returns a message for an unknown scenario name or a rejected seed text request.
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    return repository_options_impl::repository_options_for_scenario(name, random);
}

/// What:
///  Run the workload of one assigned baseline scenario.
/// Why:
///  Dispatch keeps one public entry for the catalog while each scenario uses the existing Rust helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run(context)
/// ```
///
/// # Errors
///  Returns the unknown-scenario message or the failure of a commit,
///  Git read,
///  filesystem write or service work wait.
pub async fn run(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    if !SCENARIO_NAMES.contains(&name) {
        return Err(unknown_scenario_message(name));
    }
    let ScenarioContext {
        repository,
        ledger,
        random,
        ..
    } = context;
    if name == EDITOR_TRAILER_SCENARIO {
        return workload_editors_and_hooks_sequence::run_editor_trailer(
            repository,
            ledger,
            random,
            process,
        )
        .await;
    }
    if name == SIGKILL_AFTER_LANDING_SCENARIO {
        return workload_editors_and_hooks_sigkill::run_sigkill_after_landing(
            repository,
            ledger,
            random,
            process,
        )
        .await;
    }
    if name == HOOKS_CONFIG_SCENARIO {
        return workload_editors_and_hooks_sequence::run_hooks_config(
            repository,
            ledger,
            random,
            process,
        )
        .await;
    }
    if name == SSH_SIGNING_SCENARIO {
        return workload_editors_and_hooks_sequence::run_hooked_sequence(
            repository,
            ledger,
            random,
            process,
        )
        .await;
    }
    if name == CHECKER_POSITIVE_CONTROL_SCENARIO {
        return workload_editors_and_hooks_checker::run_checker_positive_control(
            repository,
            ledger,
            random,
            process,
        )
        .await;
    }
    return Err(unknown_scenario_message(name));
}

/// Import the scenario name,
/// path and label constants.
/// What:
///     These constants mirror the TypeScript baseline modules.
/// Why:
///     Dispatch and each workload step read one shared set of exact names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const FILE_BYTES = 400; const EDITED_A_LABEL = 'edited-a'; ...
/// ```
#[path = "workload_editors_and_hooks_scenario_names.rs"]
pub(crate) mod workload_editors_and_hooks_scenario_names;

/// Import the repository option builder.
/// What:
///     The module builds each scenario's option overrides and seed files.
/// Why:
///     Keeping the option table separate leaves dispatch compact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // definition.repository(random)
/// ```
#[path = "workload_editors_and_hooks_repository_options.rs"]
mod repository_options_impl;

/// Import the real-Git adapter over the worker process trait.
/// What:
///     It lets checked Git commands and landed commit reads share the injected process boundary.
/// Why:
///     Workload code never starts a process outside that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // realGit({ repository, args })
/// ```
#[path = "workload_editors_and_hooks_git_process.rs"]
mod git_process;

/// Import the editor,
/// hooked sequence,
/// hooks config and SSH signing workloads.
/// What:
///     These functions combine the existing rewrite,
/// worker and hooks-ignored helpers.
/// Why:
///     The two editor scenarios and three hook scenarios share sequential commit mechanics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario-baseline-editor-fixture.ts and scenario-baseline-hook-fixture.ts
/// ```
#[path = "workload_editors_and_hooks_sequence.rs"]
mod workload_editors_and_hooks_sequence;

/// Import the kill-after-landing workload and its expectation helpers.
/// What:
///     It starts the victim,
/// waits for its push record,
/// kills it and commits the follow-up.
/// Why:
///     The kill baseline has its own arrival branch and expectation text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // sigkillAfterLanding
/// ```
#[path = "workload_editors_and_hooks_sigkill.rs"]
mod workload_editors_and_hooks_sigkill;

/// Import the checker positive control workload.
/// What:
///     It lands one commit and tampers with the repository through real Git.
/// Why:
///     The checker baseline plants the five violations observation must report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // checkerPositiveControl
/// ```
#[path = "workload_editors_and_hooks_checker.rs"]
mod workload_editors_and_hooks_checker;

/// Import the typed fixture readers.
/// What:
///     They deserialize the committed options and workload reference cases.
/// Why:
///     Fixture tests compare typed records instead of untyped JSON trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFile('fixtures/workload-editors-and-hooks/...'))
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_fixture.rs"]
mod workload_editors_and_hooks_fixture;

/// Import the deterministic fake process for workload controls.
/// What:
///     It records invocations and mirrors the captured stand-in answers in process.
/// Why:
///     Rust tests replay captured behavior without Node or shell fixture programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert Node stand-ins in disposable bin folders
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_test_fake_process.rs"]
mod workload_editors_and_hooks_test_fake_process;

/// Import the captured-fixture metadata,
/// options and expectation tests.
/// What:
///     They check options,
///     seed bytes and every kill expectation branch.
/// Why:
///     The reference corpus is the durable oracle for this port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reference fixture controls
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_tests.rs"]
mod workload_editors_and_hooks_tests;

/// Import the disposable repository and file helpers.
/// What:
///     They build isolated roots,
///     environments,
///     repositories and final file listings.
/// Why:
///     Workload controls share one materializer without running live services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // disposable root, environment and file helpers
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_test_fixture_support.rs"]
mod workload_editors_and_hooks_test_fixture_support;

/// Import the captured workload replay tests.
/// What:
///     They replay every captured workload case and rejection path.
/// Why:
///     Success cases,
///     failure controls and rejections must match the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // captured workload controls
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_workload_tests.rs"]
mod workload_editors_and_hooks_workload_tests;

/// Import the live current-service report comparisons.
/// What:
///     They compare captured workload digests,
///     exits and planted violations with the committed TypeScript reports.
/// Why:
///     The existing suite reports are the live oracle for the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // current-service report rows
/// ```
#[cfg(test)]
#[path = "workload_editors_and_hooks_live_report_tests.rs"]
mod workload_editors_and_hooks_live_report_tests;
