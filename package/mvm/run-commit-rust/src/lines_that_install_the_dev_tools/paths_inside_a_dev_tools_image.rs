//! What:
//!     Absolute paths the dev-tools recipe writes inside an image,
//!     and the guest script path its bakes write it to.
//! Why:
//!     Every install line in the recipe names one of these paths,
//!     so one file owns them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-paths.ts
//! ```

/// Import the architecture type of the folder's earlier file,
/// because the podman archive folder is chosen by architecture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsArchitecture } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::DevToolsArchitecture;

/// What:
///     The placeholder the recipe script carries before its digest is
///     written in.
/// Why:
///     The digest covers the whole script,
///     so the script needs a fixed word
///     to replace afterwards without ever matching a tool path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_DIGEST_PLACEHOLDER = '__MVM_DEV_TOOLS_DIGEST__';
/// ```
pub const DEV_TOOLS_DIGEST_PLACEHOLDER: &str = "__MVM_DEV_TOOLS_DIGEST__";

/// What:
///     The folder every account of the guest can read the recipe's tools from.
/// Why:
///     The manifest,
///     every tool folder and the toolchain PATH all start here,
///     so the script names one root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_ROOT = '/opt/mvm-dev-tools';
/// ```
pub const DEV_TOOLS_ROOT: &str = "/opt/mvm-dev-tools";

/// What:
///     The marker file naming the image's digest and every release it holds.
/// Why:
///     A later bake reads the marker to tell a prepared image from a fresh one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_MANIFEST_PATH = `${DEV_TOOLS_ROOT}/manifest`;
/// ```
pub const DEV_TOOLS_MANIFEST_PATH: &str = "/opt/mvm-dev-tools/manifest";

/// What:
///     The path the recipe script is written to inside a guest before it runs.
/// Why:
///     The run-commit runner and the image bakers write the script to this one
///     path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_GUEST_SCRIPT_PATH = '/root/mvm-dev-tools-recipe.sh';
/// ```
pub const DEV_TOOLS_GUEST_SCRIPT_PATH: &str = "/root/mvm-dev-tools-recipe.sh";

/// What:
///     The path the machine-traces removal script is written to inside a
///     bake's guest.
/// Why:
///     Every image baker writes that script to the same guest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH = '/root/mvm-machine-traces-removal.sh';
/// ```
pub const DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH: &str = "/root/mvm-machine-traces-removal.sh";

/// What:
///     The temporary archive path the recipe downloads into and removes after
///     each step.
/// Why:
///     Every download step uses the same path,
///     so a failed earlier step cannot
///     leave a second archive for a later step to mistake for its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_DOWNLOAD_PATH = '/root/mvm-dev-tools-download';
/// ```
pub const DEV_TOOLS_DOWNLOAD_PATH: &str = "/root/mvm-dev-tools-download";

/// What:
///     The download path of the rustup installer.
/// Why:
///     rustup reads its file name as its proxy name,
///     so the path must stay
///     `rustup-init`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_RUSTUP_INIT_PATH = '/root/rustup-init';
/// ```
pub const DEV_TOOLS_RUSTUP_INIT_PATH: &str = "/root/rustup-init";

/// What:
///     The folder holding the Node release.
/// Why:
///     The Node install and lock-component lines write and run it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_NODE_DIR = `${DEV_TOOLS_ROOT}/node`;
/// ```
pub const DEV_TOOLS_NODE_DIR: &str = "/opt/mvm-dev-tools/node";

/// What:
///     The folder holding the pnpm binary.
/// Why:
///     The pnpm install and lock-component lines write and run it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PNPM_DIR = `${DEV_TOOLS_ROOT}/pnpm`;
/// ```
pub const DEV_TOOLS_PNPM_DIR: &str = "/opt/mvm-dev-tools/pnpm";

/// What:
///     The folder holding the Pants binary.
/// Why:
///     The Pants install and lock-component lines write and run it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PANTS_DIR = `${DEV_TOOLS_ROOT}/pants`;
/// ```
pub const DEV_TOOLS_PANTS_DIR: &str = "/opt/mvm-dev-tools/pants";

/// What:
///     The folder holding the repository linter.
/// Why:
///     The linter install and lock-component lines write and run it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_LINTER_DIR = `${DEV_TOOLS_ROOT}/linter`;
/// ```
pub const DEV_TOOLS_LINTER_DIR: &str = "/opt/mvm-dev-tools/linter";

/// What:
///     The folder holding the static podman archive contents.
/// Why:
///     The podman archive is extracted under this folder on every architecture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PODMAN_DIR = `${DEV_TOOLS_ROOT}/podman`;
/// ```
pub const DEV_TOOLS_PODMAN_DIR: &str = "/opt/mvm-dev-tools/podman";

/// What:
///     The folder inside the static podman archive for the x64 architecture.
/// Why:
///     The x64 archive names its top folder `podman-linux-amd64`,
///     which is the default architecture's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PODMAN_ARCHIVE = `${DEV_TOOLS_PODMAN_DIR}/podman-linux-amd64`;
/// ```
const DEV_TOOLS_PODMAN_ARCHIVE: &str = "/opt/mvm-dev-tools/podman/podman-linux-amd64";

/// What:
///     The prefix Git is built and installed into.
/// Why:
///     Both the Git build and the compiled Git archive extract here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_GIT_PREFIX = `${DEV_TOOLS_ROOT}/git`;
/// ```
pub const DEV_TOOLS_GIT_PREFIX: &str = "/opt/mvm-dev-tools/git";

/// What:
///     The prefix git-lfs is installed into.
/// Why:
///     The git-lfs tarball is extracted here and its binary linked from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_GIT_LFS_PREFIX = `${DEV_TOOLS_ROOT}/git-lfs`;
/// ```
pub const DEV_TOOLS_GIT_LFS_PREFIX: &str = "/opt/mvm-dev-tools/git-lfs";

/// What:
///     The folder holding the PowerShell 7 archive contents.
/// Why:
///     The pwsh install step extracts and links from this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PWSH_DIR = `${DEV_TOOLS_ROOT}/pwsh`;
/// ```
pub const DEV_TOOLS_PWSH_DIR: &str = "/opt/mvm-dev-tools/pwsh";

/// What:
///     The folder holding the age archive contents,
///     with `age` and
///     `age-keygen`.
/// Why:
///     The age install step extracts and links both programs from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_AGE_DIR = `${DEV_TOOLS_ROOT}/age`;
/// ```
pub const DEV_TOOLS_AGE_DIR: &str = "/opt/mvm-dev-tools/age";

/// What:
///     The folder holding the file-enforcer archive contents.
/// Why:
///     The file-enforcer install step extracts and links from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_FILE_ENFORCER_DIR = `${DEV_TOOLS_ROOT}/file-enforcer`;
/// ```
pub const DEV_TOOLS_FILE_ENFORCER_DIR: &str = "/opt/mvm-dev-tools/file-enforcer";

/// What:
///     The folder holding the slint-viewer release installed through
///     cargo-binstall.
/// Why:
///     cargo-binstall is told to place the release here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_SLINT_VIEWER_DIR = `${DEV_TOOLS_ROOT}/slint-viewer`;
/// ```
pub const DEV_TOOLS_SLINT_VIEWER_DIR: &str = "/opt/mvm-dev-tools/slint-viewer";

/// What:
///     The folder holding the dylint-link release installed through
///     cargo-binstall.
/// Why:
///     cargo-binstall is told to place the release here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_DYLINT_LINK_DIR = `${DEV_TOOLS_ROOT}/dylint-link`;
/// ```
pub const DEV_TOOLS_DYLINT_LINK_DIR: &str = "/opt/mvm-dev-tools/dylint-link";

/// What:
///     The folder holding the cargo-ndk release installed through
///     cargo-binstall.
/// Why:
///     cargo-binstall is told to place the release here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CARGO_NDK_DIR = `${DEV_TOOLS_ROOT}/cargo-ndk`;
/// ```
pub const DEV_TOOLS_CARGO_NDK_DIR: &str = "/opt/mvm-dev-tools/cargo-ndk";

/// What:
///     The folder holding the ripgrep archive contents,
///     with the `rg` program.
/// Why:
///     The ripgrep install step extracts the release here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_RIPGREP_DIR = `${DEV_TOOLS_ROOT}/ripgrep`;
/// ```
pub const DEV_TOOLS_RIPGREP_DIR: &str = "/opt/mvm-dev-tools/ripgrep";

/// What:
///     The folder holding the single `sops` program.
/// Why:
///     The lock's sops row names an executable and no archive,
///     so it is placed directly in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_SOPS_DIR = `${DEV_TOOLS_ROOT}/sops`;
/// ```
pub const DEV_TOOLS_SOPS_DIR: &str = "/opt/mvm-dev-tools/sops";

/// What:
///     The temporary folder holding the cargo-binstall archive and cache while
///     slint-viewer is installed.
/// Why:
///     The cargo-binstall step keeps its own temporary folder under `/root`,
///     outside the installed tool root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR = '/root/mvm-dev-tools-cargo-binstall';
/// ```
pub const DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR: &str = "/root/mvm-dev-tools-cargo-binstall";

/// What:
///     The shared rustup home holding the Rust toolchain.
/// Why:
///     rustup and cargo read this home for both preparation and the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_RUSTUP_HOME = `${DEV_TOOLS_ROOT}/rustup`;
/// ```
pub const DEV_TOOLS_RUSTUP_HOME: &str = "/opt/mvm-dev-tools/rustup";

/// What:
///     The folder holding rustup's own shims,
///     not any account's Cargo folder.
/// Why:
///     A preparation sets `CARGO_HOME` to this folder so rustup's cargo proxy
///     is found without touching the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_RUSTUP_CARGO_HOME = `${DEV_TOOLS_ROOT}/rustup-cargo`;
/// ```
pub const DEV_TOOLS_RUSTUP_CARGO_HOME: &str = "/opt/mvm-dev-tools/rustup-cargo";

/// What:
///     The folder holding the `cargo-nextest` binary.
/// Why:
///     The cargo-nextest install step writes the binary here and links it onto
///     PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_NEXTEST_DIR = `${DEV_TOOLS_ROOT}/cargo-nextest`;
/// ```
pub const DEV_TOOLS_NEXTEST_DIR: &str = "/opt/mvm-dev-tools/cargo-nextest";

/// What:
///     The folder holding the locked `cargo-shadow` release archive's program.
/// Why:
///     The cargo-shadow install lines extract the release into this folder and
///     link its program from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CARGO_SHADOW_DIR = `${DEV_TOOLS_ROOT}/cargo-shadow`;
/// ```
pub const DEV_TOOLS_CARGO_SHADOW_DIR: &str = "/opt/mvm-dev-tools/cargo-shadow";

/// What:
///     The path of the `cargo-shadow` program inside its folder.
/// Why:
///     Every link the install lines make points at this one executable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CARGO_SHADOW_BINARY = `${DEV_TOOLS_CARGO_SHADOW_DIR}/cargo-shadow`;
/// ```
pub const DEV_TOOLS_CARGO_SHADOW_BINARY: &str = "/opt/mvm-dev-tools/cargo-shadow/cargo-shadow";

/// What:
///     The folder holding the `cargo` link that starts `cargo-shadow` as the
///     shadow of cargo,
///     placed before the toolchain on PATH.
/// Why:
///     The profile script puts this folder first on PATH,
///     so a bare `cargo` finds the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CARGO_SHADOW_BIN_DIR = `${DEV_TOOLS_ROOT}/cargo-shadow-bin`;
/// ```
pub const DEV_TOOLS_CARGO_SHADOW_BIN_DIR: &str = "/opt/mvm-dev-tools/cargo-shadow-bin";

/// What:
///     The folder holding the recipe's own wrapper scripts.
/// Why:
///     Tool install lines link their wrapper programs from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_BIN_DIR = `${DEV_TOOLS_ROOT}/bin`;
/// ```
pub const DEV_TOOLS_BIN_DIR: &str = "/opt/mvm-dev-tools/bin";

/// What:
///     `fn dev_tools_podman_archive_of` returns the folder inside the static
///     podman archive for one architecture.
/// Why:
///     The podman install lines choose the archive's top folder by the target
///     architecture,
///     and only arm64 has a second spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function devToolsPodmanArchiveOf(architecture: DevToolsArchitecture): string {
///   return architecture === 'arm64'
///     ? `${DEV_TOOLS_PODMAN_DIR}/podman-linux-arm64`
///     : DEV_TOOLS_PODMAN_ARCHIVE;
/// }
/// ```
pub fn dev_tools_podman_archive_of(architecture: DevToolsArchitecture) -> &'static str {
    return match architecture {
        DevToolsArchitecture::Arm64 => "/opt/mvm-dev-tools/podman/podman-linux-arm64",
        DevToolsArchitecture::X64 => DEV_TOOLS_PODMAN_ARCHIVE,
    };
}
