//! Controls for the removal from a clone of a CMake cache that names another folder:
//! a cache naming its own folder stays,
//! a file of that name that is no cache stays,
//! and a cache that cannot be read or removed stays with one warning in the job's log.
//!
//! Why:
//!  A clone copies CMake build directories whose caches name the source folder,
//!  and CMake refuses to run in the copy while such a cache stays.
//!  These controls hold each answer by itself,
//!  and the program's own filling control holds the real CMake build.

use super::CacheAnswer;
use crate::repairing_installed_packages::package_repair_prewarm_job_names::TAG;
use super::recorded_directory;
use super::remove_a_cmake_cache_that_names_another_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use tracing::field::Field;
use tracing::field::Visit;
use tracing::span::Id;
use tracing::Event;
use tracing::Level;
use tracing::Metadata;
use tracing::Subscriber;

/// What one recorded warning said:
///  its level,
///  its tag,
///  and its message.
/// Why:
///  The job's log identifies a library line by the tag and the level,
///  and a control of a file that cannot be read or removed checks both and that a line was said.
#[derive(Clone, Debug)]
struct ASaidLine {
    /// The level the event was recorded at.
    level: Level,
    /// The tag field the event carried.
    tag: String,
    /// The message field the event carried.
    message: String,
}

/// What:
///  The fields of one event a subscriber visits,
///  keeping the tag and the message.
/// Why:
///  The tracer hands a subscriber a field set and no values,
///  so the subscriber records only the two text fields it knows.
#[derive(Default)]
struct TheFields {
    /// The tag the event stated.
    tag: String,
    /// The message the event stated.
    message: String,
}

/// What:
///  `impl Visit` for the fields keeps a text `tag` and `message`.
/// Why:
///  Those are the two fields this file's warning line uses.
impl Visit for TheFields {
    /// What:
    ///  `record_str` visits one text field of an event.
    /// Why:
    ///  Both fields this control reads are text,
    ///  and the tracer hands an `&str` value here.
    fn record_str(
        &mut self,
        field: &Field,
        value: &str,
    ) {
        match field.name() {
            "tag" => self.tag = String::from(value),
            "message" => self.message = String::from(value),
            _ => {}
        }
    }

    /// What:
    ///  `record_debug` visits a field the subscriber sees as a debug value and keeps nothing.
    /// Why:
    ///  The trait requires it,
    ///  and this control's message arrives as a text field.
    fn record_debug(
        &mut self,
        _field: &Field,
        _value: &dyn std::fmt::Debug,
    ) {
    }
}

/// What:
///  `ARecordingSubscriber` records every event said while a control runs on its thread.
/// Why:
///  A warning the library says through `tracing` exists only when a subscriber is installed,
///  and a thread-local subscriber records it without changing process-wide state.
struct ARecordingSubscriber {
    /// The lines the events said,
    ///  filled while the control's body runs.
    said: Arc<Mutex<Vec<ASaidLine>>>,
}

/// What:
///  `impl Subscriber` for the recording subscriber.
/// Why:
///  The tracer's `with_default` gives the thread this subscriber for one call,
///  so the control reads its own warning and no other test's.
impl Subscriber for ARecordingSubscriber {
    /// What:
    ///  `enabled` answers that every event is wanted.
    /// Why:
    ///  A false answer is cached per callsite and would silence the line this control tests.
    fn enabled(
        &self,
        _metadata: &Metadata<'_>,
    ) -> bool {
        return true;
    }

    /// What:
    ///  `new_span` returns a constant span id because this control opens no span.
    /// Why:
    ///  The trait requires an id,
    ///  and every event here is outside any span.
    fn new_span(
        &self,
        _span: &tracing::span::Attributes<'_>,
    ) -> Id {
        return Id::from_u64(1);
    }

    /// What:
    ///  `record` keeps no value recorded on a span.
    /// Why:
    ///  This control opens no span whose fields it reads.
    fn record(
        &self,
        _span: &Id,
        _values: &tracing::span::Record<'_>,
    ) {
    }

    /// What:
    ///  `record_follows_from` keeps no causal link between spans.
    /// Why:
    ///  This control reads no span.
    fn record_follows_from(
        &self,
        _span: &Id,
        _follows: &Id,
    ) {
    }

    /// What:
    ///  `event` records the level,
    ///  the tag and the message of one event.
    /// Why:
    ///  Those are the facts a later assertion checks the warning by.
    fn event(
        &self,
        event: &Event<'_>,
    ) {
        let mut fields: TheFields = TheFields::default();
        event.record(&mut fields);
        // What: the record of events this thread's subscriber keeps.
        // Why:  the assertion reads the lines once the body has returned.
        // In TS: `said.push({ level: event.level, tag: fields.tag, message: fields.message });`
        let mut said = self
            .said
            .lock()
            .expect("the record of this control's lines");
        said.push(ASaidLine {
            level: *event.metadata().level(),
            tag: fields.tag,
            message: fields.message,
        });
    }

    /// What:
    ///  `enter` keeps nothing when a span is entered.
    /// Why:
    ///  This control opens no span.
    fn enter(
        &self,
        _span: &Id,
    ) {
    }

    /// What:
    ///  `exit` keeps nothing when a span is left.
    /// Why:
    ///  This control opens no span.
    fn exit(
        &self,
        _span: &Id,
    ) {
    }
}

/// What:
///  One warning line a body said,
///  captured with the subscriber above.
/// Why:
///  A file that cannot be read or removed must leave one warning in the job's log.
fn the_one_line_of(body: impl FnOnce()) -> ASaidLine {
    // What: the lines the subscriber fills while the body runs.
    // Why:  the assertion reads them after the body has returned.
    // In TS: `const said = [];`
    let said: Arc<Mutex<Vec<ASaidLine>>> = Arc::new(Mutex::new(Vec::new()));
    let subscriber: ARecordingSubscriber = ARecordingSubscriber {
        said: Arc::clone(&said),
    };
    tracing::subscriber::with_default(subscriber, body);
    let kept: Vec<ASaidLine> = said
        .lock()
        .expect("the record of this control's lines")
        .clone();
    assert_eq!(kept.len(), 1, "the body said one warning line: {kept:?}");
    return kept[0].clone();
}

/// What:
///  Write a `CMakeCache.txt` at `path` recording `directory` as the directory it was made in.
/// Why:
///  CMake writes exactly this line into the file it leaves in a build directory.
fn write_cache_naming(
    path: &Path,
    directory: &Path,
) {
    let text: String = format!(
        "# This is the CMakeCache file.\nCMAKE_CACHEFILE_DIR:INTERNAL={}\n",
        directory.display()
    );
    std::fs::write(path, text.as_bytes()).expect("the cache file");
}

/// What:
///  A cache that names its own folder stays in the clone.
/// Why:
///  A cache made in that very folder is the one CMake accepts,
///  and removing it would drop settings and rebuild work the clone exists to keep.
#[test]
fn a_cache_that_names_its_own_folder_stays() {
    let root: PathBuf = fixture("cmake-cache-own-folder");
    let folder: PathBuf = root.join("build");
    std::fs::create_dir_all(folder.as_path()).expect("the build folder");
    let cache: PathBuf = folder.join("CMakeCache.txt");
    write_cache_naming(cache.as_path(), folder.as_path());
    let answer: CacheAnswer = remove_a_cmake_cache_that_names_another_folder(cache.as_path());
    assert_eq!(answer, CacheAnswer::NamedItsOwnFolder);
    assert!(cache.is_file(), "the cache naming its own folder stays");
    remove(root.as_path());
}

/// What:
///  A file of the cache's name that carries no cache entry stays.
/// Why:
///  A CMake build tree is no criterion for removing a file,
///  and a file a project wrote under that name without the recorded directory is not a cache.
#[test]
fn a_file_named_like_a_cache_that_is_no_cache_stays() {
    let root: PathBuf = fixture("cmake-cache-not-a-cache");
    let folder: PathBuf = root.join("build");
    std::fs::create_dir_all(folder.as_path()).expect("the build folder");
    let cache: PathBuf = folder.join("CMakeCache.txt");
    std::fs::write(cache.as_path(), b"just some bytes a project wrote\n").expect("the file");
    let answer: CacheAnswer = remove_a_cmake_cache_that_names_another_folder(cache.as_path());
    assert_eq!(answer, CacheAnswer::NotACache);
    assert!(cache.is_file(), "a file that is no cache stays");
    remove(root.as_path());
}

/// What:
///  A cache that records another folder is removed.
/// Why:
///  This is the one file that makes CMake refuse to run in the copied build directory.
#[test]
fn a_cache_that_names_another_folder_is_removed() {
    let root: PathBuf = fixture("cmake-cache-another-folder");
    let source: PathBuf = root.join("source-build");
    let copied: PathBuf = root.join("copied-build");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    std::fs::create_dir_all(copied.as_path()).expect("the copied folder");
    let cache: PathBuf = copied.join("CMakeCache.txt");
    write_cache_naming(cache.as_path(), source.as_path());
    let answer: CacheAnswer = remove_a_cmake_cache_that_names_another_folder(cache.as_path());
    assert_eq!(answer, CacheAnswer::Removed);
    assert!(!cache.exists(), "the stale cache is removed from the copy");
    remove(root.as_path());
}

/// What:
///  A cache that cannot be read stays and puts one warning in the job's log.
/// Why:
///  The process cannot know where such a cache was made,
///  and a file it cannot read is never removed;
///  the filling still goes on.
#[test]
fn an_unreadable_cache_stays_and_is_logged() {
    let root: PathBuf = fixture("cmake-cache-unreadable");
    let folder: PathBuf = root.join("build");
    std::fs::create_dir_all(folder.as_path()).expect("the build folder");
    let cache: PathBuf = folder.join("CMakeCache.txt");
    write_cache_naming(cache.as_path(), root.join("other").as_path());
    std::fs::set_permissions(cache.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("no read permission");
    let mut answer: Option<CacheAnswer> = None;
    let line: ASaidLine = the_one_line_of(|| {
        answer = Some(remove_a_cmake_cache_that_names_another_folder(
            cache.as_path(),
        ));
    });
    assert_eq!(answer, Some(CacheAnswer::LeftBecauseUnreadable));
    assert_eq!(line.level, Level::WARN);
    assert_eq!(line.tag, TAG);
    assert!(
        line.message.contains("could not be read"),
        "{:?}",
        line.message
    );
    assert!(cache.is_file(), "a cache that cannot be read stays");
    std::fs::set_permissions(cache.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("give the file its permissions back");
    remove(root.as_path());
}

/// What:
///  A cache that cannot be removed stays and puts one warning in the job's log.
/// Why:
///  A directory that refuses deletion leaves the cache where it is,
///  and the filling must go on rather than fail over the copy's directory.
#[test]
fn an_unremovable_cache_stays_and_is_logged() {
    let root: PathBuf = fixture("cmake-cache-unremovable");
    let folder: PathBuf = root.join("build");
    std::fs::create_dir_all(folder.as_path()).expect("the build folder");
    let cache: PathBuf = folder.join("CMakeCache.txt");
    write_cache_naming(cache.as_path(), root.join("other").as_path());
    std::fs::set_permissions(folder.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("the folder refuses new names and removals");
    let mut answer: Option<CacheAnswer> = None;
    let line: ASaidLine = the_one_line_of(|| {
        answer = Some(remove_a_cmake_cache_that_names_another_folder(
            cache.as_path(),
        ));
    });
    assert_eq!(answer, Some(CacheAnswer::LeftBecauseNotRemoved));
    assert_eq!(line.level, Level::WARN);
    assert_eq!(line.tag, TAG);
    assert!(
        line.message.contains("could not be removed"),
        "{:?}",
        line.message
    );
    assert!(cache.is_file(), "a cache that cannot be removed stays");
    std::fs::set_permissions(folder.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("give the folder its permissions back");
    remove(root.as_path());
}

/// What:
///  A cache whose recorded directory is empty is no cache this process removes.
/// Why:
///  CMake always writes a non-empty directory,
///  and a damaged line with no value names no folder to compare.
#[test]
fn a_cache_with_no_recorded_directory_is_no_cache() {
    let root: PathBuf = fixture("cmake-cache-empty-directory");
    let folder: PathBuf = root.join("build");
    std::fs::create_dir_all(folder.as_path()).expect("the build folder");
    let cache: PathBuf = folder.join("CMakeCache.txt");
    std::fs::write(cache.as_path(), b"CMAKE_CACHEFILE_DIR:INTERNAL=\n").expect("the cache file");
    assert_eq!(recorded_directory(b"CMAKE_CACHEFILE_DIR:INTERNAL=\n"), None);
    let answer: CacheAnswer = remove_a_cmake_cache_that_names_another_folder(cache.as_path());
    assert_eq!(answer, CacheAnswer::NotACache);
    assert!(cache.is_file(), "the damaged cache stays");
    remove(root.as_path());
}
