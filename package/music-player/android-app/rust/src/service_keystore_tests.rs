//! Host tests of the Android cache service's quiet keystore retries.
//!
//! What:
//! Each test builds a throwaway cache beside metadata rows,
//! drives the actor with a scripted quiet keystore source and a manual retry clock,
//! and feeds worker answers back to the actor.
//! Why:
//! design section 8a retries an unreachable keystore quietly before treating it as lost,
//! and these tests prove the retry window,
//! the lock override,
//! the delayed new generation and lookups during retries without sleeping.

/// Import the actor state and shared test helpers from the parent module.
use super::*;
/// Import the quiet keystore source,
/// answer sink and worker answer variants.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreCallOutcome,
    KeystoreSource,
    KeystoreWorkerAnswer,
    noop_answer_sink,
};
/// Import the Android cache identity used to seed and reopen test stores.
use crate::service_run::android_identity;
/// Import the Android view payload type used to register one test view.
use crate::service_views::ViewPayload;
/// Import filesystem and path types for the throwaway cache folder.
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
/// Import atomic counting for how many quiet calls the source ran.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import channels and barriers for deterministic worker answers.
use std::sync::{
    Arc,
    Barrier,
    Mutex,
    mpsc,
};
/// Import thread identity and duration for worker-thread and clock assertions.
use std::thread;
use std::time::Duration;

/// Import the shared retry schedule constants and answer types the actor uses.
use truepeak_core::{
    KEYSTORE_RETRY_SPACING,
    KEYSTORE_RETRY_WINDOW,
    KeystoreAnswer,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
};

/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Folder name shared by the test rows.
const ALBUM: &str = "Album";
/// Base whole-second modification time shared by the test rows.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between consecutive rows' modification times.
const MTIME_STEP_NS: i128 = 2_000_000_000;
/// Exact decision stored in the seeded measurement test.
const TEST_DECISION: Decision = Decision {
    gain: 0.75,
    kind: DecisionKind::FullScanExact,
    measured_peak: 0.9,
    duration_secs: 210.5,
};
/// Secret generation one is seeded with.
const SEED_SECRET: [u8; 32] = [0x33_u8; 32];

/// Disposable scratch folder under the crate's target directory.
struct Scratch(PathBuf);

/// Create a unique scratch folder and remove it when dropped.
impl Scratch {
    /// Create a fresh folder named after `label` and this process.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("service-keystore-{label}-{}", std::process::id()));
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

/// Build `count` metadata rows in one album folder.
fn rows_for(count: usize) -> Vec<PrivacyCacheListed> {
    let mut rows: Vec<PrivacyCacheListed> = Vec::with_capacity(count);
    for index in 0..count {
        rows.push(PrivacyCacheListed {
            folder: vec![ALBUM.to_owned()],
            name: format!("track-{index:02}.mp3"),
            size: 3_000_000 + index as u64,
            mtime_ns: BASE_MTIME_NS + index as i128 * MTIME_STEP_NS,
            btime_ns: None,
        });
    }
    return rows;
}

/// Build a view payload whose rows need no descriptor opener.
fn payload_of(rows: &[PrivacyCacheListed]) -> ViewPayload {
    return ViewPayload {
        unit: UNIT.to_owned(),
        listed: rows.to_vec(),
        uris: vec![String::new(); rows.len()],
        pages: vec!["folder:Album".to_owned(); rows.len()],
        opener: None,
        walk_follows: false,
    };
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

/// Seed generation one with a secret and optionally one measurement and time locks.
fn seed_generation(
    cache_root: &Path,
    rows: &[PrivacyCacheListed],
    secret: [u8; 32],
    seed_measurement: bool,
    write_locks: bool,
) {
    let mut library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("seeded cache opens");
    let unlocked = library
        .unlock(rows, KeystoreAnswer::Opened(secret), &mut |_| return None)
        .expect("seeded cache unlocks");
    assert_eq!(unlocked.opened, PrivacyCacheOpened::Keystore);
    if seed_measurement && !rows.is_empty() {
        let clusters = library.clusters(rows);
        library.put_measurement(rows, &clusters, 0, 0x4242_u128, TEST_DECISION, 0);
    }
    if write_locks {
        let fresh = vec![true; rows.len()];
        let contents = vec![None; rows.len()];
        library
            .relock(rows, &fresh, &contents)
            .expect("seeded time locks are written");
    }
    library.save().expect("seeded generation is saved");
}

/// Build actor state with a scripted source and a channel receiving worker answers.
fn actor_with_source(
    cache_root: &Path,
    source: KeystoreSource,
    clock: KeystoreRetryClock,
) -> (ActorState, mpsc::Receiver<KeystoreWorkerAnswer>) {
    let library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("test cache reopens");
    let (answer_tx, answer_rx) = mpsc::channel();
    let sink: KeystoreAnswerSink = Arc::new(move |worker: KeystoreWorkerAnswer| {
        let _ = answer_tx.send(worker);
    });
    let actor = ActorState::new(
        Some(library),
        KeystoreAnswer::Unreachable,
        false,
        source,
        clock,
        sink,
    );
    return (actor, answer_rx);
}

/// Receive one worker answer with a short bound.
fn next_worker_answer(receiver: &mpsc::Receiver<KeystoreWorkerAnswer>) -> KeystoreWorkerAnswer {
    return receiver
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("the quiet keystore worker returned an answer");
}

/// Start the actor's first ask and feed its answer back into the actor.
fn start_initial_ask(
    actor: &mut ActorState,
    answers: &mpsc::Receiver<KeystoreWorkerAnswer>,
) {
    actor.begin_initial_keystore_ask();
    let worker = next_worker_answer(answers);
    match worker {
        KeystoreWorkerAnswer::Initial {
            id,
            outcome,
        } => actor.receive_keystore_initial_answer(id, outcome.answer),
        KeystoreWorkerAnswer::Retry {
            ..
        } => panic!("the first answer must be the initial ask"),
        KeystoreWorkerAnswer::Late {
            ..
        }
        | KeystoreWorkerAnswer::Seal {
            ..
        } => panic!("the first answer must be the initial ask"),
    }
}

/// Poll the retry schedule and feed the worker answer back when a call was due.
fn poll_and_answer(
    actor: &mut ActorState,
    answers: &mpsc::Receiver<KeystoreWorkerAnswer>,
) -> bool {
    let before = actor
        .keystore_retry
        .as_ref()
        .map(|retry| return retry.wake_at());
    actor.poll_keystore_retry();
    let after = actor
        .keystore_retry
        .as_ref()
        .map(|retry| return retry.wake_at());
    if before.is_some() && matches!(after, Some(None)) {
        let worker = next_worker_answer(answers);
        match worker {
            KeystoreWorkerAnswer::Retry {
                attempt,
                outcome,
            } => actor.receive_keystore_retry_answer(attempt, outcome.answer),
            KeystoreWorkerAnswer::Initial {
                ..
            } => panic!("a retry poll must produce a retry answer"),
            KeystoreWorkerAnswer::Late {
                ..
            }
            | KeystoreWorkerAnswer::Seal {
                ..
            } => panic!("expected an ask answer"),
        }
        return true;
    }
    return false;
}

/// An unreachable first answer that opens within the window opens the old store without a new generation.
#[test]
fn an_unreachable_keystore_that_opens_within_the_window_opens_the_old_store() {
    let scratch = Scratch::new("opens");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    seed_generation(&cache_root, &rows, SEED_SECRET, true, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let (call_tx, call_rx) = mpsc::channel();
    let (thread_tx, thread_rx) = mpsc::channel();
    let source = KeystoreSource::callback(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        let _ = call_tx.send(call);
        let _ = thread_tx.send(thread::current().id());
        if call == 0 {
            return KeystoreAnswer::Unreachable;
        }
        return KeystoreAnswer::Opened(SEED_SECRET);
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());
    let test_thread = thread::current().id();

    start_initial_ask(&mut actor, &answers);
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation starts at once"
    );
    assert!(!actor.register_view(payload_of(&rows)), "no lock opened");
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "the first quiet call ran once"
    );
    let first_call = call_rx
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("first call event");
    assert_eq!(first_call, 0);

    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Retry {
            attempt,
            outcome,
        } => actor.receive_keystore_retry_answer(attempt, outcome.answer),
        KeystoreWorkerAnswer::Initial {
            ..
        } => panic!("expected a retry answer"),
        KeystoreWorkerAnswer::Late {
            ..
        }
        | KeystoreWorkerAnswer::Seal {
            ..
        } => panic!("expected an ask answer"),
    }
    assert_eq!(
        generation_count(&cache_root),
        1,
        "the retry answer opened the old store without starting a new generation"
    );
    assert!(actor.unlocked, "the store opened from the retry answer");
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::Keystore));
    assert_eq!(actor.get(UNIT, &rows[0]), Some(TEST_DECISION));
    assert!(calls.load(Ordering::SeqCst) >= 2, "a retry call ran");
    let mut worker_ids: Vec<thread::ThreadId> = Vec::new();
    while let Ok(thread_id) = thread_rx.recv_timeout(Duration::from_millis(100)) {
        worker_ids.push(thread_id);
    }
    assert!(
        !worker_ids.is_empty()
            && worker_ids
                .iter()
                .all(|thread_id| return *thread_id != test_thread),
        "every quiet keystore call ran off the actor thread"
    );
}

/// An unreachable keystore for the whole window starts a new generation only after it ends.
#[test]
fn an_unreachable_keystore_for_the_whole_window_starts_a_new_generation_after_it() {
    let scratch = Scratch::new("whole-window");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let source = KeystoreSource::callback(move || {
        let _ = source_calls.fetch_add(1, Ordering::SeqCst);
        return KeystoreAnswer::Unreachable;
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());

    start_initial_ask(&mut actor, &answers);
    assert!(!actor.register_view(payload_of(&rows)), "no lock opened");
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation while retrying"
    );

    clock.set_manual(KEYSTORE_RETRY_SPACING);
    assert!(poll_and_answer(&mut actor, &answers), "the first retry ran");
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation during the window"
    );

    clock.set_manual(KEYSTORE_RETRY_WINDOW - Duration::from_millis(1));
    assert!(
        poll_and_answer(&mut actor, &answers),
        "a late retry call ran"
    );
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation starts before the retry window ends"
    );

    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert_eq!(
        generation_count(&cache_root),
        2,
        "the new generation starts once the retry window ends unreachable"
    );
    assert!(actor.unlocked, "the new generation is the working store");
    assert!(
        calls.load(Ordering::SeqCst) >= 2,
        "retries ran during the window"
    );
}

/// A lost retry answer goes on as lost at once rather than waiting for the window to end.
#[test]
fn a_lost_retry_answer_goes_on_as_lost_without_waiting_for_the_window() {
    let scratch = Scratch::new("lost-retry");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let source = KeystoreSource::callback(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        if call == 0 {
            return KeystoreAnswer::Unreachable;
        }
        return KeystoreAnswer::Lost;
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());

    start_initial_ask(&mut actor, &answers);
    assert!(!actor.register_view(payload_of(&rows)), "no lock opened");
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    assert!(
        poll_and_answer(&mut actor, &answers),
        "the retry answered Lost"
    );
    assert!(
        actor.keystore_retry.is_none(),
        "a Lost answer ends the retry window"
    );
    assert_eq!(
        generation_count(&cache_root),
        2,
        "Lost starts the new generation at once"
    );
}

/// A lock that opens the store during retries ends them and prevents any further quiet call.
#[test]
fn a_lock_that_opens_meanwhile_ends_the_retries() {
    let scratch = Scratch::new("lock-ends-retries");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(10);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, true);

    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let (started_tx, started_rx) = mpsc::channel();
    let barrier = Arc::new(Barrier::new(2));
    let worker_barrier = Arc::clone(&barrier);
    let source = KeystoreSource::callback(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        if call == 1 {
            let _ = started_tx.send(());
            let _ = worker_barrier.wait();
        }
        return KeystoreAnswer::Unreachable;
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());

    start_initial_ask(&mut actor, &answers);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    started_rx
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("the retry call started");
    assert!(
        actor.register_view(payload_of(&rows)),
        "the album time lock opened the store"
    );
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::TimeLock));
    barrier.wait();
    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Retry {
            attempt,
            outcome,
        } => actor.receive_keystore_retry_answer(attempt, outcome.answer),
        KeystoreWorkerAnswer::Initial {
            ..
        } => panic!("expected a retry answer"),
        KeystoreWorkerAnswer::Late {
            ..
        }
        | KeystoreWorkerAnswer::Seal {
            ..
        } => panic!("expected an ask answer"),
    }
    let calls_after_lock = calls.load(Ordering::SeqCst);
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        calls_after_lock,
        "the lock ended the retries"
    );
    assert_eq!(
        generation_count(&cache_root),
        1,
        "the lock opened the old store"
    );
}

/// A page lookup during the retries answers without measures and without waiting.
#[test]
fn a_page_lookup_during_the_retries_answers_without_measures_and_without_waiting() {
    let scratch = Scratch::new("lookup-during-retries");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(2);
    seed_generation(&cache_root, &rows, SEED_SECRET, true, false);

    let (started_tx, started_rx) = mpsc::channel();
    let barrier = Arc::new(Barrier::new(2));
    let worker_barrier = Arc::clone(&barrier);
    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let source = KeystoreSource::callback(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        if call == 1 {
            let _ = started_tx.send(());
            let _ = worker_barrier.wait();
        }
        return KeystoreAnswer::Unreachable;
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());

    start_initial_ask(&mut actor, &answers);
    assert!(!actor.register_view(payload_of(&rows)), "no lock opened");
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    started_rx
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("the retry call reached its blocked source");

    let page = actor.get_page_reply(UNIT, &rows, Some((0, 10)));
    assert_eq!(page.decisions.len(), rows.len());
    assert!(
        page.decisions.iter().all(Option::is_none),
        "lookups during retries answer no measure"
    );
    assert!(!page.whole_page, "the locked store claims no whole page");
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation while retrying"
    );

    barrier.wait();
    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Retry {
            attempt,
            outcome,
        } => actor.receive_keystore_retry_answer(attempt, outcome.answer),
        KeystoreWorkerAnswer::Initial {
            ..
        } => panic!("expected a retry answer"),
        KeystoreWorkerAnswer::Late {
            ..
        }
        | KeystoreWorkerAnswer::Seal {
            ..
        } => panic!("expected an ask answer"),
    }
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert_eq!(
        generation_count(&cache_root),
        2,
        "the window ended unreachable"
    );
}

/// Keep the unused no-op sink helper exercised in the test build.
#[test]
fn the_noop_answer_sink_accepts_a_worker_answer() {
    let sink = noop_answer_sink();
    sink(KeystoreWorkerAnswer::Initial {
        id: 1,
        outcome: KeystoreCallOutcome::finished(KeystoreAnswer::Lost),
    });
}

/// A lock-open recovered secret is sealed at once,
/// and the next launch opens through the keystore.
#[test]
fn a_lock_open_seals_its_recovered_secret_without_another_caller_event() {
    let scratch = Scratch::new("lock-push-seal");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(10);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, true);

    let written = Arc::new(Mutex::new(None::<[u8; 32]>));
    let written_by_source = Arc::clone(&written);
    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Lost),
        move |secret| {
            *written_by_source.lock().expect("seal slot") = Some(secret);
            return true;
        },
    );
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock);
    start_initial_ask(&mut actor, &answers);
    assert!(
        actor.register_view(payload_of(&rows)),
        "the time lock opened the old store"
    );
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::TimeLock));

    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Seal {
            attempt,
            secret,
            sealed,
        } => {
            assert!(sealed, "the seal worker wrote the recovered secret");
            assert_eq!(
                secret, SEED_SECRET,
                "the seal worker carried the store secret"
            );
            actor.receive_keystore_seal_finished(attempt, secret, sealed);
        }
        _ => panic!("a lock open must spawn a seal worker without another caller event"),
    }
    assert!(
        actor.pending_reseal.is_none(),
        "a written seal clears the pending secret"
    );
    let sealed_secret = written
        .lock()
        .expect("seal slot")
        .expect("a seal was written");
    assert_eq!(sealed_secret, SEED_SECRET);

    let next_source =
        KeystoreSource::callback(move || return KeystoreAnswer::Opened(sealed_secret));
    let (mut next_actor, next_answers) =
        actor_with_source(&cache_root, next_source, KeystoreRetryClock::manual());
    start_initial_ask(&mut next_actor, &next_answers);
    assert!(
        next_actor.unlocked,
        "the next launch opened the store from the sealed secret"
    );
    assert_eq!(next_actor.opened, Some(PrivacyCacheOpened::Keystore));
}

/// A lock that opens while the first ask is pending also pushes the reseal at once.
#[test]
fn a_lock_open_during_retries_seals_without_waiting_for_another_event() {
    let scratch = Scratch::new("retry-push-seal");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(10);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, true);

    let seal_calls = Arc::new(AtomicUsize::new(0));
    let seal_calls_by_source = Arc::clone(&seal_calls);
    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Unreachable),
        move |_secret| {
            let _ = seal_calls_by_source.fetch_add(1, Ordering::SeqCst);
            return true;
        },
    );
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());
    start_initial_ask(&mut actor, &answers);
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    assert!(
        actor.register_view(payload_of(&rows)),
        "the time lock opened during retries"
    );
    // Whether the seal worker's answer arrived among the retry worker's answer.
    let mut saw_seal: bool = false;
    for _ in 0..2 {
        match next_worker_answer(&answers) {
            KeystoreWorkerAnswer::Seal {
                attempt,
                secret,
                sealed,
            } => {
                actor.receive_keystore_seal_finished(attempt, secret, sealed);
                saw_seal = true;
                break;
            }
            KeystoreWorkerAnswer::Retry {
                ..
            } => {}
            _ => panic!("the lock open must push a seal worker at once"),
        }
    }
    assert!(saw_seal, "the lock open must push a seal worker at once");
    assert_eq!(seal_calls.load(Ordering::SeqCst), 1);
    assert!(actor.pending_reseal.is_none());
}

/// A late Lost answer after the store opened by keystore still pushes the reseal at once.
#[test]
fn a_late_lost_answer_after_keystore_open_requests_a_reseal() {
    let scratch = Scratch::new("late-lost-seal");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, false);

    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Opened(SEED_SECRET)),
        |secret| return secret == SEED_SECRET,
    );
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock);
    start_initial_ask(&mut actor, &answers);
    assert!(actor.unlocked, "the opened answer unlocked the store");
    assert!(
        actor.pending_reseal.is_none(),
        "opening with the stored secret needs no reseal yet"
    );
    actor.apply_keystore_answer(KeystoreAnswer::Lost);
    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Seal {
            attempt,
            secret,
            sealed,
        } => {
            assert_eq!(secret, SEED_SECRET);
            actor.receive_keystore_seal_finished(attempt, secret, sealed);
        }
        _ => panic!("a late Lost answer must push a reseal without another caller event"),
    }
    assert!(actor.pending_reseal.is_none());
}

/// A failed seal is retried after the spacing until the platform writes it.
#[test]
fn a_failed_seal_is_retried_until_it_is_written() {
    let scratch = Scratch::new("seal-retry");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(10);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, true);

    let attempts = Arc::new(AtomicUsize::new(0));
    let attempts_by_source = Arc::clone(&attempts);
    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Lost),
        move |_secret| {
            let attempt = attempts_by_source.fetch_add(1, Ordering::SeqCst);
            return attempt > 0;
        },
    );
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());
    start_initial_ask(&mut actor, &answers);
    assert!(actor.register_view(payload_of(&rows)));
    let first = next_worker_answer(&answers);
    match first {
        KeystoreWorkerAnswer::Seal {
            attempt,
            secret,
            sealed,
        } => {
            assert!(!sealed, "the first seal attempt failed");
            actor.receive_keystore_seal_finished(attempt, secret, sealed);
        }
        _ => panic!("the lock open spawned the first seal attempt"),
    }
    assert!(
        actor.pending_reseal.is_some(),
        "a failed seal keeps the recovered secret"
    );
    assert!(
        actor.reseal_retry_at.is_some(),
        "a failed seal schedules its retry"
    );
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    let second = next_worker_answer(&answers);
    match second {
        KeystoreWorkerAnswer::Seal {
            attempt,
            secret,
            sealed,
        } => {
            assert!(sealed, "the retried seal attempt succeeded");
            actor.receive_keystore_seal_finished(attempt, secret, sealed);
        }
        _ => panic!("the failed seal was retried after the spacing"),
    }
    assert!(
        actor.pending_reseal.is_none(),
        "a written retry clears the pending secret"
    );
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

/// A keystore that keeps refusing is asked less and less often,
/// and a written seal starts the count anew.
#[test]
fn the_wait_doubles_while_seals_keep_failing() {
    let scratch = Scratch::new("seal-wait-doubles");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(10);
    seed_generation(&cache_root, &rows, SEED_SECRET, false, true);
    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Lost),
        |_secret| return false,
    );
    let (mut actor, answers) = actor_with_source(&cache_root, source, KeystoreRetryClock::manual());
    start_initial_ask(&mut actor, &answers);
    assert!(actor.register_view(payload_of(&rows)));
    let mut waits: Vec<Duration> = Vec::new();
    for _ in 0..14 {
        let attempt: u64 = actor.reseal_in_flight.expect("a seal is under way");
        actor.receive_keystore_seal_finished(attempt, SEED_SECRET, false);
        waits.push(actor.reseal_retry_at.expect("a failed seal is tried again"));
        actor.reseal_in_flight = Some(attempt + 1);
    }
    assert_eq!(
        waits[0], KEYSTORE_RETRY_SPACING,
        "the first retry comes soon"
    );
    for (earlier, later) in waits.iter().zip(waits.iter().skip(1)).take(10) {
        assert_eq!(*later, *earlier * 2, "each wait is twice the one before");
    }
    assert_eq!(waits[13], waits[10], "and then stays at the longest");
    actor.receive_keystore_seal_finished(
        actor.reseal_in_flight.expect("a seal is under way"),
        SEED_SECRET,
        true,
    );
    assert_eq!(
        actor.reseal_failures, 0,
        "a written seal starts the count anew"
    );
}

/// A brand-new store seals its new secret at once without another caller event.
#[test]
fn a_new_store_seals_its_new_secret_at_once() {
    let scratch = Scratch::new("new-store-seal");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    let sealed_secret = Arc::new(Mutex::new(None::<[u8; 32]>));
    let sealed_by_source = Arc::clone(&sealed_secret);
    let source = KeystoreSource::callback_with_seal(
        || return KeystoreCallOutcome::finished(KeystoreAnswer::Lost),
        move |secret| {
            *sealed_by_source.lock().expect("seal slot") = Some(secret);
            return true;
        },
    );
    let (mut actor, answers) = actor_with_source(&cache_root, source, KeystoreRetryClock::manual());
    start_initial_ask(&mut actor, &answers);
    assert!(
        actor.register_view(payload_of(&rows)),
        "the new store opened"
    );
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::New));
    let worker = next_worker_answer(&answers);
    match worker {
        KeystoreWorkerAnswer::Seal {
            attempt,
            secret,
            sealed,
        } => actor.receive_keystore_seal_finished(attempt, secret, sealed),
        _ => panic!("a new store must seal its new secret at once"),
    }
    let expected = actor.library.as_ref().expect("library").cache().secret();
    assert_eq!(*sealed_secret.lock().expect("seal slot"), expected);
    assert!(actor.pending_reseal.is_none());
}

/// A slow platform call still running after the retry window is joined until it opens the keystore.
#[test]
fn a_call_still_running_past_the_window_is_joined_until_it_answers() {
    let scratch = Scratch::new("slow-call-past-window");
    let cache_root = scratch.path().join("peak-cache");
    let rows = rows_for(1);
    seed_generation(&cache_root, &rows, SEED_SECRET, true, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let calls_by_source = Arc::clone(&calls);
    let source = KeystoreSource::callback_with_outcomes(move || {
        let call = calls_by_source.fetch_add(1, Ordering::SeqCst);
        if call < 2 {
            return KeystoreCallOutcome {
                answer: KeystoreAnswer::Unreachable,
                still_running: true,
            };
        }
        return KeystoreCallOutcome::finished(KeystoreAnswer::Opened(SEED_SECRET));
    });
    let clock = KeystoreRetryClock::manual();
    let (mut actor, answers) = actor_with_source(&cache_root, source, clock.clone());
    actor.begin_initial_keystore_ask();
    let initial = next_worker_answer(&answers);
    match initial {
        KeystoreWorkerAnswer::Initial {
            id,
            outcome,
        } => actor.receive_keystore_initial_outcome(id, outcome),
        _ => panic!("first ask answers"),
    }
    assert!(
        actor.keystore_call_running,
        "the slow call is still running after its bound"
    );
    clock.set_manual(KEYSTORE_RETRY_SPACING);
    actor.poll_keystore_retry();
    let retry = next_worker_answer(&answers);
    match retry {
        KeystoreWorkerAnswer::Retry {
            attempt,
            outcome,
        } => actor.receive_keystore_retry_outcome(attempt, outcome),
        _ => panic!("the retry joined the slow call"),
    }
    assert!(
        actor.keystore_call_running,
        "the retry still reports the call running"
    );
    clock.set_manual(KEYSTORE_RETRY_WINDOW);
    actor.poll_keystore_retry();
    assert_eq!(
        generation_count(&cache_root),
        1,
        "no new generation while the slow call runs"
    );
    assert!(!actor.unlocked, "the store waits for the slow call");
    actor.poll_keystore_retry();
    let late = next_worker_answer(&answers);
    match late {
        KeystoreWorkerAnswer::Late {
            attempt,
            outcome,
        } => {
            assert!(outcome.answer == KeystoreAnswer::Opened(SEED_SECRET));
            actor.receive_keystore_late_answer(attempt, outcome);
        }
        _ => panic!("a late ask after the window joined the slow call"),
    }
    assert!(
        actor.unlocked,
        "the slow call opened the store through the keystore"
    );
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::Keystore));
    assert_eq!(generation_count(&cache_root), 1);
}
