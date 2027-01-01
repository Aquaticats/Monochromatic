//! JNI entry points for the shared row-templates crate.
//!
//! What:
//! `nativeTemplateKindInfo` returns one template kind's labels and fields,
//! `nativeTemplateEditorSnapshot` returns one editor state's derived values,
//! `nativeTemplateRowLines` evaluates a screen of rows in one call,
//! `nativeTemplateEvaluate` evaluates one template for one track,
//! and `nativeTemplateInsideFormula` answers the field-insert caret rule.
//! Why:
//! Android keeps no Kotlin copy of the template engine;
//! every parse,
//! evaluation,
//! mistake sentence and help line comes from the shared crate.

/// Import the panic-guarded JNI body runner and the body trait.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the array and string readers and the string-array builder.
use crate::template_jni_read::{
    build_strings,
    read_bytes,
    read_doubles,
    read_strings,
};
/// Import the row batch line builder.
use crate::template_jni_rows::row_lines;
/// Import the bodies moved to the sibling file so the entries stay short.
#[path = "template_jni_bodies.rs"]
mod bodies;
/// Import those bodies by name.
use self::bodies::{
    EvaluateBody,
    InsideFormulaBody,
};
/// Import the snapshot call that reads its arrays and builds its Kotlin object.
use crate::template_jni_snapshot::EditorSnapshotCall;
/// Import the environment handle every JNI entry receives.
use jni::EnvUnowned;
/// Import JNI object and primitive aliases the entry signatures use.
use jni::{
    Env,
    errors::Result as JniResult,
    objects::{
        JByteArray,
        JClass,
        JDoubleArray,
        JIntArray,
        JObject,
        JObjectArray,
        JString,
    },
    sys::{
        jboolean,
        jdouble,
        jint,
        jobject,
        jobjectArray,
        jstring,
    },
};
/// Import the shared template kind for the vocabulary table.
use row_templates::template_model::TemplateKind;

/// Body building the flattened kind table as one Java string array.
struct KindInfoBody {
    /// Flattened strings:
    /// label,
    /// default template,
    /// then mode,
    /// label and description triples.
    values: Vec<String>,
}

/// Build the Java reply array for one template kind.
impl<'local> JniBody<'local, JObjectArray<'local, JObject<'local>>> for KindInfoBody {
    /// Allocate and fill the Java string array.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JObjectArray<'local, JObject<'local>>> {
        return build_strings(env, &self.values);
    }
}

/// Return one template kind's label,
/// default and fields as flattened strings.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTemplateKindInfo<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    kind: jint,
) -> jobject {
    // What: `template_kind` is the shared crate's template kind for this code.
    // Why: its label, default and field list are the one source both apps show.
    let template_kind: TemplateKind = if kind == 1 {
        TemplateKind::PlayingTrack
    } else {
        TemplateKind::TrackRows
    };
    // What: `values` holds the flattened reply strings.
    // Why: one array carries the whole vocabulary entry across JNI.
    let mut values: Vec<String> = vec![
        template_kind.label().to_string(),
        template_kind.default_template().to_string(),
    ];
    for field in template_kind.fields() {
        values.push(field.mode.to_string());
        values.push(field.label.to_string());
        values.push(field.description.to_string());
    }
    let reply: Option<JObjectArray<'local, JObject<'local>>> = run_with_env(
        &mut env,
        "nativeTemplateKindInfo",
        KindInfoBody {
            values,
        },
    );
    return match reply {
        Some(array) => array.into_raw(),
        None => JObject::null().into_raw(),
    };
}

/// Return one editor state's whole derived snapshot from the shared crate.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTemplateEditorSnapshot<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
    kind: jint,
    last_track_rows: JString<'local>,
    last_playing: JString<'local>,
    titles: JObjectArray<'local, JString<'local>>,
    files: JObjectArray<'local, JString<'local>>,
    exts: JObjectArray<'local, JString<'local>>,
    folders: JObjectArray<'local, JString<'local>>,
    paths: JObjectArray<'local, JString<'local>>,
    lengths: JDoubleArray<'local>,
    length_present: JByteArray<'local>,
    peaks: JObjectArray<'local, JString<'local>>,
    places: JIntArray<'local>,
    place_present: JByteArray<'local>,
    totals: JIntArray<'local>,
    total_present: JByteArray<'local>,
    selection_end: jint,
    focused: jboolean,
) -> jobject {
    let call = EditorSnapshotCall {
        text: &text,
        kind,
        last_track_rows: &last_track_rows,
        last_playing: &last_playing,
        titles: &titles,
        files: &files,
        exts: &exts,
        folders: &folders,
        paths: &paths,
        lengths: &lengths,
        length_present: &length_present,
        peaks: &peaks,
        places: &places,
        place_present: &place_present,
        totals: &totals,
        total_present: &total_present,
        selection_end,
        focused,
    };
    let reply: Option<JObject<'local>> =
        run_with_env(&mut env, "nativeTemplateEditorSnapshot", call);
    return match reply {
        Some(object) => object.into_raw(),
        None => JObject::null().into_raw(),
    };
}

/// Body reading a row batch's arrays and returning its Java string array.
struct RowLinesBody<'a, 'local> {
    /// Template text the rows evaluate with.
    template: &'a JString<'local>,
    /// Display paths of the rows.
    paths: &'a JObjectArray<'local, JString<'local>>,
    /// Effective folder names of the rows.
    folders: &'a JObjectArray<'local, JString<'local>>,
    /// Durations of the rows,
    /// NaN where absent.
    lengths: &'a JDoubleArray<'local>,
    /// One byte per row:
    /// 1 when the duration is present.
    length_present: &'a JByteArray<'local>,
    /// Exact peak in dBTP per row.
    peak_dbtps: &'a JDoubleArray<'local>,
    /// One byte per row:
    /// 1 when a peak is present.
    peak_present: &'a JByteArray<'local>,
    /// One byte per row:
    /// 1 when the peak is exact.
    peak_exact: &'a JByteArray<'local>,
    /// One byte per row:
    /// 1 when the song could not be played.
    unplayable: &'a JByteArray<'local>,
}

/// Read a row batch and answer one trimmed supporting line per row.
impl<'local> JniBody<'local, JObjectArray<'local, JObject<'local>>> for RowLinesBody<'_, 'local> {
    /// Read every array,
    /// evaluate the batch and build the reply string array.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JObjectArray<'local, JObject<'local>>> {
        // What: `template` is the template text the rows use.
        // Why: one parse is shared by every row of the batch.
        let template: String = self.template.try_to_string(env)?;
        // What: `lines` are the evaluated supporting lines in row order.
        // Why: the shared crate fills each row from its own fields.
        let lines: Vec<String> = row_lines(
            &template,
            &read_strings(env, self.paths)?,
            &read_strings(env, self.folders)?,
            &read_doubles(env, self.lengths)?,
            &read_bytes(env, self.length_present)?,
            &read_doubles(env, self.peak_dbtps)?,
            &read_bytes(env, self.peak_present)?,
            &read_bytes(env, self.peak_exact)?,
            &read_bytes(env, self.unplayable)?,
        );
        return build_strings(env, &lines);
    }
}

/// Evaluate a track rows template over a batch of rows in one call.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTemplateRowLines<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    template: JString<'local>,
    paths: JObjectArray<'local, JString<'local>>,
    folders: JObjectArray<'local, JString<'local>>,
    lengths: JDoubleArray<'local>,
    length_present: JByteArray<'local>,
    peak_dbtps: JDoubleArray<'local>,
    peak_present: JByteArray<'local>,
    peak_exact: JByteArray<'local>,
    unplayable: JByteArray<'local>,
) -> jobjectArray {
    let body = RowLinesBody {
        template: &template,
        paths: &paths,
        folders: &folders,
        lengths: &lengths,
        length_present: &length_present,
        peak_dbtps: &peak_dbtps,
        peak_present: &peak_present,
        peak_exact: &peak_exact,
        unplayable: &unplayable,
    };
    let reply: Option<JObjectArray<'local, JObject<'local>>> =
        run_with_env(&mut env, "nativeTemplateRowLines", body);
    return match reply {
        Some(array) => array.into_raw(),
        None => JObject::null().into_raw(),
    };
}

/// Evaluate one template for one track and return `S` plus its shown text or `R`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTemplateEvaluate<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    template: JString<'local>,
    playing: jboolean,
    title: JString<'local>,
    file: JString<'local>,
    ext: JString<'local>,
    folder: JString<'local>,
    path: JString<'local>,
    length_present: jboolean,
    length: jdouble,
    peak_present: jboolean,
    peak: JString<'local>,
    place_present: jboolean,
    place: jint,
    total_present: jboolean,
    total: jint,
) -> jstring {
    let body = EvaluateBody {
        template: &template,
        playing,
        title: &title,
        file: &file,
        ext: &ext,
        folder: &folder,
        path: &path,
        length_present,
        length,
        peak_present,
        peak: &peak,
        place_present,
        place,
        total_present,
        total,
    };
    let reply: Option<JString<'local>> = run_with_env(&mut env, "nativeTemplateEvaluate", body);
    return match reply {
        Some(text) => text.into_raw(),
        None => JString::default().into_raw(),
    };
}

/// Tell whether a caret offset lies inside one of a template's formulas.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTemplateInsideFormula<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
    caret: jint,
) -> jboolean {
    let body = InsideFormulaBody {
        text: &text,
        caret,
    };
    return run_with_env(&mut env, "nativeTemplateInsideFormula", body).unwrap_or(false);
}
