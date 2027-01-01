//! What:
//!  The real Git executable a fixture starts,
//!  and the global configuration file every fixture Git reads.
//! Why:
//!  Every fixture Git query and repository maker needs both,
//!  and keeping them here lets each file use them without a loop.

/// The real Git 2.56.0 executable installed in the verification image.
pub const REAL_GIT: &str = "/usr/bin/git";

/// The path of the global configuration file every fixture Git reads.
pub const FIXTURE_GLOBAL_CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/the_fixtures_a_git_policy_test_starts/the_global_git_configuration_of_every_fixture.gitconfig"
);
