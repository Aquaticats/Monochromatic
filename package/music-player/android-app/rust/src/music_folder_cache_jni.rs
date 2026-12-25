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
/// Import the library worker that owns the shared library on its own thread,
/// and the trait that builds the two folders.
use crate::music_folder_library_worker::{
    Folders,
    Located,
    MusicFolderLibraryWorker,
    OpensFolders,
};
/// Import the owners Kotlin names by number.
use crate::music_folder_owners_by_handle::{
    register,
    release,
};
/// Import the trait that answers a track's path below the opened folder.
use crate::music_folder_library_requests::OpenedPathOf;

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

/// What:
///     `fn list_on_provider(store) -> io::Result<Vec<CacheFileEntry>>` lists the cache files on the provider thread.
/// Why:
///     The job captures nothing,
///     so `on_provider` takes this named function's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listOnProvider = (store: JniKotlinStore): CacheFileEntry[] => store.list();
/// ```
fn list_on_provider(store: Arc<JniKotlinStore>) -> io::Result<Vec<CacheFileEntry>> {
    return store.list();
}

/// What:
///     `fn writer_number_on_provider(store) -> io::Result<u64>` reads the held writer number.
/// Why:
///     The job captures nothing,
///     so `on_provider` takes this named function's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writerNumberOnProvider = (store: JniKotlinStore): bigint => store.writerNumberCall(false);
/// ```
fn writer_number_on_provider(store: Arc<JniKotlinStore>) -> io::Result<u64> {
    return store.writer_number_call(false);
}

/// What:
///     `fn new_writer_number_on_provider(store) -> io::Result<u64>` makes and persists a new writer number.
/// Why:
///     The job captures nothing,
///     so `on_provider` takes this named function's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newWriterNumberOnProvider = (store: JniKotlinStore): bigint => store.writerNumberCall(true);
/// ```
fn new_writer_number_on_provider(store: Arc<JniKotlinStore>) -> io::Result<u64> {
    return store.writer_number_call(true);
}

/// What:
///     `fn folder_key_on_provider(store) -> io::Result<String>` reads the key naming the cache folder.
/// Why:
///     The job captures nothing,
///     so `on_provider` takes this named function's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderKeyOnProvider = (store: JniKotlinStore): string => store.folderKey();
/// ```
fn folder_key_on_provider(store: Arc<JniKotlinStore>) -> io::Result<String> {
    return store.folder_key();
}

/// What:
///     `fn opened_prefix_on_provider(store) -> io::Result<String>` reads the opened folder's path below the cache root.
/// Why:
///     The job captures nothing,
///     so `on_provider` takes this named function's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openedPrefixOnProvider = (store: JniKotlinStore): string => store.openedPrefix();
/// ```
fn opened_prefix_on_provider(store: Arc<JniKotlinStore>) -> io::Result<String> {
    return store.opened_prefix();
}

/// Methods of this implementation.
impl FolderOps for JniFolderOps {
    /// List files through Kotlin on the provider thread.
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        return self.on_provider(list_on_provider);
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
        return self.on_provider(writer_number_on_provider);
    }

    /// Take a new writer number through Kotlin on the provider thread.
    fn take_new_writer_number(&self) -> io::Result<u64> {
        return self.on_provider(new_writer_number_on_provider);
    }
}

/// Body that builds one music-folder owner from the Kotlin store argument.
struct CreateMusicFolderBody<'a, 'local> {
    /// Kotlin `MusicFolderCache` object passed by the caller.
    store: &'a JObject<'local>,
}

/// Builds the Android cache and app folders through the JNI bridge.
struct JniFolders {
    /// Folder operations that ask Kotlin on the provider thread.
    ops: Arc<JniFolderOps>,
}

/// What:
///     `impl OpensFolders for JniFolders` makes the bridge usable by `Located::folders`.
/// Why:
///     The worker builds the two folders only after the folder's claim is held,
///     so the writer number read here is the one the earlier owner left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JniFolders implements OpensFolders { ... }
/// ```
impl OpensFolders for JniFolders {
    /// Read the writer number,
    /// then build both folders over the bridge.
    fn open_folders(self: Box<Self>) -> io::Result<Folders> {
        let writer_number: u64 = self.ops.writer_number()?;
        let cache_ops: Arc<dyn FolderOps> = Arc::clone(&self.ops) as Arc<dyn FolderOps>;
        let app_ops: Arc<dyn FolderOps> = self.ops as Arc<dyn FolderOps>;
        let folders: Folders = (
            Box::new(AndroidCacheFolder::new(cache_ops)) as Box<dyn CacheFolder>,
            Box::new(AndroidAppFolder::new(app_ops, writer_number)) as Box<dyn AppFolder>,
        );
        return Ok(folders);
    }
}

/// Answers a track's path below the opened folder by asking Kotlin on the provider thread.
struct JniOpenedPathOf {
    /// Folder operations that ask Kotlin on the provider thread.
    ops: Arc<JniFolderOps>,
}

/// What:
///     `impl OpenedPathOf for JniOpenedPathOf` makes the bridge usable by `Located::opened_path_of`.
/// Why:
///     Only Kotlin knows which track addresses lie below the opened folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JniOpenedPathOf implements OpenedPathOf { ... }
/// ```
impl OpenedPathOf for JniOpenedPathOf {
    /// Ask Kotlin for the path and hand back its bytes,
    /// or nothing when the track lies outside.
    fn opened_path_of(&self, track_uri: &str) -> Option<Vec<u8>> {
        let own_uri: String = track_uri.to_owned();
        let answer = self.ops.on_provider(move |store| return store.opened_path_of_track_uri(&own_uri));
        // A call that failed was logged where it failed.
        return answer.ok()?.map(String::into_bytes);
    }
}

/// Find the folder for one owner;
/// runs on the owner's thread because it asks the provider.
fn locate(ops: Arc<JniFolderOps>) -> io::Result<Located> {
    let folder_key: String = ops.on_provider(folder_key_on_provider)?;
    let opened_prefix: Vec<u8> = ops.on_provider(opened_prefix_on_provider)?.into_bytes();
    let folder_ops: Arc<JniFolderOps> = Arc::clone(&ops);
    return Ok(Located {
        folder_key,
        opened_prefix,
        folders: Box::new(JniFolders {
            ops: folder_ops,
        }),
        clock: Box::new(std::time::Instant::now),
        opened_path_of: Box::new(JniOpenedPathOf {
            ops,
        }),
    });
}

/// Body that builds one owner from the Kotlin store argument.
impl<'local> JniBody<'local, i64> for CreateMusicFolderBody<'_, 'local> {
    /// Build the bridge,
    /// start the two threads and give the owner's number without asking any provider.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<i64> {
        if self.store.is_null() {
            return Ok(0);
        }
        let vm: JavaVM = env.get_java_vm()?;
        let global: Global<JObject<'static>> = env.new_global_ref(self.store)?;
        let ops: Arc<JniFolderOps> = match JniFolderOps::new(vm, global) {
            Ok(bridge) => Arc::new(bridge),
            Err(error) => {
                tracing::warn!(%error, "could not start the music folder provider thread");
                return Ok(0);
            }
        };
        let identity = crate::service_run::android_identity();
        let owner = MusicFolderLibraryWorker::start_with(identity, move || return locate(ops));
        return Ok(register(owner));
    }
}

/// Create one native music-folder owner over a Kotlin `MusicFolderCache` object.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderCacheCreate<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    store: JObject<'local>,
) -> jlong {
    let body = CreateMusicFolderBody {
        store: &store,
    };
    return run_with_env(&mut env, "nativeMusicFolderCacheCreate", body).unwrap_or(0);
}

/// Close one native music-folder owner;
/// a second release does nothing.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMusicFolderCacheRelease<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    release(handle);
}
