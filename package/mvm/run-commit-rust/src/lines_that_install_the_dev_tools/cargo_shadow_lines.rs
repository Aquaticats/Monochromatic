//! What:
//!     The locked `cargo-shadow` release one dev-tools machine installs,
//!     its path onto `PATH`,
//!     the main build beside it
//!     and the lines that place each of them.
//! Why:
//!     The program is a finished release archive named by `chromapm.lock.json`;
//!     nothing compiles it on the machine.
//!     Its own folder holds a `cargo` symbolic link to it,
//!     so started as `cargo` it shadows the toolchain's plain cargo.
//!     When the download or its checksum fails,
//!     the preparation ends with a sentence saying the command does not start,
//!     so no bare cargo runs on the machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-cargo-shadow.ts
//! ```

/// What:
///     The paths the recipe writes inside an image.
/// Why:
///     Every line below names the download path,
///     the tool folder or the link folder from this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_CARGO_SHADOW_BIN_DIR, /* ... */ } from './dev-tools-recipe-paths.ts';
/// ```
use super::paths_inside_a_dev_tools_image::{
    DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
    DEV_TOOLS_CARGO_SHADOW_BINARY,
    DEV_TOOLS_CARGO_SHADOW_DIR,
    DEV_TOOLS_DOWNLOAD_PATH,
    DEV_TOOLS_RUSTUP_HOME,
};

/// What:
///     The recipe architectures,
///     x64 and arm64.
/// Why:
///     The locked release is chosen by the architecture the machine runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsArchitecture } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::DevToolsArchitecture;

/// What:
///     The lock reader and the download-row shape of the releases folder.
/// Why:
///     The `cargo-shadow` row is read with the same refusals as every other lock row,
///     and the lines take the row's release,
///     address and digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { downloadInLock, type DownloadedRelease } from './backend/run-commit/toolchain-lock-read.ts';
/// ```
use crate::tool_releases_from_the_lock::{
    Architecture,
    DownloadedRelease,
    download_in_lock,
};

/// What:
///     The lock row of the prebuilt `cargo-shadow` release.
/// Why:
///     The row names the version,
///     the archive address and its digest in the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CARGO_SHADOW_ROW = 'cargo:monochromatic-cargo-shadow';
/// ```
pub const CARGO_SHADOW_ROW: &str = "cargo:monochromatic-cargo-shadow";

/// What:
///     The program name inside the release archive.
/// Why:
///     The links point at the executable of this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_SHADOW_PROGRAM = 'cargo-shadow';
/// ```
const CARGO_SHADOW_PROGRAM: &str = "cargo-shadow";

/// What:
///     The name of the link that makes the shadow run as cargo.
/// Why:
///     A bare `cargo` on `PATH` must find the shadow in its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_LINK_NAME = 'cargo';
/// ```
const CARGO_LINK_NAME: &str = "cargo";

/// What:
///     The folder whose default `PATH` entry precedes the toolchain links in `/usr/local/bin`.
/// Why:
///     One link there puts the shadow before the toolchain in non-login shells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCAL_SBIN_DIR = '/usr/local/sbin';
/// ```
const LOCAL_SBIN_DIR: &str = "/usr/local/sbin";

/// What:
///     The profile script that puts the shadow's own folder before the toolchain on login shells' `PATH`.
/// Why:
///     The profile script is written and made removable by the recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILE_SCRIPT_PATH = '/etc/profile.d/mvm-dev-tools-cargo-shadow.sh';
/// ```
const PROFILE_SCRIPT_PATH: &str = "/etc/profile.d/mvm-dev-tools-cargo-shadow.sh";

/// What:
///     The public repository the main build is fetched from.
/// Why:
///     The main build fetches `main` from this one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_SHADOW_REPOSITORY_URL = 'https://github.com/Aquaticats/Monochromatic.git';
/// ```
const CARGO_SHADOW_REPOSITORY_URL: &str = "https://github.com/Aquaticats/Monochromatic.git";

/// What:
///     The folders of cargo-shadow and the crates it uses:
///     fetched to build it.
/// Why:
///     The sparse checkout fetches exactly the packages the main build needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CARGO_SHADOW_SOURCE_FOLDERS: readonly string[] = [ /* ten folder paths */ ];
/// ```
pub const CARGO_SHADOW_SOURCE_FOLDERS: &[&str] = &[
    "package/cargo-shadow",
    "package/cargo-build-folder-copy/core-rust",
    "package/dependency-catalog/core-native",
    "package/disposable-test-folders/core-rust",
    "package/installing-a-user-unit/core-rust",
    "package/old-leftover-removal/core-rust",
    "package/parallel-work-within-a-budget/core-rust",
    "package/quoting-a-word-for-every-shell/core-rust",
    "package/starting-and-watching-programs/core-rust",
    "package/test-harness/empty-home-rust",
];

/// What:
///     The folder the temporary fetch of main builds in.
/// Why:
///     The fetch removes and recreates this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_SOURCE_DIR = '/root/mvm-cargo-shadow-source';
/// ```
const BUILD_SOURCE_DIR: &str = "/root/mvm-cargo-shadow-source";

/// What:
///     The folder the temporary main build owns and removes.
/// Why:
///     Cargo's home and target folder live inside it during the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_DIR = '/root/mvm-cargo-shadow-build';
/// ```
const BUILD_DIR: &str = "/root/mvm-cargo-shadow-build";

/// What:
///     The file the fetch and build output go to until a failure prints them.
/// Why:
///     A failed step prints its own last line from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_LOG = '/root/mvm-cargo-shadow-build.log';
/// ```
const BUILD_LOG: &str = "/root/mvm-cargo-shadow-build.log";

/// What:
///     The folder the main build's program and records stand in.
/// Why:
///     The links point at the program inside it and the commit record lives beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAIN_DIR = `/opt/mvm-dev-tools/cargo-shadow-main`;
/// ```
const MAIN_DIR: &str = "/opt/mvm-dev-tools/cargo-shadow-main";

/// What:
///     The path of the program built from main.
/// Why:
///     Every link for the main build points at this executable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAIN_BINARY = `${MAIN_DIR}/cargo-shadow`;
/// ```
const MAIN_BINARY: &str = "/opt/mvm-dev-tools/cargo-shadow-main/cargo-shadow";

/// What:
///     The path recording the commit main was built from.
/// Why:
///     A successful build writes the fetched commit hash there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAIN_COMMIT = `${MAIN_DIR}/main-commit`;
/// ```
const MAIN_COMMIT: &str = "/opt/mvm-dev-tools/cargo-shadow-main/main-commit";

/// What:
///     `fn shell_quoted_word` wraps one shell word in single quotes and escapes each quote inside it.
/// Why:
///     Messages carry release words and URLs that may hold spaces or quotes,
///     and the generated script must read them as one argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellQuotedWord(word: string): string {
///   return `'${word.replaceAll("'", `'\\''`)}'`;
/// }
/// ```
fn shell_quoted_word(word: &str) -> String {
    // What:     `.replace` turns each single quote into the four characters
    //           that end a quoted run, escape a quote and start a new one.
    // Why:      Single quotes cannot be escaped inside single quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // word.replaceAll("'", "'\\''")
    // ```
    let escaped = word.replace('\'', "'\\''");
    // What:     `format!` builds the quoted word.
    // Why:      The lines paste it where one shell argument belongs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `'${escaped}'`;
    // ```
    return format!("'{escaped}'");
}

/// What:
///     `fn cargo_shadow_release_in_lock` reads the `cargo-shadow` release row
///     from the text of the repository's lock file.
/// Why:
///     The recipe installs the release the lock names,
///     for the architecture the image runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function cargoShadowReleaseInLock({ architecture = 'x64', root, lockText }): Promise<CargoShadowRelease>
/// ```
///
/// Gotcha:
///     `lock_text` is the text of `chromapm.lock.json`,
///     which the caller reads;
///     no file is opened here.
pub fn cargo_shadow_release_in_lock(
    lock_text: &str,
    architecture: DevToolsArchitecture,
) -> Result<DownloadedRelease, String> {
    // What:     `serde_json::from_str(lock_text)` parses the lock text into
    //           a JSON value; `.map_err(...)?` turns a parse error into the
    //           refusal text and returns it early.
    // Why:      Today's function called `JSON.parse(text)`.
    //           This folder reads no file, so the parse is all that is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = JSON.parse(text);
    // ```
    let lock: serde_json::Value =
        serde_json::from_str(lock_text).map_err(|error| return error.to_string())?;
    // What:     `match architecture` turns the recipe architecture into the
    //           lock artifact-row architecture; each arm is one variant.
    // Why:      `download_in_lock` names the artifact row by its own enum,
    //           and x64 and arm64 are the only two rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const artifact = LOCK_ARTIFACT_OF[architecture];
    // ```
    let lock_architecture = match architecture {
        DevToolsArchitecture::Arm64 => Architecture::Arm64,
        DevToolsArchitecture::X64 => Architecture::X64,
    };
    // What:     `download_in_lock(...)` returns the row's release, address
    //           and digest or the refusal sentence.
    // Why:      The same row reader keeps the refusal words and accepted
    //           shape identical to the rest of the lock reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return downloadInLock({ artifact, lock, row: CARGO_SHADOW_ROW });
    // ```
    return download_in_lock(&lock, CARGO_SHADOW_ROW, lock_architecture);
}

/// What:
///     `fn cargo_shadow_install_lines_of` returns the shell lines that download the locked `cargo-shadow` archive,
///     check its recorded sha256,
///     install the finished program,
///     create the `cargo` link in a folder of its own
///     and place that folder before the toolchain on `PATH`.
/// Why:
///     The image installs the finished release from these lines,
///     and a failed download or checksum stops the preparation with a sentence saying no bare cargo runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cargoShadowInstallLinesOf({ release }): readonly string[]
/// ```
pub fn cargo_shadow_install_lines_of(release: &DownloadedRelease) -> Vec<String> {
    // What:     The line that names the release being installed,
    //           quoted as one shell word.
    // Why:      The recipe's log says which release was installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `echo ${shellQuotedWord(`mvm dev tools: installing cargo-shadow ${release.release}`)}`
    // ```
    let installing_line = format!(
        "echo {}",
        shell_quoted_word(
            format!("mvm dev tools: installing cargo-shadow {}", release.release).as_str()
        )
    );
    // What:     The line that stops the preparation when the download fails.
    // Why:      The command must not start with no cargo-shadow on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} could not be fetched from ${release.url}; the command is not started and no bare cargo runs`)} >&2`
    // ```
    let fetch_failure_line = format!(
        "  printf '%s\\n' {} >&2",
        shell_quoted_word(
            format!(
                "mvm: cargo-shadow {} could not be fetched from {}; the command is not started and no bare cargo runs",
                release.release, release.url
            )
            .as_str()
        )
    );
    // What:     The line that stops the preparation when the archive's checksum differs.
    // Why:      A wrong archive must never be installed as cargo-shadow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} has a different checksum than chromapm.lock.json names (${release.sha256}); the command is not started and no bare cargo runs`)} >&2`
    // ```
    let checksum_failure_line = format!(
        "  printf '%s\\n' {} >&2",
        shell_quoted_word(
            format!(
                "mvm: cargo-shadow {} has a different checksum than chromapm.lock.json names ({}); the command is not started and no bare cargo runs",
                release.release, release.sha256
            )
            .as_str()
        )
    );
    // What:     The line that writes the profile script putting the shadow
    //           folder first on `PATH`.
    // Why:      Login shells read the script the recipe writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `printf '%s\\n' ${shellQuotedWord(`export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:$PATH`)} > ${PROFILE_SCRIPT_PATH}`
    // ```
    let profile_script_line = format!(
        "printf '%s\\n' {} > {PROFILE_SCRIPT_PATH}",
        shell_quoted_word(format!("export PATH={DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:$PATH").as_str())
    );
    // What:     The line that stops the preparation when the installed
    //           `cargo` link is not executable.
    // Why:      A missing executable link means no cargo runs at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  printf '%s\\n' ${shellQuotedWord(`mvm: cargo-shadow ${release.release} is installed but its ${CARGO_LINK_NAME} link is not executable; the command is not started and no bare cargo runs`)} >&2`
    // ```
    let link_check_failure_line = format!(
        "  printf '%s\\n' {} >&2",
        shell_quoted_word(
            format!(
                "mvm: cargo-shadow {} is installed but its {CARGO_LINK_NAME} link is not executable; the command is not started and no bare cargo runs",
                release.release
            )
            .as_str()
        )
    );
    // What:     The whole ordered line list, each an owned `String`
    //           because later lines carry formatted words.
    // Why:      The recipe pastes these lines into one shell script in this
    //           order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ /* the lines in order */ ];
    // ```
    return vec![
        installing_line,
        format!(
            "mkdir --parents {DEV_TOOLS_CARGO_SHADOW_DIR} {DEV_TOOLS_CARGO_SHADOW_BIN_DIR} {LOCAL_SBIN_DIR}"
        ),
        format!(
            "if ! curl --fail --location --retry 2 --max-time 600 --output {DEV_TOOLS_DOWNLOAD_PATH} {}; then",
            release.url
        ),
        fetch_failure_line,
        String::from("  exit 1"),
        String::from("fi"),
        format!(
            "if ! printf '%s  %s\\n' {} {DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -; then",
            release.sha256
        ),
        checksum_failure_line,
        String::from("  exit 1"),
        String::from("fi"),
        format!(
            "tar --extract --gzip --file {DEV_TOOLS_DOWNLOAD_PATH} --directory {DEV_TOOLS_CARGO_SHADOW_DIR} --strip-components=1"
        ),
        format!("rm --force {DEV_TOOLS_DOWNLOAD_PATH}"),
        format!("chmod 0755 {DEV_TOOLS_CARGO_SHADOW_BINARY}"),
        format!(
            "ln --force --symbolic {DEV_TOOLS_CARGO_SHADOW_BINARY} {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME}"
        ),
        format!(
            "ln --force --symbolic {DEV_TOOLS_CARGO_SHADOW_BINARY} {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_SHADOW_PROGRAM}"
        ),
        format!(
            "ln --force --symbolic {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME} {LOCAL_SBIN_DIR}/{CARGO_LINK_NAME}"
        ),
        format!(
            "ln --force --symbolic {DEV_TOOLS_CARGO_SHADOW_BINARY} /usr/local/bin/{CARGO_SHADOW_PROGRAM}"
        ),
        profile_script_line,
        format!("chmod 0644 {PROFILE_SCRIPT_PATH}"),
        format!("if ! test -x {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME}; then"),
        link_check_failure_line,
        String::from("  exit 1"),
        String::from("fi"),
    ];
}

/// What:
///     `fn cargo_shadow_ready_lines_of` returns the shell lines a run-commit
///     preparation checks before the caller's command:
///     `cargo` on `PATH` resolves to the installed shadow
///     and its link is executable.
/// Why:
///     A missing program ends the preparation with a sentence saying the
///     command is not started and no bare cargo runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cargoShadowReadyLinesOf(): readonly string[]
/// ```
pub fn cargo_shadow_ready_lines_of() -> Vec<String> {
    // What:     The line naming the missing shadow folder when the link is absent.
    // Why:      The refusal tells the reader where cargo-shadow was expected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  printf '%s\\n' ${shellQuotedWord(`mvm run-commit: cargo-shadow is not installed in ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}; the command is not started and no bare cargo runs`)} >&2`
    // ```
    let missing_line = format!(
        "  printf '%s\\n' {} >&2",
        shell_quoted_word(
            format!(
                "mvm run-commit: cargo-shadow is not installed in {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}; the command is not started and no bare cargo runs"
            )
            .as_str()
        )
    );
    // What:     The line refusing a `cargo` on `PATH` that is some other program.
    // Why:      A plain cargo would build without the shadow's rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  printf '%s\\n' ${shellQuotedWord('mvm run-commit: cargo on PATH is not cargo-shadow; the command is not started and no bare cargo runs')} >&2`
    // ```
    let wrong_cargo_line = format!(
        "  printf '%s\\n' {} >&2",
        shell_quoted_word(
            "mvm run-commit: cargo on PATH is not cargo-shadow; the command is not started and no bare cargo runs"
        )
    );
    // What:     The ordered ready-check lines.
    // Why:      The preparation runs them before the caller's command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ /* the lines in order */ ];
    // ```
    return vec![
        format!("if ! test -x {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME}; then"),
        missing_line,
        String::from("  exit 1"),
        String::from("fi"),
        format!(
            "if test \"$(command -v cargo)\" != {}; then",
            shell_quoted_word(
                format!("{DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME}").as_str()
            )
        ),
        wrong_cargo_line,
        String::from("  exit 1"),
        String::from("fi"),
    ];
}

/// What:
///     `fn cargo_shadow_build_from_main_lines_of` returns the shell lines that
///     fetch main and build cargo-shadow with the recipe's own Rust toolchain,
///     keeping the program and its commit record only when the build succeeds.
/// Why:
///     A run-commit machine builds cargo-shadow from main once,
///     and a failed build keeps the released program with a sentence naming why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cargoShadowBuildFromMainLinesOf({ release, rustRelease, rustTarget }): readonly string[]
/// ```
pub fn cargo_shadow_build_from_main_lines_of(
    release: &DownloadedRelease,
    rust_release: &str,
    rust_target: &str,
) -> Vec<String> {
    // What:     The toolchain folder the recipe rustup installed.
    // Why:      The build runs cargo from this folder and puts it first on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${rustRelease}-${rustTarget}/bin`;
    // ```
    let toolchain_bin =
        format!("{DEV_TOOLS_RUSTUP_HOME}/toolchains/{rust_release}-{rust_target}/bin");
    // What:     The quoted sentence naming the release that runs when the main
    //           build is absent.
    // Why:      A failed main build prints this sentence with the failure's reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallbackLine = shellQuotedWord(`mvm dev tools: cargo-shadow from main could not be built; cargo runs the released ${release.release}`);
    // ```
    let fallback_line = shell_quoted_word(
        format!(
            "mvm dev tools: cargo-shadow from main could not be built; cargo runs the released {}",
            release.release
        )
        .as_str(),
    );
    // What:     The quoted build-start line naming the release.
    // Why:      The log says which release's build from main started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `  echo ${shellQuotedWord(`mvm dev tools: building cargo-shadow from main for ${release.release}`)}`
    // ```
    let build_message_line = format!(
        "  echo {}",
        shell_quoted_word(
            format!(
                "mvm dev tools: building cargo-shadow from main for {}",
                release.release
            )
            .as_str()
        )
    );
    // What:     The sparse-checkout folder list joined by single spaces.
    // Why:      `git sparse-checkout set` takes the folder names as words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // CARGO_SHADOW_SOURCE_FOLDERS.join(' ')
    // ```
    let source_folders_text = CARGO_SHADOW_SOURCE_FOLDERS.join(" ");
    // What:     The quoted Rust toolchain word for `RUSTUP_TOOLCHAIN`.
    // Why:      The build runs the recipe's exact release even when it has
    //           punctuation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shellQuotedWord(rustRelease)
    // ```
    let quoted_rust_release = shell_quoted_word(rust_release);
    // What:     The ordered build-from-main lines.
    // Why:      The recipe runs them every time a machine prepares the toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ /* the lines in order */ ];
    // ```
    return vec![
        String::from("if test -z \"${MVM_DEV_TOOLS_PREPARATION:-}\"; then"),
        build_message_line,
        format!("  rm --recursive --force {BUILD_SOURCE_DIR} {BUILD_DIR}"),
        format!("  rm --force {BUILD_LOG}"),
        String::from("  cargo_shadow_commit=\"\""),
        format!("  if {{ git init --quiet {BUILD_SOURCE_DIR} \\"),
        format!(
            "    && git -C {BUILD_SOURCE_DIR} remote add origin {CARGO_SHADOW_REPOSITORY_URL} \\"
        ),
        format!("    && git -C {BUILD_SOURCE_DIR} sparse-checkout init --cone \\"),
        format!("    && git -C {BUILD_SOURCE_DIR} sparse-checkout set {source_folders_text} \\"),
        format!(
            "    && git -C {BUILD_SOURCE_DIR} fetch --quiet --depth 1 --filter=blob:none origin main \\"
        ),
        format!(
            "    && git -C {BUILD_SOURCE_DIR} checkout --quiet FETCH_HEAD; }} >{BUILD_LOG} 2>&1; then"
        ),
        format!(
            "    cargo_shadow_commit=$(git -C {BUILD_SOURCE_DIR} rev-parse HEAD 2>>{BUILD_LOG} || true)"
        ),
        String::from("  fi"),
        String::from("  if test -n \"$cargo_shadow_commit\" \\"),
        format!(
            "    && PATH={toolchain_bin}:$PATH CARGO_HOME={BUILD_DIR}/cargo-home CARGO_TARGET_DIR={BUILD_DIR}/target RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME} RUSTUP_TOOLCHAIN={quoted_rust_release} {toolchain_bin}/cargo build --release --locked --manifest-path {BUILD_SOURCE_DIR}/package/cargo-shadow/cli/Cargo.toml >>{BUILD_LOG} 2>&1 \\"
        ),
        format!("    && test -x {BUILD_DIR}/target/release/cargo-shadow; then"),
        format!("    install --directory --mode=0755 {MAIN_DIR}"),
        format!(
            "    install --mode=0755 {BUILD_DIR}/target/release/cargo-shadow {MAIN_BINARY}.new"
        ),
        format!("    mv --force {MAIN_BINARY}.new {MAIN_BINARY}"),
        format!("    printf '%s\\n' \"$cargo_shadow_commit\" > {MAIN_COMMIT}"),
        String::from("  else"),
        String::from("    cargo_shadow_failure=\"the failing step printed nothing\""),
        format!("    if test -s {BUILD_LOG}; then"),
        format!("      cat {BUILD_LOG} >&2"),
        format!("      cargo_shadow_failure=$(tail --lines=1 {BUILD_LOG})"),
        String::from("    fi"),
        format!("    rm --force {MAIN_BINARY} {MAIN_BINARY}.new {MAIN_COMMIT}"),
        format!("    printf '%s: %s\\n' {fallback_line} \"$cargo_shadow_failure\" >&2"),
        String::from("  fi"),
        format!("  rm --recursive --force {BUILD_SOURCE_DIR} {BUILD_DIR}"),
        format!("  rm --force {BUILD_LOG}"),
        String::from("fi"),
    ];
}

/// What:
///     `fn cargo_shadow_use_main_lines_of` returns the shell lines that point
///     the `cargo` and `cargo-shadow` links at the main build when it stands,
///     unless the recipe runs as a preparation.
/// Why:
///     A main build replaces the released program for ordinary images,
///     while preparations install only the released one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cargoShadowUseMainLinesOf(): readonly string[]
/// ```
pub fn cargo_shadow_use_main_lines_of() -> Vec<String> {
    // What:     The ordered link lines for the main build.
    // Why:      The recipe appends them after the main build to switch the links.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ /* the lines in order */ ];
    // ```
    return vec![
        String::from("if test -z \"${MVM_DEV_TOOLS_PREPARATION:-}\" \\"),
        format!("  && test -x {MAIN_BINARY}; then"),
        format!("  ln --force --symbolic {MAIN_BINARY} {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/cargo"),
        format!(
            "  ln --force --symbolic {MAIN_BINARY} {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_SHADOW_PROGRAM}"
        ),
        format!(
            "  ln --force --symbolic {DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/{CARGO_LINK_NAME} {LOCAL_SBIN_DIR}/{CARGO_LINK_NAME}"
        ),
        format!("  ln --force --symbolic {MAIN_BINARY} /usr/local/bin/{CARGO_SHADOW_PROGRAM}"),
        String::from("fi"),
    ];
}
