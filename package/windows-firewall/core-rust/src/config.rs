//! The watch list:
//! what it holds and how it is spelled on disk.

use serde::{
    Deserialize,
    Serialize,
};

use crate::error::{
    Result,
    WfwcError,
};
use crate::model::{
    Action,
    Direction,
    Profiles,
};

/// Bumped whenever the on-disk shape changes incompatibly.
/// Loading refuses an
/// unknown version rather than guessing,
/// so a newer wfwc's config is never
/// silently reinterpreted — and mangled — by an older one.
pub const CONFIG_VERSION: u32 = 1;

/// One watched directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// Stable short id,
    /// generated once at creation.
    /// Rules created for this watch
    /// carry it in their description,
    /// which is how the reconciler knows which
    /// rules to remove when the watch is deleted — no separate index to go stale.
    pub id: String,

    /// Absolute,
    /// plain (never `\\?\`-prefixed) path to the watched directory.
    pub root: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    /// Which directions to create rules for.
    /// Both is two rules per executable.
    pub directions: Vec<Direction>,
    pub action: Action,
    pub profiles: Profiles,

    /// A switched-off folder rule keeps its settings and covers nothing.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Cover subdirectories.
    /// Defaults to true — a flat application directory is
    /// the exception,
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
    /// Excluding here hands ownership back to any enclosing
    /// watch — see `own.rs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,

    /// Extensions that count as executable,
    /// lowercase and dot-prefixed.
    #[serde(default = "default_ext")]
    pub ext: Vec<String>,
}

fn default_true() -> bool {
    return true;
}

/// `.exe` only by default.
///
/// `.dll` is deliberately absent and should stay that way:
/// a DLL does not open
/// sockets on its own behalf,
/// so a firewall rule naming one matches nothing.
/// `.com`,
/// `.scr`,
/// and `.cpl` are opt-in via `--ext` because they are rare enough
/// that including them by default would mostly add noise.
fn default_ext() -> Vec<String> {
    return vec![".exe".to_string()];
}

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
    pub version: u32,
    #[serde(default)]
    pub watches: Vec<Watch>,
}

impl Default for WatchConfig {
    fn default() -> Self {
        return Self {
            version: CONFIG_VERSION,
            watches: Vec::new(),
        };
    }
}

impl WatchConfig {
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
    /// this file is meant to be
    /// read and occasionally hand-edited.
    pub fn serialise(&self) -> Result<String> {
        return Ok(serde_json::to_string_pretty(self)?);
    }

    pub fn find(
        &self,
        needle: &str,
    ) -> Option<&Watch> {
        // Accept an id, a label, or a root path, because all three appear in
        // `watch list` output and asking the user to remember which is the key
        // would be pointless friction.
        let lower = needle.to_lowercase();
        return self.watches.iter().find(|w| {
            return w.id == needle
                || w.label.as_deref() == Some(needle)
                || w.root.to_lowercase() == lower
                || w.root.to_lowercase().trim_end_matches('\\') == lower.trim_end_matches('\\');
        });
    }

    pub fn remove(
        &mut self,
        needle: &str,
    ) -> Option<Watch> {
        let id = self.find(needle)?.id.clone();
        let pos = self.watches.iter().position(|w| return w.id == id)?;
        return Some(self.watches.remove(pos));
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
