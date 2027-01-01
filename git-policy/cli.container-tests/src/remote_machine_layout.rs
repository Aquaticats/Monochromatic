//! Host and machine path layout used by the rented machine action scripts.
//!
//! The machine preparation page owns the installed releases and paths.
//! This module holds only the path names the action scripts and memory sampling use,
//! so the action port compiles and matches the captured TypeScript text before
//! that sibling lands.

/// The account a rented Ubuntu machine logs in as.
pub const RENTED_MACHINE_ACCOUNT: &str = "ubuntu";

/// That account's home directory.
pub const RENTED_ACCOUNT_HOME: &str = "/home/ubuntu";

/// The folder a rented machine keeps the tree,
/// build folder and samples in.
pub const RENTED_MACHINE_ROOT: &str = "/home/ubuntu/git-policy-cli-rented";

/// The built Git release prefix the action puts first on its search path.
pub const RENTED_GIT_PREFIX: &str = "/opt/git";

/// The built OpenSSH prefix the action names for terminal controls.
pub const RENTED_OPENSSH_PREFIX: &str = "/opt/openssh";

/// The btrfs fixture root the action exports to the crate's controls.
pub const RENTED_BTRFS_ROOT: &str = "/home/ubuntu/git-policy-cli-rented/btrfs-fixture";

/// The repository folder a machine unpacks its tree into.
pub const RENTED_REPOSITORY_DIR: &str = "/home/ubuntu/git-policy-cli-rented/repository";

/// The build folder kept beside the replaced tree.
pub const RENTED_TARGET_DIR: &str = "/home/ubuntu/git-policy-cli-rented/target";

/// The crate folder inside the replaced tree.
pub const RENTED_CRATE_DIR: &str =
    "/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli";

/// The fuzz sidecar folder inside the replaced tree.
pub const RENTED_SIDECAR_DIR: &str =
    "/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli.fuzz";

/// The memory samples file the action appends readings to.
pub const RENTED_MEMORY_SAMPLES_FILE: &str = "/home/ubuntu/git-policy-cli-rented/meminfo-used-mib";

/// The snapshot archive name inside a machine's shared folder.
pub const SNAPSHOT_ARCHIVE: &str = "subject.tar.gz";

/// The repository folder for one machine root.
pub fn repository_dir_of(machine_root: &str) -> String {
    return format!("{machine_root}/repository");
}
