//! What:
//!     The sentences a person reads when wfwc checks who may change one folder.
//! Why:
//!     Rule core is the one place that writes a person's words,
//!     and the testdata file beside the screens holds the accepted text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cannotReadOwnerAndRights(path: string, windowsError: number): string;
//! ```

/// What:
///     `cannot_read_owner_and_rights` names the folder and Windows' number when its owner and rights cannot be read.
/// Why:
///     A failed security read needs the exact folder and error the person can look up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotReadOwnerAndRights(path: string, windowsError: number): string
/// ```
pub fn cannot_read_owner_and_rights(
    path: &str,
    windows_error: u32,
) -> String {
    // What: `format!` builds the accepted sentence with the folder and Windows' error number.
    // Why: The caller shows one line naming what failed and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read the owner and ACL of ${path}: Windows error ${windowsError}`;
    // ```
    return format!("cannot read the owner and ACL of {path}: Windows error {windows_error}");
}

/// What:
///     `cannot_read_account_identifier` names the folder and detail when one account identifier cannot be read.
/// Why:
///     An unreadable account identifier must refuse trust with the path it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotReadAccountIdentifier(path: string, detail: string): string
/// ```
pub fn cannot_read_account_identifier(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with the folder and error detail.
    // Why: The person sees which folder's entry could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read the account identifier of an entry on ${path}: ${detail}`;
    // ```
    return format!("cannot read the account identifier of an entry on {path}: {detail}");
}

/// What:
///     `cannot_read_access_entries` names the folder and detail when its list of access entries cannot be read.
/// Why:
///     An unreadable access list must refuse the folder and say which one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotReadAccessEntries(path: string, detail: string): string
/// ```
pub fn cannot_read_access_entries(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with the folder and detail.
    // Why: The caller shows why the folder's entries could not be judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read the access entries of ${path}: ${detail}`;
    // ```
    return format!("cannot read the access entries of {path}: {detail}");
}

/// What:
///     `folder_has_no_dacl` names the folder whose permissions list is missing.
/// Why:
///     A folder with no list of who may change it cannot be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderHasNoDacl(path: string): string
/// ```
pub fn folder_has_no_dacl(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the folder.
    // Why: The person sees which folder lacks a permissions list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${path} has no DACL`;
    // ```
    return format!("{path} has no DACL");
}

/// What:
///     `cannot_inspect_path` names the path and error when its attributes cannot be read.
/// Why:
///     A link check that cannot read metadata must refuse with the exact path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotInspectPath(path: string, detail: string): string
/// ```
pub fn cannot_inspect_path(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with the path and detail.
    // Why: The person sees which path Windows would not inspect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot inspect ${path}: ${detail}`;
    // ```
    return format!("cannot inspect {path}: {detail}");
}

/// What:
///     `program_has_no_folder` says the service program path has no parent folder.
/// Why:
///     The program folder check cannot judge a path with no folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programHasNoFolder(): string
/// ```
pub fn program_has_no_folder() -> &'static str {
    // What: Return the fixed refusal sentence.
    // Why: The check runs before any path can be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the program has no folder';
    // ```
    return "the program has no folder";
}

/// What:
///     `refusing_link` names a path that is a link or junction.
/// Why:
///     A link can send the service to a folder the person did not choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusingLink(path: string): string
/// ```
pub fn refusing_link(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path.
    // Why: The person sees which link or junction was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `refusing to run from ${path}: it is a link or junction`;
    // ```
    return format!("refusing to run from {path}: it is a link or junction");
}

/// What:
///     `refusing_ancestor_replacement` names an above folder an ordinary account can replace or re-permission.
/// Why:
///     Replacing a parent folder would let that account replace the service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusingAncestorReplacement(path: string): string
/// ```
pub fn refusing_ancestor_replacement(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the ancestor path.
    // Why: The person sees which folder above the program is unsafe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `refusing to run from ${path}: an ordinary account can replace or re-permission a folder above it`;
    // ```
    return format!(
        "refusing to run from {path}: an ordinary account can replace or re-permission a folder above it"
    );
}

/// What:
///     `refusing_program_owner` names a program folder or file whose owner can change its rights.
/// Why:
///     The owner may grant themselves write access later,
///     so the folder cannot be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusingProgramOwner(path: string): string
/// ```
pub fn refusing_program_owner(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path and advice.
    // Why: The person sees which owner must be changed and where to move wfwc.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `refusing to run from ${path}: its owner can change its rights; move wfwc-svc.exe to a folder only administrators own`;
    // ```
    return format!(
        "refusing to run from {path}: its owner can change its rights; move wfwc-svc.exe to a folder only administrators own"
    );
}

/// What:
///     `refusing_program_writable` names a program folder or file ordinary accounts can write or change.
/// Why:
///     A writable service program could be replaced by an ordinary user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusingProgramWritable(path: string): string
/// ```
pub fn refusing_program_writable(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path and advice.
    // Why: The person sees what is wrong and where to move wfwc-svc.exe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `refusing to run from ${path}: ordinary accounts can write or change it; move wfwc-svc.exe to a folder only administrators can write`;
    // ```
    return format!(
        "refusing to run from {path}: ordinary accounts can write or change it; move wfwc-svc.exe to a folder only administrators can write"
    );
}

/// What:
///     `data_folder_is_link_for_create` names a link at the data folder path before creation.
/// Why:
///     The service must refuse to create its folder through a link an ordinary user planted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderIsLinkForCreate(path: string): string
/// ```
pub fn data_folder_is_link_for_create(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the data folder path.
    // Why: The person sees which link blocks the service folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the data folder ${path} is a link or junction; remove it so the service can create its own folder`;
    // ```
    return format!(
        "the data folder {path} is a link or junction; remove it so the service can create its own folder"
    );
}

/// What:
///     `data_folder_is_link_for_trust` names a link at the data folder path before trusting it.
/// Why:
///     The service must not read stored answers through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderIsLinkForTrust(path: string): string
/// ```
pub fn data_folder_is_link_for_trust(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the data folder path.
    // Why: The person sees which link makes the folder untrusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the data folder ${path} is a link or junction; remove it before the service can trust it`;
    // ```
    return format!(
        "the data folder {path} is a link or junction; remove it before the service can trust it"
    );
}

/// What:
///     `data_folder_not_a_folder` names a path at the data folder location that is not a folder.
/// Why:
///     A file at that path cannot hold the service state and must be repaired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderNotAFolder(path: string): string
/// ```
pub fn data_folder_not_a_folder(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path and advice.
    // Why: The person sees that the data folder location holds something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the data folder ${path} is not a folder; run install to repair it`;
    // ```
    return format!("the data folder {path} is not a folder; run install to repair it");
}

/// What:
///     `data_folder_wrong_owner` names a data folder with a wrong owner or inherited permissions.
/// Why:
///     An ordinary owner or inherited write entry can change the stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderWrongOwner(path: string): string
/// ```
pub fn data_folder_wrong_owner(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path and repair advice.
    // Why: The person sees why the folder is refused and what command repairs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the data folder ${path} has the wrong owner or inherits permissions; run install to repair it`;
    // ```
    return format!(
        "the data folder {path} has the wrong owner or inherits permissions; run install to repair it"
    );
}

/// What:
///     `data_folder_not_admin_only` names a data folder others besides administrators can use.
/// Why:
///     A data folder readable by ordinary accounts can leak or change the answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderNotAdminOnly(path: string): string
/// ```
pub fn data_folder_not_admin_only(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the path and repair advice.
    // Why: The person sees the exact requirement and what command repairs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the data folder ${path} must be readable and writable only by the system account and administrators; run install to repair it`;
    // ```
    return format!(
        "the data folder {path} must be readable and writable only by the system account and administrators; run install to repair it"
    );
}

/// What:
///     `state_file_is_link` names a link at the state file path.
/// Why:
///     The service must not read or write its state through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFileIsLink(path: string): string
/// ```
pub fn state_file_is_link(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the state file path.
    // Why: The person sees which link prevents trusting the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the state file ${path} is a link or junction; remove it before the service can trust it`;
    // ```
    return format!(
        "the state file {path} is a link or junction; remove it before the service can trust it"
    );
}

/// What:
///     `state_file_not_admin_only` names a state file others besides administrators can use.
/// Why:
///     A state file an ordinary account can change could inject firewall answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFileNotAdminOnly(path: string): string
/// ```
pub fn state_file_not_admin_only(path: &str) -> String {
    // What: `format!` builds the accepted sentence with the state file path.
    // Why: The person sees the exact requirement for the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the state file ${path} must be readable and writable only by the system account and administrators`;
    // ```
    return format!(
        "the state file {path} must be readable and writable only by the system account and administrators"
    );
}

/// What:
///     `cannot_create_data_folder` names the data folder and error that stopped its creation.
/// Why:
///     The service cannot start without its protected data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotCreateDataFolder(path: string, detail: string): string
/// ```
pub fn cannot_create_data_folder(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with path and error detail.
    // Why: The person sees where creation failed and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot create the data folder ${path}: ${detail}`;
    // ```
    return format!("cannot create the data folder {path}: {detail}");
}

/// What:
///     `cannot_create_path` names a path and error that stopped its creation.
/// Why:
///     Repair cannot recreate a moved-aside data folder when its parent refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotCreatePath(path: string, detail: string): string
/// ```
pub fn cannot_create_path(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with path and error detail.
    // Why: The person sees which folder could not be made and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot create ${path}: ${detail}`;
    // ```
    return format!("cannot create {path}: {detail}");
}

/// What:
///     `cannot_list_folder` names a folder and error that stopped its listing.
/// Why:
///     Repair must rename every old entry and cannot continue without listing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotListFolder(path: string, detail: string): string
/// ```
pub fn cannot_list_folder(
    path: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with path and error detail.
    // Why: The person sees which folder could not be listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot list ${path}: ${detail}`;
    // ```
    return format!("cannot list {path}: {detail}");
}

/// What:
///     `cannot_move_data_path_aside` names the kind of item and error that stopped moving it aside.
/// Why:
///     A planted link or file at the data folder path must be moved aside without blocking setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotMoveDataPathAside(kind: string, detail: string): string
/// ```
pub fn cannot_move_data_path_aside(
    kind: &str,
    detail: &str,
) -> String {
    // What: `format!` builds the accepted sentence with the item kind and error detail.
    // Why: The person sees what could not be moved and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot move the data path ${kind} aside: ${detail}`;
    // ```
    return format!("cannot move the data path {kind} aside: {detail}");
}

/// What:
///     `cannot_build_data_acl` names the error that stopped building the data folder permissions.
/// Why:
///     The fixed permissions text must parse before it can protect anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotBuildDataAcl(detail: string): string
/// ```
pub fn cannot_build_data_acl(detail: &str) -> String {
    // What: `format!` builds the accepted sentence with error detail.
    // Why: The person sees that the permission text itself was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot build the data folder ACL: ${detail}`;
    // ```
    return format!("cannot build the data folder ACL: {detail}");
}

/// What:
///     `cannot_set_data_acl` names the path and Windows error that refused applying the data permissions.
/// Why:
///     A failed permission write leaves the folder untrusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotSetDataAcl(path: string, windowsError: number): string
/// ```
pub fn cannot_set_data_acl(
    path: &str,
    windows_error: u32,
) -> String {
    // What: `format!` builds the accepted sentence with path and Windows' error number.
    // Why: The person sees which folder was not protected and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot set the data ACL on ${path}: Windows error ${windowsError}`;
    // ```
    return format!("cannot set the data ACL on {path}: Windows error {windows_error}");
}

/// What:
///     `built_acl_has_no_dacl` says the parsed permission text held no permissions list.
/// Why:
///     Applying an empty list would make the folder unreadable or unprotected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtAclHasNoDacl(): string
/// ```
pub fn built_acl_has_no_dacl() -> &'static str {
    // What: Return the fixed refusal sentence.
    // Why: The failure needs no path or detail to explain itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the built ACL has no DACL';
    // ```
    return "the built ACL has no DACL";
}

/// What:
///     `cannot_parse_administrators_sid` names the error that stopped reading the Administrators account.
/// Why:
///     Repair sets Administrators as owner and needs its account identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotParseAdministratorsSid(detail: string): string
/// ```
pub fn cannot_parse_administrators_sid(detail: &str) -> String {
    // What: `format!` builds the accepted sentence with error detail.
    // Why: The person sees that the built-in account identifier was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot parse the Administrators SID: ${detail}`;
    // ```
    return format!("cannot parse the Administrators SID: {detail}");
}

/// What:
///     `cannot_repair_data_folder` names the data folder and Windows error that stopped its repair.
/// Why:
///     Install cannot finish while the data folder stays untrusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotRepairDataFolder(path: string, windowsError: number): string
/// ```
pub fn cannot_repair_data_folder(
    path: &str,
    windows_error: u32,
) -> String {
    // What: `format!` builds the accepted sentence with path and Windows' error number.
    // Why: The person sees which folder could not be repaired and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot repair the data folder ${path}: Windows error ${windowsError}`;
    // ```
    return format!("cannot repair the data folder {path}: Windows error {windows_error}");
}

/// What:
///     `install_folder_not_there` says the install folder doctor was asked to check is missing.
/// Why:
///     Doctor reports a missing folder separately from readable permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installFolderNotThere(): string
/// ```
pub fn install_folder_not_there() -> &'static str {
    // What: Return the fixed sentence.
    // Why: The reason needs no path because doctor names the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the install folder is not there';
    // ```
    return "the install folder is not there";
}

/// What:
///     `cannot_read_folder_permissions` names the error that stopped reading a folder's permissions.
/// Why:
///     Doctor reports an unreadable install folder instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannotReadFolderPermissions(detail: string): string
/// ```
pub fn cannot_read_folder_permissions(detail: &str) -> String {
    // What: `format!` builds the accepted sentence with error detail.
    // Why: The person sees why the permissions could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read the folder permissions: ${detail}`;
    // ```
    return format!("cannot read the folder permissions: {detail}");
}

/// What:
///     `mod tests` declares the sidecar controls for the folder permission sentences.
/// Why:
///     The controls stay out of the shipped library and compare every sentence with testdata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_permission_text_tests.rs` beside `folder_permission_text.rs`.
/// ```
#[cfg(test)]
#[path = "folder_permission_text_tests.rs"]
mod tests;
