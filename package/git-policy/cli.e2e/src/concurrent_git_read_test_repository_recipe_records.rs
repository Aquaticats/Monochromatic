//! What:
//!  The records a captured repository recipe is read into.
//! Why:
//!  What a recipe may say is read on its own,
//!  apart from the Git commands that carry it out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RepositoryRecipe = { defaultBranch: string; operations: RecipeOperation[] };
//! ```

/// Import the derive that reads a record from JSON.
///
/// What:
///     `Deserialize` derives the JSON reader of a type;
///     its sibling `Serialize` writes JSON.
/// Why:
///     the recipe is committed as JSON data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recipe: unknown = JSON.parse(text);
/// ```
use serde::Deserialize;

/// What:
///  One captured recipe operation with its exact message or file bytes.
/// Why:
///  The fixture records plain data so no shell command text is interpreted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeOperation = { kind: 'config' | 'write' | ... }
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(super) enum RecipeOperation {
    /// Set one Git configuration key.
    Config {
        /// Configuration key.
        key: String,
        /// Configuration value.
        value: String,
    },
    /// Write one worktree file with a mode and exact bytes.
    Write {
        /// Repository-relative path.
        path: String,
        /// Exact file bytes.
        bytes: Vec<u8>,
        /// Git file mode text.
        mode: String,
    },
    /// Remove one worktree file.
    Delete {
        /// Repository-relative path.
        path: String,
    },
    /// Commit all changes with a named identity and exact message.
    Commit {
        /// Symbolic commit name used in fixtures.
        name: String,
        /// Exact commit message.
        message: String,
        /// Whether an empty commit is allowed.
        #[serde(rename = "allowEmpty")]
        allow_empty: bool,
    },
    /// Create one local branch at the current commit.
    Branch {
        /// Branch name.
        name: String,
    },
    /// Check out one local branch.
    Checkout {
        /// Branch name.
        branch: String,
    },
    /// Create a no-fast-forward merge commit of a branch.
    Merge {
        /// Symbolic commit name used in fixtures.
        name: String,
        /// Branch merged into the current branch.
        branch: String,
        /// Exact merge commit message.
        message: String,
    },
    /// Create a local bare repository holding all branches.
    BareRemote {
        /// Repository-relative bare repository path.
        path: String,
    },
}

/// What:
///  The captured repository recipe.
/// Why:
///  The test helper rebuilds the exact history shape the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryRecipe = { defaultBranch: string; operations: RecipeOperation[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RepositoryRecipe {
    /// Initial branch name.
    pub(super) default_branch: String,
    /// Ordered repository operations.
    pub(super) operations: Vec<RecipeOperation>,
}
