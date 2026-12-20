//! The events the encrypted peak-cache actor sends to the window's keystore-notice decision.
//!
//! What:
//! `KeystoreNoticeSink` is the shared callback the cache actor calls with each `KeystoreNoticeEvent` it observes,
//! `keystore_notice_sink_from` wraps one callback for the actor,
//! and `noop_keystore_notice_sink` answers a sink that drops every event.
//! Why:
//! the cache actor runs on its own thread,
//! so it cannot call the window directly;
//! handing it one callback type keeps the cache service free of window types
//! while still letting the window feed each event to the shared decider.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type KeystoreNoticeSink = (event: KeystoreNoticeEvent) => void;
//! const noopKeystoreNoticeSink: KeystoreNoticeSink = () => {};
//! ```

/// Import the shared ownership and callback traits a cross-thread sink needs.
/// What:
///     `Arc` is an atomically reference-counted shared owner,
/// the thread-safe sibling of `Rc`.
/// Why:
///     the actor thread and the handle that opens it both keep the sink alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A closure held by reference; garbage collection keeps it alive.
/// ```
use std::sync::Arc;

/// Import the shared keystore notice event type the actor reports.
/// What:
///     `KeystoreNoticeEvent` is `truepeak_core`'s description of one fact the notice decider reads.
/// Why:
///     the actor reports answers,
///     locks,
///     secret openings and generation starts with the shared event vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNoticeEvent } from "truepeak-core";
/// ```
use truepeak_core::KeystoreNoticeEvent;

/// What:
///     `KeystoreNoticeSink` is a callable shared between threads that receives one notice event.
/// Why:
///     the cache actor holds it for its lifetime and calls it from its own thread,
///     while the window's receiver is wrapped in an `Arc` so both owners share one callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreNoticeSink = (event: KeystoreNoticeEvent) => void;
/// ```
pub type KeystoreNoticeSink = Arc<dyn Fn(KeystoreNoticeEvent) + Send + Sync>;

/// What:
///     `keystore_notice_sink_from` wraps a callback that stays alive for the cache actor into a sink.
/// Why:
///     the cache actor keeps the callback for its lifetime,
///     and a helper with the `'static` bound makes that ownership explicit at the call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keystoreNoticeSinkFrom = (callback: KeystoreNoticeSink): KeystoreNoticeSink => callback;
/// ```
pub fn keystore_notice_sink_from<F>(callback: F) -> KeystoreNoticeSink
where
    F: Fn(KeystoreNoticeEvent) + Send + Sync + 'static,
{
    return Arc::new(callback);
}

/// What:
///     `drop_keystore_notice_event` is the function behind the sink that ignores every event.
/// Why:
///     a cache actor in a test or a context without a window still takes a sink,
///     and a named function that does nothing says so without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dropKeystoreNoticeEvent = (_event: KeystoreNoticeEvent): void => {};
/// ```
fn drop_keystore_notice_event(_event: KeystoreNoticeEvent) {}

/// What:
///     `noop_keystore_notice_sink` builds a sink that ignores every event.
/// Why:
///     callers that do not show notices (tests and degraded handles) pass it instead of
///     inventing an empty closure at every call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noopKeystoreNoticeSink = (): KeystoreNoticeSink => () => {};
/// ```
pub fn noop_keystore_notice_sink() -> KeystoreNoticeSink {
    return Arc::new(drop_keystore_notice_event);
}
