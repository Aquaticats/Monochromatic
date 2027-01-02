//! The unit of one gate:
//! its task,
//! shell command and transient `systemd-run` argument array.
//!
//! What:
//!  Holds `GATE_TASK`,
//!  `gate_unit_shell_command` and `gate_unit_arguments`.
//! Why:
//!  The unit writes its own exit status into the log and starts with exact caps and expansion off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateTask, gateUnitArguments, gateUnitShellCommand } from './native-gate-unit.ts';
//! ```

/// Import the gate caps record.
///
/// What:
///     `GateCaps` holds the unit bounds and container process and memory bounds.
/// Why:
///     the shell command and argument builder read these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCaps } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::GateCaps;
/// Re-export the gate exit-status marker the verdict already reads.
///
/// What:
///     `GATE_EXIT_STATUS_MARKER` is `gate-exit-status=`.
/// Why:
///     the unit writer and the verdict reader share one spelling without a second literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateExitStatusMarker = 'gate-exit-status=';
/// ```
pub use crate::gate_verdict_constants::GATE_EXIT_STATUS_MARKER;
/// Import the JavaScript number text renderer.
///
/// What:
///     `javascript_number_to_string` prints numeric cap values as JavaScript `String(value)`.
/// Why:
///     unit properties and `--pids-limit` carry the captured decimal spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;
/// Re-export the shared mutation engine's program constants.
///
/// What:
///     `SHELL_PROGRAM` is `sh` and `SYSTEMD_RUN_PROGRAM` is `systemd-run`.
/// Why:
///     both builders and the start module name the same programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellProgram, systemdRunProgram } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';
/// ```
pub use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    SHELL_PROGRAM,
    SYSTEMD_RUN_PROGRAM,
};

/// The task whose run is a gate.
///
/// What:
///     `GATE_TASK` is `//package/git-policy/cli:native.test.container`.
/// Why:
///     it is the wrapper's release authority task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateTask = '//package/git-policy/cli:native.test.container';
/// ```
pub const GATE_TASK: &str = "//package/git-policy/cli:native.test.container";

/// Environment variable naming the tested image tag.
///
/// What:
///     `GATE_IMAGE_TAG_VARIABLE` is `GIT_POLICY_NATIVE_IMAGE_TAG`.
/// Why:
///     the unit name is passed as the image tag so two gates never share an image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateImageTagVariable = 'GIT_POLICY_NATIVE_IMAGE_TAG';
/// ```
pub const GATE_IMAGE_TAG_VARIABLE: &str = "GIT_POLICY_NATIVE_IMAGE_TAG";

/// The command line the gate unit runs.
///
/// What:
///     builds the pants task command with the container process and optional memory bounds,
///     captures `$?`,
///     prints the exit-status marker and exits with the same status.
/// Why:
///     a collected unit is unloaded when it ends,
///     so the log holds the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateUnitShellCommand({ caps }): string
/// ```
pub fn gate_unit_shell_command(caps: &GateCaps) -> String {
    let memory: String = match caps.container_memory.as_deref() {
        Some(value) => format!(" --memory {value}"),
        None => String::new(),
    };
    let pids: String = javascript_number_to_string(caps.container_pids_limit);
    return format!(
        "pants --no-pantsd run {GATE_TASK} -- --pids-limit {pids}{memory}; status=$?; printf \"\\n{GATE_EXIT_STATUS_MARKER}%s\\n\" \"$status\"; exit \"$status\""
    );
}

/// The arguments after `systemd-run` that start one gate as a transient unit.
///
/// What:
///     places the expansion switch after `--collect`,
///     sets the worktree,
///     the caller's search path and the image tag,
///     writes the caps and log paths,
///     and passes the shell body as one argument.
/// Why:
///     the manager may not expand a dollar in any path or the body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateUnitArguments({ name, worktree, log, caps }): readonly string[]
/// ```
pub fn gate_unit_arguments(
    name: &str,
    worktree: &str,
    log: &str,
    caps: &GateCaps,
) -> Vec<String> {
    let tasks: String = javascript_number_to_string(caps.unit_tasks_max);
    let io_weight: String = javascript_number_to_string(caps.unit_io_weight);
    return vec![
        String::from("--user"),
        format!("--unit={name}"),
        String::from("--collect"),
        String::from("--expand-environment=no"),
        format!("--working-directory={worktree}"),
        // What: `--setenv=PATH` names the variable without a value,
        //  which tells `systemd-run` to copy its own.
        // Why:  the user manager's search path does not hold `pants`,
        //  so a gate started without this ended with `pants: command not found`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // '--setenv=PATH',
        // ```
        String::from("--setenv=PATH"),
        format!("--setenv={GATE_IMAGE_TAG_VARIABLE}={name}"),
        format!("--property=CPUQuota={}", caps.unit_cpu_quota),
        format!("--property=MemoryMax={}", caps.unit_memory_max),
        format!("--property=TasksMax={tasks}"),
        format!("--property=IOWeight={io_weight}"),
        format!("--property=StandardOutput=truncate:{log}"),
        String::from("--property=StandardError=inherit"),
        String::from("--"),
        String::from(SHELL_PROGRAM),
        String::from("-c"),
        gate_unit_shell_command(caps),
    ];
}
