//! What:
//!     The shapes one lock read hands back,
//!     with the architecture word the lock's artifact rows are keyed by.
//! Why:
//!     The readers in this folder share one shape per lock row,
//!     so the callers of this folder name the same fields the TypeScript
//!     program did.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type DownloadedRelease = { release: string; url: string; sha256: string };
//! type ToolchainPins = { /* one field per lock row */ };
//! ```

/// What:
///     One release to download from a URL and check against a digest:
///     its version word,
///     the address of its archive for the architecture read,
///     and the archive's sha256 digest,
///     in the lock's own spelling.
/// Why:
///     Every lock row the preparation downloads has exactly these three parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DownloadedRelease = {
///   readonly release: string;
///   readonly url: string;
///   readonly sha256: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DownloadedRelease {
    /// The release's own version word.
    pub release: String,
    /// The address of its archive.
    pub url: String,
    /// The archive's sha256 digest.
    pub sha256: String,
}

/// What:
///     The JDK download row plus the folder its lock entry names for `JAVA_HOME`.
/// Why:
///     The preparation needs both the archive and where to unpack it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JavaPins = DownloadedRelease & { readonly home: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JavaPins {
    /// The JDK release's own version word.
    pub release: String,
    /// The JDK archive's address.
    pub url: String,
    /// The JDK archive's sha256 digest.
    pub sha256: String,
    /// Folder relative to the toolchain root that `JAVA_HOME` names.
    pub home: String,
}

/// What:
///     The Android SDK download row plus the folders its lock entry names
///     and the packages it asks `android sdk install` to place.
/// Why:
///     `ANDROID_HOME` and `ANDROID_SDK_ROOT` may name apart folders,
///     so both are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AndroidSdkPins = DownloadedRelease & {
///   readonly home: string;
///   readonly sdkRoot: string;
///   readonly packages: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AndroidSdkPins {
    /// The SDK release's own version word.
    pub release: String,
    /// The SDK archive's address.
    pub url: String,
    /// The SDK archive's sha256 digest.
    pub sha256: String,
    /// Folder relative to the toolchain root that `ANDROID_HOME` names.
    pub home: String,
    /// Folder relative to the toolchain root that `ANDROID_SDK_ROOT` names.
    pub sdk_root: String,
    /// SDK packages the lock asks to install.
    pub packages: Vec<String>,
}

/// What:
///     The Rust toolchain release word and the component names the lock
///     asks rustup to add.
/// Why:
///     The lock names no archive for Rust itself in this reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly rust: { readonly release: string; readonly components: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RustPins {
    /// The toolchain's own version word.
    pub release: String,
    /// The Rust components the lock names.
    pub components: Vec<String>,
}

/// What:
///     The `cargo-nextest` release word and the address its installer is
///     fetched from.
/// Why:
///     The lock names only the version for this row,
///     and the address is built from it by the fixed rule written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly nextest: { readonly release: string; readonly url: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextestPins {
    /// The row's own version word.
    pub release: String,
    /// `https://get.nexte.st/<release>/linux`,
    /// built,
    /// not read.
    pub url: String,
}

/// What:
///     Every release one `run-commit` machine installs:
///     the lock rows read for the Linux x64 artifacts,
///     plus the static podman release this folder pins itself.
/// Why:
///     The preparation script and its digests are built from this one reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolchainPins = {
///   readonly node: DownloadedRelease;
///   readonly pnpm: DownloadedRelease;
///   readonly pants: DownloadedRelease;
///   readonly podman: DownloadedRelease;
///   readonly linter: DownloadedRelease;
///   readonly java: JavaPins;
///   readonly androidSdk: AndroidSdkPins;
///   readonly rust: { readonly release: string; readonly components: readonly string[] };
///   readonly nextest: { readonly release: string; readonly url: string };
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolchainPins {
    /// Node's Linux x64 download row.
    pub node: DownloadedRelease,
    /// pnpm's Linux x64 download row.
    pub pnpm: DownloadedRelease,
    /// Pants' Linux x64 download row.
    pub pants: DownloadedRelease,
    /// The static podman row this folder pins itself.
    pub podman: DownloadedRelease,
    /// The repository linter's Linux x64 download row.
    pub linter: DownloadedRelease,
    /// The JDK row with its `JAVA_HOME` folder.
    pub java: JavaPins,
    /// The Android SDK row with its folders and packages.
    pub android_sdk: AndroidSdkPins,
    /// The Rust toolchain word and component names.
    pub rust: RustPins,
    /// The `cargo-nextest` word and installer address.
    pub nextest: NextestPins,
}

/// What:
///     The pins of one lock text with the two digests the template names
///     are built from:
///     the preparation digest and the Android digest.
/// Why:
///     A template is reused only when its digest matches,
///     so both digests travel with the pins they were computed from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadToolchainPins = {
///   readonly digest: string;
///   readonly androidDigest: string;
///   readonly pins: ToolchainPins;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReadToolchainPins {
    /// First 32 hex characters of the sha256 of the lock text followed by
    /// the JSON spelling of the Pants and podman rows.
    pub digest: String,
    /// First 32 hex characters of the sha256 of the JSON spelling of only
    /// the JDK and Android SDK pins.
    pub android_digest: String,
    /// The pins the digests were computed from.
    pub pins: ToolchainPins,
}

/// What:
///     The machine kind a lock artifact row is read for:
///     x64 or arm64,
///     the two words the lock's `artifacts` blocks use.
/// Why:
///     The caller passes its architecture in,
///     and this folder only turns that word into the artifact row name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DevToolsArchitecture = 'x64' | 'arm64';
/// const LOCK_ARTIFACT_OF = { arm64: 'linux-arm64', x64: 'linux-x64' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Architecture {
    /// The x64 machine kind;
    /// its artifact row is `linux-x64`.
    X64,
    /// The arm64 machine kind;
    /// its artifact row is `linux-arm64`.
    Arm64,
}

/// What:
///     The lock artifact row name of one architecture,
///     `linux-x64` or `linux-arm64`.
/// Why:
///     The row name is one of two constants,
///     so a borrowed `&'static str` beats an owned `String` copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LOCK_ARTIFACT_OF[architecture]
/// ```
impl Architecture {
    /// Returns the artifact row name of this architecture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// architecture === 'arm64' ? 'linux-arm64' : 'linux-x64'
    /// ```
    pub fn lock_artifact(self) -> &'static str {
        return match self {
            Architecture::X64 => "linux-x64",
            Architecture::Arm64 => "linux-arm64",
        };
    }
}
