//! The entry Kotlin calls when a card or drive is announced as leaving.

/// The closing itself.
use crate::files_on_a_leaving_volume::close_files_under;
/// Reads a Java string and turns a failure into a log line.
use crate::jni_call::{
    ReadJavaString,
    run_with_env,
};
/// The environment a native method is called with.
use jni::EnvUnowned;
/// The Java class and string arguments as Rust sees them.
use jni::objects::{
    JClass,
    JString,
};
/// Java's 32-bit integer.
use jni::sys::{
    jboolean,
    jint,
    jlong,
};
/// The owned path type.
use std::path::PathBuf;

/// Closes every open file under `folder`,
/// a volume's mount folder,
/// without waiting for any of them.
/// Answers how many there were,
/// or -1 when the folder's name could not be read.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeCloseFilesUnder<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    folder: JString<'local>,
) -> jint {
    let body = ReadJavaString {
        text: &folder,
    };
    let Some(folder_text) = run_with_env(&mut env, "nativeCloseFilesUnder", body) else {
        return -1;
    };
    // An empty or relative folder would match nothing that is meant.
    let mount_folder = PathBuf::from(folder_text);
    if !mount_folder.is_absolute() || mount_folder.parent().is_none() {
        return -1;
    }
    let closing = close_files_under(&[mount_folder]);
    // More files than a 32-bit number holds cannot be open; the largest stands for it.
    return jint::try_from(closing.files).unwrap_or(jint::MAX);
}

/// Whether the engine's loaded track still reads from a file under `folder`.
/// Unsure answers yes:
/// pausing a track
/// that could have gone on costs a press of Play,
/// and going on without a file ends it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineNeedsFilesUnder<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    folder: JString<'local>,
) -> jboolean {
    // What:     `held_engine(handle)` looks the handle up in the table of living engines;
    //           a zero or released handle finds none.
    // Why:      A released handle answers no before any Java string is read or memory is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = engines.get(handle);
    // if (!held) return false;
    // ```
    let Some(held) = crate::engine_handles_by_number::held_engine(handle) else {
        return false;
    };
    let body = ReadJavaString {
        text: &folder,
    };
    let Some(folder_text) = run_with_env(&mut env, "nativeEngineNeedsFilesUnder", body) else {
        return true;
    };
    // What:     `held.lock()` takes the living engine for the length of this call.
    // Why:      The guard keeps other calls on this engine out until it drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engine = held.lock();
    // ```
    let engine = held.lock();
    return engine.needs_files_under(&PathBuf::from(folder_text));
}
