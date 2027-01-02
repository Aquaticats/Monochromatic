//! What:
//! Stands between programs and sites,
//! and passes requests on in both directions.
//! Why:
//! The real value of a secret is put in here,
//! after the request has left the program.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `bodies_on_the_way.rs`
//! - `the_outside.rs`
//! - `connections_waiting_for_their_first_byte.rs`
//! - `how_busy_it_is.rs`
//! - `first_request_within_a_bound.rs`
//! - `terminals_that_are_open.rs`
//! - `what_the_service_holds.rs`
//! - `a_site.rs`
//! - `putting_in_the_secrets.rs`
//! - `one_request.rs`
//! - `secure_connections.rs`
//! - `http3_connections.rs`
//! - `the_go_between.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './bodies_on_the_way';
//! export * from './the_outside';
//! export * from './connections_waiting_for_their_first_byte';
//! export * from './how_busy_it_is';
//! export * from './first_request_within_a_bound';
//! export * from './terminals_that_are_open';
//! export * from './what_the_service_holds';
//! export * from './a_site';
//! export * from './putting_in_the_secrets';
//! export * from './one_request';
//! export * from './secure_connections';
//! export * from './http3_connections';
//! export * from './the_go_between';
//! ```

/// The text of a request or an answer while it is passed on piece by piece.
pub mod bodies_on_the_way;

/// Sends requests to the real sites.
pub mod the_outside;

/// Tracks connections that have not sent a byte yet,
/// so the longest waiting one can be ended to win an open file back.
pub mod connections_waiting_for_their_first_byte;

/// Counts the open connections,
/// so the service knows when it can stop.
pub mod how_busy_it_is;

/// Reads the first request of a program within a bound.
pub mod first_request_within_a_bound;

/// Counts the open terminals as well.
pub mod terminals_that_are_open;

/// Everything that a connection needs from the service.
pub mod what_the_service_holds;

/// The site that a connection was opened for.
pub mod a_site;

/// Puts the secrets into one request.
pub mod putting_in_the_secrets;

/// Passes one request on and brings back its answer.
pub mod one_request;

/// Talks to a program over a secure connection in HTTP/1.1 or HTTP/2.
pub mod secure_connections;

/// Talks to a program in HTTP/3.
pub mod http3_connections;

/// Where programs send all their connections.
pub mod the_go_between;
