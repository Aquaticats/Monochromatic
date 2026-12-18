//! One synchronous layout call. The Compose measurer and all strings stay
//! local to the caller's thread. Neither the player nor a native handle owns them.

use crate::jni_call::{
    ArrayLength,
    CopyArrayRegion,
    JniBody,
    ReadJavaString,
    run_with_env,
};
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

struct AndroidMetrics<'a, 'local> {
    env: &'a mut Env<'local>,
    host: JObject<'local>,
}

impl Metrics for AndroidMetrics<'_, '_> {
    type Error = Error;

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

impl AndroidMetrics<'_, '_> {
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

struct Heading<'local> {
    folder: JString<'local>,
    title: JString<'local>,
    host: JObject<'local>,
    space: Space,
}

impl<'local> JniBody<'local, ()> for Heading<'local> {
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

/// NativeBridge entry point. `run_with_env` contains panics at the JNI boundary.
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
