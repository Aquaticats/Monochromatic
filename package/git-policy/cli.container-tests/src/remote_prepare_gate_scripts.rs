//! What:
//!  The whole-gate and checks-only scripts a rented machine runs.
//! Why:
//!  One script unpacks the tree,
//!  installs workspace dependencies,
//!  starts the checks beside the gate,
//!  fetches crates and runs the gate program;
//!  a round mending one check needs only the checks script.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateScriptOf({ archivePath, checksDeadlineSeconds, fetchedCommit }), checksScriptOf(...)
//! ```

/// Import the path of the folder that holds the build contexts,
/// which the account has to own.
use crate::image_retention_scratch::NATIVE_SCRATCH_RELATIVE_PATH;
/// What:
/// imports RENTED_ACCOUNT_HOME,
/// RENTED_MACHINE_ROOT,
/// RENTED_PNPM_PREFIX.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_MACHINE_ROOT,
    RENTED_PNPM_PREFIX,
};
/// What:
/// imports checks_start_lines_of,
/// mark_line_of,
/// sampler_lines_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_check_lines::{
    checks_start_lines_of,
    mark_line_of,
    sampler_lines_of,
};
/// Import the lines that get the gate's program.
use crate::remote_prepare_gate_program_lines::gate_program_lines_of;
/// What:
/// imports CHECK_END_MARK,
/// GATE_END_MARK,
/// GATE_PROGRAM_BUILD_LINE,
/// GATE_PROGRAM_WORDS,
/// LAUNCHER_PATH_NODE_SCRIPT,
/// RE.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    GATE_END_MARK,
    LAUNCHER_PATH_NODE_SCRIPT,
    RENTED_CHECK_CRATE_MANIFESTS,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    STAMP_FILTER,
    check_source_name_of,
    line_as_the_account,
};
/// What:
/// imports crate::remote_prepare_gate_tree_lines::gate_tree_lines_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_tree_lines::gate_tree_lines_of;
/// What:
/// imports RENTED_CRATE_DIR,
/// RENTED_GIT_PREFIX,
/// RENTED_NODE_PREFIX,
/// RENTED_REPOSITORY_DIR.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::{
    RENTED_CRATE_DIR,
    RENTED_GIT_PREFIX,
    RENTED_NODE_PREFIX,
    RENTED_REPOSITORY_DIR,
};
/// Import the step functions,
/// which time and name each step and run one beside another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stepFunctionLinesOf, stepHereLinesOf, stepBesideLinesOf, stepWaitLineOf } from './remote_prepare_steps_beside_each_other';
/// ```
use crate::remote_prepare_steps_beside_each_other::{
    step_beside_lines_of,
    step_function_lines_of,
    step_here_lines_of,
    step_wait_line_of,
};
/// Import the timeline mark set before the program is seen to.
use crate::remote_ready_program_delivery::PROGRAM_START_MARK;
/// Import the mark a checks script writes its commit behind.
use crate::remote_verdict_checks_machine::CHECKS_COMMIT_MARK;
/// What:
/// imports crate::rented_commit_shell_quote::shell_quote.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_commit_shell_quote::shell_quote;
/// What:
/// imports crate::rented_commit_source::RentedFetchedCommit.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_commit_source::RentedFetchedCommit;

/// What:
///  `launcher_path_line` returns the line that exports the launcher-computed checkout search path.
/// Why:
///  The account runs the Node program and every later Pants call reads this PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launcherPathLineOf() { return `export PATH="$(${lineAsTheAccount({ line: `node --input-type=module-typescript -e ${shellQuote(LAUNCHER_PATH_NODE_SCRIPT)}` })})"`; }
/// ```
fn launcher_path_line() -> String {
    let node_words: String = format!(
        "node --input-type=module-typescript -e {}",
        shell_quote(LAUNCHER_PATH_NODE_SCRIPT)
    );
    return format!(
        "export PATH=\"$({})\"",
        line_as_the_account(node_words.as_str())
    );
}

/// What:
///  `check_crates_lines_of` returns the line that writes the account's Cargo settings,
///  then one download line per manifest the checks need.
/// Why:
///  The checks run Cargo offline,
///  and a fresh machine holds none of their crates.
///  They also build every crate and its tests at once.
///  With debugging data and incremental caches that filled a disk of 50 GB,
///  so the settings turn both off,
///  as the gate's own containers do.
///  A file carries them,
///  because Pants hands a task only the environment variables its target names.
///  The lines name the manifests from the repository folder,
///  where both scripts stand at that point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkCratesLines = () => [settingsLine, ...RENTED_CHECK_CRATE_MANIFESTS.map((manifest) => lineAsTheAccount(`cargo fetch --locked --manifest-path ${manifest}`))];
/// ```
fn check_crates_lines_of() -> Vec<String> {
    let settings: String = line_as_the_account(&format!(
        "sh -c {}",
        shell_quote(&format!(
            "printf '%s\\n' '[build]' 'incremental = false' '[profile.dev]' 'debug = 0' > {RENTED_ACCOUNT_HOME}/.cargo/config.toml"
        ))
    ));
    let mut lines: Vec<String> = vec![settings];
    lines.extend(RENTED_CHECK_CRATE_MANIFESTS.iter().map(|manifest| {
        return line_as_the_account(&format!("cargo fetch --locked --manifest-path {manifest}"));
    }));
    return lines;
}

/// What:
///  `gate_path_export` returns the PATH export the gate and checks scripts share.
/// Why:
///  Pinned Node,
///  pnpm,
///  built Git and cargo programs lead the machine's search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `export PATH=${RENTED_NODE_PREFIX}/bin:${RENTED_PNPM_PREFIX}:${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
fn gate_path_export() -> String {
    return format!(
        "export PATH={RENTED_NODE_PREFIX}/bin:{RENTED_PNPM_PREFIX}:{RENTED_GIT_PREFIX}/bin:{RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
    );
}

/// What:
///  `tree_step_name_of` names the step that lays the tree down.
///  `Option<&RentedFetchedCommit>` is a borrowed commit or `None`;
///  `&'static str` is a text baked into the program.
/// Why:
///  A reader of the steps sees whether the tree came from a commit or from the pushed snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeStepNameOf = (fetched?: RentedFetchedCommit) => fetched ? 'commit-checkout' : 'snapshot-unpack';
/// ```
fn tree_step_name_of(fetched_commit: Option<&RentedFetchedCommit>) -> &'static str {
    // `is_some` asks whether there is a commit.
    if fetched_commit.is_some() {
        return "commit-checkout";
    }
    return "snapshot-unpack";
}

/// What:
///  `gate_script_of` returns the script a rented machine runs for a whole gate.
/// Why:
///  It lays down the tree,
///  starts the checks beside the gate and returns the gate's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateScriptOf({ archivePath, checksDeadlineSeconds, fetchedCommit }): string
/// ```
pub fn gate_script_of(
    archive_path: &str,
    checks_deadline_seconds: u64,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    // `Some(...)` is the present value of an optional.
    return gate_script_with(
        archive_path,
        Some(checks_deadline_seconds),
        fetched_commit,
        None,
    );
}

/// What:
///  `gate_script_without_checks_of` returns the gate script of a machine whose checks run elsewhere.
/// Why:
///  its stages then have the machine to themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateScriptWithoutChecksOf({ archivePath, fetchedCommit }): string
/// ```
pub fn gate_script_without_checks_of(
    archive_path: &str,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    // `None` is the absent one:
    // no check has a deadline here.
    return gate_script_with(archive_path, None, fetched_commit, None);
}

/// The gate script,
/// with the checks in it when a deadline for them is given,
/// and with the program built elsewhere when the machine can find a copy at `ready_program`.
pub fn gate_script_with(
    archive_path: &str,
    checks_deadline_seconds: Option<u64>,
    fetched_commit: Option<&RentedFetchedCommit>,
    ready_program: Option<&str>,
) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("set -o pipefail"),
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
        format!("export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
        gate_path_export(),
        String::from("ulimit -n \"$(ulimit -Hn)\""),
        format!(": > {RENTED_GATE_LOG}"),
    ];
    // The preparation emptied the timeline; this script appends to it.
    lines.extend(step_function_lines_of("the-gate-script"));
    lines.push(mark_line_of("unpack-start"));
    lines.extend(step_here_lines_of(
        tree_step_name_of(fetched_commit),
        gate_tree_lines_of(archive_path, fetched_commit),
    ));
    lines.extend(vec![
        mark_line_of("unpack-end"),
        mark_line_of("install-start"),
    ]);
    // The crates are fetched beside the install of the Node packages: neither needs the other.
    let mut fetch: Vec<String> = vec![format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR))];
    fetch.extend(check_crates_lines_of());
    fetch.extend(vec![
        format!("cd {}", shell_quote(RENTED_CRATE_DIR)),
        line_as_the_account("cargo fetch --locked"),
        line_as_the_account("cargo fetch --locked --manifest-path ../cli.fuzz/Cargo.toml"),
    ]);
    lines.extend(step_beside_lines_of("cargo-fetch", fetch));
    lines.push(format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR)));
    lines.extend(step_here_lines_of(
        "pnpm-install",
        vec![line_as_the_account("pnpm install --frozen-lockfile")],
    ));
    // The gate program runs as root and makes build contexts below this folder; the checks run as the account and make theirs
    // there too. Whoever comes first owns the folder, and the account cannot write into one of root, so the account makes it.
    lines.extend(step_here_lines_of(
        "launcher-build",
        vec![
            launcher_path_line(),
            line_as_the_account(
                "pants --no-pantsd export-codegen //package/environment/launcher:build",
            ),
            line_as_the_account(&format!("mkdir --parents {NATIVE_SCRATCH_RELATIVE_PATH}")),
        ],
    ));
    // The checks and the gate's program need every crate.
    lines.push(step_wait_line_of("cargo-fetch"));
    lines.push(mark_line_of("install-end"));
    lines.extend(sampler_lines_of());
    // `if let` runs only for a present deadline.
    if let Some(deadline) = checks_deadline_seconds {
        lines.push(mark_line_of("checks-start"));
        lines.extend(checks_start_lines_of("checks_process", deadline));
    }
    lines.extend(vec![
        format!("cd {}", shell_quote(RENTED_CRATE_DIR)),
        mark_line_of(PROGRAM_START_MARK),
    ]);
    lines.extend(gate_program_lines_of(ready_program, RENTED_GATE_LOG));
    lines.extend(vec![
        mark_line_of("gate-start"),
        String::from("set +e"),
        format!(
            "cd {} && \"$gate_program\" 2>&1 | {STAMP_FILTER} | tee --append {RENTED_GATE_LOG}",
            shell_quote(RENTED_CRATE_DIR)
        ),
        String::from("gate_status=$?"),
        String::from("set -e"),
        format!(
            "printf '%s %s%s\\n' \"$(date +%s)\" '{GATE_END_MARK}' \"$gate_status\" | tee --append {RENTED_GATE_LOG}"
        ),
        mark_line_of("gate-status"),
        format!(
            "printf '%s\\n' \"$gate_status\" > {}/rented-gate-status",
            RENTED_MACHINE_ROOT
        ),
    ]);
    if checks_deadline_seconds.is_some() {
        lines.extend(vec![
            String::from(
                "for checks_pid in $checks_process; do wait \"$checks_pid\" || true; done",
            ),
            format!("cat {RENTED_GATE_CHECKS_LOG} >> {RENTED_GATE_LOG}"),
            mark_line_of("checks-end"),
        ]);
    }
    lines.extend(vec![String::from("exit \"$gate_status\""), String::new()]);
    return lines.join("\n");
}

/// What:
///  `checks_script_of` returns the script a rented machine runs when only the checks are asked for.
/// Why:
///  A round mending a check lays the pushed tree down itself and reads back every check mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksScriptOf({ archivePath, checksDeadlineSeconds, fetchedCommit }): string
/// ```
pub fn checks_script_of(
    archive_path: &str,
    checks_deadline_seconds: u64,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    return checks_script_with(archive_path, checks_deadline_seconds, fetched_commit, false);
}

/// What:
///  `checks_script_beside_a_gate_of` returns the checks script of the machine beside a gate.
/// Why:
///  what the gate checks stays the same,
///  so the checks get what the gate's own script gave them:
///  the Cargo and rustup homes,
///  every file descriptor the machine allows and the fuzz package's downloads.
///  It also names the commit it checked out,
///  which the gate compares with its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksScriptBesideAGateOf({ archivePath, checksDeadlineSeconds, fetchedCommit }): string
/// ```
pub fn checks_script_beside_a_gate_of(
    archive_path: &str,
    checks_deadline_seconds: u64,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    return checks_script_with(archive_path, checks_deadline_seconds, fetched_commit, true);
}

/// The checks script,
/// with what a call beside a gate adds.
fn checks_script_with(
    archive_path: &str,
    checks_deadline_seconds: u64,
    fetched_commit: Option<&RentedFetchedCommit>,
    beside_a_gate: bool,
) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        gate_path_export(),
        format!(": > {RENTED_GATE_CHECKS_LOG}"),
    ];
    lines.extend(step_function_lines_of("the-checks-script"));
    lines.push(mark_line_of("unpack-start"));
    // A second machine that runs only checks takes the homes and the descriptor limit the gate's script sets.
    if beside_a_gate {
        lines.extend(vec![
            format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
            format!("export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
            String::from("ulimit -n \"$(ulimit -Hn)\""),
        ]);
    }
    lines.extend(step_here_lines_of(
        tree_step_name_of(fetched_commit),
        gate_tree_lines_of(archive_path, fetched_commit),
    ));
    lines.push(mark_line_of("unpack-end"));
    // The crates are fetched beside the install of the Node packages: neither needs the other.
    let mut fetch: Vec<String> = vec![format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR))];
    fetch.extend(check_crates_lines_of());
    // Beside a gate the checks' machine also fetches what the gate's own machine fetches for the fuzz crate.
    if beside_a_gate {
        fetch.push(line_as_the_account(
            "cargo fetch --locked --manifest-path package/git-policy/cli.fuzz/Cargo.toml",
        ));
    }
    lines.extend(step_beside_lines_of("cargo-fetch", fetch));
    lines.push(format!("cd {}", shell_quote(RENTED_REPOSITORY_DIR)));
    lines.extend(step_here_lines_of(
        "pnpm-install",
        vec![line_as_the_account("pnpm install --frozen-lockfile")],
    ));
    lines.extend(step_here_lines_of(
        "launcher-build",
        vec![
            launcher_path_line(),
            line_as_the_account(
                "pants --no-pantsd export-codegen //package/environment/launcher:build",
            ),
        ],
    ));
    lines.push(step_wait_line_of("cargo-fetch"));
    lines.push(mark_line_of("checks-start"));
    lines.extend(checks_start_lines_of(
        "checks_process",
        checks_deadline_seconds,
    ));
    // After the line above,
    // which empties the checks log.
    if beside_a_gate && fetched_commit.is_some() {
        let head_words: String = line_as_the_account(&format!(
            "git -C {} rev-parse HEAD",
            shell_quote(RENTED_REPOSITORY_DIR)
        ));
        lines.push(format!(
            "printf '%s {CHECKS_COMMIT_MARK} %s\\n' \"$(date +%s)\" \"$({head_words})\" >> {RENTED_GATE_CHECKS_LOG}"
        ));
    }
    lines.extend(vec![
        String::from("for checks_pid in $checks_process; do wait \"$checks_pid\" || true; done"),
        String::from("checks_failed=0"),
    ]);
    for &task in crate::remote_prepare_gate_script_words::RENTED_GATE_CHECK_TASKS {
        let source_name: String = check_source_name_of(task);
        lines.push(format!(
            "if ! grep --quiet ' {CHECK_END_MARK} {source_name} 0$' {RENTED_GATE_CHECKS_LOG}; then checks_failed=1; fi"
        ));
    }
    lines.extend(vec![
        mark_line_of("checks-end"),
        String::from("exit \"$checks_failed\""),
        String::new(),
    ]);
    return lines.join("\n");
}
