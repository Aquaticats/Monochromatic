//! What Kotlin meets when it calls an engine handle after releasing it.
//!
//! What:
//! The test calls the exported JNI functions Kotlin's `NativeBridge` declares,
//! with the same argument shapes Kotlin passes,
//! and checks the harmless answers a refused call gives.
//! Why:
//! Kotlin zeroes its handle on release,
//! but a call that raced the release or held an old number reached a freed engine before this guard existed.

/// Import the local engine JNI entries under test.
use super::{
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineCreate,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineDurationSec,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineFailedLoad,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHandledLoad,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsEnded,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsPlaying,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoad,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailureWasAsked,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailures,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputMissing,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePause,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlay,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePositionSec,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineRelease,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSeek,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetNormalizationGain,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetVolume,
};
/// Import the next-track entries that take the engine handle.
use crate::engine_jni_read_ahead::{
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHoldNext,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLetGoOfNextIfUnfinished,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadAgain,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadNext,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineNextIsWhole,
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayingIsWhole,
};
/// Import the stopped-read entry that takes the engine handle.
use crate::engine_jni_read_stopped::Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineReadStopped;
/// Import the per-call JVM environment handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvUnowned = RuntimeContext;
/// ```
use jni::EnvUnowned;
/// Import the Java class reference handed to every static native method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JClass = OpaqueHandle;
/// ```
use jni::objects::JClass;

/// A stand-in JVM environment for an entry that ignores it.
/// What:
///     `EnvUnowned::from_raw` needs a non-null address;
///     this points at a dangling address the test never dereferences.
/// Why:
///     The engine entries touch no JVM object,
///     and a host test has no JVM attachment to lend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedEnv = null as unknown as RuntimeContext;
/// ```
fn unused_env() -> EnvUnowned<'static> {
    // What:     `std::ptr::NonNull::<...>::dangling().as_ptr()` is a non-null pointer nobody reads.
    // Why:      `EnvUnowned::from_raw` refuses a null pointer and stores the address unread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = NON_NULL_DANGLING;
    // ```
    let raw: *mut jni::sys::JNIEnv = std::ptr::NonNull::<jni::sys::JNIEnv>::dangling().as_ptr();
    // SAFETY: the entries called with it never read or drop the environment.
    // What:     `EnvUnowned::from_raw(raw)` wraps the non-null pointer.
    // Why:      The exported function signature requires an `EnvUnowned`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return raw as RuntimeContext;
    // ```
    return unsafe { EnvUnowned::from_raw(raw) };
}

/// A null class reference for an entry that ignores it.
/// What:
///     `JClass::null()` is the Java null reference of the calling class.
/// Why:
///     These static native methods do not read their class argument on the host test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedClass = null;
/// ```
fn unused_class() -> JClass<'static> {
    // What:     `JClass::null()` makes the null reference with a static lifetime.
    // Why:      Every entry's signature takes a `JClass`, which it does not use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return null;
    // ```
    return JClass::null();
}

/// Calls after the engine's release answer harmlessly instead of reading freed memory.
#[test]
fn a_call_on_a_released_engine_answers_its_harmless_value() {
    // What:     `nativeEngineCreate` makes one engine and gives its opaque handle.
    // Why:      The test needs a handle exactly as Kotlin gets one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = NativeBridge.nativeEngineCreate();
    // ```
    let handle: i64 = Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineCreate(
        unused_env(),
        unused_class(),
    );
    assert_ne!(handle, 0, "the test engine starts");
    // What:     `nativeEnginePlay(handle)` sets the live engine's play intent.
    // Why:      A live handle and a released one must be told apart by their answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NativeBridge.nativeEnginePlay(handle);
    // ```
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlay(
        unused_env(),
        unused_class(),
        handle,
    );
    // What:     `nativeEnginePlayWhenReady(handle)` is true before release.
    // Why:      This proves the handle names a working engine when the test starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(NativeBridge.nativeEnginePlayWhenReady(handle));
    // ```
    assert!(
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady(
            unused_env(),
            unused_class(),
            handle
        ),
        "the live handle names the playing engine"
    );
    // What:     `nativeEngineRelease(handle)` tears the engine down as Kotlin's release does.
    // Why:      The calls below then hold the released handle Kotlin must never reach in Rust.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NativeBridge.nativeEngineRelease(handle);
    // ```
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineRelease(
        unused_env(),
        unused_class(),
        handle,
    );
    // What:     Every reader answers its no-engine value on the released handle.
    // Why:      Kotlin treats these answers as "nothing playing, no position, no failure".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!NativeBridge.nativeEnginePlayWhenReady(handle));
    // ...
    // ```
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsPlaying(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineIsEnded(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineReadStopped(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0.0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePositionSec(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0.0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineDurationSec(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineFailedLoad(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHandledLoad(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailures(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputMissing(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineOutputFailureWasAsked(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayingIsWhole(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineNextIsWhole(
            unused_env(),
            unused_class(),
            handle,
            1
        )
    );
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLetGoOfNextIfUnfinished(
            unused_env(),
            unused_class(),
            handle
        )
    );
    // What:     The starting entries answer -3 ("no engine").
    // Why:      Kotlin treats -3 as a refused start and never reports a wrong track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(NativeBridge.nativeEngineLoad(handle, -1, 0, false, 1) === -3);
    // ...
    // ```
    assert_eq!(
        -3,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoad(
            unused_env(),
            unused_class(),
            handle,
            -1,
            0,
            false,
            1.0
        )
    );
    assert_eq!(
        -3,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHoldNext(
            unused_env(),
            unused_class(),
            handle,
            0,
            -1
        )
    );
    assert_eq!(
        -3,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadNext(
            unused_env(),
            unused_class(),
            handle,
            1,
            false,
            1.0
        )
    );
    assert_eq!(
        -3,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadAgain(
            unused_env(),
            unused_class(),
            handle,
            false,
            1.0
        )
    );
    // What:     The fire-and-forget setters do nothing on the released handle.
    // Why:      They must not panic or touch the freed engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NativeBridge.nativeEnginePause(handle);
    // ...
    // ```
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePause(
        unused_env(),
        unused_class(),
        handle,
    );
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSeek(
        unused_env(),
        unused_class(),
        handle,
        1.0,
    );
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetVolume(
        unused_env(),
        unused_class(),
        handle,
        0.5,
    );
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetNormalizationGain(
        unused_env(),
        unused_class(),
        handle,
        0.5,
    );
    // What:     A second release of the same handle does nothing.
    // Why:      It must not free the engine twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NativeBridge.nativeEngineRelease(handle);
    // ```
    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineRelease(
        unused_env(),
        unused_class(),
        handle,
    );
}

/// Two threads calling the same engine while one releases it are all answered safely.
#[test]
fn two_threads_calling_while_the_engine_is_released_are_refused() {
    // What:     `nativeEngineCreate` gives the handle both threads share.
    // Why:      Kotlin uses one handle from the main thread and a worker; the guard must hold for both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = NativeBridge.nativeEngineCreate();
    // ```
    let handle: i64 = Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineCreate(
        unused_env(),
        unused_class(),
    );
    assert_ne!(handle, 0, "the test engine starts");
    // What:     `std::sync::Barrier::new(3)` holds the main thread and two callers until all three start together.
    // Why:      The calls and the release overlap rather than running one after another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Barrier(3);
    // ```
    let start: std::sync::Barrier = std::sync::Barrier::new(3);
    // What:     `std::thread::scope` joins both caller threads before the block ends.
    // Why:      The test checks the handle after every caller has finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all([caller, caller, release()]);
    // ```
    std::thread::scope(|scope| {
        for _ in 0..2 {
            // What:     Each caller thread waits for the barrier and calls the handle many times.
            // Why:      Its calls overlap the other caller and the release on another thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // scope.spawn(() => { start.wait(); for (...) { ... } });
            // ```
            scope.spawn(|| {
                start.wait();
                for _ in 0..200 {
                    // What:     `nativeEnginePositionSec` answers a finite number whether live or released.
                    // Why:      A freed-memory read could crash or return garbage here.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const second = NativeBridge.nativeEnginePositionSec(handle);
                    // ```
                    let second: f64 =
                        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePositionSec(
                            unused_env(),
                            unused_class(),
                            handle,
                        );
                    assert!(second.is_finite(), "a position is a finite number");
                    // What:     `nativeEngineSetVolume` and `nativeEnginePlayWhenReady` run alongside it.
                    // Why:      The mutable and reading entries take turns on the same engine.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // NativeBridge.nativeEngineSetVolume(handle, 0.5);
                    // const ready = NativeBridge.nativeEnginePlayWhenReady(handle);
                    // ```
                    Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineSetVolume(
                        unused_env(),
                        unused_class(),
                        handle,
                        0.5,
                    );
                    let _ready: bool =
                        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady(
                            unused_env(),
                            unused_class(),
                            handle,
                        );
                }
            });
        }
        start.wait();
        // What:     `nativeEngineRelease(handle)` removes the engine while the two callers run.
        // Why:      Calls already inside keep their share; later calls must find no engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // NativeBridge.nativeEngineRelease(handle);
        // ```
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineRelease(
            unused_env(),
            unused_class(),
            handle,
        );
    });
    // What:     After both callers finish, the released handle still answers its no-engine values.
    // Why:      No caller can keep the engine visible once the release removed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!NativeBridge.nativeEnginePlayWhenReady(handle));
    // ```
    assert!(
        !Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayWhenReady(
            unused_env(),
            unused_class(),
            handle
        )
    );
    assert_eq!(
        0.0,
        Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePositionSec(
            unused_env(),
            unused_class(),
            handle
        )
    );
}
