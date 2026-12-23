//! What:
//! Reads the Terraform or OpenTofu version when a format asks for it,
//! trying `terraform version` and then `tofu version`,
//! and parsing the first output line the way Starship 1.28.0's Terraform module does.
//! Why:
//! Starship runs no command for its default Terraform text,
//! so this reader is separate from the workspace reader and runs only when the version is shown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheTerraformVersion(folder: string, machine: MachineThePromptRunsOn, timeoutMs: number, cancellation: ChildCancellation): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Both version commands run in the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a monotonic clock point,
/// and `SystemTime`,
/// a wall-clock point.
/// Why:
/// Each version command attempt receives the caller's time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the switch that ends running children.
/// Why:
/// A cancelled reading ends the version child and tries no second command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the ordered command runner.
/// What:
/// `try_tool_commands_in_order` runs each command in list order and returns the first successful output.
/// Why:
/// The Terraform and OpenTofu commands are one such list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tryToolCommandsInOrder } from './trying_tool_commands_in_order.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::trying_tool_commands_in_order::try_tool_commands_in_order;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and search path.
/// Why:
/// Each command is looked up and started from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The two version commands in Starship's order,
/// from Starship v1.28.0 `src/configs/terraform.rs:34-37`.
/// Why:
/// `terraform` answers first,
/// and `tofu` runs only when `terraform` failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TERRAFORM_VERSION_COMMANDS = [
///   ['terraform', 'version'],
///   ['tofu', 'version'],
/// ];
/// ```
const TERRAFORM_VERSION_COMMANDS: [&[&str]; 2] = [&["terraform", "version"], &["tofu", "version"]];

/// What:
/// The prefix Terraform prints before its version,
/// from Starship v1.28.0 `src/modules/terraform.rs:91-99`.
/// Why:
/// Starship trims it before showing the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TERRAFORM_VERSION_PREFIX = 'Terraform ';
/// ```
const TERRAFORM_VERSION_PREFIX: &str = "Terraform ";

/// What:
/// The prefix OpenTofu prints before its version,
/// from Starship v1.28.0 `src/modules/terraform.rs:91-99`.
/// Why:
/// Starship trims it before showing the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENTOFU_VERSION_PREFIX = 'OpenTofu ';
/// ```
const OPENTOFU_VERSION_PREFIX: &str = "OpenTofu ";

/// What:
/// Parses the first line of a `terraform version` or `tofu version` output into the version text.
/// `Option<String>` is either the owned version or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no line".
/// Why:
/// Starship's parser takes one line,
/// trims a leading product prefix,
/// trims whitespace,
/// and strips a leading `v`,
/// which leaves extra words such as a development hash in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTerraformVersion(output: string): string | undefined
/// ```
pub fn parse_terraform_version(output: &str) -> Option<String> {
    // What:
    // `.lines().next()` returns the first line as `Option<&str>`,
    // and `?` returns `None` for an empty output.
    // Why:
    // Starship parses only the first output line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLine = output.split('\n')[0];
    // if (firstLine === undefined) return undefined;
    // ```
    let first_line: &str = output.lines().next()?;
    // What:
    // `.trim_start_matches(TERRAFORM_VERSION_PREFIX)` strips any leading `Terraform ` text.
    // Why:
    // Both `terraform` and `tofu` print a product name before the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterTerraform = firstLine.replace(/^Terraform /, '');
    // ```
    let after_terraform: &str = first_line.trim_start_matches(TERRAFORM_VERSION_PREFIX);
    // What:
    // The next trim strips any leading `OpenTofu ` text.
    // Why:
    // OpenTofu's output begins with its own product name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterTofu = afterTerraform.replace(/^OpenTofu /, '');
    // ```
    let after_tofu: &str = after_terraform.trim_start_matches(OPENTOFU_VERSION_PREFIX);
    // What:
    // `.trim()` removes surrounding whitespace.
    // Why:
    // The output line may carry a trailing newline or carriage return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = afterTofu.trim();
    // ```
    let trimmed: &str = after_tofu.trim();
    // What:
    // `.trim_start_matches('v')` strips any leading `v` from the version.
    // Why:
    // Starship shows its own `v` through the default version format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = trimmed.replace(/^v/, '');
    // ```
    let version: &str = trimmed.trim_start_matches('v');
    // What:
    // `.to_string()` copies the borrowed text into an owned `String`,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller keeps the version after the output text is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return version;
    // ```
    return Some(version.to_string());
}

/// What:
/// Reads the Terraform or OpenTofu version by running the commands in Starship's order.
/// Why:
/// This reader runs only when the displayed format asks for the version,
/// because Starship's default Terraform text contains no version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheTerraformVersion(folder: string, machine: MachineThePromptRunsOn, timeout: number, cancellation: ChildCancellation): string | undefined
/// ```
pub fn read_the_terraform_version(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<String> {
    // What:
    // `try_tool_commands_in_order` returns the first successful command's output as `Option`,
    // and `?` ends with `None` when both failed.
    // Why:
    // Starship stops at the first successful command,
    // even if its output has no line to parse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = tryToolCommandsInOrder(TERRAFORM_VERSION_COMMANDS, folder, machine, timeout, cancellation);
    // if (output === undefined) return undefined;
    // ```
    let output = try_tool_commands_in_order(
        &TERRAFORM_VERSION_COMMANDS,
        working_folder,
        machine,
        timeout,
        cancellation,
    )?;
    // What:
    // `.stdout` borrows the successful command's standard output text.
    // Why:
    // Starship's Terraform version parser reads only stdout,
    // and its default version format adds a leading `v`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = parseTerraformVersion(output.stdout);
    // return raw === undefined ? undefined : `v${raw}`;
    // ```
    let raw_version = parse_terraform_version(&output.stdout)?;
    return Some(format!("v{raw_version}"));
}
