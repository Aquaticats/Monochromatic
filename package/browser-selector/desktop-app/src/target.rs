//! Resolves the command-line input as either a web URL or a local file.

/// Imports native command-line strings,
/// which can hold paths that UTF-8 cannot represent,
/// and the borrowed path of the folder a relative one is read against.
use std::ffi::OsStr;
/// What:
///     `Path` is a borrowed path,
///     as `str` is to `String`.
/// Why:
///     The current folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     A resolved local path is kept until the disk is asked about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// Imports GIO's file methods to turn native paths into escaped file URLs.
use gio::prelude::FileExt;

/// What:
/// Owns the URI and the name shown in the picker.
/// Why:
/// Browsers need a URI and the picker can show a decoded local path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target = { uri: string; display: string };
/// ```
pub(crate) struct Target {
    /// URI sent to the application selected by the user.
    pub(crate) uri: String,
    /// URL as supplied,
    /// or a readable local path.
    pub(crate) display: String,
}

/// What:
///     A command-line argument whose kind is known,
///     with a local path whose look at the disk is still to do.
///     `enum` declares a value that is one of its variants.
/// Why:
///     The server asks the disk only on the connection's own thread,
///     so a slow disk does not hold up the event loop's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Resolved =
///   | { kind: 'web'; target: Target }
///   | { kind: 'local'; uri: string; display: string; path: string };
/// ```
pub(crate) enum Resolved {
    /// A web link,
    /// for which the disk is not asked at all.
    Web(Target),
    /// A local path that must still be asked whether it is a file.
    /// What:
    ///     `String` fields are owned UTF-8 text,
    ///     and `PathBuf` is an owned path.
    /// Why:
    ///     The resolved values outlive the call that read them.
    Local {
        /// URI sent to the application selected by the user.
        uri: String,
        /// URL as supplied,
        /// or a readable local path.
        display: String,
        /// The path whose `is_file` check is still to do.
        path: PathBuf,
    },
}

/// What:
///     Reads an argument borrowed from the command line,
///     reading a relative path against `current_folder`,
///     without asking the disk anything.
/// Why:
///     A web link needs no file lookup,
///     and a local path is looked at separately so the server can do that off the event loop's thread.
///     The server reads a path against its client's folder,
///     not its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolve(input: NativeString, currentFolder: Path): Resolved;
/// ```
pub(crate) fn resolve(
    input: &OsStr,
    current_folder: &Path,
) -> anyhow::Result<Resolved> {
    // What: Test the UTF-8 view of the argument when one exists.
    // Why: URL schemes are UTF-8, while native paths can contain arbitrary bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryDecodeUtf8(input);
    // if (text !== undefined && isWebUrl(text)) { /* URL handling */ }
    // ```
    if let Some(text) = input.to_str()
        && let Some((scheme, _)) = text.split_once("://")
        && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
    {
        // `?` returns the parsing error immediately if GIO rejects the URL.
        let parsed = gio::glib::Uri::parse(text, gio::glib::UriFlags::ENCODED)?;
        let has_host = parsed.host().is_some_and(|host| return !host.is_empty());
        anyhow::ensure!(has_host, "The URL needs a hostname.");

        // What: `Resolved::Web(...)` constructs the web case of the enum, wrapping the target.
        // Why: A web link never reaches the disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'web', target: { uri: text, display: text } };
        // ```
        return Ok(Resolved::Web(Target {
            uri: text.to_owned(),
            display: text.to_owned(),
        }));
    }

    // GIO handles both desktop file URIs and paths supplied directly to the CLI.
    // What: `for_commandline_arg_and_cwd` joins a relative path onto the folder given to it.
    // Why: The process's own current folder is not the client's.
    let file = gio::File::for_commandline_arg_and_cwd(input, current_folder);
    // A missing path means GIO recognised a non-local URI. Stop before launching it.
    let path = file
        .path()
        .ok_or_else(|| anyhow::anyhow!("Open an HTTP or HTTPS link, or a local file."))?;
    // What: `Resolved::Local { ... }` constructs the local case with the address, the shown path and the path to
    //       look at.
    // Why: The caller decides on which thread `is_file` runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'local', uri: file.uri(), display: path.display(), path };
    // ```
    return Ok(Resolved::Local {
        uri: file.uri().to_string(),
        display: path.display().to_string(),
        path,
    });
}

/// What:
///     Asks the disk whether a resolved local path is a file,
///     and answers the target a browser opens;
///     a web link passes through without a disk call.
///     `anyhow::Result<Target>` is the target or why the input was refused.
/// Why:
///     The server calls this on the connection's own thread,
///     and the picker on its own calls it in its only thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openable(resolved: Resolved): Target;
/// ```
pub(crate) fn openable(resolved: Resolved) -> anyhow::Result<Target> {
    // What: `match` on the enum picks the web or the local case.
    // Why: Only the local case asks the disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resolved.kind === 'web') return resolved.target;
    // ```
    return match resolved {
        // What: `Ok(target)` is the success case of `Result`; `target` is the web target moved out of the enum.
        // Why: A web link is ready as it came.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return resolved.target;
        // ```
        Resolved::Web(target) => Ok(target),
        // What: `Resolved::Local { uri, display, path }` takes the three fields out of the local case.
        // Why: The target is built only after its file check passes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { uri, display, path } = resolved;
        // ```
        Resolved::Local {
            uri, display, path
        } => {
            anyhow::ensure!(
                path.is_file(),
                "The file {} could not be opened.",
                path.display()
            );
            // What: `Ok(Target { ... })` constructs the success case with the escaped URI and shown path.
            // Why: The window and the browser need the same target the old check accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { uri, display };
            // ```
            Ok(Target { uri, display })
        }
    };
}

/// What:
/// Parses an argument borrowed from the command line,
/// reading a relative path against `current_folder`,
/// and checking that a local path is a file.
/// Why:
/// Browser dispatch needs a validated web URL or an existing native file URI.
/// The server reads a path against its client's folder,
/// not its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parse(input: NativeString, currentFolder: Path): Target;
/// ```
pub(crate) fn parse(
    input: &OsStr,
    current_folder: &Path,
) -> anyhow::Result<Target> {
    // What: `?` propagates the first failure, from reading the argument or from the file check.
    // Why: Both steps must succeed for a target to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openable(resolve(input, currentFolder));
    // ```
    return openable(resolve(input, current_folder)?);
}
