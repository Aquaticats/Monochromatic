//! JNI entries through which Kotlin asks the music-folder owner,
//! and hands levels to the cache service.
//!
//! What:
//! `nativeMusicFolderEvent` is called in a loop by the one thread made for reading answers;
//! every other entry sends and returns at once;
//! `nativeSetMusicFolderLevels` hands levels to the encrypted cache service's gain table.
//! Why:
//! the owner's thread holds the shared library,
//! so a hanging provider never blocks the main thread,
//! the cache actor or a track start.

/// Import the JNI environment types and value wrappers.
use jni::{
    Env,
    EnvUnowned,
    objects::{
        JClass,
        JObjectArray,
        JString,
    },
    sys::{
        jboolean,
        jbyte,
        jdouble,
        jfloat,
        jlong,
    },
    objects::JFloatArray,
};
/// Import the JNI body trait and panic-safe runner.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the lookup of an owner by its number.
use crate::music_folder_owners_by_handle::owner;
/// Import the event result builders.
use crate::music_folder_jni_event_result::{
    event_result_object,
    kind_from_code,
};
/// Import the shapes of the two writes.
use crate::music_folder_library_requests::{
    Measured,
    Place,
};
/// Import the measured gain shape.
use truepeak_core::Decision;
/// Import the service reference helper.
use crate::service::service_ref;
/// Import the actor level shape.
use crate::service_actor_music_folder::MusicFolderLevel;
/// Import the look's shapes.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Read a Java string array into owned strings.
fn read_strings(
    env: &mut Env<'_>,
    array: &JObjectArray<'_, JString<'_>>,
) -> jni::errors::Result<Vec<String>> {
    let length: usize = array.len(env)?;
    let mut out: Vec<String> = Vec::with_capacity(length);
    for index in 0..length {
        let element: JString = array.get_element(env, index)?;
        out.push(element.try_to_string(env)?);
    }
    return Ok(out);
}

/// Read a Java long array into owned numbers.
fn read_longs(
    env: &mut Env<'_>,
    array: &jni::objects::JLongArray<'_>,
) -> jni::errors::Result<Vec<i64>> {
    let length: usize = array.len(env)?;
    let mut out: Vec<i64> = vec![0_i64; length];
    array.get_region(env, 0, &mut out)?;
    return Ok(out);
}

/// Read a Java float array into owned numbers.
fn read_floats(
    env: &mut Env<'_>,
    array: &jni::objects::JFloatArray<'_>,
) -> jni::errors::Result<Vec<f32>> {
    let length: usize = array.len(env)?;
    let mut out: Vec<f32> = vec![0.0_f32; length];
    array.get_region(env, 0, &mut out)?;
    return Ok(out);
}

/// Body waiting for the next answer and building its result object.
struct NextEventBody {
    /// Owner's number.
    handle: jlong,
}

/// Run the wait on the calling thread.
impl<'local> JniBody<'local, jobject> for NextEventBody {
    /// Wait for one answer and build the Kotlin result,
    /// or null when none can come.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<jobject> {
        // This share keeps the owner alive while waiting, also when it is released meanwhile.
        let Some(held) = owner(self.handle) else {
            return Ok(std::ptr::null_mut());
        };
        let Some(next_event) = held.wait_event() else {
            return Ok(std::ptr::null_mut());
        };
        let object = event_result_object(env, next_event)?;
        return Ok(object.into_raw());
    }
}

/// Wait for the next answer of one music-folder owner.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderEvent<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jobject {
    let body = NextEventBody {
        handle,
    };
    return run_with_env(&mut env, "nativeMusicFolderEvent", body).unwrap_or(std::ptr::null_mut());
}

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

/// Body sending one look to the worker.
struct SendLookBody<'a, 'local> {
    /// Worker handle borrowed for the duration of the call.
    handle: jlong,
    /// Relative paths of the walk's files.
    paths: &'a JObjectArray<'local, JString<'local>>,
    /// Byte sizes aligned with the paths.
    sizes: &'a jni::objects::JLongArray<'local>,
    /// Modification times in nanoseconds (Kotlin converts the walk's milliseconds) aligned with the paths.
    times: &'a jni::objects::JLongArray<'local>,
    /// Whether the walk ended without an error.
    ended: jboolean,
}

/// Run one look request and send it without waiting.
impl<'local> JniBody<'local, ()> for SendLookBody<'_, 'local> {
    /// Convert the walk arrays and send the look request.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<()> {
        let Some(held) = owner(self.handle) else {
            return Ok(());
        };
        let paths = read_strings(env, self.paths)?;
        let sizes = read_longs(env, self.sizes)?;
        let times = read_longs(env, self.times)?;
        let mut files: Vec<ObservedFile> = Vec::with_capacity(paths.len());
        for (index, path) in paths.iter().enumerate() {
            files.push(ObservedFile {
                path: path.as_bytes().to_vec(),
                size: u64::try_from(sizes.get(index).copied().unwrap_or(0)).unwrap_or(0),
                time_nanos: i128::from(times.get(index).copied().unwrap_or(0)),
            });
        }
        let look = FolderLook {
            opened_folder: Vec::new(),
            files,
            ended_without_error: self.ended,
        };
        let day: u32 = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| return duration.as_secs() / 86_400)
            .unwrap_or(0)) as u32;
        held.send_look(look, day);
        return Ok(());
    }
}

/// Send one unseen walk's observed files to the worker as a look.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderLook<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    paths: JObjectArray<'local, JString<'local>>,
    sizes: jni::objects::JLongArray<'local>,
    times: jni::objects::JLongArray<'local>,
    ended: jboolean,
) {
    let body = SendLookBody {
        handle,
        paths: &paths,
        sizes: &sizes,
        times: &times,
        ended,
    };
    let _ = run_with_env(&mut env, "nativeMusicFolderLook", body);
}

/// Send one facts flush request to the worker.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderFlush<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if let Some(held) = owner(handle) {
        held.send_flush();
    }
}

/// Body reading level arrays and queueing them into the service gain table.
struct SetLevelsBody<'a, 'local> {
    /// Service handle borrowed for the duration of the call.
    handle: jlong,
    /// Track addresses aligned with the levels.
    uris: &'a JObjectArray<'local, JString<'local>>,
    /// Gains aligned with the addresses.
    gains: &'a JFloatArray<'local>,
    /// Kind bytes aligned with the addresses.
    kinds: &'a jni::objects::JByteArray<'local>,
}

/// Run level decoding and queue it for the cache actor.
impl<'local> JniBody<'local, ()> for SetLevelsBody<'_, 'local> {
    /// Decode the arrays and push one actor read.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<()> {
        let Some(service) = service_ref(self.handle) else {
            return Ok(());
        };
        let uris = read_strings(env, self.uris)?;
        let gains = read_floats(env, self.gains)?;
        let kinds: Vec<u8> = env.convert_byte_array(self.kinds)?;
        let mut levels: Vec<MusicFolderLevel> = Vec::with_capacity(uris.len());
        for (index, uri) in uris.into_iter().enumerate() {
            let Some(gain) = gains.get(index).copied() else {
                continue;
            };
            if gain.is_nan() {
                continue;
            }
            let code = kinds.get(index).copied().unwrap_or(2);
            levels.push(MusicFolderLevel {
                uri,
                gain,
                kind: kind_from_code(code),
            });
        }
        service.record_music_folder_levels(levels);
        return Ok(());
    }
}

/// Body reading track addresses and queueing their removal from the service gain table.
struct ForgetLevelsBody<'a, 'local> {
    /// Service handle borrowed for the duration of the call.
    handle: jlong,
    /// Track addresses whose old levels must leave the table.
    uris: &'a JObjectArray<'local, JString<'local>>,
}

/// Run forget-address decoding and queue it for the cache actor.
impl<'local> JniBody<'local, ()> for ForgetLevelsBody<'_, 'local> {
    /// Decode the addresses and push one actor read.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<()> {
        let Some(service) = service_ref(self.handle) else {
            return Ok(());
        };
        let uris = read_strings(env, self.uris)?;
        service.forget_music_folder_levels(uris);
        return Ok(());
    }
}

/// Queue removal of music-folder levels the look found changed.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeForgetMusicFolderLevels<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uris: JObjectArray<'local, JString<'local>>,
) {
    let body = ForgetLevelsBody {
        handle,
        uris: &uris,
    };
    let _ = run_with_env(&mut env, "nativeForgetMusicFolderLevels", body);
}

/// Queue music-folder levels into the encrypted cache service's gain table.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeSetMusicFolderLevels<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uris: JObjectArray<'local, JString<'local>>,
    gains: JFloatArray<'local>,
    kinds: jni::objects::JByteArray<'local>,
) {
    let body = SetLevelsBody {
        handle,
        uris: &uris,
        gains: &gains,
        kinds: &kinds,
    };
    let _ = run_with_env(&mut env, "nativeSetMusicFolderLevels", body);
}

/// Import the raw JVM object pointer returned to Kotlin.
use jni::sys::jobject;
