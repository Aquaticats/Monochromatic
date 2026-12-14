//! Two text indexes used on systems without an ALPM database.
//! Only an installed package's own file list can approve an executable.

/// A package must have an unambiguous claim on each command.
use super::{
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
    return !name.is_empty()
        && name
            .bytes()
            .all(|byte| return byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'+'));
}

/// dpkg can qualify the installed file list with the package architecture.
/// A half-configured package or a pending journal cannot satisfy the lock.
pub(super) fn debian(
    database: &Path,
    versions: &BTreeSet<&str>,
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
    let data = record(&status, owner)?;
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
        if !versions.contains(version) {
            continue;
        }
        let package = value(section, "Package: ")?;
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
        let Some(files) = record(&list, owner) else {
            continue;
        };
        for name in files
            .lines()
            .filter_map(|line| return line.strip_prefix("/usr/bin/"))
        {
            insert_owner(&mut owners, commands, name, package, version)?;
        }
    }
    if identity(&status)? != original || !idle()? {
        return None;
    }
    return Some(owners);
}

/// apk groups files by directory within each package. Only a numeric packaging revision
/// follows the last -r in a stable release.
pub(super) fn alpine(
    file: &Path,
    versions: &BTreeSet<&str>,
    commands: &BTreeSet<&str>,
    owner: u32,
) -> Option<Owners> {
    let original = identity(file)?;
    let mut owners = Owners::new();
    let data = record(file, owner)?;
    for section in data
        .split("\n\n")
        .filter(|text| return !text.trim().is_empty())
    {
        let package = value(section, "P:")?;
        let (version, revision) = value(section, "V:")?.rsplit_once("-r")?;
        if !versions.contains(version) || revision.parse::<u32>().is_err() || package.is_empty() {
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
