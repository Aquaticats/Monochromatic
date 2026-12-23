//! JNI bridge from the Android cache service to Kotlin's quiet keystore loader.
//!
//! What:
//! `JniKeystoreAsker` calls Kotlin's `PeakKeystoreLoader.loadQuietly()` and `takeSecret()`
//! on whichever Rust worker thread asks,
//! and `nativeTruePeakServiceCreateWithKeystore` stores its global handle in the new service.
//! Why:
//! Android Keystore is a Kotlin/JCA API and Rust cannot call it directly,
//! while every call must stay off the main thread and off the cache actor thread.

/// Import the owned descriptor type just to satisfy the JNI byte-array conversion trait.
use jni::objects::JByteArray;
/// Import the JNI handles the exported create entry receives and the asker holds.
use jni::objects::{
    Global,
    JClass,
    JObject,
    JString,
};
/// Import the JNI primitive types the kind code and handle use.
use jni::sys::{
    jint,
    jlong,
};
/// Import the JNI environment wrappers and value type used by calls into Kotlin.
use jni::{
    Env,
    EnvUnowned,
    errors::Result as JniResult,
    jni_sig,
    jni_str,
};
/// Import the shared keystore answer the Kotlin loader's result maps to.
use truepeak_core::KeystoreAnswer;

/// Import the JNI body trait and the string reader for the cache root argument.
use crate::jni_call::{
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// Import the service handle constructor the create entry stores.
use crate::service::TruePeakService;
/// Import the quiet keystore source type built from Kotlin's loader.
use crate::service_keystore::KeystoreSource;

/// Kind code of an opened keystore answer in the Kotlin loader protocol.
const KIND_OPENED: jint = 0;
/// Kind code of a keystore answer that waits for the person.
const KIND_NEEDS_YOU: jint = 1;
/// Kind code of an unreachable keystore answer.
const KIND_UNREACHABLE: jint = 2;
/// Kind code of a lost keystore answer.
const KIND_LOST: jint = 3;

/// Kotlin loader object and Java VM used to ask it from a worker thread.
struct JniKeystoreAsker {
    /// Java VM used to attach the worker thread that asks Kotlin.
    vm: jni::JavaVM,
    /// Global reference to the Kotlin loader object that outlives the create call.
    loader: Global<JObject<'static>>,
}

/// Ask the Kotlin loader for one quiet keystore answer on a worker thread.
impl JniKeystoreAsker {
    /// Call `loadQuietly()` and,
    /// when it opened the secret,
    /// call `takeSecret()`.
    fn answer(&self) -> KeystoreAnswer {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "JavaVM::attach_current_thread takes a callable without a 'static bound, and the callable carries the Kotlin loader; see doc/closure-lint-suppressions.md"
            )
        )]
        let outcome: JniResult<KeystoreAnswer> =
            self.vm.attach_current_thread(|env| -> JniResult<KeystoreAnswer> {
                let kind_value = env.call_method(
                    self.loader.as_obj(),
                    jni_str!("loadQuietly"),
                    jni_sig!("()I"),
                    &[],
                )?;
                let kind: jint = kind_value.i()?;
                return match kind {
                    KIND_OPENED => {
                        let secret_value = env.call_method(
                            self.loader.as_obj(),
                            jni_str!("takeSecret"),
                            jni_sig!("()[B"),
                            &[],
                        )?;
                        let secret_object: JObject = secret_value.l()?;
                        if secret_object.is_null() {
                            return Ok(KeystoreAnswer::Lost);
                        }
                        let array: JByteArray = JByteArray::cast_local(env, secret_object)?;
                        let bytes: Vec<u8> = env.convert_byte_array(&array)?;
                        if bytes.len() != 32 {
                            return Ok(KeystoreAnswer::Lost);
                        }
                        let mut key: [u8; 32] = [0_u8; 32];
                        key.copy_from_slice(&bytes);
                        return Ok(KeystoreAnswer::Opened(key));
                    }
                    KIND_NEEDS_YOU => Ok(KeystoreAnswer::NeedsYou),
                    KIND_UNREACHABLE => Ok(KeystoreAnswer::Unreachable),
                    KIND_LOST => Ok(KeystoreAnswer::Lost),
                    _ => Ok(KeystoreAnswer::Lost),
                };
            });
        return outcome.unwrap_or(KeystoreAnswer::Unreachable);
    }
}

/// Body reading the Kotlin loader object and building its JNI asker source.
struct ReadKeystoreLoader<'a, 'local> {
    /// Borrowed Kotlin loader object passed by the create entry.
    loader: &'a JObject<'local>,
}

/// Convert the Kotlin loader reference into a global handle and callback source.
impl<'local> JniBody<'local, Option<KeystoreSource>> for ReadKeystoreLoader<'_, 'local> {
    /// Read the Java VM and wrap the loader in a global reference.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<KeystoreSource>> {
        if self.loader.is_null() {
            return Ok(None);
        }
        let vm = env.get_java_vm()?;
        let loader = env.new_global_ref(self.loader)?;
        let asker = JniKeystoreAsker {
            vm,
            loader,
        };
        return Ok(Some(KeystoreSource::callback(move || {
            return asker.answer();
        })));
    }
}

/// Open the encrypted true-peak cache service with Kotlin's quiet keystore loader and initial memory limit.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeTruePeakServiceCreateWithKeystore<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    cache_root: JString<'local>,
    loader: JObject<'local>,
    memory_limit_megabytes: jint,
) -> jlong {
    crate::logging::init();
    let Some(root) = run_with_env(
        &mut env,
        "nativeTruePeakServiceCreateWithKeystore root",
        ReadJavaString {
            text: &cache_root,
        },
    ) else {
        tracing::warn!("could not read cache root string; no service created");
        return 0;
    };
    let Some(Some(source)) = run_with_env(
        &mut env,
        "nativeTruePeakServiceCreateWithKeystore loader",
        ReadKeystoreLoader {
            loader: &loader,
        },
    ) else {
        tracing::warn!("could not read keystore loader; no service created");
        return 0;
    };
    // What:     Resolve the initial whole-MB limit or its zero Automatic sentinel before opening the cache.
    // Why:      A limit given before the service exists must open the library and table under it from fill start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const megabytes = limitMegabytesFromJint(memoryLimitMegabytes);
    // ```
    let megabytes: Option<usize> =
        crate::service_memory_limit::limit_megabytes_from_jint(memory_limit_megabytes);
    // What:     Open the service with the quiet keystore source and the resolved initial memory limit.
    // Why:      The actor thread reads that limit before opening the cache library and gain table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = TruePeakService.openWithSource(root, source, megabytes);
    // ```
    let handle = Box::into_raw(Box::new(TruePeakService::open_with_source(
        root,
        source,
        megabytes,
    ))) as jlong;
    tracing::info!(handle, "encrypted truepeak service created with quiet keystore loader");
    return handle;
}
