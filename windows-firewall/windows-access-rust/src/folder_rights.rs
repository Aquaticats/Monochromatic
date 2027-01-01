//! What:
//!     The one decision of who may change a Windows folder:
//!     the trusted accounts,
//!     the rights that count as writing,
//!     and the facts read from one folder's owner and access entries.
//! Why:
//!     The service and the commands judge the same folders,
//!     and one copy of the rule keeps them from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type AccessEntry = { aceType: number; flags: number; mask: number; accountSid: string };
//! export type FolderRights = { protected: boolean; ownerTrusted: boolean; ... };
//! export function classifyFolderRights(protected: boolean, ownerSid: string | undefined, entries: AccessEntry[], readers: string[]): FolderRights;
//! ```

/// What:
///     `TRUSTED_ACCOUNT_SIDS` names the only accounts no ordinary user controls:
///     the system account,
///     Builtin Administrators and TrustedInstaller.
///     Its sibling is the wider program-reader list,
///     which may read programs but must not write them.
/// Why:
///     An owner or allow entry with any other account belongs to someone who can change the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUSTED_ACCOUNT_SIDS = ['S-1-5-18', 'S-1-5-32-544', 'S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'];
/// ```
pub const TRUSTED_ACCOUNT_SIDS: [&str; 3] = [
    "S-1-5-18",
    "S-1-5-32-544",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];
/// What:
///     `CREATOR_OWNER_SID` is the creator-owner account of inherited entries.
/// Why:
///     A new file's creator may receive rights,
///     which is harmless only when the entry is inherit-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATOR_OWNER_SID = 'S-1-3-0';
/// ```
pub const CREATOR_OWNER_SID: &str = "S-1-3-0";
/// What:
///     `PROGRAM_READER_SIDS` names the accounts the program folder may show to when they only read it:
///     creator owner (only when inherit-only),
///     the app package accounts,
///     Users and Authenticated Users.
///     Its sibling `TRUSTED_ACCOUNT_SIDS` may also write it.
/// Why:
///     Reading accounts are harmless on program files and take-over files but must not appear on the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_READER_SIDS = ['S-1-3-0', 'S-1-15-2-1', 'S-1-15-2-2', 'S-1-5-32-545', 'S-1-5-11'];
/// ```
pub const PROGRAM_READER_SIDS: [&str; 5] = [
    "S-1-3-0",
    "S-1-15-2-1",
    "S-1-15-2-2",
    "S-1-5-32-545",
    "S-1-5-11",
];
/// What:
///     `ACE_TYPE_ALLOW` is the Windows entry type that grants rights.
/// Why:
///     Only allow entries can let an ordinary account change the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACE_TYPE_ALLOW = 0;
/// ```
pub const ACE_TYPE_ALLOW: u8 = 0;
/// What:
///     `ACE_TYPE_DENY` is the Windows entry type that refuses rights.
/// Why:
///     A deny entry grants nothing and is skipped while reading the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACE_TYPE_DENY = 1;
/// ```
pub const ACE_TYPE_DENY: u8 = 1;
/// What:
///     `INHERIT_ONLY_ACE_FLAG` marks an entry that applies only to children made later.
/// Why:
///     The folder itself gains no right from an inherit-only entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INHERIT_ONLY_ACE_FLAG = 0x08;
/// ```
pub const INHERIT_ONLY_ACE_FLAG: u8 = 0x08;
/// What:
///     `WRITE_RIGHTS_MASK` holds every right that lets an account change a file or folder:
///     write data,
///     append data,
///     write attributes,
///     write extended attributes,
///     delete children,
///     delete,
///     write permissions,
///     take ownership,
///     generic write and generic all.
///     Its sibling `REPLACE_RIGHTS_MASK` is its narrower rename-and-delete part.
/// Why:
///     A non-administrator allow entry with any bit here makes the folder writable by others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_RIGHTS_MASK = 0x2 | 0x4 | 0x10 | 0x40 | 0x100 | 0x10000 | 0x40000 | 0x80000 | 0x10000000 | 0x40000000;
/// ```
pub const WRITE_RIGHTS_MASK: u32 = 0x0000_0002
    | 0x0000_0004
    | 0x0000_0010
    | 0x0000_0040
    | 0x0000_0100
    | 0x0001_0000
    | 0x0004_0000
    | 0x0008_0000
    | 0x1000_0000
    | 0x4000_0000;
/// What:
///     `REPLACE_RIGHTS_MASK` holds the rights that let an account rename,
///     delete or re-permission a folder:
///     delete children,
///     delete,
///     write permissions,
///     take ownership,
///     generic write and generic all.
/// Why:
///     An entry with these rights can replace everything below the folder it sits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPLACE_RIGHTS_MASK = 0x40 | 0x10000 | 0x40000 | 0x80000 | 0x10000000 | 0x40000000;
/// ```
pub const REPLACE_RIGHTS_MASK: u32 =
    0x0000_0040 | 0x0001_0000 | 0x0004_0000 | 0x0008_0000 | 0x1000_0000 | 0x4000_0000;
/// What:
///     `ANCESTOR_REPLACE_RIGHTS_MASK` holds the rights that let an account replace a folder above the program,
///     leaving out generic all because Windows expands it differently on an ancestor.
/// Why:
///     The service runs from its program folder and only rename or permission rights on a parent can replace it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANCESTOR_REPLACE_RIGHTS_MASK = 0x40 | 0x10000 | 0x40000 | 0x80000 | 0x10000000;
/// ```
pub const ANCESTOR_REPLACE_RIGHTS_MASK: u32 =
    0x0000_0040 | 0x0001_0000 | 0x0004_0000 | 0x0008_0000 | 0x1000_0000;

/// What:
///     `AccessEntry` is one raw access entry read from a folder's permissions list:
///     its kind,
///     its flags,
///     its rights mask and the text of the account it names.
///     Its sibling `FolderRights` is the judged answer and drops the raw rights.
/// Why:
///     Keeping the raw entry lets the decision run on Linux without Windows structures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AccessEntry = { ace_type: number; flags: number; mask: number; account_sid: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessEntry {
    /// The Windows entry kind:
    /// allow,
    /// deny or an unknown value.
    pub ace_type: u8,
    /// The Windows entry flags,
    /// including inherit-only.
    pub flags: u8,
    /// The Windows access rights bits.
    pub mask: u32,
    /// The account identifier in its `S-1-...` text form.
    pub account_sid: String,
}

/// What:
///     `FolderRights` is what one folder's owner and permissions list mean for trust:
///     whether inheritance is blocked,
///     whether the owner is trusted,
///     which kinds of other-account access appear,
///     and how many allow entries were seen.
///     Its sibling is a bare boolean,
///     which could not tell the service which sentence to show.
/// Why:
///     Every folder check reads these same facts,
///     and the shared functions above decide from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderRights = { protected: boolean; owner_trusted: boolean; foreign_writer: boolean; foreign_replacer: boolean; foreign_allow: boolean; non_admin_allow: boolean; allowed_count: number; ancestor_foreign_replacer: boolean; foreign_unknown_ace: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderRights {
    /// Whether the permissions list blocks inheritance from the parent folder.
    pub protected: bool,
    /// Whether the owner is the system account,
    /// administrators or TrustedInstaller.
    pub owner_trusted: bool,
    /// Whether a non-trusted allow entry can write,
    /// replace or delete children on this path.
    pub foreign_writer: bool,
    /// Whether a non-trusted allow entry can rename,
    /// delete or re-permission this path.
    pub foreign_replacer: bool,
    /// Whether an allow entry names an account outside the trusted and reader lists,
    /// or an unknown entry kind appears.
    pub foreign_allow: bool,
    /// Whether an allow entry names anyone other than the trusted accounts,
    /// even an account that may only read.
    pub non_admin_allow: bool,
    /// How many allow entries the list holds.
    pub allowed_count: u32,
    /// Whether a direct non-trusted allow entry can rename,
    /// delete or re-permission a folder above the program.
    pub ancestor_foreign_replacer: bool,
    /// Whether the list holds an entry kind this code does not know.
    pub foreign_unknown_ace: bool,
}

/// What:
///     `top_folder_foreign_writer` is what the service's program folder check tests besides owner and kind:
///     a writer,
///     an unknown entry kind or no allow entry at all.
///     Its sibling `top_folder_is_safe` also requires a trusted owner.
/// Why:
///     The mask decision about who can write the program stays in this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function topFolderForeignWriter(rights: FolderRights): boolean {
///   return rights.foreign_writer || rights.foreign_unknown_ace || rights.allowed_count === 0;
/// }
/// ```
pub fn top_folder_foreign_writer(rights: &FolderRights) -> bool {
    // What: Combine the three facts that let an ordinary account overwrite the program.
    // Why: Callers keep their own owner sentence while sharing this write decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights.foreign_writer || rights.foreign_unknown_ace || rights.allowed_count === 0;
    // ```
    return rights.foreign_writer || rights.foreign_unknown_ace || rights.allowed_count == 0;
}

/// What:
///     `sid_text_is_in` says whether one account identifier text equals any in a list,
///     without regard to ASCII letter case.
/// Why:
///     Windows' SID text and the constants may spell the leading `S` in either case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidTextIsIn(sid: string, known: string[]): boolean {
///   return known.some((entry) => entry.toLowerCase() === sid.toLowerCase());
/// }
/// ```
fn sid_text_is_in(
    sid: &str,
    known: &[&str],
) -> bool {
    for entry in known {
        // What: Ask whether the two SID texts differ only in letter case.
        // Why: SID equality is the exact set of sub-authorities, never their spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.toLowerCase() === sid.toLowerCase()) return true;
        // ```
        if entry.eq_ignore_ascii_case(sid) {
            return true;
        }
    }
    return false;
}

/// What:
///     `classify_folder_rights` turns a folder's raw owner and entries into every trust fact the callers read.
/// Why:
///     The reading on Windows and the controls on Linux both feed this one judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyFolderRights(protectedFlag: boolean, ownerSid: string | undefined, entries: AccessEntry[], readers: string[]): FolderRights
/// ```
pub fn classify_folder_rights(
    protected_flag: bool,
    owner_sid: Option<&str>,
    entries: &[AccessEntry],
    readers: &[&str],
) -> FolderRights {
    // What: Start from an untrusted owner, which stays false when no owner SID was read.
    // Why: A missing owner means Windows denied or returned nothing, and trust fails closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ownerTrusted = false;
    // ```
    let mut owner_trusted: bool = false;
    // What: Compare a present owner SID against the trusted account list.
    // Why: Only the system account, administrators and TrustedInstaller may own a trusted folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ownerSid !== undefined && sidTextIsIn(ownerSid, TRUSTED_ACCOUNT_SIDS)) ownerTrusted = true;
    // ```
    if let Some(owner_text) = owner_sid {
        owner_trusted = sid_text_is_in(owner_text, &TRUSTED_ACCOUNT_SIDS);
    }
    // What: Build the result starting with no foreign entry seen.
    // Why: Every flag below must be decided from the entries, never assumed safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rights: FolderRights = { protected: protectedFlag, owner_trusted: ownerTrusted, ... };
    // ```
    let mut rights: FolderRights = FolderRights {
        protected: protected_flag,
        owner_trusted,
        foreign_writer: false,
        foreign_replacer: false,
        foreign_allow: false,
        non_admin_allow: false,
        allowed_count: 0,
        ancestor_foreign_replacer: false,
        foreign_unknown_ace: false,
    };
    // What: Walk every raw entry in order.
    // Why: Each allow entry may add its account and rights to the report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry in entries {
        // What: Skip entries that are not allow entries.
        // Why: Deny entries grant nothing, while any other kind fails closed as unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.ace_type !== ACE_TYPE_ALLOW) { if (entry.ace_type !== ACE_TYPE_DENY) { rights.foreign_unknown_ace = true; rights.foreign_allow = true; } continue; }
        // ```
        if entry.ace_type != ACE_TYPE_ALLOW {
            if entry.ace_type != ACE_TYPE_DENY {
                rights.foreign_unknown_ace = true;
                rights.foreign_allow = true;
            }
            continue;
        }
        // What: Count every allow entry, including entries only children inherit.
        // Why: A list with no allow entry grants nobody access and is refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rights.allowed_count = rights.allowed_count + 1;
        // ```
        rights.allowed_count = rights.allowed_count.saturating_add(1);
        // What: Read the three pieces of this allow entry.
        // Why: The account, rights mask and inherit-only flag decide every test below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mask = entry.mask; const flags = entry.flags; const sid = entry.account_sid;
        // ```
        let mask: u32 = entry.mask;
        let flags: u8 = entry.flags;
        let sid: &str = entry.account_sid.as_str();
        // What: Ask whether the entry belongs to a trusted account and whether it is inherit-only.
        // Why: These two answers gate the writer and allow checks below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const privileged = sidTextIsIn(sid, TRUSTED_ACCOUNT_SIDS);
        // const inheritOnly = (flags & INHERIT_ONLY_ACE_FLAG) !== 0;
        // ```
        let privileged: bool = sid_text_is_in(sid, &TRUSTED_ACCOUNT_SIDS);
        let inherit_only: bool = (flags & INHERIT_ONLY_ACE_FLAG) != 0;
        // What: Decide whether this entry is the creator-owner entry.
        // Why: Creator owner is harmless only for inherited rights and only above the data folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const creatorOwner = sid.toLowerCase() === CREATOR_OWNER_SID.toLowerCase();
        // ```
        let creator_owner: bool = sid.eq_ignore_ascii_case(CREATOR_OWNER_SID);
        // What: Decide whether this entry names a reader the program folder may show to.
        // Why: Reader accounts are allowed to read programs but still cannot write them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = sidTextIsIn(sid, readers);
        // ```
        let reader: bool = sid_text_is_in(sid, readers);
        // What: Skip the trusted-account tests for an account that is not trusted.
        // Why: Trusted accounts never count as others on any folder check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!privileged) { ... }
        // ```
        if !privileged {
            // What: Mark that an account other than the trusted ones has an allow entry.
            // Why: Data folders and the state file allow only the trusted accounts to read them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rights.non_admin_allow = true;
            // ```
            rights.non_admin_allow = true;
            // What: Decide whether inherited creator-owner rights are exempt from the writer tests.
            // Why: Windows adds that entry for children the creator will make, never for this folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const harmlessCreator = creatorOwner && inheritOnly;
            // ```
            let harmless_creator: bool = creator_owner && inherit_only;
            // What: Mark a writable entry by an ordinary account.
            // Why: That account could replace files or take the folder over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((mask & WRITE_RIGHTS_MASK) !== 0 && !harmlessCreator) rights.foreign_writer = true;
            // ```
            if (mask & WRITE_RIGHTS_MASK) != 0 && !harmless_creator {
                rights.foreign_writer = true;
            }
            // What: Mark an entry that may rename or re-permission this path.
            // Why: An ancestor with this right lets an ordinary account replace the program folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((mask & REPLACE_RIGHTS_MASK) !== 0 && !harmlessCreator) rights.foreign_replacer = true;
            // ```
            if (mask & REPLACE_RIGHTS_MASK) != 0 && !harmless_creator {
                rights.foreign_replacer = true;
            }
            // What: Mark an allow entry outside the allowed account list or with a direct creator-owner right.
            // Why: Read-only readers are harmless for program files but unknown accounts are not.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (creatorOwner) { if (!inheritOnly) rights.foreign_allow = true; }
            // else if (!reader) rights.foreign_allow = true;
            // ```
            if creator_owner {
                if !inherit_only {
                    rights.foreign_allow = true;
                }
            } else if !reader {
                rights.foreign_allow = true;
            }
            // What: Mark a direct replacement right that applies to a folder above the program.
            // Why: Inherit-only rights cannot rename or delete the ancestor folder itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!inheritOnly && (mask & ANCESTOR_REPLACE_RIGHTS_MASK) !== 0) rights.ancestor_foreign_replacer = true;
            // ```
            if !inherit_only && (mask & ANCESTOR_REPLACE_RIGHTS_MASK) != 0 {
                rights.ancestor_foreign_replacer = true;
            }
        }
    }
    // What: Return the finished report to the folder check.
    // Why: The caller decides its trust question from these shared facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights;
    // ```
    return rights;
}

/// What:
///     `access_is_trusted_only` says the owner is trusted and every allow entry belongs to a trusted account,
///     with at least one allow entry and no unknown kind.
///     Its sibling `folder_is_admin_only_writable` also requires the permissions list to be protected.
/// Why:
///     The data folder and state file allow only the system account and administrators to read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accessIsTrustedOnly(rights: FolderRights): boolean {
///   return rights.owner_trusted && !rights.foreign_unknown_ace && !rights.foreign_allow && !rights.foreign_writer && !rights.foreign_replacer && !rights.non_admin_allow && rights.allowed_count > 0;
/// }
/// ```
pub fn access_is_trusted_only(rights: &FolderRights) -> bool {
    // What: Combine every reason another account could touch or read the path.
    // Why: The service's state file check uses this without requiring a protected list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights.owner_trusted && !rights.foreign_unknown_ace && !rights.foreign_allow && !rights.foreign_writer && !rights.foreign_replacer && !rights.non_admin_allow && rights.allowed_count > 0;
    // ```
    return rights.owner_trusted
        && !rights.foreign_unknown_ace
        && !rights.foreign_allow
        && !rights.foreign_writer
        && !rights.foreign_replacer
        && !rights.non_admin_allow
        && rights.allowed_count > 0;
}

/// What:
///     `folder_is_admin_only_writable` says only the system account,
///     administrators or TrustedInstaller can read or change a protected folder.
/// Why:
///     The removal reads the service state only from such a folder,
///     and the service trusts its data folder on the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderIsAdminOnlyWritable(rights: FolderRights): boolean {
///   return rights.protected && accessIsTrustedOnly(rights);
/// }
/// ```
pub fn folder_is_admin_only_writable(rights: &FolderRights) -> bool {
    // What: Require a protected permissions list beside the trusted-only entries.
    // Why: Without protection the parent folder could add a write entry later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights.protected && accessIsTrustedOnly(rights);
    // ```
    return rights.protected && access_is_trusted_only(rights);
}

/// What:
///     `program_folder_is_safe` says the program folder or file has a trusted owner,
///     no unknown entry kind and no writer or replacement right for others.
/// Why:
///     The service runs as the system account from this folder,
///     and read-only readers are harmless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFolderIsSafe(rights: FolderRights): boolean {
///   return rights.owner_trusted && !rights.foreign_writer && !rights.foreign_replacer && !rights.foreign_unknown_ace && rights.allowed_count > 0;
/// }
/// ```
pub fn program_folder_is_safe(rights: &FolderRights) -> bool {
    // What: Require a trusted owner and no replacement right by others.
    // Why: Either lets another account replace the service program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights.owner_trusted && !rights.foreign_writer && !rights.foreign_replacer && !rights.foreign_unknown_ace && rights.allowed_count > 0;
    // ```
    return rights.owner_trusted
        && !rights.foreign_writer
        && !rights.foreign_replacer
        && !rights.foreign_unknown_ace
        && rights.allowed_count > 0;
}

/// What:
///     `ancestor_folder_is_safe` says a folder above the program has a trusted owner,
///     no unknown entry kind and no direct non-trusted entry that can replace the folder itself.
/// Why:
///     Read-only readers and inherit-only entries above the program cannot replace it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ancestorFolderIsSafe(rights: FolderRights): boolean {
///   return rights.owner_trusted && !rights.foreign_unknown_ace && !rights.ancestor_foreign_replacer;
/// }
/// ```
pub fn ancestor_folder_is_safe(rights: &FolderRights) -> bool {
    // What: Check the owner, unknown kinds and the direct ancestor replacement flag.
    // Why: Those are the only rights that can replace the program folder from above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rights.owner_trusted && !rights.foreign_unknown_ace && !rights.ancestor_foreign_replacer;
    // ```
    return rights.owner_trusted
        && !rights.foreign_unknown_ace
        && !rights.ancestor_foreign_replacer;
}

/// What:
///     `is_trusted_account` says one account identifier text names the system account,
///     administrators or TrustedInstaller.
/// Why:
///     Tests and callers can ask about one account without rebuilding the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTrustedAccount(sid: string): boolean
/// ```
pub fn is_trusted_account(sid: &str) -> bool {
    // What: Compare one account identifier with the shared trusted list.
    // Why: Every trusted-owner question uses the same three identifiers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sidTextIsIn(sid, TRUSTED_ACCOUNT_SIDS);
    // ```
    return sid_text_is_in(sid, &TRUSTED_ACCOUNT_SIDS);
}

/// What:
///     `mod tests` declares the sidecar controls for the folder rights decision.
/// Why:
///     The decision has no Windows call and every case runs on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_rights_tests.rs` beside `folder_rights.rs`.
/// ```
#[cfg(test)]
#[path = "folder_rights_tests.rs"]
mod tests;
