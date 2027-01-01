//! What:
//! The library behind the `async-prompt` program,
//! one module for each part of its work,
//! each named for what it does.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each step without starting a process.
//! Each folder uses only folders declared before it,
//! and the links in its `uses` folder say which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './naming_the_program';
//! export * from './knowing_the_operating_system';
//! export * from './making_text_safe_for_a_shell_and_a_terminal';
//! export * from './keeping_what_a_folder_needed';
//! export * from './reading_the_configuration';
//! export * from './reading_what_is_known_at_once';
//! export * from './reading_the_google_cloud_account_and_region';
//! export * from './reading_the_versions_of_c_gradle_terraform_and_package';
//! export * from './reading_the_tool_versions_of_rust_python_and_java';
//! export * from './laying_out_the_lines';
//! export * from './keeping_results_for_a_prompt';
//! export * from './running_a_tool_version_entry';
//! export * from './reading_git_status';
//! export * from './rendering_the_prompt';
//! export * from './running_a_prompt_worker';
//! export * from './hook_for_bash';
//! export * from './hook_for_zsh';
//! export * from './hook_for_fish';
//! export * from './hook_for_pwsh';
//! export * from './printing_the_hook_for_a_shell';
//! export * from './putting_the_hook_into_every_shell';
//! export * from './reading_the_command_line';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Names the program:
/// the one text a person types and a version line starts with.
pub mod naming_the_program;

/// Knows which operating system the program runs on and the path rules that differ between them.
pub mod knowing_the_operating_system;

/// Makes text safe for the terminal and for each shell's prompt.
pub mod making_text_safe_for_a_shell_and_a_terminal;

/// Keeps what each folder needed between prompts:
/// the rows each width needed and each slow segment's last shown value.
pub mod keeping_what_a_folder_needed;

/// Reads the configuration files and turns them into the prompt's settings.
pub mod reading_the_configuration;

/// Reads the segments whose values are known when the prompt appears.
pub mod reading_what_is_known_at_once;

/// Reads the Google Cloud account and compute region that `gcloud` would resolve.
pub mod reading_the_google_cloud_account_and_region;

/// Reads the C compiler,
/// Gradle,
/// Terraform and package versions Starship shows.
pub mod reading_the_versions_of_c_gradle_terraform_and_package;

/// Reads the values Starship shows for the Rust,
/// Python and Java tool versions.
pub mod reading_the_tool_versions_of_rust_python_and_java;

/// Lays out each configured line's segments into rows that fit the window.
pub mod laying_out_the_lines;

/// Keeps one prompt's results in a private folder under the runtime folder until the owner ends.
pub mod keeping_results_for_a_prompt;

/// Decides whether a tool-version entry is switched on,
/// starts its command,
/// and gives its version text.
pub mod running_a_tool_version_entry;

/// Runs the one Git status child and parses its porcelain v2 answer.
pub mod reading_git_status;

/// Draws one prompt's rows from known values,
/// results and kept last values for `render`.
pub mod rendering_the_prompt;

/// Runs one prompt's worker process and starts it as a new process group's leader.
pub mod running_a_prompt_worker;

/// Holds the hook text that bash sources at startup.
pub mod hook_for_bash;

/// Holds the hook text that zsh sources at startup.
pub mod hook_for_zsh;

/// Holds the hook text that fish sources at startup.
pub mod hook_for_fish;

/// Holds the hook text that PowerShell sources at startup.
pub mod hook_for_pwsh;

/// Picks the hook text `async-prompt init` prints for one shell.
pub mod printing_the_hook_for_a_shell;

/// Offers the list of shells,
/// writes the hook into every shell's start file,
/// takes it out again and explains one shell's line.
pub mod putting_the_hook_into_every_shell;

/// Reads the command line of the program:
/// describes it and turns the typed arguments into an exit code.
pub mod reading_the_command_line;
