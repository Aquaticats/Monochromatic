//! What:
//!  Test-only command and normalization methods for the kept-evidence Git fixture.
//! Why:
//!  Tests resolve symbolic commit tokens and normalize actual commit IDs and paths
//!  before comparing real-Git results with the committed fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture handle methods for fixtures/scenario-kept-evidence/git_cases.json
//! ```

/// Import the real-Git target and checked command helper.
/// What:
///     `GitReadTarget` names the repository and environment and
///     `checked_git` runs one recipe command through the shared watched runner.
/// Why:
///     Mutations use the same process-control path as fixture creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::GitReadTarget;

/// Import the fixture repository record.
/// What:
///     `TestRepository` owns the materialized paths,
///     commit maps and environment.
/// Why:
///     The methods extend that handle without redefining its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestRepository } from './git-fixture.ts';
/// ```
use crate::scenario_kept_evidence_git_fixture::TestRepository;

/// Import the checked Git command helper for recipe and mutation commands.
/// What:
///     `checked_git` runs one plain Git command through the shared watched runner.
/// Why:
///     Mutation commands and recipe commands share one checked route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkedGit } from './git-recipe.ts';
/// ```
use crate::scenario_kept_evidence_git_recipe::checked_git;

/// Import the JSON value type for recursive normalization.
/// What:
///     `Value` is serde's untyped JSON tree of strings,
///     arrays and objects.
/// Why:
///     Read results are JSON values whose strings need token and path replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value: unknown
/// ```
use serde_json::Value;

/// Import the borrowed path type.
/// What:
///     `Path` borrows the working directory a fixture command runs in.
/// Why:
///     Checked Git calls take a borrowed directory without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cwd: string
/// ```
use std::path::Path;

/// Methods that run fixture commands and normalize fixture values.
impl TestRepository {
    /// What:
    ///  Return the real-Git target over this repository's worktree and environment.
    /// Why:
    ///  Test mutations use the same target shape as the read helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv }
    /// ```
    pub(crate) fn git_target(&self) -> GitReadTarget {
        // What: Clone the worktree, Git path and environment into one target.
        // Why: The runner borrows one target for each command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { worktree, realGit: repository.realGit, realEnv: env };
        // ```
        return GitReadTarget {
            worktree: self.repository.worktree.clone(),
            real_git: self.repository.real_git.clone(),
            real_env: self.env.clone(),
        };
    }

    /// What:
    ///  Run one real-Git command in the fixture and expect success.
    /// Why:
    ///  Tests mutate references and read recipe facts through the same runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await realGit({ repository, args });
    /// ```
    pub(crate) async fn git_checked(
        &self,
        args: &[&str],
        cwd: &Path,
    ) -> String {
        // What: Build the target and delegate to the checked Git helper.
        // Why: Mutations run plain Git in the isolated environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await checkedGit(target, args, cwd);
        // ```
        let target: GitReadTarget = self.git_target();
        return checked_git(&target, args, cwd).await;
    }

    /// What:
    ///  Return one recipe commit's actual object ID.
    /// Why:
    ///  Cases that add a kept reference point it at a known recipe commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commits.get(name)
    /// ```
    pub(crate) fn commit_oid(
        &self,
        name: &str,
    ) -> &str {
        // What: Look up the named commit or panic when the recipe lacks it.
        // Why: A missing recipe commit is a test setup mistake.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return commits.get(name) ?? panic(name);
        // ```
        return match self.commits.get(name) {
            Some(oid) => oid.as_str(),
            None => panic!("the fixture recipe has no commit named {name}"),
        };
    }

    /// What:
    ///  Replace the fixture root and actual commit IDs with captured placeholders.
    /// Why:
    ///  Expected outputs compare with fixtures captured at another time and path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message.replaceAll(root, '<root>').replaceAll(oid, token)
    /// ```
    pub(crate) fn normalize_text(
        &self,
        text: &str,
    ) -> String {
        // What: Replace the temporary root first.
        // Why: Error messages may carry fixture paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result = text.replaceAll(root, '<root>');
        // ```
        let mut result: String = text.replace(self.root.to_string_lossy().as_ref(), "<root>");
        // What: Replace each actual commit ID with its recipe token.
        // Why: Commit IDs vary with commit time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [oid, token] of oidTokens) result = result.replaceAll(oid, token);
        // ```
        for (oid, token) in &self.oid_tokens {
            result = result.replace(oid.as_str(), token.as_str());
        }
        // What: Return the normalized text.
        // Why: Callers compare it with captured fixture strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return result;
        // ```
        return result;
    }

    /// What:
    ///  Normalize every string inside one JSON value.
    /// Why:
    ///  Read results are serialized JSON values whose strings carry commit IDs or paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function normalizeValue(value) { ... }
    /// ```
    pub(crate) fn normalize_value(
        &self,
        value: &Value,
    ) -> Value {
        // What: Handle strings, arrays and objects recursively.
        // Why: Captured results nest reference pairs and records in arrays and objects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof value === 'string') return normalizeText(value);
        // if (Array.isArray(value)) return value.map(normalizeValue);
        // if (value && typeof value === 'object') return Object.fromEntries(...);
        // return value;
        // ```
        return match value {
            Value::String(text) => Value::String(self.normalize_text(text.as_str())),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| return self.normalize_value(item))
                    .collect(),
            ),
            Value::Object(fields) => {
                let mut output = serde_json::Map::new();
                for (key, item) in fields {
                    output.insert(key.clone(), self.normalize_value(item));
                }
                Value::Object(output)
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
        };
    }

    /// What:
    ///  Replace `commit:<name>` tokens in one input string with actual commit IDs.
    /// Why:
    ///  Fixture inputs name commits symbolically before real Git reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.replace('commit:seed', commits.get('seed'))
    /// ```
    pub(crate) fn resolve_tokens(
        &self,
        text: &str,
    ) -> String {
        // What: Start from the input text and replace each recipe token.
        // Why: Inputs store symbolic commit tokens and the live read needs object IDs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result = text;
        // ```
        let mut result: String = text.to_owned();
        // What: Replace every `commit:<name>` placeholder with its materialized ID.
        // Why: Recipients such as `git log` need actual object names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, oid] of commits) result = result.replaceAll(`commit:${name}`, oid);
        // ```
        for (name, oid) in &self.commits {
            let token: String = format!("commit:{name}");
            result = result.replace(token.as_str(), oid.as_str());
        }
        // What: Return the resolved text.
        // Why: Tests deserialize it into typed case inputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return result;
        // ```
        return result;
    }

    /// What:
    ///  Resolve symbolic commit tokens inside one JSON input value.
    /// Why:
    ///  Git read case inputs carry object and service-log strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveValueTokens(value)
    /// ```
    pub(crate) fn resolve_value_tokens(
        &self,
        value: &Value,
    ) -> Value {
        // What: Walk strings, arrays and objects replacing commit tokens.
        // Why: Input fields may nest strings in objects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof value === 'string') return resolveTokens(value);
        // if (Array.isArray(value)) return value.map(resolveValueTokens);
        // if (value && typeof value === 'object') return Object.fromEntries(...);
        // return value;
        // ```
        return match value {
            Value::String(text) => Value::String(self.resolve_tokens(text.as_str())),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| return self.resolve_value_tokens(item))
                    .collect(),
            ),
            Value::Object(fields) => {
                let mut output = serde_json::Map::new();
                for (key, item) in fields {
                    output.insert(key.clone(), self.resolve_value_tokens(item));
                }
                Value::Object(output)
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
        };
    }
}
