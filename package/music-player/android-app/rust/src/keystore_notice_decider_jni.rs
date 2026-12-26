//! JNI exports for the shared broken-keystore notice decider.
//! What:
//!     This file owns the opaque handle Kotlin holds over one
//!     `truepeak_core::KeystoreNoticeDecider` and the small integer encoding
//!     its events and decisions cross the JVM boundary with.
//! Why:
//!     The notice rule stays in the shared Rust crate,
//! so Android asks this handle instead of re-implementing the rule in Kotlin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Native exports for one process-wide decision object.
//! ```

/// Import the JNI environment wrapper used by every entry point.
/// What:
///     `EnvUnowned` is the borrowed per-call JVM environment handle that an `extern "system"` function receives;
/// it is not stored past the call.
/// Why:
///     Every export keeps the same parameter shape the JVM calls,
/// even entries that only touch a native handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvUnowned = RuntimeContext;
/// ```
use jni::EnvUnowned;
/// Import the JVM class wrapper received by each static native method.
/// What:
///     `JClass` is a borrowed handle to the Java class object that called the native method,
/// unused because these entries need no class lookup.
/// Why:
///     JNI requires the second parameter on every static native method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JClass = OpaqueHandle;
/// ```
use jni::objects::JClass;
/// Import the JVM integer aliases used in the exported signatures and bitmasks.
/// What:
///     `jint` is a 32-bit signed integer (Java `int`) and `jlong` is a 64-bit signed integer (Java `long`);
/// the Rust siblings are `i32` and `i64`.
/// Why:
///     The JVM passes and returns only these fixed-width shapes through the entries,
/// so the boundary types stay explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type jint = number;
/// type jlong = bigint;
/// ```
use jni::sys::{
    jint,
    jlong,
};
/// Import the non-negative elapsed-time type the decider accepts.
/// What:
///     `Duration` is Rust's seconds-plus-nanoseconds span,
/// whose siblings are `Instant` (a clock reading) and `SystemTime` (wall time).
/// Why:
///     The decider takes caller-supplied elapsed time as a `Duration`,
/// so the Kotlin clock value converts to one here without a clock read inside Rust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds in this bridge
/// ```
use std::time::Duration;
/// Import the shared notice decision types from `truepeak-core`.
/// What:
///     `KeystoreNoticeDecider` is the state machine,
/// `KeystoreNoticeEvent` its input facts,
/// `KeystoreNoticeDecision` its five answer flags,
///     `KeystoreScreenRows` the three screen-row states,
/// `KeystoreAnswer` the four keystore answers,
/// and `KEYSTORE_NOTICE_DELAY` the shared 2-second wait.
/// Why:
///     The Android bridge forwards facts and returns flags without writing a second copy of the decision rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   KeystoreNoticeDecider,
///   KeystoreNoticeEvent,
///   KeystoreNoticeDecision,
///   KeystoreScreenRows,
///   KeystoreAnswer,
///   KEYSTORE_NOTICE_DELAY,
/// } from "truepeak-core";
/// ```
use truepeak_core::{
    KEYSTORE_NOTICE_DELAY,
    KeystoreAnswer,
    KeystoreNoticeDecider,
    KeystoreNoticeDecision,
    KeystoreNoticeEvent,
    KeystoreScreenRows,
};

/// Event code for a platform keystore answer;
/// the detail carries the answer.
const EVENT_KEYSTORE_ANSWERED: jint = 0;
/// Event code for a folder lock that opened the library secret.
const EVENT_LOCK_OPENED: jint = 1;
/// Event code for a folder opening or replacing the folder on screen.
const EVENT_FOLDER_OPENED: jint = 2;
/// Event code for the launch reopening the saved folder.
const EVENT_LAUNCH_FOLDER_REOPENED: jint = 3;
/// Event code for the launch's last track staying sealed.
const EVENT_LAST_TRACK_STAYED_SEALED: jint = 4;
/// Event code for changed screen-row state;
/// the detail carries the row state.
const EVENT_ROWS_CHANGED: jint = 5;
/// Event code for a new generation starting;
/// the detail carries older-exists.
const EVENT_NEW_GENERATION_STARTED: jint = 6;
/// Event code for the library secret opening by another route.
const EVENT_SECRET_OPENED: jint = 7;
/// Event code for the person dismissing the system keystore prompt.
const EVENT_PROMPT_DISMISSED: jint = 8;
/// Event code for the person picking a track.
const EVENT_TRACK_PICKED: jint = 9;

/// Answer code for a keystore that opened the secret.
const ANSWER_OPENED: jint = 0;
/// Answer code for a keystore that waits on the person.
const ANSWER_NEEDS_YOU: jint = 1;
/// Answer code for an unreachable keystore.
const ANSWER_UNREACHABLE: jint = 2;

/// Row-state code for rows waiting for the sealed store.
const ROWS_WAITING: jint = 0;
/// Row-state code for rows still being measured.
const ROWS_MEASURING: jint = 1;
/// Decision bit for the waiting-for-keyring notice.
const BIT_WAITING_FOR_KEYRING: jint = 1;
/// Decision bit for the measuring-again notice.
const BIT_MEASURING_AGAIN: jint = 1 << 1;
/// Decision bit for the last-track-not-reopened line.
const BIT_LAST_TRACK_NOT_REOPENED: jint = 1 << 2;
/// Decision bit for the settings-only no-keystore line.
const BIT_NO_KEYRING: jint = 1 << 3;
/// Decision bit for the one-time system-ask permission.
const BIT_MAY_ASK_UNLOCK: jint = 1 << 4;

/// Rebuild a mutable decider reference from the opaque Kotlin handle.
/// What:
///     `pointer_to_decider` casts a non-zero `jlong` back into the raw pointer `nativeKeystoreNoticeCreate` boxed,
/// or returns `None` for the zero sentinel;
/// its lifetime is tied to the caller's `&mut` borrow.
/// Why:
///     Kotlin owns one handle and calls it on one thread at a time,
/// so the decider needs no lock around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerToDecider(handle: bigint): KeystoreNoticeDecider | null {
///   return handle === 0n ? null : (handle as unknown as KeystoreNoticeDecider);
/// }
/// ```
fn pointer_to_decider<'a>(handle: jlong) -> Option<&'a mut KeystoreNoticeDecider> {
    if handle == 0 {
        return None;
    }
    // What:     `&mut *(handle as *mut ...)` is an unsafe reborrow of the
    //           boxed decider from its raw address, valid because the create
    //           export still owns the allocation and Kotlin serializes calls.
    // Why:      The JVM passes only a primitive integer handle across JNI, so
    //           rebuilding the reference from the address is how the state is
    //           reached again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handle as unknown as KeystoreNoticeDecider;
    // ```
    let decider: &mut KeystoreNoticeDecider =
        unsafe { &mut *(handle as *mut KeystoreNoticeDecider) };
    return Some(decider);
}

/// Convert a Kotlin monotonic millisecond clock value into a duration.
/// What:
///     `elapsed` turns a signed 64-bit millisecond count into `Duration`,
///     clamping negative values (which the JVM clock never produces) to zero.
/// Why:
///     Both apps supply their own monotonic clock,
/// and the decider only subtracts these values,
/// so the bridge must not panic on an odd input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const elapsed = (nowMs: bigint): Duration => ({ ms: nowMs < 0n ? 0 : Number(nowMs) });
/// ```
fn elapsed(now_ms: jlong) -> Duration {
    // What:     `u64::try_from(now_ms).unwrap_or(0)` converts the signed JVM
    //           long to an unsigned millisecond count, defaulting a negative
    //           value to zero instead of panicking.
    // Why:      `Duration::from_millis` needs an unsigned count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const millis: bigint = nowMs < 0n ? 0n : nowMs;
    // ```
    let millis: u64 = u64::try_from(now_ms).unwrap_or(0);
    return Duration::from_millis(millis);
}

/// Map a Kotlin answer code to the shared keystore answer variant.
/// What:
///     `answer_from_code` matches the four codes to `KeystoreAnswer` variants,
///     treating an unknown code as `Lost`.
/// Why:
///     Kotlin sends a primitive int so the answer crosses JNI without an object,
/// and an unknown value is the safe "cannot use the key" answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerFromCode(code: number): KeystoreAnswer {
///   return [ { kind: "opened" }, { kind: "needsYou" }, { kind: "unreachable" }, { kind: "lost" } ][code]
///     ?? { kind: "lost" };
/// }
/// ```
fn answer_from_code(code: jint) -> KeystoreAnswer {
    // What:     `match code { ... }` picks one answer variant; the decider
    //           inspects only the variant of `Opened`, so a zero placeholder
    //           key satisfies its type without carrying the secret again.
    // Why:      The real secret already went to the cache service; the notice
    //           decision needs only which answer arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (code) {
    //   case 0: return { kind: "opened", secret: new Uint8Array(32) };
    //   case 1: return { kind: "needsYou" };
    //   case 2: return { kind: "unreachable" };
    //   default: return { kind: "lost" };
    // }
    // ```
    return match code {
        // What:     `ANSWER_OPENED => KeystoreAnswer::Opened([0; 32])` builds
        //           the opened variant with a placeholder 32-byte key.
        // Why:      The decider only checks that the variant is opened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return { kind: "opened", secret: zeroes(32) };
        // ```
        ANSWER_OPENED => KeystoreAnswer::Opened([0_u8; 32]),
        // What:     `ANSWER_NEEDS_YOU => KeystoreAnswer::NeedsYou` builds the
        //           locked-keystore variant.
        // Why:      Desktop sends it; Android's own answers never do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return { kind: "needsYou" };
        // ```
        ANSWER_NEEDS_YOU => KeystoreAnswer::NeedsYou,
        // What:     `ANSWER_UNREACHABLE => KeystoreAnswer::Unreachable` builds
        //           the no-answer variant.
        // Why:      Android's keystore error maps here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return { kind: "unreachable" };
        // ```
        ANSWER_UNREACHABLE => KeystoreAnswer::Unreachable,
        // What:     `_ => KeystoreAnswer::Lost` covers the lost answer code (3)
        //           and any unknown integer.
        // Why:      A missing or foreign item is the fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return { kind: "lost" };
        // ```
        _ => KeystoreAnswer::Lost,
    };
}

/// Map a Kotlin row-state code to the shared screen-row variant.
/// What:
///     `rows_from_code` matches the three codes to `KeystoreScreenRows`,
///     treating an unknown code as `Measured`.
/// Why:
///     The screen changes rows often,
/// so the bridge carries a small integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowsFromCode = (code: number): KeystoreScreenRows =>
///   code === 0 ? "waiting" : code === 1 ? "measuring" : "measured";
/// ```
fn rows_from_code(code: jint) -> KeystoreScreenRows {
    // What:     `match code { ... }` maps the integer to the row-state enum.
    // Why:      Unknown or negative values mean no row is waiting or measuring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (code) { case 0: return "waiting"; case 1: return "measuring"; default: return "measured"; }
    // ```
    return match code {
        // What:     `ROWS_WAITING => KeystoreScreenRows::Waiting` selects the
        //           waiting state.
        // Why:      Rows wait while the sealed store is not open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return "waiting";
        // ```
        ROWS_WAITING => KeystoreScreenRows::Waiting,
        // What:     `ROWS_MEASURING => KeystoreScreenRows::Measuring` selects
        //           the measuring state.
        // Why:      The measuring-again notice keys on rows still measuring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return "measuring";
        // ```
        ROWS_MEASURING => KeystoreScreenRows::Measuring,
        // What:     `_ => KeystoreScreenRows::Measured` selects the measured
        //           state for the measured code and any unknown value.
        // Why:      No known wait means the screen has no waiting rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return "measured";
        // ```
        _ => KeystoreScreenRows::Measured,
    };
}

/// Build a shared decider event from its integer code and detail.
/// What:
///     `event_from_parts` matches the ten event codes to `KeystoreNoticeEvent` values,
/// returning `None` for an unknown code.
/// Why:
///     One exported observe function carries every fact the app reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventFromParts(kind: number, detail: number): KeystoreNoticeEvent | null { /* switch */ }
/// ```
fn event_from_parts(
    event_kind: jint,
    detail: jint,
) -> Option<KeystoreNoticeEvent> {
    // What:     `match event_kind { ... }` builds the matching event; the
    //           `Some(...)` wrapper is the present variant of `Option`, whose
    //           absent sibling is `None`.
    // Why:      Unknown codes become `None` so the export can re-evaluate the
    //           current state without changing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (eventKind) { /* return { kind: ... } or null */ }
    // ```
    return match event_kind {
        // What:     `EVENT_KEYSTORE_ANSWERED => Some(...)` wraps the answer
        //           decoded from the detail.
        // Why:      The keystore answer arrives with one detail code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return { kind: "keystoreAnswered", answer: answerFromCode(detail) };
        // ```
        EVENT_KEYSTORE_ANSWERED => Some(KeystoreNoticeEvent::KeystoreAnswered(answer_from_code(
            detail,
        ))),
        // What:     `EVENT_LOCK_OPENED => Some(...)` wraps the lock-opened event.
        // Why:      A folder lock opening the secret clears the waiting notice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return { kind: "lockOpened" };
        // ```
        EVENT_LOCK_OPENED => Some(KeystoreNoticeEvent::LockOpened),
        // What:     `EVENT_FOLDER_OPENED => Some(...)` wraps the folder-opened
        //           event.
        // Why:      The waiting-notice delay starts at folder open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return { kind: "folderOpened" };
        // ```
        EVENT_FOLDER_OPENED => Some(KeystoreNoticeEvent::FolderOpened),
        // What:     `EVENT_LAUNCH_FOLDER_REOPENED => Some(...)` wraps the launch
        //           reopen event.
        // Why:      The last-track line depends on the launch reopening.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 3: return { kind: "launchFolderReopened" };
        // ```
        EVENT_LAUNCH_FOLDER_REOPENED => Some(KeystoreNoticeEvent::LaunchFolderReopened),
        // What:     `EVENT_LAST_TRACK_STAYED_SEALED => Some(...)` wraps the
        //           stayed-sealed event.
        // Why:      The app has seen that the last track did not come back, so the line shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 4: return { kind: "lastTrackStayedSealed" };
        // ```
        EVENT_LAST_TRACK_STAYED_SEALED => Some(KeystoreNoticeEvent::LastTrackStayedSealed),
        // What:     `EVENT_ROWS_CHANGED => Some(...)` wraps the row state decoded
        //           from the detail.
        // Why:      Notices key on whether rows wait, measure, or neither.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 5: return { kind: "rowsChanged", rows: rowsFromCode(detail) };
        // ```
        EVENT_ROWS_CHANGED => Some(KeystoreNoticeEvent::RowsChanged(rows_from_code(detail))),
        // What:     `EVENT_NEW_GENERATION_STARTED => Some(...)` wraps the
        //           new-generation event with its older-exists flag.
        // Why:      The measuring-again notice needs an older generation kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 6: return { kind: "newGenerationStarted", olderExists: detail !== 0 };
        // ```
        EVENT_NEW_GENERATION_STARTED => Some(KeystoreNoticeEvent::NewGenerationStarted {
            // What:     `detail != 0` reads the non-zero Kotlin boolean detail
            //           as an older generation existing.
            // Why:      JNI carries no shared boolean type here, so a non-zero
            //           int means true.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // olderExists: detail !== 0,
            // ```
            older_exists: detail != 0,
        }),
        // What:     `EVENT_SECRET_OPENED => Some(...)` wraps the secret-opened
        //           event.
        // Why:      A secret opened by another route clears the waiting notice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 7: return { kind: "secretOpened" };
        // ```
        EVENT_SECRET_OPENED => Some(KeystoreNoticeEvent::SecretOpened),
        // What:     `EVENT_PROMPT_DISMISSED => Some(...)` wraps the dismissed
        //           prompt event.
        // Why:      Dismissing the system prompt forbids another automatic ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 8: return { kind: "promptDismissed" };
        // ```
        EVENT_PROMPT_DISMISSED => Some(KeystoreNoticeEvent::PromptDismissed),
        // What:     `EVENT_TRACK_PICKED => Some(...)` wraps the track-picked
        //           event.
        // Why:      Picking a track clears the last-track line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 9: return { kind: "trackPicked" };
        // ```
        EVENT_TRACK_PICKED => Some(KeystoreNoticeEvent::TrackPicked),
        // What:     `_ => None` is the absent variant for any unknown code.
        // Why:      An unknown code changes no decider state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return null;
        // ```
        _ => None,
    };
}

/// Pack one notice decision into the signed integer bitmask Kotlin reads.
/// What:
///     `decision_bits` sets bit zero through bit four for the five flags of `KeystoreNoticeDecision`,
/// in the order the Kotlin data class decodes.
/// Why:
///     One integer return keeps the JNI signature small and atomic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decisionBits = (d: KeystoreNoticeDecision): number =>
///   (d.waitingForKeyring ? 1 : 0) | (d.measuringAgain ? 2 : 0) |
///   (d.lastTrackNotReopened ? 4 : 0) | (d.noKeyring ? 8 : 0) | (d.mayAskUnlock ? 16 : 0);
/// ```
fn decision_bits(decision: KeystoreNoticeDecision) -> jint {
    // What:     `let mut bits: jint = 0` starts the bitmask with no flag set.
    // Why:      Each true flag ORs its bit into the same integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bits = 0;
    // ```
    let mut bits: jint = 0;
    // What:     `if decision.waiting_for_keyring { bits |= ... }` adds the
    //           waiting-for-keyring bit when that notice shows.
    // Why:      Kotlin decodes the low bit into the same named field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decision.waitingForKeyring) bits |= 1;
    // ```
    if decision.waiting_for_keyring {
        bits |= BIT_WAITING_FOR_KEYRING;
    }
    // What:     `if decision.measuring_again { bits |= ... }` adds the
    //           measuring-again bit when that notice shows.
    // Why:      Kotlin shows the measuring-again pill from this bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decision.measuringAgain) bits |= 2;
    // ```
    if decision.measuring_again {
        bits |= BIT_MEASURING_AGAIN;
    }
    // What:     `if decision.last_track_not_reopened { bits |= ... }` adds the
    //           last-track-line bit when that line shows.
    // Why:      Kotlin shows the replay line from this bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decision.lastTrackNotReopened) bits |= 4;
    // ```
    if decision.last_track_not_reopened {
        bits |= BIT_LAST_TRACK_NOT_REOPENED;
    }
    // What:     `if decision.no_keyring { bits |= ... }` adds the settings-line
    //           bit when the no-keyring line shows.
    // Why:      Kotlin shows the Settings line from this bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decision.noKeyring) bits |= 8;
    // ```
    if decision.no_keyring {
        bits |= BIT_NO_KEYRING;
    }
    // What:     `if decision.may_ask_unlock { bits |= ... }` adds the ask
    //           permission bit when the player may ask the system once.
    // Why:      Kotlin reads this flag even though Android's keystore never
    //           needs a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (decision.mayAskUnlock) bits |= 16;
    // ```
    if decision.may_ask_unlock {
        bits |= BIT_MAY_ASK_UNLOCK;
    }
    return bits;
}

/// Allocate a fresh decider and return its opaque handle.
/// What:
///     `nativeKeystoreNoticeCreate` boxes a new `KeystoreNoticeDecider` and
///     returns its raw address as a `jlong` handle,
/// or zero on failure.
/// Why:
///     Kotlin creates one decider per launch and passes its handle to every later observe and decide call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeKeystoreNoticeCreate(_env: EnvUnowned, _class: JClass): bigint {
///   return allocHandle(new KeystoreNoticeDecider());
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeKeystoreNoticeCreate<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jlong {
    // What:     `KeystoreNoticeDecider::new()` constructs the all-clear decider.
    // Why:      A launch starts with every notice hidden and the ask unused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decider = new KeystoreNoticeDecider();
    // ```
    let decider: KeystoreNoticeDecider = KeystoreNoticeDecider::new();
    // What:     `Box::new(decider)` moves the value onto the heap; the sibling
    //           `Rc` or `Arc` would add shared ownership and reference counting.
    // Why:      The handle crosses JNI as a plain address, so the allocation must
    //           not move when this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boxed = { value: decider }; // stable heap object
    // ```
    let boxed: Box<KeystoreNoticeDecider> = Box::new(decider);
    // What:     `Box::into_raw(boxed)` releases the box without freeing it and
    //           yields the raw mutable pointer the handle carries.
    // Why:      The pointer stays valid until `nativeKeystoreNoticeRelease`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return toHandle(boxed);
    // ```
    let raw: *mut KeystoreNoticeDecider = Box::into_raw(boxed);
    // What:     `raw as jlong` converts the pointer into the JVM's signed 64-bit
    //           integer, the tail expression returned to Kotlin.
    // Why:      The JVM cannot hold a Rust pointer directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return BigInt(rawAddress);
    // ```
    return raw as jlong;
}

/// Free a decider handle created by `nativeKeystoreNoticeCreate`.
/// What:
///     `nativeKeystoreNoticeRelease` drops the boxed decider behind a non-zero handle and ignores the zero sentinel.
/// Why:
///     The process-wide notice owner releases its handle when it ends;
/// a null handle is a no-op like the service release export.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeKeystoreNoticeRelease(_env: EnvUnowned, _class: JClass, handle: bigint): void {
///   if (handle !== 0n) freeHandle(handle);
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeKeystoreNoticeRelease<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    // What:     `Box::from_raw(handle as *mut ...)` takes ownership of the raw
    //           pointer again so the trailing `drop` frees it.
    // Why:      `Box::into_raw` leaked the box; only this reverses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // boxed = takeHandle(handle);
    // ```
    let boxed: Box<KeystoreNoticeDecider> =
        unsafe { Box::from_raw(handle as *mut KeystoreNoticeDecider) };
    // What:     `drop(boxed)` runs the destructor now.
    // Why:      Release is the exact lifetime end of the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // boxed = null;
    // ```
    drop(boxed);
}

/// Apply one event to a decider handle and return the packed decision.
/// What:
///     `nativeKeystoreNoticeObserve` maps the code and detail to one `KeystoreNoticeEvent`,
/// calls `observe` with converted elapsed time,
///     and returns the five flags as a bitmask.
/// Why:
///     Every app fact arrives through this one crossing and the answer is immediately available to Kotlin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeKeystoreNoticeObserve(
///   _env: EnvUnowned, _class: JClass, handle: bigint, eventKind: number, detail: number, nowMs: bigint,
/// ): number {
///   const d = pointerToDecider(handle);
///   if (d === null) return 0;
///   const event = eventFromParts(eventKind, detail);
///   return decisionBits(event === null ? d.decide(elapsed(nowMs)) : d.observe(event, elapsed(nowMs)));
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeKeystoreNoticeObserve<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    event_kind: jint,
    detail: jint,
    now_ms: jlong,
) -> jint {
    // What:     `let Some(decider) = pointer_to_decider(handle) else { ... }`
    //           destructures the present option; the `else` returns zero flags
    //           when the handle is the null sentinel.
    // Why:      A released or null handle must answer no notices instead of
    //           dereferencing a null pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decider = pointerToDecider(handle);
    // if (decider === null) return 0;
    // ```
    let Some(decider) = pointer_to_decider(handle) else {
        return 0;
    };
    // What:     `let now: Duration = elapsed(now_ms)` converts the clock value
    //           once for this call.
    // Why:      Both the event application and the immediate decision use the
    //           same elapsed time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = elapsed(nowMs);
    // ```
    let now: Duration = elapsed(now_ms);
    // What:     `let decision: KeystoreNoticeDecision = match ...` applies the
    //           event when its code is known and otherwise re-evaluates the
    //           current state at `now`.
    // Why:      An unknown code leaves the state untouched but still returns
    //           the current flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decision = event === null ? decider.decide(now) : decider.observe(event, now);
    // ```
    let decision: KeystoreNoticeDecision = match event_from_parts(event_kind, detail) {
        // What:     `Some(event) => decider.observe(event, now)` applies the
        //           decoded event and evaluates the notices.
        // Why:      This is the normal observe path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // decider.observe(event, now)
        // ```
        Some(event) => decider.observe(event, now),
        // What:     `None => decider.decide(now)` re-evaluates without an event.
        // Why:      An unknown code must not alter state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // decider.decide(now)
        // ```
        None => decider.decide(now),
    };
    // What:     `decision_bits(decision)` packs the five flags into the integer
    //           tail expression returned to Kotlin.
    // Why:      Kotlin decodes one int into its decision data class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decisionBits(decision);
    // ```
    return decision_bits(decision);
}

/// Re-evaluate a decider handle at the supplied clock value.
/// What:
///     `nativeKeystoreNoticeDecide` converts `nowMs`,
/// calls `decide`,
/// and returns the packed five flags.
/// Why:
///     A timer tick asks the decider again without feeding a new event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeKeystoreNoticeDecide(
///   _env: EnvUnowned, _class: JClass, handle: bigint, nowMs: bigint,
/// ): number {
///   const d = pointerToDecider(handle);
///   return d === null ? 0 : decisionBits(d.decide(elapsed(nowMs)));
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeKeystoreNoticeDecide<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    now_ms: jlong,
) -> jint {
    let Some(decider) = pointer_to_decider(handle) else {
        return 0;
    };
    // What:     `let decision: KeystoreNoticeDecision = decider.decide(...)`
    //           runs the time-based latch evaluation.
    // Why:      The timer tick and a direct query use the same call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decision = decider.decide(elapsed(nowMs));
    // ```
    let decision: KeystoreNoticeDecision = decider.decide(elapsed(now_ms));
    return decision_bits(decision);
}

/// Return the shared notice delay in milliseconds for Kotlin's timer.
/// What:
///     `nativeKeystoreNoticeDelayMs` converts `KEYSTORE_NOTICE_DELAY` to a JVM `jlong` millisecond count.
/// Why:
///     The delay belongs to the shared rule,
/// so Kotlin reads it here instead of typing a second two-second constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeKeystoreNoticeDelayMs(_env: EnvUnowned, _class: JClass): bigint {
///   return BigInt(KEYSTORE_NOTICE_DELAY_MS);
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeKeystoreNoticeDelayMs<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jlong {
    // What:     `let millis: u128 = KEYSTORE_NOTICE_DELAY.as_millis()` reads the
    //           shared delay as whole milliseconds.
    // Why:      The exported unit is milliseconds because Kotlin's timer takes
    //           milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const millis = KEYSTORE_NOTICE_DELAY_MS;
    // ```
    let millis: u128 = KEYSTORE_NOTICE_DELAY.as_millis();
    // What:     `jlong::try_from(millis).unwrap_or(jlong::MAX)` narrows the
    //           conversion safely and clamps an oversized value.
    // Why:      `jlong` is i64 and the delay is tiny, but the conversion returns
    //           `Result` and must be handled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return BigInt(millis);
    // ```
    let delay_ms: jlong = jlong::try_from(millis).unwrap_or(jlong::MAX);
    return delay_ms;
}
