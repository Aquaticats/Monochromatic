//! What:
//! Tests of the two texts that the decision reads:
//! the map of a user namespace and the note of a pause process.
//! Why:
//! Whether a call is refused hangs on both,
//! and a text read wrongly would refuse one that works.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('pause process out of reach', () => { … });
//! ```

/// What:
/// The two functions that read those texts.
/// `super` is the file these tests belong to.
/// Why:
/// Both are private to that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pidOfAPauseFile, uidMapIsTheInitialUserNamespace } from './pause_process_out_of_reach';
/// ```
use super::{
    pid_of_a_pause_file,
    uid_map_is_the_initial_user_namespace,
};

/// What:
/// The map of the first user namespace of the computer is recognized.
/// Why:
/// Every ordinary call comes from there and must start the real program at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(uidMapIsTheInitialUserNamespace(`0 0 ${2 ** 32 - 1}\n`)).toBe(true);
/// ```
#[test]
fn the_first_user_namespace_map_is_recognized() {
    let text: String = format!("0 0 {}\n", u32::MAX);
    assert!(uid_map_is_the_initial_user_namespace(&text));
}

/// What:
/// A map that holds only the person themselves is not the first one.
/// Why:
/// This is what a run of an agent has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(uidMapIsTheInitialUserNamespace(`${uid} ${uid} 1\n`)).toBe(false);
/// ```
#[test]
fn a_user_namespace_of_its_own_is_not_the_first() {
    // What: `geteuid` asks the kernel for the number of the person this program runs as,
    //  and `unsafe` marks a call into the C library.
    // Why: the map of an agent's run names that number on both sides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = process.geteuid();
    // ```
    let uid: u32 = unsafe { libc::geteuid() };
    let text: String = format!("{uid} {uid} 1\n");
    assert!(!uid_map_is_the_initial_user_namespace(&text));
}

/// What:
/// A note without a number above zero names no process.
/// Why:
/// Zero would stand for this program's own group of processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of ['', '0', 'not a number']) expect(pidOfAPauseFile(text)).toBeUndefined();
/// expect(pidOfAPauseFile(' 42\n')).toBe(42);
/// ```
#[test]
fn a_pause_file_without_a_positive_number_names_nothing() {
    assert_eq!(pid_of_a_pause_file(""), None);
    assert_eq!(pid_of_a_pause_file("0"), None);
    assert_eq!(pid_of_a_pause_file("not a number"), None);
    assert_eq!(pid_of_a_pause_file(" 42\n"), Some(42));
}
