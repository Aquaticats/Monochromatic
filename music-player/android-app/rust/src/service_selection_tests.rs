//! Host tests of the Android service's selected-track opening waits.
//!
//! What:
//! Each test opens a throwaway cache,
//! drives the actor's three-way selected-track answer through a locked cache,
//! an unlock and a keystore that settles locked,
//! and checks the unlock waiters.
//! Why:
//! a Play request and a gain lookup must wait off the main thread for unlock,
//! and "locked for now" must stay different from "nothing opens these bytes".

/// Import the actor state and shared test helpers from the parent module.
use super::*;
/// Import the queued startable request type used by the no-view fill check.
use crate::service::StartableRequest;
/// Import the service handle the start gain lookup drives.
use crate::service::TruePeakService;
/// Import the quiet keystore source type for the actor construction.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreCallOutcome,
    KeystoreSource,
    KeystoreWorkerAnswer,
    noop_answer_sink,
};
/// Import the Android cache identity used to seed and reopen test stores.
use crate::service_run::android_identity;
/// Import filesystem and path types for the throwaway cache folder.
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
/// Import the bounded reply channel used by the waiting requests.
use std::sync::{
    Arc,
    mpsc,
};
/// Import the duration type the manual retry clock is moved by.
use std::time::Duration;

/// Import the shared retry window,
/// clock and answer types.
use truepeak_core::{
    Decision,
    DecisionKind,
    KEYSTORE_RETRY_SPACING,
    KEYSTORE_RETRY_WINDOW,
    KeystoreAnswer,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    UNMEASURED_START_GAIN,
    track_gain_key,
};

/// Secret generation one is seeded with.
const SEED_SECRET: [u8; 32] = [0x55_u8; 32];
/// Plaintext saved selection the tests seal and reopen.
const SEALED_PLAINTEXT: &[u8] = b"content://invented/beta/3\nBeta/Three.mp3";
/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Folder name shared by the test rows.
const ALBUM: &str = "Album";
/// File name of the one test row.
const TRACK_NAME: &str = "track-00.mp3";
/// Whole-second modification time shared by the test rows.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Exact decision stored in the seeded measurement test.
const TEST_DECISION: Decision = Decision {
    gain: 0.7,
    kind: DecisionKind::FullScanExact,
    measured_peak: 0.9,
    duration_secs: 210.5,
};

/// Disposable scratch folder under the crate's target directory.
struct Scratch(PathBuf);

/// Create a unique scratch folder and remove it when dropped.
impl Scratch {
    /// Create a fresh folder named after `label` and this process.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("service-selection-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch folder created");
        return Scratch(dir);
    }

    /// Borrow the scratch folder's path.
    fn path(&self) -> &Path {
        return &self.0;
    }
}

/// Remove the scratch folder when the test ends.
impl Drop for Scratch {
    /// Delete the scratch folder and its synthetic cache files.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Count the `gen-` directories under one cache root.
fn generation_count(cache_dir: &Path) -> usize {
    let mut count: usize = 0;
    let Ok(entries) = fs::read_dir(cache_dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("gen-") {
            count += 1;
        }
    }
    return count;
}

/// Build one metadata row for the selection tests.
fn one_row() -> PrivacyCacheListed {
    return PrivacyCacheListed {
        folder: vec![ALBUM.to_owned()],
        name: TRACK_NAME.to_owned(),
        size: 3_000_000,
        mtime_ns: BASE_MTIME_NS,
        btime_ns: None,
    };
}

/// Seed one cache generation with `secret`,
/// optionally one measurement and no locks,
/// and return the sealed selection bytes from that generation.
fn seed_cache_with_sealed_selection(
    cache_root: &Path,
    secret: [u8; 32],
    seed_measurement: bool,
) -> Vec<u8> {
    let rows: [PrivacyCacheListed; 1] = [one_row()];
    let mut library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("seeded cache opens");
    let unlocked = library
        .unlock(&rows, KeystoreAnswer::Opened(secret), &mut |_| return None)
        .expect("seeded cache unlocks");
    assert_eq!(unlocked.opened, truepeak_core::PrivacyCacheOpened::Keystore);
    if seed_measurement {
        let clusters = library.clusters(&rows);
        library.put_measurement(&rows, &clusters, 0, 0x4242_u128, TEST_DECISION, 0);
    }
    let sealed: Vec<u8> = library
        .seal_session_selected(SEALED_PLAINTEXT)
        .expect("the seeded generation seals the selection");
    library.save().expect("seeded generation is saved");
    return sealed;
}

/// Build a manual-clock actor over the cache root with an initially unknown keystore.
fn locked_actor(cache_root: &Path) -> (ActorState, KeystoreRetryClock) {
    let library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("test cache reopens");
    let clock = KeystoreRetryClock::manual();
    let actor = ActorState::new(
        Some(library),
        KeystoreAnswer::Unreachable,
        false,
        KeystoreSource::constant(KeystoreAnswer::Unreachable),
        clock.clone(),
        noop_answer_sink(),
    );
    return (actor, clock);
}

/// Feed the service's first quiet keystore answer into the actor without a worker thread.
fn feed_initial_answer(
    actor: &mut ActorState,
    answer: KeystoreAnswer,
) {
    actor.keystore_initial_pending = Some(1);
    actor.receive_keystore_initial_answer(1, answer);
}

/// A locked cache keeps the open request waiting,
/// and the keystore answer unlocks and opens it.
#[test]
fn a_locked_selection_waits_and_opens_when_the_keystore_answers() {
    let scratch = Scratch::new("locked-then-unlocked");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, _clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    assert!(
        open_rx.try_recv().is_err(),
        "a locked cache keeps the waiting open request pending"
    );
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    assert!(
        unlock_rx.try_recv().is_err(),
        "the unlock waiter is pending too"
    );
    feed_initial_answer(&mut actor, KeystoreAnswer::Opened(SEED_SECRET));
    let opened = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the unlock answers the waiting open request");
    match opened {
        SelectedOpenState::Opened(plaintext) => assert_eq!(plaintext, SEALED_PLAINTEXT),
        SelectedOpenState::Locked => panic!("the unlocked cache reported its selection as locked"),
        SelectedOpenState::Unusable => {
            panic!("the unlocked cache could not open its own sealed selection")
        }
    }
    assert!(
        unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter is answered"),
        "the unlock waiter learns the cache is unlocked"
    );
    let (after_tx, after_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(after_tx);
    assert!(
        after_rx
            .try_recv()
            .expect("a waiter after unlock answers true at once"),
        "a later unlock waiter answers true at once"
    );
    let (after_open_tx, after_open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(SEALED_PLAINTEXT.to_vec(), true, after_open_tx);
    let after_open = after_open_rx
        .try_recv()
        .expect("an open request after unlock ends at once");
    assert!(
        matches!(after_open, SelectedOpenState::Unusable),
        "plain bytes after unlock answer unusable without waiting"
    );
    assert!(
        matches!(
            actor.selected_open_state(SEALED_PLAINTEXT),
            SelectedOpenState::Unusable
        ),
        "plain bytes no generation sealed are the unusable answer once unlocked"
    );
}

/// A keystore that settles Lost answers waiting requests with the locked answer and later waits at once.
#[test]
fn a_keystore_that_settles_lost_answers_waiting_requests_locked() {
    let scratch = Scratch::new("locked-lost");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, _clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed.clone(), true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    feed_initial_answer(&mut actor, KeystoreAnswer::Lost);
    let reason = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("a final keystore answer releases the waiting open request");
    assert!(
        matches!(reason, SelectedOpenState::Locked),
        "the cache stayed locked after the final answer"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter is answered"),
        "the open waiter's unlock answer is false after the final lost answer"
    );
    let (later_tx, later_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, later_tx);
    let later = later_rx
        .try_recv()
        .expect("a request after the final answer ends at once");
    assert!(
        matches!(later, SelectedOpenState::Locked),
        "a settled locked cache answers locked at once"
    );
    let (settled_tx, settled_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(settled_tx);
    assert!(
        !settled_rx
            .try_recv()
            .expect("an unlock waiter after the final answer ends at once"),
        "an unlock waiter after the final answer answers false at once"
    );
}

/// An unreachable keystore that uses up the shared retry window answers waiting requests locked.
#[test]
fn an_exhausted_retry_window_answers_waiting_requests_locked() {
    let scratch = Scratch::new("locked-window");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed.clone(), true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    feed_initial_answer(&mut actor, KeystoreAnswer::Unreachable);
    assert!(
        open_rx.try_recv().is_err(),
        "an unreachable answer before the window ends keeps the request waiting"
    );
    let (later_open_tx, later_open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed.clone(), true, later_open_tx);
    assert!(
        later_open_rx.try_recv().is_err(),
        "a request during the retry window waits for the window"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    let reason = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the exhausted window releases the waiting open request");
    assert!(
        matches!(reason, SelectedOpenState::Locked),
        "the cache stayed locked when the retry window ended"
    );
    let later_reason = later_open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the exhausted window releases the later open request too");
    assert!(
        matches!(later_reason, SelectedOpenState::Locked),
        "the later request also ends locked at the window end"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter is answered"),
        "the open waiter's unlock answer is false after the retry window ends"
    );
}

/// A non-waiting open request reports a locked cache at once instead of holding its reply.
#[test]
fn a_non_waiting_open_reports_locked_at_once() {
    let scratch = Scratch::new("non-waiting");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, _clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, false, open_tx);
    let state = open_rx
        .try_recv()
        .expect("a non-waiting open request answers immediately");
    assert!(
        matches!(state, SelectedOpenState::Locked),
        "the locked cache reports locked at once"
    );
}

/// A gain lookup before any view registers waits for unlock,
/// then finds the cached measurement.
#[test]
fn a_gain_lookup_before_any_view_finds_the_cached_gain_after_unlock() {
    let scratch = Scratch::new("gain-before-view");
    let cache_root = scratch.path().join("peak-cache");
    let _sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, true);
    let (mut actor, _clock) = locked_actor(&cache_root);
    let (wait_tx, wait_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(wait_tx);
    assert!(
        wait_rx.try_recv().is_err(),
        "the gain lookup waits for the unlock before any view exists"
    );
    feed_initial_answer(&mut actor, KeystoreAnswer::Opened(SEED_SECRET));
    assert!(
        wait_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the keystore answer releases the gain lookup"),
        "the gain lookup learns the cache unlocked"
    );
    assert!(
        actor.views.is_empty(),
        "no library view registered before the gain lookup"
    );
    let found = actor
        .get(UNIT, &one_row())
        .expect("the cache lookup before any view finds the measured track");
    assert_eq!(
        found.gain, TEST_DECISION.gain,
        "the cached gain answers the start while its file opens"
    );
}

/// A start's gain lookup waits on the service handle for unlock,
/// then answers from the cache.
#[test]
fn a_start_gain_lookup_waits_for_unlock_then_answers_from_the_cache() {
    let scratch = Scratch::new("start-gain-wait");
    let cache_root = scratch.path().join("peak-cache");
    let _sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, true);
    let service = TruePeakService::open_with_source(
        cache_root.to_string_lossy().into_owned(),
        KeystoreSource::constant(KeystoreAnswer::Opened(SEED_SECRET)),
        None,
    );
    assert!(
        service.await_unlocked(),
        "the start gain lookup waits on the service handle for unlock"
    );
    let gain = service
        .get(UNIT.to_owned(), one_row())
        .expect("the start gain lookup finds the cached gain after unlock")
        .gain;
    assert_eq!(
        gain, TEST_DECISION.gain,
        "the start gain lookup waits for unlock and returns the cached gain"
    );
}

/// A lookup whose measurement cannot run answers the unknown-level start gain,
/// not the ceiling.
#[test]
fn a_failed_gain_lookup_answers_the_unknown_level_start_gain() {
    let scratch = Scratch::new("failed-gain-lookup");
    let cache_root = scratch.path().join("peak-cache");
    let service = TruePeakService::open_with_source(
        cache_root.to_string_lossy().into_owned(),
        KeystoreSource::constant(KeystoreAnswer::Opened(SEED_SECRET)),
        None,
    );
    let gain: f32 = crate::service_jni_support::resolve_and_cache(
        &service,
        -1,
        UNIT.to_owned(),
        one_row(),
        false,
    );
    assert_eq!(
        gain.to_bits(),
        UNMEASURED_START_GAIN.to_bits(),
        "a failed lookup leaves the song at the unknown-level start gain"
    );
}

/// A startable saved track ignored before any view exists is filled from the cache after a view registers.
#[test]
fn a_measured_saved_track_fills_after_the_first_view_registers() {
    let scratch = Scratch::new("gain-table-saved");
    let cache_root = scratch.path().join("peak-cache");
    let _sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, true);
    let (mut actor, _clock) = locked_actor(&cache_root);
    feed_initial_answer(&mut actor, KeystoreAnswer::Opened(SEED_SECRET));
    assert!(
        actor.unlocked,
        "the keystore answer unlocked the seeded generation"
    );
    let saved_address: String = "content://invented/beta/3".to_owned();
    actor.set_startable_request(StartableRequest {
        saved: Some(saved_address.clone()),
        playing_page: None,
        open_page: None,
        visible_page: Vec::new(),
        visible_search: Vec::new(),
    });
    actor.run_gain_table_step();
    let rows: [PrivacyCacheListed; 1] = [one_row()];
    let payload = crate::service_views::ViewPayload {
        unit: UNIT.to_owned(),
        listed: rows.to_vec(),
        uris: vec![saved_address.clone()],
        pages: vec!["folder:Album".to_owned()],
        opener: None,
        walk_follows: false,
    };
    let _ = actor.register_view(payload);
    while actor.has_pending_gain_fill() {
        actor.run_gain_table_step();
    }
    assert_eq!(
        actor.gain_table_reader.gain(track_gain_key(&saved_address)),
        Some(TEST_DECISION.gain),
        "the saved track's cached gain reaches the table after its view registers"
    );
}

/// What:
///     `a_first_keystore_call_that_never_returns_answers_both_waiting_requests_locked_at_the_window`
///     leaves the first quiet ask unanswered and advances the manual clock to the shared window.
/// Why:
///     Before the first keystore answer `keystore_known` is false and no retry schedule exists,
///     so only each waiting request's own deadline can end its wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.openSelectedRequest(sealed, true, openReply);
/// actor.awaitUnlockedRequest(unlockReply);
/// clock.setManual(KEYSTORE_RETRY_WINDOW);
/// actor.pollKeystoreRetry();
/// expect(openReply).toEqual({ kind: "locked" });
/// expect(unlockReply).toBe(false);
/// ```
#[test]
fn a_first_keystore_call_that_never_returns_answers_both_waiting_requests_locked_at_the_window() {
    let scratch = Scratch::new("first-call-never-returns");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    assert_eq!(
        actor.earliest_unlock_wait_deadline(),
        Some(KEYSTORE_RETRY_WINDOW),
        "both waits began at clock zero and share the window deadline"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW - Duration::from_millis(1));
    actor.poll_keystore_retry();
    assert!(
        open_rx.try_recv().is_err(),
        "the open request still waits just before its own window ends"
    );
    assert!(
        unlock_rx.try_recv().is_err(),
        "the unlock waiter still waits just before its own window ends"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    let reason = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the open request answers locked at its own window end");
    assert!(
        matches!(reason, SelectedOpenState::Locked),
        "the open request still reports locked without any keystore answer"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter answers false at its own window end"),
        "the unlock waiter reports the cache is still locked"
    );
}

/// What:
///     `a_retry_call_that_never_returns_answers_both_waiting_requests_locked_at_the_window` starts the retry schedule,
///     leaves attempt one in flight unanswered,
///     and advances to the window.
/// Why:
///     While a retry call is in flight `KeystoreRetry::step` answers `Wait` forever,
///     so the requests' own deadlines must still answer them when the call never returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.receiveInitialAnswer(1, KeystoreAnswer.Unreachable);
/// clock.setManual(KEYSTORE_RETRY_SPACING); actor.pollKeystoreRetry();
/// clock.setManual(KEYSTORE_RETRY_WINDOW); actor.pollKeystoreRetry();
/// expect(openReply).toEqual({ kind: "locked" }); expect(unlockReply).toBe(false);
/// ```
#[test]
fn a_retry_call_that_never_returns_answers_both_waiting_requests_locked_at_the_window() {
    let scratch = Scratch::new("retry-call-never-returns");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    feed_initial_answer(&mut actor, KeystoreAnswer::Unreachable);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    assert!(
        actor.keystore_retry.is_some(),
        "the retry schedule remains active while attempt one has no answer"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW - Duration::from_millis(1));
    actor.poll_keystore_retry();
    assert!(
        open_rx.try_recv().is_err(),
        "the open request waits before its deadline even with a retry in flight"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    let reason = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the open request answers locked at its own window end");
    assert!(
        matches!(reason, SelectedOpenState::Locked),
        "the open request answers locked while the retry call never returns"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter answers false at its own window end"),
        "the unlock waiter answers false while the retry call never returns"
    );
    assert!(
        actor.keystore_retry.is_some(),
        "the unanswered retry attempt stays in flight on the schedule"
    );
}

/// What:
///     `two_waiters_that_began_at_different_times_get_their_own_windows`
///     starts one request at clock zero and the other after one retry spacing.
/// Why:
///     A late request must get its own whole window from when it began to wait,
///     not the first request's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.openSelectedRequest(sealed, true, firstReply);
/// clock.setManual(KEYSTORE_RETRY_SPACING); actor.awaitUnlockedRequest(secondReply);
/// clock.setManual(KEYSTORE_RETRY_WINDOW); actor.pollKeystoreRetry();
/// expect(firstReply).toEqual({ kind: "locked" }); expect(secondReply).not.toBeAnswered();
/// clock.setManual(KEYSTORE_RETRY_WINDOW + KEYSTORE_RETRY_SPACING); actor.pollKeystoreRetry();
/// expect(secondReply).toBe(false);
/// ```
#[test]
fn two_waiters_that_began_at_different_times_get_their_own_windows() {
    let scratch = Scratch::new("two-wait-start-times");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (first_tx, first_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, first_tx);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    let (second_tx, second_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(second_tx);
    let second_deadline: Duration = KEYSTORE_RETRY_SPACING + KEYSTORE_RETRY_WINDOW;
    assert_eq!(
        actor.earliest_unlock_wait_deadline(),
        Some(KEYSTORE_RETRY_WINDOW),
        "the earliest deadline is still the first request's window"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    let first_reason = first_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the first request answers locked at its own window end");
    assert!(
        matches!(first_reason, SelectedOpenState::Locked),
        "the first request answers locked at clock five seconds"
    );
    assert!(
        second_rx.try_recv().is_err(),
        "the late request keeps waiting after the first request's window ends"
    );
    assert_eq!(
        actor.earliest_unlock_wait_deadline(),
        Some(second_deadline),
        "the late request's deadline is its own start time plus the whole window"
    );
    clock.set_manual(second_deadline - Duration::from_millis(1));
    actor.poll_keystore_retry();
    assert!(
        second_rx.try_recv().is_err(),
        "the late request still waits just before its own window ends"
    );
    clock.set_manual(second_deadline);
    actor.poll_keystore_retry();
    assert!(
        !second_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the late request answers false at its own window end"),
        "the late request reports the cache stayed locked after its whole window"
    );
}

/// What:
///     `a_late_open_selected_request_gets_its_own_whole_window`
///     starts an unlock waiter at clock zero and an open request after one retry spacing.
/// Why:
///     A selected-open request that begins to wait late must also get its own whole window,
///     not the earlier waiter's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.awaitUnlockedRequest(firstReply);
/// clock.setManual(KEYSTORE_RETRY_SPACING); actor.openSelectedRequest(sealed, true, lateReply);
/// clock.setManual(KEYSTORE_RETRY_WINDOW); actor.pollKeystoreRetry();
/// expect(firstReply).toBe(false); expect(lateReply).not.toBeAnswered();
/// clock.setManual(KEYSTORE_RETRY_WINDOW + KEYSTORE_RETRY_SPACING); actor.pollKeystoreRetry();
/// expect(lateReply).toEqual({ kind: "locked" });
/// ```
#[test]
fn a_late_open_selected_request_gets_its_own_whole_window() {
    let scratch = Scratch::new("late-open-start-time");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (first_tx, first_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(first_tx);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    let (late_tx, late_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, late_tx);
    let late_deadline: Duration = KEYSTORE_RETRY_SPACING + KEYSTORE_RETRY_WINDOW;
    assert_eq!(
        actor.earliest_unlock_wait_deadline(),
        Some(KEYSTORE_RETRY_WINDOW),
        "the earliest deadline is still the first waiter's window"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert!(
        !first_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the first waiter answers false at its own window end"),
        "the first waiter reports the cache stayed locked"
    );
    assert!(
        late_rx.try_recv().is_err(),
        "the late open request keeps waiting after the first waiter's window ends"
    );
    assert_eq!(
        actor.earliest_unlock_wait_deadline(),
        Some(late_deadline),
        "the late open request's deadline is its own start time plus the whole window"
    );
    clock.set_manual(late_deadline - Duration::from_millis(1));
    actor.poll_keystore_retry();
    assert!(
        late_rx.try_recv().is_err(),
        "the late open request still waits just before its own window ends"
    );
    clock.set_manual(late_deadline);
    actor.poll_keystore_retry();
    let late_reason = late_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the late open request answers locked at its own window end");
    assert!(
        matches!(late_reason, SelectedOpenState::Locked),
        "the late open request answers locked after its own whole window"
    );
}

/// What:
///     `an_unlock_just_before_the_window_ends_answers_waiters_unlocked`
///     feeds an `Opened` answer one millisecond before the shared window ends.
/// Why:
///     An unlock before a waiting request's deadline must win over the timeout,
///     leaving later requests answered at once from the unlocked cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.openSelectedRequest(sealed, true, openReply); actor.awaitUnlockedRequest(unlockReply);
/// clock.setManual(KEYSTORE_RETRY_WINDOW - 1ms);
/// actor.receiveInitialAnswer(1, KeystoreAnswer.Opened(secret));
/// expect(openReply.kind).toBe("opened"); expect(unlockReply).toBe(true);
/// ```
#[test]
fn an_unlock_just_before_the_window_ends_answers_waiters_unlocked() {
    let scratch = Scratch::new("unlock-before-window");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    clock.set_manual(KEYSTORE_RETRY_WINDOW - Duration::from_millis(1));
    feed_initial_answer(&mut actor, KeystoreAnswer::Opened(SEED_SECRET));
    let opened = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the early unlock answers the open request");
    match opened {
        SelectedOpenState::Opened(plaintext) => assert_eq!(plaintext, SEALED_PLAINTEXT),
        SelectedOpenState::Locked => panic!("an unlock before the window must not answer locked"),
        SelectedOpenState::Unusable => {
            panic!("the unlocked generation could not open its own selection")
        }
    }
    assert!(
        unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the early unlock answers the unlock waiter"),
        "the unlock waiter learns the cache unlocked before its deadline"
    );
    assert!(
        actor.pending_selection_opens.is_empty() && actor.pending_unlock_waiters.is_empty(),
        "no wait remains pending after the early unlock"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    let (after_tx, after_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(after_tx);
    assert!(
        after_rx
            .try_recv()
            .expect("a request after the early unlock answers at once"),
        "a later request sees the cache unlocked without waiting"
    );
}

/// What:
///     `an_unlock_after_the_window_ends_still_unlocks_and_later_requests_answer_at_once`
///     lets the initial answer arrive after the waiting requests already answered locked.
/// Why:
///     A late keystore answer must still unlock the cache as today,
///     and each request made after that unlock must be answered at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clock.setManual(KEYSTORE_RETRY_WINDOW); actor.pollKeystoreRetry();
/// actor.receiveInitialAnswer(1, KeystoreAnswer.Opened(secret));
/// expect(actor.unlocked).toBe(true); expect(laterOpen).toEqual({ kind: "opened", ... });
/// ```
#[test]
fn an_unlock_after_the_window_ends_still_unlocks_and_later_requests_answer_at_once() {
    let scratch = Scratch::new("unlock-after-window");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed.clone(), true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert!(
        matches!(
            open_rx
                .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
                .expect("the open request answered locked at the window"),
            SelectedOpenState::Locked
        ),
        "the first open request answered locked before the late answer"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter answered false at the window"),
        "the first unlock waiter answered false before the late answer"
    );
    feed_initial_answer(&mut actor, KeystoreAnswer::Opened(SEED_SECRET));
    assert!(
        actor.unlocked,
        "a keystore answer after the waiting window still unlocks the cache"
    );
    let (later_open_tx, later_open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, later_open_tx);
    let later_open = later_open_rx
        .try_recv()
        .expect("an open request after the late unlock answers at once");
    match later_open {
        SelectedOpenState::Opened(plaintext) => assert_eq!(plaintext, SEALED_PLAINTEXT),
        SelectedOpenState::Locked => panic!("the unlocked cache answered a later request locked"),
        SelectedOpenState::Unusable => {
            panic!("the unlocked cache could not open its sealed selection")
        }
    }
    let (later_unlock_tx, later_unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(later_unlock_tx);
    assert!(
        later_unlock_rx
            .try_recv()
            .expect("an unlock waiter after the late unlock answers at once"),
        "a later unlock waiter sees the unlocked cache without waiting"
    );
}

/// What:
///     `a_retry_answer_after_the_window_still_unlocks_the_cache`
///     lets attempt one answer `Opened` after its waiting requests timed out.
/// Why:
///     An unanswered retry call that finally returns after the wait window
///     must still take the normal unlock path and serve later requests at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// actor.receiveRetryAnswer(1, KeystoreAnswer.Opened(secret));
/// expect(actor.unlocked).toBe(true);
/// expect(laterAwait).toBe(true);
/// ```
#[test]
fn a_slow_keystore_call_keeps_the_selection_waiting_and_opens_it_when_answered() {
    let scratch = Scratch::new("slow-call-selection");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let library = PrivacyCacheLibrary::open(&cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("test cache reopens");
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let calls_by_source = Arc::clone(&calls);
    let source = KeystoreSource::callback_with_outcomes(move || {
        let call = calls_by_source.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if call == 0 {
            return KeystoreCallOutcome {
                answer: KeystoreAnswer::Unreachable,
                still_running: true,
            };
        }
        return KeystoreCallOutcome::finished(KeystoreAnswer::Opened(SEED_SECRET));
    });
    let (answer_tx, answer_rx) = mpsc::channel();
    let sink: KeystoreAnswerSink = Arc::new(move |worker: KeystoreWorkerAnswer| {
        let _ = answer_tx.send(worker);
    });
    let clock = KeystoreRetryClock::manual();
    let mut actor = ActorState::new(
        Some(library),
        KeystoreAnswer::Unreachable,
        false,
        source,
        clock.clone(),
        sink,
    );
    actor.keystore_initial_pending = Some(1);
    actor.receive_keystore_initial_outcome(
        1,
        KeystoreCallOutcome {
            answer: KeystoreAnswer::Unreachable,
            still_running: true,
        },
    );
    let rows = [one_row()];
    let payload = crate::service_views::ViewPayload {
        unit: UNIT.to_owned(),
        listed: rows.to_vec(),
        uris: vec![String::new()],
        pages: vec!["folder:Album".to_owned()],
        opener: None,
        walk_follows: true,
    };
    assert!(!actor.register_view(payload));
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    assert!(
        open_rx.try_recv().is_err(),
        "the request waits while the slow call runs"
    );
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    let retry = answer_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the retry call ran");
    match retry {
        KeystoreWorkerAnswer::Retry {
            attempt,
            outcome,
        } => actor.receive_keystore_retry_outcome(attempt, outcome),
        _ => panic!("a retry answer was expected"),
    }
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation past the window while the call runs"
    );
    assert!(!actor.unlocked);
    assert!(
        open_rx.try_recv().is_err(),
        "the saved-track request still waits past the window"
    );
    let _ = actor.get(UNIT, &rows[0]);
    assert_eq!(
        generation_count(&cache_root),
        1,
        "a lookup past the window rolls nothing while the call runs"
    );
    actor.poll_keystore_retry();
    let late = answer_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the late call ran");
    match late {
        KeystoreWorkerAnswer::Late {
            attempt,
            outcome,
        } => actor.receive_keystore_late_answer(attempt, outcome),
        _ => panic!("a late answer was expected"),
    }
    assert!(actor.unlocked, "the late Opened answer unlocks the cache");
    assert_eq!(
        actor.opened,
        Some(truepeak_core::PrivacyCacheOpened::Keystore)
    );
    assert_eq!(generation_count(&cache_root), 1, "nothing was rolled");
    let opened = open_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the late answer answers the waiting saved-track request");
    match opened {
        SelectedOpenState::Opened(plaintext) => assert_eq!(plaintext, SEALED_PLAINTEXT),
        SelectedOpenState::Locked => {
            panic!("the saved-track request was answered Locked too early")
        }
        SelectedOpenState::Unusable => {
            panic!("the unlocked cache could not open its own sealed selection")
        }
    }
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2);
}

#[test]
fn a_retry_answer_after_the_window_still_unlocks_the_cache() {
    let scratch = Scratch::new("retry-unlock-after-window");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let (mut actor, clock) = locked_actor(&cache_root);
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    feed_initial_answer(&mut actor, KeystoreAnswer::Unreachable);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert!(
        matches!(
            open_rx
                .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
                .expect("the open request answered locked at the window"),
            SelectedOpenState::Locked
        ),
        "the open request answered locked before the retry answer returned"
    );
    assert!(
        !unlock_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the unlock waiter answered false at the window"),
        "the unlock waiter answered false before the retry answer returned"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW + KEYSTORE_RETRY_SPACING);
    actor.receive_keystore_retry_answer(1, KeystoreAnswer::Opened(SEED_SECRET));
    assert!(
        actor.unlocked,
        "a retry answer after the window still unlocks the cache"
    );
    let (later_tx, later_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(later_tx);
    assert!(
        later_rx
            .try_recv()
            .expect("an unlock waiter after the late retry answer answers at once"),
        "a later unlock waiter sees the unlocked cache without waiting"
    );
}

/// What:
///     `the_actor_loop_wakes_at_a_waiting_requests_deadline_without_a_retry_schedule`
///     uses a production clock to check the wake instant the event loop waits on.
/// Why:
///     A waiting request must give the production actor loop an instant to wake at
///     even before any keystore answer starts a retry schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actor.nextKeystoreDeadline()).toBeNull();
/// actor.openSelectedRequest(sealed, true, openReply);
/// expect(actor.nextKeystoreDeadline()).not.toBeNull();
/// ```
#[test]
fn the_actor_loop_wakes_at_a_waiting_requests_deadline_without_a_retry_schedule() {
    let scratch = Scratch::new("wake-deadline");
    let cache_root = scratch.path().join("peak-cache");
    let sealed: Vec<u8> = seed_cache_with_sealed_selection(&cache_root, SEED_SECRET, false);
    let library = PrivacyCacheLibrary::open(&cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("test cache reopens");
    let clock = KeystoreRetryClock::production();
    let mut actor = ActorState::new(
        Some(library),
        KeystoreAnswer::Unreachable,
        false,
        KeystoreSource::constant(KeystoreAnswer::Unreachable),
        clock,
        noop_answer_sink(),
    );
    assert!(
        actor.next_keystore_deadline().is_none(),
        "an idle actor with no retry schedule has no wake instant"
    );
    let (open_tx, open_rx) = mpsc::sync_channel(1);
    actor.open_selected_request(sealed, true, open_tx);
    assert!(
        actor.next_keystore_deadline().is_some(),
        "a waiting selected-open request gives the actor loop a wake instant"
    );
    drop(open_rx);
    actor.pending_selection_opens.clear();
    assert!(
        actor.next_keystore_deadline().is_none(),
        "clearing the selected-open request removes its wake instant"
    );
    let (unlock_tx, unlock_rx) = mpsc::sync_channel(1);
    actor.await_unlocked_request(unlock_tx);
    assert!(
        actor.next_keystore_deadline().is_some(),
        "a waiting unlock request gives the actor loop a wake instant"
    );
    drop(unlock_rx);
}
