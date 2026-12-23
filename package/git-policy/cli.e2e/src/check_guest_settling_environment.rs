//! What:
//!  The host environment values the settling-command driver reads:
//!  the backend word,
//!  the virtual provider record folder override and the home folder.
//! Why:
//!  The TypeScript driver reads `MVM_BACKEND`,
//!  `MVM_PROVIDER_RECORDS_DIR` and `homedir()`;
//!  keeping them in one typed record lets a test pass a disposable case
//!  environment without touching process-wide state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = resolveGuestBackend({ raw: backendWord, env: process.env });
//! const provider = recordedProviderOf({ name });
//! ```

/// Import `PathBuf` for the optional home path.
/// What:
///     `PathBuf` owns the home folder copied out of the environment.
/// Why:
///     The home folder outlives the process environment read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// homedir();
/// ```
use std::path::PathBuf;

/// What:
///  The environment inputs one settling-command run reads.
///  Each field is optional because an unset variable differs from an empty one,
///  as `process.env` reports it.
/// Why:
///  Tests replay captured cases with separate environments and production reads this process's own values once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = { backendWord?: string; providerRecordsDir?: string; home: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CheckGuestSettlingEnvironment {
    /// The value of `MVM_BACKEND`,
    /// or absent when unset.
    pub backend_word: Option<String>,
    /// The value of `MVM_PROVIDER_RECORDS_DIR`,
    /// or absent when unset.
    pub provider_records_dir: Option<String>,
    /// The home folder used for the default provider record folder.
    pub home: Option<PathBuf>,
}

/// What:
///     `impl CheckGuestSettlingEnvironment` gives the environment record its readers:
///     `from_process` reads `MVM_BACKEND`,
///     `MVM_PROVIDER_RECORDS_DIR` and the home folder once,
///     `with_values` builds an explicit record for a disposable case and `provider_records_directory` answers the
///     record folder those three values name.
/// Why:
///     One record carries the three variables from the executable or a test to every lookup,
///     so no step reads the process environment itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestSettlingEnvironment { static fromProcess() {} }
/// ```
impl CheckGuestSettlingEnvironment {
    /// Read this process's environment once into the typed record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {
    ///   backendWord: process.env.MVM_BACKEND,
    ///   providerRecordsDir: process.env.MVM_PROVIDER_RECORDS_DIR,
    ///   home: homedir(),
    /// }
    /// ```
    pub fn from_process() -> CheckGuestSettlingEnvironment {
        // Read each variable without treating an empty value as absent.
        // Why: An empty backend word falls through to the environment in TS.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { backendWord: process.env.MVM_BACKEND, ... };
        // ```
        let backend_word: Option<String> = match std::env::var("MVM_BACKEND") {
            Ok(value) => Some(value),
            Err(_) => None,
        };
        let provider_records_dir: Option<String> =
            match std::env::var("MVM_PROVIDER_RECORDS_DIR") {
                Ok(value) => Some(value),
                Err(_) => None,
            };
        let home: Option<PathBuf> = std::env::var_os("HOME").map(PathBuf::from);
        return CheckGuestSettlingEnvironment {
            backend_word,
            provider_records_dir,
            home,
        };
    }
}
