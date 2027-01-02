//! What:
//!     The package lists,
//!     systems,
//!     paths,
//!     shell history locations
//!     and pacman lines the dev-tools image recipe is made of.
//! Why:
//!     The recipe script,
//!     the image digest and the manifest all read them,
//!     so they stand here once,
//!     apart from the script the next piece builds.
//!     No file is read,
//!     no program started,
//!     no clock asked and no environment variable read here;
//!     a caller hands in what a function needs.
//!
//! It replaces these files of `package/mvm/cli/src/`:
//! `dev-tools-recipe-packages.ts`,
//! `dev-tools-recipe-systems.ts`,
//! `dev-tools-recipe-paths.ts`,
//! `shell-history-locations.ts`,
//! `pacman-hooks-in-a-container.ts` and
//! `pacman-keyring.ts`.
//! First half of piece 3b of the plan.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `package_lists.rs`:
//!   the package names each system installs.
//! - `systems_the_recipe_prepares.rs`:
//!   the systems and architectures,
//!   and which package list each
//!   system installs.
//! - `paths_inside_a_dev_tools_image.rs`:
//!   the paths the recipe writes inside an image.
//! - `install_lines_for_missing_packages.rs`:
//!   lines that install missing packages and clean the caches
//!   afterwards.
//! - `shell_history_locations.rs`:
//!   where the supported shells keep command history.
//! - `pacman_hooks_in_a_container.rs`:
//!   the command that lets pacman run hooks in a rootless container.
//! - `pacman_keyring.rs`:
//!   the lines that clear pacman's keyring from a bake.
//! - `dev_tools_release_pins.rs`:
//!   the releases the recipe pins without the lock.
//! - `recipe_pins_reading.rs`:
//!   the recipe pins read from one lock text for one architecture.
//! - `cargo_shadow_lines.rs`:
//!   the locked `cargo-shadow` release,
//!   its install lines,
//!   its ready checks,
//!   its main build lines
//!   and its main-use link lines.
//! - `compiled_program_key.rs`:
//!   the compiled-program key,
//!   its cache folder,
//!   its base words
//!   and its delivery names.
//! - `lines_installing_a_compiled_program.rs`:
//!   the lines that verify and extract a finished Git or OpenSSH archive.
//!
//! It also replaces `dev-tools-recipe-cargo-shadow.ts` and
//! `dev-tools-compiled-program-key.ts` from `package/mvm/cli/src/`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-packages.ts and its neighbours
//! ```

/// What:
///     The package lists module,
///     declared first because no other file of the folder uses
///     anything before it.
/// Why:
///     Every later file names one of these lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as packageLists from './dev-tools-recipe-packages.ts';
/// ```
mod package_lists;

/// What:
///     The systems module,
///     declared second because it reads the package lists.
/// Why:
///     Every other file names a system or architecture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as systems from './dev-tools-recipe-systems.ts';
/// ```
mod systems_the_recipe_prepares;

/// What:
///     The paths module,
///     declared third because it reads the architecture type.
/// Why:
///     Every install line names one of these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as paths from './dev-tools-recipe-paths.ts';
/// ```
mod paths_inside_a_dev_tools_image;

/// What:
///     The install lines module,
///     declared fourth because it reads the systems and package
///     lists.
/// Why:
///     The recipe script calls its lines for each system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as installLines from './dev-tools-recipe-systems.ts';
/// ```
mod install_lines_for_missing_packages;

/// What:
///     The shell history locations module,
///     declared fifth because it uses no other file.
/// Why:
///     The scan and the trace removal both read this one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHistory from './shell-history-locations.ts';
/// ```
mod shell_history_locations;

/// What:
///     The pacman hooks module,
///     declared sixth because it uses no other file.
/// Why:
///     A CachyOS container build runs this one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pacmanHooks from './pacman-hooks-in-a-container.ts';
/// ```
mod pacman_hooks_in_a_container;

/// What:
///     The pacman keyring module,
///     declared seventh because it uses no other file.
/// Why:
///     Every bake clears the keyring the image was built with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pacmanKeyring from './pacman-keyring.ts';
/// ```
mod pacman_keyring;

/// What:
///     The package lists re-exported at the folder's face.
/// Why:
///     The recipe script names them without naming the file
///     that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DEV_TOOLS_PACKAGES, DEV_TOOLS_CACHYOS_PACKAGES, DEV_TOOLS_VIRTUALIZATION_PACKAGES, DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES } from './dev-tools-recipe-packages.ts';
/// ```
pub use package_lists::{
    DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES,
    DEV_TOOLS_CACHYOS_PACKAGES,
    DEV_TOOLS_CACHYOS_QML_PACKAGES,
    DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
    DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
    DEV_TOOLS_DESKTOP_PACKAGES,
    DEV_TOOLS_PACKAGES,
    DEV_TOOLS_QML_PACKAGES,
    DEV_TOOLS_VIRTUALIZATION_PACKAGES,
    DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
};

/// What:
///     The paths re-exported at the folder's face.
/// Why:
///     The install lines and image bakers name these paths
///     without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DEV_TOOLS_DIGEST_PLACEHOLDER, DEV_TOOLS_ROOT, /* ... */ } from './dev-tools-recipe-paths.ts';
/// ```
pub use paths_inside_a_dev_tools_image::{
    DEV_TOOLS_AGE_DIR,
    DEV_TOOLS_BIN_DIR,
    DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
    DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
    DEV_TOOLS_CARGO_SHADOW_BINARY,
    DEV_TOOLS_CARGO_SHADOW_DIR,
    DEV_TOOLS_DIGEST_PLACEHOLDER,
    DEV_TOOLS_DOWNLOAD_PATH,
    DEV_TOOLS_DYLINT_LINK_DIR,
    DEV_TOOLS_FILE_ENFORCER_DIR,
    DEV_TOOLS_GIT_LFS_PREFIX,
    DEV_TOOLS_GIT_PREFIX,
    DEV_TOOLS_GUEST_SCRIPT_PATH,
    DEV_TOOLS_LINTER_DIR,
    DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
    DEV_TOOLS_MANIFEST_PATH,
    DEV_TOOLS_NEXTEST_DIR,
    DEV_TOOLS_NODE_DIR,
    DEV_TOOLS_OPENSSH_PREFIX,
    DEV_TOOLS_PANTS_DIR,
    DEV_TOOLS_PNPM_DIR,
    DEV_TOOLS_PODMAN_DIR,
    DEV_TOOLS_PWSH_DIR,
    DEV_TOOLS_RIPGREP_DIR,
    DEV_TOOLS_ROOT,
    DEV_TOOLS_RUSTUP_CARGO_HOME,
    DEV_TOOLS_RUSTUP_HOME,
    DEV_TOOLS_RUSTUP_INIT_PATH,
    DEV_TOOLS_SLINT_VIEWER_DIR,
    DEV_TOOLS_SOPS_DIR,
    dev_tools_podman_archive_of,
};
/// What:
///     The systems and architectures re-exported at the folder's
///     face.
/// Why:
///     A caller states its system and architecture with these names
///     without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DEV_TOOLS_ARCHITECTURES, DEV_TOOLS_SYSTEMS, devToolsPackagesOf, type DevToolsArchitecture, type DevToolsSystem } from './dev-tools-recipe-systems.ts';
/// ```
pub use systems_the_recipe_prepares::{
    DEV_TOOLS_ARCHITECTURES,
    DEV_TOOLS_SYSTEMS,
    DevToolsArchitecture,
    DevToolsSystem,
    dev_tools_packages_of,
};

/// What:
///     The install and cleaning lines re-exported at the folder's
///     face.
/// Why:
///     The recipe script calls them by system
///     without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { devToolsPackageInstallLinesOf, virtualizationInstallLinesOf, devToolsPackageCleanLinesOf } from './dev-tools-recipe-systems.ts';
/// ```
pub use install_lines_for_missing_packages::{
    dev_tools_package_clean_lines_of,
    dev_tools_package_install_lines_of,
    virtualization_install_lines_of,
};
/// What:
///     The shell history locations re-exported at the folder's
///     face.
/// Why:
///     The private-material scan and the trace removal read them
///     without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SHELL_HISTORY_LOCATIONS, type ShellHistoryLocation, type ShellHistoryShell } from './shell-history-locations.ts';
/// ```
pub use shell_history_locations::{
    SHELL_HISTORY_LOCATIONS,
    ShellHistoryLocation,
    ShellHistoryShell,
};

/// What:
///     The pacman hooks command re-exported at the folder's face.
/// Why:
///     A container image build runs it under that one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND } from './pacman-hooks-in-a-container.ts';
/// ```
pub use pacman_hooks_in_a_container::PACMAN_HOOKS_IN_A_CONTAINER_COMMAND;

/// What:
///     The pacman keyring clearing re-exported at the folder's
///     face.
/// Why:
///     A bake's trace removal calls it by maker
///     without naming the file that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { pacmanKeyringRemovalLinesOf, type PacmanKeyringMaker } from './pacman-keyring.ts';
/// ```
pub use pacman_keyring::{
    PacmanKeyringMaker,
    pacman_keyring_removal_lines_of,
};

/// What:
///     The release pins module,
///     declared eighth because it uses the systems file.
/// Why:
///     The recipe pins reader and the compiled lines build on its rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as releasePins from './dev-tools-recipe-pins.ts';
/// ```
mod dev_tools_release_pins;

/// What:
///     The recipe pins reader module,
///     declared ninth because it reads the release pins and the lock folder.
/// Why:
///     The recipe script reads one pins record from one lock text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recipePins from './dev-tools-recipe-pins.ts';
/// ```
mod recipe_pins_reading;

/// What:
///     The `cargo-shadow` release and lines module,
///     declared after the paths and systems it reads.
/// Why:
///     The recipe script calls its lines and the pins read its lock row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cargoShadow from './dev-tools-recipe-cargo-shadow.ts';
/// ```
mod cargo_shadow_lines;

/// What:
///     The compiled-program key module,
///     declared after the systems and
///     the crate's shared sha256 helper it reads.
/// Why:
///     The recipe and the image bakers name compiled-program keys,
///     folders and delivery files here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as compiledProgramKey from './dev-tools-compiled-program-key.ts';
/// ```
mod compiled_program_key;

/// What:
///     The compiled program lines module,
///     declared after the release pins,
///     the paths and the compiled-program key.
/// Why:
///     The recipe installs finished Git and OpenSSH archives with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as compiledLines from './dev-tools-recipe-compiled-lines.ts';
/// ```
mod lines_installing_a_compiled_program;

/// What:
///     The `cargo-shadow` release row,
///     source folders and lines re-exported at the folder's face.
/// Why:
///     The recipe script reads the lines and the pins read the lock row
///     without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CARGO_SHADOW_ROW, CARGO_SHADOW_SOURCE_FOLDERS, cargoShadowBuildFromMainLinesOf, cargoShadowInstallLinesOf, cargoShadowReadyLinesOf, cargoShadowReleaseInLock, cargoShadowUseMainLinesOf } from './dev-tools-recipe-cargo-shadow.ts';
/// ```
pub use cargo_shadow_lines::{
    CARGO_SHADOW_ROW,
    CARGO_SHADOW_SOURCE_FOLDERS,
    cargo_shadow_build_from_main_lines_of,
    cargo_shadow_install_lines_of,
    cargo_shadow_ready_lines_of,
    cargo_shadow_release_in_lock,
    cargo_shadow_use_main_lines_of,
};

/// What:
///     The compiled-program key and delivery names re-exported at the
///     folder's face.
/// Why:
///     The recipe and the image bakers read the key,
///     folder and delivery rows without naming the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { COMPILED_PROGRAM_BUILDER_ENV, COMPILED_PROGRAM_BUILD_VERSION, COMPILED_PROGRAM_DELIVERY_FILES, COMPILED_PROGRAM_GUEST_DIR, CompiledProgramDeliveryFile, CompiledProgramName, DevToolsCompiledProgramInput, compiledBaseOfCachyosFileName, compiledBaseOfCachyosImage, compiledProgramFolderOf, compiledProgramKey, compiledProgramsRoot, compiledSystemOfBase, devToolsCompiledBaseOf } from './dev-tools-compiled-program-key.ts';
/// ```
pub use compiled_program_key::{
    COMPILED_PROGRAM_BUILD_VERSION,
    COMPILED_PROGRAM_BUILDER_ENV,
    COMPILED_PROGRAM_DELIVERY_FILES,
    COMPILED_PROGRAM_GUEST_DIR,
    CompiledProgramDeliveryFile,
    CompiledProgramName,
    DevToolsCompiledProgramInput,
    compiled_base_of_cachyos_file_name,
    compiled_base_of_cachyos_image,
    compiled_program_folder_of,
    compiled_program_key,
    compiled_programs_root,
    compiled_system_of_base,
    dev_tools_compiled_base_of,
};

/// What:
///     The recipe pins shapes re-exported at the folder's face.
/// Why:
///     The recipe script and its tests name these rows without naming
///     the file that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type DevToolsRecipePins, type DevToolsRustPins } from './dev-tools-recipe-pins.ts';
/// ```
pub use dev_tools_release_pins::DevToolsRecipePins;

/// What:
///     The Rust toolchain rows type re-exported at the folder's face.
/// Why:
///     A caller names the `rust` field of a pins record by this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type DevToolsRustPins } from './dev-tools-recipe-pins.ts';
/// ```
pub use dev_tools_release_pins::DevToolsRustPins;

/// What:
///     The recipe pins reader re-exported at the folder's face.
/// Why:
///     The recipe script calls it by that one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { devToolsPinsOf } from './dev-tools-recipe-pins.ts';
/// ```
pub use recipe_pins_reading::dev_tools_pins_of;

/// What:
///     The compiled program line builders re-exported at the folder's face.
/// Why:
///     The recipe tool lines call them without naming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { gitCompiledLinesOf, opensshCompiledLinesOf } from './dev-tools-recipe-compiled-lines.ts';
/// ```
pub use lines_installing_a_compiled_program::git_compiled_lines_of;

/// What:
///     The OpenSSH compiled program line builder re-exported at the folder's
///     face.
/// Why:
///     The recipe tool lines call it without naming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { opensshCompiledLinesOf } from './dev-tools-recipe-compiled-lines.ts';
/// ```
pub use lines_installing_a_compiled_program::openssh_compiled_lines_of;
