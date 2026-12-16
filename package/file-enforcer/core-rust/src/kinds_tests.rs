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
use crate::test_support::{count_code, read_text, run_config, scratch_dir, write_files};
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Check mode with no expected directory.
fn check() -> RunMode {
    return RunMode::Check { expected_dir: None };
}

#[test]
fn concat_joins_parts_sets_the_mode_and_converges() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("pre.md", "preamble\n\n"), ("AGENTS.md", "body\n")]);
    let config = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "mode": "0600",
        "parts": [{"file": "pre.md"}, {"file": "AGENTS.md"}]}]}"#;
    let (code1, _) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1, "a missing output is drift");
    let (code2, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0);
    assert_eq!(read_text(dir.path(), "CLAUDE.md"), "preamble\n\nbody\n");
    let mode = fs::metadata(dir.path().join("CLAUDE.md")).expect("exists").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let (code3, events3) = run_config(dir.path(), config, check());
    assert_eq!(code3, 0, "{events3:?}");
}

#[test]
fn mode_only_repairs_an_existing_file_and_never_creates_one() {
    let dir = scratch_dir();
    let config = r#"{"rules": [{"kind": "mode-only", "id": "m", "path": "secret.txt", "mode": "0600"}]}"#;
    let (code1, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code1, 0);
    assert!(!dir.path().join("secret.txt").exists());
    write_files(dir.path(), &[("secret.txt", "x")]);
    fs::set_permissions(dir.path().join("secret.txt"), fs::Permissions::from_mode(0o644)).expect("chmod");
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 1);
    assert_eq!(count_code(&events2, "drift-mode"), 1, "{events2:?}");
    run_config(dir.path(), config, RunMode::Write);
    let mode = fs::metadata(dir.path().join("secret.txt")).expect("exists").permissions().mode() & 0o777;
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
            ("package/a/b/package.json", r#"{"license": "LGPL-3.0-or-later"}"#),
            ("package/c/d/Cargo.toml", "[package]\nlicense = \"MIT\"\n"),
            ("package/c/d/LICENSES/GPL-3.0-or-later.txt", "old"),
            ("package/c/d/LICENSES/MIT.txt", "hand kept"),
            ("package/c/d/node_modules/e/package.json", r#"{"license": "LGPL-3.0-or-later"}"#),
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
    assert_eq!(read_text(dir.path(), "package/a/b/LICENSES/GPL-3.0-or-later.txt"), "gpl");
    assert_eq!(read_text(dir.path(), "package/a/b/LICENSES/LGPL-3.0-or-later.txt"), "lgpl");
    assert!(!dir.path().join("package/c/d/LICENSES/GPL-3.0-or-later.txt").exists(), "owned stale text is pruned");
    assert_eq!(read_text(dir.path(), "package/c/d/LICENSES/MIT.txt"), "hand kept");
    assert!(!dir.path().join("package/c/d/node_modules/e/LICENSES").exists(), "the glob is exactly two levels deep");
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
                "package/other/matcher": "Copyright (c) Another Author"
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
            ("package/a/b/package.json", r#"{"license": "LGPL-3.0-or-later"}"#),
            ("package/a/b/LICENSES/MIT.txt", "the expression no longer names MIT"),
        ],
    );
    let (code1, events1) = run_config(dir.path(), package_texts_config(), RunMode::Write);
    assert_eq!(code1, 0, "{events1:?}");
    assert!(
        !dir.path().join("package/a/b/LICENSES/MIT.txt").exists(),
        "the text is owned, so dropping the id removes it"
    );
    assert_eq!(read_text(dir.path(), "package/a/b/LICENSES/LGPL-3.0-or-later.txt"), "lgpl");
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
    let config = r#"{"rules": [{"kind": "mirror", "id": "m", "from": "src", "to": ".claude/skills"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 1);
    assert!(count_code(&events1, "drift-extra-directory") >= 1, "{events1:?}");
    let (code2, events2) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0, "{events2:?}");
    assert_eq!(read_text(dir.path(), ".claude/skills/one/SKILL.md"), "one");
    assert_eq!(read_text(dir.path(), ".claude/skills/two.md"), "two");
    assert!(!dir.path().join(".claude/skills/gone").exists());
    assert!(!dir.path().join(".claude/skills/.agents-mirror-manifest.json").exists());
    assert_eq!(read_text(dir.path(), ".claude/other/keep.txt"), "keep", "a sibling of the target is never touched");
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
    assert!(!dir.path().join("dst").exists(), "a failing run writes nothing");
    fs::remove_file(dir.path().join("src/link.md")).expect("remove");
    write_files(dir.path(), &[("dst/a.md", "a")]);
    std::os::unix::fs::symlink("../outside.txt", dir.path().join("dst/planted.md")).expect("symlink");
    let (code2, _) = run_config(dir.path(), config, RunMode::Write);
    assert_eq!(code2, 0);
    assert!(fs::symlink_metadata(dir.path().join("dst/planted.md")).is_err(), "the link is removed as a link");
    assert_eq!(read_text(dir.path(), "outside.txt"), "outside", "the link target is never touched");
}

#[test]
fn toml_keys_sets_guarded_keys_appends_blocks_and_keeps_comments() {
    let dir = scratch_dir();
    let manifest = "# my crate\n[package]\nname = \"a\"\nedition = \"2021\" # old\nlicense = \"MIT\"\n\n[lints.clippy]\nimplicit_return = \"warn\"\n";
    write_files(dir.path(), &[("package/x/y/Cargo.toml", manifest), ("package/x/z/Cargo.toml", "[package]\nname = \"z\"\n"),
        ("block.toml", "[workspace]\n")]);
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
    assert!(first.contains("edition = \"2024\" # old"), "the trailing comment survives: {first}");
    assert!(first.contains("license = \"LGPL-3.0-or-later\""), "{first}");
    assert!(first.contains("implicit_return = \"deny\""), "{first}");
    assert!(first.contains("homepage = \"https://example/tree/package/x/y\""), "{first}");
    assert!(!first.contains("publish"), "a key whose guard is absent is not added: {first}");
    assert!(first.ends_with("\n[workspace]\n"), "{first}");
    assert!(read_text(dir.path(), "package/x/z/Cargo.toml").contains("edition = \"2024\""));
    let (code2, events2) = run_config(dir.path(), config, check());
    assert_eq!(code2, 0, "{events2:?}");
}

#[test]
fn mise_path_list_lists_sorted_non_empty_directories_only() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[("package/b/c/node_modules/.bin/tool", "x"), ("package/a/c/node_modules/.bin/tool", "x")],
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
fn a_kind_whose_library_is_not_linked_warns_and_is_not_drift() {
    let dir = scratch_dir();
    let config = r#"{"rules": [{"kind": "browserslist", "id": "bl", "source": ".browserslistrc", "output": "out.json", "lock": "lock.json"}]}"#;
    let (code1, events1) = run_config(dir.path(), config, check());
    assert_eq!(code1, 0, "{events1:?}");
    assert_eq!(count_code(&events1, "kind-not-wired"), 1);
}
