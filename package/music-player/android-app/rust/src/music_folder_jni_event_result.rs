//! Conversion of one worker event into the Kotlin `MusicFolderEventResult`.
//!
//! What:
//! this module maps decision kinds and error kinds onto the wire values Kotlin reads
//! and fills the result object's path,
//! gain and progress fields.
//! Why:
//! the JNI entry module stays under the file line limit while the event wire shape lives in one place.

/// Import the worker's event shape.
use crate::music_folder_library_events::{
    Event,
    OpenSummary,
    Problem,
};
/// Import the global reference an exception travels in.
use jni::objects::{
    Global,
    JThrowable,
};
/// Import the JNI environment,
/// value wrappers and signature macros.
use jni::{
    Env,
    JValue,
    jni_sig,
    jni_str,
    objects::JObject,
};

/// What:
///     `#[path = "music_folder_jni_event_fields.rs"] mod music_folder_jni_event_fields;`
///     declares the sibling module that fills the event result's arrays and rows.
/// Why:
///     The array and row builders live there so this file stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as musicFolderJniEventFields from "./music_folder_jni_event_fields";
/// ```
#[path = "music_folder_jni_event_fields.rs"]
mod music_folder_jni_event_fields;
/// What:
///     `pub(super) use self::music_folder_jni_event_fields::{kind_code, kind_from_code};`
///     brings the decision-kind wire mapping back into this module.
/// Why:
///     The other JNI modules still name it through `music_folder_jni_event_result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { kind_code, kind_from_code } from "./music_folder_jni_event_fields";
/// ```
pub(super) use self::music_folder_jni_event_fields::{
    kind_code,
    kind_from_code,
};
/// What:
///     `use self::music_folder_jni_event_fields::{set_rows, set_strings, texts};`
///     brings the field helpers the result object calls into scope.
/// Why:
///     The event result builder calls them by name while they live in the sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setRows, setStrings, texts } from "./music_folder_jni_event_fields";
/// ```
use self::music_folder_jni_event_fields::{
    set_rows,
    set_strings,
    texts,
};

/// Set why opening or writing failed.
fn set_problem<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    problem: &Problem,
) -> jni::errors::Result<()> {
    env.set_field(
        object,
        jni_str!("errorCode"),
        jni_sig!("I"),
        JValue::Int(problem.code),
    )?;
    env.set_field(
        object,
        jni_str!("errno"),
        jni_sig!("I"),
        JValue::Int(problem.errno),
    )?;
    env.set_field(
        object,
        jni_str!("earlierWriteWorked"),
        jni_sig!("Z"),
        JValue::Bool(problem.earlier_write_worked),
    )?;
    env.set_field(
        object,
        jni_str!("bytesNeeded"),
        jni_sig!("J"),
        JValue::Long(i64::try_from(problem.bytes_needed).unwrap_or(i64::MAX)),
    )?;
    // What:     `downcast_ref` recovers the hidden type from the caught exception.
    let thrown: Option<&Global<JObject<'static>>> = match problem.exception.as_ref() {
        Some(held) => held.downcast_ref::<Global<JObject<'static>>>(),
        None => None,
    };
    if let Some(global) = thrown {
        let local: JObject<'local> = env.new_local_ref(global.as_obj())?;
        let throwable: JThrowable<'local> = JThrowable::cast_local(env, local)?;
        env.set_field(
            object,
            jni_str!("failure"),
            jni_sig!("Ljava/lang/Throwable;"),
            JValue::Object(&throwable),
        )?;
    }
    return Ok(());
}

/// Set what the opened library holds.
fn set_opened<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    summary: &OpenSummary,
) -> jni::errors::Result<()> {
    set_rows(env, object, &summary.launch_list)?;
    env.set_field(
        object,
        jni_str!("moreFollows"),
        jni_sig!("Z"),
        JValue::Bool(summary.more_follows),
    )?;
    env.set_field(
        object,
        jni_str!("damagedStart"),
        jni_sig!("Z"),
        JValue::Bool(summary.damaged_start),
    )?;
    env.set_field(
        object,
        jni_str!("newerFormat"),
        jni_sig!("Z"),
        JValue::Bool(summary.newer_format),
    )?;
    if let Some(place) = &summary.last_place {
        let path = env.new_string(String::from_utf8_lossy(&place.path))?;
        env.set_field(
            object,
            jni_str!("lastPath"),
            jni_sig!("Ljava/lang/String;"),
            JValue::Object(&path),
        )?;
        env.set_field(
            object,
            jni_str!("lastPositionSeconds"),
            jni_sig!("D"),
            JValue::Double(place.position_secs),
        )?;
        env.set_field(
            object,
            jni_str!("lastWrittenAtNanos"),
            jni_sig!("J"),
            JValue::Long(i64::try_from(place.written_at_nanos).unwrap_or(i64::MAX)),
        )?;
    }
    return Ok(());
}

/// Build the Kotlin `MusicFolderEventResult` for one answer.
/// Kind 1 is the opening answer,
/// kind 2 the answer to a look or a write.
pub(crate) fn event_result_object<'local>(
    env: &mut Env<'local>,
    event: Event,
) -> jni::errors::Result<JObject<'local>> {
    let class = env.find_class(jni_str!(
        "dev/monochromatic/musicplayer/MusicFolderEventResult"
    ))?;
    let object = env.new_object(&class, jni_sig!("()V"), &[])?;
    match event {
        Event::Opened(opened) => {
            env.set_field(&object, jni_str!("kind"), jni_sig!("I"), JValue::Int(1))?;
            match opened {
                Ok(summary) => {
                    // What:     `Instant::now()` starts a clock, like `performance.now()`.
                    // Why:      The log says what the handing over to Kotlin cost.
                    let began: std::time::Instant = std::time::Instant::now();
                    set_opened(env, &object, &summary)?;
                    tracing::debug!(
                        tracks = summary.launch_list.len(),
                        more_follows = summary.more_follows,
                        ms = began.elapsed().as_millis(),
                        "handed a run of the music folder's list to Kotlin"
                    );
                    if !summary.more_follows {
                        tracing::info!("handed the whole music folder's list to Kotlin");
                    }
                }
                Err(problem) => set_problem(env, &object, &problem)?,
            }
        }
        Event::Reported(report) => {
            env.set_field(&object, jni_str!("kind"), jni_sig!("I"), JValue::Int(2))?;
            set_rows(env, &object, &report.rows)?;
            env.set_field(
                &object,
                jni_str!("moreFollows"),
                jni_sig!("Z"),
                JValue::Bool(report.more_follows),
            )?;
            env.set_field(
                &object,
                jni_str!("looked"),
                jni_sig!("Z"),
                JValue::Bool(report.looked),
            )?;
            set_strings(
                env,
                &object,
                jni_str!("changedPaths"),
                &texts(report.changed.iter()),
            )?;
            set_strings(
                env,
                &object,
                jni_str!("keptPaths"),
                &texts(report.kept.iter()),
            )?;
            env.set_field(
                &object,
                jni_str!("written"),
                jni_sig!("I"),
                JValue::Int(i32::try_from(report.written).unwrap_or(i32::MAX)),
            )?;
            env.set_field(
                &object,
                jni_str!("kept"),
                jni_sig!("I"),
                JValue::Int(i32::try_from(report.kept.len()).unwrap_or(i32::MAX)),
            )?;
            if let Some(problem) = &report.problem {
                set_problem(env, &object, problem)?;
            }
        }
    }
    return Ok(object);
}
