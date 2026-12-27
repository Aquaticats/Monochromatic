//! What:
//!  The installed ZED history event's name in a guest control's folder,
//!  and the words every other root mode is reached through.
//! Why:
//!  The release holds one executable,
//!  and a root mode is reached either by the installed name,
//!  for ZED's no-argument sweep,
//!  or by the words,
//!  which select a mode on any file
//!  (`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`;
//!  `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`,
//!  choice 1).
//!  A guest control that spelled the name into its own command line would copy the rule into every arm,
//!  so the link is made here once and each arm names it.
//!  The name and the words are read from the library's constants,
//!  which the source guards pin,
//!  so a control cannot name a spelling the dispatch does not accept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const link = installedName(); spawnSync(link, []); // the sweep
//! spawnSync(link, [...rootModeWords(), 'start-probe']);
//! ```

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::{
    ROOT_GROUP_WORD,
    ZEDLET_START_NAME,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

/// What:
///  The installed name's link to the built wrapper,
///  made fresh for this start.
/// Why:
///  The name is the whole last path component and nothing else,
///  so a link under the fixture root answers exactly as the installed file does,
///  on this host and inside a guest,
///  and a control never needs root's own install folder to exist.
///  Each caller names its own folder,
///  so two arms of one test never share a link and a target,
///  and the link is removed and made again so a re-run starts from nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const link = installedName('sweep');
/// ```
pub fn installed_name(what: &str) -> PathBuf {
    return installed_name_for(
        what,
        std::path::Path::new(crate::support_program_names_and_time_bound::built_wrapper()),
    );
}

/// The recovery guest can use the released executable after the test build creates an interruption.
pub(crate) fn installed_name_for(
    what: &str,
    program: &std::path::Path,
) -> PathBuf {
    let folder: PathBuf = crate::support_fixture_directories::fixture_root()
        .join("installed-name")
        .join(what);
    std::fs::create_dir_all(folder.as_path()).expect("the installed name's folder");
    let link: PathBuf = folder.join(ZEDLET_START_NAME);
    let _removed: std::io::Result<()> = std::fs::remove_file(link.as_path());
    std::os::unix::fs::symlink(program, link.as_path()).expect("the installed name's link");
    return link;
}


/// What:
///  The path the product installs the root half at,
///  which the `zed` profile's local rules allow to execute.
/// Why:
///  A process started under `zed` may execute the handler only at this path,
///  so every guest control that starts
///  the handler puts it here first (or checks the product already did) and starts it through `aa-exec`.
pub const INSTALLED_ROOT_HALF: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// Put `program` at [`INSTALLED_ROOT_HALF`] and answer that path.
/// A test that runs the wrapper's root modes under the `zed` profile calls this before starting them.
pub fn install_root_half(program: &Path) -> PathBuf {
    let link: PathBuf = PathBuf::from(INSTALLED_ROOT_HALF);
    let folder: &Path = link.parent().expect("the installed root half has a folder");
    std::fs::create_dir_all(folder).expect("the installed root half's folder");
    let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
    std::os::unix::fs::symlink(program, link.as_path()).expect("the installed root half's link");
    return link;
}

/// The command that starts the root half at `program` under the `zed` profile when the guest loaded it in enforce mode.
/// The handler runs at [`INSTALLED_ROOT_HALF`] because the profile's local rules allow executing it there.
pub fn handler_command(program: &Path) -> Command {
    if crate::zfs_zed_profile_is_enforced() {
        let installed: PathBuf = install_root_half(program);
        let mut command: Command = Command::new("aa-exec");
        command.args(["--profile", "zed", "--"]).arg(installed);
        return command;
    }
    return Command::new(program);
}

/// The shell words that start the root half at `program`,
/// for a test that builds a shell loop around it.
pub fn handler_words(program: &Path) -> Vec<String> {
    if crate::zfs_zed_profile_is_enforced() {
        let installed: PathBuf = install_root_half(program);
        return vec![
            String::from("aa-exec"),
            String::from("--profile"),
            String::from("zed"),
            String::from("--"),
            installed.display().to_string(),
        ];
    }
    return vec![program.display().to_string()];
}

/// The command that starts the root half already standing at [`INSTALLED_ROOT_HALF`] under the `zed` profile.
/// Controls whose own fixture puts the file there (the add suite's installed link,
/// or an old-root stand-in) use this.
pub fn installed_handler_command() -> Command {
    if crate::zfs_zed_profile_is_enforced() {
        let mut command: Command = Command::new("aa-exec");
        command.args(["--profile", "zed", "--", INSTALLED_ROOT_HALF]);
        return command;
    }
    return Command::new(INSTALLED_ROOT_HALF);
}

/// The words a unit,
/// an adoption and a person spell before a mode word.
pub fn root_mode_words() -> [&'static str; 2] {
    return [COMMAND_WORD.current, ROOT_GROUP_WORD];
}
