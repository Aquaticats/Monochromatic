//! The JNI entries that drive one playback engine handle.
//!
//! Kotlin creates the engine once (`nativeEngineCreate`),
//! hands the opaque `jlong` handle back on every later call,
//! and releases it last (`nativeEngineRelease`).
//!  This file holds those entries and nothing else,
//! so the crate root (`lib.rs`) keeps only its module list and the free-standing entries:
//! the self-tests,
//! the two decode benchmarks,
//! the synthetic true-peak measurement and the output latency probe.
//!
//! Dum-dum orientation for a TypeScript reader:
//!  an "opaque handle" is a number that stands in for an object the other side must not look inside,
//!  the way a TS `Map<number, Engine>` hands back a key instead of the object itself.
//!  Every entry here looks that number up in the table of living engines (`engine_handles_by_number`),
//!  holds the engine for the length of the call,
//!  and calls exactly one method on it;
//!  a zero or released handle finds no engine and answers its no-engine value;
//!  the audio work itself happens on the engine's own worker thread,
//! not on the thread that makes these calls.
//!  The integer return codes (`0` ok,
//!  `-1` bad fd,
//!  `-2` dispatch failed,
//!  `-3` no handle) are the exception to "no result":
//! an entry that can fail reports why through them,
//! because a Kotlin `void` and a Kotlin `Int` are different declarations on the other side.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const engines = new Map<number, Engine>();
//! // export function nativeEnginePlay(handle: bigint): void { engines.get(handle)?.play(); }
//! ```

/// What:
///      `use crate::engine;` names the sibling module `engine`,
///  compiled from `engine.rs`.
///  `crate::` means "starting from this crate's root",
///  which is `lib.rs`;
///  Rust paths reach the root from anywhere inside the crate that way.
/// Why:
///       `nativeEngineCreate` writes `engine::Engine::new()` to build the engine it registers;
///  this import makes that path resolve here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as engine from "./engine";
/// ```
use crate::engine;
/// What:
///      `use crate::logging;` names the sibling module `logging` (`logging.rs`),
///           which installs the `tracing` sink that sends log lines to Android logcat.
/// Why:
///       `nativeEngineCreate` installs that sink once before the engine logs anything;
///  without the import the call would not resolve outside the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as logging from "./logging";
/// ```
#[cfg(target_os = "android")]
use crate::logging;
/// What:
///      `use jni::EnvUnowned;` imports the per-call interface pointer the JVM passes
///           to every native method (jni 0.22 renamed the former `JNIEnv` argument).
///  It is valid only for the duration of one native call and only on the calling thread.
/// Why:
///       Every entry's signature takes one as its first parameter,
///  even the ones that ignore it (those name it `_env`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvUnowned = RuntimeContext; // per-call handle to talk to the host runtime
/// ```
use jni::EnvUnowned;
/// What:
///      `use jni::objects::JClass;` imports the borrowed handle to the Java/Kotlin
///           class object that invoked the native method.
/// Why:
///       Every JNI entry receives one as its second parameter;
///  none of these entries uses it,
///  so each names it `_class`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JClass = OpaqueHandle; // the calling class object
/// ```
use jni::objects::JClass;
/// What:
///      `use jni::sys::{jboolean, jdouble, jfloat, jint, jlong};` imports the JVM's
///           fixed-width primitive types as Rust aliases.
///  `jlong` is a 64-bit signed integer
///           (wide enough for the live table's handle number),
///  `jint` a 32-bit signed integer,
///  `jdouble` a 64-bit float,
///  `jfloat` a 32-bit float,
///  and `jboolean` an alias of Rust `bool` since jni 0.22.
///  Siblings a Rust reader might expect are `u32`/`i64`/`f64`/`f32`;
///  the `j*` aliases are used because the signatures must match exactly what the JVM passes.
/// Why:
///       The return codes and the `save position`/`duration` read-backs have to marshal through these exact types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type jlong = number;    // 64-bit signed
/// type jint = number;     // 32-bit signed
/// type jdouble = number;  // 64-bit float
/// type jfloat = number;   // 32-bit float
/// type jboolean = boolean; // a Rust bool since jni 0.22
/// ```
use jni::sys::{
    jboolean,
    jdouble,
    jfloat,
    jint,
    jlong,
};
/// What:
///      `use std::os::fd::RawFd;` imports the Unix raw-file-descriptor type,
///  a plain alias for `i32` (a 32-bit signed integer;
///  the OS reserves `-1` for "no fd",
///  which is why it is signed and not the sibling `u32`).
/// Why:
///       `nativeEngineLoad` casts the JVM's `jint` to `RawFd` before handing it to the engine,
///  which speaks in `RawFd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawFd = number; // a bare OS file-descriptor integer
/// ```
use std::os::fd::RawFd;
// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration.
///  No extra params;
///  returns `jlong` (a 64-bit signed int) that names the engine in the table of live engines,
///  used as an opaque handle Kotlin passes back in later calls.
///  We use `jlong` (not a narrower `jint`) because the table's numbers are 64-bit.
/// Why:
///       Kotlin calls this once to create the engine and stash the handle (or 0 if the worker thread could not spawn).
///  The handle stays usable from any thread until `nativeEngineRelease` removes it;
///  calls after that find no engine and answer their no-engine value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineCreate(_env: EnvUnowned, _class: JClass): number { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineCreate<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jlong {
    // What:     `match engine::Engine::new() { ... }`. `Engine::new()` is the
    //           associated constructor; it returns `Result<Engine, std::io::Error>`
    //           (it can fail only if the OS refuses to spawn the worker thread). The
    //           `match` is the tail expression, so its value is returned.
    // Why:      Build the engine and either register it under a handle or report failure (0).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   const engine = new Engine();
    //   return register(engine); // stash the object, return an opaque handle id
    // } catch {
    //   return 0;
    // }
    // ```
    // Install the logcat subscriber once (idempotent) before any native work logs.
    #[cfg(target_os = "android")]
    logging::init();
    match engine::Engine::new() {
        // What:     `Ok(engine_value) => register(engine_value)`.
        //           `register` stores the engine in the table of live engines and answers
        //           a number never used before. The table keeps the engine until
        //           `nativeEngineRelease` removes it.
        // Why:      Give Kotlin an opaque handle that later calls resolve to a living
        //           engine or to none, never to freed memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return register(engineValue);
        // ```
        Ok(engine_value) => {
            // What:     `register(engine_value)` keeps the engine in the live table under a fresh number.
            // Why:      Every later call looks the engine up there, and release removes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return register(engineValue);
            // ```
            let handle: jlong = crate::engine_handles_by_number::register(engine_value);
            tracing::info!(handle, "engine created");
            return handle;
        }
        // What:     `Err(_) => 0`. Failure variant, error discarded; yield the handle
        //           value `0`, which the contract treats as "no engine".
        // Why:      The worker thread could not spawn; tell Kotlin construction failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (error) { logger.error(error); return 0; }
        // ```
        Err(error) => {
            tracing::error!(cause = %error, "could not create engine (worker spawn failed)");
            return 0;
        }
    }
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration with FIVE extra params:
///  `handle: jlong` (the opaque engine handle from create),
///  `fd: jint` (the file descriptor),
///  `token: jlong` (the number the caller knows the track by),
///  `play: jboolean` (a Rust `bool`,
///      whether to start playing),
///  and `starting_gain: jfloat` (the 32-bit float gain the new track begins at).
///           Returns `jint` (0 ok,
///  or a negative error code).
/// Why:
///       Kotlin calls this to hand a borrowed `content://` fd (a `ParcelFileDescriptor.getFd()`,
///  duplicated synchronously) and its starting gain to the engine
///           and optionally play it.
///  Returns 0 on success,
///  -1 bad fd,
///  -2 dup/dispatch failed,
///  -3 null handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineLoad(_env, _class, handle: number, fd: number, play: number, startingGain: number): number { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoad<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    token: jlong,
    play: jboolean,
    starting_gain: jfloat,
) -> jint {
    // What:     `let Some(held) = held_engine(handle) else { return -3; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return -3;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return -3;
    };
    // What:     `if fd < 0 { return -1; }`. Guard: reject a negative file descriptor
    //           with the "-1 bad fd" code.
    // Why:      Same panic-avoidance as the benchmarks: a negative fd would panic the
    //           borrow/dup path and abort across the boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fd < 0) return -1;
    // ```
    if fd < 0 {
        return -1;
    }
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let mut engine_ref = held.lock();
    // What:     `match engine_ref.load(fd as RawFd, play, starting_gain) { ... }`. We call the
    //           engine's `load` method. `fd as RawFd` casts the JVM int to the fd
    //           alias. `play` is already a Rust `bool` (jni 0.22 makes `jboolean` an alias
    //           of `bool`), and `starting_gain` is already an `f32` because `jfloat` aliases it.
    //           `load` returns `Result<(), PlayerError>` (success carries the empty
    //           tuple `()` = "nothing"). The
    //           `match` is the tail expression, so its value is returned.
    // Why:      Hand the fd, play intent and starting gain to the engine and translate its result
    //           into the integer code contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { engineRef.load(fd, play, startingGain); return 0; } catch { return -2; }
    // ```
    // A token of zero or less names no track, so the load keeps the file it opens.
    let token_number = if token > 0 { token.cast_unsigned() } else { 0 };
    match engine_ref.load_with_token(token_number, fd as RawFd, play, starting_gain) {
        // What:     `Ok(()) => 0`. Success arm. `Ok(())` matches the success variant
        //           whose inner value is the empty tuple `()` (i.e. "succeeded, no
        //           payload"). The arm yields `0`, the success code.
        // Why:      Load dispatched successfully; report 0.
        // Gotcha:   `()` is the unit value ("nothing"), not a typo; it is what a
        //           `Result<(), _>` carries on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // success: return 0;
        // ```
        Ok(()) => return 0,
        // What:     `Err(_) => -2`. Failure variant, error discarded; yield `-2`, the
        //           "dup/dispatch failed" code.
        // Why:      The dup or the send-to-worker failed; report -2.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (error) { logger.warn(error); return -2; }
        // ```
        Err(error) => {
            tracing::warn!(cause = %error, "engine load failed");
            return -2;
        }
    }
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning NOTHING (no `-> ...`,
///  so the return type is `()`,
///  Rust's "unit"/void).
/// Why:
///       Kotlin calls this to resume playback of the loaded track;
///  it is fire-and-forget,
///  no result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEnginePlay(_env: EnvUnowned, _class: JClass, handle: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlay<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    // What:     `let Some(held) = held_engine(handle) else { return; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let mut engine_ref = held.lock();
    // What:     `engine_ref.play();` calls the engine's `play` method on the borrowed
    //           reference. This is a plain method call with a trailing `;`, so it is a
    //           statement (no return value used).
    // Why:      Tell the engine to resume sounding the loaded track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engineRef.play();
    // ```
    engine_ref.play();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning nothing (unit/void).
/// Why:
///       Kotlin calls this to pause playback (keeping the loaded track and buffered audio);
///  fire-and-forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEnginePause(_env: EnvUnowned, _class: JClass, handle: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePause<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    // What:     `let Some(held) = held_engine(handle) else { return; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let mut engine_ref = held.lock();
    // What:     `engine_ref.pause();` calls the engine's `pause` method (statement,
    //           trailing `;`).
    // Why:      Tell the engine to stop sounding while keeping the loaded track and
    //           buffered audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engineRef.pause();
    // ```
    engine_ref.pause();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and a target
///           `position_sec: jdouble` (64-bit float seconds);
///  returns nothing (void).
/// Why:
///       Kotlin calls this to seek;
///  fire-and-forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineSeek(_env, _class, handle: number, positionSec: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSeek<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    position_sec: jdouble,
) {
    // What:     `let Some(held) = held_engine(handle) else { return; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.seek_to(position_sec);` calls the engine's `seek_to`
    //           method with the requested position (statement, trailing `;`).
    // Why:      Tell the engine to jump to `position_sec` in the loaded track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engineRef.seekTo(positionSec);
    // ```
    engine_ref.seek_to(position_sec);
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and a `volume: jfloat` (32-bit float,
///  linear gain 0.0..1.0);
///  returns nothing (void).
/// Why:
///       Kotlin calls this to set user volume;
///  fire-and-forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineSetVolume(_env, _class, handle: number, volume: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetVolume<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    volume: jfloat,
) {
    // What:     `let Some(held) = held_engine(handle) else { return; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.set_volume(volume);` calls the engine's `set_volume`
    //           method (statement, trailing `;`).
    // Why:      Apply the user's requested linear volume gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engineRef.setVolume(volume);
    // ```
    engine_ref.set_volume(volume);
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and a `gain: jfloat` (32-bit float,
///  linear normalization gain 0.0..1.0);
///  returns nothing (void).
/// Why:
///       Kotlin calls this to set the per-track loudness-normalization gain;
///           fire-and-forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineSetNormalizationGain(_env, _class, handle: number, gain: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetNormalizationGain<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    gain: jfloat,
) {
    // What:     `let Some(held) = held_engine(handle) else { return; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.set_normalization_gain(gain);` calls the engine's
    //           `set_normalization_gain` method (statement, trailing `;`), which queues the gain for the worker.
    // Why:      Queue the late gain behind the load it belongs to, so the load cannot overwrite it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engineRef.setNormalizationGain(gain);
    // ```
    engine_ref.set_normalization_gain(gain);
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a `jdouble` (64-bit float,
///  current position in seconds).
/// Why:
///       Kotlin polls this to show the current playback position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEnginePositionSec(_env: EnvUnowned, _class: JClass, handle: number): number { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePositionSec<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jdouble {
    // What:     `let Some(held) = held_engine(handle) else { return 0.0; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return 0.0;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return 0.0;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.position_sec()` calls the engine's `position_sec` reader.
    //           No trailing `;`, so it is the tail expression and its `f64` value is
    //           returned.
    // Why:      Hand the current playback position back to Kotlin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.positionSec();
    // ```
    return engine_ref.position_sec();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a `jdouble` (64-bit float,
///  track duration in seconds).
/// Why:
///       Kotlin reads this to size the seek bar / show total length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineDurationSec(_env: EnvUnowned, _class: JClass, handle: number): number { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineDurationSec<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jdouble {
    // What:     `let Some(held) = held_engine(handle) else { return 0.0; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return 0.0;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return 0.0;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.duration_sec()` calls the engine's `duration_sec` reader.
    //           Tail expression (no `;`), so its `f64` value is returned.
    // Why:      Hand the loaded track's duration back to Kotlin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.durationSec();
    // ```
    return engine_ref.duration_sec();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a
///           `jboolean` (a Rust `bool` since jni 0.22;
///  the JVM sees one byte,
/// 0 or 1).
/// Why:
///       Kotlin reads this to know if audio is actually coming out right now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineIsPlaying(_env: EnvUnowned, _class: JClass, handle: number): boolean { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsPlaying<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // What:     `let Some(held) = held_engine(handle) else { return false; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.is_playing()` returns a Rust `bool`, which is the
    //           `jboolean` type. Tail expression (no `;`), so the value is returned.
    // Why:      Report the engine's sounding state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.isPlaying();
    // ```
    return engine_ref.is_playing();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a
///           `jboolean` (a Rust `bool` since jni 0.22).
/// Why:
///       Kotlin reads this to know when to advance to the next track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineIsEnded(_env: EnvUnowned, _class: JClass, handle: number): boolean { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsEnded<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // What:     `let Some(held) = held_engine(handle) else { return false; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.is_ended()`. Read the Rust `bool` from
    //           `is_ended()`. Tail expression, so it is returned.
    // Why:      Report end-of-track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.isEnded();
    // ```
    return engine_ref.is_ended();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a `jlong`:
///           the sequence number of the most recent queued load the worker could not open for playback,
///           or 0 when none failed.
/// Why:
///       `nativeEngineLoad` returns once the load is queued,
///  so a file that opens but does not decode fails later;
///  Kotlin polls this to report that failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineFailedLoad(_env: EnvUnowned, _class: JClass, handle: number): number { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineFailedLoad<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jlong {
    // What:     `let Some(held) = held_engine(handle) else { return 0; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return 0;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return 0;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.failed_load() as jlong`. The `u64` sequence number cast to the signed `jlong`;
    //           it counts loads, so it never nears the sign bit.
    // Why:      Report the worker's last load failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.failedLoad();
    // ```
    return engine_ref.failed_load() as jlong;
}

/// Number of the last load the engine worker finished with,
/// or 0 before the first.
/// Kotlin asks on the main thread after a load behind a playing track:
/// this is one atomic read and waits for nothing.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHandledLoad<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jlong {
    // What:     `let Some(held) = held_engine(handle) else { return 0; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return 0;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return 0;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    return engine_ref.handled_load() as jlong;
}

/// What:
///     `Java_..._nativeEngineOutputFailures` answers how many times the output stayed away long enough to be told.
///     `extern "system"` uses the calling convention Java expects,
///     `<'local>` names how long the call's Java references live,
///     and `jlong` is Java's 64-bit `Long` (its sibling `jint` is 32-bit).
/// Why:
///     Kotlin compares the number with the one it saw last and reports a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nativeEngineOutputFailures(handle: bigint): bigint
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailures<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jlong {
    // A released engine has no output to report on.
    // What:     `let Some(held) = held_engine(handle) else { return 0; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return 0;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return 0;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    return engine_ref.output_failures() as jlong;
}

/// What:
///     `Java_..._nativeEngineOutputMissing` answers whether the last attempt to open the output was refused.
///     `jboolean` is Java's `Boolean`,
///     which is Rust's `bool` here.
/// Why:
///     Kotlin shows a missing output for as long as this stays true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nativeEngineOutputMissing(handle: bigint): boolean
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputMissing<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // A released engine has no output to miss.
    // What:     `let Some(held) = held_engine(handle) else { return false; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    return engine_ref.output_missing();
}

/// What:
///     `Java_..._nativeEngineOutputFailureWasAsked` answers whether the failure last counted followed a play,
///     a seek or a load.
/// Why:
///     Kotlin answers such a failure in the app and has the system tell any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nativeEngineOutputFailureWasAsked(handle: bigint): boolean
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailureWasAsked<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // A released engine counted nothing.
    // What:     `let Some(held) = held_engine(handle) else { return false; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    return engine_ref.output_failure_was_asked();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning a
///           `jboolean` (a Rust `bool` since jni 0.22).
/// Why:
///       Kotlin reads this "playWhenReady" intent (true from a play/load-and-play request until a pause),
///  distinct from actual sounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEnginePlayWhenReady(_env: EnvUnowned, _class: JClass, handle: number): boolean { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // What:     `let Some(held) = held_engine(handle) else { return false; };`.
    //           `held_engine` looks the handle up in the table of living engines and
    //           keeps a share of it for this call; a zero or released handle finds none.
    // Why:      A released handle must answer its no-engine value, never dereferenced memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    //           The guard keeps every other call on this engine out until it drops.
    // Why:      The engine's methods borrow it mutably or read fields a call may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    // What:     `engine_ref.play_when_ready()`. Read the Rust `bool`
    //           from `play_when_ready()`. Tail expression, so it is returned.
    // Why:      Report the play-intent flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return engineRef.playWhenReady();
    // ```
    return engine_ref.play_when_ready();
}

// What:     `#[unsafe(no_mangle)]`: keep the symbol name for JVM lookup.
// Why:      Same as the other JNI entry points.
//
// In TS you'd write (pseudocode):
// ```ts
// // no annotation needed
// ```
#[unsafe(no_mangle)]
/// What:
///      JNI entry declaration taking the engine `handle: jlong` and returning nothing (unit/void).
/// Why:
///       Kotlin calls this once to tear down the engine (stop the worker,
///  close the AAudio stream,
///  remove the handle from the live table);
///  a later call on that handle finds no engine and answers its no-engine value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineRelease(_env: EnvUnowned, _class: JClass, handle: number): void { ... }
/// ```
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineRelease<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    // What:     `release(handle)` removes the engine from the live table and drops it when no call holds it.
    // Why:      A zero, a double release, or a late call then finds no engine instead of freed memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(handle);
    // ```
    crate::engine_handles_by_number::release(handle);
}

/// Whether the engine could start the file behind `fd`,
/// which stays open,
/// at its position,
/// and the caller's.
/// Kotlin asks on the thread that opened the file,
/// never on the main thread or the engine's worker,
/// before the playing track gives way to it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeCanStart<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    fd: jint,
) -> jboolean {
    if fd < 0 {
        return false;
    }
    // The caller keeps the descriptor open for the length of this call.
    let borrowed = unsafe { std::os::fd::BorrowedFd::borrow_raw(fd as RawFd) };
    // A descriptor that cannot be duplicated is left to the load, which duplicates it and reports why it could not.
    let Ok(owned) = borrowed.try_clone_to_owned() else {
        return true;
    };
    return crate::opening_probe::can_start(std::fs::File::from(owned));
}

/// The test that calls the exported entries on a released engine handle.
#[cfg(test)]
#[path = "engine_jni_tests.rs"]
mod tests;
