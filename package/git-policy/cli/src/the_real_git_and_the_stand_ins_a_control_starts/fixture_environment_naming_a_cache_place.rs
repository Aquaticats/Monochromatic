//! What:
//!  Variables that isolate a fixture's Git children from the person's own configuration,
//!  and the cache and configuration places the work those children belong to uses.
//! Why:
//!   Production runners add an overlay to the inherited environment instead of clearing it,
//!  so a control passes these pairs as that overlay.
//!  The wrapper records what it learns about the real Git in a cache under `XDG_CACHE_HOME`
//!  or the home directory:
//!  the text `git version` prints,
//!  and where that Git's system configuration and attributes files are.
//!  A control's work must use disposable fixtures and never the person's
//!  (`AGENTS.md`'s THR and HOM),
//!  so the overlay names a cache place of the fixture's own.
//!  A build whose fixture named no place wrote `git-system-attributes-<digest>` under the person's home cache
//!  (issue 6571).
//!  A fixture Git also reads the person's global ignore and attributes files under `XDG_CONFIG_HOME`
//!  when the overlay leaves that place to the inherited environment,
//!  so the overlay names a configuration place of the fixture's own as well.
//! The code sits in a file of its own so `test_support.rs` stays under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const overlay = [['GIT_CONFIG_NOSYSTEM', '1'], ['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG], ..., ['XDG_CACHE_HOME', cacheHome()], ['XDG_CONFIG_HOME', configHome()]];
//! ```

use std::path::PathBuf;

/// What:
///  Variables that isolate a Git child started through the production runners from the
///       real system and global configuration,
///  with the fixed fixture identity,
///  and the cache place the work it belongs to records its facts in.
/// Why:
///   Production runners add an overlay to the inherited environment instead of clearing it,
///  so tests pass these pairs as that overlay.
///  The wrapper records what it learns about the real Git in a cache under `XDG_CACHE_HOME`
///       or the home directory,
///  and a control's work must use disposable fixtures:
///  a build whose fixture named no place wrote `git-system-attributes-<digest>` in the person's home cache,
///  which every session shares and which outlives the run
///  (issue 6571).
///  A Git child also reads the person's global ignore and attributes files below `XDG_CONFIG_HOME`,
///  and such an ignore file changes the excludes hash of an untracked cache the fixture's own Git made without one;
///  the fixture's own configuration place keeps both from reaching it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlay = [['GIT_CONFIG_NOSYSTEM', '1'], ['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG], ..., ['XDG_CACHE_HOME', cacheHome()], ['XDG_CONFIG_HOME', configHome()]];
/// ```
pub(crate) fn isolated_overlay() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    // `mut` allows collecting the pairs one at a time.
    let mut pairs: Vec<(std::ffi::OsString, std::ffi::OsString)> = Vec::new();
    for (name, value) in [
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@example.invalid"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@example.invalid"),
    ] {
        pairs.push((
            std::ffi::OsString::from(name),
            std::ffi::OsString::from(value),
        ));
    }
    pairs.push((
        std::ffi::OsString::from("XDG_CACHE_HOME"),
        cache_home().into_os_string(),
    ));
    pairs.push((
        std::ffi::OsString::from("XDG_CONFIG_HOME"),
        config_home().into_os_string(),
    ));
    return pairs;
}

thread_local! {
    /// The cache place this test thread's fixtures made.
    /// It is made on the first use.
    static CACHE_HOME: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// The configuration place this test thread's fixtures made.
    /// It is made on the first use.
    static CONFIG_HOME: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// What:
///  The cache place a test thread's fixtures hand the work they start:
///  one folder of that thread's own,
///  made on its first use.
/// Why:
///   The wrapper's cache is where it records facts about the real Git,
///  so a control's work must name a place of its fixtures rather than inherit the person's home
///  (`AGENTS.md`'s THR and HOM).
///  One folder for the thread rather than one for each call keeps a control that
///       builds many contexts from making many folders,
///  and the fixtures' cleanup removes it when the test ends however it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cacheHome = () => (threadCacheHome ??= fixture('cache-home'));
/// ```
pub(crate) fn cache_home() -> PathBuf {
    return CACHE_HOME.with(|cell| {
        let mut place = cell.borrow_mut();
        return place
            .get_or_insert_with(|| {
                return crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cache-home");
            })
            .clone();
    });
}

/// What:
///  The configuration place a test thread's fixtures hand the Git they start:
///  one folder of that thread's own,
///  made on its first use.
/// Why:
///   A Git child reads the global ignore and attributes files below `XDG_CONFIG_HOME`,
///  and a control's work must use disposable fixtures and never the person's files
///  (`AGENTS.md`'s THR and HOM).
///  One folder for the thread rather than one for each call keeps a control that
///       builds many contexts from making many folders,
///  and the fixtures' cleanup removes it when the test ends however it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configHome = () => (threadConfigHome ??= fixture('config-home'));
/// ```
pub(crate) fn config_home() -> PathBuf {
    return CONFIG_HOME.with(|cell| {
        let mut place = cell.borrow_mut();
        return place
            .get_or_insert_with(|| {
                return crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("config-home");
            })
            .clone();
    });
}
