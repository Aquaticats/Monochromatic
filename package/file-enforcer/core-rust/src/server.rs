//! What:
//!  The per-worktree server:
//! listens on an owner-only Unix socket,
//! serializes every run,
//! and exits when idle.
//! Why:
//!  One process owns all writes to a worktree,
//! so concurrent `write`,
//! `check` and `watch` commands never clobber each other.
//! It exits after an idle period with no clients and no watch subscriber,
//! when its worktree root disappears
//!  or is replaced,
//! and when a client's handshake shows a different build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function serve(options: ServerOptions, registry: RuleRegistry): Promise<void>
//! ```

/// Imports `ConfigScope` from `crate::config_decode`.
use crate::config_decode::ConfigScope;
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `build_identity`,
/// `worktree_identity` from `crate::identity`.
use crate::identity::{
    build_identity,
    worktree_identity,
};
/// Imports `RuleRegistry` from `crate::registry`.
use crate::registry::RuleRegistry;
/// Imports `handle_connection` from `crate::server_connection`.
use crate::server_connection::handle_connection;
/// Imports `WatchCache` from `crate::watch_cache`.
/// What:
///     `WatchCache` holds the file copies,
/// directory listings and rule plans a watch reuses between rounds.
/// Why:
///     A client request shares it while a watch is attached so a no-op write probes stamps instead of replanning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchCache } from './watchCache';
/// ```
use crate::watch_cache::WatchCache;
/// Imports the shared listening door and the address of a socket file.
use connection_between_a_client_and_its_server::connection;
/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `PermissionsExt` from `std::os::unix::fs`.
use std::os::unix::fs::PermissionsExt;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;
/// Imports `AtomicBool`,
/// `AtomicUsize`,
/// `Ordering` from `std::sync::atomic`.
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// Imports `Arc`,
/// `Mutex` from `std::sync`.
use std::sync::{
    Arc,
    Mutex,
};
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  What a server serves and how it behaves.
/// Why:
///  The command line passes these to the hidden `serve` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerOptions = { root: string; scope: ConfigScope; socket: string; idle: number };
/// ```
#[derive(Clone, Debug)]
pub struct ServerOptions {
    /// Worktree root,
    /// or the home directory for the per-user server.
    pub root: PathBuf,
    /// Which config scope this server runs.
    pub scope: ConfigScope,
    /// Socket path to bind.
    pub socket: PathBuf,
    /// How long the server may sit without clients before it exits.
    pub idle: Duration,
}

/// What:
///  State shared by every connection thread.
///  `Arc` is a shared,
/// reference-counted pointer (TS:
/// an object several closures keep alive);
///  `Mutex` is a lock around a value (TS has no equivalent:
/// threads share memory).
/// Why:
///  The run lock is what serializes writes;
/// the counters decide idle exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Shared { runLock: Mutex; shutdown: boolean; connections: number; lastActivity: number }
/// ```
pub struct Shared {
    /// Options the server started with.
    pub options: ServerOptions,
    /// Rule builders for every run.
    pub registry: RuleRegistry,
    /// Held while a run executes,
    /// so runs never overlap.
    pub run_lock: Mutex<()>,
    /// Set to ask the accept loop to stop.
    pub shutdown: AtomicBool,
    /// Open client connections,
    /// watch subscribers included.
    pub connections: AtomicUsize,
    /// When a connection last opened or closed.
    pub last_activity: Mutex<Instant>,
    /// The worktree identity captured at startup.
    pub worktree: Value,
    /// This build's identity.
    pub build: String,
    /// What:
    ///  The cache a watch connection keeps between rounds,
    ///  when one is attached.
    /// Why:
    ///  Every run under the run lock shares it,
    ///  so a client's no-op write validates the watch's cached facts
    ///  instead of reading and planning the whole tree again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchCache: Mutex<WatchCache | undefined>
    /// ```
    pub(crate) watch_cache: Mutex<Option<Arc<Mutex<WatchCache>>>>,
}

/// What:
///   Operations on the state every connection thread shares.
/// Why:
///   `touch` records activity so the idle timer only counts time with no connection and no request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Shared { touch(): void }
/// ```
impl Shared {
    /// What:
    ///  Note that something happened,
    /// restarting the idle clock.
    /// Why:
    ///  Idle means "no connection opened or closed for a while".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// touch(): void
    /// ```
    pub fn touch(&self) {
        if let Ok(mut last) = self.last_activity.lock() {
            *last = Instant::now();
        }
    }
}

/// What:
///  How often the thread that stops the server asks whether its worktree root is still the directory it serves.
/// Why:
///  That thread wakes every 20 ms,
/// and asking on every wake made one idle check stat the root 58 times and its work folder 114 times.
/// Asking once a second ends the server well within the five seconds the root-removal test waits,
/// so the root cannot outlive its worktree unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKTREE_CHECK_INTERVAL = 1000;
/// ```
const WORKTREE_CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// What:
///  Whether the server should stop:
/// asked to,
/// idle too long,
/// or its worktree is gone or replaced.
/// Why:
///  A server must not outlive the directory it serves,
/// but reading the worktree identity on every wake spends disk work while it merely waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shouldStop(shared: Shared, worktreeCheckedAt: { value: number }): boolean
/// ```
fn should_stop(
    shared: &Shared,
    worktree_checked_at: &mut Instant,
) -> bool {
    if shared.shutdown.load(Ordering::SeqCst) {
        return true;
    }
    if shared.connections.load(Ordering::SeqCst) == 0 {
        let idle_for = match shared.last_activity.lock() {
            Ok(last) => last.elapsed(),
            Err(_) => Duration::default(),
        };
        if idle_for >= shared.options.idle {
            return true;
        }
    }
    if worktree_checked_at.elapsed() < WORKTREE_CHECK_INTERVAL {
        return false;
    }
    *worktree_checked_at = Instant::now();
    if worktree_identity(&shared.options.root).ok().as_ref() != Some(&shared.worktree) {
        return true;
    }
    return false;
}

/// What:
///  Bind the socket and serve until `should_stop`;
/// the shared listener removes the socket on the way out.
/// Why:
///  The shared listener takes every connection and greets or refuses it while a monitor thread checks the idle time
///  and the worktree every few milliseconds,
///  and the worktree check runs once per `WORKTREE_CHECK_INTERVAL`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function serve(options: ServerOptions, registry: RuleRegistry): Promise<void>
/// ```
pub fn serve(
    options: &ServerOptions,
    registry: RuleRegistry,
) -> Result<(), Diagnostic> {
    let worktree = worktree_identity(&options.root)?;
    let address = connection::address_at_path(&options.socket);
    let listener = match connection::listen(&address) {
        Ok(Some(listener)) => listener,
        Ok(None) => {
            let message = format!(
                "cannot bind the socket {}: address already in use",
                options.socket.display()
            );
            return Err(Diagnostic::new("socket-bind-failed", &message));
        }
        Err(error) => {
            let message = format!(
                "cannot bind the socket {}: {error}",
                options.socket.display()
            );
            return Err(Diagnostic::new("socket-bind-failed", &message));
        }
    };
    if let Err(error) = fs::set_permissions(&options.socket, fs::Permissions::from_mode(0o600)) {
        drop(listener);
        let _ = fs::remove_file(&options.socket);
        let message = format!(
            "cannot restrict the socket {}: {error}",
            options.socket.display()
        );
        return Err(Diagnostic::new("socket-bind-failed", &message));
    }
    let shared = Arc::new(Shared {
        options: options.clone(),
        registry,
        run_lock: Mutex::new(()),
        shutdown: AtomicBool::new(false),
        connections: AtomicUsize::new(0),
        last_activity: Mutex::new(Instant::now()),
        worktree,
        build: build_identity(),
        watch_cache: Mutex::new(None),
    });
    let stop = listener.stop_handle();
    let server_done = Arc::new(AtomicBool::new(false));
    let done_for_monitor = Arc::clone(&server_done);
    let shared_for_monitor = Arc::clone(&shared);
    let spawned_monitor = std::thread::Builder::new()
        .name("stop-when-done".to_owned())
        .spawn(move || {
            let mut worktree_checked_at = Instant::now();
            while !done_for_monitor.load(Ordering::SeqCst) {
                if should_stop(&shared_for_monitor, &mut worktree_checked_at) {
                    stop.stop_and_wait();
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
    let monitor = match spawned_monitor {
        Ok(handle) => handle,
        Err(error) => {
            drop(listener);
            let _ = fs::remove_file(&options.socket);
            let message = format!("cannot start the thread that stops the server: {error}");
            return Err(Diagnostic::new("socket-serve-failed", &message));
        }
    };
    let shared_for_connection = Arc::clone(&shared);
    let served = listener.serve(usize::MAX, move |client_connection| {
        shared_for_connection
            .connections
            .fetch_add(1, Ordering::SeqCst);
        shared_for_connection.touch();
        handle_connection(&shared_for_connection, client_connection);
        shared_for_connection
            .connections
            .fetch_sub(1, Ordering::SeqCst);
        shared_for_connection.touch();
    });
    server_done.store(true, Ordering::SeqCst);
    let _ = monitor.join();
    if let Err(error) = served {
        let message = format!(
            "serving the socket {} failed: {error}",
            options.socket.display()
        );
        return Err(Diagnostic::new("socket-serve-failed", &message));
    }
    return Ok(());
}
