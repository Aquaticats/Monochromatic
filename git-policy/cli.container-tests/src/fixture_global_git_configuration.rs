//! What:
//!  The path of the global Git configuration file the fixtures of this crate give the Git they start.
//! Why:
//!  The settings stand in one file of the `cli` package,
//!  so the fixtures of both packages start no automatic maintenance.

/// What:
///  `FIXTURE_GLOBAL_CONFIG` is that file's path.
///  `env!("CARGO_MANIFEST_DIR")` is this package's folder,
///  read while the crate is built,
///  and `concat!` joins it to the way to the file into one constant `&str`
///  (siblings:
///  `String` and `PathBuf`,
///  which are built while the program runs).
/// Why:
///  Every environment a fixture hands to Git names it as `GIT_CONFIG_GLOBAL`,
///  so a detached maintenance process never holds the output of an ended command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FIXTURE_GLOBAL_CONFIG = join(packageFolder, '../cli/src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig');
/// ```
pub const FIXTURE_GLOBAL_CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../cli/src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig"
);
