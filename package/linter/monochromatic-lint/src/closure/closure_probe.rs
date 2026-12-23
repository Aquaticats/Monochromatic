//! What:
//!  Check a package's prerequisites on this machine and collect what the compile needs added to its environment.
//! Why:
//!  A package whose prerequisites are missing is skipped with a note that names the missing piece,
//!  never reported as a failure;
//!  a package whose prerequisites are present gets the variables and arguments that its build needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Readiness = { ready: PackageSetup } | { skipped: string };
//! function prepare(prerequisites: Prerequisite[], directory: Path, search: string): Readiness;
//! ```

/// Re-export the setup shape the platform preparations fill,
///  so a caller of the preparation asks this module for it too.
pub use crate::closure::closure_package_setup::PackageSetup;
/// Import the prerequisite kinds and the platform-specific preparations.
use crate::{
    closure::closure_cargo_dependencies::RUSTUP_INSTALLS_NOTHING,
    closure::closure_manifest::Prerequisite,
    closure::closure_probe_ghostty::ghostty_setup,
    closure::closure_probe_platform::{
        android_setup,
        ide_setup,
    },
};
/// Import the borrowed operating-system string type,
///  native paths and the process type that runs `pkg-config`.
use std::{
    ffi::{
        OsStr,
        OsString,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
};

/// Import the execute-bit accessor of Unix permissions.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
///  The result of checking one package's prerequisites.
/// Why:
///  A missing prerequisite is a normal outcome with an explanation,
///  so it is a variant and not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Readiness = { kind: 'ready'; setup: PackageSetup } | { kind: 'skipped'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Readiness {
    /// Every prerequisite holds.
    Ready(
        /// What the package's run needs added.
        PackageSetup,
    ),
    /// A prerequisite is missing;
    ///  the text says which and how to provide it.
    Skipped(
        /// Which prerequisite is missing and how to provide it.
        String,
    ),
}

/// What:
///  Find a program in the directories of a `PATH`-style list.
/// Why:
///  Looking a name up never runs it;
///  the name has been validated as a plain name before it reaches here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findExecutable(name: string, search: string): Path | undefined;
/// ```
pub fn find_executable(
    name: &str,
    search: &OsStr,
) -> Option<PathBuf> {
    for directory in std::env::split_paths(search) {
        let candidate: PathBuf = directory.join(name);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
///  True for a regular file that the owner can execute.
/// Why:
///  On Unix the execute bit decides;
///  elsewhere a file with the name is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: Path): boolean;
/// ```
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    return match std::fs::metadata(path) {
        Ok(metadata) => metadata.is_file() && metadata.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    };
}

/// What:
///  True for a regular file with the given name.
/// Why:
///  A platform without execute bits has no cheaper test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: Path): boolean;
/// ```
#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    return path.is_file();
}

/// What:
///  Check that every named `pkg-config` module is installed.
/// Why:
///  `pkg-config --exists` answers by status and prints nothing;
///  a machine without `pkg-config` has none of the modules either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkModules(modules: string[]): string | undefined; // reason to skip
/// ```
fn check_modules(modules: &[String]) -> Option<String> {
    for module in modules {
        let status = Command::new("pkg-config")
            .arg("--exists")
            .arg(module)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        match status {
            Ok(done) => {
                if !done.success() {
                    return Some(format!(
                        "the system library {module} is not installed (`pkg-config --exists {module}` failed); install its development files"
                    ));
                }
            }
            Err(error) => {
                return Some(format!(
                    "the system library {module} cannot be checked because pkg-config does not run ({error}); install pkg-config and the library's development files"
                ));
            }
        }
    }
    return None;
}

/// What:
///  Check that every named program is on the search path.
/// Why:
///  The compile of the package runs the programs;
///  this program only looks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkExecutables(names: string[], search: string): string | undefined;
/// ```
fn check_executables(
    names: &[String],
    search: &OsStr,
) -> Option<String> {
    for name in names {
        if find_executable(name, search).is_none() {
            return Some(format!(
                "the program {name} is not on PATH; install it or add it to PATH"
            ));
        }
    }
    return None;
}

/// What:
///  Point `QMAKE` at a Qt 6 `qmake`.
/// Why:
///  The Qt build locates Qt by running `qmake`,
///  and a distribution may install only `qmake6`;
///  an existing `QMAKE` the machine owner set is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmakeSetup(search: string, current?: string): [string, string] | string; // variable or reason
/// ```
fn qmake_setup(
    search: &OsStr,
    current: Option<OsString>,
) -> Result<Vec<(String, String)>, String> {
    if let Some(existing) = current
        && Path::new(&existing).is_file()
    {
        return Ok(Vec::<(String, String)>::new());
    }
    for name in ["qmake6", "qmake"] {
        if let Some(found) = find_executable(name, search) {
            return Ok(vec![(
                String::from("QMAKE"),
                found.to_string_lossy().into_owned(),
            )]);
        }
    }
    return Err(String::from(
        "neither qmake6 nor qmake is on PATH and QMAKE names no file; install the Qt 6 development tools",
    ));
}

/// What:
///  The `rustc` program that belongs to the `cargo` program of the check.
/// Why:
///  The active compiler's sysroot names the installed targets;
///  a replacement cargo given by a path keeps its toolchain's `rustc` beside it,
///  while the bare cargo name uses the `rustc` on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerBesideCargo(cargo: Path): Path;
/// ```
fn compiler_beside_cargo(cargo: &Path) -> PathBuf {
    // What: the parent directory of a cargo path and its rustc sibling.
    // Why: tests and toolchain selectors pass a cargo path inside one toolchain directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = path.dirname(cargo);
    // ```
    let Some(parent) = cargo.parent() else {
        return PathBuf::from("rustc");
    };
    // What: a bare cargo name has no directory to hold a sibling compiler.
    // Why: the empty parent of a bare name resolves to `rustc` on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent === '') return 'rustc';
    // ```
    if parent.as_os_str().is_empty() {
        return PathBuf::from("rustc");
    }
    // What: the compiler beside a cargo path.
    // Why: a replacement cargo stands for its whole toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.join(parent, 'rustc');
    // ```
    return parent.join("rustc");
}

/// What:
///  The C compiler program the given Rust target needs for a GNU Windows link.
/// Why:
///  Rust's `x86_64-pc-windows-gnu` target names `x86_64-w64-mingw32-gcc` as its linker,
///  and the same naming rule gives every `-windows-gnu` target its GNU toolchain prefix;
///  other targets need no separate C compiler check here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetCCompiler(target: string): string | undefined;
/// ```
fn target_c_compiler(target: &str) -> Option<String> {
    // What: a target with a GNU Windows environment.
    // Why: only those targets have a target-prefixed GNU C compiler named by rustc.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!target.endsWith('-windows-gnu')) return undefined;
    // ```
    if !target.ends_with("-windows-gnu") {
        return None;
    }
    // What: the architecture part of a target triple.
    // Why: the MinGW compiler prefix starts with the target architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arch = target.split('-')[0];
    // ```
    let Some(arch) = target.split('-').next() else {
        return None;
    };
    // What: refuse an empty architecture.
    // Why: an empty prefix names no executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arch === '') return undefined;
    // ```
    if arch.is_empty() {
        return None;
    }
    // What: the target's GNU C compiler, such as `x86_64-w64-mingw32-gcc`.
    // Why: this is the compiler program the target's linker rule names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${arch}-w64-mingw32-gcc`;
    // ```
    return Some(format!("{arch}-w64-mingw32-gcc"));
}

/// What:
///  Prepare a Rust target build:
///  require the target's standard library and its C compiler and add `--target`.
/// Why:
///  A package that builds for another target cannot compile for the host,
///  so the check has to compile for the target its manifest names.
///  A machine without the target's standard library or its C compiler is skipped with the missing piece
///  and the command that fills it;
///  rustup is told not to install a target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustTargetSetup(target: string, cargo: Path, search: string): PackageSetup; // throws string
/// ```
pub fn rust_target_setup(
    target: &str,
    cargo: &Path,
    search: &OsStr,
) -> Result<PackageSetup, String> {
    // What: the compiler program to ask for its sysroot.
    // Why: the sysroot holds the standard library directory of every installed target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = compilerBesideCargo(cargo);
    // ```
    let compiler: PathBuf = compiler_beside_cargo(cargo);
    // What: ask the active compiler for its sysroot without allowing an install.
    // Why: a proxy rustc or rustup can install a toolchain unless this variable is zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(compiler, ['--print', 'sysroot'], { env: { ...process.env, RUSTUP_AUTO_INSTALL: '0' } });
    // ```
    let output = match Command::new(&compiler)
        .args(["--print", "sysroot"])
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => {
            // What: tell an absent compiler from one that exists and cannot start.
            // Why: only an absent compiler is the gap the repository toolchain install fills.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'ENOENT') throw new Error(`install the Rust toolchain ...`);
            // ```
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(format!(
                    "the Rust compiler `{}` does not run ({error}); install the Rust toolchain with `pants --no-pantsd run //:chromapm.install`",
                    compiler.display()
                ));
            }
            return Err(format!(
                "the Rust compiler `{}` did not start ({error}), so the Rust target {target} cannot be checked",
                compiler.display()
            ));
        }
    };
    // What: a compiler that refuses to print its sysroot.
    // Why: without a sysroot the target's standard library directory is unknown and nothing is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.status !== 0) throw new Error(`rustc --print sysroot failed: ${output.stderr}`);
    // ```
    if !output.status.success() {
        return Err(format!(
            "the Rust target {target} cannot be checked because `{} --print sysroot` failed ({}): {}",
            compiler.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    // What: the sysroot text with surrounding whitespace removed.
    // Why: rustc ends its answer with a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sysroot = output.stdout.trim();
    // ```
    let sysroot: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    // What: refuse an empty sysroot answer.
    // Why: an empty path would join to a relative directory and hide the missing target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sysroot === '') throw new Error('rustc printed no sysroot');
    // ```
    if sysroot.is_empty() {
        return Err(format!(
            "`{} --print sysroot` printed no sysroot, so the Rust target {target} cannot be checked",
            compiler.display()
        ));
    }
    // What: the standard-library directory of the named target inside the sysroot.
    // Why: an installed rust-std target always has this directory, and a missing one leaves it absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = path.join(sysroot, 'lib', 'rustlib', target, 'lib');
    // ```
    let library: PathBuf = Path::new(&sysroot)
        .join("lib")
        .join("rustlib")
        .join(target)
        .join("lib");
    // What: refuse a target whose standard library is not installed.
    // Why: the compile would fail with a missing-target error instead of a named skip with the install command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(library)) throw new Error(`the Rust target ... install it with ...`);
    // ```
    if !library.is_dir() {
        return Err(format!(
            "the Rust target {target} is not installed for the compiler `{}` ({} is missing); add it with `rustup target add {target}` or install the repository toolchain with `pants --no-pantsd run //:chromapm.install`",
            compiler.display(),
            library.display()
        ));
    }
    // What: the C compiler the target requires, if it names one.
    // Why: a Windows GNU target links through a prefixed GNU C compiler you must have on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cCompiler = targetCCompiler(target);
    // ```
    let c_compiler: Option<String> = target_c_compiler(target);
    if let Some(program) = c_compiler.as_deref() {
        // What: whether the target's GNU C compiler or zig is on PATH.
        // Why: zig ships the Windows libraries and is the repository's installed cross-link C compiler.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = findExecutable(program, search) !== undefined || findExecutable('zig', search) !== undefined;
        // ```
        let found: bool =
            find_executable(program, search).is_some() || find_executable("zig", search).is_some();
        if !found {
            return Err(format!(
                "the C compiler for Rust target {target} is not on PATH ({program} was not found, nor was zig); install mingw-w64-gcc, or install zig with `pants --no-pantsd run //:chromapm.install`"
            ));
        }
    }
    // What: the target argument for cargo check.
    // Why: compiling for the host would trigger the package's compile_error for non-Windows targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { environment: [], arguments: ['--target', target] };
    // ```
    return Ok(PackageSetup {
        environment: Vec::<(String, String)>::new(),
        arguments: vec![String::from("--target"), String::from(target)],
    });
}

/// What:
///  Check every prerequisite of a package in manifest order and collect its setup.
/// Why:
///  The first missing prerequisite decides the skip,
///  because the later ones would only repeat the same advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepare(prerequisites: Prerequisite[], directory: Path, cargo: Path, search: string): Readiness;
/// ```
pub fn prepare(
    prerequisites: &[Prerequisite],
    directory: &Path,
    cargo: &Path,
    search: &OsStr,
) -> Readiness {
    let mut setup: PackageSetup = PackageSetup::default();
    for prerequisite in prerequisites {
        let missing: Option<String> = match prerequisite {
            Prerequisite::PkgConfig(modules) => check_modules(modules.as_slice()),
            Prerequisite::Executables(names) => check_executables(names.as_slice(), search),
            Prerequisite::Qmake => match qmake_setup(search, std::env::var_os("QMAKE")) {
                Ok(variables) => {
                    setup.environment.extend(variables);
                    None
                }
                Err(reason) => Some(reason),
            },
            Prerequisite::IdeRuntimeArtifacts => match ide_setup(directory) {
                Ok(variables) => {
                    setup.environment.extend(variables);
                    None
                }
                Err(reason) => Some(reason),
            },
            Prerequisite::LibghosttyOfflineInputs => match ghostty_setup(directory) {
                Ok(variables) => {
                    setup.environment.extend(variables);
                    None
                }
                Err(reason) => Some(reason),
            },
            Prerequisite::AndroidNdk => match android_setup(cargo) {
                Ok(prepared) => {
                    setup.environment.extend(prepared.environment);
                    setup.arguments.extend(prepared.arguments);
                    None
                }
                Err(reason) => Some(reason),
            },
            Prerequisite::RustTarget(target) => {
                match rust_target_setup(target.as_str(), cargo, search) {
                    Ok(prepared) => {
                        setup.environment.extend(prepared.environment);
                        setup.arguments.extend(prepared.arguments);
                        None
                    }
                    Err(reason) => Some(reason),
                }
            }
        };
        if let Some(reason) = missing {
            return Readiness::Skipped(reason);
        }
    }
    return Readiness::Ready(setup);
}

/// Prerequisite probe controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_probe_tests.rs"]
mod tests;
