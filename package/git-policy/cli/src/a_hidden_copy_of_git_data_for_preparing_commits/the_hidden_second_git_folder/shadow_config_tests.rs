//! Controls for the shadow `config` file and the copied repository format.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::PathBuf;

/// Quoting escapes exactly the characters Git's config syntax needs and keeps the rest literal.
#[test]
fn quoting_escapes_only_what_git_requires() {
    assert_eq!(quote_git_config_value("/a \"b\""), r#""/a \"b\"""#);
    assert_eq!(quote_git_config_value("a\\b"), r#""a\\b""#);
    assert_eq!(quote_git_config_value("a\nb\tc"), r#""a\nb\tc""#);
    assert_eq!(quote_git_config_value("x ; # y "), r#""x ; # y ""#);
    assert_eq!(quote_git_config_value(""), r#""""#);
}

/// The config lines that switch every hook event off.
fn hook_switches() -> String {
    return HOOK_EVENTS
        .iter()
        .map(|event| {
            return format!("[hook \"{event}\"]\n\tenabled = false\n");
        })
        .collect();
}

/// Every hook event is switched off in the shadow's config,
/// after the include,
/// so the real config cannot turn one on.
#[test]
fn the_shadow_config_switches_every_hook_event_off_after_the_include() {
    let format: RepositoryFormat = RepositoryFormat {
        version: String::from("0"),
        extensions: Vec::new(),
    };
    let text: String = String::from_utf8(format_shadow_config(
        &format,
        Path::new("/r/.git"),
        Path::new("/r"),
    ))
    .expect("the fixture paths are text");
    let include: usize = text.find("[include]").expect("include");
    for event in HOOK_EVENTS {
        let section: String = format!("[hook \"{event}\"]\n\tenabled = false\n");
        let found: usize = text
            .find(section.as_str())
            .unwrap_or_else(|| panic!("{event} is not switched off"));
        assert!(found > include, "{event} must follow the include");
    }
}

/// A repository without extensions writes the fixed layout with no extensions section.
#[test]
fn config_without_extensions_has_the_fixed_layout() {
    let format: RepositoryFormat = RepositoryFormat {
        version: String::from("0"),
        extensions: Vec::new(),
    };
    let text: Vec<u8> = format_shadow_config(&format, Path::new("/r/.git"), Path::new("/r"));
    let mut expected: Vec<u8> = concat!(
        "[core]\n",
        "\trepositoryformatversion = \"0\"\n",
        "[include]\n",
        "\tpath = \"/r/.git/config\"\n",
        "[core]\n",
        "\tworktree = \"/r\"\n",
        "[gc]\n",
        "\tauto = 0\n",
        "[maintenance]\n",
        "\tauto = false\n",
    )
    .as_bytes()
    .to_vec();
    expected.extend_from_slice(hook_switches().as_bytes());
    assert_eq!(text, expected);
}

/// What:
///  The included path and the worktree are the bytes the layout holds,
///  whatever those bytes are.
/// Why:
///   Both are pathnames,
///  and a name that is not UTF-8 spelled through `display()` became U+FFFD,
///  so the shadow included a configuration file that does not exist and named a worktree that does not exist.
///  A line feed is expressible in a quoted value,
///  so it is escaped and kept.
#[test]
fn the_config_keeps_a_path_that_is_not_text() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let common: &Path = Path::new(OsStr::from_bytes(b"/repos/na\xefve/a\nb/.git"));
    let worktree: &Path = Path::new(OsStr::from_bytes(b"/repos/na\xefve/a\nb"));
    let format: RepositoryFormat = RepositoryFormat {
        version: String::from("0"),
        extensions: Vec::new(),
    };
    let text: Vec<u8> = format_shadow_config(&format, common, worktree);
    let mut expected: Vec<u8> = Vec::new();
    expected
        .extend_from_slice(b"[core]\n\trepositoryformatversion = \"0\"\n[include]\n\tpath = \"");
    expected.extend_from_slice(b"/repos/na\xefve/a\\nb/.git/config\"\n[core]\n\tworktree = \"");
    expected.extend_from_slice(
        b"/repos/na\xefve/a\\nb\"\n[gc]\n\tauto = 0\n[maintenance]\n\tauto = false\n",
    );
    expected.extend_from_slice(hook_switches().as_bytes());
    assert_eq!(
        text, expected,
        "the paths keep their bytes and the line feeds are escaped"
    );
}

/// Extensions are copied under their own section,
/// before the include.
#[test]
fn config_copies_extensions_before_the_include() {
    let format: RepositoryFormat = RepositoryFormat {
        version: String::from("1"),
        extensions: vec![(String::from("objectformat"), String::from("sha256"))],
    };
    let text: String = String::from_utf8(format_shadow_config(
        &format,
        Path::new("/r/.git"),
        Path::new("/r"),
    ))
    .expect("the fixture paths are text");
    assert!(
        text.contains("[extensions]\n\tobjectformat = \"sha256\"\n[include]\n"),
        "{text}"
    );
}

/// A sha1 repository reports version 0 and no extensions.
#[test]
fn sha1_repository_format_is_version_zero_without_extensions() {
    let root: PathBuf = fixture("shadow-config-sha1");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let format: RepositoryFormat =
        read_repository_format(&git_context(), repo.join(".git").as_path()).expect("format");
    assert_eq!(format.version, "0");
    assert!(format.extensions.is_empty());
    remove(root.as_path());
}

/// A sha256 repository copies its object format extension and version 1.
#[test]
fn sha256_repository_copies_its_object_format() {
    let root: PathBuf = fixture("shadow-config-sha256");
    git(
        root.as_path(),
        &["init", "--quiet", "--object-format=sha256", "repo"],
    );
    let repo: PathBuf = root.join("repo");
    let format: RepositoryFormat =
        read_repository_format(&git_context(), repo.join(".git").as_path()).expect("format");
    assert_eq!(format.version, "1");
    assert!(
        format
            .extensions
            .contains(&(String::from("objectformat"), String::from("sha256")))
    );
    remove(root.as_path());
}

/// A valueless extension reads as `true`,
/// and a non-extension key is not copied.
#[test]
fn valueless_extension_reads_as_true_and_other_keys_are_skipped() {
    let root: PathBuf = fixture("shadow-config-valueless");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    std::fs::OpenOptions::new()
        .append(true)
        .open(common.join("config"))
        .and_then(|mut file| {
            use std::io::Write;
            return file.write_all(b"[extensions]\n\tworktreeConfig\n[user]\n\tname = Someone\n");
        })
        .expect("append");
    let format: RepositoryFormat =
        read_repository_format(&git_context(), common.as_path()).expect("format");
    assert!(
        format
            .extensions
            .contains(&(String::from("worktreeconfig"), String::from("true")))
    );
    assert!(format.extensions.iter().all(|(name, _)| {
        return !name.starts_with("user");
    }));
    remove(root.as_path());
}

/// For each configuration the format from the snapshot equals the format from Git's `--file` listing.
#[test]
fn the_snapshot_format_equals_the_file_format() {
    let root: PathBuf = fixture("shadow-config-snapshot-format");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    let context: GitContext = git_context();
    for text in [
        "[core]\n\trepositoryformatversion = 0\n",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tnoop = true\n",
        "[core]\n\trepositoryformatversion = 0\n\trepositoryformatversion = 1\n[extensions]\n\tworktreeConfig\n",
        "[core]\n\tRepositoryFormatVersion = 1\n[Extensions]\n\tNoop = yes\n\tworktreeConfig = false\n",
        "[user]\n\tname = Someone\n[core]\n\trepositoryformatversion = 1\n[extensions]\n\tnoop = a\n[extensions]\n\tnoop = b\n",
        "",
    ] {
        std::fs::write(common.join("config"), text).expect("config");
        let snapshot: ConfigSnapshot =
            crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(&context, repo.as_path())
                .expect("snapshot");
        let from_snapshot: RepositoryFormat =
            repository_format_from_snapshot(&snapshot).expect("no includes");
        let from_file: RepositoryFormat =
            read_repository_format(&context, common.as_path()).expect("format");
        assert_eq!(from_snapshot, from_file, "{text}");
    }
    remove(root.as_path());
}

/// Values that enter the snapshot from outside the common config file do not enter the format.
#[test]
fn entries_from_other_scopes_do_not_enter_the_snapshot_format() {
    let root: PathBuf = fixture("shadow-config-snapshot-scopes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    let global: PathBuf = root.join("global");
    std::fs::write(global.as_path(), "[extensions]\n\tfromglobal = yes\n").expect("global config");
    let mut overlay = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay();
    overlay.retain(|(name, _value)| {
        return name != "GIT_CONFIG_GLOBAL";
    });
    overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_GLOBAL"),
        global.into_os_string(),
    ));
    overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_COUNT"),
        std::ffi::OsString::from("1"),
    ));
    overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_KEY_0"),
        std::ffi::OsString::from("extensions.fromenv"),
    ));
    overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_VALUE_0"),
        std::ffi::OsString::from("1"),
    ));
    let context: GitContext = GitContext {
        overlay,
        ..git_context()
    };
    let snapshot: ConfigSnapshot =
        crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(&context, repo.as_path())
            .expect("snapshot");
    assert!(snapshot.entries().iter().any(|entry| {
        return entry.key == "extensions.fromglobal";
    }));
    let from_snapshot: RepositoryFormat =
        repository_format_from_snapshot(&snapshot).expect("no includes");
    let from_file: RepositoryFormat =
        read_repository_format(&context, common.as_path()).expect("format");
    assert_eq!(from_snapshot, from_file);
    assert!(from_snapshot.extensions.iter().all(|(name, _value)| {
        return !name.starts_with("from");
    }));
    remove(root.as_path());
}

/// An include of any kind,
/// or a read made with global options,
/// leaves the format to Git.
#[test]
fn includes_and_global_options_leave_the_format_to_git() {
    let root: PathBuf = fixture("shadow-config-snapshot-includes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    std::fs::write(common.join("extra"), "[extensions]\n\tfromextra = 1\n").expect("extra");
    let context: GitContext = git_context();
    for text in [
        "[include]\n\tpath = extra\n",
        "[includeIf \"gitdir:/\"]\n\tpath = extra\n",
        "[includeif \"gitdir:/nowhere/\"]\n\tpath = extra\n",
    ] {
        std::fs::write(
            common.join("config"),
            format!("[core]\n\trepositoryformatversion = 0\n{text}"),
        )
        .expect("config");
        let snapshot: ConfigSnapshot =
            crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(&context, repo.as_path())
                .expect("snapshot");
        assert!(
            repository_format_from_snapshot(&snapshot).is_none(),
            "{text}"
        );
    }
    std::fs::write(
        common.join("config"),
        "[core]\n\trepositoryformatversion = 0\n",
    )
    .expect("config");
    let optioned: GitContext = GitContext {
        global_prefix: vec![
            std::ffi::OsString::from("-c"),
            std::ffi::OsString::from("x.y=z"),
        ],
        ..git_context()
    };
    let snapshot: ConfigSnapshot =
        crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(&optioned, repo.as_path())
            .expect("snapshot");
    assert!(repository_format_from_snapshot(&snapshot).is_none());
    remove(root.as_path());
}
