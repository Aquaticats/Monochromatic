//! JNI export answering the memory-limit range Settings shows,
//! without opening the cache service.
//!
//! What:
//! `nativeMemoryLimitSizes` asks the shared cache budget for the automatic cap and the largest chosen cap,
//! converts both to whole megabytes,
//! and returns them as a two-element Java long array.
//! Why:
//! Settings needs the default and upper bound before any cache service exists,
//! and one export keeps Kotlin from re-implementing the device memory rule.

/// Import the panic-guarded JNI body runner and its value trait.
/// What:
///     `run_with_env` lends a usable `Env` to a named body and contains panics at the JNI boundary;
///     `JniBody` is the trait that body implements.
/// Why:
///     The export allocates and fills a Java array through the JNI environment and must return an empty array on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // try { return allocateAndFill(env); } catch { return emptyArray(); }
/// ```
use crate::jni_call::{
    JniBody,
    run_with_env,
};
/// Import the shared whole-MB conversion used by the settings range.
/// What:
///     `memory_limit_sizes_megabytes` returns `(automatic_mb, largest_mb)` from `truepeak_core::cache_budget`.
/// Why:
///     The JNI entry and the actor limits read the same devicememory rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryLimitSizesMegabytes } from "./service_memory_limit.ts";
/// ```
use crate::service_memory_limit::memory_limit_sizes_megabytes;
/// Import the JNI error result type used by the helper body.
/// What:
///     `JniResult<T>` is the JNI crate's result type,
/// carrying a Java failure instead of a Rust panic.
/// Why:
///     Array allocation and filling can fail inside the JVM and the entry maps that to an empty reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JniResult<T> = { ok: T } | { error: JniError };
/// ```
use jni::errors::Result as JniResult;
/// Import the JVM class and long-array handles the export uses.
/// What:
///     `JClass` is the borrowed calling class (unused by this static method);
///     `JLongArray` is the JVM long array wrapper the reply is built in.
/// Why:
///     JNI requires the class parameter on every static native method and the two whole-MB sizes travel as longs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JClass = OpaqueHandle;
/// type JLongArray = BigInt64Array;
/// ```
use jni::objects::{
    JClass,
    JLongArray,
};
/// Import the JNI primitive and raw array result types of the export.
/// What:
///     `jlong` is Java's signed 64-bit integer and `jlongArray` is the raw pointer-shape return type;
///     siblings `jint` (32-bit) and `jboolean` would be too narrow or wrong for a two-number array.
/// Why:
///     Each MB size can exceed the 2 GiB range of a signed 32-bit integer on a large-memory device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type jlong = bigint;
/// type jlongArray = OpaqueHandle;
/// ```
use jni::sys::{
    jlong,
    jlongArray,
};
/// Import the JNI environment wrappers used by every entry point.
/// What:
///     `EnvUnowned` is the borrowed per-call environment passed to the export;
///     `Env` is the usable environment lent to the helper body.
/// Why:
///     The entry must create and fill a JVM array through the lent environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvUnowned = RuntimeContext;
/// type Env = RuntimeContext;
/// ```
use jni::{
    Env,
    EnvUnowned,
};

/// Number of longs in the sizes reply array.
/// What:
///     `const SIZE_REPLY_LEN: usize = 2` is the count of whole-MB numbers the call returns:
///     the automatic size and the largest chosen size.
///     `usize` (sibling `u32`) is the array-length type `JLongArray::new` accepts without a cast.
/// Why:
///     The allocation and both slots share one named length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_REPLY_LEN = 2;
/// ```
const SIZE_REPLY_LEN: usize = 2;

/// Helper body allocating and filling the two-long sizes reply array.
struct SizesReplyBody<'a> {
    /// Two whole-MB values in reply order:
    /// automatic first,
    /// largest second.
    slots: &'a [jlong; SIZE_REPLY_LEN],
}

/// Run the sizes-array allocation inside the borrowed JNI environment.
impl<'local> JniBody<'local, JLongArray<'local>> for SizesReplyBody<'_> {
    /// Allocate a Java long array of `SIZE_REPLY_LEN` slots and copy both sizes into it.
    fn run(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JLongArray<'local>> {
        // What:     Allocate the Java long array with one slot per whole-MB size.
        // Why:      The caller reads both numbers in one JNI call without a second request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const array = new BigInt64Array(self.slots.length);
        // ```
        let array: JLongArray<'local> = JLongArray::new(env, self.slots.len())?;
        // What:     Copy the two Rust longs into the Java array at offset zero.
        // Why:      The JVM owns the returned array and must hold both concrete numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // array.set(self.slots, 0);
        // ```
        array.set_region(env, 0, self.slots)?;
        // What:     Return the filled Java array as the body's success value.
        // Why:      The export converts it to a raw JNI array reference for the JVM.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return array;
        // ```
        return Ok(array);
    }
}

/// Answer the automatic and largest chosen memory limit sizes in whole megabytes.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_monochromatic_musicplayer_NativeBridge_nativeMemoryLimitSizes<
    'local,
>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jlongArray {
    // What:     Read the automatic and largest whole-MB sizes from the shared cache budget.
    // Why:      Settings shows these two values and the native side owns the device memory rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [automaticMb, largestMb] = memoryLimitSizesMegabytes();
    // ```
    let (automatic_mb, largest_mb): (usize, usize) = memory_limit_sizes_megabytes();
    // What:     Pack both sizes into the fixed two-slot reply array in JNI long type.
    // Why:      The JVM caller receives both numbers in one `LongArray` argument and order is documented.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slots: [bigint, bigint] = [BigInt(automaticMb), BigInt(largestMb)];
    // ```
    let slots: [jlong; SIZE_REPLY_LEN] = [automatic_mb as jlong, largest_mb as jlong];
    // What:     Allocate and fill the Java array under the panic-guarded environment borrow.
    // Why:      A JVM allocation failure answers an empty array instead of unwinding across JNI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply = runWithEnv(env, "nativeMemoryLimitSizes", new SizesReplyBody(slots)) ?? emptyLongArray();
    // ```
    let reply: JLongArray<'local> = run_with_env(
        &mut env,
        "nativeMemoryLimitSizes",
        SizesReplyBody {
            slots: &slots,
        },
    )
    .unwrap_or_default();
    // What:     Return the raw JNI array reference to the JVM.
    // Why:      Converting the wrapper into its raw reference transfers the array to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reply.intoRaw();
    // ```
    return reply.into_raw();
}
