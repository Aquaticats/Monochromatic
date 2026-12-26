//! JNI entry point that reads one page's cached true peaks for the screen.
//!
//! Kotlin hands over the page's metadata arrays once and receives three floats per row:
//! the peak in dBTP (NaN when none is cached) and the peak kind code.

/// Import JNI helpers for borrowing an environment inside a panic-safe body.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the service actor handle's shared reference helper.
use crate::service::service_ref;
/// Import the JNI error result type used by helper bodies.
use jni::errors::Result as JniResult;
/// Import the JNI array and string wrapper types.
use jni::objects::{
    JClass,
    JFloatArray,
    JLongArray,
    JObjectArray,
    JString,
};
/// Import the JNI primitive and array result types.
use jni::sys::{
    jfloatArray,
    jint,
    jlong,
};
/// Import the JNI environment wrappers.
use jni::{
    Env,
    EnvUnowned,
};
/// Import the peak kind,
/// dBTP conversion and listed row type from the shared crate.
use truepeak_core::{
    PeakKind,
    PrivacyCacheListed,
    peak_dbtp,
};

/// Number of floats one row occupies in the page reply.
const PAGE_REPLY_SLOTS: usize = 3;
/// Float code for an exact measured peak.
const KIND_CODE_EXACT: f32 = 1.0;
/// Float code for a sampled or estimated peak.
const KIND_CODE_SAMPLED: f32 = 0.0;
/// Float code for the trailing page-fit flag when the page fit one read.
const PAGE_FIT_CODE_WHOLE: f32 = 1.0;
/// Float code for the trailing page-fit flag when the page did not fit one read.
const PAGE_FIT_CODE_PARTIAL: f32 = 0.0;

/// One page request read out of the JNI arrays.
struct PageRequest {
    /// Unit view the page belongs to.
    unit: String,
    /// Page rows in page order.
    listed: Vec<PrivacyCacheListed>,
    /// Visible screen window,
    /// or `None` for the whole page.
    screen: Option<(usize, usize)>,
}

/// Read one string array element and release its local reference.
fn read_string_element<'local>(
    env: &mut Env<'local>,
    array: &JObjectArray<'local, JString<'local>>,
    index: usize,
) -> JniResult<String> {
    let element: JString = array.get_element(env, index)?;
    let text = element.try_to_string(env)?;
    env.delete_local_ref(element);
    return Ok(text);
}

/// Body reading the page metadata arrays from one JNI call.
struct ReadPageBody<'a, 'local> {
    /// Unit identity string passed by Kotlin.
    unit: &'a JString<'local>,
    /// Parent folder name per row.
    folders: &'a JObjectArray<'local, JString<'local>>,
    /// File name per row.
    names: &'a JObjectArray<'local, JString<'local>>,
    /// Byte sizes per row.
    sizes: &'a JLongArray<'local>,
    /// Modification times in nanoseconds per row.
    mtimes: &'a JLongArray<'local>,
    /// First visible page position,
    /// or negative for the whole page.
    screen_start: jint,
    /// Visible row count,
    /// or negative for the whole page.
    screen_count: jint,
}

/// Convert the JNI page arguments into one page request.
impl<'local> JniBody<'local, Option<PageRequest>> for ReadPageBody<'_, 'local> {
    /// Read every array and build the page rows.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<PageRequest>> {
        let unit = self.unit.try_to_string(env)?;
        let count = self.folders.len(env)?;
        if self.names.len(env)? != count
            || self.sizes.len(env)? != count
            || self.mtimes.len(env)? != count
        {
            return Ok(None);
        }
        let mut size_values: Vec<i64> = vec![0_i64; count];
        let mut mtime_values: Vec<i64> = vec![0_i64; count];
        self.sizes.get_region(env, 0, &mut size_values)?;
        self.mtimes.get_region(env, 0, &mut mtime_values)?;
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(count);
        for index in 0..count {
            let folder = read_string_element(env, self.folders, index)?;
            let name = read_string_element(env, self.names, index)?;
            let folders = if folder.is_empty() {
                Vec::new()
            } else {
                vec![folder]
            };
            listed.push(PrivacyCacheListed {
                folder: folders,
                name,
                size: u64::try_from(size_values[index]).unwrap_or(0),
                mtime_ns: i128::from(mtime_values[index]),
                btime_ns: None,
            });
        }
        let screen = if self.screen_start < 0 || self.screen_count < 0 {
            None
        } else {
            Some((self.screen_start as usize, self.screen_count as usize))
        };
        return Ok(Some(PageRequest {
            unit,
            listed,
            screen,
        }));
    }
}

/// Body allocating the page reply float array.
struct PageReplyBody<'a> {
    /// Interleaved peak and kind floats for every page row.
    slots: &'a [f32],
}

/// Copy the page reply slots into a Java float array.
impl<'local> JniBody<'local, JFloatArray<'local>> for PageReplyBody<'_> {
    /// Build the Java float array holding every row's peak and kind code.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JFloatArray<'local>> {
        let array = JFloatArray::new(env, self.slots.len())?;
        array.set_region(env, 0, self.slots)?;
        return Ok(array);
    }
}

/// Build the float reply slots from one page answer.
fn reply_slots(answer: &crate::service::PageReply) -> Vec<f32> {
    let mut slots: Vec<f32> = vec![f32::NAN; answer.decisions.len() * PAGE_REPLY_SLOTS + 1];
    for (index, decision) in answer.decisions.iter().enumerate() {
        let Some(cached) = decision else {
            continue;
        };
        let base = index * PAGE_REPLY_SLOTS;
        slots[base] = peak_dbtp(f64::from(cached.measured_peak)) as f32;
        slots[base + 1] = match cached.peak_kind() {
            PeakKind::Exact => KIND_CODE_EXACT,
            PeakKind::Sampled => KIND_CODE_SAMPLED,
        };
        // What:     the length the file had when it was read, so a row needs no read of the file.
        slots[base + 2] = cached.duration_secs as f32;
    }
    let flag_index = answer.decisions.len() * PAGE_REPLY_SLOTS;
    slots[flag_index] = if answer.whole_page {
        PAGE_FIT_CODE_WHOLE
    } else {
        PAGE_FIT_CODE_PARTIAL
    };
    return slots;
}

/// Read one page request and build its float reply.
#[allow(clippy::too_many_arguments)]
fn answer_page<'local>(
    mut env: EnvUnowned<'local>,
    handle: jlong,
    unit: JString<'local>,
    folders: JObjectArray<'local, JString<'local>>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
    screen_start: jint,
    screen_count: jint,
    ahead: bool,
) -> jfloatArray {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("peek peaks: null service handle; no peaks");
        return JFloatArray::default().into_raw();
    };
    let body = ReadPageBody {
        unit: &unit,
        folders: &folders,
        names: &names,
        sizes: &sizes,
        mtimes: &mtimes,
        screen_start,
        screen_count,
    };
    let Some(Some(request)) = run_with_env(&mut env, "nativePeekPeaks", body) else {
        return JFloatArray::default().into_raw();
    };
    let answer = if ahead {
        service.get_page_ahead(request.unit, request.listed, request.screen)
    } else {
        service.get_page_reply(request.unit, request.listed, request.screen)
    };
    let slots = reply_slots(&answer);
    let reply = run_with_env(
        &mut env,
        "nativePeekPeaks reply",
        PageReplyBody {
            slots: &slots,
        },
    )
    .unwrap_or_default();
    return reply.into_raw();
}

/// Read all cached true peaks for one page in one lookup.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativePeekPeaks<'local>(
    env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
    folders: JObjectArray<'local, JString<'local>>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
    screen_start: jint,
    screen_count: jint,
) -> jfloatArray {
    return answer_page(
        env,
        handle,
        unit,
        folders,
        names,
        sizes,
        mtimes,
        screen_start,
        screen_count,
        false,
    );
}

/// Read the cached true peaks of the rows around one screen for read ahead.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativePeekPeaksAhead<
    'local,
>(
    env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
    folders: JObjectArray<'local, JString<'local>>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
    screen_start: jint,
    screen_count: jint,
) -> jfloatArray {
    return answer_page(
        env,
        handle,
        unit,
        folders,
        names,
        sizes,
        mtimes,
        screen_start,
        screen_count,
        true,
    );
}
