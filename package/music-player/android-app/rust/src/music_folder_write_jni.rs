//! JNI entries for the two things the app sends to be written:
//! a measured level and the listening place.
//!
//! What:
//! each reads its Java values,
//! sends them to the owner's thread and returns at once.
//! Why:
//! measuring and playback must never wait for the folder.

/// The JNI environment and value types.
use jni::{
    Env,
    EnvUnowned,
    objects::{
        JClass,
        JString,
    },
    sys::{
        jbyte,
        jdouble,
        jfloat,
        jlong,
    },
};
/// The JNI body trait and panic-safe runner.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// The wire byte of a level's kind.
use crate::music_folder_jni_event_result::kind_from_code;
/// The shapes of the two writes.
use crate::music_folder_library_requests::{
    Measured,
    Place,
};
/// The lookup of an owner by its number.
use crate::music_folder_owners_by_handle::owner;
/// The measured gain shape.
use truepeak_core::Decision;

/// Body sending one measured level to the owner.
struct RecordMeasuredBody<'a, 'local> {
    /// Owner's number.
    handle: jlong,
    /// Track address.
    track_uri: &'a JString<'local>,
    /// Everything about the file and the measurement except the address.
    size: jlong,
    /// Modification time in nanoseconds.
    time_nanos: jlong,
    /// The measurement.
    decision: Decision,
}

/// Read the address and send.
impl<'local> JniBody<'local, ()> for RecordMeasuredBody<'_, 'local> {
    /// Convert and send without waiting.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<()> {
        let Some(held) = owner(self.handle) else {
            return Ok(());
        };
        held.record_measured(Measured {
            track_uri: self.track_uri.try_to_string(env)?,
            size: u64::try_from(self.size).unwrap_or(0),
            time_nanos: i128::from(self.time_nanos),
            decision: self.decision,
            content_id: None,
        });
        return Ok(());
    }
}

/// Hold one measured level for the next flush.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderRecordMeasured<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    track_uri: JString<'local>,
    size: jlong,
    time_nanos: jlong,
    duration_secs: jdouble,
    gain: jfloat,
    measured_peak: jfloat,
    kind: jbyte,
) {
    let body = RecordMeasuredBody {
        handle,
        track_uri: &track_uri,
        size,
        time_nanos,
        decision: Decision {
            gain,
            kind: kind_from_code(kind as u8),
            measured_peak,
            duration_secs,
        },
    };
    let _ = run_with_env(&mut env, "nativeMusicFolderRecordMeasured", body);
}

/// Body sending the listening place to the owner.
struct WritePlaceBody<'a, 'local> {
    /// Owner's number.
    handle: jlong,
    /// Track address.
    track_uri: &'a JString<'local>,
    /// Position in seconds.
    position_secs: jdouble,
    /// Caller's time of writing in nanoseconds since 1970.
    written_at_nanos: jlong,
}

/// Read the address and send.
impl<'local> JniBody<'local, ()> for WritePlaceBody<'_, 'local> {
    /// Convert and send without waiting.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<()> {
        let Some(held) = owner(self.handle) else {
            return Ok(());
        };
        held.write_listening_state(Place {
            track_uri: self.track_uri.try_to_string(env)?,
            position_secs: self.position_secs,
            written_at_nanos: i128::from(self.written_at_nanos),
        });
        return Ok(());
    }
}

/// Write the last track and position.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderWriteListeningState<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    track_uri: JString<'local>,
    position_secs: jdouble,
    written_at_nanos: jlong,
) {
    let body = WritePlaceBody {
        handle,
        track_uri: &track_uri,
        position_secs,
        written_at_nanos,
    };
    let _ = run_with_env(&mut env, "nativeMusicFolderWriteListeningState", body);
}
