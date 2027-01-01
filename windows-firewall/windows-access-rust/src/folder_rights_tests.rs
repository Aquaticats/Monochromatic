//! Controls for the one folder rights decision that Linux can judge without Windows.
//! The cases come from the service's Windows tests and the removal's trusted data folder check,
//! so both sides keep the answers they gave before.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// The owner that every trusted folder may have.
const ADMIN_OWNER: &str = "S-1-5-32-544";
/// The system account that owns the owner-side allow entries.
const SYSTEM_SID: &str = "S-1-5-18";
/// The administrators account that owns the owner-side allow entries.
const ADMIN_SID: &str = "S-1-5-32-544";
/// The TrustedInstaller account that owns Windows files.
const TRUSTED_INSTALLER_SID: &str =
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464";
/// The members of the built-in Users group that may read program folders.
const USERS_SID: &str = "S-1-5-32-545";
/// Authenticated users that may read program folders.
const AUTHENTICATED_USERS_SID: &str = "S-1-5-11";
/// The creator owner SID that only counts as a writer when not inherit-only.
const CREATOR_OWNER: &str = "S-1-3-0";
/// The app package entry that Windows itself sets on C:\ with read-only rights.
const WINDOWS_APP_PACKAGE_SID: &str = "S-1-15-3-65536-1888954469-739942743-1668119174-2468466756-4239452838-1296943325-355587736-700089176";
/// The read and execute rights Windows itself sets for that app package entry.
const WINDOWS_APP_PACKAGE_READ_MASK: u32 = 0x1000a1;
/// The inherit-only rights Windows itself sets for authenticated users on C:\.
const WINDOWS_ROOT_AUTHENTICATED_MASK: u32 = 0xE001_0000;
/// Inherit from parent and apply to children,
/// but not to this folder itself.
const INHERIT_ONLY_FLAGS: u8 = 0x03 | INHERIT_ONLY_ACE_FLAG;

/// Builds one allow entry with the given flags,
/// mask and account.
fn allow_entry(
    account_sid: &str,
    mask: u32,
    flags: u8,
) -> AccessEntry {
    return AccessEntry {
        ace_type: ACE_TYPE_ALLOW,
        flags,
        mask,
        account_sid: account_sid.to_string(),
    };
}

/// Builds one entry of an arbitrary kind.
fn entry_of_type(
    ace_type: u8,
    account_sid: &str,
    mask: u32,
    flags: u8,
) -> AccessEntry {
    return AccessEntry {
        ace_type,
        flags,
        mask,
        account_sid: account_sid.to_string(),
    };
}

/// The reader list the service passes for its program folder and takeover files.
fn program_readers() -> [&'static str; 5] {
    return PROGRAM_READER_SIDS;
}

/// The trusted system,
/// administrators and TrustedInstaller entries.
fn trusted_entries() -> Vec<AccessEntry> {
    return vec![
        allow_entry(SYSTEM_SID, 0x001F_01FF, 0),
        allow_entry(ADMIN_SID, 0x001F_01FF, 0),
        allow_entry(TRUSTED_INSTALLER_SID, 0x001F_01FF, 0),
    ];
}

/// A protected folder owned by administrators with only trusted allow entries is admin-only.
#[test]
fn trusted_owner_and_entries_are_trusted() {
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        trusted_entries().as_slice(),
        &program_readers(),
    );
    assert!(rights.protected);
    assert!(rights.owner_trusted);
    assert!(!rights.foreign_writer);
    assert!(!rights.foreign_replacer);
    assert!(!rights.foreign_allow);
    assert!(!rights.non_admin_allow);
    assert!(!rights.ancestor_foreign_replacer);
    assert!(!rights.foreign_unknown_ace);
    assert_eq!(rights.allowed_count, 3);
    assert!(folder_is_admin_only_writable(&rights));
    assert!(access_is_trusted_only(&rights));
    assert!(program_folder_is_safe(&rights));
    assert!(ancestor_folder_is_safe(&rights));
}

/// A folder owned by Users is not trusted even when its rights look right.
#[test]
fn owner_users_is_untrusted() {
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(USERS_SID),
        trusted_entries().as_slice(),
        &program_readers(),
    );
    assert!(!rights.owner_trusted);
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!ancestor_folder_is_safe(&rights));
}

/// A missing owner SID is untrusted.
#[test]
fn missing_owner_is_untrusted() {
    let rights: FolderRights =
        classify_folder_rights(true, None, trusted_entries().as_slice(), &program_readers());
    assert!(!rights.owner_trusted);
    assert!(!folder_is_admin_only_writable(&rights));
}

/// A folder that inherits permissions cannot be trusted as admin-only.
#[test]
fn unprotected_folder_is_rejected() {
    let rights: FolderRights = classify_folder_rights(
        false,
        Some(ADMIN_OWNER),
        trusted_entries().as_slice(),
        &program_readers(),
    );
    assert!(!rights.protected);
    assert!(access_is_trusted_only(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(program_folder_is_safe(&rights));
}

/// Deny entries grant nothing and do not change any trust flag.
#[test]
fn deny_entries_are_ignored() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(entry_of_type(
        ACE_TYPE_DENY,
        USERS_SID,
        WRITE_RIGHTS_MASK,
        0,
    ));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(!rights.foreign_writer);
    assert!(!rights.foreign_replacer);
    assert!(!rights.foreign_allow);
    assert!(!rights.non_admin_allow);
    assert!(!rights.foreign_unknown_ace);
    assert_eq!(rights.allowed_count, 3);
    assert!(folder_is_admin_only_writable(&rights));
}

/// An access entry kind this code does not know refuses the folder everywhere.
#[test]
fn unknown_ace_kind_is_rejected() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(entry_of_type(2, USERS_SID, 0, 0));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(rights.foreign_unknown_ace);
    assert!(rights.foreign_allow);
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!ancestor_folder_is_safe(&rights));
}

/// Users with write access make the folder unsafe for the service and admin-only use.
#[test]
fn user_write_is_a_foreign_writer() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(USERS_SID, WRITE_RIGHTS_MASK, 0));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(rights.foreign_writer);
    assert!(rights.foreign_replacer);
    assert!(rights.non_admin_allow);
    assert!(!rights.foreign_allow);
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!ancestor_folder_is_safe(&rights));
}

/// Each replacement right on a folder above the program is refused.
#[test]
fn ancestor_replacement_rights_are_refused() {
    for right in [0x10000u32, 0x40000, 0x80000, 0x40, 0x10000000] {
        let mut entries: Vec<AccessEntry> = trusted_entries();
        entries.push(allow_entry(USERS_SID, right, 0));
        let rights: FolderRights = classify_folder_rights(
            true,
            Some(ADMIN_OWNER),
            entries.as_slice(),
            &program_readers(),
        );
        assert!(rights.foreign_writer, "right {right:#x} must be a writer");
        assert!(
            rights.foreign_replacer,
            "right {right:#x} must be a replacer"
        );
        assert!(
            rights.ancestor_foreign_replacer,
            "right {right:#x} must refuse an ancestor"
        );
        assert!(!ancestor_folder_is_safe(&rights));
        assert!(!folder_is_admin_only_writable(&rights));
    }
}

/// An inherit-only write entry on an ancestor does not answer for the folder itself.
#[test]
fn ancestor_inherit_only_delete_is_safe() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(USERS_SID, 0x10000, INHERIT_ONLY_ACE_FLAG));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(rights.foreign_writer);
    assert!(rights.foreign_replacer);
    assert!(!rights.ancestor_foreign_replacer);
    assert!(ancestor_folder_is_safe(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// Creator owner full control is harmless only when inherit-only.
#[test]
fn creator_owner_inherit_only_is_not_a_writer() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(CREATOR_OWNER, 0x1000_0000, INHERIT_ONLY_FLAGS));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(!rights.foreign_writer);
    assert!(!rights.foreign_replacer);
    assert!(!rights.foreign_allow);
    assert!(!rights.ancestor_foreign_replacer);
    assert!(rights.non_admin_allow);
    assert!(program_folder_is_safe(&rights));
    assert!(ancestor_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// A direct creator owner full-control entry is a foreign allow and a writer.
#[test]
fn creator_owner_direct_is_a_foreign_allow() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(CREATOR_OWNER, 0x1000_0000, 0));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(rights.foreign_allow);
    assert!(rights.foreign_writer);
    assert!(rights.foreign_replacer);
    assert!(rights.non_admin_allow);
    assert!(!program_folder_is_safe(&rights));
    assert!(!ancestor_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// A read-only unknown account is safe on the program folder and above,
/// but not in the data folder.
#[test]
fn read_only_unknown_account_is_safe_above_but_not_admin_only() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(
        WINDOWS_APP_PACKAGE_SID,
        WINDOWS_APP_PACKAGE_READ_MASK,
        0,
    ));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(!rights.foreign_writer);
    assert!(!rights.ancestor_foreign_replacer);
    assert!(rights.foreign_allow);
    assert!(rights.non_admin_allow);
    assert!(program_folder_is_safe(&rights));
    assert!(ancestor_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(!access_is_trusted_only(&rights));
}

/// An inherit-only authenticated-users write is safe above the program and nowhere else.
#[test]
fn inherit_only_authenticated_users_is_safe_only_above_the_program_folder() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(
        AUTHENTICATED_USERS_SID,
        WINDOWS_ROOT_AUTHENTICATED_MASK,
        INHERIT_ONLY_FLAGS,
    ));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(!rights.ancestor_foreign_replacer);
    assert!(rights.foreign_writer);
    assert!(rights.foreign_replacer);
    assert!(ancestor_folder_is_safe(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// The whole Windows 11 root entry set is safe above the program folder and refused below it.
#[test]
fn windows_11_root_dacl_is_safe_only_as_an_ancestor() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(
        WINDOWS_APP_PACKAGE_SID,
        WINDOWS_APP_PACKAGE_READ_MASK,
        0,
    ));
    entries.push(allow_entry(
        AUTHENTICATED_USERS_SID,
        WINDOWS_ROOT_AUTHENTICATED_MASK,
        INHERIT_ONLY_FLAGS,
    ));
    entries.push(allow_entry(USERS_SID, 0x1200a9, 0));
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(TRUSTED_INSTALLER_SID),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(rights.owner_trusted);
    assert!(!rights.ancestor_foreign_replacer);
    assert!(!rights.foreign_unknown_ace);
    assert!(ancestor_folder_is_safe(&rights));
    assert!(!program_folder_is_safe(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// A DACL with only deny entries grants no one access and is refused.
#[test]
fn no_allow_entry_is_refused() {
    let entries: Vec<AccessEntry> = vec![entry_of_type(
        ACE_TYPE_DENY,
        USERS_SID,
        WRITE_RIGHTS_MASK,
        0,
    )];
    let rights: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert_eq!(rights.allowed_count, 0);
    assert!(!folder_is_admin_only_writable(&rights));
    assert!(!access_is_trusted_only(&rights));
    assert!(!program_folder_is_safe(&rights));
}

/// Empty readers make a readable folder refused for admin-only use exactly like a populated reader list.
#[test]
fn readers_do_not_weaken_the_admin_only_decision() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry(USERS_SID, 0x1200a9, 0));
    let without_readers: FolderRights =
        classify_folder_rights(true, Some(ADMIN_OWNER), entries.as_slice(), &[]);
    let with_readers: FolderRights = classify_folder_rights(
        true,
        Some(ADMIN_OWNER),
        entries.as_slice(),
        &program_readers(),
    );
    assert!(without_readers.foreign_allow);
    assert!(!with_readers.foreign_allow);
    assert!(with_readers.non_admin_allow);
    assert!(!folder_is_admin_only_writable(&without_readers));
    assert!(!folder_is_admin_only_writable(&with_readers));
}

/// An unprotected state file with only trusted entries stays trusted without the protected bit.
#[test]
fn state_file_trust_does_not_need_a_protected_dacl() {
    let rights: FolderRights = classify_folder_rights(
        false,
        Some(SYSTEM_SID),
        trusted_entries().as_slice(),
        &program_readers(),
    );
    assert!(access_is_trusted_only(&rights));
    assert!(!folder_is_admin_only_writable(&rights));
}

/// A trusted account matches regardless of SID text letter case.
#[test]
fn trusted_accounts_match_without_regard_to_case() {
    let mut entries: Vec<AccessEntry> = trusted_entries();
    entries.push(allow_entry("s-1-5-18", 0x001F_01FF, 0));
    let rights: FolderRights =
        classify_folder_rights(true, Some("s-1-5-32-544"), entries.as_slice(), &[]);
    assert!(rights.owner_trusted);
    assert!(!rights.foreign_allow);
    assert!(!rights.foreign_writer);
    assert!(folder_is_admin_only_writable(&rights));
}
