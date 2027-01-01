//! What:
//!  The pure invariant checker for one scenario run.
//! Why:
//!  A scenario observation reduces to violations without reading Git,
//!  the filesystem,
//!  the clock,
//!  or starting a service,
//!  so its verdict is reproducible from fixed inputs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checkInvariants, describeContent, sameContent } from './invariant-fixture.ts';
//! ```

/// Import the observation records the checker reads.
/// What:
///     These are the typed shapes the observation gatherer produces from real repositories.
/// Why:
///     The checker reads only typed fields and never raw event or Git text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type {
///   AttemptObservation,
///   ContentState,
///   HookObservation,
///   LandingObservation,
///   PathLanding,
///   RunObservation,
///   Violation,
/// } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::{
    AttemptObservation,
    ContentState,
    HookObservation,
    LandingObservation,
    PathLanding,
    RunObservation,
    Violation,
};
/// Import JavaScript number spelling and whitespace trimming for exact diagnostic text.
/// What:
///     `javascript_number_to_string` spells exit codes like `String(exitCode)`,
///     and `trim_javascript_whitespace` trims fsck output like `String.prototype.trim`.
/// Why:
///     Rust formatting and trimming differ at negative zero and Unicode spaces,
///     and fixture replay compares diagnostic text exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptNumberToString, trimJavaScriptWhitespace } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  Number of code units shown for digests and commit IDs in diagnostics.
/// Why:
///  The TypeScript checker slices both fields to this short prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_DIGEST = 12;
/// ```
const SHORT_DIGEST: usize = 12;

/// What:
///  Take a prefix of at most a JavaScript code-unit count.
/// Why:
///  JavaScript `slice(0, 12)` counts UTF-16 code units,
///  while Rust chars count Unicode scalar values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptPrefix(text: string, maxCodeUnits: number): string {
///   return text.slice(0, maxCodeUnits);
/// }
/// ```
fn javascript_prefix(
    text: &str,
    max_code_units: usize,
) -> String {
    // What: Build an owned `String` by appending whole scalar values whose UTF-16 width fits.
    // Why: `String` is the owned sibling of `&str`; diagnostics outlive the borrowed observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output: String = String::new();
    let mut used_code_units: usize = 0;
    for character in text.chars() {
        let width: usize = character.len_utf16();
        if used_code_units + width > max_code_units {
            break;
        }
        output.push(character);
        used_code_units += width;
    }
    // What: Return the collected prefix.
    // Why: Callers embed it in violation subjects and digests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///  Render content for diagnostics as `absent` or a short `sha256:` digest.
/// Why:
///  Violation details need a compact summary of absent or present content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeContent(content: ContentState): string {
///   return content.state === 'absent' ? 'absent' : `sha256:${content.digest.slice(0, 12)}`;
/// }
/// ```
pub fn describe_content(content: &ContentState) -> String {
    // What: Match the content state to build either the absent word or a prefixed short digest.
    // Why: Rust match extracts the digest from the present variant while covering both states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const description = content.state === 'absent' ? 'absent' : `sha256:${content.digest.slice(0, 12)}`;
    // ```
    let description: String = match content {
        ContentState::Absent => {
            // What: `to_owned` copies the literal into an owned `String`.
            // Why: The return type owns its text past this call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 'absent'
            // ```
            "absent".to_owned()
        }
        ContentState::Present {
            digest,
        } => {
            // What: Format the short digest prefix with its algorithm name.
            // Why: Diagnostics distinguish present content from a missing path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // `sha256:${javascriptPrefix(digest, SHORT_DIGEST)}`
            // ```
            let prefix: String = javascript_prefix(digest, SHORT_DIGEST);
            format!("sha256:{prefix}")
        }
    };
    // What: Return the rendered description.
    // Why: Callers embed it in worktree and landed-bytes details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return description;
    // ```
    return description;
}

/// What:
///  Compare two content states by absence or digest.
/// Why:
///  Worktree and landed content checks only care whether both are absent or carry one digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameContent(left: ContentState, right: ContentState): boolean {
///   if (left.state === 'absent' || right.state === 'absent') {
///     return left.state === right.state;
///   }
///   return left.digest === right.digest;
/// }
/// ```
pub fn same_content(
    left: &ContentState,
    right: &ContentState,
) -> bool {
    match (left, right) {
        (ContentState::Absent, ContentState::Absent) => {
            // What: Both absent states are equal.
            // Why: A missing path expected missing is preserved.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
        (
            ContentState::Present {
                digest: left_digest,
            },
            ContentState::Present {
                digest: right_digest,
            },
        ) => {
            // What: Present states match when their SHA-256 digests match.
            // Why: Equal digests represent equal file bytes without retaining bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return left.digest === right.digest;
            // ```
            return left_digest == right_digest;
        }
        _ => {
            // What: One absent and one present state differ.
            // Why: A missing path cannot satisfy present content and vice versa.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
    }
}

/// What:
///  Build one violation record with owned text fields.
/// Why:
///  Every branch reports the same typed three-field shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function violation({ invariant, subject, detail }: Violation): Violation {
///   return { invariant, subject, detail };
/// }
/// ```
fn violation(
    invariant: &str,
    subject: &str,
    detail: &str,
) -> Violation {
    // What: `to_owned` copies the borrowed invariant name into an owned `String`.
    // Why: Violations outlive the temporary strings that formed their subjects and details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   invariant: invariant,
    //   subject: subject,
    //   detail: detail,
    // };
    // ```
    return Violation {
        invariant: invariant.to_owned(),
        subject: subject.to_owned(),
        detail: detail.to_owned(),
    };
}

/// What:
///  Check every invariant that applies to one landed commit.
/// Why:
///  A successful or killed attempt with one landing must prove branch,
///  scope,
///  bytes,
///  remote containment,
///  hook facts and signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkLanding(attempt: AttemptObservation, landing: LandingObservation): Violation[]
/// ```
fn check_landing(
    attempt: &AttemptObservation,
    landing: &LandingObservation,
) -> Vec<Violation> {
    // What: Start with an empty list of typed violations; `Vec<T>` is the growable sibling of `[T; N]` and `&[T]`.
    // Why: Branches append in the fixed TypeScript report order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violations: Violation[] = [];
    // ```
    let mut violations: Vec<Violation> = Vec::new();
    let oid_prefix: String = javascript_prefix(&landing.oid, SHORT_DIGEST);
    let subject: String = format!("{} {oid_prefix}", attempt.label);
    // What: Collect changed paths outside the attempt's selected paths as borrowed strings.
    // Why: `&str` borrows from the observation without copying each path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outside = landing.changedPaths.filter(path => !attempt.selectedPaths.includes(path));
    // ```
    let mut outside: Vec<&str> = Vec::new();
    for changed_path in &landing.changed_paths {
        if !attempt.selected_paths.contains(changed_path) {
            outside.push(changed_path.as_str());
        }
    }
    // What: Collect landed path records with no acceptable content match.
    // Why: Each unacceptable path produces its own `landed-bytes` violation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrongBytes = landing.paths.filter(path => !path.acceptable.some(c => sameContent(c, path.landed)));
    // ```
    let mut wrong_paths: Vec<&PathLanding> = Vec::new();
    for path_landing in &landing.paths {
        let mut accepted: bool = false;
        for candidate in &path_landing.acceptable {
            if same_content(&path_landing.landed, candidate) {
                accepted = true;
                break;
            }
        }
        if !accepted {
            wrong_paths.push(path_landing);
        }
    }
    if !landing.on_expected_branch {
        violations.push(violation(
            "landed-branch",
            &subject,
            "the branch HEAD named at invocation does not reach the landed commit",
        ));
    }
    if !outside.is_empty() {
        let detail: String = format!("changes unselected paths {}", outside.join(", "));
        violations.push(violation("landed-scope", &subject, &detail));
    }
    for path_landing in wrong_paths {
        // What: Build the accepted-content descriptions for this unacceptable path.
        // Why: The violation detail lists every accepted content the landed bytes missed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accepted = path.acceptable.map(describeContent).join(' or ');
        // ```
        let mut accepted_descriptions: Vec<String> = Vec::new();
        for acceptable in &path_landing.acceptable {
            accepted_descriptions.push(describe_content(acceptable));
        }
        let accepted_text: String = accepted_descriptions.join(" or ");
        let landed_text: String = describe_content(&path_landing.landed);
        let detail: String = format!("landed {landed_text}, accepted {accepted_text}");
        let path_subject: String = format!("{subject} {}", path_landing.path);
        violations.push(violation("landed-bytes", &path_subject, &detail));
    }
    let succeeded: bool = attempt.exit_code == 0;
    // What: Clone the optional hook record and fall back to an empty record.
    // Why: Missing hook facts behave like an empty object and leave checks inactive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hooks = landing.hooks ?? {};
    // ```
    let hook_facts: HookObservation = landing.hooks.clone().unwrap_or_default();
    if succeeded
        && attempt.requires_remote
        && !landing.remote_contains
        && !landing.on_amended_published_history
    {
        violations.push(violation(
            "remote-contains",
            &subject,
            "the remote branch does not reach the landed commit after exit 0",
        ));
    }
    if succeeded
        && attempt.requires_remote
        && !landing.remote_contains
        && landing.on_amended_published_history
        && !attempt.push_rejection_surfaced
    {
        violations.push(violation(
            "push-rejection-surfaced",
            &subject,
            "the commit landed on an amended published history, but exit 0 surfaced no non-fast-forward auto-push rejection",
        ));
    }
    if hook_facts.editor_trailer == Some(false) {
        violations.push(violation(
            "editor-trailer",
            &subject,
            "the landed message lacks the trailer the message editor appended",
        ));
    }
    if succeeded
        && let Some(records) = hook_facts.after_commit_records
        && records != 1
    {
        let detail: String =
            format!("the service settled {records} push records for the landed commit");
        violations.push(violation("after-commit-work-once", &subject, &detail));
    }
    if hook_facts.signature_valid == Some(false) {
        violations.push(violation(
            "signature-valid",
            &subject,
            "git verify-commit rejected the landed commit",
        ));
    }
    // What: Return the collected violations.
    // Why: The attempt check appends them in landing order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return violations;
    // ```
    return violations;
}

/// What:
///  Check landing count,
///  event issues and landing contents for one attempt.
/// Why:
///  Every attempt must have an outcome consistent with its landings and events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAttempt(attempt: AttemptObservation): Violation[]
/// ```
fn check_attempt(attempt: &AttemptObservation) -> Vec<Violation> {
    let count: usize = attempt.landings.len();
    // What: Start with an empty string for the landed-once failure message.
    // Why: An empty message means the landing count is acceptable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let countProblem = '';
    // ```
    let mut count_problem: String = String::new();
    if attempt.killed {
        if count > 1 {
            count_problem = format!("killed attempt landed {count} times");
        }
    } else if attempt.exit_code == 0 {
        if count != 1 {
            count_problem = format!("exited 0 but landed {count} times");
        }
    } else if let Some(event_oid) = attempt.landed_event_oid.as_deref() {
        let names_landing: bool = count == 1 && attempt.landings[0].oid.as_str() == event_oid;
        if !names_landing {
            count_problem =
                format!("commit-landed names {event_oid} but history has {count} landings");
        }
    } else if count != 0 {
        // What: Spell the exit code like JavaScript `String(exitCode)`.
        // Why: Captured diagnostic text compares byte for byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const exitText = String(attempt.exitCode);
        // ```
        let exit_text: String = javascript_number_to_string(f64::from(attempt.exit_code));
        count_problem =
            format!("exited {exit_text} without commit-landed but landed {count} times");
    }
    let mut violations: Vec<Violation> = Vec::new();
    if !count_problem.is_empty() {
        violations.push(violation("landed-once", &attempt.label, &count_problem));
    }
    for issue in &attempt.event_issues {
        violations.push(violation("exit-events", &attempt.label, issue));
    }
    if count == 1 {
        for landing in &attempt.landings {
            for found in check_landing(attempt, landing) {
                violations.push(found);
            }
        }
    }
    // What: Return the collected attempt violations.
    // Why: The run checker appends them in attempt order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return violations;
    // ```
    return violations;
}

/// What:
///  Check every invariant of one scenario run.
/// Why:
///  The returned violations decide a scenario's pass or fail verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkInvariants(observation: RunObservation): Violation[]
/// ```
pub fn check_invariants(observation: &RunObservation) -> Vec<Violation> {
    // What: Collect violations in the fixed TypeScript report order.
    // Why: The runner and captured fixtures compare the ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violations: Violation[] = [];
    // ```
    let mut violations: Vec<Violation> = Vec::new();
    for attempt in &observation.attempts {
        for found in check_attempt(attempt) {
            violations.push(found);
        }
    }
    for auxiliary in &observation.auxiliaries {
        if auxiliary.must_succeed && auxiliary.exit_code != 0 {
            let exit_text: String = javascript_number_to_string(f64::from(auxiliary.exit_code));
            let detail: String = match auxiliary.stderr_tail.as_deref() {
                Some(tail) => format!("exited {exit_text}: {tail}"),
                None => format!("exited {exit_text}"),
            };
            violations.push(violation("command-succeeds", &auxiliary.label, &detail));
        }
        for issue in &auxiliary.event_issues {
            violations.push(violation("exit-events", &auxiliary.label, issue));
        }
    }
    for entry in &observation.worktree {
        if !same_content(&entry.expected, &entry.actual) {
            let detail: String = format!(
                "expected {}, found {}",
                describe_content(&entry.expected),
                describe_content(&entry.actual)
            );
            violations.push(violation("worktree-preserved", &entry.path, &detail));
        }
    }
    for entry in &observation.staged {
        if entry.expected_by_harness {
            continue;
        }
        if entry.reverts_landed_content {
            violations.push(violation(
                "index-no-revert",
                &entry.path,
                "the real index stages content a landed commit replaced",
            ));
        } else {
            violations.push(violation(
                "index-matches-head",
                &entry.path,
                "the real index differs from HEAD without a harness write",
            ));
        }
    }
    for leftover in &observation.leftovers {
        violations.push(violation("no-leftovers", leftover, "remains after the run"));
    }
    for record in &observation.unsettled_work {
        violations.push(violation(
            "after-commit-work-settles",
            record,
            "the service did not finish this after-commit record",
        ));
    }
    // What: Trim fsck output with JavaScript whitespace rules.
    // Why: Leading or trailing spaces and newlines alone do not make fsck unclean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = observation.fsck.output.trim();
    // ```
    let fsck_output: &str = trim_javascript_whitespace(&observation.fsck.output);
    if !(observation.fsck.exit_code == 0 && fsck_output.is_empty()) {
        let exit_text: String = javascript_number_to_string(f64::from(observation.fsck.exit_code));
        let detail: String = format!("exit {exit_text}: {fsck_output}");
        violations.push(violation("fsck-clean", "repository", &detail));
    }
    for expectation in &observation.expectations {
        if !expectation.holds {
            violations.push(violation(
                &expectation.name,
                "scenario",
                &expectation.detail,
            ));
        }
    }
    // What: Return the complete ordered violation list.
    // Why: An empty list means the scenario passed every invariant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return violations;
    // ```
    return violations;
}

/// What:
///  Unit tests of the invariant checker and pure verdict.
/// Why:
///  Keeps the ported TypeScript unit tests in a companion test file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see commit_invariants_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_invariants_tests.rs"]
mod tests;
