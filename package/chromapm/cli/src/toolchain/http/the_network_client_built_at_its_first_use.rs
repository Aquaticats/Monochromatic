//! What:
//! A network client that is built at its first use,
//! by the builder it was given,
//! and handed the same client to every later request.
//! Why:
//! An install whose tools all stand makes no request,
//! so building the runtime and loading the system's root certificates when the command starts is work nothing uses.
//! The builder runs when the first request or shared lookup needs it,
//! so an install that needs the network still fails at its first request with the reason the client could not be built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // http/the-network-client-built-at-its-first-use.ts
//! export class NetworkClientBuiltAtFirstUse implements HttpGet {
//!   private client?: HttpGet & Sync;
//!   constructor(private build: () => HttpGet & Sync) {}
//!   private built(): HttpGet & Sync { return (this.client ??= this.build()); }
//!   get(url, headers, maxBytes) { return this.built().get(url, headers, maxBytes); }
//!   download(url, target, maxBytes) { return this.built().download(url, target, maxBytes); }
//!   forParallelLookups() { return this.built().forParallelLookups(); }
//! }
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports the lock that builds the client once.
use std::sync::OnceLock;

/// Imports the response,
/// the error
/// and the trait from `super`.
use super::{
    HttpError,
    HttpGet,
    HttpResponse,
};

/// What:
/// The network client,
/// and the builder that makes it at this client's first use.
/// Why:
/// One client serves every request of a run,
/// and a run that makes no request builds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NetworkClientBuiltAtFirstUse implements HttpGet { ... }
/// ```
pub struct NetworkClientBuiltAtFirstUse {
    /// The client after its first use,
    /// or nothing while no request has needed it.
    client: OnceLock<Box<dyn HttpGet + Sync>>,
    /// What makes the client when a request first needs it.
    build: fn() -> Box<dyn HttpGet + Sync>,
}

/// The methods of `NetworkClientBuiltAtFirstUse`.
impl NetworkClientBuiltAtFirstUse {
    /// What:
    /// A client that makes nothing until its first request or shared lookup,
    /// and then asks `build` once for the client every call uses.
    /// Why:
    /// A run whose work never reaches the network pays neither for the runtime nor for the root certificates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const http = new NetworkClientBuiltAtFirstUse(build);
    /// ```
    pub fn new(build: fn() -> Box<dyn HttpGet + Sync>) -> NetworkClientBuiltAtFirstUse {
        // What: the empty slot the first use fills.
        // Why: a run that never reaches the network leaves it empty, and a later call finds the same client.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const client = new OnceLock();
        // ```
        let client: OnceLock<Box<dyn HttpGet + Sync>> = OnceLock::new();
        // What: the record of the builder and the empty slot.
        // Why: the structure holds both for the life of the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { client, build };
        // ```
        return NetworkClientBuiltAtFirstUse {
            client,
            build,
        };
    }

    /// What:
    /// The client,
    /// built now when this is its first use.
    /// Why:
    /// Every trait method delegates here,
    /// so the builder runs once however many methods a run calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function built(): HttpGet & Sync { return this.client.getOrInit(this.build); }
    /// ```
    fn built(&self) -> &(dyn HttpGet + Sync) {
        // What: the built client, or the one this call builds and keeps.
        // Why: `&(dyn HttpGet + Sync)` borrows it for the delegating call without copying it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.client ??= this.build();
        // ```
        return self.client.get_or_init(self.build).as_ref();
    }
}

/// Implements `HttpGet` for `NetworkClientBuiltAtFirstUse`.
impl HttpGet for NetworkClientBuiltAtFirstUse {
    /// Offers the built client's parallel lookups,
    /// building it here when this is its first use.
    fn for_parallel_lookups(&self) -> Option<&(dyn HttpGet + Sync)> {
        return self.built().for_parallel_lookups();
    }

    /// Runs the bounded GET on the built client,
    /// building it here when this is its first use.
    fn get(
        &self,
        url: &str,
        headers: &[(String, String)],
        max_bytes: usize,
    ) -> Result<HttpResponse, HttpError> {
        return self.built().get(url, headers, max_bytes);
    }

    /// Runs the download on the built client,
    /// building it here when this is its first use.
    fn download(
        &self,
        url: &str,
        target: &Path,
        max_bytes: u64,
    ) -> Result<String, HttpError> {
        return self.built().download(url, target, max_bytes);
    }
}

/// The unit tests of this client.
#[cfg(test)]
#[path = "the_network_client_built_at_its_first_use_tests.rs"]
mod tests;
