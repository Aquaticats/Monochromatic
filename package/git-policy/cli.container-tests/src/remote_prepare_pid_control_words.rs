//! What:
//!  The four PID-namespace controls,
//!  their marks,
//!  their environment and the program words each call is started by.
//! Why:
//!  The rented gate runs these four controls on the machine outside the containers,
//!  under the account its programs are written for,
//!  with the suite's statement cleared.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls-the-control-words.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // PID_NAMESPACE_CONTROLS, controlProgramWordsOf, stepEnvironmentWords, controlsRanLineOf
//! ```

/// What:
/// imports RENTED_ACCOUNT_HOME,
/// RENTED_MACHINE_ACCOUNT,
/// RENTED_OPENSSH_PREFIX.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_MACHINE_ACCOUNT,
    RENTED_OPENSSH_PREFIX,
};
/// What:
/// imports RENTED_BTRFS_ROOT,
/// RENTED_GIT_PREFIX,
/// RENTED_TARGET_DIR.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::{
    RENTED_BTRFS_ROOT,
    RENTED_GIT_PREFIX,
    RENTED_TARGET_DIR,
};

/// The existing count reader stays in the rented options summary module.
pub use crate::rented_options_summary::{
    StatedControlCount,
    controls_ran_count_of,
};

/// What:
///  `PidNamespaceControl` is one control's target words and exact nextest name.
/// Why:
///  Three controls live in the library target and one in the executable target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PidNamespaceControl = { readonly targetWords: readonly string[]; readonly control: string };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PidNamespaceControl {
    /// Cargo nextest target selection words.
    pub target_words: &'static [&'static str],
    /// The control's exact nextest name.
    pub control: &'static str,
}

/// What:
///  `LIBRARY_TARGET_WORDS` selects the library target.
/// Why:
///  Three controls are compiled into the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_TARGET_WORDS = ['--lib'];
/// ```
const LIBRARY_TARGET_WORDS: &[&str] = &["--lib"];

/// What:
///  `BINARY_TARGET_WORDS` selects the native binary test target.
/// Why:
///  The commit-from-namespace control lives in the executable target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARY_TARGET_WORDS = ['--test', 'native_binary'];
/// ```
const BINARY_TARGET_WORDS: &[&str] = &["--test", "native_binary"];

/// What:
///  `PID_NAMESPACE_CONTROLS` lists the four controls in the order the step runs them.
/// Why:
///  The suite's image statement covers exactly these four names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PID_NAMESPACE_CONTROLS = [ { targetWords: LIBRARY_TARGET_WORDS, control: '...' }, ... ];
/// ```
pub const PID_NAMESPACE_CONTROLS: [PidNamespaceControl; 4] = [
    PidNamespaceControl {
        target_words: LIBRARY_TARGET_WORDS,
        control: "removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number",
    },
    PidNamespaceControl {
        target_words: LIBRARY_TARGET_WORDS,
        control: "removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::the_pin_names_the_process_and_not_its_number",
    },
    PidNamespaceControl {
        target_words: LIBRARY_TARGET_WORDS,
        control: "running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone",
    },
    PidNamespaceControl {
        target_words: BINARY_TARGET_WORDS,
        control: "service_commit::a_commit_from_a_pid_namespace_lands",
    },
];

/// What:
///  `CONTROL_PASSED_MARK` starts the line written for one passing control.
/// Why:
///  A reader counts pass lines and reads nextest's own PASS line beside each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROL_PASSED_MARK = 'PID NAMESPACE CONTROL PASSED:';
/// ```
pub const CONTROL_PASSED_MARK: &str = "PID NAMESPACE CONTROL PASSED:";

/// What:
///  `CONTROL_FAILED_MARK` starts the line written for one failing control.
/// Why:
///  The reason follows the control's name on the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROL_FAILED_MARK = 'PID NAMESPACE CONTROL FAILED:';
/// ```
pub const CONTROL_FAILED_MARK: &str = "PID NAMESPACE CONTROL FAILED:";

/// What:
///  `CONTROLS_RAN_MARK` starts the step's final count line.
/// Why:
///  The gate's verdict reads the last such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROLS_RAN_MARK = 'PID NAMESPACE CONTROLS RAN:';
/// ```
pub const CONTROLS_RAN_MARK: &str = "PID NAMESPACE CONTROLS RAN:";

/// What:
///  `NEXTEST_PASS_MARK` is the start of nextest's passing test line.
/// Why:
///  A control counts passed only when one PASS line ends with its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_PASS_MARK = 'PASS [';
/// ```
pub const NEXTEST_PASS_MARK: &str = "PASS [";

/// What:
///  `RAN_ELSEWHERE_VARIABLE` is the image variable that lets controls print not-run and pass.
/// Why:
///  The step clears it for every child so no control passes by inheriting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RAN_ELSEWHERE_VARIABLE = 'CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE';
/// ```
pub const RAN_ELSEWHERE_VARIABLE: &str = "CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE";

/// What:
///  `ROOT_CONTROL_PROGRAM` is the program that hands a control to the account when the step is root.
/// Why:
///  The controls are written for an unprivileged account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOT_CONTROL_PROGRAM = 'runuser';
/// ```
pub const ROOT_CONTROL_PROGRAM: &str = "runuser";

/// What:
///  `ACCOUNT_CONTROL_PROGRAM` is the program that applies the step environment when already the account.
/// Why:
///  env clears the image statement and sets the same variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_CONTROL_PROGRAM = 'env';
/// ```
pub const ACCOUNT_CONTROL_PROGRAM: &str = "env";

/// What:
///  `CONTROL_DEADLINE_MILLISECONDS` is the bound on one control's nextest call.
/// Why:
///  A measured cold build of the four controls took 627 seconds,
///  so half an hour is the bound the compile alone needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROL_DEADLINE_MILLISECONDS = 1_800_000;
/// ```
pub const CONTROL_DEADLINE_MILLISECONDS: u64 = 1_800_000;

/// What:
///  `controls_ran_line_of` formats the step's final count line.
/// Why:
///  The verdict parses the first word after the mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlsRanLineOf({ passed }) { return `${CONTROLS_RAN_MARK} ${String(passed)} of ${String(PID_NAMESPACE_CONTROLS.length)}`; }
/// ```
pub fn controls_ran_line_of(passed: usize) -> String {
    return format!(
        "{CONTROLS_RAN_MARK} {passed} of {}",
        PID_NAMESPACE_CONTROLS.len()
    );
}

/// The folder below the rented btrfs root that the controls alone make their fixtures in.
pub const PID_CONTROL_FIXTURE_FOLDER: &str = "pid-namespace-controls";

/// What:
///  `step_environment_words` returns the environment variables every control runs with.
/// Why:
///  The controls need the account home,
///  built Git and OpenSSH,
///  btrfs fixture root and build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepEnvironmentWords(): string[]
/// ```

/// The ordinary machine account the controls run as,
/// read from the environment with ubuntu as the machine default.
pub fn machine_account_from_environment() -> String {
    return std::env::var("GIT_POLICY_MACHINE_ACCOUNT")
        .unwrap_or_else(|_error| return String::from(RENTED_MACHINE_ACCOUNT));
}

/// The home folder of the ordinary machine account,
/// read from the environment with /home/ubuntu as the machine default.
pub fn machine_home_from_environment() -> String {
    return std::env::var("GIT_POLICY_MACHINE_HOME")
        .unwrap_or_else(|_error| return String::from(RENTED_ACCOUNT_HOME));
}

pub fn step_environment_words() -> Vec<String> {
    let machine_home: String = machine_home_from_environment();
    return vec![
        format!("HOME={machine_home}"),
        format!("CARGO_HOME={machine_home}/.cargo"),
        format!("RUSTUP_HOME={machine_home}/.rustup"),
        format!(
            "PATH={RENTED_GIT_PREFIX}/bin:{machine_home}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
        ),
        format!("CLI_GIT_OPENSSH_DIRECTORY={RENTED_OPENSSH_PREFIX}"),
        // A folder below the btrfs root: the suite's container mounts the root itself and makes `process-<number>`
        // folders directly in it, numbered by the container's own processes, while the controls run beside it.
        format!("CLI_GIT_TEST_ROOT={RENTED_BTRFS_ROOT}/{PID_CONTROL_FIXTURE_FOLDER}"),
        format!("CARGO_TARGET_DIR={RENTED_TARGET_DIR}"),
    ];
}

/// What:
///  `running_as_root` reports whether this process's real user number is zero.
/// Why:
///  The step hands controls to the machine's account only when it runs as root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runningAsRoot(): boolean { return process.getuid?.() === 0; }
/// ```
pub fn running_as_root() -> bool {
    return rustix::process::getuid().as_raw() == 0;
}

/// What:
///  `ControlProgramWords` is the program and argument list of one control's call.
/// Why:
///  Root and account shapes share the same call words but differ in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlProgramWords = { readonly program: string; readonly args: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlProgramWords {
    /// Program to start.
    pub program: String,
    /// Arguments after the program name.
    pub args: Vec<String>,
}

/// What:
///  `control_program_words_of` builds one control's complete program and argument list.
/// Why:
///  The filter is the control's own name and each control's target words select its test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlProgramWordsOf({ control, runAsRoot }): ControlProgramWords
/// ```
pub fn control_program_words_of(
    control: &PidNamespaceControl,
    run_as_root: bool,
) -> ControlProgramWords {
    let mut environment_words: Vec<String> = vec![
        String::from("--unset"),
        String::from(RAN_ELSEWHERE_VARIABLE),
    ];
    environment_words.extend(step_environment_words());
    let mut call_words: Vec<String> = vec![
        String::from("cargo"),
        String::from("nextest"),
        String::from("run"),
        String::from("--locked"),
        String::from("--offline"),
    ];
    for word in control.target_words {
        call_words.push((*word).to_owned());
    }
    call_words.push(String::from("--features"));
    call_words.push(String::from("test-only-switches"));
    call_words.push(control.control.to_owned());
    if run_as_root {
        let mut args: Vec<String> = vec![
            String::from("--user"),
            machine_account_from_environment(),
            String::from("--"),
            String::from(ACCOUNT_CONTROL_PROGRAM),
        ];
        args.extend(environment_words);
        args.extend(call_words);
        return ControlProgramWords {
            program: String::from(ROOT_CONTROL_PROGRAM),
            args,
        };
    }
    let mut args: Vec<String> = environment_words;
    args.extend(call_words);
    return ControlProgramWords {
        program: String::from(ACCOUNT_CONTROL_PROGRAM),
        args,
    };
}
