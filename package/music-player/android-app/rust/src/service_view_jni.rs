//! JNI entries that register an Android view and finish its lookups for lock recovery.
//!
//! Kotlin passes one unit's metadata arrays and a descriptor opener object.
//! The service stores the view,
//! tries its time and Opus locks,
//! and appends fresh locks after the view's lookups.

/// Import the owned descriptor and file types used to transfer an Android file descriptor.
use std::fs::File;
/// Import raw-descriptor ownership conversion for the detached Android descriptor.
use std::os::fd::{
    FromRawFd,
    OwnedFd,
};

/// Import JNI environment and handle types for reading arrays and calling Kotlin's opener.
use jni::{
    Env,
    EnvUnowned,
    JavaVM,
    JValue,
    jni_sig,
    jni_str,
    objects::{
        Global,
        JClass,
        JLongArray,
        JObject,
        JObjectArray,
        JString,
    },
    sys::{
        jboolean,
        jlong,
    },
};

/// Import JNI helper types for strings and panic-safe entry bodies.
use crate::jni_call::{
    JniBody,
    ReadJavaString,
    run_with_env,
};
/// Import the service handle shared reference helper.
use crate::service::service_ref;
/// Import the view payload and descriptor-opener trait stored by the actor.
use crate::service_views::{
    FileOpener,
    ViewPayload,
    SharedFileOpener,
};

/// Kotlin object whose `openFd(String)` method opens one content URI and detaches its descriptor.
struct JniFileOpener {
    /// Java VM used to attach the actor thread when it asks Kotlin for a descriptor.
    vm: JavaVM,
    /// Global reference to the Kotlin opener object that outlives the JNI call.
    target: Global<JObject<'static>>,
}

/// Open a track by calling Kotlin's descriptor opener from the actor thread.
impl FileOpener for JniFileOpener {
    /// Call Kotlin's `openFd`,
    /// take ownership of a nonnegative descriptor,
    /// and wrap it as a file.
    fn open(
        &self,
        uri: &str,
    ) -> Option<File> {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "jni's JavaVM::attach_current_thread takes a callable that must carry the uri and opener; see doc/closure-lint-suppressions.md"
            )
        )]
        let outcome: jni::errors::Result<Option<OwnedFd>> =
            self.vm.attach_current_thread(|env| -> jni::errors::Result<Option<OwnedFd>> {
                let argument = env.new_string(uri)?;
                let value = env.call_method(
                    self.target.as_obj(),
                    jni_str!("openFd"),
                    jni_sig!("(Ljava/lang/String;)I"),
                    &[JValue::Object(argument.as_ref())],
                )?;
                let fd = value.i()?;
                if fd < 0 {
                    return Ok(None);
                }
                // SAFETY: Kotlin detached this descriptor, so Rust now owns the raw descriptor.
                let descriptor = unsafe { OwnedFd::from_raw_fd(fd) };
                return Ok(Some(descriptor));
            });
        let descriptor = outcome.ok().flatten()?;
        return Some(File::from(descriptor));
    }
}

/// Read one Java string element from a string array and release its local reference.
fn read_string_element<'local>(
    env: &mut Env<'local>,
    array: &JObjectArray<'local, JString<'local>>,
    index: usize,
) -> jni::errors::Result<String> {
    let element: JString = array.get_element(env, index)?;
    let text = element.try_to_string(env)?;
    env.delete_local_ref(element);
    return Ok(text);
}

/// Body that reads the unit metadata arrays and the Kotlin opener object from one JNI call.
struct ReadViewBody<'a, 'local> {
    /// Unit identity string passed by Kotlin.
    unit: &'a JString<'local>,
    /// Parent folder name per file.
    folders: &'a JObjectArray<'local, JString<'local>>,
    /// File name per file.
    names: &'a JObjectArray<'local, JString<'local>>,
    /// Byte sizes per file.
    sizes: &'a JLongArray<'local>,
    /// Modification times in nanoseconds per file.
    mtimes: &'a JLongArray<'local>,
    /// Content URIs per file.
    uris: &'a JObjectArray<'local, JString<'local>>,
    /// Page identity per file.
    pages: &'a JObjectArray<'local, JString<'local>>,
    /// Kotlin descriptor opener object.
    opener: &'a JObject<'local>,
    /// Whether an unseen folder walk follows this index registration.
    walk_follows: bool,
}

/// Convert the JNI view arguments into one actor payload.
impl<'local> JniBody<'local, Option<ViewPayload>> for ReadViewBody<'_, 'local> {
    /// Read every array,
    /// build metadata entries,
    /// and wrap the opener in a global reference.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<Option<ViewPayload>> {
        let unit = self.unit.try_to_string(env)?;
        let count = self.folders.len(env)?;
        if self.names.len(env)? != count
            || self.uris.len(env)? != count
            || self.pages.len(env)? != count
            || self.sizes.len(env)? != count
            || self.mtimes.len(env)? != count
        {
            return Ok(None);
        }
        let mut size_values: Vec<i64> = vec![0_i64; count];
        let mut mtime_values: Vec<i64> = vec![0_i64; count];
        self.sizes.get_region(env, 0, &mut size_values)?;
        self.mtimes.get_region(env, 0, &mut mtime_values)?;
        let mut listed = Vec::with_capacity(count);
        let mut uris = Vec::with_capacity(count);
        let mut pages = Vec::with_capacity(count);
        for index in 0..count {
            let folder = read_string_element(env, self.folders, index)?;
            let name = read_string_element(env, self.names, index)?;
            let uri = read_string_element(env, self.uris, index)?;
            let page = read_string_element(env, self.pages, index)?;
            let folders = if folder.is_empty() {
                Vec::new()
            } else {
                vec![folder]
            };
            listed.push(truepeak_core::PrivacyCacheListed {
                folder: folders,
                name,
                size: u64::try_from(size_values[index]).unwrap_or(0),
                mtime_ns: i128::from(mtime_values[index]),
                btime_ns: None,
            });
            uris.push(uri);
            pages.push(page);
        }
        let opener = if self.opener.is_null() {
            None
        } else {
            let vm = env.get_java_vm()?;
            let target = env.new_global_ref(self.opener)?;
            Some(std::sync::Arc::new(JniFileOpener {
                vm,
                target,
            }) as SharedFileOpener)
        };
        return Ok(Some(ViewPayload {
            unit,
            listed,
            uris,
            pages,
            opener,
            walk_follows: self.walk_follows,
        }));
    }
}

/// Register one Android unit view's metadata and attempt unlock through its locks.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeRegisterView<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
    folders: JObjectArray<'local, JString<'local>>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
    uris: JObjectArray<'local, JString<'local>>,
    pages: JObjectArray<'local, JString<'local>>,
    opener: JObject<'local>,
    walk_follows: jboolean,
) -> jboolean {
    let Some(service) = service_ref(handle) else {
        return false;
    };
    let body = ReadViewBody {
        unit: &unit,
        folders: &folders,
        names: &names,
        sizes: &sizes,
        mtimes: &mtimes,
        uris: &uris,
        pages: &pages,
        opener: &opener,
        walk_follows,
    };
    let Some(Some(payload)) = run_with_env(&mut env, "nativeRegisterView", body) else {
        return false;
    };
    return service.register_view(payload);
}

/// Append locks for one registered Android unit view after its lookups have been handled.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeFinishViewLookups<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
) {
    let Some(service) = service_ref(handle) else {
        return;
    };
    let Some(unit_text) = run_with_env(
        &mut env,
        "nativeFinishViewLookups",
        ReadJavaString {
            text: &unit,
        },
    ) else {
        return;
    };
    let _ = service.finish_view(unit_text);
}

/// Tell the actor an unseen folder walk ended,
/// opened,
/// failed or was cancelled,
/// so the whole listing's locks are tried once more and a new generation may start.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeWalkEnded<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    unit: JString<'local>,
) {
    let Some(service) = service_ref(handle) else {
        return;
    };
    let Some(unit_text) = run_with_env(
        &mut env,
        "nativeWalkEnded",
        ReadJavaString {
            text: &unit,
        },
    ) else {
        return;
    };
    service.walk_ended(unit_text);
}
