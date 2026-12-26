//! What:
//!  The words,
//!  paths and quoting helpers the rented gate script repeats.
//! Why:
//!  The gate and checks scripts share account words,
//!  check task names,
//!  gate program words,
//!  evidence paths and shell word quoting.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ACCOUNT_WORDS, lineAsTheAccount, GATE_PROGRAM_WORDS, CHECK_PROGRAM_WORDS, RENTED_GATE_CHECK_TASKS, checkSourceNameOf, RENTED_GATE_LOG, ...
//! ```

/// What:
/// imports crate::remote_prepare_downloaded_release_constants::RENTED_MACHINE_ACCOUNT.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::RENTED_MACHINE_ACCOUNT;

/// What:
///  `ACCOUNT_WORDS` are the words every account-started line begins with.
/// Why:
///  Root-run steps leave files the account cannot read,
///  so the tree,
///  dependencies and checks run as the machine's account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_WORDS = ['runuser', '--user', 'ubuntu', '--'];
/// ```
pub const ACCOUNT_WORDS: [&str; 4] = ["runuser", "--user", RENTED_MACHINE_ACCOUNT, "--"];

/// What:
///  `LAUNCHER_PATH_NODE_SCRIPT` is the Node program that prints the checkout search path.
/// Why:
///  Both gate scripts give the checks the launcher-computed path before the first Pants run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCHER_PATH_NODE_SCRIPT = 'import { computeEnvironment } from "@monochromatic-dev/environment-launcher/ts"; const computed = await computeEnvironment({ cwd: process.cwd(), env: process.env, root: process.cwd() }); process.stdout.write(computed.path);';
/// ```
pub const LAUNCHER_PATH_NODE_SCRIPT: &str = "import { computeEnvironment } from \"@monochromatic-dev/environment-launcher/ts\"; const computed = await computeEnvironment({ cwd: process.cwd(), env: process.env, root: process.cwd() }); process.stdout.write(computed.path);";

/// What:
///  `GATE_PROGRAM_BUILD_LINE` builds the program that runs the whole gate.
/// Why:
///  The machine's account runs it,
///  because a build folder root made is one the account's later checks cannot write
///  (`doc/troubleshooting/a-root-run-gate-program-creates-a-folder-the-accounts-checks-cannot-write.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_PROGRAM_BUILD_LINE = 'cargo build --locked --manifest-path ../cli.container-tests/Cargo.toml --bin run_remote_verification_program';
/// ```
pub const GATE_PROGRAM_BUILD_LINE: &str = "cargo build --locked --manifest-path ../cli.container-tests/Cargo.toml --bin run_remote_verification_program";

/// What:
///  `GATE_PROGRAM_WORDS` are the words that run the whole gate.
/// Why:
///  The gate script starts this program from the crate folder,
///  as root,
///  and running the built file leaves nothing of root's in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_PROGRAM_WORDS = ['../cli.container-tests/target/debug/run_remote_verification_program'];
/// ```
pub const GATE_PROGRAM_WORDS: [&str; 1] =
    ["../cli.container-tests/target/debug/run_remote_verification_program"];

/// What:
///  `CHECK_END_MARK` marks one check's own end line in the checks' log.
/// Why:
///  A check that fails stops its subshell before any trailing status read;
///  the mark line carries its own caught status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_END_MARK = 'CHECKS-END:';
/// ```
pub const CHECK_END_MARK: &str = "CHECKS-END:";

/// What:
///  `CHECK_PROGRAM_WORDS` are the launcher and Pants words that run one check target.
/// Why:
///  A rented machine has no user manager for systemd scopes,
///  so the checks run through Pants supplied by the launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_PROGRAM_WORDS = ['launcher', 'exec', '--', 'pants', '--no-pantsd', 'export-codegen'];
/// ```
pub const CHECK_PROGRAM_WORDS: [&str; 6] = [
    "launcher",
    "exec",
    "--",
    "pants",
    "--no-pantsd",
    "export-codegen",
];

/// What:
///  `pub use … as …` hands on another module's list under a second name.
///  `RENTED_GATE_CHECK_TASKS` are the check targets the gate starts.
/// Why:
///  A rented gate and a gate on this machine run the same checks,
///  so the list is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { recordedCheckTasks as RENTED_GATE_CHECK_TASKS } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_constants::RECORDED_CHECK_TASKS as RENTED_GATE_CHECK_TASKS;

/// What:
///  `RENTED_CHECK_CRATE_MANIFESTS` are the manifests whose locked crates the checks need.
/// Why:
///  The checks run Cargo offline,
///  so a fresh machine has to hold every crate those manifests lock before the first check starts.
///  `lint.types` checks the wrapper itself,
///  its fuzz package and its bench package,
///  and the `test` targets run the tests of the other crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_CHECK_CRATE_MANIFESTS = ['package/git-policy/cli/Cargo.toml', 'package/git-policy/cli.container-tests/Cargo.toml'];
/// ```
pub const RENTED_CHECK_CRATE_MANIFESTS: [&str; 6] = [
    "package/git-policy/cli/Cargo.toml",
    "package/git-policy/cli.container-tests/Cargo.toml",
    "package/git-policy/cli.e2e/Cargo.toml",
    "package/git-policy/cli.mutation/Cargo.toml",
    "package/git-policy/cli.fuzz/Cargo.toml",
    "package/git-policy/cli.bench/Cargo.toml",
];

/// What:
///  `CHECK_TASK_PACKAGE_PREFIX` is the package prefix the mark drops.
/// Why:
///  A mark names the check by its task name without the package prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_TASK_PACKAGE_PREFIX = '//package/git-policy/cli:';
/// ```
pub const CHECK_TASK_PACKAGE_PREFIX: &str = "//package/git-policy/cli:";

/// What:
///  `CHECK_TASK_SIDECAR_PREFIX` is what a sidecar package's target starts with before its folder's name.
/// Why:
///  The gate prints `cli.e2e.test` and not the whole target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_TASK_SIDECAR_PREFIX = '//package/git-policy/';
/// ```
pub const CHECK_TASK_SIDECAR_PREFIX: &str = "//package/git-policy/";

/// What:
///  `RENTED_GATE_LOG` is the gate's own stamped log path.
/// Why:
///  The script truncates and appends the whole gate stream there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GATE_LOG = `${RENTED_MACHINE_ROOT}/rented-gate.log`;
/// ```
pub const RENTED_GATE_LOG: &str = "/home/ubuntu/git-policy-cli-rented/rented-gate.log";

/// What:
///  `RENTED_GATE_CHECKS_LOG` is the checks' stamped log path.
/// Why:
///  The checks run beside the gate and their lines join the gate's stream at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GATE_CHECKS_LOG = `${RENTED_MACHINE_ROOT}/rented-checks.log`;
/// ```
pub const RENTED_GATE_CHECKS_LOG: &str = "/home/ubuntu/git-policy-cli-rented/rented-checks.log";

/// What:
///  `RENTED_GATE_TIMELINE` is the path of the `<epoch second> <mark>` timeline.
/// Why:
///  Each script step writes one mark so a reader can place the step in time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GATE_TIMELINE = `${RENTED_MACHINE_ROOT}/rented-timeline.log`;
/// ```
pub const RENTED_GATE_TIMELINE: &str = "/home/ubuntu/git-policy-cli-rented/rented-timeline.log";

/// What:
///  `RENTED_GATE_SAMPLES_FILE` is the path of the per-second memory and container samples.
/// Why:
///  The suite's and Clippy's lives and highest memory come from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTED_GATE_SAMPLES_FILE = `${RENTED_MACHINE_ROOT}/rented-samples.txt`;
/// ```
pub const RENTED_GATE_SAMPLES_FILE: &str = "/home/ubuntu/git-policy-cli-rented/rented-samples.txt";

/// What:
///  `GATE_END_MARK` is the line prefix the gate's script stamps when its program answered.
/// Why:
///  The checks' lines appended afterwards are bounded off by this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_END_MARK = 'GATE-END=';
/// ```
pub const GATE_END_MARK: &str = "GATE-END=";

/// What:
///  `STAMP_FILTER` is the awk program that prepends each line's machine epoch second and flushes.
/// Why:
///  Every line of a gate stream is timestamped and visible to a follower at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAMP_FILTER = `awk '{ print systime(), $0; fflush() }'`;
/// ```
pub const STAMP_FILTER: &str = "awk '{ print systime(), $0; fflush() }'";

/// What:
///  `line_as_the_account` prefixes one shell line with the account's runuser words.
/// Why:
///  One helper spells the runuser wrapper the same on every account-started line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineAsTheAccount({ line }) { return `${ACCOUNT_WORDS.join(' ')} ${line}`; }
/// ```
pub fn line_as_the_account(line: &str) -> String {
    return format!("{} {line}", ACCOUNT_WORDS.join(" "));
}

/// What:
///  `check_source_name_of` shortens a check target to the name the gate prints:
///  `lint.types` for a target of the wrapper package,
///  and `cli.e2e.test` for the `test` target of its sidecar `cli.e2e`.
///  `&str` borrows the target and `String` (not `&str`) owns the new name.
/// Why:
///  The mark and the call's own line carry the name,
///  and a second colon would make a reader of `check <name>: exit <n>` split the line early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkSourceNameOf(task: string): string {
///   if (task.startsWith(CHECK_TASK_PACKAGE_PREFIX)) return task.slice(CHECK_TASK_PACKAGE_PREFIX.length);
///   if (task.startsWith(CHECK_TASK_SIDECAR_PREFIX)) return task.slice(CHECK_TASK_SIDECAR_PREFIX.length).replace(':', '.');
///   return task;
/// }
/// ```
pub fn check_source_name_of(task: &str) -> String {
    // What:     `strip_prefix` gives `Some(rest)` when the text starts so, else `None`;
    //           `if let Some(…)` runs its block only for the first. `.to_string()` copies the borrowed rest.
    // Why:      the wrapper package's own targets keep the names they always had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (task.startsWith(prefix)) return task.slice(prefix.length);
    // ```
    if let Some(name) = task.strip_prefix(CHECK_TASK_PACKAGE_PREFIX) {
        return name.to_string();
    }
    // A sidecar's target keeps its folder's name in front.
    if let Some(name) = task.strip_prefix(CHECK_TASK_SIDECAR_PREFIX) {
        return name.replace(':', ".");
    }
    // Any other target is named whole.
    return task.to_string();
}

/// What:
///  `words_line_of` quotes each word and joins them with single spaces.
/// Why:
///  The machine's shell must read each word whole,
///  including words with spaces or punctuation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsLineOf({ words }) { return words.map(shellQuote).join(' '); }
/// ```
pub fn words_line_of(words: &[&str]) -> String {
    let mut quoted: Vec<String> = Vec::new();
    for word in words {
        quoted.push(crate::rented_commit_shell_quote::shell_quote(word));
    }
    return quoted.join(" ");
}
