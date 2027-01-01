//! What:
//!  The building blocks rules are made of:
//! value expressions,
//! license requirements,
//! TOML edits and blocks.
//! Why:
//!  They derive `JsonSchema` like the rule types,
//! and keeping them apart holds each file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ValueExpr = string | boolean | number | ValueExpr[] | { file: ValueExpr } | { var: string } | { concat: ValueExpr[] };
//! ```

// The `JsonSchema` derive expands to `Result::unwrap` calls inside its generated `json_schema` function, which
// the repository's `clippy.toml` disallows. Evidence and the failed configuration attempts:
// doc/troubleshooting/schemars-derive-trips-disallowed-methods.md.
#![expect(
    clippy::disallowed_methods,
    reason = "the schemars JsonSchema derive expands to Result::unwrap"
)]

/// Imports `JsonSchema` from `schemars`.
use schemars::JsonSchema;
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// What:
///  A value the config can compute:
/// a literal,
/// a list,
/// or a tagged object (`file`,
/// `var`,
/// `concat`).
/// Why:
///  Fixed tagged objects replace a string expression language,
/// so every input path is visible without running anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ValueExpr = string | boolean | number | ValueExpr[] | { file: ValueExpr } | { var: string } | { concat: ValueExpr[] };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    untagged,
    deny_unknown_fields,
    description = "A literal, a list, or a tagged object: file, var or concat."
)]
pub enum ValueExpr {
    /// Literal text.
    Text(
        /// The wrapped value.
        String,
    ),
    /// Literal boolean.
    Bool(
        /// The wrapped value.
        bool,
    ),
    /// Literal integer.
    Integer(
        /// The wrapped value.
        i64,
    ),
    /// List of values,
    /// used by array-valued Cargo keys.
    List(
        /// The wrapped value.
        Vec<ValueExpr>,
    ),
    /// The text of a file,
    /// read through the virtual view so earlier rules' planned output is visible.
    File {
        /// Repo-relative path of the file to read.
        file: Box<ValueExpr>,
    },
    /// A variable a fan-out rule binds,
    /// such as `dir` (the crate directory) or `manifest`.
    Var {
        /// Variable name.
        var: String,
    },
    /// The text of every part joined end to end.
    Concat {
        /// Parts in order;
        /// each must evaluate to text.
        concat: Vec<ValueExpr>,
    },
}

/// What:
///  One license-text requirement:
/// a manifest license expression with `operand` among its SPDX ids,
/// or the legacy `contains` substring,
/// needs these texts.
/// Why:
///  LGPL-3.0-or-later needs the GPL text as well,
/// so one requirement can name several ids.
///  `contains` stays accepted for the configuration already on `main`,
/// while `operand` matches one whole SPDX id and never a substring;
/// exactly one of the two is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LicenseRequirement = { contains?: string; operand?: string; texts: string[] };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    deny_unknown_fields,
    description = "License texts a manifest license expression needs; name exactly one of contains or operand."
)]
pub struct LicenseRequirement {
    /// Legacy substring of the manifest's license expression;
    /// absent when `operand` is set.
    pub contains: Option<String>,
    /// One SPDX license id the expression names,
    /// matched whole and never as a substring;
    /// absent when `contains` is set.
    pub operand: Option<String>,
    /// Text ids the package then needs.
    pub texts: Vec<String>,
}

/// What:
///  One license text each package carries itself:
/// the path inside the package,
/// the template it is rendered from,
/// and each package's own copyright line.
/// Why:
///  An MIT text names the upstream author of the crate a package forked,
/// so the copyright line is chosen per package while the license prose stays one template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageText = { path: string; template: string; copyrights: Record<string, string> };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    deny_unknown_fields,
    description = "A per-package license text: its path in each package, its template, and each package's copyright line."
)]
pub struct PackageText {
    /// Path of the text inside each package directory.
    pub path: String,
    /// Repo-relative path of the template whose `{{copyright}}` placeholder is replaced.
    pub template: String,
    /// Repo-relative package directory to that package's copyright line.
    pub copyrights: BTreeMap<String, String>,
}

/// What:
///  One guarded key assignment inside a manifest.
/// Why:
///  The `toml-keys` and `json-keys` kinds own a key only where the manifest already has its table or key,
/// so a package that opts out stays untouched,
/// and both kinds share the assignment shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyEdit = { guard: string[]; path: string[]; value: ValueExpr };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    deny_unknown_fields,
    description = "A key assignment applied only where the guard key path exists."
)]
pub struct KeyEdit {
    /// Key path that must exist before the edit applies;
    /// empty means always.
    pub guard: Vec<String>,
    /// Key path to set;
    /// must name at least one key.
    #[schemars(length(min = 1))]
    pub path: Vec<String>,
    /// New value;
    /// text,
    /// boolean,
    /// integer,
    /// or a list of those.
    pub value: ValueExpr,
}

/// What:
///  A TOML block appended to a manifest when a key path is absent.
/// Why:
///  Whole tables such as `[lints.clippy]` are added once and then owned by the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TomlBlock = { absentPath: string[]; text: ValueExpr };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    deny_unknown_fields,
    rename_all = "camelCase",
    description = "A TOML block appended when a key path is absent."
)]
pub struct TomlBlock {
    /// Key path whose absence triggers the append.
    pub absent_path: Vec<String>,
    /// Text appended after a blank line;
    /// usually a `{"file": ...}` value.
    pub text: ValueExpr,
}

/// What:
///  A second language server entry the Harper policy adds,
/// scoped to named files.
/// Why:
///  AGENTS.md and CLAUDE.md need different linters than other Markdown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HarperScopedServer = { id: string; name: string; fileNames: string[]; languageId: string; disabledLinters: string[] };
/// ```
#[derive(Clone, Debug, JsonSchema, PartialEq)]
#[schemars(
    deny_unknown_fields,
    rename_all = "camelCase",
    description = "A language server scoped to named files."
)]
pub struct HarperScopedServer {
    /// Server id in the IDE settings.
    pub id: String,
    /// Display name.
    pub name: String,
    /// File names the server is scoped to.
    pub file_names: Vec<String>,
    /// Language id the server handles.
    pub language_id: String,
    /// Linters the server disables.
    pub disabled_linters: Vec<String>,
}
