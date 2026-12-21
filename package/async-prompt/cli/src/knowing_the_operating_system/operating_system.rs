//! What:
//! Names the operating system a run follows the rules of,
//! and names the operating system this binary was built for.
//! Why:
//! Folder rules differ between Unix and Windows,
//! and a Linux test machine has to exercise the Windows rule as a value.

/// What:
/// Which operating system's rules to follow.
/// `Unix` covers Linux and macOS;
/// its sibling `Windows` gets different folder variables and different path spelling.
/// `Clone`,
/// `Copy`,
/// `Debug`,
/// `Default`,
/// `Eq` and `PartialEq` are traits the compiler derives:
/// copying is a plain bit copy,
/// printing helps a failed test say what it expected,
/// the default value is `Unix`,
/// and equality lets tests compare two values.
/// Why:
/// The folder rule differs between the two systems,
/// and a test on Linux has to exercise the Windows rule as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperatingSystem = 'unix' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OperatingSystem {
    /// What:
    /// A Unix-like operating system,
    /// where the folders come from XDG variables or the home folder.
    /// Why:
    /// This is the rule this machine's tests run under.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'unix';
    /// ```
    #[default]
    Unix,
    /// What:
    /// Windows,
    /// where the folders come from `APPDATA` or `LOCALAPPDATA` unless an absolute XDG variable is set.
    /// Why:
    /// The owner chose Windows folders there,
    /// so the folder rule carries this value even though this machine is not Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows';
    /// ```
    Windows,
}

/// What:
/// Names the operating system this binary was built for.
/// Why:
/// The folder readers ask once,
/// and every test can still pass an operating system directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operatingSystemOfThisProcess(): OperatingSystem {
///   return process.platform === 'win32' ? 'windows' : 'unix';
/// }
/// ```
pub fn operating_system_of_this_process() -> OperatingSystem {
    // What:
    // `cfg!(windows)` is a compile-time check turned into a `bool`.
    // The `if` picks the `OperatingSystem` variant matching the platform this binary was built for.
    // Why:
    // The Windows folder rules are only used when the program runs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operatingSystem: OperatingSystem = process.platform === 'win32' ? 'windows' : 'unix';
    // ```
    let operating_system: OperatingSystem = if cfg!(windows) {
        OperatingSystem::Windows
    } else {
        OperatingSystem::Unix
    };
    // What:
    // `return operating_system;` hands the chosen variant to the caller.
    // Why:
    // The caller uses it to select its folder rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return operatingSystem;
    // ```
    return operating_system;
}
