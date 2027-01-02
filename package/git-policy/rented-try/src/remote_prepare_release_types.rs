//! What:
//!  The release records and pinned tool releases a rented machine installs.
//! Why:
//!  The preparation script,
//!  gate preparation script and lock reader share these typed inputs instead of passing unlabelled release strings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RentedMachinePins = { rust: string; nextest: string; pnpm: PnpmRelease; node: NodeRelease; lint: LintRelease; pants: PantsRelease };
//! ```

/// What:
///  `DownloadedRelease` is one downloaded tarball or executable with its release name,
///  address and digest.
/// Why:
///  pnpm,
///  Node,
///  the linter,
///  Pants and the downloaded release line builders all use the same three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DownloadedRelease = { readonly release: string; readonly tarballUrl: string; readonly tarballSha256: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadedRelease {
    /// Release name as the lock spells it.
    pub release: String,
    /// Address the release is downloaded from.
    pub tarball_url: String,
    /// SHA-256 digest the downloaded file must have.
    pub tarball_sha256: String,
}

/// What:
///  `RentedMachinePins` holds every locked release a rented machine installs.
/// Why:
///  The preparation,
///  gate preparation and lock reader pass one record instead of six separate values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedMachinePins = { readonly rust: string; readonly nextest: string; readonly pnpm: PnpmRelease; readonly node: NodeRelease; readonly lint: LintRelease; readonly pants: PantsRelease };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedMachinePins {
    /// Rust toolchain name the lock records.
    pub rust: String,
    /// cargo-nextest release the lock records.
    pub nextest: String,
    /// pnpm release and Linux archive.
    pub pnpm: DownloadedRelease,
    /// Node release and Linux archive.
    pub node: DownloadedRelease,
    /// Repository linter release and Linux archive.
    pub lint: DownloadedRelease,
    /// Locked Pants executable and digest.
    pub pants: DownloadedRelease,
    /// Locked PowerShell 7 archive and digest.
    pub pwsh: DownloadedRelease,
}
