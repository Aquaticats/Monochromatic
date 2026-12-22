//! Repository root and path normalization for one disposable case.

use std::path::{
    Path,
    PathBuf,
};

/// The repository root above the sidecar package.
pub fn work_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(3) {
        Some(root) => root.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}

/// Normalize one case path and the repository path,
/// case first.
pub fn normalize(
    text: &str,
    case_root: &Path,
) -> String {
    let case_text: String = case_root.to_string_lossy().into_owned();
    let work_text: String = work_root().to_string_lossy().into_owned();
    return text
        .replace(case_text.as_str(), "<case>")
        .replace(work_text.as_str(), "<work>");
}
