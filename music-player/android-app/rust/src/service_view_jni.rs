//! JNI entries that register an Android view and finish its lookups for lock recovery.
//!
//! Kotlin passes one unit's metadata in runs of files,
//! gathered here,
//! and then a descriptor opener object.
//! A unit can be the whole library,
//! and one call with an array entry for every file made an object for each on the Java heap.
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
    JValue,
    JavaVM,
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
    SharedFileOpener,
    ViewPayload,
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
            self.vm
                .attach_current_thread(|env| -> jni::errors::Result<Option<OwnedFd>> {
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

/// The files of one unit's view as they have arrived so far.
/// Kotlin holds it by its address between the calls that add to it and the one that registers or drops it.
#[derive(Default)]
struct ViewRows {
    /// Metadata of each file.
    listed: Vec<truepeak_core::PrivacyCacheListed>,
    /// Content URI of each file.
    uris: Vec<String>,
    /// Page identity of each file.
    pages: Vec<String>,
}

/// Body that reads one run of files into the rows gathered so far.
struct AddViewRowsBody<'a, 'local> {
    /// The rows the run is added to.
    rows: &'a mut ViewRows,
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
}

/// Convert one run of JNI view arguments into rows.
impl<'local> JniBody<'local, bool> for AddViewRowsBody<'_, 'local> {
    /// Read every array and append one metadata entry for each file;
    /// false when the arrays differ in length,
    /// with nothing appended.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<bool> {
        let count = self.folders.len(env)?;
        if self.names.len(env)? != count
            || self.uris.len(env)? != count
            || self.pages.len(env)? != count
            || self.sizes.len(env)? != count
            || self.mtimes.len(env)? != count
        {
            return Ok(false);
        }
        let mut size_values: Vec<i64> = vec![0_i64; count];
        let mut mtime_values: Vec<i64> = vec![0_i64; count];
        self.sizes.get_region(env, 0, &mut size_values)?;
        self.mtimes.get_region(env, 0, &mut mtime_values)?;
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
            self.rows.listed.push(truepeak_core::PrivacyCacheListed {
                folder: folders,
                name,
                size: u64::try_from(size_values[index]).unwrap_or(0),
                mtime_ns: i128::from(mtime_values[index]),
                btime_ns: None,
            });
            self.rows.uris.push(uri);
            self.rows.pages.push(page);
        }
        return Ok(true);
    }
}

/// Body that reads the unit identity and the Kotlin opener object of a registration.
struct RegisterViewRowsBody<'a, 'local> {
    /// The rows gathered for the unit.
    rows: ViewRows,
    /// Unit identity string passed by Kotlin.
    unit: &'a JString<'local>,
    /// Kotlin descriptor opener object.
    opener: &'a JObject<'local>,
    /// Whether an unseen folder walk follows this index registration.
    walk_follows: bool,
}

/// Convert gathered rows into one actor payload.
impl<'local> JniBody<'local, Option<ViewPayload>> for RegisterViewRowsBody<'_, 'local> {
    /// Wrap the opener in a global reference and name the unit.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<Option<ViewPayload>> {
        let unit = self.unit.try_to_string(env)?;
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
            listed: self.rows.listed,
            uris: self.rows.uris,
            pages: self.rows.pages,
            opener,
            walk_follows: self.walk_follows,
        }));
    }
}

/// Start gathering the files of one view and give Kotlin the address they are gathered at.
/// Kotlin ends it with exactly one of `nativeRegisterViewRows` and `nativeDropViewRows`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeNewViewRows<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jlong {
    return Box::into_raw(Box::new(ViewRows::default())) as jlong;
}

/// Add one run of files to the rows at `rows`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeAddViewRows<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    rows: jlong,
    folders: JObjectArray<'local, JString<'local>>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
    uris: JObjectArray<'local, JString<'local>>,
    pages: JObjectArray<'local, JString<'local>>,
) -> jboolean {
    if rows == 0 {
        return false;
    }
    // SAFETY: a nonzero address comes from `nativeNewViewRows`, is not yet registered or dropped,
    // and only the Kotlin thread that made it uses it.
    let gathered: &mut ViewRows = unsafe { &mut *(rows as *mut ViewRows) };
    let body = AddViewRowsBody {
        rows: gathered,
        folders: &folders,
        names: &names,
        sizes: &sizes,
        mtimes: &mtimes,
        uris: &uris,
        pages: &pages,
    };
    return run_with_env(&mut env, "nativeAddViewRows", body).unwrap_or(false);
}

/// Forget gathered rows that are not registered.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeDropViewRows<
    'local,
>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    rows: jlong,
) {
    if rows != 0 {
        // SAFETY: the address comes from `nativeNewViewRows` and Kotlin gives it up with this call.
        drop(unsafe { Box::from_raw(rows as *mut ViewRows) });
    }
}

/// Register one Android unit view from the gathered rows and attempt unlock through its locks.
/// The rows are consumed whatever the answer.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeRegisterViewRows<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    rows: jlong,
    unit: JString<'local>,
    opener: JObject<'local>,
    walk_follows: jboolean,
) -> jboolean {
    if rows == 0 {
        return false;
    }
    // SAFETY: the address comes from `nativeNewViewRows` and Kotlin gives it up with this call.
    let gathered: Box<ViewRows> = unsafe { Box::from_raw(rows as *mut ViewRows) };
    let Some(service) = service_ref(handle) else {
        return false;
    };
    let body = RegisterViewRowsBody {
        rows: *gathered,
        unit: &unit,
        opener: &opener,
        walk_follows,
    };
    let Some(Some(payload)) = run_with_env(&mut env, "nativeRegisterViewRows", body) else {
        return false;
    };
    return service.register_view(payload);
}

/// Append locks for one registered Android unit view after its lookups have been handled.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeFinishViewLookups<
    'local,
>(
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
