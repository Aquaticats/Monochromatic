//! Tests of when "The last track couldn't be reopened" is told:
//! only when a person opens the player
//! and the song they had last does not come back.
//!
//! Each test drives the controller as the app does and feeds every keystore event it sends
//! to the decision both apps share.

use super::*;
use truepeak_core::KeystoreNoticeDecider;

/// The keyring that works.
const WORKS: KeystoreAnswer = KeystoreAnswer::Opened([0xA5_u8; 32]);
/// Every keyring a person can have:
/// working,
/// missing,
/// locked,
/// and without its key.
const KEYRINGS: [KeystoreAnswer; 4] = [
    WORKS,
    KeystoreAnswer::Unreachable,
    KeystoreAnswer::NeedsYou,
    KeystoreAnswer::Lost,
];
/// How long a test keeps the controller turning after its last condition,
/// so that late events arrive.
const SETTLE: Duration = Duration::from_millis(500);

impl Rig {
    fn answering(
        &self,
        answer: KeystoreAnswer,
    ) {
        *self.keystore.lock().expect("keystore answer") = answer;
    }
}

impl Run {
    fn settle(&mut self) {
        let until: Instant = Instant::now() + SETTLE;
        self.until("late events", move |_| return Instant::now() >= until);
    }

    /// How often this launch would tell the person that the last track couldn't be reopened.
    fn told(&self) -> usize {
        let mut decider: KeystoreNoticeDecider = KeystoreNoticeDecider::new();
        let mut shown: bool = decider
            .observe(KeystoreNoticeEvent::LaunchFolderReopened, Duration::ZERO)
            .last_track_not_reopened;
        let mut told: usize = 0;
        for update in self.updates.lock().expect("updates").iter() {
            let Update::KeystoreEvent(event) = update else {
                continue;
            };
            let next: bool = decider
                .observe(*event, Duration::ZERO)
                .last_track_not_reopened;
            if next && !shown {
                told += 1;
            }
            shown = next;
        }
        return told;
    }

    /// The person quits:
    /// the session is saved and the private cache written.
    fn quit(mut self) {
        self.controller.save_session();
        self.controller.peaks.flush();
        end(self);
    }
}

/// A first run on a folder that takes no writes,
/// its second track picked and its name sealed.
fn leave_a_sealed_track(rig: &Rig) {
    rig.refused.store(true, Ordering::SeqCst);
    rig.answering(WORKS);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    let asked: PathBuf = rig.library().join("A/a.flac");
    first.until("the level in the private cache", move |state| {
        return state.peaks.get_path(&asked).is_some();
    });
    first.pick_second();
    first.until("the sealed name", |_| {
        return crate::session::Session::load().selected_sealed.is_some();
    });
    first.quit();
}

/// The steps of the two guests:
/// a folder open,
/// a track played,
/// another folder chosen,
/// which here takes no writes,
/// so that the private cache and the keyring are woken.
#[test]
fn choosing_another_folder_tells_nothing_about_a_last_track() {
    let mut told: Vec<(KeystoreAnswer, usize)> = Vec::new();
    for (number, keyring) in KEYRINGS.into_iter().enumerate() {
        crate::session::disposable_session_path();
        let rig: Rig = Rig::new(&format!("notice-other-folder-{number}"));
        rig.answering(keyring);
        let mut run: Run = rig.launch();
        run.open(rig.library(), 2);
        run.measured();
        run.pick_second();
        rig.refused.store(true, Ordering::SeqCst);
        let other: PathBuf = rig.tree.path("other");
        std::fs::create_dir_all(other.join("C")).expect("folder");
        std::fs::copy(
            PathBuf::from("fixture").join("tone.flac"),
            other.join("C/c.flac"),
        )
        .expect("fixture copied");
        run.open(other, 1);
        run.until("the private cache", |state| return !state.peaks.is_asleep());
        run.settle();
        let session: crate::session::Session = crate::session::Session::load();
        eprintln!(
            "{keyring:?}: asked {}, sealed name {}, place by hash {}, told {}",
            rig.asks.load(Ordering::SeqCst),
            session.selected_sealed.is_some(),
            session.last_place.is_some(),
            run.told(),
        );
        told.push((keyring, run.told()));
        end(run);
    }
    assert_eq!(
        told,
        KEYRINGS.map(|keyring| return (keyring, 0)),
        "no track was lost"
    );
}

#[test]
fn a_launch_whose_sealed_track_comes_back_tells_nothing() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("notice-sealed-comes-back");
    leave_a_sealed_track(&rig);
    let mut second: Run = rig.launch();
    second.restore();
    second.until("the sealed track", |state| {
        return state.queue.current_index() == Some(1);
    });
    second.settle();
    assert_eq!(second.told(), 0, "the track is back");
}

#[test]
fn a_launch_whose_sealed_track_cannot_be_opened_tells_it_once() {
    let mut told: Vec<(KeystoreAnswer, bool, usize)> = Vec::new();
    for (number, keyring) in [KeystoreAnswer::NeedsYou, KeystoreAnswer::Lost]
        .into_iter()
        .enumerate()
    {
        crate::session::disposable_session_path();
        let rig: Rig = Rig::new(&format!("notice-sealed-stays-{number}"));
        leave_a_sealed_track(&rig);
        rig.answering(keyring);
        let mut second: Run = rig.launch();
        second.restore();
        second.until("the list", |state| return state.queue.tracks().len() == 2);
        second.settle();
        told.push((
            keyring,
            second.controller.queue.current_path().is_some(),
            second.told(),
        ));
        end(second);
    }
    assert_eq!(
        told,
        [
            (KeystoreAnswer::NeedsYou, false, 1),
            (KeystoreAnswer::Lost, false, 1)
        ],
        "the track stayed away and the person is told once",
    );
}

/// The name of a track is never sealed without a keyring;
/// the place by hash brings the track back.
#[test]
fn a_launch_without_a_keyring_whose_track_comes_back_by_its_hash_tells_nothing() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("notice-hash-comes-back");
    rig.refused.store(true, Ordering::SeqCst);
    rig.answering(KeystoreAnswer::Unreachable);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.until("the private cache", |state| return !state.peaks.is_asleep());
    first.pick_second();
    first.settle();
    first.quit();
    let mut second: Run = rig.launch();
    second.restore();
    second.until("the track", |state| {
        return state.queue.current_index() == Some(1);
    });
    second.settle();
    assert_eq!(second.told(), 0, "the track is back");
}

/// The folder keeps the place in the clear,
/// and takes no more writes at the next launch.
#[test]
fn a_launch_whose_folder_knows_the_place_tells_nothing() {
    let mut told: Vec<(KeystoreAnswer, usize)> = Vec::new();
    for (number, keyring) in KEYRINGS.into_iter().enumerate() {
        crate::session::disposable_session_path();
        let rig: Rig = Rig::new(&format!("notice-folder-knows-{number}"));
        let mut first: Run = rig.launch();
        first.open(rig.library(), 2);
        first.measured();
        first.pick_second();
        first.quit();
        rig.refused.store(true, Ordering::SeqCst);
        rig.answering(keyring);
        let mut second: Run = rig.launch();
        second.restore();
        second.until("the track", |state| {
            return state.queue.current_index() == Some(1);
        });
        second.controller.handle_command(Command::SelectIndex(0));
        second.controller.handle_command(Command::WindowLostFront);
        second.until("the refused write", |state| return !state.peaks.is_asleep());
        second.settle();
        told.push((keyring, second.told()));
        end(second);
    }
    assert_eq!(
        told,
        KEYRINGS.map(|keyring| return (keyring, 0)),
        "the track came back"
    );
}
