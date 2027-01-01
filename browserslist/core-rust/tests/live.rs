use monochromatic_empty_home as _;

// The one opt-in live test, against the real npm registry and Mozilla product-details.
//
// It is ignored by default so the suite stays offline; run it with
// `pants --no-pantsd export-codegen //package/browserslist/core-rust:test.live`.
//
// In TS you'd write (pseudocode):
//   test.skipIf(!process.env.LIVE)('resolves from the real registry', async () => { /* ... */ });

use monochromatic_browserslist::source::{
    NPM_REGISTRY,
    load_data,
};
use monochromatic_browserslist::update::{
    MOZILLA_PRODUCT_DETAILS,
    latest_firefox_esr,
    latest_package,
};
use monochromatic_browserslist::{
    DataLock,
    DataSource,
    resolve_browserslistrc,
};

// The repository-root lock, read at run time: it sits outside this package, so a packaged copy of the tests
// cannot embed it, and the tests fail with the path named when it is missing.
fn lock_text() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../browserslist-data.lock.json");
    return std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read the lock {}: {error}", path.display()));
}
// The generated oracle answers.
const EXPECTED: &str = include_str!("../conformance/expected.json");

// A fresh cache fetches the pinned tarballs from npm, verifies them against the lock, and gives npm's answer;
// then the registry and Mozilla still answer in the shapes the update step reads.
#[test]
#[ignore = "live network: registry.npmjs.org and product-details.mozilla.org"]
fn live_registry_and_mozilla() {
    let lock = DataLock::from_json(&lock_text()).expect("lock parses");
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("scratch directory");
    let source = DataSource {
        cache_dir: scratch.path().join("cache"),
        registry_url: NPM_REGISTRY.to_string(),
    };
    let expected: serde_json::Value = serde_json::from_str(EXPECTED).expect("expected.json parses");
    let case = &expected["cases"][0];
    let actual = resolve_browserslistrc(case["config"].as_str().expect("config"), &lock, &source)
        .expect("resolves");
    let npm_esr = expected["npmFirefoxEsr"].as_str().expect("npm ESR entry");
    let locked_major = lock.firefox_esr.split('.').next().expect("a major");
    let esr_entry = format!("firefox {locked_major}");
    let wanted: Vec<String> = case["npmPrereleaseFiltered"]["result"]
        .as_array()
        .expect("result")
        .iter()
        .map(|entry| {
            let text = entry.as_str().expect("string");
            return if text == npm_esr {
                esr_entry.clone()
            } else {
                text.to_string()
            };
        })
        .collect();
    assert_eq!(actual, wanted);

    let package = latest_package(NPM_REGISTRY, "caniuse-lite").expect("registry answers");
    assert_eq!(package.name, "caniuse-lite");
    assert!(package.integrity.starts_with("sha512-"));
    let esr =
        latest_firefox_esr(MOZILLA_PRODUCT_DETAILS).expect("Mozilla answers in the expected shape");
    assert!(esr.ends_with("esr"));

    // The live check also reads and decodes the newest published tarballs, so a packed-file shape
    // change in the publisher fails here as it fails the daily update's live check.
    let latest_caniuse = latest_package(NPM_REGISTRY, "caniuse-lite").expect("caniuse-lite latest");
    let latest_node = latest_package(NPM_REGISTRY, "node-releases").expect("node-releases latest");
    let live_lock = DataLock {
        caniuse_lite: latest_caniuse,
        node_releases: latest_node,
        firefox_esr: esr,
    };
    let live = load_data(&live_lock, &source).expect("the newest published data decodes");
    assert!(live.agents.get("chrome").is_some());
}
