//! What:
//! Close a disposable repository's Git service before the fixture deletes its files.
//! Why:
//! The service may keep a test log open on a ZFS worktree even after the log is unlinked.
//! A normal unmount then fails with the clone busy (issue 7135).
//! Use the same command builder for all three calls so they see the same private
//! repository,
//! home,
//! runtime directory and Git installation.

/// What:
/// Run one fixture command and ask a wrapped commit's service to finish and exit.
/// Why:
/// This runs while the Git directory still exists,
/// including in tests which later
/// remove or move it.
/// A plain Git installation starts no commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = run(args);
/// if (args[0] === "commit" && wrapped(run(["--version"]))) stop(run);
/// return result;
/// ```
pub(super) fn run(
    arguments: &[&str],
    invoke: impl Fn(&[&str]) -> std::process::Output,
) -> std::process::Output {
    let output = invoke(arguments);
    if arguments.first() != Some(&"commit") {
        return output;
    }
    // The wrapper identifies itself on stderr, keeping Git's version on stdout.
    let version = invoke(&["--version"]);
    assert!(
        version.status.success(),
        "could not identify the fixture's Git"
    );
    if version.stderr.starts_with(b"monochromatic-git-policy-cli ") {
        // The stop command first asks the listening service to retire, including
        // when the test's long runtime path requires an abstract socket.
        let stop = invoke(&["monochromatic-git-policy-cli", "service", "stop"]);
        assert!(
            stop.status.success(),
            "could not stop the fixture's Git service: {}",
            String::from_utf8_lossy(&stop.stderr)
        );
    }
    return output;
}
