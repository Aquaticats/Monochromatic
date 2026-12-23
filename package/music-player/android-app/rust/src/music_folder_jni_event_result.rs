//! Conversion of one worker event into the Kotlin `MusicFolderEventResult`.
//!
//! What:
//! this module maps decision kinds and error kinds onto the wire values Kotlin reads
//! and fills the result object's path,
//! gain and progress fields.
//! Why:
//! the JNI entry module stays under the file line limit while the event wire shape lives in one place.

/// Import the JNI environment,
/// value wrappers and signature macros.
use jni::{
    Env,
    JValue,
    jni_sig,
    jni_str,
    objects::{
        JObject,
        JObjectArray,
    },
};
/// Import the worker's event shape.
use crate::music_folder_library_worker::Event;
/// Import the decision kind used by levels.
use truepeak_core::DecisionKind;

/// Map a decision kind into its wire byte so Kotlin can rank levels.
pub(super) fn kind_code(kind: DecisionKind) -> u8 {
    return match kind {
        DecisionKind::ProbeEstimate => 0_u8,
        DecisionKind::ShortFullScan => 1_u8,
        DecisionKind::FullScanExact => 2_u8,
    };
}

/// Map a wire byte back into a decision kind.
pub(super) fn kind_from_code(code: u8) -> DecisionKind {
    return match code {
        0 => DecisionKind::ProbeEstimate,
        1 => DecisionKind::ShortFullScan,
        _ => DecisionKind::FullScanExact,
    };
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

/// Map one error kind to the Kotlin result code shared with the folder bridge.
fn error_code(kind: Option<std::io::ErrorKind>) -> i32 {
    return match kind {
        None => 0,
        Some(std::io::ErrorKind::NotFound) => 1,
        Some(std::io::ErrorKind::Unsupported) => 3,
        Some(std::io::ErrorKind::PermissionDenied) => 4,
        Some(std::io::ErrorKind::StorageFull) => 5,
        Some(std::io::ErrorKind::AlreadyExists) => 7,
        Some(std::io::ErrorKind::InvalidInput) => 8,
        Some(_) => 9,
    };
}

/// Set the paths,
/// gains and rank bytes of one event on its Kotlin object.
fn set_level_arrays<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    paths: &[String],
    gains: &[f32],
    kinds: &[u8],
) -> jni::errors::Result<()> {
    let path_array = build_string_array(env, paths)?;
    env.set_field(
        object,
        jni_str!("paths"),
        jni_sig!("[Ljava/lang/String;"),
        JValue::Object(&path_array),
    )?;
    let gain_array = env.new_float_array(gains.len())?;
    gain_array.set_region(env, 0, gains)?;
    env.set_field(
        object,
        jni_str!("gains"),
        jni_sig!("[F"),
        JValue::Object(&gain_array),
    )?;
    let kind_array = env.byte_array_from_slice(kinds)?;
    env.set_field(
        object,
        jni_str!("kinds"),
        jni_sig!("[B"),
        JValue::Object(&kind_array),
    )?;
    return Ok(());
}

/// Build the Kotlin `MusicFolderEventResult` for one worker event.
pub(super) fn event_result_object<'local>(
    env: &mut Env<'local>,
    event: Event,
) -> jni::errors::Result<JObject<'local>> {
    let class = env.find_class(jni_str!("dev/monochromatic/musicplayer/MusicFolderEventResult"))?;
    let object = env.new_object(&class, jni_sig!("()V"), &[])?;
    match event {
        Event::Opened {
            summary,
            error_kind,
        } => {
            env.set_field(&object, jni_str!("kind"), jni_sig!("I"), JValue::Int(1))?;
            env.set_field(
                &object,
                jni_str!("errorCode"),
                jni_sig!("I"),
                JValue::Int(error_code(error_kind)),
            )?;
            if let Some(opened_summary) = summary {
                let paths: Vec<String> = opened_summary
                    .launch_list
                    .iter()
                    .map(|entry| return String::from_utf8_lossy(&entry.path).into_owned())
                    .collect();
                let mut gains: Vec<f32> = vec![f32::NAN; paths.len()];
                let mut kinds: Vec<u8> = vec![0_u8; paths.len()];
                for (path, level) in &opened_summary.levels {
                    let text = String::from_utf8_lossy(path).into_owned();
                    if let Some(index) = paths.iter().position(|item| return item == &text) {
                        gains[index] = level.gain;
                        kinds[index] = kind_code(level.kind);
                    }
                }
                set_level_arrays(env, &object, &paths, &gains, &kinds)?;
                env.set_field(
                    &object,
                    jni_str!("damagedStart"),
                    jni_sig!("Z"),
                    JValue::Bool(opened_summary.damaged_start),
                )?;
                env.set_field(
                    &object,
                    jni_str!("newerFormat"),
                    jni_sig!("Z"),
                    JValue::Bool(opened_summary.newer_format),
                )?;
            }
        }
        Event::Looked {
            levels,
            changed,
            written,
            failure_kind,
            kept,
        } => {
            env.set_field(&object, jni_str!("kind"), jni_sig!("I"), JValue::Int(2))?;
            let paths: Vec<String> = levels
                .iter()
                .map(|(path, _level)| return String::from_utf8_lossy(path).into_owned())
                .collect();
            let gains: Vec<f32> = levels.iter().map(|(_, level)| return level.gain).collect();
            let kinds: Vec<u8> = levels
                .iter()
                .map(|(_, level)| return kind_code(level.kind))
                .collect();
            set_level_arrays(env, &object, &paths, &gains, &kinds)?;
            let changed_text: Vec<String> = changed
                .iter()
                .map(|path| return String::from_utf8_lossy(path).into_owned())
                .collect();
            let changed_array = build_string_array(env, &changed_text)?;
            env.set_field(
                &object,
                jni_str!("changedPaths"),
                jni_sig!("[Ljava/lang/String;"),
                JValue::Object(&changed_array),
            )?;
            let kept_text: Vec<String> = kept
                .iter()
                .map(|path| return String::from_utf8_lossy(path).into_owned())
                .collect();
            let kept_array = build_string_array(env, &kept_text)?;
            env.set_field(
                &object,
                jni_str!("keptPaths"),
                jni_sig!("[Ljava/lang/String;"),
                JValue::Object(&kept_array),
            )?;
            env.set_field(
                &object,
                jni_str!("written"),
                jni_sig!("I"),
                JValue::Int(i32::try_from(written).unwrap_or(i32::MAX)),
            )?;
            env.set_field(
                &object,
                jni_str!("kept"),
                jni_sig!("I"),
                JValue::Int(i32::try_from(kept.len()).unwrap_or(i32::MAX)),
            )?;
            env.set_field(
                &object,
                jni_str!("errorCode"),
                jni_sig!("I"),
                JValue::Int(error_code(failure_kind)),
            )?;
        }
    }
    return Ok(object);
}
