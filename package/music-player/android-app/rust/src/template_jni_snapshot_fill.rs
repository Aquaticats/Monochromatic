//! Filling the Kotlin `TemplateSnapshot` object from computed snapshot values.
//!
//! What:
//! the shape,
//! string and byte array fields of one snapshot are written through JNI here.
//! Why:
//! keeping the field filling in a sibling file keeps the snapshot module within the code-line budget.

/// Import the computed snapshot values this file writes into the Kotlin object.
use super::SnapshotData;
/// Import the builder that turns Rust strings into one Java string array.
use crate::template_jni_read::build_strings;
/// Import the JNI environment,
/// field values and wrappers the setters take.
use jni::{
    Env,
    JValue,
    errors::Result as JniResult,
    jni_sig,
    jni_str,
    objects::{
        JByteArray,
        JObject,
        JString,
    },
};

/// Set one string field on the Kotlin snapshot object.
fn set_string_field<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    name: &'static jni::strings::JNIStr,
    value: &str,
) -> JniResult<()> {
    // What: `text` is one new Java string.
    // Why: JNI fields hold Java references.
    let text: JString = env.new_string(value)?;
    env.set_field(
        object,
        name,
        jni_sig!("Ljava/lang/String;"),
        JValue::Object(&text),
    )?;
    return Ok(());
}

/// Set a string-array field on the Kotlin snapshot object.
fn set_strings_field<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    name: &'static jni::strings::JNIStr,
    values: &[String],
) -> JniResult<()> {
    // What: `array` is the Java string array built from the values.
    // Why: each field of the snapshot is a Java array.
    let array = build_strings(env, values)?;
    env.set_field(
        object,
        name,
        jni_sig!("[Ljava/lang/String;"),
        JValue::Object(&array),
    )?;
    return Ok(());
}

/// Set a byte-array field on the Kotlin snapshot object.
fn set_bytes_field<'local>(
    env: &mut Env<'local>,
    object: &JObject<'local>,
    name: &'static jni::strings::JNIStr,
    values: &[u8],
) -> JniResult<()> {
    // What: `array` is the Java byte array built from the flags.
    // Why: supported flags travel as a byte array.
    let array: JByteArray = env.byte_array_from_slice(values)?;
    env.set_field(object, name, jni_sig!("[B"), JValue::Object(&array))?;
    return Ok(());
}

/// Build the Kotlin `TemplateSnapshot` object from the computed values.
pub(super) fn fill_snapshot<'local>(
    env: &mut Env<'local>,
    data: &SnapshotData,
) -> JniResult<JObject<'local>> {
    // What: `class` is the Kotlin snapshot class.
    // Why: the editor state reads its fields through ordinary Kotlin properties.
    let class = env.find_class(jni_str!(
        "dev/monochromatic/musicplayer/core/TemplateSnapshot"
    ))?;
    // What: `object` is one new snapshot instance.
    // Why: every field is filled before it returns to Kotlin.
    let object: JObject<'local> = env.new_object(&class, jni_sig!("()V"), &[])?;
    env.set_field(
        &object,
        jni_str!("applies"),
        jni_sig!("Z"),
        JValue::Bool(data.applies),
    )?;
    set_strings_field(env, &object, jni_str!("mistakeLines"), &data.mistake_lines)?;
    set_bytes_field(
        env,
        &object,
        jni_str!("previewSupported"),
        &data.preview_supported,
    )?;
    set_strings_field(env, &object, jni_str!("previewLines"), &data.preview_lines)?;
    set_bytes_field(
        env,
        &object,
        jni_str!("settingsSupported"),
        &data.settings_supported,
    )?;
    set_strings_field(
        env,
        &object,
        jni_str!("settingsLines"),
        &data.settings_lines,
    )?;
    set_strings_field(env, &object, jni_str!("fieldValues"), &data.field_values)?;
    let help_present: bool = data.help.is_some();
    env.set_field(
        &object,
        jni_str!("helpPresent"),
        jni_sig!("Z"),
        JValue::Bool(help_present),
    )?;
    if let Some(help) = &data.help {
        set_string_field(env, &object, jni_str!("helpName"), &help.name)?;
        set_string_field(env, &object, jni_str!("helpSignature"), help.signature)?;
        set_string_field(env, &object, jni_str!("helpParameter"), help.parameter)?;
        set_string_field(env, &object, jni_str!("helpDescription"), &help.description)?;
    }
    return Ok(object);
}
