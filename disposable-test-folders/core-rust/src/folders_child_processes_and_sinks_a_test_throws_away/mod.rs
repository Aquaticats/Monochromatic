//! What:
//!  The folders,
//!  helper child processes and output streams a test throws away when it ends,
//!  and the guards that keep one of them from outliving the test that made it.
//! Why:
//!  A test that is written once and run by more than one program needs one place to make its folder,
//!  one place to start a helper that dies with it,
//!  one place to keep what a child printed,
//!  and one watchdog that ends a run which stops making work of any kind;
//!  every file of this folder is one of those jobs and names no part of any program.
//!
//! Files in this folder,
//! each using only files listed before it:
//! - `the_statements_of_the_run.rs`
//! - `argument_limit.rs`
//! - `the_ceiling_a_control_gives_a_child_or_a_command.rs`
//! - `child_ended_with_its_whole_group.rs`
//! - `fixture_inode.rs`
//! - `fixture_repository_copy.rs`
//! - `mounting_the_proc_of_this_pid_namespace.rs`
//! - `pid_namespace_controls_that_ran_elsewhere.rs`
//! - `signal_disposition_of_the_process.rs`
//! - `run_progress_look_figures.rs`
//! - `run_progress_ending.rs`
//! - `run_progress_judge.rs`
//! - `run_progress_readers.rs`
//! - `run_progress_one_look.rs`
//! - `run_progress_watchdog.rs`
//! - `run_progress.rs`
//! - `the_bounds_a_controls_wait_gives_up_under.rs`
//! - `test_process_owner.rs`
//! - `child_test_process.rs`
//! - `a_child_that_reports_itself.rs`
//! - `a_task_of_a_number_the_control_asks_for.rs`
//! - `root_namespace_test_support.rs`
//! - `a_writer_a_nested_namespace_gives_its_number.rs`
//! - `descriptor_limit_child_test_support.rs`
//! - `file_size_limit_child_test_support.rs`
//! - `fixture_executable.rs`
//! - `fixture_root_taking_any_name.rs`
//! - `fixture_tree_removal_that_follows_no_link.rs`
//! - `the_folder_a_process_makes_its_fixtures_in.rs`
//! - `fixture_root_outside_marked_cache.rs`
//! - `fixture_support_shared_by_both_test_targets.rs`
//! - `no_threads_child_test_support.rs`
//! - `umask_child_test_support.rs`
//! - `test_alive.rs`
//! - `disposable_test_folders.rs`
//! - `helper_process_test_support.rs`
//! - `strace_the_controls_run_under.rs`
//! - `text_without_the_paths_a_fixture_chose.rs`
//! - `ticker_beside_a_wait.rs`
//! - `a_printed_command_and_its_words.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export * from './file'` per file above, in that order.
//! ```

/// How many words one argument vector may hold,
/// and the helpers a control proves it with.
/// What a run states about itself,
/// handed in by the program whose tests use this library;
/// it uses nothing but `std`,
/// so it stands first.
pub mod the_statements_of_the_run;

pub mod argument_limit;

/// The bounds one wait of a control is given,
/// and the one wait for a child that ends it at its ceiling:
/// how long a command a control builds may run,
/// how long a child a test started may run,
/// and the grace a killed child is given.
pub mod the_ceiling_a_control_gives_a_child_or_a_command;

/// The ending of every process in a helper's group,
/// so nothing outlives the test that started it.
#[cfg(unix)]
pub mod child_ended_with_its_whole_group;

/// Whether two names reach one file,
/// and how a fixture writes one under a new inode.
#[cfg(unix)]
pub mod fixture_inode;

/// The one way a control copies a fixture's repository,
/// entry by entry.
#[cfg(unix)]
pub mod fixture_repository_copy;

/// Mounting the procfs of the PID namespace a control made for itself.
#[cfg(target_os = "linux")]
pub mod mounting_the_proc_of_this_pid_namespace;

/// The controls that ran in a namespace and are read from outside it.
#[cfg(target_os = "linux")]
pub mod pid_namespace_controls_that_ran_elsewhere;

/// The controls of the file above,
/// which this crate's index declares because that file is not the one the program's folder index named them from.
#[cfg(all(test, target_os = "linux"))]
#[path = "pid_namespace_controls_that_ran_elsewhere_tests.rs"]
mod pid_namespace_controls_that_ran_elsewhere_tests;

/// How a signal was disposed of when this process started,
/// and the word a person reads for it.
#[cfg(unix)]
pub mod signal_disposition_of_the_process;

/// The watchdog,
/// the look a control takes now,
/// and the judgment they share,
/// with the seven files it declares in its own body.
pub mod run_progress;

/// The bounds a control's wait and its timed step give up under,
/// which stands here because four files after it give their waits one of these.
pub mod the_bounds_a_controls_wait_gives_up_under;

/// The owner every helper process is started under,
/// so it dies with the test thread and this process.
pub mod test_process_owner;

/// The one place a child of the test binary is started,
/// waited for with a deadline and checked.
pub mod child_test_process;

/// The shape of a control whose child reports one line and then waits to be ended.
pub mod a_child_that_reports_itself;

/// The one call that asks the kernel for the number a new task is given,
/// and the task that holds it.
#[cfg(target_os = "linux")]
pub mod a_task_of_a_number_the_control_asks_for;

/// The user namespace a control needs when the files it judges must be root's.
#[cfg(target_os = "linux")]
pub mod root_namespace_test_support;

/// The writer a nested PID namespace gives a number this process's table answers for nothing.
#[cfg(target_os = "linux")]
pub mod a_writer_a_nested_namespace_gives_its_number;

/// The file-descriptor ceiling a child is held under,
/// and the controls that read its refusal.
#[cfg(target_os = "linux")]
pub mod descriptor_limit_child_test_support;

/// Running a child under a file-size limit.
#[cfg(unix)]
pub mod file_size_limit_child_test_support;

/// The one writer of executable fixture files.
#[cfg(unix)]
pub mod fixture_executable;

/// The fixture root a control takes any name in,
/// and the namespace it is taken in.
#[cfg(target_os = "linux")]
pub mod fixture_root_taking_any_name;

/// Removing a fixture tree of any depth without following a link out of it.
pub mod fixture_tree_removal_that_follows_no_link;

/// The folder one process makes its fixtures in,
/// which it made itself and no earlier process of its number left.
mod the_folder_a_process_makes_its_fixtures_in;

/// Moving a fixture root outside every folder marked as a cache.
mod fixture_root_outside_marked_cache;

/// The fixture lifecycle both test targets of a program run on.
pub mod fixture_support_shared_by_both_test_targets;

/// Running a test body where no thread can start,
/// and starting threads again after it.
#[cfg(target_os = "linux")]
pub mod no_threads_child_test_support;

/// Running a test body under a chosen umask.
#[cfg(target_os = "linux")]
pub mod umask_child_test_support;

/// Whether a test process still runs inside one fixture's folder,
/// and the ending of those that do.
#[cfg(unix)]
pub mod test_alive;

/// The folder of one test,
/// its removal when the test ends,
/// and the watchdog the first fixture arms.
pub mod disposable_test_folders;

/// The one shape for a control that runs in a process of its own,
/// with a verdict file and every wait bounded.
pub mod helper_process_test_support;

/// The rule that turns a missing tracer from a skipped control into a failed one,
/// and the command a traced control runs.
pub mod strace_the_controls_run_under;

/// The controls of the tracer rule,
/// which this crate's index declares because the file above is not the one the program's folder index named them from.
#[cfg(test)]
#[path = "strace_the_controls_run_under_tests.rs"]
mod strace_the_controls_run_under_tests;

/// A page of text with the paths the run chose taken out.
pub mod text_without_the_paths_a_fixture_chose;

/// A future awaited on a current-thread runtime beside a task that counts every millisecond.
pub mod ticker_beside_a_wait;

/// The parser a control reads a printed command with.
pub mod a_printed_command_and_its_words;
