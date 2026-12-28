//! JNI export for the shared app-volume factor used by the settings slider.
//!
//! What:
//! `nativeGainOfAppVolume` hands Kotlin the factor from `truepeak_core::app_volume`,
//! so the Android app never grows a second copy of the cube formula.
//! Why:
//! the desktop and Android apps have to sound alike at every percentage.
//!
//! The export compiles on the host too so Robolectric tests load the same symbol the phone runs.

/// Import the shared app-volume rule and its right-end percentage.
/// What:
///     `FULL_APP_VOLUME` is the shared slider maximum (`100`),
///     and `gain_of_app_volume` is the one cube rule both apps call.
///     Its siblings `CEILING` and `UNMEASURED_START_GAIN` belong to the per-track gain,
/// not this slider.
/// Why:
///     the JNI entry clamps the Kotlin integer to the shared range and returns the shared factor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_APP_VOLUME, gainOfAppVolume } from "truepeak-core/app_volume";
/// ```
use truepeak_core::app_volume::{
    FULL_APP_VOLUME,
    gain_of_app_volume,
};

/// Import the JNI environment handle the JVM passes to every native method.
/// What:
///     `EnvUnowned` is the per-call environment pointer;
///     siblings `Env` are the borrowed wrapper only JNI calls need.
/// Why:
///     every JNI function takes one,
/// even when it does no JVM call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvUnowned = unknown;
/// ```
use jni::EnvUnowned;
/// Import the JNI class handle and the `jfloat` / `jint` aliases.
/// What:
///     `JClass` is the borrowed handle to the Java class,
///     `jint` is Java's signed 32-bit integer,
///     and `jfloat` is Java's 32-bit float.
///     Siblings `jlong` / `jdouble` are wider and unused for a percentage and a gain.
/// Why:
///     the JVM calls this function through the `NativeBridge` class and expects those exact widths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JClass = number;
/// type jint = number;
/// type jfloat = number;
/// ```
use jni::objects::JClass;
/// Import the JVM primitive aliases used in the signature.
/// What:
///     `jfloat` is the returned 32-bit float,
///     and `jint` is the received percentage;
///     siblings `jdouble` and `jlong` would not match Kotlin's `Int` and `Float`.
/// Why:
///     JNI symbol matching needs the JVM ABI types on the Rust side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type jfloat = number;
/// type jint = number;
/// ```
use jni::sys::{
    jfloat,
    jint,
};

/// Return the shared gain factor for a whole percentage.
///
/// What:
///     `Java_dev_monochromatic_musicplayer_NativeBridge_nativeGainOfAppVolume` reads one 32-bit percentage,
///     clamps it to `0..=FULL_APP_VOLUME`,
///     and returns `truepeak_core::app_volume::gain_of_app_volume` as a 32-bit float.
/// Why:
///     Settings calls this as the slider moves and at start,
///     and the shared Rust function is the only place the cube is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeGainOfAppVolume(_env: EnvUnowned, _class: JClass, percent: number): number {
///   return gainOfAppVolume(Math.min(100, Math.max(0, percent)));
/// }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeGainOfAppVolume<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    percent: jint,
) -> jfloat {
    // What:     `percent.clamp(0, i32::from(FULL_APP_VOLUME)) as u8` bounds the JVM integer
    //           to the slider's range and narrows it to the `u8` the shared function takes.
    // Why:      a negative saved or passed value never wraps to a loud percentage, while a value
    //           above 100 counts as 100 as the shared constant says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bounded: number = Math.min(100, Math.max(0, percent));
    // ```
    let bounded: u8 = percent.clamp(0, i32::from(FULL_APP_VOLUME)) as u8;
    // What:     `gain_of_app_volume(bounded)` returns the shared linear factor for that percentage.
    // Why:      the returned `f32` is already JNI's `jfloat`, so the JVM gets the exact shared value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return gainOfAppVolume(bounded);
    // ```
    return gain_of_app_volume(bounded);
}
