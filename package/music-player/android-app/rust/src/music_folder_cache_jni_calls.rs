//! Kotlin store calls that open descriptors and exchange notes and writer numbers.
//! What:
//! These methods extend `JniKotlinStore`
//! with the descriptor,
//! note and writer-number calls.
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
    JValue,
    jni_sig,
    jni_str,
    objects::{
        JByteArray,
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
/// Import the Kotlin store whose fields these calls use.
use crate::music_folder_cache_jni_store::JniKotlinStore;
/// Import the error-code mapping helper.
use crate::music_folder_cache_folders::error_from_code;

/// Methods that open descriptors and exchange notes and writer numbers.
impl JniKotlinStore {
    /// Call the Kotlin open-for-read method and take ownership of the detached descriptor.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task opens cache files"))]
    pub(crate) fn open_read(&self, name: &str) -> io::Result<OwnedFd> {
        return self.open_descriptor("openRead", name);
    }

    /// Call the Kotlin open-for-append method and take ownership of the detached descriptor.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task opens cache files"))]
    pub(crate) fn open_append(&self, name: &str) -> io::Result<OwnedFd> {
        return self.open_descriptor("openAppend", name);
    }

    /// Call one Kotlin descriptor-opening method and take ownership of the detached descriptor.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task opens cache files"))]
    pub(crate) fn open_descriptor(
        &self,
        method: &str,
        name: &str,
    ) -> io::Result<OwnedFd> {
        let own_name: String = name.to_owned();
        let own_method: String = method.to_owned();
        let fd: jlong = self.with_env(&own_method, |env| -> jni::errors::Result<jlong> {
            let argument: JString = env.new_string(&own_name)?;
            let value: JValueOwned = if own_method == "openAppend" {
                env.call_method(
                    self.store.as_obj(),
                    jni_str!("openAppend"),
                    jni_sig!("(Ljava/lang/String;)J"),
                    &[JValue::Object(&argument)],
                )?
            } else {
                env.call_method(
                    self.store.as_obj(),
                    jni_str!("openRead"),
                    jni_sig!("(Ljava/lang/String;)J"),
                    &[JValue::Object(&argument)],
                )?
            };
            return value.j();
        })?;
        if fd < 0 {
            let code: i32 = i32::try_from(-fd).unwrap_or(0);
            return Err(error_from_code(code));
        }
        // SAFETY: Kotlin detached this descriptor, so Rust now owns the raw descriptor.
        let descriptor = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
        return Ok(descriptor);
    }

    /// Call the Kotlin create-file method and take ownership of the detached descriptor.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task creates cache files"))]
    pub(crate) fn create_file(&self, name: &str) -> io::Result<OwnedFd> {
        let own_name: String = name.to_owned();
        let fd: jlong = self.with_env("createFile", |env| -> jni::errors::Result<jlong> {
            let argument: JString = env.new_string(&own_name)?;
            let value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("createFile"),
                jni_sig!("(Ljava/lang/String;)J"),
                &[JValue::Object(&argument)],
            )?;
            return value.j();
        })?;
        if fd < 0 {
            let code: i32 = i32::try_from(-fd).unwrap_or(0);
            return Err(error_from_code(code));
        }
        // SAFETY: Kotlin detached this descriptor, so Rust now owns the raw descriptor.
        let descriptor = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
        return Ok(descriptor);
    }

    /// Call the Kotlin rename method and convert its result code.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task renames cache files"))]
    pub(crate) fn rename(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<()> {
        let from_owned: String = from.to_owned();
        let to_owned: String = to.to_owned();
        let code: jint = self.with_env("renameFile", |env| -> jni::errors::Result<jint> {
            let from_arg: JString = env.new_string(&from_owned)?;
            let to_arg: JString = env.new_string(&to_owned)?;
            let value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("renameFile"),
                jni_sig!("(Ljava/lang/String;Ljava/lang/String;)I"),
                &[JValue::Object(&from_arg), JValue::Object(&to_arg)],
            )?;
            return value.i();
        })?;
        if code != 0 {
            return Err(error_from_code(i32::from(code)));
        }
        return Ok(());
    }

    /// Call the Kotlin delete method and convert its result code.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task deletes cache files"))]
    pub(crate) fn delete(&self, name: &str) -> io::Result<()> {
        let own_name: String = name.to_owned();
        let code: jint = self.with_env("deleteFile", |env| -> jni::errors::Result<jint> {
            let argument: JString = env.new_string(&own_name)?;
            let value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("deleteFile"),
                jni_sig!("(Ljava/lang/String;)I"),
                &[JValue::Object(&argument)],
            )?;
            return value.i();
        })?;
        if code != 0 {
            return Err(error_from_code(i32::from(code)));
        }
        return Ok(());
    }

    /// Call the Kotlin note-read method and read its bytes or absence.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task reads app notes"))]
    pub(crate) fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let own_key: String = key.to_owned();
        let outcome = self.with_env("readNote", |env| -> jni::errors::Result<Result<Option<Vec<u8>>, i32>> {
            let argument: JString = env.new_string(&own_key)?;
            let result_value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("readNote"),
                jni_sig!("(Ljava/lang/String;)Ldev/monochromatic/musicplayer/MusicFolderBytesResult;"),
                &[JValue::Object(&argument)],
            )?;
            let result: JObject = result_value.l()?;
            let code: jint = env.get_field(&result, jni_str!("errorCode"), jni_sig!("I"))?.i()?;
            if code != 0 {
                return Ok(Err(i32::from(code)));
            }
            let bytes_box: JObject = env.get_field(&result, jni_str!("bytes"), jni_sig!("[B"))?.l()?;
            if bytes_box.is_null() {
                return Ok(Ok(None));
            }
            let array: JByteArray = JByteArray::cast_local(env, bytes_box)?;
            return Ok(Ok(Some(env.convert_byte_array(&array)?)));
        });
        return match outcome {
            Ok(Ok(bytes)) => Ok(bytes),
            Ok(Err(code)) => Err(error_from_code(code)),
            Err(error) => Err(error),
        };
    }

    /// Call the Kotlin note-write method and convert its result code.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task writes app notes"))]
    pub(crate) fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        let own_key: String = key.to_owned();
        let own_bytes: Vec<u8> = bytes.to_vec();
        let code: jint = self.with_env("writeNote", |env| -> jni::errors::Result<jint> {
            let key_arg: JString = env.new_string(&own_key)?;
            let bytes_arg: JByteArray = env.byte_array_from_slice(&own_bytes)?;
            let value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("writeNote"),
                jni_sig!("(Ljava/lang/String;[B)I"),
                &[JValue::Object(&key_arg), JValue::Object(&bytes_arg)],
            )?;
            return value.i();
        })?;
        if code != 0 {
            return Err(error_from_code(i32::from(code)));
        }
        return Ok(());
    }

    /// Call the Kotlin note-delete method and convert its result code.
    #[cfg_attr(not(test), expect(dead_code, reason = "the library-service integration in the next task deletes app notes"))]
    pub(crate) fn delete_note(&self, key: &str) -> io::Result<()> {
        let own_key: String = key.to_owned();
        let code: jint = self.with_env("deleteNote", |env| -> jni::errors::Result<jint> {
            let argument: JString = env.new_string(&own_key)?;
            let value: JValueOwned = env.call_method(
                self.store.as_obj(),
                jni_str!("deleteNote"),
                jni_sig!("(Ljava/lang/String;)I"),
                &[JValue::Object(&argument)],
            )?;
            return value.i();
        })?;
        if code != 0 {
            return Err(error_from_code(i32::from(code)));
        }
        return Ok(());
    }

    /// Call one Kotlin writer-number method and read its result.
    pub(crate) fn writer_number_call(&self, take_new: bool) -> io::Result<u64> {
        let outcome = self.with_env("writerNumber", |env| -> jni::errors::Result<Result<u64, i32>> {
            let result_value: JValueOwned = if take_new {
                env.call_method(
                    self.store.as_obj(),
                    jni_str!("takeNewWriterNumber"),
                    jni_sig!("()Ldev/monochromatic/musicplayer/MusicFolderLongResult;"),
                    &[],
                )?
            } else {
                env.call_method(
                    self.store.as_obj(),
                    jni_str!("writerNumber"),
                    jni_sig!("()Ldev/monochromatic/musicplayer/MusicFolderLongResult;"),
                    &[],
                )?
            };
            let result: JObject = result_value.l()?;
            let code: jint = env.get_field(&result, jni_str!("errorCode"), jni_sig!("I"))?.i()?;
            if code != 0 {
                return Ok(Err(i32::from(code)));
            }
            let value: jlong = env.get_field(&result, jni_str!("value"), jni_sig!("J"))?.j()?;
            return Ok(Ok(u64::from_ne_bytes((value as i64).to_ne_bytes())));
        });
        return match outcome {
            Ok(Ok(number)) => Ok(number),
            Ok(Err(code)) => Err(error_from_code(code)),
            Err(error) => Err(error),
        };
    }
}
