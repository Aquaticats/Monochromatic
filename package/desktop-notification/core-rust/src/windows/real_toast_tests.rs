//! Real toasts in a signed-in session of Windows.
//! Ignored in an ordinary run,
//! because they write the current person's registry and show toasts;
//! run them on a disposable machine with `cargo test -- --ignored --test-threads=1`.

/// Imports the registry's answer about the toasts that are up.
use ::windows::UI::Notifications::ToastNotificationManager;
/// Imports the outside library's text type.
use ::windows::core::HSTRING;

/// Imports what is tested.
use crate::windows::{
    Poster,
    ProgressNotification,
    register,
    unregister,
};
/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Lifetime,
    Notice,
    Permission,
    Sound,
    Urgency,
};
/// Imports the reason a post failed.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports what the progress shows.
use crate::what_every_system_shares::progress_view::{
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// An identity of this test run alone.
fn identity(name: &str) -> AppIdentity {
    let id = format!("Monochromatic.Test.{name}.{}", std::process::id());
    return AppIdentity {
        bundle_identifier: id.clone(),
        windows_app_user_model_id: id,
        icon_file: None,
        desktop_entry: name.to_string(),
        app_name: "Toast test".to_string(),
        app_icon: String::new(),
    };
}

/// A notice with this title and body that stays in the notification center without a banner.
fn quiet(
    title: &str,
    body: &str,
) -> Notice {
    return Notice {
        title: title.to_string(),
        body: body.to_string(),
        urgency: Urgency::Low,
        sound: Sound::Silent,
        lifetime: Lifetime::UntilWithdrawn,
        buttons: Vec::new(),
        after_press: AfterPress::Stays,
    };
}

/// The tags of the app's toasts that Windows has.
fn tags(id: &str) -> Vec<String> {
    let history = ToastNotificationManager::History()
        .and_then(|history| return history.GetHistoryWithId(&HSTRING::from(id)))
        .expect("Windows lists the app's toasts");
    return history
        .into_iter()
        .map(|toast| return toast.Tag().expect("a toast has a tag").to_string_lossy())
        .collect();
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn an_unregistered_app_has_no_service() {
    let who = identity("unregistered");
    let mut poster = Poster::session(who.clone());
    assert_eq!(poster.permission(), Permission::NothingToAsk);
    let answered = poster.post(&quiet("title", "body"), None);
    assert!(matches!(answered, Err(NotificationError::NoService(_))), "{:?}", answered.err());
    unregister(&who).expect("undoing nothing succeeds");
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn post_replace_and_withdraw_keep_one_toast_and_then_none() {
    let who = identity("poster");
    register(&who).expect("registers");
    let mut poster = Poster::session(who.clone());
    // Windows has nothing to say of an app before its first toast.
    assert_eq!(poster.permission(), Permission::NothingToAsk);
    let mut shown = poster.post(&quiet("first", "body"), None).expect("posts");
    assert_eq!(poster.permission(), Permission::Allowed);
    let id = who.windows_app_user_model_id.as_str();
    assert_eq!(tags(id).len(), 1);
    poster.replace(&mut shown, &quiet("second", "body")).expect("replaces");
    assert_eq!(tags(id).len(), 1);
    poster.withdraw(&shown).expect("withdraws");
    assert_eq!(tags(id), Vec::<String>::new());
    poster.withdraw(&shown).expect("withdrawing twice is nothing");
    unregister(&who).expect("unregisters");
    let after = poster.post(&quiet("third", "body"), None);
    assert!(matches!(after, Err(NotificationError::NoService(_))), "{:?}", after.err());
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn hostile_and_very_long_names_are_taken() {
    let who = identity("hostile");
    register(&who).expect("registers");
    let mut poster = Poster::session(who.clone());
    let names = [
        "\"quoted\" 'single' <tag a=\"b\"/> &amp; & ]]> <!--",
        "control \u{0}\u{1}\u{7}\u{1b}[31m\u{7f}\u{85}\u{9f}\u{fffe} end",
        "👩‍👩‍👧 שלום مرحبا \u{202e}gpj.exe {progressValue}",
    ];
    for name in names {
        let shown = poster.post(&quiet(name, name), None);
        assert!(shown.is_ok(), "{name:?}: {:?}", shown.err());
    }
    let long = "長".repeat(1_000_000);
    let shown = poster.post(&quiet(&long, &long), None);
    assert!(shown.is_ok(), "{:?}", shown.err());
    assert_eq!(tags(&who.windows_app_user_model_id).len(), names.len() + 1);
    unregister(&who).expect("unregisters");
    assert_eq!(tags(&who.windows_app_user_model_id), Vec::<String>::new());
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn progress_is_one_toast_that_is_updated_and_withdrawn() {
    let who = identity("progress");
    register(&who).expect("registers");
    let look = ProgressLook {
        identity: who.clone(),
        title: "Analyzing".to_string(),
        pause: None,
    };
    let mut progress = ProgressNotification::session(look, |_| return true);
    let view = |percent: u32| {
        return ProgressView {
            percent,
            text: format!("{percent} of 100"),
            paused: false,
        };
    };
    progress.open(&view(1)).expect("opens");
    progress.update(&view(60)).expect("updates");
    progress
        .update(&ProgressView {
            paused: true,
            ..view(60)
        })
        .expect("shows the paused toast");
    assert_eq!(tags(&who.windows_app_user_model_id).len(), 1);
    progress.close(&ProgressEnd::Finished).expect("closes");
    assert_eq!(tags(&who.windows_app_user_model_id), Vec::<String>::new());
    progress.open(&view(1)).expect("opens again");
    progress
        .close(&ProgressEnd::Failed("the disk is full".to_string()))
        .expect("closes and tells");
    // The progress toast's tag is "job"; the one left is the notification that says why.
    let left = tags(&who.windows_app_user_model_id);
    assert_eq!(left.len(), 1, "{left:?}");
    assert_ne!(left[0], "job");
    unregister(&who).expect("unregisters");
}

#[test]
#[ignore = "writes the current person's registry"]
fn registering_writes_only_what_is_missing_or_different() {
    let mut who = identity("register");
    assert!(register(&who).expect("writes a missing entry"));
    assert!(!register(&who).expect("leaves an entry as asked"));
    who.app_name = "Another name".to_string();
    assert!(register(&who).expect("writes a different name"));
    who.icon_file = Some(std::path::PathBuf::from("C:\\an\\icon.ico"));
    assert!(register(&who).expect("writes an added icon"));
    assert!(!register(&who).expect("leaves it"));
    who.icon_file = None;
    assert!(register(&who).expect("takes the icon away"));
    assert!(!register(&who).expect("leaves it"));
    unregister(&who).expect("unregisters");
}
