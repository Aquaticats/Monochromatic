//! What:
//! Which of the two scopes a command works in,
//! the repository scope or the machine-global scope.
//! Why:
//! The two scopes choose different folders,
//! and the word a scope prints in a unit name is read from its kind alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ScopeKind = 'repo' | 'global';
//! ```

/// Which of the two scopes a command works in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeKind {
    /// This repository's worktree:
    /// `chromapm.plan.jsonc` and `chromapm.lock.json` at the root.
    Repo,
    /// The machine:
    /// the same two files in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain`.
    Global,
}

/// The methods of `ScopeKind`.
impl ScopeKind {
    /// What:
    /// `pub fn store_word(self) -> &'static str` answers the word this scope's store takes in a name a person reads:
    /// `repo` for a checkout's store and `global` for the machine-wide one.
    /// Why:
    /// One pair of cleanup units belongs to each store,
    /// and a unit's name carries its store's word so that one store's pair stands beside the other's rather than
    /// replacing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeWord(): 'repo' | 'global' { return this === 'repo' ? 'repo' : 'global' }
    /// ```
    pub fn store_word(self) -> &'static str {
        // What: `match self { ... }` picks the word of the one kind this scope is,
        //  and `&'static str` is a text literal inside the binary;
        //  its owning sibling `String` would allocate for a word that never changes.
        // Why: every name and every sentence about a store's pair asks this one place, so the two words cannot drift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this === 'repo') return 'repo'
        // return 'global'
        // ```
        return match self {
            // What: a checkout's store, `<data home>/monochromatic-dev/toolchain`.
            // Why: it is the scope every command started inside a worktree works in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'repo': return 'repo'
            // ```
            ScopeKind::Repo => "repo",
            // What: the machine-wide store, `<data home>/monochromatic-dev/toolchain-global`.
            // Why: it is the scope `--global` names, and `global` is the word that option and the printed commands
            //  already carry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'global': return 'global'
            // ```
            ScopeKind::Global => "global",
        };
    }
}
