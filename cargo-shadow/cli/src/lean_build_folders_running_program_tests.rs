//! What:
//! The control of a program that runs from inside a build folder
//! while the base is named through a symbolic link.
//! Why:
//! The kernel answers a process's program by its resolved path,
//! so a base named through a link must be compared resolved too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a folder a process runs a program from is kept even through a link', () => { ... })
//! ```

/// What:
///     `collect` runs the step over listed folders and `verdict_of` reads one verdict.
/// Why:
///     Several controls of the step share them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect, verdictOf } from './lean_build_folders_collect_fixture.ts'
/// ```
use super::lean_build_folders_collect_fixture::{
    collect,
    verdict_of,
};
/// What:
///     `FolderKeepCause` is why a folder was kept and `FolderVerdict` what the step decided.
/// Why:
///     The controls name the answer they expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderKeepCause, FolderVerdict } from './lean_build_folders.ts'
/// ```
use super::{
    FolderKeepCause,
    FolderVerdict,
};
/// What:
///     `list_trees` lists the build folders of a base.
/// Why:
///     The step judges what the listing answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTrees } from './lean_build_trees.ts'
/// ```
use crate::lean_build_trees::list_trees;
/// What:
///     The fixtures:
///     a deadline far in the future,
///     a build tree,
///     and a program compiled to sleep.
/// Why:
///     A real program has to run from the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './lean_test_support.ts'
/// ```
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    compile_a_sleeping_program,
    make_tree,
};
/// What:
///     `scratch` makes one empty folder of this test's own,
///     removed when the test ends.
/// Why:
///     Every fixture stands in a folder nothing else uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts'
/// ```
use crate::test_scratch::scratch;
/// What:
///     `symlink` makes a symbolic link.
/// Why:
///     The base is reached through one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs'
/// ```
use std::os::unix::fs::symlink;
/// What:
///     `PathBuf` is an owned file system path (its sibling `&Path` only borrows one).
/// Why:
///     The control builds paths and keeps them across calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;
/// What:
///     `fs` is the file system module and `Child` and `Command` start a program and hold it.
/// Why:
///     The fixture runs a program from inside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, ChildProcess } from 'node:child_process'
/// ```
use std::{
    fs,
    process::{
        Child,
        Command,
    },
};

/// What:
///     `struct Sleeper` holds a running program.
///     `Child` is the handle of a started process.
/// Why:
///     The program must be ended when the test ends,
///     also when it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sleeper = { child: ChildProcess }
/// ```
struct Sleeper {
    /// The running program.
    child: Child,
}

/// What:
///     `impl Drop for Sleeper` is code Rust runs when a `Sleeper` goes out of scope.
/// Why:
///     It ends the program and waits for it,
///     with `let _ =` discarding an answer there is nothing to do with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sleeper[Symbol.dispose] = () => { child.kill() }
/// ```
impl Drop for Sleeper {
    /// Ends the program and waits for it.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
///     A folder a process runs a program from is kept by a run that names the base through a link.
/// Why:
///     Removing it would take the program's file from under a running build's tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder a process runs a program from is kept even through a link', () => { ... })
/// ```
#[test]
fn a_folder_a_process_runs_a_program_from_is_kept_even_through_a_link() {
    // What: `scratch()` makes a fresh folder, `symlink(&real, &linked)` makes `linked` point at `real` (`&` lends both), and
    // `.expect(..)` ends the test with that message if it fails.
    // Why: the base is one folder under two names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(real); symlinkSync(real, linked)
    // ```
    let root = scratch();
    let real: PathBuf = root.path().join("real");
    fs::create_dir_all(&real).expect("the real directory");
    let linked: PathBuf = root.path().join("link");
    symlink(&real, &linked).expect("a link to the real directory");
    let tree: PathBuf = make_tree(&real.join("base"), "ab/0000000000000a", None);
    let program: PathBuf = compile_a_sleeping_program(&tree.join("debug").join("build"));
    // What: `Command::new(..).arg(..).spawn()` starts the program without waiting; `let _holder` keeps it until the test ends.
    // Why: it runs while the step looks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using holder = spawn(program, ['120'])
    // ```
    let child: Child = Command::new(&program)
        .arg("120")
        .spawn()
        .expect("start the program the tree holds");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let base: PathBuf = linked.join("base");
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listed whole");

    let collection = collect(&base, &trees, false, &a_deadline_that_does_not_pass());

    // What: `match` picks the arm by the variant; `panic!` fails the test.
    // Why: kept for the program, and for it as a running executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(verdictOf(collection, join(base, 'ab/0000000000000a'))).toMatchObject({ kept: 'running-program' })
    // ```
    match verdict_of(&collection, &base.join("ab/0000000000000a")) {
        FolderVerdict::Keep(kept) => {
            assert_eq!(kept.cause, FolderKeepCause::RunningProgram, "{kept:?}");
            assert!(kept.why.contains(" as exe"), "{}", kept.why);
        }
        other => panic!("a folder a program runs from is kept: {other:?}"),
    }
    assert!(tree.exists() && program.exists(), "{collection:?}");
}
