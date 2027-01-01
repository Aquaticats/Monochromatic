//! Check the exact set of recorded controls without launching a campaign.
#![no_main]

use git_policy_cli_fuzz::verification_records::check_controls_record;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    check_controls_record(bytes);
});
