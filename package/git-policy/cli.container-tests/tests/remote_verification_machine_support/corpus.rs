//! The committed remote verification machine corpus and repository root.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use serde_json::Value;

/// Root folder of the committed remote verification machine fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/remote-verification-machine");
}

/// Read and parse the committed corpus.
pub fn load_corpus() -> Value {
    let path: PathBuf = fixture_root().join("cases.json");
    let text: String = fs::read_to_string(path).expect("corpus is readable");
    return serde_json::from_str(text.as_str()).expect("corpus is JSON");
}

/// The repository checkout root.
pub fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below the repository root")
        .to_path_buf();
}

/// The Rust release the repository's `chromapm.lock.json` pins today.
///
/// The daily toolchain update moves it,
/// so the corpus names it `<lockedRust>` and the normalizer puts that name where a script holds the release.
pub fn rust_release_of_the_repository_lock() -> String {
    let lock_text: String =
        fs::read_to_string(repository_root().join("chromapm.lock.json")).expect("the repository lock is readable");
    return git_policy_cli_container_tests::container_image_base_image::locked_rust_toolchain_from_text(
        lock_text.as_str(),
    )
    .expect("the repository lock pins a Rust release");
}
