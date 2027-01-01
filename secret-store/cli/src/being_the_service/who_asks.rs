//! What:
//! Who asks the service,
//! and what an answer needs besides the secrets.
//! Why:
//! Several files decide on answers,
//! and all of them need this.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Caller = { process: number; person: number; group: number };
//! ```

/// What:
/// Who asks,
/// as Linux says it.
/// Why:
/// Nothing of this comes from the caller,
/// so it cannot be a lie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Caller = { process: number; person: number; group: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Caller {
    /// The number of its process.
    pub process: u32,
    /// The number of the person it runs for.
    pub person: u32,
    /// The number of its group.
    pub group: u32,
}

/// What:
/// What an answer needs besides the secrets.
/// Why:
/// These come from the installation and from systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Around = { person: number; groupOfTheCommand: number; goBetween: string; forHttp3: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Around {
    /// The person whose secrets these are.
    pub person: u32,
    /// The group that only the installed command has.
    pub group_of_the_command: u32,
    /// Where programs send their connections.
    pub go_between: String,
    /// Where packets of HTTP/3 are led to.
    pub for_http3: String,
    /// Where SSH programs ask for signatures.
    pub for_ssh: String,
}

/// What:
/// The refusal for whoever is not the installed command.
/// Why:
/// It is said in two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_THE_COMMAND = 'real values are only given to the installed secret command /* ... */';
/// ```
pub const ONLY_THE_COMMAND: &str = "real values are only given to the installed secret command; if you did start that one, something around it switches off new rights, as some sandboxes do";
