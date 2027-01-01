//! What:
//!  Normalization of roots,
//!  runtime directories and process numbers for fixture comparison.
//! Why:
//!  The captured lifecycle fixture uses `<root>`,
//!  `<runtime>` and `<pidN>` placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalize(text) replacing runtime, root and pids
//! ```

/// Import JSON value and object-map types.
/// What:
///     `Value` is a dynamic JSON tree and `Map` its object form (siblings typed structs and raw text).
/// Why:
///     Helper events are normalized recursively before comparison with the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import borrowed path views.
/// What:
///     `Path` names one fixture root or runtime directory (siblings `PathBuf` owned and `String` UTF-8).
/// Why:
///     The normalizer borrows the paths only to copy their text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(root, runtime)
/// ```
use std::path::Path;

/// What:
///  A stateful replacement of temporary paths and first-seen process numbers.
/// Why:
///  Each launched process gets the next `<pidN>` token in the order the test launches them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = new Map(); function tokenFor(pid) { ... }
/// ```
pub struct Normalizer {
    /// The scenario root text replaced by `<root>`.
    root: String,
    /// The runtime directory text replaced by `<runtime>`.
    runtime: String,
    /// Process numbers and their placeholder tokens in first-seen order.
    pids: Vec<(u32, String)>,
}

/// Methods that register process tokens and normalize text or JSON values.
impl Normalizer {
    /// What:
    ///  Create a normalizer for one fixture root and its runtime directory.
    /// Why:
    ///  The runtime path must be replaced before the root because both are absolute paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { root: String(root), runtime: String(runtime), pids: new Map() };
    /// ```
    pub fn new(
        root: &Path,
        runtime: &Path,
    ) -> Self {
        return Self {
            root: root.to_string_lossy().into_owned(),
            runtime: runtime.to_string_lossy().into_owned(),
            pids: Vec::new(),
        };
    }

    /// What:
    ///  Return the placeholder token of one process number,
    ///  registering it on first sight.
    /// Why:
    ///  The captured fixture numbers launches `<pid1>`,
    ///  `<pid2>` and so on in launch order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function tokenFor(pid) { if (!pids.has(pid)) pids.set(pid, `<pid${pids.size + 1}>`); return pids.get(pid); }
    /// ```
    pub fn token_for(
        &mut self,
        pid: u32,
    ) -> String {
        if let Some((_, token)) = self.pids.iter().find(|entry| return entry.0 == pid) {
            return token.clone();
        }
        let token: String = format!("<pid{}>", self.pids.len() + 1);
        self.pids.push((pid, token.clone()));
        return token;
    }

    /// What:
    ///  The token already registered for one process number.
    /// Why:
    ///  JSON event `pid` fields are numeric in the helper record and strings in the fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pids.get(pid)
    /// ```
    fn token_of(
        &self,
        pid: u32,
    ) -> Option<String> {
        return self
            .pids
            .iter()
            .find(|entry| return entry.0 == pid)
            .map(|entry| return entry.1.clone());
    }

    /// What:
    ///  Replace temporary paths and process numbers in one text value.
    /// Why:
    ///  Logs and error messages embed both paths and numeric process numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.replaceAll(runtime, '<runtime>').replaceAll(root, '<root>').replaceAll(pid, token);
    /// ```
    pub fn normalize_text(
        &self,
        text: &str,
    ) -> String {
        let mut normalized: String = text.replace(self.runtime.as_str(), "<runtime>");
        normalized = normalized.replace(self.root.as_str(), "<root>");
        for (pid, token) in &self.pids {
            let marker: String = format!("--- service process {pid} ---");
            let replacement: String = format!("--- service process {token} ---");
            normalized = normalized.replace(marker.as_str(), replacement.as_str());
        }
        return normalized;
    }

    /// What:
    ///  Recursively normalize one JSON value.
    /// Why:
    ///  Helper events hold paths and process IDs at several nesting levels,
    ///  including array pairs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function normalizeValue(value) { if (string) ...; if (array) ...; if (object) ...; return value; }
    /// ```
    pub fn normalize_value(
        &self,
        value: &Value,
    ) -> Value {
        return match value {
            Value::String(text) => Value::String(self.normalize_text(text.as_str())),
            Value::Array(items) => {
                let normalized: Vec<Value> = items
                    .iter()
                    .map(|item| {
                        return self.normalize_value(item);
                    })
                    .collect();
                Value::Array(normalized)
            }
            Value::Object(entries) => {
                let mut normalized: Map<String, Value> = Map::new();
                for (key, field) in entries {
                    if key.as_str() == "pid"
                        && let Some(pid_value) = field.as_u64()
                        && let Ok(pid) = u32::try_from(pid_value)
                        && let Some(token) = self.token_of(pid)
                    {
                        normalized.insert(key.clone(), Value::String(token));
                        continue;
                    }
                    normalized.insert(key.clone(), self.normalize_value(field));
                }
                Value::Object(normalized)
            }
            other => other.clone(),
        };
    }

    /// What:
    ///  Normalize every recorded helper event in order.
    /// Why:
    ///  Fixture event arrays compare all launches so far with root,
    ///  runtime and pid placeholders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.map(normalizeValue)
    /// ```
    pub fn normalize_events(
        &self,
        events: &[Value],
    ) -> Vec<Value> {
        return events
            .iter()
            .map(|event| {
                return self.normalize_value(event);
            })
            .collect();
    }
}
