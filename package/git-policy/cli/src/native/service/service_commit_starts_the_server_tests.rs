//! Controls of the start a commit makes:
//! a worktree with no route starts nothing,
//! a command that already made the service exist asks nothing more,
//! and a start that never greets is worded with the file the service's output went to.

use super::*;
use std::path::PathBuf;

/// A folder of this test's own,
/// short enough for a socket path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(home, 'temp/agent', `cs-${process.pid}-${name}`);
/// ```
fn folder(name: &str) -> PathBuf {
    let home: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory for the short folder"));
    let directory: PathBuf = home
        .join("temp/agent")
        .join(format!("cs-{}-{name}", std::process::id()));
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a folder short enough for a socket path");
    return directory;
}

/// A host whose server is a program that runs and exits without binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = { runtimeDir: root, stateDir: join(root, 'state'), serviceBinary: '/bin/true', git: '/usr/bin/git', instance: '3f9a', gitDir: join(root, 'repo/.git') };
/// ```
fn a_host(root: &std::path::Path) -> ServiceHost {
    return ServiceHost {
        runtime_dir: root.to_path_buf(),
        state_dir: root.join("state"),
        service_binary: PathBuf::from("/bin/true"),
        git: PathBuf::from("/usr/bin/git"),
        instance: String::from("3f9a"),
        git_dir: root.join("repo").join(".git"),
        named_runtime_dir: Some(root.to_path_buf()),
        bus_address: None,
    };
}

/// A commit in a worktree with no route is not a start.
#[test]
fn a_worktree_with_no_route_starts_nothing() {
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    let provisioned: bool =
        make_the_service_exist(None, false, &mut timing).expect("no route is not a failure");
    assert!(!provisioned, "nothing was made exist");
    assert_eq!(timing, std::time::Duration::ZERO, "nothing is timed");
}

/// A command that already made the service exist asks nothing more.
#[test]
fn a_service_already_made_is_not_made_again() {
    let root: PathBuf = folder("already-made");
    let host: ServiceHost = a_host(root.as_path());
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    assert!(
        make_the_service_exist(Some(&host), true, &mut timing)
            .expect("an already made service starts nothing"),
        "the service is there"
    );
    assert_eq!(timing, std::time::Duration::ZERO);
    assert!(!host.server().log().exists(), "no server was started");
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}

/// What:
///  A start that sends no greeting fails the commit with words that name the program the start ran,
///  the limit on open files this command holds,
///  and the file the service's output went to.
/// Why:
///  The one failure left on the commit path is a service the wrapper started that never came up;
///  the message is what sends a person to the only record of why,
///  and a program that cannot open the files it needs to load is refused before it writes anything of its own,
///  so the person is told the program and the number they would have to raise.
///  The host's program here is `/bin/true`,
///  which runs and exits without binding:
///  this control is about what the words say,
///  and not about a program of this build that cannot load.
#[test]
fn a_start_that_sends_no_greeting_names_its_program_its_limit_and_its_log() {
    let root: PathBuf = folder("no-greeting");
    let host: ServiceHost = a_host(root.as_path());
    let log: PathBuf = host.server().log();
    let mut timing: std::time::Duration = std::time::Duration::ZERO;
    let refused: crate::commit_transaction::TransactionStop =
        make_the_service_exist(Some(&host), false, &mut timing)
            .expect_err("a server that never greets fails the commit");
    let said: String = match refused {
        crate::commit_transaction::TransactionStop::Client(failure) => {
            crate::service_messages::render(&failure)
        }
        other => {
            panic!("a start that did not greet stops the commit with a client failure: {other:?}")
        }
    };
    assert!(said.contains("this commit was not made"), "{said}");
    // What: the program the start ran, which the person can run themselves; `server()` builds the same start this test's host
    //       hands the commit, so the path asserted here is the one the start really ran.
    // Why:  a message that names no program leaves them with a log file they cannot act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain(host.server().program)
    // ```
    assert!(
        said.contains(host.server().program.display().to_string().as_str()),
        "the message names the program this command starts: {said}"
    );
    // What: `ulimit -n` is the shell's own command for the limit on open files, and a program that cannot load at that
    //       limit never reaches its first line.
    // Why:  the person is owed the command that prints and raises the number rather than a cause they cannot check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain('ulimit -n')
    // ```
    assert!(
        said.contains("ulimit -n"),
        "the message names the limit on open files this command holds: {said}"
    );
    assert!(
        said.contains(log.display().to_string().as_str()),
        "the message names the log: {said}"
    );
    assert!(timing > std::time::Duration::ZERO, "the start is timed");
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}
