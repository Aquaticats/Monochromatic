//! The watch list:
//! what it holds and how it is spelled on disk.

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::model::{ Action, Direction, Profiles, };` imports `Action`,
///     `Direction`,
///     `Profiles` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Profiles` for its job:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Profiles } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Profiles,
};

/// Bumped whenever the on-disk shape changes incompatibly.
/// Loading refuses an unknown version rather than guessing,
/// so a newer wfwc's config is never silently reinterpreted — and mangled — by an older one.
pub const CONFIG_VERSION: u32 = 1;

/// One watched directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// Stable short id,
    /// generated once at creation.
    /// Rules created for this watch carry it in their description,
    /// which is how the reconciler knows which
    /// rules to remove when the watch is deleted — no separate index to go stale.
    pub id: String,

    /// Absolute,
    /// plain (never `\\?\`-prefixed) path to the watched directory.
    pub root: String,

    /// What:
    ///     `label: value` holds label as a `value` value.
    /// Why:
    ///     It records label for `Watch`;
    ///     `value` is used because it carries the `value` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    /// Which directions to create rules for.
    /// Both is two rules per executable.
    pub directions: Vec<Direction>,
    /// What:
    ///     `action: Action` holds action as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records action for `Watch`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub action: Action,
    /// What:
    ///     `profiles: Profiles` holds profiles as a `Profiles` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records profiles for `Watch`;
    ///     `Profiles` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Profiles
    /// ```
    pub profiles: Profiles,

    /// A switched-off folder rule keeps its settings and covers nothing.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Cover subdirectories.
    /// Defaults to true — a flat application directory is the exception,
    /// not the rule.
    #[serde(default = "default_true")]
    pub recursive: bool,

    /// Maximum depth below the root,
    /// if limited.
    /// `None` means unlimited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,

    /// Glob patterns,
    /// matched against the path **relative to `root`**,
    /// using forward slashes.
    /// Excluding here hands ownership back to any enclosing watch — see `own.rs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,

    /// Extensions that count as executable,
    /// lowercase and dot-prefixed.
    #[serde(default = "default_ext")]
    pub ext: Vec<String>,
}

/// What:
///     `fn default_true() -> bool` computes `default true` as part of this file.
/// Why:
///     This file needs `default_true` to default true as part of its job:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function default_true(): boolean;
/// ```
fn default_true() -> bool {
    return true;
}

/// `.exe` only by default.
///
/// `.dll` is deliberately absent and should stay that way:
/// a DLL does not open sockets on its own behalf,
/// so a firewall rule naming one matches nothing.
/// `.com`,
/// `.scr`,
/// and `.cpl` are opt-in via `--ext` because they are rare enough
/// that including them by default would mostly add noise.
fn default_ext() -> Vec<String> {
    return vec![".exe".to_string()];
}

/// What:
///     `impl Watch` adds the inherent methods and constants of `Watch`.
/// Why:
///     It gives `Watch` the operations it needs for its job in this file:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Watch`
/// ```
impl Watch {
    /// Display name for messages:
    /// the label if there is one,
    /// else the root.
    pub fn display(&self) -> &str {
        return self.label.as_deref().unwrap_or(&self.root);
    }

    /// Does this watch consider `ext` (lowercase,
    /// dot-prefixed) executable?
    pub fn wants_ext(
        &self,
        ext: &str,
    ) -> bool {
        return self.ext.iter().any(|e| return e == ext);
    }
}

/// The whole config document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchConfig {
    /// What:
    ///     `version: u32` holds version as a fixed-width integer `u32` (its siblings include `usize` and the other signed or unsigned widths).
    /// Why:
    ///     It records version for `WatchConfig`;
    ///     `u32` is used because the value mirrors a Windows API code or counter whose width is fixed at `u32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number
    /// ```
    pub version: u32,
    /// What:
    ///     `watches: value` holds watches as a `value` value.
    /// Why:
    ///     It records watches for `WatchConfig`;
    ///     `value` is used because it carries the `value` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value
    /// ```
    #[serde(default)]
    pub watches: Vec<Watch>,
}

/// What:
///     `impl Default for WatchConfig` provides the `Default` behavior for `WatchConfig`.
/// Why:
///     It supplies the default value `WatchConfig::default()` returns when callers omit one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchConfig implements Default { /* methods */ }
/// ```
impl Default for WatchConfig {
    /// What:
    ///     `fn default() -> Self` computes `default` as part of this file.
    /// Why:
    ///     This file needs `default` to default as part of its job:
    ///     The watch list:
    ///     what it holds and how it is spelled on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): Self;
    /// ```
    fn default() -> Self {
        return Self {
            version: CONFIG_VERSION,
            watches: Vec::new(),
        };
    }
}

/// What:
///     `impl WatchConfig` adds the inherent methods and constants of `WatchConfig`.
/// Why:
///     It gives `WatchConfig` the operations it needs for its job in this file:
///     The watch list:
///     what it holds and how it is spelled on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `WatchConfig`
/// ```
impl WatchConfig {
    /// What:
    ///     `pub fn parse(text: &str) -> Result<Self>` computes `parse` as part of this file.
    /// Why:
    ///     This file needs `parse` to parse as part of its job:
    ///     The watch list:
    ///     what it holds and how it is spelled on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parse(text: str): Self;
    /// ```
    pub fn parse(text: &str) -> Result<Self> {
        let cfg: Self = serde_json::from_str(text)?;
        if cfg.version != CONFIG_VERSION {
            return Err(WfwcError::Malformed {
                what: "watch config".into(),
                detail: format!(
                    "file declares version {} but this wfwc understands version {CONFIG_VERSION}\n\
                     hint: a newer wfwc may have written it; upgrading is safer than editing",
                    cfg.version
                ),
            });
        }
        return Ok(cfg);
    }

    /// Pretty-printed,
    /// unlike the rule description blob:
    /// this file is meant to be read and occasionally hand-edited.
    pub fn serialise(&self) -> Result<String> {
        return Ok(serde_json::to_string_pretty(self)?);
    }

    /// What:
    ///     `pub fn find( &self, needle: &str, ) -> Option<&Watch>` computes `find` as part of this file.
    /// Why:
    ///     This file needs `find` to find as part of its job:
    ///     The watch list:
    ///     what it holds and how it is spelled on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function find(this, needle: str,): Watch | undefined;
    /// ```
    pub fn find(
        &self,
        needle: &str,
    ) -> Option<&Watch> {
        // Accept an id, a label, or a root path, because all three appear in
        // `wfwc rules` output and asking the user to remember which is the key
        // would be pointless friction.
        let lower = needle.to_lowercase();
        return self.watches.iter().find(|w| {
            return w.id == needle
                || w.label.as_deref() == Some(needle)
                || w.root.to_lowercase() == lower
                || w.root.to_lowercase().trim_end_matches('\\') == lower.trim_end_matches('\\');
        });
    }

    /// What:
    ///     `pub fn remove( &mut self, needle: &str, ) -> Option<Watch>` computes `remove` as part of this file.
    /// Why:
    ///     This file needs `remove` to remove as part of its job:
    ///     The watch list:
    ///     what it holds and how it is spelled on disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function remove(this, needle: str,): Watch | undefined;
    /// ```
    pub fn remove(
        &mut self,
        needle: &str,
    ) -> Option<Watch> {
        let id = self.find(needle)?.id.clone();
        let pos = self.watches.iter().position(|w| return w.id == id)?;
        return Some(self.watches.remove(pos));
    }
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `config.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
