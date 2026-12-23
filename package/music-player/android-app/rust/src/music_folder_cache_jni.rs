//! JNI bridge from Rust's music-folder traits to the Kotlin `MusicFolderCache` operations.
//! What:
//! `JniFolderOps` runs every Kotlin provider call through a dedicated provider thread,
//! and the exported entries create and release a handle holding that bridge.
//! Why:
//! provider calls can hang and must never run on the main thread or the cache actor thread;
//! the trait methods stay synchronous,
//! so the next integration calls them from a library worker.

/// Import the owned descriptor type that closes when the record file drops.
use std::os::fd::OwnedFd;
/// Import the owned file type wrapped as the record-file handle.
use std::fs::File;
/// Import the I/O result and error kinds.
use std::io;
/// Import the shared ownership type.
use std::sync::Arc;
/// Import the shared JNI types used by the calls and the create entry.
use jni::{
    Env,
    EnvUnowned,
    JavaVM,
    objects::{
        Global,
        JClass,
        JObject,
        JString,
    },
    sys::jlong,
};
/// Import the JNI body trait and panic-safe runner.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the shared record file and folder traits.
use truepeak_core::appended_records::RecordFile;
/// Imported names this module needs.
use truepeak_core::music_folder_library::{
    AppFolder,
    CacheFileEntry,
    CacheFolder,
};
/// Import the low-level operation trait and the two Android trait implementations.
use crate::music_folder_cache_folders::{
    AndroidAppFolder,
    AndroidCacheFolder,
    FolderOps,
};
/// Import the Kotlin store and its provider thread.
use crate::music_folder_cache_jni_store::{
    JniKotlinStore,
    ProviderExecutor,
    SyncMappedFile,
};
/// Import the library worker that owns the shared library on its own thread.
use crate::music_folder_library_worker::MusicFolderLibraryWorker;

/// Folder operations that run every Kotlin call on one dedicated provider thread.
struct JniFolderOps {
    /// Kotlin object and VM the calls use.
    store: Arc<JniKotlinStore>,
    /// Dedicated provider thread every call runs on.
    executor: ProviderExecutor,
}

/// Methods of this implementation.
impl JniFolderOps {
    /// Build the bridge and start its provider thread.
    fn new(
        vm: JavaVM,
        store: Global<JObject<'static>>,
    ) -> io::Result<JniFolderOps> {
        let executor: ProviderExecutor = ProviderExecutor::start()?;
        return Ok(JniFolderOps {
            store: Arc::new(JniKotlinStore {
                vm,
                store,
            }),
            executor,
        });
    }

    /// Run one closure over the Kotlin store on the provider thread.
    fn on_provider<R, F>(&self, job: F) -> io::Result<R>
    where
        F: FnOnce(Arc<JniKotlinStore>) -> io::Result<R> + Send + 'static,
        R: Send + 'static,
    {
        let store: Arc<JniKotlinStore> = Arc::clone(&self.store);
        return self.executor.run(move || return job(store));
    }
}

/// Methods of this implementation.
impl FolderOps for JniFolderOps {
    /// List files through Kotlin on the provider thread.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        return self.on_provider(|store| return store.list());
    }

    /// Open a fresh read handle through Kotlin on the provider thread.
    fn open_read_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        let own_name: String = name.to_owned();
        let descriptor: OwnedFd = self.on_provider(move |store| return store.open_read(&own_name))?;
        return Ok(Box::new(SyncMappedFile {
            file: File::from(descriptor),
        }));
    }

    /// Open a fresh append handle through Kotlin on the provider thread.
    fn open_append_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        let own_name: String = name.to_owned();
        let descriptor: OwnedFd = self.on_provider(move |store| return store.open_append(&own_name))?;
        return Ok(Box::new(SyncMappedFile {
            file: File::from(descriptor),
        }));
    }

    /// Create a new file through Kotlin on the provider thread.
    fn create_file_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        let own_name: String = name.to_owned();
        let descriptor: OwnedFd = self.on_provider(move |store| return store.create_file(&own_name))?;
        return Ok(Box::new(SyncMappedFile {
            file: File::from(descriptor),
        }));
    }

    /// Rename a file through Kotlin on the provider thread.
    fn rename(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<()> {
        let own_from: String = from.to_owned();
        let own_to: String = to.to_owned();
        return self.on_provider(move |store| return store.rename(&own_from, &own_to));
    }

    /// Delete a file through Kotlin on the provider thread.
    fn delete(&self, name: &str) -> io::Result<()> {
        let own_name: String = name.to_owned();
        return self.on_provider(move |store| return store.delete(&own_name));
    }

    /// Read a note through Kotlin on the provider thread.
    fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let own_key: String = key.to_owned();
        return self.on_provider(move |store| return store.read_note(&own_key));
    }

    /// Write a note through Kotlin on the provider thread.
    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        let own_key: String = key.to_owned();
        let own_bytes: Vec<u8> = bytes.to_vec();
        return self.on_provider(move |store| return store.write_note(&own_key, &own_bytes));
    }

    /// Delete a note through Kotlin on the provider thread.
    fn delete_note(&self, key: &str) -> io::Result<()> {
        let own_key: String = key.to_owned();
        return self.on_provider(move |store| return store.delete_note(&own_key));
    }

    /// Read the writer number through Kotlin on the provider thread.
    fn writer_number(&self) -> io::Result<u64> {
        return self.on_provider(|store| return store.writer_number_call(false));
    }

    /// Take a new writer number through Kotlin on the provider thread.
    fn take_new_writer_number(&self) -> io::Result<u64> {
        return self.on_provider(|store| return store.writer_number_call(true));
    }
}

/// Native handle holding one open Android music-folder bridge and its library worker.
pub(crate) struct AndroidMusicFolderHandle {
    /// Worker thread owning the shared library over the Android folder traits.
    worker: MusicFolderLibraryWorker,
}

/// Methods of this implementation.
impl AndroidMusicFolderHandle {
    /// Borrow the worker handle that serves library requests.
    pub(crate) fn worker(&self) -> &MusicFolderLibraryWorker {
        return &self.worker;
    }
}

/// Body that builds one music-folder handle from the Kotlin store argument.
struct CreateMusicFolderBody<'a, 'local> {
    /// Kotlin `MusicFolderCache` object passed by the caller.
    store: &'a JObject<'local>,
    /// Opened folder's path below the cache root,
    /// computed by Kotlin without a provider call.
    opened_prefix: &'a JString<'local>,
}

/// Body that builds one handle from the Kotlin store argument.
impl<'local> JniBody<'local, Option<Box<AndroidMusicFolderHandle>>> for CreateMusicFolderBody<'_, 'local> {
    /// Build the bridge,
    /// start its provider thread and let the worker fetch the writer number.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<Option<Box<AndroidMusicFolderHandle>>> {
        if self.store.is_null() {
            return Ok(None);
        }
        let vm: JavaVM = env.get_java_vm()?;
        let global: Global<JObject<'static>> = env.new_global_ref(self.store)?;
        let opened_prefix: Vec<u8> = self.opened_prefix.try_to_string(env)?.into_bytes();
        let ops: Arc<JniFolderOps> = match JniFolderOps::new(vm, global) {
            Ok(bridge) => Arc::new(bridge),
            Err(error) => {
                tracing::warn!(%error, "could not start the music folder provider thread");
                return Ok(None);
            }
        };
        let worker_ops: Arc<JniFolderOps> = Arc::clone(&ops);
        let identity = crate::service_run::android_identity();
        let worker = MusicFolderLibraryWorker::start_with(
            identity,
            opened_prefix,
            move || {
                let writer_number: u64 = worker_ops.writer_number()?;
                let cache_ops: Arc<dyn FolderOps> = Arc::clone(&worker_ops) as Arc<dyn FolderOps>;
                let app_ops: Arc<dyn FolderOps> = Arc::clone(&worker_ops) as Arc<dyn FolderOps>;
                let cache = AndroidCacheFolder::new(cache_ops);
                let app = AndroidAppFolder::new(app_ops, writer_number);
                return Ok((
                    Box::new(cache) as Box<dyn CacheFolder>,
                    Box::new(app) as Box<dyn AppFolder>,
                ));
            },
        );
        return Ok(Some(Box::new(AndroidMusicFolderHandle {
            worker,
        })));
    }
}

/// Rebuild a reference to one live music-folder handle,
/// or `None` for the `0` sentinel.
pub(crate) fn folder_handle_ref<'a>(handle: jlong) -> Option<&'a AndroidMusicFolderHandle> {
    if handle == 0 {
        return None;
    }
    return Some(unsafe { &*(handle as *const AndroidMusicFolderHandle) });
}

/// Create one native music-folder handle over a Kotlin `MusicFolderCache` object.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderCacheCreate<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    store: JObject<'local>,
    opened_prefix: JString<'local>,
) -> jlong {
    let body = CreateMusicFolderBody {
        store: &store,
        opened_prefix: &opened_prefix,
    };
    let Some(Some(handle)) = run_with_env(&mut env, "nativeMusicFolderCacheCreate", body) else {
        return 0;
    };
    return Box::into_raw(handle) as jlong;
}

/// Release one native music-folder handle built by [Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderCacheCreate].
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderCacheRelease<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    // SAFETY: The handle was returned by Box::into_raw in the create entry and is released once.
    let boxed = unsafe { Box::from_raw(handle as *mut AndroidMusicFolderHandle) };
    drop(boxed);
}
