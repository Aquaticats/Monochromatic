//! Unit keys and folder grouping for lock placement and page views (behind `service`).

/// Import the single-generation cache view type.
use super::Listed;
/// Import key derivation helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import record derivation for the unit and stat keys.
use crate::cache_record::{
    self,
    Kind,
};
/// Import the sealed units file family byte.
use super::FAMILY_UNITS;

/// Import standard collections for folder grouping.
use std::collections::{
    BTreeMap,
    HashMap,
    HashSet,
};
/// Import filesystem reads for the sealed units table.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import the path type.
use std::path::Path;

/// Import AES-256-GCM for sealing the units table.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    aead::Aead,
};

/// Import the atomic write helper.
use super::replace_through_rename;

/// Content-derived unit key (smallest `Stat` ID in `view[0].folder` plus depth),
/// never a path.
pub fn unit_key(
    lib: &Key,
    view: &[Listed],
) -> [u8; 16] {
    let first_folder = &view[0].folder;
    let mut min_id = u64::MAX;
    for file in view {
        if &file.folder != first_folder {
            continue;
        }
        let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
        let id = cache_record::derive(Kind::Stat, lib, &input).id;
        min_id = min_id.min(id);
    }
    let depth_bytes = (first_folder.len() as u32).to_le_bytes();
    let digest = cache_derive::h(&[cache_derive::DOMAIN_UNITS, lib, &min_id.to_le_bytes(), &depth_bytes]);
    let mut out: [u8; 16] = [0_u8; 16];
    out.copy_from_slice(&digest[..16]);
    return out;
}

/// Identify non-root folders that hold no files of their own and exactly one child subfolder.
pub fn pass_through(
    view: &[Listed],
    all_groups: &[(Vec<String>, Vec<usize>)],
) -> HashSet<Vec<String>> {
    let own: HashSet<&[String]> = view.iter().map(|file| return file.folder.as_slice()).collect();
    let mut children: HashMap<&[String], usize> = HashMap::new();
    for (folder, _) in all_groups {
        if !folder.is_empty() {
            *children.entry(&folder[..folder.len() - 1]).or_insert(0) += 1;
        }
    }
    let mut out: HashSet<Vec<String>> = HashSet::new();
    for (folder, _) in all_groups {
        if !folder.is_empty()
            && !own.contains(folder.as_slice())
            && children.get(folder.as_slice()) == Some(&1)
        {
            out.insert(folder.clone());
        }
    }
    return out;
}

/// What:
///     `pass_through_folder` tells whether the non-root folder `folder` holds no audio files of its own
///     and has files under exactly one child folder in `files`.
/// Why:
///     Folders holding only one subfolder have the same subtree files as that child,
///     so their time locks would be the same records and listing skips trying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passThroughFolder(folder: string[], files: Listed[]): boolean {
///   if (folder.length === 0) return false;
///   let own = false; const children = new Set<string>();
///   for (const file of files) {
///     if (!startsWith(file.folder, folder)) continue;
///     if (file.folder.length === folder.length) own = true;
///     else children.add(file.folder[folder.length]!);
///   }
///   return !own && children.size === 1;
/// }
/// ```
pub fn pass_through_folder(
    folder: &[String],
    files: &[Listed],
) -> bool {
    // What:     The unit root is never a pass-through folder. Tail expression returning false.
    // Why:      Root locks are tried when the whole unit is listed, as the design specifies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder.length === 0) return false;
    // ```
    if folder.is_empty() {
        return false;
    }
    // What:     Track whether a file sits directly in `folder` and which child folders hold files.
    // Why:      Those two facts match the folder accounting in `pass_through`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let own = false; const children = new Set<string>();
    // ```
    let mut own: bool = false;
    let mut children: HashSet<&str> = HashSet::new();
    // What:     Visit each listed file in this folder's subtree.
    // Why:      Only files under `folder` decide whether it passes through to a single child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of files) { ... }
    // ```
    for file in files {
        // What:     Require the file's folder to begin with this folder's path components.
        // Why:      Files outside the subtree must not count as own files or child folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!startsWith(file.folder, folder)) continue;
        // ```
        if file.folder.len() < folder.len() || file.folder[..folder.len()] != *folder {
            continue;
        }
        // What:     A file at exactly this folder's depth is one of its own files.
        // Why:      A folder with any own file is not a pass-through chain link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (file.folder.length === folder.length) own = true;
        // ```
        if file.folder.len() == folder.len() {
            own = true;
        } else {
            // What:     Record the next folder component below `folder` as a child holding files.
            // Why:      The count of such children decides whether the folder holds only one subfolder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else children.add(file.folder[folder.length]);
            // ```
            children.insert(file.folder[folder.len()].as_str());
        }
    }
    // What:     Return true when no own file exists and exactly one child folder holds files.
    // Why:      Those are the folders whose locks equal their single subfolder's records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !own && children.size === 1;
    // ```
    return !own && children.len() == 1;
}

/// Group all file indices by every ancestor folder in the unit,
/// sorted shallowest first.
pub fn groups(view: &[Listed]) -> Vec<(Vec<String>, Vec<usize>)> {
    let mut map: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
    for (idx, file) in view.iter().enumerate() {
        for depth in 0..=file.folder.len() {
            map.entry(file.folder[..depth].to_vec()).or_default().push(idx);
        }
    }
    let mut out: Vec<(Vec<String>, Vec<usize>)> = map.into_iter().collect();
    out.sort_by_key(|group| return group.0.len());
    return out;
}

/// Read and decrypt the sealed `units` table.
pub(super) fn read_units(
    root: &Path,
    lib: &Key,
) -> io::Result<HashMap<[u8; 16], (u64, u64)>> {
    let mut out: HashMap<[u8; 16], (u64, u64)> = HashMap::new();
    let Ok(bytes) = fs::read(root.join("units")) else {
        return Ok(out);
    };
    if bytes.len() < 12 {
        return Ok(out);
    }
    let key = cache_derive::outer_key(lib, FAMILY_UNITS);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    nonce_bytes.copy_from_slice(&bytes[..12]);
    let nonce = Nonce::from(nonce_bytes);
    let Ok(plain) = cipher.decrypt(&nonce, &bytes[12..]) else {
        return Ok(out);
    };
    let (entries, _) = plain.as_chunks::<32>();
    for entry in entries {
        let mut uk: [u8; 16] = [0_u8; 16];
        uk.copy_from_slice(&entry[..16]);
        let dir_id = u64::from_le_bytes([
            entry[16], entry[17], entry[18], entry[19], entry[20], entry[21], entry[22], entry[23],
        ]);
        let count = u64::from_le_bytes([
            entry[24], entry[25], entry[26], entry[27], entry[28], entry[29], entry[30], entry[31],
        ]);
        out.insert(uk, (dir_id, count));
    }
    return Ok(out);
}

/// Encrypt and write the sealed `units` table through a rename.
pub(super) fn write_units(
    root: &Path,
    lib: &Key,
    units: &HashMap<[u8; 16], (u64, u64)>,
) -> io::Result<()> {
    let mut plain: Vec<u8> = Vec::with_capacity(units.len() * 32);
    for (uk, (dir_id, count)) in units {
        plain.extend_from_slice(uk);
        plain.extend_from_slice(&dir_id.to_le_bytes());
        plain.extend_from_slice(&count.to_le_bytes());
    }
    let key = cache_derive::outer_key(lib, FAMILY_UNITS);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    getrandom::fill(&mut nonce_bytes).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    let nonce = Nonce::from(nonce_bytes);
    let ciphertext = cipher.encrypt(&nonce, plain.as_slice()).map_err(|_| {
        return io::Error::other("AES-256-GCM units encryption failed");
    })?;
    let mut out: Vec<u8> = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    return replace_through_rename(&root.join("units"), &out);
}
