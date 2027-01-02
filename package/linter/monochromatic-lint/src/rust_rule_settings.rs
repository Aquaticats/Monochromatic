//! What:
//!  Typed execution settings for the shipped Rust rules.
//! Why:
//!  File matching yields validated JSONC,
//!  but rule dispatch should not reinterpret loose option objects repeatedly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RustRuleSettings = { maxLines?: { severity: Severity; max: number }; rustdoc?: Severity; explicit?: Severity; sidecars?: Severity };
//! ```

/// Import existing schema readers and validation instead of adding another configuration grammar.
use crate::config_data::{
    key_text,
    text,
    validate_data,
};
/// Import the configuration error type returned when a Rust rule setting is invalid.
use crate::config_error::ConfigError;
/// Import the validators that read the line limit and the rule table from configuration.
use crate::configuration_rules::{
    connection_allow,
    line_limit,
    validate_rules,
};
/// Import the diagnostic severity,
///  which intentionally has no Off variant.
use crate::diagnostic::Severity;
/// Import the exact JSONC representation.
use monochromatic_jsonc_edit::JsoncValue;

/// Default line limit of `rust/max-lines`:
///  a selected rule without an explicit `max` reports files over this many code lines.
pub const DEFAULT_MAX_LINES: usize = 300;

/// A selected line-budget rule's complete execution parameters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LineBudget {
    /// Severity selected by matching configuration blocks.
    pub severity: Severity,
    /// Exact nonnegative code-line limit.
    pub max: usize,
}

/// One file or package allowed to take connections by itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectionAllow {
    /// The file or package path relative to the configuration's base folder.
    pub path: String,
    /// Why the shared connection library does not fit this server yet.
    pub reason: String,
}

/// A selected connection rule's severity and allowed listeners.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectionRule {
    /// Severity selected by matching configuration blocks.
    pub severity: Severity,
    /// The files and packages that may listen by themselves today.
    pub allow: Vec<ConnectionAllow>,
}

/// A selected layout rule's complete execution parameters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LayoutRule {
    /// Severity selected by matching configuration blocks.
    pub severity: Severity,
    /// The file the rule's `allow` option names,
    ///  as written in configuration,
    ///  resolved against that configuration's base folder:
    ///  the working directory for `--config`,
    ///  and the file's own folder for a discovered configuration,
    ///  or nothing when the rule tolerates no finding.
    pub allow: Option<String>,
}

/// A selected closure-lint rule's complete execution parameters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosureLint {
    /// Severity selected by matching configuration blocks.
    pub severity: Severity,
    /// The Dylint library directory as written in configuration,
    ///  resolved against that configuration's base folder:
    ///  the working directory for `--config`,
    ///  and the file's own folder for a discovered configuration.
    pub library: String,
}

/// Immutable rule selection;
///  absence and explicit off both leave the rule disabled.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RustRuleSettings {
    /// Optional code-line budget.
    pub max_lines: Option<LineBudget>,
    /// Documentation requirement,
    ///  including private declarations.
    pub rustdoc: Option<Severity>,
    /// Full semantic annotation policy,
    ///  which requires a workspace context.
    pub explicit_types: Option<Severity>,
    /// Require unit tests to live in sidecar files.
    pub tests_in_sidecars: Option<Severity>,
    /// Require listening to go through the shared connection library.
    pub only_the_library_takes_connections: Option<ConnectionRule>,
    /// Type-aware closure check that runs the Dylint library once per owning Cargo package.
    pub avoidable_closure: Option<ClosureLint>,
    /// Require every source folder to link,
    ///  in its `uses/` folder,
    ///  to exactly the folders its code uses.
    pub folder_uses_links: Option<LayoutRule>,
    /// Require the files of one folder to use each other in no loop,
    ///  and to be listed in the folder's top doc in an order where each file uses only files listed before it.
    pub file_order_in_folder: Option<LayoutRule>,
}

/// The options of one rule after merging:
///  a severity (`None` for off),
///  the line limit,
///  the Dylint library path,
///  the layout rules' allow-list file,
///  and the connection rule's allowed paths and reasons.
type Options = (
    Option<Severity>,
    usize,
    Option<String>,
    Option<String>,
    Vec<ConnectionAllow>,
);

/// Read a selected severity,
///  line limit and library path after ordinary schema validation.
fn options(
    setting: &JsoncValue,
    id: &str,
) -> Result<Options, ConfigError> {
    let mut selected: Option<Option<Severity>> = None;
    let mut max: usize = DEFAULT_MAX_LINES;
    let mut library: Option<String> = None;
    let mut allow: Option<String> = None;
    let mut connection_allow_entries: Vec<ConnectionAllow> = Vec::<ConnectionAllow>::new();
    for entry in setting
        .entries()
        .expect("rule settings validated as a record")
    {
        let key: String = key_text(&entry.key.name)?;
        if key == "severity" {
            let value: String = text(&entry.value, "severity")?;
            selected = Some(match value.as_str() {
                "off" => None,
                "warn" => Some(Severity::Warn),
                "error" => Some(Severity::Error),
                _ => {
                    return Err(ConfigError::new(
                        "Rule severity must be off, warn, or error.",
                    ));
                }
            });
        } else if key == "max" {
            max = line_limit(&entry.value)?;
        } else if key == "library" {
            library = Some(text(&entry.value, "library")?);
        } else if key == "allow" {
            if id == "rust/only-the-library-takes-connections" {
                for (path, reason) in connection_allow(&entry.value)? {
                    connection_allow_entries.push(ConnectionAllow {
                        path,
                        reason,
                    });
                }
            } else {
                allow = Some(text(&entry.value, "allow")?);
            }
        }
    }
    let Some(severity): Option<Option<Severity>> = selected else {
        return Err(ConfigError::new(
            "A selected rule requires severity off, warn, or error before execution.",
        ));
    };
    return Ok((severity, max, library, allow, connection_allow_entries));
}

/// Build one layout rule from its options,
///  or nothing when its severity is off.
fn layout_rule(
    selected: Option<Severity>,
    allow: Option<String>,
) -> Option<LayoutRule> {
    let severity: Severity = selected?;
    return Some(LayoutRule {
        severity,
        allow,
    });
}

/// Convert merged rules without enabling unselected Rust checks or ignoring misspelled settings.
pub fn rust_rule_settings(rules: &JsoncValue) -> Result<RustRuleSettings, ConfigError> {
    validate_data(rules)?;
    validate_rules(rules)?;
    let mut result: RustRuleSettings = RustRuleSettings::default();
    for entry in rules.entries().expect("rule record validated") {
        let id: String = key_text(&entry.key.name)?;
        if !id.starts_with("rust/") {
            continue;
        }
        let (severity, max, library, allow, connection_allow_entries): Options =
            options(&entry.value, id.as_str())?;
        match id.as_str() {
            "rust/max-lines" => {
                if let Some(value) = severity {
                    result.max_lines = Some(LineBudget {
                        severity: value,
                        max,
                    });
                }
            }
            "rust/require-rustdoc" => result.rustdoc = severity,
            "rust/require-explicit-types" => result.explicit_types = severity,
            "rust/tests-in-sidecars" => result.tests_in_sidecars = severity,
            "rust/folder-uses-links" => result.folder_uses_links = layout_rule(severity, allow),
            "rust/file-order-in-folder" => {
                result.file_order_in_folder = layout_rule(severity, allow)
            }
            "rust/only-the-library-takes-connections" => {
                if let Some(value) = severity {
                    result.only_the_library_takes_connections = Some(ConnectionRule {
                        severity: value,
                        allow: connection_allow_entries,
                    });
                }
            }
            "rust/avoidable-closure" => {
                if let Some(value) = severity {
                    let Some(path) = library else {
                        return Err(ConfigError::new(
                            "Rule rust/avoidable-closure needs the option library, the directory of the Dylint library, in a matching configuration block.",
                        ));
                    };
                    result.avoidable_closure = Some(ClosureLint {
                        severity: value,
                        library: path,
                    });
                }
            }
            _ => {
                return Err(ConfigError::new(
                    format!("Rust rule {id} has no execution adapter.").as_str(),
                ));
            }
        }
    }
    return Ok(result);
}

/// Keep configuration execution controls outside release code.
#[cfg(test)]
#[path = "rust_rule_settings_tests.rs"]
mod tests;
