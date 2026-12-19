//! JNI entries that read one track's cached true peak and forget it for a re-analysis.

use jni::errors::Result as JniResult;
use jni::objects::{
    JClass,
    JFloatArray,
    JString,
};
use jni::sys::{
    jboolean,
    jfloatArray,
    jint,
    jlong,
};
use jni::{
    Env,
    EnvUnowned,
};
use truepeak_core::{
    PeakKind,
    peak_dbtp,
};

use crate::jni_call::{
    JniBody,
    run_with_env,
};
use crate::service::service_ref;
use crate::service_jni::{
    content_id_from_fd,
    read_listed,
};

const PEAK_READING_LEN: usize = 2;
const KIND_CODE_EXACT: f32 = 1.0;
const KIND_CODE_SAMPLED: f32 = 0.0;

fn kind_code(kind: PeakKind) -> f32 {
    return match kind {
        PeakKind::Exact => KIND_CODE_EXACT,
        PeakKind::Sampled => KIND_CODE_SAMPLED,
    };
}

struct PeakReplyBody<'a> {
    slots: &'a [f32; PEAK_READING_LEN],
}

impl<'local> JniBody<'local, JFloatArray<'local>> for PeakReplyBody<'_> {
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JFloatArray<'local>> {
        return Ok(peak_array(env, self.slots));
    }
}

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
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloatArray {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("peek peak: null service handle; no peak");
        return JFloatArray::default().into_raw();
    };
    let Some(listed) = read_listed(&mut env, "nativePeekPeak", &folder, &name, size, mtime_ns)
    else {
        return JFloatArray::default().into_raw();
    };
    let Some(decision) = service.get(listed) else {
        return JFloatArray::default().into_raw();
    };
    let slots: [f32; PEAK_READING_LEN] = [
        peak_dbtp(f64::from(decision.measured_peak)) as f32,
        kind_code(decision.peak_kind()),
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
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jboolean {
    let Some(service) = service_ref(handle) else {
        return false;
    };
    let Some(listed) =
        read_listed(&mut env, "nativeInvalidateTrack", &folder, &name, size, mtime_ns)
    else {
        return false;
    };
    let Some(cid) = content_id_from_fd(fd, &listed.name, listed.size) else {
        return false;
    };
    return service.forget(listed, cid);
}
