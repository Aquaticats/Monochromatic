//! Kotlin store calls that open descriptors and rename or delete cache files.
//! What:
//! These methods extend `JniKotlinStore`
//! with the descriptor,
//! rename and delete calls.
//! Why:
//! splitting the Kotlin calls keeps each source file under the repository code-line budget.

/// Import raw-descriptor ownership conversion for the descriptor Kotlin detaches.
use std::os::fd::{
    FromRawFd,
    OwnedFd,
    RawFd,
};
/// Import the I/O result and error kinds.
use std::io;
/// Import the JNI types used by these calls.
use jni::{
    Env,
    JValue,
    jni_sig,
    jni_str,
    objects::{
        JObject,
        JString,
    },
    sys::{
        jint,
        jlong,
    },
};
/// Import the convenience value type for reading result fields.
use jni::objects::JValueOwned;
/// Import the Kotlin store whose fields these calls use,
/// and the trait a named JNI body implements.
use crate::music_folder_cache_jni_store::{
    JniKotlinStore,
    StoreCall,
};

/// What:
///     `struct OpenDescriptorCall<'a>` calls Kotlin's open-for-read or open-for-append method.
///     `'a` is how long it lends the method name and the file name.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its two names as fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenDescriptorCall { constructor(readonly method: string, readonly name: string) {} }
/// ```
struct OpenDescriptorCall<'a> {
    /// Kotlin method to call:
    /// `openRead` or `openAppend`.
    method: &'a str,
    /// File name inside the cache folder.
    name: &'a str,
}

/// What:
///     `impl StoreCall<jlong> for OpenDescriptorCall<'_>` calls the chosen open method and returns its `long`.
/// Why:
///     A negative answer is Kotlin's error code,
///     which the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<bigint>
/// ```
impl StoreCall<jlong> for OpenDescriptorCall<'_> {
    /// Call the Kotlin open method with the file name and read its `long`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jlong> {
        let argument: JString = env.new_string(self.name)?;
        let value: JValueOwned = if self.method == "openAppend" {
            env.call_method(
                store.store.as_obj(),
                jni_str!("openAppend"),
                jni_sig!("(Ljava/lang/String;)J"),
                &[JValue::Object(&argument)],
            )?
        } else {
            env.call_method(
                store.store.as_obj(),
                jni_str!("openRead"),
                jni_sig!("(Ljava/lang/String;)J"),
                &[JValue::Object(&argument)],
            )?
        };
        return value.j();
    }
}

/// What:
///     `struct CreateFileCall<'a>` calls Kotlin's create-file method for one file name.
///     `'a` is how long it lends the file name.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its name as a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CreateFileCall { constructor(readonly name: string) {} }
/// ```
struct CreateFileCall<'a> {
    /// File name inside the cache folder.
    name: &'a str,
}

/// What:
///     `impl StoreCall<jlong> for CreateFileCall<'_>` returns the detached descriptor or a negative error code.
/// Why:
///     The caller owns the descriptor once Kotlin detaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<bigint>
/// ```
impl StoreCall<jlong> for CreateFileCall<'_> {
    /// Call `createFile` with the file name and read its `long`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jlong> {
        let argument: JString = env.new_string(self.name)?;
        let value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("createFile"),
            jni_sig!("(Ljava/lang/String;)J"),
            &[JValue::Object(&argument)],
        )?;
        return value.j();
    }
}

/// What:
///     `struct RenameCall<'a>` calls Kotlin's rename method from one file name to another.
///     `'a` is how long it lends both names.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its two names as fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RenameCall { constructor(readonly from: string, readonly to: string) {} }
/// ```
struct RenameCall<'a> {
    /// File name to rename.
    from: &'a str,
    /// File name to rename it to.
    to: &'a str,
}

/// What:
///     `impl StoreCall<jint> for RenameCall<'_>` returns Kotlin's result code.
/// Why:
///     A non-zero code names the failure,
///     which the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<number>
/// ```
impl StoreCall<jint> for RenameCall<'_> {
    /// Call `renameFile` with both names and read its `int`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jint> {
        let from_arg: JString = env.new_string(self.from)?;
        let to_arg: JString = env.new_string(self.to)?;
        let value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("renameFile"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)I"),
            &[JValue::Object(&from_arg), JValue::Object(&to_arg)],
        )?;
        return value.i();
    }
}

/// What:
///     `struct DeleteCall<'a>` calls Kotlin's delete-file method for one file name.
///     `'a` is how long it lends the file name.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its name as a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeleteCall { constructor(readonly name: string) {} }
/// ```
struct DeleteCall<'a> {
    /// File name inside the cache folder.
    name: &'a str,
}

/// What:
///     `impl StoreCall<jint> for DeleteCall<'_>` returns Kotlin's result code.
/// Why:
///     A non-zero code names the failure,
///     which the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<number>
/// ```
impl StoreCall<jint> for DeleteCall<'_> {
    /// Call `deleteFile` with the file name and read its `int`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jint> {
        let argument: JString = env.new_string(self.name)?;
        let value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("deleteFile"),
            jni_sig!("(Ljava/lang/String;)I"),
            &[JValue::Object(&argument)],
        )?;
        return value.i();
    }
}

/// Methods that open descriptors and rename or delete cache files.
impl JniKotlinStore {
    /// Call the Kotlin open-for-read method and take ownership of the detached descriptor.
    pub(crate) fn open_read(&self, name: &str) -> io::Result<OwnedFd> {
        return self.open_descriptor("openRead", name);
    }

    /// Call the Kotlin open-for-append method and take ownership of the detached descriptor.
    pub(crate) fn open_append(&self, name: &str) -> io::Result<OwnedFd> {
        return self.open_descriptor("openAppend", name);
    }

    /// Call one Kotlin descriptor-opening method and take ownership of the detached descriptor.
    pub(crate) fn open_descriptor(
        &self,
        method: &str,
        name: &str,
    ) -> io::Result<OwnedFd> {
        let fd: jlong = self.with_env(
            method,
            OpenDescriptorCall {
                method,
                name,
            },
        )?;
        if fd < 0 {
            let code: i32 = i32::try_from(-fd).unwrap_or(0);
            return Err(self.failed(code));
        }
        // SAFETY: Kotlin detached this descriptor, so Rust now owns the raw descriptor.
        let descriptor = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
        return Ok(descriptor);
    }

    /// Call the Kotlin create-file method and take ownership of the detached descriptor.
    pub(crate) fn create_file(&self, name: &str) -> io::Result<OwnedFd> {
        let fd: jlong = self.with_env("createFile", CreateFileCall {
            name,
        })?;
        if fd < 0 {
            let code: i32 = i32::try_from(-fd).unwrap_or(0);
            return Err(self.failed(code));
        }
        // SAFETY: Kotlin detached this descriptor, so Rust now owns the raw descriptor.
        let descriptor = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
        return Ok(descriptor);
    }

    /// Call the Kotlin rename method and convert its result code.
    pub(crate) fn rename(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<()> {
        let code: jint = self.with_env("renameFile", RenameCall {
            from,
            to,
        })?;
        if code != 0 {
            return Err(self.failed(i32::from(code)));
        }
        return Ok(());
    }

    /// Call the Kotlin delete method and convert its result code.
    pub(crate) fn delete(&self, name: &str) -> io::Result<()> {
        let code: jint = self.with_env("deleteFile", DeleteCall {
            name,
        })?;
        if code != 0 {
            return Err(self.failed(i32::from(code)));
        }
        return Ok(());
    }

}
