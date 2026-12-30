//! What:
//!  Where this machine keeps the Dylint driver whose absence skips a package,
//!  and what the machine reports about that driver and about its cargo cache:
//!  the active toolchain,
//!  the version the driver binary prints,
//!  and whether the pinned `dylint_driver` crate resolves offline.
//! Why:
//!  `cargo-dylint` keeps one driver per toolchain in `DYLINT_DRIVER_PATH`
//!  or in `.dylint_drivers` under the home directory,
//!  and writes the crate it builds a driver from into the per-user cache directory,
//!  so a check that never fetches has to be told both places before it reads anything.
//!  Every fact here is a record or one command's output,
//!  which is what lets the controls pass their own machine
//!  and change no process-wide variable.
//!  No command here installs anything:
//!  `rustup` and the `cargo` of the resolve probe are told not to install a toolchain their selection names,
//!  so a library whose toolchain is absent is a state this check reports
//!  and never a download it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type DriverSite = { rustup: Path; drivers: Path | undefined; scratch: Path | undefined };
//! function driverSiteFromEnvironment(): DriverSite;
//! function activeToolchain(rustup: Path, directory: Path): string; // throws ToolchainGap
//! function driverVersion(driver: Path): [number, number, number] | undefined;
//! function driverUnresolved(cargo: Path, scratch: Path, version: string): string | undefined; // throws string
//! ```

/// Import the variable that keeps `rustup` from installing a toolchain.
use crate::closure::closure_cargo::RUSTUP_INSTALLS_NOTHING;
/// Import the reading of cargo's own answer that the resolve probe shares with the dependency probe,
///  and the whole-answer helper its message quotes with.
use crate::closure::closure_offline_answer::{
    OfflineCause,
    OfflineStop,
    offline_stop,
    whole_answer,
};
/// Import the borrowed operating-system text of environment values and of the home folder.
/// What:
///  `OsStr` is a borrowed path or environment value in the operating system's own encoding,
///  which need not be valid UTF-8;
///  its siblings `OsString` own the bytes and `str` is always UTF-8 text.
/// Why:
///  Environment values and the home folder are compared and joined without assuming UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsStr;
/// Import native paths for the directories and programs the facts name.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process types of the two commands that answer a fact.
use std::process::{
    Command,
    Stdio,
};

/// What:
///  The machine facts the driver check reads.
/// Why:
///  The facts come from the process environment in production and are explicit in tests,
///  so no test changes process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriverSite = { rustup: Path; drivers: Path | undefined; scratch: Path | undefined };
/// ```
#[derive(Clone, Debug)]
pub struct DriverSite {
    /// The `rustup` program that names the active toolchain.
    pub rustup: PathBuf,
    /// The directory of the driver cache:
    ///  `DYLINT_DRIVER_PATH`,
    ///  or `.dylint_drivers` in the home directory,
    ///  or nothing when neither is known.
    pub drivers: Option<PathBuf>,
    /// The directory in which the throwaway crate is written,
    ///  or nothing when no per-user cache directory is known.
    pub scratch: Option<PathBuf>,
}

/// What:
///  The default directory of the Dylint drivers in a home directory.
/// Why:
///  A named function can stand in for the closure that `Option::map` would run over the home directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dylintDriversDirectory(home: Path): Path;
/// ```
fn dylint_drivers_directory(home: &Path) -> PathBuf {
    return home.join(".dylint_drivers");
}

/// What:
///  The per-user cache directory in a home directory.
/// Why:
///  A named function can stand in for the closure that `Option::map` would run over the home directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheDirectory(home: Path): Path;
/// ```
fn cache_directory(home: &Path) -> PathBuf {
    return home.join(".cache");
}

/// What:
///  This tool's scratch directory in a cache directory.
/// Why:
///  A named function can stand in for the closure that `Option::map` would run over the cache directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchDirectory(cache: Path): Path;
/// ```
fn scratch_directory(cache: &Path) -> PathBuf {
    return cache.join("monochromatic-lint");
}

/// What:
///  Which system's folder rule names the per-user cache directory.
/// Why:
///  Linux and macOS keep an absolute `XDG_CACHE_HOME` or `.cache` in the home folder,
///  while Windows uses `%LOCALAPPDATA%` below the publisher's folder;
///  the system is an input so tests on Linux can check the Windows rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachePlatform = 'xdg-unix' | 'macos' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CachePlatform {
    /// What:
    /// Linux and other XDG Unix systems.
    /// Why:
    /// They keep `.cache` in the home folder.
    /// XDG
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'xdg-unix';
    /// ```
    XdgUnix,
    /// What:
    /// macOS.
    /// Why:
    /// It keeps the same `.cache` folder under the home directory.
    /// XDG
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'macos';
    /// ```
    Macos,
    /// What:
    /// Windows.
    /// Why:
    /// It keeps caches under `%LOCALAPPDATA%` below the publisher's folder.
    /// XDG
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows';
    /// ```
    Windows,
}

/// What:
///  Names the system this binary was built for.
/// Why:
///  Production reads the folder rule for its own system,
///  while tests pass the system directly without changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentCachePlatform(): CachePlatform {
///   if (process.platform === 'darwin') return 'macos';
///   if (process.platform === 'win32') return 'windows';
///   return 'xdg-unix';
/// }
/// ```
fn current_cache_platform() -> CachePlatform {
    // What: `cfg!(target_os = "macos")` is a compile-time test turned into a boolean.
    // Why: macOS selects its own variant even though it shares the `.cache` rule with Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'darwin') return 'macos';
    // ```
    if cfg!(target_os = "macos") {
        return CachePlatform::Macos;
    }
    // What: `cfg!(target_os = "windows")` selects the Windows folder rule.
    // Why: Windows uses `LOCALAPPDATA` and only an absolute XDG variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32') return 'windows';
    // ```
    if cfg!(target_os = "windows") {
        return CachePlatform::Windows;
    }
    // What: `CachePlatform::XdgUnix` is the remaining Unix rule.
    // Why: Linux and the other Unix systems read XDG and the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'xdg-unix';
    // ```
    return CachePlatform::XdgUnix;
}

/// What:
///  The scratch directory for one system and its environment values.
/// Why:
///  The folder rule takes the system and variables as inputs,
///  so tests on Linux can check the Windows folder without changing process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchDirectoryFrom(
///   platform: CachePlatform,
///   xdgCacheHome?: string,
///   home?: string,
///   localAppData?: string,
/// ): string | undefined
/// ```
pub fn scratch_directory_from(
    platform: CachePlatform,
    xdg_cache_home: Option<&OsStr>,
    home: Option<&OsStr>,
    local_app_data: Option<&OsStr>,
) -> Option<PathBuf> {
    // What: The cache folder chosen by the older Unix rule.
    // Why: This temporary implementation only carries the previous behaviour so the new tests fail first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = xdgCacheHome ? xdgCacheHome : home ? join(home, '.cache') : undefined;
    // ```
    let cache: Option<PathBuf> = match (platform, xdg_cache_home, local_app_data) {
        (_, Some(set), _) if !set.is_empty() => Some(PathBuf::from(set)),
        _ => match home {
            Some(value) => Some(cache_directory(Path::new(value))),
            None => None,
        },
    };
    // `cache.as_deref().map(scratch_directory)` appends the tool folder.
    // Why: The caller gets this tool's scratch folder or nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cache ? join(cache, 'monochromatic-lint') : undefined;
    // ```
    return cache.as_deref().map(scratch_directory);
}

/// What:
///  Read the machine's facts from the process environment.
/// Why:
///  `DYLINT_DRIVER_PATH` replaces the default driver directory as it does for `cargo-dylint`.
///  The scratch directory is under the per-user cache directory,
///  because the system temporary directory is not a place this repository writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverSiteFromEnvironment(): DriverSite;
/// ```
pub fn driver_site_from_environment() -> DriverSite {
    let home: Option<PathBuf> = std::env::home_dir();
    let drivers: Option<PathBuf> = match std::env::var_os("DYLINT_DRIVER_PATH") {
        Some(set) => Some(PathBuf::from(set)),
        None => home.as_deref().map(dylint_drivers_directory),
    };
    let cache: Option<PathBuf> = match std::env::var_os("XDG_CACHE_HOME") {
        Some(set) if !set.is_empty() => Some(PathBuf::from(set)),
        _ => home.as_deref().map(cache_directory),
    };
    return DriverSite {
        rustup: PathBuf::from("rustup"),
        drivers,
        scratch: cache.as_deref().map(scratch_directory),
    };
}

/// What:
///  Parse a plain `major.minor.patch` version from the last word of a tool's version line.
/// Why:
///  `cargo dylint --version` prints `cargo-dylint 6.3.0` and the driver's `-V` prints a line ending in its version;
///  upstream reads the last space-separated word of each.
///  A version with a pre-release or build suffix is not read,
///  because comparing it needs the full ordering rules and Dylint releases do not use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseVersion(line: string): [number, number, number] | undefined;
/// ```
pub fn parse_version(line: &str) -> Option<(u64, u64, u64)> {
    let word: &str = line.split_whitespace().last()?;
    let mut parts = word.split('.');
    let major: u64 = parts.next()?.parse::<u64>().ok()?;
    let minor: u64 = parts.next()?.parse::<u64>().ok()?;
    let patch: u64 = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    return Some((major, minor, patch));
}

/// What:
///  Why `rustup` could not name the toolchain active in a library directory.
/// Why:
///  Three causes want three different answers:
///  a `rustup` that is not installed is filled by the repository's toolchain task,
///  a selection it reports as not installed is a toolchain the library's own directory installs or links,
///  and every other failed answer names no cause the machine can be told to fill,
///  so it stays a check that could not be made and never a skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolchainGap =
///   | { kind: 'no-rustup'; reason: string }
///   | { kind: 'not-installed'; absence: Uninstalled }
///   | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ToolchainGap {
    /// `rustup` is not on this machine at all.
    NoRustup(
        /// What `rustup` answered.
        String,
    ),
    /// `rustup` answered that a toolchain its selection names is not installed.
    NotInstalled(
        /// Which kind of absent toolchain,
        /// and what it answered.
        Uninstalled,
    ),
    /// `rustup` failed without saying that a toolchain is not installed,
    ///  so the toolchain of the directory is unknown.
    Unreadable(
        /// What `rustup` answered.
        String,
    ),
}

/// What:
///  Which kind of absent toolchain `rustup`'s answer names.
/// Why:
///  Each of the three is a missing prerequisite,
///  and each is filled by a different command:
///  an official toolchain the directory's own file names by `rustup toolchain install` there,
///  a custom toolchain by `rustup toolchain link`,
///  and this machine's default toolchain by installing it.
///  An answer that names none of them is not a skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Uninstalled =
///   | { kind: 'selected'; reason: string }
///   | { kind: 'custom'; reason: string }
///   | { kind: 'default'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Uninstalled {
    /// An official toolchain the library's own toolchain file names,
    ///  which `rustup toolchain install` in that directory installs.
    Selected(
        /// What `rustup` answered.
        String,
    ),
    /// A custom toolchain that is linked rather than installed,
    ///  which `rustup toolchain link` creates.
    Custom(
        /// What `rustup` answered.
        String,
    ),
    /// This machine's default toolchain,
    ///  which `rustup toolchain install` installs.
    Default(
        /// What `rustup` answered.
        String,
    ),
}

/// What:
///  The first word of the output of `rustup show active-toolchain` in a directory.
/// Why:
///  That word names the driver directory.
///  The environment is cleaned as `cargo-dylint` cleans it,
///  because an inherited `RUSTUP_TOOLCHAIN` is not what it asks,
///  and `RUSTUP_AUTO_INSTALL` is set to `0`,
///  because without it `rustup` 1.28.1 and later install the toolchain the directory's file names
///  (`src/config.rs`,
/// `should_auto_install`,
///  at 1.29.3) before answering,
///  which this linter must never do.
///  The first `error` line of a failed answer is quoted,
///  so a progress note before the error is not shown as what `rustup` said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activeToolchain(rustup: Path, directory: Path): string; // throws ToolchainGap
/// ```
pub(crate) fn active_toolchain(
    rustup: &Path,
    directory: &Path,
) -> Result<String, ToolchainGap> {
    let output = match Command::new(rustup)
        .args(["show", "active-toolchain"])
        .current_dir(directory)
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("CARGO")
        .env_remove("RUSTC")
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .output()
    {
        Ok(done) => done,
        // What: a `rustup` that is not on this machine, against one that is and did not start.
        // Why: only the first is a prerequisite the toolchain task fills;
        // a `rustup` that exists and cannot start is a check that could not be made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return { kind: 'no-rustup', reason };
        // return { kind: 'unreadable', reason };
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(ToolchainGap::NoRustup(format!(
                "`{}` does not run ({error})",
                rustup.display()
            )));
        }
        Err(error) => {
            return Err(ToolchainGap::Unreadable(format!(
                "`{}` did not start ({error})",
                rustup.display()
            )));
        }
    };
    if !output.status.success() {
        let said: String = quote_answer(String::from_utf8_lossy(&output.stderr).as_ref());
        let refusal: String = if said.is_empty() {
            format!(
                "`rustup show active-toolchain` failed ({}) and printed nothing on standard error",
                output.status
            )
        } else {
            format!(
                "`rustup show active-toolchain` failed ({}): {said}",
                output.status
            )
        };
        // What: the kind, and the refusal that names the command and its status beside the words.
        // Why: the person who reads a skip has to know which command said that a toolchain is not installed,
        // otherwise rustup's sentence is quoted with no speaker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return notInstalled(withRefusal(absence, refusal));
        // ```
        if let Some(absence) = uninstalled_toolchain(said.as_str(), refusal.as_str()) {
            return Err(ToolchainGap::NotInstalled(absence));
        }
        return Err(ToolchainGap::Unreadable(refusal));
    }
    return match String::from_utf8_lossy(&output.stdout)
        .split_ascii_whitespace()
        .next()
    {
        Some(word) => Ok(word.to_string()),
        // What: an answer that succeeded and named no toolchain.
        // Why: nothing on this machine is known to be absent,
        // so the toolchain is unknown and the packages are checked rather than skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unreadable', reason: 'printed no toolchain' };
        // ```
        None => Err(ToolchainGap::Unreadable(String::from(
            "`rustup show active-toolchain` exited 0 and printed no toolchain",
        ))),
    };
}

/// What:
///  The line of `rustup`'s standard error that names why it failed.
/// Why:
///  `rustup` prints progress notes such as `info: syncing channel updates for ...` before its error,
///  so the first line is not the cause;
///  the first `error` line is,
///  and the fallback is the first line that is not empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteAnswer(stderr: string): string;
/// ```
fn quote_answer(stderr: &str) -> String {
    let mut first: Option<&str> = None;
    for line in stderr.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("error") {
            return trimmed.to_string();
        }
        if first.is_none() {
            first = Some(trimmed);
        }
    }
    // What: the first line that was not empty, or no text at all.
    // Why: a `rustup` that failed silently has nothing to quote, and the caller says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return first ?? '';
    // ```
    return match first {
        Some(line) => line.to_string(),
        None => String::new(),
    };
}

/// What:
///  Which kind of absent toolchain `rustup`'s own words name,
///  or nothing when they name none.
/// Why:
///  That is the one class of failed answer a library's own directory fills,
///  and each kind has its own advice;
///  every other failure is a check that could not be made.
///  The phrases are rustup 1.29.3's own (`src/toolchain.rs`,
/// `with_source`,
///  whose message a failed `show active-toolchain` carries),
///  and each was captured from the installed rustup with a scratch home:
///  `override toolchain '<name>' is not installed: the toolchain file at '<path>' specifies an uninstalled toolchain`
///  (`doc/closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`,
///  whose phrase `src/toolchain.rs:100` builds),
///  `custom toolchain '<name>' specified in override file '<path>' is not installed` (`src/config.rs:722`),
///  and `the default toolchain does not describe an installed toolchain`
///  (`src/toolchain.rs:104`).
///  The kind is read from rustup's own words,
///  and the reason the caller quotes is `refusal`,
///  which names the command that failed and its status beside those words.
///  A failure that merely holds the words,
///  such as a path with `is not installed` in it,
///  names no kind at all and stays a check that could not be made.
///  rustup 1.29.3 builds the same `specifies an uninstalled toolchain` ending for a toolchain file
///  (`src/toolchain.rs:100`) and for a directory override
///  (`ActiveSource::OverrideDb`,
///  `src/toolchain.rs:96`),
///  which no toolchain file describes,
///  so the kind cannot say which of the two the directory has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstalledToolchain(answer: string, refusal: string): Uninstalled | undefined;
/// ```
fn uninstalled_toolchain(
    answer: &str,
    refusal: &str,
) -> Option<Uninstalled> {
    if answer.contains("specified in override file") && answer.contains("is not installed") {
        return Some(Uninstalled::Custom(String::from(refusal)));
    }
    if answer.contains("does not describe an installed toolchain") {
        return Some(Uninstalled::Default(String::from(refusal)));
    }
    if answer.contains("specifies an uninstalled toolchain") {
        return Some(Uninstalled::Selected(String::from(refusal)));
    }
    return None;
}

/// What:
///  The version a driver binary reports,
///  or nothing when it is absent or does not report one.
/// Why:
///  Upstream treats a driver that fails to run or to report a version as outdated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverVersion(driver: Path): [number, number, number] | undefined;
/// ```
pub(crate) fn driver_version(driver: &Path) -> Option<(u64, u64, u64)> {
    if !driver.is_file() {
        return None;
    }
    let output = Command::new(driver)
        .arg("-V")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    return parse_version(String::from_utf8_lossy(&output.stdout).trim_end());
}

/// What:
///  The manifest of the throwaway crate that `cargo-dylint` builds a driver from,
///  without the toolchain-specific name.
/// Why:
///  Resolving it offline answers whether the registry holds the pinned `dylint_driver`
///  and everything it depends on.
///  The empty `[workspace]` table keeps cargo from joining a workspace above the scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeManifest(version: string): string;
/// ```
pub(crate) fn probe_manifest(version: &str) -> String {
    return format!(
        "[package]\nname = \"dylint-driver-probe\"\nversion = \"0.1.0\"\nedition = \"2018\"\n\n[workspace]\n\n[dependencies]\nanyhow = \"1.0\"\nenv_logger = \"0.11\"\ndylint_driver = {{ version = \"={version}\" }}\n"
    );
}

/// What:
///  Resolve the throwaway driver crate offline.
/// Why:
///  A resolution that succeeds means `cargo dylint` can build the driver without the network;
///  the first error line of cargo's message explains a failure.
///  A failure that says a crate or an index entry is not in the cache is the one the warm command fills
///  and is reported as the missing driver;
///  every other failure is a check that could not be made,
///  because running the warm command changes nothing about a manifest cargo cannot parse
///  or a `cargo` rustup cannot choose.
///  The crate lives in a directory named for this process and is removed afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driverUnresolved(cargo: Path, scratch: Path, version: string): string | undefined; // throws string
/// ```
pub(crate) fn driver_unresolved(
    cargo: &Path,
    scratch: &Path,
    version: &str,
) -> Result<Option<String>, String> {
    let run_directory: PathBuf = scratch.join(format!("driver-probe-{}", std::process::id()));
    let package: PathBuf = run_directory.join("dylint-driver-probe");
    let prepared: std::io::Result<()> = prepare_probe(&package, version);
    let verdict: Result<Option<String>, String> = match prepared {
        Err(error) => Err(format!(
            "the scratch crate in {} cannot be written ({error})",
            package.display()
        )),
        Ok(()) => resolve_probe(cargo, &package),
    };
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(&run_directory);
    return verdict;
}

/// Write the throwaway crate.
fn prepare_probe(
    package: &Path,
    version: &str,
) -> std::io::Result<()> {
    std::fs::create_dir_all(package.join("src"))?;
    std::fs::write(package.join("Cargo.toml"), probe_manifest(version))?;
    return std::fs::write(package.join("src").join("main.rs"), "fn main() {}\n");
}

/// What:
///  Run the offline resolution of the throwaway crate.
/// Why:
///  The run starts in the crate's directory,
///  as the build of `cargo-dylint` does in its own temporary directory,
///  so no configuration of the repository applies,
///  and it is told not to install a toolchain either,
///  because a `cargo` reached through rustup's proxy installs the toolchain a directory's file names.
///  A cause the offline copy fills is reported as that gap;
///  any other failure is returned as a check that could not be made,
///  quoting the whole of cargo's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveProbe(cargo: Path, package: Path): string | undefined; // throws string
/// ```
fn resolve_probe(
    cargo: &Path,
    package: &Path,
) -> Result<Option<String>, String> {
    let output = match Command::new(cargo)
        .args([
            "metadata",
            "--offline",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(package.join("Cargo.toml"))
        .current_dir(package)
        .env_remove("RUSTUP_TOOLCHAIN")
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => return Err(format!("cargo does not run ({error})")),
    };
    if output.status.success() {
        return Ok(None);
    }
    // Cargo prints progress notes such as "Locking 81 packages" before its error, so the whole answer is read.
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let stop: OfflineStop = offline_stop(stderr.as_str());
    // What: a requirement no cached version matches is the cold cache here too.
    // Why: this crate pins `dylint_driver` at exactly cargo-dylint's version and has no lockfile,
    // so the only thing a missing version can mean is a cached index that the warm command refreshes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cold = stop.cause === 'missing' || stop.cause === 'no-version';
    // ```
    let cold: bool = matches!(
        stop.cause,
        OfflineCause::Missing | OfflineCause::NoVersionMatches
    );
    if !cold {
        return Err(format!(
            "`cargo metadata --offline` on the throwaway driver crate failed ({}) and cargo's answer names no crate, archive or version the offline copy lacks, so this is not a crate this machine can fetch:\n{}",
            output.status,
            whole_answer(stderr.as_str())
        ));
    }
    return Ok(Some(stop.line));
}

/// Controls of the scratch directory rule stay outside release artifacts.
#[cfg(test)]
#[path = "closure_driver_probe_tests.rs"]
mod tests;
