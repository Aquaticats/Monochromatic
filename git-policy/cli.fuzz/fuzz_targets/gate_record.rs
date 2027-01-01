//! Check the shape of the same record that gate verification reads from disk.
#![no_main]

use git_policy_cli_fuzz::verification_records::check_gate_record;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    check_gate_record(bytes);
});
