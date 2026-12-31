//! Corpus and failure controls for the production rented machine hooks.

use monochromatic_empty_home as _;

#[path = "remote_machine_hooks_support/mod.rs"]
mod support;

#[path = "recordings_that_name_the_repository_path/recording_as_read_in_this_checkout.rs"]
mod recording_as_read_in_this_checkout;

#[path = "remote_machine_hooks_tests/remote_machine_hooks_corpus_cases.rs"]
mod corpus_cases;

#[path = "remote_machine_hooks_tests/remote_machine_hooks_failure_cases.rs"]
mod failure_cases;
