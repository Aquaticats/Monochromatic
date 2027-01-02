//! What:
//!  One package's use of the shared closure cache:
//!  its numbered target folder,
//!  its rule library,
//!  the one-time Dylint driver build,
//!  and the single note a run gets when the shared place cannot be used.
//! Why:
//!  The package step decides skips and findings,
//!  and the shared cache's holds and fallbacks stay in one helper
//!  so that step keeps only the order of those decisions and stays under its line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PackageShared = { run: SharedRun | undefined; notes: string[] };
//! function preparePackageShared(cargo, library, manifest, search, toolchain, sharedRoot, sharedNoted): PackageShared;
//! ```

/// Import the process that warms a missing driver.
use crate::closure::closure_cargo::warm_dylint_driver;
/// Import the compiler facts of one library.
use crate::closure::closure_driver::LibraryToolchain;
/// Import the driver version check.
use crate::closure::closure_driver_probe::driver_version;
/// Import the shared lock and the note prefix.
use crate::closure::closure_shared::{
    SHARED_UNAVAILABLE_PREFIX,
    lock_driver_build,
};
/// Import the shared folder preparation and its run hold.
use crate::closure::closure_shared_library::{
    SharedRun,
    prepare_shared_run,
};
/// Import the borrowed operating-system PATH text,
///  a native path and the clock the folder age check takes.
use std::{
    ffi::OsString,
    path::Path,
    time::SystemTime,
};

/// What:
///  What the shared cache adds to one package check.
/// Why:
///  The run holds its target folder while cargo works,
///  and any failure gives the step one note to add to the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageShared = { run: SharedRun | undefined; notes: string[] };
/// ```
pub(crate) struct PackageShared {
    /// The shared target folder and built library,
    /// when the shared place worked.
    pub run: Option<SharedRun>,
    /// The single shared-cache note this package added,
    /// if any.
    pub notes: Vec<String>,
}

/// What:
///  Whether the driver file exists and reports at least the required version.
/// Why:
///  The same test runs before and after taking the per-compiler lock,
///  and a named function keeps it free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverIsCurrent(driver: Path, needed: [number, number, number]): boolean;
/// ```
fn driver_is_current(
    driver: &Path,
    needed: (u64, u64, u64),
) -> bool {
    return matches!(driver_version(driver), Some(version) if version >= needed);
}

/// What:
///  Add the one shared-cache note of a run when it has none yet.
/// Why:
///  A run with several packages says the shared place was left out once,
///  not once per package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSharedUnavailable(notes: string[], noted: { value: boolean }, reason: string): void;
/// ```
fn note_shared_unavailable(
    notes: &mut Vec<String>,
    noted: &mut bool,
    reason: &str,
) {
    if *noted {
        return;
    }
    notes.push(format!("{SHARED_UNAVAILABLE_PREFIX}{reason}"));
    *noted = true;
}

/// What:
///  Build a missing or old Dylint driver once for all runs of one compiler.
/// Why:
///  Dylint builds its driver in a temporary folder before copying it,
///  so concurrent runs on a new compiler each built one.
///  The per-compiler lock lets the first run build it and the rest find it current;
///  the second version check inside the lock is what they read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureDriverBuilt(cargo: Path, root: Path, facts: LibraryToolchain, driver: Path, libraryPath: Path, manifest: Path, search: string): void;
/// ```
fn ensure_driver_built(
    cargo: &Path,
    root: &Path,
    facts: &LibraryToolchain,
    driver: &Path,
    library_path: &Path,
    manifest: &Path,
    search: &OsString,
) -> Result<(), String> {
    if driver_is_current(driver, facts.needed) {
        return Ok(());
    }
    let lock = lock_driver_build(root, &facts.toolchain)?;
    if driver_is_current(driver, facts.needed) {
        return Ok(());
    }
    warm_dylint_driver(cargo, library_path, manifest, search.as_os_str())?;
    drop(lock);
    return Ok(());
}

/// What:
///  Prepare one package's shared target folder and built library.
/// Why:
///  A shared place that cannot be made or written falls back to the old way with one note,
///  while a usable place also builds a stale driver once under its compiler lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparePackageShared(cargo, library, manifest, search, toolchain, sharedRoot, sharedNoted): PackageShared;
/// ```
pub(crate) fn prepare_package_shared(
    cargo: &Path,
    library: &Path,
    manifest: &Path,
    search: &OsString,
    toolchain: Option<&LibraryToolchain>,
    shared_root: Option<&Path>,
    shared_noted: &mut bool,
) -> PackageShared {
    let mut notes: Vec<String> = Vec::<String>::new();
    let mut run: Option<SharedRun> = None;
    match (shared_root, toolchain) {
        (Some(root), Some(facts)) => match prepare_shared_run(
            root,
            cargo,
            library,
            &facts.toolchain,
            search.as_os_str(),
            SystemTime::now(),
        ) {
            Ok(shared) => run = Some(shared),
            Err(reason) => {
                note_shared_unavailable(&mut notes, shared_noted, reason.as_str());
            }
        },
        (None, Some(_)) => {
            note_shared_unavailable(
                &mut notes,
                shared_noted,
                "no per-user cache directory is known for its folders",
            );
        }
        (_, None) => {}
    }
    if let (Some(shared), Some(root), Some(facts)) = (run.as_ref(), shared_root, toolchain)
        && facts.driver_needs_build
        && let Some(driver) = facts.driver.as_deref()
        && let Err(reason) = ensure_driver_built(
            cargo,
            root,
            facts,
            driver,
            &shared.library_path,
            manifest,
            search,
        )
    {
        note_shared_unavailable(&mut notes, shared_noted, reason.as_str());
    }
    return PackageShared {
        run,
        notes,
    };
}
