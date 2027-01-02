//! What:
//!     Reads every release and component the dev-tools image recipe holds
//!     from the text of `chromapm.lock.json` and the constants pinned beside
//!     this file.
//! Why:
//!     The recipe script and its digest read one pins record,
//!     and the caller reads the lock file so this folder only calculates.
//!     The lock text comes in as an argument:
//!     its caller reads `chromapm.lock.json`,
//!     or hands over the text of a broken copy in a test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-pins.ts: devToolsPinsOf
//! ```

/// Import the lock value type,
/// because the row readers below walk a parsed lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse returns unknown; the readers accept unknown.
/// ```
use serde_json::Value;

/// Import the release rows this folder pins itself and the pins shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git_release, git_lfs_release, /* ... */ } from './dev_tools_release_pins.ts';
/// ```
use super::dev_tools_release_pins::{
    DevToolsRecipePins,
    DevToolsRustPins,
    git_lfs_release,
    git_manpages_release,
    git_release,
    podman_release,
    rust_target_of,
    rustup_init_release,
};

/// Import the recipe system and architecture type,
/// because the pins record names the architecture it was read for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsArchitecture } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::DevToolsArchitecture;

/// Import the lock row readers and their shapes from the release folder,
/// because the recipe reads lock rows with the same accepted shape and refusal
/// words as the toolchain pins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { downloadInLock, LOCK_ARTIFACT_OF, textInLock } from './backend/run-commit/toolchain-lock-read.ts';
/// import { readToolchainPins } from './backend/run-commit/toolchain-pins.ts';
/// ```
use crate::tool_releases_from_the_lock::{
    download_in_lock,
    read_toolchain_pins,
    text_in_lock,
};

/// What:
///     Turns a parse error into the refusal sentence this folder returns.
/// Why:
///     `map_err` wants a function,
///     and the refusal travels as owned text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (error) => error.message
/// ```
fn parse_error_text(error: serde_json::Error) -> String {
    // What:     `.to_string()` copies the error's message into owned text.
    // Why:      The caller reports the sentence after the parse error is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.message;
    // ```
    return error.to_string();
}

/// What:
///     `dev_tools_pins_of` returns one pins record for the given lock text
///     and architecture,
///     or the refusal sentence of the first missing or broken row.
/// Why:
///     The caller reads the lock file and hands its text in,
///     so this folder reads no file and can be compared with the TypeScript
///     reader on any lock text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// devToolsPinsOf({ architecture, lockText }): Promise<DevToolsRecipePins>
/// ```
///
/// Gotcha:
///     `lock_text` is the text of the file the caller read;
///     no file is opened here.
pub fn dev_tools_pins_of(
    lock_text: &str,
    architecture: DevToolsArchitecture,
) -> Result<DevToolsRecipePins, String> {
    // What:     `read_toolchain_pins(lock_text)?` reads the toolchain rows and
    //           returns its refusal sentence early when one is broken.
    // Why:      Today's pins reader called it first,
    //           so a lock missing a toolchain row refuses in the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { pins: toolchain } = await readToolchainPins({ lockText, root });
    // ```
    let toolchain = read_toolchain_pins(lock_text)?;
    // What:     `serde_json::from_str` parses the lock text again for the rows
    //           read below; `map_err(parse_error_text)?` turns a parse failure
    //           into the refusal sentence.
    // Why:      `read_toolchain_pins` has already parsed the text,
    //           and its own refusal already returned above;
    //           this parse supplies the value tree for the recipe rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock: unknown = JSON.parse(lockText);
    // ```
    let lock: Value = serde_json::from_str(lock_text).map_err(parse_error_text)?;
    // What:     `architecture.lock_architecture()` maps the recipe
    //           architecture to the release folder's architecture type.
    // Why:      Every row read below belongs to the chosen architecture,
    //           and the release folder keys its rows by this type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const artifact = LOCK_ARTIFACT_OF[architecture];
    // ```
    let lock_arch = architecture.lock_architecture();
    // What:     `download_in_lock(&lock, row, lock_arch)?` reads the row's
    //           version, URL and sha256 for the chosen architecture.
    // Why:      cargo-shadow comes from the lock and refuses in the same words
    //           as the TypeScript reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoShadow = await cargoShadowReleaseInLock({ architecture, lockText, root });
    // ```
    let cargo_shadow = download_in_lock(&lock, "cargo:monochromatic-cargo-shadow", lock_arch)?;
    // What:     `download_in_lock` reads the nextest archive row of the lock.
    // Why:      The recipe's nextest row carries the archive URL and digest,
    //           unlike the toolchain pins shape that builds its URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nextest = lockReleaseOf('cargo:cargo-nextest');
    // ```
    let nextest = download_in_lock(&lock, "cargo:cargo-nextest", lock_arch)?;
    // What:     `download_in_lock` reads the node row for the architecture.
    // Why:      Node's address and digest differ by architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const node = (architecture === 'x64') ? pins.node : lockReleaseOf('node');
    // ```
    let node = download_in_lock(&lock, "node", lock_arch)?;
    // What:     `download_in_lock` reads the pnpm row for the architecture.
    // Why:      pnpm's address and digest differ by architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pnpm = (architecture === 'x64') ? pins.pnpm : lockReleaseOf('pnpm');
    // ```
    let pnpm = download_in_lock(&lock, "pnpm", lock_arch)?;
    // What:     `download_in_lock` reads the pants row for the architecture.
    // Why:      Pants' address and digest differ by architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pants = (architecture === 'x64') ? pins.pants : lockReleaseOf('pants');
    // ```
    let pants = download_in_lock(&lock, "pants", lock_arch)?;
    // What:     `download_in_lock` reads the linter row for the architecture.
    // Why:      The linter's address and digest differ by architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linter = (architecture === 'x64') ? pins.linter : lockReleaseOf('cargo:monochromatic-lint');
    // ```
    let linter = download_in_lock(&lock, "cargo:monochromatic-lint", lock_arch)?;
    // What:     `download_in_lock` reads the Git policy CLI row for the
    //           architecture.
    // Why:      The recipe installs the released Git policy CLI archive from the
    //           lock, as the GitHub run does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitPolicyCli = lockReleaseOf('cargo:monochromatic-git-policy-cli');
    // ```
    let git_policy_cli = download_in_lock(&lock, "cargo:monochromatic-git-policy-cli", lock_arch)?;
    // What:     `download_in_lock` reads the pwsh row of the lock.
    // Why:      The daily lock renewal moves pwsh like Node and pnpm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pwsh = lockReleaseOf('pwsh');
    // ```
    let pwsh = download_in_lock(&lock, "pwsh", lock_arch)?;
    // What:     `download_in_lock` reads the age row of the lock.
    // Why:      The age row carries both `age` and `age-keygen`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = lockReleaseOf('age');
    // ```
    let age = download_in_lock(&lock, "age", lock_arch)?;
    // What:     `download_in_lock` reads the file-enforcer row of the lock.
    // Why:      The recipe installs the locked file-enforcer archive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileEnforcer = lockReleaseOf('cargo:monochromatic-file-enforcer-cli');
    // ```
    let file_enforcer =
        download_in_lock(&lock, "cargo:monochromatic-file-enforcer-cli", lock_arch)?;
    // What:     `download_in_lock` reads the cargo-binstall row of the lock.
    // Why:      cargo-binstall installs the locked slint-viewer release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoBinstall = lockReleaseOf('cargo-binstall');
    // ```
    let cargo_binstall = download_in_lock(&lock, "cargo-binstall", lock_arch)?;
    // What:     `text_in_lock` reads the slint-viewer version word.
    // Why:      The row names no archive of its own,
    //           so only its release word is pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slintViewer = { release: textInLock({ lock, names: ['tools', 'cargo:slint-viewer', 'version'], what: 'the cargo:slint-viewer version' }) };
    // ```
    let slint_viewer = text_in_lock(
        &lock,
        &["tools", "cargo:slint-viewer", "version"],
        "the cargo:slint-viewer version",
    )?;
    // What:     `text_in_lock` reads the dylint-link version word.
    // Why:      The row names no archive of its own,
    //           so only its release word is pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dylintLink = { release: textInLock({ lock, names: ['tools', 'cargo:dylint-link', 'version'], what: 'the cargo:dylint-link version' }) };
    // ```
    let dylint_link = text_in_lock(
        &lock,
        &["tools", "cargo:dylint-link", "version"],
        "the cargo:dylint-link version",
    )?;
    // What:     `text_in_lock` reads the cargo-ndk version word.
    // Why:      The row names no archive of its own,
    //           so only its release word is pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoNdk = { release: textInLock({ lock, names: ['tools', 'cargo:cargo-ndk', 'version'], what: 'the cargo:cargo-ndk version' }) };
    // ```
    let cargo_ndk = text_in_lock(
        &lock,
        &["tools", "cargo:cargo-ndk", "version"],
        "the cargo:cargo-ndk version",
    )?;
    // What:     `download_in_lock` reads the ripgrep row of the lock.
    // Why:      The archive holds the `rg` program the recipe installs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ripgrep = lockReleaseOf('ripgrep');
    // ```
    let ripgrep = download_in_lock(&lock, "ripgrep", lock_arch)?;
    // What:     `download_in_lock` reads the sops row of the lock.
    // Why:      The row names the executable program the recipe installs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sops = lockReleaseOf('sops');
    // ```
    let sops = download_in_lock(&lock, "sops", lock_arch)?;
    // What:     `Ok(DevToolsRecipePins { ... })` assembles every row into the
    //           success variant; the static rows come from the release file and
    //           the Rust rows from the toolchain reading.
    // Why:      The caller gets all pins or the first refusal above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { age, architecture, cargoBinstall, cargoShadow, /* ... */ };
    // ```
    return Ok(DevToolsRecipePins {
        architecture,
        node,
        pnpm,
        pants,
        linter,
        git_policy_cli,
        nextest,
        cargo_shadow,
        podman: podman_release(architecture),
        rustup_init: rustup_init_release(architecture),
        git: git_release(),
        git_manpages: git_manpages_release(),
        git_lfs: git_lfs_release(architecture),
        pwsh,
        age,
        file_enforcer,
        cargo_binstall,
        slint_viewer,
        dylint_link,
        cargo_ndk,
        ripgrep,
        sops,
        rust: DevToolsRustPins {
            release: toolchain.pins.rust.release,
            components: toolchain.pins.rust.components,
            target: String::from(rust_target_of(architecture)),
        },
    });
}
