//! The file-keyed source-move command entry.
//!
//! It parses the file-runner words and connects no concrete layout reader,
//! dirty-tree guard or mover yet,
//! so each unlinked operation refuses by name until the integrating session
//! connects the shared implementation.

use git_policy_cli_container_tests::source_move_sweep_binary::{
    UnconnectedReport,
    finish_failure,
    finish_outcome,
    unconnected,
    word_defaults,
};
use git_policy_cli_container_tests::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
    MoveCall,
    SourceFileCallbacks,
};
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
use git_policy_cli_container_tests::source_move_sweep_file_runner::run_source_file_argv;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let defaults = word_defaults();
    let arguments: Vec<String> = env::args().skip(1).collect();
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return Err(unconnected("source-layout reader"));
    };
    let mut refuse_dirty_tree =
        |_call: &MoveCall<'_>, _source_root: &str| -> Result<(), SweepFailure> {
            return Err(unconnected("dirty-tree guard"));
        };
    let mut move_source_files =
        |_call: &MoveCall<'_>| -> Result<UnconnectedReport, SweepFailure> {
            return Err(unconnected("file mover"));
        };
    let mut callbacks = SourceFileCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_files: &mut move_source_files,
    };
    return match run_source_file_argv(&defaults, &arguments, &mut callbacks) {
        Ok(outcome) => finish_outcome(&outcome),
        Err(error) => finish_failure("native-move-source-file", &error),
    };
}
