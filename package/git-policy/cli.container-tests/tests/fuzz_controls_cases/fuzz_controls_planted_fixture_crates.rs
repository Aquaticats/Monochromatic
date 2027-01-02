//! What:
//!  The waits-logs-and-checksums crate a made-up planted repository names.
//! Why:
//!  The worktree_copy_owner plant edits that crate,
//!  which the recorded wrapper crate table predates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // declareWaitsLogsAndChecksumsCrate(repository);
//! ```

/// Import the reading and writing of the fixture files.
/// What:
///  `fs` writes the made-up manifest and the two placeholder files.
/// Why:
///  The fixture repository is a plain folder tree made before the workflow starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed folder path.
/// What:
///  `Path` is a borrowed filesystem path (its sibling `PathBuf` owns one).
/// Why:
///  The caller hands in its fixture repository's package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `declare_waits_logs_and_checksums_crate` adds the waits crate to a made-up wrapper manifest
///  and writes its placeholder manifest,
///  lock and source folder.
/// Why:
///  The planted workflow reads the wrapper's path dependencies from that manifest,
///  so its copy holds the crate whose module the worktree_copy_owner plant edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declareWaitsLogsAndChecksumsCrate(packageRoot: string): void {
///   const manifest = join(packageRoot, 'git-policy/cli/Cargo.toml');
///   appendFileSync(manifest, '[target.\'cfg(unix)\'.dependencies.waits-logs-and-checksums]\npath = "../../waits-logs-and-checksums/core-rust"\n');
///   const crateRoot = join(packageRoot, 'waits-logs-and-checksums/core-rust');
///   mkdirSync(join(crateRoot, 'src'), { recursive: true });
///   writeFileSync(join(crateRoot, 'Cargo.toml'), 'fixture:package/waits-logs-and-checksums/core-rust/Cargo.toml\n');
///   writeFileSync(join(crateRoot, 'Cargo.lock'), 'fixture:package/waits-logs-and-checksums/core-rust/Cargo.lock\n');
/// }
/// ```
pub fn declare_waits_logs_and_checksums_crate(package_root: &Path) {
    // What: `manifest` is the made-up wrapper manifest `declare_recorded_crates` wrote.
    // Why:  The snapshot reads the wrapper's crates from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifest = join(packageRoot, 'git-policy/cli/Cargo.toml');
    // ```
    let manifest: PathBuf = package_root
        .join("git-policy")
        .join("cli")
        .join("Cargo.toml");
    // What: `written` holds the manifest text before the new dependency.
    // Why:  The path dependency appends to the recorded ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = readFileSync(manifest, 'utf8');
    // ```
    let written: String =
        fs::read_to_string(manifest.as_path()).expect("made-up wrapper manifest reads");
    // What: `dependency` is the manifest table naming the waits crate by its path from the wrapper.
    // Why:  Cargo and the snapshot resolve the crate relative to the wrapper's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dependency = '[target.\'cfg(unix)\'.dependencies.waits-logs-and-checksums]\npath = "../../waits-logs-and-checksums/core-rust"\n';
    // ```
    let dependency: &str = "[target.'cfg(unix)'.dependencies.waits-logs-and-checksums]\npath = \"../../waits-logs-and-checksums/core-rust\"\n";
    // What: `fs::write` rewrites the manifest with the dependency at its end.
    // Why:  The parser then finds the waits crate beside the recorded ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(manifest, written + dependency);
    // ```
    if let Err(error) = fs::write(manifest.as_path(), format!("{written}{dependency}")) {
        panic!(
            "write fixture wrapper manifest {}: {error}",
            manifest.display()
        );
    }
    // What: `crate_root` is the waits crate's folder below the package folder.
    // Why:  Its manifest and lock stand at the relative path the wrapper names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateRoot = join(packageRoot, 'waits-logs-and-checksums/core-rust');
    // ```
    let crate_root: PathBuf = package_root
        .join("waits-logs-and-checksums")
        .join("core-rust");
    // What: `source_folder` is the crate's `src` folder.
    // Why:  The plant module is written there after this helper returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(crateRoot, 'src'), { recursive: true });
    // ```
    let source_folder: PathBuf = crate_root.join("src");
    if let Err(error) = fs::create_dir_all(source_folder.as_path()) {
        panic!(
            "create fixture crate folder {}: {error}",
            source_folder.display()
        );
    }
    // What: Write each placeholder crate file in the order the recorded entries use.
    // Why:  The copy checks both exist before the planted edit finds the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, text] of [['Cargo.toml', ...], ['Cargo.lock', ...]]) writeFileSync(join(crateRoot, name), text);
    // ```
    for (name, text) in [
        (
            "Cargo.toml",
            "fixture:package/waits-logs-and-checksums/core-rust/Cargo.toml\n",
        ),
        (
            "Cargo.lock",
            "fixture:package/waits-logs-and-checksums/core-rust/Cargo.lock\n",
        ),
    ] {
        // What: `target` is one placeholder file path.
        // Why:  The panic names the file if writing it fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = join(crateRoot, name);
        // ```
        let target: PathBuf = crate_root.join(name);
        if let Err(error) = fs::write(target.as_path(), text) {
            panic!("write fixture file {}: {error}", target.display());
        }
    }
}
