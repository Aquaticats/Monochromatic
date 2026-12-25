//! The served `org.freedesktop.Application` object and the delivery of its `Open` calls.
//!
//! The holder registers this object at the application's object path before it requests the
//! well-known name.
//! An `Open` call is answered at once with an empty reply,
//! and what it named goes into the shared [`DeliveryState`](crate::delivery::DeliveryState).
//! The program registers a callback with `deliver_to`;
//! the queued opens are handed to that callback in arrival order,
//! then every later open directly.
//!
//! A thread of the crate's own hands each answered open to the delivery state,
//! so the reply never waits for the program's callback.
//! The callback runs one call at a time in arrival order,
//! so it must return without calling `deliver_to` again.

/// Imports the key-value map type of the platform-data argument.
/// What:
///     `HashMap` is an unordered map from keys to values.
/// Why:
///     The `Open` method receives `platform_data` as a map by key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashMap<K, V> = Map<K, V>;
/// ```
use std::collections::HashMap;
/// Imports the shared owner.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The served object and the holder both point at the same delivery state,
///     and the delivery thread keeps its own share of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Imports the channel that carries answered opens to the delivery thread.
/// What:
///     `mpsc` is the standard library's queue with one receiving end;
///     `Sender` is the sending end and can be used from one thread while the receiver is on another.
/// Why:
///     The `Open` handler returns after putting the open on the channel,
///     so the reply is sent before the program's callback runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a message queue with a worker thread.
/// ```
use std::sync::mpsc::{
    self,
    Sender,
};
/// Imports the owned variant type of the received platform data.
/// What:
///     `OwnedVariant` is one D-Bus value of any type that owns its data.
/// Why:
///     `platform_data` arrives as `a{sv}`,
///     a map from strings to such values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedVariant = string | number | boolean | unknown[];
/// ```
use zbus::OwnedVariant;

/// Imports the reader of the platform-data activation token.
/// What:
///     `token_of` reads the token from a received `a{sv}` dictionary.
/// Why:
///     `open_of` puts it in the value it hands the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tokenOf } from './platform_data';
/// ```
use super::platform_data::token_of;
/// Imports the reader of a `file:` address.
/// What:
///     `path_of_file_uri` turns one address into the path it names,
///     or nothing for another scheme.
/// Why:
///     `open_of` decodes every address of an `Open` call with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathOfFileUri } from './uris';
/// ```
use super::uris::path_of_file_uri;
/// Imports what one received open call says.
/// What:
///     `Opened` holds the paths and the activation token of one `Open`.
/// Why:
///     The queue and the callback carry this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the shared queue and callback of received opens.
/// What:
///     `DeliveryState` queues opens until the program registers its callback,
///     then hands every open to it in arrival order.
/// Why:
///     The served object pushes every `Open` call into it and the holder gives it to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// ```
use crate::delivery::DeliveryState;

/// What:
///     `ApplicationService` is the served object that answers `org.freedesktop.Application`.
/// Why:
///     The holder registers it with `Builder::serve_at` before it asks for the name,
///     so a start that finds the name never meets an object that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ApplicationService { sender: Sender<Opened>; }
/// ```
pub(crate) struct ApplicationService {
    /// The sending end of the channel the delivery thread reads.
    sender: Sender<Opened>,
}

/// Methods of `ApplicationService` used by the crate.
impl ApplicationService {
    /// What:
    ///     `new` serves `delivery`'s opens on a thread of its own.
    /// Why:
    ///     The holder builds the object around the state it keeps,
    ///     and the delivery thread keeps a share of that state to hand opens to the callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(delivery: DeliveryState): ApplicationService { return new ApplicationService(delivery); }
    /// ```
    pub(crate) fn new(delivery: Arc<DeliveryState>) -> ApplicationService {
        // What:     `mpsc::channel::<Opened>()` builds a queue and returns its two ends:
        //           `sender` for the `Open` handler and `receiver` for the delivery thread.
        // Why:      Putting the open on the queue never waits for the callback that takes it off.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [sender, receiver] = channel<Opened>();
        // ```
        let (sender, receiver) = mpsc::channel::<Opened>();
        // What:     `Arc::clone(&delivery)` makes one more owner of the same delivery state.
        // Why:      The delivery thread hands opens to the same callback the holder registers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workerDelivery = delivery;
        // ```
        let worker_delivery: Arc<DeliveryState> = Arc::clone(&delivery);
        // What:     `std::thread::spawn(move || ...)` starts a thread of its own and moves the
        //           values it names into it; dropping the returned handle lets it run on.
        // Why:      The `Open` handler returns as soon as the open is on the channel,
        //           so the program's callback runs here and cannot hold the reply up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void new Worker(() => { ... });
        // ```
        std::thread::spawn(move || {
            // `for opened in receiver` takes each open off the queue in arrival order and ends
            // when the served object is gone and its sending end is dropped.
            for opened in receiver {
                // What:     `catch_unwind(AssertUnwindSafe(...))` runs the callback and turns a
                //           panic into an `Err` value instead of ending this delivery thread.
                // Why:      One panicking callback must not stop every later open from arriving.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { workerDelivery.openReceived(opened); } catch (error) { log.error(error); }
                // ```
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    worker_delivery.open_received(opened);
                }));
                // What:     `outcome.is_err()` says whether the callback panicked.
                // Why:      The error is logged, and the loop goes on with the next open.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (failed) log.error('a delivery callback panicked');
                // ```
                if outcome.is_err() {
                    tracing::error!(
                        "a delivery callback panicked; later opens are still delivered"
                    );
                }
            }
        });
        // What:     The returned record holds the sending end of the channel.
        // Why:      The served object keeps it until its connection is dropped,
        //           and the delivery thread then ends at the closed queue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { sender };
        // ```
        return ApplicationService {
            sender,
        };
    }
}

// The zbus::interface expansion below calls Result::unwrap, which the repository clippy.toml bans;
// the allow covers only this block. The reason is in
// doc/troubleshooting/zbus-interface-macro-clippy-disallowed-unwrap.md.
/// The scope holding the `org.freedesktop.Application` interface implementation,
/// so the lint allow below covers only the code the `zbus::interface` macro expands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A block scope around the decorated class, as the lint allow covers only it.
/// ```
#[allow(
    clippy::disallowed_methods,
    reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
)]
const _: () = {
    /// The `org.freedesktop.Application` interface at the application's object path.
    #[zbus::interface(name = "org.freedesktop.Application")]
    impl ApplicationService {
        /// What:
        ///     `Open` takes the `file:` addresses a start named and the platform data of its call,
        ///     turns them into one `Opened` and hands it to the delivery state.
        ///     `uris` is the list of address strings;
        ///     `platform_data` is the `a{sv}` dictionary of untrusted values.
        /// Why:
        ///     This is the freedesktop method a later start calls;
        ///     it answers at once and does nothing that can wait.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// open(uris: string[], platformData: Map<string, OwnedVariant>): void {
        ///   this.sender.send(openOf(uris, platformData));
        /// }
        /// ```
        #[zbus(name = "Open")]
        fn open(
            &self,
            uris: Vec<String>,
            platform_data: HashMap<String, OwnedVariant>,
        ) {
            // What:     `open_of` decodes the addresses and reads the token into one `Opened` value.
            // Why:      The delivery thread takes that value, not the raw message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const opened = openOf(uris, platform_data);
            // ```
            let opened: Opened = open_of(uris, &platform_data);
            // What:     `self.sender.send(opened)` puts the open on the queue for the delivery
            //           thread and returns at once; on `Err` the thread had ended and the error is logged.
            // Why:      The reply must not wait for the program's callback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sent = sender.send(opened);
            // if (!sent.ok) log.error(sent.error);
            // ```
            if let Err(error) = self.sender.send(opened) {
                tracing::error!(%error, "an open could not be handed to the delivery thread");
            }
        }
    }
};

/// What:
///     `open_of` builds the `Opened` value of one `Open` call.
///     `uris` is the address list and `platform` the dictionary of the call,
///     lent read-only.
/// Why:
///     The method body stays one hand-over,
///     and the conversion is readable and testable through the crate's tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openOf(uris: string[], platform: Map<string, OwnedVariant>): Opened {
///   const paths = [];
///   for (const uri of uris) {
///     const path = pathOfFileUri(uri);
///     if (path === undefined) { warn('not a file address', uri); continue; }
///     paths.push(path);
///   }
///   return { paths, activationToken: tokenOf(platform) };
/// }
/// ```
pub(crate) fn open_of(
    uris: Vec<String>,
    platform: &HashMap<String, OwnedVariant>,
) -> Opened {
    // What:     `Vec<PathBuf>` is the decoded paths, growable and owned.
    // Why:      Every file address of the call becomes one path in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    // `for uri in uris` takes each address in the order the caller sent it.
    for uri in uris {
        // What:     `match` joins a decoded path or warns about an address that is not a file address.
        // Why:      A caller may send another scheme;
        //           it names nothing this crate can hand over as a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = pathOfFileUri(uri);
        // if (found === undefined) { warn(uri); continue; }
        // paths.push(found);
        // ```
        match path_of_file_uri(&uri) {
            Some(path) => paths.push(path),
            None => tracing::warn!(
                address = %uri,
                "an address that is not a file address was left out of the open"
            ),
        }
    }
    // What:     `Opened { paths, activation_token }` is the value with the token read from the dictionary.
    // Why:      The program gets both the files and the caller's token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths, activationToken: tokenOf(platform) };
    // ```
    return Opened {
        paths,
        activation_token: token_of(platform),
    };
}
