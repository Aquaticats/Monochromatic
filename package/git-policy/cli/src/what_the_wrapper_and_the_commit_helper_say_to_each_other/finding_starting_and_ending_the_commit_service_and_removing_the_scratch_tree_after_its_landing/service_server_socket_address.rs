//! Where a commit service listens and how a person reads that address in words.

/// Where the listening socket comes from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Bind {
    /// A Linux abstract name:
    /// one binder at a time,
    /// gone with the process,
    /// no file to go stale.
    Abstract(String),
    /// A path in a private directory,
    /// for platforms without abstract names.
    Path(std::path::PathBuf),
    /// The socket the service manager opened and passed in.
    Inherited,
}

/// What:
///  The address a service is asked at,
/// as the text a person can act on.
/// Why:
///  A notice and a failure name the address,
/// which is the one fact that tells two worktrees' services apart;
/// an abstract name has no path a person can look at,
/// so it is said to be a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressText({ path: '/run/user/1000/monochromatic-git-policy-cli/abc.sock' }) // that path
/// ```
pub fn address_text(address: &Bind) -> String {
    return match address {
        Bind::Abstract(name) => format!("the name {name}"),
        Bind::Path(path) => path.display().to_string(),
        Bind::Inherited => String::from("the one this service was started with"),
    };
}
