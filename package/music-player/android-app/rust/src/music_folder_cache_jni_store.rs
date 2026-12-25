//! Kotlin calls behind the Android music-folder bridge and the provider executor they run on.
//! What:
//! `JniKotlinStore` wraps one Kotlin `MusicFolderCache` object and turns its result codes into I/O errors,
//! and re-exports the `ProviderExecutor` that runs each call off the caller's thread.
//! Why:
//! a provider can hang,
//! so its calls must leave the caller's thread,
//! own the main and cache actor threads.

/// Import the owned file type wrapped as the record-file handle.
use std::fs::File;
/// Import the owned name type.
use std::ffi::OsString;
/// Import the I/O result and error kinds.
use std::io;
/// Import the JNI environment types used by the calls.
use jni::{
    Env,
    JavaVM,
    jni_sig,
    jni_str,
    objects::{
        Global,
        JLongArray,
        JObject,
        JObjectArray,
        JString,
    },
    sys::jint,
};
/// Import the convenience value type for reading object fields.
use jni::objects::JValueOwned;
/// Import the shared record-file trait.
use truepeak_core::appended_records::RecordFile;
/// Import the shared cache entry shape.
use truepeak_core::music_folder_library::CacheFileEntry;
/// Import the error-code mapping helper.
use crate::music_folder_cache_folders::{
    CaughtException,
    error_with_exception,
};

/// A record file over a real file that maps a failed sync to the full-card error kind.
pub(crate) struct SyncMappedFile {
    /// The open operating-system file whose descriptor closes when this value drops.
    pub(crate) file: File,
}

/// Record-file methods of the descriptor wrapper.
impl RecordFile for SyncMappedFile {
    /// Read the file length from its metadata.
    fn len(&self) -> io::Result<u64> {
        return self.file.len();
    }

    /// Fill the buffer at an offset through the shared file implementation.
    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()> {
        return self.file.read_exact_at(buffer, offset);
    }

    /// Write bytes at an offset through the shared file implementation.
    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()> {
        return self.file.write_all_at(bytes, offset);
    }

    /// Resize the file through the shared file implementation.
    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()> {
        return self.file.set_len(length);
    }

    /// Force the file to storage.
    /// The error keeps its error number,
    /// which the answer hands to Kotlin.
    /// The shared logic asks this for facts files alone:
    /// on a full card every write succeeds and only this fails,
    /// and a file written anew is followed by the deletion of the older one.
    fn sync_all(&self) -> io::Result<()> {
        return self.file.sync_all();
    }
}

/// What:
///     `ProviderExecutor` is the one dedicated thread that runs each Kotlin provider call.
/// Why:
///     A hung provider must not hold the caller's thread,
///     and the executor runs every call off it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ProviderExecutor } from "./music_folder_cache_jni_provider_thread";
/// ```
pub(crate) use crate::music_folder_cache_jni_provider_thread::ProviderExecutor;

/// What:
///     `pub(crate) trait StoreCall<R>` is one JNI body the store runs with a lent `Env`.
///     `R` is the value the JNI calls answer.
/// Why:
///     `JavaVM::attach_current_thread` takes a callable and the body must carry its state;
///     a value that holds the state says the same thing with a name,
///     as `JniBody` does for the entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StoreCall<R> { run(store: JniKotlinStore, env: Env): Result<R>; }
/// ```
pub(crate) trait StoreCall<R> {
    /// Run the JNI calls with the lent environment.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<R>;
}

/// Kotlin object and Java VM used to call `MusicFolderCache` methods.
pub(crate) struct JniKotlinStore {
    /// Java VM used to attach the provider thread when it asks Kotlin.
    pub(crate) vm: JavaVM,
    /// Global reference to the Kotlin `MusicFolderCache` object.
    pub(crate) store: Global<JObject<'static>>,
}

/// What:
///     `fn missing_folder_key() -> io::Error` names the failure of a music folder that has no key.
/// Why:
///     `ok_or_else` needs a function to build the error,
///     and this one captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missingFolderKey = (): Error => new Error("the music folder has no key");
/// ```
fn missing_folder_key() -> io::Error {
    return io::Error::other("the music folder has no key");
}

/// What:
///     `struct TakeCaughtFailure` asks Kotlin for the exception it caught in the failing call.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeCaughtFailure { run(store, env) { ... } }
/// ```
struct TakeCaughtFailure;

/// What:
///     `impl StoreCall<Option<Global<JObject<'static>>>> for TakeCaughtFailure` reads the caught throwable.
/// Why:
///     The exception is handed to Kotlin in the failure answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<Global | undefined>
/// ```
impl StoreCall<Option<Global<JObject<'static>>>> for TakeCaughtFailure {
    /// Call Kotlin's `takeCaughtFailure` and wrap the throwable in a global reference.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<Option<Global<JObject<'static>>>> {
        let thrown: JObject = env
            .call_method(
                store.store.as_obj(),
                jni_str!("takeCaughtFailure"),
                jni_sig!("()Ljava/lang/Throwable;"),
                &[],
            )?
            .l()?;
        if thrown.is_null() {
            return Ok(None);
        }
        return Ok(Some(env.new_global_ref(&thrown)?));
    }
}

/// What:
///     `struct TextOf<'a>` asks one Kotlin method that answers a string or nothing.
///     `'a` is how long it lends the method name and the optional argument.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its two choices as fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TextOf { constructor(readonly method: string, readonly argument?: string) {} }
/// ```
struct TextOf<'a> {
    /// Kotlin method to call:
    /// `folderKey`,
    /// `openedPrefix` or `openedPathOfTrackUri`.
    method: &'a str,
    /// The track address passed to `openedPathOfTrackUri`,
    /// or nothing for the other two.
    argument: Option<&'a str>,
}

/// What:
///     `impl StoreCall<Option<String>> for TextOf<'_>` reads the Kotlin method's string answer.
/// Why:
///     A null string means the method had no text to give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<string | undefined>
/// ```
impl StoreCall<Option<String>> for TextOf<'_> {
    /// Call the chosen Kotlin method and read its string field when it is not null.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<Option<String>> {
        let value = match self.argument {
            Some(text) => {
                let passed: JString = env.new_string(text)?;
                env.call_method(
                    store.store.as_obj(),
                    jni_str!("openedPathOfTrackUri"),
                    jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"),
                    &[jni::JValue::Object(&passed)],
                )?
            }
            None if self.method == "folderKey" => env.call_method(
                store.store.as_obj(),
                jni_str!("folderKey"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?,
            None => env.call_method(
                store.store.as_obj(),
                jni_str!("openedPrefix"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?,
        };
        let object: JObject = value.l()?;
        if object.is_null() {
            return Ok(None);
        }
        let text: JString = JString::cast_local(env, object)?;
        return Ok(Some(text.try_to_string(env)?));
    }
}

/// What:
///     `struct ListCall` lists the cache folder's files through Kotlin.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ListCall { run(store, env) { ... } }
/// ```
struct ListCall;

/// What:
///     `impl StoreCall<Result<Vec<CacheFileEntry>, i32>> for ListCall` reads the three result arrays.
/// Why:
///     The list result holds names,
///     sizes and times,
///     or an error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<CacheFileEntry[] | number>
/// ```
impl StoreCall<Result<Vec<CacheFileEntry>, i32>> for ListCall {
    /// Call Kotlin's `list` and build one cache entry per name.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<Result<Vec<CacheFileEntry>, i32>> {
        let result_value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("list"),
            jni_sig!("()Ldev/monochromatic/musicplayer/MusicFolderListResult;"),
            &[],
        )?;
        let result: JObject = result_value.l()?;
        let code: jint = env.get_field(&result, jni_str!("errorCode"), jni_sig!("I"))?.i()?;
        if code != 0 {
            return Ok(Err(i32::from(code)));
        }
        let names_box: JObject = env.get_field(&result, jni_str!("names"), jni_sig!("[Ljava/lang/String;"))?.l()?;
        let sizes_box: JObject = env.get_field(&result, jni_str!("sizes"), jni_sig!("[J"))?.l()?;
        let modified_box: JObject = env.get_field(&result, jni_str!("modifiedNanos"), jni_sig!("[J"))?.l()?;
        let names = read_string_array(env, names_box)?;
        let sizes = read_long_array(env, sizes_box)?;
        let modified = read_long_array(env, modified_box)?;
        let mut entries: Vec<CacheFileEntry> = Vec::with_capacity(names.len());
        for (index, name) in names.iter().enumerate() {
            let size_value: i64 = sizes.get(index).copied().unwrap_or(0);
            let modified_value: i64 = modified.get(index).copied().unwrap_or(0);
            entries.push(CacheFileEntry {
                name: OsString::from(name.clone()),
                size: u64::try_from(size_value).unwrap_or(0),
                modified_nanos: i128::from(modified_value),
            });
        }
        return Ok(Ok(entries));
    }
}

/// Read one Java string array into owned Rust strings.
fn read_string_array(
    env: &mut Env<'_>,
    boxed: JObject<'_>,
) -> jni::errors::Result<Vec<String>> {
    let array: JObjectArray<'_, JString<'_>> = JObjectArray::<JString>::cast_local(env, boxed)?;
    let length: usize = array.len(env)?;
    let mut out: Vec<String> = Vec::with_capacity(length);
    for index in 0..length {
        let element: JString = array.get_element(env, index)?;
        out.push(element.try_to_string(env)?);
    }
    return Ok(out);
}

/// Read one Java long array into owned Rust numbers.
fn read_long_array(
    env: &mut Env<'_>,
    boxed: JObject<'_>,
) -> jni::errors::Result<Vec<i64>> {
    let array: JLongArray<'_> = JLongArray::cast_local(env, boxed)?;
    let length: usize = array.len(env)?;
    let mut out: Vec<i64> = vec![0_i64; length];
    array.get_region(env, 0, &mut out)?;
    return Ok(out);
}

/// Methods that call the Kotlin store and read its result fields.
impl JniKotlinStore {
    /// Run one JNI body on the current thread and turn a JNI failure into an I/O error.
    pub(crate) fn with_env<R>(
        &self,
        operation: &str,
        body: impl StoreCall<R>,
    ) -> io::Result<R> {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "JavaVM::attach_current_thread takes a callable that carries the JNI body; see doc/closure-lint-suppressions.md"
            )
        )]
        let outcome: jni::errors::Result<R> =
            self.vm.attach_current_thread(|env| return body.run(self, env));
        return match outcome {
            Ok(value) => Ok(value),
            Err(error) => {
                tracing::warn!(%error, operation, "the music folder store could not be asked");
                Err(io::Error::other("the music folder store call failed"))
            }
        };
    }

    /// The error of one failed Kotlin call,
    /// with the exception Kotlin caught during it.
    pub(crate) fn failed(&self, code: i32) -> io::Error {
        return error_with_exception(code, self.take_caught_failure());
    }

    /// Ask Kotlin for the exception it caught in the call that just failed.
    fn take_caught_failure(&self) -> Option<CaughtException> {
        let taken = self.with_env("takeCaughtFailure", TakeCaughtFailure);
        // A Kotlin call that cannot be asked was logged already; the code still stands.
        let exception: Global<JObject<'static>> = taken.ok()??;
        return Some(std::sync::Arc::new(exception));
    }

    /// Ask one Kotlin method that answers text or nothing.
    fn text_of(
        &self,
        method: &str,
        argument: Option<&str>,
    ) -> io::Result<Option<String>> {
        return self.with_env(
            method,
            TextOf {
                method,
                argument,
            },
        );
    }

    /// The key naming the folder that holds the cache;
    /// finding it asks the provider.
    pub(crate) fn folder_key(&self) -> io::Result<String> {
        return self
            .text_of("folderKey", None)?
            .ok_or_else(missing_folder_key);
    }

    /// The opened folder's path below the folder that holds the cache.
    pub(crate) fn opened_prefix(&self) -> io::Result<String> {
        return Ok(self.text_of("openedPrefix", None)?.unwrap_or_default());
    }

    /// A track address's path below the opened folder,
    /// or nothing when it lies outside.
    pub(crate) fn opened_path_of_track_uri(&self, track_uri: &str) -> io::Result<Option<String>> {
        return self.text_of("openedPathOfTrackUri", Some(track_uri));
    }

    /// Call the Kotlin list method and convert its result fields.
    pub(crate) fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let outcome = self.with_env("list", ListCall);
        return match outcome {
            Ok(Ok(entries)) => Ok(entries),
            Ok(Err(code)) => Err(self.failed(code)),
            Err(error) => Err(error),
        };
    }
}
