//! What:
//!  Reading JSON text and checking the seccomp profile and podman report shapes.
//! Why:
//!  Every refusal branch of the TypeScript profile reader validates the parsed value
//!  before any rule is selected or any field is trusted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parsedJson, isReportedSecurity, isProfileText, isProfileRule, unconditionalRule
//! ```

/// Import the ordered JSON value the shape checks inspect.
///
/// What:
///     `GateProfileJson` is the parsed document with ordered object members.
///     Its sibling `serde_json::Value` sorts keys and does not preserve field order.
/// Why:
///     the checks read each named field through `member`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text) as unknown
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the parse answer record.
///
/// What:
///     `ParsedJson` is the read value or the parser's message.
///     Its sibling using `Result` directly would force each caller to reword the error.
/// Why:
///     each caller refuses in its own sentence naming its file or podman output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedJson = { kind: 'read'; value?: unknown } | { kind: 'unread'; said?: string };
/// ```
use crate::gate_profile_records::ParsedJson;

/// Parse JSON text without refusing,
/// so the caller words its own refusal.
///
/// What:
///     returns `ParsedJson::Read` with the ordered value or `ParsedJson::Unread` with serde's message;
///     its sibling `serde_json::from_str` would return a raw error the caller could not name.
/// Why:
///     `parsedProfile` and `reportedSecurity` each name their file or printed output in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsedJson(text) {
///   try { return { kind: 'read', value: JSON.parse(text) }; }
///   catch (error) { return { kind: 'unread', said: String(error) }; }
/// }
/// ```
pub fn parsed_json(text: &str) -> ParsedJson {
    match serde_json::from_str::<GateProfileJson>(text) {
        Ok(value) => {
            // What: `Read` constructs the success variant with the ordered value.
            // Why:  callers match this variant to read fields.
            return ParsedJson::Read(value);
        }
        Err(error) => {
            // What: `to_string` allocates the parser's message into an owned `String`.
            // Why:  the parse error value does not outlive this function.
            return ParsedJson::Unread(error.to_string());
        }
    }
}

/// Whether one parsed JSON value is a record the TypeScript shape reader accepts.
///
/// What:
///     returns true for JSON objects and arrays;
///     its sibling an object-only check would disagree with the TypeScript `typeof` test.
/// Why:
///     the TypeScript `isRecord` accepts arrays as objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object' && value !== null
/// ```
fn is_record(value: &GateProfileJson) -> bool {
    return value.is_record();
}

/// Whether one element of a profile's `syscalls` list is a rule this reader accepts.
///
/// What:
///     checks the optional `action` is a string,
///     the optional `names` is a string array,
///     and `includes`/`excludes` are records when present.
///     Its sibling a typed deserializer would reject unknown fields the TypeScript keeps.
/// Why:
///     Only a rule of this shape is trusted by rule selection and name replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProfileRule(value) {
///   if (!isRecord(value)) return false;
///   const { action, names } = value;
///   if (action !== undefined && typeof action !== 'string') return false;
///   if (names !== undefined && !(Array.isArray(names) && names.every((n) => typeof n === 'string'))) return false;
///   return ['includes', 'excludes'].every((f) => value[f] === undefined || isRecord(value[f]));
/// }
/// ```
fn is_profile_rule(value: &GateProfileJson) -> bool {
    if !is_record(value) {
        return false;
    }
    if let GateProfileJson::Array(_items) = value {
        // What: an array fails the rule shape because JavaScript resolves its `includes` property to `Array.prototype.includes`.
        // Why:  that function is not a record, so the TypeScript check returns false for every array rule.
        return false;
    }
    if let Some(action_value) = value.member("action") {
        match action_value {
            GateProfileJson::String(_text) => {}
            _ => return false,
        }
    }
    if let Some(names_value) = value.member("names") {
        match names_value {
            GateProfileJson::Array(items) => {
                for item in items {
                    match item {
                        GateProfileJson::String(_text) => {}
                        _ => return false,
                    }
                }
            }
            _ => return false,
        }
    }
    for field in ["includes", "excludes"] {
        if let Some(narrowing) = value.member(field)
            && !is_record(narrowing)
        {
            return false;
        }
    }
    return true;
}

/// Whether one parsed JSON value is a seccomp profile this reader accepts.
///
/// What:
///     accepts a record whose `syscalls` is absent or a list of rules;
///     its sibling requiring `syscalls` would reject a profile-shaped record with no rules.
/// Why:
///     the TypeScript accepts an absent syscalls list and refuses malformed rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProfileText(value) {
///   if (!isRecord(value)) return false;
///   const { syscalls } = value;
///   if (syscalls === undefined) return true;
///   return Array.isArray(syscalls) && syscalls.every(isProfileRule);
/// }
/// ```
pub fn is_profile_text(value: &GateProfileJson) -> bool {
    if !is_record(value) {
        return false;
    }
    match value.member("syscalls") {
        None => {
            // What: `true` means an absent rules list is a valid profile shape.
            // Why:  the TypeScript returns true when `syscalls` is undefined.
            return true;
        }
        Some(GateProfileJson::Array(items)) => {
            for item in items {
                if !is_profile_rule(item) {
                    return false;
                }
            }
            return true;
        }
        Some(_other) => {
            // What: `false` refuses a present non-list syscalls field.
            // Why:  Array.isArray(syscalls) is false for every other JSON kind.
            return false;
        }
    }
}

/// Whether one parsed JSON value is podman's security report.
///
/// What:
///     accepts a record whose optional `seccompEnabled` is a boolean
///     and optional `seccompProfilePath` is a string;
///     its sibling reading fields before checking would accept wrong types.
/// Why:
///     The gate reads those two fields from podman's JSON output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReportedSecurity(value) {
///   if (!isRecord(value)) return false;
///   const { seccompEnabled, seccompProfilePath } = value;
///   if (seccompEnabled !== undefined && typeof seccompEnabled !== 'boolean') return false;
///   return seccompProfilePath === undefined || typeof seccompProfilePath === 'string';
/// }
/// ```
pub fn is_reported_security(value: &GateProfileJson) -> bool {
    if !is_record(value) {
        return false;
    }
    if let Some(enabled_value) = value.member("seccompEnabled") {
        match enabled_value {
            GateProfileJson::Bool(_flag) => {}
            _ => return false,
        }
    }
    if let Some(path_value) = value.member("seccompProfilePath") {
        match path_value {
            GateProfileJson::String(_path) => {}
            _ => return false,
        }
    }
    return true;
}

/// Whether a rule names the `mount` call that marks the mount family.
///
/// What:
///     reads the rule's optional `names` list and checks for `mount`;
///     its sibling checking only the action would accept any allow rule.
/// Why:
///     A containers-common profile marks its mount family with one rule naming mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesTheMountCall({ rule }) {
///   const held = rule.names ?? [];
///   return held.includes('mount');
/// }
/// ```
pub(crate) fn names_the_mount_call(rule: &GateProfileJson) -> bool {
    match rule.member("names") {
        Some(GateProfileJson::Array(items)) => {
            for item in items {
                if let GateProfileJson::String(name) = item
                    && name.as_str() == "mount"
                {
                    return true;
                }
            }
            return false;
        }
        _ => return false,
    }
}

/// Whether a rule applies unconditionally rather than only with capabilities.
///
/// What:
///     requires both `includes` and `excludes` to have no keys when present;
///     its sibling ignoring a non-empty narrowing would add calls to a narrower rule.
/// Why:
///     A gate container does not hold the capability a narrowed rule names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unconditionalRule({ rule }) {
///   const required = Object.keys(rule.includes ?? {});
///   const skipped = Object.keys(rule.excludes ?? {});
///   return required.length === 0 && skipped.length === 0;
/// }
/// ```
pub(crate) fn unconditional_rule(rule: &GateProfileJson) -> bool {
    for field in ["includes", "excludes"] {
        if let Some(narrowing) = rule.member(field)
            && narrowing.object_key_count() != 0
        {
            return false;
        }
    }
    return true;
}
