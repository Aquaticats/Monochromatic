//! What:
//! The state directory a test states for its own process,
//! and the guard that refuses a test which lets this tool resolve that directory from the environment.
//! Why:
//! `crate::lean_progress::state_directory()` reads `$XDG_STATE_HOME`,
//! or `$HOME/.local/state` when the first names nothing,
//! and in a test process those name the account's own directory:
//! 47 of this crate's tests judged a fixture's absence against the mount record the person's own passes left there,
//! and every test that reached `pass_now` wrote that person's clock record (issue 6854).
//! A verdict that rests on what a person's own passes left behind proves less than it says,
//! and a test that writes there changes a person's state,
//! so a test states the directory it uses and the resolution from the environment is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-scratch/stated-state-directory.ts
//! type Stated = { kind: 'names'; directory: string } | { kind: 'none' } | { kind: 'read-from-the-environment' };
//! let stated: Stated | undefined = undefined;
//! export const ofThisProcess = (): Stated => stated ?? crash('a test resolved the state directory from the environment');
//! ```

/// What:
/// `use std::path::Path` imports the borrowed path type this module hands a caller that reads the directory it stated,
/// and `use std::path::PathBuf` imports the owned path type it keeps.
/// Why:
/// The stated directory outlives the call that states it,
/// so it is owned,
/// and a caller that asks where it is borrows it for as long as it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use std::sync::OnceLock` imports the cell this process's stated directory is kept in,
/// which one thread writes first and every thread then reads.
/// Why:
/// A second control cannot state another directory
/// (`lean_mounts::install` keeps the mount table the same way),
/// and the answer has to be readable from the thread a pass is moved to (`lean_test_support::within`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stated: Stated | undefined = undefined
/// ```
use std::sync::OnceLock;

/// What:
/// `pub(crate) enum Stated` is what a test stated this process's own state directory is.
/// Why:
/// Three answers are needed and no two of them are one value:
/// a directory of the test's own,
/// no directory at all (a test whose subject is what a pass says when there is none),
/// and the environment itself (the control of the resolution).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stated = { kind: 'names'; directory: string } | { kind: 'none' } | { kind: 'read-from-the-environment' };
/// ```
pub(crate) enum Stated {
    /// What:
    /// `Names(PathBuf)` is a state directory inside the test's own scratch folder,
    /// and `state_directory()` answers it.
    /// Why:
    /// Every test that reads or writes this tool's records needs a directory no other test and no person's pass can reach.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'names', directory: '/build/test-scratch/abc/state' }
    /// ```
    Names(
        /// What:
        /// the directory itself,
        /// which is `<scratch>/state` inside a folder this file makes.
        /// Why:
        /// It is owned rather than borrowed,
        /// because the record of a pass outlives the call that stated it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// PathBuf // an owned string path, not a borrowed view of one
        /// ```
        PathBuf,
    ),
    /// What:
    /// `None` says this process has no state directory at all,
    /// and `state_directory()` answers nothing.
    /// Why:
    /// A test of the lines a pass prints when there is no directory asks the same question the account's own unset
    /// variables would,
    /// without naming anything of the account's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'none' }
    /// ```
    None,
    /// What:
    /// `ReadFromTheEnvironment` says this test's subject is the resolution itself,
    /// so `state_directory()` reads the two variables as it does in the tool.
    /// Why:
    /// The control of "the state home or the home for that" has nothing else to ask,
    /// and it reads the two variables without opening anything they name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'read-from-the-environment' }
    /// ```
    ReadFromTheEnvironment,
}

/// What:
/// `static STATED: OnceLock<Stated>` is the one answer this process's test stated,
/// and nothing before it states one.
/// Why:
/// The directory is a property of the process rather than of a thread,
/// and a third thread that read the environment instead would be the read the guard exists to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stated: Stated | undefined = undefined
/// ```
static STATED: OnceLock<Stated> = OnceLock::new();

/// What:
/// `pub(crate) fn of_this_process() -> &'static Stated` is what this process's test stated,
/// and the guard's refusal when it stated nothing.
/// Why:
/// `state_directory()` asks this before it reads a variable,
/// so a test that never stated a directory fails where it would have read the account's,
/// naming itself and the call that states one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ofThisProcess = (): Stated => stated ?? crash('a test of this crate resolved this tool's own state directory from the environment, which is the account's ...');
/// ```
pub(crate) fn of_this_process() -> &'static Stated {
    // What: `.expect(message)` panics with that message when nothing was stated, and answers the stated value otherwise.
    // Why: the message is the guard's whole finding: the test that reached the account's directory is named by the test runner,
    // and this line says which two calls state a directory instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stated ?? crash(message);
    // ```
    return STATED.get().expect(
        "a test of this crate resolved this tool's own state directory from its environment, which is the account's: a test states the directory it uses (`crate::test_scratch::stated_state_directory::own()`), the absence of one (`none()`) or that the environment is its subject (`the_environment_is_this_tests_subject()`), so no verdict of this crate's tests rests on what a person's own passes left behind",
    );
}

/// What:
/// `pub(crate) fn resolved() -> Option<Option<PathBuf>>` is what this process's test stated,
/// in the shape the one resolver answers it in.
/// Why:
/// `lean_progress::state_directory()` answers `Some(directory)` for a stated directory and nothing for a stated absence,
/// so the two answers have to travel as two layers of `Option`:
/// the outer one says whether a test stated anything at all,
/// and the inner one is the directory that is kept or the none the pass is told about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolvedByThisTestsProcess = (): string | null | undefined => { const stated = ofThisProcess(); if (stated.kind === 'names') return stated.directory; if (stated.kind === 'none') return null; return undefined; };
/// ```
pub(crate) fn resolved() -> Option<Option<PathBuf>> {
    // What: `stated` is the answer this process stated, or the guard's refusal when it stated nothing.
    // Why: the guard's refusal has to be the one thing a test that reaches this account's directory meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = ofThisProcess();
    // ```
    let stated: &'static Stated = of_this_process();
    // What: the answer is the directory for a stated one, the inner none for a stated absence, and the outer none for the environment.
    // Why: the resolver reads the two variables only when a test says they are its subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return match (stated) { case 'names': return stated.directory; case 'none': return null; default: return undefined; };
    // ```
    return match stated {
        Stated::Names(chosen) => Some(Some(chosen.clone())),
        Stated::None => Some(None),
        Stated::ReadFromTheEnvironment => None,
    };
}

/// What:
/// `pub(crate) struct Own` is a state directory of a test's own and the scratch folder that holds it.
/// Why:
/// The folder is removed when the value is dropped,
/// so the test keeps one binding and cannot forget the cleanup a pass's records would otherwise leave in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Own { constructor(private scratch: TempDir, readonly directory: string) {} }
/// ```
pub(crate) struct Own {
    /// What:
    /// `_scratch` is the scratch folder whose removal removes the stated directory with it.
    /// Why:
    /// Nothing reads the folder by name,
    /// so the field has no reader and the value is held only for the removal its drop performs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private scratch: TempDir; // dropped, not read
    /// ```
    _scratch: tempfile::TempDir,
    /// What:
    /// `directory` is the state directory itself,
    /// `<scratch>/state`.
    /// Why:
    /// A test that writes a record of its own names the same directory the pass resolves,
    /// so its fixture and its clock agree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly directory: string; // `<scratch>/state`
    /// ```
    directory: PathBuf,
}

/// What:
/// `impl Own` is where a test reads the directory its own state lives in.
/// Why:
/// A test that writes the mount or clock record itself needs the path,
/// and the path is this value's to lend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Own { directory(): string { return this.directory; } }
/// ```
impl Own {
    /// What:
    /// `pub(crate) fn directory(&self) -> &Path` lends the stated state directory's path.
    /// Why:
    /// A test that saves a record before it runs the pass has to name the directory the pass will read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directory(): string { return this.directory; }
    /// ```
    pub(crate) fn directory(&self) -> &Path {
        return self.directory.as_path();
    }
}

/// What:
/// `pub(crate) fn own() -> Own` makes a state directory inside a scratch folder of the test's own,
/// states it,
/// and answers it.
/// Why:
/// This is the injection every test that reads or writes this tool's records uses,
/// and the folder it lives in is removed when the answer is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = (): Own => { const scratch = makeScratchDir(); const directory = join(scratch.path, 'state'); mkdirSync(directory, { recursive: true }); install({ kind: 'names', directory }); return new Own(scratch, directory); };
/// ```
pub(crate) fn own() -> Own {
    // What: `scratch` is one empty directory under this crate's own scratch root, which the build output holds.
    // Why: the state directory and every record a pass writes go under it, so nothing of a person's is read or written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch: TempDir = makeScratchDir();
    // ```
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    // What: `directory` is `<scratch>/state`, the name a state directory has inside the folder that holds it.
    // Why: the mount record, the clock record and the progress record are files inside this one directory,
    // as they are inside `$XDG_STATE_HOME/cargo-shadow`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory: string = join(scratch.path, 'state');
    // ```
    let directory: PathBuf = scratch.path().join("state");
    std::fs::create_dir_all(&directory).expect("a state directory of this test's own");
    install(Stated::Names(directory.clone()));
    return Own {
        _scratch: scratch,
        directory,
    };
}

/// What:
/// `pub(crate) fn none()` states that this process has no state directory.
/// Why:
/// The lines a pass prints about a directory it does not have are a test's subject,
/// and a test of them must not read the account's own directory to say it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const none = (): void => { install({ kind: 'none' }); };
/// ```
pub(crate) fn none() {
    install(Stated::None);
}

/// What:
/// `pub(crate) fn the_environment_is_this_tests_subject()` states that this test resolves the directory from the environment on purpose.
/// Why:
/// The control of "the state home or the home for that" has to read the two variables,
/// and it reads their names only,
/// never a file they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEnvironmentIsThisTestsSubject = (): void => { install({ kind: 'read-from-the-environment' }); };
/// ```
pub(crate) fn the_environment_is_this_tests_subject() {
    install(Stated::ReadFromTheEnvironment);
}

/// What:
/// `fn install(stated: Stated)` keeps the answer this process's test stated.
/// Why:
/// A second statement would mean two controls of one process disagreeing about one directory,
/// which is the state the guard cannot read,
/// so it is refused rather than replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const install = (stated: Stated): void => { if (alreadyStated) throw new Error('...'); value = stated; };
/// ```
fn install(stated: Stated) {
    // What: `.set(stated)` writes the cell once; `is_ok()` is false when it already held an answer.
    // Why: a process that already stated a directory is a process running two controls that each stated one,
    // and the second must say so instead of silently reading the first one's directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isOk(cell.set(stated))) throw new Error('this process already stated a state directory');
    // ```
    assert!(
        STATED.set(stated).is_ok(),
        "this process already stated a state directory, and a second test of one process cannot state another"
    );
}

/// The controls of the three answers and of the guard.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-scratch/stated-state-directory.unit.test.ts
/// ```
#[cfg(test)]
#[path = "stated_state_directory_tests.rs"]
mod stated_state_directory_tests;
