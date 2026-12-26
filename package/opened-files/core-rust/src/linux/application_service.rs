//! The served `org.freedesktop.Application` object and the delivery of its `Open` and `Activate` calls.
//!
//! The holder registers this object at the application's object path before it requests the
//! well-known name.
//! An `Open` or `Activate` call is answered at once with an empty reply,
//! and what it named goes into the shared [`DeliveryState`](crate::delivery::DeliveryState).
//! The program registers a callback with `deliver_to`;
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
/// Imports the shared owner.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The served object and the holder both point at the same delivery state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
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

/// Imports the reader of the platform-data `--start-playing` flag.
/// What:
///     `start_playing_of` reads the boolean `start-playing` entry from a received dictionary.
/// Why:
///     `open_of` puts it in the value it hands the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startPlayingOf } from './platform_data';
/// ```
use super::platform_data::start_playing_of;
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
///     `Opened` holds the paths,
/// the activation token and the play-at-once request of one call.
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

        /// What:
        ///     `Activate` takes the platform data of a start that named no files
        ///     and hands the delivery state an `Opened` with no paths.
        ///     `platform_data` is the `a{sv}` dictionary of untrusted values.
        /// Why:
        ///     This is the freedesktop method a start without files calls;
        ///     the program brings its window forward with the token,
        ///     or asks for attention when there is none.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// activate(platformData: Map<string, OwnedVariant>): void {
        ///   this.delivery.openReceived(activationOf(platformData));
        /// }
        /// ```
        #[zbus(name = "Activate")]
        fn activate(
            &self,
            platform_data: HashMap<String, OwnedVariant>,
        ) {
            // What:     `activation_of` reads the token and builds an `Opened` with no paths;
            //           the delivery state queues it or calls the program.
            // Why:      Nothing in the method waits on the program or the disk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.delivery.openReceived(activationOf(platform_data));
            // ```
            self.delivery.open_received(activation_of(&platform_data));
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
///   return { paths, activationToken: tokenOf(platform), startPlaying: startPlayingOf(platform) };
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
    // What:     `Opened { paths, activation_token, start_playing }` is the value with the token
    //           and the play-at-once flag read from the dictionary.
    // Why:      The program gets both the files and the caller's token and request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths, activationToken: tokenOf(platform), startPlaying: startPlayingOf(platform) };
    // ```
    return Opened {
        paths,
        activation_token: token_of(platform),
        start_playing: start_playing_of(platform),
    };
}

/// What:
///     `activation_of` builds the `Opened` value of one `Activate` call.
///     `platform` is the dictionary of the call,
///     lent read-only.
/// Why:
///     The method body stays one hand-over,
///     and the conversion is readable and testable through the crate's tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activationOf(platform: Map<string, OwnedVariant>): Opened {
///   return { paths: [], activationToken: tokenOf(platform), startPlaying: false };
/// }
/// ```
pub(crate) fn activation_of(platform: &HashMap<String, OwnedVariant>) -> Opened {
    // What:     `Vec::new()` is an empty growable list of paths;
    //           an activation names no file.
    // Why:      The program tells an activation from an open by its empty path list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let paths: Vec<std::path::PathBuf> = Vec::new();
    // What:     `Opened { paths, activation_token, start_playing }` carries the token
    //           and the start-playing wish.
    // Why:      The running player goes on playing its paused deck when the later start asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths, activationToken: tokenOf(platform), startPlaying: startPlayingOf(platform) };
    // ```
    return Opened {
        paths,
        activation_token: token_of(platform),
        start_playing: start_playing_of(platform),
    };
}
