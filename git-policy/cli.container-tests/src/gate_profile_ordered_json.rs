//! What:
//!  An ordered JSON value that keeps object keys in insertion order and numbers as JavaScript numbers.
//! Why:
//!  A host seccomp profile is parsed,
//!  one rule's name list is replaced,
//!  and the profile is written back for podman.
//!  `serde_json::Value` sorts object keys and would reorder the host's rules,
//!  so this value keeps the TypeScript `JSON.parse` -> `JSON.stringify` behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const parsed = JSON.parse(text); // object key insertion order preserved
//! ```

/// What:
///  `GateProfileJson` is one JSON value in the order its object keys were parsed.
///  Its sibling `serde_json::Value` stores an object in a sorted map.
/// Why:
///  The derived profile must keep the host's keys and rules in their original order
///  and must keep unknown fields intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonValue = null | boolean | number | string | JsonValue[] | { [key: string]: JsonValue };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GateProfileJson {
    /// The JSON `null` value.
    Null,
    /// One JSON boolean value.
    Bool(
        /// The true or false value as read from the document.
        bool,
    ),
    /// One JSON number held as JavaScript's double-precision number.
    Number(
        /// The number as the double JavaScript keeps,
        /// so a whole value still prints without a fraction.
        f64,
    ),
    /// One JSON string.
    String(
        /// The decoded text as an owned string,
        /// because a parsed value outlives the text it was read from.
        String,
    ),
    /// One JSON array in source order.
    Array(
        /// The items in the order they appeared,
        /// so a rewrite keeps the array's order.
        Vec<GateProfileJson>,
    ),
    /// One JSON object's entries in insertion order.
    Object(
        /// The name and value pairs in insertion order,
        /// because the host profile's key order must survive a rewrite.
        Vec<(String, GateProfileJson)>,
    ),
}

/// Methods that read and update one ordered JSON value.
impl GateProfileJson {
    /// Return the value of one named object member.
    ///
    /// What:
    ///     `Option<&GateProfileJson>` borrows the member when present;
    ///     its sibling a cloned value would allocate for every field read.
    /// Why:
    ///     shape checks and rule selection read named fields with the TypeScript's own lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value?.[name]
    /// ```
    pub fn member(
        &self,
        name: &str,
    ) -> Option<&GateProfileJson> {
        if let GateProfileJson::Object(entries) = self {
            for entry in entries {
                if entry.0.as_str() == name {
                    // What: `Some` wraps the borrowed member value.
                    // Why:  the caller reads the field without copying it.
                    return Some(&entry.1);
                }
            }
        }
        // What: `None` says the member is absent or the value is not an object.
        // Why:  the TypeScript property access on a non-object yields undefined.
        return None;
    }

    /// Whether this value is a JSON object or array,
    /// as the TypeScript record check accepts.
    ///
    /// What:
    ///     returns true for `Object` and `Array`;
    ///     its sibling an object-only check would reject the arrays the TypeScript accepts.
    /// Why:
    ///     `isRecord` in the TypeScript checks `typeof value === 'object' && value !== null`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeof value === 'object' && value !== null
    /// ```
    pub fn is_record(&self) -> bool {
        if let GateProfileJson::Object(_entries) = self {
            return true;
        }
        if let GateProfileJson::Array(_items) = self {
            return true;
        }
        return false;
    }

    /// Count the keys JavaScript `Object.keys` sees on this value.
    ///
    /// What:
    ///     object entries count one each and array items count one each;
    ///     its sibling `member` reads a named field instead of the key count.
    /// Why:
    ///     An empty `includes` or `excludes` leaves a rule unconditional.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.keys(value ?? {}).length
    /// ```
    pub fn object_key_count(&self) -> usize {
        return match self {
            GateProfileJson::Object(entries) => entries.len(),
            GateProfileJson::Array(items) => items.len(),
            _ => 0,
        };
    }

    /// Replace one member of an object,
    /// keeping its position,
    /// or append a new member.
    ///
    /// What:
    ///     replaces the value of the first matching key in place or pushes a new entry;
    ///     its sibling an insert-only method would duplicate a replaced key.
    /// Why:
    ///     The TypeScript spread keeps a replaced key at its original position
    ///     and a duplicate JSON key resolves to its last value at the first position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value[name] = newValue;
    /// ```
    pub fn set_member(
        &mut self,
        name: &str,
        value: GateProfileJson,
    ) {
        if let GateProfileJson::Object(entries) = self {
            for entry in entries.iter_mut() {
                if entry.0.as_str() == name {
                    // What: assigning replaces the owned value at this key's existing position.
                    // Why:  JavaScript object assignment keeps the key's insertion position.
                    entry.1 = value;
                    return;
                }
            }
            // What: `to_string` allocates the owned key text for the new member.
            // Why:  a new entry must outlive the borrowed name argument.
            entries.push((name.to_string(), value));
        }
    }
}
