//! Inert local stand-ins for the programs the step 21 caller tests must not start.
use git_policy_cli_container_tests::stand_in_program_that_only_exits::write_a_program_that_only_exits;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Puts a program that only exits under `program_name` into the case's own `bin` folder and returns its path.
/// Why:
///  The driver finds `node` and `mvm` along `PATH`,
///  so a stand-in there keeps the real ones out of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAProgramThatOnlyExits(join(caseDir, 'bin', programName), status);
/// ```
pub fn install_stand_in(
    case_dir: &Path,
    program_name: &str,
    status: u8,
) -> PathBuf {
    // Create the disposable bin folder.
    // Why: It is the only PATH entry besides system folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(caseDir, 'bin'); mkdirSync(bin, { recursive: true, mode: 0o700 });
    // ```
    let bin_dir: PathBuf = case_dir.join("bin");
    let _made = DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(bin_dir.as_path());
    let program_path: PathBuf = bin_dir.join(program_name);
    write_a_program_that_only_exits(program_path.as_path(), status);
    return program_path;
}
