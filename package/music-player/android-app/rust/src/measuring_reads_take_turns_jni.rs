//! The entry Kotlin calls so that a thread's measuring reads take turns.

/// What:
///     `EnvUnowned` is the handle to the Java side that a native call gets,
///     `JClass` the class it was called on.
/// Why:
///     Java passes both to every static native method,
///     though this one uses neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// ```
use jni::{
    EnvUnowned,
    objects::JClass,
};

/// Called by each measuring thread of either job before it opens a file to measure.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeGiveWayOnThisThread<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) {
    crate::measuring_reads_take_turns::give_way_on_this_thread();
}
