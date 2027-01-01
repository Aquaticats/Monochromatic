//! Encode the fields of a single mounted entry in the order used in rollback records.
//! Both record formats consume the same bytes so a legacy upgrade can use one observation.
//! A folder in the fresh-copy comparison also carries its permission bits,
//! owner,
//! group and carried extended attributes,
//! while a rollback digest keeps the folder's kind alone so its older records still match.

use crate::converting_the_main_checkout::subvolume_sync_attrs_extended::carried_attributes_at_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    SiblingMetadata,
    read_link_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::{
    handle_path,
    plain_components,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The kind byte the digest carries for a directory.
pub(super) const DIRECTORY_TAG: u8 = 1;
/// The kind byte the digest carries for a regular file.
pub(super) const REGULAR_TAG: u8 = 2;
/// The kind byte the digest carries for a symbolic link.
pub(super) const LINK_TAG: u8 = 3;
/// The kind byte the digest carries for any other entry.
const OTHER_TAG: u8 = 4;

/// What:
///  Which facts an encoded folder carries.
/// Why:
///  A rollback digest from an earlier release encodes a folder as its path and kind byte alone,
///  and a fresh-copy comparison must also see when a person changed the folder's mode,
///  owner,
///  group or carried extended attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderFacts = 'rollbackRecord' | 'freshCopyComparison';
/// ```
pub(super) enum FolderFacts {
    /// The path and kind byte alone,
    /// as older rollback records hold a folder.
    RollbackRecord,
    /// The kind byte followed by the permission bits,
    /// owner,
    /// group and carried extended attributes.
    FreshCopyComparison,
}

/// Encode one length-prefixed field.
fn add_bytes(
    encoded: &mut Vec<u8>,
    bytes: &[u8],
) {
    encoded.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    encoded.extend_from_slice(bytes);
}

/// What:
///  Append a folder's permission bits,
///  owner,
///  group and carried extended attributes to `encoded`.
/// Why:
///  A change of any of them touches neither the folder's kind nor the names inside it,
///  so only these fields let the fresh-copy comparison keep the tree for a person's `chmod`,
///  `chown` or `setfattr`.
///  The folder's times are left out because creating or removing any entry moves them,
///  including the add's own leave-outs and restore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// encoded.push(...u32le(metadata.mode & 0o7777), ...u32le(metadata.uid), ...u32le(metadata.gid));
/// const attributes = carriedAttributesAt(attributesAt); // sorted by name
/// encoded.push(...u64le(attributes.size));
/// for (const [name, value] of attributes) { addBytes(encoded, name); addBytes(encoded, value); }
/// ```
fn add_folder_attributes(
    encoded: &mut Vec<u8>,
    metadata: &std::fs::Metadata,
    attributes_at: &Path,
) {
    let attributes: std::collections::BTreeMap<Vec<u8>, Vec<u8>> =
        carried_attributes_at_path(attributes_at);
    add_folder_fields(
        encoded,
        metadata.mode() & 0o7777,
        metadata.uid(),
        metadata.gid(),
        &attributes,
    );
}

/// What:
///  Append one folder's permission bits,
///  owner,
///  group and carried extended attributes to `encoded` from the values given.
/// Why:
///  The fresh-copy comparison and its controls build the same folder facts from a folder's metadata or from values chosen by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// encoded.push(...u32le(mode), ...u32le(owner), ...u32le(group));
/// encoded.push(...u64le(attributes.size));
/// for (const [name, value] of attributes) { addBytes(encoded, name); addBytes(encoded, value); }
/// ```
fn add_folder_fields(
    encoded: &mut Vec<u8>,
    mode: u32,
    owner: u32,
    group: u32,
    attributes: &std::collections::BTreeMap<Vec<u8>, Vec<u8>>,
) {
    encoded.extend_from_slice(&mode.to_le_bytes());
    encoded.extend_from_slice(&owner.to_le_bytes());
    encoded.extend_from_slice(&group.to_le_bytes());
    encoded.extend_from_slice(&(attributes.len() as u64).to_le_bytes());
    for (name, value) in attributes {
        add_bytes(encoded, name.as_slice());
        add_bytes(encoded, value.as_slice());
    }
}

/// Append the path followed by the entry type and the fields that apply to that type.
pub(super) fn add_entry(
    encoded: &mut Vec<u8>,
    relative: &Path,
    folder: &std::fs::File,
    name: &OsString,
    metadata: &std::fs::Metadata,
    folder_facts: FolderFacts,
) -> Result<(), String> {
    let path = relative.as_os_str().as_bytes();
    add_bytes(encoded, path);
    let tag: u8 = if metadata.is_dir() {
        DIRECTORY_TAG
    } else if metadata.is_symlink() {
        LINK_TAG
    } else if metadata.is_file() {
        REGULAR_TAG
    } else {
        OTHER_TAG
    };
    encoded.push(tag);
    if tag == DIRECTORY_TAG {
        if let FolderFacts::FreshCopyComparison = folder_facts {
            let attributes_at: PathBuf = handle_path(folder).join(name.as_os_str());
            add_folder_attributes(encoded, metadata, attributes_at.as_path());
        }
        return Ok(());
    }
    if tag == REGULAR_TAG && path == b".git/index" {
        // What: bind this entry to the staged state or, for an unknown format,
        // to the exact bytes. The format byte keeps those cases distinct.
        // Why: an index refresh changes timestamps and size, but dropping the
        // index would discard evidence of a staged change with no other writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { normalized, digest } = readCopiedIndexAt(folder, name);
        // ```
        let proof = crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::copied_index_proof(
            folder,
            Path::new(name),
        );
        let (normalized, digest) = match proof {
            Ok(checked) => checked,
            Err(error) => return Err(format!("the copied index could not be checked ({error})")),
        };
        encoded.extend_from_slice(&[u8::from(normalized), u8::from(metadata.mode() & 0o100 != 0)]);
        encoded.extend_from_slice(&digest);
        return Ok(());
    }
    encoded.extend_from_slice(&metadata.len().to_le_bytes());
    encoded.extend_from_slice(&metadata.mtime().to_le_bytes());
    encoded.extend_from_slice(&metadata.mtime_nsec().to_le_bytes());
    encoded.extend_from_slice(&metadata.ctime().to_le_bytes());
    encoded.extend_from_slice(&metadata.ctime_nsec().to_le_bytes());
    encoded.push(u8::from(metadata.mode() & 0o100 != 0));
    if tag == LINK_TAG {
        let target: PathBuf = match read_link_at(folder, name.as_os_str()) {
            Ok(target) => target,
            Err(error) => return Err(format!("the link {name:?} cannot be read ({error})")),
        };
        add_bytes(encoded, target.as_os_str().as_bytes());
    }
    return Ok(());
}

/// What:
///  The facts of the root folder of a walked tree,
///  in the same shape as a folder entry's facts.
/// Why:
///  The root is a folder a person can `chmod`,
///  `chown` or `setfattr`,
///  and the fresh-copy comparison checks it as it checks every other folder.
///  Its times and size are left out because the add creates and exchanges entries directly inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = rootDirectoryFacts(rootHandle, rootMetadata); // [DIRECTORY_TAG, ...attributes]
/// ```
pub(super) fn root_directory_facts(
    folder: &std::fs::File,
    metadata: &std::fs::Metadata,
) -> Vec<u8> {
    let attributes_at: PathBuf = handle_path(folder).join(".");
    let attributes: std::collections::BTreeMap<Vec<u8>, Vec<u8>> =
        carried_attributes_at_path(attributes_at.as_path());
    return folder_facts(metadata, metadata.uid(), metadata.gid(), &attributes);
}

/// What:
///  The folder facts for one folder's metadata,
///  owner and group values and carried extended attributes.
/// Why:
///  A control hands the comparison facts whose owner or group differs by hand where the account may change neither on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = folderFacts(metadata, owner, group, attributes); // [DIRECTORY_TAG, ...fields]
/// ```
pub(super) fn folder_facts(
    metadata: &std::fs::Metadata,
    owner: u32,
    group: u32,
    attributes: &std::collections::BTreeMap<Vec<u8>, Vec<u8>>,
) -> Vec<u8> {
    let mut encoded: Vec<u8> = Vec::new();
    encoded.push(DIRECTORY_TAG);
    add_folder_fields(
        &mut encoded,
        metadata.mode() & 0o7777,
        owner,
        group,
        attributes,
    );
    return encoded;
}

/// What:
///  The fresh-copy facts of the entry at `relative` below `root`,
///  or nothing when the entry or one of its parent folders is absent or not a folder.
/// Why:
///  The leave-out record names the facts of the two trash folders it left,
///  and reading that path through held directories refuses a link or a mount on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = entryFactsBeneath(root, '.claude'); // Buffer | undefined
/// ```
pub(super) fn entry_facts_beneath(
    root: &Path,
    relative: &Path,
) -> Result<Option<Vec<u8>>, String> {
    let names: Vec<OsString> = match plain_components(relative) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the path {} is not plain ({error})",
                relative.display()
            ));
        }
    };
    let Some((name, parents)) = names.split_last() else {
        return Err(format!(
            "the path {} names the root itself",
            relative.display()
        ));
    };
    let root_file: std::fs::File = match open_root(root) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "the tree {} cannot be opened ({error})",
                root.display()
            ));
        }
    };
    let mut chain: DirectoryChain = match DirectoryChain::new(&root_file) {
        Ok(chain) => chain,
        Err(error) => {
            return Err(format!(
                "the tree {} cannot be inspected ({error})",
                root.display()
            ));
        }
    };
    let folder = match chain.directory(parents) {
        Ok(found) => found,
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::NotADirectory =>
        {
            return Ok(None);
        }
        Err(error) => {
            return Err(format!(
                "the folder above {} cannot be opened ({error})",
                relative.display()
            ));
        }
    };
    let mut siblings: SiblingMetadata = SiblingMetadata::new(folder);
    let metadata: std::fs::Metadata = match siblings.read(name) {
        Ok(found) => found,
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::NotADirectory =>
        {
            return Ok(None);
        }
        Err(error) => {
            return Err(format!(
                "the entry {} cannot be read ({error})",
                relative.display()
            ));
        }
    };
    let mut encoded: Vec<u8> = Vec::new();
    add_entry(
        &mut encoded,
        relative,
        folder,
        name,
        &metadata,
        FolderFacts::FreshCopyComparison,
    )?;
    let skip: usize = 8 + relative.as_os_str().as_bytes().len();
    return Ok(Some(encoded[skip..].to_vec()));
}
