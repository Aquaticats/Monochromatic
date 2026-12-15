//! What:
//! One list walk per repository for the latest versions of the selected programs in one update.
//! Why:
//! The programs in a repository share the same pages but can have different tag rules,
//! assets and versions.
//! Only the highest matching release of each prefix survives the walk.
//! A failed walk publishes no versions.
//! Programs share the error only when a failure already rules out writing the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_release_lists_for_one_update.ts
//! type Matches = { best: Map<string, [string, Release]>; stoppedAtCap: boolean };
//! class ReleaseLists {
//!   static forTools(tools: Iterable<Declaration>): ReleaseLists
//!   latest(ctx: Context, repo: string, prefix: string): Release
//! }
//! ```

/// Imports the selected prefixes and their answers in a stable order.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Imports the release object as the API answers it.
use serde_json::Value;

/// Imports the caller's network client and credentials.
use super::super::context::Context;
/// Imports the requests to group before any network reads.
use super::super::model::{
    Declaration,
    Origin,
};
/// Imports the lookup error and the tag reader.
use super::super::update_resolve::{
    ResolveError,
    text_at,
};
/// Imports the same page bounds and publication checks the fallback uses.
use super::releases::{
    RELEASE_SEARCH_PAGES,
    RELEASES_PER_PAGE,
    a_draft_or_a_prerelease,
    a_page_of_the_release_list,
};
/// Imports the rule for tags that belong to a particular program.
use super::tag_names::version_after_prefix;
/// Imports the version ordering that gives a newer line priority over a backport.
use crate::version::compare_versions;

/// What:
/// The selected prefixes and the outcome of each repository search in this pass.
/// Why:
/// A fresh instance for each update keeps the next command sensitive to newly published releases.
/// It never stores request headers or shares an answer across clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReleaseLists = {
///   selected: Map<string, Set<string>>
///   finished: Map<string, Matches | Error>
///   shareFailures: boolean
/// }
/// ```
#[derive(Default)]
pub(in crate::toolchain) struct ReleaseLists {
    /// Only the latest requests that will actually run participate in a walk.
    selected: BTreeMap<String, BTreeSet<String>>,
    /// Keep complete results and the error from a failed walk when it prevents the entire write.
    finished: BTreeMap<String, Result<Matches, ResolveError>>,
    /// A check or a partial update can still use a later success.
    share_failures: bool,
}

/// The best version and its release for each prefix a page matched.
/// A finished search without a match can explain exactly how far it looked.
#[derive(Default)]
struct Matches {
    /// The release is kept with its version so equal versions retain the first one listed.
    best: BTreeMap<String, (String, Value)>,
    /// A full last page means there might be older releases outside the search.
    stopped_at_cap: bool,
}

/// Reuse each completed repository search for the prefixes selected by this update.
impl ReleaseLists {
    /// Collects the prefixes before the first lookup.
    /// A range goes directly to its tag and an unprefixed latest request has its own endpoint.
    pub(in crate::toolchain) fn for_tools<'a>(
        tools: impl Iterator<Item = &'a Declaration>,
        share_failures: bool,
    ) -> Self {
        let mut lists = Self {
            share_failures,
            ..Self::default()
        };
        for tool in tools {
            if tool.request.range == "latest"
                && let Some(prefix) = &tool.options.tag_prefix
                && let Origin::Github(repo) = tool.request.origin()
            {
                lists
                    .selected
                    .entry(repo)
                    .or_default()
                    .insert(prefix.clone());
            }
        }
        return lists;
    }

    /// Walks a repository only when its first program reaches the resolver.
    /// A failed page ends the search for every prefix if the lock is already unwritable.
    /// A missing tag in a complete list affects only its own prefix.
    /// A single lookup outside the first pass starts with an empty selection.
    pub(super) fn latest(
        &mut self,
        ctx: &Context,
        repo: &str,
        prefix: &str,
    ) -> Result<Value, ResolveError> {
        if let Some(previous) = self.finished.get(repo) {
            return previous
                .as_ref()
                .map_err(Clone::clone)?
                .answer(repo, prefix);
        }
        let prefixes = self.selected.entry(repo.to_string()).or_default();
        prefixes.insert(prefix.to_string());
        let matches = read_pages(ctx, repo, prefixes).inspect_err(|reason| {
            if self.share_failures {
                self.finished.insert(repo.to_string(), Err(reason.clone()));
            }
        })?;
        let answer = matches.answer(repo, prefix);
        self.finished.insert(repo.to_string(), Ok(matches));
        return answer;
    }
}

/// Choose the highest eligible version per prefix and explain an unsuccessful search.
impl Matches {
    /// Keeps only the highest version for each matching prefix.
    /// The same tag can satisfy more than one prefix so a first match never stops the loop.
    fn consider(
        &mut self,
        release: &Value,
        prefixes: &BTreeSet<String>,
    ) {
        if a_draft_or_a_prerelease(release) {
            return;
        }
        let Some(tag) = text_at(release, &["tag_name"]) else {
            return;
        };
        for prefix in prefixes {
            let Some(version) = version_after_prefix(tag, prefix) else {
                continue;
            };
            if let Some((kept, _)) = self.best.get(prefix)
                && !compare_versions(version, kept).is_gt()
            {
                continue;
            }
            self.best
                .insert(prefix.clone(), (version.to_string(), release.clone()));
        }
    }

    /// Each program chooses its own assets from its release.
    /// A missing program does not invalidate another one's match.
    fn answer(
        &self,
        repo: &str,
        prefix: &str,
    ) -> Result<Value, ResolveError> {
        if let Some((_, release)) = self.best.get(prefix) {
            return Ok(release.clone());
        }
        let mut message: String = format!(
            "github.com/{repo} has no release (neither draft nor prerelease) whose tag starts with {prefix:?} and continues with a version"
        );
        if self.stopped_at_cap {
            message.push_str(&format!(
                "; the search stopped at its cap of {RELEASE_SEARCH_PAGES} pages ({} releases), so older releases were not looked at",
                RELEASE_SEARCH_PAGES as usize * RELEASES_PER_PAGE
            ));
        }
        return Err(ResolveError::Failed(message));
    }
}

/// Reads one page at a time.
/// A short page or the existing search ceiling is the only successful stopping point,
/// since creation order need not agree with version order.
fn read_pages(
    ctx: &Context,
    repo: &str,
    prefixes: &BTreeSet<String>,
) -> Result<Matches, ResolveError> {
    let mut matches = Matches::default();
    for page in 1..=RELEASE_SEARCH_PAGES {
        let releases: Vec<Value> = a_page_of_the_release_list(ctx, repo, page)?;
        for release in &releases {
            matches.consider(release, prefixes);
        }
        if releases.len() < RELEASES_PER_PAGE {
            return Ok(matches);
        }
    }
    matches.stopped_at_cap = true;
    return Ok(matches);
}
