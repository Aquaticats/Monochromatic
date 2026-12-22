//! Check the sequence and line boundaries in the policy event stream.
#![no_main]

use git_policy_cli_fuzz::verification_records::check_policy_events;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    check_policy_events(bytes);
});
