//! What:
//!  The sampler,
//!  timeline mark and detached check-start lines a rented gate script writes.
//! Why:
//!  The sampler records memory and containers every second,
//!  each step writes one timeline mark,
//!  and each check runs in its own subshell that catches its status and prints a mark.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // samplerLinesOf(), markLineOf({ mark }), wordsLineOf({ words }), checksStartLinesOf({ checksProcess, checksDeadlineSeconds })
//! ```

/// What:
/// imports the check marks,
/// Pants words,
/// paths,
/// quoting helpers and account wrapper this module repeats.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    CHECK_PROGRAM_WORDS,
    RENTED_GATE_CHECK_TASKS,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
    STAMP_FILTER,
    check_path_assignment,
    check_source_name_of,
    line_as_the_account,
    words_line_of,
};
/// What:
/// imports git_policy_rented_try::rented_commit_shell_quote::shell_quote.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// What:
///  `MEMORY_IN_USE_AWK` reads the machine's memory in use in MiB from `/proc/meminfo`.
/// Why:
///  The samples file's second field is this reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_IN_USE_AWK = `awk '/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}' /proc/meminfo`;
/// ```
const MEMORY_IN_USE_AWK: &str = "awk '/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}' /proc/meminfo";

/// What:
///  `CONTAINER_NAMES_WORDS` reads running container names joined by commas.
/// Why:
///  The samples file's third field lists the containers alive at that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_NAMES_WORDS = `podman ps --format '{{.Names}}' | tr '\\n' ','`;
/// ```
const CONTAINER_NAMES_WORDS: &str = "podman ps --format '{{.Names}}' | tr '\\n' ','";

/// What:
///  `SAMPLE_SECONDS` is how often the sampler writes one line.
/// Why:
///  One second is finer than a compile's minutes and costs one awk reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_SECONDS = '1';
/// ```
const SAMPLE_SECONDS: &str = "1";

/// What:
///  `sampler_lines_of` truncates the samples file and starts a background sampler killed on exit.
/// Why:
///  Each call's figures are its own and no sampler outlives its script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function samplerLinesOf(): string[]
/// ```
pub fn sampler_lines_of() -> Vec<String> {
    return vec![
        format!(": > {RENTED_GATE_SAMPLES_FILE}"),
        format!(
            "( while :; do printf '%s %s %s\\n' \"$(date +%s)\" \"$({MEMORY_IN_USE_AWK})\" \"$({CONTAINER_NAMES_WORDS})\" >> {RENTED_GATE_SAMPLES_FILE}; sleep {SAMPLE_SECONDS}; done ) &"
        ),
        String::from("sampler_process=$!"),
        String::from("trap 'kill \"$sampler_process\" 2>/dev/null || true' EXIT"),
    ];
}

/// What:
///  `mark_line_of` returns the shell line writing one timeline mark with the epoch second.
/// Why:
///  A reader places each step by these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markLineOf({ mark }) { return `printf '%s %s\\n' "$(date +%s)" ${shellQuote(mark)} >> ${RENTED_GATE_TIMELINE}`; }
/// ```
pub fn mark_line_of(mark: &str) -> String {
    return format!(
        "printf '%s %s\\n' \"$(date +%s)\" {} >> {RENTED_GATE_TIMELINE}",
        shell_quote(mark)
    );
}

/// What:
///  `checks_start_lines_of` returns the lines starting the checks detached inside the script.
/// Why:
///  The gate runs beside the checks,
///  and each check's own caught status prints its mark even when red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksStartLinesOf({ checksProcess, checksDeadlineSeconds }): string[]
/// ```
pub fn checks_start_lines_of(
    checks_process: &str,
    checks_deadline_seconds: u64,
) -> Vec<String> {
    return checks_start_lines_for_tasks_of(
        checks_process,
        checks_deadline_seconds,
        RENTED_GATE_CHECK_TASKS,
    );
}

/// What:
///  `checks_start_lines_for_tasks_of` returns the detached start lines for the named checks.
/// Why:
///  one GitHub checks job runs one part of the recorded checks on its own machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksStartLinesForTasksOf({ checksProcess, checksDeadlineSeconds, tasks }): string[]
/// ```
pub fn checks_start_lines_for_tasks_of(
    checks_process: &str,
    checks_deadline_seconds: u64,
    tasks: &[&str],
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!(": > {RENTED_GATE_CHECKS_LOG}"),
        format!("{checks_process}=''"),
    ];
    // `path_assignment` puts the repository's package commands first on each check's search path.
    let path_assignment: String = check_path_assignment();
    for &task in tasks {
        let source_name: String = check_source_name_of(task);
        let mut words: Vec<&str> = CHECK_PROGRAM_WORDS.to_vec();
        words.push(task);
        let command: String = words_line_of(words.as_slice());
        // What:     the account runs `env PATH=... timeout ... pants ...`, so the check sees the package commands
        //           and no other variable this script does not already export.
        // Why:      the checks no longer go through the environment launcher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accountLine = lineAsTheAccount(`env ${pathAssignment} timeout ${deadline} ${command}`);
        // ```
        let account_line: String = line_as_the_account(&format!(
            "env {path_assignment} timeout {checks_deadline_seconds} {command}"
        ));
        let quoted_repository: String = shell_quote(
            git_policy_rented_try::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR,
        );
        lines.push(format!(
            "( set -o pipefail; check_status=0; cd {quoted_repository} && {account_line} 2>&1 | {STAMP_FILTER} | tee --append {RENTED_GATE_CHECKS_LOG} || check_status=$?; printf '\\n%s %s %s %s\\n' \"$(date +%s)\" '{CHECK_END_MARK}' '{source_name}' \"$check_status\" | tee --append {RENTED_GATE_CHECKS_LOG} > /dev/null ) & {checks_process}=\"${{{checks_process}}} $!\""
        ));
    }
    return lines;
}
