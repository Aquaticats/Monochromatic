//! What:
//!     Real-call controls for reading the called package in a workspace with `default-members`.
//! Why:
//!     `cargo tree` must select the called package itself instead of the workspace's default members.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-workspace-package-selection.test.ts: call a root workspace package with default-members
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The controls need disposable workspace crates and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` writes workspace manifests and member sources.
/// Why:
///     Each control needs a root package,
///     a sibling member and one workspace lockfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture folders and manifests are joined and passed to the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Output` holds a process's streams and status.
/// Why:
///     Every control asserts stdout,
///     stderr and the exact exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     `generate_lockfile`,
///     `fixture_folder`,
///     `run_tool` and `SUCCESS_STATUS` are the shared fixture and runner helpers.
/// Why:
///     The controls use real Cargo locks and real invocations of the built command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generateLockfile, fixtureFolder, runTool, SUCCESS_STATUS } from './support/mod.ts';
/// ```
use support::{
    SUCCESS_STATUS,
    fixture_folder,
    generate_lockfile,
    run_tool,
};

/// What:
///     The library source with a plain function and Tokio timer and flavor probes.
/// Why:
///     The default-members controls check that plain calls work and which runtime flavor is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAVOR_SOURCE = `
///   export function plain() { return 'sync'; }
///   export async function flavor() { return String(tokio.runtime.Handle.current().runtimeFlavor()); }
///   export async function sleepy() { await tokio.time.sleep(1); return 'slept'; }
/// `;
/// ```
const FLAVOR_SOURCE: &str = "use std::time::Duration;\n\npub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn flavor() -> String {\n    return format!(\"{:?}\", tokio::runtime::Handle::current().runtime_flavor());\n}\n\npub async fn sleepy() -> String {\n    tokio::time::sleep(Duration::from_millis(1)).await;\n    return String::from(\"slept\");\n}\n";

/// What:
///     The minimal sibling library source.
/// Why:
///     A workspace default-members sibling only needs to be a valid package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMBER_SOURCE = `export function noop() {}`;
/// ```
const MEMBER_SOURCE: &str = "pub fn noop() {}\n";

/// What:
///     Converts a UTF-8 fixture path to text for a tool argument.
/// Why:
///     Fixture paths live under Cargo's UTF-8 target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> &str {
    // `to_str` succeeds for UTF-8 paths, which all Cargo target fixture paths are.
    return path.to_str().expect("the fixture path is UTF-8");
}

/// What:
///     Writes one package manifest and library source into a chosen folder.
/// Why:
///     The default-members workspace needs exact root and member manifests before one lock is generated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePackage(folder: string, manifest: string, source: string): void {
///   mkdirSync(join(folder, 'src'), { recursive: true });
///   writeFileSync(join(folder, 'Cargo.toml'), manifest);
///   writeFileSync(join(folder, 'src/lib.rs'), source);
/// }
/// ```
fn write_package(
    folder: &Path,
    manifest: &str,
    source: &str,
) {
    fs::create_dir_all(folder.join("src")).expect("create fixture source folder");
    fs::write(folder.join("Cargo.toml"), manifest).expect("write fixture manifest");
    fs::write(folder.join("src").join("lib.rs"), source).expect("write fixture source");
}

/// What:
///     Builds a workspace root package with one sibling member and generates its lockfile.
/// Why:
///     The default-members controls need one root package whose own graph excludes or includes a sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeDefaultMembersCrate(label: string, defaultMembers: string): string {
///   const root = fixtureFolder(label);
///   writePackage(root, rootManifest, FLAVOR_SOURCE);
///   writePackage(join(root, 'other'), memberManifest, MEMBER_SOURCE);
///   generateLockfile(join(root, 'Cargo.toml'));
///   return join(root, 'Cargo.toml');
/// }
/// ```
fn make_default_members_crate(
    label: &str,
    default_members: &str,
) -> (tempfile::TempDir, PathBuf) {
    // `folder` is the disposable workspace root folder.
    let folder = fixture_folder(label);
    // `root_manifest` names a root package with Tokio's current-thread features.
    let root_manifest: String = format!(
        "[package]\nname = \"dm-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\nmembers = [\".\", \"other\"]\ndefault-members = [{}]\nresolver = \"2\"\n\n[dependencies]\ntokio = {{ version = \"1\", features = [\"rt\", \"time\"] }}\n",
        default_members
    );
    write_package(folder.path(), &root_manifest, FLAVOR_SOURCE);
    // `member_manifest` names the sibling package.
    let member_manifest: String =
        "[package]\nname = \"dm-other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n".to_string();
    write_package(
        &folder.path().join("other"),
        &member_manifest,
        MEMBER_SOURCE,
    );
    // `manifest` is the root package manifest used for lock generation and calls.
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    generate_lockfile(&manifest);
    return (folder, manifest);
}

/// What:
///     Checks that a root package excluded by `default-members` gets its own Tokio graph.
/// Why:
///     Without `--package`,
///     Cargo lists only the default member and every call gets a false graph warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [manifest, 'plain'])).toEqual({ status: 0, stdout: 'sync\n', stderr: '' });
/// expect(runTool(root, [manifest, 'sleepy'])).toEqual({ status: 0, stdout: 'slept\n', stderr: '' });
/// expect(runTool(root, [manifest, 'flavor'])).toEqual({ status: 0, stdout: 'CurrentThread\n', stderr: '' });
/// ```
#[test]
fn a_root_package_excluded_by_default_members_uses_its_own_tokio_graph() {
    // `(folder, manifest)` is the default-members workspace with `other` selected by default.
    let (folder, manifest) = make_default_members_crate("dm-exclude", "\"other\"");
    for (function, expected_stdout) in [
        ("plain", "sync\n"),
        ("sleepy", "slept\n"),
        ("flavor", "CurrentThread\n"),
    ] {
        // `output` is the real call of one function on the excluded root package.
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "{function} printed no graph diagnostic"
        );
    }
}

/// What:
///     Checks that a sibling in `default-members` does not contribute its Tokio features to the root package.
/// Why:
///     Reading the root package itself must keep the root's current-thread feature set despite a multi-thread sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [manifest, 'flavor'])).toEqual({ status: 0, stdout: 'CurrentThread\n', stderr: '' });
/// expect(runTool(root, [manifest, 'sleepy'])).toEqual({ status: 0, stdout: 'slept\n', stderr: '' });
/// ```
#[test]
fn a_default_members_sibling_feature_does_not_select_multi_thread() {
    // `(folder, manifest)` is the workspace whose default members include a multi-thread sibling.
    let (folder, manifest) = make_default_members_crate("dm-both", "\".\", \"other\"");
    // `member_manifest` is replaced to enable multi-thread Tokio in the sibling.
    let member_manifest: String = "[package]\nname = \"dm-other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt-multi-thread\"] }\n".to_string();
    fs::write(
        folder.path().join("other").join("Cargo.toml"),
        member_manifest,
    )
    .expect("write multi-thread sibling manifest");
    generate_lockfile(&manifest);
    // `flavor` is called on the root package whose own Tokio features stay current-thread.
    let flavor: Output = run_tool(folder.path(), &[path_text(&manifest), "flavor"]);
    assert_eq!(
        flavor.status.code(),
        Some(SUCCESS_STATUS),
        "flavor failed: {}",
        String::from_utf8_lossy(&flavor.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&flavor.stdout), "CurrentThread\n");
    assert_eq!(String::from_utf8_lossy(&flavor.stderr), "");
    // `sleepy` proves the root package's Tokio timer still waits on the selected runtime.
    let sleepy: Output = run_tool(folder.path(), &[path_text(&manifest), "sleepy"]);
    assert_eq!(
        sleepy.status.code(),
        Some(SUCCESS_STATUS),
        "sleepy failed: {}",
        String::from_utf8_lossy(&sleepy.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&sleepy.stdout), "slept\n");
    assert_eq!(String::from_utf8_lossy(&sleepy.stderr), "");
}
