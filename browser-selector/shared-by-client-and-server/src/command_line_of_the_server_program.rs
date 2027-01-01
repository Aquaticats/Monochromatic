//! The words the client uses to run the server program,
//! which the server program's build and command line must match.

/// What:
///     The file name of the picker server's program,
///     which stands in the same folder as the client's.
///     `&str` is borrowed text,
///     the sibling of the owned `String`;
///     `pub const` is a fixed value other crates may read.
/// Why:
///     The client starts that file,
///     and the build and the install name the programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SERVER_PROGRAM_NAME = 'monochromatic-browser-selector-server';
/// ```
pub const SERVER_PROGRAM_NAME: &str = "monochromatic-browser-selector-server";

/// What:
///     The file name of the helper program that holds a waiting server's file pages in memory,
///     which stands in the same folder as the server's own file.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The server starts that file,
///     the build and the install name it,
///     and the tests find it beside the server program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FILE_PAGES_HELPER_PROGRAM_NAME = 'monochromatic-browser-selector-file-pages-holder';
/// ```
pub const FILE_PAGES_HELPER_PROGRAM_NAME: &str = "monochromatic-browser-selector-file-pages-holder";

/// The argument that,
/// standing first,
/// makes the server program the picker on its own for one link or file,
/// without a server.
pub const PICKER_ON_ITS_OWN_ARGUMENT: &str = "--picker-on-its-own";
