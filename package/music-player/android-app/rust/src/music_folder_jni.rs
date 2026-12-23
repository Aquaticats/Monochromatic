//! JNI entries that open,
//! look and flush the Android music-folder library worker.
//!
//! What:
//! Kotlin polls `nativeMusicFolderWaitOpen` and `nativeMusicFolderEvent` from an IO coroutine;
//! `nativeMusicFolderLook` sends a walk's names,
//! sizes and times without waiting;
//! `nativeSetMusicFolderLevels` hands levels to the encrypted cache service's gain table.
//! Why:
//! the worker thread owns the shared library,
//! so a hanging provider never blocks the main thread,
//! the cache actor or a track start.

/// Import the JNI environment types and value wrappers.
use jni::{
    Env,
    EnvUnowned,
    JValue,
    jni_sig,
    jni_str,
    objects::{
        JClass,
        JObject,
        JObjectArray,
        JString,
    },
    sys::{
        jboolean,
        jlong,
    },
    objects::JFloatArray,
};
/// Import the JNI body trait and panic-safe runner.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the handle type and its reference helper.
use crate::music_folder_cache_jni::folder_handle_ref;
/// Import the worker's event and summary shapes.
use crate::music_folder_library_worker::{
    Event,
    OpenSummary,
};
/// Import the service reference helper and actor level shape.
use crate::service::service_ref;
use crate::service_actor_music_folder::MusicFolderLevel;
/// Import the decision kind and the look's shapes.
use truepeak_core::DecisionKind;
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Map a decision kind into its wire byte so Kotlin can rank levels.
fn kind_code(kind: DecisionKind) -> u8 {
    return match kind {
        DecisionKind::ProbeEstimate => 0_u8,
        DecisionKind::ShortFullScan => 1_u8,
        DecisionKind::FullScanExact => 2_u8,
    };
}

/// Map a wire byte back into a decision kind.
fn kind_from_code(code: u8) -> DecisionKind {
    return match code {
        0 => DecisionKind::ProbeEstimate,
        1 => DecisionKind::ShortFullScan,
        _ => DecisionKind::FullScanExact,
    };
}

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

/// Build a Java string array from owned strings.
fn build_string_array<'local>(
    env: &mut Env<'local>,
    values: &[String],
) -> jni::errors::Result<JObjectArray<'local, JObject<'local>>> {
    let string_class = env.find_class(jni_str!("java/lang/String"))?;
    let empty: JObject = JObject::null();
    let array = env.new_object_array(values.len() as i32, &string_class, &empty)?;
    for (index, value) in values.iter().enumerate() {
        let text = env.new_string(value)?;
        array.set_element(env, index, &text)?;
    }
    return Ok(array);
}

/// Build the Kotlin `MusicFolderOpenResult` for one opening answer.
fn open_result_object<'local>(
    env: &mut Env<'local>,
    result: io::Result<OpenSummary>,
) -> jni::errors::Result<JObject<'local>> {
    let class = env.find_class(jni_str!("dev/monochromatic/musicplayer/MusicFolderOpenResult"))?;
    let object = env.new_object(&class, jni_sig!("()V"), &[])?;
    match result {
        Ok(summary) => {
            let paths: Vec<String> = summary
                .launch_list
                .iter()
                .map(|entry| return String::from_utf8_lossy(&entry.path).into_owned())
                .collect();
            let path_array = build_string_array(env, &paths)?;
            env.set_field(
                &object,
                jni_str!("paths"),
                jni_sig!("[Ljava/lang/String;"),
                JValue::Object(&path_array),
            )?;
            let mut gains: Vec<f32> = vec![f32::NAN; summary.launch_list.len()];
            let mut kinds: Vec<u8> = vec![0_u8; summary.launch_list.len()];
            for (path, level) in &summary.levels {
                let text = String::from_utf8_lossy(path).into_owned();
                if let Some(index) = paths.iter().position(|item| return item == &text) {
                    gains[index] = level.gain;
                    kinds[index] = kind_code(level.kind);
                }
            }
            let gain_array = env.new_float_array(gains.len())?;
            gain_array.set_region(env, 0, &gains)?;
            env.set_field(
                &object,
                jni_str!("gains"),
                jni_sig!("[F"),
                JValue::Object(&gain_array),
            )?;
            let kind_array = env.byte_array_from_slice(&kinds)?;
            env.set_field(
                &object,
                jni_str!("kinds"),
                jni_sig!("[B"),
                JValue::Object(&kind_array),
            )?;
            env.set_field(
                &object,
                jni_str!("damagedStart"),
                jni_sig!("Z"),
                JValue::Bool(summary.damaged_start),
            )?;
            env.set_field(
                &object,
                jni_str!("newerFormat"),
                jni_sig!("Z"),
                JValue::Bool(summary.newer_format),
            )?;
            env.set_field(&object, jni_str!("errorCode"), jni_sig!("I"), JValue::Int(0))?;
        }
        Err(error) => {
            let code: i32 = match error.kind() {
                io::ErrorKind::NotFound => 1,
                io::ErrorKind::PermissionDenied => 4,
                _ => 9,
            };
            env.set_field(&object, jni_str!("errorCode"), jni_sig!("I"), JValue::Int(code))?;
        }
    }
    return Ok(object);
}

/// Build the Kotlin `MusicFolderLookResult` for one worker event.
fn event_result_object<'local>(
    env: &mut Env<'local>,
    event: Event,
) -> jni::errors::Result<JObject<'local>> {
    let class = env.find_class(jni_str!("dev/monochromatic/musicplayer/MusicFolderLookResult"))?;
    let object = env.new_object(&class, jni_sig!("()V"), &[])?;
    match event {
        Event::Opened { .. } => {
            env.set_field(&object, jni_str!("errorCode"), jni_sig!("I"), JValue::Int(0))?;
        }
        Event::Looked {
            levels,
            written,
            failure_kind,
        } => {
            let paths: Vec<String> = levels
                .iter()
                .map(|(path, _level)| return String::from_utf8_lossy(path).into_owned())
                .collect();
            let path_array = build_string_array(env, &paths)?;
            env.set_field(
                &object,
                jni_str!("paths"),
                jni_sig!("[Ljava/lang/String;"),
                JValue::Object(&path_array),
            )?;
            let gains: Vec<f32> = levels.iter().map(|(_, level)| return level.gain).collect();
            let gain_array = env.new_float_array(gains.len())?;
            gain_array.set_region(env, 0, &gains)?;
            env.set_field(
                &object,
                jni_str!("gains"),
                jni_sig!("[F"),
                JValue::Object(&gain_array),
            )?;
            let kinds: Vec<u8> = levels
                .iter()
                .map(|(_, level)| return kind_code(level.kind))
                .collect();
            let kind_array = env.byte_array_from_slice(&kinds)?;
            env.set_field(
                &object,
                jni_str!("kinds"),
                jni_sig!("[B"),
                JValue::Object(&kind_array),
            )?;
            env.set_field(
                &object,
                jni_str!("written"),
                jni_sig!("I"),
                JValue::Int(i32::try_from(written).unwrap_or(i32::MAX)),
            )?;
            let code: i32 = match failure_kind {
                None => 0,
                Some(io::ErrorKind::StorageFull) => 5,
                Some(io::ErrorKind::PermissionDenied) => 4,
                Some(io::ErrorKind::Unsupported) => 3,
                Some(_) => 9,
            };
            env.set_field(&object, jni_str!("errorCode"), jni_sig!("I"), JValue::Int(code))?;
        }
    }
    return Ok(object);
}

/// Body waiting for the opening answer and building its result object.
struct WaitOpenBody {
    /// Worker handle borrowed for the duration of the call.
    handle: jlong,
}

/// Run the open wait on the current JNI thread.
impl<'local> JniBody<'local, jobject> for WaitOpenBody {
    /// Wait for the worker's opening answer and build the Kotlin result.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<jobject> {
        let Some(handle) = folder_handle_ref(self.handle) else {
            return Ok(std::ptr::null_mut());
        };
        let result = handle.worker().wait_open();
        let object = open_result_object(env, result)?;
        return Ok(object.into_raw());
    }
}

/// Wait for the opening answer of one music-folder worker.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderWaitOpen<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jobject {
    let body = WaitOpenBody {
        handle,
    };
    return run_with_env(&mut env, "nativeMusicFolderWaitOpen", body).unwrap_or(std::ptr::null_mut());
}

/// Body waiting for the next worker event and building its result object.
struct NextEventBody {
    /// Worker handle borrowed for the duration of the call.
    handle: jlong,
    /// Whether to return at once when no event is waiting.
    non_blocking: bool,
}

/// Run the event wait on the current JNI thread.
impl<'local> JniBody<'local, jobject> for NextEventBody {
    /// Wait for or read one event and build the Kotlin result.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<jobject> {
        let Some(handle) = folder_handle_ref(self.handle) else {
            return Ok(std::ptr::null_mut());
        };
        let event: Option<Event> = if self.non_blocking {
            handle.worker().try_event()
        } else {
            handle.worker().wait_event()
        };
        let Some(event) = event else {
            return Ok(std::ptr::null_mut());
        };
        let object = event_result_object(env, event)?;
        return Ok(object.into_raw());
    }
}

/// Wait for the next event of one music-folder worker.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderEvent<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    non_blocking: jboolean,
) -> jobject {
    let body = NextEventBody {
        handle,
        non_blocking,
    };
    return run_with_env(&mut env, "nativeMusicFolderEvent", body).unwrap_or(std::ptr::null_mut());
}

/// Body sending one look to the worker.
struct SendLookBody<'a, 'local> {
    /// Worker handle borrowed for the duration of the call.
    handle: jlong,
    /// Relative paths of the walk's files.
    paths: &'a JObjectArray<'local, JString<'local>>,
    /// Byte sizes aligned with the paths.
    sizes: &'a jni::objects::JLongArray<'local>,
    /// Modification times in nanoseconds aligned with the paths.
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
        let Some(handle) = folder_handle_ref(self.handle) else {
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
        if let Err(error) = handle.worker().send_look(look, day) {
            tracing::warn!(?error, "could not send the music-folder look to the worker");
        }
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
    let Some(folder) = folder_handle_ref(handle) else {
        return;
    };
    if let Err(error) = folder.worker().send_flush() {
        tracing::warn!(?error, "could not send the music-folder flush to the worker");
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

/// Import the I/O result type for the helper functions above.
use std::io;
/// Import the raw JVM object pointer returned to Kotlin.
use jni::sys::jobject;
