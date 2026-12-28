//! Helpers shared by the script term tests.

use git_policy_cli_container_tests::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

pub fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below repository root")
        .to_path_buf();
}

pub fn load_fixture(name: &str) -> Value {
    let path = repository_root()
        .join("package/git-policy/cli.container-tests/fixtures/machine-preparation")
        .join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture is JSON");
}

pub fn field<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key].as_str().expect("field is a string");
}

pub fn pins_from_fixture(value: &Value) -> RentedMachinePins {
    let release_from = |key: &str| -> DownloadedRelease {
        let item = &value[key];
        return DownloadedRelease {
            release: field(item, "release").to_owned(),
            tarball_url: field(item, "tarballUrl").to_owned(),
            tarball_sha256: field(item, "tarballSha256").to_owned(),
        };
    };
    return RentedMachinePins {
        rust: field(value, "rust").to_owned(),
        nextest: field(value, "nextest").to_owned(),
        pnpm: release_from("pnpm"),
        node: release_from("node"),
        lint: release_from("lint"),
        pants: release_from("pants"),
        pwsh: release_from("pwsh"),
    };
}
