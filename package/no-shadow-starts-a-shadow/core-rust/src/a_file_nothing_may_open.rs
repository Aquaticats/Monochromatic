//! What:
//! A fixture folder whose mode denies every search,
//! with an executable program written inside it,
//! and the guard that gives the folder its search bit back when the value goes.
//! Why:
//! A folder that denies the search is the one fixture that makes both of the check's opens fail:
//! a name inside such a folder cannot be resolved,
//! and opening by `O_PATH` resolves the name first,
//! so the arm that carries both of the system's answers is reached rather than written out (issue 6764).
//! The three shadow programs' refused-start tests reach the same state through this one copy.

/// Imports the file-system module that writes the folder and restores its mode.
use std::fs;
/// Imports the trait that gives a file's permissions their Unix mode number.
/// Why:
/// Whether a folder allows a search is a question about its mode bits.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed path type the fixture folder is handed in.
use std::path::Path;
/// Imports the owned path type the guard holds.
use std::path::PathBuf;

/// What:
/// `pub struct AFileNothingMayOpen` is a folder whose own mode denies every search,
/// with an executable program written inside it,
/// and it gives the folder its search bit back when the value goes.
/// Why:
/// A folder that denies the search is the one fixture that makes both of the check's opens fail:
/// a name inside such a folder cannot be resolved,
/// and opening by `O_PATH` resolves the name first (`vetted_program.rs`),
/// so the arm that carries both of the system's answers is reached rather than written out (issue 6764).
/// The mode has to be put back before the caller's scratch folder is removed,
/// because a folder nothing may search cannot be read or emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFileNothingMayOpen = { program: string }  // chmod 0o000 on the folder until the value goes
/// ```
pub struct AFileNothingMayOpen {
    /// The folder whose mode this value puts back,
    /// kept so the value can be dropped without the caller passing it in again.
    denied: PathBuf,
    /// What:
    /// `program` is the path of the program written inside the folder nothing may search.
    /// Why:
    /// Every caller hands this path to the check and prints the same path in the message it reads.
    pub program: PathBuf,
}

/// What:
/// `impl Drop for AFileNothingMayOpen` gives the folder its search bit back.
/// Why:
/// The caller's scratch folder cannot be removed while the folder inside it denies the search,
/// and a value that lives for one test must leave nothing behind when that test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no counterpart: TS runs no code when a value goes out of scope
/// ```
impl Drop for AFileNothingMayOpen {
    /// Writes the mode back,
    /// and drops a failure to write it:
    /// the test's own checks have already run,
    /// and a panic here would end a test that already passed.
    fn drop(&mut self) {
        // What:     `fs::set_permissions(&self.denied, fs::Permissions::from_mode(0o700))` writes the mode `0o700`
        //           onto the folder, which is the search, read and write bits for this account alone.
        // Why:      Removing the caller's scratch folder reads the folder below it, and only the search bit allows that.
        // Gotcha:   the answer is bound and dropped, so a refused write is not a panic inside `drop`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { chmodSync(denied, 0o700) } catch { /* the test has already reported */ }
        // ```
        let _given_back: std::io::Result<()> =
            fs::set_permissions(&self.denied, fs::Permissions::from_mode(0o700));
    }
}

/// What:
/// `pub fn a_file_nothing_may_open(folder: &Path) -> Option<AFileNothingMayOpen>` writes an
/// executable program in a folder whose mode denies every search,
/// inside the scratch folder it is given,
/// and answers the guard that gives that folder its mode back.
/// Why:
/// This is the fixture of issue 6764:
/// the open as a file and the open by path only both answer `EACCES`,
/// which no other fixture of this crate reaches.
/// `None` is the answer for an account the mode does not deny,
/// which is what `root` is,
/// so a control that reads `None` reports that it did not run instead of failing on a refusal that never came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFileNothingMayOpen(folder: string): AFileNothingMayOpen | undefined
/// ```
pub fn a_file_nothing_may_open(folder: &Path) -> Option<AFileNothingMayOpen> {
    // What:     `.join("folder-nothing-may-search")` names the folder below the scratch folder, and the name says
    //           what its mode does, so a folder left behind in the scratch root explains itself.
    // Why:      The program has to sit inside a folder of its own, so putting this mode on the scratch folder itself
    //           would take away the folder the caller still needs.
    let denied: PathBuf = folder.join("folder-nothing-may-search");
    // What:     `fs::create_dir(&denied)` makes that one folder, and `.expect(...)` ends the test with the reason when
    //           the file system refuses.
    // Why:      A name inside a folder that is not there answers `ENOENT`, which is the refusal of another arm.
    fs::create_dir(&denied).expect("make the folder that denies the search");
    // What:     `.join("program")` is the program's path inside that folder.
    // Why:      The check is given exactly this path, and the name is all the file needs to have: the modes refuse the
    //           open before anything reads the bytes.
    let program: PathBuf = denied.join("program");
    // What:     `fs::write(&program, b"#!/bin/sh\n")` writes a whole file in one call; `b"..."` is a byte literal, a
    //           borrowed slice of bytes rather than text.
    // Why:      A file stands at the path, so only the modes refuse it, which is the state this fixture is about.
    fs::write(&program, b"#!/bin/sh\n").expect("write the program inside the folder");
    // What:     `fs::Permissions::from_mode(0o755)` builds a set of permissions from the mode number `0o755`, which
    //           gives this account the read, write and execute bits.
    // Why:      The file is the program the check would accept if the folder let it be reached, so nothing but the
    //           folder's mode refuses this start.
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("make the program executable");
    // What:     the same call with `0o000` clears every bit of the folder.
    // Why:      Without the search bit no name inside the folder can be resolved, so `File::open` and the `O_PATH`
    //           open both answer `EACCES`.
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o000))
        .expect("close the folder to every search");
    // What:     `fs::File::open(&program).is_err()` asks whether this account is refused, which is the state the
    //           fixture exists for.
    // Why:      `root` reads a file through any mode, and a control that ran as `root` would otherwise fail on a
    //           refusal this machine cannot make.
    let refused: bool = fs::File::open(&program).is_err();
    if !refused {
        // What:     the same call with `0o700` gives the search bit back to this account alone.
        // Why:      The scratch folder cannot be removed while the folder below it denies the search, and the absent
        //           answer below carries no value that would give the bit back.
        fs::set_permissions(&denied, fs::Permissions::from_mode(0o700))
            .expect("open the folder again");
        // What:     `None` is the absent case of `Option`, the sibling of the present `Some(...)` below.
        // Why:      The caller then reports that the control did not run.
        return None;
    }
    // What:     `Some(AFileNothingMayOpen { denied, program })` is the present case of `Option`, holding the folder
    //           whose mode the value puts back and the program's path for the caller.
    // Why:      The path is what the caller checks and prints, and the guard is what leaves the caller's scratch
    //           folder removable.
    // Gotcha:   the guard restores the mode when it goes, so it has to be declared after the caller's scratch folder,
    //           or the folder is removed first and the mode is written to a path nothing stands at.
    return Some(AFileNothingMayOpen {
        denied,
        program,
    });
}
