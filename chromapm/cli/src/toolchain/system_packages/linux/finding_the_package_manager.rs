//! What:
//! Finds the distribution package manager a root holds and says whether its system tree is mutable.
//! Why:
//! Installing a distribution package needs a writable system tree,
//! and the manager program must belong to that tree and not to a user.

/// Mount flags distinguish read-only image roots from ordinary writable package installations.
use rustix::fs::{
    StatVfsMountFlags,
    statvfs,
};
/// Use the owner of the real filesystem root as the authority for installed executables.
use std::os::unix::fs::MetadataExt;
/// System program paths and the absolute installation root.
use std::path::{
    Path,
    PathBuf,
};

/// The distribution package manager whose installed records this host holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::toolchain::system_packages) enum PackageManager {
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
    pub(in crate::toolchain::system_packages) fn program(self) -> &'static str {
        return match self {
            PackageManager::Arch => "pacman",
            PackageManager::Debian => "apt-get",
            PackageManager::Alpine => "apk",
        };
    }

    /// The arguments that install `package` without asking a question.
    pub(in crate::toolchain::system_packages) fn install_args(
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
pub(in crate::toolchain::system_packages) fn mutable_root(root: &Path) -> bool {
    if root.join("run/ostree-booted").try_exists().unwrap_or(false)
        || root.join("sysroot/ostree").try_exists().unwrap_or(false)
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
pub(in crate::toolchain::system_packages) fn package_manager(
    root: &Path
) -> Option<PackageManager> {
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

/// The file must be a normal executable under the system tree.
/// A user-writable executable
/// or a symlink outside that tree does not establish an installed system command.
pub(in crate::toolchain::system_packages) fn system_program(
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
