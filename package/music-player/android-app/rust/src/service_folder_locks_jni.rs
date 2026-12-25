//! JNI entry that hands one finished folder's files to the cache actor for an early time-lock attempt.
//!
//! What:
//! Kotlin passes the scan number,
//! the parent folder name and the folder's file names,
//! sizes and times.
//! The service queues the report without a reply channel and returns at once.
//! Why:
//! a folder's time locks can open the cache while the library is still listed,
//! and the listing must never wait for the cache actor or read a music file.

/// Import the JNI helper that runs a fallible body inside the borrowed environment.
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the service handle shared reference helper.
use crate::service::service_ref;
/// Import the shared listed row builder.
use crate::service_jni_support::listed_entry;
/// Import JNI environment and array wrapper types for reading the reported arrays.
use jni::{
    Env,
    EnvUnowned,
    objects::{
        JClass,
        JLongArray,
        JObjectArray,
        JString,
    },
    sys::{
        jboolean,
        jlong,
    },
};
/// Import the shared cache listing type.
use truepeak_core::PrivacyCacheListed;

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

/// Body that reads the folder string and its file arrays from one JNI call.
struct ReadFolderBody<'a, 'local> {
    /// Parent folder name shared by the files.
    folder: &'a JString<'local>,
    /// File names of the folder.
    names: &'a JObjectArray<'local, JString<'local>>,
    /// Byte sizes of the folder's files.
    sizes: &'a JLongArray<'local>,
    /// Modification times in nanoseconds of the folder's files.
    mtimes: &'a JLongArray<'local>,
}

/// Convert the JNI folder arguments into the folder name and listed rows.
impl<'local> JniBody<'local, Option<(String, Vec<PrivacyCacheListed>)>>
    for ReadFolderBody<'_, 'local>
{
    /// Read every array and build one listed row per reported file.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> jni::errors::Result<Option<(String, Vec<PrivacyCacheListed>)>> {
        let folder = self.folder.try_to_string(env)?;
        let count = self.names.len(env)?;
        if self.sizes.len(env)? != count || self.mtimes.len(env)? != count {
            return Ok(None);
        }
        let mut size_values: Vec<i64> = vec![0_i64; count];
        let mut mtime_values: Vec<i64> = vec![0_i64; count];
        self.sizes.get_region(env, 0, &mut size_values)?;
        self.mtimes.get_region(env, 0, &mut mtime_values)?;
        let mut files: Vec<PrivacyCacheListed> = Vec::with_capacity(count);
        for index in 0..count {
            let name = read_string_element(env, self.names, index)?;
            files.push(listed_entry(
                folder.clone(),
                name,
                u64::try_from(size_values[index]).unwrap_or(0),
                i128::from(mtime_values[index]),
            ));
        }
        return Ok(Some((folder, files)));
    }
}

/// Hand one finished folder's files to the cache actor for an early time-lock attempt.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeReportFolderFiles<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    _scan_id: jlong,
    folder: JString<'local>,
    names: JObjectArray<'local, JString<'local>>,
    sizes: JLongArray<'local>,
    mtimes: JLongArray<'local>,
) -> jboolean {
    let Some(service) = service_ref(handle) else {
        return true;
    };
    // What:     Answer at once when the cache is already open, before reading any array.
    // Why:      Once open, a folder report must cost nothing on the listing thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (service.isCacheOpen()) return true;
    // ```
    if service.is_cache_open() {
        return true;
    }
    let body = ReadFolderBody {
        folder: &folder,
        names: &names,
        sizes: &sizes,
        mtimes: &mtimes,
    };
    let Some(Some((folder_name, files))) = run_with_env(&mut env, "nativeReportFolderFiles", body)
    else {
        tracing::warn!("could not read finished folder files for early lock attempt");
        return false;
    };
    // What:     Queue the folder's files with the folder's single path component.
    // Why:      Android view locks group files by their parent folder name; the root folder is the unit's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderParts = folderName.length === 0 ? [] : [folderName];
    // return service.reportFolderLocks(folderParts, files);
    // ```
    let folder_parts: Vec<String> = if folder_name.is_empty() {
        Vec::new()
    } else {
        vec![folder_name]
    };
    return service.report_folder_locks(folder_parts, files);
}
