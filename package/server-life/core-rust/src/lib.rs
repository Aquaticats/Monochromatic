//! What:
//!  The crate root of the server life library:
//!  it declares the folders that start a server apart from the command that needs it
//!  and connect to it or start it in one call.
//! Why:
//!  A crate needs one root,
//!  and the library keeps each server's life above any one program.
//!  What every program with a client and a server shares stands here:
//!  the start of the server,
//!  the wait until it answers,
//!  the call that connects to a running server or starts one,
//!  and the serving of its listener until the server ends idle,
//!  is asked to stop or meets a client of another build.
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
pub mod connecting_to_or_starting_the_server;
/// Starts a server that keeps running after the command that needed it has ended:
/// as a process of its own with its output in a file,
/// or,
/// where there is a service manager that can be asked,
/// as something that manager looks after;
/// and,
/// in one call,
/// waits until the server answers.
pub mod starting_a_background_server_apart_from_the_command_that_needs_it;
/// The build a client and a server compare,
/// and the one way both send and read it.
pub mod the_build_a_client_and_a_server_compare;

/// Serves a listener until the server ends:
/// idle time without a client or work,
/// a request to stop,
/// or a client of another build,
/// after which it takes nobody new and finishes the work it has.
pub mod serving_the_listener_until_the_server_ends;

/// The call that asks a running server to end.
pub use connecting_to_or_starting_the_server::ask_the_server_to_end;
/// The call that connects to a running server or starts one.
pub use connecting_to_or_starting_the_server::connect_or_start;
/// The settings of a server,
/// what counts as work in flight,
/// the notice that work keeps to tell the server it changed,
/// the handle that ends a running server,
/// the three ways it ends,
/// and the call that serves its listener.
pub use serving_the_listener_until_the_server_ends::{
    RunningServer,
    ServerEnd,
    ServerSettings,
    WorkInFlight,
    WorkNotice,
    serve_until_end,
};
/// The build a client asks for and a server compares.
pub use the_build_a_client_and_a_server_compare::Build;
