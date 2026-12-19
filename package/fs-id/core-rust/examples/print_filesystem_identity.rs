//! What:
//!     Prints one line for each path given:
//!     the identity,
//!     `stable` or `runtime`,
//!     and the reason when there is no stable identity.
//! Why:
//!     It shows on a real computer what the library answers there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const path of process.argv.slice(2)) console.log(resolveFsId(path));
//! ```

/// What:
///     The library's entry point and its two result types.
/// Why:
///     The program prints what they hold and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution, resolveFsId } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    FsIdResolution,
    resolve_fs_id,
};

/// What:
///     Prints the line of every path and stops at the first that fails.
/// Why:
///     Returning the error from `main` ends the program with a failure,
///     which a script can see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void // throws FsIdError
/// ```
fn main() -> Result<(), FsIdError> {
    // `skip(1)` leaves out the program's own name.
    for path in std::env::args_os().skip(1) {
        // `?` returns the error from `main`.
        let resolution: FsIdResolution = resolve_fs_id(path.as_ref())?;
        let lasts: &str = if resolution.is_stable() {
            "stable"
        } else {
            "runtime"
        };
        // `unwrap_or_default` gives an empty text when there is no reason.
        println!(
            "{}\t{lasts}\t{}",
            resolution.value,
            resolution.reason.unwrap_or_default()
        );
    }
    // `Ok(())` is success with nothing to say.
    return Ok(());
}
