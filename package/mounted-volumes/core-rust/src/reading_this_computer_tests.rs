//! What:
//!     The controls of `reading_this_computer.rs`,
//!     on the computer the tests run on.
//! Why:
//!     The captures say nothing about whether the real call works here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mountedVolumes', () => { ... });
//! ```

/// The function under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountedVolumes } from './reading_this_computer.ts';
/// ```
use super::mounted_volumes;

/// The one hang limit of this package.
#[path = "time_limits_for_tests.rs"]
mod time_limits_for_tests;
use self::time_limits_for_tests::A_HANG;

/// Some volume holds this package's folder,
/// whatever the system is.
#[test]
fn the_folder_of_this_package_is_on_a_listed_volume() {
    // `env!` reads a variable while the program is built.
    // `canonicalize` is not used: on Windows it puts `\\?\` in front, which no mount point carries.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let volumes = mounted_volumes(A_HANG).expect("a mount list");
    // `any` is `some`; `starts_with` compares whole path parts.
    assert!(
        volumes
            .iter()
            .any(|volume| return folder.starts_with(&volume.mount_point))
    );
}
