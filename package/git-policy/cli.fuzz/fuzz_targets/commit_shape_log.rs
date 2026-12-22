//! Check the framing of raw Git history and its path and count pairs.
#![no_main]

use git_policy_cli_fuzz::verification_records::check_commit_shape_log;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    check_commit_shape_log(bytes);
});
