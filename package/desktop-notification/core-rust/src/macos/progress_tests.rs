//! Tests of the indicator on a recording center.

/// Imports the lock that collects the signals.
use std::sync::Mutex;

/// Imports the stand-in center.
use crate::macos::recording_center::{
    Call,
    RecordingCenter,
    connect_to,
};
/// Imports the permission.
use crate::what_every_system_shares::notice::{
    AppIdentity,
    Permission,
};
/// Imports the Pause button's words.
use crate::what_every_system_shares::progress_view::PauseWords;
use super::*;

/// An indicator on `board`,
/// and the list its signals land in.
fn indicator(board: &Arc<Board>) -> (ProgressNotification, Arc<Mutex<Vec<ProgressSignal>>>) {
    let signals = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&signals);
    let look = ProgressLook {
        identity: AppIdentity {
            bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
            windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
            icon_file: None,
            desktop_entry: "monochromatic.music-player".to_string(),
            app_name: "Music Player".to_string(),
            app_icon: "multimedia-player".to_string(),
        },
        title: "Copying files".to_string(),
        pause: Some(PauseWords {
            pause: "Pause".to_string(),
            resume: "Resume".to_string(),
        }),
    };
    let built = ProgressNotification::on_board(look, connect_to(board), move |signal| {
        into.lock().unwrap().push(signal);
        return true;
    });
    return (built, signals);
}

/// A view saying `text`.
fn view(
    text: &str,
    paused: bool,
) -> ProgressView {
    return ProgressView {
        percent: 1,
        text: text.to_string(),
        paused,
    };
}

#[test]
fn one_quiet_notification_is_replaced_and_withdrawn() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress.open(&view("1 of 3", false)).unwrap();
    // The same words again: nothing is delivered.
    progress.update(&view("1 of 3", false)).unwrap();
    progress.update(&view("2 of 3", false)).unwrap();
    progress.close(&ProgressEnd::Finished).unwrap();
    let calls = center.taken();
    let adds: Vec<&Request> = calls
        .iter()
        .filter_map(|call| {
            return match call {
                Call::Add(request) => Some(request),
                _ => None,
            };
        })
        .collect();
    assert_eq!(adds.iter().map(|request| return request.body.as_str()).collect::<Vec<_>>(), vec!["1 of 3", "2 of 3"]);
    assert!(adds.iter().all(|request| return request.arrival == Arrival::Quiet && request.sound == Sound::Silent));
    assert_eq!(adds[0].identifier, adds[1].identifier);
    assert_eq!(calls.last(), Some(&Call::Remove(adds[0].identifier.clone())));
}

#[test]
fn pause_then_resume_then_dismissal_are_read() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, signals) = indicator(&board);
    progress.open(&view("1 of 3", false)).unwrap();
    let identifier = progress.up.as_ref().unwrap().identifier.clone();
    let read = |open: &mut ProgressNotification, heard: Heard| {
        board.heard(&identifier, heard);
        let signal = signals.lock().unwrap().pop().unwrap();
        return open.read(&signal);
    };
    assert_eq!(read(&mut progress, Heard::Button(PAUSE.to_string())), Some(ProgressAction::PauseAsked));
    center.taken();
    progress.update(&view("1 of 3", true)).unwrap();
    let calls = center.taken();
    let Some(Call::Categories(registered)) = calls.first() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert!(registered.iter().any(|category| return category.buttons[0].label == "Resume"));
    assert_eq!(read(&mut progress, Heard::Button(RESUME.to_string())), Some(ProgressAction::ResumeAsked));
    board.heard(&identifier, Heard::Dismissed);
    // An update arrives between the dismissal and its reading, and delivers it again.
    progress.update(&view("2 of 3", true)).unwrap();
    let signal = signals.lock().unwrap().pop().unwrap();
    center.taken();
    assert_eq!(progress.read(&signal), Some(ProgressAction::Dismissed));
    assert_eq!(center.taken(), vec![Call::Remove(identifier.clone())]);
    progress.update(&view("3 of 3", false)).unwrap();
    assert!(center.taken().is_empty(), "a dismissed indicator stays gone");
}

#[test]
fn without_the_permission_no_indicator_opens() {
    let (center, board) = RecordingCenter::with(Permission::NotAsked);
    let (mut progress, _signals) = indicator(&board);
    assert_eq!(progress.open(&view("1 of 3", false)), Err(NotificationError::NotAskedYet));
    assert_eq!(center.taken(), vec![Call::Permission]);
}

#[test]
fn a_signal_of_another_notification_is_not_read() {
    let (_center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress.open(&view("1 of 3", false)).unwrap();
    let other = ProgressSignal {
        identifier: "another".to_string(),
        heard: Heard::Button(PAUSE.to_string()),
    };
    assert_eq!(progress.read(&other), None);
}

#[test]
fn a_failed_job_withdraws_the_progress_and_tells_why_on_its_own() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress.open(&view("1 of 3", false)).unwrap();
    let identifier = progress.up.as_ref().unwrap().identifier.clone();
    center.taken();
    progress.close(&ProgressEnd::Failed("The disk is full".to_string())).unwrap();
    let calls = center.taken();
    let [Call::Remove(removed), Call::Permission, Call::Add(told)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert_eq!(*removed, identifier);
    assert_ne!(told.identifier, identifier);
    assert_eq!((told.title.as_str(), told.body.as_str()), ("Copying files", "The disk is full"));
    assert_eq!((told.arrival, told.sound, told.category.as_ref()), (Arrival::Shown, Sound::Allowed, None));
}

#[test]
fn a_failure_without_the_permission_answers_as_a_post_does() {
    let (center, board) = RecordingCenter::with(Permission::NotAsked);
    let (mut progress, _signals) = indicator(&board);
    let failed = ProgressEnd::Failed("The disk is full".to_string());
    assert_eq!(progress.close(&failed), Err(NotificationError::NotAskedYet));
    assert_eq!(center.taken(), vec![Call::Permission]);
}
