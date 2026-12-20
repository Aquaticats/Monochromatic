//! JNI entry points for the Android encrypted true-peak cache service.
//!
//! Kotlin creates the service once (`nativeTruePeakServiceCreate`),
//!  keeps the opaque `jlong` handle,
//!  fetches any reseal secret (`nativeTakeResealSecret`),
//!  resolves foreground gains (`nativeResolveGain`),
//!  warms tracks in the background (`nativeWarmTrack`),
//!  seals and opens the session's selected track (`nativeSealSelected` and `nativeOpenSelected`),
//!  flushes on sweep completion (`nativeTruePeakFlush`),
//!  and releases on shutdown (`nativeTruePeakServiceRelease`).
//! The metadata and content-ID helpers live in `service_jni_support.rs`.

/// Import JNI helpers for reading Java strings into Rust values.
use crate::jni_call::{
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// Import the service actor handle and shared reference rebuild.
use crate::service::{
    TruePeakService,
    service_ref,
};
/// Import the shared metadata and resolve helpers.
use crate::service_jni_support::{
    read_listed,
    resolve_and_cache,
};
/// Import the JNI error result type used by helper bodies.
use jni::errors::Result as JniResult;
/// Import the JNI array and class wrapper types used by the entries.
use jni::objects::{
    JByteArray,
    JClass,
    JString,
};
/// Import the JNI primitive and array result types.
use jni::sys::{
    jbyteArray,
    jfloat,
    jint,
    jlong,
};
/// Import the JNI environment wrappers used by every entry point.
use jni::{
    Env,
    EnvUnowned,
};
/// Import the shared keystore answer and gain ceiling types.
use truepeak_core::{
    CEILING,
    KeystoreAnswer,
};

/// Keystore answer code for an opened keystore.
const KEYSTORE_OPENED: jint = 0;
/// Keystore answer code for a keystore that waits on the user.
const KEYSTORE_NEEDS_YOU: jint = 1;
/// Keystore answer code for an unreachable keystore.
const KEYSTORE_UNREACHABLE: jint = 2;

/// Helper body reading a Java `byte[]` into an owned `Vec<u8>`.
struct ReadJavaBytes<'a, 'local> {
    /// Borrowed Java byte array to convert.
    bytes: &'a JByteArray<'local>,
}

/// Run the Java byte-array conversion inside the borrowed JNI environment.
impl<'local> JniBody<'local, Vec<u8>> for ReadJavaBytes<'_, 'local> {
    /// Convert the borrowed Java byte array into owned Rust bytes.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Vec<u8>> {
        return env.convert_byte_array(self.bytes);
    }
}

/// Helper body allocating a Java `byte[]` from a Rust slice.
struct WriteJavaBytes<'a> {
    /// Borrowed Rust bytes to copy into the Java array.
    slice: &'a [u8],
}

/// Run the Rust-slice conversion inside the borrowed JNI environment.
impl<'local> JniBody<'local, JByteArray<'local>> for WriteJavaBytes<'_> {
    /// Copy the Rust slice into a newly allocated Java byte array.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JByteArray<'local>> {
        return env.byte_array_from_slice(self.slice);
    }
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

/// Foreground gain lookup and resolve using metadata and `fd`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeResolveGain<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    unit: JString<'local>,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloat {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("resolve gain: null service handle; using ceiling gain");
        return CEILING;
    };
    let Some(request) = read_listed(
        &mut env,
        "nativeResolveGain",
        &unit,
        &folder,
        &name,
        size,
        mtime_ns,
    ) else {
        return CEILING;
    };
    return resolve_and_cache(service, fd, request.unit, request.listed, false);
}

/// Background warming resolve (always exact and skips an exact cached decision).
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeWarmTrack<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    fd: jint,
    unit: JString<'local>,
    folder: JString<'local>,
    name: JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> jfloat {
    let Some(service) = service_ref(handle) else {
        tracing::warn!("warm track: null service handle; using ceiling gain");
        return CEILING;
    };
    let Some(request) = read_listed(
        &mut env,
        "nativeWarmTrack",
        &unit,
        &folder,
        &name,
        size,
        mtime_ns,
    ) else {
        return CEILING;
    };
    return resolve_and_cache(service, fd, request.unit, request.listed, true);
}
