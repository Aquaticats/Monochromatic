//! The count of major page faults.

/// The reading that is tested.
/// What:
///     `super::` is the file that holds these tests.
/// Why:
///     The test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { majorPageFaultsOf } from './major-page-faults.ts';
/// ```
use super::major_page_faults_of;

/// What:
///     This process has a count,
///     a process that does not exist has none.
///     `#[test]` marks a function the test runner calls.
/// Why:
///     A link's printed numbers hold both programs' counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the kernel counts major page faults', () => { });
/// ```
#[test]
fn a_running_process_has_a_count_and_no_process_has_none() {
    // `assert!` fails unless the condition holds; `.is_some()` asks whether there is a value.
    assert!(major_page_faults_of(std::process::id()).is_some());
    // `u32::MAX` is the largest number of 32 bits, beyond any process number the kernel gives out.
    assert!(major_page_faults_of(u32::MAX).is_none());
}
