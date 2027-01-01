//! What:
//!  One copy of the host's Git executable under a fixture folder.
//! Why:
//!  A control that proves the Git version cache reads the identity of a copied executable
//!  needs a real ELF file named as it asks,
//!  and the helpers that make one stand in the test-fixtures package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const copied = join(root, name); copyFileSync(REAL_GIT, copied); return copied;
//! ```

/// What:
///  `REAL_GIT` is the path of the host Git executable every fixture starts.
/// Why:
///  The copy is made from the same real Git the other fixtures start,
///  so its identity is that of the host's own program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { REAL_GIT } from './the_real_git_and_the_global_configuration_a_fixture_reads';
/// ```
use crate::the_fixtures_a_git_policy_test_starts::the_real_git_and_the_global_configuration_a_fixture_reads::REAL_GIT;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` its owned sibling.
/// Why:
///  The caller owns the fixture folder and this helper joins the new name to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.join(root, name)
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Copy the host's Git to `root/name` so the copy is a real ELF executable named as asked.
/// Why:
///  A control of an executable's identity needs a real compiled file at a name it chose,
///  and copying the host Git gives one with no compiled fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const target = join(root, name); copyFileSync(REAL_GIT, target); return target;
/// ```
pub fn copy_git(
    root: &Path,
    name: &str,
) -> PathBuf {
    let target: PathBuf = root.join(name);
    std::fs::copy(REAL_GIT, &target).expect("fixture");
    return target;
}
