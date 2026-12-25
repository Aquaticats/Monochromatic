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
use crate::music_folder_library_events::{
    Event,
    OpenSummary,
    Problem,
};
/// Import the row shape.
use truepeak_core::facts_of_a_library::LaunchEntry;
/// Import the global reference an exception travels in.
use jni::objects::{
    Global,
    JThrowable,
};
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

/// What:
///     `fn text_of_path(path: &Vec<u8>) -> String` turns one byte path into text Kotlin can compare.
/// Why:
///     `texts` passes this named function to `map`,
///     so no closure stands in the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOfPath = (path: Uint8Array): string => Buffer.from(path).toString("utf8");
/// ```
fn text_of_path(path: &Vec<u8>) -> String {
    return String::from_utf8_lossy(path).into_owned();
}

/// Turn byte paths into the text Kotlin compares.
fn texts<'a>(paths: impl Iterator<Item = &'a Vec<u8>>) -> Vec<String> {
    // `text_of_path` is a named function; `map` takes its path.
    return paths.map(text_of_path).collect();
}

/// Set one text array field.
fn set_strings<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    field: &'static jni::strings::JNIStr,
    values: &[String],
) -> jni::errors::Result<()> {
    let array = build_string_array(env, values)?;
    env.set_field(object, field, jni_sig!("[Ljava/lang/String;"), JValue::Object(&array))?;
    return Ok(());
}

/// Set the rows of one answer:
/// paths with lengths,
/// gains,
/// kinds and peaks aligned;
/// a row without a length or a level gets NaN there.
fn set_rows<'local, 'rows>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    rows: impl IntoIterator<Item = &'rows LaunchEntry>,
) -> jni::errors::Result<()> {
    let mut paths: Vec<String> = Vec::new();
    let mut durations: Vec<f64> = Vec::new();
    let mut gains: Vec<f32> = Vec::new();
    let mut kinds: Vec<u8> = Vec::new();
    let mut peaks: Vec<f32> = Vec::new();
    let mut sizes: Vec<i64> = Vec::new();
    let mut times: Vec<i64> = Vec::new();
    for row in rows {
        paths.push(String::from_utf8_lossy(&row.path).into_owned());
        // What:     `i64::try_from(..)` fits the wider number into Java's `long`; `unwrap_or` takes the largest one
        //           when it does not fit.
        // Why:      Java has no unsigned or 128-bit numbers, and no file is that large or that late.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sizes.push(Number(row.size));
        // ```
        sizes.push(i64::try_from(row.size).unwrap_or(i64::MAX));
        times.push(i64::try_from(row.time_nanos).unwrap_or(i64::MAX));
        durations.push(row.duration_secs.unwrap_or(f64::NAN));
        // What:     `match` reads the level's fields, or takes the fallback when the row has no level.
        // Why:      A row without a level gets NaN for its peak and gain and 0 for its kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // peaks.push(row.level ? row.level.measuredPeak : NaN);
        // gains.push(row.level ? row.level.gain : NaN);
        // kinds.push(row.level ? kindCode(row.level.kind) : 0);
        // ```
        let level = row.level;
        peaks.push(match level {
            Some(found) => found.measured_peak,
            None => f32::NAN,
        });
        gains.push(match level {
            Some(found) => found.gain,
            None => f32::NAN,
        });
        kinds.push(match level {
            Some(found) => kind_code(found.kind),
            None => 0,
        });
    }
    let peak_array = env.new_float_array(peaks.len())?;
    peak_array.set_region(env, 0, &peaks)?;
    env.set_field(object, jni_str!("peaks"), jni_sig!("[F"), JValue::Object(&peak_array))?;
    let duration_array = env.new_double_array(durations.len())?;
    duration_array.set_region(env, 0, &durations)?;
    env.set_field(object, jni_str!("durations"), jni_sig!("[D"), JValue::Object(&duration_array))?;
    let size_array = env.new_long_array(sizes.len())?;
    size_array.set_region(env, 0, &sizes)?;
    env.set_field(object, jni_str!("sizes"), jni_sig!("[J"), JValue::Object(&size_array))?;
    let time_array = env.new_long_array(times.len())?;
    time_array.set_region(env, 0, &times)?;
    env.set_field(object, jni_str!("timesNanos"), jni_sig!("[J"), JValue::Object(&time_array))?;
    return set_level_arrays(env, object, &paths, &gains, &kinds);
}

/// Set why opening or writing failed.
fn set_problem<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    problem: &Problem,
) -> jni::errors::Result<()> {
    env.set_field(object, jni_str!("errorCode"), jni_sig!("I"), JValue::Int(problem.code))?;
    env.set_field(object, jni_str!("errno"), jni_sig!("I"), JValue::Int(problem.errno))?;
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
    // What:     `match` asks the exception for the global handle it holds, or leaves nothing when it is not one.
    // Why:      Only a JNI-provided exception carries the Kotlin throwable back to Kotlin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thrown = problem.exception instanceof Global ? problem.exception : undefined;
    // ```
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
    env.set_field(object, jni_str!("moreFollows"), jni_sig!("Z"), JValue::Bool(summary.more_follows))?;
    env.set_field(object, jni_str!("damagedStart"), jni_sig!("Z"), JValue::Bool(summary.damaged_start))?;
    env.set_field(object, jni_str!("newerFormat"), jni_sig!("Z"), JValue::Bool(summary.newer_format))?;
    if let Some(place) = &summary.last_place {
        let path = env.new_string(String::from_utf8_lossy(&place.path))?;
        env.set_field(object, jni_str!("lastPath"), jni_sig!("Ljava/lang/String;"), JValue::Object(&path))?;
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
    let class = env.find_class(jni_str!("dev/monochromatic/musicplayer/MusicFolderEventResult"))?;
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
            env.set_field(&object, jni_str!("moreFollows"), jni_sig!("Z"), JValue::Bool(report.more_follows))?;
            env.set_field(&object, jni_str!("looked"), jni_sig!("Z"), JValue::Bool(report.looked))?;
            set_strings(env, &object, jni_str!("changedPaths"), &texts(report.changed.iter()))?;
            set_strings(env, &object, jni_str!("keptPaths"), &texts(report.kept.iter()))?;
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
