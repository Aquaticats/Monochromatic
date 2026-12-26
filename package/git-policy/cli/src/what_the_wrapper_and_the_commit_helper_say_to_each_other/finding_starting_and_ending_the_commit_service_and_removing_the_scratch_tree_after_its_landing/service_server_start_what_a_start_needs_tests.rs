//! Controls of what a start hands the program library:
//! the words the commit service is started with,
//! its log beside the socket,
//! and the manager this command may ask.
//! Why:
//!  The library's own controls start a program of no particular kind,
//!  so the words this program's service is started with are pinned here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(server.backgroundServer()).toEqual({ program, arguments: ['monochromatic-git-policy-cli', 'service', 'run', ...], log, manager });
//! ```

use super::*;

/// What:
///  The library is handed the program,
///  the words that select the service mode and serve this worktree,
///  the instance's log in the instance's folder,
///  and the manager.
/// Why:
///  A word left out or moved here starts a service that serves another address,
///  or none.
#[test]
fn a_start_hands_the_library_the_services_words_its_log_and_the_manager() {
    let server: ServerToStart = ServerToStart {
        address: Bind::Path(PathBuf::from("/run/user/1000/cli-git/3f9a.sock")),
        directory: PathBuf::from("/run/user/1000/cli-git"),
        runtime_dir: PathBuf::from("/run/user/1000"),
        instance: String::from("3f9a"),
        git_dir: PathBuf::from("/repo/.git"),
        journal: PathBuf::from("/state/journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: PathBuf::from("/bin/git"),
        manager: Some(PathBuf::from("/usr/bin/systemd-run")),
    };
    let handed: BackgroundServer = server.background_server();
    assert_eq!(handed.program, PathBuf::from("/bin/git"));
    assert_eq!(
        handed.arguments,
        vec![
            text_argument("monochromatic-git-policy-cli"),
            text_argument("service"),
            text_argument("run"),
            text_argument("--path"),
            text_argument("/run/user/1000/cli-git/3f9a.sock"),
            text_argument("--log"),
            text_argument("/run/user/1000/cli-git/3f9a.log"),
            text_argument("--journal"),
            text_argument("/state/journal"),
            text_argument("--git"),
            text_argument("/usr/bin/git"),
            text_argument("--instance"),
            text_argument("3f9a"),
        ]
    );
    assert_eq!(handed.log, PathBuf::from("/run/user/1000/cli-git/3f9a.log"));
    assert_eq!(handed.manager, Some(PathBuf::from("/usr/bin/systemd-run")));
}
