//! What:
//! The controls of the `install` verb that need the whole command:
//! an install whose tools all stand must build no HTTP client.
//! Why:
//! The client loads the system's root certificates and starts a runtime,
//! and work no request needs must not pay for either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test('an install with nothing to do builds no HTTP client', () => { ... });
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports the marker writer a finished archive copy carries.
use crate::toolchain::archive_staging::write_complete_marker;
/// Imports the stand-in program writer.
use crate::toolchain::fakes::write_executable;
/// Imports the installer's directories.
use crate::toolchain::layout::tool_install_dir;
/// Imports the lock reader and renderer.
use crate::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// Imports the scope types and the repository scope builder.
use crate::toolchain::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    repo_scope,
};
/// Imports the programs record name.
use crate::toolchain::the_programs_a_finished_install_recorded::PROGRAMS_RECORD;

/// Imports the verb itself from the parent module.
use super::install_verb;
/// Imports the client build controls from the network seam.
use crate::toolchain::http::{
    client_builds_in_this_test,
    connect_or_explain,
    reset_client_builds_in_this_test,
};

/// The tool id the fixture plan and lock name.
const THE_TOOL_ID: &str = "fixture-tool";

/// The version the fixture lock pins.
const THE_TOOL_VERSION: &str = "1.0.0";

/// The program the fixture entry declares.
const THE_TOOL_BIN: &str = "fixture-tool";

/// What:
/// Builds a checkout whose one locked archive tool already stands in its home.
/// Why:
/// The measured call is the in-sync install every checkout with nothing missing runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anInSyncCheckout(): [TempDir, Scope, EnvMap]
/// ```
fn an_in_sync_checkout() -> (tempfile::TempDir, Scope, EnvMap) {
    let directory: tempfile::TempDir = crate::test_scratch::scratch();
    let home: PathBuf = directory.path().join("home");
    let work: PathBuf = directory.path().join("work");
    fs::create_dir_all(&home).expect("make the fixture home");
    fs::create_dir_all(&work).expect("make the fixture worktree");
    let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope: Scope = repo_scope(&work, &env).expect("make the fixture scope");
    let plan: String = format!(
        r#"{{"schemaVersion": 1, "tools": {{"{THE_TOOL_ID}": {{"request": "github:example/{THE_TOOL_ID}@{THE_TOOL_VERSION}", "route": "archive", "bins": ["{THE_TOOL_BIN}"]}}}}}}"#
    );
    fs::write(&scope.plan_file, plan).expect("write the fixture plan");
    let digest: String = "0".repeat(64);
    let lock_body: String = format!(
        r#"{{"schemaVersion": 1, "tools": {{"{THE_TOOL_ID}": {{"request": "github:example/{THE_TOOL_ID}@{THE_TOOL_VERSION}", "version": "{THE_TOOL_VERSION}", "route": "archive", "bins": ["{THE_TOOL_BIN}"], "env": {{}}, "options": {{}}, "artifacts": {{"linux-x64": {{"url": "https://example.invalid/{THE_TOOL_ID}-{THE_TOOL_VERSION}.tar.gz", "sha256": "{digest}"}}}}}}}}}}"#
    );
    let parsed = parse_lock(ScopeKind::Repo, &lock_body, "the fixture lock")
        .expect("the fixture lock parses");
    fs::write(&scope.lock_file, render_lock(&parsed.lock)).expect("write the fixture lock");
    let version_dir: PathBuf =
        tool_install_dir(&scope.toolchain_root, THE_TOOL_ID, THE_TOOL_VERSION)
            .expect("a plain version directory");
    write_executable(&version_dir.join("bin").join(THE_TOOL_BIN));
    fs::write(
        version_dir.join(PROGRAMS_RECORD),
        format!("{THE_TOOL_BIN}\n"),
    )
    .expect("write the programs record");
    write_complete_marker(&version_dir, THE_TOOL_ID, THE_TOOL_VERSION, &digest)
        .expect("write the completion marker");
    return (directory, scope, env);
}

/// What:
/// `install --frozen-lockfile` in a checkout whose only tool already stands builds no HTTP client.
/// Why:
/// The client and its certificates are work that only a request needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an install with nothing to do builds no HTTP client', () => { ... });
/// ```
#[test]
fn an_install_with_nothing_to_do_builds_no_http_client() {
    let (_directory, scope, env) = an_in_sync_checkout();
    let matches = crate::toolchain::commands::build_command()
        .find_subcommand("install")
        .expect("an install verb")
        .clone()
        .try_get_matches_from(["install", "--frozen-lockfile"])
        .expect("the install arguments parse");
    reset_client_builds_in_this_test();
    let status: i32 = install_verb(&matches, &scope, &env);
    let builds: usize = client_builds_in_this_test();
    assert_eq!(status, 0, "the in-sync install succeeded");
    assert_eq!(builds, 0, "the in-sync install built the HTTP client");
    let _client = connect_or_explain();
    assert_eq!(
        client_builds_in_this_test(),
        1,
        "the count moves when a caller asks for the client"
    );
}
