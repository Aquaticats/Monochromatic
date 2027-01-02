//! What:
//!     Lines that install the packages that are missing on one system,
//!     and clean its package manager's caches afterwards.
//! Why:
//!     The recipe script and the image bakes need these lines for the Ubuntu
//!     and CachyOS spellings alike,
//!     with the package list already chosen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-systems.ts (the install and cleaning lines)
//! ```

/// Import the systems and package lists of the folder's earlier file,
/// because the install lines choose one list by system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { devToolsPackagesOf, type DevToolsSystem } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::{
    DevToolsSystem,
    dev_tools_packages_of,
    dev_tools_virtualization_packages_of,
};

/// What:
///     One line of the Ubuntu install pair,
///     written as a borrowed literal.
/// Why:
///     The Ubuntu install and virtualization lines share the whole pair
///     except the package list,
///     so both read the same line words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines: readonly string[] = ["missing_packages=''", /* ... */];
/// ```
fn ubuntu_install_lines_of(packages: &[&str]) -> Vec<String> {
    // What:     The packages joined by single spaces into one shell word.
    /// Why:
    ///      The loop lists every package the recipe wants.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = packages.join(' ');
    /// ```
    let packages_word: String = packages.join(" ");
    // What:     The lines in one owned vector, each a fresh `String` copy,
    ///           because the joined word is a runtime value that no borrowed
    ///           slice can hold.
    /// Why:
    ///      The caller assembles these into the recipe script.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lines: string[] = [];
    /// ```
    let lines: Vec<String> = vec![
        // What:     A copy of the literal as an owned string.
        /// Why:
        ///                This line is constant,
        ///           and the vector must own every line it holds.
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// "missing_packages=''"
        /// ```
        String::from("missing_packages=''"),
        // What:     One line built from the joined package word.
        /// Why:
        ///      The shell loops over exactly the recipe's packages.
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// `for package in ${packages.join(' ')}; do`
        /// ```
        format!("for package in {packages_word}; do"),
        // What:     The tests for an installed package.
        /// Why:
        ///      Only a missing package must be collected for the install.
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// '  if ! dpkg-query --list "$package" 2>/dev/null | grep --quiet \'^ii\'; then'
        /// ```
        String::from(
            "  if ! dpkg-query --list \"$package\" 2>/dev/null | grep --quiet '^ii'; then",
        ),
        String::from("    missing_packages=\"$missing_packages $package\""),
        String::from("  fi"),
        String::from("done"),
        String::from("if test \"$missing_packages\" != ''; then"),
        String::from("  echo \"mvm dev tools: installing Ubuntu packages$missing_packages\""),
        String::from("  if command -v systemctl >/dev/null 2>&1; then"),
        String::from(
            "    systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 || true",
        ),
        String::from("  fi"),
        String::from("  if command -v fuser >/dev/null 2>&1; then"),
        String::from(
            "    timeout 300 sh -c 'while fuser /var/lib/dpkg/lock-frontend >/dev/null 2>&1; do sleep 2; done' || true",
        ),
        String::from("  fi"),
        String::from("  apt-get --option Acquire::Retries=2 update"),
        String::from(
            "  apt-get --option Acquire::Retries=2 --yes --no-install-recommends install $missing_packages",
        ),
        String::from("fi"),
    ];
    return lines;
}

/// What:
///     One set of lines that installs the CachyOS packages that are missing.
///     Arch-based systems do not support partial upgrades,
///     so `--sysupgrade`
///     runs in the same transaction as `--refresh` and the missing packages:
///     the Arch Wiki's system maintenance page says "Partial upgrades are
///     unsupported"
///     (<https://wiki.archlinux.org/title/System_maintenance#Partial_upgrades_are_unsupported>),
///     and `pacman(8)` says `--sysupgrade` upgrades every out-of-date package
///     before installing the named packages.
///     `--disable-sandbox` keeps pacman's hook sandbox working in a rootless
///     container,
///     which lacks the network namespace it needs
///     (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md).
/// Why:
///     The recipe script and the compiled-program build lines read these
///     lines,
///     and the package list stays an argument here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachyosInstallLinesOf(packages: readonly string[]): readonly string[] { /* ... */ }
/// ```
fn cachyos_install_lines_of(packages: &[&str]) -> Vec<String> {
    // What:     The packages joined by single spaces into one shell word, the
    ///           same question as in the Ubuntu lines above.
    /// Why:
    ///      The loop lists every package the recipe wants.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = packages.join(' ');
    /// ```
    let packages_word: String = packages.join(" ");
    // What:     The lines in one owned vector.
    /// Why:
    ///      The caller assembles these into the recipe script.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lines: string[] = [];
    /// ```
    let lines: Vec<String> = vec![
        String::from("missing_packages=''"),
        format!("for package in {packages_word}; do"),
        String::from("  if ! pacman --query --quiet \"$package\" >/dev/null 2>&1; then"),
        String::from("    missing_packages=\"$missing_packages $package\""),
        String::from("  fi"),
        String::from("done"),
        String::from("if test \"$missing_packages\" != ''; then"),
        String::from("  echo \"mvm dev tools: installing CachyOS packages$missing_packages\""),
        String::from(
            "  pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed $missing_packages",
        ),
        String::from("fi"),
    ];
    return lines;
}

/// What:
///     `fn dev_tools_package_install_lines_of` returns the lines that install
///     the recipe's missing packages on one system.
/// Why:
///     This is the one comparison the recipe script needs between Ubuntu and
///     CachyOS,
///     and the package lists stay in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function devToolsPackageInstallLinesOf(system: DevToolsSystem): readonly string[] {
///   return system === 'cachyos' ? cachyosInstallLinesOf(DEV_TOOLS_CACHYOS_PACKAGES) : ubuntuInstallLinesOf(DEV_TOOLS_PACKAGES);
/// }
/// ```
pub fn dev_tools_package_install_lines_of(system: DevToolsSystem) -> Vec<String> {
    return match system {
        DevToolsSystem::Cachyos => cachyos_install_lines_of(dev_tools_packages_of(system)),
        DevToolsSystem::Ubuntu => ubuntu_install_lines_of(dev_tools_packages_of(system)),
    };
}

/// What:
///     `fn virtualization_install_lines_of` returns the lines that install the
///     missing virtualization tools on one system.
/// Why:
///     The image writer that adds virtualization tools needs the same install
///     shape with its own shorter lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function virtualizationInstallLinesOf(system: DevToolsSystem): readonly string[] { /* ... */ }
/// ```
pub fn virtualization_install_lines_of(system: DevToolsSystem) -> Vec<String> {
    return match system {
        DevToolsSystem::Cachyos => {
            cachyos_install_lines_of(dev_tools_virtualization_packages_of(system))
        }
        DevToolsSystem::Ubuntu => {
            ubuntu_install_lines_of(dev_tools_virtualization_packages_of(system))
        }
    };
}

/// What:
///     `fn dev_tools_package_clean_lines_of` returns the lines that remove the
///     package manager's caches from the image after every install succeeded.
/// Why:
///     A baked image must not keep the cache layers the install downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function devToolsPackageCleanLinesOf(system: DevToolsSystem): readonly string[] { /* ... */ }
/// ```
pub fn dev_tools_package_clean_lines_of(system: DevToolsSystem) -> Vec<String> {
    return match system {
        DevToolsSystem::Cachyos => vec![
            String::from("rm --recursive --force /var/cache/pacman/pkg/*"),
            String::from("rm --recursive --force /var/lib/pacman/sync/*"),
        ],
        DevToolsSystem::Ubuntu => vec![
            String::from("apt-get --option Acquire::Retries=2 clean"),
            String::from("rm --recursive --force /var/lib/apt/lists/*"),
        ],
    };
}
