//! The Kotlin arrays and rows one music-folder event carries.
//!
//! What:
//! the wire bytes of a decision kind,
//! the string,
//! gain,
//! kind and row arrays,
//! and the text conversion beside them.
//! Why:
//! the result builder keeps the object setup and this file keeps the field filling,
//! so each file stays within the code-line budget.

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
/// Import the decision kind used by levels.
use truepeak_core::DecisionKind;
/// Import the row shape.
use truepeak_core::facts_of_a_library::LaunchEntry;

/// Map a decision kind into its wire byte so Kotlin can rank levels.
/// Visible in the whole crate because the other JNI modules reach it through the result builder.
pub(crate) fn kind_code(kind: DecisionKind) -> u8 {
    return match kind {
        DecisionKind::ProbeEstimate => 0_u8,
        DecisionKind::ShortFullScan => 1_u8,
        DecisionKind::FullScanExact => 2_u8,
    };
}

/// Map a wire byte back into a decision kind.
/// Visible in the whole crate for the same reason as `kind_code`.
pub(crate) fn kind_from_code(code: u8) -> DecisionKind {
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

/// Turn byte paths into the text Kotlin compares.
pub(super) fn texts<'a>(paths: impl Iterator<Item = &'a Vec<u8>>) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for path in paths {
        texts.push(String::from_utf8_lossy(path).into_owned());
    }
    return texts;
}

/// Set one text array field.
pub(super) fn set_strings<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    field: &'static jni::strings::JNIStr,
    values: &[String],
) -> jni::errors::Result<()> {
    let array = build_string_array(env, values)?;
    env.set_field(
        object,
        field,
        jni_sig!("[Ljava/lang/String;"),
        JValue::Object(&array),
    )?;
    return Ok(());
}

/// Set the rows of one answer:
/// paths with lengths,
/// gains,
/// kinds and peaks aligned;
/// a row without a length or a level gets NaN there.
pub(super) fn set_rows<'local, 'rows>(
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
    env.set_field(
        object,
        jni_str!("peaks"),
        jni_sig!("[F"),
        JValue::Object(&peak_array),
    )?;
    let duration_array = env.new_double_array(durations.len())?;
    duration_array.set_region(env, 0, &durations)?;
    env.set_field(
        object,
        jni_str!("durations"),
        jni_sig!("[D"),
        JValue::Object(&duration_array),
    )?;
    let size_array = env.new_long_array(sizes.len())?;
    size_array.set_region(env, 0, &sizes)?;
    env.set_field(
        object,
        jni_str!("sizes"),
        jni_sig!("[J"),
        JValue::Object(&size_array),
    )?;
    let time_array = env.new_long_array(times.len())?;
    time_array.set_region(env, 0, &times)?;
    env.set_field(
        object,
        jni_str!("timesNanos"),
        jni_sig!("[J"),
        JValue::Object(&time_array),
    )?;
    return set_level_arrays(env, object, &paths, &gains, &kinds);
}
