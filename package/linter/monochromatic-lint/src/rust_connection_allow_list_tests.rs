//! What:
//!  Controls for when the connection rule reports an allow entry as dead.
//! Why:
//!  A run over a few files reads only part of a package,
//!  so it must not call an entry dead while files under it went unread,
//!  and a run that read all of them must still report a dead entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('applyAllowList', () => { /* partial and complete runs */ });
//! ```

/// Import the rule identifier the dead entry carries.
use super::RULE;
/// Import the shared invocation fixture helpers.
use crate::run_test_support::{
    codes,
    records,
    run,
    write,
};
/// Import the disposable fixture folder.
use crate::test_fs::Fixture;

/// Config with one allow entry naming a folder or file.
fn config_for(path: &str) -> String {
    return format!(
        r#"[{{ "files": ["**/*.rs"], "rules": {{ "rust/only-the-library-takes-connections": {{ "severity": "error", "allow": [{{ "path": "{path}", "reason": "the shared library" }}] }} }} }}]"#
    );
}

/// A listener already in the fixture,
/// so the entry is not dead when read.
const LISTENER: &str = "fn f() { let _ = std::net::TcpListener::bind(\"127.0.0.1:0\"); }\n";

/// A run over one file,
/// over several files of one package
/// or over a folder above the entry reports no entry whose files it did not read whole.
#[test]
fn a_partial_run_reports_no_allow_entry_whose_files_it_did_not_read_whole() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        config_for("src/allowed").as_str(),
    );
    write(&fixture.path, "src/allowed/quiet.rs", "fn f() {}\n");
    write(&fixture.path, "src/allowed/nested/listener.rs", LISTENER);
    write(&fixture.path, "src/other.rs", "fn f() {}\n");
    write(&fixture.path, "src/other_two.rs", "fn f() {}\n");

    let one = run(&fixture.path, &["src/other.rs"], "");
    assert_eq!(one.exit_code, 0, "{}", one.stdout);
    assert_eq!(one.stdout, "");

    let several = run(
        &fixture.path,
        &["src/allowed/quiet.rs", "src/other.rs", "src/other_two.rs"],
        "",
    );
    assert_eq!(several.exit_code, 0, "{}", several.stdout);
    assert_eq!(several.stdout, "");

    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        config_for("src/one/listener.rs").as_str(),
    );
    write(&fixture.path, "src/one/listener.rs", LISTENER);
    let file_entry = run(&fixture.path, &["src/other.rs"], "");
    assert_eq!(file_entry.exit_code, 0, "{}", file_entry.stdout);
    assert_eq!(file_entry.stdout, "");
}

/// A run that read every Rust file below an entry and found no listener still reports it.
#[test]
fn a_run_that_read_every_rust_file_below_an_entry_reports_a_dead_entry() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        config_for("src/allowed").as_str(),
    );
    write(&fixture.path, "src/allowed/quiet.rs", "fn f() {}\n");
    write(&fixture.path, "src/allowed/nested/empty.rs", "fn f() {}\n");
    let whole = run(&fixture.path, &["src"], "");
    assert_eq!(whole.exit_code, 1, "{}", whole.stdout);
    assert_eq!(codes(whole.stdout.as_str()), [String::from(RULE)]);
    let found: Vec<serde_json::Value> = records(whole.stdout.as_str());
    assert!(
        found[0]["message"]
            .as_str()
            .expect("message")
            .contains("src/allowed")
    );
}

/// An entry whose path does not exist at all is reported in every run,
/// even a partial one.
#[test]
fn an_allow_entry_whose_path_does_not_exist_is_reported_in_a_partial_run() {
    let fixture: Fixture = Fixture::new();
    write(
        &fixture.path,
        "monochromatic-lint.config.jsonc",
        config_for("src/missing.rs").as_str(),
    );
    write(&fixture.path, "src/other.rs", "fn f() {}\n");
    let partial = run(&fixture.path, &["src/other.rs"], "");
    assert_eq!(partial.exit_code, 1, "{}", partial.stdout);
    assert_eq!(codes(partial.stdout.as_str()), [String::from(RULE)]);
    let found: Vec<serde_json::Value> = records(partial.stdout.as_str());
    assert!(
        found[0]["message"]
            .as_str()
            .expect("message")
            .contains("src/missing.rs")
    );
}
