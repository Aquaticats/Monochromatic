//! Captured case tests for the guest script control-word helpers.

use monochromatic_empty_home as _;

#[path = "guest_script_cases/support.rs"]
mod support;

#[path = "guest_script_cases/arm_log.rs"]
mod arm_log;

#[path = "guest_script_cases/host_path.rs"]
mod host_path;

#[path = "guest_script_cases/shared_folder.rs"]
mod shared_folder;

#[path = "guest_script_cases/step_command.rs"]
mod step_command;

#[path = "guest_script_cases/guest_script.rs"]
mod guest_script;

#[path = "guest_script_cases/detached_start.rs"]
mod detached_start;

#[path = "guest_script_cases/log_files.rs"]
mod log_files;

#[path = "guest_script_cases/await_script.rs"]
mod await_script;

#[path = "guest_script_cases/machine_gone_wait.rs"]
mod machine_gone_wait;
