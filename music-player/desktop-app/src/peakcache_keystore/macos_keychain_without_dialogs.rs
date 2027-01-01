//! Keeps the dialogs of macOS away while the player reads or writes its keychain item.
//!
//! The file-based keychain asks for the keychain password whenever a program with another signature than the one that
//! made an item wants to read it,
//! and every release of the player has another one.
//! It ignores `kSecUseAuthenticationUIFail`;
//! only the switch in this file keeps it quiet,
//! and that switch counts for the whole process
//! (`doc/troubleshooting/macos-legacy-keychain-quiet-read-prompts.md`).

/// What:
///     `Mutex` is a lock that one thread holds at a time,
///     and `MutexGuard` is the proof of holding it:
///     the lock opens again when the guard goes out of scope.
/// Why:
///     The switch counts for the whole process,
///     so a call that may show a dialog must not run while another call has it off,
///     and two quiet calls must not put it back under each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: TypeScript runs one piece of code at a time.
/// ```
use std::sync::{
    Mutex,
    MutexGuard,
};

/// What:
///     `OsStatus` is another name for `i32`,
///     the signed whole number of 32 bits in which Security.framework says how a call went.
/// Why:
///     The name says what the number means;
///     `i64` or `u32` would not match what the framework hands back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsStatus = number;
/// ```
type OsStatus = i32;

/// The status of a call that worked.
const ERR_SEC_SUCCESS: OsStatus = 0;

/// What:
///     `static KEYCHAIN_CALLS: Mutex<()>` is one lock for the whole program;
///     `()` means that it guards no value,
///     only the right to call.
/// Why:
///     See the import of `Mutex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keychainCalls = new Lock();
/// ```
static KEYCHAIN_CALLS: Mutex<()> = Mutex::new(());

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    /// Writes into `state` whether the file-based keychain may show dialogs in this process.
    fn SecKeychainGetUserInteractionAllowed(state: *mut u8) -> OsStatus;
    /// Lets the file-based keychain show dialogs in this process (1) or not (0).
    fn SecKeychainSetUserInteractionAllowed(state: u8) -> OsStatus;
}

/// What:
///     `fn keychain_to_ourselves() -> MutexGuard<'static, ()>` waits for the lock and returns the proof of holding it;
///     `'static` says that the lock lives as long as the program.
///     `unwrap_or_else(PoisonError::into_inner)` takes the lock also after a thread that held it has crashed.
/// Why:
///     A call that may show a dialog takes only the lock,
///     so that no quiet call turns the dialogs off under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keychainToOurselves(): Disposable { return keychainCalls.acquire(); }
/// ```
pub(super) fn keychain_to_ourselves() -> MutexGuard<'static, ()> {
    return KEYCHAIN_CALLS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

/// What:
///     `struct KeychainDialogsOff` stands for "the dialogs are off",
///     from its making until it goes out of scope.
/// Why:
///     The switch is put back however the call ends,
///     also by an early return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeychainDialogsOff implements Disposable { previous: boolean; lock: Disposable; }
/// ```
pub(super) struct KeychainDialogsOff {
    /// Whether dialogs were allowed before,
    /// which is what is put back.
    previous: bool,
    /// The lock,
    /// held as long as the dialogs are off;
    /// the underscore says that nobody reads it.
    _lock: MutexGuard<'static, ()>,
}

/// What:
///     `impl Drop` holds the code that Rust runs when the value goes out of scope.
/// Why:
///     Nobody can forget to put the switch back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // [Symbol.dispose]() of the class
/// ```
impl Drop for KeychainDialogsOff {
    /// Puts the switch back to what it was.
    fn drop(&mut self) {
        // `unsafe` marks a call into C, which the compiler cannot check; this one takes a plain number.
        let status = unsafe { SecKeychainSetUserInteractionAllowed(u8::from(self.previous)) };
        if status != ERR_SEC_SUCCESS {
            tracing::debug!(status, "macOS Keychain user-interaction restore failed");
        }
    }
}

/// What:
///     `fn turn_keychain_dialogs_off() -> Option<KeychainDialogsOff>` takes the lock,
///     remembers the switch and turns it off.
///     `Some` holds the value that keeps it off;
///     `None` says that the system refused.
/// Why:
///     A caller that gets `None` leaves the keychain alone,
///     because its call could bring up a dialog nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function turnKeychainDialogsOff(): KeychainDialogsOff | undefined
/// ```
pub(super) fn turn_keychain_dialogs_off() -> Option<KeychainDialogsOff> {
    let lock = keychain_to_ourselves();
    let mut previous: u8 = 1;
    // `&raw mut previous` is the plain address of the number, for the C function to write into.
    let read = unsafe { SecKeychainGetUserInteractionAllowed(&raw mut previous) };
    if read != ERR_SEC_SUCCESS {
        tracing::debug!(
            status = read,
            "macOS Keychain could not read user interaction"
        );
        return None;
    }
    let turned_off = unsafe { SecKeychainSetUserInteractionAllowed(0) };
    if turned_off != ERR_SEC_SUCCESS {
        tracing::debug!(
            status = turned_off,
            "macOS Keychain could not disable user interaction"
        );
        return None;
    }
    return Some(KeychainDialogsOff {
        previous: previous != 0,
        _lock: lock,
    });
}

/// Tests of the switch,
/// none of which shows a dialog.
#[cfg(test)]
#[path = "macos_keychain_without_dialogs_tests.rs"]
mod tests;
