//! Captured TypeScript cases replayed against the source-move sweep Rust port.

use monochromatic_empty_home as _;

#[path = "source_move_sweep_support/source_move_sweep_support_fixture.rs"]
mod source_move_sweep_support_fixture;

#[path = "source_move_sweep_support/source_move_sweep_support_tree_snapshot.rs"]
mod source_move_sweep_support_tree_snapshot;

#[path = "source_move_sweep_support/source_move_sweep_support_report_values.rs"]
mod source_move_sweep_support_report_values;

#[path = "source_move_sweep_support/source_move_sweep_support_report_lists.rs"]
mod source_move_sweep_support_report_lists;

#[path = "source_move_sweep_support/source_move_sweep_support_report.rs"]
mod source_move_sweep_support_report;

#[path = "source_move_sweep_support/source_move_sweep_support_report_parse.rs"]
mod source_move_sweep_support_report_parse;

#[path = "source_move_sweep_support/source_move_sweep_support_pure_data.rs"]
mod source_move_sweep_support_pure_data;

#[path = "source_move_sweep_support/source_move_sweep_support_pure.rs"]
mod source_move_sweep_support_pure;

#[path = "source_move_sweep_support/source_move_sweep_support_command_run.rs"]
mod source_move_sweep_support_command_run;

#[path = "source_move_sweep_support/source_move_sweep_support_command.rs"]
mod source_move_sweep_support_command;

#[path = "source_move_sweep_support/source_move_sweep_support_print.rs"]
mod source_move_sweep_support_print;

#[path = "source_move_sweep_support/source_move_sweep_case_tests_pure.rs"]
mod source_move_sweep_case_tests_pure;

#[path = "source_move_sweep_support/source_move_sweep_case_tests_print.rs"]
mod source_move_sweep_case_tests_print;

#[path = "source_move_sweep_support/source_move_sweep_case_tests_command.rs"]
mod source_move_sweep_case_tests_command;
