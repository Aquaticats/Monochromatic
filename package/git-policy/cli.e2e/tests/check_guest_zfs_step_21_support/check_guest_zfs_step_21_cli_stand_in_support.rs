//! Inert local stand-in links for the step 21 caller tests.
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
/// symlinkSync(target,
/// join(caseDir,
/// 'bin',
/// name));
/// ```
pub fn link_stand_in(
    case_dir: &Path,
    program_name: &str,
    target: &str,
) -> PathBuf {
    // Create the disposable bin folder.
    // Why: It is the only PATH entry besides system folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(caseDir, 'bin'); mkdirSync(bin, { recursive: true });
    // ```
    let bin_dir: PathBuf = case_dir.join("bin");
    let _made = DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(bin_dir.as_path());
    // Link the existing executable under the program word.
    // Why: The driver resolves its program name through PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(target, join(bin, programName));
    // ```
    let link_path: PathBuf = bin_dir.join(program_name);
    std::os::unix::fs::symlink(target, link_path.as_path())
        .expect("stand-in link is made");
    return link_path;
}
