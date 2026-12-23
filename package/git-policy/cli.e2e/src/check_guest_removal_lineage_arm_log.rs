//! What:
//!  Reads one pulled removal-lineage arm log against the arm table:
//!  each arm's nextest outcome,
//!  missing claim lines,
//!  and the refusal naming every arm whose run failed or lacked lines.
//! Why:
//!  A green command status is not proof the arms ran;
//!  the refusal must name what nextest reported about each arm,
//!  which is why an arm cancelled after another failure is distinguished from
//!  one that ran and failed without printing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { REMOVAL_LINEAGE_ARMS, armOutcomeIn, requireTheArmsLines } from './removal-lineage-proof-guest-arms-fixture.ts';
//! ```

// What: The shared nextest tag constants and status-line reader.
// Why: Both this driver and the release gate parse the same nextest status lines.
//
// In TS you'd write (pseudocode):
// ```ts
// import { failingTag, passingTag, statusNamesOf } from '../bin/native-release-host-control-requirements.ts';
// ```
/// What:
///     The shared nextest status tags and line reader:
///     `PASSING_TAG` and `FAILING_TAG` are the words a status line carries for a passing and a failing test,
///     and `status_names_of(line, tag)` answers the suite and test each line names for that tag.
/// Why:
///     `arm_outcome_in` reads one arm's outcome from the pulled log through them,
///     so the driver and the release gate parse the same nextest status lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failingTag, passingTag, statusNamesOf } from '../bin/native-release-host-control-requirements.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_requirements::{
    FAILING_TAG,
    PASSING_TAG,
    status_names_of,
};

// What: The guest refusal type with its `GuestDriverError` class name.
// Why: A bad arm log throws the same refusal class the TypeScript driver throws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GuestDriverError } from '../bin/mvm-guest-error.ts';
// ```
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `require_the_arms_lines` refuses a log with any failed or unmarked arm in the `GuestDriverError` class,
///     as the TypeScript driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled arm log does not hold what its arms print: ...; the guest ran the arm without performing it');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// What: The arm table and its suite naming.
// Why: The reading walks the same seven arms and prints their exact test names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVAL_LINEAGE_ARMS, suiteOf, type RemovalLineageArm } from './removal-lineage-proof-guest-arms-fixture.ts';
// ```
/// What:
///     `RemovalLineageArm` is the record of one arm's binary,
///     test name and claim lines;
///     `removal_lineage_arms` answers the seven arms in table order and `suite_of(binary)` names the nextest suite a
///     status line uses for that binary.
/// Why:
///     `require_the_arms_lines` walks those arms and `arm_outcome_in` matches each status line's suite and test against
///     them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_LINEAGE_ARMS, suiteOf, type RemovalLineageArm } from './removal-lineage-proof-guest-arms-fixture.ts';
/// ```
use crate::check_guest_removal_lineage_arm_table::{
    RemovalLineageArm,
    removal_lineage_arms,
    suite_of,
};

// What: The word nextest prints before the status line of a skipped test.
// Why: The status reader maps this third tag to the skipped outcome.
//
// In TS you'd write (pseudocode):
// ```ts
// const SKIPPED_TAG = 'SKIP';
// ```
/// What:
///     `const SKIPPED_TAG: &str` is `SKIP`,
///     the word nextest prints before the status line of a test its filterset skipped.
/// Why:
///     `arm_outcome_in` maps that third tag to `ArmOutcome::Skipped`,
///     which tells a skipped arm apart from one that never printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIPPED_TAG = 'SKIP';
/// ```
const SKIPPED_TAG: &str = "SKIP";

/// What nextest's own status line said one arm did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArmOutcome = 'passed' | 'failed' | 'skipped' | 'unreported';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArmOutcome {
    /// The arm ran and passed.
    Passed,
    /// The arm ran and failed.
    Failed,
    /// The arm's filterset left it out.
    Skipped,
    /// Nextest printed no status line for the arm.
    Unreported,
}

/// What:
///     `impl ArmOutcome` gives the outcome enum its one method `word`,
///     which answers the captured fixture spelling (`passed`,
///     `failed`,
///     `skipped` or `unreported`) for the variant.
/// Why:
///     The refusal sentences and the ported fixture comparisons both use those exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcome; // 'passed' | 'failed' | 'skipped' | 'unreported'
/// ```
impl ArmOutcome {
    /// The fixture spelling of this outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome; // 'passed' | 'failed' | 'skipped' | 'unreported'
    /// ```
    pub fn word(self) -> &'static str {
        // Map each branch to the captured word.
        // Why: Fixture comparisons and sentences use these exact terms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return match self {
            ArmOutcome::Passed => "passed",
            ArmOutcome::Failed => "failed",
            ArmOutcome::Skipped => "skipped",
            ArmOutcome::Unreported => "unreported",
        };
    }
}

/// What nextest printed for one arm,
/// or unreported when no status line names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armOutcomeIn({ log, arm }): ArmOutcome;
/// ```
pub fn arm_outcome_in(
    log: &str,
    arm: &RemovalLineageArm,
) -> ArmOutcome {
    // Walk the log's lines and test each tag in the captured order.
    // Why: The first status line naming this suite and test is the arm's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of log.split('\n')) for (const tag of tags) { ... }
    // ```
    let suite: String = suite_of(arm.binary);
    let tags: [(&str, ArmOutcome); 3] = [
        (PASSING_TAG, ArmOutcome::Passed),
        (FAILING_TAG, ArmOutcome::Failed),
        (SKIPPED_TAG, ArmOutcome::Skipped),
    ];
    for line in log.split('\n') {
        for (tag, outcome) in tags {
            // Parse this line for the current tag.
            // Why: Only a matching status line names this arm's outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = statusNamesOf({ line, tag }).at(0);
            // ```
            let names = status_names_of(line, tag);
            let Some(named) = names.first() else {
                continue;
            };
            if named.suite == suite && named.test == arm.test {
                return outcome;
            }
        }
    }
    // No status line named this arm.
    // Why: The refusal reports a cancelled or unstarted arm as unreported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'unreported';
    // ```
    return ArmOutcome::Unreported;
}

// What: The claim lines an arm owes and the log lacks.
// Why: The refusal counts and names them in the arm's own order.
//
// In TS you'd write (pseudocode):
// ```ts
// function absentLinesOf({ log, arm }): readonly string[];
// ```
/// What:
///     `fn absent_lines_of(log, arm) -> Vec<String>` answers the claim lines in `arm.lines` that do not appear anywhere
///     in the pulled log,
///     in the arm's own order.
/// Why:
///     `require_the_arms_lines` names those missing lines in its refusal,
///     because a claim line counts only as a whole substring of the pulled text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absentLinesOf({ log, arm }): readonly string[] { return arm.lines.filter((line) => !log.includes(line)); }
/// ```
fn absent_lines_of(
    log: &str,
    arm: &RemovalLineageArm,
) -> Vec<String> {
    // Keep each line the log does not contain anywhere.
    // Why: A claim line counts only as a whole substring of the pulled log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arm.lines.filter(line => !log.includes(line));
    // ```
    let mut absent: Vec<String> = Vec::new();
    for line in &arm.lines {
        if !log.contains(line.as_str()) {
            absent.push(line.clone());
        }
    }
    return absent;
}

// What: The subject clause describing what nextest said about one arm.
// Why: Each outcome branch has one captured wording.
//
// In TS you'd write (pseudocode):
// ```ts
// function saidOf({ outcome, test }): string;
// ```
/// What:
///     `fn said_of(outcome, test) -> String` answers the clause that says what nextest reported about one arm:
///     it passed,
///     failed,
///     was skipped,
///     or was never reported,
///     naming the test.
/// Why:
///     `sentence_of` opens each arm's refusal sentence with this clause,
///     and a failed arm and a cancelled arm need different diagnoses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saidOf({ outcome, test }): string { if (outcome === 'unreported') return `nextest never reported the arm ${test}`; ... }
/// ```
fn said_of(
    outcome: ArmOutcome,
    test: &str,
) -> String {
    // Choose the sentence prefix for the recorded outcome.
    // Why: A failed arm and a cancelled arm need different diagnoses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome === 'unreported') return `nextest never reported the arm ${test}`;
    // ...
    // ```
    return match outcome {
        ArmOutcome::Unreported => {
            format!("nextest never reported the arm {test}")
        }
        ArmOutcome::Passed => format!("the arm {test} passed in nextest"),
        ArmOutcome::Failed => format!("the arm {test} failed in nextest"),
        ArmOutcome::Skipped => {
            format!("the arm {test} was skipped in nextest")
        }
    };
}

// What: One sentence naming an arm's outcome and its missing lines.
// Why: A log missing a passing arm's output is told apart from a failed arm.
//
// In TS you'd write (pseudocode):
// ```ts
// function sentenceOf({ arm, outcome, absent }): string;
// ```
/// What:
///     `fn sentence_of(arm, outcome, absent) -> String` joins what nextest said about the arm with how many of the arm's
///     lines the log holds,
///     the absent lines,
///     and for an unreported arm the `--no-fail-fast` remedy.
/// Why:
///     One sentence per red arm builds the multi-arm refusal,
///     and a passing arm whose output is missing is told apart from a failed or cancelled one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceOf({ arm, outcome, absent }): string { return `${saidOf({ outcome, test: arm.test })}, and the log holds ${held} of its ${owed} lines: ${absent.join(', ')}${remedy}`; }
/// ```
fn sentence_of(
    arm: &RemovalLineageArm,
    outcome: ArmOutcome,
    absent: &[String],
) -> String {
    // Start from what nextest said about the arm.
    // Why: Every sentence opens with the arm's recorded status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = saidOf({ outcome, test: arm.test });
    // ```
    let said: String = said_of(outcome, arm.test.as_str());
    if absent.is_empty() {
        return said;
    }
    // Count the lines held against those owed.
    // Why: The refusal says how many of the arm's lines were found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = lines.length - absent.length;
    // ```
    let owed: usize = arm.lines.len();
    let held: usize = owed.saturating_sub(absent.len());
    // Add the remedy only for an arm nextest never reported.
    // Why: A cancelled arm needs the `--no-fail-fast` explanation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remedy = outcome === 'unreported' ? '. A run that stops ...' : '';
    // ```
    let remedy: &str = match outcome {
        ArmOutcome::Unreported => {
            ". A run that stops at a failing arm reports nothing about the arms after it: nextest warns that tests were not run and names --no-fail-fast, and each arm command of this driver carries that word."
        }
        _ => "",
    };
    // Join what nextest said, the held count, the missing lines and the remedy.
    // Why: The sentence is one arm's whole explanation in the multi-arm refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${said}, and the log holds ${held} of its ${owed} lines: ${absent.join(', ')}${remedy}`;
    // ```
    return format!(
        "{said}, and the log holds {held} of its {owed} lines: {}{remedy}",
        absent.join(", ")
    );
}

/// Refuse a pulled arm log that lacks any arm's lines or whose arm failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireTheArmsLines({ log }): void;
/// ```
pub fn require_the_arms_lines(log: &str) -> Result<(), GuestScriptRefusal> {
    // Build one sentence per arm that failed or lacks a line.
    // Why: The refusal reports every red arm in table order as one error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentences = [];
    // for (const arm of REMOVAL_LINEAGE_ARMS) { ... }
    // ```
    let mut sentences: Vec<String> = Vec::new();
    for arm in removal_lineage_arms() {
        // Read the arm's missing lines and nextest outcome.
        // Why: Both decide whether the arm is worth naming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const absent = absentLinesOf({ log, arm });
        // const outcome = armOutcomeIn({ log, arm });
        // ```
        let absent: Vec<String> = absent_lines_of(log, &arm);
        let outcome: ArmOutcome = arm_outcome_in(log, &arm);
        let printed_every_line: bool = absent.is_empty();
        if printed_every_line && outcome != ArmOutcome::Failed {
            continue;
        }
        // Add this arm's sentence in the table's order.
        // Why: Multi-arm refusals preserve the arm order for readers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sentences.push(sentenceOf({ arm, outcome, absent }));
        // ```
        sentences.push(sentence_of(&arm, outcome, absent.as_slice()));
    }
    if sentences.is_empty() {
        return Ok(());
    }
    // Throw the captured GuestDriverError naming every red arm.
    // Why: One refusal describes all missing or failed work at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new GuestDriverError(`the pulled arm log does not hold what its arms print: ${sentences.join('; ')}; the guest ran the arm without performing it`);
    // ```
    return Err(GuestScriptRefusal::guest_driver(format!(
        "the pulled arm log does not hold what its arms print: {}; the guest ran the arm without performing it",
        sentences.join("; ")
    )));
}
