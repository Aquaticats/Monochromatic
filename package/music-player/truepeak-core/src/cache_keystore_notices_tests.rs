//! What:
//!     Unit tests for the shared keystore notice and ask-once decision.
//! Why:
//!     Every DESIGN 8a notice row must show and go on its stated conditions,
//!     the 2-second boundary must hold from both sides,
//!     and the system ask may happen once per launch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deno test file for cache_keystore_notices.ts
//! ```

/// Import everything the notice decider exposes to its tests.
/// What:
///     `super::*` brings the decider,
/// events,
/// rows,
/// decision and delay into this child test module.
/// Why:
///     Tests drive the same public surface a caller uses while sitting beside the module it tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as notices from "./cache_keystore_notices.ts";
/// ```
use super::*;

/// Build the standard waiting-notice state at time zero.
/// What:
///     `waiting_state` opens a folder,
/// answers `NeedsYou`,
/// and puts rows in `Waiting`,
/// all at elapsed time zero.
/// Why:
///     The waiting-notice tests share these three prerequisite events and
///     differ only in the time they ask or the gone event they send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingState(): KeystoreNoticeDecider { /* apply the three events at 0 */ }
/// ```
fn waiting_state() -> KeystoreNoticeDecider {
    let mut decider = KeystoreNoticeDecider::new();
    let zero = Duration::ZERO;
    decider.observe(KeystoreNoticeEvent::FolderOpened, zero);
    decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        zero,
    );
    decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        zero,
    );
    return decider;
}

/// The waiting-for-keyring notice stays hidden just before 2 s and shows at 2 s.
/// What:
///     `waiting_notice_shows_at_the_two_second_boundary` asserts false at the
///     delay minus one millisecond and true at exactly the delay.
/// Why:
///     The design sets the boundary at 2 s,
/// and both sides prove the timer is neither early nor late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(decider.decide(1999).waitingForKeyring).toBe(false);
/// expect(decider.decide(2000).waitingForKeyring).toBe(true);
/// ```
#[test]
fn waiting_notice_shows_at_the_two_second_boundary() {
    let mut decider = waiting_state();
    let just_before = KEYSTORE_NOTICE_DELAY - Duration::from_millis(1);
    let before_decision = decider.decide(just_before);
    assert!(!before_decision.waiting_for_keyring);
    assert!(!before_decision.shows(KeystoreNotice::WaitingForKeyring));
    let at_delay_decision = decider.decide(KEYSTORE_NOTICE_DELAY);
    assert!(at_delay_decision.waiting_for_keyring);
    assert!(at_delay_decision.shows(KeystoreNotice::WaitingForKeyring));
}

/// The waiting notice needs `NeedsYou`,
/// no opening lock,
/// and rows waiting after folder open.
/// What:
///     `waiting_notice_needs_all_conditions` checks each missing prerequisite
///     separately and expects no notice at the delay.
/// Why:
///     The design row lists all three conditions,
/// so each one must suppress the notice on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(noNeedsYou).toBe(false);
/// expect(withLock).toBe(false);
/// expect(rowsMeasuring).toBe(false);
/// expect(noFolder).toBe(false);
/// ```
#[test]
fn waiting_notice_needs_all_conditions() {
    let at_delay = KEYSTORE_NOTICE_DELAY;

    let mut answered_lost = KeystoreNoticeDecider::new();
    answered_lost.observe(KeystoreNoticeEvent::FolderOpened, Duration::ZERO);
    answered_lost.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Lost),
        Duration::ZERO,
    );
    answered_lost.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        Duration::ZERO,
    );
    assert!(!answered_lost.decide(at_delay).waiting_for_keyring);

    let mut unlocked_by_lock = waiting_state();
    unlocked_by_lock.observe(KeystoreNoticeEvent::LockOpened, Duration::ZERO);
    assert!(!unlocked_by_lock.decide(at_delay).waiting_for_keyring);

    let mut rows_measuring = waiting_state();
    rows_measuring.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        Duration::ZERO,
    );
    assert!(!rows_measuring.decide(at_delay).waiting_for_keyring);

    let mut rows_measured = waiting_state();
    rows_measured.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measured),
        Duration::ZERO,
    );
    assert!(!rows_measured.decide(at_delay).waiting_for_keyring);

    let mut no_folder = KeystoreNoticeDecider::new();
    no_folder.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        Duration::ZERO,
    );
    no_folder.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        Duration::ZERO,
    );
    assert!(!no_folder.decide(at_delay).waiting_for_keyring);
}

/// The waiting notice goes when the secret opens by any route.
/// What:
///     `waiting_notice_goes_when_secret_opens` shows the notice at 2 s and
///     then clears it by `SecretOpened`,
/// a keystore `Opened` answer,
/// and `LockOpened` in turn.
/// Why:
///     The design's Gone-when column names the secret opening without limiting the route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const event of [secretOpened, openedAnswer, lockOpened]) {
///   expect(shownAliceThen(event).waitingForKeyring).toBe(false);
/// }
/// ```
#[test]
fn waiting_notice_goes_when_secret_opens() {
    let mut by_event = waiting_state();
    assert!(by_event.decide(KEYSTORE_NOTICE_DELAY).waiting_for_keyring);
    let cleared_event = by_event.observe(KeystoreNoticeEvent::SecretOpened, KEYSTORE_NOTICE_DELAY);
    assert!(!cleared_event.waiting_for_keyring);

    let mut by_keystore = waiting_state();
    assert!(
        by_keystore
            .decide(KEYSTORE_NOTICE_DELAY)
            .waiting_for_keyring
    );
    let cleared_keystore = by_keystore.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Opened([7_u8; 32])),
        KEYSTORE_NOTICE_DELAY,
    );
    assert!(!cleared_keystore.waiting_for_keyring);

    let mut by_lock = waiting_state();
    assert!(by_lock.decide(KEYSTORE_NOTICE_DELAY).waiting_for_keyring);
    let cleared_lock = by_lock.observe(KeystoreNoticeEvent::LockOpened, KEYSTORE_NOTICE_DELAY);
    assert!(!cleared_lock.waiting_for_keyring);
}

/// Another folder clears the waiting notice and starts its own 2-second wait.
/// What:
///     `waiting_notice_goes_when_another_folder_opens` clears the shown notice
///     on `FolderOpened` and checks it stays hidden until the new folder's own delay passes.
/// Why:
///     The design's Gone-when column names another folder opening,
/// and the Shown-when column times the wait from the folder's open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(decider.observe(folderOpened, 3s).waitingForKeyring).toBe(false);
/// expect(decider.decide(5s - 1ms).waitingForKeyring).toBe(false);
/// expect(decider.decide(5s).waitingForKeyring).toBe(true);
/// ```
#[test]
fn waiting_notice_goes_when_another_folder_opens() {
    let mut decider = waiting_state();
    assert!(decider.decide(KEYSTORE_NOTICE_DELAY).waiting_for_keyring);
    let second_open = Duration::from_secs(3);
    let after_open = decider.observe(KeystoreNoticeEvent::FolderOpened, second_open);
    assert!(!after_open.waiting_for_keyring);
    let second_just_before = second_open + KEYSTORE_NOTICE_DELAY - Duration::from_millis(1);
    assert!(!decider.decide(second_just_before).waiting_for_keyring);
    let second_at_delay = second_open + KEYSTORE_NOTICE_DELAY;
    assert!(decider.decide(second_at_delay).waiting_for_keyring);
}

/// The measuring-again notice shows at 2 s only for an older generation with rows still measuring.
/// What:
///     `measuring_again_shows_at_the_two_second_boundary` checks both sides of the delay,
/// then checks the notice goes when rows are measured and never returns this launch.
/// Why:
///     The design row sets the 2-second delay,
/// the older-generation condition,
///     the measured-rows gone condition,
/// and once per launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // 1999 ms false; 2000 ms true; rowsMeasured clears; second generation still false
/// ```
#[test]
fn measuring_again_shows_at_the_two_second_boundary() {
    let mut decider = KeystoreNoticeDecider::new();
    let zero = Duration::ZERO;
    decider.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        zero,
    );
    decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        zero,
    );
    let just_before = KEYSTORE_NOTICE_DELAY - Duration::from_millis(1);
    let before_decision = decider.decide(just_before);
    assert!(!before_decision.measuring_again);
    assert!(!before_decision.shows(KeystoreNotice::MeasuringAgain));
    let at_delay_decision = decider.decide(KEYSTORE_NOTICE_DELAY);
    assert!(at_delay_decision.measuring_again);
    assert!(at_delay_decision.shows(KeystoreNotice::MeasuringAgain));

    let measured = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measured),
        KEYSTORE_NOTICE_DELAY,
    );
    assert!(!measured.measuring_again);

    let later = Duration::from_secs(10);
    decider.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        later,
    );
    decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        later,
    );
    let later_delay = later + KEYSTORE_NOTICE_DELAY;
    assert!(!decider.decide(later_delay).measuring_again);
}

/// The measuring-again notice needs an older generation and rows still measuring.
/// What:
///     `measuring_again_needs_older_generation_and_measuring_rows` checks that a first generation,
/// waiting rows,
/// measured rows,
/// and rows measured before the delay all keep the notice hidden.
/// Why:
///     The Shown-when column names each condition and the once-per-launch rule
///     depends on rows actually still measuring at the delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(firstGen).toBe(false); expect(waiting).toBe(false);
/// expect(measuredEarly).toBe(false);
/// ```
#[test]
fn measuring_again_needs_older_generation_and_measuring_rows() {
    let at_delay = KEYSTORE_NOTICE_DELAY;

    let mut first_generation = KeystoreNoticeDecider::new();
    first_generation.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: false,
        },
        Duration::ZERO,
    );
    first_generation.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        Duration::ZERO,
    );
    assert!(!first_generation.decide(at_delay).measuring_again);

    let mut waiting_rows = KeystoreNoticeDecider::new();
    waiting_rows.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        Duration::ZERO,
    );
    waiting_rows.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        Duration::ZERO,
    );
    assert!(!waiting_rows.decide(at_delay).measuring_again);

    let mut measured_early = KeystoreNoticeDecider::new();
    measured_early.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        Duration::ZERO,
    );
    measured_early.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        Duration::ZERO,
    );
    measured_early.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measured),
        Duration::ZERO,
    );
    assert!(!measured_early.decide(at_delay).measuring_again);
}

/// The last-track line shows only for the launch's reopened folder whose album listed unopened.
/// What:
///     `last_track_notice_shows_and_goes_by_its_conditions` shows it on the launch reopen,
/// checks TrackPicked clears it,
/// and checks a folder that was not the launch reopen or whose secret opened first does not show it.
/// Why:
///     The design row lists the launch reopen,
/// first album timing,
/// secret not opened,
/// and the person's track pick as its complete conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(launchReopenListed).toBe(true);
/// expect(afterTrackPick).toBe(false);
/// expect(notLaunchReopen).toBe(false);
/// expect(secretOpened).toBe(false);
/// ```
#[test]
fn last_track_notice_shows_and_goes_by_its_conditions() {
    let zero = Duration::ZERO;
    let mut decider = KeystoreNoticeDecider::new();
    decider.observe(KeystoreNoticeEvent::LaunchFolderReopened, zero);
    let listed = decider.observe(KeystoreNoticeEvent::FirstAlbumListed, zero);
    assert!(listed.last_track_not_reopened);
    assert!(listed.shows(KeystoreNotice::LastTrackNotReopened));
    let picked = decider.observe(KeystoreNoticeEvent::TrackPicked, zero);
    assert!(!picked.last_track_not_reopened);

    let mut plain_open = KeystoreNoticeDecider::new();
    plain_open.observe(KeystoreNoticeEvent::FolderOpened, zero);
    assert!(
        !plain_open
            .observe(KeystoreNoticeEvent::FirstAlbumListed, zero)
            .last_track_not_reopened
    );

    let mut opened_before = KeystoreNoticeDecider::new();
    opened_before.observe(KeystoreNoticeEvent::LaunchFolderReopened, zero);
    opened_before.observe(KeystoreNoticeEvent::LockOpened, zero);
    assert!(
        !opened_before
            .observe(KeystoreNoticeEvent::FirstAlbumListed, zero)
            .last_track_not_reopened
    );

    let mut opened_later = KeystoreNoticeDecider::new();
    opened_later.observe(KeystoreNoticeEvent::LaunchFolderReopened, zero);
    assert!(
        opened_later
            .observe(KeystoreNoticeEvent::FirstAlbumListed, zero)
            .last_track_not_reopened
    );
    assert!(
        opened_later
            .observe(KeystoreNoticeEvent::SecretOpened, Duration::from_secs(1))
            .last_track_not_reopened
    );
}

/// A caller that saw the sealed track stay away is believed,
/// whatever opened the store,
/// and only for the launch's reopened folder.
#[test]
fn last_track_notice_shows_for_a_track_reported_as_staying_sealed() {
    let zero = Duration::ZERO;
    let mut launched = KeystoreNoticeDecider::new();
    launched.observe(KeystoreNoticeEvent::LaunchFolderReopened, zero);
    launched.observe(KeystoreNoticeEvent::SecretOpened, zero);
    assert!(
        launched
            .observe(KeystoreNoticeEvent::LastTrackStayedSealed, zero)
            .last_track_not_reopened
    );
    assert!(
        !launched
            .observe(KeystoreNoticeEvent::TrackPicked, zero)
            .last_track_not_reopened
    );

    let mut plain_open = KeystoreNoticeDecider::new();
    plain_open.observe(KeystoreNoticeEvent::FolderOpened, zero);
    assert!(
        !plain_open
            .observe(KeystoreNoticeEvent::LastTrackStayedSealed, zero)
            .last_track_not_reopened
    );
}

/// The settings-only no-keyring notice shows on `Unreachable` and goes when a keystore answers.
/// What:
///     `no_keyring_notice_shows_on_unreachable_and_goes_when_answered` checks the notice starts hidden,
/// shows on an unreachable answer,
/// goes when a later answer arrives,
/// and stays gone on later unreachability.
/// Why:
///     The design row's Shown-when is that no keystore answered this launch
///     and its Gone-when is that a keystore answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fresh.noKeyring).toBe(false);
/// expect(unreachable.noKeyring).toBe(true);
/// expect(afterNeedsYou.noKeyring).toBe(false);
/// expect(unreachableAgain.noKeyring).toBe(false);
/// ```
#[test]
fn no_keyring_notice_shows_on_unreachable_and_goes_when_answered() {
    let mut decider = KeystoreNoticeDecider::new();
    assert!(!decider.decide(Duration::ZERO).no_keyring);
    let unreachable = decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Unreachable),
        Duration::ZERO,
    );
    assert!(unreachable.no_keyring);
    assert!(unreachable.shows(KeystoreNotice::NoKeyring));
    let answered = decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        Duration::from_secs(1),
    );
    assert!(!answered.no_keyring);
    let unreachable_again = decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Unreachable),
        Duration::from_secs(2),
    );
    assert!(!unreachable_again.no_keyring);

    let mut lost_first = KeystoreNoticeDecider::new();
    let lost_decision = lost_first.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Lost),
        Duration::ZERO,
    );
    assert!(!lost_decision.no_keyring);
    let later_unreachable = lost_first.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Unreachable),
        Duration::from_secs(1),
    );
    assert!(!later_unreachable.no_keyring);
}

/// The system ask is granted once when the keystore needs the person and waiting rows are on screen.
/// What:
///     `ask_is_granted_once_without_the_notice_delay` checks the ask is true immediately on waiting rows,
/// false on the next decision,
/// and that the waiting notice itself still waits for its 2-second delay.
/// Why:
///     Step 3 allows the system ask as soon as rows wait,
/// once per launch,
///     while the notice has its own delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.ask).toBe(true); expect(second.ask).toBe(false);
/// expect(first.waitingNotice).toBe(false);
/// ```
#[test]
fn ask_is_granted_once_without_the_notice_delay() {
    let mut decider = KeystoreNoticeDecider::new();
    decider.observe(KeystoreNoticeEvent::FolderOpened, Duration::ZERO);
    let needs_you = decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        Duration::ZERO,
    );
    assert!(!needs_you.may_ask_unlock);
    let first_ask = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        Duration::ZERO,
    );
    assert!(first_ask.may_ask_unlock);
    assert!(!first_ask.waiting_for_keyring);
    let second_ask = decider.decide(Duration::ZERO);
    assert!(!second_ask.may_ask_unlock);
}

/// The system ask needs `NeedsYou`,
/// no lock,
/// an opened folder,
/// and rows waiting.
/// What:
///     `ask_needs_all_conditions` checks each missing condition leaves `may_ask_unlock` false.
/// Why:
///     Step 3 names every condition before the system may prompt the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(locked).toBe(false); expect(notNeeding).toBe(false);
/// expect(measuring).toBe(false); expect(noFolder).toBe(false);
/// ```
#[test]
fn ask_needs_all_conditions() {
    let zero = Duration::ZERO;

    let mut locked = waiting_state();
    locked.observe(KeystoreNoticeEvent::LockOpened, zero);
    assert!(!locked.decide(zero).may_ask_unlock);

    let mut not_needing = KeystoreNoticeDecider::new();
    not_needing.observe(KeystoreNoticeEvent::FolderOpened, zero);
    not_needing.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::Unreachable),
        zero,
    );
    not_needing.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        zero,
    );
    assert!(!not_needing.decide(zero).may_ask_unlock);

    let mut measuring = KeystoreNoticeDecider::new();
    measuring.observe(KeystoreNoticeEvent::FolderOpened, zero);
    measuring.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        zero,
    );
    let measuring_decision = measuring.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        zero,
    );
    assert!(!measuring_decision.may_ask_unlock);

    let mut no_folder = KeystoreNoticeDecider::new();
    no_folder.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        zero,
    );
    let no_folder_decision = no_folder.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        zero,
    );
    assert!(!no_folder_decision.may_ask_unlock);
}

/// A dismissed prompt forbids the automatic ask for the rest of the launch.
/// What:
///     `dismissed_prompt_forbids_ask_for_the_launch` dismisses the prompt and
///     then checks a folder with waiting rows,
/// and a later folder with waiting rows,
/// both leave `may_ask_unlock` false.
/// Why:
///     The design says if the person dismisses the system prompt the player does not ask again by itself this launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(decider.observe(promptDismissed, 0).ask).toBe(false);
/// expect(decider.observe(rowsWaiting, 0).ask).toBe(false);
/// expect(afterNewFolder.ask).toBe(false);
/// ```
#[test]
fn dismissed_prompt_forbids_ask_for_the_launch() {
    let zero = Duration::ZERO;
    let mut decider = KeystoreNoticeDecider::new();
    decider.observe(KeystoreNoticeEvent::FolderOpened, zero);
    decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        zero,
    );
    decider.observe(KeystoreNoticeEvent::PromptDismissed, zero);
    let after_dismiss = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        zero,
    );
    assert!(!after_dismiss.may_ask_unlock);
    let second_folder = Duration::from_secs(5);
    decider.observe(KeystoreNoticeEvent::FolderOpened, second_folder);
    let second_waiting = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        second_folder,
    );
    assert!(!second_waiting.may_ask_unlock);
}

/// A granted ask is not granted again in a later folder this launch.
/// What:
///     `granted_ask_is_not_granted_again_this_launch` takes the one grant,
///     opens another folder at a later time,
/// reports waiting rows again,
/// and expects no second grant.
/// Why:
///     Step 3 says the system may ask the person once,
/// and the decision owns
///     that one-shot permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(firstGrant).toBe(true);
/// expect(secondFolderGrant).toBe(false);
/// ```
#[test]
fn granted_ask_is_not_granted_again_this_launch() {
    let zero = Duration::ZERO;
    let mut decider = KeystoreNoticeDecider::new();
    decider.observe(KeystoreNoticeEvent::FolderOpened, zero);
    decider.observe(
        KeystoreNoticeEvent::KeystoreAnswered(Answer::NeedsYou),
        zero,
    );
    let first_grant = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        zero,
    );
    assert!(first_grant.may_ask_unlock);
    let later = Duration::from_secs(5);
    decider.observe(KeystoreNoticeEvent::FolderOpened, later);
    let second_grant = decider.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        later,
    );
    assert!(!second_grant.may_ask_unlock);
}
