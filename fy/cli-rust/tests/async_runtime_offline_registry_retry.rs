//! What:
//!     Real-call control that a fallback caused by a missing offline registry package is retried.
//! Why:
//!     Registry availability is outside the cache key,
//!     so once the package is present the next call must try Tokio again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-runtime-offline-registry-retry.test.ts: call old Tokio before and after once_cell is cached
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The control needs disposable folders and a real invocation of the built command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `Digest` and `Sha256` hash each generated `.crate` archive for its sparse index entry.
/// Why:
///     Cargo verifies a crate archive against the checksum written in the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// What:
///     `fs` writes fixture files and copies the stashed archive into the offline cache.
/// Why:
///     The first call must see the index entry without the once_cell archive,
///     and the second with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture folders and archive paths are joined and passed to the tool and tar.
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
///     `Command` creates the `.crate` archive and generates the fixture lock.
///     Its sibling `Output` holds a process's streams and status.
/// Why:
///     The test generates small crate archives at runtime and runs the built tool.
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
///     The control uses a disposable crate and overrides only the fixture's Cargo home and build folder.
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
///     The minimal Tokio 1.20.0 source with timer and a current-thread runtime exposing `Handle::try_current`.
/// Why:
///     The called and generated programs compile against this shape,
///     and the call prints `tokio` only while running inside its runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKIO_SOURCE = '... runtime Builder and Handle ...';
/// ```
const TOKIO_SOURCE: &str = r#"
pub mod time {
    pub async fn sleep(_: ::std::time::Duration) {}
}
pub mod runtime {
    use ::std::cell::Cell;
    use ::std::future::Future;
    use ::std::pin::pin;
    use ::std::task::{Context, Poll, Waker};

    ::std::thread_local! {
        static IN_TOKIO: Cell<bool> = const { Cell::new(false) };
    }

    pub struct Handle;

    impl Handle {
        pub fn try_current() -> Result<Handle, ()> {
            if IN_TOKIO.with(|flag| flag.get()) {
                return Ok(Handle);
            }
            return Err(());
        }
        pub fn runtime_flavor(&self) -> Flavor {
            return Flavor::CurrentThread;
        }
    }

    #[derive(Debug)]
    pub enum Flavor {
        CurrentThread,
    }

    pub struct Builder;

    impl Builder {
        pub fn new_current_thread() -> Builder {
            return Builder;
        }
        pub fn enable_all(&mut self) {}
        pub fn build(&mut self) -> Result<Runtime, String> {
            return Ok(Runtime);
        }
    }

    pub struct Runtime;

    impl Runtime {
        pub fn block_on<F: Future>(&self, future: F) -> F::Output {
            struct FlagGuard;
            impl Drop for FlagGuard {
                fn drop(&mut self) {
                    IN_TOKIO.with(|flag| flag.set(false));
                }
            }
            IN_TOKIO.with(|flag| flag.set(true));
            let _guard = FlagGuard;
            let mut future = pin!(future);
            let waker = Waker::noop();
            let mut context = Context::from_waker(waker);
            loop {
                match future.as_mut().poll(&mut context) {
                    Poll::Ready(output) => return output,
                    Poll::Pending => {}
                }
            }
        }
    }
}
"#;

/// What:
///     The synthetic called crate source whose async result reports the active runtime.
/// Why:
///     The second call must print `tokio` only when it runs inside the synthetic Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLER_SOURCE = `export async function runtimeKind() { return tokio.runtime.Handle.tryCurrent() ? 'tokio' : 'standard'; }`;
/// ```
const CALLER_SOURCE: &str = "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n\npub async fn runtime_kind() -> String {\n    if tokio::runtime::Handle::try_current().is_ok() {\n        return String::from(\"tokio\");\n    }\n    return String::from(\"standard\");\n}\n";

/// What:
///     `sha256_hex` returns the lowercase SHA-256 hex digest of bytes.
/// Why:
///     Cargo's sparse index entry and generated Cargo.lock require the archive checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sha256Hex(bytes: Uint8Array): string { return createHash('sha256').update(bytes).digest('hex'); }
/// ```
fn sha256_hex(bytes: &[u8]) -> String {
    // `digest` is the 32-byte SHA-256 result.
    let digest = Sha256::digest(bytes);
    // `output` accumulates two lowercase hex digits per byte.
    let mut output: String = String::new();
    for byte in digest {
        output.push_str(&format!("{byte:02x}"));
    }
    return output;
}

/// What:
///     Writes a crate source folder and packages it as a `.crate` tar archive.
/// Why:
///     Cargo reads registry packages from `.crate` files in `CARGO_HOME/registry/cache`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageCrate(stagingRoot: string, archive: string, name: string, version: string, manifest: string, source: string): void {
///   mkdirSync(join(stagingRoot, `${name}-${version}/src`), { recursive: true });
///   writeFileSync(...);
///   execFileSync('tar', ['--create', '--gzip', '--file', archive, '--directory', stagingRoot, `${name}-${version}`]);
/// }
/// ```
fn package_crate(
    staging_root: &Path,
    archive: &Path,
    name: &str,
    version: &str,
    manifest: &str,
    source: &str,
) {
    // `crate_name` is the top-level folder inside the archive.
    let crate_name: String = format!("{name}-{version}");
    // `crate_folder` is the unpacked source folder tar reads.
    let crate_folder: PathBuf = staging_root.join(&crate_name);
    fs::create_dir_all(crate_folder.join("src")).expect("create synthetic crate source folder");
    fs::write(crate_folder.join("Cargo.toml"), manifest).expect("write synthetic crate manifest");
    fs::write(crate_folder.join("src").join("lib.rs"), source)
        .expect("write synthetic crate source");
    // `output` captures tar's status and stderr.
    let output = Command::new("tar")
        .args(["--create", "--gzip", "--file"])
        .arg(archive)
        .arg("--directory")
        .arg(staging_root)
        .arg(&crate_name)
        .output()
        .expect("start tar to package the synthetic crate");
    assert!(
        output.status.success(),
        "tar failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
///     Writes one sparse index cache file with a header and one or more version entries.
/// Why:
///     Cargo offline resolves a crate version from the cached crates.io sparse index file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIndex(path: string, entry: string, version: string): void {
///   writeFileSync(path, Buffer.concat([Buffer.from([3, 2, 0, 0, 0]), Buffer.from('etag: ""\\0'), Buffer.from(version + '\\0'), Buffer.from(entry + '\\0')]));
/// }
/// ```
fn write_sparse_index(
    path: &Path,
    version: &str,
    entry: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create sparse index cache folder");
    }
    // `bytes` is the Cargo sparse cache header followed by the version and JSON entry.
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"\x03\x02\x00\x00\x00etag: \"\"\0");
    bytes.extend_from_slice(version.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(entry.as_bytes());
    bytes.push(0);
    fs::write(path, bytes).expect("write sparse index cache file");
}

/// What:
///     Builds the called crate with a sparse offline registry whose once_cell archive is stashed.
/// Why:
///     The first call sees once_cell only in the index,
///     and restoring the archive lets the second call resolve it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeOfflineRegistryFixture(folder: string): { manifest: string; home: string; build: string; stash: string; restore: string } { ... }
/// ```
fn make_offline_registry_fixture(folder: &Path) -> (PathBuf, PathBuf, PathBuf, PathBuf, PathBuf) {
    // `home` is the fixture's isolated Cargo home.
    let home: PathBuf = folder.join("cargo-home");
    // `index_root` holds the crates.io sparse index cache.
    let index_root: PathBuf = home
        .join("registry")
        .join("index")
        .join("index.crates.io-1949cf8c6b5b557f");
    // `cache_root` receives the cached `.crate` archives.
    let cache_root: PathBuf = home
        .join("registry")
        .join("cache")
        .join("index.crates.io-1949cf8c6b5b557f");
    fs::create_dir_all(&cache_root).expect("create cargo crate cache folder");
    fs::create_dir_all(&index_root).expect("create sparse index root folder");
    fs::write(
        index_root.join("config.json"),
        "{\"dl\":\"https://static.crates.io/crates\",\"api\":\"https://crates.io\"}\n",
    )
    .expect("write sparse index config");
    // `staging_root` holds unpacked synthetic crates for tar.
    let staging_root: PathBuf = folder.join("staging");
    // `archives` holds the generated archives before one is stashed.
    let archives: PathBuf = folder.join("archives");
    fs::create_dir_all(&archives).expect("create archive folder");
    // `tokio_archive` and `once_archive` are the synthetic crate packages.
    let tokio_archive: PathBuf = archives.join("tokio-1.20.0.crate");
    let once_archive: PathBuf = archives.join("once_cell-1.21.4.crate");
    package_crate(
        &staging_root,
        &tokio_archive,
        "tokio",
        "1.20.0",
        "[package]\nname = \"tokio\"\nversion = \"1.20.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\ntime = []\nrt = [\"once_cell\"]\n\n[dependencies]\nonce_cell = { version = \"=1.21.4\", optional = true }\n",
        TOKIO_SOURCE,
    );
    package_crate(
        &staging_root,
        &once_archive,
        "once_cell",
        "1.21.4",
        "[package]\nname = \"once_cell\"\nversion = \"1.21.4\"\nedition = \"2021\"\n",
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    // `tokio_checksum` and `once_checksum` are the archive SHA-256 hex digests.
    let tokio_checksum: String = sha256_hex(&fs::read(&tokio_archive).expect("read tokio archive"));
    let once_checksum: String =
        sha256_hex(&fs::read(&once_archive).expect("read once_cell archive"));
    // `tokio_entry` is the sparse index JSON line for synthetic Tokio 1.20.0.
    let tokio_entry: String = format!(
        "{{\"name\":\"tokio\",\"vers\":\"1.20.0\",\"deps\":[{{\"name\":\"once_cell\",\"req\":\"=1.21.4\",\"features\":[],\"optional\":true,\"default_features\":true,\"target\":null,\"kind\":\"normal\"}}],\"cksum\":\"{tokio_checksum}\",\"features\":{{\"default\":[],\"time\":[],\"rt\":[\"once_cell\"]}},\"yanked\":false,\"links\":null,\"v\":2}}"
    );
    write_sparse_index(
        &index_root
            .join(".cache")
            .join("to")
            .join("ki")
            .join("tokio"),
        "1.20.0",
        &tokio_entry,
    );
    // `once_entry` is the sparse index JSON line for synthetic once_cell 1.21.4.
    let once_entry: String = format!(
        "{{\"name\":\"once_cell\",\"vers\":\"1.21.4\",\"deps\":[],\"cksum\":\"{once_checksum}\",\"features\":{{}},\"yanked\":false,\"links\":null,\"v\":2}}"
    );
    write_sparse_index(
        &index_root
            .join(".cache")
            .join("on")
            .join("ce")
            .join("once_cell"),
        "1.21.4",
        &once_entry,
    );
    fs::copy(&tokio_archive, cache_root.join("tokio-1.20.0.crate"))
        .expect("cache the tokio archive");
    // `stash` holds once_cell until the second call.
    let stash: PathBuf = folder.join("stashed-once_cell.crate");
    fs::rename(&once_archive, &stash).expect("stash the once_cell archive");
    // `restore` is where Cargo looks for the once_cell archive on the second call.
    let restore: PathBuf = cache_root.join("once_cell-1.21.4.crate");
    // `manifest` is the called crate manifest.
    let caller: PathBuf = folder.join("caller");
    fs::create_dir_all(caller.join("src")).expect("create caller source folder");
    let manifest: PathBuf = caller.join("Cargo.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"sparse-caller\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"=1.20.0\", default-features = false, features = [\"time\"] }\n\n[dev-dependencies]\nonce_cell = \"=1.21.4\"\n",
    )
    .expect("write caller manifest");
    fs::write(caller.join("src").join("lib.rs"), CALLER_SOURCE).expect("write caller source");
    // `build_folder` receives Cargo build output for the fixture.
    let build_folder: PathBuf = folder.join("build");
    // `lock_output` generates the lock from the sparse index without needing the archive.
    let lock_output = Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(&manifest)
        .current_dir(&caller)
        .env("CARGO_HOME", &home)
        .env("CARGO_BUILD_BUILD_DIR", &build_folder)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("start cargo generate-lockfile for the sparse fixture");
    assert!(
        lock_output.status.success(),
        "lock generation failed: {}",
        String::from_utf8_lossy(&lock_output.stderr)
    );
    return (manifest, home, build_folder, stash, restore);
}

/// What:
///     Checks that a missing offline registry package fallback is retried once that package arrives.
/// Why:
///     The cache key cannot see registry availability;
///     caching this fallback would leave later Tokio futures on the standard executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('standard\n');
/// expect(first.stderr).toContain('standard executor');
/// copyFileSync(stash, restore);
/// expect(second.stdout).toBe('tokio\n');
/// expect(second.stderr).toBe('');
/// ```
#[test]
fn a_missing_offline_package_fallback_retries_tokio_once_it_is_present() {
    // `folder` is the disposable fixture with sparse registry files.
    let folder = fixture_folder("sparse-registry-retry");
    // `paths` names the called manifest, Cargo home, build folder, stash and restore archive.
    let (manifest, home, build_folder, stash, restore) =
        make_offline_registry_fixture(folder.path());
    // `home_text`, `build_text` and `manifest_text` are UTF-8 environment and argument values.
    let home_text: String = home.to_string_lossy().into_owned();
    let build_text: String = build_folder.to_string_lossy().into_owned();
    let manifest_text: String = manifest.to_string_lossy().into_owned();
    // `environment` points the tool's Cargo at the fixture's scratch home and build folder.
    let environment: [(&str, &str); 2] = [
        ("CARGO_HOME", home_text.as_str()),
        ("CARGO_BUILD_BUILD_DIR", build_text.as_str()),
    ];
    // `first` runs while the once_cell archive is missing from the offline registry.
    let first: Output = run_tool_with_environment(
        folder.path(),
        &[manifest_text.as_str(), "runtime_kind"],
        &environment,
    );
    assert_eq!(
        first.status.code(),
        Some(SUCCESS_STATUS),
        "first call failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&first.stdout), "standard\n");
    let first_stderr: String = String::from_utf8_lossy(&first.stderr).into_owned();
    assert_eq!(first_stderr.lines().count(), 1, "{first_stderr}");
    assert!(first_stderr.contains("once_cell"), "{first_stderr}");
    assert!(first_stderr.contains("standard executor"), "{first_stderr}");
    // `entry_parent` holds the single generated entry folder under the caller crate.
    let entry_parent: PathBuf = folder
        .path()
        .join("caller")
        .join("target")
        .join("rust-cli-fy");
    let entry_path: PathBuf = fs::read_dir(&entry_parent)
        .expect("list generated entry folders")
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder")
        .path();
    // `cached_after_fallback` records whether the missing-package fallback wrote a cache file.
    let cached_after_fallback: bool = entry_path.join("tokio-decision.json").exists();
    fs::copy(&stash, &restore).expect("restore the once_cell archive into the offline cache");
    // `second` runs with once_cell present and must try Tokio again.
    let second: Output = run_tool_with_environment(
        folder.path(),
        &[manifest_text.as_str(), "runtime_kind"],
        &environment,
    );
    assert_eq!(
        second.status.code(),
        Some(SUCCESS_STATUS),
        "second call failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&second.stdout), "tokio\n");
    assert_eq!(String::from_utf8_lossy(&second.stderr), "");
    assert!(
        !cached_after_fallback,
        "the offline-registry fallback must not be cached"
    );
}
