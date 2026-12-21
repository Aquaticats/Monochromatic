//! What:
//! The environment values that decide which Google Cloud configuration and properties apply,
//! gathered once so the reading can be tested without changing this process's environment.
//! Why:
//! Tests run as threads in one process and may not change its variables,
//! and the same reading has to follow the Windows folder rule on a Linux test machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Platform = 'unix' | 'windows';
//! type GoogleCloudEnvironment = {
//!   operatingSystem: Platform;
//!   cloudsdkConfig?: string;
//!   cloudsdkActiveConfigName?: string;
//!   cloudsdkCoreAccount?: string;
//!   cloudsdkComputeRegion?: string;
//!   home?: string;
//!   appdata?: string;
//!   systemDrive?: string;
//!   searchPath?: string;
//! };
//! ```

/// Import the process environment reader.
/// What:
/// `std::env` is the standard library's view of how this program was started;
/// `env::var` returns one named variable's text,
/// or an error when the variable is missing or not valid text.
/// A variable that is not set therefore comes back as an error instead of an empty text.
/// Why:
/// This is the one place that reads the process's variables,
/// so every other function can be given a plain value in a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const value: string | undefined = process.env.CLOUDSDK_CONFIG;
/// ```
use std::env;

/// What:
/// Which operating system's rules to follow.
/// `Unix` covers Linux and macOS;
/// its sibling `Windows` gets different configuration folders and a different `PATH` separator.
/// `Clone`,
/// `Copy`,
/// `Debug`,
/// `Default`,
/// `Eq` and `PartialEq` are traits the compiler derives:
/// copying is a plain bit copy,
/// printing helps a failed test say what it expected,
/// the default value is `Unix`,
/// and equality lets tests compare two environments.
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
    /// where the folder is under the home directory.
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
    /// where the folder comes from `APPDATA` or `SystemDrive`.
    /// Why:
    /// The record names this folder rule,
    /// so the resolver carries it even though this machine is not Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows';
    /// ```
    Windows,
}

/// What:
/// Every variable and platform fact the Google Cloud reading needs,
/// copied out of one process environment.
/// `Option<String>` is the family of a maybe-missing text value;
/// its siblings are `Result<String, Error>` for a failure that carries a reason
/// and a plain `String` for a value that always exists.
/// `String` owns its text;
/// its sibling `&str` could not be kept after the environment snapshot was made.
/// Why:
/// Passing this record into the resolver keeps tests from touching process-wide state
/// while still covering the environment precedence rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GoogleCloudEnvironment = {
///   operatingSystem: OperatingSystem;
///   cloudsdkConfig?: string;
///   cloudsdkActiveConfigName?: string;
///   cloudsdkCoreAccount?: string;
///   cloudsdkComputeRegion?: string;
///   home?: string;
///   appdata?: string;
///   systemDrive?: string;
///   searchPath?: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GoogleCloudEnvironment {
    /// What:
    /// Which operating system's configuration-folder and `PATH` rules apply.
    /// It is `OperatingSystem`,
    /// whose sibling values are its `Unix` and `Windows` variants.
    /// Why:
    /// Both rules are written in one binary so the Windows branch stays testable here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// operatingSystem: OperatingSystem;
    /// ```
    pub operating_system: OperatingSystem,
    /// What:
    /// The value of `CLOUDSDK_CONFIG`,
    /// with `None` when the variable is missing.
    /// `Option<String>` keeps "missing" distinct from "set to empty",
    /// which the folder resolution needs;
    /// it beats `Result` because a missing variable is expected,
    /// not a failure,
    /// and beats a plain `String` because absence must be representable.
    /// Why:
    /// `gcloud` uses a nonempty value as its configuration folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cloudsdkConfig: process.env.CLOUDSDK_CONFIG;
    /// ```
    pub cloudsdk_config: Option<String>,
    /// What:
    /// The value of `CLOUDSDK_ACTIVE_CONFIG_NAME`,
    /// with `None` when the variable is missing.
    /// `Option<String>` keeps absence apart from an empty setting;
    /// it beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// A nonempty value selects the active configuration before `active_config` is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cloudsdkActiveConfigName: process.env.CLOUDSDK_ACTIVE_CONFIG_NAME;
    /// ```
    pub cloudsdk_active_config_name: Option<String>,
    /// What:
    /// The value of `CLOUDSDK_CORE_ACCOUNT`,
    /// with `None` when the variable is missing.
    /// `Option<String>` keeps absence apart from an empty setting;
    /// it beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// Set empty,
    /// this variable hides the account from every properties file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cloudsdkCoreAccount: process.env.CLOUDSDK_CORE_ACCOUNT;
    /// ```
    pub cloudsdk_core_account: Option<String>,
    /// What:
    /// The value of `CLOUDSDK_COMPUTE_REGION`,
    /// with `None` when the variable is missing.
    /// `Option<String>` keeps absence apart from an empty setting;
    /// it beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// Set empty,
    /// this variable hides the region from every properties file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cloudsdkComputeRegion: process.env.CLOUDSDK_COMPUTE_REGION;
    /// ```
    pub cloudsdk_compute_region: Option<String>,
    /// What:
    /// The value of `HOME`,
    /// with `None` when the variable is missing.
    /// `Option<String>` beats `Result` because a missing home is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// On a non-Windows system the default configuration folder is under this home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// home: process.env.HOME;
    /// ```
    pub home: Option<String>,
    /// What:
    /// The value of `APPDATA`,
    /// with `None` when the variable is missing.
    /// `Option<String>` beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// On Windows this folder comes before `SystemDrive` for the configuration folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appdata: process.env.APPDATA;
    /// ```
    pub appdata: Option<String>,
    /// What:
    /// The value of `SystemDrive`,
    /// with `None` when the variable is missing.
    /// `Option<String>` beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// On Windows without `APPDATA`,
    /// the configuration folder is under this drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// systemDrive: process.env.SystemDrive;
    /// ```
    pub system_drive: Option<String>,
    /// What:
    /// The value of `PATH`,
    /// with `None` when the variable is missing.
    /// `Option<String>` beats `Result` because a missing variable is ordinary,
    /// and beats `String` because absence must be representable.
    /// Why:
    /// The installation's own `properties` file is found through the `gcloud` program on this list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// searchPath: process.env.PATH;
    /// ```
    pub search_path: Option<String>,
}

/// What:
/// Copies the environment values this piece reads out of the running process.
/// `GoogleCloudEnvironment` is the snapshot record above,
/// and its fields are the named variables plus the compile-time operating system.
/// Why:
/// The resolver is a plain function of this record,
/// so tests hand it made-up values and never change the process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromThisProcess(): GoogleCloudEnvironment
/// ```
pub fn from_this_process() -> GoogleCloudEnvironment {
    // What:
    // `cfg!(windows)` is a compile-time check turned into a `bool`.
    // The `if` picks the `OperatingSystem` variant matching the platform this binary was built for.
    // Why:
    // The Windows folder and `PATH` rules are only used there.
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
    // `env::var("...")` returns a `Result<String, VarError>`:
    // `Ok` with the variable's text when it is set and valid text,
    // or `Err` when it is missing or not text.
    // `.ok()` turns that result into an `Option`, dropping the error and keeping the text.
    // The first use below explains this conversion in full.
    // Why:
    // Every field is one named variable; `None` means "not set as valid text".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function readVariable(name: string): string | undefined {
    //   return process.env[name];
    // }
    // ```
    let cloudsdk_config: Option<String> = env::var("CLOUDSDK_CONFIG").ok();
    // What:
    // The same `Result` to `Option` conversion for `CLOUDSDK_ACTIVE_CONFIG_NAME`.
    // Why:
    // A missing variable leaves the choice to the `active_config` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloudsdkActiveConfigName = process.env.CLOUDSDK_ACTIVE_CONFIG_NAME;
    // ```
    let cloudsdk_active_config_name: Option<String> = env::var("CLOUDSDK_ACTIVE_CONFIG_NAME").ok();
    // What:
    // The same conversion for `CLOUDSDK_CORE_ACCOUNT`.
    // Why:
    // The variable overrides the account from the properties files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloudsdkCoreAccount = process.env.CLOUDSDK_CORE_ACCOUNT;
    // ```
    let cloudsdk_core_account: Option<String> = env::var("CLOUDSDK_CORE_ACCOUNT").ok();
    // What:
    // The same conversion for `CLOUDSDK_COMPUTE_REGION`.
    // Why:
    // The variable overrides the region from the properties files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloudsdkComputeRegion = process.env.CLOUDSDK_COMPUTE_REGION;
    // ```
    let cloudsdk_compute_region: Option<String> = env::var("CLOUDSDK_COMPUTE_REGION").ok();
    // What:
    // The same conversion for `HOME`.
    // Why:
    // Non-Windows systems build the default configuration folder under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = process.env.HOME;
    // ```
    let home: Option<String> = env::var("HOME").ok();
    // What:
    // The same conversion for `APPDATA`.
    // Why:
    // Windows builds the configuration folder under it when it is nonempty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appdata = process.env.APPDATA;
    // ```
    let appdata: Option<String> = env::var("APPDATA").ok();
    // What:
    // The same conversion for `SystemDrive`.
    // Why:
    // Windows falls back to it when `APPDATA` is unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const systemDrive = process.env.SystemDrive;
    // ```
    let system_drive: Option<String> = env::var("SystemDrive").ok();
    // What:
    // The same conversion for `PATH`.
    // Why:
    // The installed `gcloud` program is located on this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = process.env.PATH;
    // ```
    let search_path: Option<String> = env::var("PATH").ok();
    // What:
    // Builds the snapshot record from the local variables above.
    // Writing the field name and its value on separate lines is rustfmt's shape for a struct literal.
    // Why:
    // The caller gets one owned record with no tie to the process environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   operatingSystem,
    //   cloudsdkConfig,
    //   cloudsdkActiveConfigName,
    //   cloudsdkCoreAccount,
    //   cloudsdkComputeRegion,
    //   home,
    //   appdata,
    //   systemDrive,
    //   searchPath,
    // };
    // ```
    return GoogleCloudEnvironment {
        operating_system,
        cloudsdk_config,
        cloudsdk_active_config_name,
        cloudsdk_core_account,
        cloudsdk_compute_region,
        home,
        appdata,
        system_drive,
        search_path,
    };
}
