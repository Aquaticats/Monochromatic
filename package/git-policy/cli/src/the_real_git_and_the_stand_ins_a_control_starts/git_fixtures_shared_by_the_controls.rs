//! What:
//!  Disposable directories and real-Git fixtures shared by unit tests.
//! Why:
//!  Every test that touches the filesystem or a repository owns a fresh directory
//!      under the temporary directory and never reads the real home or global Git configuration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await mkdtemp(join(tmpdir(), 'native-')); await git(root, ['init']);
//! ```

/// Native string,
///  path and process types used by the fixtures.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// The real Git 2.56.0 executable installed in the verification image.
pub(crate) const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  `FIXTURE_GLOBAL_CONFIG` is the path of the global configuration file every fixture Git reads.
///  `env!("CARGO_MANIFEST_DIR")` is this package's folder,
///  read while the test is built,
///  and `concat!` joins it to the file's place into one constant `&str`
///  (siblings:
///  `String` and `PathBuf`,
///  which are built while the program runs).
/// Why:
///  Every environment a fixture hands to Git names it as `GIT_CONFIG_GLOBAL`,
///  so the settings a fixture's Git runs under stand in one file,
///  and a constant goes into each of those lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_GLOBAL_CONFIG = join(import.meta.dirname, 'the_global_git_configuration_of_every_fixture.gitconfig');
/// ```
pub(crate) const FIXTURE_GLOBAL_CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig"
);

/// What:
///  Shows each notice to a buffer and answers the words it wrote,
/// as a command's standard error would have received them without the newline the show adds.
/// Why:
///   A record goes only once its words are written out,
/// so a control reads them through the step the person's terminal receives them by,
/// and a record whose words could not be written stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notices.map((notice) => { const out = []; notice.show(out); return out.join('').replace(/\n$/, '') })
/// ```
pub(crate) fn shown_notices(
    notices: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice>
) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for notice in notices {
        let mut written: Vec<u8> = Vec::new();
        notice.show(&mut written).expect("a buffer takes the words");
        let text: String = String::from_utf8(written).expect("the words are UTF-8");
        texts.push(text.strip_suffix('\n').map(str::to_owned).unwrap_or(text));
    }
    return texts;
}

/// What:
///  The two repositories a fixture can be given:
///  one a Git whose configuration is exactly a person's makes,
///  and one made with Git's automatic maintenance off.
/// Why:
///  A control that must see every name below a fixture's Git directory
///  must not meet the maintenance run that a commit starts
///  (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`),
///  and a control whose subject is what such a run does asks for it itself.
#[path = "fixture_repository_makers.rs"]
pub(crate) mod fixture_repository_makers;

/// The one writer of executable fixture files,
/// shared with the binary-level controls.
#[cfg(unix)]
#[path = "fixture_git_commands.rs"]
pub(crate) mod fixture_git_commands;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;

/// The sinks a control reads a notice from,
/// in a file of their own.
#[path = "../waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/fixture_notice_sinks.rs"]
pub(crate) mod fixture_notice_sinks;

/// The variables that isolate a fixture's Git children and name its cache place.
use crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_environment_naming_a_cache_place::*;

/// The library's own fixture root,
/// named here so this file's bodies call it once.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::{
    fixture_root as the_librarys_fixture_root,
};

/// What:
///  A transaction Git context running the real fixture Git with the isolating overlay.
/// Why:
///   Recovery and landing tests start Git through the production runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { gitPath: '/usr/bin/git', overlay: isolatedOverlay(), globalPrefix: [] };
/// ```
pub(crate) fn git_context()
-> crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext{
    return crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext {
        real_git: PathBuf::from(REAL_GIT),
        overlay: isolated_overlay(),
        global_prefix: Vec::new(),
        // The fixture contexts name no repository, so the input files of their commands are made in the scratch
        // directory beside the fixtures, under the target directory and never in the system temporary directory.
        common_dir: Some(fixture_root()),
        step_record: CurrentStepRecord::nothing(),
    };
}

/// What:
///  An environment whose home is a directory beside the fixtures,
///  where the per-user scratch directory of a child runner is made.
/// Why:
///   Runners that take an environment make their output files under its home,
///  so tests give them one under the target directory and never the real home or the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { HOME: join(fixtureRoot(), 'scratch-home') };
/// ```
pub(crate) fn scratch_environment() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    return vec![(
        std::ffi::OsString::from("HOME"),
        fixture_root().join("scratch-home").into_os_string(),
    )];
}

/// What:
///  Real Git's standard output with one trailing newline removed,
///  as text.
/// Why:
///   Tests compare object IDs and ref values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(directory, args).stdout.toString().trimEnd()
/// ```
pub(crate) fn git_text<S: AsRef<OsStr>>(
    directory: &Path,
    arguments: &[S],
) -> String {
    let output: Output = git(directory, arguments);
    let text: String = String::from_utf8(output.stdout).expect("UTF-8 Git output");
    return String::from(text.strip_suffix('\n').unwrap_or(text.as_str()));
}

/// The lines without their additive `hint` fields,
/// which the incumbent's shape does not have.
pub(crate) fn strip_hint_fields(text: &str) -> String {
    let marker: &str = ",\"hint\":\"";
    let mut rest: String = text.to_owned();
    while let Some(start) = rest.find(marker) {
        let bytes: &[u8] = rest.as_bytes();
        let mut end: usize = start + marker.len();
        while bytes[end] != b'"' {
            end += if bytes[end] == b'\\' { 2 } else { 1 };
        }
        rest = format!("{}{}", &rest[..start], &rest[end + 1..]);
    }
    return rest;
}

/// Controls for the fixture helpers above.
#[path = "git_fixtures_shared_by_the_controls_tests.rs"]
mod tests;

/// The controls of the Cargo lock a repair's clean displaces and restores,
/// which make their fixtures through this file's wrapper,
/// so they stand here and not in the library that owns them.
#[cfg(test)]
#[path = "the_cargo_lock_a_clean_displaces_tests.rs"]
pub(crate) mod the_cargo_lock_a_clean_displaces_tests;

/// The controls of the Cargo repair of a new worktree's workspaces.
#[cfg(test)]
#[path = "the_cargo_repair_of_a_worktree_tests.rs"]
pub(crate) mod the_cargo_repair_of_a_worktree_tests;

/// The controls of the one tool a repair runs.
#[cfg(test)]
#[path = "the_tool_a_repair_runs_tests.rs"]
pub(crate) mod the_tool_a_repair_runs_tests;

/// The controls of a tree clone a repair makes.
#[cfg(test)]
#[path = "a_tree_clone_of_a_repair_tests.rs"]
pub(crate) mod a_tree_clone_of_a_repair_tests;

/// The controls of what a worktree's own inside means.
#[cfg(test)]
#[path = "a_paths_own_inside_tests.rs"]
pub(crate) mod a_paths_own_inside_tests;

/// What:
///  This run's own fixture root,
///  the per-process folder every control's fixtures stand in.
/// Why:
///  The library that makes the folder names no part of this program,
///  so the statements this run makes are handed to it here,
///  once,
///  before it is asked anything
///  (`crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureRoot(): string { theRunStatesThis(); return theLibrary.fixtureRoot(); }
/// ```
pub(crate) fn fixture_root() -> std::path::PathBuf {
    crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run::the_run_states_this();
    return the_librarys_fixture_root();
}

/// What:
///  One empty fixture folder for this test,
///  made after this run's statements are handed to the library.
/// Why:
///  Every test of this crate makes its fixtures through this file,
///  and the library names no part of this program,
///  so this is where the run states what it was given
///  (`crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixture(name: string): string { theRunStatesThis(); return theLibrary.fixture(name); }
/// ```
pub(crate) fn fixture(name: &str) -> std::path::PathBuf {
    crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(name);
}

/// What:
///  One path under a folder this test run makes,
///  standing in for a home directory named by the control.
/// Why:
///  A control's input text names a home and its files,
///  and that path must be a disposable folder the run makes,
///  never the real home;
///  every control naming the same home gets the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlHome(name: string, rest: string): string { ... }
/// ```
pub(crate) fn control_home(
    name: &str,
    rest: &str,
) -> &'static str {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let root: &PathBuf = ROOT.get_or_init(|| {
        let made: PathBuf = fixture_root().join("control-homes");
        std::fs::create_dir_all(made.as_path()).expect("the control homes folder is made");
        return made;
    });
    let path: PathBuf = if rest.is_empty() {
        root.join(name)
    } else {
        root.join(name).join(rest)
    };
    let text: String = path.to_string_lossy().into_owned();
    return Box::leak(text.into_boxed_str());
}

/// What:
///  A named home directory for a control's constant path,
///  whose text is built on first use from the run's disposable fixture root.
/// Why:
///  A test may name a path in a `const` and in a format string,
///  and that path must not be `/home` text in the source;
///  this type dereferences to the path's text and formats as that text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlHome = { readonly text: () => string };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct ControlHome {
    home: &'static str,
    rest: &'static str,
}

impl ControlHome {
    /// What:
    ///  Names a home directory and the path below it.
    /// Why:
    ///  a `const` cannot call the fixture library,
    ///  so it stores the two names and reads the path later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const controlHome = { name: 'user', rest: 'Monochromatic' };
    /// ```
    pub(crate) const fn named(
        home: &'static str,
        rest: &'static str,
    ) -> Self {
        return Self {
            home,
            rest,
        };
    }

    /// What:
    ///  The path's whole text,
    ///  under the run's disposable fixture root.
    /// Why:
    ///  every use of one control constant must see the same path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const text = () => controlHomeText(this.home, this.rest);
    /// ```
    pub(crate) fn text(&self) -> &'static str {
        return control_home(self.home, self.rest);
    }
}

impl std::fmt::Display for ControlHome {
    /// What:
    ///  Writes the path's text into a formatter.
    /// Why:
    ///  a control's format string names its constant as `{NAME}`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.text());
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.text());
    }
}

impl std::fmt::Debug for ControlHome {
    /// What:
    ///  Writes the path's text in quoted debug form.
    /// Why:
    ///  a control's expected journal field quotes a path with a space in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(JSON.stringify(this.text()));
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return std::fmt::Debug::fmt(self.text(), formatter);
    }
}

impl PartialEq<&ControlHome> for str {
    /// What:
    ///  Compares this text with a control's path.
    /// Why:
    ///  a control asserts a parsed string equals its named path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this === other.text();
    /// ```
    fn eq(
        &self,
        other: &&ControlHome,
    ) -> bool {
        return self == other.text();
    }
}

impl PartialEq<&ControlHome> for String {
    /// What:
    ///  Compares an owned string with a control's path.
    /// Why:
    ///  a control asserts a read field equals its named path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this === other.text();
    /// ```
    fn eq(
        &self,
        other: &&ControlHome,
    ) -> bool {
        return self.as_str() == other.text();
    }
}

impl std::ops::Deref for ControlHome {
    /// What:
    ///  The text a borrowed path reads as.
    /// Why:
    ///  a function taking `&str` accepts `&CHECKOUT` by dereference.
    type Target = str;

    /// What:
    ///  Borrows the path's text.
    /// Why:
    ///  callers that expect `&str` read the path without a conversion call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.text();
    /// ```
    fn deref(&self) -> &str {
        return self.text();
    }
}

impl AsRef<str> for ControlHome {
    /// What:
    ///  Borrows the path's text as a string slice.
    /// Why:
    ///  a generic reader of paths or text can take the constant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.text();
    /// ```
    fn as_ref(&self) -> &str {
        return self.text();
    }
}

impl AsRef<std::path::Path> for ControlHome {
    /// What:
    ///  Borrows the path's text as a filesystem path.
    /// Why:
    ///  a function taking `AsRef<Path>` accepts the constant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Path.parse(this.text());
    /// ```
    fn as_ref(&self) -> &std::path::Path {
        return std::path::Path::new(self.text());
    }
}

impl AsRef<std::ffi::OsStr> for ControlHome {
    /// What:
    ///  Borrows the path's text as an operating-system string.
    /// Why:
    ///  `Path::new` asks its argument for this conversion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.text();
    /// ```
    fn as_ref(&self) -> &std::ffi::OsStr {
        return std::ffi::OsStr::new(self.text());
    }
}

impl From<&ControlHome> for String {
    /// What:
    ///  Builds an owned string holding the path's text.
    /// Why:
    ///  `String::from(CHECKOUT)` keeps a value the caller may own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return String(this.text());
    /// ```
    fn from(home: &ControlHome) -> Self {
        return String::from(home.text());
    }
}

/// What:
///  One empty fixture folder under a prefix of the caller's,
///  made after this run's statements are handed to the library.
/// Why:
///  Same reason as `fixture` above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureWithPrefix(prefix: string, name: string): string { theRunStatesThis(); return theLibrary.fixtureWithPrefix(prefix, name); }
/// ```
pub(crate) fn fixture_with_prefix(
    prefix: &str,
    name: &str,
) -> std::path::PathBuf {
    crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture_with_prefix(prefix, name);
}

/// Run one check in a separate process with this run's fixture settings.
pub(crate) fn in_a_helper(
    variable: &str,
    fixture_name: &str,
    exact_test: &str,
) -> Vec<String> {
    return in_a_helper_then(variable, fixture_name, exact_test, |_root, _helper| {});
}

/// Pass the Git test settings before the library chooses a directory for the helper.
/// A first read without these settings would keep the default mount for the entire process.
pub(crate) fn in_a_helper_then(
    variable: &str,
    fixture_name: &str,
    exact_test: &str,
    before: impl FnOnce(&std::path::Path, &mut std::process::Child),
) -> Vec<String> {
    crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::helper_process_test_support::in_a_helper_then(
        variable,
        fixture_name,
        exact_test,
        before,
    );
}
