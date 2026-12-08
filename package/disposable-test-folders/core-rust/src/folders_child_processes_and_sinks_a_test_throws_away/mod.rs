//! What:
//!  The folders, helper child processes and output streams a test throws away when it ends,
//!  and the guards that keep one of them from outliving the test that made it.
//! Why:
//!  A test that is written once and run by more than one program needs one place to make its folder,
//!  one place to start a helper that dies with it,
//!  one place to keep what a child printed,
//!  and one watchdog that ends a run which stops making work of any kind;
//!  every file of this folder is one of those jobs and names no part of any program.
//!
//! The files are listed in the order one may use the next,
//! so a reader meets a file after everything it is built from:
//! `argument_limit`,
//! `child_ended_with_its_whole_group`,
//! `fixture_inode`,
//! `fixture_repository_copy`,
//! `mounting_the_proc_of_this_pid_namespace`,
//! `pid_namespace_controls_that_ran_elsewhere` (whose `_tests` file follows it),
//! `signal_disposition_of_the_process`,
//! `run_progress` (which declares `run_progress_look_figures`,
//! `run_progress_ending`,
//! `run_progress_judge`,
//! `run_progress_readers`,
//! `run_progress_one_look` and
//! `run_progress_watchdog`, and whose `_tests` file follows it),
//! `test_process_owner`,
//! `child_test_process`,
//! `a_child_that_reports_itself`,
//! `a_task_of_a_number_the_control_asks_for`,
//! `root_namespace_test_support`,
//! `a_writer_a_nested_namespace_gives_its_number` (whose `_tests` file follows it),
//! `descriptor_limit_child_test_support`,
//! `file_size_limit_child_test_support`,
//! `fixture_executable`,
//! `fixture_root_taking_any_name`,
//! `fixture_support_shared_by_both_test_targets`,
//! `no_threads_child_test_support` (whose `_tests` file follows it),
//! `umask_child_test_support`,
//! `test_alive`,
//! `disposable_test_folders`,
//! `helper_process_test_support`,
//! `strace_the_controls_run_under` (whose `_tests` file follows it),
//! `text_without_the_paths_a_fixture_chose` (whose `_tests` file follows it),
//! `the_bounds_a_controls_wait_gives_up_under`,
//! `ticker_beside_a_wait`,
//! and `a_printed_command_and_its_words` (whose `_tests` file follows it).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export * from './file'` per file above, in that order.
//! ```

/// How many words one argument vector may hold, and the helpers a control proves it with.
pub mod argument_limit;

/// The ending of every process in a helper's group, so nothing outlives the test that started it.
#[cfg(unix)]
pub mod child_ended_with_its_whole_group;

/// Whether two names reach one file, and how a fixture writes one under a new inode.
#[cfg(unix)]
pub mod fixture_inode;

/// The one way a control copies a fixture's repository, entry by entry.
#[cfg(unix)]
pub mod fixture_repository_copy;

/// Mounting the procfs of the PID namespace a control made for itself.
#[cfg(target_os = "linux")]
pub mod mounting_the_proc_of_this_pid_namespace;

/// The controls that ran in a namespace and are read from outside it,
/// and the helper a control asks for their endings with.
#[cfg(target_os = "linux")]
pub mod pid_namespace_controls_that_ran_elsewhere;

/// The watchdog, the look a control takes now, and the judgment they share.
pub mod run_progress;

/// The owner every helper process is started under, so it dies with the test thread and this process.
pub mod test_process_owner;

/// The one place a child of the test binary is started, waited for with a deadline and checked.
pub mod child_test_process;

/// The shape of a control whose child reports one line and then waits to be ended.
pub mod a_child_that_reports_itself;

/// The one call that asks the kernel for the number a new task is given, and the task that holds it.
#[cfg(target_os = "linux")]
pub mod a_task_of_a_number_the_control_asks_for;

/// The user namespace a control needs when the files it judges must be root's.
#[cfg(target_os = "linux")]
pub mod root_namespace_test_support;

/// The writer a nested PID namespace gives a number this process's table answers for nothing.
#[cfg(target_os = "linux")]
pub mod a_writer_a_nested_namespace_gives_its_number;

/// The file-descriptor ceiling a child is held under, and the controls that read its refusal.
#[cfg(target_os = "linux")]
pub mod descriptor_limit_child_test_support;

/// Running a child under a file-size limit.
#[cfg(unix)]
pub mod file_size_limit_child_test_support;

/// The one writer of executable fixture files.
#[cfg(unix)]
pub mod fixture_executable;

/// The fixture root a control takes any name in, and the namespace it is taken in.
#[cfg(target_os = "linux")]
pub mod fixture_root_taking_any_name;

/// The fixture lifecycle both test targets of a program run on.
pub mod fixture_support_shared_by_both_test_targets;

/// Running a test body where no thread can start, and starting threads again after it.
#[cfg(target_os = "linux")]
pub mod no_threads_child_test_support;

/// Running a test body under a chosen umask.
#[cfg(target_os = "linux")]
pub mod umask_child_test_support;

/// Whether a test process still runs inside one fixture's folder, and the ending of those that do.
#[cfg(unix)]
pub mod test_alive;

/// The folder of one test, its removal when the test ends, and the watchdog the first fixture arms.
pub mod disposable_test_folders;

/// The one shape for a control that runs in a process of its own, with a verdict file.
pub mod helper_process_test_support;

/// The rule that turns a missing tracer from a skipped control into a failed one.
pub mod strace_the_controls_run_under;

/// A page of text with the paths the run chose taken out. Its `_tests` file follows it.
pub mod text_without_the_paths_a_fixture_chose;

/// The bounds a control's wait and its timed step give up under.
pub mod the_bounds_a_controls_wait_gives_up_under;

/// A future awaited on a current-thread runtime beside a task that counts every millisecond.
pub mod ticker_beside_a_wait;

/// The parser a control reads a printed command with. Its `_tests` file follows it.
pub mod a_printed_command_and_its_words;
