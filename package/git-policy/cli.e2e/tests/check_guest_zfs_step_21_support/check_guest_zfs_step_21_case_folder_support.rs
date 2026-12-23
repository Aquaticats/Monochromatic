//! Disposable case folders for the step 21 tests.
use std::path::{
    Path,
    PathBuf,
};
/// mkdtemp(join(packageTarget,
/// 'check-guest-zfs-step-21-'));
/// ```rust
pub fn fresh_case() -> tempfile::TempDir {
    // Resolve and create the build-directory parent.
    // Why: Scratch stays in the crate target as the repository requires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(packageFolder, 'target/check-guest-zfs-step-21');
    // mkdirSync(parent, { recursive: true });
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("check-guest-zfs-step-21");
    std::fs::create_dir_all(parent.as_path()).expect("case parent folder is created");
    // Create one unique folder inside it.
    // Why: Tests run concurrently and need isolated paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtemp(join(parent, 'case-'));
    // ```
    return tempfile::tempdir_in(parent.as_path()).expect("case folder is created");
}
