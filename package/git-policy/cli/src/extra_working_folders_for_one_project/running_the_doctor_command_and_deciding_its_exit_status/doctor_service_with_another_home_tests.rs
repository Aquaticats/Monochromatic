//! What:
//!  Controls for the doctor's lines about a running commit service of this repository with another home.
//! Why:
//!  The service that a test with an empty home started outlives the test,
//!  and a person reads its process number from `doctor`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(linesWith(fakeProc, ownHome, gitDir, gitDir)).toContain('process 4242');
//! ```

use super::lines_with;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A fake process table under a fixture folder.
/// Why:
///  A control proves the lines without a service of its own on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const procRoot = fixture('doctor-another-home-proc');
/// ```
fn proc_table(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name).join("proc");
    std::fs::create_dir_all(root.as_path()).expect("the process table");
    return root;
}

/// What:
///  One process entry in a fake process table.
/// Why:
///  The reader asks the entry's owner,
///  its command line and its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeProcess(procRoot, 4242, ['git', 'monochromatic-git-policy-cli', 'service', 'run', '--instance', instance], 'HOME=/other');
/// ```
fn write_process(
    proc_root: &Path,
    pid: u32,
    words: &[&str],
    home: Option<&str>,
) {
    let folder: PathBuf = proc_root.join(pid.to_string());
    std::fs::create_dir_all(folder.as_path()).expect("a process folder");
    let mut cmdline: Vec<u8> = Vec::new();
    for word in words {
        cmdline.extend_from_slice(word.as_bytes());
        cmdline.push(0);
    }
    std::fs::write(folder.join("cmdline"), cmdline.as_slice()).expect("a command line");
    let mut environ: Vec<u8> = b"PATH=/usr/bin:/bin\0".to_vec();
    if let Some(home) = home {
        environ.extend_from_slice(format!("HOME={home}\0").as_bytes());
    }
    std::fs::write(folder.join("environ"), environ.as_slice()).expect("an environment");
}

/// What:
///  A fixture repository whose Git directory names a worktree's instance.
/// Why:
///  Only a service of this repository is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = fixture('doctor-another-home-repo'); mkdirSync(join(repo, '.git'), { recursive: true });
/// ```
fn repository(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    std::fs::create_dir_all(root.join(".git").as_path()).expect("the Git directory");
    return root;
}

/// What:
///  The words a commit service of `instance` was started with.
/// Why:
///  The reader matches the service mode words and the `--instance` option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceWords = (instance) => ['monochromatic-git-policy-cli', 'monochromatic-git-policy-cli', 'service', 'run', '--instance', instance];
/// ```
fn service_words(instance: &str) -> Vec<&str> {
    return vec![
        "monochromatic-git-policy-cli",
        "monochromatic-git-policy-cli",
        "service",
        "run",
        "--instance",
        instance,
    ];
}

/// What:
///  A service of this repository with another HOME is named with its process number.
/// Why:
///  A person reads which process took the throwaway home and can end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesWith(procRoot, home, gitDir, gitDir)).toContain('process 4242');
/// ```
#[test]
fn a_service_with_another_home_is_named() {
    let proc_root: PathBuf = proc_table("doctor-another-home-named");
    let repository_root: PathBuf = repository("doctor-another-home-named-repo");
    let git_dir: PathBuf = repository_root.join(".git");
    let instance: String = instance_of(git_dir.as_path());
    let own_home: PathBuf = PathBuf::from("/home/someone");
    let other_home: &str = "/home/someone/temp/agent/abc123";
    write_process(
        proc_root.as_path(),
        4242,
        service_words(instance.as_str()).as_slice(),
        Some(other_home),
    );
    let lines: String = lines_with(
        proc_root.as_path(),
        Some(own_home.as_path()),
        git_dir.as_path(),
        git_dir.as_path(),
    );
    assert!(lines.contains("process 4242"), "{lines}");
    assert!(lines.contains(instance.as_str()), "{lines}");
    assert!(lines.contains(other_home), "{lines}");
    assert!(lines.contains("kill 4242"), "{lines}");
}

/// What:
///  A service of this repository whose HOME is this command's home is not named.
/// Why:
///  The account's own service is the ordinary one and needs no line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesWith(procRoot, home, gitDir, gitDir)).toBe('');
/// ```
#[test]
fn a_service_with_this_commands_home_is_not_named() {
    let proc_root: PathBuf = proc_table("doctor-another-home-same");
    let repository_root: PathBuf = repository("doctor-another-home-same-repo");
    let git_dir: PathBuf = repository_root.join(".git");
    let instance: String = instance_of(git_dir.as_path());
    let own_home: &str = "/home/someone";
    write_process(
        proc_root.as_path(),
        4243,
        service_words(instance.as_str()).as_slice(),
        Some(own_home),
    );
    let lines: String = lines_with(
        proc_root.as_path(),
        Some(Path::new(own_home)),
        git_dir.as_path(),
        git_dir.as_path(),
    );
    assert_eq!(lines, "");
}

/// What:
///  A service of another repository is not named.
/// Why:
///  `doctor` reports only this repository's services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesWith(procRoot, home, gitDir, gitDir)).toBe('');
/// ```
#[test]
fn a_service_of_another_repository_is_not_named() {
    let proc_root: PathBuf = proc_table("doctor-another-home-other");
    let repository_root: PathBuf = repository("doctor-another-home-other-repo");
    let git_dir: PathBuf = repository_root.join(".git");
    let other_repository: PathBuf = repository("doctor-another-home-other-repo-two");
    let other_instance: String = instance_of(other_repository.join(".git").as_path());
    let own_home: &str = "/home/someone";
    write_process(
        proc_root.as_path(),
        4244,
        service_words(other_instance.as_str()).as_slice(),
        Some("/home/someone/temp/agent/abc123"),
    );
    let lines: String = lines_with(
        proc_root.as_path(),
        Some(Path::new(own_home)),
        git_dir.as_path(),
        git_dir.as_path(),
    );
    assert_eq!(lines, "");
}

/// What:
///  A process that is no commit service is not named.
/// Why:
///  Only the service mode words make a process the repository's commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesWith(procRoot, home, gitDir, gitDir)).toBe('');
/// ```
#[test]
fn another_program_is_not_named() {
    let proc_root: PathBuf = proc_table("doctor-another-home-program");
    let repository_root: PathBuf = repository("doctor-another-home-program-repo");
    let git_dir: PathBuf = repository_root.join(".git");
    let instance: String = instance_of(git_dir.as_path());
    let own_home: &str = "/home/someone";
    write_process(
        proc_root.as_path(),
        4245,
        &["git", "commit", "--instance", instance.as_str()],
        Some("/home/someone/temp/agent/abc123"),
    );
    let lines: String = lines_with(
        proc_root.as_path(),
        Some(Path::new(own_home)),
        git_dir.as_path(),
        git_dir.as_path(),
    );
    assert_eq!(lines, "");
}
