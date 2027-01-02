//! What:
//!  The built wrapper started the way a person's shell starts it.
//! Why:
//!  Every arm's subject is the command a person meets,
//!  so the words are the person's,
//!  the program is the one the driver built,
//!  and the environment names no session bus and no runtime directory of this account's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = arm.wrapperGit(['worktree', 'remove', shown(slot)]);
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// How long one wrapper command of these arms may take before the wait ends it:
/// the supervisor's own wall-clock backstop,
/// the value `TIME_BOUND_SECONDS` states
/// (`binary_supervisor_limits.rs`),
/// which only a command that is both not idle and not burning the processor reaches.
const COMMAND_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

impl Arm {
    /// What:
    ///  The `git` a person types,
    ///  which is this arm's link to the built wrapper,
    ///  with the three folders a person's shell keeps it in made.
    /// Why:
    ///  The arm's subject is the command a person meets,
    ///  and a person types `git`:
    ///  the link is what makes the built wrapper that word,
    ///  rather than a path no shell resolves.
    ///  Its home and its runtime directory are the arm's own,
    ///  so no command of the arm reads or writes this account's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const link = arm.theGitAPersonTypes();   // <root>/bin/git
    /// ```
    pub(super) fn the_git_a_person_types(&self) -> PathBuf {
        let bin: PathBuf = self.root.join("bin");
        std::fs::create_dir_all(bin.as_path()).expect("the wrapper's bin folder");
        let home: PathBuf = self.root.join("home");
        std::fs::create_dir_all(home.as_path()).expect("the wrapper's home folder");
        let runtime: PathBuf = self.root.join("runtime");
        std::fs::create_dir_all(runtime.as_path()).expect("the wrapper's runtime folder");
        let link: PathBuf = bin.join("git");
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        std::os::unix::fs::symlink(
            crate::support_program_names_and_time_bound::built_wrapper(),
            link.as_path(),
        )
        .expect("the wrapper's git link");
        return link;
    }

    /// What:
    ///  Every word of the environment a person's shell gives the wrapper.
    /// Why:
    ///  One arm starts the wrapper itself,
    ///  and another hands the same words to a shell that starts it,
    ///  and the two have to be the same environment,
    ///  or the second arm would measure a program no person runs.
    ///  `PATH` names the arm's own `bin` folder first,
    ///  so the wrapper's own calls to `git` reach the link as a person's do.
    ///  No session bus and no runtime directory of this account's is named,
    ///  which is the rule every command of these arms keeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const environment = arm.thePersonsEnvironment();   // [['PATH', …], ['HOME', …], …]
    /// ```
    pub(super) fn the_persons_environment(&self) -> Vec<(String, String)> {
        let bin: PathBuf = self.root.join("bin");
        let home: PathBuf = self.root.join("home");
        let runtime: PathBuf = self.root.join("runtime");
        return vec![
            (
                String::from("PATH"),
                format!("{}:{}", bin.display(), self.search_path()),
            ),
            (String::from("HOME"), home.display().to_string()),
            (
                String::from("XDG_RUNTIME_DIR"),
                runtime.display().to_string(),
            ),
            (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
            (
                String::from("GIT_CONFIG_GLOBAL"),
                String::from(crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG),
            ),
            (String::from("GIT_AUTHOR_NAME"), String::from("Fixture")),
            (
                String::from("GIT_AUTHOR_EMAIL"),
                String::from("fixture@example.invalid"),
            ),
            (String::from("GIT_COMMITTER_NAME"), String::from("Fixture")),
            (
                String::from("GIT_COMMITTER_EMAIL"),
                String::from("fixture@example.invalid"),
            ),
        ];
    }

    /// What:
    ///  One command of a person's,
    ///  in one folder of the arm's choosing,
    ///  with that environment and no other.
    /// Why:
    ///  The folder is what an arm's scene is made of:
    ///  a command whose working directory is outside the clone and one whose
    ///  working directory is the clone are two different scenes,
    ///  and a shell standing in the clone has to start the wrapper from the
    ///  clone for the removal to meet it as its own session leader.
    ///  `env_clear` is what keeps this account's session bus out of the command,
    ///  and its runtime directory with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const started = arm.aCommandOfThePersons(slot, '/usr/bin/setsid').spawn();
    /// ```
    pub(super) fn a_command_of_the_persons(
        &self,
        cwd: &Path,
        program: &Path,
    ) -> Command {
        let mut command: Command = Command::new(program);
        command.current_dir(cwd).env_clear();
        for (name, value) in self.the_persons_environment() {
            command.env(name, value);
        }
        return command;
    }

    /// What:
    ///  Run one Git command through the built wrapper,
    ///  the way a person's shell starts it.
    /// Why:
    ///  The arm's subject is the command a person meets,
    ///  so the words are the person's,
    ///  and the wrapper is the program the driver built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.wrapperGit(['worktree', 'remove', shown(slot)]);
    /// ```
    pub(super) fn wrapper_git(
        &self,
        arguments: &[&str],
    ) -> Output {
        let link: PathBuf = self.the_git_a_person_types();
        let mut command: Command =
            self.a_command_of_the_persons(self.checkout.as_path(), link.as_path());
        command.args(arguments);
        command.env("MONOCHROMATIC_VERBOSE", "true");
        // What: `output_of_within_bound` runs the wrapper under `COMMAND_CEILING`.
        // Why:  a wrapper that never answers fails this arm by name instead of holding the suite.
        return output_of_within_bound(&mut command, COMMAND_CEILING).unwrap_or_else(|error| {
            panic!("the wrapper `git {arguments:?}` could not start: {error}")
        });
    }

    /// The wrapper's standard output and error,
    /// joined.
    pub(super) fn said(output: &Output) -> String {
        return format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }
}
