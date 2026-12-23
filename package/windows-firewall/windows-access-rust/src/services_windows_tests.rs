//! Controls for naming the Windows services running in each process.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// When Windows lets this user enumerate services,
/// the names of each process are sorted without repeats.
/// An ordinary person may be refused the service control manager,
/// which returns an empty map instead of failing.
#[test]
fn active_service_names_are_sorted_and_distinct_when_windows_lists_them() {
    let services: HashMap<u32, Vec<String>> = services_by_process();
    for names in services.values() {
        let mut expected: Vec<String> = names.clone();
        expected.sort();
        expected.dedup();
        assert_eq!(
            names, &expected,
            "service names are sorted without repeats: {names:?}"
        );
    }
}
