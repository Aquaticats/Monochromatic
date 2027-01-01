//! What:
//! The number of the person whose files on this computer are used.
//! Why:
//! Podman runs its hook inside a user namespace in which the person is 0,
//! while the certificates,
//! the runtime folder and the door of the service carry the number outside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function personForPlacesOnThisComputer(): number
//! ```

/// What:
/// Reading a file of the system.
/// Why:
/// Linux keeps the map of the user namespace in `/proc/self/uid_map`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The number of the person inside the namespace this process stands in.
/// Why:
/// `getuid` speaks of the namespace and not of this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// Where Linux writes the mapping of user numbers of this process.
/// Why:
/// Its first line names the inside and the outside number of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UID_MAP = '/proc/self/uid_map';
/// ```
const UID_MAP: &str = "/proc/self/uid_map";

/// What:
/// The number outside the user namespace for the places of the person.
/// Why:
/// The certificates,
/// the runtime folder and the door of the service are named with this number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personForPlacesOnThisComputer(): number
/// ```
pub fn person_for_places_on_this_computer() -> Result<u32, String> {
    // What:
    // `read_to_string` reads the whole small file into an owned `String`.
    // Why:
    // The mapping is a few lines of text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(UID_MAP, 'utf8');
    // ```
    let text: String = fs::read_to_string(UID_MAP)
        .map_err(|problem| return format!("{UID_MAP} cannot be read: {problem}"))?;
    let inside: u32 = getuid().as_raw();
    return outside_number(&text, inside);
}

/// What:
/// Reads the inside and outside numbers from the first line of a map.
/// `inside` is the number that `getuid` gave in this namespace.
/// Why:
/// A real root maps 0 to 0,
/// while a rootless namespace maps 0 to the person outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outsideNumber(map: string, inside: number): number
/// ```
fn outside_number(
    map: &str,
    inside: u32,
) -> Result<u32, String> {
    let first_line: &str = map
        .lines()
        .next()
        .ok_or_else(|| return format!("{UID_MAP} is empty"))?;
    let parts: Vec<&str> = first_line.split_ascii_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "the first line of {UID_MAP} is not a mapping: {first_line}"
        ));
    }
    // What:
    // `parse::<u32>()` turns each decimal text into an unsigned number.
    // Why:
    // Linux writes the three numbers of a mapping as decimal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = parts.map(part => Number(part));
    // ```
    let mut numbers: Vec<u32> = Vec::new();
    for part in parts {
        match part.parse::<u32>() {
            Ok(number) => numbers.push(number),
            Err(problem) => {
                return Err(format!(
                    "the first line of {UID_MAP} has no number in {part}: {problem}"
                ));
            }
        }
    }
    let inside_start: u32 = numbers[0];
    let outside_start: u32 = numbers[1];
    let count: u32 = numbers[2];
    let offset: u32 = match inside.checked_sub(inside_start) {
        Some(value) if value < count => value,
        _ => {
            return Err(format!(
                "the number {inside} of this process is not mapped by the first line of {UID_MAP}"
            ));
        }
    };
    return match outside_start.checked_add(offset) {
        Some(outside) => Ok(outside),
        None => Err(format!(
            "the outside number of the first line of {UID_MAP} is too large"
        )),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the_person_outside_a_user_namespace.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_person_outside_a_user_namespace_tests.rs"]
mod tests;
