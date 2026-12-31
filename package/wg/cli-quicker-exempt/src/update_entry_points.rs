//! Recognizes the processes whose network traffic the wg tools keep outside the tunnel.
//! This list is owned by the wg packages,
//! and the toolchain knows nothing about it.
//! A test reads the root and package `BUILD` targets,
//! the `chromapm` verb grammar
//! and the launcher script,
//! and fails when this list falls behind or names something that no longer exists.

/// Raw Unix path bytes for argument comparison.
use std::os::unix::ffi::OsStrExt;
/// Executable paths and install roots.
use std::path::{
    Path,
    PathBuf,
};

/// Root Pants target addresses that fetch from the network.
/// The `.global` forms and the targets that delegate to a fetching target are listed too.
/// The targets `//:chromapm.list`,
/// `//:chromapm.list.global` and `//:chromapm.lock.check` stay off the list:
/// they read the lock and the file system and open no connection.
pub const PANTS_TARGETS: &[&str] = &[
    "//:chromapm.update",
    "//:chromapm.update.global",
    "//:chromapm.install",
    "//:chromapm.install.global",
    "//:chromapm.outdated",
    "//:chromapm.outdated.global",
    "//:bootstrap",
    "//:prepare",
    "//:prepareAndBuild",
    "//:prepareAndBuild--allowFailure",
    "//:prepare.android",
];

/// `chromapm` verbs that fetch from the network,
/// with or without the `-g` flag,
/// including the short alias of `install`
/// and pnpm's own aliases of `update`.
pub const CHROMAPM_VERBS: &[&str] = &[
    "install",
    "i",
    "add",
    "update",
    "up",
    "upgrade",
    "outdated",
    "fetch",
];

/// Path tails of the TypeScript launcher that every root `chromapm.*` target runs to find or download `chromapm`:
/// the source,
/// and the built entry that the targets prefer when it exists.
/// Run directly,
/// outside Pants,
/// it downloads the locked archive before any `chromapm` process exists.
pub const TOOLCHAIN_SCRIPT_TAILS: &[&str] = &[
    "/monorepo-task/core-exec/src/chromapm.ts",
    "/monorepo-task/core-exec/dist/final/node/chromapm.mjs",
];

/// Tail of Pi's CLI entry,
/// the file the installed shim runs with the toolchain's node or another node:
/// a versioned store path whose last components name the package and the bundle.
pub const PI_CLI_TAIL: &str = "/pi-coding-agent/dist/bundle/cli.js";

/// Why a process is kept outside the tunnel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchReason {
    /// A Pants run of a fetching toolchain target.
    PantsTask,
    /// A `chromapm` fetching verb.
    ChromapmVerb,
    /// The TypeScript `chromapm` launcher run by `node`.
    ToolchainScript,
    /// An executable under the toolchain install roots.
    ToolchainPath,
    /// Pi,
    /// the agent harness this repository runs,
    /// whose provider traffic leaves the tunnel.
    PiAgent,
}

/// Wording for a reason.
impl MatchReason {
    /// Plain wording for log lines.
    pub fn describe(self) -> &'static str {
        return match self {
            MatchReason::PantsTask => "a Pants toolchain target that fetches from the network",
            MatchReason::ChromapmVerb => "a chromapm command that fetches from the network",
            MatchReason::ToolchainScript => {
                "the TypeScript chromapm launcher, which downloads from the network"
            }
            MatchReason::ToolchainPath => "an executable under the toolchain install roots",
            MatchReason::PiAgent => {
                "Pi, the agent harness whose provider traffic stays outside the tunnel"
            }
        };
    }

    /// The method that moved a process,
    /// short enough for the unit description the service manager shows,
    /// where the long wording above would push the origin off the line.
    pub fn method_label(self) -> &'static str {
        return match self {
            MatchReason::PantsTask => "a Pants target that fetches from the network",
            MatchReason::ChromapmVerb => "a chromapm command that fetches from the network",
            MatchReason::ToolchainScript => "the TypeScript chromapm launcher",
            MatchReason::ToolchainPath => "a program under the toolchain install roots",
            MatchReason::PiAgent => "Pi, the agent harness",
        };
    }
}

/// The final path component of raw argument bytes.
fn basename(bytes: &[u8]) -> &[u8] {
    return match bytes.iter().rposition(is_slash) {
        Some(index) => &bytes[index + 1..],
        None => bytes,
    };
}

/// Reports a `/` byte.
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Reports whether the executable's own file name is `program`.
/// The file name comes from the resolved `exe` link,
/// which a process cannot rewrite after `exec`,
/// unlike the first command-line word that `exec -a` sets freely.
fn is_program(
    exe: &Path,
    program: &str,
) -> bool {
    return match exe.file_name() {
        Some(name) => name.as_bytes() == program.as_bytes(),
        None => false,
    };
}

/// Reports whether any argument after the first equals one of `names`.
fn has_argument_in(
    args: &[Vec<u8>],
    names: &[&str],
) -> bool {
    for argument in args.iter().skip(1) {
        for name in names {
            if argument.as_slice() == name.as_bytes() {
                return true;
            }
        }
    }
    return false;
}

/// Reports whether the first argument that is not a flag is one of `names`.
fn first_word_in(
    args: &[Vec<u8>],
    names: &[&str],
) -> bool {
    for argument in args.iter().skip(1) {
        if argument.first() == Some(&b'-') {
            continue;
        }
        for name in names {
            if argument.as_slice() == name.as_bytes() {
                return true;
            }
        }
        return false;
    }
    return false;
}

/// Reports whether any argument ends with one of the toolchain script path tails.
fn runs_toolchain_script(args: &[Vec<u8>]) -> bool {
    for argument in args.iter().skip(1) {
        for tail in TOOLCHAIN_SCRIPT_TAILS {
            if argument.ends_with(tail.as_bytes()) {
                return true;
            }
        }
    }
    return false;
}

/// Reports whether the process is Pi.
/// Pi rewrites its process title,
/// which leaves one command-line word,
/// its own name;
/// before that rewrite the exec event carries node and the entry Pi runs.
/// The first word counts only for `node`,
/// so `exec -a pi /usr/bin/curl` does not match.
fn is_pi_agent(
    exe: &Path,
    args: &[Vec<u8>],
) -> bool {
    if !is_program(exe, "node") {
        return false;
    }
    if let Some(first) = args.first()
        && basename(first) == b"pi"
    {
        return true;
    }
    for argument in args.iter().skip(1) {
        if argument.ends_with(PI_CLI_TAIL.as_bytes()) {
            return true;
        }
    }
    return false;
}

/// Reports whether `exe` lies below one of `roots`,
/// comparing whole path components.
fn is_under_any(
    exe: &Path,
    roots: &[PathBuf],
) -> bool {
    for root in roots {
        if exe.starts_with(root) {
            return true;
        }
    }
    return false;
}

/// Decides whether a process is an update entry point,
/// runs from the toolchain install roots,
/// or is Pi.
/// `exe` is the resolved executable,
/// `args` the raw command line with the program name first,
/// and `install_roots` the toolchain root spellings of the watched user.
pub fn classify(
    exe: &Path,
    args: &[Vec<u8>],
    install_roots: &[PathBuf],
) -> Option<MatchReason> {
    if is_under_any(exe, install_roots) {
        return Some(MatchReason::ToolchainPath);
    }
    if is_program(exe, "pants") && has_argument_in(args, PANTS_TARGETS) {
        return Some(MatchReason::PantsTask);
    }
    if is_program(exe, "chromapm") && first_word_in(args, CHROMAPM_VERBS) {
        return Some(MatchReason::ChromapmVerb);
    }
    if is_program(exe, "node") && runs_toolchain_script(args) {
        return Some(MatchReason::ToolchainScript);
    }
    if is_pi_agent(exe, args) {
        return Some(MatchReason::PiAgent);
    }
    return None;
}
