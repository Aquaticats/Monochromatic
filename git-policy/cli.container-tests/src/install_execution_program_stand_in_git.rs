//! What:
//!  The git stand-in of `install_execution_program_stand_in`.
//! Why:
//!  The install fixture answers version queries with the wrapper line and
//!  forwards every other command to the real Git after its own stand-in folder,
//!  without a shell or Node program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const standInGit of stand-in-install-programs-for-tests.ts
//! ```

/// Import the fixture's stand-in helpers:
/// the exit status,
/// the lock record text and the call recorder the stand-in shares with its siblings.
use super::{
    exit_with_status,
    lock_record_text,
    record_call,
};
/// Import the Unix permission extension the stand-in uses to tell an executable `git` in `PATH` from other entries.
use std::os::unix::fs::PermissionsExt;
/// Import the owned path type:
/// the real Git found on `PATH` is handed back as a path the caller keeps.
use std::path::PathBuf;
/// Import the command and exit-code types:
/// forwarded commands are started through `Command` and the stand-in ends with `ExitCode`.
use std::process::{
    Command,
    ExitCode,
};

/// What:
///  `find_real_git` finds the first executable `git` on `PATH` outside the stand-in's own symlink.
/// Why:
///  The stand-in forwards non-version commands to the real Git after itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const real = (process.env.PATH ?? '').split(':').map((entry) => path.join(entry, 'git')).find(...);
/// ```
fn find_real_git() -> Option<PathBuf> {
    // `own_executable` is the canonical binary behind every stand-in symlink.
    let own_executable =
        std::fs::canonicalize(std::env::current_exe().expect("the stand-in path is known")).ok();
    // `path_text` is the fixture `PATH`.
    let path_text = std::env::var("PATH").unwrap_or_default();
    // `for` walks each search directory in `PATH` order.
    for entry in path_text.split(':') {
        if entry.is_empty() {
            continue;
        }
        // `directory` is one search folder.
        let directory = PathBuf::from(entry);
        // `candidate` is the git program in this folder.
        let candidate = directory.join("git");
        // `canonical` resolves a stand-in symlink to the helper binary itself.
        let canonical = std::fs::canonicalize(candidate.as_path()).ok();
        if canonical.is_some() && canonical == own_executable {
            continue;
        }
        // `metadata` checks that the candidate is a regular executable file.
        let metadata = match std::fs::metadata(candidate.as_path()) {
            Ok(value) => value,
            Err(_error) => {
                continue;
            }
        };
        if metadata.is_file() && metadata.permissions().mode() & 0o111 != 0 {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
///  `run_git_stand_in` answers version queries and forwards every other call to the real Git.
/// Why:
///  The fixture commit,
///  diff and common-directory queries stay real while the wrapper version line is scripted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInGit = `...`;
/// ```
pub(super) fn run_git_stand_in(args: &[String]) -> ExitCode {
    // `call` records the git invocation in the fixture.
    record_call("git.jsonl", args);
    // `version` is the release the installed wrapper reports.
    let version = std::env::var("INSTALL_EXECUTION_STAND_IN_VERSION").unwrap_or_default();
    // `includes_version` checks for the `--version` argument.
    let includes_version = args
        .iter()
        .any(|argument| return argument.as_str() == "--version");
    if includes_version {
        if args
            .iter()
            .any(|argument| return argument.as_str() == "zfs-root")
        {
            if std::env::var("INSTALL_EXECUTION_STAND_IN_WITHOUT_ROOT_MODES").as_deref() == Ok("1")
            {
                println!("git version 2.56.0");
                return ExitCode::SUCCESS;
            }
            println!("monochromatic-git-policy-cli zfs-root {version}");
            return ExitCode::SUCCESS;
        }
        let concurrent_lock =
            std::env::var("INSTALL_EXECUTION_STAND_IN_CONCURRENT_LOCK_VERSION").unwrap_or_default();
        if !concurrent_lock.is_empty() {
            write_lock(lock_record_text(concurrent_lock.as_str()).as_str());
        }
        if std::env::var("INSTALL_EXECUTION_STAND_IN_CONCURRENT_COMMIT").as_deref() == Ok("1") {
            // `found_git` is the plain git after the stand-in directory.
            let found_git = find_real_git();
            let Some(real_git) = found_git else {
                eprintln!("the stand-in git found no git after its own directory");
                return ExitCode::from(127);
            };
            let message =
                format!("--message=chore(toolchain): monochromatic-git-policy-cli {version}");
            // `status` runs the real commit with inherited streams.
            let status = Command::new(real_git.as_path())
                .args(["commit", message.as_str(), "--", "chromapm.lock.json"])
                .status()
                .expect("the real git starts");
            if !status.success() {
                return exit_with_status(status);
            }
        }
        println!("git version 2.56.0");
        let notice =
            format!("monochromatic-git-policy-cli {version}, shadowing git at /usr/bin/git");
        if std::env::var("INSTALL_EXECUTION_STAND_IN_VERSION_NOTICE_STREAM").as_deref()
            == Ok("stdout")
        {
            println!("{notice}");
        } else {
            eprintln!("{notice}");
        }
        return ExitCode::SUCCESS;
    }
    let Some(real_git) = find_real_git() else {
        eprintln!("the stand-in git found no git after its own directory");
        return ExitCode::from(127);
    };
    // `status` forwards the call to the real Git with inherited streams.
    let status = Command::new(real_git.as_path())
        .args(args)
        .status()
        .expect("the real git starts");
    return exit_with_status(status);
}

/// What:
///  `write_lock` writes the concurrent lock record into the current checkout.
/// Why:
///  The captured stand-in writes another process's lock while the install runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(path.join(process.cwd(), 'chromapm.lock.json'), record);
/// ```
fn write_lock(record: &str) {
    // `path` is the checkout lockfile inside the stand-in's working directory.
    let path = std::env::current_dir()
        .expect("the stand-in git has a working directory")
        .join("chromapm.lock.json");
    // `write` stores the concurrent lock text.
    std::fs::write(path, record).expect("the concurrent lock write is written");
}
