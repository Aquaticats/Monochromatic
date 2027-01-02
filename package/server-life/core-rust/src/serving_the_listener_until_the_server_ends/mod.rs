//! What:
//!  Serves one listener until the server ends in exactly one of three ways:
//!  nobody came and no work ran for the idle time,
//!  somebody asked the server to stop,
//!  or a client of another build came,
//!  after which it takes nobody new,
//!  finishes the work it has and tells that client at once.
//! Why:
//!  Every program with a client and a server ends a server it no longer needs the same way,
//!  and none of them writes the order a fourth time.
//!  A caller hands in the listener,
//!  its build,
//!  the idle time,
//!  every bound,
//!  what counts as work in flight,
//!  and what to do with each connection it takes.
//!  Work in flight is the caller's:
//!  a run whose client has gone still counts,
//!  so a server that has one is not idle.
//!  A work that can tell keeps the `WorkNotice` it was handed and calls `tell` when its running state changes,
//!  so the server sleeps until its idle deadline or a change;
//!  a work that cannot tell is looked at on a fixed step.
//!
//! The first message of a client and its answer can never change:
//!  a server of an older release has to understand a client of a newer one,
//!  so both ends of every release send and read the same shape for good.
//!  - The client's first message is one message of fields holding exactly three fields:
//!    the word `build` or the word `ask-to-end`,
//!    the protocol number as decimal ASCII bytes with no sign and no space,
//!    and the build's identity as any bytes at all.
//!  - The server's answer is one message of fields holding exactly two fields:
//!    the word `answer`,
//!    and one of the words `same`,
//!    `give-way` or `full`.
//!  - The field count,
//!    the order of the fields,
//!    those literal words,
//!    and the decimal spelling of the protocol number never change,
//!    and neither end ever adds a field to these two messages.
//!  - Anything a later release needs to say goes in the identity bytes or in messages after the answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//! - `the_settings_the_running_server_and_the_end.rs`:
//!   the settings a caller gives,
//!   the work in flight,
//!   the notice work keeps to tell the server it changed,
//!   the end a server reached,
//!   and the handle that asks a running server to stop or give way.
//! - `serving_each_client_and_ending_the_longest_silent.rs`:
//!   one client's first message and answer,
//!   and ending the longest silent client when a lost reserve is won back.
//! - `the_server_that_answers_clients_until_it_ends.rs`:
//!   the one call that serves a listener until it ends,
//!   bounding how many connections are handled at once and how long a first message may take.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export *` per file above, in that order.
//! ```

/// The settings a caller gives,
/// the work in flight and the handle it keeps while the server runs.
pub mod the_settings_the_running_server_and_the_end;

/// One client's handler and the longest silent client's end.
mod serving_each_client_and_ending_the_longest_silent;

/// The call that serves a listener until the server ends.
pub mod the_server_that_answers_clients_until_it_ends;

/// The settings of a server,
/// the work it counts,
/// the notice that work keeps,
/// and the handle that ends it.
pub use the_settings_the_running_server_and_the_end::{
    RunningServer,
    ServerEnd,
    ServerSettings,
    WorkInFlight,
    WorkNotice,
};

/// The one call that serves a listener until the server ends.
pub use the_server_that_answers_clients_until_it_ends::serve_until_end;
