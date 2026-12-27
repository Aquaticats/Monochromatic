//! The entries Kotlin calls to read the next track ahead,
//! and to begin it from the bytes held for it.

/// Import the engine.
/// What:
///     `Engine` is this crate's playing engine,
///     from `engine.rs`.
/// Why:
///     Each entry turns the number Kotlin holds back into the engine and calls one method on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine } from "./engine";
/// ```
use crate::engine::{
    Engine,
    NextLoad,
};
/// Import the environment handle of a call from Java.
/// What:
///     `jni` is the most used Rust library for calls between Rust and the Java world;
///     `EnvUnowned` is the handle a call arrives with.
/// Why:
///     Every entry accepts it.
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
/// Import the Java numbers this file crosses with.
/// What:
///     `jboolean` is a plain `bool`,
///     `jfloat` a 32-bit float,
///     `jint` a 32-bit whole number,
///     `jlong` a 64-bit one.
/// Why:
///     The entries take a file descriptor and a play wish,
///     and answer yes,
/// no or a return code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: boolean, number, bigint.
/// ```
use jni::sys::{
    jboolean,
    jfloat,
    jint,
    jlong,
};
/// Import the number of an open file.
/// What:
///     `RawFd` is the plain integer the system knows an open file by.
/// Why:
///     The descriptor Kotlin hands over becomes an owned `File`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawFd = number;
/// ```
use std::os::fd::RawFd;

/// Takes the file of the track that can come next;
/// a negative descriptor lets any next track go.
/// Answers 0 when the next track is held,
/// 1 when it was refused for want of room or an unfinished playing file,
/// -1 for a bad descriptor,
/// -2 when the descriptor could not be duplicated,
/// -3 for no engine.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineHoldNext<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    token: jlong,
    fd: jint,
) -> jint {
    if handle == 0 {
        return -3;
    }
    let engine_ref = unsafe { &mut *(handle as *mut Engine) };
    if fd < 0 {
        engine_ref.forget_next();
        return 0;
    }
    // The caller keeps the descriptor open for the length of this call.
    let borrowed = unsafe { std::os::fd::BorrowedFd::borrow_raw(fd as RawFd) };
    let owned = match borrowed.try_clone_to_owned() {
        Ok(descriptor) => descriptor,
        Err(error) => {
            tracing::warn!(cause = %error, "could not duplicate the next track's descriptor");
            return -2;
        }
    };
    let token_number = if token > 0 { token.cast_unsigned() } else { 0 };
    if engine_ref.hold_next_file(token_number, std::fs::File::from(owned)) {
        return 0;
    }
    return 1;
}

/// Whether every byte of the playing track is in memory.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEnginePlayingIsWhole<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    if handle == 0 {
        return false;
    }
    // Only the playing file's state is read, so a read-only borrow is enough.
    let engine_ref = unsafe { &*(handle as *const Engine) };
    return engine_ref.playing_is_whole();
}

/// Lets the next track go when its bytes are not whole in memory;
/// a whole next track holds no file and stays.
/// Answers whether a whole next track remains held.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLetGoOfNextIfUnfinished<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jboolean {
    if handle == 0 {
        return false;
    }
    let engine_ref = unsafe { &mut *(handle as *mut Engine) };
    return engine_ref.let_go_of_unfinished_next();
}

/// Whether all of the next track held under `token` is in memory.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineNextIsWhole<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    token: jlong,
) -> jboolean {
    if handle == 0 || token <= 0 {
        return false;
    }
    // Only the token is read, so a read-only borrow is enough.
    let engine_ref = unsafe { &*(handle as *const Engine) };
    return engine_ref.next_is_whole(token.cast_unsigned());
}

/// Plays the next track from the whole bytes held for `token`.
/// Answers 0 for success,
/// -1 when no whole held track waits for that token,
/// -2 when the held track cannot start,
/// -3 for no engine,
/// -4 when the worker is gone,
/// -5 when the held track has no sound.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadNext<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    token: jlong,
    play: jboolean,
    starting_gain: jfloat,
) -> jint {
    if handle == 0 {
        return -3;
    }
    if token <= 0 {
        return -1;
    }
    let engine_ref = unsafe { &mut *(handle as *mut Engine) };
    return match engine_ref.load_next(token.cast_unsigned(), play, starting_gain) {
        NextLoad::Loaded => 0,
        NextLoad::NotHeld => -1,
        NextLoad::Unplayable => -2,
        NextLoad::WorkerGone => -4,
        NextLoad::NoSound => -5,
    };
}

/// Plays the track that plays now again from the bytes already held for it.
/// Answers 0 for success,
/// -1 when its bytes are not there to play again,
/// -3 for no engine,
/// -4 when the worker is gone.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeEngineLoadAgain<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    play: jboolean,
    starting_gain: jfloat,
) -> jint {
    if handle == 0 {
        return -3;
    }
    let engine_ref = unsafe { &mut *(handle as *mut Engine) };
    return match engine_ref.play_again(play, starting_gain) {
        None => -1,
        Some(Ok(())) => 0,
        Some(Err(error)) => {
            tracing::warn!(cause = %error, "could not play the held track again");
            -4
        }
    };
}
