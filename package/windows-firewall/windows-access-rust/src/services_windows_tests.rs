//! Controls for naming the Windows services running in each process.

/// What:
///     `use super::*;` pulls `services_by_process` out of `services_windows.rs` into this test module,
///     its private helpers included.
/// Why:
///     The control below calls Windows' service enumeration and checks its shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as servicesWindows from './services_windows.ts';
/// ```
use super::*;

/// When Windows lets this user enumerate services,
/// the names of each process are sorted without repeats.
/// An ordinary person may be refused the service control manager,
/// which returns an empty map instead of failing.
#[test]
fn active_service_names_are_sorted_and_distinct_when_windows_lists_them() {
    let services: HashMap<u32, Vec<String>> = services_by_process();
    for names in services.values() {
        // What:     `.clone()` copies the process's name list so sorting the copy
        //           leaves the original from Windows untouched;
        //           `.sort()` orders it and `.dedup()` drops neighbouring repeats.
        // Why:      The copy is the expected sorted and distinct list to compare against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = [...names].sort();
        // const unique = expected.filter((name, i) => i === 0 || name !== expected[i - 1]);
        // ```
        let mut expected: Vec<String> = names.clone();
        expected.sort();
        expected.dedup();
        // `&expected` lends the expected list to the equality check.
        assert_eq!(
            names, &expected,
            "service names are sorted without repeats: {names:?}"
        );
    }
}
