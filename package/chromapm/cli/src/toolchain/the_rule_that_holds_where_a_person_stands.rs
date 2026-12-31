//! What:
//! Says which of the folder-list rules holds at the folder `chromapm doctor` stands in.
//! Why:
//! A person in a borrowed folder needs to know whether its own list is allowed,
//! whether it matches the donor's allowed list,
//! whether it uses the donor's allowed folders,
//! or whether no allowance applies there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-rule-that-holds-where-a-person-stands.ts
//! export function ruleLineWhereStanding(home: string, env: EnvMap, start: string): string | undefined
//! ```

/// Imports the file-system module that reads the checkout's list and allowed copies.
use std::fs;
/// Imports the borrowed path type.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The starting folder and each folder above it are lent while the checkout is found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// Imports `EnvMap` from `super::scope`,
/// which names the person's state folder for the allowed copies.
use super::scope::EnvMap;
/// Imports the allowed-list proof and the borrowed record from the allowance module.
use super::the_borrowed_allowance_of_a_folder::{
    allowed_list_bytes,
    is_forbidden,
    read_borrowed_donor,
};
/// Imports the checkout list's relative path,
/// so the doctor reads the same file the hooks read.
use super::the_folders_a_checkout_adds_to_path::CHECKOUT_LIST_RELATIVE_PATH;
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Finds the checkout root the hooks find from `start`,
/// stopping at the nearest folder with a folders list or a `.git` entry.
/// Why:
/// `doctor` reports the rule at the place a shell hook would apply it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeTheHookStandsIn(start: string): string | undefined {
///   for (const dir of ancestors(start)) {
///     if (isFile(join(dir, '.chromapm/environment.list'))) return dir;
///     if (existsSync(join(dir, '.git'))) return dir;
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn place_the_hook_stands_in(start: &Path) -> Option<std::path::PathBuf> {
    for dir in start.ancestors() {
        if dir.join(CHECKOUT_LIST_RELATIVE_PATH).is_file() {
            return Some(dir.to_path_buf());
        }
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
    }
    return None;
}

/// What:
/// Builds the line that names which folder-list rule holds at `start`,
/// or answers nothing when `start` is outside every checkout.
/// Why:
/// A person in a borrowed folder reads the same decision the shell hooks make,
/// and `doctor` prints this line without changing its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ruleLineWhereStanding(home: string, env: EnvMap, start: string): string | undefined {
///   const root = placeTheHookStandsIn(start); if (!root) return undefined;
///   const physical = realpathSync(root);
///   const own = allowedListBytes(env, home, physical);
///   if (own) return `${physical}: ...`;
///   if (!isForbidden(env, home, physical)) {
///     const donorRaw = readBorrowedDonor(env, home, physical);
///     const donor = donorRaw ? realpathSync(donorRaw) : undefined;
///     const donorAllowed = donor ? allowedListBytes(env, home, donor) : undefined;
///     if (donorAllowed) {
///       const ownBytes = readFileSync(join(physical, '.chromapm/environment.list'))?...
///       if (ownBytes && equals(ownBytes, donorAllowed)) return `... matches the donor's ...`;
///       return `... uses the donor's ...`;
///     }
///   }
///   return `... not allowed ...`;
/// }
/// ```
pub fn rule_line_where_standing(
    home: &Path,
    env: &EnvMap,
    start: &Path,
) -> Option<String> {
    // What: `?` returns `None` when the starting folder is outside every checkout.
    // Why: outside a checkout no folder-list rule applies.
    let root = place_the_hook_stands_in(start)?;
    let Ok(physical) = fs::canonicalize(&root) else {
        return None;
    };
    let place = shown_in_a_sentence(&physical);
    if allowed_list_bytes(env, home, &physical).is_some() {
        return Some(format!(
            "chromapm: {place}: this checkout's folders list is allowed on this computer"
        ));
    }
    let list_exists: bool = physical.join(CHECKOUT_LIST_RELATIVE_PATH).is_file();
    if !is_forbidden(env, home, &physical).unwrap_or(false)
        && let Some(donor_raw) = read_borrowed_donor(env, home, &physical).unwrap_or(None)
        && let Ok(donor) = fs::canonicalize(&donor_raw)
        && let Some(donor_bytes) = allowed_list_bytes(env, home, &donor)
    {
        let donor_place = shown_in_a_sentence(&donor);
        let own_bytes: Option<Vec<u8>> = fs::read(physical.join(CHECKOUT_LIST_RELATIVE_PATH)).ok();
        if own_bytes.as_deref() == Some(donor_bytes.as_slice()) {
            return Some(format!(
                "chromapm: {place}: this folder's folders list matches the allowed list of the folder {donor_place} it borrows from"
            ));
        }
        if list_exists {
            return Some(format!(
                "chromapm: {place}: this folder uses the allowed folders of the folder {donor_place} it borrows from, and its own folders list differs and is not allowed on this computer; type: chromapm allow"
            ));
        }
        return Some(format!(
            "chromapm: {place}: this folder uses the allowed folders of the folder {donor_place} it borrows from"
        ));
    }
    if list_exists {
        return Some(format!(
            "chromapm: {place}: this checkout's folders list is not allowed on this computer; type: chromapm allow"
        ));
    }
    return Some(format!(
        "chromapm: {place}: no allowed folders list applies here"
    ));
}
