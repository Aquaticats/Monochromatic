//! Kotlin store calls that exchange notes and writer numbers.
//! What:
//! These methods extend `JniKotlinStore`
//! with the note and writer-number calls.
//! Why:
//! splitting the Kotlin calls keeps each source file under the repository code-line budget.

/// Import the I/O result and error kinds.
use std::io;
/// Import the JNI types used by these calls.
use jni::{
    Env,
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
/// Import the Kotlin store whose fields these calls use,
/// and the trait a named JNI body implements.
use crate::music_folder_cache_jni_store::{
    JniKotlinStore,
    StoreCall,
};

/// What:
///     `struct ReadNoteCall<'a>` calls Kotlin's note-read method for one key.
///     `'a` is how long it lends the key.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its key as a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReadNoteCall { constructor(readonly key: string) {} }
/// ```
struct ReadNoteCall<'a> {
    /// Note key inside the app folder.
    key: &'a str,
}

/// What:
///     `impl StoreCall<Result<Option<Vec<u8>>, i32>> for ReadNoteCall<'_>` reads the note's bytes or its error code.
/// Why:
///     The note may be absent,
///     present,
///     or refused with a code the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<Uint8Array | null | number>
/// ```
impl StoreCall<Result<Option<Vec<u8>>, i32>> for ReadNoteCall<'_> {
    /// Call `readNote`,
    /// read its error code,
    /// then its byte array when there is one.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<Result<Option<Vec<u8>>, i32>> {
        let argument: JString = env.new_string(self.key)?;
        let result_value: JValueOwned = env.call_method(
            store.store.as_obj(),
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
    }
}

/// What:
///     `struct WriteNoteCall<'a>` calls Kotlin's note-write method with one key and its bytes.
///     `'a` is how long it lends the key and the bytes.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries both as fields,
///     and the bytes are copied into the Java array straight from the caller's slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WriteNoteCall { constructor(readonly key: string, readonly bytes: Uint8Array) {} }
/// ```
struct WriteNoteCall<'a> {
    /// Note key inside the app folder.
    key: &'a str,
    /// Bytes to write whole in place of the note.
    bytes: &'a [u8],
}

/// What:
///     `impl StoreCall<jint> for WriteNoteCall<'_>` returns Kotlin's result code.
/// Why:
///     A non-zero code names the failure,
///     which the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<number>
/// ```
impl StoreCall<jint> for WriteNoteCall<'_> {
    /// Call `writeNote` with both arguments and read its `int`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jint> {
        let key_arg: JString = env.new_string(self.key)?;
        let bytes_arg: JByteArray = env.byte_array_from_slice(self.bytes)?;
        let value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("writeNote"),
            jni_sig!("(Ljava/lang/String;[B)I"),
            &[JValue::Object(&key_arg), JValue::Object(&bytes_arg)],
        )?;
        return value.i();
    }
}

/// What:
///     `struct DeleteNoteCall<'a>` calls Kotlin's note-delete method for one key.
///     `'a` is how long it lends the key.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries its key as a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeleteNoteCall { constructor(readonly key: string) {} }
/// ```
struct DeleteNoteCall<'a> {
    /// Note key inside the app folder.
    key: &'a str,
}

/// What:
///     `impl StoreCall<jint> for DeleteNoteCall<'_>` returns Kotlin's result code.
/// Why:
///     A non-zero code names the failure,
///     which the caller turns into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<number>
/// ```
impl StoreCall<jint> for DeleteNoteCall<'_> {
    /// Call `deleteNote` with the key and read its `int`.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<jint> {
        let argument: JString = env.new_string(self.key)?;
        let value: JValueOwned = env.call_method(
            store.store.as_obj(),
            jni_str!("deleteNote"),
            jni_sig!("(Ljava/lang/String;)I"),
            &[JValue::Object(&argument)],
        )?;
        return value.i();
    }
}

/// What:
///     `struct WriterNumberCall` asks Kotlin for the held writer number or makes a new one.
/// Why:
///     `with_env` takes a `StoreCall` value,
///     so the JNI body carries the choice as a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WriterNumberCall { constructor(readonly takeNew: boolean) {} }
/// ```
struct WriterNumberCall {
    /// Whether to make and persist a new writer number instead of reading the held one.
    take_new: bool,
}

/// What:
///     `impl StoreCall<Result<u64, i32>> for WriterNumberCall` reads the writer number or its error code.
/// Why:
///     The number travels as Java's signed `long`,
///     and the caller turns a code into an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements StoreCall<bigint | number>
/// ```
impl StoreCall<Result<u64, i32>> for WriterNumberCall {
    /// Call the chosen Kotlin writer-number method and read its result fields.
    fn run(
        self,
        store: &JniKotlinStore,
        env: &mut Env<'_>,
    ) -> jni::errors::Result<Result<u64, i32>> {
        let result_value: JValueOwned = if self.take_new {
            env.call_method(
                store.store.as_obj(),
                jni_str!("takeNewWriterNumber"),
                jni_sig!("()Ldev/monochromatic/musicplayer/MusicFolderLongResult;"),
                &[],
            )?
        } else {
            env.call_method(
                store.store.as_obj(),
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
    }
}

/// Methods that exchange notes and writer numbers.
impl JniKotlinStore {
    /// Call the Kotlin note-read method and read its bytes or absence.
    pub(crate) fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let outcome = self.with_env("readNote", ReadNoteCall {
            key,
        });
        return match outcome {
            Ok(Ok(bytes)) => Ok(bytes),
            Ok(Err(code)) => Err(self.failed(code)),
            Err(error) => Err(error),
        };
    }

    /// Call the Kotlin note-write method and convert its result code.
    pub(crate) fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        let code: jint = self.with_env("writeNote", WriteNoteCall {
            key,
            bytes,
        })?;
        if code != 0 {
            return Err(self.failed(i32::from(code)));
        }
        return Ok(());
    }

    /// Call the Kotlin note-delete method and convert its result code.
    pub(crate) fn delete_note(&self, key: &str) -> io::Result<()> {
        let code: jint = self.with_env("deleteNote", DeleteNoteCall {
            key,
        })?;
        if code != 0 {
            return Err(self.failed(i32::from(code)));
        }
        return Ok(());
    }

    /// Call one Kotlin writer-number method and read its result.
    pub(crate) fn writer_number_call(&self, take_new: bool) -> io::Result<u64> {
        let outcome = self.with_env("writerNumber", WriterNumberCall {
            take_new,
        });
        return match outcome {
            Ok(Ok(number)) => Ok(number),
            Ok(Err(code)) => Err(self.failed(code)),
            Err(error) => Err(error),
        };
    }
}
