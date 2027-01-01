//! Check the trace parser and the command's JSON serializer together.
#![no_main]

use git_policy_cli_fuzz::verification_records::check_commit_shape_trace;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    check_commit_shape_trace(bytes);
});
