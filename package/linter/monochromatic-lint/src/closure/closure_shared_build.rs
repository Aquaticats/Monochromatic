//! What:
//!  Build the rule library once in its hash folder and copy its cdylib to the name `--lib-path` accepts.
//! Why:
//!  Cargo's own lock in that folder makes a second builder wait for the first,
//!  and the marker written after a successful copy lets later runs skip cargo altogether.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function ensureLibrary(cargo: Path, library: Path, toolchain: string, folder: Path, search: string): Path;
//! ```

/// Import the variable that keeps rustup from installing a toolchain.
use crate::closure::closure_cargo_dependencies::RUSTUP_INSTALLS_NOTHING;
/// Import the PATH helper that puts the rustup proxy first.
use crate::closure::closure_shared::path_with_rustup_proxy_first;
/// Import the JSON value type that reads cargo's artifact records.
use serde_json::Value;
/// Import the borrowed operating-system string,
///  the path types and the process type that runs cargo.
use std::{
    ffi::OsStr,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Output,
        Stdio,
    },
};

/// What:
///  The marker file in a library folder that names its finished library.
/// Why:
///  A later run reads it and skips cargo altogether when the library is already there,
///  while a folder without it is built under Cargo's own lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_MARKER_FILE = 'library-path';
/// ```
const LIBRARY_MARKER_FILE: &str = "library-path";

/// What:
///  Whether a cargo artifact record names a cdylib target.
/// Why:
///  Only the cdylib artifact is the Dylint library,
///  and a loop names no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindsIncludeCdylib(kinds: JsonValue): boolean;
/// ```
fn kinds_include_cdylib(kinds: &Value) -> bool {
    let Some(array) = kinds.as_array() else {
        return false;
    };
    for kind in array {
        if kind == "cdylib" {
            return true;
        }
    }
    return false;
}

/// What:
///  The finished library path named by an artifact file the compiler produced.
/// Why:
///  `--lib-path` accepts only a filename of the form `DLL_PREFIX <name> @ <toolchain> DLL_SUFFIX`,
///  so the compiler's toolchain goes into the copied file's name beside its artifact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryFilenameOf(artifact: Path, toolchain: string): string | undefined;
/// ```
fn library_filename_of(
    artifact: &Path,
    toolchain: &str,
) -> Option<String> {
    let prefix: &str = std::env::consts::DLL_PREFIX;
    let suffix: &str = std::env::consts::DLL_SUFFIX;
    let name: String = artifact.file_name()?.to_string_lossy().into_owned();
    let stem: &str = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
    return Some(format!("{prefix}{stem}@{toolchain}{suffix}"));
}

/// What:
///  Read the cdylib artifact path from a `cargo build --message-format json` answer.
/// Why:
///  Cargo names the library by the package's target name and platform suffix,
///  and its artifact record is the one source that knows both without parsing the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cdylibArtifactOf(stdout: string): Path | undefined;
/// ```
fn cdylib_artifact_of(stdout: &str) -> Option<PathBuf> {
    for line in stdout.lines() {
        let value: Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };
        if value["reason"] != "compiler-artifact" {
            continue;
        }
        let is_cdylib: bool = kinds_include_cdylib(&value["target"]["kind"]);
        if !is_cdylib {
            continue;
        }
        if let Some(filenames) = value["filenames"].as_array() {
            for filename in filenames {
                if let Some(text) = filename.as_str()
                    && text.ends_with(std::env::consts::DLL_SUFFIX)
                {
                    return Some(PathBuf::from(text));
                }
            }
        }
    }
    return None;
}

/// What:
///  Copy one file to another through a uniquely named temporary file beside it.
/// Why:
///  A reader holding the final name never sees a half-copied file,
///  and the process number keeps concurrent builders' temporary names apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyFileAtomically(from: Path, to: Path): void;
/// ```
fn copy_file_atomically(
    from: &Path,
    to: &Path,
) -> Result<(), String> {
    if to.exists() {
        return Ok(());
    }
    let Some(parent) = to.parent() else {
        return Err(format!("{} has no parent folder", to.display()));
    };
    let target_name: String = match to.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let temporary: PathBuf = parent.join(format!(".copy-{}-{target_name}", std::process::id()));
    match std::fs::copy(from, &temporary) {
        Ok(_) => {}
        Err(error) => {
            return Err(format!(
                "{} cannot be copied to {} ({error})",
                from.display(),
                temporary.display()
            ));
        }
    }
    if let Err(error) = std::fs::rename(&temporary, to) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&temporary);
        if !to.exists() {
            return Err(format!(
                "{} cannot be moved to {} ({error})",
                temporary.display(),
                to.display()
            ));
        }
    }
    return Ok(());
}

/// What:
///  Build the rule's library once for one compiler and source state,
///  or find it already built.
/// Why:
///  The marker file is written only after a successful build and copy,
///  so its presence means the library file can be loaded.
///  A missing marker runs `cargo build --release` with this folder as its target and build folder;
///  Cargo's own lock makes a second builder wait and then reuse the build.
///  The environment matches Dylint's library build:
///  offline,
///  no toolchain install,
///  no inherited `RUSTFLAGS`,
///  no inherited `CARGO`,
///  `RUSTC` or `RUSTUP_TOOLCHAIN`,
///  and the rustup proxy first on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureLibrary(cargo: Path, library: Path, toolchain: string, folder: Path, search: string): Path;
/// ```
pub(crate) fn ensure_library(
    cargo: &Path,
    library: &Path,
    toolchain: &str,
    folder: &Path,
    search: &OsStr,
) -> Result<PathBuf, String> {
    let marker: PathBuf = folder.join(LIBRARY_MARKER_FILE);
    if let Ok(text) = std::fs::read_to_string(&marker) {
        let recorded: PathBuf = PathBuf::from(text.trim());
        if recorded.is_file() {
            return Ok(recorded);
        }
    }
    match std::fs::create_dir_all(folder) {
        Ok(()) => {}
        Err(error) => {
            return Err(format!("{} cannot be made ({error})", folder.display()));
        }
    }
    let manifest: PathBuf = library.join("Cargo.toml");
    let mut command: Command = Command::new(cargo);
    command
        .arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(folder)
        .args(["--message-format", "json"])
        .current_dir(library)
        .env("CARGO_NET_OFFLINE", "true")
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .env("CARGO_TARGET_DIR", folder)
        .env("CARGO_BUILD_BUILD_DIR", folder)
        .env_remove("CARGO")
        .env_remove("RUSTC")
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("RUSTFLAGS")
        .stdin(Stdio::null());
    if let Some(path) = path_with_rustup_proxy_first(search) {
        command.env("PATH", path);
    }
    let output: Output = match command.output() {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "cargo build of the library does not start: {error}"
            ));
        }
    };
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(format!(
            "`cargo build --release` of the Dylint library {} failed ({}): {}",
            library.display(),
            output.status,
            stderr.trim_end()
        ));
    }
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let Some(artifact) = cdylib_artifact_of(stdout.as_str()) else {
        return Err(format!(
            "`cargo build --release` of the Dylint library {} printed no cdylib artifact",
            library.display()
        ));
    };
    if !artifact.is_file() {
        return Err(format!(
            "the built library artifact {} does not exist",
            artifact.display()
        ));
    }
    let Some(filename) = library_filename_of(artifact.as_path(), toolchain) else {
        return Err(format!(
            "the built library artifact {} has no cdylib filename",
            artifact.display()
        ));
    };
    let final_path: PathBuf = folder.join(filename);
    copy_file_atomically(artifact.as_path(), final_path.as_path())?;
    let marker_temporary: PathBuf =
        folder.join(format!(".{LIBRARY_MARKER_FILE}-{}", std::process::id()));
    match std::fs::write(&marker_temporary, final_path.to_string_lossy().as_bytes()) {
        Ok(()) => {}
        Err(error) => {
            return Err(format!(
                "{} cannot be written ({error})",
                marker_temporary.display()
            ));
        }
    }
    if let Err(error) = std::fs::rename(&marker_temporary, &marker) {
        let _removed: std::io::Result<()> = std::fs::remove_file(&marker_temporary);
        return Err(format!(
            "{} cannot be moved into place ({error})",
            marker.display()
        ));
    }
    return Ok(final_path);
}
