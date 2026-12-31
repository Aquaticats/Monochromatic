//! JNI body values for the template entries in `template_jni.rs`.
//!
//! What:
//! one single-track evaluator and one caret-rule body.
//! Why:
//! keeping them in a sibling file keeps `template_jni.rs` within the code-line budget.

/// Import the JNI body trait the entries implement.
use crate::jni_call::JniBody;
/// Import the reader that copies one Java string into Rust text.
use crate::template_jni_read::read_string;
/// Import the single-template evaluator and its caret rule.
use crate::template_jni_rows::{
    evaluate_one,
    inside_formula,
};
/// Import the JNI environment,
/// wrappers and primitive types the bodies take.
use jni::{
    Env,
    errors::Result as JniResult,
    objects::JString,
    sys::{
        jboolean,
        jdouble,
        jint,
    },
};

/// Body evaluating one template for one track and returning its prefixed reply string.
pub(crate) struct EvaluateBody<'a, 'local> {
    /// Template text.
    pub(crate) template: &'a JString<'local>,
    /// Whether the playing template's extra fields are allowed.
    pub(crate) playing: jboolean,
    /// Track title.
    pub(crate) title: &'a JString<'local>,
    /// Track file name.
    pub(crate) file: &'a JString<'local>,
    /// Track extension.
    pub(crate) ext: &'a JString<'local>,
    /// Track folder.
    pub(crate) folder: &'a JString<'local>,
    /// Track display path.
    pub(crate) path: &'a JString<'local>,
    /// Whether the duration is present.
    pub(crate) length_present: jboolean,
    /// Duration in seconds.
    pub(crate) length: jdouble,
    /// Whether the peak text is present.
    pub(crate) peak_present: jboolean,
    /// Peak text.
    pub(crate) peak: &'a JString<'local>,
    /// Whether the place in folder is present.
    pub(crate) place_present: jboolean,
    /// Place in folder.
    pub(crate) place: jint,
    /// Whether the folder total is present.
    pub(crate) total_present: jboolean,
    /// Folder total.
    pub(crate) total: jint,
}

/// Read the track fields,
/// evaluate the template and return the Java reply string.
impl<'local> JniBody<'local, JString<'local>> for EvaluateBody<'_, 'local> {
    /// Read every field and return `S` plus the shown text or `R` when refused.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JString<'local>> {
        // What: `reply` is the prefixed evaluation result.
        // Why: the caller tells a shown line (possibly empty) from a refusal.
        let reply: String = evaluate_one(
            &read_string(env, self.template)?,
            self.playing,
            &read_string(env, self.title)?,
            &read_string(env, self.file)?,
            &read_string(env, self.ext)?,
            &read_string(env, self.folder)?,
            &read_string(env, self.path)?,
            self.length_present,
            self.length,
            self.peak_present,
            &read_string(env, self.peak)?,
            self.place_present,
            self.place,
            self.total_present,
            self.total,
        );
        return env.new_string(reply);
    }
}

/// Body answering whether a caret lies inside one of a template's formulas.
pub(crate) struct InsideFormulaBody<'a, 'local> {
    /// Template text.
    pub(crate) text: &'a JString<'local>,
    /// Caret offset in UTF-16 units.
    pub(crate) caret: jint,
}

/// Read the template text and answer the caret rule.
impl<'local> JniBody<'local, bool> for InsideFormulaBody<'_, 'local> {
    /// Read the text and test the caret against its formula spans.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<bool> {
        return Ok(inside_formula(&self.text.try_to_string(env)?, self.caret));
    }
}
