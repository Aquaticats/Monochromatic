//! The served `org.freedesktop.Application` object and the delivery of its `Open` calls.
//!
//! The holder registers this object at the application's object path before it requests the
//! well-known name.
//! An `Open` call is answered at once with an empty reply,
//! and what it named goes into a queue.
//! The program registers a callback with [`DeliveryState::deliver_to`];
//! the queued opens are handed to that callback in arrival order,
//! then every later open directly.
//!
//! The callback runs during the call or while the program registers it,
//! one call at a time,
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
/// Imports the double-ended queue.
/// What:
///     `VecDeque` is a growable queue that pushes and pops at either end,
///     the sibling of the plain `Vec` and the borrowed slice `&[T]`.
/// Why:
///     Opens that arrive before the program is ready wait in first-in-first-out order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VecDeque<T> = T[];
/// ```
use std::collections::VecDeque;
/// Imports the shared owner,
/// the lock and the lock guard.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`;
///     `Mutex` gives its holders turns;
///     `MutexGuard` is the borrow a lock hands back.
/// Why:
///     The zbus object server thread and the program's thread share the queue and the callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference and there is one thread per isolate.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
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

/// What:
///     `Callback` is a shared function that takes one `Opened` and may be called from any thread.
/// Why:
///     The program registers the callback,
///     and `Arc` lets the zbus thread call it later,
///     after the registration returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Callback = (opened: Opened) => void;
/// ```
type Callback = Arc<dyn Fn(Opened) + Send + Sync>;

/// What:
///     `Waiting` is the callback when one is registered and the opens that came before it.
/// Why:
///     The program registers its callback after the name is taken;
///     an open in between waits here instead of being lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = { queued: Opened[]; callback?: Callback };
/// ```
struct Waiting {
    /// The opens that arrived before a callback was registered.
    queued: VecDeque<Opened>,
    /// The registered callback,
    /// or `None` while the program has not registered one.
    callback: Option<Callback>,
}

/// What:
///     `DeliveryState` is the queue and the callback of one holder,
///     shared between the bus thread and the program's thread.
/// Why:
///     The served object and the holder both point at the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeliveryState { order: Mutex<()>; state: Mutex<Waiting>; }
/// ```
pub(crate) struct DeliveryState {
    /// One turn at a time for handing an open over,
    /// so the queue's order is the callback's order.
    order: Mutex<()>,
    /// The queue and the callback behind their lock.
    state: Mutex<Waiting>,
}

/// What:
///     `lock_recovering` takes `mutex`'s guard,
///     also after a panic poisoned the lock,
///     and hands the state inside back.
///     `T` is the guarded type.
/// Why:
///     A panicking callback must not make the holder answer no opens at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockRecovering<T>(mutex: Mutex<T>): T {
///   try { return mutex.lock(); } catch (poisoned) { return poisoned.inner; }
/// }
/// ```
fn lock_recovering<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // What:     `mutex.lock()` is `Ok(guard)` or `Err(poisoned)`;
    //           `into_inner()` takes the state out of the poison error.
    // Why:      Every holder here guards a queue or a callback that stays usable after a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mutex.lock(); // a JS lock has no poison state
    // ```
    return match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// Methods of `DeliveryState`.
impl DeliveryState {
    /// What:
    ///     `new` builds a state with an empty queue and no callback.
    /// Why:
    ///     The holder starts with neither and registers the callback once the program exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): DeliveryState { return new DeliveryState(Mutex.unit, Mutex.of({ queued: [], callback: undefined })); }
    /// ```
    pub(crate) fn new() -> DeliveryState {
        // What:     `Mutex::new(())` is a lock that guards no value of its own;
        //           `VecDeque::new()` is an empty queue;
        //           `Mutex::new(Waiting { .. })` guards both fields.
        // Why:      Nothing waits and no callback exists yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DeliveryState(mutex(), mutex({ queued: [], callback: undefined }));
        // ```
        return DeliveryState {
            order: Mutex::new(()),
            state: Mutex::new(Waiting {
                queued: VecDeque::new(),
                callback: None,
            }),
        };
    }

    /// What:
    ///     `open_received` takes one answered `Open` call:
    ///     to the callback when one is registered,
    ///     otherwise into the waiting queue.
    /// Why:
    ///     The bus thread calls this while answering the call,
    ///     so the call replies at once and the program's work happens later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openReceived(opened: Opened): void {
    ///   using _ = this.order.lock();
    ///   const callback = this.state.lock().callback;
    ///   if (callback) callback(opened); else this.state.lock().queued.push(opened);
    /// }
    /// ```
    pub(crate) fn open_received(
        &self,
        opened: Opened,
    ) {
        // What:     `lock_recovering(&self.order)` takes the one delivery turn and holds it
        //           until this function returns, so no two opens are handed over out of order.
        // Why:      The callback must see the opens in the order the calls arrived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = this.order.lock();
        // ```
        let _turn: MutexGuard<'_, ()> = lock_recovering(&self.order);
        // What:     `callback` is a copy of the registered function's shared owner, or `None`;
        //           the state's lock is given back at the end of this block.
        // Why:      The callback is called without the state's lock held,
        //           so it may take other locks of the program freely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const callback = this.state.lock().callback;
        // ```
        let registered: Option<Callback> = {
            let waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
            match waiting.callback.as_ref() {
                Some(found) => Some(Arc::clone(found)),
                None => None,
            }
        };
        // What:     `match` calls the callback when there is one and queues the open otherwise.
        // Why:      An open that arrives before the wiring waits for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (registered) registered(opened); else { this.state.lock().queued.push(opened); }
        // ```
        match registered {
            Some(callback) => callback(opened),
            None => {
                let mut waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
                waiting.queued.push_back(opened);
            }
        }
    }

    /// What:
    ///     `deliver_to` registers `callback` and hands it every open that arrived before,
    ///     in arrival order.
    /// Why:
    ///     `deliver` is the program's callback;
    ///     the program calls this once the engine can take the opens;
    ///     an open that came while the window was being built is not lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(callback: Callback): void {
    ///   using _ = this.order.lock();
    ///   const waiting = this.state.lock(); waiting.callback = callback;
    ///   const queued = waiting.queued.splice(0);
    ///   for (const opened of queued) callback(opened);
    /// }
    /// ```
    pub(crate) fn deliver_to(
        &self,
        deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
        // What:     `Arc::new(deliver)` puts the function behind a shared owner that the
        //           bus thread can clone; its type is the alias `Callback`.
        // Why:      Every later open gets a clone of this one shared owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const callback: Callback = (opened) => deliver(opened);
        // ```
        let callback: Callback = Arc::new(deliver);
        // What:     The turn keeps the queue's drain and every later open in one order.
        // Why:      Otherwise an open could jump ahead of the queued ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = this.order.lock();
        // ```
        let _turn: MutexGuard<'_, ()> = lock_recovering(&self.order);
        // What:     Under the state's lock, `std::mem::take` replaces the queue with an empty one
        //           and gives the old queue back; the callback is stored for later opens.
        // Why:      The queued opens are called outside the state's lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = this.state.lock(); waiting.callback = callback;
        // const queued = waiting.queued.splice(0); // state lock released here
        // ```
        let queued: VecDeque<Opened> = {
            let mut waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
            waiting.callback = Some(Arc::clone(&callback));
            std::mem::take(&mut waiting.queued)
        };
        // The loop hands each queued open over in the order it arrived.
        for opened in queued {
            callback(opened);
        }
    }
}

/// What:
///     `ApplicationService` is the served object that answers `org.freedesktop.Application`.
/// Why:
///     The holder registers it with `Builder::serve_at` before it asks for the name,
///     so a start that finds the name never meets an object that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ApplicationService { delivery: DeliveryState; }
/// ```
pub(crate) struct ApplicationService {
    /// The queue and callback every `Open` goes to.
    delivery: Arc<DeliveryState>,
}

/// Methods of `ApplicationService` used by the crate.
impl ApplicationService {
    /// What:
    ///     `new` serves `delivery`'s opens.
    /// Why:
    ///     The holder builds the object around the state it also keeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(delivery: DeliveryState): ApplicationService { return new ApplicationService(delivery); }
    /// ```
    pub(crate) fn new(delivery: Arc<DeliveryState>) -> ApplicationService {
        // What:     The field takes the shared owner of the delivery state.
        // Why:      Both the holder and the served object reach the same queue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ApplicationService(delivery);
        // ```
        return ApplicationService {
            delivery,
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
        ///   this.delivery.openReceived(openOf(uris, platformData));
        /// }
        /// ```
        #[zbus(name = "Open")]
        fn open(
            &self,
            uris: Vec<String>,
            platform_data: HashMap<String, OwnedVariant>,
        ) {
            // What:     `open_of` decodes the addresses and reads the token;
            //           the result is handed to the delivery state, which queues it or calls the program.
            // Why:      Nothing in the method waits on the program or the disk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.delivery.openReceived(openOf(uris, platform_data));
            // ```
            self.delivery.open_received(open_of(uris, &platform_data));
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
