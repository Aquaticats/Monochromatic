//! What:
//!  The typed records the gate syscall profile readers and writers exchange.
//! Why:
//!  Each refusal branch,
//!  profile,
//!  rule and container answer has one record shape
//!  so callers cannot mix the two lists or the two optional fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type ReportedSecurity = { seccompEnabled?: boolean; seccompProfilePath?: string };
//! // type DerivedSeccompProfile = { text: string; added: readonly string[] };
//! ```

/// Import the ordered JSON value a profile is parsed into.
///
/// What:
///     `GateProfileJson` keeps object key insertion order and numbers as JavaScript numbers.
///     Its sibling `serde_json::Value` sorts keys and cannot round-trip a host profile's bytes.
/// Why:
///     a derived profile is serialized back with its host keys in their original order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the pretty tab serializer for profile text and rule text.
///
/// What:
///     `pretty_json_tabs` renders a value the way `JSON.stringify(value, undefined, '\t')` does.
///     Its sibling `serde_json::to_string_pretty` uses two spaces and sorted keys.
/// Why:
///     the derived profile artifact and the captured rule text use tab indentation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, undefined, '\t') + '\n'
/// ```
use crate::gate_profile_ordered_json_writing::pretty_json_tabs;

/// One parsed seccomp profile,
/// holding its ordered JSON value.
///
/// What:
///     `ProfileText` wraps the value `parsedProfile` accepted.
///     Its sibling an unwrapped `GateProfileJson` would let any value reach the rule editor.
/// Why:
///     only a shape-checked profile reaches rule selection and name replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileText = { readonly syscalls?: readonly ProfileRule[] };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileText {
    /// What:
    ///     `value` is the ordered JSON object parsed from the profile file,
    ///     private to this crate so callers enter through `parsed_profile`.
    ///     Its sibling `pub` would expose unchecked construction.
    /// Why:
    ///     the rule editor clones and updates this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parsed: ProfileText = JSON.parse(profileText);
    /// ```
    pub(crate) value: GateProfileJson,
}

/// Methods on one parsed profile.
impl ProfileText {
    /// Return the profile's ordered JSON value.
    ///
    /// What:
    ///     `&GateProfileJson` borrows the stored value;
    ///     cloning it would allocate for every read.
    /// Why:
    ///     rule lookup and tests inspect fields without taking ownership.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parsed
    /// ```
    pub fn value(&self) -> &GateProfileJson {
        return &self.value;
    }

    /// Serialize the profile with tab indentation and a trailing newline.
    ///
    /// What:
    ///     returns the exact text the derived profile artifact uses.
    /// Why:
    ///     fixture cases and the derivation compare profile text bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${JSON.stringify(parsed, undefined, '\t')}\n`
    /// ```
    pub fn json_text(&self) -> String {
        // What: `pretty_json_tabs` renders the value without a newline.
        // Why:  the TypeScript artifact template appends one.
        let mut text: String = pretty_json_tabs(&self.value);
        // What: `push` appends the trailing newline in place.
        // Why:  the derived artifact ends with one.
        text.push('\n');
        return text;
    }
}

/// One rule of a seccomp profile,
/// and where it stood in the profile's list.
///
/// What:
///     `ProfileRule` holds the rule's ordered JSON value and its index in `syscalls`.
///     Its sibling a bare copy would not tell the editor which rule to replace.
/// Why:
///     the profile can hold several rules,
///     and only the selected unconditional mount rule changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileRule = { readonly action?: string; readonly names?: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileRule {
    /// What:
    ///     `index` names the rule's position in the profile's `syscalls` array.
    ///     `usize` matches slice indexes;
    ///     its sibling `u32` would need casts at array access.
    /// Why:
    ///     `addedToRule` replaces the reference-equal rule the lookup returned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const index = rules.indexOf(rule);
    /// ```
    pub(crate) index: usize,
    /// What:
    ///     `value` is the rule's ordered JSON object.
    ///     Its sibling a typed field struct would drop unknown rules' fields.
    /// Why:
    ///     the editor keeps every field of the rule and every other rule as parsed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const rule: ProfileRule = parsed.syscalls[index];
    /// ```
    pub(crate) value: GateProfileJson,
}

/// Methods on one selected profile rule.
impl ProfileRule {
    /// Return the rule's call names.
    ///
    /// What:
    ///     reads the rule's `names` array as owned strings;
    ///     its sibling `&[String]` cannot outlive the match that extracts it.
    /// Why:
    ///     the derivation checks which sweep calls the rule already names and sorts its list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = rule.names ?? [];
    /// ```
    pub fn names(&self) -> Vec<String> {
        // What: `Vec::new` starts an empty owned list for the rule's string names.
        // Why:  an absent or non-list names field behaves as an empty list.
        let mut names: Vec<String> = Vec::new();
        if let Some(GateProfileJson::Array(items)) = self.value.member("names") {
            for item in items {
                if let GateProfileJson::String(name) = item {
                    // What: `clone` duplicates the borrowed string into an owned element.
                    // Why:  the returned list outlives this borrow.
                    names.push(name.clone());
                }
            }
        }
        return names;
    }

    /// Serialize the rule with tab indentation and a trailing newline.
    ///
    /// What:
    ///     returns the exact text the fixture cases record for a selected rule.
    /// Why:
    ///     tests compare the rule lookup answer bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${JSON.stringify(rule, undefined, '\t')}\n`
    /// ```
    pub fn json_text(&self) -> String {
        // What: `pretty_json_tabs` renders the rule without a newline.
        // Why:  the fixture text adds the trailing newline.
        let mut text: String = pretty_json_tabs(&self.value);
        // What: `push` appends the trailing newline in place.
        // Why:  captured rule text ends with one.
        text.push('\n');
        return text;
    }
}

/// What reading a piece of JSON answered.
///
/// What:
///     `ParsedJson` is `Read` with the ordered value or `Unread` with the parser's message.
///     Its sibling a record with optional fields would let callers read a value with no parse.
/// Why:
///     each caller refuses in its own words when the text is not JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedJson = { kind: 'read'; value?: unknown } | { kind: 'unread'; said?: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum ParsedJson {
    /// The text parsed as a JSON value.
    Read(
        /// The ordered JSON value the text parsed into.
        GateProfileJson,
    ),
    /// The text did not parse,
    /// with what the parser said.
    Unread(
        /// The parser's own message saying why the text is not JSON.
        String,
    ),
}

/// What podman reports about the seccomp filter it applies.
///
/// What:
///     `ReportedSecurity` holds the enabled flag and the profile path each when present.
///     Its siblings `Option<String>` fields keep an absent field apart from an empty string.
/// Why:
///     the container profile writer treats absent or false as no filter and reads the path only when enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedSecurity = { readonly seccompEnabled?: boolean; readonly seccompProfilePath?: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedSecurity {
    /// Whether podman reported a seccomp filter;
    /// absent when the report omits it.
    pub seccomp_enabled: Option<bool>,
    /// The profile file podman reported;
    /// absent when the report omits it.
    pub seccomp_profile_path: Option<String>,
}

/// A seccomp profile with the sweep's calls added to the mount family's rule.
///
/// What:
///     `DerivedSeccompProfile` holds the profile text and the calls that had to be added.
///     Its sibling a tuple would hide which element is the text.
/// Why:
///     the caller writes the text and prints the calls it added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DerivedSeccompProfile = { readonly text: string; readonly added: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSeccompProfile {
    /// The profile text ready to be written for podman.
    pub text: String,
    /// The calls this derivation added,
    /// in the sweep's call order.
    pub added: Vec<String>,
}

/// The seccomp profile the gate's containers are given,
/// and how they are told about it.
///
/// What:
///     `GateSyscallProfile` holds the `podman run` argument array and the printed lines.
///     Its sibling a tuple would hide which list is arguments.
/// Why:
///     the gate runner spreads the arguments and prints each line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateSyscallProfile = { readonly arguments: readonly string[]; readonly lines: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateSyscallProfile {
    /// The complete `podman run` arguments that pass the profile and state the allowance.
    pub arguments: Vec<String>,
    /// The lines the gate prints,
    /// one per fact a person reads in the log.
    pub lines: Vec<String>,
}
