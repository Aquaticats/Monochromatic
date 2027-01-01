//! One synchronous layout call.
//! The Compose measurer and all strings stay local to the caller's thread.
//! Neither the player nor a native handle owns them.

/// Shared JNI body helpers that turn this call's borrowed environment into a usable one and contain panics.
/// The bridge runs synchronously on the caller's thread,
/// so it must return a sentinel instead of unwinding across the JNI boundary.
use crate::jni_call::{
    ArrayLength,
    CopyArrayRegion,
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// jni 0.22 types for reading Java strings,
/// calling the host measurer and returning a boolean without retaining references.
/// The bridge and Kotlin must agree on the per-call reference lifetimes the JVM hands out.
use jni::{
    Env,
    EnvUnowned,
    JValue,
    errors::{
        Error,
        Result as JniResult,
    },
    jni_sig,
    jni_str,
    objects::{
        IntoAuto,
        JFloatArray,
        JObject,
        JString,
    },
    sys::{
        jboolean,
        jfloat,
        jint,
    },
};
/// Shared two-column heading solver and metrics types the Compose heading uses.
/// Kotlin measures glyphs while the solver decides breaks,
/// origins and tracking in physical pixels.
use paired_text::{
    Face,
    Ink,
    Line,
    Metrics,
    Space,
};

/// The same indices select the text style and destination column in HeadingMetrics.
fn style(face: Face) -> jint {
    return match face {
        Face::First => 0,
        Face::Separator => 1,
        Face::Second => 2,
    };
}

/// Metrics adapter that asks the Kotlin heading measurer for ink bounds and UTF-16 advances.
/// Compose's typeface metrics stay in Kotlin,
/// so every probe crosses JNI with the face index and text.
struct AndroidMetrics<'a, 'local> {
    /// Borrowed JNI environment for this call,
    /// used for every string and array operation.
    env: &'a mut Env<'local>,
    /// Java heading measurer object whose ink,
    /// advances and place methods this adapter calls.
    host: JObject<'local>,
}

/// Implement the shared solver's host measurements over the Compose measurer.
impl Metrics for AndroidMetrics<'_, '_> {
    /// JNI failures propagate out of layout so the entry point can report false instead of a partial plan.
    type Error = Error;

    /// Ask Compose for one face's ink bounds packed into one long,
    /// avoiding an array allocation per probe.
    /// The solver probes many candidate fragments,
    /// so one JNI call keeps the layout synchronous and cheap.
    fn ink(
        &mut self,
        face: Face,
        text: &str,
        tracking: f32,
    ) -> JniResult<Ink> {
        let value = self.env.new_string(text)?;
        let argument = value.auto();
        let bounds = self
            .env
            .call_method(
                &self.host,
                jni_str!("ink"),
                jni_sig!("(ILjava/lang/String;F)J"),
                &[
                    JValue::Int(style(face)),
                    JValue::Object(&argument),
                    JValue::Float(tracking),
                ],
            )?
            .j()?;
        // Pack two signed pixel coordinates without allocating an array per probe.
        return Ok(Ink {
            left: (bounds >> i32::BITS) as i32,
            right: bounds as i32,
        });
    }

    /// Ask Compose for each UTF-16 unit's advance so the break finder can rank cuts without re-measuring every prefix.
    /// An empty string returns an empty table without crossing into Kotlin.
    fn advances(
        &mut self,
        face: Face,
        text: &str,
    ) -> JniResult<Vec<f32>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let value = self.env.new_string(text)?;
        let argument = value.auto();
        let result = self
            .env
            .call_method(
                &self.host,
                jni_str!("advances"),
                jni_sig!("(ILjava/lang/String;)[F"),
                &[JValue::Int(style(face)), JValue::Object(&argument)],
            )?
            .l()?;
        let array = JFloatArray::cast_local(self.env, result)?;
        let mut widths = vec![
            0.0;
            ArrayLength {
                array: &array
            }
            .run(self.env)?
        ];
        CopyArrayRegion::new(&array, &mut widths).run(self.env)?;
        return Ok(widths);
    }
}

/// Report completed heading lines back to the Kotlin measurer.
impl AndroidMetrics<'_, '_> {
    /// Place one line on its face's column with its measured ink and tracking.
    /// The Kotlin side aligns baselines and records tap targets from these calls,
    /// so each line's origin and ink travel together.
    fn emit(
        &mut self,
        face: Face,
        row: &Line,
    ) -> JniResult<()> {
        let value = self.env.new_string(&row.text)?;
        let argument = value.auto();
        return self
            .env
            .call_method(
                &self.host,
                jni_str!("place"),
                jni_sig!("(ILjava/lang/String;IIIF)V"),
                &[
                    JValue::Int(style(face)),
                    JValue::Object(&argument),
                    JValue::Int(row.x),
                    JValue::Int(row.ink.left),
                    JValue::Int(row.ink.width()),
                    JValue::Float(row.tracking),
                ],
            )?
            .v();
    }
}

/// One heading request carried into the JNI body:
/// the two names,
/// the measurer and the available space.
struct Heading<'local> {
    /// Java string holding the folder name before the slash.
    folder: JString<'local>,
    /// Java string holding the track title after the slash.
    title: JString<'local>,
    /// Java measurer object that answers ink and advance probes and receives the placed lines.
    host: JObject<'local>,
    /// Width,
    /// gap and em size in physical pixels supplied by the Compose layout.
    space: Space,
}

/// Read both names,
/// solve the pair and emit every placed line before returning to Kotlin.
impl<'local> JniBody<'local, ()> for Heading<'local> {
    /// Run one synchronous layout pass with the borrowed environment and report JNI failures upward.
    /// The body owns no handles beyond this call,
    /// so all Java references stay local to the thread.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<()> {
        let first = ReadJavaString {
            text: &self.folder,
        }
        .run(env)?;
        let second = ReadJavaString {
            text: &self.title,
        }
        .run(env)?;
        let mut metrics = AndroidMetrics {
            env,
            host: self.host,
        };
        let plan = paired_text::layout(&mut metrics, self.space, &first, &second)?;
        for line in &plan.first {
            metrics.emit(Face::First, line)?;
        }
        if let Some(slash) = plan.separator {
            metrics.emit(Face::Separator, &slash)?;
        }
        for line in &plan.second {
            metrics.emit(Face::Second, line)?;
        }
        return Ok(());
    }
}

/// NativeBridge entry point.
/// `run_with_env` contains panics at the JNI boundary.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeHeading<'local>(
    mut env: EnvUnowned<'local>,
    _bridge: JObject<'local>,
    host: JObject<'local>,
    folder: JString<'local>,
    title: JString<'local>,
    width: jint,
    gap: jint,
    em: jfloat,
) -> jboolean {
    let request = Heading {
        folder,
        title,
        host,
        space: Space {
            width,
            gap,
            em,
        },
    };
    return run_with_env(&mut env, "nativeHeading", request).is_some() as jboolean;
}
