//! The relay a typed network command gets when ssh carries its remote,
//! and what each update of a typed push would send:
//! Git with its error stream on a terminal,
//! the bytes relayed,
//! the sentence that names the next step,
//! and the commits and trees the destination does not already have.

pub mod relaying_gits_error_stream_while_a_typed_network_command_runs;
pub mod the_scope_of_each_update_of_one_typed_push;
