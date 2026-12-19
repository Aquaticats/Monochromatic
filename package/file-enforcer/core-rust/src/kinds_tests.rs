//! What:
//!  Tests for the built-in rule kinds,
//! each run through the real `run` entry point on a scratch worktree.
//! Why:
//!  A kind is correct when `write` converges,
//! a second `check` is clean,
//! and unowned files survive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('rule kinds', () => { it('concat joins parts', () => { ... }); });
//! ```

use crate::run::RunMode;
use crate::test_support::{
    count_code,
    read_text,
    run_config,
    scratch_dir,
    write_files,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Check mode with no expected directory.
fn check() -> RunMode {
    return RunMode::Check {
        expected_dir: None,
    };
}

/// What:
///  The `json-keys` rule the tests drive:
///  the repository object owned from where each manifest sits,
///  plus the homepage link.
/// Why:
///  Every json-keys test exercises one shape of manifest against the same rule,
/// so the rule text lives in one place.
const JSON_KEYS_CONFIG: &str = r#"{"rules": [{"kind": "json-keys", "id": "meta", "manifests": ["package/*/*/package.json"],
    "edits": [
      {"guard": ["repository"], "path": ["repository", "type"], "value": "git"},
      {"guard": ["repository"], "path": ["repository", "url"], "value": "https://new.example/mono.git"},
      {"guard": ["repository"], "path": ["repository", "directory"], "value": {"var": "dir"}},
      {"guard": ["repository"], "path": ["homepage"], "value": {"concat": ["https://new.example/tree/", {"var": "dir"}]}}
    ]}]}"#;

#[test]
fn concat_joins_parts_sets_the_mode_and_converges() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[("pre.md", "preamble\n\n"), ("AGENTS.md", "body\n")],
    );
    let config = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "mode": "0600",
        "parts": [{"file": "pre.md"}, {"file": "AGENTS.md"}]}]}"#;
    let (code1, _) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1, "a missing output is drift");
    let (code2, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0);
    assert_eq!(read_text(dir.path(), "CLAUDE.md"), "preamble\n\nbody\n");
    let mode = fs::metadata(dir.path().join("CLAUDE.md"))
        .expect("exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    let (code3, events3) = run_config(dir.path(), config, check());
    assert_eq!(code3, 0, "{events3:?}");
}

#[test]
fn mode_only_repairs_an_existing_file_and_never_creates_one() {
    let dir = scratch_dir();
    let config =
        r#"{"rules": [{"kind": "mode-only", "id": "m", "path": "secret.txt", "mode": "0600"}]}"#;
    let (code1, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0);
    assert!(!dir.path().join("secret.txt").exists());
    write_files(dir.path(), &[("secret.txt", "x")]);
    fs::set_permissions(
        dir.path().join("secret.txt"),
        fs::Permissions::from_mode(0o644),
    )
    .expect("chmod");
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 1);
    assert_eq!(count_code(&events2, "drift-mode"), 1, "{events2:?}");
    run_config(dir.path(), config, RunMode::Write);
    let mode = fs::metadata(dir.path().join("secret.txt"))
        .expect("exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn package_licenses_copies_required_texts_and_prunes_only_owned_ones() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/GPL-3.0-or-later.txt", "gpl"),
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("LICENSES/CC-BY-SA-4.0.txt", "cc"),
            (
                "package/a/b/package.json",
                r#"{"license": "LGPL-3.0-or-later"}"#,
            ),
            ("package/c/d/Cargo.toml", "[package]\nlicense = \"MIT\"\n"),
            ("package/c/d/LICENSES/GPL-3.0-or-later.txt", "old"),
            ("package/c/d/LICENSES/MIT.txt", "hand kept"),
            (
                "package/c/d/node_modules/e/package.json",
                r#"{"license": "LGPL-3.0-or-later"}"#,
            ),
        ],
    );
    let config = r#"{"rules": [{"kind": "package-licenses", "id": "lic", "directory": "LICENSES",
        "manifests": ["package/*/*/package.json", "package/*/*/Cargo.toml"],
        "texts": {"CC-BY-SA-4.0": "LICENSES/CC-BY-SA-4.0.txt", "GPL-3.0-or-later": "LICENSES/GPL-3.0-or-later.txt",
                  "LGPL-3.0-or-later": "LICENSES/LGPL-3.0-or-later.txt"},
        "requires": [{"operand": "LGPL-3.0-or-later", "texts": ["GPL-3.0-or-later", "LGPL-3.0-or-later"]},
                     {"operand": "CC-BY-SA-4.0", "texts": ["CC-BY-SA-4.0"]}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/a/b/LICENSES/GPL-3.0-or-later.txt"),
        "gpl"
    );
    assert_eq!(
        read_text(dir.path(), "package/a/b/LICENSES/LGPL-3.0-or-later.txt"),
        "lgpl"
    );
    assert!(
        !dir.path()
            .join("package/c/d/LICENSES/GPL-3.0-or-later.txt")
            .exists(),
        "owned stale text is pruned"
    );
    assert_eq!(
        read_text(dir.path(), "package/c/d/LICENSES/MIT.txt"),
        "hand kept"
    );
    assert!(
        !dir.path()
            .join("package/c/d/node_modules/e/LICENSES")
            .exists(),
        "the glob is exactly two levels deep"
    );
    let (code2, _) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0);
}

#[test]
fn package_licenses_matches_whole_spdx_ids_not_substrings() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/GPL-3.0.txt", "gpl-3.0"),
            ("LICENSES/GPL-3.0-or-later.txt", "gpl"),
            ("LICENSES/GPL-2.0-or-later.txt", "gpl-2.0"),
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("LICENSES/CC-BY-SA-4.0.txt", "cc"),
            ("package/agpl/copyleft/package.json", r#"{"license": "AGPL-3.0-or-later"}"#),
            ("package/agpl/copyleft/LICENSES/GPL-3.0-or-later.txt", "stale"),
            ("package/both/copyleft/package.json", r#"{"license": "LGPL-3.0-or-later AND CC-BY-SA-4.0"}"#),
            ("package/prefix/copyleft/package.json", r#"{"license": "GPL-3.0-or-later"}"#),
            ("package/grouped/copyleft/package.json", r#"{"license": "(GPL-3.0-or-later OR MIT)"}"#),
            (
                "package/exception/copyleft/package.json",
                r#"{"license": "GPL-2.0-or-later WITH Classpath-exception-2.0"}"#,
            ),
        ],
    );
    let config = r#"{"rules": [{"kind": "package-licenses", "id": "lic", "directory": "LICENSES",
        "manifests": ["package/*/*/package.json"],
        "texts": {"GPL-3.0": "LICENSES/GPL-3.0.txt", "GPL-3.0-or-later": "LICENSES/GPL-3.0-or-later.txt",
                  "GPL-2.0-or-later": "LICENSES/GPL-2.0-or-later.txt",
                  "LGPL-3.0-or-later": "LICENSES/LGPL-3.0-or-later.txt",
                  "CC-BY-SA-4.0": "LICENSES/CC-BY-SA-4.0.txt"},
        "requires": [{"operand": "LGPL-3.0-or-later", "texts": ["GPL-3.0-or-later", "LGPL-3.0-or-later"]},
                     {"operand": "GPL-3.0", "texts": ["GPL-3.0"]},
                     {"operand": "GPL-3.0-or-later", "texts": ["GPL-3.0-or-later"]},
                     {"operand": "GPL-2.0-or-later", "texts": ["GPL-2.0-or-later"]},
                     {"operand": "CC-BY-SA-4.0", "texts": ["CC-BY-SA-4.0"]}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert!(
        !dir.path().join("package/agpl/copyleft/LICENSES/GPL-3.0-or-later.txt").exists(),
        "AGPL-3.0-or-later is a different operand from GPL-3.0-or-later, so its stale owned text is pruned"
    );
    assert!(
        !dir.path().join("package/agpl/copyleft/LICENSES/GPL-3.0.txt").exists(),
        "AGPL-3.0-or-later is a different operand from GPL-3.0"
    );
    assert_eq!(read_text(dir.path(), "package/both/copyleft/LICENSES/GPL-3.0-or-later.txt"), "gpl");
    assert_eq!(read_text(dir.path(), "package/both/copyleft/LICENSES/LGPL-3.0-or-later.txt"), "lgpl");
    assert_eq!(read_text(dir.path(), "package/both/copyleft/LICENSES/CC-BY-SA-4.0.txt"), "cc");
    assert!(
        !dir.path().join("package/prefix/copyleft/LICENSES/GPL-3.0.txt").exists(),
        "an operand never matches as the prefix of a longer id"
    );
    assert_eq!(read_text(dir.path(), "package/prefix/copyleft/LICENSES/GPL-3.0-or-later.txt"), "gpl");
    assert_eq!(read_text(dir.path(), "package/grouped/copyleft/LICENSES/GPL-3.0-or-later.txt"), "gpl");
    assert!(
        !dir.path().join("package/grouped/copyleft/LICENSES/GPL-3.0.txt").exists(),
        "parentheses separate operands and are not part of one"
    );
    assert_eq!(read_text(dir.path(), "package/exception/copyleft/LICENSES/GPL-2.0-or-later.txt"), "gpl-2.0");
    assert!(
        !dir.path().join("package/exception/copyleft/LICENSES/Classpath-exception-2.0.txt").exists(),
        "WITH joins an id and an exception, and no requirement names the exception"
    );
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

/// What:
///  A licenses config whose MIT text each package renders from one template and its own
///  copyright line.
/// Why:
///  Every test below drives the same requirement table,
/// so the difference between them is the fixture,
/// not the config.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageTextsConfig(): string
/// ```
fn package_texts_config() -> &'static str {
    return r#"{"rules": [{"kind": "package-licenses", "id": "lic", "directory": "LICENSES",
        "manifests": ["package/*/*/package.json"],
        "texts": {"LGPL-3.0-or-later": "LICENSES/LGPL-3.0-or-later.txt"},
        "packageTexts": {"MIT": {
            "path": "LICENSES/MIT.txt",
            "template": "templates/MIT.txt",
            "copyrights": {
                "package/sindre/conf": "Copyright (c) Sindre Sorhus",
                "package/other/matcher": "Copyright (c) Another Author",
                "package/zero/pkg": "Copyright (c) Zero Author"
            }
        }},
        "requires": [{"operand": "LGPL-3.0-or-later", "texts": ["LGPL-3.0-or-later"]},
                     {"operand": "MIT", "texts": ["MIT"]}]}]}"#;
}

#[test]
fn package_licenses_renders_each_packages_own_copyright_line() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            ("package/sindre/conf/package.json", r#"{"license": "LGPL-3.0-or-later AND MIT"}"#),
            ("package/other/matcher/package.json", r#"{"license": "LGPL-3.0-or-later AND MIT"}"#),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/sindre/conf/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) Sindre Sorhus\n",
        "the template is filled with this package's author"
    );
    assert_eq!(
        read_text(dir.path(), "package/other/matcher/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) Another Author\n",
        "another package's text never replaces this author's"
    );
    assert_eq!(read_text(dir.path(), "package/other/matcher/LICENSES/LGPL-3.0-or-later.txt"), "lgpl");
    let (code2, events2) = run_config(dir.path(), package_texts_config(), check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn package_licenses_reports_a_package_text_that_differs_from_the_rendered_one() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            ("package/sindre/conf/package.json", r#"{"license": "MIT"}"#),
            ("package/sindre/conf/LICENSES/MIT.txt", "MIT License\n\nCopyright (c) Nobody\n"),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), check());
    assert_eq!(code1, 1, "a wrong text is drift that check reports: {events1:?}");
    assert_eq!(count_code(&events1, "drift-content"), 1, "{events1:?}");
    let (code2, events2) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    assert_eq!(
        read_text(dir.path(), "package/sindre/conf/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) Sindre Sorhus\n"
    );
    let (code3, events3) = run_config(dir.path(), package_texts_config(), check());
    assert_eq!(code3, 0, "{events3:?}");
}

#[test]
fn package_licenses_removes_a_packages_own_text_when_the_expression_drops_the_id() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            ("package/sindre/conf/package.json", r#"{"license": "LGPL-3.0-or-later"}"#),
            ("package/sindre/conf/LICENSES/MIT.txt", "the expression no longer names MIT"),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert!(
        !dir.path().join("package/sindre/conf/LICENSES/MIT.txt").exists(),
        "the text is owned, so dropping the id removes it"
    );
    assert_eq!(read_text(dir.path(), "package/sindre/conf/LICENSES/LGPL-3.0-or-later.txt"), "lgpl");
}

#[test]
fn package_licenses_never_treats_mit_zero_as_mit() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            ("package/sindre/conf/package.json", r#"{"license": "MIT"}"#),
            ("package/zero/pkg/package.json", r#"{"license": "MIT-0"}"#),
            ("package/zero/pkg/LICENSES/MIT.txt", "stale owned copy"),
            ("package/zero/fresh/package.json", r#"{"license": "MIT-0"}"#),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/sindre/conf/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) Sindre Sorhus\n"
    );
    assert!(
        !dir.path().join("package/zero/pkg/LICENSES/MIT.txt").exists(),
        "MIT-0 is not MIT, so the owned MIT text is pruned"
    );
    assert!(
        !dir.path().join("package/zero/fresh/LICENSES/MIT.txt").exists(),
        "MIT-0 never pulls the MIT text"
    );
}

#[test]
fn package_licenses_leaves_another_authors_mit_text_byte_for_byte() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            (
                "package/zfs/request-to-openzfs-kernel-device/package.json",
                r#"{"license": "LGPL-3.0-or-later"}"#,
            ),
            (
                "package/zfs/request-to-openzfs-kernel-device/LICENSES/MIT.txt",
                "MIT License\n\nCopyright (c) 2026 Mikko Tanner\n",
            ),
            ("package/linter/monochromatic-lint/package.json", r#"{"license": "LGPL-3.0-or-later"}"#),
            (
                "package/linter/monochromatic-lint/LICENSES/markdownlint-MIT.txt",
                "The MIT License (MIT)\n\nCopyright (c) David Anson\n",
            ),
            ("package/other/fork/package.json", r#"{"license": "MIT"}"#),
            (
                "package/other/fork/LICENSES/MIT.txt",
                "MIT License\n\nCopyright (c) Another Author\n",
            ),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/zfs/request-to-openzfs-kernel-device/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) 2026 Mikko Tanner\n",
        "another author's MIT text stays byte for byte"
    );
    assert_eq!(
        read_text(dir.path(), "package/linter/monochromatic-lint/LICENSES/markdownlint-MIT.txt"),
        "The MIT License (MIT)\n\nCopyright (c) David Anson\n",
        "a differently named MIT text stays byte for byte"
    );
    assert_eq!(
        read_text(dir.path(), "package/other/fork/LICENSES/MIT.txt"),
        "MIT License\n\nCopyright (c) Another Author\n",
        "a text outside copyrights is not replaced by another author's line"
    );
    let (code2, events2) = run_config(dir.path(), package_texts_config(), check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn package_licenses_fails_when_a_package_needs_a_text_with_no_copyright_line() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("LICENSES/LGPL-3.0-or-later.txt", "lgpl"),
            ("templates/MIT.txt", "MIT License\n\n{{copyright}}\n"),
            ("package/a/b/package.json", r#"{"license": "LGPL-3.0-or-later AND MIT"}"#),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    let failure = events1
        .iter()
        .find(|event| return event.code == "license-text-missing")
        .expect("a package whose author is unknown is reported");
    assert!(failure.message.contains("package/a/b/LICENSES/MIT.txt"), "{}", failure.message);
    assert!(failure.message.contains("upstream"), "the message says where a text comes from: {}", failure.message);
    assert!(
        !dir.path().join("package/a/b/LICENSES/LGPL-3.0-or-later.txt").exists(),
        "a failing run writes nothing"
    );
}

#[test]
fn package_licenses_fails_when_the_template_cannot_carry_a_copyright_line() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("templates/MIT.txt", "MIT License\n\nno placeholder here\n"),
            ("package/sindre/conf/package.json", r#"{"license": "MIT"}"#),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    let failure = events1
        .iter()
        .find(|event| return event.code == "license-template-placeholder")
        .expect("a template without the placeholder is reported");
    assert!(failure.message.contains("templates/MIT.txt"), "{}", failure.message);
    assert!(
        !dir.path().join("package/sindre/conf/LICENSES/MIT.txt").exists(),
        "a failing run writes nothing"
    );
}

#[test]
fn package_licenses_fails_when_the_template_is_missing() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("package/sindre/conf/package.json", r#"{"license": "MIT"}"#)]);
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    let failure = events1
        .iter()
        .find(|event| return event.code == "input-missing")
        .expect("a missing template is reported");
    assert!(failure.message.contains("templates/MIT.txt"), "{}", failure.message);
}

#[test]
fn mirror_makes_the_target_equal_and_leaves_siblings_alone() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("src/one/SKILL.md", "one"),
            ("src/two.md", "two"),
            (".claude/skills/one/SKILL.md", "stale"),
            (".claude/skills/gone/old.md", "old"),
            (".claude/skills/.agents-mirror-manifest.json", "{}"),
            (".claude/other/keep.txt", "keep"),
        ],
    );
    let config =
        r#"{"rules": [{"kind": "mirror", "id": "m", "from": "src", "to": ".claude/skills"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1);
    assert!(
        count_code(&events1, "drift-extra-directory") >= 1,
        "{events1:?}"
    );
    let (code2, events2) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    assert_eq!(read_text(dir.path(), ".claude/skills/one/SKILL.md"), "one");
    assert_eq!(read_text(dir.path(), ".claude/skills/two.md"), "two");
    assert!(!dir.path().join(".claude/skills/gone").exists());
    assert!(
        !dir.path()
            .join(".claude/skills/.agents-mirror-manifest.json")
            .exists()
    );
    assert_eq!(
        read_text(dir.path(), ".claude/other/keep.txt"),
        "keep",
        "a sibling of the target is never touched"
    );
    let (code3, events3) = run_config(dir.path(), config, check());
    assert_eq!(code3, 0, "{events3:?}");
}

#[test]
fn mirror_rejects_a_symlink_in_the_source_and_removes_one_in_the_target() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("src/a.md", "a"), ("outside.txt", "outside")]);
    let config = r#"{"rules": [{"kind": "mirror", "id": "m", "from": "src", "to": "dst"}]}"#;
    std::os::unix::fs::symlink("../outside.txt", dir.path().join("src/link.md")).expect("symlink");
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1);
    assert_eq!(count_code(&events1, "symlink-rejected"), 1, "{events1:?}");
    assert!(
        !dir.path().join("dst").exists(),
        "a failing run writes nothing"
    );
    fs::remove_file(dir.path().join("src/link.md")).expect("remove");
    write_files(dir.path(), &[("dst/a.md", "a")]);
    std::os::unix::fs::symlink("../outside.txt", dir.path().join("dst/planted.md"))
        .expect("symlink");
    let (code2, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0);
    assert!(
        fs::symlink_metadata(dir.path().join("dst/planted.md")).is_err(),
        "the link is removed as a link"
    );
    assert_eq!(
        read_text(dir.path(), "outside.txt"),
        "outside",
        "the link target is never touched"
    );
}

#[test]
fn mirror_replaces_a_target_symlink_at_a_path_the_source_holds_with_the_file() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[("src/x.md", "source"), ("outside.txt", "outside")],
    );
    fs::create_dir_all(dir.path().join("dst")).expect("target directory");
    std::os::unix::fs::symlink("../outside.txt", dir.path().join("dst/x.md")).expect("symlink");
    let config = r#"{"rules": [{"kind": "mirror", "id": "m", "from": "src", "to": "dst"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let metadata = fs::symlink_metadata(dir.path().join("dst/x.md"))
        .expect("the target file exists after one write run");
    assert!(
        metadata.file_type().is_file(),
        "the link is replaced by the regular file the source holds"
    );
    assert_eq!(read_text(dir.path(), "dst/x.md"), "source");
    assert_eq!(read_text(dir.path(), "outside.txt"), "outside");
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn toml_keys_sets_guarded_keys_appends_blocks_and_keeps_comments() {
    let dir = scratch_dir();
    let manifest = "# my crate\n[package]\nname = \"a\"\nedition = \"2021\" # old\nlicense = \"MIT\"\n\n[lints.clippy]\nimplicit_return = \"warn\"\n";
    write_files(
        dir.path(),
        &[
            ("package/x/y/Cargo.toml", manifest),
            ("package/x/z/Cargo.toml", "[package]\nname = \"z\"\n"),
            ("block.toml", "[workspace]\n"),
        ],
    );
    let config = r#"{"rules": [{"kind": "toml-keys", "id": "cargo", "manifests": ["package/*/*/Cargo.toml"],
        "edits": [
          {"guard": ["package"], "path": ["package", "edition"], "value": "2024"},
          {"guard": ["package", "license"], "path": ["package", "license"], "value": "LGPL-3.0-or-later"},
          {"guard": ["package", "publish"], "path": ["package", "publish"], "value": false},
          {"guard": ["lints", "clippy"], "path": ["lints", "clippy", "implicit_return"], "value": "deny"},
          {"guard": ["package"], "path": ["package", "homepage"], "value": {"concat": ["https://example/tree/", {"var": "dir"}]}}
        ],
        "blocks": [{"absentPath": ["workspace"], "text": {"file": "block.toml"}}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let first = read_text(dir.path(), "package/x/y/Cargo.toml");
    assert!(first.starts_with("# my crate\n"), "{first}");
    assert!(
        first.contains("edition = \"2024\" # old"),
        "the trailing comment survives: {first}"
    );
    assert!(first.contains("license = \"LGPL-3.0-or-later\""), "{first}");
    assert!(first.contains("implicit_return = \"deny\""), "{first}");
    assert!(
        first.contains("homepage = \"https://example/tree/package/x/y\""),
        "{first}"
    );
    assert!(
        !first.contains("publish"),
        "a key whose guard is absent is not added: {first}"
    );
    assert!(first.ends_with("\n[workspace]\n"), "{first}");
    assert!(read_text(dir.path(), "package/x/z/Cargo.toml").contains("edition = \"2024\""));
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn mirror_reports_a_source_entry_whose_name_is_not_valid_utf8() {
    use std::os::unix::ffi::OsStringExt;
    let dir = scratch_dir();
    write_files(dir.path(), &[("src/good.md", "good")]);
    let bad_name = std::ffi::OsString::from_vec(vec![b'b', b'a', b'd', 0xff]);
    match fs::write(dir.path().join("src").join(&bad_name), "bad") {
        Ok(()) => {}
        // ZFS with utf8only=on refuses such a name; the guard runs on a filesystem that allows one.
        Err(error) if error.raw_os_error() == Some(libc::EILSEQ) => return,
        Err(error) => panic!("the undecodable fixture is writable: {error}"),
    }
    let config = r#"{"rules": [{"kind": "mirror", "id": "m", "from": "src", "to": "dst"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "name-not-utf8"), 1, "{events1:?}");
    let message = &events1
        .iter()
        .find(|event| return event.code == "name-not-utf8")
        .expect("the finding")
        .message;
    assert!(
        message.contains("src") && message.contains("62 61 64 ff"),
        "{message}"
    );
    assert!(
        !dir.path().join("dst").exists(),
        "a run that cannot read every source name writes nothing"
    );
}

#[test]
fn toml_keys_reports_a_table_valued_key_as_a_finding_and_writes_nothing() {
    let cases = [
        (
            "package/x/y/Cargo.toml",
            concat!(
                "[package]\n",
                "name = \"a\"\n",
                "edition = \"2024\"\n",
                "\n",
                "[lints.clippy]\n",
                "implicit_return = \"deny\" # hand-written comment\n",
            ),
            r#"{"guard": ["package"], "path": ["lints"], "value": "deny"}"#,
            "lints",
            "a table",
        ),
        (
            "package/x/z/Cargo.toml",
            concat!(
                "[package]\n",
                "name = \"z\"\n",
                "\n",
                "[[bin]]\n",
                "name = \"z\"\n",
            ),
            r#"{"guard": ["package"], "path": ["bin"], "value": ["z"]}"#,
            "bin",
            "an array of tables",
        ),
        (
            "package/x/i/Cargo.toml",
            concat!(
                "[package]\n",
                "name = \"i\"\n",
                "inline = { kept = true }\n",
            ),
            r#"{"guard": ["package"], "path": ["package", "inline"], "value": "scalar"}"#,
            "package.inline",
            "an inline table",
        ),
    ];
    for (manifest, text, edit, key, shape) in cases {
        let dir = scratch_dir();
        write_files(dir.path(), &[(manifest, text)]);
        let config = format!(
            r#"{{"rules": [{{"kind": "toml-keys", "id": "cargo", "manifests": ["package/*/*/Cargo.toml"], "edits": [{edit}], "blocks": []}}]}}"#
        );
        for mode in [check(), RunMode::Write] {
            let (code, events) = run_config(dir.path(), &config, mode);
            assert_eq!(code, 1, "{key}: {events:?}");
            assert_eq!(count_code(&events, "toml-key-shape"), 1, "{key}: {events:?}");
            let finding = events
                .iter()
                .find(|event| return event.code == "toml-key-shape")
                .expect("the finding");
            assert_eq!(finding.fields["path"], manifest, "{key}: {events:?}");
            assert_eq!(finding.fields["rule"], "cargo", "{key}: {events:?}");
            assert!(finding.message.contains(manifest), "{key}: {}", finding.message);
            assert!(finding.message.contains(key), "{key}: {}", finding.message);
            assert!(finding.message.contains(shape), "{key}: {}", finding.message);
            assert!(
                finding.hint.as_deref().is_some_and(|hint| return hint
                    .contains("name the keys inside the table in the configuration, or take the key out")),
                "{key}: {:?}",
                finding.hint
            );
        }
        assert_eq!(
            read_text(dir.path(), manifest),
            text,
            "{key}: a failing write leaves the manifest byte for byte as it was"
        );
    }
}

#[test]
fn json_keys_sets_guarded_members_and_keeps_the_rest_of_the_manifest() {
    let dir = scratch_dir();
    let nested = "{\n  \"name\": \"a\",\n  \"repository\": {\n    \"type\": \"git\",\n    \"url\": \"https://old.example/mono.git\"\n  }\n}\n";
    write_files(
        dir.path(),
        &[
            ("package/x/y/package.json", nested),
            ("package/x/z/package.json", "{\n  \"name\": \"z\"\n}\n"),
            (
                "package/x/e/package.json",
                "{\n  \"name\": \"e\",\n  \"repository\": {}\n}\n",
            ),
        ],
    );
    let config = JSON_KEYS_CONFIG;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let written = read_text(dir.path(), "package/x/y/package.json");
    let expected = concat!(
        "{\n",
        "  \"name\": \"a\",\n",
        "  \"repository\": {\n",
        "    \"type\": \"git\",\n",
        "    \"url\": \"https://new.example/mono.git\",\n",
        "    \"directory\": \"package/x/y\"\n",
        "  },\n",
        "  \"homepage\": \"https://new.example/tree/package/x/y\"\n",
        "}\n",
    );
    assert_eq!(written, expected, "only the owned members change");
    let empty_object = read_text(dir.path(), "package/x/e/package.json");
    let expected_empty = concat!(
        "{\n",
        "  \"name\": \"e\",\n",
        "  \"repository\": {\n",
        "    \"type\": \"git\",\n",
        "    \"url\": \"https://new.example/mono.git\",\n",
        "    \"directory\": \"package/x/e\"\n",
        "  },\n",
        "  \"homepage\": \"https://new.example/tree/package/x/e\"\n",
        "}\n",
    );
    assert_eq!(
        empty_object, expected_empty,
        "a member is added to an empty record"
    );
    assert_eq!(
        read_text(dir.path(), "package/x/z/package.json"),
        "{\n  \"name\": \"z\"\n}\n",
        "a manifest whose guard is absent is never written"
    );
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn json_keys_names_a_manifest_that_is_not_json_and_writes_nothing() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("package/x/y/package.json", "{\n  \"repository\": {\n"),
            ("package/x/z/package.json", "{}\n"),
        ],
    );
    let config = r#"{"rules": [{"kind": "json-keys", "id": "meta", "manifests": ["package/*/*/package.json"],
        "edits": [{"guard": [], "path": ["homepage"], "value": "https://new.example"}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "manifest-invalid"), 1, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/x/z/package.json"),
        "{}\n",
        "a failing run writes nothing"
    );
}

#[test]
fn toml_keys_refuses_a_block_whose_text_is_not_valid_toml_and_writes_nothing() {
    let dir = scratch_dir();
    let manifest = "[package]\nname = \"a\"\n";
    write_files(
        dir.path(),
        &[
            ("package/x/y/Cargo.toml", manifest),
            ("block.toml", "[workspace\n"),
        ],
    );
    let config = r#"{"rules": [{"kind": "toml-keys", "id": "cargo", "manifests": ["package/*/*/Cargo.toml"],
        "edits": [], "blocks": [{"absentPath": ["workspace"], "text": {"file": "block.toml"}}]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "manifest-invalid"), 1, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/x/y/Cargo.toml"),
        manifest,
        "the manifest is never written with a block that does not parse"
    );
}

#[test]
fn json_keys_fails_check_on_a_repository_that_is_not_an_object() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            (
                "package/x/s/package.json",
                "{\n  \"name\": \"s\",\n  \"repository\": \"github:Aquaticat/Monochromatic\"\n}\n",
            ),
            (
                "package/x/n/package.json",
                "{\n  \"name\": \"n\",\n  \"repository\": null\n}\n",
            ),
            (
                "package/x/a/package.json",
                "{\n  \"name\": \"a\",\n  \"repository\": []\n}\n",
            ),
        ],
    );
    let (code1, events1) = run_config(dir.path(), JSON_KEYS_CONFIG, check());
    assert_eq!(code1, 1, "{events1:?}");
    let findings: Vec<&str> = events1
        .iter()
        .filter(|event| return event.code == "manifest-shape")
        .map(|event| return event.message.as_str())
        .collect();
    assert_eq!(findings.len(), 3, "{events1:?}");
    for (manifest, held) in [
        (
            "package/x/s/package.json",
            "\"github:Aquaticat/Monochromatic\"",
        ),
        ("package/x/n/package.json", "null"),
        ("package/x/a/package.json", "[]"),
    ] {
        assert!(
            findings
                .iter()
                .any(|message| return message.contains(manifest) && message.contains(held)),
            "no finding names {manifest} holding {held}: {findings:?}"
        );
    }
}

#[test]
fn json_keys_write_adds_no_homepage_beside_a_repository_that_is_not_an_object() {
    let dir = scratch_dir();
    let unmanaged = "{\n  \"name\": \"w\",\n  \"repository\": \"github:old/mono\"\n}\n";
    write_files(dir.path(), &[("package/x/w/package.json", unmanaged)]);
    let (code1, events1) = run_config(dir.path(), JSON_KEYS_CONFIG, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "manifest-shape"), 1, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/x/w/package.json"),
        unmanaged,
        "no homepage lands beside a repository the rule cannot manage"
    );
}

#[test]
fn json_keys_never_edits_a_copy_a_later_duplicate_key_shadows() {
    let dir = scratch_dir();
    let duplicate = concat!(
        "{\n",
        "  \"name\": \"e\",\n",
        "  \"repository\": {\n",
        "    \"url\": \"https://old.example/e.git\"\n",
        "  },\n",
        "  \"repository\": \"github:old/e\"\n",
        "}\n",
    );
    write_files(dir.path(), &[("package/x/e/package.json", duplicate)]);
    let (code1, events1) = run_config(dir.path(), JSON_KEYS_CONFIG, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "manifest-shape"), 1, "{events1:?}");
    assert_eq!(
        read_text(dir.path(), "package/x/e/package.json"),
        duplicate,
        "the shadowed repository object and the manifest stay as they are"
    );
}

#[test]
fn json_keys_reports_each_manifest_it_cannot_parse_and_the_later_rule_still_runs() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("package/x/one/package.json", "{\n  \"repository\": {\n"),
            ("package/x/two/package.json", "{\n  \"repository\": \n"),
            (
                "package/x/good/package.json",
                "{\n  \"name\": \"g\",\n  \"repository\": {}\n}\n",
            ),
            ("src/a.md", "a"),
            ("outside.txt", "outside"),
        ],
    );
    std::os::unix::fs::symlink("../outside.txt", dir.path().join("src/link.md")).expect("symlink");
    let config = r#"{"rules": [
        {"kind": "json-keys", "id": "meta", "manifests": ["package/*/*/package.json"],
         "edits": [{"guard": ["repository"], "path": ["homepage"], "value": "https://new.example"}]},
        {"kind": "mirror", "id": "mirror", "from": "src", "to": "dst"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    let findings: Vec<&str> = events1
        .iter()
        .filter(|event| return event.code == "manifest-invalid")
        .map(|event| return event.message.as_str())
        .collect();
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(
        findings
            .iter()
            .any(|message| return message.contains("package/x/one/package.json")),
        "{findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|message| return message.contains("package/x/two/package.json")),
        "{findings:?}"
    );
    for message in &findings {
        assert!(
            message.contains("comments") && message.contains("trailing commas"),
            "the message says what the parser accepts: {message}"
        );
    }
    assert_eq!(
        count_code(&events1, "symlink-rejected"),
        1,
        "the rule after the failing one still ran: {events1:?}"
    );
    assert_eq!(
        read_text(dir.path(), "package/x/good/package.json"),
        "{\n  \"name\": \"g\",\n  \"repository\": {}\n}\n",
        "a run with findings writes nothing"
    );
}

#[test]
fn json_keys_accepts_a_utf8_byte_order_mark_and_keeps_it() {
    let dir = scratch_dir();
    let manifest = "\u{feff}{\n  \"name\": \"b\",\n  \"repository\": {\n    \"url\": \"https://old.example/b.git\"\n  }\n}\n";
    write_files(dir.path(), &[("package/x/b/package.json", manifest)]);
    let (code1, events1) = run_config(dir.path(), JSON_KEYS_CONFIG, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let written = read_text(dir.path(), "package/x/b/package.json");
    assert!(
        written.starts_with('\u{feff}'),
        "the mark survives: {written:?}"
    );
    assert!(
        written.contains("\"url\": \"https://new.example/mono.git\""),
        "{written}"
    );
    assert!(
        written.contains("\"homepage\": \"https://new.example/tree/package/x/b\""),
        "{written}"
    );
}

#[test]
fn json_keys_refuses_a_manifest_over_its_size_bound_by_name() {
    let dir = scratch_dir();
    let padding = "x".repeat(70 * 1024);
    let oversized = format!(
        "{{\n  \"name\": \"big\",\n  \"description\": \"{padding}\",\n  \"repository\": {{}}\n}}\n"
    );
    write_files(dir.path(), &[("package/x/big/package.json", &oversized)]);
    let (code1, events1) = run_config(dir.path(), JSON_KEYS_CONFIG, check());
    assert_eq!(code1, 1, "{events1:?}");
    let messages: Vec<&str> = events1
        .iter()
        .filter(|event| return event.code == "file-too-large")
        .map(|event| return event.message.as_str())
        .collect();
    assert_eq!(messages.len(), 1, "{events1:?}");
    assert!(
        messages[0].contains("package/x/big/package.json"),
        "{messages:?}"
    );
    assert!(messages[0].contains("65536"), "{messages:?}");
}

#[test]
fn publish_exports_mirrors_exports_without_ts_into_publish_config_and_converges() {
    let dir = scratch_dir();
    let manifest = concat!(
        "{\n",
        "  \"name\": \"@example/a\",\n",
        "  \"private\": false,\n",
        "  \"exports\": {\n",
        "    \".\": {\n",
        "      \"types\": \"./dist/index.d.mts\",\n",
        "      \"default\": \"./dist/index.mjs\"\n",
        "    },\n",
        "    \"./ts\": \"./src/index.ts\",\n",
        "    \"./ts/*\": \"./src/*\"\n",
        "  },\n",
        "  \"publishConfig\": {\n",
        "    \"access\": \"public\",\n",
        "    \"provenance\": true\n",
        "  }\n",
        "}\n",
    );
    write_files(dir.path(), &[("package/x/a/package.json", manifest)]);
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1, "a manifest worth the override is drift: {events1:?}");
    let (code2, events2) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    let written = read_text(dir.path(), "package/x/a/package.json");
    let expected = concat!(
        "{\n",
        "  \"name\": \"@example/a\",\n",
        "  \"private\": false,\n",
        "  \"exports\": {\n",
        "    \".\": {\n",
        "      \"types\": \"./dist/index.d.mts\",\n",
        "      \"default\": \"./dist/index.mjs\"\n",
        "    },\n",
        "    \"./ts\": \"./src/index.ts\",\n",
        "    \"./ts/*\": \"./src/*\"\n",
        "  },\n",
        "  \"publishConfig\": {\n",
        "    \"access\": \"public\",\n",
        "    \"provenance\": true,\n",
        "    \"exports\": {\n",
        "      \".\": {\n",
        "        \"types\": \"./dist/index.d.mts\",\n",
        "        \"default\": \"./dist/index.mjs\"\n",
        "      }\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(written, expected, "only publishConfig.exports is added");
    let (code3, events3) = run_config(dir.path(), config, check());
    assert_eq!(code3, 0, "a second check is clean: {events3:?}");
}

#[test]
fn publish_exports_adds_publish_config_when_the_manifest_has_none() {
    let dir = scratch_dir();
    let manifest = concat!(
        "{\n",
        "  \"name\": \"@example/b\",\n",
        "  \"private\": false,\n",
        "  \"exports\": {\n",
        "    \".\": \"./dist/index.mjs\",\n",
        "    \"./ts\": \"./src/index.ts\"\n",
        "  }\n",
        "}\n",
    );
    write_files(dir.path(), &[("package/x/b/package.json", manifest)]);
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let written = read_text(dir.path(), "package/x/b/package.json");
    let expected = concat!(
        "{\n",
        "  \"name\": \"@example/b\",\n",
        "  \"private\": false,\n",
        "  \"exports\": {\n",
        "    \".\": \"./dist/index.mjs\",\n",
        "    \"./ts\": \"./src/index.ts\"\n",
        "  },\n",
        "  \"publishConfig\": {\n",
        "    \"exports\": {\n",
        "      \".\": \"./dist/index.mjs\"\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(written, expected, "publishConfig is created with the stripped exports");
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn publish_exports_skips_private_packages_and_maps_without_omitted_subpaths() {
    let dir = scratch_dir();
    let private = concat!(
        "{\n",
        "  \"name\": \"@example/private\",\n",
        "  \"private\": true,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" }\n",
        "}\n",
    );
    let built_only = concat!(
        "{\n",
        "  \"name\": \"@example/built\",\n",
        "  \"private\": false,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\" }\n",
        "}\n",
    );
    let string_exports = concat!(
        "{\n",
        "  \"name\": \"@example/string\",\n",
        "  \"private\": false,\n",
        "  \"exports\": \"./dist/index.mjs\"\n",
        "}\n",
    );
    write_files(
        dir.path(),
        &[
            ("package/x/private/package.json", private),
            ("package/x/built/package.json", built_only),
            ("package/x/string/package.json", string_exports),
        ],
    );
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 0, "nothing to change: {events1:?}");
    let (code2, events2) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    assert_eq!(read_text(dir.path(), "package/x/private/package.json"), private);
    assert_eq!(read_text(dir.path(), "package/x/built/package.json"), built_only);
    assert_eq!(read_text(dir.path(), "package/x/string/package.json"), string_exports);
}

#[test]
fn publish_exports_rewrites_a_stale_override_without_touching_the_other_members() {
    let dir = scratch_dir();
    let stale = concat!(
        "{\n",
        "  \"name\": \"@example/stale\",\n",
        "  \"private\": false,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" },\n",
        "  \"publishConfig\": {\n",
        "    \"access\": \"public\",\n",
        "    \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" }\n",
        "  }\n",
        "}\n",
    );
    write_files(dir.path(), &[("package/x/stale/package.json", stale)]);
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let written = read_text(dir.path(), "package/x/stale/package.json");
    let expected = concat!(
        "{\n",
        "  \"name\": \"@example/stale\",\n",
        "  \"private\": false,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" },\n",
        "  \"publishConfig\": {\n",
        "    \"access\": \"public\",\n",
        "    \"exports\": {\n",
        "      \".\": \"./dist/index.mjs\"\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(written, expected);
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn publish_exports_finds_a_publish_config_that_is_not_an_object_and_writes_nothing() {
    let dir = scratch_dir();
    let bad_shape = concat!(
        "{\n",
        "  \"name\": \"@example/bad\",\n",
        "  \"private\": false,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" },\n",
        "  \"publishConfig\": \"nonsense\"\n",
        "}\n",
    );
    let good = concat!(
        "{\n",
        "  \"name\": \"@example/good\",\n",
        "  \"private\": false,\n",
        "  \"exports\": { \".\": \"./dist/index.mjs\", \"./ts\": \"./src/index.ts\" }\n",
        "}\n",
    );
    write_files(
        dir.path(),
        &[
            ("package/x/bad/package.json", bad_shape),
            ("package/x/good/package.json", good),
        ],
    );
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "manifest-shape"), 1, "{events1:?}");
    let findings: Vec<&str> = events1
        .iter()
        .filter(|event| return event.code == "manifest-shape")
        .map(|event| return event.message.as_str())
        .collect();
    assert!(
        findings[0].contains("package/x/bad/package.json")
            && findings[0].contains("\"nonsense\""),
        "{findings:?}"
    );
    assert_eq!(read_text(dir.path(), "package/x/bad/package.json"), bad_shape);
    assert_eq!(
        read_text(dir.path(), "package/x/good/package.json"),
        good,
        "a failing run writes nothing"
    );
}

#[test]
fn publish_exports_manages_a_manifest_that_omits_private() {
    let dir = scratch_dir();
    let manifest = concat!(
        "{\n",
        "  \"name\": \"@example/c\",\n",
        "  \"exports\": {\n",
        "    \".\": \"./dist/index.mjs\",\n",
        "    \"./ts\": \"./src/index.ts\"\n",
        "  }\n",
        "}\n",
    );
    write_files(dir.path(), &[("package/x/c/package.json", manifest)]);
    let config = r#"{"rules": [{"kind": "publish-exports", "id": "publish",
        "manifests": ["package/*/*/package.json"]}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let written = read_text(dir.path(), "package/x/c/package.json");
    let expected = concat!(
        "{\n",
        "  \"name\": \"@example/c\",\n",
        "  \"exports\": {\n",
        "    \".\": \"./dist/index.mjs\",\n",
        "    \"./ts\": \"./src/index.ts\"\n",
        "  },\n",
        "  \"publishConfig\": {\n",
        "    \"exports\": {\n",
        "      \".\": \"./dist/index.mjs\"\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(written, expected);
}

#[test]
fn mise_path_list_lists_sorted_non_empty_directories_only() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("package/b/c/node_modules/.bin/tool", "x"),
            ("package/a/c/node_modules/.bin/tool", "x"),
        ],
    );
    fs::create_dir_all(dir.path().join("package/z/c/node_modules/.bin")).expect("empty bin");
    let config = r##"{"rules": [{"kind": "mise-path-list", "id": "bin", "output": ".config/mise/conf.d/10-bin.local.toml",
        "directories": ["package/*/*/node_modules/.bin"], "header": "# generated\n"}]}"##;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let text = read_text(dir.path(), ".config/mise/conf.d/10-bin.local.toml");
    assert_eq!(
        text,
        "# generated\n[env]\n_.path = [\n  \"package/a/c/node_modules/.bin\",\n  \"package/b/c/node_modules/.bin\",\n]\n"
    );
}

#[test]
fn mise_path_list_escapes_control_characters_and_quotes_in_toml_strings() {
    let dir = scratch_dir();
    let bin_dir = "package/a\u{1}\r\"\\/b/node_modules/.bin";
    write_files(dir.path(), &[(&format!("{bin_dir}/tool"), "x")]);
    let config = r##"{"rules": [{"kind": "mise-path-list", "id": "bin", "output": ".config/mise/conf.d/10-bin.local.toml",
        "directories": ["package/*/*/node_modules/.bin"]}]}"##;
    let (code, events) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    let text = read_text(dir.path(), ".config/mise/conf.d/10-bin.local.toml");
    assert!(text.contains("\\u0001"), "{text:?}");
    assert!(text.contains("\\r"), "{text:?}");
    assert!(text.contains("\\\""), "{text:?}");
    assert!(text.contains("\\\\"), "{text:?}");
    let document: toml_edit::DocumentMut = text
        .parse()
        .expect("the generated file is valid TOML");
    let env = document.get("env").expect("the env table");
    let path_list = env
        .get("_")
        .and_then(|dotted| return dotted.get("path"))
        .expect("the dotted _.path key");
    let array = path_list.as_array().expect("an array of paths");
    let listed: Vec<&str> = array.iter().filter_map(|value| return value.as_str()).collect();
    assert_eq!(listed, [bin_dir]);
}

#[test]
fn directory_path_list_lists_sorted_non_empty_directories_only() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            ("package/b/c/node_modules/.bin/tool", "x"),
            ("package/a/c/node_modules/.bin/tool", "x"),
        ],
    );
    fs::create_dir_all(dir.path().join("package/z/c/node_modules/.bin")).expect("empty bin");
    let config = r##"{"rules": [{"kind": "directory-path-list", "id": "bin", "output": ".cache/package-bin-dirs.json",
        "directories": ["package/*/*/node_modules/.bin"]}]}"##;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let text = read_text(dir.path(), ".cache/package-bin-dirs.json");
    assert_eq!(
        text,
        "[\n  \"package/a/c/node_modules/.bin\",\n  \"package/b/c/node_modules/.bin\"\n]\n"
    );
}

#[test]
fn directory_path_list_writes_an_empty_json_array_when_nothing_matches() {
    let dir = scratch_dir();
    let config = r##"{"rules": [{"kind": "directory-path-list", "id": "bin", "output": ".cache/package-bin-dirs.json",
        "directories": ["package/*/*/node_modules/.bin"]}]}"##;
    let (code, events) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    assert_eq!(
        read_text(dir.path(), ".cache/package-bin-dirs.json"),
        "[]\n"
    );
}

#[test]
fn directory_path_list_escapes_control_characters_and_quotes_in_json_strings() {
    let dir = scratch_dir();
    let bin_dir = "package/a\u{1}\r\"\\/b/node_modules/.bin";
    write_files(dir.path(), &[(&format!("{bin_dir}/tool"), "x")]);
    let config = r##"{"rules": [{"kind": "directory-path-list", "id": "bin", "output": ".cache/package-bin-dirs.json",
        "directories": ["package/*/*/node_modules/.bin"]}]}"##;
    let (code, events) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    let text = read_text(dir.path(), ".cache/package-bin-dirs.json");
    assert!(text.contains("\\u0001"), "{text:?}");
    assert!(text.contains("\\r"), "{text:?}");
    assert!(text.contains("\\\""), "{text:?}");
    assert!(text.contains("\\\\"), "{text:?}");
    let listed: Vec<String> =
        serde_json::from_str(&text).expect("the generated file is valid JSON");
    assert_eq!(listed, [bin_dir]);
}

#[test]
fn split_lines_splits_overflow_on_paragraph_boundaries_and_prunes_stale_chunks() {
    let dir = scratch_dir();
    let source = concat!(
        "AAA:\n first rule line.\n\n",
        "BBB:\n second rule line one,\n second rule line two.\n\n",
        "CCC:\n third rule line.\n\n",
        "DDD:\n fourth rule line.\n",
    );
    write_files(
        dir.path(),
        &[
            ("AGENTS.md", source),
            (".agents/rules/agents-overflow-99.md", "stale chunk\n"),
            (".agents/rules/custom-handwritten.md", "keep me\n"),
        ],
    );
    // skipBytes = 42 lands inside BBB (after "second rule line one,\n"), so overflow backs up to BBB:.
    let config = r#"{"rules": [{"kind": "split-lines", "id": "overflow", "source": "AGENTS.md",
        "directory": ".agents/rules", "prefix": "agents-overflow-", "suffix": ".md",
        "skipBytes": 42, "maxBytes": 90,
        "header": {"concat": ["part ", {"var": "part"}, "/", {"var": "total"}, "\n"]}}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1, "{events1:?}");
    let (code2, events2) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    let part1 = read_text(dir.path(), ".agents/rules/agents-overflow-01.md");
    let part2 = read_text(dir.path(), ".agents/rules/agents-overflow-02.md");
    assert!(part1.len() <= 90, "part1 len {}", part1.len());
    assert!(part2.len() <= 90, "part2 len {}", part2.len());
    assert!(
        part1.starts_with("part 1/2\nBBB:\n"),
        "overflow backs up to BBB paragraph: {part1:?}"
    );
    assert!(
        part1.contains("CCC:\n third rule line.\n"),
        "part1 includes CCC: {part1:?}"
    );
    assert!(
        part2.starts_with("part 2/2\nDDD:\n"),
        "part2 starts cleanly at DDD: {part2:?}"
    );
    assert!(
        !dir.path()
            .join(".agents/rules/agents-overflow-99.md")
            .exists(),
        "stale owned chunk is pruned"
    );
    assert_eq!(
        read_text(dir.path(), ".agents/rules/custom-handwritten.md"),
        "keep me\n",
        "unowned sibling rule survives"
    );
    let (code3, events3) = run_config(dir.path(), config, check());
    assert_eq!(code3, 0, "{events3:?}");

    // When source shrinks below skipBytes, all owned overflow chunks are pruned while siblings survive.
    write_files(dir.path(), &[("AGENTS.md", "short\n")]);
    let (code4, events4) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code4, 0, "{events4:?}");
    assert!(!dir.path().join(".agents/rules/agents-overflow-01.md").exists());
    assert!(!dir.path().join(".agents/rules/agents-overflow-02.md").exists());
    assert_eq!(
        read_text(dir.path(), ".agents/rules/custom-handwritten.md"),
        "keep me\n"
    );
}

#[test]
fn split_lines_preserves_fenced_code_blocks_and_handles_no_blank_lines() {
    let dir = scratch_dir();
    let fenced = concat!(
        "intro\n\n",
        "```txt\nline1\n\nline2\n```\n\n",
        "after\n",
    );
    write_files(dir.path(), &[("DOC.md", fenced)]);
    let config = r#"{"rules": [{"kind": "split-lines", "id": "doc", "source": "DOC.md",
        "directory": "out", "prefix": "p-", "suffix": ".md", "maxBytes": 25}]}"#;
    let (code1, events1) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    let p1 = read_text(dir.path(), "out/p-01.md");
    let p2 = read_text(dir.path(), "out/p-02.md");
    let p3 = read_text(dir.path(), "out/p-03.md");
    assert_eq!(p1, "intro\n");
    assert_eq!(p2, "```txt\nline1\n\nline2\n```\n");
    assert_eq!(p3, "after\n");

    // No blank lines before skipBytes falls back to exact line boundary rather than re-emitting byte 0.
    let dense = "line-a\nline-b\nline-c\nline-d\n";
    write_files(dir.path(), &[("DENSE.md", dense)]);
    let dense_config = r#"{"rules": [{"kind": "split-lines", "id": "dense", "source": "DENSE.md",
        "directory": "dense-out", "prefix": "d-", "suffix": ".md", "skipBytes": 14, "maxBytes": 50}]}"#;
    let (code2, events2) = run_config(dir.path(), dense_config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    assert_eq!(read_text(dir.path(), "dense-out/d-01.md"), "line-c\nline-d\n");
}

#[test]
fn split_lines_refuses_missing_source_and_oversized_header_or_line() {
    let dir = scratch_dir();
    let missing_config = r#"{"rules": [{"kind": "split-lines", "id": "m", "source": "NONE.md",
        "directory": "out", "prefix": "p-", "suffix": ".md", "maxBytes": 100}]}"#;
    let (code1, events1) = run_config(dir.path(), missing_config, check());
    assert_eq!(code1, 1, "{events1:?}");
    assert_eq!(count_code(&events1, "input-missing"), 1, "{events1:?}");

    write_files(dir.path(), &[("BIG.md", "0123456789abcdef\n")]);
    let tiny_line_config = r#"{"rules": [{"kind": "split-lines", "id": "l", "source": "BIG.md",
        "directory": "out", "prefix": "p-", "suffix": ".md", "maxBytes": 10}]}"#;
    let (code2, events2) = run_config(dir.path(), tiny_line_config, check());
    assert_eq!(code2, 1, "{events2:?}");
    assert_eq!(count_code(&events2, "chunk-too-large"), 1, "{events2:?}");

    let tiny_header_config = r#"{"rules": [{"kind": "split-lines", "id": "h", "source": "BIG.md",
        "directory": "out", "prefix": "p-", "suffix": ".md", "maxBytes": 10,
        "header": "header longer than ten bytes\n"}]}"#;
    let (code3, events3) = run_config(dir.path(), tiny_header_config, check());
    assert_eq!(code3, 1, "{events3:?}");
    assert_eq!(count_code(&events3, "chunk-too-large"), 1, "{events3:?}");
}

#[test]
fn a_kind_whose_library_is_not_linked_warns_and_is_not_drift() {
    let dir = scratch_dir();
    let config = r#"{"rules": [{"kind": "browserslist", "id": "bl", "source": ".browserslistrc", "output": "out.json", "lock": "lock.json"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(count_code(&events1, "kind-not-wired"), 1);
}
