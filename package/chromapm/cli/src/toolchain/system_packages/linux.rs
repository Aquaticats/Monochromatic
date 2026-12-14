//! Match installed Linux tools from local package records in a single pass.
//!
//! A package version includes a distribution revision and sometimes an epoch.
//! Both select a
//! packaging build.
//! Only the upstream part can satisfy a locked upstream version.

/// A package override in the plan must also apply to a system installation.
use super::super::observe::package_name;
/// The row's declared binary names and version.
use super::LockedTool;
/// Aliases name an executable within the same row.
use super::primary;
/// Mount flags distinguish read-only image roots from ordinary writable package installations.
use rustix::fs::{
    StatVfsMountFlags,
    statvfs,
};
/// Requested commands and observed owners.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// File ownership,
/// executable type and transaction markers come from this filesystem.
use std::fs;
/// Bound metadata reads on an unexpected package database.
use std::io::Read;
/// Use the owner of the real filesystem root as the authority for installed executables.
use std::os::unix::fs::MetadataExt;
/// System program paths and the absolute installation root.
use std::path::{
    Path,
    PathBuf,
};

/// Local package records on Debian-family systems and Alpine.
mod package_lists;

/// Maps a declared command to its owning package and upstream version.
type Owners = BTreeMap<String, (String, String)>;

/// A competing owner makes the evidence ambiguous.
fn insert_owner(
    owners: &mut Owners,
    needed: &BTreeSet<&str>,
    binary: &str,
    package: &str,
    version: &str,
) -> Option<()> {
    if needed.contains(binary)
        && owners
            .insert(binary.to_owned(), (package.to_owned(), version.to_owned()))
            .is_some()
    {
        return None;
    }
    return Some(());
}

/// The file must be a normal executable under the system tree.
/// A user-writable executable
/// or a symlink outside that tree does not establish an installed system command.
fn system_program(
    path: &Path,
    usr: &Path,
    owner: u32,
) -> bool {
    let Ok(target) = path.canonicalize() else {
        return false;
    };
    if !target.starts_with(usr) {
        return false;
    }
    let Ok(meta) = target.metadata() else {
        return false;
    };
    return meta.is_file()
        && meta.uid() == owner
        && meta.mode() & 0o022 == 0
        && meta.mode() & 0o001 != 0;
}

/// Bound individual package records separately from an entire system index.
const MANIFEST_LIMIT: u64 = 8 * 1024 * 1024;

/// Unknown,
/// unowned and oversize metadata cannot vouch for a release.
fn record(
    path: &Path,
    owner: u32,
    limit: u64,
) -> Option<String> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file()
        || metadata.len() > limit
        || metadata.uid() != owner
        || metadata.mode() & 0o022 != 0
    {
        return None;
    }
    let mut text = String::new();
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > limit {
        return None;
    }
    return Some(text);
}

/// ALPM separates named fields with blank lines.
fn field<'a>(
    text: &'a str,
    name: &str,
) -> Option<&'a str> {
    return text.split("\n\n").find_map(|block| {
        let (key, value) = block.split_once('\n')?;
        return (key == name).then_some(value.trim_end());
    });
}

/// Arch uses a decimal epoch and one or two numbers for the package release.
fn arch_upstream<'a>(
    version: &'a str,
    revision: &str,
) -> Option<&'a str> {
    let numeric =
        |part: &str| return !part.is_empty() && part.bytes().all(|b| return b.is_ascii_digit());
    let (major, minor) = revision.split_once('.').unwrap_or((revision, "0"));
    if !numeric(major) || !numeric(minor) {
        return None;
    }
    return match version.split_once(':') {
        Some((epoch, tail)) => numeric(epoch).then_some(tail),
        None => Some(version),
    };
}

/// Read only file lists for names whose version could satisfy a request.
/// The directory name is
/// a prefilter.
/// The description and ownership list,
/// together,
/// must confirm every selection.
fn from_arch(
    db: &Path,
    versions: &BTreeSet<&str>,
    commands: &BTreeSet<&str>,
    owner: u32,
) -> Option<Owners> {
    let local = db.join("local");
    let lock = db.join("db.lck");
    if lock.try_exists().ok()?
        || record(&local.join("ALPM_DB_VERSION"), owner, MANIFEST_LIMIT)?.trim() != "9"
    {
        return None;
    }
    let stamp = local.metadata().ok()?.modified().ok()?;
    let mut owners = BTreeMap::new();
    for found in fs::read_dir(&local).ok()? {
        let item = found.ok()?;
        let file_name = item.file_name();
        let Some(label) = file_name.to_str() else {
            continue;
        };
        let Some((release, revision)) = label.rsplit_once('-') else {
            continue;
        };
        let Some((package, version)) = release.rsplit_once('-') else {
            continue;
        };
        let Some(upstream) = arch_upstream(version, revision) else {
            continue;
        };
        if !versions.contains(upstream) || !item.file_type().ok()?.is_dir() {
            continue;
        }
        let dir = item.path();
        let description = record(&dir.join("desc"), owner, MANIFEST_LIMIT)?;
        if field(&description, "%NAME%")? != package
            || field(&description, "%VERSION%")? != format!("{version}-{revision}")
        {
            return None;
        }
        let manifest = record(&dir.join("files"), owner, MANIFEST_LIMIT)?;
        for entry in field(&manifest, "%FILES%")?.lines() {
            if let Some(bin) = entry.strip_prefix("usr/bin/") {
                insert_owner(&mut owners, commands, bin, package, upstream)?;
            }
        }
    }
    if lock.try_exists().ok()? || local.metadata().ok()?.modified().ok()? != stamp {
        return None;
    }
    return Some(owners);
}

/// Command names can belong to unrelated projects.
/// Both fd-find and harper-cli have a shorter package name on Arch.
fn same_package(
    tool: &LockedTool,
    owner: &str,
) -> bool {
    let requested = package_name(tool);
    return requested == owner
        || matches!(
            (requested.as_str(), owner),
            ("fd-find", "fd") | ("harper-cli", "harper")
        );
}

/// All primary commands of a selected row must be executables from one installed package.
/// A missing command falls back for the entire row so linked tools cannot mix two builds.
pub(super) fn installed(
    root: &Path,
    rows: &[&LockedTool],
) -> Option<BTreeMap<String, PathBuf>> {
    let usr = root.join("usr");
    let bin = usr.join("bin");
    if rows.is_empty()
        || root.join("run/ostree-booted").try_exists().ok()?
        || root.join("sysroot/ostree").try_exists().ok()?
        || statvfs(&usr)
            .ok()?
            .f_flag
            .contains(StatVfsMountFlags::RDONLY)
    {
        return None;
    }
    let owner = root.metadata().ok()?.uid();
    let mut commands = BTreeSet::new();
    let mut versions = BTreeSet::new();
    let mut available = Vec::new();
    for tool in rows {
        let names: Vec<&str> = tool
            .declaration
            .bins
            .iter()
            .map(|name| return primary(tool, name))
            .collect();
        if names
            .iter()
            .all(|name| return !name.contains('/') && system_program(&bin.join(name), &usr, owner))
        {
            versions.insert(tool.version.as_str());
            commands.extend(names.iter().copied());
            available.push((tool, names));
        }
    }
    if available.is_empty() {
        return None;
    }
    let owners = if system_program(&bin.join("pacman"), &usr, owner) {
        from_arch(&root.join("var/lib/pacman"), &versions, &commands, owner)?
    } else if system_program(&bin.join("dpkg-query"), &usr, owner) {
        package_lists::debian(&root.join("var/lib/dpkg"), &versions, &commands, owner)?
    } else if system_program(&root.join("sbin/apk"), root, owner) {
        package_lists::alpine(
            &root.join("lib/apk/db/installed"),
            &versions,
            &commands,
            owner,
        )?
    } else {
        return None;
    };
    let mut selected = BTreeMap::new();
    for (tool, names) in available {
        let Some(package) = names.first().and_then(|name| return owners.get(*name)) else {
            continue;
        };
        if package.1 == tool.version
            && same_package(tool, &package.0)
            && names
                .iter()
                .all(|name| return owners.get(*name) == Some(package))
        {
            selected.insert(tool.declaration.id.clone(), bin.clone());
        }
    }
    return Some(selected);
}
