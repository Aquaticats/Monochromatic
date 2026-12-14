//! Resolves host names through the system resolver without a panic when a thread cannot start.
//!
//! Hyper's default resolver calls `tokio::task::spawn_blocking`.
//! With no thread available that
//! call panics.
//! The release profile aborts,
//! so a catch boundary would never return to the updater.
//! The client's own workers start with a fallible call.
//! The first is reserved before starting
//! concurrent registry reads.
//! A later refusal leaves the existing workers to share the queue.
//! A request keeps the same deadline for its queue wait,
//! lookup,
//! connection and headers.
//! The workers do not own a sender.
//! Dropping the last client closes the queue.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // resolving_hosts_when_threads_are_scarce.ts
//! async function resolve(host: string) {
//!   if (pending >= workers.length) tryStartWorker();
//!   return await queue.send(host);
//! }
//! ```

/// Imports the name from Hyper's connector.
use hyper_util::client::legacy::connect::dns::Name;
/// Imports the response future.
use std::future::Future;
/// Imports the operating system's lookup errors.
use std::io;
/// Imports the same system lookup and addresses that Hyper uses by default.
use std::net::{
    SocketAddr,
    ToSocketAddrs,
};
/// Imports the pinned future for Hyper's resolver interface.
use std::pin::Pin;
/// Imports the count of work the resolver has accepted and not finished.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Imports the shared queue and its bounded sender.
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
/// Imports the readiness contract of a service.
use std::task::{
    Context,
    Poll,
};
/// Imports a reply channel a timed-out request can drop.
use tokio::sync::oneshot;

/// The first pass can have one caller plus crates.io,
/// npm and PyPI in flight.
/// The six-tool HTTPS control exercised all three registry hosts together on 2026-12-13.
/// A second batch behind blocked system calls must not create more threads or grow an unbounded queue.
const CALLER_AND_REGISTRIES: usize = 1 + 3;

/// An address returned by the system lookup has port zero.
/// Hyper applies the URL's port.
type Addresses = std::vec::IntoIter<SocketAddr>;

/// One lookup with a private return address.
/// A closed receiver means the request expired.
struct Lookup {
    /// The host component alone,
    /// without the port.
    name: Name,
    /// The awaiting connector,
    /// if its request is still live.
    answer: oneshot::Sender<io::Result<Addresses>>,
}

/// A worker takes a single queued job at a time.
/// The receiver has one consumer at a time,
/// so only dequeueing takes the mutex.
/// No lookup,
/// including one stuck in the C library,
/// owns the receiver lock.
fn answer_names(
    queue: &Mutex<mpsc::Receiver<Lookup>>,
    pending: &AtomicUsize,
) {
    loop {
        let next = match queue.lock() {
            Ok(receiver) => receiver.recv(),
            Err(_poisoned) => return,
        };
        let Ok(lookup) = next else {
            return;
        };
        if !lookup.answer.is_closed() {
            let addresses = (lookup.name.as_str(), 0).to_socket_addrs();
            // The connector may also have reached its deadline during the system call.
            let _expired_or_delivered = lookup.answer.send(addresses);
        }
        pending.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A client and its clones share the workers and the queue.
/// No lock covers a request.
/// Only the decision to add a worker must have one owner.
#[derive(Clone)]
pub(super) struct SystemResolver {
    /// The last sender closes the channel,
    /// releasing the waiting workers.
    sender: mpsc::SyncSender<Lookup>,
    /// The receiver is shared by workers that each perform their own lookup.
    queue: Arc<Mutex<mpsc::Receiver<Lookup>>>,
    /// Counts requests in the queue or inside a system lookup.
    pending: Arc<AtomicUsize>,
    /// Serializes only admission of a new worker to this client.
    workers: Arc<Mutex<usize>>,
}

/// The system resolver is lazy,
/// including on paths that never contact the network.
impl SystemResolver {
    /// Creates the bounded queue without starting any thread.
    pub(super) fn new() -> Self {
        let (sender, receiver) = mpsc::sync_channel(CALLER_AND_REGISTRIES);
        return Self {
            sender,
            queue: Arc::new(Mutex::new(receiver)),
            pending: Arc::new(AtomicUsize::new(0)),
            workers: Arc::new(Mutex::new(0)),
        };
    }

    /// Reserves the first worker before registry reads can take the last thread.
    /// Once there is a worker,
    /// a refusal to add another only reduces parallelism.
    pub(super) fn ensure_worker(&self) -> io::Result<()> {
        let mut workers = self.workers.lock().map_err(|_| {
            return io::Error::other("the host lookup worker count is unavailable");
        })?;
        if *workers >= CALLER_AND_REGISTRIES || *workers > self.pending.load(Ordering::Relaxed) {
            return Ok(());
        }
        let queue = Arc::clone(&self.queue);
        let pending = Arc::clone(&self.pending);
        let started = std::thread::Builder::new().spawn(move || {
            answer_names(&queue, &pending);
        });
        match started {
            Ok(_worker) => *workers += 1,
            Err(error) if *workers == 0 => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("cannot start a host lookup thread: {error}"),
                ));
            }
            Err(_fewer_workers) => {
                // An existing worker drains this same queue. Never enqueue a lookup twice.
            }
        }
        return Ok(());
    }

    /// Puts a single lookup on the queue without blocking the runtime that enforces the deadline.
    fn submit(
        &self,
        lookup: Lookup,
    ) -> io::Result<()> {
        self.ensure_worker()?;
        self.pending.fetch_add(1, Ordering::Relaxed);
        if let Err(reason) = self.sender.try_send(lookup) {
            self.pending.fetch_sub(1, Ordering::Relaxed);
            return Err(io::Error::other(format!(
                "cannot queue the host lookup: {reason}"
            )));
        }
        return Ok(());
    }
}

/// Supplies the same system address order as Hyper's default name service.
impl tower_service::Service<Name> for SystemResolver {
    /// Yield socket addresses in the order the system resolver returned them.
    type Response = Addresses;
    /// Report submission failures and lookup errors through the connector.
    type Error = io::Error;
    /// Wait for this request’s own reply even when another lookup finishes first.
    type Future = Pin<Box<dyn Future<Output = io::Result<Addresses>> + Send>>;

    /// A submitted call reports a full or unavailable queue directly.
    fn poll_ready(
        &mut self,
        _context: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        return Poll::Ready(Ok(()));
    }

    /// Returns the answer to exactly this connector,
    /// even when another lookup finishes first.
    fn call(
        &mut self,
        name: Name,
    ) -> Self::Future {
        let (answer, reply) = oneshot::channel();
        let submitted = self.submit(Lookup {
            name,
            answer,
        });
        return Box::pin(async move {
            submitted?;
            return match reply.await {
                Ok(result) => result,
                Err(error) => Err(io::Error::other(format!(
                    "host lookup ended without an answer: {error}"
                ))),
            };
        });
    }
}
