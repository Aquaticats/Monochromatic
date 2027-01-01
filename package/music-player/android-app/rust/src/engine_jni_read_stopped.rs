//! The entry Kotlin asks whether a failed read stopped the sound.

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
///     The live table's handle number needs 64 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: bigint.
/// ```
use jni::sys::jlong;

/// What:
///      JNI entry taking the engine `handle: jlong` (a 64-bit number naming the living engine)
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
    // Why:      The guard keeps other calls on this engine out until it drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engineRef = held.lock();
    // ```
    let engine_ref = held.lock();
    return engine_ref.read_stopped();
}
