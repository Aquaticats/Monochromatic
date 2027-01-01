//! Single source of truth for the application's platform identity strings.
//!
//! The app is named in three different identity systems,
//!  and the strings MUST NOT drift,
//!  so they live here instead of scattered across modules:
//!
//! - Linux:
//!    `APP_ID` (`monochromatic.music-player`) is the Wayland app id
//!    and the `<APP_ID>.desktop` basename.
//!    KDE matches the running window to the launcher entry by it,
//!    and `share/applications/monochromatic.music-player.desktop` is named after it,
//!   so changing it is a breaking change.
//!    Read only on Linux (launcher.rs).
//! - macOS:
//!    the bundle id is `MACOS_BUNDLE_IDENTIFIER`
//!   (`dev.monochromatic.musicplayer`).
//!    It actually lives in `macos/Info.plist`
//!   (XML cannot share a Rust constant);
//!    it is mirrored here so the value has one documented home and a test can assert the plist matches.
//! - All platforms:
//!    the per-user config directory is derived from the reverse-DNS triple (`CONFIG_QUALIFIER`,
//!    `CONFIG_ORGANIZATION`,
//!   `CONFIG_APPLICATION`) by the `directories` crate (session.rs).
//!    Changing any of the three moves every existing user's `session.json`,
//!    so they are fixed.
//!
//! The macOS bundle id and the config triple now unify to `dev.monochromatic.musicplayer`;
//!  only the Wayland `APP_ID`
//! (`monochromatic.music-player`) differs,
//!  because it is the `.desktop` basename,
//!  where renaming is a breaking change.
//!  Collecting them here makes that one intentional difference visible rather than looking like drift.

/// What:
///      `use std::path::PathBuf;` imports the OWNED filesystem-path type (heap- allocated,
///  growable;
///  sibling:
///  the borrowed `&Path`).
/// Why:
///       `config_dir` below returns an owned `PathBuf` the callers extend with a filename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///      `pub const APP_ID: &str = "monochromatic.music-player";`.
///  A module- level immutable string constant.
///  `&str` is a borrowed string slice
///           (sibling:
///  the owned,
///  heap-allocated `String`);
///  a `const` `&str` points at bytes baked into the binary,
///  so no allocation happens.
/// Why:
///       One name for the Wayland app id and the `.desktop` basename,
///  so the window and the desktop file can never disagree.
///  Declared on every platform (only Linux reads it);
///  a `pub` constant unused inside this library is NOT dead code,
///  so non-Linux builds stay warning-clean without a `#[cfg]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const APP_ID = "monochromatic.music-player";
/// ```
pub const APP_ID: &str = "monochromatic.music-player";

/// What:
///     `pub fn app_id_given(flatpak_id: Option<&str>) -> &str` picks the name the desktop knows the player by.
///     `Option<&str>` is a borrowed text that may be absent,
///     the sibling of an owned `Option<String>`.
///     The answer borrows from the argument or is the constant.
/// Why:
///     Inside a Flatpak the desktop entry is named after the Flatpak's ID,
///     not after `APP_ID`,
///     and a taskbar matches a window and its progress to an entry by that name.
///     An empty value counts as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const appIdGiven = (flatpakId?: string): string => flatpakId || APP_ID;
/// ```
pub fn app_id_given(flatpak_id: Option<&str>) -> &str {
    // What:     `match` takes the value out of the `Option`; `if !id.is_empty()` narrows the first arm.
    // Why:      The tail value of the match is the return value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (flatpakId) return flatpakId; return APP_ID;
    // ```
    return match flatpak_id {
        Some(id) if !id.is_empty() => id,
        _ => APP_ID,
    };
}

/// What:
///     `fn read_flatpak_id() -> Option<String>` asks the environment;
///     `.ok()` turns a missing variable into `None`.
/// Why:
///     The slot below is filled by calling it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readFlatpakId = (): string | undefined => process.env.FLATPAK_ID;
/// ```
fn read_flatpak_id() -> Option<String> {
    return std::env::var("FLATPAK_ID").ok();
}

/// What:
///     `pub fn flatpak_id() -> Option<&'static str>` reads `FLATPAK_ID` once.
///     `&'static str` is text that lives as long as the program.
///     `OnceLock<Option<String>>` is a slot filled on first use and read from any thread.
/// Why:
///     Flatpak sets this variable inside its sandbox and nowhere else,
///     so it also tells whether the player runs inside one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const flatpakId = (): string | undefined => process.env.FLATPAK_ID;
/// ```
pub fn flatpak_id() -> Option<&'static str> {
    /// What:
    ///     `static` declares one slot for the whole program.
    /// Why:
    ///     The environment does not change while the player runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let slot: string | undefined;
    /// ```
    static FLATPAK_ID: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    // What:     `get_or_init` fills the slot on the first call; `.ok()` turns a missing variable into `None`;
    //           `.as_deref()` lends the owned text as `&str`.
    // Why:      The tail value is returned.
    // In TS you'd write (pseudocode):
    // ```ts
    // return (slot ??= process.env.FLATPAK_ID);
    // ```
    return FLATPAK_ID.get_or_init(read_flatpak_id).as_deref();
}

/// What:
///     `pub fn app_id() -> &'static str` is `app_id_given` with what this process was told.
/// Why:
///     The window,
///     the taskbar progress and the notifications have to carry the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const appId = () => appIdGiven(flatpakId());
/// ```
pub fn app_id() -> &'static str {
    return app_id_given(flatpak_id());
}

/// What:
///     `pub fn icon_name() -> &'static str` names the icon the desktop draws for the player.
///     Inside a Flatpak it is the Flatpak's ID;
///     outside it is the crate's name,
///     which `env!` writes into the program while it is built.
/// Why:
///     Notifications and the sound stream name the same icon,
///     the one the desktop file's `Icon=` line names in either packaging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const iconName = (): string => flatpakId() ?? "music-player";
/// ```
pub fn icon_name() -> &'static str {
    return flatpak_id().unwrap_or(env!("CARGO_PKG_NAME"));
}

/// What:
///      `pub const MACOS_BUNDLE_IDENTIFIER: &str = "dev.monochromatic.musicplayer";`.
///           Another `const` string slice (see `APP_ID` for the `&str` vs `String` note).
/// Why:
///       The macOS `CFBundleIdentifier` is authored in `macos/Info.plist`,
///  but recording it here gives the value a single documented home and lets a
///           unit test assert the plist still contains it,
///  catching silent drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MACOS_BUNDLE_IDENTIFIER = "dev.monochromatic.musicplayer";
/// ```
pub const MACOS_BUNDLE_IDENTIFIER: &str = "dev.monochromatic.musicplayer";

/// What:
///     `pub use crate::app_name::APP_NAME;` offers the name a person reads under `identity`.
///     The defining file is `src/app_name.rs`,
///     so `build.rs` can read the same text for the Windows version resource.
/// Why:
///     Notifications,
///     media controls and Windows' registration all show this name,
///     and the version resource must not say `music-player` where Windows shows a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { APP_NAME } from "./app_name";
/// ```
pub use crate::app_name::APP_NAME;

/// What:
///     `pub const WINDOWS_SETUP_MUTEX: &str` is the Windows mutex name the running player holds
///     and the setup and uninstaller check with `AppMutex`.
/// Why:
///     Setup and removal ask the person to close a running player instead of leaving files behind.
///     A test in `identity_tests.rs` keeps the installer script's `AppMutex` equal to this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOWS_SETUP_MUTEX = "Monochromatic.MusicPlayer.Running";
/// ```
pub const WINDOWS_SETUP_MUTEX: &str = "Monochromatic.MusicPlayer.Running";

/// What:
///     `pub const WINDOWS_APP_USER_MODEL_ID: &str` is the id Windows knows the app's windows and notifications by,
///     a borrowed text built into the program.
/// Why:
///     A Windows toast is posted in the name of an AppUserModelID,
///     written `Company.Product`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WINDOWS_APP_USER_MODEL_ID = "Monochromatic.MusicPlayer";
/// ```
pub const WINDOWS_APP_USER_MODEL_ID: &str = "Monochromatic.MusicPlayer";

/// What:
///      `pub const CONFIG_QUALIFIER: &str = "dev";`.
///  The first of the three reverse-DNS parts the `directories` crate's `ProjectDirs::from` takes (qualifier,
///  organization,
///  application).
/// Why:
///       Pulling the literal out of session.rs means the config-dir identity
///           is named in one place next to the other identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONFIG_QUALIFIER = "dev";
/// ```
pub const CONFIG_QUALIFIER: &str = "dev";

/// What:
///      `pub const CONFIG_ORGANIZATION: &str = "monochromatic";`.
///  The second `ProjectDirs::from` part (the organization name).
/// Why:
///       Same single-source-of-truth reason as `CONFIG_QUALIFIER`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONFIG_ORGANIZATION = "monochromatic";
/// ```
pub const CONFIG_ORGANIZATION: &str = "monochromatic";

/// What:
///      `pub const CONFIG_APPLICATION: &str = "musicplayer";`.
///  The third `ProjectDirs::from` part (the application name);
///  also the last segment of the config directory path.
/// Why:
///       Same single-source-of-truth reason as `CONFIG_QUALIFIER`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONFIG_APPLICATION = "musicplayer";
/// ```
pub const CONFIG_APPLICATION: &str = "musicplayer";

/// What:
///      `pub(crate) fn config_dir() -> Option<PathBuf>`.
///  Resolve the per-user config DIRECTORY (no filename) from the reverse-DNS triple via the `directories` crate,
///  or `None` when the platform exposes no config home.
///           `pub(crate)` so session.rs and peakcache.rs share it.
/// Why:
///       The session file and the peak cache both live in this directory;
///  deriving it once here keeps their parent path from drifting and removes the
///           duplicated `ProjectDirs::from` triple from both modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configDir(): string | null {
///   const dirs = projectDirs(CONFIG_QUALIFIER, CONFIG_ORGANIZATION, CONFIG_APPLICATION);
///   return dirs ? dirs.configDir : null;
/// }
/// ```
#[cfg(not(test))]
pub(crate) fn config_dir() -> Option<PathBuf> {
    // What:     `if let Some(folder) = ...` runs its block when the once-written slot holds a folder. `.clone()` makes an
    //           owned copy of the path.
    // Why:      A test of the binary has named a folder of its own, and nothing of the person's may then be touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folderForTests !== undefined) return folderForTests;
    // ```
    if let Some(folder) = FOLDER_FOR_TESTS.get() {
        return Some(folder.clone());
    }
    // What:     `directories::ProjectDirs::from(CONFIG_QUALIFIER, CONFIG_ORGANIZATION,
    //           CONFIG_APPLICATION)`. Ask the `directories` crate for the standard
    //           per-app directories from this module's own reverse-DNS constants;
    //           returns `Option<ProjectDirs>`.
    // Why:      Respect the platform's config-dir convention from the single identity
    //           source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dirs = projectDirs(CONFIG_QUALIFIER, CONFIG_ORGANIZATION, CONFIG_APPLICATION);
    // ```
    let dirs =
        directories::ProjectDirs::from(CONFIG_QUALIFIER, CONFIG_ORGANIZATION, CONFIG_APPLICATION)?;
    return Some(dirs.config_dir().to_path_buf());
}

/// What:
///      `static FOLDER_FOR_TESTS: OnceLock<PathBuf>` is one slot for the whole program,
///      written at most once and read from any thread.
/// Why:
///      The tests of the binary link this library built without `cfg(test)`,
///      so they have to name their folder while they run.
///      The program itself never fills the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let folderForTests: string | undefined;
/// ```
#[cfg(not(test))]
static FOLDER_FOR_TESTS: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// What:
///      `pub fn keep_records_in` makes `folder` the configuration folder of this run;
///      a second call changes nothing.
/// Why:
///      A test of the binary calls it before it builds a window,
///      so no test reads or writes the session file of whoever runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const keepRecordsIn = (folder: string) => { folderForTests ??= folder; };
/// ```
#[cfg(not(test))]
pub fn keep_records_in(folder: PathBuf) {
    // What:     `.set(folder)` answers with an error when the slot is already filled, and `.ok()` drops that answer.
    // Why:      Every window a test builds calls this, and the first folder stands.
    FOLDER_FOR_TESTS.set(folder).ok();
}

/// What:
///      `pub fn profile_folder` answers with the folder the session and the other records are kept in.
///      `Option<PathBuf>` is an owned path or nothing.
/// Why:
///      A test of the binary checks that the folder is its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const profileFolder = (): string | undefined => configDir();
/// ```
#[cfg(not(test))]
pub fn profile_folder() -> Option<PathBuf> {
    return config_dir();
}

// What:
//     `CACHE_FOLDER_FOR_TESTS` is this thread's cache folder when a test named one.
//     Its sibling is the process-wide `FOLDER_FOR_TESTS` that names the configuration folder.
// Why:
//     tests run on threads of one process and each needs its own cache file,
//     while the program itself never fills the slot.
//
// In TS you'd write (pseudocode):
// ```ts
// let cacheFolderForTests: string | undefined;
// ```
thread_local! {
    /// The cache folder a test named for this thread.
    static CACHE_FOLDER_FOR_TESTS: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///      `pub fn keep_cache_in` makes `folder` the cache folder of this thread;
///      a later call replaces it.
/// Why:
///      each window test thread gets a fresh cache folder,
///      so a test can write a cache file and the next window of the same test reads it,
///      and no test touches the person's cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const keepCacheIn = (folder: string) => { cacheFolderForTests = folder; };
/// ```
pub fn keep_cache_in(folder: PathBuf) {
    // What:     `slot.replace(Some(folder))` stores the owned path in this thread's cell.
    // Why:      the recording and the next window of the test read the same folder.
    CACHE_FOLDER_FOR_TESTS.with(|slot| {
        *slot.borrow_mut() = Some(folder);
    });
}

/// What:
///      `pub fn cache_folder` answers with the folder where records that can be made again stand,
///      such as the remembered fallback font families.
///      `Option<PathBuf>` is an owned path or nothing.
/// Why:
///      a window test checks the cache file there,
///      and the program writes only under that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const cacheFolder = (): string | undefined =>
///   cacheFolderForTests ?? projectDirs(CONFIG_QUALIFIER, CONFIG_ORGANIZATION, CONFIG_APPLICATION)?.cacheDir;
/// ```
pub fn cache_folder() -> Option<PathBuf> {
    // What:     `CACHE_FOLDER_FOR_TESTS.with` reads this thread's cell and clones its optional path.
    // Why:      a test names its folder, and the program sees no such name.
    if let Some(folder) = CACHE_FOLDER_FOR_TESTS.with(|slot| return slot.borrow().clone()) {
        return Some(folder);
    }
    #[cfg(test)]
    {
        return config_dir().map(|config| return config.join("cache"));
    }
    #[cfg(not(test))]
    {
        let dirs = directories::ProjectDirs::from(
            CONFIG_QUALIFIER,
            CONFIG_ORGANIZATION,
            CONFIG_APPLICATION,
        )?;
        return Some(dirs.cache_dir().to_path_buf());
    }
}

/// What:
///     `is_a_test_run` is true once a test of the binary has named its own folder.
///     `.is_some()` asks whether the slot is filled.
/// Why:
///     Such a test links this library without `cfg(test)` and must write nothing of the person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const isATestRun = (): boolean => folderForTests !== undefined;
/// ```
#[cfg(all(windows, not(test)))]
pub(crate) fn is_a_test_run() -> bool {
    return FOLDER_FOR_TESTS.get().is_some();
}

/// A nextest process and all its worker threads share a fresh profile under the build directory.
/// Even an engine using an in-memory peak cache still saves a session when its worker receives Quit.
#[cfg(test)]
pub(crate) fn config_dir() -> Option<PathBuf> {
    /// The test profile directory shared by one nextest process.
    static PROFILE: std::sync::LazyLock<PathBuf> = std::sync::LazyLock::new(|| {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let directory = crate::test_scratch::scratch_root()
            .join(format!("player-config-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&directory).expect("create a fresh test profile");
        return directory;
    });
    return Some(PROFILE.clone());
}

/// What:
///      `#[cfg(test)] #[path = "identity_tests.rs"] mod tests;`.
///  Declare the test submodule,
///  sourced from the sibling `identity_tests.rs` file.
///           `#[cfg(test)]` compiles it only for test builds;
///  `#[path = "..."]` points the module at the flat sibling file instead of the default `identity/tests.rs` lookup.
/// Why:
///       Keep this file to the constants while the drift-guard tests live beside
///           it (sibling `*_tests.rs` files are exempt from the max-lines linter),
///           matching the convention in session.rs / peakcache.rs / etc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // identity.unit.test.ts beside identity.ts; the test runner picks it up
/// ```
#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
