//! Controls for the blob names the content decision compares with.

use super::*;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::SystemAttributes;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::system_attributes_from;

/// A blob is named by its framed bytes:
/// the empty blob and a short one have the names Git gives them.
#[test]
fn a_blob_is_named_as_git_names_it() {
    let hex = |name: Vec<u8>| -> String {
        return name
            .iter()
            .map(|byte: &u8| {
                return format!("{byte:02x}");
            })
            .collect();
    };
    assert_eq!(
        hex(blob_name(b"", ObjectFormat::Sha1)),
        "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
    );
    assert_eq!(
        hex(blob_name(b"hello\n", ObjectFormat::Sha1)),
        "ce013625030ba8dba906f756967f9e9ca394464a"
    );
    assert_eq!(blob_name(b"hello\n", ObjectFormat::Sha256).len(), 32);
}

/// `GIT_ATTR_NOSYSTEM` is read as a Git boolean:
/// unset and empty are false,
/// a boolean word is itself,
/// anything else is unknown.
#[test]
fn the_system_switch_is_read_as_git_reads_a_boolean() {
    let with = |value: &str| -> Vec<(OsString, OsString)> {
        return vec![(OsString::from("GIT_ATTR_NOSYSTEM"), OsString::from(value))];
    };
    assert_eq!(
        system_attributes_from(with("1").as_slice(), None),
        SystemAttributes::Disabled
    );
    assert_eq!(
        system_attributes_from(with("true").as_slice(), None),
        SystemAttributes::Disabled
    );
    assert_eq!(
        system_attributes_from(with("maybe").as_slice(), None),
        SystemAttributes::Unknown
    );
    // Without a forward target the executable cannot be asked, so a switch that is off leaves the location unknown.
    assert_eq!(
        system_attributes_from(with("no").as_slice(), None),
        SystemAttributes::Unknown
    );
    assert_eq!(
        system_attributes_from(with("").as_slice(), None),
        SystemAttributes::Unknown
    );
    assert_eq!(system_attributes_from(&[], None), SystemAttributes::Unknown);
    // What: the same switch, answered by a caller that learned the file from the Git those variables name.
    // Why:  a switch that is off and a path that was learned is the file the decision reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(systemAttributesFrom(with('no'), '/etc/gitattributes')).toEqual({ file: '/etc/gitattributes' });
    // ```
    assert_eq!(
        system_attributes_from(
            with("no").as_slice(),
            Some(std::path::PathBuf::from("/etc/gitattributes"))
        ),
        SystemAttributes::File(std::path::PathBuf::from("/etc/gitattributes"))
    );
    // A switch that is on ignores whatever the caller learned, because Git reads no such file.
    assert_eq!(
        system_attributes_from(
            with("1").as_slice(),
            Some(std::path::PathBuf::from("/etc/gitattributes"))
        ),
        SystemAttributes::Disabled
    );
}
