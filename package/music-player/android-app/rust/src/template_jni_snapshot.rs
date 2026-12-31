//! One editor state's whole answer from the shared row-templates crate.
//!
//! What:
//! the entry reads the draft,
//! both applied templates,
//! the preview tracks,
//! the caret and focus,
//! evaluates the shared crate once,
//! and fills the Kotlin `TemplateSnapshot` object.
//! Why:
//! typing an edit reads validation,
//! mistake sentences,
//! preview rows,
//! field values,
//! help and Settings lines together;
//! one crossing keeps the editor's frame off repeated JNI calls.

/// Import the JNI body trait and the environment the body reads and writes through.
use crate::jni_call::JniBody;
/// Import the array and string readers and the string-array builder.
use crate::template_jni_read::{
    build_strings,
    read_bytes,
    read_doubles,
    read_ints,
    read_strings,
};
/// Import the JNI wrappers,
/// value type and result type the body uses.
use jni::{
    Env,
    JValue,
    errors::Result as JniResult,
    jni_sig,
    jni_str,
    objects::{
        JByteArray,
        JDoubleArray,
        JIntArray,
        JObject,
        JObjectArray,
        JString,
    },
    sys::jint,
};
/// Import the shared template engine and its value types.
use row_templates::{
    template_eval::{
        evaluate_template,
        template_mistakes,
    },
    template_format::format_seconds,
    template_help::help_at,
    template_model::{
        PlayingTrackFields,
        TemplateError,
        TemplateKind,
        TemplateResult,
        TemplateTrack,
        TrackFields,
        error_lines,
    },
    template_plain::plain_lines,
};

/// One editor snapshot call's JNI arguments.
pub(crate) struct EditorSnapshotCall<'a, 'local> {
    /// Draft template text.
    pub(crate) text: &'a JString<'local>,
    /// Template kind code:
    /// 0 for track rows,
    /// 1 for playing track.
    pub(crate) kind: jint,
    /// Last applied track rows template.
    pub(crate) last_track_rows: &'a JString<'local>,
    /// Last applied playing track template.
    pub(crate) last_playing: &'a JString<'local>,
    /// Preview track titles.
    pub(crate) titles: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track file names.
    pub(crate) files: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track extensions.
    pub(crate) exts: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track folders.
    pub(crate) folders: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track display paths.
    pub(crate) paths: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track durations,
    /// NaN where absent.
    pub(crate) lengths: &'a JDoubleArray<'local>,
    /// One byte per preview track:
    /// 1 when its duration is present.
    pub(crate) length_present: &'a JByteArray<'local>,
    /// Preview track peak texts.
    pub(crate) peaks: &'a JObjectArray<'local, JString<'local>>,
    /// Preview track places in their folders.
    pub(crate) places: &'a JIntArray<'local>,
    /// One byte per preview track:
    /// 1 when its place is known.
    pub(crate) place_present: &'a JByteArray<'local>,
    /// Preview track folder totals.
    pub(crate) totals: &'a JIntArray<'local>,
    /// One byte per preview track:
    /// 1 when its folder total is known.
    pub(crate) total_present: &'a JByteArray<'local>,
    /// Caret offset in UTF-16 units,
    /// where help looks.
    pub(crate) selection_end: jint,
    /// Whether the template field has focus,
    /// so help applies.
    pub(crate) focused: bool,
}

/// Owned snapshot inputs after their Java arrays have been read.
struct SnapshotRequest {
    /// Draft template text.
    text: String,
    /// Template kind code.
    kind: jint,
    /// Last applied track rows template.
    last_track_rows: String,
    /// Last applied playing track template.
    last_playing: String,
    /// Preview tracks for the snapshot.
    tracks: Vec<PlayingTrackFields>,
    /// Caret offset in UTF-16 units.
    selection_end: jint,
    /// Whether help applies.
    focused: bool,
}

/// Pick the track or playing-track field source one template kind reads.
fn source_of<'a>(
    kind: TemplateKind,
    track: &'a PlayingTrackFields,
) -> &'a dyn TemplateTrack {
    return match kind {
        TemplateKind::TrackRows => &track.track,
        TemplateKind::PlayingTrack => track,
    };
}

/// Build preview tracks from the parallel Java arrays.
fn preview_tracks(
    titles: Vec<String>,
    files: Vec<String>,
    exts: Vec<String>,
    folders: Vec<String>,
    paths: Vec<String>,
    lengths: Vec<f64>,
    length_present: Vec<u8>,
    peaks: Vec<String>,
    places: Vec<i32>,
    place_present: Vec<u8>,
    totals: Vec<i32>,
    total_present: Vec<u8>,
) -> Vec<PlayingTrackFields> {
    // What: `tracks` holds one PlayingTrackFields per preview row.
    // Why: every parallel array is read at the same index.
    let mut tracks: Vec<PlayingTrackFields> = Vec::with_capacity(titles.len());
    for index in 0..titles.len() {
        // What: `peak_text` is the supplied peak, empty when none was given.
        // Why: an empty peak text gives no peak field value.
        let peak_text: String = peaks.get(index).cloned().unwrap_or_default();
        // What: `len` is the duration when its presence byte is set.
        // Why: a NaN duration is a real value only while present.
        let len: Option<f64> = if length_present.get(index).copied().unwrap_or(0) != 0 {
            Some(lengths.get(index).copied().unwrap_or(f64::NAN))
        } else {
            None
        };
        tracks.push(PlayingTrackFields {
            track: TrackFields {
                title: titles.get(index).cloned().unwrap_or_default(),
                file: files.get(index).cloned().unwrap_or_default(),
                ext: exts.get(index).cloned().unwrap_or_default(),
                folder: folders.get(index).cloned().unwrap_or_default(),
                path: paths.get(index).cloned().unwrap_or_default(),
                len,
                peak: if peak_text.is_empty() {
                    None
                } else {
                    Some(peak_text)
                },
            },
            place_in_folder: if place_present.get(index).copied().unwrap_or(0) != 0 {
                Some(usize::try_from(places.get(index).copied().unwrap_or(0)).unwrap_or(0))
            } else {
                None
            },
            tracks_in_folder: if total_present.get(index).copied().unwrap_or(0) != 0 {
                Some(usize::try_from(totals.get(index).copied().unwrap_or(0)).unwrap_or(0))
            } else {
                None
            },
        });
    }
    return tracks;
}

/// Evaluate one template for every preview track and return the shown lines and error texts.
fn preview_result(
    template: &str,
    kind: TemplateKind,
    tracks: &[PlayingTrackFields],
) -> (Vec<u8>, Vec<String>) {
    // What: `fields` is the allowed field list of the template kind.
    // Why: each kind refuses fields outside its own list.
    let fields = kind.fields();
    // What: `supported` marks which tracks showed a line.
    // Why: a refusal is reported with the same structure as a shown line.
    let mut supported: Vec<u8> = Vec::with_capacity(tracks.len());
    // What: `lines` holds the shown text or the refusal note per track.
    // Why: the state throws the refusal note when the applied template refuses.
    let mut lines: Vec<String> = Vec::with_capacity(tracks.len());
    for track in tracks {
        match evaluate_template(template, source_of(kind, track), &fields) {
            TemplateResult::Shown(text) => {
                supported.push(1);
                lines.push(text);
            }
            TemplateResult::Refused(errors) => {
                supported.push(0);
                lines.push(error_lines(&errors).join("; "));
            }
        }
    }
    return (supported, lines);
}

/// Compute every derived value of the editor snapshot from the shared crate.
fn compute_snapshot(request: &SnapshotRequest) -> SnapshotData {
    // What: `kind` is the open template kind.
    // Why: validation and help use its field list.
    let kind: TemplateKind = if request.kind == 1 {
        TemplateKind::PlayingTrack
    } else {
        TemplateKind::TrackRows
    };
    // What: `fields` is the allowed field list of the open template kind.
    // Why: every formula is checked against it.
    let fields = kind.fields();
    // What: `applies` is whether the draft shows on every preview track.
    // Why: a valid draft becomes the applied template.
    let applies: bool = request.tracks.iter().all(|track| {
        return matches!(
            evaluate_template(&request.text, source_of(kind, track), &fields),
            TemplateResult::Shown(_)
        );
    });
    // What: `errors` collects every distinct mistake over the preview tracks.
    // Why: the editor lists each mistake once, in template order.
    let mut errors: Vec<TemplateError> = Vec::new();
    for track in &request.tracks {
        for error in template_mistakes(&request.text, source_of(kind, track), &fields) {
            if !errors.contains(&error) {
                errors.push(error);
            }
        }
    }
    // What: `mistake_lines` translates those mistakes into sentences.
    // Why: each sentence names the call and says what to fix.
    let mistake_lines: Vec<String> = plain_lines(&request.text, &errors);
    // What: `applied_current` is the draft when it applies, else the kept applied text.
    // Why: the preview rows keep the last valid template while the draft is invalid.
    let applied_current: String = if applies {
        request.text.clone()
    } else if kind == TemplateKind::TrackRows {
        request.last_track_rows.clone()
    } else {
        request.last_playing.clone()
    };
    // What: `(preview_supported, preview_lines)` are the applied preview rows.
    // Why: the preview draws the kept template, not the invalid draft.
    let (preview_supported, preview_lines): (Vec<u8>, Vec<String>) =
        preview_result(&applied_current, kind, &request.tracks);
    // What: `settings_supported` and `settings_lines` cover both template kinds.
    // Why: Settings lists both applied templates for the first preview track.
    let mut settings_supported: Vec<u8> = Vec::with_capacity(2);
    let mut settings_lines: Vec<String> = Vec::with_capacity(2);
    for template in TemplateKind::all() {
        // What: `template_text` is the applied text of this template kind.
        // Why: the open kind uses the effective draft or kept text, the other its kept text.
        let template_text: &str = if template == kind {
            applied_current.as_str()
        } else if template == TemplateKind::TrackRows {
            request.last_track_rows.as_str()
        } else {
            request.last_playing.as_str()
        };
        // What: `(supported, lines)` evaluates that template over all preview tracks.
        // Why: only the first track's line is drawn in Settings.
        let (supported, lines) = preview_result(template_text, template, &request.tracks);
        let shown: u8 = supported.first().copied().unwrap_or(1);
        settings_supported.push(shown);
        settings_lines.push(lines.first().cloned().unwrap_or_default());
    }
    // What: `field_values` lists the first preview track's field values in field order.
    // Why: the field list shows one value per insertable field.
    let mut field_values: Vec<String> = Vec::new();
    if let Some(first) = request.tracks.first() {
        for field in &fields {
            let value: String = match field.mode {
                "title" => first.track.title.clone(),
                "file" => first.track.file.clone(),
                "ext" => first.track.ext.clone(),
                "folder" => first.track.folder.clone(),
                "path" => first.track.path.clone(),
                "len" => match first.track.len {
                    Some(seconds) => format_seconds(seconds, "m:ss"),
                    None => String::new(),
                },
                "peak" => first.track.peak.clone().unwrap_or_default(),
                "track" => first
                    .place_in_folder
                    .map(|value| return value.to_string())
                    .unwrap_or_default(),
                "total" => first
                    .tracks_in_folder
                    .map(|value| return value.to_string())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            field_values.push(value);
        }
    }
    // What: `help` is the typing help under the caret, or none.
    // Why: help appears only while the field has focus.
    let help = if request.focused {
        help_at(
            &request.text,
            usize::try_from(request.selection_end).unwrap_or(0),
            &fields,
        )
    } else {
        None
    };
    return SnapshotData {
        applies,
        mistake_lines,
        preview_supported,
        preview_lines,
        settings_supported,
        settings_lines,
        field_values,
        help,
    };
}

/// The computed snapshot values before they are placed in the Kotlin object.
struct SnapshotData {
    /// Whether the draft applies.
    applies: bool,
    /// Plain mistake sentences.
    mistake_lines: Vec<String>,
    /// Per-preview-track shown flags.
    preview_supported: Vec<u8>,
    /// Per-preview-track shown text or refusal note.
    preview_lines: Vec<String>,
    /// Per-template-kind shown flags.
    settings_supported: Vec<u8>,
    /// Per-template-kind shown text or refusal note.
    settings_lines: Vec<String>,
    /// Field values of the first preview track.
    field_values: Vec<String>,
    /// Help under the caret,
    /// when present.
    help: Option<row_templates::template_help::TemplateHelp>,
}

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
fn fill_snapshot<'local>(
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

/// Read the Java arguments,
/// compute the snapshot and fill its Kotlin object.
impl<'local> JniBody<'local, JObject<'local>> for EditorSnapshotCall<'_, 'local> {
    /// Read every argument array and build the filled snapshot object.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JObject<'local>> {
        // What: `request` holds the owned inputs of this snapshot call.
        // Why: the engine works on owned Rust values.
        let request = SnapshotRequest {
            text: self.text.try_to_string(env)?,
            kind: self.kind,
            last_track_rows: self.last_track_rows.try_to_string(env)?,
            last_playing: self.last_playing.try_to_string(env)?,
            tracks: preview_tracks(
                read_strings(env, self.titles)?,
                read_strings(env, self.files)?,
                read_strings(env, self.exts)?,
                read_strings(env, self.folders)?,
                read_strings(env, self.paths)?,
                read_doubles(env, self.lengths)?,
                read_bytes(env, self.length_present)?,
                read_strings(env, self.peaks)?,
                read_ints(env, self.places)?,
                read_bytes(env, self.place_present)?,
                read_ints(env, self.totals)?,
                read_bytes(env, self.total_present)?,
            ),
            selection_end: self.selection_end,
            focused: self.focused,
        };
        // What: `data` is the computed snapshot.
        // Why: filling the object needs every computed value at once.
        let data: SnapshotData = compute_snapshot(&request);
        return fill_snapshot(env, &data);
    }
}
