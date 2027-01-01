//! Controls for the discovery-key scan of the configuration scopes:
//!  a key in the file or in any included file is found,
//! a missing file passes,
//! and an include loop is declined.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// A file that sets `core.bare` is found,
/// and so is one that includes such a file by a relative path.
#[test]
fn a_key_is_found_in_the_file_and_in_its_includes() {
    let root = fixture("repo-read-scan-keys");
    std::fs::write(root.join("bare"), "[core]\n\tbare = false\n").expect("bare");
    std::fs::write(root.join("plain"), "[core]\n\teditor = vi\n").expect("plain");
    std::fs::write(root.join("via"), "[include]\n\tpath = bare\n").expect("via");
    assert_eq!(
        file_avoids_discovery_keys(root.join("bare").as_path(), None, 0),
        Some(false)
    );
    assert_eq!(
        file_avoids_discovery_keys(root.join("plain").as_path(), None, 0),
        Some(true)
    );
    assert_eq!(
        file_avoids_discovery_keys(root.join("via").as_path(), None, 0),
        Some(false)
    );
    remove(root.as_path());
}

/// A missing file passes,
/// like an empty one in Git,
/// and a `~/` include is read below the given home.
#[test]
fn a_missing_file_passes_and_a_home_include_is_followed() {
    let root = fixture("repo-read-scan-home");
    assert_eq!(
        file_avoids_discovery_keys(root.join("absent").as_path(), None, 0),
        Some(true)
    );
    std::fs::write(root.join("target"), "[core]\n\tworktree = /x\n").expect("target");
    std::fs::write(root.join("entry"), "[include]\n\tpath = ~/target\n").expect("entry");
    assert_eq!(
        file_avoids_discovery_keys(root.join("entry").as_path(), Some(root.as_path()), 0),
        Some(false)
    );
    assert_eq!(
        file_avoids_discovery_keys(root.join("entry").as_path(), None, 0),
        None,
        "no home to expand `~/`"
    );
    remove(root.as_path());
}

/// A file that includes itself is declined once the depth limit is crossed.
#[test]
fn an_include_loop_is_declined() {
    let root = fixture("repo-read-scan-loop");
    std::fs::write(
        root.join("loop"),
        format!("[include]\n\tpath = {}\n", root.join("loop").display()),
    )
    .expect("loop");
    assert_eq!(
        file_avoids_discovery_keys(root.join("loop").as_path(), None, 0),
        None
    );
    remove(root.as_path());
}

/// `GIT_CONFIG_NOSYSTEM` is a boolean,
/// and a relative path cannot be settled without the directory Git runs in.
#[test]
fn the_scope_environment_reads_booleans_and_refuses_relative_paths() {
    let variables = |items: &[(&str, &str)]| -> Vec<(OsString, OsString)> {
        return items
            .iter()
            .map(|(name, value)| {
                return (OsString::from(*name), OsString::from(*value));
            })
            .collect();
    };
    assert!(
        ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_NOSYSTEM", "true")]).as_slice(),
            None
        )
        .no_system
    );
    assert!(
        !ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_NOSYSTEM", "false")]).as_slice(),
            None,
        )
        .no_system
    );
    assert!(
        !ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_NOSYSTEM", "0")]).as_slice(),
            None
        )
        .no_system
    );
    assert!(
        !ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_NOSYSTEM", "")]).as_slice(),
            None
        )
        .no_system
    );
    assert!(
        ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_NOSYSTEM", "perhaps")]).as_slice(),
            None,
        )
        .unresolvable
    );
    assert!(
        ScopeEnvironment::from_variables(
            variables(&[("GIT_CONFIG_GLOBAL", "relative.config")]).as_slice(),
            None,
        )
        .unresolvable
    );
    assert!(
        !ScopeEnvironment::from_variables(
            variables(&[
                ("GIT_CONFIG_GLOBAL", "/absolute.config"),
                ("GIT_CONFIG_NOSYSTEM", "1")
            ])
            .as_slice(),
            None,
        )
        .unresolvable
    );
    let unresolved = ScopeEnvironment {
        unresolvable: true,
        ..ScopeEnvironment::default()
    };
    assert_eq!(outer_scopes_avoid_keys(&unresolved, &discovery_key), None);
}

/// The scope files follow `GIT_CONFIG_NOSYSTEM`,
/// `GIT_CONFIG_SYSTEM`,
/// `GIT_CONFIG_GLOBAL` and the XDG directory.
#[test]
fn the_scope_environment_chooses_the_files() {
    let home = PathBuf::from(control_home("someone", ""));
    let base = ScopeEnvironment {
        home: Some(home.clone()),
        system_default: Some(PathBuf::from("/etc/gitconfig")),
        ..ScopeEnvironment::default()
    };
    assert_eq!(
        base.files(),
        vec![
            PathBuf::from("/etc/gitconfig"),
            home.join(".config/git/config"),
            home.join(".gitconfig")
        ]
    );
    let moved = ScopeEnvironment {
        no_system: true,
        xdg: Some(PathBuf::from("/xdg")),
        ..base.clone()
    };
    assert_eq!(
        moved.files(),
        vec![PathBuf::from("/xdg/git/config"), home.join(".gitconfig")]
    );
    let replaced = ScopeEnvironment {
        system: Some(PathBuf::from("/s")),
        global: Some(PathBuf::from("/g")),
        ..base
    };
    assert_eq!(
        replaced.files(),
        vec![PathBuf::from("/s"), PathBuf::from("/g")]
    );
}

/// A configuration file is read through a link its person keeps,
/// because that link is the path the configuration means;
/// a named pipe is refused rather than waited on,
/// and a missing file answers `Some(None)` so "there is no file" stays apart from "this reads nothing".
#[test]
fn a_linked_configuration_is_read_and_a_named_pipe_is_refused_at_once() {
    let root = fixture("repo-read-scan-following");
    let real: PathBuf = root.join("real.config");
    std::fs::write(real.as_path(), "[core]\n\tbare = true\n").expect("the configuration");
    let linked: PathBuf = root.join("linked.config");
    std::os::unix::fs::symlink(real.as_path(), linked.as_path())
        .expect("a link of the person's own");
    assert_eq!(
        read_following(linked.as_path()),
        Some(Some(b"[core]\n\tbare = true\n".to_vec()))
    );
    assert_eq!(
        read_following(root.join("absent.config").as_path()),
        Some(None),
        "a missing file is no file, not a refusal"
    );
    let pipe: PathBuf = root.join("piped.config");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pipe.as_path(),
        0o600,
    )
    .expect("a named pipe");
    let inside: PathBuf = pipe.clone();
    let read = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
        return read_following(inside.as_path());
    });
    let Some(answer) = read else {
        panic!("a configuration file that is a named pipe held the read")
    };
    assert_eq!(
        answer, None,
        "a pipe is no configuration this command reads, so Git is asked"
    );
    // The read this reader's other callers make, on the same fixture under the same bound, so the bound can see a wait.
    let waited =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return std::fs::read(pipe).ok();
        });
    assert!(
        waited.is_none(),
        "a plain read of the same name waits, so the bound above can see a wait"
    );
    remove(root.as_path());
}

/// An empty config and a device we cannot interpret are distinct answers.
#[test]
fn only_the_null_device_reads_as_an_empty_configuration() {
    assert_eq!(
        read_following(Path::new("/dev/null")),
        Some(Some(Vec::new()))
    );
    assert_eq!(read_following(Path::new("/dev/zero")), None);
}
