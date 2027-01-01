//! What:
//!     Real-call controls for Tokio runtime features that would change the called crate's lockfile.
//! Why:
//!     Older Tokio versions add packages when `rt` is enabled,
//!     and a call that works on `main` must keep working on the standard executor with one diagnostic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-runtime-feature-lock.test.ts: call a crate with old-shaped Tokio whose rt feature adds once_cell
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The control needs a disposable crate with a vendored registry source and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` writes the fixture manifest,
///     source,
///     Cargo config and vendored crates.
/// Why:
///     The fixture needs a synthetic Tokio 1.20 package whose `rt` feature adds an unpinned package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture paths are joined and passed to the tool.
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
///     `Command` generates the fixture lockfile from the fixture folder with its Cargo config.
///     Its sibling `Output` holds a process's streams and status.
/// Why:
///     The control needs the vendored source replacement active for lock generation and asserts on call output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
///     `fixture_folder`,
///     `run_tool_with_environment` and `SUCCESS_STATUS` are the shared fixture and runner helpers.
/// Why:
///     The control uses a disposable crate and isolates its Cargo home and build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureFolder, runToolWithEnvironment, SUCCESS_STATUS } from './support/mod.ts';
/// ```
use support::{
    SUCCESS_STATUS,
    fixture_folder,
    run_tool_with_environment,
};

/// What:
///     The library source with a plain function and an async function that need no Tokio API call.
/// Why:
///     Both calls must succeed on the standard executor when the Tokio runtime feature is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE = `export function plain() { return 'sync'; } export async function ready() { return 'ready'; }`;
/// ```
const SOURCE: &str = "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn ready() -> String {\n    return String::from(\"ready\");\n}\n";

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
///     Writes one file under a vendored package folder and its checksum record.
/// Why:
///     Cargo directory sources read `.cargo-checksum.json` and the package manifest and source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeVendoredFile(package: string, relative: string, text: string): void {
///   writeFileSync(join(package, relative), text);
/// }
/// ```
fn write_vendored_file(
    package: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = package.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create vendored package folder");
    }
    fs::write(path, text).expect("write vendored package file");
}

/// What:
///     Creates a synthetic old-shaped Tokio 1.20.0 registry source and its `once_cell` package.
/// Why:
///     The Tokio attempt resolves `once_cell` from the replacement source,
///     and the called lock does not pin it because the called crate enables only `time`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOldShapedTokio(folder: string): void {
///   writeVendoredFile(vendor, 'tokio/Cargo.toml', '[package] name = "tokio" version = "1.20.0" ... rt = ["once_cell"] ...');
///   writeVendoredFile(vendor, 'tokio/src/lib.rs', 'pub mod time { pub async fn sleep(_: std::time::Duration) {} }');
///   writeVendoredFile(vendor, 'once_cell/Cargo.toml', '[package] name = "once_cell" version = "1.21.4"');
/// }
/// ```
fn write_old_shaped_vendor(
    folder: &Path,
    include_once_cell: bool,
) {
    // `vendor` holds the crates.io replacement packages.
    let vendor: PathBuf = folder.join("vendor");
    write_vendored_file(
        &vendor.join("tokio"),
        "Cargo.toml",
        "[package]\nname = \"tokio\"\nversion = \"1.20.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\ntime = []\nrt = [\"once_cell\"]\n\n[dependencies]\nonce_cell = { version = \"=1.21.4\", optional = true }\n",
    );
    write_vendored_file(
        &vendor.join("tokio"),
        "src/lib.rs",
        "pub mod time { pub async fn sleep(_: std::time::Duration) {} }\n",
    );
    write_vendored_file(
        &vendor.join("tokio"),
        ".cargo-checksum.json",
        "{\"files\":{}}\n",
    );
    if include_once_cell {
        write_vendored_file(
            &vendor.join("once_cell"),
            "Cargo.toml",
            "[package]\nname = \"once_cell\"\nversion = \"1.21.4\"\nedition = \"2021\"\n",
        );
        write_vendored_file(&vendor.join("once_cell"), "src/lib.rs", "\n");
        write_vendored_file(
            &vendor.join("once_cell"),
            ".cargo-checksum.json",
            "{\"files\":{}}\n",
        );
    }
}

/// What:
///     Checks that an unpinned `once_cell` fallback is cached and reused without rewrites.
/// Why:
///     Tokio 1.20 `rt` adds `once_cell` and the lock decides that mismatch,
///     so the key covers it and a repeat call keeps the fallback program fresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [manifest, 'plain'])).toEqual({ status: 0, stdout: 'sync\n', stderr: /one line/ });
/// expect(cachePath.exists()).toBe(true);
/// expect(scriptMtimeBefore).toBe(scriptMtimeAfter);
/// expect(binaryMtimeBefore).toBe(binaryMtimeAfter);
/// expect(runTool(root, [manifest, 'ready'])).toEqual({ status: 0, stdout: 'ready\n', stderr: /one line/ });
/// expect(lockBefore).toEqual(lockAfter);
/// ```
#[test]
fn an_old_tokio_runtime_feature_that_changes_the_lock_falls_back_with_one_line() {
    // `folder` is the disposable crate with its own Cargo config and vendored packages.
    let folder = fixture_folder("old-shaped-tokio");
    // `home` and `build_folder` isolate fixture Cargo state to this test.
    let home: PathBuf = folder.path().join("cargo-home");
    let build_folder: PathBuf = folder.path().join("build");
    fs::create_dir_all(&home).expect("create fixture cargo home");
    fs::create_dir_all(&build_folder).expect("create fixture build folder");
    let home_text: String = home.to_string_lossy().into_owned();
    let build_text: String = build_folder.to_string_lossy().into_owned();
    let environment: [(&str, &str); 2] = [
        ("CARGO_HOME", home_text.as_str()),
        ("CARGO_BUILD_BUILD_DIR", build_text.as_str()),
    ];
    // `.cargo/config.toml` points crates.io at the vendored packages.
    fs::create_dir_all(folder.path().join(".cargo")).expect("create cargo config folder");
    fs::write(
        folder.path().join(".cargo").join("config.toml"),
        "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = \"vendor\"\n",
    )
    .expect("write cargo source replacement config");
    write_old_shaped_vendor(folder.path(), true);
    // `manifest` names the called crate with old-shaped Tokio time only.
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"old-shaped-tokio\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"=1.20.0\", default-features = false, features = [\"time\"] }\n",
    )
    .expect("write fixture manifest");
    fs::create_dir_all(folder.path().join("src")).expect("create fixture source folder");
    fs::write(folder.path().join("src").join("lib.rs"), SOURCE).expect("write fixture source");
    // `lock_output` generates the lock from the fixture folder so its vendored Cargo config applies.
    let lock_output = Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(&manifest)
        .current_dir(folder.path())
        .env("CARGO_HOME", &home)
        .env("CARGO_BUILD_BUILD_DIR", &build_folder)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("start cargo generate-lockfile for the fixture");
    assert!(
        lock_output.status.success(),
        "cargo generate-lockfile failed: {}",
        String::from_utf8_lossy(&lock_output.stderr)
    );
    // `lock_path` holds the called crate's source lock bytes that must stay unchanged.
    let lock_path: PathBuf = folder.path().join("Cargo.lock");
    let lock_before: Vec<u8> = fs::read(&lock_path).expect("read fixture lock");
    assert!(
        !String::from_utf8_lossy(&lock_before).contains("once_cell"),
        "the fixture lock starts without once_cell"
    );
    // `first` is the first call, whose Tokio attempt cannot resolve once_cell and retries standard.
    let first: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "plain"],
        &environment,
    );
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "plain failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "sync\n");
    // `stderr` is the one-line fallback diagnostic.
    let stderr: String = String::from_utf8_lossy(&first.stderr).into_owned();
    assert_eq!(
        stderr.lines().count(),
        1,
        "the fallback prints one diagnostic line: {stderr}"
    );
    assert!(stderr.contains("Tokio 1.20.0"), "{stderr}");
    assert!(stderr.contains("runtime features"), "{stderr}");
    assert!(stderr.contains("once_cell"), "{stderr}");
    assert!(stderr.contains("Cargo.lock"), "{stderr}");
    assert!(stderr.contains("standard executor"), "{stderr}");
    assert!(stderr.contains("cargo generate-lockfile"), "{stderr}");
    // `entry_parent` holds the single generated entry folder for this fixture.
    let entry_parent: PathBuf = folder.path().join("target").join("rust-cli-fy");
    let entry_path: PathBuf = fs::read_dir(&entry_parent)
        .expect("list generated entry folders")
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder")
        .path();
    // `cache_path` holds the cached fallback decision under the manifest and lock key.
    let cache_path: PathBuf = entry_path.join("tokio-decision.json");
    let cache_text: String = fs::read_to_string(&cache_path).expect("read fallback cache");
    let cache_document: serde_json::Value =
        serde_json::from_str(&cache_text).expect("decode fallback cache JSON");
    assert!(cache_document["runtime"].is_null());
    assert!(
        cache_document["standard_reason"]
            .as_str()
            .is_some_and(|reason| return reason.contains("standard executor"))
    );
    // `script_path` is the generated standard-executor script inside the entry folder.
    let script_path: PathBuf = fs::read_dir(&entry_path)
        .expect("list entry files")
        .map(|file| return file.expect("read entry file").path())
        .find(|path| {
            return path
                .extension()
                .is_some_and(|extension| return extension == "rs");
        })
        .expect("the generated entry has a script");
    // `script_stem` names the generated binary built from the script.
    let script_stem: String = script_path
        .file_stem()
        .expect("the generated script has a stem")
        .to_string_lossy()
        .into_owned();
    // `binary_path` is the debug program built for the script.
    let binary_name: String = if cfg!(windows) {
        format!("{script_stem}.exe")
    } else {
        script_stem
    };
    let binary_path: PathBuf = folder.path().join("target").join("debug").join(binary_name);
    assert!(binary_path.is_file(), "the generated binary exists");
    // `script_before` and `binary_before` are modification times before the repeat call.
    let script_before = fs::metadata(&script_path)
        .expect("read script metadata")
        .modified()
        .expect("read script modification time");
    let binary_before = fs::metadata(&binary_path)
        .expect("read binary metadata")
        .modified()
        .expect("read binary modification time");
    std::thread::sleep(std::time::Duration::from_millis(50));
    // `repeat` is the same call on the cached fallback decision.
    let repeat: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "plain"],
        &environment,
    );
    assert_eq!(
        repeat.status.code(),
        Some(SUCCESS_STATUS),
        "repeat failed: {}",
        String::from_utf8_lossy(&repeat.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&repeat.stdout), "sync\n");
    assert_eq!(String::from_utf8_lossy(&repeat.stderr), stderr);
    assert_eq!(
        fs::metadata(&script_path)
            .expect("read script metadata after repeat")
            .modified()
            .expect("read script modification time after repeat"),
        script_before,
        "a cached fallback repeat leaves the script untouched"
    );
    assert_eq!(
        fs::metadata(&binary_path)
            .expect("read binary metadata after repeat")
            .modified()
            .expect("read binary modification time after repeat"),
        binary_before,
        "a cached fallback repeat does not rebuild the program"
    );
    // `ready` proves an async call also runs on the standard executor through the cached fallback.
    let ready: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "ready"],
        &environment,
    );
    assert_eq!(
        ready.status.code(),
        Some(SUCCESS_STATUS),
        "ready failed: {}",
        String::from_utf8_lossy(&ready.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&ready.stdout), "ready\n");
    assert_eq!(
        String::from_utf8_lossy(&ready.stderr).lines().count(),
        1,
        "ready prints the cached fallback line once"
    );
    assert_eq!(
        fs::read(&lock_path).expect("read fixture lock after calls"),
        lock_before,
        "the calls do not rewrite the called crate's lockfile"
    );
}

/// What:
///     Checks that a missing registry package fallback is not cached and the repeat call retries Tokio.
/// Why:
///     Registry availability is outside the cache key,
///     so only a lock-decided fallback may persist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(root, [manifest, 'plain']).stderr).toContain('standard executor');
/// expect(existsSync(cachePath)).toBe(false);
/// expect(runTool(root, [manifest, 'plain']).stderr).toContain('standard executor');
/// expect(existsSync(cachePath)).toBe(false);
/// ```
#[test]
fn a_missing_registry_package_fallback_is_not_cached() {
    // `folder` is the disposable crate whose replacement source omits once_cell.
    let folder = fixture_folder("old-shaped-tokio-missing-package");
    // `home` and `build_folder` isolate fixture Cargo state to this test.
    let home: PathBuf = folder.path().join("cargo-home");
    let build_folder: PathBuf = folder.path().join("build");
    fs::create_dir_all(&home).expect("create fixture cargo home");
    fs::create_dir_all(&build_folder).expect("create fixture build folder");
    let home_text: String = home.to_string_lossy().into_owned();
    let build_text: String = build_folder.to_string_lossy().into_owned();
    let environment: [(&str, &str); 2] = [
        ("CARGO_HOME", home_text.as_str()),
        ("CARGO_BUILD_BUILD_DIR", build_text.as_str()),
    ];
    fs::create_dir_all(folder.path().join(".cargo")).expect("create cargo config folder");
    fs::write(
        folder.path().join(".cargo").join("config.toml"),
        "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = \"vendor\"\n",
    )
    .expect("write cargo source replacement config");
    write_old_shaped_vendor(folder.path(), false);
    // `manifest` names the called crate with old-shaped Tokio time only.
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"old-shaped-tokio-missing\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"=1.20.0\", default-features = false, features = [\"time\"] }\n",
    )
    .expect("write fixture manifest");
    fs::create_dir_all(folder.path().join("src")).expect("create fixture source folder");
    fs::write(folder.path().join("src").join("lib.rs"), SOURCE).expect("write fixture source");
    // `lock_output` generates the lock with the fixture's vendored source config.
    let lock_output = Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(&manifest)
        .current_dir(folder.path())
        .env("CARGO_HOME", &home)
        .env("CARGO_BUILD_BUILD_DIR", &build_folder)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("start cargo generate-lockfile for the fixture");
    assert!(lock_output.status.success());
    for attempt in ["first", "repeat"] {
        // `output` is one real call whose Tokio attempt cannot resolve once_cell.
        let output: Output = run_tool_with_environment(
            folder.path(),
            &[path_text(&manifest), "plain"],
            &environment,
        );
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{attempt} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "sync\n");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(stderr.lines().count(), 1, "{attempt}: {stderr}");
        assert!(stderr.contains("once_cell"), "{attempt}: {stderr}");
        assert!(stderr.contains("standard executor"), "{attempt}: {stderr}");
        // `entry_path` holds the single generated entry folder for this fixture.
        let entry_parent: PathBuf = folder.path().join("target").join("rust-cli-fy");
        let entry_path: PathBuf = fs::read_dir(&entry_parent)
            .expect("list generated entry folders")
            .next()
            .expect("one generated entry folder exists")
            .expect("read the generated entry folder")
            .path();
        assert!(
            !entry_path.join("tokio-decision.json").exists(),
            "{attempt} must not cache a fallback outside the key"
        );
    }
}
