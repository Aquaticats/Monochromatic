//! What:
//!     The releases one `run-commit` machine installs,
//!     read from the text of `chromapm.lock.json` and the two downloads this
//!     folder pins itself.
//! Why:
//!     The versions and digests come from the lock,
//!     which owns the repository's tool pins,
//!     except the static podman release the git-policy machine preparation
//!     already installs;
//!     nothing here invents a version or a digest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readToolchainPins({ root, lockText? }): Promise<ReadToolchainPins>
//! ```

/// What:
///     The lock-field readers:
///     one walk down field names,
///     one text field,
///     one environment value and one package list.
/// Why:
///     Every release row of the lock is read with these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { envValueInLock, packageNamesInLock, textInLock, walkOf, TOOLCHAIN_LOCK_FILE_NAME }
///   from './lock_fields';
/// ```
use super::lock_fields::{
    TOOLCHAIN_LOCK_FILE_NAME,
    env_value_in_lock,
    package_names_in_lock,
    text_in_lock,
    walk_of,
};

/// What:
///     The one download-row reader.
/// Why:
///     Node,
///     pnpm,
///     Pants,
///     the linter,
///     Java and the Android SDK are all read
///     with the same row shape and refusal words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { downloadInLock } from './locked_releases';
/// ```
use super::locked_releases::download_in_lock;

/// What:
///     The two template digest builders.
/// Why:
///     The pins reading returns both digests beside the pins they cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { androidDigest, preparationDigest } from './pin_digests';
/// ```
use super::pin_digests::{
    android_digest,
    preparation_digest,
};

/// What:
///     The shapes this folder returns.
/// Why:
///     The reader fills one `ToolchainPins` and returns it with its digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AndroidSdkPins, Architecture, DownloadedRelease, JavaPins, NextestPins, ReadToolchainPins, RustPins, ToolchainPins } from './the_pins';
/// ```
use super::the_pins::{
    AndroidSdkPins,
    Architecture,
    DownloadedRelease,
    JavaPins,
    NextestPins,
    ReadToolchainPins,
    RustPins,
    ToolchainPins,
};

/// What:
///     The lock row of Node.
/// Why:
///     The Node download is read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_ROW = 'node';
/// ```
const NODE_ROW: &str = "node";

/// What:
///     The lock row of pnpm.
/// Why:
///     The pnpm download is read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PNPM_ROW = 'pnpm';
/// ```
const PNPM_ROW: &str = "pnpm";

/// What:
///     The lock row of Pants.
/// Why:
///     The Pants download is read from this row and enters the preparation digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PANTS_ROW = 'pants';
/// ```
const PANTS_ROW: &str = "pants";

/// What:
///     The lock row of the Rust toolchain.
/// Why:
///     The Rust version and component list are read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_ROW = 'rust';
/// ```
const RUST_ROW: &str = "rust";

/// What:
///     The lock row of `cargo-nextest`.
/// Why:
///     The nextest version is read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_ROW = 'cargo:cargo-nextest';
/// ```
const NEXTEST_ROW: &str = "cargo:cargo-nextest";

/// What:
///     The lock row of the repository linter.
/// Why:
///     The linter download is read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINTER_ROW = 'cargo:monochromatic-lint';
/// ```
const LINTER_ROW: &str = "cargo:monochromatic-lint";

/// What:
///     The lock row of the JDK.
/// Why:
///     The JDK download and its `JAVA_HOME` folder are read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JAVA_ROW = 'java';
/// ```
const JAVA_ROW: &str = "java";

/// What:
///     The lock row of the Android SDK.
/// Why:
///     The SDK download,
///     folders and package list are read from this row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_SDK_ROW = 'android-sdk';
/// ```
const ANDROID_SDK_ROW: &str = "android-sdk";

/// What:
///     The static podman release the git-policy machine preparation installs,
///     pinned here because the lock names no podman row this reading uses.
/// Why:
///     The preparation installs exactly this release on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_RELEASE = '6.2.1';
/// ```
pub const PODMAN_RELEASE: &str = "6.2.1";

/// What:
///     The address of the static podman tarball for that release.
/// Why:
///     The preparation downloads the tarball from this fixed address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_TARBALL_URL =
///   `https://github.com/mgoltzsche/podman-static/releases/download/v${PODMAN_RELEASE}/podman-linux-amd64.tar.gz`;
/// ```
const PODMAN_TARBALL_URL: &str = "https://github.com/mgoltzsche/podman-static/releases/download/v6.2.1/podman-linux-amd64.tar.gz";

/// What:
///     The sha256 of that podman tarball,
///     as the git-policy preparation records it.
/// Why:
///     The download is checked against this digest before it is unpacked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_TARBALL_SHA256 =
///   'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';
/// ```
pub const PODMAN_TARBALL_SHA256: &str =
    "e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f";

/// What:
///     The text of one JSON parse error,
///     as the refusal sentence of `read_toolchain_pins`.
/// Why:
///     `map_err` takes a named function here instead of a closure
///     that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (error) => error.message
/// ```
fn parse_error_text(error: serde_json::Error) -> String {
    // What:     `.to_string()` copies the error's message into owned text.
    // Why:      The refusal travels as a `String`, not as the parse error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.message;
    // ```
    return error.to_string();
}

/// What:
///     Reads the Rust toolchain version and component list from the lock.
/// Why:
///     Every reading of the lock needs them,
///     and the component list's refusals share the Rust names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rustPinsInLock(lock): { release: string; components: string[] }
/// ```
fn rust_pins_in_lock(lock: &serde_json::Value) -> Result<RustPins, String> {
    // What:     `text_in_lock(...)?` reads the version or returns its refusal
    //           sentence early.
    // Why:      A lock without the Rust version must refuse before reading more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const release = textInLock({ lock, names: ['tools', 'rust', 'version'], what: 'the Rust toolchain version' });
    // ```
    let release = text_in_lock(
        lock,
        &["tools", RUST_ROW, "version"],
        "the Rust toolchain version",
    )?;
    let components_value = walk_of(
        lock,
        &["tools", RUST_ROW, "options", "rustComponents"],
        "the Rust components",
    )?;
    // What:     `match components_value { Value::Array(items) => items, _ => ... }`
    //           takes the list or refuses a non-list with the sentence.
    // Why:      `Array.isArray` was the TypeScript check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Array.isArray(componentsValue))
    //   throw new Error(`the Rust components are not a list in ${TOOLCHAIN_LOCK_FILE_NAME}`);
    // ```
    let items = match components_value {
        serde_json::Value::Array(items) => items,
        _other => {
            // What:     `Err(format!(...))` builds the non-list refusal.
            // Why:      Same sentence as TypeScript.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the Rust components are not a list in ...`);
            // ```
            return Err(format!(
                "the Rust components are not a list in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
    };
    // What:     `let mut components: Vec<String> = Vec::new();` starts the owned
    //           list of component names. The sibling `&[String]` is only borrowed,
    //           and `[String; N]` fixes the length ahead of time.
    // Why:      The names come from the lock at run time and outlive it.
    let mut components: Vec<String> = Vec::new();
    for component in items {
        // What:     `match component { Value::String(text) => text, _ => ... }`
        //           takes a text component or refuses a non-text component.
        // Why:      Same `typeof component === 'string'` check as TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof component !== 'string')
        //   throw new Error(`a Rust component is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
        // ```
        let text = match component {
            serde_json::Value::String(text) => text,
            _other => {
                // What:     `Err(format!(...))` refuses the non-text component.
                // Why:      Same sentence as TypeScript.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error(`a Rust component is not text in ...`);
                // ```
                return Err(format!(
                    "a Rust component is not text in {TOOLCHAIN_LOCK_FILE_NAME}"
                ));
            }
        };
        // What:     `.clone()` copies the component text into the owned list.
        // Why:      `push` stores an owned `String`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // components.push(component);
        // ```
        components.push(text.clone());
    }
    // What:     `Ok(RustPins { ... })` wraps the word and list in the success variant.
    // Why:      The caller gets both or the refusal above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { release, components };
    // ```
    return Ok(RustPins {
        release,
        components,
    });
}

/// What:
///     Reads the toolchain pins and the two template digests from the text
///     of a `chromapm.lock.json`.
/// Why:
///     The caller reads the file and hands its text in,
///     so this folder stays free of file reads and can be checked against the
///     TypeScript reader on any lock text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readToolchainPins({ lockText }): ReadToolchainPins
/// ```
///
/// Gotcha:
///     `lock_text` is the text of the file the caller read;
///     no file is opened here.
pub fn read_toolchain_pins(lock_text: &str) -> Result<ReadToolchainPins, String> {
    // What:     `serde_json::from_str::<Value>(lock_text)` parses the text into
    //           a `Value` tree; `.map_err(parse_error_text)?` turns a
    //           parse error into the message text and returns it early.
    // Why:      The lock is JSON; the TypeScript reader called `JSON.parse`.
    //           This folder reads no file, so the parse is all that is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock: unknown = JSON.parse(lockText);
    // ```
    let lock: serde_json::Value = serde_json::from_str(lock_text).map_err(parse_error_text)?;
    let rust = rust_pins_in_lock(&lock)?;
    let nextest_release = text_in_lock(
        &lock,
        &["tools", NEXTEST_ROW, "version"],
        "the cargo-nextest version",
    )?;
    let java_release = download_in_lock(&lock, JAVA_ROW, Architecture::X64)?;
    let android_sdk_release = download_in_lock(&lock, ANDROID_SDK_ROW, Architecture::X64)?;
    let android_fallback = format!("{ANDROID_SDK_ROW}/{}", android_sdk_release.release);
    let android_home = env_value_in_lock(
        &lock,
        ANDROID_SDK_ROW,
        "ANDROID_HOME",
        android_fallback.as_str(),
    )?;
    let android_packages = package_names_in_lock(
        &lock,
        &["tools", ANDROID_SDK_ROW, "options", "androidPackages"],
        "the Android SDK packages",
    )?;
    let android_sdk_root = env_value_in_lock(
        &lock,
        ANDROID_SDK_ROW,
        "ANDROID_SDK_ROOT",
        android_fallback.as_str(),
    )?;
    let java_fallback = format!("{JAVA_ROW}/{}", java_release.release);
    let java_home = env_value_in_lock(&lock, JAVA_ROW, "JAVA_HOME", java_fallback.as_str())?;
    let linter = download_in_lock(&lock, LINTER_ROW, Architecture::X64)?;
    let nextest_url = format!("https://get.nexte.st/{nextest_release}/linux");
    let node = download_in_lock(&lock, NODE_ROW, Architecture::X64)?;
    let pants = download_in_lock(&lock, PANTS_ROW, Architecture::X64)?;
    // What:     `DownloadedRelease { ... }` builds the static podman row from
    //           the constants above; `.to_string()` copies each `&'static str`
    //           into the owned text the struct holds.
    // Why:      The struct owns its texts, so no borrow of a constant remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const podman = { release: PODMAN_RELEASE, sha256: PODMAN_TARBALL_SHA256, url: PODMAN_TARBALL_URL };
    // ```
    let podman = DownloadedRelease {
        release: PODMAN_RELEASE.to_string(),
        url: PODMAN_TARBALL_URL.to_string(),
        sha256: PODMAN_TARBALL_SHA256.to_string(),
    };
    let pnpm = download_in_lock(&lock, PNPM_ROW, Architecture::X64)?;
    let pins = ToolchainPins {
        node,
        pnpm,
        pants,
        podman,
        linter,
        java: JavaPins {
            release: java_release.release,
            url: java_release.url,
            sha256: java_release.sha256,
            home: java_home,
        },
        android_sdk: AndroidSdkPins {
            release: android_sdk_release.release,
            url: android_sdk_release.url,
            sha256: android_sdk_release.sha256,
            home: android_home,
            sdk_root: android_sdk_root,
            packages: android_packages,
        },
        rust,
        nextest: NextestPins {
            release: nextest_release,
            url: nextest_url,
        },
    };
    let digest = preparation_digest(lock_text, &pins);
    let android_digest = android_digest(&pins);
    return Ok(ReadToolchainPins {
        digest,
        android_digest,
        pins,
    });
}
