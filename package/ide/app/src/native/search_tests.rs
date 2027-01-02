//! Search crosses real native key capture,
//!  debounce,
//!  subprocess,
//!  and source-open boundaries.

/// Windows are drawn on the hardware GPU,
///  so the platform is installed before the thread's first window.
use super::gpu_snapshot::install_gpu_platform;
/// Existing timer waits enforce a finite deadline for observable native state.
use super::navigation_tests::row;
/// Reuse the production window and source bindings,
///  not a parallel test-only overlay.
use super::{
    AppWindow,
    State,
    bind_appearance,
    bind_keys,
    bind_viewport,
    navigation,
};
/// Bounded waiting that advances native timers until a state the test checks holds.
use crate::native::waiting_tests::{
    NAVIGATION_UNREACHED,
    Waiting,
};
/// Project boundary creation reads only disposable fixtures.
use ide_app::{
    search::MAX_SEARCH_RECORD,
    workspace::Workspace,
};
/// Buffered writes create the slow content fixture without many small system calls.
use std::io::{
    BufWriter,
    Write,
};
/// Real toolkit key events drive capture before focused input handling.
use slint::{
    ComponentHandle,
    Model,
    SharedString,
    Timer,
    platform::{
        Key,
        WindowEvent,
    },
};
/// Fixture writes never touch shared project state.
use std::{
    cell::RefCell,
    fs,
    path::Path,
    rc::Rc,
    time::{
        Duration,
        Instant,
    },
};

/// The retained timer owns navigation until the test window is released.
pub(super) struct Reader {
    /// Native consumer window,
    ///  including the actual imported search markup.
    pub(super) window: AppWindow,
    /// Source state lets assertions inspect canonical character positions,
    ///  not pixel guesses.
    source: Rc<RefCell<State>>,
    /// Drop ends polling and releases the worker owners.
    _timer: Timer,
}

/// Regex that matches no run of ten letters in the one-letter-line fixture,
///  while making ripgrep scan slowly enough for a partial reply to be observed.
pub(super) const SLOW_CONTENT_QUERY: &str = r"(?:\p{L}{10})";

/// Number of tiny non-matching lines written in each prebuilt block.
///  Many short lines make the content scan spend more time per byte than listing two filenames.
const SLOW_CONTENT_LINES_PER_BLOCK: usize = 4_096;

/// Number of record-limit-sized chunks in the slow content fixture,
///  enough to outlast the native timer period before the final reply replaces the partial one.
const SLOW_CONTENT_CHUNKS: usize = 8;

/// Write a many-line non-matching text file with bounded setup time.
pub(super) fn write_slow_content(path: &Path) {
    let block = "x\n".repeat(SLOW_CONTENT_LINES_PER_BLOCK);
    let clock = Instant::now();
    let file = fs::File::create(path).expect("slow content fixture");
    let mut writer = BufWriter::new(file);
    let target = MAX_SEARCH_RECORD * SLOW_CONTENT_CHUNKS;
    let mut written = 0;
    while written < target {
        writer
            .write_all(block.as_bytes())
            .expect("write slow content");
        written += block.len();
    }
    writer.flush().expect("flush slow content");
    assert!(
        clock.elapsed() < Duration::from_secs(10),
        "slow content fixture took too long to write"
    );
}

/// Bind a source-empty reader so the first successful search result controls initial installation.
pub(super) fn reader(root: &Path) -> Reader {
    let workspace = Workspace::new(root).expect("disposable workspace");
    install_gpu_platform();
    let window = AppWindow::new().expect("native search window");
    let source = Rc::new(RefCell::new(State::new("", None)));
    window.set_source_available(false);
    bind_viewport(&window, &source);
    bind_keys(&window, &source);
    bind_appearance(&window, &source);
    let timer =
        navigation::bind(&window, &source, workspace).expect("navigation and search workers");
    window.show().expect("show native search");
    window.window().take_snapshot().expect("initial layout");
    window.invoke_focus_tree();
    return Reader {
        window,
        source,
        _timer: timer,
    };
}

/// What:
///  Key enum values convert to the toolkit's encoded key text,
///  then press/release events are dispatched.
/// Why:
///  Calling the shortcut callback directly would not test whether the outer FocusScope receives input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// window.dispatchEvent(keydown(key));
/// window.dispatchEvent(keyup(key));
/// ```
fn key(
    window: &AppWindow,
    key: Key,
) {
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: key.into(),
    });
    window.window().dispatch_event(WindowEvent::KeyReleased {
        text: key.into(),
    });
}

/// Two native Shift releases should focus the transient query input from either tree or source.
pub(super) fn open(window: &AppWindow) {
    key(window, Key::Shift);
    key(window, Key::Shift);
    assert!(
        window.get_search_open(),
        "double-Shift did not open the native search overlay"
    );
    window
        .window()
        .take_snapshot()
        .expect("opened overlay layout");
}

/// Search completion means accepted results or a visible diagnostic,
///  not merely elapsed debounce time.
fn query(
    window: &AppWindow,
    raw: &str,
) {
    window.invoke_search_edited(SharedString::from(raw));
    assert!(window.get_search_busy());
    assert_eq!(
        window.get_search_entries().row_count(),
        0,
        "old rows survived a new query"
    );
    {
        let mut waiting = Waiting::eventually();
        while !(!window.get_search_busy()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
}

/// Filename results precede contents;
///  content-only results can move inside the already displayed file.
#[test]
fn native_search_orders_results_filters_contents_and_reveals_source_lines() {
    let fixture = crate::test_scratch::scratch().expect("disposable search project");
    let text = format!("{}needle here\n", "ordinary line\n".repeat(119));
    fs::write(fixture.path().join("needle-file.txt"), &text).expect("matching path and content");
    fs::write(fixture.path().join("other.txt"), "needle in another file")
        .expect("content-only match");
    fs::write(fixture.path().join("[.txt"), "plain text").expect("literal invalid-regex path");
    let reader = reader(fixture.path());
    {
        let mut waiting = Waiting::eventually();
        while !(row(&reader.window, "needle-file.txt").is_some()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    open(&reader.window);
    query(&reader.window, "needle");
    assert_eq!(reader.window.get_search_entries().row_count(), 3);
    assert_eq!(
        reader
            .window
            .get_search_entries()
            .row_data(0)
            .expect("first result")
            .detail,
        "File"
    );
    key(&reader.window, Key::UpArrow);
    assert_eq!(reader.window.get_search_selected(), 2);
    key(&reader.window, Key::DownArrow);
    assert_eq!(reader.window.get_search_selected(), 0);
    key(&reader.window, Key::Return);
    {
        let mut waiting = Waiting::eventually();
        while !(reader.window.get_source_text() == text.as_str()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    assert!(!reader.window.get_search_open());
    let generation = reader.source.borrow().file_generation;
    open(&reader.window);
    query(&reader.window, "%needle");
    let model = reader.window.get_search_entries();
    assert_eq!(model.row_count(), 2);
    let mut found_target = None;
    for index in 0..model.row_count() {
        if model.row_data(index).expect("content row").path == "needle-file.txt" {
            found_target = Some(index);
            break;
        }
    }
    let target = found_target.expect("current file content hit");
    reader.window.invoke_search_choose(target as i32);
    assert_eq!(
        reader.source.borrow().file_generation,
        generation,
        "same-file content hit reloaded source"
    );
    assert_eq!(
        reader.source.borrow().document.position().head,
        "ordinary line\n".chars().count() * 119
    );
    assert!(
        reader.window.get_scroll_y() < 0.0,
        "content line did not scroll into view"
    );
    open(&reader.window);
    query(&reader.window, "[");
    assert_eq!(reader.window.get_search_entries().row_count(), 1);
    assert!(reader.window.get_search_error().contains("Content search"));
    key(&reader.window, Key::Escape);
    assert!(!reader.window.get_search_open());
    assert_eq!(reader.window.get_source_text(), text.as_str());
    reader.window.hide().expect("close search reader");
}

/// Filename rows appear and can be chosen and opened while contents still search,
///  and the window keeps saying Searching until contents finish or the choice closes it.
#[test]
fn filename_rows_are_choosable_while_content_search_is_still_running() {
    let fixture = crate::test_scratch::scratch().expect("disposable streaming search project");
    let text = "x\n";
    let match_name = format!("{SLOW_CONTENT_QUERY}-short.txt");
    fs::write(fixture.path().join(&match_name), text).expect("name fixture");
    write_slow_content(&fixture.path().join("slow.txt"));
    let reader = reader(fixture.path());
    {
        let mut waiting = Waiting::eventually();
        while !(row(&reader.window, match_name.as_str()).is_some()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    open(&reader.window);
    reader
        .window
        .invoke_search_edited(SharedString::from(SLOW_CONTENT_QUERY));
    {
        let mut waiting = Waiting::eventually();
        while reader.window.get_search_entries().row_count() == 0 {
            waiting.step("filename rows did not arrive while contents kept searching");
        }
    }
    assert!(
        reader.window.get_search_busy(),
        "the window stopped saying Searching while contents still ran"
    );
    assert_eq!(
        reader
            .window
            .get_search_entries()
            .row_data(0)
            .expect("partial filename row")
            .path,
        match_name.as_str()
    );
    key(&reader.window, Key::Return);
    {
        let mut waiting = Waiting::eventually();
        while reader.window.get_source_text() != text {
            waiting.step("partial filename row did not open its source");
        }
    }
    assert!(!reader.window.get_search_open());
    reader.window.hide().expect("close streaming search reader");
}

/// An asynchronous open and a later same-file request must not move keyboard focus behind the open overlay.
#[test]
fn pending_file_open_does_not_steal_search_input_focus() {
    let fixture = crate::test_scratch::scratch().expect("disposable pending-open project");
    fs::write(fixture.path().join("pending.txt"), "pending source").expect("source fixture");
    let reader = reader(fixture.path());
    {
        let mut waiting = Waiting::eventually();
        while !(row(&reader.window, "pending.txt").is_some()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    let target = row(&reader.window, "pending.txt").expect("pending source row");
    reader.window.invoke_tree_activate(target);
    open(&reader.window);
    assert!(
        !reader.window.get_source_available(),
        "control requires the source reply to remain pending until after overlay activation"
    );
    {
        let mut waiting = Waiting::eventually();
        while !(reader.window.get_source_text() == "pending source") {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    reader
        .window
        .window()
        .dispatch_event(WindowEvent::KeyPressed {
            text: "n".into(),
        });
    reader
        .window
        .window()
        .dispatch_event(WindowEvent::KeyReleased {
            text: "n".into(),
        });
    assert_eq!(
        reader.window.get_search_query(),
        "n",
        "asynchronous source install stole query focus"
    );
    reader
        .window
        .invoke_tree_activate(row(&reader.window, "pending.txt").expect("current file row"));
    reader
        .window
        .window()
        .dispatch_event(WindowEvent::KeyPressed {
            text: "e".into(),
        });
    reader
        .window
        .window()
        .dispatch_event(WindowEvent::KeyReleased {
            text: "e".into(),
        });
    assert_eq!(
        reader.window.get_search_query(),
        "ne",
        "same-file request stole query focus"
    );
    assert_eq!(reader.window.get_source_text(), "pending source");
    reader.window.invoke_search_dismiss();
    reader.window.hide().expect("close pending-open reader");
}

/// Tree-selected scope stays fixed during a query,
///  and closing invalidates late result publication.
#[test]
fn native_search_scopes_to_tree_directory_and_close_clears_pending_results() {
    let fixture = crate::test_scratch::scratch().expect("disposable scoped project");
    fs::create_dir(fixture.path().join("nested")).expect("nested directory");
    fs::write(fixture.path().join("needle-root.txt"), "needle root").expect("root hit");
    fs::write(
        fixture.path().join("nested/needle-child.txt"),
        "needle child",
    )
    .expect("child hit");
    let reader = reader(fixture.path());
    {
        let mut waiting = Waiting::eventually();
        while !(row(&reader.window, "nested").is_some()) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    reader
        .window
        .invoke_tree_user_focus(row(&reader.window, "nested").expect("directory row"));
    open(&reader.window);
    assert_eq!(reader.window.get_search_scope(), "nested");
    query(&reader.window, "needle");
    assert_eq!(reader.window.get_search_entries().row_count(), 2);
    reader.window.invoke_search_edited("not-present".into());
    reader.window.invoke_search_edited("needle".into());
    key(&reader.window, Key::Escape);
    assert!(!reader.window.get_search_open());
    assert!(!reader.window.get_search_busy());
    let closed = Instant::now();
    {
        let mut waiting = Waiting::eventually();
        while !(closed.elapsed() >= Duration::from_millis(250)) {
            waiting.step(NAVIGATION_UNREACHED);
        }
    }
    assert_eq!(
        reader.window.get_search_entries().row_count(),
        0,
        "closed overlay accepted a late query"
    );
    open(&reader.window);
    // Reopening an already visible overlay must retain its original focus-return destination.
    open(&reader.window);
    assert_eq!(reader.window.get_search_query(), "");
    reader.window.invoke_search_edited("%  ".into());
    assert!(!reader.window.get_search_busy());
    assert_eq!(reader.window.get_search_entries().row_count(), 0);
    reader.window.invoke_search_dismiss();
    assert!(
        reader.window.get_tree_has_focus(),
        "dismiss did not restore tree focus"
    );
    reader.window.hide().expect("close scoped reader");
}
