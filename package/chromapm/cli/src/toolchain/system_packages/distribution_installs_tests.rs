//! What:
//! The controls of the distribution package install commands and the agent-run cgroup paths.
//! Why:
//! Each supported package manager must receive the flags its own program expects,
//! and only an agent run's scope may be stopped as one.

use super::*;

#[test]
fn the_install_commands_name_each_supported_package_manager() {
    use super::super::linux::PackageManager;
    assert_eq!(
        PackageManager::Arch.install_args("nodejs"),
        vec!["--sync", "--needed", "--noconfirm", "nodejs"]
    );
    assert_eq!(
        PackageManager::Debian.install_args("nodejs"),
        vec!["install", "--yes", "nodejs"]
    );
    assert_eq!(
        PackageManager::Alpine.install_args("nodejs"),
        vec!["add", "--no-cache", "nodejs"]
    );
}

#[test]
fn cgroup_paths_of_agent_runs_are_recognised_and_others_are_not() {
    for path in [
        "0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-1.scope",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/pi-a.service",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash/inner.scope",
    ] {
        assert!(cgroup_marks_agent_run(path), "{path}");
    }
    for path in [
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/kitty.scope",
        "0::/user.slice/user-1000.slice/user@1000.service/session.slice/plasma.scope",
    ] {
        assert!(!cgroup_marks_agent_run(path), "{path}");
    }
}
