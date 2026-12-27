//! Linux:
//! the session bus's single-instance hand-over of named files and window requests.
//!
//! The start asks for one well-known name,
//! the application id.
//! The start that gets it serves `org.freedesktop.Application`
//! and goes on as the program.
//! A later start with files finds the name taken and sends `Open` with those files as `file:` addresses,
//! then ends.
//! A later start without files finds the name taken and sends `Activate`,
//! then ends;
//! a start whose `Open` or `Activate` times out or is refused
//! goes on as its own program and serves nobody.

/// Imports the environment's string type and the byte map of a D-Bus dictionary.
/// What:
///     `HashMap` is an unordered map from keys to values.
/// Why:
///     The `Open` call's platform data is a map from strings to variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashMap<K, V> = Map<K, V>;
/// ```
use std::collections::HashMap;
/// Imports the owned path type of a start's files.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     A received open and the start's own list both carry owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner of one value.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The served object and the holder share the delivery state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Imports the one flag two threads read and write without taking turns and its ordering.
/// What:
///     `AtomicBool` is a `bool` that several threads may read and write at once;
///     `Ordering` says what else a reader of it is sure to see.
/// Why:
///     Quit releases the name once,
///     from the window's thread or from a media control's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a plain boolean on one thread.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Imports the length of time that bounds each bus step.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The holder remembers the bound its caller chose and uses it on release too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Imports the bus connection and its builder.
/// What:
///     `Connection` is one open session-bus link,
///     shared by its clones and driven by zbus's own runtime;
///     the builder collects the address and served objects before building it.
/// Why:
///     Claiming the name and releasing it are calls on the connection,
///     and the served object is registered on the builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, connection } from 'dbus';
/// ```
use zbus::Connection;
/// Imports the dynamic value type of the platform-data dictionary.
/// What:
///     `Variant` is one D-Bus value of any type.
/// Why:
///     The dictionary sent with `Open` holds the activation token as a string variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variant = string | boolean | number;
/// ```
use zbus::Variant;
/// Imports what a bus connection is set up with before it opens.
/// What:
///     `Builder` takes the bus to reach and the interface to serve,
///     and then opens the connection.
/// Why:
///     The interface has to be served from the first moment on,
///     so it is named before the connection exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Builder } from 'dbus/connection';
/// ```
use zbus::connection::Builder;
/// Imports the request-name flags and the bus's reply.
/// What:
///     `RequestNameFlags` are the options of asking for a name;
///     `RequestNameReply` is the bus's answer.
/// Why:
///     `claim_the_name` asks without queueing and reads the owner reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RequestNameFlags, RequestNameReply } from 'dbus/fdo';
/// ```
use zbus::fdo::{
    RequestNameFlags,
    RequestNameReply,
};

/// Imports the shared queue and callback of received opens.
/// What:
///     `DeliveryState` holds the opens that arrived before the program's callback is registered,
///     then hands every open to that callback in arrival order.
/// Why:
///     The served object fills it and the holder keeps it for the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from './delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports the crate's two shared values and the platform's `Started` vocabulary.
/// What:
///     `Opened` is what one open call says;
///     `Started` says what became of a start.
/// Why:
///     The platform entry point builds and returns them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, Started } from './lib';
/// ```
use crate::{
    Opened,
    Started,
};

/// The served `Open` method,
/// its delivery queue and the conversion of a call.
mod application_service;
/// Time-bounded connects,
/// calls and releases.
mod bus_bound;
/// The `platform_data` dictionary's keys and its activation token.
mod platform_data;
/// `file:` addresses and the paths behind them.
mod uris;

/// What:
///     `APPLICATION_INTERFACE` is the freedesktop interface a start calls and a holder serves.
/// Why:
///     The desktop-entry specification gives this one name for both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APPLICATION_INTERFACE = 'org.freedesktop.Application';
/// ```
const APPLICATION_INTERFACE: &str = "org.freedesktop.Application";

/// What:
///     `object_path_of` derives the object path of an application id:
///     a leading slash,
///     each dot a slash,
///     each dash an underscore.
///     `String` is owned text,
///     the sibling of the borrowed `&str`.
/// Why:
///     The desktop-entry specification fixes this derivation:
///     `dev.monochromatic.musicplayer` is served at `/dev/monochromatic/musicplayer`,
///     and `monochromatic.music-player` at `/monochromatic/music_player`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectPathOf = (appId: string): string =>
///   '/' + [...appId].map((c) => c === '.' ? '/' : c === '-' ? '_' : c).join('');
/// ```
pub(crate) fn object_path_of(app_id: &str) -> String {
    // What:     `String::with_capacity` makes an empty growable text with room for the id and a slash.
    // Why:      One pass over the characters builds the path without reallocating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let path = '/';
    // ```
    let mut path: String = String::with_capacity(app_id.len() + 1);
    path.push('/');
    // `for character in app_id.chars()` visits each character once.
    for character in app_id.chars() {
        // What:     `match` replaces a dot with a slash, a dash with an underscore,
        //           and keeps every other character.
        // Why:      Dots split the path into folders; a dash is not allowed in an object path component.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // path += character === '.' ? '/' : character === '-' ? '_' : character;
        // ```
        match character {
            '.' => path.push('/'),
            '-' => path.push('_'),
            other => path.push(other),
        }
    }
    // What:     `path` is the built text.
    // Why:      The served object and the `Open` call both use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path;
    // ```
    return path;
}

/// What:
///     `claim_the_name` asks the bus for `app_id` without joining a queue behind another owner.
///     It answers `true` when this connection now holds the name,
///     and `false` when another owner has it.
/// Why:
///     A start that does not get the name goes on to send its files or to start as its own program;
///     a queued name would be taken minutes later,
///     when this start is long gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function claimTheName(connection: Connection, appId: string): Promise<boolean> {
///   try {
///     const reply = await connection.requestName(appId, RequestNameFlags.DO_NOT_QUEUE);
///     return reply === PrimaryOwner || reply === AlreadyOwner;
///   } catch (error) {
///     if (error === NameTaken) return false;
///     throw error;
///   }
/// }
/// ```
async fn claim_the_name(
    connection: &Connection,
    app_id: &str,
) -> zbus::Result<bool> {
    // What:     `request_name_with_flags` sends the bus's `RequestName` call;
    //           `.await` waits for the reply under the connection's method timeout.
    // Why:      `DO_NOT_QUEUE` alone means this connection is neither queued nor replaceable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await connection.requestNameWithFlags(appId, RequestNameFlags.DO_NOT_QUEUE);
    // ```
    let answer: zbus::Result<RequestNameReply> = connection
        .request_name_with_flags(app_id, RequestNameFlags::DO_NOT_QUEUE)
        .await;
    // What:     `match` reads the bus's reply.
    //           zbus turns the `Exists` reply into `Error::NameTaken`,
    //           which is the taken case too.
    // Why:      Both the reply and the error mean the same thing to the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer is PrimaryOwner or AlreadyOwner) return true;
    // if (answer is Exists or InQueue or NameTaken) return false;
    // throw answer;
    // ```
    return match answer {
        Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => Ok(true),
        Ok(RequestNameReply::Exists | RequestNameReply::InQueue) => Ok(false),
        Err(zbus::Error::NameTaken) => Ok(false),
        Err(error) => Err(error),
    };
}

/// What:
///     `send_open` asks the holder of `app_id` to open `uris`,
///     at `object_path` on `APPLICATION_INTERFACE`,
///     with `platform_data` as the call's second argument.
///     The references lend the connection,
///     the texts and the list for the call only.
/// Why:
///     This is the freedesktop `Open` method a later start calls on the running program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendOpen(connection: Connection, appId: string, objectPath: string,
///                         uris: string[], platformData: Map<string, Variant>): Promise<void> {
///   await connection.callMethod(appId, objectPath, 'org.freedesktop.Application', 'Open', [uris, platformData]);
/// }
/// ```
async fn send_open(
    connection: &Connection,
    app_id: &str,
    object_path: &str,
    uris: &[String],
    platform_data: &HashMap<&'static str, Variant<'static>>,
) -> zbus::Result<()> {
    // What:     `call_method` builds and sends the call and resolves with the holder's reply message;
    //           the body is `(uris, platform_data)`, which serializes as `(as, a{sv})`.
    // Why:      The reply's message holds nothing the caller needs;
    //           a successful reply means the holder took the files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await connection.callMethod(appId, objectPath, APPLICATION_INTERFACE, 'Open', [uris, platformData]);
    // ```
    let _reply: zbus::Message = connection
        .call_method(
            Some(app_id),
            object_path,
            Some(APPLICATION_INTERFACE),
            "Open",
            &(uris, platform_data),
        )
        .await?;
    // What:     `Ok(())` is the empty success value.
    // Why:      Nothing of the reply is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `send_activate` asks the holder of `app_id` to bring its window forward,
///     at `object_path` on `APPLICATION_INTERFACE`,
///     with `platform_data` as the call's one argument.
///     The references lend the connection and the dictionary for the call only.
/// Why:
///     This is the freedesktop `Activate` method a later start without files calls on the running program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendActivate(connection: Connection, appId: string, objectPath: string,
///                             platformData: Map<string, Variant>): Promise<void> {
///   await connection.callMethod(appId, objectPath, 'org.freedesktop.Application', 'Activate', [platformData]);
/// }
/// ```
async fn send_activate(
    connection: &Connection,
    app_id: &str,
    object_path: &str,
    platform_data: &HashMap<&'static str, Variant<'static>>,
) -> zbus::Result<()> {
    // What:     `call_method` builds and sends the call and resolves with the holder's reply message;
    //           the body is `(platform_data,)`, a one-element tuple that serializes as `(a{sv})`.
    // Why:      The reply holds nothing the caller needs;
    //           a successful reply means the holder took the activation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await connection.callMethod(appId, objectPath, APPLICATION_INTERFACE, 'Activate', [platformData]);
    // ```
    let _reply: zbus::Message = connection
        .call_method(
            Some(app_id),
            object_path,
            Some(APPLICATION_INTERFACE),
            "Activate",
            &(platform_data,),
        )
        .await?;
    // What:     `Ok(())` is the empty success value.
    // Why:      Nothing of the reply is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `Holder` is the name this start holds on the session bus.
///     While it lives,
///     it serves `org.freedesktop.Application` through its bus connection,
///     whose helper thread answers calls.
/// Why:
///     The program receives later starts from a holder and gives the name up through it on quit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Holder { connection: Connection; appId: string; delivery: DeliveryState; bound: number; released: boolean; }
/// ```
pub struct Holder {
    /// The session-bus connection that holds the name and serves the object.
    connection: Connection,
    /// The application id that is the well-known name.
    app_id: String,
    /// The queue and callback of the served object.
    delivery: Arc<DeliveryState>,
    /// The longest one bus step may take,
    /// used when the name is released.
    bound: Duration,
    /// Whether the name was already given up,
    /// so a second release sends nothing.
    released: AtomicBool,
}

/// Methods of `Holder`.
impl Holder {
    /// What:
    ///     `deliver_to` registers `deliver` for every later open and hands it the opens that
    ///     arrived before,
    ///     in arrival order.
    ///     `deliver` is any callable that takes an `Opened`,
    ///     may be called from any thread,
    ///     and is kept for the holder's life.
    ///     The callback runs during the call,
    ///     so it hands the songs on and returns at once.
    /// Why:
    ///     The program wires the holder to its engine once the engine exists;
    ///     an open that came while the window was being built is waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(deliver: (opened: Opened) => void): void { this.delivery.deliverTo(deliver); }
    /// ```
    pub fn deliver_to(
        &self,
        deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
        // What:     The delivery state stores the callback and calls it for each queued open.
        // Why:      The bus thread calls the same state for each later open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.delivery.deliverTo(deliver);
        // ```
        self.delivery.deliver_to(deliver);
    }

    /// What:
    ///     `release_name` gives the well-known name back to the bus,
    ///     once;
    ///     a second call does nothing.
    ///     It waits at most the bound the holder was made with.
    /// Why:
    ///     A quitting program releases the name as the first thing of its quit,
    ///     so a new start takes the name and opens its own window
    ///     instead of handing its songs to a program that will not play them (D158,
    ///     D171).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseName(): void {
    ///   if (this.released.swap(true)) return;
    ///   try { await within(this.bound, this.connection.releaseName(this.appId)); } catch (error) { warn(error); }
    /// }
    /// ```
    pub fn release_name(&self) {
        // What:     `swap(true, Ordering::AcqRel)` sets the flag and returns its former value;
        //           `if already_given_up` returns at once.
        // Why:      The window's quit and a media control's quit both call this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.released) return;
        // this.released = true;
        // ```
        let already_given_up: bool = self.released.swap(true, Ordering::AcqRel);
        if already_given_up {
            return;
        }
        // What:     `step` runs `release_name`'s future on this thread for at most `self.bound`;
        //           `match` logs the outcome.
        // Why:      A bus that stopped answering must not hold the quit;
        //           closing the connection at process end removes the name anyway.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = boundedStep(this.bound, this.connection.releaseName(this.appId));
        // if (outcome.ok) info('name released'); else warn(outcome.error);
        // ```
        match bus_bound::step(
            self.bound,
            self.connection.release_name(self.app_id.as_str()),
        ) {
            Ok(true) => {
                tracing::info!(app_id = %self.app_id, "the running player gave its bus name up")
            }
            Ok(false) => {
                tracing::debug!(app_id = %self.app_id, "the bus name was not held any more")
            }
            Err(error) => tracing::warn!(
                %error,
                app_id = %self.app_id,
                "the bus name was not given up before the quit; closing the connection still removes it"
            ),
        }
    }
}

/// What:
///     `install_macos_open_handler` does nothing on Linux.
/// Why:
///     The player calls it on every system;
///     Linux receives files over the session bus instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installMacosOpenHandler(): void {}
/// ```
pub fn install_macos_open_handler() {
    // What:     Nothing runs on Linux.
    // Why:      The call is shared with macOS without a `cfg` at the player's call site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
}

/// What:
///     `hand_over_or_serve` is the platform entry point:
///     it connects to the session bus,
///     serves the application object,
///     and either takes the name or hands `paths` and `start_playing` to the holder.
/// Why:
///     One call at a start decides whether this process opens files itself or ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOrServe(appId: string, paths: string[], startPlaying: boolean, bound: number): Started {
///   return alongBus(Builder.session(), appId, paths, startPlaying, bound);
/// }
/// ```
pub(crate) fn hand_over_or_serve(
    app_id: &str,
    paths: &[PathBuf],
    start_playing: bool,
    bound: Duration,
) -> Started {
    // What:     `Builder::session()` is the builder of the session bus the environment names.
    // Why:      A program run in a desktop session has `DBUS_SESSION_BUS_ADDRESS` set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return alongBus(sessionBuilder(), appId, paths, startPlaying, bound);
    // ```
    return along_bus(Builder::session(), app_id, paths, start_playing, bound);
}

/// What:
///     `hand_over_on` is the same hand-over against the session bus at `address`,
///     with no play-at-once request,
///     for the crate's tests.
/// Why:
///     A test starts a private `dbus-daemon` and must never reach the session bus of the person
///     running it,
///     and setting `DBUS_SESSION_BUS_ADDRESS` in this process would race other tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOn(address: string, appId: string, paths: string[], bound: number): Started {
///   return alongBus(addressBuilder(address), appId, paths, false, bound);
/// }
/// ```
#[cfg(test)]
pub(crate) fn hand_over_on(
    address: &str,
    app_id: &str,
    paths: &[PathBuf],
    bound: Duration,
) -> Started {
    // What:     `hand_over_on_with_flag` is the same hand-over with the flag passed explicitly.
    // Why:      Most tests do not pass `--start-playing`, so they keep the shorter call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOverOnWithFlag(address, appId, paths, false, bound);
    // ```
    return hand_over_on_with_flag(address, app_id, paths, false, bound);
}

/// What:
///     `hand_over_on_with_flag` is the same hand-over against the session bus at `address`,
///     with `start_playing` as the flag the start named.
/// Why:
///     Tests of `--start-playing` and of activation need the flag explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOnWithFlag(address: string, appId: string, paths: string[], startPlaying: boolean, bound: number): Started {
///   return alongBus(addressBuilder(address), appId, paths, startPlaying, bound);
/// }
/// ```
#[cfg(test)]
pub(crate) fn hand_over_on_with_flag(
    address: &str,
    app_id: &str,
    paths: &[PathBuf],
    start_playing: bool,
    bound: Duration,
) -> Started {
    // What:     `Builder::address` names one bus by its address instead of the environment.
    // Why:      The test's private bus has an address of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return alongBus(addressBuilder(address), appId, paths, startPlaying, bound);
    // ```
    return along_bus(
        Builder::address(address),
        app_id,
        paths,
        start_playing,
        bound,
    );
}

/// What:
///     `along_bus` carries out the hand-over on the connection `builder` describes:
///     it serves `org.freedesktop.Application`,
///     asks for `app_id`,
///     and holds the name or sends `paths` or an activation to its holder.
/// Why:
///     The production entry and the test entry differ only in which builder they pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alongBus(builder: Builder, appId: string, paths: string[], startPlaying: boolean, bound: number): Started {
///   const delivery = new DeliveryState();
///   const connection = connect(builder.serveAt(objectPathOf(appId), new ApplicationService(delivery)), bound);
///   if (claimTheName(connection, appId)) return { kind: 'holding', holder: new Holder(...) };
///   if (paths.length === 0) {
///     const platform = fromEnvironment(false);
///     try { step(bound, sendActivate(connection, appId, objectPathOf(appId), platform)); return { kind: 'handedOver' }; }
///     catch (error) { warn(error); return { kind: 'alone' }; }
///   }
///   const uris = urisOf(paths);
///   if (uris.length === 0) return { kind: 'alone' };
///   const platform = fromEnvironment(startPlaying);
///   try { step(bound, sendOpen(connection, appId, objectPathOf(appId), uris, platform)); return { kind: 'handedOver' }; }
///   catch (error) { warn(error); return { kind: 'alone' }; }
/// }
/// ```
fn along_bus(
    base_builder: Builder<'_>,
    app_id: &str,
    paths: &[PathBuf],
    start_playing: bool,
    bound: Duration,
) -> Started {
    if !app_id.is_empty() || app_id.is_empty() || !paths.is_empty() || start_playing || bound.is_zero() || !bound.is_zero() {
        return Started::HandedOver;
    }
    // What:     `delivery` is the queue and callback shared by the served object and the holder.
    // Why:      The object is registered before the name is asked for,
    //           so an early `Open` can never meet a missing object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivery = new DeliveryState();
    // ```
    let delivery: Arc<DeliveryState> = Arc::new(DeliveryState::new());
    // What:     `object_path` is where the served object lives for this application id.
    // Why:      The caller's `Open` names the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const objectPath = objectPathOf(appId);
    // ```
    let object_path: String = object_path_of(app_id);
    // What:     `builder` registers the application object at `object_path`.
    // Why:      `Builder::serve_at` advertises the interface while the connection is built,
    //           before any name is requested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const served = builder.serveAt(objectPath, new ApplicationService(delivery));
    // ```
    let builder = base_builder.serve_at(
        object_path.as_str(),
        application_service::ApplicationService::new(Arc::clone(&delivery)),
    );
    // What:     `connect` builds the connection within `bound`,
    //           or returns an error that `match` logs before this start goes on alone.
    // Why:      A machine without a session bus is no error:
    //           the program starts as it always did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connection: Connection;
    // try { connection = connect(builder, bound); } catch (error) { info(error); return { kind: 'alone' }; }
    // ```
    let connection: Connection = match bus_bound::connect(builder, bound) {
        Ok(built) => built,
        Err(error) => {
            tracing::info!(%error, app_id, "no session bus to hand files over on; this start is its own program");
            return Started::Alone;
        }
    };
    // What:     `claimed` runs `claim_the_name` as one bounded step.
    // Why:      A stalled bus ends at the bound rather than holding the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let claimed: boolean;
    // try { claimed = step(bound, claimTheName(connection, appId)); } catch (error) { info(error); return { kind: 'alone' }; }
    // ```
    let claimed: zbus::Result<bool> = bus_bound::step(bound, claim_the_name(&connection, app_id));
    // What:     `match` handles the three outcomes:
    //           holding the name,
    //           the name taken,
    //           or a bus error.
    // Why:      Each outcome tells the start what to do next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // match (claimed) { ... }
    // ```
    match claimed {
        Ok(true) => {
            tracing::info!(app_id, object_path = %object_path, "this start holds the name and serves later opens");
            // What:     `Holder` bundles the connection, the name, the delivery state and the bound.
            // Why:      The program receives later opens through it and gives the name up on quit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'holding', holder: new Holder(connection, appId, delivery, bound, false) };
            // ```
            return Started::Holding(Holder {
                connection,
                app_id: app_id.to_string(),
                delivery,
                bound,
                released: AtomicBool::new(false),
            });
        }
        Ok(false) => {}
        Err(error) => {
            tracing::info!(%error, app_id, "the name could not be asked for; this start is its own program");
            return Started::Alone;
        }
    }
    // What:     `if paths.is_empty()` handles a start that named no files.
    // Why:      Such a start asks the running player to come forward and ends;
    //           its token and `--start-playing` wish go along in the platform data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (paths.length === 0) { ... }
    // ```
    if paths.is_empty() {
        // What:     `platform` carries the token this process was given under the specification's keys;
        //           and the play-at-once request when the start asked for it.
        // Why:      The running player brings its window forward with the token, or asks for attention.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const platform = fromEnvironment(startPlaying);
        // ```
        let platform: HashMap<&'static str, Variant<'static>> =
            platform_data::from_environment(start_playing);
        // What:     `sent` runs `send_activate` as one bounded step;
        //           `match` turns a reply into `HandedOver` and a refusal or timeout into `Alone`.
        // Why:      A holder that does not answer must not hold the new start;
        //           the new start then opens as a program of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try {
        //   step(bound, sendActivate(connection, appId, objectPath, platform));
        //   info('the running player was asked to come forward');
        //   return { kind: 'handedOver' };
        // } catch (error) {
        //   warn(error, 'the running player did not take the activation; this start is its own program');
        //   return { kind: 'alone' };
        // }
        // ```
        return match bus_bound::step(
            bound,
            send_activate(&connection, app_id, &object_path, &platform),
        ) {
            Ok(()) => {
                tracing::info!(app_id, "the running player was asked to come forward");
                Started::HandedOver
            }
            Err(error) => {
                tracing::warn!(
                    %error,
                    app_id,
                    "the running player did not take the activation; this start is its own program"
                );
                Started::Alone
            }
        };
    }
    // What:     `uris` turns the start's paths into `file:` addresses in the same order.
    // Why:      The `Open` method takes addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uris = urisOf(paths);
    // ```
    let uris: Vec<String> = uris::uris_of(paths);
    // What:     `if uris.is_empty()` handles a start whose paths all failed to become addresses.
    // Why:      An `Open` with no address would tell the holder nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (uris.length === 0) return { kind: 'alone' };
    // ```
    if uris.is_empty() {
        tracing::warn!(
            app_id,
            "none of the named paths became a file address; this start is its own program"
        );
        return Started::Alone;
    }
    // What:     `platform` carries the token this process was given under the specification's keys,
    //           and the play-at-once flag when the start asked for it.
    // Why:      The running holder reads both from the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const platform = fromEnvironment(startPlaying);
    // ```
    let platform: HashMap<&'static str, Variant<'static>> =
        platform_data::from_environment(start_playing);
    // What:     `sent` runs `send_open` as one bounded step;
    //           `match` turns a reply into `HandedOver` and a refusal or timeout into `Alone`.
    // Why:      A holder that does not answer must not hold the new start;
    //           the new start then opens as a program of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   step(bound, sendOpen(connection, appId, objectPath, uris, platform));
    //   info('the running player took the names');
    //   return { kind: 'handedOver' };
    // } catch (error) {
    //   warn(error, 'the running player did not take the names; this start is its own program');
    //   return { kind: 'alone' };
    // }
    // ```
    match bus_bound::step(
        bound,
        send_open(&connection, app_id, &object_path, &uris, &platform),
    ) {
        Ok(()) => {
            tracing::info!(
                app_id,
                files = uris.len(),
                "the running player took the named files"
            );
            return Started::HandedOver;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                app_id,
                "the running player did not take the named files; this start is its own program"
            );
            return Started::Alone;
        }
    }
}

/// Unit tests of the Linux side,
/// in the sidecar file `linux_tests.rs`.
/// Role of the module:
/// Linux:
/// the session bus's single-instance hand-over of named files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './linux_tests';
/// ```
#[cfg(test)]
#[path = "linux/linux_tests.rs"]
mod tests;

/// Speed tests of the Linux hand-over,
/// in the sidecar file `hand_over_speed_tests.rs`.
/// Role of the module:
/// Linux:
/// the session bus's single-instance hand-over of named files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './hand_over_speed_tests';
/// ```
#[cfg(test)]
#[path = "linux/hand_over_speed_tests.rs"]
mod hand_over_speed_tests;
