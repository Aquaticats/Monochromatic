//! What:
//! Says which of the folder-list rules holds at the folder `chromapm doctor` stands in.
//! Why:
//! A person in a linked worktree needs to know whether its own list is allowed,
//! whether it matches the main checkout's allowed list,
//! whether it uses the main checkout's allowed folders,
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
/// Imports the checkout list's relative path,
/// so the doctor reads the same file the hooks read.
use super::the_folders_a_checkout_adds_to_path::CHECKOUT_LIST_RELATIVE_PATH;
/// Imports the linked-worktree finder that proves a `.git` file belongs to this worktree.
use super::the_linked_worktree_of_a_checkout::linked_worktree_of;
/// Imports the question whether `chromapm forbid` was typed in this worktree.
use super::the_worktrees_a_person_forbade::is_worktree_forbidden;
/// Imports where a checkout's allowed copy stands.
use super::where_a_persons_allowances_stand::allowed_list_file;
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Answers the bytes of `checkout`'s folders list when its allowed copy exists and holds the same bytes.
/// Why:
/// Rules 2,
/// 3 and 4 all rest on an allowed copy that matches the list byte for byte,
/// as the shell hooks compare them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedListBytes(env: EnvMap, home: string, checkout: string): Uint8Array | undefined {
///   const list = join(checkout, '.chromapm/environment.list');
///   let bytes; try { bytes = readFileSync(list) } catch { return undefined }
///   try { const allowed = readFileSync(allowedListFile(env, home, checkout)); return Buffer.from(allowed).equals(bytes) ? bytes : undefined } catch { return undefined }
/// }
/// ```
fn allowed_list_bytes(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Option<Vec<u8>> {
    let list_path = checkout.join(CHECKOUT_LIST_RELATIVE_PATH);
    // What: `?` returns `None` from this function when the list cannot be read.
    // Why: without a list there are no bytes to compare with an allowed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Try a filesystem call and return undefined on failure.
    // ```
    let bytes: Vec<u8> = fs::read(&list_path).ok()?;
    // What: `?` returns `None` when the allowed copy's path cannot be named.
    // Why: an unresolved checkout has no allowed copy to compare with.
    let allowed_file = allowed_list_file(env, home, checkout).ok()?;
    // What: `?` returns `None` when the allowed copy is missing or unreadable.
    // Why: a list without a readable allowed copy is not allowed.
    let allowed: Vec<u8> = fs::read(&allowed_file).ok()?;
    if allowed == bytes {
        return Some(bytes);
    }
    return None;
}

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
/// A person in a worktree reads the same decision the shell hooks make,
/// and `doctor` prints this line without changing its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ruleLineWhereStanding(home: string, env: EnvMap, start: string): string | undefined {
///   const root = placeTheHookStandsIn(start); if (!root) return undefined;
///   const physical = realpathSync(root);
///   const own = allowedListBytes(env, home, physical);
///   if (own) return `${physical}: ...`;
///   const worktree = linkedWorktreeOf(physical);
///   if (worktree && !isWorktreeForbidden(env, home, physical)) {
///     const main = realpathSync(worktree.mainCheckout);
///     const mainAllowed = allowedListBytes(env, home, main);
///     if (mainAllowed) {
///       const ownBytes = readFileSync(join(physical, '.chromapm/environment.list'))?...
///       if (ownBytes && equals(ownBytes, mainAllowed)) return `... matches the main checkout's ...`;
///       return `... uses the main checkout's ...`;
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
    if let Some(worktree) = linked_worktree_of(&physical) {
        let forbidden: bool = is_worktree_forbidden(env, home, &physical).unwrap_or(false);
        if !forbidden
            && let Ok(main) = fs::canonicalize(&worktree.main_checkout)
            && let Some(main_bytes) = allowed_list_bytes(env, home, &main)
        {
            let main_place = shown_in_a_sentence(&main);
            let own_bytes: Option<Vec<u8>> =
                fs::read(physical.join(CHECKOUT_LIST_RELATIVE_PATH)).ok();
            if own_bytes.as_deref() == Some(main_bytes.as_slice()) {
                return Some(format!(
                    "chromapm: {place}: this worktree's folders list matches the allowed list of the main checkout {main_place}"
                ));
            }
            if list_exists {
                return Some(format!(
                    "chromapm: {place}: this worktree uses the allowed folders of the main checkout {main_place}, and its own folders list differs and is not allowed on this computer; type: chromapm allow"
                ));
            }
            return Some(format!(
                "chromapm: {place}: this worktree uses the allowed folders of the main checkout {main_place}"
            ));
        }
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
