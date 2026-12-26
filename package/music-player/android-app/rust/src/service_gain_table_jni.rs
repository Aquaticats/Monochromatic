//! JNI entries for the in-memory table of track gains.
//!
//! What:
//! `nativeTableGain` answers one track's saved gain from the table without waiting for the cache actor,
//! and `nativeSetStartableTracks` names the playing and open pages plus the visible rows without waiting.
//! Why:
//! A track start on Android reads the table at once,
//! and every scroll sends only page names and bounded visible rows.

/// Import JNI helpers for reading strings and array elements inside a panic-guarded body.
use crate::jni_call::{
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// Import the service handle reference helper and the compact startable message.
use crate::service::{
    StartableRequest,
    service_ref,
};
/// Import the JNI error result type used by helper bodies.
use jni::errors::Result as JniResult;
/// Import the JNI array,
/// class and string wrapper types used by the entries.
use jni::objects::{
    JClass,
    JObjectArray,
    JString,
};
/// Import the JNI primitive result types of the entries.
use jni::sys::{
    jfloat,
    jint,
    jlong,
};
/// Import the JNI environment wrappers used by every entry point.
use jni::{
    Env,
    EnvUnowned,
};

/// What:
///     `const GAIN_NOT_KNOWN: jfloat = f32::NAN` is the float answer for a track the table does not know.
/// Why:
///     Every real gain is finite and positive,
///     so a not-a-number answer marks absence without a second return channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GAIN_NOT_KNOWN = Number.NaN; // Kotlin's Float.isNaN maps it back to null
/// ```
const GAIN_NOT_KNOWN: jfloat = f32::NAN;

/// Helper body reading one Java string where an empty string means no value.
struct ReadOptionalJavaString<'a, 'local> {
    /// Borrowed Java string to convert.
    text: &'a JString<'local>,
}

/// Run the optional Java string conversion inside the borrowed JNI environment.
impl<'local> JniBody<'local, Option<String>> for ReadOptionalJavaString<'_, 'local> {
    /// Read the string and map an empty value to None.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<String>> {
        let text: String = self.text.try_to_string(env)?;
        if text.is_empty() {
            return Ok(None);
        }
        return Ok(Some(text));
    }
}

/// Helper body reading a Java string array into owned Rust strings.
struct ReadJavaStrings<'a, 'local> {
    /// Borrowed Java array of track addresses to convert.
    texts: &'a JObjectArray<'local, JString<'local>>,
}

/// Run the Java string-array conversion inside the borrowed JNI environment.
impl<'local> JniBody<'local, Vec<String>> for ReadJavaStrings<'_, 'local> {
    /// Read every element into an owned `String`,
    /// releasing each local reference.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Vec<String>> {
        // What:     `let count = self.texts.len(env)?;` asks the JVM how many addresses the array holds.
        // Why:      The loop visits every element once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = texts.length;
        // ```
        let count: usize = self.texts.len(env)?;
        // What:     `Vec::with_capacity(count)` reserves the owned output list for all addresses.
        // Why:      Every element is copied before the Java references are released.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: string[] = [];
        // ```
        let mut out: Vec<String> = Vec::with_capacity(count);
        // What:     `for index in 0..count` visits each array position and copies its Java string.
        // Why:      Each address becomes an owned `String` the actor can keep after the JNI call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = 0; index < count; index++) out.push(texts[index]);
        // ```
        for index in 0..count {
            // What:     Take the array element as a `JString`, copy its text, then delete the local reference.
            // Why:      The JNI local reference table is bounded, and one call may send many addresses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const element = texts[index]; const text = element.toString(); element.release(); out.push(text);
            // ```
            let element: JString = self.texts.get_element(env, index)?;
            let text: String = element.try_to_string(env)?;
            env.delete_local_ref(element);
            out.push(text);
        }
        // What:     Return the owned address list as the body's success value.
        // Why:      The JNI entry queues this list for the actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return Ok(out);
    }
}

/// Answer one track's saved gain from the memory table at once,
/// or NaN when it is not known.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTableGain<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uri: JString<'local>,
) -> jfloat {
    // What:     Rebuild the service handle reference, returning not-known when there is no service.
    // Why:      A load before any service exists must not create one or wait; it answers "not known".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = serviceRef(handle); if (service === null) return Number.NaN;
    // ```
    let Some(service) = service_ref(handle) else {
        return GAIN_NOT_KNOWN;
    };
    // What:     Copy the Java track address into an owned `String`.
    // Why:      The key derivation hashes the address text outside the JNI callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = runWithEnv(env, "nativeTableGain", () => readJavaString(uri)); if (address === null) return Number.NaN;
    // ```
    let Some(address) = run_with_env(
        &mut env,
        "nativeTableGain",
        ReadJavaString {
            text: &uri,
        },
    ) else {
        return GAIN_NOT_KNOWN;
    };
    // What:     Read the track's gain from the lock-free table reader and answer it, or NaN on a miss.
    // Why:      The read never sends a message to the cache actor and never waits for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gain = service.gainOfTrack(address); return gain === undefined ? Number.NaN : gain;
    // ```
    return match service.gain_of_track(&address) {
        Some(gain) => gain,
        None => GAIN_NOT_KNOWN,
    };
}

/// Send the named pages,
/// saved track,
/// and visible rows to the actor without waiting for a reply.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeSetStartableTracks<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    saved: JString<'local>,
    playing_page: JString<'local>,
    open_page: JString<'local>,
    visible_page: JObjectArray<'local, JString<'local>>,
    visible_search: JObjectArray<'local, JString<'local>>,
) {
    // What:     Rebuild the service handle reference, returning when there is no service.
    // Why:      With no service yet there is no gain table to prefer these tracks in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = serviceRef(handle); if (service === null) return;
    // ```
    let Some(service) = service_ref(handle) else {
        return;
    };
    // What:     Read the saved track and page names, where an empty string means absent.
    // Why:      Page names keep the message constant-size whatever the page's row count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = runWithEnv(env, "saved", () => optionalString(savedArg));
    // ```
    let Some(saved_option) = run_with_env(
        &mut env,
        "nativeSetStartableTracks.saved",
        ReadOptionalJavaString {
            text: &saved,
        },
    ) else {
        return;
    };
    let Some(playing_page_option) = run_with_env(
        &mut env,
        "nativeSetStartableTracks.playing",
        ReadOptionalJavaString {
            text: &playing_page,
        },
    ) else {
        return;
    };
    let Some(open_page_option) = run_with_env(
        &mut env,
        "nativeSetStartableTracks.open",
        ReadOptionalJavaString {
            text: &open_page,
        },
    ) else {
        return;
    };
    // What:     Read the two visible-row arrays into owned Rust strings.
    // Why:      The actor keeps these screenful lists after the JNI call returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visiblePage = readStrings(visiblePageArg); const visibleSearch = readStrings(visibleSearchArg);
    // ```
    let Some(visible_page_rows) = run_with_env(
        &mut env,
        "nativeSetStartableTracks.visible_page",
        ReadJavaStrings {
            texts: &visible_page,
        },
    ) else {
        return;
    };
    let Some(visible_search_rows) = run_with_env(
        &mut env,
        "nativeSetStartableTracks.visible_search",
        ReadJavaStrings {
            texts: &visible_search,
        },
    ) else {
        return;
    };
    // What:     Queue the compact message for the actor and return without waiting for any reply.
    // Why:      The player sends this message without blocking a frame on the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // service.setStartableRequest({ saved, playingPage: playing_page, openPage: open_page, visiblePage, visibleSearch });
    // ```
    service.set_startable_request(StartableRequest {
        saved: saved_option,
        playing_page: playing_page_option,
        open_page: open_page_option,
        visible_page: visible_page_rows,
        visible_search: visible_search_rows,
    });
}

/// Send a new automatic or whole-MB memory limit to the actor without waiting for a reply.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeSetMemoryLimit<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    megabytes: jint,
) {
    // What:     Rebuild the service handle reference, returning when there is no service.
    // Why:      A limit given before the service exists is carried through service creation instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = serviceRef(handle); if (service === null) return;
    // ```
    let Some(service) = service_ref(handle) else {
        return;
    };
    // What:     Map the JNI integer to a chosen whole-MB limit or None for Automatic.
    // Why:      Kotlin sends zero for Automatic and a positive whole number for a chosen size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = limitMegabytesFromJint(megabytes);
    // ```
    let limit: Option<usize> = crate::service_memory_limit::limit_megabytes_from_jint(megabytes);
    // What:     Queue the limit message on the service without waiting for the actor.
    // Why:      The settings row returns at once while the actor applies the limit on its thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // service.setMemoryLimit(limit);
    // ```
    crate::read_ahead::note_memory_limit(limit);
    service.set_memory_limit(limit);
}
