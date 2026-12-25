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
/// and `PATH` led by the scope's exposure,
/// toolchain,
/// cargo,
/// uv,
/// pnpm and npm bin directories.
/// Why:
/// `cargo binstall`,
/// `pnpm add --global` and `uv tool install` find each other and the freshly installed tools through `PATH`,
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
    return toolchain_path_env_leading(scope, env, &[]);
}

/// What:
/// The same environment as `toolchain_path_env`,
/// with `leading` put at the front of `PATH` before the scope's manager directories and the inherited list.
/// Why:
/// The `uv` route gives a build that may not compile a folder of refusing compiler stand-ins first on `PATH`,
/// and building the list here keeps that folder before every system compiler
/// and before the scope's own exposure and toolchain directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainPathEnvLeading(scope: Scope, env: EnvMap, leading: string[]): Record<string, string>
/// ```
pub fn toolchain_path_env_leading(
    scope: &Scope,
    env: &EnvMap,
    leading: &[PathBuf],
) -> BTreeMap<String, String> {
    // What: `env.all().clone()` copies every variable of the given environment into the map the program gets.
    // Why: A program this tool starts has to see the same variables as the command that started it,
    // except the three this function sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const merged: Record<string, string> = { ...env.all() };
    // ```
    let mut merged: BTreeMap<String, String> = env.all().clone();
    merged.insert("HOME".to_string(), scope.home.to_string_lossy().to_string());
    merged.insert("PATH".to_string(), program_path(scope, env, leading));
    return merged;
}

/// What:
/// `fn program_path(scope: &Scope, env: &EnvMap, leading: &[PathBuf]) -> String` builds the `PATH` a program this
/// tool starts reads:
/// the `leading` directories,
/// then the scope's manager `bin` directories,
/// then every entry the environment's own `PATH` holds.
/// Why:
/// Both the toolchain environment and pnpm's lead `PATH`,
/// and they differ only in what stands first,
/// so the list is read in one place.
/// The inherited list is read as operating-system text,
/// so an entry whose bytes are not valid UTF-8 is an entry like
/// any other and never costs the rest of the list (issue 6803);
/// the result is text because the program's whole environment is text,
/// and a directory name that is not text is written as its nearest text there,
/// which the program then finds empty and walks past.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programPath(scope: Scope, env: EnvMap, leading: string[]): string {
///   const directories = [...leading, ...managerNativeBinDirs(scope, env)]
///   const inherited = env.pathVariable()
///   if (inherited !== undefined) directories.push(...splitPaths(inherited))
///   return joinPaths(directories)
/// }
/// ```
fn program_path(
    scope: &Scope,
    env: &EnvMap,
    leading: &[PathBuf],
) -> String {
    let mut directories: Vec<PathBuf> = leading.to_vec();
    directories.extend(manager_native_bin_dirs(scope, env));
    // What: `env.path_variable()` answers `PATH` as operating-system text;
    // `std::env::split_paths(&inherited)` splits that at this platform's own separator, and `.collect()` gathers
    // the owned paths into one list.
    // Why: The list's separator and its bytes are the platform's, not this function's to re-spell, and one entry
    // whose bytes are not text must not cost the rest of the list (issue 6803).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = env.pathVariable()
    // if (inherited !== undefined) directories.push(...splitPaths(inherited))
    // ```
    if let Some(inherited) = env.path_variable() {
        let entries: Vec<PathBuf> = std::env::split_paths(&inherited).collect();
        directories.extend(entries);
    }
    // What: `std::env::join_paths(...)` joins the directories with the same separator, and `.to_string_lossy()`
    // writes the result as text, replacing a byte sequence that is not text with the replacement character.
    // Why: The program's environment is a map of text, so a directory name that is not text can only be written
    // this way; every other entry stands as it was, and the program walks past the one it cannot open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joinPaths(directories).toString('utf8')   // a name that is not text becomes U+FFFD
    // ```
    return match std::env::join_paths(&directories) {
        // What: `OsString::to_string_lossy()` is the text reading of the joined list, never a refusal.
        // Why: One entry that is not text must not cost every other entry its place on `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok: joined.toString('utf8')
        // ```
        Ok(joined) => joined.to_string_lossy().to_string(),
        // What: `Err(_)` is a directory name holding this platform's separator, which no `PATH` can carry.
        // Why: Refusing the whole list would leave the program with no `PATH` at all, so the inherited one stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: env.pathVariable()?.toString('utf8') ?? ''
        // ```
        Err(_) => match env.path_variable() {
            Some(inherited) => inherited.to_string_lossy().to_string(),
            None => String::new(),
        },
    };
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
    // What: `toolchain_path_env(...)` is the environment every program of this tool gets, which this one extends.
    // Why: pnpm differs from the other managers only in the two values below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const merged: Record<string, string> = toolchainPathEnv(scope, env)
    // ```
    let mut merged: BTreeMap<String, String> = toolchain_path_env(scope, env);
    let physical_home: PathBuf = physical_pnpm_home(env, &scope.home);
    // What: the pnpm home's own `bin` directory as the one leading entry, and the same directory list as the
    // toolchain environment builds with it in front.
    // Why: The leading directory is the same list the environment holds, so it is built by the one function that
    // reads `PATH`, rather than re-read from the text just written into the map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leading = [join(physicalHome, 'bin')]
    // merged.PATH = programPath(scope, env, leading)
    // ```
    let leading: Vec<PathBuf> = vec![physical_home.join("bin")];
    merged.insert("PATH".to_string(), program_path(scope, env, &leading));
    // What: `OsString` of the physical spelling of the pnpm home, as text.
    // Why: pnpm refuses a global bin directory that `PATH` holds in another spelling than `PNPM_HOME`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // merged.PNPM_HOME = physicalHome
    // ```
    merged.insert(
        "PNPM_HOME".to_string(),
        physical_home.to_string_lossy().to_string(),
    );
    return merged;
}
