//! What:
//!     The tool names whose command asks for a preparation,
//!     each list by what it asks for.
//! Why:
//!     The same words must ask for the same preparation as today's program asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-work-needs.ts: C_COMPILER_WORDS, JAVASCRIPT_TOOL_WORDS, TOOLCHAIN_ONLY_WORDS, ANDROID_TOOL_WORDS, TASK_RUNNER_WORDS
//! ```

/// What:
///     Tool names whose commands need the Rust toolchain or a C compiler.
///     The sibling would be one pooled list with every tool word;
///     C,
///     JavaScript,
///     Android
///     and pinned-only words ask for different preparations,
///     so each list stays separate.
/// Why:
///     A command naming one of these tools needs Rust and a C compiler installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C_COMPILER_WORDS = ['cargo', 'cargo-nextest', 'cc', 'clippy', 'gcc', 'rustc', 'rustfmt', 'rustup'];
/// ```
pub(crate) const C_COMPILER_WORDS: [&str; 8] = [
    "cargo",
    "cargo-nextest",
    "cc",
    "clippy",
    "gcc",
    "rustc",
    "rustfmt",
    "rustup",
];

/// What:
///     Tool names whose commands need the workspace's JavaScript dependencies.
///     The sibling would be the C compiler list;
///     a Node tool needs no Rust.
/// Why:
///     A command naming one of these tools needs `pnpm install` on the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JAVASCRIPT_TOOL_WORDS = ['npx', 'npm', 'node', 'oxlint', 'playwright', 'pnpm', 'rolldown', 'tsrs'];
/// ```
pub(crate) const JAVASCRIPT_TOOL_WORDS: [&str; 8] = [
    "npx",
    "npm",
    "node",
    "oxlint",
    "playwright",
    "pnpm",
    "rolldown",
    "tsrs",
];

/// What:
///     Tool names that need the pinned toolchain even without a package manifest.
///     The sibling would be putting them in the C or JavaScript lists,
///     which would also install a compiler or the workspace dependencies for them.
/// Why:
///     `pants`,
///     `podman` and `monochromatic-lint` are themselves pinned by the repository lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_ONLY_WORDS = ['monochromatic-lint', 'pants', 'podman'];
/// ```
pub(crate) const TOOLCHAIN_ONLY_WORDS: [&str; 3] = ["monochromatic-lint", "pants", "podman"];

/// What:
///     Tool names whose commands need the Android SDK and a JDK.
///     The sibling would be only the markers;
///     a tool like `adb` or `gradle` asks for the SDK by itself.
/// Why:
///     A command naming one of these tools needs the SDK and Java installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_TOOL_WORDS = ['aapt', 'aapt2', 'adb', 'android', 'apkanalyzer', 'apksigner', 'avdmanager', 'cargo-ndk', 'd8', 'dexdump', 'emulator', 'fastboot', 'gradle', 'gradlew', 'ndk-build', 'sdkmanager', 'zipalign'];
/// ```
pub(crate) const ANDROID_TOOL_WORDS: [&str; 17] = [
    "aapt",
    "aapt2",
    "adb",
    "android",
    "apkanalyzer",
    "apksigner",
    "avdmanager",
    "cargo-ndk",
    "d8",
    "dexdump",
    "emulator",
    "fastboot",
    "gradle",
    "gradlew",
    "ndk-build",
    "sdkmanager",
    "zipalign",
];

/// What:
///     Tool names whose commands need the Android NDK as well as the Android SDK.
///     The sibling would be the Android tool list alone,
///     which also holds words that need only the SDK;
///     these two names start cross-compiles with the NDK.
/// Why:
///     A command naming one of these tools needs the NDK installed beside the SDK.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_NDK_TOOL_WORDS = ['cargo-ndk', 'ndk-build'];
/// ```
pub(crate) const ANDROID_NDK_TOOL_WORDS: [&str; 2] = ["cargo-ndk", "ndk-build"];

/// What:
///     Words that select a repository task.
///     The sibling would be any task runner word;
///     only `pants` selects a repository task here.
/// Why:
///     A `pants` command that names no package still runs a repository task,
///     which needs the workspace dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_RUNNER_WORDS = ['pants'];
/// ```
pub(crate) const TASK_RUNNER_WORDS: [&str; 1] = ["pants"];
