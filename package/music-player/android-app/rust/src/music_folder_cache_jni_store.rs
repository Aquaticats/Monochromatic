//! Kotlin calls and the dedicated provider thread behind the Android music-folder bridge.
//! What:
//! `ProviderExecutor` owns one thread that runs every Kotlin provider call,
//! and `JniKotlinStore` wraps one Kotlin `MusicFolderCache` object and turns its result codes into I/O errors.
//! Why:
//! a provider can hang,
//! so its calls must leave the caller's thread,
//! own the main and cache actor threads.

/// Import the error-code mapping helper.
use crate::music_folder_cache_folders::{
    CaughtException,
    error_with_exception,
};
/// Import the convenience value type for reading object fields.
use jni::objects::JValueOwned;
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
/// Import the owned name type.
use std::ffi::OsString;
/// Import the owned file type wrapped as the record-file handle.
use std::fs::File;
/// Import the I/O result and error kinds.
use std::io;
/// Import the channel types for jobs sent to the dedicated provider thread.
use std::sync::mpsc;
/// Import the join handle of the dedicated provider thread.
use std::thread::JoinHandle;
/// Import the shared record-file trait.
use truepeak_core::appended_records::RecordFile;
/// Import the shared cache entry shape.
use truepeak_core::music_folder_library::CacheFileEntry;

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

/// One dedicated provider thread that runs every Kotlin provider call away from the caller's thread.
pub(crate) struct ProviderExecutor {
    /// Channel carrying jobs to the provider thread.
    pub(crate) sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>,
    /// Provider thread joined when this executor drops.
    pub(crate) join: Option<JoinHandle<()>>,
}

/// Methods of the provider executor.
impl ProviderExecutor {
    /// Start one named provider thread.
    pub(crate) fn start() -> io::Result<ProviderExecutor> {
        let (sender, receiver) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
        let join: JoinHandle<()> = std::thread::Builder::new()
            .name("music-folder-provider".to_owned())
            .spawn(move || {
                while let Ok(job) = receiver.recv() {
                    job();
                }
            })
            .map_err(|error| return io::Error::other(error.to_string()))?;
        return Ok(ProviderExecutor {
            sender,
            join: Some(join),
        });
    }

    /// Run one job on the provider thread and wait for its answer.
    pub(crate) fn run<F, R>(
        &self,
        job: F,
    ) -> io::Result<R>
    where
        F: FnOnce() -> io::Result<R> + Send + 'static,
        R: Send + 'static,
    {
        let (reply_sender, reply_receiver) = mpsc::sync_channel::<io::Result<R>>(1);
        let boxed: Box<dyn FnOnce() + Send + 'static> = Box::new(move || {
            let outcome: io::Result<R> = job();
            let _ = reply_sender.send(outcome);
        });
        self.sender.send(boxed).map_err(|_| {
            return io::Error::new(io::ErrorKind::BrokenPipe, "the provider thread stopped");
        })?;
        return match reply_receiver.recv() {
            Ok(outcome) => outcome,
            Err(_) => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the provider thread stopped before answering",
            )),
        };
    }
}

/// Releasing the provider thread when the executor drops.
impl Drop for ProviderExecutor {
    /// Close the job channel and join the provider thread.
    fn drop(&mut self) {
        let (sender, _) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
        let old: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>> =
            std::mem::replace(&mut self.sender, sender);
        drop(old);
        // Detach rather than join: a provider call that hangs must not make closing the app wait.
        self.join.take();
    }
}

/// Kotlin object and Java VM used to call `MusicFolderCache` methods.
pub(crate) struct JniKotlinStore {
    /// Java VM used to attach the provider thread when it asks Kotlin.
    pub(crate) vm: JavaVM,
    /// Global reference to the Kotlin `MusicFolderCache` object.
    pub(crate) store: Global<JObject<'static>>,
}

/// Methods that call the Kotlin store and read its result fields.
impl JniKotlinStore {
    /// Run one JNI body on the current thread and turn a JNI failure into an I/O error.
    pub(crate) fn with_env<R>(
        &self,
        operation: &str,
        body: impl FnOnce(&mut Env<'_>) -> jni::errors::Result<R>,
    ) -> io::Result<R> {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "JavaVM::attach_current_thread takes a callable that carries the JNI body; see doc/closure-lint-suppressions.md"
            )
        )]
        let outcome: jni::errors::Result<R> = self.vm.attach_current_thread(|env| return body(env));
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
    pub(crate) fn failed(
        &self,
        code: i32,
    ) -> io::Error {
        return error_with_exception(code, self.take_caught_failure());
    }

    /// Ask Kotlin for the exception it caught in the call that just failed.
    fn take_caught_failure(&self) -> Option<CaughtException> {
        let taken = self.with_env(
            "takeCaughtFailure",
            |env| -> jni::errors::Result<Option<Global<JObject<'static>>>> {
                let thrown: JObject = env
                    .call_method(
                        self.store.as_obj(),
                        jni_str!("takeCaughtFailure"),
                        jni_sig!("()Ljava/lang/Throwable;"),
                        &[],
                    )?
                    .l()?;
                if thrown.is_null() {
                    return Ok(None);
                }
                return Ok(Some(env.new_global_ref(&thrown)?));
            },
        );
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
        return self.with_env(method, |env| -> jni::errors::Result<Option<String>> {
            let value = match argument {
                Some(text) => {
                    let passed: JString = env.new_string(text)?;
                    env.call_method(
                        self.store.as_obj(),
                        jni_str!("openedPathOfTrackUri"),
                        jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"),
                        &[jni::JValue::Object(&passed)],
                    )?
                }
                None if method == "folderKey" => env.call_method(
                    self.store.as_obj(),
                    jni_str!("folderKey"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?,
                None => env.call_method(
                    self.store.as_obj(),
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
        });
    }

    /// The key naming the folder that holds the cache;
    /// finding it asks the provider.
    pub(crate) fn folder_key(&self) -> io::Result<String> {
        return self
            .text_of("folderKey", None)?
            .ok_or_else(|| return io::Error::other("the music folder has no key"));
    }

    /// The opened folder's path below the folder that holds the cache.
    pub(crate) fn opened_prefix(&self) -> io::Result<String> {
        return Ok(self.text_of("openedPrefix", None)?.unwrap_or_default());
    }

    /// A track address's path below the opened folder,
    /// or nothing when it lies outside.
    pub(crate) fn opened_path_of_track_uri(
        &self,
        track_uri: &str,
    ) -> io::Result<Option<String>> {
        return self.text_of("openedPathOfTrackUri", Some(track_uri));
    }

    /// Call the Kotlin list method and convert its result fields.
    pub(crate) fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let outcome = self.with_env(
            "list",
            |env| -> jni::errors::Result<Result<Vec<CacheFileEntry>, i32>> {
                let result_value: JValueOwned = env.call_method(
                    self.store.as_obj(),
                    jni_str!("list"),
                    jni_sig!("()Ldev/monochromatic/musicplayer/MusicFolderListResult;"),
                    &[],
                )?;
                let result: JObject = result_value.l()?;
                let code: jint = env
                    .get_field(&result, jni_str!("errorCode"), jni_sig!("I"))?
                    .i()?;
                if code != 0 {
                    return Ok(Err(i32::from(code)));
                }
                let names_box: JObject = env
                    .get_field(&result, jni_str!("names"), jni_sig!("[Ljava/lang/String;"))?
                    .l()?;
                let sizes_box: JObject = env
                    .get_field(&result, jni_str!("sizes"), jni_sig!("[J"))?
                    .l()?;
                let modified_box: JObject = env
                    .get_field(&result, jni_str!("modifiedNanos"), jni_sig!("[J"))?
                    .l()?;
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
            },
        );
        return match outcome {
            Ok(Ok(entries)) => Ok(entries),
            Ok(Err(code)) => Err(self.failed(code)),
            Err(error) => Err(error),
        };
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
