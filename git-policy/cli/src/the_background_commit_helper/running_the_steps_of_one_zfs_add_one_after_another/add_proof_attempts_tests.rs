//! Controls for which fill refusal earns another attempt:
//!  the frozen proof's refusal retries,
//!  and every other refusal keeps its answer.

use super::another_attempt_earns_the_refusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;

#[test]
fn a_proof_refusal_earns_another_attempt() {
    assert!(
        another_attempt_earns_the_refusal(&StepRefusal::proof(String::from(
            "plain.txt differs in its size: the clone holds 9, and the capture recorded 6"
        ))),
        "the frozen proof's refusal is the one refusal another snapshot can answer"
    );
}

#[test]
fn every_other_refusal_keeps_its_answer() {
    assert!(
        !another_attempt_earns_the_refusal(&StepRefusal::refused(String::from(
            "a leave-out refused"
        ))),
        "a refuse of any other step keeps its records and its words"
    );
    assert!(
        !another_attempt_earns_the_refusal(&StepRefusal::git(128)),
        "a refused Git run is not the frozen proof's refusal"
    );
}
