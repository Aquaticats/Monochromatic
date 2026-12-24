//! The entry Kotlin asks whether a failed read stopped the sound.

/// Import the engine.
/// What:
///     `Engine` is this crate's playing engine,
///     from `engine.rs`.
/// Why:
///     The entry reads its flags through the address Kotlin holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine } from "./engine";
/// ```
use crate::engine::Engine;
/// Import the environment handle of a call from Java.
/// What:
///     `jni` is the most used Rust library for calls between Rust and the Java world;
///     `EnvUnowned` is the handle a call arrives with,
///     not yet usable for calls back.
/// Why:
///     Every entry must accept it,
///     although this one calls nothing back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a native addon receives an env argument.
/// ```
use jni::EnvUnowned;
/// Import the Java class reference.
/// What:
///     `JClass` stands for the Java class the static method belongs to.
/// Why:
///     Java passes it to every static native method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: the class is not passed to a function.
/// ```
use jni::objects::JClass;
/// Import the yes or no of the Java side.
/// What:
///     `jboolean` is the Java boolean as Rust sees it,
///     a plain `bool`;
///     its siblings are `jint`,
///     `jlong` and `jfloat`.
/// Why:
///     The answer is a yes or no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: boolean.
/// ```
use jni::sys::jboolean;
/// Import the 64-bit number of the Java side.
/// What:
///     `jlong` is a signed 64-bit whole number (`i64`),
///     where `jint` is 32-bit.
/// Why:
///     The engine's address needs 64 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: bigint.
/// ```
use jni::sys::jlong;

/// What:
///      JNI entry taking the engine `handle: jlong` (a 64-bit number holding the engine's address)
///      and returning a `jboolean` (a Rust `bool`).
/// Why:
///      Kotlin reads it to know that a failed read stopped the sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nativeEngineReadStopped(handle: number): boolean { ... }
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineReadStopped<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    // Why:      With no engine nothing has stopped.
    if handle == 0 {
        return false;
    }
    // What:     `unsafe { &*(handle as *const Engine) }` turns the number back into a read-only borrow of
    //           the engine; `unsafe` marks that the compiler cannot check the address.
    // Why:      The flags are read through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = handleTable.get(handle);
    // ```
    let engine_ref = unsafe { &*(handle as *const Engine) };
    return engine_ref.read_stopped();
}
