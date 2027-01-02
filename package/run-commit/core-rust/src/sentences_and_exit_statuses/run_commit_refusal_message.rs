//! What:
//!     The sentences `run-commit` prints when no provider offer can run a job.
//! Why:
//!     Each sentence names every refused offer and every passed-over offer,
//!     in
//!     the order tried,
//!     with the `--needs-vm` hint.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-refusal-message.ts: NEEDS_VM_HINT, runCommitNoOfferMessage, runCommitExhaustedMessage
//! ```

/// What:
///     Advice naming the flag that lets a job which needs one rent a virtual
///     machine.
/// Why:
///     Both refusal messages end with this same advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEEDS_VM_HINT = 'declare a need only a virtual machine meets with --needs-vm when the job needs one';
/// ```
pub const NEEDS_VM_HINT: &str =
    "declare a need only a virtual machine meets with --needs-vm when the job needs one";

/// What:
///     Builds the message naming every passed-over offer when no provider offer
///     can run a job.
/// Why:
///     A person reads which offers were passed over and in what order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitNoOfferMessage({ machineName, passovers }): string
/// ```
pub fn run_commit_no_offer_message(
    machine_name: &str,
    passovers: &[String],
) -> String {
    // What: the clause naming passed-over offers, empty when none was recorded.
    // Why: the sentence joins it to the machine name before the hint.
    let passed_over = if passovers.is_empty() {
        String::new()
    } else {
        format!("; passed over: {}", passovers.join("; "))
    };
    return format!(
        "mvm run-commit: no provider offer can run this job for {machine_name}{passed_over}; {NEEDS_VM_HINT}"
    );
}

/// What:
///     Builds the message naming each refused provider and each passed-over
///     offer when every provider attempt refused.
/// Why:
///     A person reads every refusal and passover before deciding where to rent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitExhaustedMessage({ fullName, passovers, refusals }): string
/// ```
pub fn run_commit_exhausted_message(
    full_name: &str,
    passovers: &[String],
    refusals: &[String],
) -> String {
    // What: the clause naming passed-over offers, empty when none was recorded.
    // Why: the sentence joins it after the refusals.
    let passed_over = if passovers.is_empty() {
        String::new()
    } else {
        format!("; passed over: {}", passovers.join("; "))
    };
    return format!(
        "mvm run-commit could not create {full_name} on any provider: {}{passed_over}; {NEEDS_VM_HINT}",
        refusals.join("; ")
    );
}
