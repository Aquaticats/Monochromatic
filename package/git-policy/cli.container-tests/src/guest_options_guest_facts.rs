//! What:
//!  The two host-side facts one guest run names:
//!  the guest's `mvm` name and
//!  the folder its host-side logs go in.
//! Why:
//!  A driver's own options type is wider;
//!  a command that needs only the guest
//!  name or the log folder can take one of these typed records without
//!  knowing what else a driver's command line carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type GuestLogFolder = { readonly logDir: string };
//! export type GuestFacts = GuestLogFolder & { readonly name: string };
//! ```

/// What:
///  The folder one run writes its host-side logs in.
///  `String` is owned text because a parsed command line allocates its log
///  folder (sibling `&str` would borrow from the argument array and could
///  dangle when the record outlives it).
/// Why:
///  Every host command's log lands in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestLogFolder = { logDir: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestLogFolder {
    /// What:
    ///  The folder's path,
    ///  which every host command's log lands in.
    ///  `String` owns the parsed path (sibling `PathBuf` is possible but the
    ///  TypeScript value is text and arguments are text in this crate).
    /// Why:
    ///  The recipe step and every log command need the same folder word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logDir: string;
    /// ```
    pub log_dir: String,
}

/// What:
///  One run on the host side:
///  the guest it drives and where its logs go.
///  `String` fields own both values because the record outlives the argv
///  slice it was parsed from (sibling `&str` would borrow).
/// Why:
///  A command that only needs the guest's name or log folder can take this
///  smaller typed record instead of a whole driver's option type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = GuestLogFolder & { name: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestFacts {
    /// What:
    ///  The guest's `mvm` name,
    ///  which every command names so a run never
    ///  reaches another run's guest.
    ///  `String` owns the parsed name (sibling `&str` would borrow from the
    ///  argv array).
    /// Why:
    ///  Guest commands pass the name to `mvm` and to the guest's hostname
    ///  check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    ///  The folder one run writes its host-side logs in.
    ///  `String` owns the parsed path (sibling `&str` would borrow).
    /// Why:
    ///  A recipe step writes one log per command into this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logDir: string;
    /// ```
    pub log_dir: String,
}
