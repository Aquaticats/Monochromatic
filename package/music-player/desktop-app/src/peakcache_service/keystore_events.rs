//! Keystore notice events reported by the cache actor.
//!
//! What:
//! `report_answer` and `report_opened` turn one keystore answer and one unlock outcome into events.
//! Why:
//! both the track-listing unlock and the keystore-only unlock report through the same functions.

/// Import the shared callback the actor uses to report keystore notice events.
use crate::peakcache_events::KeystoreNoticeSink;
/// Import the shared notice event and opened-outcome types.
use truepeak_core::{
    KeystoreAnswer,
    KeystoreNoticeEvent,
    PrivacyCacheOpened as Opened,
};

/// Report one raw keystore answer to the window's notice decision.
/// What:
/// `report_answer` sends `KeystoreAnswered(answer)` through the actor's event sink.
/// Why:
/// both the track-listing unlock and the keystore-only unlock must report the answer the platform gave.
pub(super) fn report_answer(
    events: &KeystoreNoticeSink,
    answer: KeystoreAnswer,
) {
    events(KeystoreNoticeEvent::KeystoreAnswered(answer));
}

/// Report what an unlock opened to the window's notice decision.
/// What:
/// `report_opened` sends `LockOpened` for a time or Opus lock,
/// `NewGenerationStarted` and `SecretOpened` for a fresh generation,
/// and nothing for a keystore answer or a waiting store.
/// Why:
/// both unlock paths report the same opened facts from the same shared outcome.
pub(super) fn report_opened(
    events: &KeystoreNoticeSink,
    opened: Opened,
    older_exists: bool,
) {
    match opened {
        Opened::TimeLock | Opened::OpusLock => {
            events(KeystoreNoticeEvent::LockOpened);
        }
        Opened::New => {
            events(KeystoreNoticeEvent::NewGenerationStarted {
                older_exists,
            });
            events(KeystoreNoticeEvent::SecretOpened);
        }
        Opened::Keystore | Opened::Waiting | Opened::Closed => {}
    }
}
