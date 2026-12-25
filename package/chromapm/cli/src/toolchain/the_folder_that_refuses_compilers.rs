//! What:
//! The folder of stand-ins that refuse every compiler and build tool a `uv` source build might start,
//! the environment that puts that folder first on `PATH` and names it in the variables build tools read,
//! and the reader that finds those refusal lines in `uv`'s error output.
//! Why:
//! `uv` may build a plain Python package from a source distribution,
//! which needs no compiler,
//! while a package with a C or Rust extension must fail with a line naming the refused compiler,
//! so the tool stays behind at its installed version instead of compiling on this computer.
//! An absolute path to a compiler inside a package's own build script gets past this folder;
//! that limit is stated in the package README.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-folder-that-refuses-compilers.ts
//! export const THE_REFUSAL_MARKER = 'chromapm refused to start ';
//! export function theFolderThatRefusesCompilers(stateDir: string): string;
//! export function theEnvironmentThatRefusesCompilers(env, folder): Record<string, string>;
//! export function refusedCompilerLines(stderr: string): string[];
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map the child environment is carried in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`,
/// the module that writes the stand-ins and their execute bits.
use std::fs;
/// Imports what this module uses from `std::path`,
/// the borrowed `Path` and owned `PathBuf` types its siblings are `&str` and `String` for text.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the failure type this module answers with.
use super::error::ToolchainError;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The name of the folder under the account's chromapm state folder that holds the stand-ins.
/// Why:
/// Every run that may not compile writes the same stand-ins,
/// so they live beside the account's other chromapm records rather than inside one toolchain root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOLDER_NAME = 'refused-compilers'
/// ```
const THE_FOLDER_NAME: &str = "refused-compilers";

/// What:
/// The text every stand-in writes at the start of its one line,
/// which the reader of `uv`'s error output looks for.
/// Why:
/// `uv` wraps the build backend's error in its own lines,
/// so a line carrying this marker is the stand-in's own refusal and not a guess from the words around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_REFUSAL_MARKER = 'chromapm refused to start '
/// ```
pub const THE_REFUSAL_MARKER: &str = "chromapm refused to start ";

/// What:
/// Every program name that gets a refusing stand-in:
/// the C and C++ compilers,
/// the Rust and Go compilers,
/// the assemblers and linkers,
/// the archivers and object-file tools,
/// the build systems,
/// and the cross compilers a Python build looks for by name.
/// Why:
/// One list is what the folder holds and what the README counts as refused,
/// so a name added to the folder is also tried by the tests that run every stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_PROGRAMS_THAT_BUILD = ['cc', 'c++', 'gcc', ...];
/// ```
pub const THE_PROGRAMS_THAT_BUILD: &[&str] = &[
    "cc",
    "c++",
    "cpp",
    "c89",
    "c99",
    "gcc",
    "g++",
    "gfortran",
    "clang",
    "clang++",
    "clang-cl",
    "rustc",
    "cargo",
    "rustdoc",
    "rust-lld",
    "go",
    "make",
    "gmake",
    "cmake",
    "ninja",
    "meson",
    "ld",
    "lld",
    "ld.lld",
    "ar",
    "as",
    "ranlib",
    "libtool",
    "nm",
    "objcopy",
    "objdump",
    "strip",
    "nasm",
    "yasm",
    "zig",
    "javac",
    "swiftc",
    "dotnet",
    "csc",
    "mcs",
    "x86_64-linux-gnu-gcc",
    "x86_64-linux-gnu-g++",
    "aarch64-linux-gnu-gcc",
    "aarch64-linux-gnu-g++",
    "x86_64-unknown-linux-gnu-gcc",
    "musl-gcc",
];

/// What:
/// Every environment variable a Python build tool reads for a compiler or build program,
/// paired with the name of the stand-in it is pointed at.
/// Why:
/// `setuptools` and `maturin` use `CC`,
/// `CXX`,
/// `CARGO` and `RUSTC` by name before looking on `PATH`,
/// and CMake and Meson read their own variables,
/// so the stand-ins have to be named in the environment as well as put first on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VARIABLES: [string, string][] = [['CC', 'cc'], ['CXX', 'c++'], ...];
/// ```
const THE_VARIABLES: &[(&str, &str)] = &[
    ("CC", "cc"),
    ("CXX", "c++"),
    ("CPP", "cpp"),
    ("AR", "ar"),
    ("AS", "as"),
    ("LD", "ld"),
    ("LDSHARED", "cc"),
    ("LDCXXSHARED", "c++"),
    ("HOST_CC", "cc"),
    ("TARGET_CC", "cc"),
    ("HOST_CXX", "c++"),
    ("TARGET_CXX", "c++"),
    ("NM", "nm"),
    ("RANLIB", "ranlib"),
    ("STRIP", "strip"),
    ("OBJCOPY", "objcopy"),
    ("OBJDUMP", "objdump"),
    ("FC", "gfortran"),
    ("F77", "gfortran"),
    ("F90", "gfortran"),
    ("CARGO", "cargo"),
    ("RUSTC", "rustc"),
    ("RUSTDOC", "rustdoc"),
    ("RUSTC_WRAPPER", "rustc"),
    ("RUSTC_WORKSPACE_WRAPPER", "rustc"),
    ("CARGO_BUILD_RUSTC", "rustc"),
    ("CARGO_BUILD_RUSTC_WRAPPER", "rustc"),
    ("GO", "go"),
    ("MAKE", "make"),
    ("GMAKE", "gmake"),
    ("CMAKE", "cmake"),
    ("NINJA", "ninja"),
    ("MESON", "meson"),
    ("CMAKE_C_COMPILER", "cc"),
    ("CMAKE_CXX_COMPILER", "c++"),
    ("CMAKE_ASM_COMPILER", "cc"),
    ("CMAKE_LINKER", "ld"),
    ("CMAKE_AR", "ar"),
    ("CMAKE_RANLIB", "ranlib"),
    ("CMAKE_STRIP", "strip"),
    ("CMAKE_MAKE_PROGRAM", "make"),
    ("JAVAC", "javac"),
    ("CC_x86_64_unknown_linux_gnu", "cc"),
    ("CXX_x86_64_unknown_linux_gnu", "c++"),
    ("CC_aarch64_unknown_linux_gnu", "cc"),
    ("CXX_aarch64_unknown_linux_gnu", "c++"),
];

/// What:
/// A path as one value of the child's environment.
/// Why:
/// A child's environment is a map of text,
/// and one helper keeps the crate's path-spelling audit table at one row for this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function envText(path: string): string { return path.toString('utf8'); }
/// ```
fn env_text(path: &Path) -> String {
    return path.to_string_lossy().to_string();
}

/// What:
/// The one line a stand-in for `name` writes on standard error before it exits with status 127.
/// Why:
/// It names the refused program,
/// says why the run refused it,
/// and names the option that lifts the refusal,
/// all on one line so a person reading `uv`'s failure sees the reason whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalLine(name: string): string {
///   return `${THE_REFUSAL_MARKER}${name}: this run starts no compiler unless --compile-on-this-computer is given`;
/// }
/// ```
fn refusal_line(name: &str) -> String {
    return format!(
        "{THE_REFUSAL_MARKER}{name}: this run starts no compiler unless --compile-on-this-computer is given"
    );
}

/// What:
/// Writes the stand-in for `name` into `folder`,
/// atomically over any earlier one,
/// and marks it executable.
/// Why:
/// Two runs can create the same stand-in at once,
/// and writing directly over the name could let the other run execute a half-written script that exits 0;
/// a write under a temporary name and a rename keeps every reader seeing a complete script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRefusalShim(folder: string, name: string): void {
///   const body = `#!/bin/sh\nprintf '%s\\n' '${refusalLine(name)}' >&2\nexit 127\n`;
///   const temporary = join(folder, `.${name}.tmp.${process.pid}`);
///   writeFileSync(temporary, body);
///   chmodSync(temporary, 0o755);
///   renameSync(temporary, join(folder, name));
/// }
/// ```
fn write_refusal_shim(
    folder: &Path,
    name: &str,
) -> Result<(), ToolchainError> {
    // What: the script's text, with the refusal line inside single quotes because it holds no single quote of its own.
    // Why: `printf '%s\n'` writes exactly one line and adds no escape interpretation to the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = `#!/bin/sh\nprintf '%s\\n' '${refusalLine(name)}' >&2\nexit 127\n`;
    // ```
    let body: String = format!(
        "#!/bin/sh\nprintf '%s\\n' '{}' >&2\nexit 127\n",
        refusal_line(name)
    );
    // What: the temporary name this write uses before it renames the script into place.
    // Why: it starts with a dot and names the process, so two runs never write the same temporary file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporary = join(folder, `.${name}.tmp.${process.pid}`);
    // ```
    let temporary: PathBuf = folder.join(format!(".{name}.tmp.{}", std::process::id()));
    if let Err(error) = fs::write(&temporary, body) {
        return Err(ToolchainError::failure(format!(
            "cannot write the compiler refusal at {}: {error}",
            shown_in_a_sentence(&temporary)
        )));
    }
    // What: marks the temporary script executable on Unix, where the shell reads its shebang.
    // Why: a script without its execute bit is refused by the shell with its own message instead of ours.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform !== 'win32') chmodSync(temporary, 0o755);
    // ```
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`,
        /// which builds a file's mode from its Unix bits.
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) = fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755)) {
            return Err(ToolchainError::failure(format!(
                "cannot mark the compiler refusal at {} executable: {error}",
                shown_in_a_sentence(&temporary)
            )));
        }
    }
    let target: PathBuf = folder.join(name);
    if let Err(error) = fs::rename(&temporary, &target) {
        return Err(ToolchainError::failure(format!(
            "cannot put the compiler refusal at {}: {error}",
            shown_in_a_sentence(&target)
        )));
    }
    return Ok(());
}

/// What:
/// Creates the folder of compiler stand-ins under `state_dir` and returns its path.
/// Why:
/// The uv route calls this once per install that may not compile,
/// and every caller asks this module for the folder rather than spelling its name again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theFolderThatRefusesCompilers(stateDir: string): string {
///   const folder = join(stateDir, THE_FOLDER_NAME);
///   mkdirSync(folder, { recursive: true });
///   for (const name of THE_PROGRAMS_THAT_BUILD) writeRefusalShim(folder, name);
///   return folder;
/// }
/// ```
pub fn the_folder_that_refuses_compilers(state_dir: &Path) -> Result<PathBuf, ToolchainError> {
    let folder: PathBuf = state_dir.join(THE_FOLDER_NAME);
    if let Err(error) = fs::create_dir_all(&folder) {
        return Err(ToolchainError::failure(format!(
            "cannot create the compiler refusal folder at {}: {error}",
            shown_in_a_sentence(&folder)
        )));
    }
    for name in THE_PROGRAMS_THAT_BUILD {
        write_refusal_shim(&folder, name)?;
    }
    return Ok(folder);
}

/// What:
/// The environment for `uv` when this run may not compile:
/// the folder first on `PATH`,
/// and every compiler variable named in `THE_VARIABLES` pointing at its stand-in there.
/// Why:
/// `uv`'s isolated build environment takes the process's own `PATH` and puts its temporary virtual environment's
/// `bin` folder ahead of it,
/// so the refusal folder stays before every system compiler,
/// and the variables cover build tools that read a compiler's path by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theEnvironmentThatRefusesCompilers(env, folder): Record<string, string> {
///   const next = { ...env };
///   for (const [variable, program] of THE_VARIABLES) next[variable] = join(folder, program);
///   const directories = [folder, ...splitPaths(env.PATH ?? '')];
///   next.PATH = joinPaths(directories);
///   return next;
/// }
/// ```
pub fn the_environment_that_refuses_compilers(
    mut env: BTreeMap<String, String>,
    folder: &Path,
) -> BTreeMap<String, String> {
    for (variable, program) in THE_VARIABLES {
        env.insert((*variable).to_string(), env_text(&folder.join(program)));
    }
    // What: the inherited PATH as a list of directories, with the refusal folder first.
    // Why: `uv` rebuilds the build environment's PATH from this list, so a folder written into the text by hand
    //  could keep an empty entry or the wrong separator on another platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = env.PATH ?? '';
    // const directories = [folder, ...splitPaths(inherited)];
    // ```
    let mut directories: Vec<PathBuf> = vec![folder.to_path_buf()];
    if let Some(inherited) = env.get("PATH") {
        directories.extend(std::env::split_paths(inherited));
    }
    // What: the joined path list, or the refusal folder alone when a directory name cannot be joined.
    // Why: a program given no PATH at all would find no Python or shell either, and the refusal folder is the one
    //  entry this function must add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = joinPaths(directories) ?? folder;
    // ```
    let path: String = match std::env::join_paths(&directories) {
        Ok(joined) => env_text(Path::new(&joined)),
        Err(_) => env_text(folder),
    };
    env.insert("PATH".to_string(), path);
    return env;
}

/// What:
/// The refusal lines a stand-in wrote,
/// in the order `stderr` holds them,
/// with any repeated line kept once.
/// Why:
/// `uv` prints the build backend's own standard error inside its failure,
/// so a line with `THE_REFUSAL_MARKER` names the compiler that was refused,
/// and the sync report puts that line first so the person sees which compiler stopped the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refusedCompilerLines(stderr: string): string[] {
///   const lines: string[] = [];
///   for (const line of stderr.split('\n')) {
///     const trimmed = line.trim();
///     if (trimmed.includes(THE_REFUSAL_MARKER) && !lines.includes(trimmed)) lines.push(trimmed);
///   }
///   return lines;
/// }
/// ```
pub fn refused_compiler_lines(stderr: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in stderr.lines() {
        let trimmed: &str = line.trim();
        if trimmed.contains(THE_REFUSAL_MARKER) && !lines.iter().any(|kept| return kept == trimmed)
        {
            lines.push(trimmed.to_string());
        }
    }
    return lines;
}
