//! What:
//! Whether `sudo` asks a person for their password.
//! Why:
//! Where it never does,
//! any program of the person can become the administrator without them noticing.
//! It can then read the key and every secret,
//! and nothing here can prevent that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sudoNeverAsks = () => execFileSync('sudo', ['--list']).includes('NOPASSWD: ALL');
//! ```

/// What:
/// Starting other programs.
/// Why:
/// `sudo` knows its own settings best.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tell } from './telling_other_programs.ts';
/// ```
use crate::installing::telling_other_programs::tell;

/// What:
/// Where `sudo` is.
/// Why:
/// Another program with this name must not answer for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placeOfSudo } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::place_of_sudo;

/// What:
/// What a person should know when `sudo` never asks them.
/// Why:
/// It is shown at the installation and by `secret doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IT_NEVER_ASKS = 'sudo does not ask for your password /* ... */';
/// ```
pub const IT_NEVER_ASKS: &str = "sudo does not ask for your password on this computer, so any program you start can become the administrator and read every secret; stand-ins then only help against accidents and not against a thief";

/// What:
/// Whether `sudo` lets a person do everything without a password.
/// The administrator asks about somebody else and names them.
/// Why:
/// When `sudo` wants a password even for this question,
/// the answer is no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sudoNeverAsks(person?: string): boolean
/// ```
pub fn sudo_never_asks(person: Option<&str>) -> bool {
    let listed: Result<String, String> = match person {
        Some(name) => tell(
            place_of_sudo(),
            &["--non-interactive", "--list", "--other-user", name],
        ),
        None => tell(place_of_sudo(), &["--non-interactive", "--list"]),
    };
    return match listed {
        Ok(rules) => allows_everything(&rules),
        Err(_) => false,
    };
}

/// What:
/// Whether one of the listed rules is for every command and without a password.
/// The last fitting rule is the one that counts for `sudo`.
/// Why:
/// A later rule can ask for the password again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowsEverything(rules: string): boolean
/// ```
fn allows_everything(rules: &str) -> bool {
    let mut without_a_password: bool = false;
    for line in rules.lines() {
        let rule: &str = line.trim();
        if rule.starts_with('(') && rule.ends_with(" ALL") {
            without_a_password = rule.contains("NOPASSWD:");
        }
    }
    return without_a_password;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // whether_sudo_asks.unit.test.ts
/// ```
#[cfg(test)]
#[path = "whether_sudo_asks_tests.rs"]
mod tests;
