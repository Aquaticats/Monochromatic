//! What:
//!  Whether the commit service can judge if a program works inside a folder:
//!  it can only where it sees every program of the computer.
//! Why:
//!  A service in a container reads a process table that holds the container's programs alone,
//!  and a service whose table cannot be read sees nothing,
//!  so either would remove a folder somebody works in.
//!  This is the one place that answers the question.
//!  The service's handlers that remove a worktree or a leftover folder take the answer,
//!  a `SightOfEveryProgram`,
//!  where they would take the path of a process table,
//!  so none of them can be called without having asked.
//!  A removal a person types does not come here:
//!  that person asked for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sight = sightOfEveryProgram('/proc'); // throws where this service cannot see every program
//! const working = sight.whoWorksIn(worktree, gitDir);
//! if (sight.lost() !== undefined) leaveTheWorkQueued();
//! ```

/// Import the answer about this process's user namespace.
/// What:
///  `NamespaceStanding` is the three-way answer and `user_namespace_standing` reads it.
/// Why:
///  A service outside the machine's first user namespace cannot place the other programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { userNamespaceStanding } from './which_namespaces_the_service_stands_in';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::which_namespaces_the_service_stands_in::{
    NamespaceStanding,
    process_namespace_standing,
    user_namespace_standing,
};
/// Import the walk of the process table.
/// What:
///  `process_working_inside` answers which process works inside a folder.
/// Why:
///  The service asks it only through the sight,
///  so a table that stops being readable is noted where the handler looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processWorkingInside } from './worktree_process_inside';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::process_working_inside;
/// Import the answer of that walk.
/// What:
///  `WorkingProcesses` names the processes found inside a folder.
/// Why:
///  The sight hands it through to the handler unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkingProcesses } from './worktree_process_inside_answers';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcesses;
/// Import the cell that one value and its copies share.
/// What:
///  `RefCell` holds a value that may be changed through a shared reference.
/// Why:
///  The walk is asked through `&self` and still notes a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a property of an object may be assigned.
/// ```
use std::cell::RefCell;
/// Import the shared owner.
/// What:
///  `Rc` lets several values own one heap value on one thread;
///  its sibling `Arc` does the same across threads.
/// Why:
///  The check a clone removal runs later owns a copy of the sight,
///  and what that copy notes must reach the handler.
///  The sight stays on the thread that asked,
///  so `Rc` is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two variables may name one object.
/// ```
use std::rc::Rc;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  The sight owns the table's path and borrows the folder it is asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the one reader of the switches a test build has.
/// What:
///  `test_only_switches::value` reads a variable in a build with the `test-only-switches` feature
///  and answers nothing in every other build.
/// Why:
///  A release must not let a variable answer this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './test_only_switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;

/// What:
///  The switch a test build's fixture service is started with.
/// Why:
///  The tests of the built program run in a container,
///  where the service stands in another user namespace,
///  and every program that can work in a fixture's folder stands in that container with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FIXTURES_SERVICE_SWITCH = 'CLI_GIT_TEST_ONLY_FIXTURE_SERVICE_SEES_ITS_FIXTURE';
/// ```
const A_FIXTURES_SERVICE_SWITCH: &str = "CLI_GIT_TEST_ONLY_FIXTURE_SERVICE_SEES_ITS_FIXTURE";

/// What:
///  Why a service in another user namespace judges nothing,
///  written to follow the words "this one".
/// Why:
///  The log line and the person's notice say the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDS_IN_ANOTHER_USER_NAMESPACE = 'stands in another user namespace ...';
/// ```
const STANDS_IN_ANOTHER_USER_NAMESPACE: &str =
    "stands in another user namespace than the machine's first one";

/// What:
///  The same for a service whose own namespace link cannot be read.
/// Why:
///  No answer is not proof of the first namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_READ_ITS_USER_NAMESPACE = 'could not read which user namespace it stands in';
/// ```
const CANNOT_READ_ITS_USER_NAMESPACE: &str = "could not read which user namespace it stands in";

/// What:
///  Why a service in a process namespace of its own judges nothing.
/// Why:
///  A rootful container is such a place while its user namespace is the machine's first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDS_IN_ANOTHER_PROCESS_NAMESPACE = 'stands in another process namespace ...';
/// ```
const STANDS_IN_ANOTHER_PROCESS_NAMESPACE: &str =
    "stands in another process namespace than the machine's first one";

/// What:
///  The same for a service whose own process namespace link cannot be read.
/// Why:
///  No answer is not proof of the first namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_READ_ITS_PROCESS_NAMESPACE = 'could not read which process namespace it stands in';
/// ```
const CANNOT_READ_ITS_PROCESS_NAMESPACE: &str =
    "could not read which process namespace it stands in";

/// What:
///  Proof that the service asked and may judge,
///  with the process table it judges by.
///  Its fields are private,
///  so only `sight_of_every_program` makes one.
/// Why:
///  A handler that needs this value cannot remove anything without having asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SightOfEveryProgram { #procRoot: string; #lost: { reason?: string }; }
/// ```
#[derive(Clone, Debug)]
pub(crate) struct SightOfEveryProgram {
    /// The process table the walk reads,
    /// owned.
    proc_root: PathBuf,
    /// Why the table stopped being readable,
    /// if it did.
    /// `Option<String>` is a text or nothing,
    /// and every copy of the sight shares the one cell.
    lost: Rc<RefCell<Option<String>>>,
}

/// What:
///  Ask whether this service sees every program:
///  it stands in the machine's first user namespace and first process namespace,
///  and lists its whole process table.
///  `Result<A, B>` is either `Ok(A)` or `Err(B)`,
///  TS's "returns A or throws B".
/// Why:
///  Every removal the service makes by itself starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sightOfEveryProgram(procRoot: string): SightOfEveryProgram
/// ```
pub(crate) fn sight_of_every_program(proc_root: &Path) -> Result<SightOfEveryProgram, String> {
    // What: a test build's fixture service stands, for this question, in the machine's own namespaces;
    //       the tuple `(a, b)` holds the two answers.
    // Why:  the tests of the built program run in a container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [users, processes] = fixtureSwitch ? ['first', 'first'] : [userNamespaceStanding(procRoot), processNamespaceStanding(procRoot)];
    // ```
    let (users, processes): (NamespaceStanding, NamespaceStanding) =
        match test_only_switches::value(A_FIXTURES_SERVICE_SWITCH) {
            Some(_set) => (NamespaceStanding::First, NamespaceStanding::First),
            None => (
                user_namespace_standing(proc_root),
                process_namespace_standing(proc_root),
            ),
        };
    // What: `match` picks the branch of the one answer of the three.
    // Why:  only the first namespace may go on; the other two say why not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (users) { case 'another': throw ...; }
    // ```
    match users {
        NamespaceStanding::First => {}
        // `Err(..)` is the refusal; `String::from` makes an owned text of the constant.
        NamespaceStanding::Another => {
            return Err(String::from(STANDS_IN_ANOTHER_USER_NAMESPACE));
        }
        NamespaceStanding::Unreadable => {
            return Err(String::from(CANNOT_READ_ITS_USER_NAMESPACE));
        }
    }
    // The process namespace is asked the same way.
    match processes {
        NamespaceStanding::First => {}
        NamespaceStanding::Another => {
            return Err(String::from(STANDS_IN_ANOTHER_PROCESS_NAMESPACE));
        }
        NamespaceStanding::Unreadable => {
            return Err(String::from(CANNOT_READ_ITS_PROCESS_NAMESPACE));
        }
    }
    // What: `read_dir` starts listing the table; `?`-free `match` keeps the error's own words.
    // Why:  a table that cannot be listed shows no program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { for (const entry of readdirSync(procRoot)) {} } catch (error) { throw ... }
    // ```
    let listing: std::fs::ReadDir = match std::fs::read_dir(proc_root) {
        Ok(found) => found,
        Err(error) => return Err(unreadable_table(proc_root, &error)),
    };
    // Each entry is itself a `Result`, so a listing that breaks in the middle is met here.
    for entry in listing {
        if let Err(error) = entry {
            return Err(unreadable_table(proc_root, &error));
        }
    }
    // What: `Ok(..)` hands the sight back; `to_path_buf` copies the borrowed path,
    //       and `Rc::new(RefCell::new(None))` makes the shared, still empty cell.
    // Why:  the sight outlives the borrow of the caller's path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new SightOfEveryProgram(procRoot, {});
    // ```
    return Ok(SightOfEveryProgram {
        proc_root: proc_root.to_path_buf(),
        lost: Rc::new(RefCell::new(None)),
    });
}

/// What:
///  The reason for a process table that cannot be listed.
/// Why:
///  Both ways of failing say the same thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadableTable = (procRoot: string, error: Error): string => ...;
/// ```
fn unreadable_table(
    proc_root: &Path,
    error: &std::io::Error,
) -> String {
    // `format!` builds an owned text; `.display()` prints a path that may not be text.
    return format!(
        "could not read the process table at {} ({error})",
        proc_root.display()
    );
}

/// The questions a sight answers.
/// What:
///  `impl` holds the methods of the type,
/// TS's class body.
/// Why:
///  The walk and its failure stay together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SightOfEveryProgram { whoWorksIn() {} lost() {} }
/// ```
impl SightOfEveryProgram {
    /// What:
    ///  Which process works inside `root`,
    ///  noting a table that can no longer be read.
    ///  `Option<WorkingProcesses>` is the processes or nothing.
    /// Why:
    ///  A handler asks `lost` before it writes anything that would settle the work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whoWorksIn(root: string, gitDir: string): WorkingProcesses | undefined
    /// ```
    pub(crate) fn who_works_in(
        &self,
        root: &Path,
        git_dir: &Path,
    ) -> Result<Option<WorkingProcesses>, String> {
        let answer: Result<Option<WorkingProcesses>, String> =
            process_working_inside(root, git_dir, self.proc_root.as_path());
        // `if let Err(..)` runs only for a failed walk; `borrow_mut` writes into the shared cell.
        if let Err(reason) = answer.as_ref() {
            // `Some(..)` is the present case of `Option`, and `.clone()` copies the text.
            *self.lost.borrow_mut() = Some(reason.clone());
        }
        return answer;
    }

    /// Why the table stopped being readable while this sight was in use,
    /// or nothing.
    pub(crate) fn lost(&self) -> Option<String> {
        // `borrow` reads the shared cell and `clone` hands out a copy.
        return self.lost.borrow().clone();
    }
}

/// What:
///  Make a control's fixture process table say this process stands in the machine's first namespaces,
///  by writing the two links the kernel would.
/// Why:
///  A table without them is an unreadable answer,
///  and the service removes nothing by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkSync(THE_FIRST_USER_NAMESPACE, `${table}/self/ns/user`); symlinkSync(THE_FIRST_PROCESS_NAMESPACE, `${table}/self/ns/pid`);
/// ```
#[cfg(test)]
pub(crate) fn stand_in_the_machines_first_namespaces(table: &Path) {
    use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::which_namespaces_the_service_stands_in::{
        THE_FIRST_PROCESS_NAMESPACE,
        THE_FIRST_USER_NAMESPACE,
    };
    let namespace: PathBuf = table.join("self").join("ns");
    std::fs::create_dir_all(namespace.as_path()).expect("the namespace folder of the fixture");
    for (name, target) in [
        ("user", THE_FIRST_USER_NAMESPACE),
        ("pid", THE_FIRST_PROCESS_NAMESPACE),
    ] {
        // A table a control asks for twice keeps the link it has.
        match std::os::unix::fs::symlink(target, namespace.join(name)) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("the fixture {name} namespace link: {error}"),
        }
    }
}

/// What:
///  An empty fixture process table below `root` that stands in the machine's first user namespace.
/// Why:
///  A control's removal asks the sight of it,
///  as the service asks of `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = anEmptyProcessTable(fixtureRoot);
/// ```
#[cfg(test)]
pub(crate) fn an_empty_process_table(root: &Path) -> PathBuf {
    let table: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::an_empty_process_table(root);
    stand_in_the_machines_first_namespaces(table.as_path());
    return table;
}

/// What:
///  The sight of a control's fixture process table,
///  made the first namespace's when it says nothing yet.
/// Why:
///  A control that looks directly needs the value the service's handlers take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sight = sightOfAFixtureTable(table);
/// ```
#[cfg(test)]
pub(crate) fn sight_of_a_fixture_table(table: &Path) -> SightOfEveryProgram {
    stand_in_the_machines_first_namespaces(table);
    return sight_of_every_program(table)
        .expect("a fixture table the service sees every program by");
}

/// Controls of the sight stay out of the release executable.
#[cfg(test)]
#[path = "whether_this_service_sees_every_program_tests.rs"]
mod tests;
