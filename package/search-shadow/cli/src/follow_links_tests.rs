//! What:
//! Unit tests of the following-link rewrite:
//! a command that follows no link answers before touching the file system,
//! a following flag is replaced by its non-following form,
//! and a link whose target lies outside the walked folders is added as a path while one inside is not.
//! Why:
//! These are the rules a process-level test cannot pin one by one,
//! and a rewrite that touched the file system for every search would cost every ordinary search its start time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // follow-links.unit.test.ts
//! describe('rewriteFollowingWalk', () => { ... });
//! ```

/// Imports the entry under test and its record.
use crate::follow_links::{
    FollowingRewrite,
    rewrite_following_walk,
};

/// Imports the file-system module to make a link fixture.
use std::fs;

/// Imports the owned operating-system text type for argument lists.
use std::ffi::OsString;

/// What:
/// `fn arguments(words: &[&str]) -> Vec<OsString>` turns text words into the argument list shape.
/// Why:
/// The rewrite takes the same operating-system texts a process receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentsOf = (words: string[]): string[] => [...words];
/// ```
fn arguments(words: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for word in words {
        owned.push(OsString::from(*word));
    }
    return owned;
}

/// A command that follows no link returns no rewrite,
/// so it pays no walk.
#[test]
fn a_command_that_follows_no_link_returns_nothing() {
    let scratch = crate::test_scratch::scratch();
    let cases: &[(&str, &[&str])] = &[
        ("grep", &["-r", "-n", "needle", "root"]),
        ("rg", &["-n", "needle", "root"]),
        ("find", &["root", "-name", "x"]),
        ("fd", &["needle", "root"]),
        ("du", &["-s", "root"]),
        ("tree", &["root"]),
    ];
    for (name, words) in cases {
        // What:     Each call is a normal search spelling, so `None` is the answer the shim relies on.
        // Why:      Any work here would be paid by every ordinary search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(rewriteFollowingWalk(name, words, cwd)).toBeUndefined();
        // ```
        assert!(
            rewrite_following_walk(name, &arguments(words), scratch.path()).is_none(),
            "{name} {words:?} must pay nothing"
        );
    }
}

/// A following grep over a link circle stops following links and adds only the outside link path.
#[test]
fn a_following_grep_removes_the_follow_flag_and_adds_only_the_outside_link() {
    let scratch = crate::test_scratch::scratch();
    let root = scratch.path().join("root");
    let outside = scratch.path().join("outside");
    fs::create_dir_all(root.join("a")).expect("make root/a");
    fs::create_dir_all(root.join("b")).expect("make root/b");
    fs::create_dir_all(&outside).expect("make outside");
    fs::write(root.join("a").join("one.txt"), "needle\n").expect("write one");
    fs::write(root.join("b").join("two.txt"), "needle\n").expect("write two");
    fs::write(outside.join("only.txt"), "needle\n").expect("write outside");
    std::os::unix::fs::symlink("../b", root.join("a").join("to_b")).expect("link a to b");
    std::os::unix::fs::symlink("../a", root.join("b").join("to_a")).expect("link b to a");
    std::os::unix::fs::symlink("../outside/only.txt", root.join("link_to_outside.txt"))
        .expect("link outside");

    let rewrite: FollowingRewrite = rewrite_following_walk(
        "grep",
        &arguments(&["-R", "-n", "needle", "root"]),
        scratch.path(),
    )
    .expect("a following grep is rewritten");

    assert!(!rewrite.arguments.iter().any(|word| {
        return word == &OsString::from("-R");
    }));
    assert!(rewrite.arguments.iter().any(|word| {
        return word == &OsString::from("-r");
    }));
    assert!(
        rewrite.arguments.iter().any(|word| {
            return word == &OsString::from("root/link_to_outside.txt");
        }),
        "{:?}",
        rewrite.arguments
    );
    assert!(
        !rewrite.arguments.iter().any(|word| {
            return word.to_string_lossy().contains("to_b");
        }),
        "an inside link must not be added: {:?}",
        rewrite.arguments
    );
}

/// Each tool's own follow flag is rewritten to a non-following walk,
/// and the outside link path is added where that tool accepts paths.
#[test]
fn each_tool_rewrites_its_own_follow_flag() {
    let scratch = crate::test_scratch::scratch();
    let root = scratch.path().join("root");
    fs::create_dir_all(&root).expect("make root");
    let outside = scratch.path().join("outside");
    fs::create_dir_all(outside.join("dir")).expect("make outside/dir");
    fs::write(outside.join("only.txt"), "needle\n").expect("write outside");
    std::os::unix::fs::symlink("../outside/only.txt", root.join("link.txt")).expect("make link");
    std::os::unix::fs::symlink("../outside/dir", root.join("linkdir")).expect("make dir link");
    let cases: &[(&str, &[&str], &str)] = &[
        ("rg", &["--follow", "needle", "root"], "root/link.txt"),
        ("find", &["-L", "root", "-name", "x"], "root/link.txt"),
        ("fd", &["--follow", "needle", "root"], "root/linkdir"),
        ("du", &["-L", "-s", "root"], "root/link.txt"),
        ("tree", &["-l", "root"], "root/link.txt"),
        ("ugrep", &["-R", "needle", "root"], "root/link.txt"),
        ("ag", &["--follow", "needle", "root"], "root/link.txt"),
        ("ack", &["--follow", "needle", "root"], "root/link.txt"),
    ];
    for (name, words, expected) in cases {
        let rewrite: FollowingRewrite =
            rewrite_following_walk(name, &arguments(words), scratch.path())
                .unwrap_or_else(|| panic!("{name} must be rewritten"));
        assert!(
            rewrite.arguments.iter().any(|word| {
                return word == &OsString::from(*expected);
            }),
            "{name} must add `{expected}`: {:?}",
            rewrite.arguments
        );
        assert!(
            rewrite.notice.is_some(),
            "{name} must say what it did instead when it saw a link"
        );
    }
}

/// A following search over a tree with no link adds nothing and prints no notice.
#[test]
fn a_tree_with_no_link_adds_nothing_and_prints_nothing() {
    let scratch = crate::test_scratch::scratch();
    let root = scratch.path().join("root");
    fs::create_dir_all(&root).expect("make root");
    fs::write(root.join("file.txt"), "needle\n").expect("write file");

    let rewrite: FollowingRewrite = rewrite_following_walk(
        "grep",
        &arguments(&["-R", "needle", "root"]),
        scratch.path(),
    )
    .expect("a following grep is rewritten");

    assert_eq!(
        rewrite.arguments,
        arguments(&["-r", "needle", "root"]),
        "no link means only the flag changed"
    );
    assert!(rewrite.notice.is_none());
}

/// A `find` whose `-follow` is an expression option is rewritten too,
/// with the option dropped.
#[test]
fn a_find_follow_expression_option_is_rewritten() {
    let scratch = crate::test_scratch::scratch();
    let root = scratch.path().join("root");
    fs::create_dir_all(&root).expect("make root");
    fs::write(root.join("file.txt"), "needle\n").expect("write file");

    let rewrite: FollowingRewrite = rewrite_following_walk(
        "find",
        &arguments(&["root", "-follow", "-name", "x"]),
        scratch.path(),
    )
    .expect("a find with -follow is rewritten");

    assert!(!rewrite.arguments.iter().any(|word| {
        return word == &OsString::from("-follow");
    }));
    assert!(rewrite.arguments.iter().any(|word| {
        return word == &OsString::from("-H");
    }));
    assert!(rewrite.arguments.iter().any(|word| {
        return word == &OsString::from("-name");
    }));
}

/// Ripgrep's configuration file asking for `--follow` makes a command line without the flag follow links too.
#[test]
fn ripgrep_configuration_following_is_seen() {
    use crate::follow_links::rg_writer::configuration_follows_links;
    use crate::rg_config::RipgrepConfig;
    let words: RipgrepConfig = RipgrepConfig::Words {
        path: std::path::PathBuf::from("/tmp/no-config"),
        words: vec!["--follow".to_string()],
    };
    assert!(configuration_follows_links(&words));
    let words_off: RipgrepConfig = RipgrepConfig::Words {
        path: std::path::PathBuf::from("/tmp/no-config"),
        words: vec!["--follow".to_string(), "--no-follow".to_string()],
    };
    assert!(!configuration_follows_links(&words_off));
}

/// A link to a file inside a walked root is not added as a second path,
/// because the root already reaches that file.
#[test]
fn an_inside_file_link_is_not_added() {
    let scratch = crate::test_scratch::scratch();
    let root = scratch.path().join("root");
    fs::create_dir_all(root.join("sub")).expect("make root/sub");
    fs::write(root.join("sub").join("file.txt"), "needle\n").expect("write file");
    std::os::unix::fs::symlink("sub/file.txt", root.join("link.txt")).expect("make link");

    let rewrite: FollowingRewrite = rewrite_following_walk(
        "grep",
        &arguments(&["-R", "needle", "root"]),
        scratch.path(),
    )
    .expect("a following grep is rewritten");

    assert!(
        !rewrite.arguments.iter().any(|word| {
            return word == &OsString::from("root/link.txt");
        }),
        "an inside link must not be added: {:?}",
        rewrite.arguments
    );
}
