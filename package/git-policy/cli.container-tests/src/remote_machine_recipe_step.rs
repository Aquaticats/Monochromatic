//! One guest recipe step started through the injected program runner.

/// Import the guest backend record that spells the recipe step's `mvm` words.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the bound the recipe step runs under,
/// longer than a host command's own bound.
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the guest driver refusal type a failed or timed-out recipe step answers with.
use crate::guest_options_error::GuestDriverError;
/// Import the recipe request record and the builder of its `mvm` argument words.
use crate::guest_options_recipe_step::{
    GuestRecipeStepRequest,
    guest_recipe_argument_words,
};
/// Import the failed-step last-lines reader and the step text builders.
///
/// What:
///     `last_lines` trims the last ten non-empty lines,
///     `step_text_of` names a command and `timeout_refusal` spells the expired bound;
///     their sibling `failed_step_refusal` adds a kept-log path this step does not use.
/// Why:
///     a refused recipe step quotes the same tail and timeout text as another step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lastLines, stepTextOf, timeoutRefusal } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_rented_try::guest_script_step_ending::{
    last_lines,
    step_text_of,
    timeout_refusal,
};
/// Import the command outcome record the runner answers with.
use crate::release_smoke_running_a_command::CommandOutcome;
/// Import the injectable program runner trait the recipe step runs through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the masking helper that hides provider identities in one reported line.
use crate::remote_machine_step_text_masking::mask_step_line;
/// Import the filesystem path type used to find the logs the recipe named.
use std::path::Path;

/// Run one recipe step and refuse a nonzero or stopped step.
///
/// What:
///     `fn run_guest_recipe_step` builds the recipe command,
///     streams its live log lines to the report and refuses a timeout or nonzero exit.
/// Why:
///     the task must show mvm's wait lines while it runs and repeat mvm's reason when it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGuestRecipeStep({ runner, name, logDirectory, step, extraArgumentWords, backend, report });
/// ```
pub fn run_guest_recipe_step<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    name: &str,
    log_directory: &str,
    step: &str,
    extra_argument_words: &[String],
    backend: &GuestBackend,
    report: &mut dyn FnMut(&str),
) -> Result<(), GuestDriverError> {
    let request: GuestRecipeStepRequest = GuestRecipeStepRequest {
        name: name.to_owned(),
        log_directory: log_directory.to_owned(),
        step: step.to_owned(),
        extra_argument_words: extra_argument_words.to_vec(),
    };
    let args: Vec<String> = guest_recipe_argument_words(&request, backend);
    let mut emit = |line: &str| {
        let masked: String = mask_step_line(line, name);
        report(masked.as_str());
    };
    let outcome: CommandOutcome =
        runner.run_command_with_lines("node", args.as_slice(), RECIPE_STEP_TIMEOUT_MS, &mut emit);
    let command: String = step_text_of("node", args.as_slice());
    if outcome.timed_out {
        return Err(GuestDriverError::new(refusal_with_tail(
            timeout_refusal(command.as_str(), RECIPE_STEP_TIMEOUT_MS),
            &outcome,
            log_directory,
            name,
        )));
    }
    if outcome.status != 0 {
        return Err(GuestDriverError::new(refusal_with_tail(
            format!("the guest recipe's {step} step exited {}", outcome.status),
            &outcome,
            log_directory,
            name,
        )));
    }
    return Ok(());
}

/// Append the last lines a failed step wrote,
/// preferring the logs the recipe named to the recipe's own stack trace.
///
/// What:
///     `fn refusal_with_tail` joins the headline with the masked failure tail when there is one.
/// Why:
///     the task's error holds mvm's own reason rather than only the step's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tail = failureTail(outcome, logDirectory, name);
/// return tail.length === 0 ? headline : `${headline}, and the last lines it wrote are:\n${tail.join('\n')}`;
/// ```
fn refusal_with_tail(
    headline: String,
    outcome: &CommandOutcome,
    log_directory: &str,
    name: &str,
) -> String {
    let tail: Vec<String> = failure_tail(outcome, log_directory, name);
    if tail.is_empty() {
        return headline;
    }
    return format!(
        "{headline}, and the last lines it wrote are:\n{}",
        tail.join("\n")
    );
}

/// Collect the masked last lines of the failed command's own output.
///
/// What:
///     `fn failure_tail` reads each log named with `see <name>`,
///     then falls back to the captured output streams.
/// Why:
///     mvm writes its refusal into the recipe's log file,
///     while the recipe's own stack trace only names that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const log of referencedLogNames(combined)) lines.push(...maskedLines(log));
/// return lines.length > 0 ? lines : maskedLines(captured);
/// ```
fn failure_tail(
    outcome: &CommandOutcome,
    log_directory: &str,
    name: &str,
) -> Vec<String> {
    let combined: String = format!("{}\n{}", outcome.stdout, outcome.stderr);
    let mut masked: Vec<String> = Vec::new();
    for log_name in referenced_log_names(combined.as_str()) {
        let path = Path::new(log_directory).join(log_name.as_str());
        let Ok(written) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in last_lines(written.as_str()) {
            let line_masked: String = mask_step_line(line.as_str(), name);
            if !masked.contains(&line_masked) {
                masked.push(line_masked);
            }
        }
    }
    if !masked.is_empty() {
        return masked;
    }
    let source: &str = if outcome.stderr.trim().is_empty() {
        outcome.stdout.as_str()
    } else {
        outcome.stderr.as_str()
    };
    for line in last_lines(source) {
        masked.push(mask_step_line(line.as_str(), name));
    }
    return masked;
}

/// Find every `see <log>` filename a recipe failure named.
///
/// What:
///     `fn referenced_log_names` scans the captured text for `see ` followed by one filename.
/// Why:
///     the recipe's `host` and `hostCapture` name their log with `; see <log>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...text.matchAll(/see ([^,\s'";()\[\]{}]+)/g)].map((match) => match[1]);
/// ```
fn referenced_log_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut offset: usize = 0;
    while let Some(found) = text[offset..].find("see ") {
        let start: usize = offset + found + "see ".len();
        let mut end: usize = start;
        for character in text[start..].chars() {
            if character.is_whitespace() || ",'\";()[]{}".contains(character) {
                break;
            }
            end += character.len_utf8();
        }
        let candidate: &str = &text[start..end];
        let safe_name: bool = !candidate.is_empty()
            && !candidate.contains('/')
            && !candidate.contains("..")
            && !names.iter().any(|name| return name == candidate);
        if safe_name {
            names.push(candidate.to_owned());
        }
        offset = end.max(offset + found + "see ".len());
    }
    return names;
}
