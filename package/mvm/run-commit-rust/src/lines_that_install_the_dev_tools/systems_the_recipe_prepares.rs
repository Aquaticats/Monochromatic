//! What:
//!     The systems and processor architectures the dev-tools recipe prepares,
//!     and the package list each system installs.
//! Why:
//!     Every other file in this folder names a system or architecture,
//!     so both live in one small file before the files that use them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-systems.ts (the shapes and package choice)
//! ```

/// Import the package lists of the folder's first file,
/// because this file chooses one list by system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_PACKAGES, DEV_TOOLS_CACHYOS_PACKAGES } from './dev-tools-recipe-packages.ts';
/// ```
use super::package_lists::{
    DEV_TOOLS_CACHYOS_PACKAGES,
    DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
    DEV_TOOLS_PACKAGES,
    DEV_TOOLS_VIRTUALIZATION_PACKAGES,
};

/// What:
///     The lock artifact-row architecture type.
/// Why:
///     The recipe pins reader and the cargo-shadow row reader both convert
///     a recipe architecture into the lock's own architecture type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Architecture } from './backend/run-commit/toolchain-lock-read.ts';
/// ```
use crate::tool_releases_from_the_lock::Architecture;

/// What:
///     One system the dev-tools recipe prepares,
///     either Ubuntu or CachyOS.
///     The sibling a reader might expect is a plain `&str`,
///     which would let a misspelt system reach the recipe.
/// Why:
///     The recipe chooses package names,
///     install commands and cleanup lines
///     by system,
///     and an enum makes the compiler refuse a word none prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type DevToolsSystem = 'cachyos' | 'ubuntu';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevToolsSystem {
    /// The Arch-based CachyOS system.
    Cachyos,
    /// Ubuntu 26.04.
    Ubuntu,
}

/// What:
///     One processor architecture a recipe's downloads can target,
///     either x64 or arm64.
///     The sibling a reader might expect is `&str`,
///     which would allow an architecture with no lock artifact row.
/// Why:
///     The pins reader chooses the lock artifact row by architecture,
///     so an enum keeps the two choices beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type DevToolsArchitecture = 'arm64' | 'x64';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevToolsArchitecture {
    /// Arm 64-bit Linux.
    Arm64,
    /// x86-64 Linux.
    X64,
}

/// What:
///     Every architecture the recipe can target,
///     in the order the TypeScript program lists them,
///     x64 first because it is the default.
///     The sibling a reader might expect is a `Vec`,
///     which would allocate for a fixed two-item list.
/// Why:
///     Tests and the option parser read the same order as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_ARCHITECTURES: readonly DevToolsArchitecture[] = ['x64', 'arm64'];
/// ```
pub const DEV_TOOLS_ARCHITECTURES: &[DevToolsArchitecture] =
    &[DevToolsArchitecture::X64, DevToolsArchitecture::Arm64];

/// What:
///     Every system the recipe prepares,
///     in the order a refusal lists them,
///     Ubuntu first.
///     The sibling a reader might expect is a `Vec`,
///     which would allocate for a fixed two-item list.
/// Why:
///     The command line's option definitions and the refusal read the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_SYSTEMS: readonly DevToolsSystem[] = ['ubuntu', 'cachyos'];
/// ```
pub const DEV_TOOLS_SYSTEMS: &[DevToolsSystem] = &[DevToolsSystem::Ubuntu, DevToolsSystem::Cachyos];

/// The word of each system,
/// decided in the one place the recipe's texts read it.
impl DevToolsSystem {
    // What:
    //     The lower-case word the TypeScript program uses for this system,
    //     `cachyos` or `ubuntu`.
    // Why:
    //     The recipe digest,
    //     manifest and command line name systems by this
    //     word,
    //     so one method decides it.
    //
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// system; // 'cachyos' | 'ubuntu'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            DevToolsSystem::Cachyos => "cachyos",
            DevToolsSystem::Ubuntu => "ubuntu",
        };
    }
}

/// The word of each architecture,
/// decided in the one place the recipe's texts read it.
impl DevToolsArchitecture {
    // What:
    //     The lower-case word the TypeScript program uses for this
    //     architecture,
    //     `x64` or `arm64`.
    // Why:
    //     The pins object carries the architecture word into the recipe
    //     digest,
    //     so one method decides it.
    //
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// architecture; // 'arm64' | 'x64'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            DevToolsArchitecture::Arm64 => "arm64",
            DevToolsArchitecture::X64 => "x64",
        };
    }

    // What:
    //     The lock artifact-row architecture with the same two variants.
    // Why:
    //     A lock row is read by the release folder's own architecture type,
    //     and x64 and arm64 are the only two rows.
    //
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const artifact = LOCK_ARTIFACT_OF[architecture];
    /// ```
    pub fn lock_architecture(self) -> Architecture {
        return match self {
            DevToolsArchitecture::Arm64 => Architecture::Arm64,
            DevToolsArchitecture::X64 => Architecture::X64,
        };
    }
}

/// What:
///     `fn dev_tools_packages_of` returns the package list one system
///     installs,
///     as a borrowed slice of literals.
/// Why:
///     The recipe script,
///     digest and manifest each need the list for the
///     system being prepared,
///     and the caller only reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function devToolsPackagesOf(system: DevToolsSystem): readonly string[] {
///   return system === 'cachyos' ? DEV_TOOLS_CACHYOS_PACKAGES : DEV_TOOLS_PACKAGES;
/// }
/// ```
pub fn dev_tools_packages_of(system: DevToolsSystem) -> &'static [&'static str] {
    return match system {
        DevToolsSystem::Cachyos => DEV_TOOLS_CACHYOS_PACKAGES,
        DevToolsSystem::Ubuntu => DEV_TOOLS_PACKAGES,
    };
}

/// What:
///     `fn dev_tools_virtualization_packages_of` returns the virtualization
///     tool list one system installs.
/// Why:
///     The virtualization install lines read the list for the system they
///     prepare,
///     and the detail stays here instead of in the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// virtualizationInstallLinesOf('ubuntu');
/// ```
pub(super) fn dev_tools_virtualization_packages_of(
    system: DevToolsSystem
) -> &'static [&'static str] {
    return match system {
        DevToolsSystem::Cachyos => DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
        DevToolsSystem::Ubuntu => DEV_TOOLS_VIRTUALIZATION_PACKAGES,
    };
}
