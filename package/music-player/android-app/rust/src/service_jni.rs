//! JNI entry points for the Android encrypted true-peak cache service.
//!
//! Kotlin creates the service once (`nativeTruePeakServiceCreate`), keeps the opaque `jlong`
//! handle, fetches any reseal secret (`nativeTakeResealSecret`), resolves foreground gains
//! (`nativeResolveGain`), warms tracks in the background (`nativeWarmTrack`), seals/opens
//! the session's selected track (`nativeSealSelected`/`nativeOpenSelected`), flushes on
//! sweep completion (`nativeTruePeakFlush`), and releases on shutdown (`nativeTruePeakServiceRelease`).

/// Import `File` and Unix FD helpers for safe borrowed-fd `ReadAt` (`pread`) reads.
use std::fs::File;
use std::io;
use std::os::fd::{
    BorrowedFd,
    RawFd,
};
use std::os::unix::fs::FileExt;

/// Import JNI helpers from `jni_call`.
use crate::jni_call::{
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// Import the service actor handle and metadata builder.
use crate::service::{
    TruePeakService,
    listed_entry,
    service_ref,
};
/// Import the Android decoder opener and shared true-peak resolvers.
use crate::{
    decode,
    truepeak,
};
/// Import JNI types.
use jni::errors::Result as JniResult;
use jni::objects::{
    JByteArray,
    JClass,
    JString,
};
use jni::sys::{
    jbyteArray,
    jfloat,
    jint,
    jlong,
};
use jni::{
    Env,
    EnvUnowned,
};
/// Import shared policy, content ID, and decision types.
use truepeak_core::{
    CEILING,
    ContentFormat,
    DecisionKind,
    KeystoreAnswer,
    PrivacyCacheListed,
    ReadAt,
    content_id,
};

/// Keystore answer codes passed across JNI from `PeakCacheKeystore`.
const KEYSTORE_OPENED: jint = 0;
const KEYSTORE_NEEDS_YOU: jint = 1;
const KEYSTORE_UNREACHABLE: jint = 2;

/// `ReadAt` adapter duplicating an Android `content://` `RawFd` without closing the JVM's copy.
pub(crate) struct FdReadAt {
    file: File,
    size: u64,
}

impl FdReadAt {
    /// Duplicate `fd` into an owned `File` and read its byte size (or use `hint_size` if zero).
    pub(crate) fn from_borrowed_fd(
        fd: RawFd,
        hint_size: u64,
    ) -> io::Result<FdReadAt> {
        let owned = unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned()?;
        let file = File::from(owned);
        let size = file
            .metadata()
            .map(|meta| return meta.len())
            .unwrap_or(hint_size);
        let effective = if size == 0 && hint_size > 0 {
            hint_size
        } else {
            size
        };
        return Ok(FdReadAt {
            file,
            size: effective,
        });
    }
}

impl ReadAt for FdReadAt {
    fn size(&self) -> u64 {
        return self.size;
    }

    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()> {
        return self.file.read_exact_at(buf, offset);
    }
}

/// Helper body reading a Java `byte[]` into an owned `Vec<u8>`.
struct ReadJavaBytes<'a, 'local> {
    bytes: &'a JByteArray<'local>,
}

impl<'local> JniBody<'local, Vec<u8>> for ReadJavaBytes<'_, 'local> {
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Vec<u8>> {
        return env.convert_byte_array(self.bytes);
    }
}

/// Helper body allocating a Java `byte[]` from a Rust slice.
struct WriteJavaBytes<'a> {
    slice: &'a [u8],
}

impl<'local> JniBody<'local, JByteArray<'local>> for WriteJavaBytes<'_> {
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JByteArray<'local>> {
        return env.byte_array_from_slice(self.slice);
    }
}

/// Read `(folder, name)` Java strings and build a `PrivacyCacheListed` metadata entry.
pub(crate) fn read_listed<'local>(
    env: &mut EnvUnowned<'local>,
    label: &str,
    folder: &JString<'local>,
    name: &JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> Option<PrivacyCacheListed> {
    let folder_text = run_with_env(
        env,
        label,
        ReadJavaString {
            text: folder,
        },
    )?;
    let name_text = run_with_env(
        env,
        label,
        ReadJavaString {
            text: name,
        },
    )?;
    let file_size = u64::try_from(size).unwrap_or(0);
    return Some(listed_entry(
        folder_text,
        name_text,
        file_size,
        i128::from(mtime_ns),
    ));
}

/// Compute a track's 128-bit content ID from a borrowed Android `fd`.
pub(crate) fn content_id_from_fd(
    fd: jint,
    name: &str,
    size: u64,
) -> Option<u128> {
    if fd < 0 {
        return None;
    }
    let reader = FdReadAt::from_borrowed_fd(fd as RawFd, size).ok()?;
    let format = ContentFormat::from_name(name);
    return content_id(&reader, format)
        .ok()
        .map(|pair| return pair.0);
}

/// Resolve foreground or warming gain using the encrypted cache.
fn resolve_and_cache(
    service: &TruePeakService,
    fd: jint,
    listed: PrivacyCacheListed,
    full: bool,
) -> f32 {
    if let Some(decision) = service.get(listed.clone())
        && (!full
            || matches!(
                decision.kind,
                DecisionKind::ShortFullScan | DecisionKind::FullScanExact
            ))
    {
        return decision.gain;
    }
    if fd < 0 {
        tracing::debug!(fd, "negative fd; using ceiling gain");
        return CEILING;
    }
    let Some(cid) = content_id_from_fd(fd, &listed.name, listed.size) else {
        tracing::warn!(fd, "could not compute content id for fd; using ceiling gain");
        return CEILING;
    };
    let source = match decode::open_borrowed_fd(fd as RawFd) {
        Ok(source) => source,
        Err(error) => {
            tracing::warn!(fd, cause = %error, "could not open fd for decode; using ceiling gain");
            return CEILING;
        }
    };
    let resolved = if full {
        truepeak::resolve_full(source)
    } else {
        truepeak::resolve_current(source)
    };
    let decision = match resolved {
        Ok(decision) => decision,
        Err(error) => {
            tracing::warn!(cause = %error, "resolve failed; using ceiling gain");
            return CEILING;
        }
    };
    service.put(listed, cid, decision, full);
    return decision.gain;
}

/// Open the encrypted true-peak cache service with the keystore answer from Kotlin.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTruePeakServiceCreate<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    cache_root: JString<'local>,
    keystore_kind: jint,
    keystore_secret: JByteArray<'local>,
) -> jlong {
    crate::logging::init();
    let Some(root) = run_with_env(
        &mut env,
        "nativeTruePeakServiceCreate root",
        ReadJavaString {
            text: &cache_root,
        },
    ) else {
        tracing::warn!("could not read cache root string; no service created");
        return 0;
    };
    let keystore = match keystore_kind {
        KEYSTORE_OPENED => {
            if keystore_secret.is_null() {
                KeystoreAnswer::Lost
            } else if let Some(raw) = run_with_env(
                &mut env,
                "nativeTruePeakServiceCreate secret",
                ReadJavaBytes {
                    bytes: &keystore_secret,
                },
            ) && raw.len() == 32
            {
                let mut key: [u8; 32] = [0_u8; 32];
                key.copy_from_slice(&raw);
                KeystoreAnswer::Opened(key)
            } else {
                KeystoreAnswer::Lost
            }
        }
        KEYSTORE_NEEDS_YOU => KeystoreAnswer::NeedsYou,
        KEYSTORE_UNREACHABLE => KeystoreAnswer::Unreachable,
        _ => KeystoreAnswer::Lost,
    };
    let handle = Box::into_raw(Box::new(TruePeakService::open(root, keystore))) as jlong;
    tracing::info!(handle, "encrypted truepeak service created");
    return handle;
}

/// Fetch once any 32-byte secret that unlock asked AndroidKeyStore to reseal.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTakeResealSecret<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jbyteArray {
    let Some(service) = service_ref(handle) else {
        return JByteArray::default().into_raw();
    };
    let Some(secret) = service.take_reseal() else {
        return JByteArray::default().into_raw();
    };
    let reply = run_with_env(
        &mut env,
        "nativeTakeResealSecret",
        WriteJavaBytes {
            slice: &secret,
        },
    )
    .unwrap_or_default();
    return reply.into_raw();
}

/// Flush all queued mutations and unsaved records to disk.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTruePeakFlush<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if let Some(service) = service_ref(handle) {
        service.flush();
    }
}

/// Release the boxed service handle and stop its actor thread.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTruePeakServiceRelease<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    tracing::info!(handle, "releasing encrypted truepeak service");
    unsafe {
        drop(Box::from_raw(handle as *mut TruePeakService));
    }
}

/// Seal selected-track bytes under the working generation's secret.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeSealSelected<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    plaintext: JByteArray<'local>,
) -> jbyteArray {
    let Some(service) = service_ref(handle) else {
        return JByteArray::default().into_raw();
    };
    if plaintext.is_null() {
        return JByteArray::default().into_raw();
    }
    let Some(plain_bytes) = run_with_env(
        &mut env,
        "nativeSealSelected read",
        ReadJavaBytes {
            bytes: &plaintext,
        },
    ) else {
        return JByteArray::default().into_raw();
    };
    let Some(sealed) = service.seal_selected(plain_bytes) else {
        return JByteArray::default().into_raw();
    };
    let reply = run_with_env(
        &mut env,
        "nativeSealSelected write",
        WriteJavaBytes {
            slice: &sealed,
        },
    )
    .unwrap_or_default();
    return reply.into_raw();
}

/// Open sealed selected-track bytes under any unlocked generation's secret.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeOpenSelected<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    sealed: JByteArray<'local>,
) -> jbyteArray {
    let Some(service) = service_ref(handle) else {
        return JByteArray::default().into_raw();
    };
    if sealed.is_null() {
        return JByteArray::default().into_raw();
    }
    let Some(sealed_bytes) = run_with_env(
        &mut env,
        "nativeOpenSelected read",
        ReadJavaBytes {
            bytes: &sealed,
        },
    ) else {
        return JByteArray::default().into_raw();
    };
    let Some(plain) = service.open_selected(sealed_bytes) else {
        return JByteArray::default().into_raw();
    };
    let reply = run_with_env(
        &mut env,
        "nativeOpenSelected write",
        WriteJavaBytes {
            slice: &plain,
        },
    )
    .unwrap_or_default();
    return reply.into_raw();
}

/// Foreground gain lookup/resolve using metadata + `fd`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeResolveGain<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloat {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("resolve gain: null service handle; using ceiling gain");
        return CEILING;
    };
    let Some(listed) = read_listed(&mut env, "nativeResolveGain", &folder, &name, size, mtime_ns)
    else {
        return CEILING;
    };
    return resolve_and_cache(service, fd, listed, false);
}

/// Background warming resolve (always exact, skip-if-exact).
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeWarmTrack<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloat {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("warm track: null service handle; using ceiling gain");
        return CEILING;
    };
    let Some(listed) = read_listed(&mut env, "nativeWarmTrack", &folder, &name, size, mtime_ns)
    else {
        return CEILING;
    };
    return resolve_and_cache(service, fd, listed, true);
}
