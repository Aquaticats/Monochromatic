//! What:
//! The one step that remembers the checkout of a `podman` call in the person's own state folder:
//! it finds the main checkout,
//! asks nothing when that checkout was remembered within the day,
//! asks whether the call works on the person's own storage,
//! and writes the record whole when it does.
//! Why:
//! The manager question costs a socket exchange on every call,
//! so a checkout already recorded today needs none of it;
//! and a call on another storage must write nothing at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rememberCall(state: string, folder: string, arguments: string[], facts: StorageFacts, askManager: (uid: number) => ManagerXdgFolders | undefined): boolean
//! ```

/// Import the four manager XDG folders the manager question answers with.
use crate::manager_xdg_folders::{
    ManagerXdgFolders,
    ask_the_accounts_manager,
};
/// Import the checkout lookup and the record helpers.
use crate::remembered_checkouts::{
    main_checkout_of,
    record_file_of,
    touched_today,
    write_record,
};
/// Import the storage facts and the storage question.
use crate::storage_of_the_person::{
    StorageFacts,
    call_works_on_the_persons_own_storage_with,
    this_process_facts,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the wall clock the one-day rule counts from.
use std::time::SystemTime;

/// What:
/// `pub fn remember_call(...) -> Result<bool, String>` remembers the main checkout of `folder` when `folder` is
/// inside a checkout and `arguments` work on the person's own storage.
/// Why:
/// `Ok(true)` means a record was written,
/// `Ok(false)` means nothing was written,
/// and `Err` means the folder is not inside a checkout or the record could not be written;
/// the shadow drops the answer so a failure never stops or delays the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rememberCall(state: string, folder: string, arguments: string[], facts: StorageFacts, askManager: (uid: number) => ManagerXdgFolders | undefined): boolean {
///   const checkout = mainCheckoutOf(folder); if (checkout === undefined) throw new Error(`${folder} is not in a checkout`);
///   const record = recordFileOf(state, checkout);
///   if (touchedToday(record, new Date())) return false;
///   if (!callWorksOnThePersonsOwnStorageWith(arguments, facts, askManager)) return false;
///   writeRecord(record, checkout);
///   return true;
/// }
/// ```
pub fn remember_call(
    state: &Path,
    folder: &Path,
    arguments: &[&str],
    facts: &StorageFacts,
    ask_manager: &mut dyn FnMut(u32) -> Option<ManagerXdgFolders>,
) -> Result<bool, String> {
    let Some(checkout) = main_checkout_of(folder) else {
        return Err(format!("{} is not in a checkout", folder.display()));
    };
    let record: PathBuf = record_file_of(state, &checkout);
    // What: `touched_today` reads only the record's date.
    // Why: a checkout remembered today asks the manager nothing, whatever home this call has.
    if touched_today(&record, SystemTime::now()) {
        return Ok(false);
    }
    if !call_works_on_the_persons_own_storage_with(arguments, facts, ask_manager) {
        return Ok(false);
    }
    write_record(&record, &checkout)?;
    return Ok(true);
}

/// What:
/// `pub fn remember_call_in_this_process(state: &Path, folder: &Path, arguments: &[&str]) -> Result<bool, String>`
/// remembers a call with this process's facts and the account's real user manager.
/// Why:
/// The shadow remembers a call through one function with no injection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rememberCallInThisProcess(state: string, folder: string, arguments: string[]): boolean {
///   return rememberCall(state, folder, arguments, thisProcessFacts(), askTheAccountsManager);
/// }
/// ```
pub fn remember_call_in_this_process(
    state: &Path,
    folder: &Path,
    arguments: &[&str],
) -> Result<bool, String> {
    let facts: StorageFacts = this_process_facts();
    return remember_call(state, folder, arguments, &facts, &mut |uid| {
        return ask_the_accounts_manager(uid);
    });
}

/// The tests of remembering a call.
#[cfg(test)]
#[path = "remembered_call_on_the_persons_storage_tests.rs"]
mod remembered_call_on_the_persons_storage_tests;
