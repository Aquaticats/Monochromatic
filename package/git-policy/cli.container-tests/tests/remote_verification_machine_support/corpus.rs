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
