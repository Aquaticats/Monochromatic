//! Rented try program and the rented-machine modules it uses.

#[cfg(test)]
#[path = "remote_try_tests.rs"]
mod remote_try_tests;

#[cfg(test)]
#[path = "remote_try_package_checks_tests.rs"]
mod remote_try_package_checks_tests;

pub mod bounded_command;
pub mod guest_options_backend;
pub mod guest_script_backend_words;
pub mod guest_script_host_paths;
pub mod guest_script_refusal;
pub mod guest_script_script_text;
pub mod guest_script_step_ending;
pub mod guest_script_time_bounds;
pub mod remote_machine_live_log_lines;
pub mod remote_machine_program_runner;
pub mod remote_prepare_dev_tools;
pub mod remote_prepare_downloaded_release_constants;
pub mod remote_prepare_downloaded_release_lines;
pub mod remote_prepare_kernel_source_lines;
pub mod remote_prepare_machine_constants;
pub mod remote_prepare_prepare_script;
pub mod remote_prepare_release_types;
pub mod remote_prepare_rust_toolchain_lines;
pub mod remote_try_changed_source_files;
pub mod remote_try_commit_to_test;
pub mod remote_try_controls_that_asked_for_btrfs;
pub mod remote_try_declared_modules;
pub mod remote_try_guest_script;
pub mod remote_try_guest_script_btrfs;
pub mod remote_try_log;
pub mod remote_try_mask;
pub mod remote_try_package_checks;
pub mod remote_try_providers;
pub mod remote_try_reds;
pub mod remote_try_run;
pub mod remote_try_tests_of_changed_sources;
pub mod remote_try_verdict;
pub mod remote_try_verdict_red_checks;
pub mod rented_commit_address;
pub mod rented_commit_error;
pub mod rented_commit_git_query;
pub mod rented_commit_published;
pub mod rented_commit_shell_quote;
pub mod rented_commit_url;
pub mod rented_options_javascript_text;
