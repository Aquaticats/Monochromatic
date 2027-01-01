//! What:
//! Gives up what makes this command special.
//! Why:
//! The service trusts the group of this command.
//! A program that is started from here would have the same group,
//! and could ask the service for real values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: this is `process.setgid(process.getgid())`.
//! ```

/// What:
/// The environment and files.
/// Why:
/// The variables of the person are read a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    os::unix::ffi::OsStringExt,
};

/// What:
/// Text of the system,
/// which can hold bytes that are no text.
/// Why:
/// A variable can hold any bytes but one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Calls to the system.
/// Why:
/// The standard library cannot change the group of a running program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.setgid()`.
/// ```
use rustix::{
    process::{
        DumpableBehavior,
        getgid,
        set_dumpable_behavior,
    },
    thread::set_thread_res_gid,
};

/// What:
/// The variables of a person,
/// in the order they were in.
/// Why:
/// Two programs are started with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variables = [string, string][];
/// ```
pub type Variables = Vec<(OsString, OsString)>;

/// What:
/// Gives up the group for good.
/// All three places where Linux remembers it are changed.
/// Why:
/// With one of them left,
/// a program could take the group back.
/// It is called before any other program is started and while there is only one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.setgid(process.getgid());
/// ```
pub fn give_up_the_group() -> Result<(), String> {
    let own: rustix::process::Gid = getgid();
    if let Err(problem) = set_thread_res_gid(own, own, own) {
        return Err(format!(
            "its special group could not be given up: {problem}"
        ));
    }
    // Linux closes a program with a special group to all others.
    // From here on it is an ordinary one again.
    return match set_dumpable_behavior(DumpableBehavior::Dumpable) {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!(
            "it could not become an ordinary program: {problem}"
        )),
    };
}

/// What:
/// The variables as the person had them.
/// Why:
/// For a program with a special group,
/// the C library takes some away at the start,
/// such as `TMPDIR` and `LD_LIBRARY_PATH`.
/// The shell of the person should have them all.
/// Linux still knows the first ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variablesOfThePerson = () => Object.entries(process.env);
/// ```
pub fn variables_of_the_person() -> Result<Variables, String> {
    let contents: Vec<u8> = match fs::read("/proc/self/environ") {
        Ok(contents) => contents,
        Err(problem) => return Err(format!("your variables cannot be read: {problem}")),
    };
    return Ok(take_apart(&contents));
}

/// What:
/// Takes the text apart in which Linux keeps the variables.
/// A zero byte ends each of them.
/// Why:
/// What has no `=` in it is no variable,
/// and shells pass over it as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeApart = (contents: string) => contents.split('\\0').map(one => one.split(/=(.*)/s));
/// ```
fn take_apart(contents: &[u8]) -> Variables {
    let mut variables: Variables = Vec::new();
    for one in contents.split(|byte| return *byte == 0) {
        // The search begins behind the first byte,
        // because some systems have names that start with `=`.
        let behind_first: &[u8] = one.get(1..).unwrap_or_default();
        let Some(place) = behind_first.iter().position(|byte| return *byte == b'=') else {
            continue;
        };
        let (name, rest) = one.split_at(place + 1);
        variables.push((
            OsString::from_vec(name.to_vec()),
            OsString::from_vec(rest[1..].to_vec()),
        ));
    }
    return variables;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // giving_up_the_group.unit.test.ts
/// ```
#[cfg(test)]
#[path = "giving_up_the_group_tests.rs"]
mod tests;
