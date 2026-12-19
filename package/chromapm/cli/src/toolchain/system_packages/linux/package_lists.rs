//! Two text indexes used on systems without an ALPM database.
//! Only an installed package's own file list can approve an executable.

/// A package must have an unambiguous claim on each command.
use super::{
    MANIFEST_LIMIT,
    Owners,
    insert_owner,
    record,
};
/// Limit file reads to packages at an upstream version present in the lock.
use std::collections::BTreeSet;
/// The system tree is read only for the duration of this selection.
use std::fs;
/// Checking the file identity catches a replaced database even at equal modification time.
use std::os::unix::fs::MetadataExt;
/// Package records live below the manager's database root.
use std::path::Path;

/// A status file covers the whole machine and can exceed the size of a single file list.
const INDEX_LIMIT: u64 = 64 * 1024 * 1024;

/// A diversion leaves the original file list intact while another package or a local
/// administrator supplies the command.
/// Neither path can establish ownership on its own.
fn exclude_diversions(
    database: &Path,
    owners: &mut Owners,
    owner: u32,
) -> Option<()> {
    let file = database.join("diversions");
    if !file.try_exists().ok()? {
        return Some(());
    }
    let before = identity(&file)?;
    let contents = record(&file, owner, MANIFEST_LIMIT)?;
    let mut lines = contents.lines();
    while let Some(original) = lines.next() {
        let replacement = lines.next()?;
        let _diverter = lines.next()?;
        for path in [original, replacement] {
            if let Some(name) = path.strip_prefix("/usr/bin/") {
                owners.remove(name);
            }
        }
    }
    return (identity(&file)? == before).then_some(());
}

/// A transaction cannot lend the files of one version to the metadata of another.
fn identity(file: &Path) -> Option<(u64, u64, std::time::SystemTime)> {
    let info = file.symlink_metadata().ok()?;
    return Some((info.dev(), info.ino(), info.modified().ok()?));
}

/// A continuation line never starts at column one in either index.
fn value<'a>(
    paragraph: &'a str,
    key: &str,
) -> Option<&'a str> {
    return paragraph
        .lines()
        .find_map(|line| return line.strip_prefix(key));
}

/// Keep the epoch and the packaging revision out of the upstream comparison.
/// Repack suffixes such as +dfsg remain part of the version.
fn debian_version(version: &str) -> Option<&str> {
    let upstream = match version.split_once(':') {
        Some((epoch, tail)) => {
            epoch.parse::<u64>().ok()?;
            tail
        }
        None => version,
    };
    if let Some((base, revision)) = upstream.rsplit_once('-') {
        if !revision.starts_with(|c: char| return c.is_ascii_digit()) {
            return None;
        }
        return Some(base);
    }
    return Some(upstream);
}

/// A package or architecture cannot contribute a directory component.
fn component(name: &str) -> bool {
    return name
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|byte| return byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'+'));
}

/// dpkg can qualify the installed file list with the package architecture.
/// A half-configured package or a pending journal cannot satisfy the lock.
pub(super) fn debian(
    database: &Path,
    versions: &BTreeSet<&str>,
    any_versions: &BTreeSet<&str>,
    commands: &BTreeSet<&str>,
    owner: u32,
) -> Option<Owners> {
    let status = database.join("status");
    let journal = database.join("updates");
    let idle = || -> Option<bool> {
        return Some(!journal.try_exists().ok()? || fs::read_dir(&journal).ok()?.next().is_none());
    };
    let original = identity(&status)?;
    if !idle()? {
        return None;
    }
    let mut owners = Owners::new();
    let data = record(&status, owner, INDEX_LIMIT)?;
    for section in data.split("\n\n") {
        if !matches!(
            value(section, "Status: "),
            Some("install ok installed" | "hold ok installed")
        ) {
            continue;
        }
        let Some(version) = debian_version(value(section, "Version: ")?) else {
            continue;
        };
        let package = value(section, "Package: ")?;
        if !any_versions.contains(package) && !versions.contains(version) {
            continue;
        }
        let arch = value(section, "Architecture: ")?;
        if !component(package) || !component(arch) {
            return None;
        }
        let info = database.join("info");
        let single = info.join(format!("{package}.list"));
        let multi = info.join(format!("{package}:{arch}.list"));
        let list = match (single.try_exists().ok()?, multi.try_exists().ok()?) {
            (true, false) => single,
            (false, true) => multi,
            _ => continue,
        };
        let Some(files) = record(&list, owner, MANIFEST_LIMIT) else {
            continue;
        };
        for name in files
            .lines()
            .filter_map(|line| return line.strip_prefix("/usr/bin/"))
        {
            insert_owner(&mut owners, commands, name, package, version)?;
        }
    }
    exclude_diversions(database, &mut owners, owner)?;
    if identity(&status)? != original || !idle()? {
        return None;
    }
    return Some(owners);
}

/// apk groups files by directory within each package.
/// Only a numeric packaging revision follows the last -r in a stable release.
pub(super) fn alpine(
    file: &Path,
    versions: &BTreeSet<&str>,
    any_versions: &BTreeSet<&str>,
    commands: &BTreeSet<&str>,
    owner: u32,
) -> Option<Owners> {
    let original = identity(file)?;
    let mut owners = Owners::new();
    let data = record(file, owner, INDEX_LIMIT)?;
    for section in data
        .split("\n\n")
        .filter(|text| return !text.trim().is_empty())
    {
        let package = value(section, "P:")?;
        let recorded = value(section, "V:")?;
        // apk add --virtual records a timestamp without a revision.
        // Entries with no file list cannot own a command in /usr/bin.
        if !section.lines().any(|line| return line.starts_with("F:")) {
            continue;
        }
        let (version, revision) = recorded.rsplit_once("-r")?;
        let declared_any: bool = any_versions.contains(package);
        if (!declared_any && !versions.contains(version))
            || revision.parse::<u32>().is_err()
            || package.is_empty()
        {
            continue;
        }
        let mut in_bin = false;
        for line in section.lines() {
            if let Some(directory) = line.strip_prefix("F:") {
                in_bin = directory == "usr/bin";
            } else if in_bin && let Some(name) = line.strip_prefix("R:") {
                insert_owner(&mut owners, commands, name, package, version)?;
            }
        }
    }
    if identity(file)? != original {
        return None;
    }
    return Some(owners);
}
