//! What:
//!  The driver check's verdict per library and the compiler facts it records.
//! Why:
//!  The driver check lives beside the reader of one machine's facts,
//!  and this file keeps the per-library loop and its package counting
//!  so neither file grows past its line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function driverGaps(packages: ClosurePackage[], cargo: Path, site: DriverSite, version: string, cwd: Path): DriverGaps;
//! ```

/// Import the verdict,
/// its gap records and the toolchain facts.
use crate::closure::closure_driver::{
    DriverGap,
    DriverGaps,
    DriverSite,
    DriverState,
    DriverUnknown,
    LibraryToolchain,
    driver_state_with_facts,
    warm_command,
};
/// Import the version reader.
use crate::closure::closure_driver_probe::parse_version;
/// Import the package grouping.
use crate::closure::closure_packages::ClosurePackage;
/// Import the display paths of the messages.
use crate::run_paths::display_name;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The driver file of one compiler under the machine's driver directory.
/// Why:
///  The shared cache locks building a missing driver per compiler,
///  and the check needs the same path that `cargo-dylint` uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverPathOf(site: DriverSite, toolchain: string): Path | undefined;
/// ```
fn driver_path_of(
    site: &DriverSite,
    toolchain: &str,
) -> Option<PathBuf> {
    let drivers = site.drivers.as_ref()?;
    return Some(drivers.join(toolchain).join("dylint-driver"));
}

/// What:
///  Count the packages that use one library.
/// Why:
///  The skip message says whether a missing driver costs every package or only some of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packagesUsing(packages: ClosurePackage[], library: Path): number;
/// ```
fn packages_using(
    packages: &[ClosurePackage],
    library: &Path,
) -> usize {
    let mut count: usize = 0;
    for other in packages {
        if other.library.as_path() == library {
            count += 1;
        }
    }
    return count;
}

/// What:
///  Check the driver once per distinct library of the packages.
/// Why:
///  The driver depends on the toolchain active in the library directory and not on the package,
///  so a repository of many packages with one library is checked once.
///  A `cargo-dylint` version that cannot be read is noted and the run proceeds.
///  A library whose driver check could not be made keeps its packages in the run and records the reason,
///  which is both the `--debug` note and what a package that printed no record reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverGaps(packages: ClosurePackage[], cargo: Path, site: DriverSite, version: string, cwd: Path): DriverGaps;
/// ```
pub fn driver_gaps(
    packages: &[ClosurePackage],
    cargo: &Path,
    site: &DriverSite,
    version_text: &str,
    cwd: &Path,
) -> DriverGaps {
    let mut result: DriverGaps = DriverGaps::default();
    let Some(needed) = parse_version(version_text) else {
        let reason: String = format!(
            "`cargo dylint --version` printed no readable version ({})",
            version_text.trim()
        );
        result
            .notes
            .push(format!("the Dylint driver check did not run: {reason}"));
        let mut known: Vec<&PathBuf> = Vec::<&PathBuf>::new();
        for package in packages {
            if known.contains(&&package.library) {
                continue;
            }
            known.push(&package.library);
            result.unknown.push(DriverUnknown {
                library: package.library.clone(),
                reason: reason.clone(),
            });
        }
        return result;
    };
    let mut seen: Vec<&PathBuf> = Vec::<&PathBuf>::new();
    for package in packages {
        if seen.contains(&&package.library) {
            continue;
        }
        seen.push(&package.library);
        let library_name: String = display_name(&package.library, cwd);
        let warm: String = warm_command(
            library_name.as_str(),
            display_name(&package.manifest, cwd).as_str(),
        );
        let (state, toolchain_of_library, driver_needs_build) = driver_state_with_facts(
            cargo,
            site,
            &package.library,
            library_name.as_str(),
            needed,
            warm.as_str(),
        );
        if let Some(toolchain) = toolchain_of_library {
            let driver: Option<PathBuf> = driver_path_of(site, toolchain.as_str());
            result.toolchains.push(LibraryToolchain {
                library: package.library.clone(),
                toolchain,
                driver,
                driver_needs_build,
                needed,
            });
        }
        match state {
            DriverState::Ready => {}
            DriverState::Unknown(reason) => {
                result.notes.push(format!(
                    "the Dylint driver check for the library {library_name} did not run: {reason}"
                ));
                result.unknown.push(DriverUnknown {
                    library: package.library.clone(),
                    reason,
                });
            }
            DriverState::Missing(reason) => {
                let count: usize = packages_using(packages, &package.library);
                let subject: String = if count == packages.len() {
                    format!("all {count} package(s)")
                } else {
                    format!("{count} package(s) checked with the library {library_name}")
                };
                result.gaps.push(DriverGap {
                    library: package.library.clone(),
                    subject,
                    reason,
                });
            }
        }
    }
    return result;
}
