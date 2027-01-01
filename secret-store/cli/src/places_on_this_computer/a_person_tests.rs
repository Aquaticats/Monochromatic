//! What:
//! Finding a person.
//! Why:
//! Secrets must not go to the wrong one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a person', () => {});
//! ```

/// What:
/// The type under test.
/// Why:
/// Every test looks for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from './a_person.ts';
/// ```
use super::Person;

/// A line of the list is taken apart.
#[test]
fn a_line_is_read() {
    let person =
        Person::from_line("you:x:1000:1001:You,,,:/home/you:/usr/bin/fish").expect("is a person");
    assert_eq!(
        (person.name.as_str(), person.number, person.group),
        ("you", 1000, 1001)
    );
    assert_eq!(person.home, std::path::Path::new("/home/you"));
    assert_eq!(person.shell, std::path::Path::new("/usr/bin/fish"));
}

/// A line in another form is no person.
#[test]
fn other_lines_are_nobody() {
    for line in [
        "",
        "you:x:1000",
        "you:x:many:1000::/home/you:/bin/sh",
        "a:b:1:2:3:4:5:6",
    ] {
        assert_eq!(Person::from_line(line), None, "{line}");
    }
}

/// The person who runs the tests is found.
#[test]
fn this_person_is_found() {
    let number: u32 = rustix::process::getuid().as_raw();
    assert_eq!(
        Person::with_number(number).expect("is known").number,
        number
    );
}
