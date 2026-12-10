//! What:
//!  The globals Git itself reads before a command:
//!  the separated-value options,
//!  the options that take no value,
//!  the inline-value forms,
//!  and which of them change a variable of the environment Git runs in.
//! Why:
//!  The scan of the prefix and every question asked of it read these lists,
//!  and each list is one release's own,
//!  so a rule that read a value as an option would let through a command Git reads differently.
//!  `takes_value` answers from the separated list alone,
//!  so a second list cannot disagree with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const takesValue = (token: string) => VALUE_OPTIONS.includes(token);
//! ```

/// Complete separated-value globals accepted by Git 2.56.0 git.c::handle_options.
pub(crate) const VALUE_OPTIONS: &[&[u8]] = &[
    b"-C",
    b"-c",
    b"--git-dir",
    b"--work-tree",
    b"--namespace",
    b"--config-env",
    b"--shallow-file",
    b"--attr-source",
];

/// Complete no-value globals accepted by that same release,
///  not a cross-version fallback list.
pub(super) const FLAG_OPTIONS: &[&[u8]] = &[
    b"-p",
    b"--paginate",
    b"-P",
    b"--no-pager",
    b"--no-lazy-fetch",
    b"--no-replace-objects",
    b"--bare",
    b"--literal-pathspecs",
    b"--no-literal-pathspecs",
    b"--glob-pathspecs",
    b"--noglob-pathspecs",
    b"--icase-pathspecs",
    b"--no-optional-locks",
    b"--no-advice",
];

/// The no-value globals of `FLAG_OPTIONS` that make Git refuse an alias expansion,
///  because they change a variable of the environment Git runs the expansion in
///  (`envchanged` in git.c::handle_options).
pub(super) const ENVIRONMENT_FLAGS: &[&[u8]] = &[
    b"-P",
    b"--no-pager",
    b"--no-lazy-fetch",
    b"--no-replace-objects",
    b"--bare",
    b"--literal-pathspecs",
    b"--no-literal-pathspecs",
    b"--glob-pathspecs",
    b"--noglob-pathspecs",
    b"--icase-pathspecs",
    b"--no-optional-locks",
    b"--no-advice",
];

/// The separated-value globals of `VALUE_OPTIONS` that change such a variable,
///  `-C` beside them because it moves the directory instead.
pub(super) const ENVIRONMENT_VALUE_OPTIONS: &[&[u8]] = &[
    b"--git-dir",
    b"--work-tree",
    b"--namespace",
    b"--shallow-file",
    b"--attr-source",
];

/// Inline-value forms explicitly recognized by the native release.
pub(super) const INLINE_OPTIONS: &[&[u8]] = &[
    b"--git-dir=",
    b"--work-tree=",
    b"--namespace=",
    b"--config-env=",
    b"--attr-source=",
];

/// The inline-value globals of `INLINE_OPTIONS` that change such a variable.
pub(super) const ENVIRONMENT_INLINE_OPTIONS: &[&[u8]] = &[
    b"--git-dir=",
    b"--work-tree=",
    b"--namespace=",
    b"--attr-source=",
];

/// What:
///  Whether Git reads this token as a global option that consumes the token after it.
/// Why:
///   Two readings need the same answer:
///  the boundary scan below skips such a value,
///  and `option_tokens` leaves it out of the options.
///  A second list of the value-taking globals could disagree with this one,
///  and a rule reading a value as an option lets a command through that Git reads differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takesValue = (token: string) => VALUE_OPTIONS.includes(token);
/// ```
pub(crate) fn takes_value(token: &[u8]) -> bool {
    return VALUE_OPTIONS.contains(&token);
}
