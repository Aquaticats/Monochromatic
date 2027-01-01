//! What:
//! Variables whose values make make,
//! less,
//! editors,
//! build tools and configuration loaders run other code.
//! Why:
//! Make can read rule files,
//! less can run a filter,
//! and editors and compilers can start any program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const LISTED: ListedName[] = [];
//! ```

/// Import the entry type and its makers.
use crate::names_with_extra_power::{
    Door,
    ListedName,
    exact,
    prefix,
    suffix,
};

/// What make reads.
const MAKE_READS: &str = "make reads rules or runs the program named by it";
/// What less runs.
const LESS_RUNS: &str = "less runs the filter named by it";
/// What editors and pagers run.
const RUNS_A_PROGRAM: &str = "a program runs the editor or pager named by it";
/// What build tools run.
const BUILD_RUNS: &str = "a build tool runs the compiler or wrapper named by it";

/// What:
/// Every name that can make make,
/// less,
/// an editor,
/// a pager or a build tool run code.
/// Why:
/// The list comes from the manuals of make,
/// less,
/// common editors and pagers,
/// and build tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LISTED: ListedName[] = [];
/// ```
pub const LISTED: &[ListedName] = &[
    exact("MAKEFLAGS", MAKE_READS, Door::Code),
    exact("MAKEFILES", MAKE_READS, Door::Code),
    exact("MFLAGS", MAKE_READS, Door::Code),
    exact("GNUMAKEFLAGS", MAKE_READS, Door::Code),
    exact("LESSOPEN", LESS_RUNS, Door::Code),
    exact("LESSCLOSE", LESS_RUNS, Door::Code),
    exact("LESSKEY", "less reads key bindings from it", Door::Code),
    exact("EDITOR", RUNS_A_PROGRAM, Door::Code),
    exact("VISUAL", RUNS_A_PROGRAM, Door::Code),
    exact("PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("MANPAGER", RUNS_A_PROGRAM, Door::Code),
    exact("SYSTEMD_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("PSQL_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("MYSQL_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact(
        "SUDO_ASKPASS",
        "sudo runs the program named by it to ask for a password",
        Door::Code,
    ),
    exact(
        "SUDO_EDITOR",
        "sudo runs the editor named by it",
        Door::Code,
    ),
    exact("RUSTC", BUILD_RUNS, Door::Code),
    exact("RUSTC_WRAPPER", BUILD_RUNS, Door::Code),
    exact("RUSTC_WORKSPACE_WRAPPER", BUILD_RUNS, Door::Code),
    exact("RUSTDOC", BUILD_RUNS, Door::Code),
    exact("CARGO_BUILD_RUSTC_WRAPPER", BUILD_RUNS, Door::Code),
    exact(
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
        BUILD_RUNS,
        Door::Code,
    ),
    prefix(
        "CARGO_TARGET_",
        "Cargo uses the linker or runner named by it",
        Door::Code,
    ),
    exact(
        "GOFLAGS",
        "Go reads flags that can name a tool to run",
        Door::Code,
    ),
    exact("CC", BUILD_RUNS, Door::Code),
    exact("CXX", BUILD_RUNS, Door::Code),
    exact("CPP", BUILD_RUNS, Door::Code),
    exact("LD", BUILD_RUNS, Door::Code),
    exact("AR", BUILD_RUNS, Door::Code),
    exact("AS", BUILD_RUNS, Door::Code),
    exact("NM", BUILD_RUNS, Door::Code),
    exact("RANLIB", BUILD_RUNS, Door::Code),
    exact("STRIP", BUILD_RUNS, Door::Code),
    exact("OBJCOPY", BUILD_RUNS, Door::Code),
    exact("OBJDUMP", BUILD_RUNS, Door::Code),
    exact(
        "KUBECONFIG",
        "kubectl reads configuration that can run a credential plugin",
        Door::Code,
    ),
    exact(
        "OPENSSL_CONF",
        "OpenSSL reads configuration that can load providers",
        Door::Code,
    ),
    exact(
        "XDG_CONFIG_HOME",
        "shells and tools read their configuration from this folder",
        Door::Code,
    ),
    exact(
        "RUSTFLAGS",
        "Cargo passes these flags to rustc, which can name a linker or another program",
        Door::Code,
    ),
    exact(
        "CARGO_ENCODED_RUSTFLAGS",
        "Cargo passes these flags to rustc, which can name a linker or another program",
        Door::Code,
    ),
    exact(
        "RUSTDOCFLAGS",
        "Cargo passes these flags to rustdoc, which can load a plugin or run a program",
        Door::Code,
    ),
    exact(
        "CFLAGS",
        "a C compiler reads these flags, which can load a plugin or change what runs",
        Door::Code,
    ),
    exact(
        "CXXFLAGS",
        "a C++ compiler reads these flags, which can load a plugin or change what runs",
        Door::Code,
    ),
    exact(
        "CPPFLAGS",
        "a C and C++ compiler reads these preprocessor flags, which can include another file",
        Door::Code,
    ),
    exact(
        "LDFLAGS",
        "the linker reads these flags, which can load a plugin or name a program",
        Door::Code,
    ),
    exact(
        "RIPGREP_CONFIG_PATH",
        "ripgrep reads flags from it, which can name a preprocessor program",
        Door::Code,
    ),
    exact(
        "FZF_DEFAULT_COMMAND",
        "fzf runs the command named by it to list its choices",
        Door::Code,
    ),
    exact(
        "FZF_DEFAULT_OPTS",
        "fzf reads options from it that can run commands",
        Door::Code,
    ),
    exact(
        "LESS",
        "less reads options from it that can load key bindings or name a filter",
        Door::Code,
    ),
    exact(
        "VIMINIT",
        "Vim runs the commands in it at start",
        Door::Code,
    ),
    exact(
        "EXINIT",
        "vi and ex run the commands in it at start",
        Door::Code,
    ),
    prefix(
        "CMAKE_",
        "CMake reads settings that can name a compiler, a launcher or a toolchain script",
        Door::Code,
    ),
    suffix(
        "FLAGS",
        "a build tool reads flags that can name a program or a plugin",
        Door::Code,
    ),
    suffix(
        "_COMPILER_LAUNCHER",
        "a build tool runs the launcher named by it before its compiler",
        Door::Code,
    ),
    suffix(
        "_LINKER",
        "a build tool runs the linker named by it",
        Door::Code,
    ),
    suffix("_PAGER", "a program runs the pager named by it", Door::Code),
    suffix(
        "_EDITOR",
        "a program runs the editor named by it",
        Door::Code,
    ),
    suffix(
        "_COMMAND",
        "a program runs the command named by it",
        Door::Code,
    ),
];
