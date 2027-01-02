//! What:
//!     Reads fields,
//!     texts,
//!     environment values and name lists out of a parsed
//!     `chromapm.lock.json`.
//! Why:
//!     Every release row of the lock is read with these few rules,
//!     so every refusal names the same field and file as the TypeScript
//!     reader did.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! walkOf({ value, names, what }): unknown
//! textInLock({ lock, names, what }): string
//! envValueInLock({ lock, row, name, fallback }): string
//! packageNamesInLock({ lock, names, what }): readonly string[]
//! ```

/// What:
///     The name of the lock file that names the releases this repository pins.
/// Why:
///     Every refusal sentence names it,
///     and the callers that read the file use the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
pub const TOOLCHAIN_LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// What:
///     A parsed JSON value,
///     the checker asks whether it is an object
///     (a record in TypeScript words) and not an array or a scalar.
/// Why:
///     Every field of the lock is reached through objects,
///     and JSON arrays and scalars are not records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRecord(value: unknown): value is Record<string, unknown> {
///   return typeof value === 'object' && value !== null && !Array.isArray(value);
/// }
/// ```
fn is_record(value: &serde_json::Value) -> bool {
    // What:     `matches!(value, Value::Object(_))` tests the variant without
    //           binding it; the sibling form is a `match` returning a bool.
    // Why:      JSON's only record shape is an object;
    //           arrays, strings, numbers, booleans and null are the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // typeof value === 'object' && value !== null && !Array.isArray(value)
    // ```
    return matches!(value, serde_json::Value::Object(_record));
}

/// What:
///     One field of a JSON object,
///     refused when the object does not declare it.
/// Why:
///     A missing field must name the field and the lock file,
///     not come back as a plain null that a later read misreports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldOf({ record, key, what }): unknown {
///   if (!Object.hasOwn(record, key))
///     throw new Error(`${what} names no field ${key} in ${TOOLCHAIN_LOCK_FILE_NAME}`);
///   return record[key];
/// }
/// ```
fn field_of<'a>(
    record: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
    what: &str,
) -> Result<&'a serde_json::Value, String> {
    // What:     `record.get(key)` answers `Option<&Value>`: `Some` holds the
    //           value when the key is present, `None` when it is absent.
    //           `Option` is Rust's replacement for a possibly null or absent value.
    // Why:      `Object.hasOwn(record, key)` and the lookup are one step here,
    //           so a present key with a null value is told apart from a missing key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Object.hasOwn(record, key) ? record[key] : undefined;
    // if (value === undefined) throw new Error(...);
    // ```
    let found = record.get(key);
    let value = match found {
        Some(present) => present,
        None => {
            // What:     `Err(format!(...))` builds the failure variant of
            //           `Result<T, String>` with the sentence the TypeScript
            //           reader threw.
            // Why:      Every caller reports the same words for a missing field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${what} names no field ${key} in ${TOOLCHAIN_LOCK_FILE_NAME}`);
            // ```
            return Err(format!(
                "{what} names no field {key} in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
    };
    return Ok(value);
}

/// What:
///     Walks a path of field names from a parsed lock value,
///     refusing a missing field or a step that is not an object.
/// Why:
///     Every reader of the lock reaches its fields through this one walk,
///     so each refusal names the field and the lock file the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkOf({ value, names, what }): unknown {
///   let current = value;
///   for (const name of names) {
///     if (!isRecord(current))
///       throw new Error(`${what} is not an object at ${name} in ${TOOLCHAIN_LOCK_FILE_NAME}`);
///     current = fieldOf({ record: current, key: name, what });
///   }
///   return current;
/// }
/// ```
pub fn walk_of<'a>(
    value: &'a serde_json::Value,
    names: &[&str],
    what: &str,
) -> Result<&'a serde_json::Value, String> {
    // What:     `let mut current: &Value = value;` holds a borrowed view of
    //           the step reached so far. The siblings a reader might expect
    //           are an owned `Value` or a `Box<Value>`.
    // Why:      We only ever read the lock and never keep a step,
    //           so borrowing beats moving or boxing anything.
    let mut current: &serde_json::Value = value;
    for name in names {
        if !is_record(current) {
            // What:     `return Err(...)` ends the walk early with the
            //           refusal sentence for a non-object step.
            // Why:      The TypeScript loop threw at this same point.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${what} is not an object at ${name} in ${TOOLCHAIN_LOCK_FILE_NAME}`);
            // ```
            return Err(format!(
                "{what} is not an object at {name} in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
        // What:     `match current { Value::Object(record) => record, _ => ... }`
        //           extracts the object's map; the arms cover every JSON kind.
        // Why:      `is_record` just proved the object variant,
        //           and the compiler still needs the other arms named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = current as Record<string, unknown>;
        // ```
        let record = match current {
            serde_json::Value::Object(map) => map,
            _other => {
                // What:     `unreachable!` panics if this arm is ever reached.
                // Why:      `is_record` above makes it unreachable;
                //           a silent wrong value would hide a broken check.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error('unreachable');
                // ```
                unreachable!("is_record checked the object variant")
            }
        };
        // What:     `?` unwraps `Ok` and returns the `Err` sentence to the caller.
        //           It is Rust's early return on failure.
        // Why:      A missing field along the path refuses in the same words
        //           as the TypeScript `fieldOf` throw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current = fieldOf({ record, key: name, what });
        // ```
        current = field_of(record, name, what)?;
    }
    return Ok(current);
}

/// What:
///     Reads one text field of the lock along a path of field names.
/// Why:
///     Every version word,
///     URL and digest is text,
///     and a non-text value must refuse with the field's description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textInLock({ lock, names, what }): string {
///   const value = walkOf({ value: lock, names, what });
///   if (typeof value !== 'string')
///     throw new Error(`${what} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
///   return value;
/// }
/// ```
pub fn text_in_lock(
    lock: &serde_json::Value,
    names: &[&str],
    what: &str,
) -> Result<String, String> {
    let value = walk_of(lock, names, what)?;
    // What:     `match value { Value::String(text) => text, _ => ... }` extracts
    //           the string's bytes; every other JSON kind takes the second arm.
    // Why:      Only a JSON string satisfies `typeof value === 'string'`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value !== 'string') throw new Error(...);
    // const text = value;
    // ```
    let text = match value {
        serde_json::Value::String(text) => text,
        _other => {
            // What:     `Err(format!(...))` refuses a non-text field with the
            //           sentence the TypeScript reader threw.
            // Why:      A number, list or object where a version word belongs
            //           must not be quietly turned into text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${what} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
            // ```
            return Err(format!("{what} is not text in {TOOLCHAIN_LOCK_FILE_NAME}"));
        }
    };
    // What:     `.clone()` copies this owned string into a fresh one.
    // Why:      The value borrows the parsed lock, and callers keep the text
    //           after the lock is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Ok(text.clone());
}

/// What:
///     The value the lock's `env` block declares for one environment
///     variable of a tool row,
///     or the fallback when the row,
///     its `env`
///     block or the name is absent.
/// Why:
///     `JAVA_HOME`,
///     `ANDROID_HOME` and `ANDROID_SDK_ROOT` may be spelled out
///     by the lock,
///     and otherwise fall back to `<row>/<release>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function envValueInLock({ lock, row, name, fallback }): string {
///   const rowRecord = walkOf({ value: lock, names: ['tools', row], what: `the ${row} row` });
///   if (!isRecord(rowRecord)) throw new Error(`the ${row} row is not an object in ...`);
///   if (!Object.hasOwn(rowRecord, 'env')) return fallback;
///   const values = rowRecord.env;
///   if (!isRecord(values)) throw new Error(`the ${row} env is not an object in ...`);
///   if (!Object.hasOwn(values, name)) return fallback;
///   const value = values[name];
///   if (typeof value !== 'string') throw new Error(`${name} is not text in ...`);
///   return value;
/// }
/// ```
pub fn env_value_in_lock(
    lock: &serde_json::Value,
    row: &str,
    name: &str,
    fallback: &str,
) -> Result<String, String> {
    let row_what = format!("the {row} row");
    // What:     `row_what.as_str()` borrows the formatted text as `&str`;
    //           the sibling `String` owning it stays alive in `row_what`.
    // Why:      The walk takes a borrowed description and never keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const what = `the ${row} row`;
    // ```
    let row_value = walk_of(lock, &["tools", row], row_what.as_str())?;
    // What:     `match row_value { Value::Object(record) => record, _ => ... }`
    //           extracts the row map or refuses a non-object row.
    // Why:      The TypeScript reader checked `isRecord(rowRecord)` and threw
    //           this same sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(rowRecord))
    //   throw new Error(`the ${row} row is not an object in ${TOOLCHAIN_LOCK_FILE_NAME}`);
    // const rowRecord = row_value;
    // ```
    let row_record = match row_value {
        serde_json::Value::Object(record) => record,
        _other => {
            // What:     `Err(format!(...))` builds this refusal.
            // Why:      A scalar row has no `env` block to read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the ${row} row is not an object in ...`);
            // ```
            return Err(format!(
                "the {row} row is not an object in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
    };
    let found_env = row_record.get("env");
    // What:     `match found_env { Some(env) => env, None => return Ok(fallback.to_string()) }`
    //           takes the declared `env` block or answers the fallback.
    // Why:      An absent `env` block is allowed and means "use the fallback".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Object.hasOwn(rowRecord, 'env')) return fallback;
    // ```
    let env_value = match found_env {
        Some(present) => present,
        None => {
            // What:     `.to_string()` copies the borrowed fallback into an owned `String`.
            // Why:      The caller keeps the folder name after the fallback text is gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fallback;
            // ```
            return Ok(fallback.to_string());
        }
    };
    // What:     This `match` takes the `env` map or refuses a non-object `env`.
    // Why:      An `env` value that is not an object cannot hold declarations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(values))
    //   throw new Error(`the ${row} env is not an object in ${TOOLCHAIN_LOCK_FILE_NAME}`);
    // ```
    let values = match env_value {
        serde_json::Value::Object(map) => map,
        _other => {
            // What:     `Err(format!(...))` states the env block is not an object.
            // Why:      Same sentence as TypeScript.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the ${row} env is not an object in ...`);
            // ```
            return Err(format!(
                "the {row} env is not an object in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
    };
    let found_value = values.get(name);
    // What:     `match found_value { Some(value) => value, None => ... }`
    //           takes the declared value or answers the fallback.
    // Why:      A row that declares no such variable uses the fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Object.hasOwn(values, name)) return fallback;
    // ```
    let value = match found_value {
        Some(present) => present,
        None => {
            // What:     `.to_string()` copies the fallback into owned text again.
            // Why:      Same reason as the row-level fallback above.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fallback;
            // ```
            return Ok(fallback.to_string());
        }
    };
    // What:     `match value { Value::String(text) => text, _ => ... }` takes
    //           the declared text or refuses a non-text declaration.
    // Why:      Same `typeof value !== 'string'` check as TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value !== 'string')
    //   throw new Error(`${name} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
    // ```
    let text = match value {
        serde_json::Value::String(text) => text,
        _other => {
            // What:     `Err(format!(...))` names the variable that is not text.
            // Why:      The sentence uses the variable name,
            //           not the row, exactly as TypeScript did.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${name} is not text in ...`);
            // ```
            return Err(format!("{name} is not text in {TOOLCHAIN_LOCK_FILE_NAME}"));
        }
    };
    // What:     `.clone()` copies the declared text out of the lock.
    // Why:      The returned folder name outlives the parsed lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Ok(text.clone());
}

/// What:
///     The optional list of package names at a path of field names in the
///     lock:
///     empty when a step or the list itself is absent,
///     refused when the value there is not a list of texts.
/// Why:
///     The Android SDK row lists its packages under `options`,
///     and an older lock without that list must read as no packages,
///     not as a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageNamesInLock({ lock, names, what }): readonly string[] {
///   let current = lock;
///   for (const name of names) {
///     if (!isRecord(current) || !Object.hasOwn(current, name)) return [];
///     current = current[name];
///   }
///   if (!Array.isArray(current))
///     throw new Error(`${what} is not a list in ${TOOLCHAIN_LOCK_FILE_NAME}`);
///   return current.map((item) => {
///     if (typeof item !== 'string')
///       throw new Error(`a ${what} entry is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
///     return item;
///   });
/// }
/// ```
pub fn package_names_in_lock(
    lock: &serde_json::Value,
    names: &[&str],
    what: &str,
) -> Result<Vec<String>, String> {
    // What:     `let mut current: &Value = lock;` is the borrowed step reached so far.
    // Why:      Same borrowed walk as `walk_of`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current: unknown = lock;
    // ```
    let mut current: &serde_json::Value = lock;
    for name in names {
        // What:     `match current { Value::Object(record) => record, _ => return Ok(Vec::new()) }`
        //           takes the object or answers an empty list.
        // Why:      In this reader a missing or non-object step is allowed
        //           and means "no packages listed", unlike `walk_of`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isRecord(current)) return [];
        // ```
        let record = match current {
            serde_json::Value::Object(record) => record,
            _other => {
                // What:     `Vec::new()` is an empty growable list.
                // Why:      The caller expects no packages rather than a refusal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [];
                // ```
                return Ok(Vec::new());
            }
        };
        let found = record.get(*name);
        // What:     `match found { Some(value) => value, None => return Ok(Vec::new()) }`
        //           steps to the field or answers an empty list.
        // Why:      An absent field along the path means no packages listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Object.hasOwn(current, name)) return [];
        // ```
        let next = match found {
            Some(value) => value,
            None => {
                // What:     Another `Vec::new()` empty list.
                // Why:      Same absent-field answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [];
                // ```
                return Ok(Vec::new());
            }
        };
        current = next;
    }
    // What:     `match current { Value::Array(items) => items, _ => ... }` takes
    //           the list or refuses a non-list value with the sentence.
    // Why:      Only a JSON array satisfies `Array.isArray`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Array.isArray(current))
    //   throw new Error(`${what} is not a list in ${TOOLCHAIN_LOCK_FILE_NAME}`);
    // const items = current;
    // ```
    let items = match current {
        serde_json::Value::Array(items) => items,
        _other => {
            // What:     `Err(format!(...))` refuses a non-list value.
            // Why:      Same sentence as TypeScript.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${what} is not a list in ...`);
            // ```
            return Err(format!(
                "{what} is not a list in {TOOLCHAIN_LOCK_FILE_NAME}"
            ));
        }
    };
    // What:     `let mut packages: Vec<String> = Vec::new();` starts the owned
    //           list of package names. The sibling `&[String]` is only a
    //           borrowed view and `[String; N]` a fixed-length array.
    // Why:      The list grows as the lock's items are read,
    //           and the names outlive the parsed lock.
    let mut packages: Vec<String> = Vec::new();
    for item in items {
        // What:     `match item { Value::String(text) => text, _ => ... }`
        //           takes a text entry or refuses a non-text entry.
        // Why:      Every list entry must satisfy `typeof item === 'string'`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof item !== 'string')
        //   throw new Error(`a ${what} entry is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`);
        // ```
        let text = match item {
            serde_json::Value::String(text) => text,
            _other => {
                // What:     `Err(format!(...))` refuses a non-text entry.
                // Why:      Same sentence as TypeScript.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error(`a ${what} entry is not text in ...`);
                // ```
                return Err(format!(
                    "a {what} entry is not text in {TOOLCHAIN_LOCK_FILE_NAME}"
                ));
            }
        };
        // What:     `.clone()` copies the entry's text into the owned list.
        // Why:      `push` stores an owned `String`, not a borrow of the lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // packages.push(item);
        // ```
        packages.push(text.clone());
    }
    // What:     `Ok(packages)` wraps the list in the success variant.
    // Why:      The caller gets the list or the sentence above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return packages;
    // ```
    return Ok(packages);
}
