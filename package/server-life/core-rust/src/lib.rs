//! What:
//!  The crate root of the server life library:
//!  it declares the folder that starts a server apart from the command that needs it.
//! Why:
//!  A crate needs one root,
//!  and the library keeps each server's life above any one program.
//!  What every program with a client and a server shares stands here:
//!  the start of the server and the wait until it answers today,
//!  and later the connection,
//!  the serving until its end and the idle end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Starts a server that keeps running after the command that needed it has ended:
/// as a process of its own with its output in a file,
/// or,
/// where there is a service manager that can be asked,
/// as something that manager looks after;
/// and,
/// in one call,
/// waits until the server answers.
pub mod starting_a_background_server_apart_from_the_command_that_needs_it;
