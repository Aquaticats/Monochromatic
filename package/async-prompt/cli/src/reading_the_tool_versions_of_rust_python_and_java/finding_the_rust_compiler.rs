//! What:
//! Finds the `rustc` program on the prompt's `PATH` and classifies it as
//! a rustup proxy,
//! an installed toolchain's compiler,
//! or another compiler.
//! Why:
//! Starship chooses different ways to learn the version by what kind of
//! `rustc` it finds:
//! a proxy selects a toolchain,
//! an installed compiler may
//! answer from its manual page,
//! and any other compiler is asked directly
//! (Starship 1.28.0 `src/modules/rust.rs:436-566`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RustcSource =
//!   | { kind: 'missing' }
//!   | { kind: 'rustup-proxy'; rustup?: string }
//!   | { kind: 'toolchain'; program: string; directory: string; name: string }
//!   | { kind: 'other'; program: string };
//! function rustcSource(workingFolder: string, machine: MachineThePromptRunsOn): RustcSource;
//! ```

/// Import the file metadata reader.
/// What:
/// `fs::metadata` reads a path's kind and identity and follows symbolic links;
/// `fs::canonicalize` resolves every symbolic link to one real path.
/// Why:
/// Starship compares file identities to recognise a rustup proxy and resolves
/// links to find the manager beside the real compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix metadata accessors.
/// What:
/// `MetadataExt` adds `.dev()` and `.ino()` to file metadata on Unix.
/// Why:
/// Two paths name the same file when their device and inode numbers match;
/// `same_file::Handle` compares the same pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync gives `dev` and `ino` on Stats directly.
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The classifier borrows the working folder and keeps the found compiler path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot whose `PATH` and
/// `RUSTUP_HOME` choose the compiler.
/// Why:
/// Tests give a snapshot of variables instead of changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the program lookup on `PATH`.
/// What:
/// `find_program_on_path` resolves a bare program name in the snapshot's `PATH`
/// or checks an explicit path.
/// Why:
/// Starship resolves `rustc` and `rustup` with `which::which_in` against the prompt's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findProgramOnPath } from './running_a_tool_command.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::find_program_on_path;

/// Import the rustup home finder.
/// What:
/// `rustup_home` resolves the folder that holds the installed toolchains.
/// Why:
/// An executable found under `<rustup_home>/toolchains/<name>/bin/rustc`
/// is that toolchain's own compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rustupHome } from './reading_rustup_settings.ts';
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_rustup_settings::rustup_home;

/// The name `rustc` is looked up under.
const RUSTC_PROGRAM_NAME: &str = "rustc";

/// The name the rustup manager program has.
const RUSTUP_PROGRAM_NAME: &str = "rustup";

/// The file-name stems a multicall rustup proxy can carry.
/// `rustup-init` installs `rustc`,
/// `rustup` and the other tools as hard links
/// to one multicall program (Starship 1.28.0 `src/modules/rust.rs:509-535`).
const RUST_BINARY_STEMS: &[&str] = &["rustc", "rustup", "rustup-init"];

/// The sibling names whose shared file identifies a multicall proxy.
const MULTICALL_SIBLING_NAMES: &[&str] = &["cargo", "rustdoc"];

/// The folder under the rustup home that holds installed toolchains.
const TOOLCHAINS_FOLDER_NAME: &str = "toolchains";

/// The number of path parts a path inside `toolchains/` must have:
/// the toolchain folder,
/// `bin`,
/// and the compiler file name.
const TOOLCHAIN_PATH_PART_COUNT: usize = 3;

/// The index of the `bin` part in a path relative to the toolchains folder.
const TOOLCHAIN_BINARY_FOLDER_PART_INDEX: usize = 1;

/// The index of the compiler file name in that relative path.
const TOOLCHAIN_PROGRAM_PART_INDEX: usize = 2;

/// What:
/// What kind of `rustc` Starship found.
/// Why:
/// Each kind takes a different route to the version and the toolchain name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RustcSource =
///   | { kind: 'missing' }
///   | { kind: 'rustup-proxy'; rustup?: string }
///   | { kind: 'toolchain'; program: string; directory: string; name: string }
///   | { kind: 'other'; program: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum RustcSource {
    /// No `rustc` was found on the prompt's `PATH`.
    Missing,
    /// `rustc` is a rustup proxy,
    /// with the manager path when one was found beside it.
    RustupProxy(
        /// What:
        /// The `rustup` manager program found beside the proxy,
        /// or `None` when none stands there;
        /// `Option<PathBuf>` owns the optional path (siblings:
        /// `Option<String>`,
        /// which could not hold every path byte).
        /// Why:
        /// Running that manager with `+toolchain` answers the toolchain name,
        /// and its absence is the ordinary proxy case.
        Option<PathBuf>,
    ),
    /// `rustc` is a compiler inside an installed rustup toolchain folder.
    Toolchain {
        /// The `rustc` path the prompt's `PATH` named.
        program: PathBuf,
        /// The toolchain folder under the rustup home.
        directory: PathBuf,
        /// The toolchain folder's name,
        /// such as `stable-x86_64-unknown-linux-gnu`.
        name: String,
    },
    /// `rustc` is some other compiler program.
    Other(
        /// What:
        /// The path of the `rustc` program the prompt's `PATH` named;
        /// `PathBuf` owns it (siblings:
        /// `Path` borrows,
        /// `String` could not hold every path byte).
        /// Why:
        /// The compiler is started by this path to print its verbose version,
        /// which names the host triple.
        PathBuf,
    ),
}

/// What:
/// The device and inode pair that identifies one file.
/// `u64` is the unsigned 64-bit integer the Unix metadata methods return;
/// its siblings `u32` and `i64` would cut or sign those values.
/// Why:
/// Two paths name the same executable when this pair matches,
/// which is how Starship's `same_file::Handle` recognises a hard link or symlink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: number; inode: number };
/// ```
#[derive(Eq, PartialEq)]
struct FileIdentity {
    /// The file system device number.
    device: u64,
    /// The inode number inside that file system.
    inode: u64,
}

/// What:
/// Reads one file's identity or answers `None` when it cannot be read.
/// Why:
/// Starship treats an unreadable candidate as not matching another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileIdentity(path: string): FileIdentity | undefined {
///   try { const s = statSync(path); return { device: s.dev, inode: s.ino }; }
///   catch { return undefined; }
/// }
/// ```
fn file_identity(path: &Path) -> Option<FileIdentity> {
    // What:
    // `fs::metadata` follows symbolic links and returns the target's metadata.
    // `.ok()?` turns a failed read into `None`.
    // Why:
    // A candidate that does not exist cannot share a file with another path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = tryStat(path);
    // if (metadata === undefined) return undefined;
    // ```
    let metadata: fs::Metadata = fs::metadata(path).ok()?;
    // What:
    // `.dev()` and `.ino()` read the two numbers, and the struct literal
    // wraps them as this file's identity.
    // Why:
    // Equality of the pair is same-file equality.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { device: metadata.dev, inode: metadata.ino };
    // ```
    // What:
    // On Unix `.dev()` and `.ino()` give the device and inode;
    // on Windows the canonical path's hash stands in for that pair.
    // Why:
    // Both platforms need an identity that matches for a hard link or symbolic link,
    // and the standard Windows metadata calls for the pair are still unstable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pair = process.platform === 'win32'
    //   ? { device: 0, inode: hashPath(realpathSync(path)) }
    //   : { device: metadata.dev, inode: metadata.ino };
    // ```
    #[cfg(unix)]
    return Some(FileIdentity {
        device: metadata.dev(),
        inode: metadata.ino(),
    });
    #[cfg(windows)]
    {
        // `metadata` confirmed the path exists; the canonical path gives the identity next.
        let _existing = metadata;
        // What:
        // `fs::canonicalize(path)` resolves every symbolic link to one real path.
        // Why:
        // Two links to one file reach the same canonical path and therefore the same hash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const realPath = realpathSync(path);
        // ```
        let canonical_path: PathBuf = fs::canonicalize(path).ok()?;
        // What:
        // `DefaultHasher::new()` builds a hasher for the canonical path.
        // Why:
        // The identity struct holds two numbers, and a hash gives one number for a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasher = new Hasher();
        // ```
        let mut path_hasher = std::collections::hash_map::DefaultHasher::new();
        // `Hash::hash` mixes the canonical path into the hasher.
        std::hash::Hash::hash(&canonical_path, &mut path_hasher);
        // `Hasher::finish` reads the finished 64-bit hash.
        let path_hash: u64 = std::hash::Hasher::finish(&path_hasher);
        // `Some(FileIdentity { ... })` wraps the identity as the present answer.
        return Some(FileIdentity {
            device: 0,
            inode: path_hash,
        });
    }
}

/// What:
/// Says whether two paths name the same file.
/// Why:
/// Starship compares `same_file::Handle`s for the proxy check and for the
/// multicall proxy's sibling check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFile(left: string, right: string): boolean {
///   const a = fileIdentity(left);
///   return a !== undefined && a.device === fileIdentity(right)?.device && a.inode === fileIdentity(right)?.inode;
/// }
/// ```
fn same_file(
    first: &Path,
    second: &Path,
) -> bool {
    // What:
    // `let Some(identity) = ... else { return false; }` keeps the first file's
    // identity or answers false when it cannot be read.
    // Why:
    // An unreadable file is never the same file as another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstIdentity = fileIdentity(first);
    // if (firstIdentity === undefined) return false;
    // ```
    let Some(first_identity) = file_identity(first) else {
        return false;
    };
    // The same extraction for the second file.
    let Some(second_identity) = file_identity(second) else {
        return false;
    };
    // What:
    // `==` compares the two record values field by field.
    // Why:
    // Matching device and inode numbers mean one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return firstIdentity.device === secondIdentity.device && firstIdentity.inode === secondIdentity.inode;
    // ```
    return first_identity == second_identity;
}

/// What:
/// Lists the `rustup` manager paths Starship checks for a proxy beside `rustc`.
/// Why:
/// A package-manager prefix can expose an unrelated `rustup` beside a real
/// compiler,
/// so the manager next to the wrapper is tried before `PATH`
/// (Starship 1.28.0 `src/modules/rust.rs:481-499`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupCandidates(compiler: string, resolved: string, workingFolder: string, machine: MachineThePromptRunsOn): string[] {
///   const besideResolved = join(dirname(resolved), 'rustup' + suffix);
///   const besideCompiler = join(dirname(compiler), 'rustup' + suffix);
///   const found = findProgramOnPath('rustup', workingFolder, machine.environment);
///   return [besideResolved, besideCompiler, ...(found ? [found] : [])];
/// }
/// ```
fn rustup_candidates(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    compiler: &Path,
    resolved: &Path,
) -> Vec<PathBuf> {
    // What:
    // `format!("{RUSTUP_PROGRAM_NAME}{}", std::env::consts::EXE_SUFFIX)` builds the
    // manager's file name with this platform's executable suffix.
    // Why:
    // On a platform whose programs carry a suffix, the sibling has it too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = 'rustup' + (process.platform === 'win32' ? '.exe' : '');
    // ```
    let manager_file_name: String =
        format!("{RUSTUP_PROGRAM_NAME}{}", std::env::consts::EXE_SUFFIX);
    // What:
    // `.with_file_name(&manager_file_name)` replaces the file part of the
    // resolved compiler path with the manager's name.
    // Why:
    // The manager installed beside the real compiler is the first candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const besideResolved = join(dirname(resolved), managerFileName);
    // ```
    let beside_resolved: PathBuf = resolved.with_file_name(&manager_file_name);
    // The same replacement on the path the prompt's `PATH` named.
    let beside_compiler: PathBuf = compiler.with_file_name(&manager_file_name);
    // What:
    // `vec![...]` builds a growable list of owned candidate paths.
    // Why:
    // The third candidate is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = [besideResolved, besideCompiler];
    // ```
    let mut candidates: Vec<PathBuf> = vec![beside_resolved, beside_compiler];
    // What:
    // `find_program_on_path` searches `PATH` for the manager program.
    // Why:
    // Starship chains `which_in("rustup", ...)` after the two neighbour checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = findProgramOnPath('rustup', workingFolder, machine.environment);
    // ```
    let found_manager: Option<PathBuf> = find_program_on_path(
        Path::new(RUSTUP_PROGRAM_NAME),
        working_folder,
        &machine.environment,
    );
    // What:
    // `if let Some(path)` appends the `PATH`-found manager when there is one.
    // Why:
    // It is a candidate only when found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found !== undefined) candidates.push(found);
    // ```
    if let Some(manager_path) = found_manager {
        candidates.push(manager_path);
    }
    return candidates;
}

/// What:
/// Finds a rustup manager program beside a compiler or on `PATH`.
/// Why:
/// A rustup proxy sometimes has no manager of its own,
/// and Starship then
/// finds one to run `rustup default` and `rustup run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRustup(compiler: string, workingFolder: string, machine: MachineThePromptRunsOn): string | undefined {
///   const resolved = tryCanonicalize(compiler) ?? compiler;
///   return rustupCandidates(compiler, resolved, workingFolder, machine).find((p) => isFile(p));
/// }
/// ```
pub(crate) fn find_rustup(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    compiler: &Path,
) -> Option<PathBuf> {
    // What:
    // `fs::canonicalize` resolves links, and `.unwrap_or_else(|_| compiler.to_path_buf())`
    // uses the original path when it cannot be resolved.
    // Why:
    // Starship uses `dunce::canonicalize` the same way before looking beside the real file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let resolved;
    // try { resolved = realpathSync(compiler); } catch { resolved = compiler; }
    // ```
    let resolved: PathBuf =
        fs::canonicalize(compiler).unwrap_or_else(|_| return compiler.to_path_buf());
    // What:
    // `rustup_candidates` lists the places to look, and `.into_iter()` yields them
    // one by one so `.find` can stop at the first that is a file.
    // Why:
    // `is_file` is the check Starship makes; it does not test executability here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidates.find((candidate) => isFile(candidate));
    // ```
    return rustup_candidates(working_folder, machine, compiler, &resolved)
        .into_iter()
        .find(|candidate| return candidate.is_file());
}

/// What:
/// Says whether a compiler path is hard-linked into a rustup multicall program.
/// Why:
/// A `no-self-update` rustup installation hard-links `rustc`,
/// `cargo` and `rustdoc`
/// to one program without a separate `rustup` file,
/// and Starship still detects it
/// (Starship 1.28.0 `src/modules/rust.rs:509-535`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMulticallRustupProxy(compilerPath: string, resolved: string): boolean {
///   const name = basename(resolved);
///   if (!['rustc', 'rustup', 'rustup-init'].some((stem) => name === stem + suffix)) return false;
///   return ['cargo', 'rustdoc'].some((tool) => {
///     const sibling = join(dirname(resolved), tool + suffix);
///     return sameFile(sibling, compilerPath) || sameFile(join(dirname(compilerPath), tool + suffix), compilerPath);
///   });
/// }
/// ```
fn is_multicall_rustup_proxy(
    compiler_path: &Path,
    resolved: &Path,
) -> bool {
    // What:
    // `resolved.file_name()` lends the final path piece;
    // `.and_then(|name| name.to_str())` gives text only for valid UTF-8;
    // `.is_some_and(|name| ...)` tests the name against the stems.
    // Why:
    // Only a file called `rustc`, `rustup` or `rustup-init` can be the multicall program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = basename(resolved);
    // const isRustBinary = ['rustc', 'rustup', 'rustup-init'].some((stem) => name === stem + suffix);
    // if (!isRustBinary) return false;
    // ```
    let is_rust_binary: bool = resolved
        .file_name()
        .and_then(|name| return name.to_str())
        .is_some_and(|resolved_name| {
            // `any` over the stems compares each spelled name.
            return RUST_BINARY_STEMS.iter().any(|stem| {
                return resolved_name == format!("{stem}{}", std::env::consts::EXE_SUFFIX);
            });
        });
    if !is_rust_binary {
        return false;
    }
    // What:
    // `.iter().any` walks the two sibling tool names and stops at the first match.
    // Why:
    // Starship accepts either `cargo` or `rustdoc` sharing the compiler's file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['cargo', 'rustdoc'].some((tool) => { ... });
    // ```
    return MULTICALL_SIBLING_NAMES.iter().any(|tool| {
        // `format!` builds the sibling file name with the platform's suffix.
        let sibling_name: String = format!("{tool}{}", std::env::consts::EXE_SUFFIX);
        // What:
        // `.with_file_name(&sibling_name)` builds the sibling beside the resolved compiler,
        // and beside the path `PATH` named.
        // Why:
        // Starship checks both folders for the hard link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const besideResolved = join(dirname(resolved), siblingName);
        // const besideCompiler = join(dirname(compilerPath), siblingName);
        // ```
        let beside_resolved: PathBuf = resolved.with_file_name(&sibling_name);
        let beside_compiler: PathBuf = compiler_path.with_file_name(&sibling_name);
        // `same_file` compares each sibling with the compiler's own file identity.
        return same_file(&beside_resolved, compiler_path)
            || same_file(&beside_compiler, compiler_path);
    });
}

/// What:
/// Classifies the `rustc` the prompt's `PATH` finds.
/// Why:
/// The result decides which version sources Starship consults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustcSource(workingFolder: string, machine: MachineThePromptRunsOn): RustcSource;
/// ```
pub(crate) fn rustc_source(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> RustcSource {
    // What:
    // `find_program_on_path` answers the `rustc` path or `None`;
    // `let Some(rustc_path) = ... else { return RustcSource::Missing; }` ends the
    // classification when no compiler is found.
    // Why:
    // Starship returns `RustcSource::Missing` in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rustcPath = findProgramOnPath('rustc', workingFolder, machine.environment);
    // if (rustcPath === undefined) return { kind: 'missing' };
    // ```
    let Some(rustc_path) = find_program_on_path(
        Path::new(RUSTC_PROGRAM_NAME),
        working_folder,
        &machine.environment,
    ) else {
        return RustcSource::Missing;
    };
    // What:
    // `fs::canonicalize` resolves links and `.unwrap_or_else` keeps the original
    // path on failure.
    // Why:
    // The proxy check compares the file identity of the resolved and original paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = tryCanonicalize(rustcPath) ?? rustcPath;
    // ```
    let resolved: PathBuf =
        fs::canonicalize(&rustc_path).unwrap_or_else(|_| return rustc_path.clone());
    // What:
    // `file_identity(&rustc_path)` answers `Some(compiler)` when metadata can be read.
    // Why:
    // Starship's `same_file::Handle::from_path` only compares identities when
    // the compiler file itself can be opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileIdentity(rustcPath) !== undefined) { ... }
    // ```
    if file_identity(&rustc_path).is_some() {
        // What:
        // `rustup_candidates` lists possible managers, and `.into_iter().find(...)`
        // takes the first whose file identity equals the compiler's.
        // Why:
        // A manager sharing the compiler's file means the compiler is the rustup proxy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const manager = rustupCandidates(...).find((r) => sameFile(r, rustcPath));
        // if (manager !== undefined) return { kind: 'rustup-proxy', rustup: manager };
        // ```
        let matching_manager: Option<PathBuf> =
            rustup_candidates(working_folder, machine, &rustc_path, &resolved)
                .into_iter()
                .find(|candidate| return same_file(candidate, &rustc_path));
        if let Some(manager) = matching_manager {
            return RustcSource::RustupProxy(Some(manager));
        }
        // What:
        // `is_multicall_rustup_proxy` checks whether a sibling `cargo` or `rustdoc`
        // shares the compiler's file.
        // Why:
        // A multicall proxy without a `rustup` neighbour is still rustup,
        // and Starship looks for its manager separately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isMulticallRustupProxy(rustcPath, resolved)) {
        //   return { kind: 'rustup-proxy', rustup: findRustup(rustcPath, ...) };
        // }
        // ```
        if is_multicall_rustup_proxy(&rustc_path, &resolved) {
            let manager: Option<PathBuf> = find_rustup(working_folder, machine, &rustc_path);
            return RustcSource::RustupProxy(manager);
        }
    }
    // What:
    // `rustup_home(...)` answers the folder holding installed toolchains,
    // and `if let Some(rustup_home_folder)` handles that branch.
    // Why:
    // A compiler under `<rustup_home>/toolchains/<name>/bin/rustc` is an
    // installed toolchain's compiler, whose manual page may answer without a subprocess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = rustupHome(workingFolder, machine);
    // if (home !== undefined) { ... }
    // ```
    if let Some(rustup_home_folder) = rustup_home(working_folder, machine) {
        // What:
        // `working_folder.join(&rustup_home_folder).join("toolchains")` builds the
        // toolchains root; `join` replaces the base when the home is absolute.
        // Why:
        // Starship calls `context.current_dir.join(home).join("toolchains")` the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(workingFolder, home, 'toolchains');
        // ```
        let toolchains_root: PathBuf = working_folder
            .join(&rustup_home_folder)
            .join(TOOLCHAINS_FOLDER_NAME);
        // What:
        // `fs::canonicalize` resolves links, falling back to the unresolved root.
        // Why:
        // Starship checks both the named root and its real path so a linked home still matches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resolvedRoot = tryCanonicalize(root) ?? root;
        // ```
        let resolved_toolchains_root: PathBuf =
            fs::canonicalize(&toolchains_root).unwrap_or_else(|_| return toolchains_root.clone());
        // What:
        // `for root in [&toolchains_root, &resolved_toolchains_root]` walks the two
        // roots, and the inner `for program in [&rustc_path, &resolved]` walks the two
        // compiler paths.
        // Why:
        // The toolchain directory is found under either root from either program path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const root of [toolchainsRoot, resolvedToolchainsRoot]) {
        //   for (const program of [rustcPath, resolved]) { ... }
        // }
        // ```
        for root in [&toolchains_root, &resolved_toolchains_root] {
            for program in [&rustc_path, &resolved] {
                // What:
                // `program.strip_prefix(root)` lends the relative path when `program`
                // is under that root; `if let Ok(relative)` handles only that case.
                // Why:
                // Only a path below the toolchains folder names an installed toolchain.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!pathIsInside(program, root)) continue;
                // ```
                let relative_path = match program.strip_prefix(root) {
                    Ok(relative) => relative,
                    Err(_) => continue,
                };
                // What:
                // `.components().collect::<Vec<_>>()` collects the relative path's pieces
                // into a growable list for indexed checks.
                // Why:
                // The toolchain layout requires exactly three pieces.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const parts = relativePath.split('/');
                // ```
                let parts = relative_path.components().collect::<Vec<_>>();
                // What:
                // The three conditions test the count, that part 1 is `bin`, and that
                // part 2 is the platform's `rustc` file name.
                // `format!("{RUSTC_PROGRAM_NAME}{}", ...)` builds the expected name.
                // Why:
                // Only that exact layout is an installed toolchain's compiler.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (parts.length !== 3 || parts[1] !== 'bin' || parts[2] !== 'rustc' + suffix) continue;
                // ```
                let expected_program_name: String =
                    format!("{RUSTC_PROGRAM_NAME}{}", std::env::consts::EXE_SUFFIX);
                if parts.len() == TOOLCHAIN_PATH_PART_COUNT
                    && parts[TOOLCHAIN_BINARY_FOLDER_PART_INDEX].as_os_str() == "bin"
                    && parts[TOOLCHAIN_PROGRAM_PART_INDEX].as_os_str()
                        == expected_program_name.as_str()
                {
                    // What:
                    // `parts[0].as_os_str().to_str()` gives the toolchain folder name as text,
                    // and `if let Some(name)` handles a valid UTF-8 name only.
                    // Why:
                    // The answer's toolchain name is an owned UTF-8 string.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const name = parts[0];
                    // if (typeof name === 'string') { ... }
                    // ```
                    if let Some(name) = parts[0].as_os_str().to_str() {
                        // What:
                        // `root.join(name)` builds the toolchain directory,
                        // `rustc_path.clone()` owns the compiler path, and `.to_owned()`
                        // copies the borrowed toolchain name.
                        // Why:
                        // The struct answer owns all three pieces after the loop ends.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return { kind: 'toolchain', program: rustcPath, directory: join(root, name), name };
                        // ```
                        return RustcSource::Toolchain {
                            program: rustc_path.clone(),
                            directory: root.join(name),
                            name: name.to_owned(),
                        };
                    }
                }
            }
        }
    }
    // What:
    // `RustcSource::Other(rustc_path)` builds the last case with the path `PATH` named.
    // Why:
    // A compiler outside a rustup toolchain is asked directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'other', program: rustcPath };
    // ```
    return RustcSource::Other(rustc_path);
}
