//! JNI bridge to the shared `audio-file-facts` package (D188).
//!
//! What:
//! Kotlin opens the file once,
//! asks this bridge to read its facts,
//! and keeps the returned handle while File details
//! is open.
//! Each refresh of the dialog asks for the finished rows again with what the app has learned since.
//! Why:
//! The tag order and wording belong to `package/audio-file-facts/core-rust`;
//! Kotlin only adds what Android knows and
//! draws the rows.

/// Import the Java string wrapper for the extension and the app-known values.
use jni::objects::{
    JClass,
    JString,
};
/// Import the raw JNI result types of the three exports.
use jni::sys::{
    jdouble,
    jint,
    jlong,
    jstring,
};
/// Import the borrowed environment type and its callable wrapper.
use jni::EnvUnowned;
/// Import the JNI error result type used by the helper bodies.
use jni::errors::Result as JniResult;
/// Import the panic-guarded JNI body runner and the shared string reader.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the shared fact reader,
/// its finished row types,
/// and the app-known values.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    FactGroup,
    KnownByTheApp,
    ordered_groups,
    read_facts,
};
/// Import the owned file type that duplicates the descriptor.
use std::fs::File;
/// Import the borrowed and owned descriptor types used for the duplicate.
use std::os::fd::{
    BorrowedFd,
    RawFd,
};

/// Reads the facts of one file descriptor and returns an opaque handle,
/// or zero when the file could not be read.
///
/// What:
///     `fd` is borrowed for this call and duplicated into an owned file the reader consumes;
///     `extension` is the file
///     name's extension or empty when there is none.
/// Why:
///     Kotlin closes its descriptor in every case while the returned facts stay readable until released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare function nativeReadAudioFileFacts(fd: number, extension: string): bigint;
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeReadAudioFileFacts<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    fd: jint,
    extension: JString<'local>,
) -> jlong {
    /// What the call carries into the JNI body.
    struct ReadFactsBody<'local> {
        /// The borrowed descriptor number handed in by Kotlin.
        fd: RawFd,
        /// The extension hint string,
        /// possibly empty.
        extension: JString<'local>,
    }

    /// Run the fact read with a usable JNI environment.
    impl<'local> JniBody<'local, jlong> for ReadFactsBody<'local> {
        /// Duplicate the descriptor,
        /// read the facts,
        /// and box them behind a handle.
        fn run(
            self,
            env: &mut jni::Env<'local>,
        ) -> JniResult<jlong> {
            /// The extension hint,
            /// or nothing when the string is empty or unreadable.
            let extension_text: Option<String> = match self.extension.try_to_string(env) {
                Ok(text) => {
                    if text.is_empty() {
                        None
                    } else {
                        Some(text)
                    }
                }
                Err(_) => None,
            };
            // What: `BorrowedFd::borrow_raw` wraps Kotlin's open descriptor without owning it.
            // Why: Kotlin closes its descriptor when the call returns, and a duplicate keeps this read valid.
            let borrowed: BorrowedFd = unsafe { BorrowedFd::borrow_raw(self.fd) };
            /// Our own copy of the descriptor,
            /// closed when the reader drops it.
            let owned = match borrowed.try_clone_to_owned() {
                Ok(cloned) => cloned,
                Err(_) => return Ok(0),
            };
            /// The owned file the shared reader consumes and drops.
            let file: File = File::from(owned);
            /// The extension as a borrowed string slice for the shared reader.
            let extension_slice: Option<&str> = match extension_text.as_deref() {
                Some(text) => Some(text),
                None => None,
            };
            // What: `Box::new(file)` erases the file into the media source trait object.
            // Why: The shared reader takes ownership of its source and never decodes sound.
            let facts = read_facts(Box::new(file), extension_slice);
            let found = match facts {
                Some(value) => value,
                None => return Ok(0),
            };
            // What: `Box::into_raw` releases the box without freeing it and yields the address.
            // Why: Kotlin holds a plain number across the boundary until it releases the handle.
            let boxed = Box::new(found);
            /// The opaque handle of the boxed facts.
            let raw: *mut AudioFileFacts = Box::into_raw(boxed);
            return Ok(raw as jlong);
        }
    }

    // What: `run_with_env` lends a usable environment to the body and turns panics or JNI errors into None.
    // Why: A failure to read the facts leaves zero, which the rows render as Unknown fields.
    let handle: Option<jlong> = run_with_env(
        &mut env,
        "nativeReadAudioFileFacts",
        ReadFactsBody {
            fd: fd as RawFd,
            extension,
        },
    );
    return handle.unwrap_or(0);
}

/// Releases one facts handle returned by `nativeReadAudioFileFacts`;
/// zero is a no-op.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare function nativeReleaseAudioFileFacts(handle: bigint): void;
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeReleaseAudioFileFacts<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    // What: `Box::from_raw` takes ownership of the boxed facts again.
    // Why: Dropping the box frees its text after the dialog no longer asks for rows.
    let pointer = handle as usize as *mut AudioFileFacts;
    let boxed: Box<AudioFileFacts> = unsafe { Box::from_raw(pointer) };
    drop(boxed);
}

/// Returns the finished D188 groups encoded as one length-prefixed string,
/// or null on a JNI failure.
///
/// What:
///     `size_bytes` below zero,
///     an empty date string,
///     and a NaN duration mean absent;
///     `true_peak` and
///     `playback_level` are finished words from Kotlin.
/// Why:
///     The dialog can ask again whenever a level arrives while it is open,
///     without re-reading the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare function nativeOrderedFacts(handle: bigint, sizeBytes: bigint, modified: string, created: string,
///   durationSecs: number, truePeak: string, playbackLevel: string): string | null;
/// ```
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeOrderedFacts<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    size_bytes: jlong,
    modified: JString<'local>,
    created: JString<'local>,
    duration_secs: jdouble,
    true_peak: JString<'local>,
    playback_level: JString<'local>,
) -> jstring {
    /// What the call carries into the JNI body.
    struct OrderedFactsBody<'local> {
        /// The opaque facts handle,
        /// or zero for unreadable facts.
        handle: jlong,
        /// Byte size,
        /// or a negative value when unknown.
        size_bytes: jlong,
        /// Formatted modification date,
        /// or empty.
        modified: JString<'local>,
        /// Formatted creation date,
        /// or empty.
        created: JString<'local>,
        /// Measured duration in seconds,
        /// or NaN.
        duration_secs: jdouble,
        /// Finished true peak words.
        true_peak: JString<'local>,
        /// Finished playback level words.
        playback_level: JString<'local>,
    }

    /// Run the row ordering with a usable JNI environment.
    impl<'local> JniBody<'local, jstring> for OrderedFactsBody<'local> {
        /// Build the known-by-the-app values,
        /// ask the shared package,
        /// and encode the answer.
        fn run(
            self,
            env: &mut jni::Env<'local>,
        ) -> JniResult<jstring> {
            /// Modification date text copied out of its Java string.
            let modified_text: String = self.modified.try_to_string(env)?;
            /// Creation date text copied out of its Java string.
            let created_text: String = self.created.try_to_string(env)?;
            /// True peak words copied out of their Java string.
            let true_peak_text: String = self.true_peak.try_to_string(env)?;
            /// Playback level words copied out of their Java string.
            let playback_level_text: String = self.playback_level.try_to_string(env)?;
            /// Optional modification date for the shared package.
            let modified_value: Option<String> = if modified_text.is_empty() {
                None
            } else {
                Some(modified_text)
            };
            /// Optional creation date for the shared package.
            let created_value: Option<String> = if created_text.is_empty() {
                None
            } else {
                Some(created_text)
            };
            /// Optional size for the shared package.
            let size_value: Option<u64> = if self.size_bytes < 0 {
                None
            } else {
                Some(self.size_bytes as u64)
            };
            /// Optional duration for the shared package.
            let duration_value: Option<f64> = if self.duration_secs.is_nan() || self.duration_secs < 0.0 {
                None
            } else {
                Some(self.duration_secs)
            };
            // What: `KnownByTheApp` carries the values Android alone knows into the shared ordering.
            // Why: The shared package mixes them with tags in the one D188 list.
            let app = KnownByTheApp {
                size_bytes: size_value,
                modified: modified_value,
                created: created_value,
                duration_secs: duration_value,
                true_peak: true_peak_text,
                playback_level: playback_level_text,
            };
            // What: A zero handle stands for facts the file could not give, which the shared package renders as Unknown.
            // Why: The dialog keeps its file rows and Sound placeholders for an unreadable file.
            let groups: Vec<FactGroup> = if self.handle == 0 {
                ordered_groups(None, &app)
            } else {
                /// The boxed facts borrowed for this ordering call.
                let pointer = self.handle as usize as *const AudioFileFacts;
                let facts: &AudioFileFacts = unsafe { &*pointer };
                ordered_groups(Some(facts), &app)
            };
            /// The length-prefixed text Kotlin decodes back into groups and rows.
            let encoded: String = encode_groups(&groups);
            // What: `env.new_string` copies the finished text into a Java String.
            // Why: The rows cross back to Kotlin as one immutable value.
            let text: JString<'local> = env.new_string(encoded)?;
            return Ok(text.into_raw());
        }
    }

    // What: `run_with_env` guards panics and JNI failures and answers null in either case.
    // Why: The dialog treats no encoded text as no rows instead of crashing.
    let answer: Option<jstring> = run_with_env(
        &mut env,
        "nativeOrderedFacts",
        OrderedFactsBody {
            handle,
            size_bytes,
            modified,
            created,
            duration_secs,
            true_peak,
            playback_level,
        },
    );
    return match answer {
        Some(value) => value,
        None => std::ptr::null_mut(),
    };
}

/// Encodes groups and rows as decimal byte-length prefixes and the row flag.
///
/// What:
///     Every count and text starts with its decimal length and a colon;
///     a row ends with the flag `0` or `1`.
/// Why:
///     Lengths keep every tag's text whole,
///     whatever delimiters or newlines it holds.
fn encode_groups(groups: &[FactGroup]) -> String {
    /// The growing encoded text.
    let mut out: String = String::new();
    write_number(&mut out, groups.len());
    for group in groups {
        write_text(&mut out, &group.heading);
        write_number(&mut out, group.rows.len());
        for row in &group.rows {
            write_text(&mut out, &row.label);
            write_text(&mut out, &row.value);
            out.push(if row.stands_below_its_label {
                '1'
            } else {
                '0'
            });
        }
    }
    return out;
}

/// Appends one count as decimal digits and a colon.
fn write_number(
    out: &mut String,
    value: usize,
) {
    out.push_str(&value.to_string());
    out.push(':');
}

/// Appends one text's byte length,
/// a colon,
/// and the text itself.
fn write_text(
    out: &mut String,
    value: &str,
) {
    write_number(out, value.len());
    out.push_str(value);
}

#[cfg(test)]
mod file_facts_jni_tests {
    use super::*;
    use monochromatic_audio_file_facts::FactRow;

    /// The encoded form is pinned so Kotlin's decoder and this encoder agree byte for byte.
    #[test]
    fn groups_encode_with_byte_lengths_and_row_flags() {
        /// One group with an ordinary row and one long text below its label.
        let groups: Vec<FactGroup> = vec![FactGroup {
            heading: "Sound".to_string(),
            rows: vec![
                FactRow {
                    label: "Title".to_string(),
                    value: "Song".to_string(),
                    stands_below_its_label: false,
                },
                FactRow {
                    label: "Lyrics".to_string(),
                    value: "line one\nline two".to_string(),
                    stands_below_its_label: true,
                },
            ],
        }];
        assert_eq!(
            encode_groups(&groups),
            "1:5:Sound2:5:Title4:Song06:Lyrics17:line one\nline two1"
        );
    }

    /// Byte lengths count UTF-8 bytes,
    /// not characters,
    /// so a two-byte letter decodes whole.
    #[test]
    fn text_lengths_count_utf8_bytes() {
        /// One row whose label and value both hold multi-byte characters.
        let groups: Vec<FactGroup> = vec![FactGroup {
            heading: "Other".to_string(),
            rows: vec![FactRow {
                label: "Größe".to_string(),
                value: "é".to_string(),
                stands_below_its_label: false,
            }],
        }];
        assert_eq!(encode_groups(&groups), "1:5:Other1:7:Größe2:é0");
    }
}
