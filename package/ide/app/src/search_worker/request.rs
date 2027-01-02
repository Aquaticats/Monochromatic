//! Resolve each selected search directory inside the fixed project before starting child processes.

/// The worker owns request identity and immutable reply publication.
use super::{
    Request,
    SearchReply,
};
/// Search scopes do not create another project;
///  they narrow the existing read-only boundary.
use crate::{
    search::SearchResults,
    search_process,
    workspace::Workspace,
};
/// Resolution and directory-kind failures retain their affected input.
use anyhow::{
    Result,
    bail,
};
/// Native scope paths retain byte identity across relative and absolute input forms.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    sync::Arc,
};
/// Partial search replies replace the watch slot as each stream completes.
use tokio::sync::watch;

/// Validate a selected directory on the background thread,
///  before ripgrep can enumerate it.
fn scope(
    workspace: &Workspace,
    request: &Request,
) -> Result<PathBuf> {
    let path = if let Some(selected) = &request.scope {
        workspace.resolve(selected)?
    } else {
        workspace.root().to_path_buf()
    };
    let metadata = match fs::metadata(&path) {
        Ok(found) => found,
        Err(error) => {
            return Err(anyhow::Error::new(error).context(format!(
                "Cannot inspect search directory {}",
                path.display()
            )));
        }
    };
    if !metadata.is_dir() {
        bail!("Cannot search {}: it is not a directory", path.display());
    }
    return Ok(path);
}

/// Publish one generation-tagged snapshot to the worker's latest-reply slot.
fn publish(
    replies: &watch::Sender<Option<Arc<SearchReply>>>,
    request: &Request,
    scope: &Path,
    results: SearchResults,
) {
    let reply = Arc::new(SearchReply {
        generation: request.generation,
        query: request.query.clone(),
        scope: scope.to_path_buf(),
        results,
    });
    replies.send_replace(Some(reply));
}

/// A scope failure belongs to the whole query;
///  both streams report the same operation-specific diagnostic,
///  while useful partial replies are published as soon as each stream ends.
pub(super) async fn run(
    workspace: &Workspace,
    request: &Request,
    replies: &watch::Sender<Option<Arc<SearchReply>>>,
) {
    if request.cancellation.is_cancelled() {
        return;
    }
    // What: match chooses a resolved project root or builds one scope diagnostic.
    // Why: A resolved scope searches with progress updates while an invalid scope fails both streams at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scope(...);
    // ```
    match scope(workspace, request) {
        Ok(root) => {
            let progress_scope = root.clone();
            let results = search_process::search(
                &root,
                &request.query,
                &request.cancellation,
                |progress| {
                    publish(replies, request, &progress_scope, progress);
                },
            )
            .await;
            if let Some(results) = results
                && !request.cancellation.is_cancelled()
            {
                publish(replies, request, &root, results);
            }
        }
        Err(error) => {
            tracing::warn!(%error, query = request.query, "project search scope is unavailable");
            if request.cancellation.is_cancelled() {
                return;
            }
            let root = if let Some(selected) = &request.scope {
                workspace.root().join(selected)
            } else {
                workspace.root().to_path_buf()
            };
            let diagnostic = format!("{error:#}");
            let results = SearchResults {
                paths: Err(anyhow::anyhow!(diagnostic.clone())),
                contents: Err(anyhow::anyhow!(diagnostic)),
                paths_pending: false,
                contents_pending: false,
            };
            publish(replies, request, &root, results);
        }
    }
}
