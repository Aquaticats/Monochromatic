//! Telling a sound output that was pulled out from one that was moved,
//! restarted or only changed.
//!
//! Nothing here talks to a sound system or reads the clock:
//! the player hands in what the system said and when.
//! An object of the system is a number (a PipeWire id),
//! and the program that plays is one of them.

/// Import the two keyed collections of the standard library.
/// What:
///     `HashMap` is a key-to-value table,
/// the sibling of `BTreeMap` (the same,
/// kept sorted).
/// Why:
///     Sinks,
/// links and routes are looked up by number,
/// and no order is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<number, Sink>()`.
/// ```
use std::collections::HashMap;
/// Import the set of the standard library.
/// What:
///     `HashSet` is a collection of distinct values,
/// the sibling of `Vec` (a list,
/// with repeats).
/// Why:
///     Whether a device is still there is one look-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<number>()`.
/// ```
use std::collections::HashSet;
/// Import the length of a stretch of time.
/// What:
///     `Duration` is a length of time;
/// its sibling `Instant` is a point in time.
/// Why:
///     The wait before a verdict is a length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
/// Import the point in time.
/// What:
///     `Instant` reads a clock that never runs backwards;
/// its sibling `SystemTime` is the wall clock.
/// Why:
///     The caller says when each thing happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant;

/// How long the system is given to finish what it began before a verdict is given.
/// The sound is silent meanwhile,
/// so this delays only the pause shown.
/// WirePlumber 0.5 takes its sinks and then itself away within this when it is stopped,
/// which the player's test against a private server holds it to.
pub const SETTLE_BEFORE_VERDICT: Duration = Duration::from_millis(500);

/// What:
///     An `enum` is a value that is exactly one of the named variants,
///     here what a sound system says about a route (a port:
///     speakers,
///     headphones,
///     HDMI).
///     `derive` writes copying,
///     comparing and printing for it.
/// Why:
///     Only `No` means nothing is plugged in;
///     `Unknown` is what built-in speakers report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plugged = 'yes' | 'no' | 'unknown';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plugged {
    /// Something is plugged in.
    Yes,
    /// Nothing is.
    No,
    /// The system cannot tell.
    Unknown,
}

/// What came of a doubt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The output that was playing was pulled out:
    /// pause.
    PulledOut,
    /// It was moved,
    /// restarted or only changed:
    /// go on.
    StillThere,
}

/// What:
///     `Option<u32>` is "a number or nothing",
///     TS's `number | undefined`.
/// Why:
///     A sink made by a program has no device and no place on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sink = { device?: number; cardDevice?: number };
/// ```
#[derive(Clone, Copy, Debug, Default)]
struct Sink {
    /// The device (sound card,
    /// Bluetooth headset) it belongs to.
    device: Option<u32>,
    /// Which of the device's places it is;
    /// a route names this number.
    card_device: Option<u32>,
}

/// One route of one device,
/// as last listed.
#[derive(Clone, Copy, Debug)]
struct Route {
    /// Whether something is plugged in.
    plugged: Plugged,
    /// When it last became plugged in,
    /// if that was seen.
    since_plugged: Option<Instant>,
}

/// An open question:
/// the output may be gone.
#[derive(Debug)]
struct Doubt {
    /// When it arose.
    since: Instant,
    /// The device of the sink that played.
    device: Option<u32>,
    /// Whether the sink itself is gone,
    /// not only its route.
    sink_gone: bool,
    /// The route that was in use.
    route: Option<String>,
    /// The session manager there was when it arose.
    session: Option<u32>,
}

/// What:
///     `struct` is a record with named fields;
///     `Default` builds an empty one.
///     `(u32, String)` is a pair used as a key:
///     the device and the route's name.
/// Why:
///     Everything a verdict needs,
///     kept as the system reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OutputWatch {}
/// ```
#[derive(Debug, Default)]
pub struct OutputWatch {
    /// The sinks there are.
    sinks: HashMap<u32, Sink>,
    /// The devices there are.
    devices: HashSet<u32>,
    /// Links by their own number:
    /// from which node into which.
    links: HashMap<u32, (u32, u32)>,
    /// The program's own stream.
    own_node: Option<u32>,
    /// The sink the stream was last linked into.
    playing_on: Option<u32>,
    /// The session manager,
    /// the program that links streams,
    /// by the number of something only it makes.
    session: Option<u32>,
    /// Every route listed,
    /// by device and name.
    routes: HashMap<(u32, String), Route>,
    /// The route in use,
    /// by device and place.
    in_use: HashMap<(u32, u32), String>,
    /// The open question,
    /// if any.
    doubt: Option<Doubt>,
}

/// What:
///     `impl` holds the methods of the struct;
///     `&mut self` is "this object,
///     to change".
/// Why:
///     Each method takes one thing the sound system says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of class OutputWatch
/// ```
impl OutputWatch {
    /// A sink is there,
    /// or more is known about it now.
    pub fn sink_is(
        &mut self,
        sink: u32,
        device: Option<u32>,
        card_device: Option<u32>,
    ) {
        // What:     `entry(...).or_default()` gives the value under the key, putting an empty one there first.
        //           `.or(...)` keeps the newer value unless it is nothing.
        // Why:      The number on the device arrives later than the sink itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = sinks.get(sink) ?? {}; known.device = device ?? known.device;
        // ```
        let known = self.sinks.entry(sink).or_default();
        known.device = device.or(known.device);
        known.card_device = card_device.or(known.card_device);
    }

    /// A device is there.
    pub fn device_is(
        &mut self,
        device: u32,
    ) {
        // Note the device.
        self.devices.insert(device);
    }

    /// A session manager is there.
    pub fn session_is(
        &mut self,
        mark: u32,
    ) {
        // What:     `Some(mark)` is the "there is one" form of `Option`.
        // Why:      Its number tells a new one from the one there was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.session = mark;
        // ```
        self.session = Some(mark);
    }

    /// The program's own stream has this number;
    /// a new stream has a new one.
    pub fn own_node_is(
        &mut self,
        node: u32,
    ) {
        // The new number.
        self.own_node = Some(node);
        // A link may have been announced before the number was known.
        self.follow_links();
    }

    /// A link from one node into another is there.
    pub fn linked(
        &mut self,
        link: u32,
        from: u32,
        into: u32,
    ) {
        // Note the link, then see whether it is the stream's.
        self.links.insert(link, (from, into));
        self.follow_links();
    }

    /// Remember into which sink the stream plays.
    /// A link that goes away changes nothing here:
    /// the sink it led into is still the one that played.
    fn follow_links(&mut self) {
        // What:     `for (from, into) in self.links.values()` walks the table's values and takes each pair apart.
        //           `Some(*from)` is the number as "there is one", to compare with the maybe-missing own number.
        // Why:      Only the stream's own link counts; with none, the last sink stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [from, into] of links.values()) if (from === ownNode) this.playingOn = into;
        // ```
        for (from, into) in self.links.values() {
            if Some(*from) == self.own_node {
                self.playing_on = Some(*into);
            }
        }
    }

    /// A device says which route one of its places uses.
    pub fn route_in_use(
        &mut self,
        device: u32,
        card_device: u32,
        name: &str,
    ) {
        // What:     `&(device, name.to_string())` lends a pair built for the look-up;
        //           `.to_string()` copies the borrowed text into an owned `String`.
        // Why:      A route with nothing plugged in is not the one that played.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (routes.get(key)?.plugged !== 'no') inUse.set(place, name);
        // ```
        if self.plugged(&(device, name.to_string())) != Some(Plugged::No) {
            self.in_use.insert((device, card_device), name.to_string());
        }
    }

    /// A device lists a route and whether something is plugged into it.
    pub fn route_listed(
        &mut self,
        device: u32,
        name: &str,
        plugged: Plugged,
        now: Instant,
    ) {
        // The key of this route.
        let key = (device, name.to_string());
        // What:     `.get(&key).copied()` looks it up and takes a copy, or nothing.
        // Why:      What it said before decides what this means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = routes.get(key);
        // ```
        let before = self.routes.get(&key).copied();
        // What:     `match` picks a branch by the shape of the value; `_` is every other one.
        // Why:      Only a change to plugged in counts, not the first listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sincePlugged = before && before.plugged !== 'yes' && plugged === 'yes' ? now : before?.sincePlugged;
        // ```
        let since_plugged = match before {
            Some(old) if old.plugged != Plugged::Yes && plugged == Plugged::Yes => Some(now),
            Some(old) => old.since_plugged,
            None => None,
        };
        self.routes.insert(
            key,
            Route {
                plugged,
                since_plugged,
            },
        );
        // Something was just plugged into the same device: the route that emptied was left, not pulled.
        if since_plugged == Some(now)
            && let Some(doubt) = self.doubt.as_ref()
            && !doubt.sink_gone
            && doubt.device == Some(device)
        {
            self.doubt = None;
            return;
        }
        // The route that was in use has just emptied.
        let emptied =
            plugged == Plugged::No && matches!(before, Some(old) if old.plugged != Plugged::No);
        // What:     `let Some(x) = .. else { return; };` leaves at once when there is no value.
        // Why:      With no sink that played, there is nothing to lose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sink = sinks.get(playingOn); if (!sink) return;
        // ```
        let Some(sink) = self.played_sink() else {
            return;
        };
        if !emptied || sink.device != Some(device) || self.route_of(sink).as_deref() != Some(name) {
            return;
        }
        // Plugged into another route a moment ago, so this one emptied because it was left.
        if !self.plugged_elsewhere(device, name, now) {
            self.open_doubt(sink, false, now);
        }
    }

    /// Whether another route of the device was plugged into a moment ago.
    fn plugged_elsewhere(
        &self,
        device: u32,
        name: &str,
        now: Instant,
    ) -> bool {
        // What:     `for ((of, other), route) in &self.routes` walks every route and takes the key pair apart.
        // Why:      A plug seen elsewhere on the device explains what happens to this route.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [[of, other], route] of routes) if (...) return true;
        // ```
        for ((of, other), route) in &self.routes {
            if *of == device
                && other != name
                && let Some(at) = route.since_plugged
                && now.duration_since(at) < SETTLE_BEFORE_VERDICT
            {
                return true;
            }
        }
        return false;
    }

    /// Whether a route has something plugged in,
    /// when it was listed.
    fn plugged(
        &self,
        route: &(u32, String),
    ) -> Option<Plugged> {
        // What:     `?` leaves with "nothing" when the route was never listed.
        // Why:      Several questions ask only this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return routes.get(route)?.plugged;
        // ```
        return Some(self.routes.get(route)?.plugged);
    }

    /// The sink that played,
    /// when it is still known.
    fn played_sink(&self) -> Option<Sink> {
        // `?` as in `plugged`; `.copied()` takes a copy out of the table.
        return self.sinks.get(&self.playing_on?).copied();
    }

    /// Whether a sink went only because something else was just plugged into its device,
    /// so the system turns the device to it while the old route still has its plug.
    fn turned_to_a_new_plug(
        &self,
        sink: Sink,
        now: Instant,
    ) -> bool {
        // A sink with no device or no route is never that case.
        let Some((device, name)) = sink.device.zip(self.route_of(sink)) else {
            return false;
        };
        // The old route must still have its plug.
        let still_there = self.plugged(&(device, name.clone())) != Some(Plugged::No);
        return still_there && self.plugged_elsewhere(device, &name, now);
    }

    /// The route the sink's place uses.
    fn route_of(
        &self,
        sink: Sink,
    ) -> Option<String> {
        // What:     `?` leaves the function with "nothing" when the value is missing.
        //           `.cloned()` copies the text out of the table.
        // Why:      A sink with no device has no route.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return inUse.get([sink.device, sink.cardDevice]);
        // ```
        return self.in_use.get(&(sink.device?, sink.card_device?)).cloned();
    }

    /// Start the question,
    /// or add to the one open.
    fn open_doubt(
        &mut self,
        sink: Sink,
        sink_gone: bool,
        now: Instant,
    ) {
        // What:     `as_mut()` borrows the value inside the `Option` to change it.
        // Why:      A sink that goes after its route emptied is the same event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.doubt) { this.doubt.sinkGone ||= sinkGone; return; }
        // ```
        if let Some(open) = self.doubt.as_mut() {
            open.sink_gone = open.sink_gone || sink_gone;
            return;
        }
        self.doubt = Some(Doubt {
            since: now,
            device: sink.device,
            sink_gone,
            route: self.route_of(sink),
            session: self.session,
        });
    }

    /// The object with this number is gone,
    /// whatever it was.
    pub fn removed(
        &mut self,
        id: u32,
        now: Instant,
    ) {
        // Forget it as a link and as a device.
        self.links.remove(&id);
        self.devices.remove(&id);
        if self.session == Some(id) {
            self.session = None;
        }
        // What:     `.remove(&id)` takes the value out and hands it back, or nothing.
        // Why:      Losing the sink that played is the question to answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sink = sinks.get(id); sinks.delete(id);
        // ```
        if let Some(sink) = self.sinks.remove(&id)
            && self.playing_on == Some(id)
            && !self.turned_to_a_new_plug(sink, now)
        {
            self.open_doubt(sink, true, now);
        }
    }

    /// Whether a question is open:
    /// the player keeps silent until it is answered.
    #[must_use]
    pub fn in_doubt(&self) -> bool {
        // Whether there is one.
        return self.doubt.is_some();
    }

    /// Drops an open question about the sink that played,
    /// because the stream plays to a sink again.
    pub fn forget_doubt(&mut self) {
        self.doubt = None;
    }

    /// The answer,
    /// once the system had its time;
    /// given once.
    pub fn verdict(
        &mut self,
        now: Instant,
    ) -> Option<Verdict> {
        // No question, or too early.
        let waited = matches!(&self.doubt, Some(doubt) if now.duration_since(doubt.since) >= SETTLE_BEFORE_VERDICT);
        if !waited {
            // What:     `None` is the "nothing" form of `Option`.
            // Why:      There is no answer yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // `take()` moves the question out and leaves nothing behind; `?` as in `route_of`.
        let doubt = self.doubt.take()?;
        // The session manager that was there went too: the sound system stopped or restarted.
        if self.session.is_none() || self.session != doubt.session {
            return Some(Verdict::StillThere);
        }
        // Whether the route that played now lists nothing plugged in.
        let route_empty = match (doubt.device, doubt.route) {
            (Some(device), Some(route)) => self.plugged(&(device, route)) == Some(Plugged::No),
            _ => false,
        };
        // A sink whose device is gone with it, or that never had one, is gone for good.
        let device_stays = matches!(doubt.device, Some(device) if self.devices.contains(&device));
        let device_gone = doubt.sink_gone && !device_stays;
        if route_empty || device_gone {
            return Some(Verdict::PulledOut);
        }
        return Some(Verdict::StillThere);
    }
}

/// What:
///     `#[cfg(test)]` compiles the module only for tests;
///     `#[path]` names its file.
/// Why:
///     The tests sit beside the code and can read its private parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a sibling file pull_out.test.ts
/// ```
#[cfg(test)]
#[path = "pull_out_tests.rs"]
mod tests;
