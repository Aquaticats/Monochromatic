//! Unit tests of every installer.
//! Each runs against the fake runner and fake network inside a disposable scope,
//! and asserts the exact program lines that were started;
//! nothing here installs anything.

use flate2::Compression;
use flate2::write::GzEncoder;
use std::fs;
use std::io::Write;

use super::archive_staging::{
    has_complete_marker,
    staging_dir_of,
};
use super::cargo_installs::version_directory;
use super::error::ErrorKind;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::fake_git_build;
use super::hash::sha256_hex;
use super::install::install_tool;
use super::install_archive::safe_file_name;
use super::install_bin::{
    percent_decode,
    release_tag_url,
    seed_bin_config,
};
use super::install_support::{
    atomic_symlink,
    download_verified,
    extract_conda,
    restore_exec_bits,
};
use super::layout::tool_install_dir;
use super::model::{
    Artifact,
    Request,
};
use super::runner::RunRequest;

/// Gives the tool in the rig's lock one artifact row for linux-x64.
fn set_artifact(
    rig: &mut Rig,
    id: &str,
    url: &str,
    sha256: &str,
) {
    let tool = rig
        .lock
        .tools
        .iter_mut()
        .find(|candidate| return candidate.declaration.id == id)
        .expect("the tool exists");
    tool.artifacts = vec![(
        "linux-x64".to_string(),
        Artifact {
            url: url.to_string(),
            sha256: sha256.to_string(),
        },
    )];
}

/// What:
/// The effect a real `go install` has:
/// one executable per main package written into the `GOBIN` the request sets.
/// Why:
/// The fake runner starts nothing,
/// so the route that reads its result back needs a stand-in that leaves the file the real program would.
fn go_writes_executable(name: &'static str) -> Box<dyn Fn(&RunRequest)> {
    return Box::new(move |request| {
        let env = request.env.as_ref().expect("an explicit environment");
        let gobin = env.get("GOBIN").expect("`go install` is given a GOBIN");
        write_executable(&std::path::Path::new(gobin).join(name));
    });
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("compress");
    return encoder.finish().expect("finish");
}

#[test]
fn cargo_binstall_runs_with_the_locked_version_the_features_and_the_token() {
    let mut rig = Rig::new();
    rig.env = rig.env.with("GITHUB_TOKEN", "secret-token");
    rig.lock.tools[6].declaration.options.cargo_features =
        Some(vec!["a".to_string(), "b".to_string()]);
    let tool = rig.tool("cargo:fd-find");
    install_tool(&rig.context(), &tool).expect("installed");
    let root = version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3");
    assert_eq!(
        rig.runner.lines(),
        vec![format!(
            "cargo binstall --no-confirm --root {} --version 1.2.3 --disable-strategies compile --features=a --features=b fd-find",
            root.display()
        )]
    );
    let env = rig.runner.calls()[0]
        .env
        .clone()
        .expect("an explicit environment");
    assert_eq!(
        env.get("GITHUB_TOKEN").map(String::as_str),
        Some("secret-token")
    );
    assert_eq!(
        env.get("HOME").map(String::as_str),
        Some(rig.scope.home.to_str().expect("utf-8"))
    );
}

#[test]
fn cargo_binstall_runs_without_the_default_features_when_the_row_asks_for_that() {
    // What: one `cargo-binstall` row whose `cargoNoDefaultFeatures` is set, installed through the fake runner.
    // Why: the switch decides whether a crate whose default features link an absent library builds at all,
    //  so the line `cargo binstall` is given is what this test asserts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.lock.tools[6].declaration.options.cargoNoDefaultFeatures = true;
    // ```
    let mut rig = Rig::new();
    // What: a token in the rig's environment, as a machine with `gh` signed in answers,
    //  which keeps the run from asking `gh auth token` and recording that line first.
    // Why: the asserted lines hold the installer's own command and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.env = rig.env.with('GITHUB_TOKEN', 'secret-token');
    // ```
    rig.env = rig.env.with("GITHUB_TOKEN", "secret-token");
    rig.lock.tools[6]
        .declaration
        .options
        .cargo_no_default_features = true;
    let tool = rig.tool("cargo:fd-find");
    install_tool(&rig.context(), &tool).expect("installed");
    // What: the version-keyed cargo root the install was given, built from the disposable scope's own root.
    // Why: the asserted line holds it, so the test reads the same path the installer computed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = versionDirectory(rig.scope.toolchainRoot, 'fd-find', '1.2.3');
    // ```
    let root = version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3");
    assert_eq!(
        rig.runner.lines(),
        vec![format!(
            "cargo binstall --no-confirm --root {} --version 1.2.3 --disable-strategies compile --no-default-features fd-find",
            root.display()
        )]
    );
}

#[test]
fn a_failed_install_names_the_step_the_tool_and_the_programs_message() {
    let rig = Rig::new();
    rig.runner.fail("cargo binstall", "crate not found");
    let error =
        install_tool(&rig.context(), &rig.tool("cargo:fd-find")).expect_err("the install fails");
    assert_eq!(error.kind, ErrorKind::Failure);
    assert_eq!(
        error.text(),
        "cargo binstall failed for cargo:fd-find: crate not found"
    );
}

#[test]
fn cargo_git_builds_beside_the_versions_name_and_publishes_the_finished_build_into_it() {
    let mut rig = Rig::new();
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[6].declaration.route = super::model::Route::CargoGit;
    rig.lock.tools[6].declaration.request =
        Request::parse("git:https://git.example/repo@ref:abc123").expect("parses");
    rig.runner
        .on("cargo install --git", fake_git_build(&["fd"]));
    install_tool(&rig.context(), &rig.tool("cargo:fd-find")).expect("installed");
    let root = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain name");
    assert_eq!(
        rig.runner.lines(),
        vec![format!(
            "cargo install --git https://git.example/repo --rev abc123 --root {} fd-find",
            staging_dir_of(&root).display()
        )],
        "the build is made in a hidden directory beside the version's name"
    );
    assert!(
        root.join("bin").join("fd").is_file(),
        "the finished build is given the version's name"
    );
    assert!(
        !staging_dir_of(&root).exists(),
        "the hidden name is gone once it was published"
    );
}

#[test]
fn cargo_git_without_a_source_url_is_refused_before_anything_runs() {
    let mut rig = Rig::new();
    rig.lock.tools[6].declaration.route = super::model::Route::CargoGit;
    let error = install_tool(&rig.context(), &rig.tool("cargo:fd-find")).expect_err("no url");
    assert!(
        error
            .text()
            .contains("its request is not git:<url>@<revision>"),
        "{error}"
    );
    assert!(rig.runner.calls().is_empty());
}

#[test]
fn the_rust_toolchain_installs_directly_then_adds_components_and_targets() {
    let rig = Rig::new();
    install_tool(&rig.context(), &rig.tool("rust")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec![
            "rustup toolchain install --no-self-update nightly-2026-10-30".to_string(),
            "rustup component add clippy --toolchain nightly-2026-10-30".to_string(),
            "rustup component add rust-src --toolchain nightly-2026-10-30".to_string(),
            "rustup target add aarch64-linux-android --toolchain nightly-2026-10-30".to_string(),
        ]
    );
}

#[test]
fn a_failing_component_stops_the_rest_and_is_named() {
    let rig = Rig::new();
    rig.runner
        .fail("rustup component add clippy", "component unavailable");
    let error = install_tool(&rig.context(), &rig.tool("rust")).expect_err("fails");
    assert!(
        error
            .text()
            .contains("rustup component add (clippy) failed for rust: component unavailable"),
        "{error}"
    );
    assert_eq!(
        rig.runner.lines().len(),
        2,
        "the toolchain install and the failing component only"
    );
}

#[test]
fn an_npm_tool_needs_pnpm_installed_first() {
    let rig = Rig::new();
    let error = install_tool(&rig.context(), &rig.tool("npm:wrangler")).expect_err("no pnpm");
    assert!(
        error
            .text()
            .contains("pnpm is not installed in the toolchain; the pnpm stage must run first"),
        "{error}"
    );
    assert!(rig.runner.calls().is_empty());
}

#[test]
fn an_npm_tool_installs_globally_at_the_locked_version_with_its_allowed_builds() {
    let rig = Rig::new();
    let pnpm = rig.scope.toolchain_bin_dir.join("pnpm");
    write_executable(&pnpm);
    rig.runner
        .answer("pnpm list --global", WRANGLER_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("npm:wrangler")).expect("installed");
    assert_eq!(
        rig.runner.lines()[0],
        "pnpm add --global --allow-build esbuild wrangler@1.2.3"
    );
    assert_eq!(rig.runner.calls()[0].command, pnpm.to_str().expect("utf-8"));
}

/// What `pnpm list --global --depth=0 --json` prints when `wrangler` 1.2.3 is installed.
const WRANGLER_1_2_3_LISTING: &str =
    "[{\"dependencies\": {\"wrangler\": {\"version\": \"1.2.3\"}}}]";

/// `pnpm add --global` exits 0 when it writes links that `pnpm list --global` cannot read,
/// so the install reads the package back and a package that is still absent is a failure.
#[test]
fn an_npm_tool_that_pnpm_added_but_does_not_list_is_a_failed_install() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner.answer("pnpm add --global", "", 0);
    rig.runner
        .answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let error = install_tool(&rig.context(), &rig.tool("npm:wrangler"))
        .expect_err("added but still absent");
    assert!(
        error.text().contains("wrangler"),
        "the message names the package: {error}"
    );
    assert!(
        error.text().contains("absent"),
        "the message names the observed state: {error}"
    );
    assert_eq!(
        rig.runner.lines(),
        vec![
            "pnpm add --global --allow-build esbuild wrangler@1.2.3".to_string(),
            "pnpm list --global --depth=0 --json".to_string()
        ],
        "the package is read back with the same listing `list` reads"
    );
}

/// The read-back names the version it found when pnpm listed another one.
#[test]
fn an_npm_tool_that_pnpm_lists_at_another_version_is_a_failed_install() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner.answer(
        "pnpm list --global",
        "[{\"dependencies\": {\"wrangler\": {\"version\": \"0.9.0\"}}}]",
        0,
    );
    let error =
        install_tool(&rig.context(), &rig.tool("npm:wrangler")).expect_err("another version");
    assert!(error.text().contains("wrangler"), "{error}");
    assert!(
        error.text().contains("0.9.0"),
        "the message names the observed version: {error}"
    );
    assert!(
        error.text().contains("1.2.3"),
        "the message names the locked version: {error}"
    );
}

/// The positive control of the two tests before it:
/// the same install with the package listed at the locked version succeeds and reads it back once.
#[test]
fn an_npm_tool_that_pnpm_lists_at_the_locked_version_is_installed() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner
        .answer("pnpm list --global", WRANGLER_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("npm:wrangler")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec![
            "pnpm add --global --allow-build esbuild wrangler@1.2.3".to_string(),
            "pnpm list --global --depth=0 --json".to_string()
        ]
    );
}

/// The install side of the same rule:
/// `pnpm add --global` run with a `PNPM_HOME` spelled through a symbolic link wrote links that nothing could read
/// (eleven npm tools reported installed by `chromapm:install:global` and absent by `chromapm:list:global`).
#[cfg(unix)]
#[test]
fn an_npm_tool_installs_with_the_physical_spelling_of_the_pnpm_home() {
    let (rig, canonical_home) = Rig::through_symlinked_home();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner
        .answer("pnpm list --global", WRANGLER_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("npm:wrangler")).expect("installed");
    let call = &rig.runner.calls()[0];
    let env = call.env.as_ref().expect("an explicit environment");
    let physical_pnpm_home = canonical_home.join(".local").join("share").join("pnpm");
    assert_eq!(
        env.get("PNPM_HOME").map(String::as_str),
        Some(physical_pnpm_home.to_str().expect("utf-8"))
    );
    let path = env.get("PATH").expect("PATH");
    let physical_bin = physical_pnpm_home.join("bin");
    assert!(
        std::env::split_paths(path).any(|directory| return directory == physical_bin),
        "pnpm refuses a global bin directory that PATH does not hold in the spelling of PNPM_HOME: {path}"
    );
}

/// The listing `uv tool list` prints for a Python tool at the version the sample lock pins.
const SLOPO_1_2_3_LISTING: &str = "slopo v1.2.3\n- slopo\n";

#[test]
fn a_python_tool_needs_uv_and_installs_the_pinned_requirement() {
    let rig = Rig::new();
    assert!(install_tool(&rig.context(), &rig.tool("pipx:slopo")).is_err());
    rig.install_binary("uv", "uv");
    rig.runner.answer("uv tool list", SLOPO_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec![
            "uv tool install --force slopo==1.2.3".to_string(),
            "uv tool list".to_string()
        ],
        "the install reads the tool back with the listing `list` uses"
    );
}

/// What:
/// The environment `uv tool install` gets when the run may not compile:
/// a folder of refusing compiler stand-ins first on `PATH`,
/// and the compiler variables build tools read pointed into that folder.
/// Why:
/// `uv` may build a plain Python package from its source distribution,
/// while a build that reaches a compiler must be refused with a line naming the compiler,
/// so the package stays behind instead of compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('uv runs with compiler refusals first on PATH', () => {
///   const env = request.env;
///   const first = env.PATH.split(':')[0];
///   for (const name of COMPILERS) expect(run(first + '/' + name).stderr).toContain(name);
/// });
/// ```
#[cfg(unix)]
#[test]
fn a_python_tool_install_gives_uv_a_folder_that_refuses_compilers() {
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    rig.runner.answer("uv tool list", SLOPO_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect("installed");
    let call = &rig.runner.calls()[0];
    assert!(
        !call
            .args
            .iter()
            .any(|argument| return argument == "--no-build"),
        "uv may build a plain Python package: {}",
        call.line()
    );
    let env = call.env.as_ref().expect("an explicit environment");
    let path = env.get("PATH").expect("PATH");
    let first = std::env::split_paths(path)
        .next()
        .expect("PATH has a first directory");
    for name in [
        "cc", "gcc", "g++", "c++", "clang", "clang++", "rustc", "cargo", "go", "make", "cmake",
        "ninja",
    ] {
        let shim = first.join(name);
        assert!(
            shim.is_file(),
            "the refusal folder holds {name}: {}",
            shim.display()
        );
        let output = std::process::Command::new(&shim)
            .output()
            .expect("start a compiler stand-in");
        assert!(!output.status.success(), "{name} must fail");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr.lines().count(), 1, "one line for {name}: {stderr}");
        assert!(stderr.contains(name), "the line names {name}: {stderr}");
    }
    for variable in [
        "CC", "CXX", "CARGO", "RUSTC", "AR", "LD", "GO", "MAKE", "CMAKE", "NINJA",
    ] {
        let value = env
            .get(variable)
            .unwrap_or_else(|| panic!("the environment names {variable}"));
        let program = std::path::Path::new(value);
        assert!(program.is_file(), "{variable} names a stand-in: {value}");
        assert_eq!(
            program.parent(),
            Some(first.as_path()),
            "{variable} stays in the folder"
        );
    }
}

/// The positive control:
/// with `--compile-on-this-computer` the compiler variables are not set to stand-ins.
/// Why:
/// The option means a build that needs a compiler runs it as it is on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the compile option leaves no compiler variable pointing at a refusal', () => {
///   expect(request.env.CC).toBeUndefined();
/// });
/// ```
#[cfg(unix)]
#[test]
fn the_compile_option_leaves_no_compiler_variable_pointing_at_a_refusal() {
    let mut rig = Rig::new();
    rig.install_binary("uv", "uv");
    rig.runner.answer("uv tool list", SLOPO_1_2_3_LISTING, 0);
    rig.scope.compile_on_this_computer = true;
    install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect("installed");
    let calls = rig.runner.calls();
    let env = calls[0].env.as_ref().expect("an explicit environment");
    assert!(
        env.get("CC").is_none(),
        "CC is left alone: {:?}",
        env.get("CC")
    );
    assert!(
        env.get("CARGO").is_none(),
        "CARGO is left alone: {:?}",
        env.get("CARGO")
    );
}

/// What:
/// A `uv tool install` that exits 0 while its own `uv tool list` reports nothing fails the install.
/// Why:
/// The pnpm route learned this from eleven npm tools that `pnpm add --global` reported installed and the next
/// `chromapm:list:global` reported absent (`doc/troubleshooting/pnpm-symlinked-store-path.md`);
/// `uv` may leave a tool its listing cannot read the same way,
/// and only a read-back makes that surface at `install` instead of at the next `list`.
#[test]
fn a_python_tool_that_uv_installed_but_does_not_list_is_a_failed_install() {
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    let error =
        install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect_err("uv listed nothing");
    assert!(error.text().contains("slopo"), "{error}");
    assert!(
        error.text().contains("1.2.3"),
        "the message names the locked version: {error}"
    );
    assert!(
        error.text().contains("absent"),
        "the message names what was observed: {error}"
    );
    assert!(
        error.text().contains("uv tool dir"),
        "the message names the directory to check: {error}"
    );
}

#[test]
fn a_python_tool_that_uv_lists_at_another_version_is_a_failed_install() {
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    rig.runner
        .answer("uv tool list", "slopo v0.9.0\n- slopo\n", 0);
    let error = install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect_err("another version");
    assert!(
        error.text().contains("0.9.0"),
        "the message names the observed version: {error}"
    );
    assert!(
        error.text().contains("1.2.3"),
        "the message names the locked version: {error}"
    );
}

/// The positive control of the two tests before it:
/// a tool `uv tool list` reports at the locked version is installed once,
/// with one read-back.
#[test]
fn a_python_tool_that_uv_lists_at_the_locked_version_is_installed() {
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    rig.runner.answer("uv tool list", SLOPO_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec![
            "uv tool install --force slopo==1.2.3".to_string(),
            "uv tool list".to_string()
        ]
    );
}

#[test]
fn a_wheel_bootstrap_is_downloaded_verified_and_only_then_handed_to_uv() {
    let mut rig = Rig::new();
    rig.install_binary("uv", "uv");
    let wheel = b"wheel bytes";
    let url = "https://files.example/packages/sample_formatter-8.2.0-py3-none-any.whl";
    rig.http.serve(url, wheel);
    rig.lock.tools[9].declaration.options.bootstrap = Some(super::model::Bootstrap {
        requires_tool: Some("uv".to_string()),
        distribution: "wheel".to_string(),
    });
    set_artifact(&mut rig, "pipx:slopo", url, &sha256_hex(wheel));
    rig.runner.answer("uv tool list", SLOPO_1_2_3_LISTING, 0);
    install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect("installed");
    let downloaded = rig
        .scope
        .toolchain_root
        .join("downloads")
        .join("sample_formatter-8.2.0-py3-none-any.whl");
    assert_eq!(
        rig.runner.lines(),
        vec![
            format!("uv tool install --force {}", downloaded.display()),
            "uv tool list".to_string()
        ],
        "the wheel route reads the tool back too"
    );
    assert_eq!(
        fs::read(&downloaded).expect("the verified wheel is in place"),
        wheel
    );
}

#[test]
fn a_download_whose_hash_differs_from_the_lock_is_discarded_and_nothing_runs() {
    let mut rig = Rig::new();
    rig.install_binary("uv", "uv");
    let url = "https://files.example/packages/tool.whl";
    rig.http.serve(url, b"tampered");
    rig.lock.tools[9].declaration.options.bootstrap = Some(super::model::Bootstrap {
        requires_tool: None,
        distribution: "wheel".to_string(),
    });
    set_artifact(&mut rig, "pipx:slopo", url, &sha256_hex(b"expected"));
    let error =
        install_tool(&rig.context(), &rig.tool("pipx:slopo")).expect_err("the hash differs");
    assert!(
        error
            .text()
            .contains(&format!("SHA-256 mismatch for {url}")),
        "{error}"
    );
    assert!(error.text().contains(&sha256_hex(b"expected")), "{error}");
    assert!(error.text().contains(&sha256_hex(b"tampered")), "{error}");
    assert!(rig.runner.calls().is_empty(), "uv was never started");
    let downloads = rig.scope.toolchain_root.join("downloads");
    let leftovers: Vec<_> = fs::read_dir(&downloads)
        .map(|entries| return entries.flatten().collect())
        .unwrap_or_default();
    assert!(
        leftovers.is_empty(),
        "the unverified file is removed: {leftovers:?}"
    );
}

#[test]
fn a_download_failure_names_the_url() {
    let mut rig = Rig::new();
    set_artifact(
        &mut rig,
        "node",
        "https://nodejs.example/node.tar.gz",
        &sha256_hex(b"x"),
    );
    rig.http
        .fail("https://nodejs.example/node.tar.gz", "connection reset");
    let error = install_tool(&rig.context(), &rig.tool("node")).expect_err("the download fails");
    assert!(
        error
            .text()
            .contains("https://nodejs.example/node.tar.gz: connection reset"),
        "{error}"
    );
}

#[test]
fn an_archive_is_verified_then_unpacked_with_tar() {
    let mut rig = Rig::new();
    let body = b"archive bytes";
    let url = "https://nodejs.example/dist/node-v1.2.3-linux-x64.tar.gz";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "node", url, &sha256_hex(body));
    install_tool(&rig.context(), &rig.tool("node")).expect("installed");
    let download = rig
        .scope
        .toolchain_root
        .join("downloads")
        .join("node")
        .join("1.2.3")
        .join("node-v1.2.3-linux-x64.tar.gz");
    let install_dir =
        tool_install_dir(&rig.scope.toolchain_root, "node", "1.2.3").expect("a plain name");
    // The archive is unpacked into the hidden staging directory, which is renamed to the version's name afterwards.
    let staging = staging_dir_of(&install_dir);
    assert_eq!(
        rig.runner.lines(),
        vec![format!(
            "tar --extract --file {} --directory {}",
            download.display(),
            staging.display()
        )]
    );
    assert!(download.is_file());
    assert!(
        install_dir.is_dir(),
        "the unpacked tree sits at the version's name"
    );
    assert!(
        has_complete_marker(&install_dir),
        "and carries the completion marker"
    );
    assert!(!staging.exists(), "the staging directory is gone");
}

#[test]
fn a_zip_is_unpacked_with_unzip() {
    let mut rig = Rig::new();
    let body = b"zip bytes";
    let url = "https://x.example/tools.zip";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "node", url, &sha256_hex(body));
    install_tool(&rig.context(), &rig.tool("node")).expect("installed");
    assert!(
        rig.runner.lines()[0].starts_with("unzip -q -o "),
        "{:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_failed_extraction_names_tar_and_the_archive() {
    let mut rig = Rig::new();
    let body = b"not really a tarball";
    let url = "https://x.example/node.tar.gz";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "node", url, &sha256_hex(body));
    rig.runner.fail("tar", "not in gzip format");
    let error = install_tool(&rig.context(), &rig.tool("node")).expect_err("extraction fails");
    assert!(error.text().starts_with("tar failed for "), "{error}");
    assert!(error.text().ends_with("not in gzip format"), "{error}");
}

#[test]
fn a_single_binary_is_copied_under_the_first_bin_name_and_made_executable() {
    let mut rig = Rig::new();
    let body = b"#!/bin/sh\necho hi\n";
    let url = "https://github.com/marcosnils/bin/releases/download/v1.2.3/bin_1.2.3_linux_amd64";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "bin", url, &sha256_hex(body));
    install_tool(&rig.context(), &rig.tool("bin")).expect("installed");
    let installed = tool_install_dir(&rig.scope.toolchain_root, "bin", "0.29.4")
        .expect("a plain name")
        .join("bin");
    assert_eq!(fs::read(&installed).expect("installed"), body);
    assert!(super::layout::is_executable(&installed));
    assert!(rig.runner.calls().is_empty());
}

#[test]
fn a_gzipped_single_binary_is_decompressed() {
    let mut rig = Rig::new();
    let compressed = gzip(b"the binary");
    let url = "https://github.com/tamasfe/taplo/releases/download/0.10.0/taplo-linux-x86_64.gz";
    rig.http.serve(url, &compressed);
    set_artifact(&mut rig, "uv", url, &sha256_hex(&compressed));
    rig.lock.tools[1].declaration.bins = vec!["taplo".to_string()];
    install_tool(&rig.context(), &rig.tool("uv")).expect("installed");
    let installed = tool_install_dir(&rig.scope.toolchain_root, "uv", "1.2.3")
        .expect("a plain name")
        .join("taplo");
    assert_eq!(fs::read(&installed).expect("installed"), b"the binary");
    assert!(super::layout::is_executable(&installed));
}

#[test]
fn a_tool_without_an_artifact_for_this_platform_says_so() {
    let mut rig = Rig::new();
    rig.host.platform = "linux-arm64-musl".to_string();
    let error = install_tool(&rig.context(), &rig.tool("node")).expect_err("no row");
    assert!(
        error
            .text()
            .contains("no artifact for node on linux-arm64-musl"),
        "{error}"
    );
}

#[test]
fn bin_sourced_installs_each_primary_through_bin_with_the_seeded_config_and_the_token() {
    let mut rig = Rig::new();
    rig.env = rig.env.with("GITHUB_TOKEN", "t0ken");
    rig.install_binary("bin", "bin");
    set_artifact(
        &mut rig,
        "pnpm",
        "https://github.com/pnpm/pnpm/releases/download/v1.2.3/pnpm-linux-x64",
        &sha256_hex(b"x"),
    );
    install_tool(&rig.context(), &rig.tool("pnpm")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec!["bin install --force https://github.com/pnpm/pnpm/releases/tag/v1.2.3 --name pnpm-linux-x64/**/pnpm".to_string()],
        "the alias pn is linked, not downloaded"
    );
    let env = rig.runner.calls()[0].env.clone().expect("an environment");
    assert_eq!(env.get("GITHUB_TOKEN").map(String::as_str), Some("t0ken"));
    assert_eq!(
        env.get("BIN_CONFIG").map(String::as_str),
        Some(rig.scope.bin_config_file.to_str().expect("utf-8"))
    );
    let config = fs::read_to_string(&rig.scope.bin_config_file).expect("the config is seeded");
    assert!(
        config.contains(rig.scope.toolchain_bin_dir.to_str().expect("utf-8")),
        "{config}"
    );
}

#[test]
fn bin_sourced_falls_back_through_the_three_name_patterns_and_reports_the_last_failure() {
    let mut rig = Rig::new();
    rig.install_binary("bin", "bin");
    set_artifact(
        &mut rig,
        "pnpm",
        "https://github.com/pnpm/pnpm/releases/download/v1.2.3/asset.tgz",
        &sha256_hex(b"x"),
    );
    rig.runner.fail("bin install", "no matching asset");
    let error = install_tool(&rig.context(), &rig.tool("pnpm")).expect_err("all patterns fail");
    let attempts: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.starts_with("bin install"))
        .collect();
    assert_eq!(attempts.len(), 3);
    assert!(attempts[0].ends_with("--name asset.tgz/**/pnpm"));
    assert!(attempts[1].ends_with("--name asset.tgz/pnpm"));
    assert!(attempts[2].ends_with("--name asset.tgz pnpm"));
    assert_eq!(
        rig.runner.lines()[0],
        "gh auth token",
        "without GITHUB_TOKEN the token comes from gh, through the runner"
    );
    assert!(
        error
            .text()
            .contains("bin install (pnpm) failed for pnpm: no matching asset"),
        "{error}"
    );
}

#[test]
fn bin_sourced_without_the_bin_cli_says_where_it_looked() {
    let mut rig = Rig::new();
    set_artifact(
        &mut rig,
        "pnpm",
        "https://github.com/pnpm/pnpm/releases/download/v1.2.3/a",
        &sha256_hex(b"x"),
    );
    let error = install_tool(&rig.context(), &rig.tool("pnpm")).expect_err("no bin");
    assert!(
        error.text().contains("the bin CLI is not installed"),
        "{error}"
    );
}

#[test]
fn release_tag_urls_are_derived_from_github_asset_urls_only() {
    assert_eq!(
        release_tag_url("https://github.com/o/r/releases/download/v1.0/a.tgz").expect("derived"),
        "https://github.com/o/r/releases/tag/v1.0"
    );
    assert_eq!(
        release_tag_url("https://github.com/adoptium/t/releases/download/jdk-21.0.13%2B9/x.tgz")
            .expect("derived"),
        "https://github.com/adoptium/t/releases/tag/jdk-21.0.13+9"
    );
    // The address GitHub's API gives for an asset of the release `cli/v1.9.4`: the slash of the tag stands as it is.
    assert_eq!(
        release_tag_url(
            "https://github.com/biomejs/biome/releases/download/cli/v1.9.4/biome-linux-x64"
        )
        .expect("derived"),
        "https://github.com/biomejs/biome/releases/tag/cli/v1.9.4"
    );
    for bad in [
        "https://example.com/o/r/releases/download/v1/a",
        "https://github.com/o/r/releases/latest",
        "https://github.com/o/r/archive/download/v1/a",
        "https://github.com//r/releases/download/v1/a",
    ] {
        assert!(release_tag_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn percent_escapes_decode_and_malformed_ones_stay() {
    assert_eq!(percent_decode("a%2Bb%20c"), "a+b c");
    assert_eq!(percent_decode("100%"), "100%");
    assert_eq!(percent_decode("%zz"), "%zz");
    assert_eq!(percent_decode("%2"), "%2");
}

#[test]
fn the_bin_configuration_keeps_other_settings_and_replaces_a_malformed_file() {
    let rig = Rig::new();
    let config = rig.scope.root.join("bin.config.json");
    fs::write(
        &config,
        "{\"default_path\": \"/old\", \"bins\": {\"x\": 1}, \"keep\": true}",
    )
    .expect("write");
    seed_bin_config(&rig.scope.toolchain_bin_dir, &config).expect("seeded");
    let text = fs::read_to_string(&config).expect("read");
    assert!(text.contains("\"keep\": true"), "{text}");
    assert!(text.contains("\"x\": 1"), "{text}");
    assert!(!text.contains("/old"), "{text}");
    fs::write(&config, "not json").expect("write");
    seed_bin_config(&rig.scope.toolchain_bin_dir, &config).expect("seeded again");
    assert!(
        fs::read_to_string(&config)
            .expect("read")
            .contains("\"bins\": {}")
    );
}

#[test]
fn go_install_builds_the_locked_module_into_a_scoped_gobin() {
    let mut rig = Rig::new();
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[6].declaration.route = super::model::Route::GoInstall;
    rig.lock.tools[6].declaration.package_id = Some("example.com/tool/cmd".to_string());
    assert!(
        install_tool(&rig.context(), &rig.tool("cargo:fd-find")).is_err(),
        "go is not in the sample plan"
    );
    let go_tool = rig.lock.tools[1].clone();
    let mut go = go_tool;
    go.declaration.id = "go".to_string();
    go.declaration.bins = vec!["go".to_string()];
    rig.lock.tools.push(go);
    rig.install_binary("go", "go");
    rig.runner.on("go install", go_writes_executable("fd"));
    install_tool(&rig.context(), &rig.tool("cargo:fd-find")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec!["go install example.com/tool/cmd@v1.2.3".to_string()]
    );
    let env = rig.runner.calls()[0].env.clone().expect("environment");
    let gobin = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain name")
        .join("bin");
    assert_eq!(
        env.get("GOBIN").map(String::as_str),
        Some(gobin.to_str().expect("utf-8"))
    );
    assert!(
        gobin.join("fd").is_file(),
        "the install reads back the executable go wrote"
    );
}

/// What:
/// A `go install` that exits 0 while the `GOBIN` it was given holds no executable fails the install.
/// Why:
/// The exit status alone is not evidence that a tool is there:
/// the pnpm route learned this from eleven npm tools `pnpm add --global` reported installed that the next
/// `chromapm:list:global` read as absent (`doc/troubleshooting/pnpm-symlinked-store-path.md`),
/// and a Go tool has no manager listing to consult,
/// so the executables `go` writes into `GOBIN` are its whole record.
/// The directory itself proves nothing:
/// this route creates it before `go` runs.
#[test]
fn a_go_tool_that_go_installed_but_left_no_executable_is_a_failed_install() {
    let mut rig = Rig::new();
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[6].declaration.route = super::model::Route::GoInstall;
    rig.lock.tools[6].declaration.package_id = Some("example.com/tool/cmd".to_string());
    let go_tool = rig.lock.tools[1].clone();
    let mut go = go_tool;
    go.declaration.id = "go".to_string();
    go.declaration.bins = vec!["go".to_string()];
    rig.lock.tools.push(go);
    rig.install_binary("go", "go");
    let error = install_tool(&rig.context(), &rig.tool("cargo:fd-find"))
        .expect_err("go wrote no executable");
    let gobin = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain name")
        .join("bin");
    assert!(
        error.text().contains("example.com/tool/cmd"),
        "the message names the module: {error}"
    );
    assert!(
        error.text().contains("1.2.3"),
        "the message names the locked version: {error}"
    );
    assert!(
        error.text().contains("`fd`"),
        "the message names the executable it expected: {error}"
    );
    assert!(
        error.text().contains(gobin.to_str().expect("utf-8")),
        "the message names the directory to check: {error}"
    );
}

#[test]
fn the_android_sdk_unpacks_command_line_tools_into_a_versioned_directory_then_installs_packages() {
    let mut rig = Rig::new();
    let body = b"cmdline tools zip";
    let url = "https://dl.google.example/commandlinetools-linux.zip";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "android-sdk", url, &sha256_hex(body));
    rig.runner.on(
        "unzip",
        Box::new(|request| {
            let target = request.args.last().expect("unzip -d <dir>");
            write_executable(
                &std::path::Path::new(target)
                    .join("cmdline-tools")
                    .join("bin")
                    .join("android"),
            );
        }),
    );
    install_tool(&rig.context(), &rig.tool("android-sdk")).expect("installed");
    let sdk_root =
        tool_install_dir(&rig.scope.toolchain_root, "android-sdk", "23.0").expect("a plain name");
    let android = sdk_root
        .join("cmdline-tools")
        .join("23.0")
        .join("bin")
        .join("android");
    assert!(android.is_file());
    assert!(
        !sdk_root.join(".cmdline-tools-staging").exists(),
        "the staging directory is removed"
    );
    let lines = rig.runner.lines();
    assert!(lines[0].starts_with("unzip -q -o "), "{lines:?}");
    assert_eq!(
        lines[1],
        "android sdk install platforms/android-37.0 platform-tools"
    );
    let env = rig.runner.calls()[1].env.clone().expect("environment");
    assert_eq!(
        env.get("ANDROID_HOME").map(String::as_str),
        Some(sdk_root.to_str().expect("utf-8"))
    );
    assert_eq!(
        env.get("ANDROID_SDK_ROOT").map(String::as_str),
        Some(sdk_root.to_str().expect("utf-8"))
    );
}

#[test]
fn file_names_from_urls_are_safe_to_join_onto_a_directory() {
    assert_eq!(
        safe_file_name("https://x.example/a/b/tool-1.0.tar.gz"),
        "tool-1.0.tar.gz"
    );
    assert_eq!(
        safe_file_name("https://x.example/a/b/tool.tgz?token=abc#frag"),
        "tool.tgz"
    );
    assert_eq!(safe_file_name("https://x.example/a/.."), "download");
    assert_eq!(safe_file_name("https://x.example/a/."), "download");
    assert_eq!(safe_file_name("https://x.example/a/"), "download");
    assert_eq!(
        safe_file_name("https://x.example/a/we ird%2Fname"),
        "we-ird-2Fname"
    );
}

#[test]
fn execute_bits_are_restored_on_named_launchers_within_the_depth_limit() {
    let rig = Rig::new();
    let root = rig.scope.root.join("unpacked");
    let deep = root.join("a").join("b").join("c").join("d").join("tool");
    let shallow = root.join("a").join("tool");
    let too_deep = root
        .join("a")
        .join("b")
        .join("c")
        .join("d")
        .join("e")
        .join("tool");
    for path in [&deep, &shallow, &too_deep] {
        fs::create_dir_all(path.parent().expect("a parent")).expect("make");
        fs::write(path, "data").expect("write");
    }
    let fixed = restore_exec_bits(&root, &["tool".to_string()]);
    assert_eq!(fixed.len(), 2);
    assert!(super::layout::is_executable(&deep));
    assert!(super::layout::is_executable(&shallow));
    assert!(!super::layout::is_executable(&too_deep));
}

#[test]
fn an_atomic_symlink_replaces_an_existing_link_and_leaves_no_temporary_name() {
    let rig = Rig::new();
    let directory = rig.scope.root.join("links");
    let first = rig.scope.root.join("first");
    let second = rig.scope.root.join("second");
    fs::write(&first, "1").expect("write");
    fs::write(&second, "2").expect("write");
    atomic_symlink(&directory.join("name"), &first).expect("link");
    atomic_symlink(&directory.join("name"), &second).expect("relink");
    assert_eq!(
        fs::read_to_string(directory.join("name")).expect("through the link"),
        "2"
    );
    let names: Vec<String> = fs::read_dir(&directory)
        .expect("list")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["name".to_string()]);
}

#[test]
fn a_conda_package_is_opened_with_unzip_and_its_payload_unpacked_with_tar_zstd() {
    let mut rig = Rig::new();
    let body = b"conda package bytes";
    let url = "https://conda.anaconda.org/conda-forge/linux-64/bubblewrap-0.13.1-h0_0.conda";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "uv", url, &sha256_hex(body));
    rig.lock.tools[1].declaration.bins = vec!["bwrap".to_string()];
    rig.runner.on(
        "unzip",
        Box::new(|request| {
            let staging = std::path::Path::new(request.args.last().expect("unzip -d <dir>"));
            fs::write(staging.join("info-bubblewrap.tar.zst"), "").expect("write the info member");
            fs::write(staging.join("pkg-bubblewrap.tar.zst"), "")
                .expect("write the payload member");
        }),
    );
    install_tool(&rig.context(), &rig.tool("uv")).expect("installed");
    let install_dir =
        tool_install_dir(&rig.scope.toolchain_root, "uv", "1.2.3").expect("a plain name");
    let staging = staging_dir_of(&install_dir);
    let lines = rig.runner.lines();
    assert!(lines[0].starts_with("unzip -q -o "), "{lines:?}");
    assert_eq!(
        lines[1],
        format!(
            "tar --extract --zstd --file {}/.conda-staging/pkg-bubblewrap.tar.zst --directory {}",
            staging.display(),
            staging.display()
        )
    );
    assert!(
        !install_dir.join(".conda-staging").exists(),
        "the staging directory is removed"
    );
    assert!(
        !install_dir.join("bubblewrap-0.13.1-h0_0.conda").exists(),
        "the .conda file is not copied in as the program"
    );
}

#[test]
fn a_conda_package_without_a_payload_member_is_refused() {
    let mut rig = Rig::new();
    let body = b"conda package bytes";
    let url = "https://conda.anaconda.org/conda-forge/linux-64/x-1-h0_0.conda";
    rig.http.serve(url, body);
    set_artifact(&mut rig, "uv", url, &sha256_hex(body));
    let error = install_tool(&rig.context(), &rig.tool("uv")).expect_err("no payload");
    assert!(
        error.text().contains("holds no pkg-*.tar.zst payload"),
        "{error}"
    );
}

/// A failed rename must not leave the verified `.download` temporary beside the target:
/// the download failure and the SHA-256 mismatch before it both remove theirs,
/// so the third reported failure does too.
#[test]
fn a_download_whose_rename_fails_removes_its_temporary_file() {
    let rig = Rig::new();
    let target: std::path::PathBuf = rig.scope.root.join("tool.tar.gz");
    fs::create_dir_all(&target).expect("a directory stands where the file would go");
    let temporary: std::path::PathBuf = target.with_file_name("tool.tar.gz.download");
    rig.http
        .serve("https://files.example/tool.tar.gz", b"payload");
    let error = download_verified(
        &rig.context(),
        "https://files.example/tool.tar.gz",
        &target,
        &sha256_hex(b"payload"),
    )
    .expect_err("a rename onto a directory fails");
    assert!(
        error
            .to_string()
            .contains("cannot move the verified download"),
        "{error}"
    );
    assert!(
        !temporary.exists(),
        "the failed download left {} behind",
        temporary.display()
    );
}

/// A failed unzip reports the failure and leaves no `.conda-staging` directory behind.
#[test]
fn a_conda_extraction_whose_unzip_fails_removes_its_staging_directory() {
    let rig = Rig::new();
    let into: std::path::PathBuf = rig.scope.root.join("conda-tool");
    fs::create_dir_all(&into).expect("make the install directory");
    rig.runner.fail("unzip", "cannot find zipfile directory");
    let error = extract_conda(&rig.context(), &rig.scope.root.join("tool.conda"), &into)
        .expect_err("the unzip failed");
    assert!(error.to_string().contains("unzip failed"), "{error}");
    assert!(
        !into.join(".conda-staging").exists(),
        "the failed extraction left its staging directory behind"
    );
}

/// An outer archive holding no `pkg-*.tar.zst` payload reports that and leaves no `.conda-staging` behind.
#[test]
fn a_conda_extraction_that_finds_no_payload_removes_its_staging_directory() {
    let rig = Rig::new();
    let into: std::path::PathBuf = rig.scope.root.join("conda-tool");
    fs::create_dir_all(&into).expect("make the install directory");
    rig.runner.on(
        "unzip",
        Box::new(|request| {
            let staging = request.args.last().expect("the -d directory");
            fs::write(std::path::Path::new(staging).join("info.json"), "{}")
                .expect("write a non-payload member");
        }),
    );
    let error = extract_conda(&rig.context(), &rig.scope.root.join("tool.conda"), &into)
        .expect_err("there is no payload");
    assert!(
        error.to_string().contains("holds no pkg-*.tar.zst payload"),
        "{error}"
    );
    assert!(
        !into.join(".conda-staging").exists(),
        "the failed extraction left its staging directory behind"
    );
}

/// Components and targets are added to the channel `packageId` names:
/// that is the toolchain the install step created,
/// and the locked version can spell a date the channel does not.
#[test]
fn rust_components_and_targets_use_the_package_id_channel_that_was_installed() {
    let mut rig = Rig::new();
    let rust = rig
        .lock
        .tools
        .iter_mut()
        .find(|tool| return tool.declaration.id == "rust")
        .expect("the rust tool");
    rust.declaration.package_id = Some("nightly".to_string());
    install_tool(&rig.context(), &rig.tool("rust")).expect("installed");
    assert_eq!(
        rig.runner.lines(),
        vec![
            "rustup toolchain install --no-self-update nightly".to_string(),
            "rustup component add clippy --toolchain nightly".to_string(),
            "rustup component add rust-src --toolchain nightly".to_string(),
            "rustup target add aarch64-linux-android --toolchain nightly".to_string(),
        ]
    );
}

/// A download left from an earlier install can serve a repair without a network request.
/// A same-length rewrite needs a new digest even when nothing about the lock has changed.
#[test]
fn the_download_cache_reuses_only_bytes_that_match_the_lock() {
    let rig = Rig::new();
    let url = "https://files.example/tool.tar.gz";
    let target = rig.scope.root.join("tool.tar.gz");
    let expected = sha256_hex(b"payload");
    fs::write(&target, b"payload").expect("prime the cache");

    let verified = download_verified(&rig.context(), url, &target, &expected)
        .expect("the verified archive is already available");
    assert_eq!(verified, target);
    assert!(rig.http.requests().is_empty());

    fs::write(&target, b"changed").expect("replace the cached bytes");
    rig.http.serve(url, b"payload");
    download_verified(&rig.context(), url, &target, &expected).expect("fetch a fresh copy");
    assert_eq!(rig.http.requests(), [url]);
    assert_eq!(fs::read(&target).expect("read the replacement"), b"payload");
    download_verified(&rig.context(), url, &target, &expected).expect("reuse the repair");
    assert_eq!(rig.http.requests(), [url]);
}

/// A mode change or a damaged transfer must not turn unverified data into a cache hit.
#[test]
fn an_unverified_download_never_replaces_an_older_cached_archive() {
    let rig = Rig::new();
    let url = "https://files.example/moved.tar.gz";
    let target = rig.scope.root.join("moved.tar.gz");
    fs::write(&target, b"previous").expect("an archive valid for the old lock");
    rig.http.serve(url, b"unexpected");

    let error = download_verified(&rig.context(), url, &target, &sha256_hex(b"new"))
        .expect_err("the new download does not match the lock");
    assert!(error.text().contains("SHA-256 mismatch"), "{error}");
    assert_eq!(
        fs::read(&target).expect("the previous archive remains"),
        b"previous"
    );
    assert!(!target.with_file_name("moved.tar.gz.download").exists());
}

#[cfg(unix)]
#[test]
fn a_link_to_matching_bytes_is_replaced_with_an_ordinary_download() {
    let rig = Rig::new();
    let url = "https://files.example/linked.tar.gz";
    let original = rig.scope.root.join("outside-the-downloads");
    fs::write(&original, b"payload").expect("write a separate copy");
    let target = rig.scope.root.join("linked.tar.gz");
    std::os::unix::fs::symlink(&original, &target).expect("point at the separate copy");
    rig.http.serve(url, b"payload");

    download_verified(&rig.context(), url, &target, &sha256_hex(b"payload"))
        .expect("download into the cache");
    assert_eq!(rig.http.requests(), [url]);
    assert!(!target.is_symlink());
    assert_eq!(
        fs::read(original).expect("the separate copy stays"),
        b"payload"
    );
}

/// The cache and the HTTP client enforce the same maximum size.
/// A short bound exercises both edges without a large fixture.
#[test]
fn the_cache_rejects_an_archive_one_byte_over_its_download_limit() {
    let rig = Rig::new();
    let target = rig.scope.root.join("archive");
    fs::write(&target, b"1234").expect("prime the cache");
    assert_eq!(
        super::hash::cached_digest(&target, 4),
        Some(sha256_hex(b"1234"))
    );
    assert_eq!(super::hash::cached_digest(&target, 3), None);
}
