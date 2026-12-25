//! The shared rule for when a facts write is due,
//! reachable from host JVM tests.
//!
//! What:
//! `nativeWriteIsDue` hands Kotlin the answer of `when_a_write_is_due::write_is_due`
//! over numbers a stand-in folder keeps.
//! Why:
//! Android's host tests run without the Android JNI modules,
//! and the heap test of waiting levels must fail when the shared count rule is gone.

/// Import the JNI environment types the entry takes.
/// What:
/// `EnvUnowned`,
/// `JClass` and `jni`'s primitive aliases are the JNI boundary types.
/// Why:
/// the Kotlin `external fun` finds this symbol by exact name and types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a native addon export.
/// ```
use jni::{
    EnvUnowned,
    objects::JClass,
    sys::{
        jboolean,
        jlong,
    },
};
/// Import the shared rule.
/// What:
/// `write_is_due` answers from the file size,
/// time since the last write,
/// failure and waiting count.
/// Why:
/// one shared core owns when a write is due,
/// and the test asks it through this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeIsDue } from "truepeak-core/music-folder-library/when-a-write-is-due";
/// ```
use truepeak_core::music_folder_library::when_a_write_is_due::write_is_due;
/// Import the clock length type.
/// What:
/// `Duration` is a number of seconds and nanoseconds from Rust's standard library.
/// Why:
/// the shared rule takes the time since the last write as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Answer whether a facts write is due.
/// What:
/// `file_bytes` is the facts file's size,
/// `since_millis` the milliseconds since the last write or a negative number for none,
/// `last_write_failed` whether that write was refused,
/// and `waiting_levels` how many levels wait.
/// Why:
/// a host JVM heap test drives the shared rule as Android's owner does,
/// so removing the count rule makes its memory bar fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeWriteIsDue(fileBytes: number, sinceMillis: number, lastWriteFailed: boolean, waitingLevels: number): boolean
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeWriteIsDue<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    file_bytes: jlong,
    since_millis: jlong,
    last_write_failed: jboolean,
    waiting_levels: jlong,
) -> jboolean {
    // `Option` carries the absence of a last write as `None`; `if` picks the two shapes.
    // What:     `Some(Duration::from_millis(...))` wraps a whole non-negative number of milliseconds.
    // Why:      starting from zero and waiting for the time rule is the same as a folder just written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const since = sinceMillis < 0 ? undefined : sinceMillis;
    // ```
    let since: Option<Duration> = if since_millis < 0 { None } else { Some(Duration::from_millis(since_millis as u64)) };
    // What:     `as u64` keeps the non-negative file size; `max(0)` clamps a negative JNI value.
    // Why:      the shared rule counts bytes, and a negative count would wrap around.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileBytes = Math.max(0, fileBytesRaw);
    // ```
    let bytes: u64 = file_bytes.max(0) as u64;
    // What:     `waiting_levels.max(0) as usize` gives the count the rule compares.
    // Why:      a level count cannot be negative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = Math.max(0, waitingLevelsRaw);
    // ```
    let waiting: usize = waiting_levels.max(0) as usize;
    // What:     the boolean answer of the shared rule.
    // Why:      Kotlin's `external fun` returns a JVM boolean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeIsDue(bytes, since, lastWriteFailed, waiting);
    // ```
    return write_is_due(bytes, since, last_write_failed, waiting);
}
