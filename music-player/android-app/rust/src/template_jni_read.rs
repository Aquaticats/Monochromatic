//! Reading the Java arrays and strings the row-template JNI entries receive.
//!
//! What:
//! the helpers turn one Java string,
//! string array,
//! double array,
//! byte array or int array into Rust values,
//! and build a Java string array for a reply.
//! Why:
//! every template entry takes its fields in parallel arrays,
//! so the reading and writing rule lives in one place.

/// Import the JNI environment,
/// object wrappers and error type the conversions need.
use jni::{
    Env,
    errors::Result as JniResult,
    jni_str,
    objects::{
        JByteArray,
        JDoubleArray,
        JIntArray,
        JObject,
        JObjectArray,
        JString,
    },
};

/// Read one Java string into owned Rust text.
/// Why:
/// the template engine reads owned strings after the JVM handle is gone.
pub(crate) fn read_string<'local>(
    env: &mut Env<'local>,
    text: &JString<'local>,
) -> JniResult<String> {
    return text.try_to_string(env);
}

/// Read every element of a Java string array into owned Rust strings.
/// Why:
/// a row batch and a snapshot carry their text fields as parallel string arrays.
pub(crate) fn read_strings<'local>(
    env: &mut Env<'local>,
    array: &JObjectArray<'local, JString<'local>>,
) -> JniResult<Vec<String>> {
    // What: `count` is the array length.
    // Why: the loop visits each slot once.
    let count: usize = array.len(env)?;
    // What: `out` holds the read strings in array order.
    // Why: every slot is copied out of the JVM heap.
    let mut out: Vec<String> = Vec::with_capacity(count);
    for index in 0..count {
        // What: `element` is the borrowed Java string at this slot.
        // Why: the string is copied before its local reference is released.
        let element: JString = array.get_element(env, index)?;
        out.push(element.try_to_string(env)?);
        env.delete_local_ref(element);
    }
    return Ok(out);
}

/// Read every element of a Java double array into Rust numbers.
/// Why:
/// durations,
/// peaks and track counts travel in primitive arrays.
pub(crate) fn read_doubles<'local>(
    env: &mut Env<'local>,
    array: &JDoubleArray<'local>,
) -> JniResult<Vec<f64>> {
    // What: `count` is the array length.
    // Why: the buffer is sized to hold every slot.
    let count: usize = array.len(env)?;
    // What: `out` is the buffer the JVM copies the values into.
    // Why: one region copy reads the whole primitive array.
    let mut out: Vec<f64> = vec![0.0; count];
    array.get_region(env, 0, &mut out)?;
    return Ok(out);
}

/// Read every element of a Java int array into Rust integers.
/// Why:
/// places in folders and folder totals travel in primitive int arrays.
pub(crate) fn read_ints<'local>(
    env: &mut Env<'local>,
    array: &JIntArray<'local>,
) -> JniResult<Vec<i32>> {
    // What: `count` is the array length.
    // Why: the buffer is sized to hold every slot.
    let count: usize = array.len(env)?;
    // What: `out` is the buffer the JVM copies the values into.
    // Why: one region copy reads the whole primitive array.
    let mut out: Vec<i32> = vec![0; count];
    array.get_region(env, 0, &mut out)?;
    return Ok(out);
}

/// Read every element of a Java byte array into Rust bytes.
/// Why:
/// flag arrays say whether a duration,
/// peak,
/// place or total is present.
pub(crate) fn read_bytes<'local>(
    env: &mut Env<'local>,
    array: &JByteArray<'local>,
) -> JniResult<Vec<u8>> {
    return env.convert_byte_array(array);
}

/// Build a Java string array from owned Rust strings.
/// Why:
/// fields,
/// rows and mistakes cross to Kotlin as string arrays.
pub(crate) fn build_strings<'local>(
    env: &mut Env<'local>,
    values: &[String],
) -> JniResult<JObjectArray<'local, JObject<'local>>> {
    // What: `string_class` is java.lang.String, the element class of the new array.
    // Why: JNI creates an object array from its element class.
    let string_class = env.find_class(jni_str!("java/lang/String"))?;
    // What: `empty` is the null initial element JNI requires when allocating the array.
    // Why: every slot is overwritten in the loop below.
    let empty: JObject = JObject::null();
    let array: JObjectArray<'local, JObject<'local>> =
        env.new_object_array(values.len() as i32, &string_class, &empty)?;
    for (index, value) in values.iter().enumerate() {
        // What: `text` is the new Java string for one slot.
        // Why: each Rust string is copied into the JVM heap.
        let text: JString = env.new_string(value)?;
        array.set_element(env, index, &text)?;
    }
    return Ok(array);
}
