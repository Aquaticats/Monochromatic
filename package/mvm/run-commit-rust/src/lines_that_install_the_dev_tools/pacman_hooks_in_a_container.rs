//! What:
//!     The shell command a CachyOS container image build runs,
//!     as root,
//!     before anything installs packages,
//!     so pacman runs a package's hooks and scriptlets there.
//! Why:
//!     pacman runs each of them in a network namespace of its own.
//!     A rootless container lacks `CAP_SYS_ADMIN`,
//!     so it cannot make
//!     one:
//!     pacman then refuses to run the hook and still exits 0,
//!     and the package is installed without its users,
//!     caches and certificates.
//!     `DisableSandboxNetwork` (pacman.conf(5)) switches off that one
//!     part of pacman's sandbox;
//!     the filesystem and system call restrictions of its download
//!     process stay as they are.
//!     A virtual machine can make the namespace,
//!     so nothing here is part of the recipe a virtual machine bake
//!     runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pacman-hooks-in-a-container.ts
//! ```

/// What:
///     The shell command an image build runs,
///     as root,
///     before anything
///     installs packages:
///     it writes the comment lines and the `DisableSandboxNetwork`
///     option under `[options]` of `/etc/pacman.conf` with `sed`,
///     then fails the build when pacman does not read the option back,
///     as when `/etc/pacman.conf` has no `[options]` line.
///     The lines stand inside a `sed` replacement inside single
///     quotes,
///     so none holds `/`,
///     `&`,
///     a backslash or a single quote,
///     and each line joins the one before it with a literal `\n`
///     that `sed` reads as a line break.
///     `concat!(...)` is a Rust macro that joins string literals
///     into one string at compile time,
///     whereas TS joins the lines once at startup.
/// Why:
///     A container image whose hooks never ran would ship packages
///     without their users and certificates,
///     and pacman would still answer success,
///     so the build checks that pacman read the option back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PACMAN_HOOKS_IN_A_CONTAINER_COMMAND: string = [/* ... */].join('');
/// ```
pub const PACMAN_HOOKS_IN_A_CONTAINER_COMMAND: &str = concat!(
    "sed --in-place 's/^\\[options\\]$/&\\n",
    "# mvm: a rootless container cannot make the network namespace pacman runs\\n",
    "# hooks and scriptlets in, so pacman would refuse to run them. With this they\\n",
    "# run with the network of the container.\\n",
    "DisableSandboxNetwork/' /etc/pacman.conf && pacman-conf | grep --quiet --line-regexp DisableSandboxNetwork",
);
