//! What:
//!  The hash that names the rule library's shared folder:
//!  which files of its package go into the build,
//!  one linear pass over them,
//!  and the folder path under the compiler.
//! Why:
//!  A changed rule must never be answered by an old library build,
//!  and a comment or test of the package must not force a new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function libraryContentHash(library: Path): string;
//! function libraryFolderOf(root: Path, toolchain: string, hash: string): Path;
//! ```

/// Import the native path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The first half of the 64-bit hash the library folder name holds.
/// Why:
///  This is the FNV-1a offset basis,
///  a plain constant with no library needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET_BASIS = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;

/// What:
///  The multiplier of the 64-bit FNV-1a hash.
/// Why:
///  FNV-1a needs no dependency and reads the same on every platform,
///  so the folder name is stable across runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x100000001b3;

/// What:
///  The root files of a library package that can go into its build.
/// Why:
///  The manifest,
///  lockfile,
///  toolchain files and build script decide what Cargo compiles;
///  README,
///  licenses,
///  tests and tooling folders do not,
///  so changing one of those must not make a new library folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_ROOT_FILES = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rust-toolchain', 'build.rs'];
/// ```
const LIBRARY_ROOT_FILES: [&str; 5] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "rust-toolchain",
    "build.rs",
];

/// What:
///  The folders of a library package whose files go into its build.
/// Why:
///  Sources live under `src` and Cargo configuration lives under `.cargo`;
///  every deeper file there is read by the compiler or Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_BUILD_FOLDERS = ['src', '.cargo'];
/// ```
const LIBRARY_BUILD_FOLDERS: [&str; 2] = ["src", ".cargo"];

/// What:
///  Feed one piece of bytes into a 64-bit FNV-1a hash.
/// Why:
///  The loop is one linear pass with constant state,
///  and keeps the hash function small beside the walk that feeds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fnvStep(hash: bigint, bytes: Uint8Array): bigint { for (const byte of bytes) { hash ^= BigInt(byte); hash = BigInt.asUintN(64, hash * 0x100000001b3n); } return hash; }
/// ```
fn fnv_step(
    mut hash: u64,
    bytes: &[u8],
) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    return hash;
}

/// What:
///  Compare two folder children by their file names.
/// Why:
///  A named comparison keeps the directory walk's ordering free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareChildren(left: [string, Path, boolean], right: [string, Path, boolean]): number;
/// ```
fn compare_children(
    left: &(String, PathBuf, bool),
    right: &(String, PathBuf, bool),
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
///  Compare two build inputs by their package-relative paths.
/// Why:
///  The hash must read the same bytes in the same order on every walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareInputs(left: [string, Path], right: [string, Path]): number;
/// ```
fn compare_inputs(
    left: &(String, PathBuf),
    right: &(String, PathBuf),
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
///  Whether a directory entry is a folder,
///  with an unreadable type counted as no.
/// Why:
///  A named check keeps the directory walk free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsDirectory(entry: DirEntry): boolean;
/// ```
fn entry_is_directory(entry: &std::fs::DirEntry) -> bool {
    return match entry.file_type() {
        Ok(kind) => kind.is_dir(),
        Err(_) => false,
    };
}

/// What:
///  Read one file into memory or name the file that failed.
/// Why:
///  The hash reads each build input whole,
///  and its error must say which path was unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBuildInput(path: Path): Uint8Array;
/// ```
fn read_build_input(path: &Path) -> Result<Vec<u8>, String> {
    return match std::fs::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(error) => Err(format!("{} cannot be read ({error})", path.display())),
    };
}

/// What:
///  List the package-relative path and absolute path of every build input of a library package.
/// Why:
///  The hash covers the files that go into the build in a fixed order;
///  a directory walk that pushes and pops a stack stays one iteration with bounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryBuildInputs(library: Path): [string, Path][];
/// ```
fn library_build_inputs(library: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut inputs: Vec<(String, PathBuf)> = Vec::<(String, PathBuf)>::new();
    for name in LIBRARY_ROOT_FILES {
        let path: PathBuf = library.join(name);
        if path.is_file() {
            inputs.push((String::from(name), path));
        }
    }
    let mut stack: Vec<(String, PathBuf)> = Vec::<(String, PathBuf)>::new();
    for name in LIBRARY_BUILD_FOLDERS {
        let path: PathBuf = library.join(name);
        if path.is_dir() {
            stack.push((String::from(name), path));
        }
    }
    while let Some((relative, directory)) = stack.pop() {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                return Err(format!("{} cannot be read ({error})", directory.display()));
            }
        };
        let mut children: Vec<(String, PathBuf, bool)> = Vec::<(String, PathBuf, bool)>::new();
        for listed in entries {
            let entry = match listed {
                Ok(entry) => entry,
                Err(error) => {
                    return Err(format!("{} cannot be read ({error})", directory.display()));
                }
            };
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let path: PathBuf = entry.path();
            let is_directory: bool = entry_is_directory(&entry);
            children.push((name, path, is_directory));
        }
        children.sort_by(compare_children);
        for (name, path, is_directory) in children {
            let child_relative: String = format!("{relative}/{name}");
            if is_directory {
                stack.push((child_relative, path));
            } else if path.is_file() {
                inputs.push((child_relative, path));
            }
        }
    }
    inputs.sort_by(compare_inputs);
    return Ok(inputs);
}

/// What:
///  The hash that names a library folder for one state of its sources.
/// Why:
///  Every path and every byte of the build inputs is hashed,
///  with each length written before its content so two different trees cannot make the same byte stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryContentHash(library: Path): string; // 16 hex digits
/// ```
pub(crate) fn library_content_hash(library: &Path) -> Result<String, String> {
    let inputs: Vec<(String, PathBuf)> = library_build_inputs(library)?;
    let mut hash: u64 = fnv_step(FNV_OFFSET_BASIS, b"closure-library-v1\0");
    for (relative, path) in inputs {
        hash = fnv_step(hash, relative.as_bytes());
        hash = fnv_step(hash, b"\0");
        let bytes: Vec<u8> = read_build_input(path.as_path())?;
        hash = fnv_step(hash, (bytes.len() as u64).to_le_bytes().as_slice());
        hash = fnv_step(hash, bytes.as_slice());
    }
    return Ok(format!("{hash:016x}"));
}

/// What:
///  The folder of one hash under one compiler.
/// Why:
///  The compiler and the hash are both in the path,
///  so neither a changed rule nor a new compiler can reuse an old library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryFolderOf(root: Path, toolchain: string, hash: string): Path { return join(root, toolchain, `library-${hash}`); }
/// ```
pub(crate) fn library_folder_of(
    root: &Path,
    toolchain: &str,
    hash: &str,
) -> PathBuf {
    return root.join(toolchain).join(format!("library-{hash}"));
}
