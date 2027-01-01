//! The commands a failed install step leaves runnable,
//! run against the real Cargo:
//! a registry this test serves on the loopback address stands in for crates.io,
//! and every run has a Cargo home of its own.
//! No run here reaches the network:
//! the only registry Cargo is told of is this one,
//! and a proxy that nothing listens on answers any other request the shadow would make (issue 7213).

use monochromatic_empty_home as _;

/// What:
/// `mod paths_of_a_replayed_build;` compiles the folder of that name into this test program.
/// Why:
/// It says where the built `cargo-shadow` and the scratch folder are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as paths from './paths-of-a-replayed-build';
/// ```
mod paths_of_a_replayed_build;

/// What:
/// `Read` and `Write` are the standard library's traits for taking bytes from and giving bytes to a stream.
/// Why:
/// The registry reads a request from a connection and writes the answer back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable, Writable } from 'node:stream';
/// ```
use std::fs;
use std::io::{
    Read,
    Write,
};
/// What:
/// `TcpListener` accepts connections on a port and `TcpStream` is one accepted connection.
/// Why:
/// The registry is a very small HTTP server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, Socket } from 'node:net';
/// ```
use std::net::{
    TcpListener,
    TcpStream,
};
/// What:
/// `symlink` makes a symbolic link,
/// which only Unix offers under this name.
/// Why:
/// The shadow acts as cargo when it is started through a link named `cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;
/// What:
/// `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
/// The fixture's folders are joined and kept as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Command` starts a program and `Output` is what it left:
/// its status and both streams.
/// Why:
/// Every case runs the shadow and judges what it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync, SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
/// `Arc` is a shared owner of one value and `Mutex` lets one thread at a time change it.
/// Why:
/// The server thread records each request and the test reads the record afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a shared array
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `GzEncoder` and `Compression` come from `flate2`,
/// the usual Rust gzip library.
/// Why:
/// A `.crate` file is a gzipped tar archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gzipSync } from 'node:zlib';
/// ```
use flate2::{
    Compression,
    write::GzEncoder,
};
/// What:
/// `Digest` is the trait that gives `Sha256` its hashing calls;
/// `sha2` is the RustCrypto hashing library.
/// Why:
/// Cargo checks a downloaded archive against the checksum the index names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The one dependency the registry offers.
const DEPENDENCY: &str = "probe-dep";

/// The release every fixture locks.
const RELEASE: &str = "1.0.1";

/// The crate root inside the catalog repository.
const CRATE_DIR: &str = "package/x/y";

/// A lockfile that holds the package alone,
/// while its manifest asks for the dependency.
const STALE_LOCK: &str = "version = 4\n\n[[package]]\nname = \"y\"\nversion = \"0.1.0\"\n";

/// The history under which the trust rule passes the release:
/// one publisher,
/// nothing ranked higher before it.
const PASSING_HISTORY: &str =
    r#"[{"num":"1.0.1","createdAt":"2020-02-01T00:00:00Z","publisherId":"1"}]"#;

/// The history under which the trust rule refuses the release:
/// an earlier release came from Trusted Publishing
/// and this one did not.
/// The earlier release is outside the manifest's requirement,
/// so no older release can be locked in its place.
/// An offline command refuses it from this history alone.
/// An online one asks crates.io for the crate's owners first,
/// which no run here can do,
/// so it ends with a check that could not be made.
const REFUSING_HISTORY: &str = r#"[{"num":"0.9.0","createdAt":"2020-01-01T00:00:00Z","trustpubRepository":"owner/repo"},{"num":"1.0.1","createdAt":"2020-02-01T00:00:00Z","publisherId":"1"}]"#;

/// What:
/// `struct World` is one case's folders and its registry.
/// Why:
/// The folders are removed when the value is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { shadow: string; repository: string; cargoHome: string; requests: string[] };
/// ```
struct World {
    _guard: tempfile::TempDir,
    root: PathBuf,
    crate_root: PathBuf,
    requests: Arc<Mutex<Vec<String>>>,
}

/// The `.crate` archive of the dependency.
/// Its build script writes the file `PROBE_MARKER` names,
/// so a case can tell whether fetched code ran.
fn crate_archive() -> Vec<u8> {
    let manifest: String = format!(
        "[package]\nname = \"{DEPENDENCY}\"\nversion = \"{RELEASE}\"\nedition = \"2021\"\n"
    );
    let build_script: &str = "fn main() {\n    std::fs::write(std::env::var_os(\"PROBE_MARKER\").unwrap(), \"ran\").unwrap();\n}\n";
    // What: `Vec::new()` is an empty byte list the gzip stream writes into; the tar builder writes into the gzip stream.
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (name, text) in [
        ("Cargo.toml", manifest.as_str()),
        ("build.rs", build_script),
        ("src/lib.rs", ""),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive
            .append_data(
                &mut header,
                format!("{DEPENDENCY}-{RELEASE}/{name}"),
                text.as_bytes(),
            )
            .expect("add a file to the archive");
    }
    // `into_inner` ends the tar stream and hands the gzip stream back; `finish` ends that and hands the bytes back.
    return archive
        .into_inner()
        .expect("end the tar stream")
        .finish()
        .expect("end the gzip stream");
}

/// Answers one request of Cargo's sparse protocol and records its path.
fn answer(
    mut stream: TcpStream,
    port: u16,
    archive: &[u8],
    requests: &Mutex<Vec<String>>,
) {
    let mut request: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    // A request without a body ends with an empty line.
    while !request
        .windows(4)
        .any(|window| return window == b"\r\n\r\n")
    {
        let read: usize = stream.read(&mut chunk).expect("read the request");
        if read == 0 {
            return;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    let text: String = String::from_utf8_lossy(&request).into_owned();
    let path: String = text
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_string();
    requests
        .lock()
        .expect("record the request")
        .push(path.clone());
    let checksum: String = Sha256::digest(archive)
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
    let body: Option<Vec<u8>> = if path == "/config.json" {
        Some(format!("{{\"dl\":\"http://127.0.0.1:{port}/dl\"}}").into_bytes())
    } else if path == format!("/pr/ob/{DEPENDENCY}") {
        Some(
            format!(
                "{{\"name\":\"{DEPENDENCY}\",\"vers\":\"{RELEASE}\",\"deps\":[],\"cksum\":\"{checksum}\",\"features\":{{}},\"yanked\":false}}\n"
            )
            .into_bytes(),
        )
    } else if path == format!("/dl/{DEPENDENCY}/{RELEASE}/download") {
        Some(archive.to_vec())
    } else {
        None
    };
    let (status, bytes): (&str, Vec<u8>) = match body {
        Some(found) => ("200 OK", found),
        None => ("404 Not Found", Vec::new()),
    };
    let head: String = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    // Cargo may hang up early; a failed write is its business and shows in the case's assertion.
    let _written = stream
        .write_all(head.as_bytes())
        .and_then(|()| return stream.write_all(&bytes));
}

/// The empty catalog repository,
/// registry and Cargo home shared by the worlds below.
fn make_world_shell(history: Option<&str>) -> World {
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
    let root: PathBuf = guard.path().to_path_buf();
    let repository: PathBuf = root.join("repository");
    let crate_root: PathBuf = repository.join(CRATE_DIR);
    for directory in [
        crate_root.join("src"),
        root.join("shadow"),
        root.join("cargo-home"),
        root.join("home"),
        repository.join(".cache/cargo-shadow/crates-io"),
    ] {
        std::fs::create_dir_all(directory).expect("make a directory");
    }
    symlink(built_executable(), root.join("shadow/cargo")).expect("link the shadow as cargo");

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("listen on the loopback");
    let port: u16 = listener.local_addr().expect("ask for the port").port();
    let requests: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    // A second owner of the same record, moved into the server thread.
    let recorded: Arc<Mutex<Vec<String>>> = Arc::clone(&requests);
    let archive: Vec<u8> = crate_archive();
    // The thread serves until the test process ends.
    std::thread::spawn(move || {
        for connection in listener.incoming() {
            answer(connection.expect("accept"), port, &archive, &recorded);
        }
    });

    std::fs::write(
        root.join("cargo-home/config.toml"),
        format!(
            "[source.crates-io]\nreplace-with = \"local\"\n[source.local]\nregistry = \"sparse+http://127.0.0.1:{port}/\"\n"
        ),
    )
    .expect("cargo configuration");
    std::fs::write(
        repository.join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    let world: World = World {
        _guard: guard,
        root,
        crate_root,
        requests,
    };
    if let Some(text) = history {
        write_history(&world, text);
    }
    return world;
}

/// A catalog repository whose manifest asks for the dependency while its lockfile does not hold it,
/// an empty Cargo home that replaces crates.io with the loopback registry,
/// and the given release history.
fn make_world(history: Option<&str>) -> World {
    let world: World = make_world_shell(history);
    return fill_single_crate(world);
}

fn fill_single_crate(world: World) -> World {
    std::fs::write(
        world.crate_root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"y\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{DEPENDENCY} = \"1\"\n\n[workspace]\n"
        ),
    )
    .expect("manifest");
    std::fs::write(world.crate_root.join("src/lib.rs"), "").expect("source");
    std::fs::write(world.crate_root.join("Cargo.lock"), STALE_LOCK).expect("lockfile");
    return world;
}

/// What:
/// `satisfied_lock()` builds the lockfile Cargo writes for the one registry dependency,
/// including the archive's own checksum.
/// Why:
/// The fresh-clone case has a lockfile that satisfies its manifest but no cached crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const satisfiedLock = () => `version = 4\n...checksum = "${sha256(archive)}"...`;
/// ```
fn satisfied_lock() -> String {
    // What: `.iter()` walks the digest bytes by reference; `.map` formats each one as two hexadecimal digits.
    // Why: Cargo's lockfile stores the archive checksum as lowercase hex.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checksum = createHash('sha256').update(archive).digest('hex');
    // ```
    let checksum: String = Sha256::digest(&crate_archive())
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
    return format!(
        "version = 4\n\n[[package]]\nname = \"{DEPENDENCY}\"\nversion = \"{RELEASE}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{checksum}\"\n\n[[package]]\nname = \"y\"\nversion = \"0.1.0\"\ndependencies = [\n \"{DEPENDENCY}\",\n]\n"
    );
}

/// What:
/// `make_satisfied_world(history)` is the satisfied-lockfile counterpart of `make_world`.
/// Why:
/// The fresh-clone case has a lockfile that satisfies its manifest but an empty Cargo cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSatisfiedWorld = (history) => { const world = makeWorldShell(history); writeFiles(world, satisfiedLock()); return world; };
/// ```
fn make_satisfied_world(history: Option<&str>) -> World {
    let world: World = make_world_shell(history);
    std::fs::write(
        world.crate_root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"y\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{DEPENDENCY} = \"1\"\n\n[workspace]\n"
        ),
    )
    .expect("manifest");
    std::fs::write(world.crate_root.join("src/lib.rs"), "").expect("source");
    std::fs::write(world.crate_root.join("Cargo.lock"), satisfied_lock()).expect("lockfile");
    return world;
}

/// A virtual workspace of two members `a` and `b` under the catalog repository.
const ROLL_LOCK: &str = "version = 4\n";

fn make_workspace_world(history: Option<&str>) -> World {
    let world: World = make_world_shell(history);
    std::fs::write(
        world.crate_root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n",
    )
    .expect("workspace manifest");
    for member in ["a", "b"] {
        let folder: PathBuf = world.crate_root.join(member);
        std::fs::create_dir_all(folder.join("src")).expect("member folder");
        std::fs::write(
            folder.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n"
            ),
        )
        .expect("member manifest");
        std::fs::write(folder.join("src/lib.rs"), "").expect("member source");
    }
    std::fs::write(world.crate_root.join("Cargo.lock"), ROLL_LOCK).expect("workspace lock");
    return world;
}

/// Puts the release history where the policy check reads it.
fn write_history(
    world: &World,
    history: &str,
) {
    std::fs::write(
        world.root.join(format!(
            "repository/.cache/cargo-shadow/crates-io/{DEPENDENCY}.json"
        )),
        history,
    )
    .expect("history");
}

/// Runs the shadow as `cargo` in the crate root,
/// with nothing inherited but what a toolchain needs.
fn run(
    world: &World,
    arguments: &[&str],
) -> Output {
    return run_with_environment(world, arguments, &[]);
}

/// What:
/// `run_with_environment` starts the shadow in the isolated environment with extra variables added.
/// Why:
/// A case that sets `CARGO_NET_OFFLINE` needs the isolated environment with that one variable added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runWithEnvironment = (world, args, extra) => spawnSync(shadow, args, { env: { ...isolated, ...extra } });
/// ```
fn run_with_environment(
    world: &World,
    arguments: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    // The Cargo that is running this test, and the folder that also holds its rustc.
    let cargo: &Path = Path::new(env!("CARGO"));
    let toolchain: &Path = cargo.parent().expect("cargo has a folder");
    let path: String = format!(
        "{}:{}:/usr/bin:/bin",
        world.root.join("shadow").display(),
        toolchain.display()
    );
    // Typed binding: `command: Command`.
    // What:     `Command::new` builds a process request; each call below records one setting.
    // Why:      The extra variables are added before the request is started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new ProcessBuilder(shadow);
    // ```
    let mut command: Command = Command::new(world.root.join("shadow/cargo"));
    command
        .args(arguments)
        .current_dir(&world.crate_root)
        .env_clear()
        .env("PATH", path)
        .env("HOME", world.root.join("home"))
        .env("CARGO_HOME", world.root.join("cargo-home"))
        .env("PROBE_MARKER", world.root.join("build-script-ran"))
        .env("HTTPS_PROXY", "http://127.0.0.1:9");
    for (name, value) in environment {
        command.env(name, value);
    }
    return command.output().expect("start the shadow");
}

/// Both streams of a run,
/// for an assertion's message.
fn said(output: &Output) -> String {
    return format!(
        "status {:?}\n{}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn lock(world: &World) -> String {
    return std::fs::read_to_string(world.crate_root.join("Cargo.lock")).expect("read the lock");
}

fn downloads(world: &World) -> usize {
    return world
        .requests
        .lock()
        .expect("read the record")
        .iter()
        .filter(|path| return path.starts_with("/dl/"))
        .count();
}

fn build_script_ran(world: &World) -> bool {
    return world.root.join("build-script-ran").exists();
}

/// The offline install step of a build cannot resolve the uncached dependency,
/// and every command its error names
/// then works as typed.
#[test]
fn the_fetch_the_error_advises_works_for_a_stale_lock_naming_an_uncached_crate() {
    let world: World = make_world(Some(PASSING_HISTORY));

    let refused: Output = run(&world, &["check"]);
    let text: String = said(&refused);
    assert!(!refused.status.success(), "{text}");
    assert!(text.contains("`cargo fetch`"), "{text}");

    let fetched: Output = run(&world, &["fetch"]);
    let fetched_text: String = said(&fetched);
    assert!(fetched.status.success(), "{fetched_text}");
    // The install step itself resolved the crate and judged it: the fetch did not run past a failed step.
    assert!(fetched_text.contains("passed the policy"), "{fetched_text}");
    assert!(lock(&world).contains(DEPENDENCY), "{fetched_text}");
    assert_eq!(downloads(&world), 1, "{fetched_text}");
    assert!(!build_script_ran(&world), "{fetched_text}");

    for command in [
        &["metadata", "--offline", "--format-version", "1"][..],
        &["check"][..],
    ] {
        let after: Output = run(&world, command);
        assert!(after.status.success(), "{command:?}: {}", said(&after));
    }
    assert!(
        build_script_ran(&world),
        "the control: a passing release is built and run"
    );
}

/// The other command the same error names.
#[test]
fn the_update_the_error_advises_works_for_a_stale_lock_naming_an_uncached_crate() {
    let world: World = make_world(Some(PASSING_HISTORY));

    let refused: Output = run(&world, &["check"]);
    let text: String = said(&refused);
    assert!(text.contains("`cargo update`"), "{text}");

    let updated: Output = run(&world, &["update"]);
    let updated_text: String = said(&updated);
    assert!(updated.status.success(), "{updated_text}");
    assert!(lock(&world).contains(DEPENDENCY), "{updated_text}");
}

/// Puts the lockfile back to the one that does not hold the dependency.
fn make_lock_stale(world: &World) {
    std::fs::write(world.crate_root.join("Cargo.lock"), STALE_LOCK).expect("write the lockfile");
}

/// Fills the Cargo home as any other project's fetch would:
/// Cargo itself is run,
/// past the shadow,
/// so that the shadow remembers no pass of the policy.
/// The lockfile is stale again afterwards.
fn fill_the_cache(world: &World) {
    let filled: Output = Command::new(env!("CARGO"))
        .arg("fetch")
        .current_dir(&world.crate_root)
        .env("CARGO_HOME", world.root.join("cargo-home"))
        .output()
        .expect("start cargo");
    assert!(filled.status.success(), "{}", said(&filled));
    make_lock_stale(world);
}

/// Whether the stamp folder holds a note of a lockfile written without a check.
fn holds_a_note(folder: &Path) -> bool {
    return std::fs::read_dir(folder)
        .expect("list the stamps")
        .any(|entry| {
            return entry
                .expect("read an entry")
                .file_name()
                .to_string_lossy()
                .ends_with(".written-without-a-check");
        });
}

/// An install step that had the network does not advise a fetch:
/// the advice would send the reader in a circle.
#[test]
fn a_fetch_whose_online_step_fails_is_not_told_to_fetch() {
    let world: World = make_world(Some(PASSING_HISTORY));
    let manifest: PathBuf = world.crate_root.join("Cargo.toml");
    let asked: String = std::fs::read_to_string(&manifest)
        .expect("read the manifest")
        .replace("probe-dep = \"1\"", "probe-dep = \"2\"");
    std::fs::write(&manifest, asked).expect("ask for a release the registry lacks");

    let output: Output = run(&world, &["fetch"]);
    let text: String = said(&output);

    assert!(!output.status.success(), "{text}");
    assert!(text.contains("failed in"), "{text}");
    assert!(!text.contains("(`cargo fetch` in the crate"), "{text}");
}

/// A release the policy refuses is refused by the install step in front of the fetch:
/// the fetch is not run.
#[test]
fn a_fetch_of_a_refused_release_stops_before_cargo_is_run() {
    let world: World = make_world(Some(REFUSING_HISTORY));
    fill_the_cache(&world);

    let output: Output = run(&world, &["fetch", "--offline"]);
    let text: String = said(&output);

    assert!(!output.status.success(), "{text}");
    assert!(text.contains("the command was not run"), "{text}");
    assert_eq!(lock(&world), STALE_LOCK, "{text}");
}

/// `cargo metadata --offline` writes the lockfile although the release could not be judged,
/// and the next command
/// that builds judges it:
/// a refused release is not built.
#[test]
fn a_lock_written_by_offline_metadata_is_judged_before_the_next_build() {
    // No history: an offline command cannot ask for it.
    let world: World = make_world(None);
    fill_the_cache(&world);

    let written: Output = run(&world, &["metadata", "--offline", "--format-version", "1"]);
    let text: String = said(&written);
    assert!(written.status.success(), "{text}");
    assert_eq!(lock(&world), STALE_LOCK, "{text}");
    assert!(text.contains("put back"), "{text}");

    write_history(&world, REFUSING_HISTORY);
    let built: Output = run(&world, &["check", "--offline"]);
    let built_text: String = said(&built);
    assert!(!built.status.success(), "{built_text}");
    assert!(
        built_text.contains("the command was not run"),
        "{built_text}"
    );
    assert!(built_text.contains("probe-dep@1.0.1"), "{built_text}");
    assert!(!build_script_ran(&world), "{built_text}");
}

/// A fetch that ran while the policy could not be asked leaves a lockfile that no later build takes until the
/// policy has answered.
#[test]
fn a_lock_a_fetch_wrote_without_a_check_is_not_built_until_the_check_answers() {
    // Refusing, but online the answer needs the owner list, which cannot be asked here.
    let world: World = make_world(Some(REFUSING_HISTORY));

    let fetched: Output = run(&world, &["fetch"]);
    let text: String = said(&fetched);
    assert!(fetched.status.success(), "{text}");
    assert!(text.contains("runs as typed"), "{text}");
    assert_eq!(lock(&world), STALE_LOCK, "{text}");
    assert!(text.contains("put back"), "{text}");
    assert!(!build_script_ran(&world), "{text}");

    let output: Output = run(&world, &["check"]);
    let output_text: String = said(&output);
    assert!(!output.status.success(), "{output_text}");
    assert_eq!(lock(&world), STALE_LOCK, "{output_text}");
    assert!(!build_script_ran(&world), "{output_text}");

    let note: PathBuf = world.root.join("repository/.cache/cargo-shadow/stamps");
    assert!(holds_a_note(&note), "{output_text}");

    write_history(&world, PASSING_HISTORY);
    let built: Output = run(&world, &["check"]);
    assert!(built.status.success(), "{}", said(&built));
    assert!(
        !holds_a_note(&note),
        "a passing check takes the note away: {}",
        said(&built)
    );
    assert!(
        build_script_ran(&world),
        "the control: once the check answers, the release is built"
    );
}

/// The same hold when the next build asks to stay offline and therefore cannot ask the policy.
#[test]
fn an_offline_build_does_not_take_a_lock_written_without_a_check() {
    let world: World = make_world(None);
    fill_the_cache(&world);
    let written: Output = run(&world, &["metadata", "--offline", "--format-version", "1"]);
    assert!(written.status.success(), "{}", said(&written));

    for word in ["--offline", "--frozen"] {
        let output: Output = run(&world, &["check", word]);
        let text: String = said(&output);
        assert!(!output.status.success(), "{word}: {text}");
        assert_eq!(lock(&world), STALE_LOCK, "{word}: {text}");
        assert!(!build_script_ran(&world), "{word}: {text}");
    }

    // What the refusal names: the command again, with the network and a policy that can answer.
    write_history(&world, PASSING_HISTORY);
    let built: Output = run(&world, &["check"]);
    assert!(built.status.success(), "{}", said(&built));
}

/// `cargo add` refuses a too-young release and leaves manifest and lockfile as they were;
/// an old-enough release stays,
/// and `cargo remove` takes it out under the policy.
#[test]
fn cargo_add_and_remove_are_judged_and_leave_their_files_as_before_on_refusal() {
    let refused: World = make_world(Some(REFUSING_HISTORY));
    fill_the_cache(&refused);
    let manifest: PathBuf = refused.crate_root.join("Cargo.toml");
    std::fs::write(
        &manifest,
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest without the dependency");
    let before_manifest: String = std::fs::read_to_string(&manifest).expect("read manifest");
    let added: Output = run(&refused, &["add", DEPENDENCY, "--offline"]);
    let text: String = said(&added);
    assert!(!added.status.success(), "{text}");
    assert_eq!(
        std::fs::read_to_string(&manifest).expect("read manifest"),
        before_manifest,
        "the refused add changed the manifest: {text}"
    );
    assert_eq!(lock(&refused), STALE_LOCK, "{text}");
    assert!(!build_script_ran(&refused), "{text}");

    let old_enough: World = make_world(Some(PASSING_HISTORY));
    fill_the_cache(&old_enough);
    let old_enough_manifest: PathBuf = old_enough.crate_root.join("Cargo.toml");
    std::fs::write(
        &old_enough_manifest,
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest without the dependency");
    let accepted: Output = run(&old_enough, &["add", DEPENDENCY, "--offline"]);
    let accepted_text: String = said(&accepted);
    assert!(accepted.status.success(), "{accepted_text}");
    assert!(
        std::fs::read_to_string(&old_enough_manifest)
            .expect("read manifest")
            .contains(DEPENDENCY),
        "{accepted_text}"
    );
    assert!(lock(&old_enough).contains(DEPENDENCY), "{accepted_text}");

    let removed: Output = run(&old_enough, &["remove", DEPENDENCY]);
    let removed_text: String = said(&removed);
    assert!(removed.status.success(), "{removed_text}");
    assert!(
        !std::fs::read_to_string(&old_enough_manifest)
            .expect("read manifest")
            .contains(DEPENDENCY),
        "{removed_text}"
    );
    assert!(!lock(&old_enough).contains(DEPENDENCY), "{removed_text}");
}

/// A `cargo add` whose policy check could not be made keeps the manifest cargo wrote,
/// puts the lockfile back,
/// says so,
/// and the next cargo command writes the lockfile under the policy.
#[test]
fn cargo_add_whose_check_cannot_be_made_keeps_manifest_and_restores_lock() {
    let world: World = make_world(Some(REFUSING_HISTORY));
    fill_the_cache(&world);
    let manifest: PathBuf = world.crate_root.join("Cargo.toml");
    std::fs::write(
        &manifest,
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest without the dependency");

    let added: Output = run(&world, &["add", DEPENDENCY]);
    let text: String = said(&added);
    assert!(added.status.success(), "{text}");
    assert!(text.contains("could not be made"), "{text}");
    assert!(
        std::fs::read_to_string(&manifest)
            .expect("read manifest")
            .contains(DEPENDENCY),
        "the manifest lost the dependency cargo added: {text}"
    );
    assert_eq!(lock(&world), STALE_LOCK, "{text}");

    write_history(&world, PASSING_HISTORY);
    let built: Output = run(&world, &["check"]);
    let built_text: String = said(&built);
    assert!(built.status.success(), "{built_text}");
    assert!(lock(&world).contains(DEPENDENCY), "{built_text}");
}

/// `cargo add --package <member>` from a workspace root judges the member manifest cargo wrote:
/// when the check cannot be made the member keeps the dependency and the other member is not named,
/// and when the policy refuses it the member manifest and the lockfile are restored.
#[test]
fn cargo_add_package_in_a_workspace_names_and_restores_the_member_cargo_wrote() {
    let failed: World = make_workspace_world(Some(REFUSING_HISTORY));
    std::fs::write(
        failed.crate_root.join("a/Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("a manifest");
    let added: Output = run(&failed, &["add", "--package", "a", DEPENDENCY]);
    let text: String = said(&added);
    assert!(added.status.success(), "{text}");
    assert!(text.contains("could not be made"), "{text}");
    assert!(
        std::fs::read_to_string(failed.crate_root.join("a/Cargo.toml"))
            .expect("a manifest")
            .contains(DEPENDENCY),
        "the member cargo added to lost the dependency: {text}"
    );
    assert!(
        !std::fs::read_to_string(failed.crate_root.join("b/Cargo.toml"))
            .expect("b manifest")
            .contains(DEPENDENCY),
        "the other member changed: {text}"
    );
    assert_eq!(
        fs::read_to_string(failed.crate_root.join("Cargo.lock")).expect("lock"),
        ROLL_LOCK,
        "{text}"
    );
    assert!(
        text.contains("a/Cargo.toml") && !text.contains("b/Cargo.toml"),
        "the message does not name only the member cargo wrote: {text}"
    );

    let refused: World = make_workspace_world(Some(REFUSING_HISTORY));
    std::fs::write(
        refused.crate_root.join("a/Cargo.toml"),
        format!(
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{DEPENDENCY} = \"1\"\n"
        ),
    )
    .expect("a manifest with the dependency");
    let fetched: Output = Command::new(env!("CARGO"))
        .args(["fetch"])
        .current_dir(&refused.crate_root)
        .env("CARGO_HOME", refused.root.join("cargo-home"))
        .output()
        .expect("start cargo");
    assert!(fetched.status.success(), "{}", said(&fetched));
    std::fs::write(
        refused.crate_root.join("a/Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("a manifest without the dependency");
    std::fs::write(refused.crate_root.join("Cargo.lock"), ROLL_LOCK).expect("reset lock");
    let before_a: String =
        std::fs::read_to_string(refused.crate_root.join("a/Cargo.toml")).expect("a manifest");
    let before_b: String =
        std::fs::read_to_string(refused.crate_root.join("b/Cargo.toml")).expect("b manifest");
    let refused_add: Output = run(
        &refused,
        &["add", "--package", "a", DEPENDENCY, "--offline"],
    );
    let refused_text: String = said(&refused_add);
    assert!(!refused_add.status.success(), "{refused_text}");
    assert_eq!(
        std::fs::read_to_string(refused.crate_root.join("a/Cargo.toml")).expect("a manifest"),
        before_a,
        "the refused add left the member manifest changed: {refused_text}"
    );
    assert_eq!(
        std::fs::read_to_string(refused.crate_root.join("b/Cargo.toml")).expect("b manifest"),
        before_b,
        "the refused add changed the other member: {refused_text}"
    );
    assert_eq!(
        fs::read_to_string(refused.crate_root.join("Cargo.lock")).expect("lock"),
        ROLL_LOCK,
        "{refused_text}"
    );
}

/// `cargo add --manifest-path <member>/Cargo.toml` from elsewhere names that member's manifest.
#[test]
fn cargo_add_manifest_path_in_a_workspace_judges_that_member() {
    let world: World = make_workspace_world(Some(REFUSING_HISTORY));
    let manifest: String = world
        .crate_root
        .join("b/Cargo.toml")
        .to_string_lossy()
        .to_string();
    std::fs::write(
        world.crate_root.join("b/Cargo.toml"),
        "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("b manifest");
    let added: Output = run(&world, &["add", "--manifest-path", &manifest, DEPENDENCY]);
    let text: String = said(&added);
    assert!(added.status.success(), "{text}");
    assert!(text.contains("could not be made"), "{text}");
    assert!(
        std::fs::read_to_string(world.crate_root.join("b/Cargo.toml"))
            .expect("b manifest")
            .contains(DEPENDENCY),
        "the member the manifest-path named lost the dependency: {text}"
    );
    assert!(
        text.contains("b/Cargo.toml") && !text.contains("a/Cargo.toml"),
        "the message does not name only the manifest-path member: {text}"
    );
    assert_eq!(
        fs::read_to_string(world.crate_root.join("Cargo.lock")).expect("lock"),
        ROLL_LOCK,
        "{text}"
    );
}

/// A typed `--locked`,
/// `--offline` or `--frozen` reaches Cargo as typed.
#[test]
fn a_typed_lock_or_offline_word_still_holds_for_a_fetch() {
    for word in ["--locked", "--offline", "--frozen"] {
        let world: World = make_world(Some(PASSING_HISTORY));
        let before: String = lock(&world);
        let output: Output = run(&world, &["fetch", word]);
        let text: String = said(&output);
        assert!(!output.status.success(), "{word}: {text}");
        assert_eq!(lock(&world), before, "{word}: {text}");
        assert_eq!(downloads(&world), 0, "{word}: {text}");
    }
}

/// A locked build of a satisfied lockfile with an empty Cargo home fetches the one registry crate the lockfile names,
/// builds it,
/// and leaves the lockfile byte for byte as it was.
#[test]
fn a_locked_build_fetches_a_registry_dependency_from_an_empty_cargo_home() {
    let world: World = make_satisfied_world(Some(PASSING_HISTORY));
    let before: String = lock(&world);

    let built: Output = run(&world, &["build", "--locked"]);
    let text: String = said(&built);

    assert!(built.status.success(), "{text}");
    assert!(!text.contains("Frozen install failed"), "{text}");
    assert_eq!(lock(&world), before, "{text}");
    assert_eq!(downloads(&world), 1, "{text}");
    assert!(build_script_ran(&world), "{text}");
}

/// A command that asked to stay offline makes no request to the registry and says it is offline.
#[test]
fn an_offline_locked_build_with_an_empty_cache_makes_no_request_and_says_it_is_offline() {
    let cases: [(&str, &[&str], &[(&str, &str)]); 3] = [
        ("--offline", &["build", "--locked", "--offline"], &[]),
        ("--frozen", &["build", "--frozen"], &[]),
        (
            "CARGO_NET_OFFLINE",
            &["build", "--locked"],
            &[("CARGO_NET_OFFLINE", "true")],
        ),
    ];
    for (name, arguments, environment) in cases {
        let world: World = make_satisfied_world(Some(PASSING_HISTORY));
        let before: String = lock(&world);
        let built: Output = run_with_environment(&world, arguments, environment);
        let text: String = said(&built);

        assert!(!built.status.success(), "{name}: {text}");
        assert!(
            world.requests.lock().expect("read the record").is_empty(),
            "{name}: a request reached the registry: {text}"
        );
        assert_eq!(downloads(&world), 0, "{name}: {text}");
        assert_eq!(lock(&world), before, "{name}: {text}");
        assert!(!build_script_ran(&world), "{name}: {text}");
        assert!(text.to_lowercase().contains("offline"), "{name}: {text}");
    }
}

/// A command that is not a fetch keeps the added `--locked`:
/// `cargo metadata` without `--offline` leaves the lock
/// as it was when the install step could not finish.
#[test]
fn metadata_without_offline_keeps_the_added_lock() {
    let world: World = make_world(None);
    let before: String = lock(&world);

    let output: Output = run(&world, &["metadata", "--format-version", "1"]);
    let text: String = said(&output);

    assert!(!output.status.success(), "{text}");
    assert!(text.contains("so `--locked` is added"), "{text}");
    assert_eq!(lock(&world), before, "{text}");
}
