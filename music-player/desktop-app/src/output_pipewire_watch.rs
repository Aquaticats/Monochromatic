//! Listening to what PipeWire says about sinks,
//! links,
//! routes and the session manager,
//! and telling `OutputWatch` of `sound-output-recovery`,
//! which decides whether the output was pulled out.
//!
//! Everything here runs on PipeWire's loop thread,
//! on the connection the stream uses.
//! A connection hands over its messages in order,
//! so the loss of a sink is heard before the stream is linked to another one:
//! the silence begins before anything can reach the speakers.

/// Import the reference-counted cell.
/// What:
///     `RefCell` lets a value shared by several callbacks be changed;
/// `Mutex` is its cross-thread sibling.
/// Why:
///     Both registry callbacks fill one table of bound objects,
/// on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be changed.
/// ```
use std::cell::RefCell;
/// Import the keyed table.
/// What:
///     `HashMap` is a key-to-value table,
/// the sibling of `BTreeMap` (kept sorted).
/// Why:
///     Bound objects are dropped by their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::HashMap;
/// Import the shared owner for one thread.
/// What:
///     `Rc` is one value with several owners on one thread;
/// `Arc` is its cross-thread sibling.
/// Why:
///     The table outlives this function inside the callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: references are shared.
/// ```
use std::rc::Rc;
/// Import the shared owner across threads.
/// What:
///     `Arc` is `Rc` with a count that threads may change.
/// Why:
///     The engine thread asks for the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::sync::Arc;
/// Import the lock.
/// What:
///     `Mutex` owns a value and lets one thread at a time at it.
/// Why:
///     The loop thread tells and the engine thread asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: one thread.
/// ```
use std::sync::Mutex;
/// Import the locked value.
/// What:
///     `MutexGuard` is what locking a `Mutex` hands out.
/// Why:
///     The method that locks names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: one thread.
/// ```
use std::sync::MutexGuard;
/// Import the flag both threads read.
/// What:
///     `AtomicBool` is a boolean that threads may read and write without a lock.
/// Why:
///     The realtime callback must never wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics on a SharedArrayBuffer
/// ```
use std::sync::atomic::AtomicBool;
/// Import how strictly a write is ordered against reads.
/// What:
///     `Ordering` names that strictness.
/// Why:
///     Every write of the flag says it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Atomics` is always the strictest.
/// ```
use std::sync::atomic::Ordering;
/// Import the point in time.
/// What:
///     `Instant` reads a clock that never runs backwards.
/// Why:
///     The watch is told when each thing happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant;

/// Import the PipeWire bindings.
/// What:
///     `pipewire` is the Rust binding of libpipewire,
/// renamed `pw`.
/// Why:
///     The registry,
/// nodes,
/// devices and links are its types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pw from 'pipewire';
/// ```
use pipewire as pw;
/// Import the connection.
/// What:
///     `CoreRc` is a counted handle of the connection to the server.
/// Why:
///     The registry is asked of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Core } from 'pipewire';
/// ```
use pw::core::CoreRc;
/// Import the names of parameters.
/// What:
///     `ParamType` says which list of a device is meant.
/// Why:
///     The listed routes and the ones in use are asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum ParamType { EnumRoute, Route }
/// ```
use pw::spa::param::ParamType;
/// Import the decoded value.
/// What:
///     `Value` is one of:
/// number,
/// text,
/// object and so on.
/// Why:
///     The route's fields are taken out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = number | string | object;
/// ```
use pw::spa::pod::Value;
/// Import the reader of PipeWire's binary values.
/// What:
///     A "pod" is PipeWire's binary form of a value;
/// `Value` is it decoded.
/// Why:
///     A route arrives as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Like `JSON.parse` of a binary format.
/// ```
use pw::spa::pod::deserialize::PodDeserializer;
/// Import the kinds of objects.
/// What:
///     `ObjectType` names what a registry object is.
/// Why:
///     Each kind is heard differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectType } from 'pipewire';
/// ```
use pw::types::ObjectType;

/// Import the decision and its input.
/// What:
///     `OutputWatch` is the shared record of `sound-output-recovery`.
/// Why:
///     Which loss is a pull-out is decided there,
/// for any player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OutputWatch } from '../sound-output-recovery';
/// ```
use sound_output_recovery::OutputWatch;
/// Import what a route says about its plug.
/// What:
///     `Plugged` is yes,
/// no or unknown.
/// Why:
///     PipeWire's number is turned into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plugged } from '../sound-output-recovery';
/// ```
use sound_output_recovery::Plugged;
/// Import the answer.
/// What:
///     `Verdict` is pulled out or still there.
/// Why:
///     Only the first pauses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Verdict } from '../sound-output-recovery';
/// ```
use sound_output_recovery::Verdict;

/// What:
///     A record of the watch behind a lock,
///     and a flag that copies `in_doubt`.
/// Why:
///     The realtime callback reads the flag and never takes the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Watched = { watch: OutputWatch; held: boolean };
/// ```
#[derive(Default)]
pub(super) struct Watched {
    /// What was heard.
    watch: Mutex<OutputWatch>,
    /// Silent while raised.
    pub(super) held: AtomicBool,
}

/// The methods of the shared record.
impl Watched {
    /// What:
    ///     `MutexGuard` is the watch while it is locked;
    ///     the lock ends where the guard is dropped.
    ///     The `match` takes the value also after a thread died holding it (`poisoned`).
    /// Why:
    ///     Every telling and asking goes through this lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No equivalent: one thread.
    /// ```
    pub(super) fn lock(&self) -> MutexGuard<'_, OutputWatch> {
        return match self.watch.lock() {
            Ok(watch) => watch,
            Err(poisoned) => poisoned.into_inner(),
        };
    }

    /// Copy `in_doubt` into the flag;
    /// every telling ends with this.
    pub(super) fn note(
        &self,
        watch: &OutputWatch,
    ) {
        self.held.store(watch.in_doubt(), Ordering::Release);
    }

    /// Whether the output was just found to be pulled out.
    /// The flag `playing` is lowered before the silence ends,
    /// so nothing sounds in between.
    pub(super) fn take_pulled_out(
        &self,
        playing: &AtomicBool,
    ) -> bool {
        let mut watch = self.lock();
        // What:     `let Some(..) = .. else { return false; };` leaves when there is no answer yet.
        // Why:      Nothing changes until there is one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const verdict = watch.verdict(now); if (!verdict) return false;
        // ```
        let Some(verdict) = watch.verdict(Instant::now()) else {
            return false;
        };
        let pulled = verdict == Verdict::PulledOut;
        if pulled {
            playing.store(false, Ordering::Release);
        }
        self.held.store(watch.in_doubt(), Ordering::Release);
        tracing::info!(?verdict, "what became of the sound output");
        return pulled;
    }
}

/// An object bound to hear more of it:
/// dropping it stops the hearing.
/// The listener stands first,
/// so it is dropped before what it listens to.
enum Bound {
    /// A sink.
    Sink {
        /// Hears the object;
        /// dropped first.
        _listener: pw::node::NodeListener,
        /// The bound object itself.
        _node: pw::node::Node,
    },
    /// A device.
    Device {
        /// Hears the object;
        /// dropped first.
        _listener: pw::device::DeviceListener,
        /// The bound object itself.
        _device: Rc<pw::device::Device>,
    },
}

/// Read a number out of a property list.
fn number(
    props: &pw::spa::utils::dict::DictRef,
    key: &str,
) -> Option<u32> {
    // What:     `?` leaves with "nothing" when the key is missing; `parse().ok()` turns text into a number or nothing.
    // Why:      Properties are all text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(props.get(key)) || undefined;
    // ```
    return props.get(key)?.parse().ok();
}

/// Tell the watch what one route parameter of a device says.
fn hear_route(
    watched: &Watched,
    device: u32,
    kind: ParamType,
    bytes: &[u8],
) {
    // What:     `let Ok((_rest, Value::Object(object))) = .. else` accepts only a value that decodes to an object.
    //           `Ok` is the success form of `Result`, the sibling of `Err`.
    // Why:      Anything else is no route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = decode(bytes); if (typeof object !== 'object') return;
    // ```
    let Ok((_rest, Value::Object(object))) = PodDeserializer::deserialize_any_from(bytes) else {
        return;
    };
    // The fields of the route, filled from its properties.
    let mut name: Option<String> = None;
    let mut place: Option<u32> = None;
    let mut plugged = Plugged::Unknown;
    let mut is_output = false;
    for property in object.properties {
        // What:     `match` on a pair of the key and the decoded value; `Value::Id(id)` is a named number,
        //           `.0` its number. `u32::try_from(..).ok()` is a checked conversion from signed.
        // Why:      Each field has its own key and kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (property.key) { case NAME: name = property.value; }
        // ```
        match (property.key, property.value) {
            (pw::spa::sys::SPA_PARAM_ROUTE_name, Value::String(text)) => name = Some(text),
            (pw::spa::sys::SPA_PARAM_ROUTE_device, Value::Int(value)) => {
                place = u32::try_from(value).ok()
            }
            (pw::spa::sys::SPA_PARAM_ROUTE_direction, Value::Id(id)) => {
                is_output = id.0 == pw::spa::sys::SPA_DIRECTION_OUTPUT
            }
            (pw::spa::sys::SPA_PARAM_ROUTE_available, Value::Id(id)) => {
                if id.0 == pw::spa::sys::SPA_PARAM_AVAILABILITY_no {
                    plugged = Plugged::No;
                } else if id.0 == pw::spa::sys::SPA_PARAM_AVAILABILITY_yes {
                    plugged = Plugged::Yes;
                }
            }
            _ => {}
        }
    }
    // Only routes that play, and only named ones.
    let Some(route) = name else {
        return;
    };
    if !is_output {
        return;
    }
    tracing::debug!(device, ?kind, route, ?plugged, "a sound route");
    let mut watch = watched.lock();
    if kind == ParamType::EnumRoute {
        watch.route_listed(device, &route, plugged, Instant::now());
    } else if let Some(card_device) = place {
        watch.route_in_use(device, card_device, &route);
    }
    watched.note(&watch);
}

/// What:
///     `fn listen(...) -> Result<pw::registry::Listener, pw::Error>` returns the registration or the error.
///     Dropping the registration ends the listening.
/// Why:
///     The output keeps it as long as its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listen(core: Core, watched: Watched): Listener
/// ```
pub(super) fn listen(
    core: &CoreRc,
    watched: &Arc<Watched>,
) -> Result<(pw::registry::Listener, pw::registry::RegistryRc), pw::Error> {
    // What:     `core.get_registry_rc()?` asks for the registry; `?` hands an error to the caller.
    // Why:      The registry announces every object and its going.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registry = core.getRegistry();
    // ```
    let registry = core.get_registry_rc()?;
    // What:     `Rc::new(RefCell::new(HashMap::new()))` is an empty table that several callbacks may own and change.
    // Why:      One callback fills it, the other empties it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = new Map<number, Bound>();
    // ```
    let bound: Rc<RefCell<HashMap<u32, Bound>>> = Rc::new(RefCell::new(HashMap::new()));
    // A second handle to the same table, for the removals.
    let dropped = Rc::clone(&bound);
    // What:     `downgrade()` makes a handle that does not keep the registry alive.
    // Why:      The registry owns the callback; a strong handle inside it would never be freed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const weak = new WeakRef(registry);
    // ```
    let weak = registry.downgrade();
    let heard = Arc::clone(watched);
    let gone = Arc::clone(watched);
    // What:     `move |global| ...` is an arrow function that takes ownership of what it uses.
    // Why:      The callbacks outlive this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // registry.on('global', (global) => {}); registry.on('globalRemove', (id) => {});
    // ```
    let listener = registry
        .add_listener_local()
        .global(move |global| {
            let (Some(props), Some(owner)) = (global.props, weak.upgrade()) else {
                return;
            };
            let id = global.id;
            match global.type_ {
                ObjectType::Link => {
                    if let (Some(from), Some(into)) = (number(props, "link.output.node"), number(props, "link.input.node")) {
                        let mut watch = heard.lock();
                        watch.linked(id, from, into);
                        heard.note(&watch);
                    }
                }
                // The session manager makes the metadata of the defaults.
                ObjectType::Metadata if props.get("metadata.name") == Some("default") => {
                    let mut watch = heard.lock();
                    watch.session_is(id);
                    heard.note(&watch);
                }
                ObjectType::Node if matches!(props.get("media.class"), Some(class) if class.starts_with("Audio/Sink") || class.starts_with("Audio/Duplex")) => {
                    let device = number(props, "device.id");
                    let mut watch = heard.lock();
                    watch.sink_is(id, device, None);
                    heard.note(&watch);
                    drop(watch);
                    // Which of its device's places a sink is, only the object itself says.
                    let Ok(node) = owner.bind::<pw::node::Node, _>(global) else {
                        return;
                    };
                    let told = Arc::clone(&heard);
                    let listener = node
                        .add_listener_local()
                        .info(move |info| {
                            if let Some(more) = info.props() {
                                let card_device = number(more, "card.profile.device");
                                let mut more_watch = told.lock();
                                more_watch.sink_is(id, device, card_device);
                                told.note(&more_watch);
                            }
                        })
                        .register();
                    bound.borrow_mut().insert(id, Bound::Sink { _listener: listener, _node: node });
                }
                ObjectType::Device => {
                    let mut watch = heard.lock();
                    watch.device_is(id);
                    heard.note(&watch);
                    drop(watch);
                    let Ok(bound_device) = owner.bind::<pw::device::Device, _>(global) else {
                        return;
                    };
                    // What:     `Rc::new(device)` gives the object a shared owner; `Rc::downgrade` makes a
                    //           handle that does not keep it alive.
                    // Why:      Its own callback asks it for the routes again, and must not keep it for ever.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const weakDevice = new WeakRef(device);
                    // ```
                    let device = Rc::new(bound_device);
                    let again = Rc::downgrade(&device);
                    let told = Arc::clone(&heard);
                    let listener = device
                        .add_listener_local()
                        .info(move |info| {
                            // A subscription alone was seen to bring the first routes and no later ones
                            // (PipeWire 1.6, WirePlumber 0.5), so a change of the parameters asks anew.
                            if info.change_mask().contains(pw::device::DeviceChangeMask::PARAMS)
                                && let Some(changed) = again.upgrade()
                            {
                                changed.enum_params(0, Some(ParamType::EnumRoute), 0, u32::MAX);
                                changed.enum_params(0, Some(ParamType::Route), 0, u32::MAX);
                            }
                        })
                        .param(move |_seq, kind, _index, _next, param| {
                            if let Some(pod) = param {
                                hear_route(&told, id, kind, pod.as_bytes());
                            }
                        })
                        .register();
                    bound.borrow_mut().insert(id, Bound::Device { _listener: listener, _device: device });
                }
                _ => {}
            }
        })
        .global_remove(move |id| {
            dropped.borrow_mut().remove(&id);
            let mut watch = gone.lock();
            watch.removed(id, Instant::now());
            gone.note(&watch);
        })
        .register();
    // What:     `(listener, registry)` is a pair of two values, handed back together.
    // Why:      The callbacks hold the registry only weakly, so the caller has to keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [listener, registry];
    // ```
    return Ok((listener, registry));
}
