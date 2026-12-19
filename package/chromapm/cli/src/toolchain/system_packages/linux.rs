//! Match installed Linux tools from local package records in a single pass.
//!
//! A package version includes a distribution revision and sometimes an epoch.
//! Both select a packaging build.
//! Only the upstream part can satisfy a locked upstream version,
//! except for a row that declares `options.systemPackage`,
//! which takes that distribution package at any version.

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

/// The distribution package manager whose installed records this host holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PackageManager {
    /// pacman's ALPM local database.
    Arch,
    /// dpkg's installed status and file lists.
    Debian,
    /// apk's installed database.
    Alpine,
}

/// The commands each package manager uses to install one package.
impl PackageManager {
    /// The program this manager installs with.
    pub(super) fn program(self) -> &'static str {
        return match self {
            PackageManager::Arch => "pacman",
            PackageManager::Debian => "apt-get",
            PackageManager::Alpine => "apk",
        };
    }

    /// The arguments that install `package` without asking a question.
    pub(super) fn install_args(
        self,
        package: &str,
    ) -> Vec<String> {
        let mut args: Vec<String> = match self {
            PackageManager::Arch => vec![
                "--sync".to_string(),
                "--needed".to_string(),
                "--noconfirm".to_string(),
            ],
            PackageManager::Debian => vec!["install".to_string(), "--yes".to_string()],
            PackageManager::Alpine => vec!["add".to_string(), "--no-cache".to_string()],
        };
        args.push(package.to_string());
        return args;
    }
}

/// Whether a distribution keeps its package files on one writable system tree.
/// Read-only image roots and OSTree deployments keep the managed installers.
pub(super) fn mutable_root(root: &Path) -> bool {
    if root
        .join("run/ostree-booted")
        .try_exists()
        .unwrap_or(false)
        || root
            .join("sysroot/ostree")
            .try_exists()
            .unwrap_or(false)
    {
        return false;
    }
    let usr: PathBuf = root.join("usr");
    return match statvfs(&usr) {
        Ok(status) => !status.f_flag.contains(StatVfsMountFlags::RDONLY),
        Err(_) => false,
    };
}

/// The package manager whose installed records and program this root holds.
pub(super) fn package_manager(root: &Path) -> Option<PackageManager> {
    let usr: PathBuf = root.join("usr");
    let bin: PathBuf = usr.join("bin");
    let owner: u32 = root.metadata().ok()?.uid();
    if system_program(&bin.join("pacman"), &usr, owner) {
        return Some(PackageManager::Arch);
    }
    if system_program(&bin.join("dpkg-query"), &usr, owner) {
        return Some(PackageManager::Debian);
    }
    if system_program(&root.join("sbin/apk"), root, owner) {
        return Some(PackageManager::Alpine);
    }
    return None;
}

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

/// Read only file lists for names whose version could satisfy a request,
/// or whose package is declared through `options.systemPackage`.
/// The directory name is a prefilter.
/// The description and ownership list,
/// together,
/// must confirm every selection.
fn from_arch(
    db: &Path,
    versions: &BTreeSet<&str>,
    any_versions: &BTreeSet<&str>,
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
        let declared_any: bool = any_versions.contains(package);
        if !declared_any && !versions.contains(upstream) {
            continue;
        }
        if !item.file_type().ok()?.is_dir() {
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
    if let Some(declared) = &tool.declaration.options.system_package {
        return declared == owner;
    }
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
    if rows.is_empty() || !mutable_root(root) {
        return None;
    }
    let owner = root.metadata().ok()?.uid();
    let mut commands = BTreeSet::new();
    let mut versions = BTreeSet::new();
    let mut any_versions = BTreeSet::new();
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
            if let Some(declared) = tool.declaration.options.system_package.as_deref() {
                any_versions.insert(declared);
            } else {
                versions.insert(tool.version.as_str());
            }
            commands.extend(names.iter().copied());
            available.push((tool, names));
        }
    }
    if available.is_empty() {
        return None;
    }
    let manager: PackageManager = package_manager(root)?;
    let owners = match manager {
        PackageManager::Arch => {
            from_arch(
                &root.join("var/lib/pacman"),
                &versions,
                &any_versions,
                &commands,
                owner,
            )?
        }
        PackageManager::Debian => {
            package_lists::debian(
                &root.join("var/lib/dpkg"),
                &versions,
                &any_versions,
                &commands,
                owner,
            )?
        }
        PackageManager::Alpine => {
            package_lists::alpine(
                &root.join("lib/apk/db/installed"),
                &versions,
                &any_versions,
                &commands,
                owner,
            )?
        }
    };
    let mut selected = BTreeMap::new();
    for (tool, names) in available {
        let Some(package) = names.first().and_then(|name| return owners.get(*name)) else {
            continue;
        };
        let same_owner: bool = names
            .iter()
            .all(|name| return owners.get(*name) == Some(package));
        if !same_owner || !same_package(tool, &package.0) {
            continue;
        }
        let version_matches: bool = tool.declaration.options.system_package.is_some()
            || package.1 == tool.version;
        if version_matches {
            selected.insert(tool.declaration.id.clone(), bin.clone());
        }
    }
    return Some(selected);
}
