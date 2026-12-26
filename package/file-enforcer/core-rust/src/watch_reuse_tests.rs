//! What:
//!  Tests that a watch round reuses unchanged rule plans and copies,
//! that a changed metadata stamp forces a fresh read,
//! and that lost events or clock jumps demand a full rescan.
//! Why:
//!  A watch answers one change with the work of one change,
//! but it must never publish from a stale copy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch reuse', () => { it('replans only the rule whose input changed', () => { ... }); });
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `plan_run`,
/// `plan_run_with_cache` from `crate::plan`.
use crate::plan::{
    plan_run,
    plan_run_with_cache,
};
/// Imports `Change`,
/// `Rule`,
/// `RulePlan` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
    RulePlan,
};
/// Imports `test_support` helpers.
use crate::test_support::{
    scratch_dir,
    write_files,
};
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `Observed`,
/// `Planned` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
};
/// Imports `clock_lost` from `crate::watch`.
use crate::watch::clock_lost;
/// Imports `CachedDir`,
/// `CachedFile`,
/// `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::{
    CachedDir,
    CachedFile,
    WatchCache,
};
/// Imports `changed_watched_directories`,
/// `events_lost`,
/// `needs_full_rescan` from `crate::watch_changes`.
use crate::watch_changes::{
    changed_watched_directories,
    events_lost,
    needs_full_rescan,
};
/// Imports notify event kinds.
use notify::event::{
    Flag,
    ModifyKind,
    RemoveKind,
    RenameMode,
};
/// Imports `Event`,
/// `EventKind` from `notify`.
use notify::{
    Event,
    EventKind,
};
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;
/// Imports atomic counters.
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Imports `Duration` from `std::time`.
use std::time::Duration;

/// What:
///  A rule that copies one input to one output and counts its plan calls.
/// Why:
///  Counting calls proves an unchanged rule was answered from the watch cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CopyRule implements Rule { calls = 0; plan(view) { this.calls++; ... } }
/// ```
struct CopyRule {
    /// Rule id.
    id: &'static str,
    /// Input path read through the view.
    input: &'static str,
    /// Output path written by the rule.
    output: &'static str,
    /// Number of times `plan` ran.
    calls: Arc<AtomicUsize>,
}

impl Rule for CopyRule {
    fn id(&self) -> &str {
        return self.id;
    }

    fn kind(&self) -> &str {
        return "copy";
    }

    fn whole_file(&self) -> bool {
        return true;
    }

    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let mut content = view
            .read_bytes_at_most(self.input, u64::MAX)?
            .unwrap_or_default();
        content.extend_from_slice(b"!");
        return Ok(RulePlan {
            changes: vec![Change::Write {
                path: self.output.to_string(),
                content,
                mode: None,
            }],
            outputs: vec![self.output.to_string()],
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}

/// What:
///  The output bytes one rule planned.
/// Why:
///  Comparing planned bytes proves the changed rule regenerated and the unchanged rule kept its plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plannedBytes(report: PlanReport, path: string): Uint8Array
/// ```
fn planned_bytes(
    report: &crate::plan::PlanReport,
    path: &str,
) -> Vec<u8> {
    match report.view.overlay().get(path) {
        Some(Planned::File {
            content,
            ..
        }) => return content.as_ref().clone(),
        _ => panic!("{path} was not planned as a file"),
    }
}

/// What:
///  A change to one input replans only the rule that reads it.
/// Why:
///  This is the saving the watch round makes for unchanged rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('replans only the rule whose input changed', () => { ... });
/// ```
#[test]
fn one_changed_input_replans_only_its_rule() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("a.txt", "a\n"), ("b.txt", "b\n")]);
    let first_calls = Arc::new(AtomicUsize::new(0));
    let second_calls = Arc::new(AtomicUsize::new(0));
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(CopyRule {
            id: "first",
            input: "a.txt",
            output: "out-a.txt",
            calls: first_calls.clone(),
        }),
        Box::new(CopyRule {
            id: "second",
            input: "b.txt",
            output: "out-b.txt",
            calls: second_calls.clone(),
        }),
    ];
    let mut first_report = plan_run_with_cache(dir.path(), &rules, Some(WatchCache::default()));
    assert!(first_report.errors.is_empty(), "{:?}", first_report.errors);
    assert_eq!(first_calls.load(Ordering::SeqCst), 1);
    assert_eq!(second_calls.load(Ordering::SeqCst), 1);
    let mut cache = first_report
        .view
        .take_cache()
        .expect("a cached run keeps a cache");
    let mut second_report = plan_run_with_cache(dir.path(), &rules, Some(cache));
    assert_eq!(first_calls.load(Ordering::SeqCst), 1);
    assert_eq!(second_calls.load(Ordering::SeqCst), 1);
    assert_eq!(planned_bytes(&second_report, "out-a.txt"), b"a\n!".to_vec());
    cache = second_report
        .view
        .take_cache()
        .expect("a cached run keeps a cache");
    std::fs::write(dir.path().join("a.txt"), b"changed a\n").expect("the input is writable");
    let third_report = plan_run_with_cache(dir.path(), &rules, Some(cache));
    assert_eq!(first_calls.load(Ordering::SeqCst), 2);
    assert_eq!(second_calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        planned_bytes(&third_report, "out-a.txt"),
        b"changed a\n!".to_vec()
    );
    assert_eq!(planned_bytes(&third_report, "out-b.txt"), b"b\n!".to_vec());
}

/// What:
///  A changed file is read again even though a copy existed.
/// Why:
///  Serving stale bytes would publish old content after one changed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('does not serve a stale file copy after content changes', () => { ... });
/// ```
#[test]
fn changed_file_content_invalidates_the_copy() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("a.txt", "old\n")]);
    let mut first_view = View::new_cached(dir.path(), WatchCache::default());
    assert_eq!(
        first_view
            .read_bytes_at_most("a.txt", u64::MAX)
            .expect("read succeeds")
            .expect("a file exists"),
        b"old\n".to_vec()
    );
    let cache = first_view.take_cache().expect("the view kept its cache");
    std::fs::write(dir.path().join("a.txt"), b"new and longer\n").expect("the file is writable");
    let mut second_view = View::new_cached(dir.path(), cache);
    assert_eq!(
        second_view
            .read_bytes_at_most("a.txt", u64::MAX)
            .expect("read succeeds")
            .expect("a file exists"),
        b"new and longer\n".to_vec()
    );
}

/// What:
///  A new entry in a listed directory appears in the next cached listing.
/// Why:
///  A stale directory listing would hide a newly created input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('does not serve a stale directory listing', () => { ... });
/// ```
#[test]
fn changed_directory_listing_invalidates_the_copy() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("pkg/one.txt", "1\n")]);
    let mut first_view = View::new_cached(dir.path(), WatchCache::default());
    let first = first_view.list("pkg").expect("the directory is listable");
    assert_eq!(first.len(), 1);
    let cache = first_view.take_cache().expect("the view kept its cache");
    std::fs::write(dir.path().join("pkg/two.txt"), b"2\n").expect("the entry is creatable");
    let mut second_view = View::new_cached(dir.path(), cache);
    let second = second_view.list("pkg").expect("the directory is listable");
    assert_eq!(second.len(), 2, "{second:?}");
    assert!(second.iter().any(|(name, _)| return name == "two.txt"));
}

/// What:
///  A lost event asks for a rescan,
/// and clearing the cache makes the next round read everything.
/// Why:
///  Queue overflow or a replaced folder means no cached fact can be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('rescans after a lost event', () => { ... });
/// ```
#[test]
fn lost_events_require_a_full_rescan() {
    let watched: BTreeSet<PathBuf> = BTreeSet::from([PathBuf::from("/repo/pkg")]);
    let overflow = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert!(events_lost(&Ok(overflow.clone())));
    assert!(needs_full_rescan(&Ok(overflow), &watched));
    let replaced =
        Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(PathBuf::from("/repo/pkg"));
    assert!(!events_lost(&Ok(replaced.clone())));
    assert!(needs_full_rescan(&Ok(replaced.clone()), &watched));
    assert_eq!(
        changed_watched_directories(&Ok(replaced), &watched),
        vec![PathBuf::from("/repo/pkg")]
    );
    let moved = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From)))
        .add_path(PathBuf::from("/repo/pkg"));
    assert!(!events_lost(&Ok(moved.clone())));
    assert!(needs_full_rescan(&Ok(moved), &watched));
    let ordinary = Event::new(EventKind::Modify(ModifyKind::Data(
        notify::event::DataChange::Content,
    )))
    .add_path(PathBuf::from("/repo/pkg/a.txt"));
    assert!(!events_lost(&Ok(ordinary.clone())));
    assert!(!needs_full_rescan(&Ok(ordinary.clone()), &watched));
    assert!(changed_watched_directories(&Ok(ordinary), &watched).is_empty());
    let mut cache = WatchCache {
        config_digest: Some("digest".to_string()),
        ..WatchCache::default()
    };
    cache.clear_all();
    assert!(cache.files.is_empty());
    assert!(cache.dirs.is_empty());
    assert!(cache.rules.is_empty());
    assert!(cache.config_digest.is_none());
}

/// What:
///  A changed nested path drops its cached copy and its own directory's listing while an unrelated file stays.
/// Why:
///  A watch event invalidates the changed path and parent listing even when the metadata stamp still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops the changed path and its parent listing', () => { ... });
/// ```
#[test]
fn changed_paths_invalidate_their_copies_and_parent_listings() {
    let mut cache = WatchCache::default();
    let absent = CachedFile {
        stamp: None,
        observed: Observed::Absent,
        content: None,
        has_markers: false,
    };
    cache.files.insert("pkg/a.txt".to_string(), absent.clone());
    cache.files.insert("other.txt".to_string(), absent);
    let listing = CachedDir {
        stamp: None,
        entries: Vec::new(),
        digest: String::new(),
    };
    cache.dirs.insert("pkg".to_string(), listing.clone());
    cache.dirs.insert(String::new(), listing);
    let mut changed: BTreeSet<String> = BTreeSet::new();
    changed.insert("pkg/a.txt".to_string());
    cache.invalidate_paths(&changed);
    assert!(!cache.files.contains_key("pkg/a.txt"));
    assert!(cache.files.contains_key("other.txt"));
    assert!(!cache.dirs.contains_key("pkg"));
    assert!(cache.dirs.contains_key(""));
}

/// What:
///  A sleep or clock jump is noticed while ordinary ticks are not.
/// Why:
///  Events missed while the machine slept are only found by a fresh read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('treats a clock jump as a lost-event wakeup', () => { ... });
/// ```
#[test]
fn clock_jump_requests_rescan() {
    assert!(clock_lost(
        Duration::from_secs(60),
        Duration::from_millis(500)
    ));
    assert!(clock_lost(
        Duration::from_millis(500),
        Duration::from_secs(60)
    ));
    assert!(!clock_lost(
        Duration::from_millis(500),
        Duration::from_millis(510)
    ));
}

/// What:
///  A plain plan without a watch cache calls every rule on every call.
/// Why:
///  Plans are reused only through a watch cache;
///  the per-run snapshot cache holds copies and listings,
///  never rule plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reuses nothing when no watch cache is given', () => { ... });
/// ```
#[test]
fn plain_plan_reuses_nothing() {
    let dir = scratch_dir();
    write_files(dir.path(), &[("a.txt", "a\n")]);
    let calls = Arc::new(AtomicUsize::new(0));
    let rules: Vec<Box<dyn Rule>> = vec![Box::new(CopyRule {
        id: "first",
        input: "a.txt",
        output: "out.txt",
        calls: calls.clone(),
    })];
    let first = plan_run(dir.path(), &rules);
    assert!(first.errors.is_empty(), "{:?}", first.errors);
    let second = plan_run(dir.path(), &rules);
    assert!(second.errors.is_empty(), "{:?}", second.errors);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
