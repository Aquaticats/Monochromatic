//! Path translation between the opened folder and the folder holding the cache.
//!
//! What:
//! Facts in the cache file hold paths below the cache root,
//! while the Android app knows tracks below the opened folder.
//! `to_cache_path` prefixes the opened folder's path below the cache root,
//! and `to_opened_path` strips it and refuses paths outside the opened folder.
//! Why:
//! one translation keeps a look inside the opened folder from marking sibling
//! folders gone and keeps launch lists and levels inside the opened folder.

/// Prefix one opened-folder path so it names the same file below the cache root.
/// Why:
/// the shared library matches observed files against the facts file below the cache root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toCachePath = (openedPrefix: Uint8Array, path: Uint8Array) =>
///   openedPrefix.length === 0 ? path : concat(openedPrefix, "/", path);
/// ```
pub(crate) fn to_cache_path(
    opened_prefix: &[u8],
    path: &[u8],
) -> Vec<u8> {
    if opened_prefix.is_empty() {
        return path.to_vec();
    }
    let mut out: Vec<u8> = Vec::with_capacity(opened_prefix.len() + 1 + path.len());
    out.extend_from_slice(opened_prefix);
    out.push(b'/');
    out.extend_from_slice(path);
    return out;
}

/// Strip the opened folder's prefix from one cache-root path,
/// answering `None` when the path lies outside the opened folder.
/// Why:
/// only files below the opened folder may reach the app or be marked gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toOpenedPath = (openedPrefix: Uint8Array, path: Uint8Array) =>
///   openedPrefix.length === 0 ? path
///     : path starts with openedPrefix + "/" ? path.slice(openedPrefix.length + 1) : null;
/// ```
pub(crate) fn to_opened_path(
    opened_prefix: &[u8],
    path: &[u8],
) -> Option<Vec<u8>> {
    if opened_prefix.is_empty() {
        return Some(path.to_vec());
    }
    if path == opened_prefix {
        return Some(Vec::new());
    }
    if path.len() <= opened_prefix.len() || !path.starts_with(opened_prefix) {
        return None;
    }
    if path[opened_prefix.len()] != b'/' {
        return None;
    }
    return Some(path[opened_prefix.len() + 1..].to_vec());
}

/// Unit tests of prefix translation.
#[cfg(test)]
#[path = "music_folder_paths_tests.rs"]
mod tests;
