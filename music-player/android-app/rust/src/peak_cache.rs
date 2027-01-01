//! JNI entries that read one track's cached true peak and forget it for a re-analysis.

/// Import the JNI error result type used by helper bodies.
use jni::errors::Result as JniResult;
/// Import the JNI class,
///  float array and string wrapper types used by the entries.
use jni::objects::{
    JClass,
    JFloatArray,
    JString,
};
/// Import the JNI primitive and array result types.
use jni::sys::{
    jboolean,
    jfloatArray,
    jint,
    jlong,
};
/// Import the JNI environment wrappers used by every entry point.
use jni::{
    Env,
    EnvUnowned,
};
/// Import the peak kind and decibel conversion used to encode the reply.
use truepeak_core::{
    PeakKind,
    peak_dbtp,
};

/// Import JNI helpers for returning a Java array through a borrowed environment.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the service actor handle and shared reference rebuild.
use crate::service::service_ref;
/// Import the metadata and content-ID helpers shared with the service entries.
use crate::service_jni_support::{
    content_id_from_fd,
    read_listed,
};

/// Number of floats in the reply array (peak in dBTP,
/// peak-kind code and length in seconds).
const PEAK_READING_LEN: usize = 3;
/// Float code for an exact measured peak.
const KIND_CODE_EXACT: f32 = 1.0;
/// Float code for a sampled or estimated peak.
const KIND_CODE_SAMPLED: f32 = 0.0;

/// Encode the peak kind as the float Kotlin decodes.
fn kind_code(kind: PeakKind) -> f32 {
    return match kind {
        PeakKind::Exact => KIND_CODE_EXACT,
        PeakKind::Sampled => KIND_CODE_SAMPLED,
    };
}

/// Helper body allocating the peak reply array.
struct PeakReplyBody<'a> {
    /// Peak value and kind code to copy into the array.
    slots: &'a [f32; PEAK_READING_LEN],
}

/// Copy the peak reply values into a Java float array.
impl<'local> JniBody<'local, JFloatArray<'local>> for PeakReplyBody<'_> {
    /// Build the Java float array for this reply.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JFloatArray<'local>> {
        return Ok(peak_array(env, self.slots));
    }
}

/// Allocate and fill the Java float array holding the peak reply.
fn peak_array<'local>(
    env: &mut Env<'local>,
    slots: &[f32; PEAK_READING_LEN],
) -> JFloatArray<'local> {
    let array = match JFloatArray::new(env, PEAK_READING_LEN) {
        Ok(array) => array,
        Err(error) => {
            tracing::warn!(cause = %error, "peek peak: could not allocate the reply array");
            return JFloatArray::default();
        }
    };
    if let Err(error) = array.set_region(env, 0, slots) {
        tracing::warn!(cause = %error, "peek peak: could not fill the reply array");
        return JFloatArray::default();
    }
    return array;
}

/// Read the cached peak of one track without decoding audio.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativePeekPeak<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloatArray {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("peek peak: null service handle; no peak");
        return JFloatArray::default().into_raw();
    };
    let Some(request) = read_listed(
        &mut env,
        "nativePeekPeak",
        &unit,
        &folder,
        &name,
        size,
        mtime_ns,
    ) else {
        return JFloatArray::default().into_raw();
    };
    let Some(decision) = service.get(request.unit, request.listed) else {
        return JFloatArray::default().into_raw();
    };
    let slots: [f32; PEAK_READING_LEN] = [
        peak_dbtp(f64::from(decision.measured_peak)) as f32,
        kind_code(decision.peak_kind()),
        decision.duration_secs as f32,
    ];
    let reply = run_with_env(
        &mut env,
        "nativePeekPeak reply",
        PeakReplyBody {
            slots: &slots,
        },
    )
    .unwrap_or_default();
    return reply.into_raw();
}

/// Write a `Forgotten` tombstone for one track so its next resolve re-measures it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeInvalidateTrack<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    unit: JString<'local>,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jboolean {
    let Some(service) = service_ref(handle) else {
        return false;
    };
    let Some(request) = read_listed(
        &mut env,
        "nativeInvalidateTrack",
        &unit,
        &folder,
        &name,
        size,
        mtime_ns,
    ) else {
        return false;
    };
    let Some(cid) = content_id_from_fd(fd, &request.listed.name, request.listed.size) else {
        return false;
    };
    return service.forget(request.unit, request.listed, cid);
}
