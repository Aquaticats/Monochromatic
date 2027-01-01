//! The entries Kotlin calls to take and await the interrupt of the volume service.
//!
//! On a computer's JVM they answer no:
//! the JVM uses `SIGINT` itself,
//! to run its shutdown.

/// Import the environment a native method is called with.
/// What:
///     `EnvUnowned` is Java's handle for the calling thread,
/// not yet opened for use.
/// Why:
///     Java passes it first;
/// these entries touch no Java object,
/// so they leave it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart: a TS function needs no handle of its runtime
/// ```
use jni::EnvUnowned;
/// Import the class argument of a static native method.
/// What:
///     `JClass` is the Java class a static method was called on.
/// Why:
///     Java passes it to every static native method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a static method's own class
/// ```
use jni::objects::JClass;
/// Import Java's true or false.
/// What:
///     `jboolean` is the type a Java `boolean` arrives and leaves as.
/// Why:
///     Both entries answer yes or no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `boolean`
/// ```
use jni::sys::jboolean;

/// Takes the interrupt instead of being ended by it.
/// Answers whether it is taken,
/// and so whether waiting for it makes sense.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTakeInterrupts<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jboolean {
    // `#[cfg(..)]` compiles the line below it for that system only.
    #[cfg(target_os = "android")]
    return crate::interrupt_from_volume_service::take_interrupts();
    #[cfg(not(target_os = "android"))]
    return false;
}

/// Waits for the next interrupt.
/// Answers false when none will ever be told.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeWaitForInterrupt<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jboolean {
    #[cfg(target_os = "android")]
    return crate::interrupt_from_volume_service::wait_for_interrupt();
    #[cfg(not(target_os = "android"))]
    return false;
}
