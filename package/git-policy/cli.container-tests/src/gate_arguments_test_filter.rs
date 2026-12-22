//! What:
//!  The gate task's test filter,
//!  the options left over after the container limits,
//!  and the suite container command words.
//! Why:
//!  `--test-filter <name>` narrows the suite's container to nextest's own name filter,
//!  refuses an empty filter that would run every test,
//!  and names unknown options with their adjacent token.
//!  Captured from `package/git-policy/cli/bin/native-gate-test-filter.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateTestFilterOf, unknownOptionRefusal, suiteCommandOf } from './native-gate-test-filter.ts';
//! ```

/// Import the suite's image run words shared with the Containerfile.
use crate::container_image_containerfile::RUN_ARGUMENTS;
/// Import the verification refusal type.
use crate::gate_arguments_error::NativeVerificationError;

/// The option that names one test filter.
pub const TEST_FILTER_OPTION: &str = "--test-filter";
/// Every option the gate task accepts,
/// as its refusal names them.
pub const ACCEPTED_GATE_OPTIONS: &str = "--memory <size>, --cpus <count>, --pids-limit <count> and --test-filter <name>";
/// The example filter the refusal sentences quote.
const EXAMPLE_FILTER: &str = "--test-filter waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control";

/// What:
///  The test filter one task run was given and every unknown option pair.
/// Why:
///  The runner reads both from one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateTestFilter = { filter?: string; unknown: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateTestFilter {
    /// The filter nextest receives,
    /// absent when none was given.
    pub filter: Option<String>,
    /// Every unknown option,
    /// each with its adjacent token.
    pub unknown: Vec<String>,
}

/// One leftover argument and the token beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OptionPair = { option: string; value?: string };
/// ```
struct OptionPair {
    /// The option or stray argument.
    option: String,
    /// The token beside it,
    /// absent when the option ends the arguments.
    value: Option<String>,
}

/// Split leftover arguments into pairs in command-line order.
fn option_pairs_of(options: &[String]) -> Vec<OptionPair> {
    let mut pairs: Vec<OptionPair> = Vec::new();
    let mut index: usize = 0;
    while index < options.len() {
        let option: String = match options.get(index) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        let value: Option<String> = options.get(index + 1).map(|found| return found.clone());
        pairs.push(OptionPair {
            option,
            value,
        });
        index += 2;
    }
    return pairs;
}

/// Read the filter value of one `--test-filter` pair.
fn filter_value_of(pair: &OptionPair) -> Result<String, NativeVerificationError> {
    let value: &str = match pair.value.as_deref() {
        Some(found) => found,
        None => {
            return Err(NativeVerificationError::new(format!(
                "{TEST_FILTER_OPTION} needs a test name filter as the argument after it, as in {EXAMPLE_FILTER}."
            )));
        }
    };
    if value.is_empty() {
        return Err(NativeVerificationError::new(format!(
            "{TEST_FILTER_OPTION} was given an empty test name filter, which names no test and would leave the suite running every one; give a test's own name, as in {EXAMPLE_FILTER}."
        )));
    }
    return Ok(value.to_string());
}

/// Read the task's test filter out of the leftover options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateTestFilterOf({ options }): GateTestFilter
/// ```
pub fn gate_test_filter_of(
    options: &[String]
) -> Result<GateTestFilter, NativeVerificationError> {
    let pairs: Vec<OptionPair> = option_pairs_of(options);
    let mut filter: Option<String> = None;
    let mut unknown: Vec<String> = Vec::new();
    for pair in &pairs {
        if pair.option == TEST_FILTER_OPTION {
            let chosen: String = filter_value_of(pair)?;
            filter = Some(chosen);
            continue;
        }
        unknown.push(pair.option.clone());
        if let Some(value) = pair.value.as_ref() {
            unknown.push(value.clone());
        }
    }
    return Ok(GateTestFilter {
        filter,
        unknown,
    });
}

/// The refusal text for an option the task does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknownOptionRefusal({ unknown }): string
/// ```
pub fn unknown_option_refusal(unknown: &[String]) -> String {
    return format!(
        "Only {ACCEPTED_GATE_OPTIONS} are accepted, got {}.",
        unknown.join(" ")
    );
}

/// What:
///  The option the task read for the suite's command.
/// Why:
///  It carries the filter that narrows the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SuiteCommandChoice = { filter?: string };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SuiteCommandChoice<'choice> {
    /// The test name filter,
    /// absent when no filter was given.
    pub filter: Option<&'choice str>,
}

/// The words the suite's container receives after its image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suiteCommandOf(choice: { filter?: string }): readonly string[]
/// ```
pub fn suite_command_of(choice: &SuiteCommandChoice<'_>) -> Vec<String> {
    let filter: &str = match choice.filter {
        Some(given) => given,
        None => {
            return Vec::new();
        }
    };
    let mut words: Vec<String> = Vec::new();
    for argument in RUN_ARGUMENTS {
        words.push(argument.to_string());
    }
    words.push(filter.to_string());
    return words;
}

/// Sidecar unit controls for the gate test filter.
#[cfg(test)]
#[path = "gate_arguments_test_filter_tests.rs"]
mod tests;
