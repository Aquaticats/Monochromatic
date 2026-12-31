//! What:
//! The tools the account already has in its default toolchain store,
//! which a frozen install into another data folder reuses read-only.
//! Why:
//! An empty or wrong data folder must not download a tool the account already has,
//! and the account's folders must stay untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-accounts-installed-tools.ts
//! ```

/// Imports `RefCell` from `std::cell`,
/// the interior mutability a control uses to set one thread's account home.
#[cfg(test)]
use std::cell::RefCell;
/// Imports what a test uses from `std::path`.
#[cfg(test)]
use std::path::Path;

/// What:
/// The account home this test thread hands to the reuse decision.
/// Why:
/// A fixture's account lives in a disposable folder,
/// and no test reads the real account's password record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTestAccountHome = { value: undefined as string | undefined };
/// ```
#[cfg(test)]
thread_local! {
    /// The account home for this test thread,
    /// when one is set.
    static THE_TEST_ACCOUNT_HOME: RefCell<Option<std::path::PathBuf>> =
        const { RefCell::new(None) };
}

/// What:
/// The release of a test's account home,
/// which puts the thread back to the process's real answer.
/// Why:
/// A failed assertion must not leave another test with this test's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AccountHomeGuard { [Symbol.dispose]() { THE_TEST_ACCOUNT_HOME.value = undefined; } }
/// ```
#[cfg(test)]
pub(super) struct AccountHomeGuard;

/// The release of a test's account home.
#[cfg(test)]
impl Drop for AccountHomeGuard {
    /// What:
    /// Clears this thread's test account home.
    /// Why:
    /// The drop runs when the test ends normally or by panic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { THE_TEST_ACCOUNT_HOME.value = undefined; }
    /// ```
    fn drop(&mut self) {
        THE_TEST_ACCOUNT_HOME.with(|cell| {
            cell.borrow_mut().take();
        });
    }
}

/// What:
/// Runs `work` with `account_home` as this test thread's account home.
/// Why:
/// A fixture points the reuse decision at disposable folders
/// without reading the real account's password record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usingAccountHome<T>(accountHome: string, work: () => T): T
/// ```
#[cfg(test)]
pub(super) fn using_account_home<T>(
    account_home: &Path,
    work: impl FnOnce() -> T,
) -> T {
    THE_TEST_ACCOUNT_HOME.with(|cell| {
        cell.borrow_mut().replace(account_home.to_path_buf());
    });
    let _guard: AccountHomeGuard = AccountHomeGuard;
    return work();
}
