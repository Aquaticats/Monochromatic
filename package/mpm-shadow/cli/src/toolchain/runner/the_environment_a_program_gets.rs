//! What:
//! The environment a program this tool starts is given:
//! `toolchain_path_env` (the whole given environment,
//! `HOME` set to the scope's home,
//! and `PATH` led by the scope's exposure,
//! toolchain,
//! cargo,
//! uv,
//! pnpm and npm bin directories),
//! and `pnpm_env`,
//! which adds `PNPM_HOME` and puts that home's `bin` directory first.
//! Why:
//! `cargo binstall`,
//! `pnpm add --global` and `uv tool install` find each other and the freshly installed tools through `PATH`,
//! and must write into the scope's home rather than the account's;
//! pnpm also links a global package relative to the physical spelling of its home,
//! so a home reached through a symbolic link would make `pnpm add --global` write links `pnpm list --global` cannot read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-environment-a-program-gets.ts
//! export function toolchainPathEnv(scope: Scope, env: EnvMap): Record<string, string>;
//! export function pnpmEnv(scope: Scope, env: EnvMap): Record<string, string>;
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map both functions build.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`,
/// an owned path,
/// its sibling `Path` being a borrowed one.
use std::path::PathBuf;

/// Imports the package managers' home and bin directories.
use super::super::layout::{
    manager_native_bin_dirs,
    physical_pnpm_home,
};
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
};

/// What:
/// The environment tool installs run with:
/// the whole given environment,
/// `HOME` set to the scope's home,
/// and
///           `PATH` led by the scope's exposure,
/// toolchain,
/// cargo,
/// uv,
/// pnpm and npm bin directories.
/// Why:
/// `cargo binstall`,
/// `pnpm add --global` and `uv tool install` find each other and the freshly installed
///           tools through `PATH`,
/// and must write into the scope's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainPathEnv(scope: Scope, env: EnvMap): Record<string, string>
/// ```
pub fn toolchain_path_env(
    scope: &Scope,
    env: &EnvMap,
) -> BTreeMap<String, String> {
    let mut merged: BTreeMap<String, String> = env.all().clone();
    merged.insert("HOME".to_string(), scope.home.to_string_lossy().to_string());
    let mut directories: Vec<PathBuf> = manager_native_bin_dirs(scope, env);
    if let Some(existing) = env.get("PATH") {
        directories.extend(std::env::split_paths(existing));
    }
    let joined: String = match std::env::join_paths(&directories) {
        Ok(path) => path.to_string_lossy().to_string(),
        // A directory name holding the separator cannot be joined; fall back to the inherited PATH alone.
        Err(_) => env.get("PATH").unwrap_or("").to_string(),
    };
    merged.insert("PATH".to_string(), joined);
    return merged;
}

/// What:
/// The environment `pnpm` runs with:
/// the toolchain environment with `PNPM_HOME` set to the physical spelling of the pnpm home,
/// and that home's `bin` directory first on `PATH` in the same spelling.
/// Why:
/// pnpm links a global package relative to the spelling of its home,
/// so a home reached through a symbolic link makes `pnpm add --global` write links `pnpm list --global` cannot read,
/// and pnpm refuses a global bin directory that `PATH` holds in another spelling than `PNPM_HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pnpmEnv(scope: Scope, env: EnvMap): Record<string, string>
/// ```
pub fn pnpm_env(
    scope: &Scope,
    env: &EnvMap,
) -> BTreeMap<String, String> {
    let mut merged: BTreeMap<String, String> = toolchain_path_env(scope, env);
    let physical_home: PathBuf = physical_pnpm_home(env, &scope.home);
    let mut directories: Vec<PathBuf> = vec![physical_home.join("bin")];
    if let Some(existing) = merged.get("PATH") {
        directories.extend(std::env::split_paths(existing));
    }
    // A directory name holding the separator cannot be joined; the toolchain PATH then stands as it was.
    if let Ok(path) = std::env::join_paths(&directories) {
        merged.insert("PATH".to_string(), path.to_string_lossy().to_string());
    }
    merged.insert(
        "PNPM_HOME".to_string(),
        physical_home.to_string_lossy().to_string(),
    );
    return merged;
}
