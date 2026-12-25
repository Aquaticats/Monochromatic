//! Measuring one track for a folder that keeps its own levels,
//! and keeping a measured level privately when that folder refuses it.
//!
//! What:
//!     both calls are made by Kotlin through JNI (the bridge between Java code and native code).
//! Why:
//!      `nativeWarmTrack` writes what it measures into the private cache,
//!           and a folder that can be written must be the only place for levels.

/// Import the calling convention types.
/// What:
///     `Env` is the handle for calling into Java,
///     `EnvUnowned` is that handle as Java first passes it,
///     `JClass`,
///     `JString` and `JDoubleArray` are references to a Java class,
///     string and `double[]`.
/// Why:
///     both exported functions take and return these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a TS caller passes values directly.
/// ```
use jni::{
    Env,
    EnvUnowned,
    objects::{
        JClass,
        JDoubleArray,
        JString,
    },
    sys::{
        jdouble,
        jfloat,
        jint,
        jlong,
    },
};
/// Import the helper that runs a body with a usable `Env`.
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWithEnv, type JniBody } from './jni_call';
/// ```
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the two conversions between decision kinds and the byte Kotlin holds.
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kindCode, kindFromCode } from './music_folder_jni_event_result';
/// ```
use crate::music_folder_jni_event_result::{
    kind_code,
    kind_from_code,
};
/// Import the private cache's service lookup.
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceRef } from './service';
/// ```
use crate::service::service_ref;
/// Import the descriptor helpers the private cache measures with.
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentIdFromFd, probeInputsFromFd, readListed } from './service_jni_support';
/// ```
use crate::service_jni_support::{
    content_id_from_fd,
    probe_inputs_from_fd,
    read_listed,
};
/// Import the decoder and the level decision.
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as decode from './decode';
/// import * as truepeak from './truepeak';
/// ```
use crate::{
    decode,
    truepeak,
};
/// Import the measured level itself.
/// What:
///     `Decision` is the shared core's record of gain,
///     kind,
///     peak and length.
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision } from 'truepeak-core';
/// ```
use truepeak_core::Decision;

/// Bits of one part of a content identity in the reply;
/// a Java double holds that many exactly.
const IDENTITY_PART_BITS: u32 = 32;
/// Parts the 128-bit content identity is handed over in.
const IDENTITY_PARTS: u32 = 4;
/// Values of one measuring reply:
/// gain,
/// kind,
/// peak,
/// length,
/// then the content identity from its highest part.
const MEASURE_REPLY_VALUES: usize = 4 + IDENTITY_PARTS as usize;

/// The content identity as the doubles of a reply,
/// highest part first;
/// no number where the file could not be read.
/// Why:
///     the private cache names a file by this identity,
///     and taking it here means the file is not opened again if the folder refuses the level.
fn identity_parts(content: Option<u128>) -> [f64; IDENTITY_PARTS as usize] {
    let mut parts: [f64; IDENTITY_PARTS as usize] = [f64::NAN; IDENTITY_PARTS as usize];
    let Some(identity) = content else {
        return parts;
    };
    for (index, part) in (0..IDENTITY_PARTS).rev().zip(parts.iter_mut()) {
        // What:     `as u32` keeps the lowest bits of the shifted number.
        *part = f64::from((identity >> (index * IDENTITY_PART_BITS)) as u32);
    }
    return parts;
}

/// Measure an open file and keep nothing.
/// What:
///     `Option<Decision>` is TS's `Decision | undefined`;
///     `full` asks for the whole file instead of an estimate.
/// Why:
///     the caller decides where the level is written.
fn measure(
    fd: jint,
    name: &str,
    size: u64,
    full: bool,
) -> Option<Decision> {
    // What:     `match` unpacks success (`Ok`) or failure (`Err`), like try and catch.
    let source = match decode::open_borrowed_fd_for_measuring(fd) {
        Ok(source) => source,
        Err(error) => {
            tracing::warn!(fd, cause = %error, "could not open a file to measure it");
            return None;
        }
    };
    let resolved = if full {
        truepeak::resolve_full(source)
    } else {
        // What:     the estimate is chosen with what the file's name and bytes say about it.
        tracing::debug!(name, "estimating a level");
        let (provenance, bones) = probe_inputs_from_fd(fd, size);
        truepeak::resolve_current_with_probe_inputs(source, provenance, bones.as_deref())
    };
    // What:     `match` logs a failed measurement and answers nothing, or hands the decision back.
    // Why:      The caller decides where a successful level is written; a failure leaves the level out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return resolved; } catch (error) { console.warn(error); return undefined; }
    // ```
    return match resolved {
        Ok(decision) => Some(decision),
        Err(error) => {
            tracing::warn!(cause = %error, "could not measure a file");
            None
        }
    };
}

/// The values of one `nativeMeasureTrack` call.
struct MeasureBody<'a, 'local> {
    /// The open file.
    fd: jint,
    /// Its name,
    /// which tells the format.
    name: &'a JString<'local>,
    /// Its size in bytes.
    size: jlong,
    /// Whether the whole file is measured.
    full: bool,
}

/// How the call runs once Java's environment is usable.
impl<'local> JniBody<'local, JDoubleArray<'local>> for MeasureBody<'_, 'local> {
    /// Measure and build the reply array.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<JDoubleArray<'local>> {
        // What:     `?` returns early with the error.
        let name: String = self.name.try_to_string(env)?;
        let size: u64 = u64::try_from(self.size).unwrap_or(0);
        // What:     `let ... else` leaves early when there is no decision.
        let Some(decision) = measure(self.fd, &name, size, self.full) else {
            return Ok(JDoubleArray::default());
        };
        let mut values: [f64; MEASURE_REPLY_VALUES] = [f64::NAN; MEASURE_REPLY_VALUES];
        values[..4].copy_from_slice(&[
            f64::from(decision.gain),
            f64::from(kind_code(decision.kind)),
            f64::from(decision.measured_peak),
            decision.duration_secs,
        ]);
        // What:     positioned reads through the same descriptor; the decoder's place in the file is not moved.
        values[4..].copy_from_slice(&identity_parts(content_id_from_fd(self.fd, &name, size)));
        let reply = env.new_double_array(values.len())?;
        reply.set_region(env, 0, &values)?;
        return Ok(reply);
    }
}

/// Measure the track open on `fd` without touching any cache.
/// What:
///     `extern "system"` with `no_mangle` is the form Java can call by name.
/// Why:
///     the music folder's file is filled from the answer.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMeasureTrack<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    fd: jint,
    name: JString<'local>,
    size: jlong,
    full: jni::sys::jboolean,
) -> jni::sys::jdoubleArray {
    let body = MeasureBody {
        fd,
        name: &name,
        size,
        full,
    };
    // What:     `unwrap_or_default` answers a null reference when the body failed.
    return run_with_env(&mut env, "nativeMeasureTrack", body)
        .unwrap_or_default()
        .into_raw();
}

/// Put a level the folder refused into the private cache.
/// Why:
///     a write that failed must not cost the measuring,
///     and the private cache names a file by its content,
///     which the measuring handed over as two halves,
///     so no file is opened here.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeStoreMeasured<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    content_high: jlong,
    content_low: jlong,
    unit: JString<'local>,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
    gain: jfloat,
    kind: jni::sys::jbyte,
    measured_peak: jfloat,
    duration_secs: jdouble,
) {
    let Some(service) = service_ref(handle) else {
        return;
    };
    let Some(request) = read_listed(&mut env, "nativeStoreMeasured", &unit, &folder, &name, size, mtime_ns) else {
        return;
    };
    // What:     `as u64` takes a Java long's bits as they are.
    let content: u128 = (u128::from(content_high as u64) << u64::BITS) | u128::from(content_low as u64);
    service.await_unlocked();
    service.put(
        request.unit,
        request.listed,
        content,
        Decision {
            gain,
            kind: kind_from_code(kind as u8),
            measured_peak,
            duration_secs,
        },
        false,
    );
}
