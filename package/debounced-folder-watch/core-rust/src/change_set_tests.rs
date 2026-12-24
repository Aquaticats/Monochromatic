// What:     Tests of `change_set.rs`, pulled in by `change_set.rs`.
// Why:      The change set is what stands between a storm of watcher events and the refresh: it must ignore reads, treat
//           lost events as "everything", keep what an event named, and stay bounded however many events arrive.

use super::*;
use notify_debouncer_mini::notify::event::{
    AccessKind,
    AccessMode,
    CreateKind,
    DataChange,
    Flag,
    MetadataKind,
    RemoveKind,
    RenameMode,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::Instant;

/// What:
/// `Records` is a log output that keeps every field of every event as text.
/// Why:
/// one test reads what was logged,
/// and the crate takes no dependency for that.
#[derive(Clone, Default)]
struct Records(Arc<Mutex<String>>);

/// The kept text.
impl Records {
    fn text(&self) -> String {
        return self.0.lock().expect("no test panics while it logs").clone();
    }
}

/// Writes each field down.
impl tracing::field::Visit for Records {
    fn record_debug(
        &mut self,
        field: &tracing::field::Field,
        value: &dyn std::fmt::Debug,
    ) {
        let line: String = format!("{}={value:?}\n", field.name());
        self.0
            .lock()
            .expect("no test panics while it logs")
            .push_str(&line);
    }
}

/// The least a log output has to do;
/// spans are not used here.
impl tracing::Subscriber for Records {
    fn enabled(
        &self,
        _metadata: &tracing::Metadata<'_>,
    ) -> bool {
        return true;
    }

    fn new_span(
        &self,
        _span: &tracing::span::Attributes<'_>,
    ) -> tracing::span::Id {
        return tracing::span::Id::from_u64(1);
    }

    fn record(
        &self,
        _span: &tracing::span::Id,
        _values: &tracing::span::Record<'_>,
    ) {
    }

    fn record_follows_from(
        &self,
        _span: &tracing::span::Id,
        _follows: &tracing::span::Id,
    ) {
    }

    fn event(
        &self,
        event: &tracing::Event<'_>,
    ) {
        event.record(&mut self.clone());
    }

    fn enter(
        &self,
        _span: &tracing::span::Id,
    ) {
    }

    fn exit(
        &self,
        _span: &tracing::span::Id,
    ) {
    }
}

/// What:
/// `ok` wraps an event the way the watcher callback receives it.
/// Why:
/// `Change::of_event` takes the callback's result.
fn ok(event: Event) -> notify_debouncer_mini::notify::Result<Event> {
    return Ok(event);
}

/// What:
/// `paths_of` unwraps a `Paths` change into its sorted entries.
/// Why:
/// assertions compare the entries.
fn paths_of(change: Option<Change>) -> Vec<(PathBuf, bool)> {
    match change {
        Some(Change::Paths(set)) => return set.sorted(),
        other => panic!("expected paths, got {other:?}"),
    }
}

#[test]
fn a_read_is_not_a_change_but_a_close_after_writing_is_also_not_one() {
    let read =
        Event::new(EventKind::Access(AccessKind::Read)).add_path(PathBuf::from("/lib/a.flac"));
    let open = Event::new(EventKind::Access(AccessKind::Open(AccessMode::Any)))
        .add_path(PathBuf::from("/lib"));
    let close = Event::new(EventKind::Access(AccessKind::Close(AccessMode::Write)))
        .add_path(PathBuf::from("/lib/a.flac"));
    assert_eq!(Change::of_event(&ok(read)), None);
    assert_eq!(Change::of_event(&ok(open)), None);
    assert_eq!(
        Change::of_event(&ok(close)),
        None,
        "the data events came before the close"
    );
}

#[test]
fn lost_events_and_errors_mean_everything() {
    let overflow = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert_eq!(Change::of_event(&ok(overflow)), Some(Change::Everything));
    let failure: notify_debouncer_mini::notify::Result<Event> = Err(
        notify_debouncer_mini::notify::Error::generic("the kernel queue overflowed"),
    );
    assert_eq!(Change::of_event(&failure), Some(Change::Everything));
    let nameless = Event::new(EventKind::Other);
    assert_eq!(
        Change::of_event(&ok(nameless)),
        Some(Change::Everything),
        "an event that names nothing cannot be refreshed by path"
    );
}

#[test]
fn a_watcher_backend_error_is_logged_when_it_becomes_everything() {
    let failure: notify_debouncer_mini::notify::Result<Event> = Err(
        notify_debouncer_mini::notify::Error::generic("the watcher backend stopped"),
    );
    let output = Records::default();
    let change: Option<Change> = tracing::subscriber::with_default(output.clone(), || {
        return Change::of_event(&failure);
    });
    let records: String = output.text();
    assert_eq!(change, Some(Change::Everything));
    assert!(
        records.contains("watcher backend"),
        "the log line names the watcher backend; got {records:?}"
    );
    assert!(
        records.contains("the watcher backend stopped"),
        "the log line carries the backend error; got {records:?}"
    );
}

#[test]
fn an_event_names_its_paths_and_says_whether_an_entry_appeared_or_went() {
    let written = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Any)))
        .add_path(PathBuf::from("/lib/a.flac"));
    assert_eq!(
        paths_of(Change::of_event(&ok(written))),
        vec![(PathBuf::from("/lib/a.flac"), false)]
    );
    let touched = Event::new(EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any)))
        .add_path(PathBuf::from("/lib/a.flac"));
    assert_eq!(
        paths_of(Change::of_event(&ok(touched))),
        vec![(PathBuf::from("/lib/a.flac"), false)]
    );
    let created =
        Event::new(EventKind::Create(CreateKind::Folder)).add_path(PathBuf::from("/lib/new"));
    assert_eq!(
        paths_of(Change::of_event(&ok(created))),
        vec![(PathBuf::from("/lib/new"), true)]
    );
    let removed =
        Event::new(EventKind::Remove(RemoveKind::File)).add_path(PathBuf::from("/lib/gone.flac"));
    assert_eq!(
        paths_of(Change::of_event(&ok(removed))),
        vec![(PathBuf::from("/lib/gone.flac"), true)]
    );
    let renamed = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
        .add_path(PathBuf::from("/lib/old"))
        .add_path(PathBuf::from("/lib/new"));
    assert_eq!(
        paths_of(Change::of_event(&ok(renamed))),
        vec![
            (PathBuf::from("/lib/new"), true),
            (PathBuf::from("/lib/old"), true)
        ]
    );
}

// What:     An unspecific "modified" event is a plain write on Windows and a structural change elsewhere.
// Why:      The notify Windows backend reports every FILE_ACTION_MODIFIED as `Modify(Any)`; read as structural, one rewritten
//           file made the planner read its whole folder. Elsewhere that kind says nothing about what changed, so it stays
//           structural.
#[test]
fn an_unspecific_modify_is_a_plain_write_only_where_the_platform_reports_writes_that_way() {
    let modified =
        Event::new(EventKind::Modify(ModifyKind::Any)).add_path(PathBuf::from("/lib/a.flac"));
    assert_eq!(
        paths_of(Change::of_event(&ok(modified))),
        vec![(PathBuf::from("/lib/a.flac"), !cfg!(windows))]
    );
    let other = Event::new(EventKind::Any).add_path(PathBuf::from("/lib/a.flac"));
    assert_eq!(
        paths_of(Change::of_event(&ok(other))),
        vec![(PathBuf::from("/lib/a.flac"), true)],
        "an event of unknown kind stays structural"
    );
}

// What:     A folder reported as modified is no change on Windows, because reading a folder makes Windows report it.
// Why:      Each refresh reads every folder; without this rule each one would request the next without end (measured on a
//           GitHub Windows runner: `read_dir` of a watched folder alone produced a `Modify(Any)` event for that folder).
#[test]
fn a_folder_reported_as_modified_is_no_change_only_on_windows() {
    let folder = crate::test_scratch::scratch_root();
    let modified = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(folder.clone());
    if cfg!(windows) {
        assert_eq!(
            Change::of_event(&ok(modified)),
            None,
            "a folder only touched names nothing"
        );
    } else {
        assert_eq!(
            paths_of(Change::of_event(&ok(modified))),
            vec![(folder.clone(), true)]
        );
    }
    let removed = Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(folder.clone());
    assert_eq!(
        paths_of(Change::of_event(&ok(removed))),
        vec![(folder, true)],
        "a folder that went is still named"
    );
}

#[test]
fn a_path_named_twice_is_one_path_and_keeps_the_stronger_meaning() {
    let mut set = DirtyPaths::default();
    set.insert(PathBuf::from("/lib/a.flac"), false);
    set.insert(PathBuf::from("/lib/a.flac"), true);
    set.insert(PathBuf::from("/lib/a.flac"), false);
    assert_eq!(set.len(), 1);
    assert_eq!(set.sorted(), vec![(PathBuf::from("/lib/a.flac"), true)]);
}

#[test]
fn a_storm_of_a_hundred_thousand_events_on_few_paths_stays_a_small_set() {
    let started = Instant::now();
    let mut gathered = Change::Paths(DirtyPaths::default());
    for number in 0..100_000_usize {
        let event = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Any)))
            .add_path(PathBuf::from(format!("/lib/album/{}.flac", number % 100)));
        gathered = gathered.merge(Change::of_event(&ok(event)).expect("a write is a change"));
    }
    match gathered {
        Change::Paths(set) => assert_eq!(set.len(), 100, "duplicates collapse"),
        Change::Everything => panic!("a hundred paths are not everything"),
    }
    println!(
        "REFRESH storm: 100,000 events merged in {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

#[test]
fn a_storm_over_the_cap_becomes_everything_and_stays_everything() {
    let mut gathered = Change::Paths(DirtyPaths::default());
    for number in 0..=MAX_DIRTY_PATHS {
        let event = Event::new(EventKind::Create(CreateKind::File))
            .add_path(PathBuf::from(format!("/lib/{number}.flac")));
        gathered = gathered.merge(Change::of_event(&ok(event)).expect("a create is a change"));
    }
    assert_eq!(gathered, Change::Everything);
    let after = gathered.merge(Change::Paths(DirtyPaths::single(
        PathBuf::from("/lib/x.flac"),
        false,
    )));
    assert_eq!(after, Change::Everything, "everything absorbs paths");
}

#[test]
fn exactly_the_cap_is_still_a_set() {
    let mut gathered = Change::Paths(DirtyPaths::default());
    for number in 0..MAX_DIRTY_PATHS {
        gathered = gathered.merge(Change::Paths(DirtyPaths::single(
            PathBuf::from(format!("/lib/{number}.flac")),
            true,
        )));
    }
    assert!(matches!(gathered, Change::Paths(ref set) if set.len() == MAX_DIRTY_PATHS));
}

#[test]
fn an_overflow_flag_means_everything_even_when_the_event_also_names_a_path() {
    // Some backends attach the watched root to the overflow notice; the paths must not be taken for the whole change.
    let overflow = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Any)))
        .add_path(PathBuf::from("/lib"))
        .set_flag(Flag::Rescan);
    assert_eq!(Change::of_event(&ok(overflow)), Some(Change::Everything));
}

/// Names that stand for a program's own folder,
/// ignored anywhere.
fn is_own(name: &OsStr) -> bool {
    return name == ".own";
}

/// Names that stand for a trash,
/// ignored below the watched folder.
fn is_trash(name: &OsStr) -> bool {
    return name == ".trash";
}

/// The two questions the tests ask with.
const IGNORED: IgnoredFolders = IgnoredFolders {
    anywhere: is_own,
    below_the_watched_folder: is_trash,
};

/// The set of the given paths,
/// each a plain write.
fn named(paths: &[&str]) -> Change {
    let mut set = DirtyPaths::default();
    for path in paths {
        set.insert(PathBuf::from(path), false);
    }
    return Change::Paths(set);
}

#[test]
fn a_path_in_an_ignored_folder_is_left_out_and_the_others_stay() {
    let change = named(&[
        "/top/kept",
        "/top/.own",
        "/top/a/.own/b",
        "/top/.trash/c",
        "/top/a/.trash",
    ]);
    assert_eq!(
        without_ignored(change, Path::new("/top"), IGNORED),
        Some(named(&["/top/kept"]))
    );
}

#[test]
fn a_change_that_names_only_ignored_paths_is_no_change() {
    let change = named(&["/top/.own/a", "/top/.trash/b"]);
    assert_eq!(without_ignored(change, Path::new("/top"), IGNORED), None);
}

#[test]
fn a_name_above_the_watched_folder_counts_only_for_the_folders_ignored_anywhere() {
    let in_a_trash = named(&["/disk/.trash/album/a"]);
    assert_eq!(
        without_ignored(in_a_trash.clone(), Path::new("/disk/.trash/album"), IGNORED),
        Some(in_a_trash),
        "a folder opened on purpose inside a trash is watched like any other"
    );
    let in_an_own = named(&["/disk/.own/album/a"]);
    assert_eq!(
        without_ignored(in_an_own, Path::new("/disk/.own/album"), IGNORED),
        None
    );
}

#[test]
fn everything_stays_everything_and_nothing_is_ignored_without_names() {
    assert_eq!(
        without_ignored(Change::Everything, Path::new("/top"), IGNORED),
        Some(Change::Everything)
    );
    let change = named(&["/top/.own/a", "/top/.trash/b"]);
    assert_eq!(
        without_ignored(change.clone(), Path::new("/top"), IgnoredFolders::NONE),
        Some(change)
    );
}

#[test]
fn a_path_outside_the_top_folder_lies_in_no_folder_below_it() {
    assert!(lies_in_a_folder_below(
        Path::new("/top/.trash/a"),
        Path::new("/top"),
        is_trash
    ));
    assert!(!lies_in_a_folder_below(
        Path::new("/other/.trash/a"),
        Path::new("/top"),
        is_trash
    ));
}
