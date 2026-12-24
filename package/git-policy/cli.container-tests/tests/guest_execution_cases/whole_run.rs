//! Compare the whole guest run lifecycle with the captured TypeScript cases.

use crate::support;

// Import the lifecycle, its step trait and its reporter trait.
// Why: The test drives the production function with recorded steps and lines.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runWholeGuestRun } from './mvm-guest-whole-run.ts';
// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};

// Import the chosen guest and refusal types.
// Why: Both are part of the typed step interface.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// Import JSON value and ordered map types.
// Why: The fixture inputs refusals by step name.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(readFileSync(path, 'utf8'));
// ```
use serde_json::Value;
use std::collections::BTreeMap;

/// The recorded steps of one fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = recordedSteps({ refusals });
/// ```
struct RecordedSteps {
    /// Step names in the order they ran.
    calls: Vec<String>,
    /// Refusal sentences keyed by the step that throws them.
    refusals: BTreeMap<String, String>,
}

impl RecordedSteps {
    /// Run one named step and record it,
    /// refusing when the table names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calls.push(name);
    /// const refusal = refusals[name];
    /// if (refusal !== undefined) throw new Error(refusal);
    /// ```
    fn run_step(
        &mut self,
        name: &str,
    ) -> Result<(), GuestScriptRefusal> {
        // Record the call first, then refuse when this step has a refusal.
        // Why: The fixture checks order and whether later steps were skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push(name);
        // const refusal = refusals[name];
        // if (refusal !== undefined) throw new Error(refusal);
        // ```
        self.calls.push(name.to_owned());
        if let Some(message) = self.refusals.get(name) {
            return Err(GuestScriptRefusal::plain(message.clone()));
        }
        return Ok(());
    }
}

impl GuestRunStepSet for RecordedSteps {
    /// Run the create step.
    fn create(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Record and refuse create as the case asks.
        // Why: A create refusal must leave no destroy call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runStep('create');
        // ```
        return self.run_step("create");
    }

    /// Run the prepare step.
    fn prepare(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Record and refuse prepare as the case asks.
        // Why: A prepare refusal must skip work and still destroy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runStep('prepare');
        // ```
        return self.run_step("prepare");
    }

    /// Run the work step.
    fn work(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Record and refuse work as the case asks.
        // Why: A work refusal must still destroy the guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runStep('work');
        // ```
        return self.run_step("work");
    }

    /// Run the destroy step.
    fn destroy(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Record and refuse destroy as the case asks.
        // Why: A destroy refusal is reported after the work's own refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runStep('destroy');
        // ```
        return self.run_step("destroy");
    }
}

/// The recorded lines of one fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = { log: [], error: [] };
/// ```
struct RecordedReporter {
    /// Lines printed to standard output.
    log: Vec<String>,
    /// Lines printed to standard error.
    error: Vec<String>,
}

impl GuestRunReporter for RecordedReporter {
    /// Record one kept-guest line.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Format the production keep line.
        // Why: The fixture compares its exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        self.log.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    /// Record one no-guest-destroyed line.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Format the production creation-refusal line.
        // Why: The fixture compares its exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        self.error.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    /// Record one destruction-also-failed line.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Format the production fixed-prefix destruction line.
        // Why: The fixture compares its exact text and error String form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
        // ```
        self.error.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// Convert one string list into a JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.map((line) => line);
/// ```
fn line_values(lines: &[String]) -> Value {
    // Build one JSON string per line.
    // Why: The expected record is a JSON array of lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    let mut values: Vec<Value> = Vec::new();
    for line in lines {
        values.push(Value::String(line.clone()));
    }
    return Value::Array(values);
}

/// Convert step calls into a JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// calls;
/// ```
fn call_values(calls: &[String]) -> Value {
    // Reuse the line list builder for the call names.
    // Why: Both are arrays of strings in the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return calls;
    // ```
    return line_values(calls);
}

#[test]
fn whole_run_cases_match_order_keep_guest_lines_and_refusals() {
    let document: Value = support::fixture("whole-run.json");
    for test_case in support::cases(&document) {
        let name: &str = support::field(test_case, "name");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let label: &str = support::field(input, "label");
        let chosen: GuestChosen = GuestChosen {
            name: support::field(&input["chosen"], "name").to_owned(),
            log_dir: support::field(&input["chosen"], "logDir").to_owned(),
        };
        let keep_guest: bool = input["keepGuest"].as_bool().expect("keepGuest flag");
        let mut refusals: BTreeMap<String, String> = BTreeMap::new();
        for (step_name, message) in input["refusals"].as_object().expect("refusals object") {
            refusals.insert(
                step_name.clone(),
                message.as_str().expect("refusal message").to_owned(),
            );
        }
        let mut steps = RecordedSteps {
            calls: Vec::new(),
            refusals,
        };
        let mut reporter = RecordedReporter {
            log: Vec::new(),
            error: Vec::new(),
        };
        let result: Result<(), GuestScriptRefusal> =
            run_whole_guest_run(label, &chosen, keep_guest, &mut steps, &mut reporter);
        let actual_outcome: Value = support::void_outcome(&result);
        assert_eq!(actual_outcome, expected["outcome"], "{name} outcome");
        assert_eq!(call_values(&steps.calls), expected["calls"], "{name} calls");
        assert_eq!(line_values(&reporter.log), expected["log"], "{name} log");
        assert_eq!(
            line_values(&reporter.error),
            expected["error"],
            "{name} error"
        );
    }
}
