//! What:
//!     Runs the built `mvm` once per provider word with a command word
//!     no provider answers (`update`) against a disposable checkout holding a stand-in program,
//!     and checks the call is handed over with its words unchanged.
//! Why:
//!     Each provider names its own commands in its own folder,
//!     so listing every provider word here proves that a word a provider
//!     does not answer reaches today's program for every provider and not only for the ones a test happens to name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const backend of BACKENDS) await expectHandedOver(['--backend', backend, 'update']);
//! ```

// What:     `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:      the wrapper and these tests use Unix-only process calls and `/proc`.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that build fake checkouts.
/// What:
///     `std::fs` creates folders,
/// copies the built program,
/// writes the stand-in and reads files.
/// Why:
///     Every case needs a disposable checkout holding the built `mvm` and a stand-in `cli.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the permission-mode calls for making copied programs and symlinks usable.
/// What:
///     `PermissionsExt::from_mode` builds Unix permissions from an octal number,
///     and `symlink` creates a symbolic link.
/// Why:
///     The copied `mvm` must be executable and the one-entry `PATH` holds a `node` symlink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
/// Why:
///     The test joins checkout folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder and its stream handles.
/// What:
///     `Command` starts the copied `mvm`,
/// `Stdio` names how its streams are wired,
///     and `Output` holds what a finished child wrote.
/// Why:
///     Each case is a real invocation with chosen arguments and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// Import the temporary folder builder under Cargo's test temporary folder.
/// What:
///     `Builder::tempdir_in` creates a uniquely named folder inside a chosen parent and removes it on drop.
///     Its sibling `tempfile::tempdir` creates one under the system temporary folder,
/// which this repository forbids.
/// Why:
///     Every fake checkout lives under `CARGO_TARGET_TMPDIR` and is cleaned up even on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The stand-in TypeScript program source,
/// compiled into this test binary.
/// What:
///     `include_str!` reads the sibling fixture file's bytes at build time.
/// Why:
///     Each fake checkout writes this exact stand-in as its `package/mvm/cli/src/cli.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_PROGRAM = readFileSync(new URL('./fixture.stand-in-mvm.ts', import.meta.url), 'utf8');
/// ```
const FIXTURE_PROGRAM: &str = include_str!("fixture.stand-in-mvm.ts");

/// The built `mvm` binary Cargo gives this test.
/// What:
///     `env!("CARGO_BIN_EXE_mvm")` is Cargo's path for the crate's binary target.
/// Why:
///     Every test copies this build into a fake checkout and starts it as a real child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_mvm;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Every provider word the Rust program dispatches to a provider folder,
/// plus `auto`,
/// whose folder answers only `exec`.
/// What:
///     The words are the registry's backend words that have a folder here.
///     Their sibling is every other registry word,
/// which no folder answers at all and which `backend_refusal` handles.
/// Why:
///     The test enumerates the providers,
/// so one it does not name cannot silently lose its hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDERS = ['aws', 'beam', 'gcloud', 'hyper-v', 'libvirt', 'podman', 'utm', 'windows-sandbox', 'auto'];
/// ```
const PROVIDER_WORDS: &[&str] = &[
    "aws",
    "beam",
    "gcloud",
    "hyper-v",
    "libvirt",
    "podman",
    "utm",
    "windows-sandbox",
    "auto",
];

/// The status the stand-in exits with to show the caller's status passes through.
/// What:
///     `7` is a value no ordinary failure uses,
/// so only the stand-in can have produced it.
/// Why:
///     The caller receives exactly this status from the handed-over program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_EXIT_STATUS = 7;
/// ```
const FIXTURE_EXIT_STATUS: i32 = 7;

/// The command word no provider folder answers.
/// What:
///     `update` is declared by clap,
/// so the call parses,
/// and no provider's `answer` matches it.
/// Why:
///     One shared unanswered word isolates the dispatch:
/// a provider that answered it,
/// or refused it,
/// would keep the stand-in from running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNANSWERED = 'update';
/// ```
const UNANSWERED_COMMAND: &str = "update";

/// One fake checkout holding a copy of the built program and a stand-in.
/// What:
///     `FakeCheckout` owns the temporary root and names the copied `mvm` path.
/// Why:
///     Every case starts the copied program by path and needs the root alive while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FakeCheckout = { root: TempDir; mvm: string };
/// ```
struct FakeCheckout {
    /// The disposable root that removes itself when the test ends.
    root: TempDir,
    /// The copied executable the test starts.
    mvm: PathBuf,
}

/// Create a disposable checkout with the built program and the stand-in TypeScript file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeCheckout(prefix: string): FakeCheckout { ... }
/// ```
fn fake_checkout(prefix: &str) -> FakeCheckout {
    // What:     create the disposable root under Cargo's test temporary folder.
    // Why:      `tempdir_in` keeps scratch out of the system temporary folder and removes it on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(CARGO_TARGET_TMPDIR, prefix));
    // ```
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR"))
        .expect("Cargo's test temporary folder must be creatable");
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the disposable checkout folder must be creatable");
    let binary_folder: PathBuf = root.path().join("package/mvm/cli-rust/target/debug");
    fs::create_dir_all(binary_folder.as_path()).expect("the fake target folder must be creatable");
    let mvm: PathBuf = binary_folder.join("mvm");
    fs::copy(BIN, mvm.as_path()).expect("the built mvm must be copyable");
    fs::set_permissions(mvm.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the copied mvm must be made executable");
    let script_folder: PathBuf = root.path().join("package/mvm/cli/src");
    fs::create_dir_all(script_folder.as_path()).expect("the fake script folder must be creatable");
    fs::write(script_folder.join("cli.ts"), FIXTURE_PROGRAM)
        .expect("the stand-in program must be writable");
    fs::write(
        root.path().join("package/mvm/cli-rust/Cargo.toml"),
        "[package]\nname = \"stand-in\"\n",
    )
    .expect("the fake crate manifest must be writable");
    return FakeCheckout {
        root,
        mvm,
    };
}

/// Find Node on this test process's PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeOnPath(): string { ... }
/// ```
fn node_on_path() -> PathBuf {
    let path: std::ffi::OsString =
        std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path()) {
            // `metadata.is_file()` tells a regular file from a folder.
            if metadata.is_file() && ((metadata.permissions().mode() & 0o111) != 0) {
                return candidate;
            }
        }
    }
    panic!("no executable node on PATH");
}

/// Create a one-entry folder holding a symlink named `node` to the given Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeBinFolder(node: string, root: string): string { ... }
/// ```
fn node_bin_folder(
    node: &Path,
    root: &Path,
) -> PathBuf {
    let folder: PathBuf = root.join("node-bin");
    fs::create_dir_all(folder.as_path()).expect("the node folder must be creatable");
    let link: PathBuf = folder.join("node");
    symlink(node, link.as_path()).expect("the node symlink must be creatable");
    return folder;
}

/// Format bytes as lowercase hexadecimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexOf(bytes: Buffer): string { return bytes.toString('hex'); }
/// ```
fn hex_of(bytes: &[u8]) -> String {
    let mut text: String = String::new();
    for byte in bytes {
        // What:     `{:02x}` writes the byte in lowercase hex padded to two digits.
        // Why:      Node's `toString('hex')` uses the same spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += byte.toString(16).padStart(2, '0');
        // ```
        text.push_str(format!("{byte:02x}").as_str());
    }
    return text;
}

/// An `update` call for every provider word is handed over whole.
/// What:
///     Each case runs the built `mvm` with `--backend <provider> update`,
///     the stand-in reports every word it received hex-encoded,
///     and the test checks the exit status passed through and the words reached it unchanged.
/// Why:
///     A provider that answered the word itself would exit with its own status,
///     and one that dropped or changed a word would not match the stand-in's report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over an unanswered command for every provider', () => { ... });
/// ```
#[test]
fn hands_over_an_unanswered_command_for_every_provider() {
    let checkout: FakeCheckout = fake_checkout("unanswered-command-");
    let node: PathBuf = node_on_path();
    let node_bin: PathBuf = node_bin_folder(node.as_path(), checkout.root.path());
    for provider in PROVIDER_WORDS {
        let arguments: [&str; 4] = [
            "--backend",
            provider,
            UNANSWERED_COMMAND,
            "--only-what-changed",
        ];
        // What:     start it inside the fake checkout.
        // Why:      a call goes to the TypeScript program of the checkout its caller stands in.
        let output: Output = Command::new(checkout.mvm.as_path())
            .current_dir(checkout.root.path())
            .args(arguments)
            .env_clear()
            .env("PATH", node_bin.as_os_str())
            .env("MVM_FIXTURE_MODE", "report")
            .env(
                "MVM_FIXTURE_EXIT_CODE",
                FIXTURE_EXIT_STATUS.to_string().as_str(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("the copied mvm must start");
        let report: String =
            String::from_utf8(output.stdout).expect("the stand-in report must be UTF-8");
        // What: each `arg=` line of the stand-in reports one argument as hex.
        // Why:  comparing the whole hex line checks every word arrived byte for byte.
        let expected: Vec<String> = arguments
            .iter()
            .map(|word| format!("arg={}", hex_of(word.as_bytes())))
            .collect();
        for line in expected {
            let mut seen: bool = false;
            for reported in report.lines() {
                if reported == line {
                    seen = true;
                }
            }
            assert!(
                seen,
                "provider {provider}: the stand-in did not receive {line}:\n{report}\nstderr: {}",
                String::from_utf8_lossy(output.stderr.as_slice())
            );
        }
        assert_eq!(
            output.status.code(),
            Some(FIXTURE_EXIT_STATUS),
            "provider {provider}: the wrapper must hand over and return the stand-in's status"
        );
    }
}
