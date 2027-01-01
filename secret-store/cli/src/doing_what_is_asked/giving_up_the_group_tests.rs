//! What:
//! Reading the variables of a person.
//! Why:
//! A shell without them would not work as usual.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('giving up the group', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test takes a text apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeApart } from './giving_up_the_group.ts';
/// ```
use super::take_apart;

/// Values can hold everything,
/// also another `=` or a line break,
/// and can be empty.
#[test]
fn variables_are_taken_apart() {
    let variables = take_apart(b"A=1\0B=x=y\nz\0EMPTY=\0not one\0\0=C:=odd\0");
    let texts: Vec<(String, String)> = variables
        .into_iter()
        .map(|(name, value)| {
            return (
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            );
        })
        .collect();
    let expected: [(&str, &str); 4] = [("A", "1"), ("B", "x=y\nz"), ("EMPTY", ""), ("=C:", "odd")];
    assert_eq!(
        texts,
        expected.map(|(name, value)| return (name.to_owned(), value.to_owned()))
    );
}
