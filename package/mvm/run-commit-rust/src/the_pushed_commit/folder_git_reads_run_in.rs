//! The checkout top found by walking up to the nearest `.git` marker,
//! without asking Git.
//! The caller hands in `current_folder` (the folder its own
//! spelling stands in) and a probe for whether one `.git` path exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // folder-git-reads-run-in.ts: folderGitReadsRunIn
//! ```

/// The name that marks the folder a checkout starts at.
const CHECKOUT_MARKER: &str = ".git";

/// One folder spelling resolved as `path.resolve` spells it,
/// against `current_folder` when the spelling is relative.
fn resolve_path(
    folder: &str,
    current_folder: &str,
) -> String {
    let combined: String = if folder.starts_with('/') {
        folder.to_owned()
    } else {
        format!("{current_folder}/{folder}")
    };
    let mut segments: Vec<&str> = Vec::new();
    for segment in combined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    if segments.is_empty() {
        return String::from("/");
    }
    return format!("/{}", segments.join("/"));
}

/// The folder above one folder;
/// the root's parent is itself.
fn parent_folder_of(folder: &str) -> String {
    return match folder.rfind('/') {
        Some(0) | None => String::from("/"),
        Some(at) => folder[..at].to_owned(),
    };
}

/// Every folder from the one given up to the filesystem's own top,
/// nearest first.
fn folders_from(start: &str) -> Vec<String> {
    let mut folders: Vec<String> = vec![start.to_owned()];
    let mut candidate: String = start.to_owned();
    while candidate != "/" {
        candidate = parent_folder_of(candidate.as_str());
        folders.push(candidate.clone());
    }
    return folders;
}

/// The folder every Git read of a scan runs in:
/// the nearest folder holding a `.git` marker,
/// or the folder itself where nothing above it marks a checkout.
/// Every folder on the way up is probed,
/// as today's program probes them;
/// a probe that cannot decide is the caller's error to return.
pub fn folder_git_reads_run_in(
    folder: &str,
    current_folder: &str,
    marker_exists: &mut dyn FnMut(&str) -> Result<bool, String>,
) -> Result<String, String> {
    let resolved: String = resolve_path(folder, current_folder);
    let folders: Vec<String> = folders_from(resolved.as_str());
    let mut marked: Vec<Result<bool, String>> = Vec::new();
    for candidate in folders.iter() {
        let marker_path: String = if candidate == "/" {
            format!("/{CHECKOUT_MARKER}")
        } else {
            format!("{candidate}/{CHECKOUT_MARKER}")
        };
        marked.push(marker_exists(marker_path.as_str()));
    }
    let mut found: Option<String> = None;
    for (candidate, answer) in folders.iter().zip(marked.iter()) {
        match answer {
            Err(message) => return Err(message.clone()),
            Ok(true) if found.is_none() => found = Some(candidate.clone()),
            Ok(_) => {}
        }
    }
    return Ok(found.unwrap_or(resolved));
}
