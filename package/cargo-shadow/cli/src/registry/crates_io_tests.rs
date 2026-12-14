//! The controls of crates.io's answers to an explicitly offline command:
//! a lookup reads the local history cache and makes no request,
//! and a cache that cannot answer is refused instead of fetched.
//! Why:
//! The installed wrapper once contacted crates.io while the user's own command carried `--offline`;
//! these controls fail on that version and pass only when the registry is built with the network forbidden.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::time::Duration;

use crate::http::{
    DumpSource,
    RegistryError,
    TextFetcher,
};
use crate::policy::VersionRecord;
use crate::registry::{
    CratesIo,
    HISTORY_CACHE_DIR,
    Registry,
};
use crate::registry_record_reading::history_to_json;
use crate::test_scratch::scratch;

/// A sparse index body with one entry,
/// copied from the shape `parse_index_pubtimes` reads.
const INDEX_BODY: &str =
    "{\"name\":\"dep\",\"vers\":\"1.0.0\",\"pubtime\":\"2026-01-01T00:00:00Z\",\"yanked\":false}\n";

/// A version list body with one release,
/// copied from the shape `parse_version_history` reads.
const HISTORY_BODY: &str = "{\"versions\":[{\"num\":\"1.0.0\",\"created_at\":\"2026-01-01T00:00:00Z\",\"published_by\":{\"id\":7}}]}\n";

/// An owner list body with one individual owner,
/// copied from the shape `parse_owner_ids` reads.
const OWNERS_BODY: &str = "{\"users\":[{\"id\":7,\"kind\":\"user\"}]}\n";

/// A text fetcher that counts every request and answers one canned body.
struct RecordingText {
    body: String,
    calls: Rc<Cell<u32>>,
}

impl TextFetcher for RecordingText {
    fn get(
        &self,
        _url: &str,
    ) -> Result<String, RegistryError> {
        self.calls.set(self.calls.get() + 1);
        return Ok(self.body.clone());
    }
}

/// A dump source that counts every open and never answers with an archive.
struct RecordingDump {
    opens: Rc<Cell<u32>>,
}

impl DumpSource for RecordingDump {
    fn open(
        &self,
        _url: &str,
    ) -> Result<Box<dyn Read>, RegistryError> {
        self.opens.set(self.opens.get() + 1);
        return Err(RegistryError {
            message: "this control opens no archive".to_string(),
            status: None,
            retry_after_seconds: 0,
        });
    }
}

/// One published release of `dep`.
fn record(
    version: &str,
    published: &str,
) -> VersionRecord {
    return VersionRecord {
        num: version.to_string(),
        created_at: published.to_string(),
        publisher_id: String::new(),
        trustpub_repository: String::new(),
        repository: String::new(),
    };
}

/// Writes the history cache of `name` under `root`.
fn write_cache(
    root: &Path,
    name: &str,
    records: &[VersionRecord],
) {
    let directory: PathBuf = root.join(HISTORY_CACHE_DIR);
    fs::create_dir_all(&directory).expect("the cache folder is made");
    fs::write(
        directory.join(format!("{name}.json")),
        format!("{}\n", history_to_json(records)),
    )
    .expect("the cache file is written");
}

/// A registry that may make no request,
/// with a fetcher and a dump that count what they are asked.
fn offline_registry(
    root: &Path,
    body: &str,
    calls: &Rc<Cell<u32>>,
    opens: &Rc<Cell<u32>>,
) -> CratesIo {
    return CratesIo::new(
        root,
        Box::new(RecordingText {
            body: body.to_string(),
            calls: Rc::clone(calls),
        }),
        Duration::ZERO,
        Duration::ZERO,
    )
    .with_dump(
        Box::new(RecordingDump {
            opens: Rc::clone(opens),
        }),
        1,
    )
    .with_network_forbidden(true);
}

#[test]
fn an_offline_registry_serves_a_complete_cached_history_without_a_request() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    write_cache(
        root.path(),
        "dep",
        &[
            record("1.0.0", "2026-01-01T00:00:00Z"),
            record("1.0.1", "2026-02-01T00:00:00Z"),
        ],
    );
    let registry: CratesIo = offline_registry(root.path(), HISTORY_BODY, &calls, &opens);

    let history: Vec<VersionRecord> = registry
        .history("dep", &["1.0.0".to_string(), "1.0.1".to_string()])
        .expect("the cache lists both versions");

    assert_eq!(history.len(), 2);
    assert_eq!(calls.get(), 0, "a cached answer makes no request");
}

#[test]
fn an_offline_registry_refuses_a_history_that_no_cache_lists() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let registry: CratesIo = offline_registry(root.path(), HISTORY_BODY, &calls, &opens);

    let error: RegistryError = registry
        .history("dep", &["1.0.0".to_string()])
        .expect_err("no cache entry answers this history");

    assert_eq!(calls.get(), 0, "the missing cache is not fetched");
    assert!(
        error.message.contains("asked cargo to stay offline"),
        "{error}"
    );
    assert!(error.message.contains("dep"), "{error}");
    assert!(error.message.contains("1.0.0"), "{error}");
    assert!(error.message.contains("caches the history"), "{error}");
}

#[test]
fn an_offline_registry_refuses_a_partial_cache_instead_of_fetching_the_rest() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    write_cache(
        root.path(),
        "dep",
        &[record("1.0.0", "2026-01-01T00:00:00Z")],
    );
    let registry: CratesIo = offline_registry(root.path(), HISTORY_BODY, &calls, &opens);

    let error: RegistryError = registry
        .history("dep", &["1.0.0".to_string(), "1.0.1".to_string()])
        .expect_err("the cache does not list 1.0.1");

    assert_eq!(calls.get(), 0, "the missing version is not fetched");
    assert!(error.message.contains("1.0.0, 1.0.1"), "{error}");
}

#[test]
fn an_offline_registry_refuses_publish_times_with_no_local_copy() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let registry: CratesIo = offline_registry(root.path(), INDEX_BODY, &calls, &opens);

    let error: RegistryError = registry
        .pubtimes("dep")
        .expect_err("this tool keeps no local sparse index");

    assert_eq!(calls.get(), 0, "the sparse index is not fetched");
    assert!(error.message.contains("publish-time list"), "{error}");
    assert!(error.message.contains("release age"), "{error}");
}

#[test]
fn an_offline_registry_reads_no_database_dump() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let registry: CratesIo = offline_registry(root.path(), INDEX_BODY, &calls, &opens);

    let names: BTreeSet<String> = ["dep".to_string()].into_iter().collect();
    registry
        .prefetch(&names)
        .expect("an offline prefetch reads nothing and succeeds");

    assert_eq!(opens.get(), 0, "the dump is never opened");
    assert_eq!(calls.get(), 0);
}

#[test]
fn an_offline_registry_answers_no_owner_and_no_yanked_version() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let registry: CratesIo = offline_registry(root.path(), OWNERS_BODY, &calls, &opens);

    assert!(registry.owners("dep").expect("offline owners").is_empty());
    assert!(
        registry
            .yanked("dep")
            .expect("offline yanked versions")
            .is_empty()
    );
    assert_eq!(calls.get(), 0, "neither list is fetched");
}

/// The positive control:
/// the same fake records requests when the registry is not forbidden the network,
/// so a zero above is an answer to the forbidden request and not a fake that cannot count.
#[test]
fn an_online_registry_still_asks_the_network() {
    let root = scratch();
    let calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opens: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let online = |body: &str| {
        return CratesIo::new(
            root.path(),
            Box::new(RecordingText {
                body: body.to_string(),
                calls: Rc::clone(&calls),
            }),
            Duration::ZERO,
            Duration::ZERO,
        );
    };

    assert_eq!(online(INDEX_BODY).pubtimes("dep").expect("times").len(), 1);
    assert!(online(INDEX_BODY).yanked("dep").expect("yanked").is_empty());
    assert_eq!(online(OWNERS_BODY).owners("dep").expect("owners").len(), 1);
    assert_eq!(
        online(HISTORY_BODY)
            .history("dep", &["1.0.0".to_string()])
            .expect("history")
            .len(),
        1
    );
    assert_eq!(calls.get(), 4);

    let dump_registry: CratesIo = CratesIo::new(
        root.path(),
        Box::new(RecordingText {
            body: String::new(),
            calls: Rc::clone(&calls),
        }),
        Duration::ZERO,
        Duration::ZERO,
    )
    .with_dump(
        Box::new(RecordingDump {
            opens: Rc::clone(&opens),
        }),
        1,
    );
    // The preceding history lookup cached dep. Only a new name needs a dump.
    let names: BTreeSet<String> = ["uncached".to_string()].into_iter().collect();
    dump_registry
        .prefetch(&names)
        .expect_err("this control's dump answers no archive");
    assert_eq!(opens.get(), 1, "the online registry opens the dump");
}
