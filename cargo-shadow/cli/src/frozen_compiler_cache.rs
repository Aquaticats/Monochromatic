//! Let Cargo reuse its own compiler fingerprint across cold roots of one frozen install.
//!
//! A check runs `cargo update --workspace --locked` for each root.
//! On a fresh checkout,
//! Cargo can ask the same compiler for its version repeatedly before any target folder exists.
//! See `doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md`.
//! Only Cargo reads or writes its cache.
//! It still makes every lockfile decision itself.

/// Remember even a failed attempt to create the shared directory.
use std::cell::OnceCell;
/// Inspect environment values without requiring Unicode.
use std::ffi::OsString;
/// Set access to the temporary directory when creating it.
use std::fs::Permissions;
/// Use the Unix owner permissions on the new directory.
use std::os::unix::fs::PermissionsExt;
/// Borrow workspace paths and keep an owned Cargo home.
use std::path::{
    Path,
    PathBuf,
};

/// Tie the lifetime of the compiler cache to the install command.
use tempfile::{
    Builder,
    TempDir,
};

/// Keep the same runner interface for ordinary and frozen installs.
use crate::cargo_run::{
    CargoRunner,
    RealCargo,
};
/// Honor an explicit build directory even before checking configuration files.
use crate::lean_keyed_folder::BUILD_DIR_VARIABLE;
/// Check each root for settings that would change the build directory.
use crate::lock_check_build_settings::uses_default_build_folders;

/// Respect explicit directories,
/// compiler hooks and cache settings.
/// A relative Cargo home can mean a different folder at every root.
fn ordinary_home(
    frozen: bool,
    roots: usize,
    read: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    // No other check can reuse a fingerprint in a single-root install.
    if !frozen || roots <= 1 {
        return None;
    }
    for name in [
        BUILD_DIR_VARIABLE,
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_CACHE_RUSTC_INFO",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_RUSTC",
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
    ] {
        if read(name).is_some() {
            return None;
        }
    }
    let home: PathBuf = match read("CARGO_HOME") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(read("HOME")?).join(".cargo"),
    };
    // A literal brace in a path need not be a build directory template.
    if !home.is_absolute() || home.to_str()?.contains(['{', '}']) {
        return None;
    }
    return Some(home);
}

/// Own one temporary folder for the duration of a single command.
/// A nested option distinguishes "haven't tried creating it" from "creation failed".
/// The cell runs its initializer at most once.
struct CompilerCache {
    /// Parent of the private folder and the place Cargo reads user configuration.
    home: PathBuf,
    /// The guard deletes its own folder when the install runner goes away.
    folder: OnceCell<Option<TempDir>>,
}

/// Choose a reusable directory only for a fresh workspace using Cargo's default paths.
impl CompilerCache {
    /// Existing build trees may already have a warm cache.
    /// Check the settings per root because neighboring projects can name different directories.
    fn directory_for(
        &self,
        root: &Path,
    ) -> Option<&Path> {
        if !root.is_absolute()
            || root.join("target").try_exists().unwrap_or(true)
            || !uses_default_build_folders(root, &self.home)
        {
            return None;
        }

        return self.private_directory();
    }

    /// Keep the compiler answer private even in a shared Cargo home.
    /// A read-only or missing home leaves Cargo's original behavior in place.
    fn private_directory(&self) -> Option<&Path> {
        let folder: &Option<TempDir> = self.folder.get_or_init(|| {
            return Builder::new()
                .prefix("cargo-shadow-lock-check-")
                .permissions(Permissions::from_mode(0o700))
                .tempdir_in(&self.home)
                .ok();
        });
        return folder.as_ref().map(TempDir::path);
    }
}

/// Only frozen installs can share compiler answers between read-only checks.
/// Repairs and updates keep their original build paths.
pub(crate) fn install_runner(
    cargo: RealCargo,
    frozen: bool,
    roots: usize,
) -> impl CargoRunner {
    let home: Option<PathBuf> = ordinary_home(frozen, roots, |name| {
        return std::env::var_os(name);
    });
    let cache: Option<CompilerCache> = home.map(|path| {
        return CompilerCache {
            home: path,
            folder: OnceCell::new(),
        };
    });

    // The closure owns both values, like a TypeScript function closing over its locals.
    // The runner trait accepts a function with the same arguments as RealCargo::run.
    return move |root: &Path, args: &[String]| {
        let directory: Option<&Path> = cache.as_ref().and_then(|entry| {
            return entry.directory_for(root);
        });
        return cargo.run_with_build_directory(root, args, directory);
    };
}

/// Exercise directory selection and the lifetime of the private cache.
#[cfg(test)]
#[path = "frozen_compiler_cache_tests.rs"]
mod tests;
