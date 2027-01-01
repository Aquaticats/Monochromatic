//! Tests of `music_folder_cache.rs`:
//! where a library's cache folder is and which writer number a running copy holds.
//!
//! Every path is given in under the build directory's test scratch root,
//! so no test reads the real home folder,
//! a real library or the session bus.

use super::*;
use crate::folder_rights_and_links_for_tests::{
    give_listing_back,
    link_to,
    take_listing_away,
};
use crate::refresh_test_support::TempTree;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `HIDDEN` is the test folder name of the hidden cache folder.
/// Why:
/// tests name it once so a rename touches one line.
const HIDDEN: &str = CACHE_FOLDER_NAME;

/// What:
/// `make_folder` creates a folder and every missing parent.
/// Why:
/// each test builds its fixture by naming only the folders it needs.
fn make_folder(path: &Path) {
    std::fs::create_dir_all(path).expect("the fixture folder is created");
}

/// What:
/// `resolved` writes `path` with the folder it is in resolved as the player resolves it,
/// which on Windows puts `\\?\` in front.
/// Why:
/// `cache_folder_for` answers with resolved paths,
/// and the last name stays as written,
/// a link's name included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolved = (p: string) => join(realpathSync(dirname(p)), basename(p));
/// ```
fn resolved(path: &Path) -> PathBuf {
    let above = path.parent().expect("a test path has a folder above it");
    let name = path.file_name().expect("a test path has a name");
    return std::fs::canonicalize(above)
        .expect("the folder above resolves")
        .join(name);
}

/// What:
/// `make_cache` creates a folder holding the hidden cache folder.
/// Why:
/// a cache marker is exactly one folder named `CACHE_FOLDER_NAME`.
fn make_cache(at: &Path) -> PathBuf {
    let cache = at.join(HIDDEN);
    make_folder(&cache);
    return cache;
}

/// What:
/// `relative_to_current_dir` writes `target` as a path relative to the test process's current folder.
/// Why:
/// one test opens a folder by a relative path without changing the shared process folder.
fn relative_to_current_dir(target: &Path) -> PathBuf {
    let current = std::env::current_dir().expect("the test process has a current folder");
    let canonical_target = std::fs::canonicalize(target).expect("the target folder resolves");
    let current_parts: Vec<_> = current.components().collect();
    let target_parts: Vec<_> = canonical_target.components().collect();
    let mut common = 0;
    while common < current_parts.len()
        && common < target_parts.len()
        && current_parts[common] == target_parts[common]
    {
        common += 1;
    }
    let mut relative = PathBuf::new();
    for _ in common..current_parts.len() {
        relative.push("..");
    }
    for component in &target_parts[common..] {
        relative.push(component.as_os_str());
    }
    return relative;
}

/// What:
/// `start_writer_child` starts the test binary again as a real second process,
/// running only the ignored helper that holds a writer number.
/// Why:
/// a lock must be tested against a separate process,
/// whose end releases the lock by itself.
fn start_writer_child(
    app_folder: &Path,
    result_path: &Path,
) -> Child {
    let executable = std::env::current_exe().expect("the test executable path is known");
    return Command::new(executable)
        .arg("--ignored")
        .arg("--nocapture")
        .arg("child_process_holds_writer_number")
        .env("MUSIC_PLAYER_TEST_WRITER_APP_FOLDER", app_folder)
        .env("MUSIC_PLAYER_TEST_WRITER_RESULT", result_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the helper process starts");
}

/// What:
/// `wait_for_child_number` waits with a deadline until the helper process writes the number it holds.
/// Why:
/// the parent must know the child holds its lock before asserting the two numbers differ.
fn wait_for_child_number(
    result_path: &Path,
    child: &mut Child,
) -> u64 {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        if let Ok(text) = std::fs::read_to_string(result_path)
            && let Ok(number) = text.trim().parse::<u64>()
        {
            return number;
        }
        if let Ok(Some(status)) = child.try_wait() {
            panic!("the helper process ended before reporting its number: {status}");
        }
        assert!(
            Instant::now() < deadline,
            "the helper process did not report its number in time"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// `stop_child` kills and reaps a helper process the test started.
/// Why:
/// a killed running copy is the case that proves the operating system releases its lock.
fn stop_child(child: &mut Child) {
    match child.kill() {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => {}
        Err(error) => panic!("could not kill the helper process: {error}"),
    }
    match child.wait() {
        Ok(_) => {}
        Err(error) => panic!("could not reap the helper process: {error}"),
    }
}

/// What:
/// The ignored helper process that holds one writer number and reports it to its parent.
/// Why:
/// the parent starts it as a real second copy and kills it to release the operating system lock.
#[test]
#[ignore = "the parent starts it as a second process and kills it to release the lock"]
fn child_process_holds_writer_number() {
    let Ok(app_folder) = std::env::var("MUSIC_PLAYER_TEST_WRITER_APP_FOLDER") else {
        return;
    };
    let result_path = std::env::var("MUSIC_PLAYER_TEST_WRITER_RESULT")
        .expect("the parent names the child's result file");
    let held = hold_writer_number(Path::new(&app_folder)).expect("the child holds a number");
    std::fs::write(&result_path, held.number().to_string()).expect("the child reports its number");
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
fn the_opened_folder_holds_the_cache_when_no_ancestor_has_one() {
    let tree = TempTree::new("cache-fallback");
    let home = tree.path("home");
    let opened = home.join("Music").join("Artist");
    make_folder(&opened);
    let cache = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(cache, resolved(&opened.join(HIDDEN)));
    assert!(!cache.exists(), "finding a cache creates nothing");
}

#[test]
fn a_cache_in_an_ancestor_is_used_and_nothing_is_created_in_the_opened_folder() {
    let tree = TempTree::new("cache-ancestor");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    let cache = make_cache(&library);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&cache));
    assert!(
        !opened.join(HIDDEN).exists(),
        "the opened folder gets no second cache"
    );
}

#[test]
fn the_topmost_cache_wins_over_one_in_the_opened_folder() {
    let tree = TempTree::new("cache-topmost");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    let top = make_cache(&library);
    let own = make_cache(&opened);
    assert_ne!(top, own);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&top));
}

#[test]
fn a_cache_in_the_home_folder_is_not_used() {
    let tree = TempTree::new("cache-home");
    let home = tree.path("home");
    let opened = home.join("Music").join("Artist");
    make_folder(&opened);
    let home_cache = make_cache(&home);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_ne!(found, resolved(&home_cache));
    assert_eq!(found, resolved(&opened.join(HIDDEN)));
}

#[test]
fn a_cache_above_the_home_folder_is_not_used() {
    let tree = TempTree::new("cache-above-home");
    let home = tree.path("home").join("user");
    let opened = home.join("Music");
    make_folder(&opened);
    let above = make_cache(&tree.root);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_ne!(found, resolved(&above));
    assert_eq!(found, resolved(&opened.join(HIDDEN)));
}

#[test]
fn an_opened_folder_above_the_home_folder_checks_only_itself() {
    let tree = TempTree::new("cache-ancestor-of-home");
    let home = tree.root.join("home").join("user");
    let opened = tree.root.join("home");
    make_folder(&home);
    let own = make_cache(&opened);
    let above = make_cache(&tree.root);
    assert_ne!(own, above);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&own));
}

#[test]
fn an_opened_folder_equal_to_home_checks_only_the_home_folder() {
    let tree = TempTree::new("cache-is-home");
    let home = tree.root.join("home").join("user");
    make_folder(&home);
    let own = make_cache(&home);
    let above = make_cache(&tree.root);
    assert_ne!(own, above);
    let found = cache_folder_for(&home, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&own));
}

#[test]
fn a_file_named_like_the_cache_folder_does_not_count() {
    let tree = TempTree::new("cache-file");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    std::fs::write(library.join(HIDDEN), b"not a folder").expect("the file is written");
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&opened.join(HIDDEN)));
}

#[test]
fn a_symlinked_opened_folder_follows_its_target() {
    let tree = TempTree::new("cache-symlink-opened");
    let home = tree.path("home");
    let real_parent = home.join("Real");
    let real_opened = real_parent.join("Album");
    let link = home.join("Link");
    make_folder(&real_opened);
    let expected = make_cache(&real_parent);
    link_to(&real_opened, &link);
    let found = cache_folder_for(&link, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&expected));
}

#[test]
fn a_symlinked_cache_folder_counts_when_it_points_to_a_folder() {
    let tree = TempTree::new("cache-symlink-hidden");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    let real_cache = tree.path("real-cache");
    make_folder(&real_cache);
    let link_cache = library.join(HIDDEN);
    link_to(&real_cache, &link_cache);
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&link_cache));
}

#[test]
fn a_broken_symlink_named_like_the_cache_folder_does_not_count() {
    let tree = TempTree::new("cache-broken-symlink");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    link_to(&tree.path("missing"), &library.join(HIDDEN));
    let found = cache_folder_for(&opened, &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&opened.join(HIDDEN)));
}

#[test]
fn the_opened_folder_may_be_relative_and_end_with_a_separator() {
    let tree = TempTree::new("cache-relative");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    let expected = make_cache(&library);
    let relative = relative_to_current_dir(&opened);
    let mut text = relative.into_os_string();
    text.push(std::path::MAIN_SEPARATOR_STR);
    let found = cache_folder_for(Path::new(&text), &home).expect("the cache path resolves");
    assert_eq!(found, resolved(&expected));
}

#[test]
fn a_folder_that_cannot_be_listed_still_gives_its_cache_by_name() {
    let tree = TempTree::new("cache-unreadable");
    let home = tree.path("home");
    let library = home.join("Music");
    let opened = library.join("Artist");
    make_folder(&opened);
    let expected = make_cache(&library);
    // The library can still be passed through by name, but it cannot be listed.
    take_listing_away(&library);
    let found = cache_folder_for(&opened, &home);
    give_listing_back(&library);
    assert_eq!(found.expect("the cache path resolves"), resolved(&expected));
}

#[test]
fn the_search_stops_at_the_edge_of_the_drive() {
    let tree = TempTree::new("cache-drive-edge");
    let home = tree.path("home");
    let opened = tree.path("mount").join("a").join("b");
    let boundary = tree.path("mount");
    // What:     The test's drive test compares against a folder path, so the device number it receives is unused.
    // Why:      the fixture creates no folders under this path, so no real device number is readable here.
    let unused_device: u64 = 0;
    let candidates = candidate_folders(&opened, &home, unused_device, |parent, _opened_device| {
        return parent != boundary.as_path();
    });
    assert_eq!(
        candidates,
        vec![
            opened.parent().expect("opened has a parent").to_path_buf(),
            opened
        ]
    );
}

#[test]
fn a_first_start_makes_a_number_kept_in_the_app_folder() {
    let tree = TempTree::new("writer-first");
    let app_folder = tree.path("app");
    let held = hold_writer_number(&app_folder).expect("the first start holds a number");
    assert_eq!(held.lock_path().parent(), Some(app_folder.as_path()));
    assert!(held.lock_path().exists(), "the number's lock file is kept");
    let name = held
        .lock_path()
        .file_name()
        .expect("the lock file has a name")
        .to_string_lossy();
    assert!(name.contains(&format!("{:016x}", held.number())));
}

#[test]
fn a_free_recorded_number_is_reused() {
    let tree = TempTree::new("writer-reuse");
    let app_folder = tree.path("app");
    make_folder(&app_folder);
    let existing = writer_lock_path(&app_folder, 42);
    std::fs::write(&existing, b"").expect("the free lock file is made");
    let held = hold_writer_number(&app_folder).expect("the free number is held");
    assert_eq!(held.number(), 42);
    assert_eq!(held.lock_path(), existing);
}

/// A lock file restored read-only,
/// or left by another account,
/// costs its number and nothing else.
#[test]
fn a_recorded_number_whose_lock_file_cannot_be_opened_is_passed_over() {
    let tree = TempTree::new("writer-unopenable");
    let app_folder = tree.path("app");
    make_folder(&app_folder);
    let locked = writer_lock_path(&app_folder, 42);
    std::fs::write(&locked, b"").expect("the lock file is made");
    let mut permissions = std::fs::metadata(&locked)
        .expect("the lock file")
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&locked, permissions).expect("the lock file is made read-only");
    if std::fs::OpenOptions::new()
        .write(true)
        .open(&locked)
        .is_ok()
    {
        eprintln!("skipped: this account writes into any file, as root does");
        return;
    }
    let held = hold_writer_number(&app_folder).expect("another number is held");
    assert_ne!(held.number(), 42);
}

#[test]
fn a_conflicted_copy_of_a_lock_file_is_ignored() {
    let tree = TempTree::new("writer-conflict");
    let app_folder = tree.path("app");
    make_folder(&app_folder);
    let exact = writer_lock_path(&app_folder, 7);
    let exact_name = exact.file_name().expect("the lock file has a name");
    let conflict_name = format!("{} (conflicted copy)", exact_name.to_string_lossy());
    let conflict = app_folder.join(conflict_name);
    std::fs::write(&conflict, b"").expect("the conflict copy is made");
    let wrong_width = app_folder.join("writer-number-7.lock");
    std::fs::write(&wrong_width, b"").expect("the short-named file is made");
    let held = hold_writer_number(&app_folder).expect("a fresh number is held");
    assert_ne!(held.number(), 7);
    assert_ne!(held.lock_path(), conflict);
    assert_ne!(held.lock_path(), wrong_width);
    assert!(conflict.exists(), "an ignored file is left alone");
    assert!(wrong_width.exists(), "an ignored file is left alone");
}

#[test]
fn only_exact_writer_lock_names_parse() {
    let exact = writer_lock_path(Path::new("app"), 7);
    let exact_name = exact.file_name().expect("the lock path has a name");
    assert_eq!(parse_writer_lock_number(exact_name), Some(7));
    assert_eq!(
        parse_writer_lock_number(std::ffi::OsStr::new("writer-number-7.lock")),
        None
    );
    assert_eq!(
        parse_writer_lock_number(std::ffi::OsStr::new(
            "writer-number-0000000000000007.lock (conflicted copy)"
        )),
        None
    );
    assert_eq!(
        parse_writer_lock_number(std::ffi::OsStr::new("writer-number-000000000000000A.lock")),
        None
    );
}

#[test]
fn an_occupied_number_is_skipped() {
    use std::fs::OpenOptions;
    let tree = TempTree::new("writer-occupied");
    let app_folder = tree.path("app");
    make_folder(&app_folder);
    let occupied_path = writer_lock_path(&app_folder, 99);
    let occupied = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&occupied_path)
        .expect("the occupied lock file is made");
    occupied
        .try_lock()
        .expect("the test holds the occupied lock");
    let held = hold_writer_number(&app_folder).expect("another number is held");
    assert_ne!(held.number(), 99);
    assert_ne!(held.lock_path(), occupied_path);
}

#[test]
fn a_second_running_copy_takes_its_own_number() {
    let tree = TempTree::new("writer-second");
    let app_folder = tree.path("app");
    let result_path = tree.path("child-number");
    let first = hold_writer_number(&app_folder).expect("the first copy holds a number");
    let mut child = start_writer_child(&app_folder, &result_path);
    let second_number = wait_for_child_number(&result_path, &mut child);
    assert_ne!(second_number, first.number());
    stop_child(&mut child);
}

#[test]
fn a_killed_copy_releases_its_number_for_a_later_start() {
    let tree = TempTree::new("writer-killed");
    let app_folder = tree.path("app");
    let result_path = tree.path("child-number");
    let first = hold_writer_number(&app_folder).expect("the first copy holds a number");
    let mut child = start_writer_child(&app_folder, &result_path);
    let second_number = wait_for_child_number(&result_path, &mut child);
    assert_ne!(second_number, first.number());
    stop_child(&mut child);
    let third = hold_writer_number(&app_folder).expect("a later start holds a number");
    assert_eq!(
        third.number(),
        second_number,
        "the killed copy's free number is reused"
    );
    assert_eq!(
        third.lock_path(),
        writer_lock_path(&app_folder, second_number)
    );
}

#[test]
fn each_library_and_file_gets_its_own_state_place() {
    let tree = TempTree::new("state-place");
    let app_folder = tree.path("app");
    let library_a = tree.path("library-a");
    let library_b = tree.path("library-b");
    make_folder(&library_a);
    make_folder(&library_b);
    let facts_a = own_write_state_path(&app_folder, &library_a, "facts");
    let facts_b = own_write_state_path(&app_folder, &library_b, "facts");
    let listening_a = own_write_state_path(&app_folder, &library_a, "listening");
    assert!(facts_a.starts_with(&app_folder));
    assert!(facts_b.starts_with(&app_folder));
    assert!(listening_a.starts_with(&app_folder));
    assert_ne!(facts_a, facts_b);
    assert_ne!(facts_a, listening_a);
}

#[test]
fn the_recorded_position_round_trips_through_the_state_file() {
    let tree = TempTree::new("state-round-trip");
    let app_folder = tree.path("app");
    let library = tree.path("library");
    make_folder(&library);
    assert_eq!(
        load_own_write_position(&app_folder, &library, "facts").expect("missing state reads"),
        None
    );
    let position = OwnWritePosition {
        length: 118,
        last_record: vec![1, 2, 3, 250],
    };
    store_own_write_position(&app_folder, &library, "facts", &position)
        .expect("the state is stored");
    assert_eq!(
        load_own_write_position(&app_folder, &library, "facts").expect("stored state reads"),
        Some(position)
    );
}

#[test]
fn a_matching_length_and_last_record_stay_mine() {
    let recorded = OwnWritePosition {
        length: 10,
        last_record: b"abc".to_vec(),
    };
    assert_eq!(
        own_file_verdict(Some(&recorded), 10, b"abc"),
        OwnFileVerdict::StillMine
    );
}

#[test]
fn a_changed_length_takes_a_new_number() {
    let recorded = OwnWritePosition {
        length: 10,
        last_record: b"abc".to_vec(),
    };
    assert_eq!(
        own_file_verdict(Some(&recorded), 11, b"abc"),
        OwnFileVerdict::TakeNewNumber
    );
}

#[test]
fn a_changed_last_record_takes_a_new_number() {
    let recorded = OwnWritePosition {
        length: 10,
        last_record: b"abc".to_vec(),
    };
    assert_eq!(
        own_file_verdict(Some(&recorded), 10, b"abd"),
        OwnFileVerdict::TakeNewNumber
    );
}

#[test]
fn an_unrecorded_nonempty_file_takes_a_new_number() {
    assert_eq!(
        own_file_verdict(None, 1, b"x"),
        OwnFileVerdict::TakeNewNumber
    );
}

#[test]
fn a_missing_recorded_position_and_empty_file_stay_mine() {
    assert_eq!(own_file_verdict(None, 0, b""), OwnFileVerdict::StillMine);
}
