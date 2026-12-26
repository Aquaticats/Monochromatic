//! What:
//!     Numbers things that would have the same name.
//! Why:
//!     Two memory modules,
//!     two sensor chips on one board or two graphics cards of one model have graphs of their own,
//!     and a person has to tell those apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const tellApart = (names: string[]): string[] => ...;
//! ```

/// What:
///     The same names,
///     with a number after each one that is there more than once.
///     The order of the list decides who is first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tellApart = (names: string[]): string[] => ...;
/// ```
pub fn tell_apart(names: &[String]) -> Vec<String> {
    let mut told_apart: Vec<String> = Vec::new();
    for (position, name) in names.iter().enumerate() {
        if count_of(name, names) == 1 {
            told_apart.push(name.clone());
        } else {
            let number: usize = count_of(name, &names[..=position]);
            told_apart.push(format!("{name} {number}"));
        }
    }
    return told_apart;
}

/// How often a name is in a list.
fn count_of(
    name: &str,
    names: &[String],
) -> usize {
    let mut count: usize = 0;
    for other in names {
        if other == name {
            count += 1;
        }
    }
    return count;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "equal_names_tests.rs"]
mod tests;
