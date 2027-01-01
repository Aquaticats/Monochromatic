//! A channel is there before its first notification,
//! and what the person chose afterwards stands.
//! Every post is on a private bus with a stand-in for Plasma,
//! into folders of the test's own.
//! KDE's own `kreadconfig6` reads what the crate wrote,
//! and its `kwriteconfig6` plays the person's choice.

use std::collections::BTreeMap;
use std::sync::Barrier;

use super::of_a_test::*;
use crate::linux::recording_server::{
    Arrivals,
    Arrived,
    PrivateBus,
};
use crate::what_every_system_shares::notice::Channel;

/// What the stand-in saw since the last look.
fn since(arrivals: &Arrivals) -> Vec<Arrived> {
    return std::mem::take(&mut *arrivals.lock().expect("the arrivals lock is not poisoned"));
}

/// KConfig's signal that `ShowPopups` of the channel `name` changed.
fn switch_changed(name: &str) -> Arrived {
    return Arrived::ConfigChanged {
        path: "/plasmanotifyrc".to_string(),
        changes: BTreeMap::from([(
            format!("Services\u{1d}{name}"),
            vec!["ShowPopups".to_string()],
        )]),
    };
}

/// A notification that arrived while the channel's file existed.
const AFTER_THE_FILE: Arrived = Arrived::Notify {
    watched_file_was_there: true,
};

#[test]
fn a_quiet_channel_is_there_before_its_first_notification_and_the_persons_later_choice_stands() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.crashes");
    let file = person.channel_file(&channel.name);
    let (_service, calls, arrivals) = bus.serve_as_plasma(file.clone());

    post(&bus, person.folders(), &channel);
    let written = std::fs::read_to_string(&file).expect("the channel's file is there");
    assert_eq!(written, file_of_plain_texts(&channel));
    assert_eq!(
        person.switches(),
        "[Services][org.example.crashes]\nShowPopups=false\n"
    );
    assert_eq!(
        since(&arrivals),
        vec![
            Arrived::ServerInformationAsked,
            switch_changed("org.example.crashes"),
            AFTER_THE_FILE,
        ]
    );

    // The person switches the pop-up on again, and System Settings deletes the entry.
    person.sets_pop_up_switch(&channel.name, &["--delete"]);
    let chosen = person.switches();
    assert!(!chosen.contains("ShowPopups"), "{chosen}");
    post(&bus, person.folders(), &channel);
    assert_eq!(person.switches(), chosen);
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file stays"),
        written
    );
    // Nothing but the notification: a channel that is there asks nothing of the bus.
    assert_eq!(since(&arrivals), vec![AFTER_THE_FILE]);

    // A choice written down, as over a default of the system, stands too.
    person.sets_pop_up_switch(&channel.name, &["--type", "bool", "true"]);
    post(&bus, person.folders(), &channel);
    assert_eq!(
        person.switches(),
        "[Services][org.example.crashes]\nShowPopups=true\n"
    );
    assert_eq!(since(&arrivals), vec![AFTER_THE_FILE]);

    let recorded = calls.lock().expect("the recorded calls lock");
    assert_eq!(recorded.len(), 3);
    assert!(
        recorded
            .iter()
            .all(|call| return call.channel.as_deref() == Some("org.example.crashes"))
    );
}

#[test]
fn a_changed_title_description_or_icon_is_written_again_and_the_switch_is_left_alone() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let mut channel = quiet("org.example.changing");
    let file = person.channel_file(&channel.name);
    let (_service, _calls, arrivals) = bus.serve_as_plasma(file.clone());
    post(&bus, person.folders(), &channel);
    person.sets_pop_up_switch(&channel.name, &["--delete"]);
    let chosen = person.switches();
    since(&arrivals);

    for change in ["title", "description", "icon"] {
        match change {
            "title" => channel.title = "Programs that ended".to_string(),
            "description" => channel.description = "One of them ended".to_string(),
            _ => channel.icon = "dialog-warning".to_string(),
        }
        post(&bus, person.folders(), &channel);
        assert_eq!(
            std::fs::read_to_string(&file).expect("the file is there"),
            file_of_plain_texts(&channel),
            "after the {change} changed",
        );
        assert_eq!(person.switches(), chosen, "after the {change} changed");
        assert_eq!(
            since(&arrivals),
            vec![Arrived::ServerInformationAsked, AFTER_THE_FILE]
        );
    }
}

#[test]
fn a_channel_that_pops_up_gets_its_file_and_no_switch() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = Channel {
        starts_without_pop_up: false,
        ..quiet("org.example.loud")
    };
    let file = person.channel_file(&channel.name);
    let (_service, _calls, arrivals) = bus.serve_as_plasma(file.clone());

    post(&bus, person.folders(), &channel);

    assert_eq!(
        std::fs::read_to_string(&file).expect("the channel's file is there"),
        file_of_plain_texts(&channel),
    );
    assert!(!person.folder().join("config").exists());
    assert_eq!(
        since(&arrivals),
        vec![Arrived::ServerInformationAsked, AFTER_THE_FILE]
    );
}

#[test]
fn a_switch_that_is_already_there_stands() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.decided");
    let file = person.channel_file(&channel.name);
    let (_service, _calls, arrivals) = bus.serve_as_plasma(file.clone());
    let already = "[Services][org.example.decided]\nShowPopups=true\n";
    person.had_switches(already);

    post(&bus, person.folders(), &channel);

    assert!(file.exists(), "the channel's file is there");
    assert_eq!(person.switches(), already);
    // The signal still goes out: another writer may have written the entry and not told Plasma yet.
    assert_eq!(
        since(&arrivals),
        vec![
            Arrived::ServerInformationAsked,
            switch_changed("org.example.decided"),
            AFTER_THE_FILE,
        ]
    );
}

#[test]
fn a_default_of_the_system_stands_and_the_person_gets_no_entry() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.by-the-system");
    let (_service, _calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    std::fs::create_dir_all(person.folder().join("system")).expect("the folder is made");
    std::fs::write(
        person.folder().join("system/plasmanotifyrc"),
        "[Services][org.example.by-the-system]\nShowPopups=true\n",
    )
    .expect("the default is written");

    post(&bus, person.folders(), &channel);

    assert!(person.channel_file(&channel.name).exists());
    assert_eq!(person.switches(), "");
}

#[test]
fn everything_else_the_person_has_in_plasmanotifyrc_stays() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.among-others");
    let (_service, _calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    person.had_switches(
        "[Notifications]\nPopupTimeout=7000\n\n\
         [Services][org.example.among-others]\nShowInHistory=true\n\n\
         [Services][org.example.other]\nShowPopups=true\n",
    );

    post(&bus, person.folders(), &channel);

    assert_eq!(
        person.switches(),
        "[Notifications]\nPopupTimeout=7000\n\n\
         [Services][org.example.among-others]\nShowPopups=false\nShowInHistory=true\n\n\
         [Services][org.example.other]\nShowPopups=true\n",
    );
    assert_eq!(
        person.switch_kde_reads(&channel.name, "ShowPopups"),
        "false"
    );
    assert_eq!(
        person.switch_kde_reads(&channel.name, "ShowInHistory"),
        "true"
    );
}

#[test]
fn a_plasmanotifyrc_that_is_a_link_stays_a_link() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.linked");
    let (_service, _calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    // As a manager of one's dot files has it.
    let kept = person.folder().join("kept-elsewhere");
    std::fs::write(&kept, "[Notifications]\nPopupTimeout=7000\n").expect("the file is written");
    std::fs::create_dir_all(person.folder().join("config")).expect("the folder is made");
    let link = person.folder().join("config/plasmanotifyrc");
    std::os::unix::fs::symlink(&kept, &link).expect("the link is made");

    post(&bus, person.folders(), &channel);

    assert!(link.symlink_metadata().expect("the link").is_symlink());
    let written = std::fs::read_to_string(&kept).expect("the file behind the link");
    assert!(
        written.ends_with("[Services][org.example.linked]\nShowPopups=false\n"),
        "{written}"
    );
}

#[test]
fn a_desktop_that_is_not_plasma_gets_nothing_written_and_is_asked_once() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.elsewhere");
    let (_service, calls, arrivals) =
        bus.serve_as_another_desktop(person.channel_file(&channel.name));
    // One poster, as a program that goes on has it.
    let mut poster = poster(&bus, person.folders());

    for _ in 0..2 {
        poster
            .post(&notice(Some(channel.clone())), None)
            .expect("the notification is posted");
    }

    assert!(person.has_nothing(), "nothing was written");
    let without_the_file = Arrived::Notify {
        watched_file_was_there: false,
    };
    assert_eq!(
        since(&arrivals),
        vec![
            Arrived::ServerInformationAsked,
            without_the_file.clone(),
            without_the_file
        ]
    );
    let recorded = calls.lock().expect("the recorded calls lock");
    assert_eq!(
        recorded[0].channel.as_deref(),
        Some("org.example.elsewhere")
    );
    drop(recorded);

    // A file left by a Plasma session of the same person is not rewritten either.
    let file = person.channel_file(&channel.name);
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder is made");
    std::fs::write(&file, "[Global]\nName=Old\n").expect("the old file is written");
    post(&bus, person.folders(), &channel);
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file stays"),
        "[Global]\nName=Old\n"
    );
    assert!(!person.folder().join("config").exists());
}

/// What `kreadconfig6` reads from one entry of a channel's file.
fn read_back(
    person: &APerson,
    name: &str,
    groups: &[&str],
    key: &str,
) -> String {
    let mut command = person.program("kreadconfig6");
    command.arg("--file").arg(person.channel_file(name));
    for group in groups {
        command.args(["--group", group]);
    }
    let output = command
        .args(["--key", key])
        .output()
        .expect("kreadconfig6 is installed for the channel tests");
    assert!(
        output.status.success(),
        "kreadconfig6 ended with {}",
        output.status
    );
    let printed = String::from_utf8(output.stdout).expect("UTF-8");
    return printed
        .strip_suffix('\n')
        .expect("one line break after the value")
        .to_string();
}

#[test]
fn titles_and_descriptions_arrive_as_they_were_given() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let (_service, _calls, _arrivals) = bus.serve_as_plasma(person.channel_file("unwatched"));
    // Every character that means something to a configuration file, and text that is not ASCII.
    let channel = Channel {
        name: "org.example.hostile-texts".to_string(),
        title: " [Group] a=b \\ \\n two\nlines\r\ttab [$i] $HOME # ; , \\; end ".to_string(),
        description: "\tZażółć é 漢字 עברית 😀 \u{1}\u{7f}\u{b}\u{c}\n[Global]\nName=other\t"
            .to_string(),
        icon: " [icon]=\\ ".to_string(),
        starts_without_pop_up: false,
    };

    post(&bus, person.folders(), &channel);

    for groups in [["Global"].as_slice(), ["Event/notification"].as_slice()] {
        assert_eq!(
            read_back(&person, &channel.name, groups, "Name"),
            channel.title
        );
        assert_eq!(
            read_back(&person, &channel.name, groups, "Comment"),
            channel.description
        );
    }
    assert_eq!(
        read_back(&person, &channel.name, &["Global"], "IconName"),
        channel.icon
    );
    assert_eq!(
        read_back(&person, &channel.name, &["Event/notification"], "Action"),
        "Popup"
    );
}

#[test]
fn two_programs_posting_at_once_leave_one_whole_file_and_one_switch() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.twice-at-once");
    let file = person.channel_file(&channel.name);
    let (_service, calls, _arrivals) = bus.serve_as_plasma(file.clone());
    let together = Barrier::new(4);

    // What each of the four does: its own poster, a wait until all four have one, then the post.
    let post_together = || {
        let mut poster = poster(&bus, person.folders());
        together.wait();
        poster
            .post(&notice(Some(channel.clone())), None)
            .expect("the notification is posted");
    };

    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(post_together);
        }
    });

    assert_eq!(
        std::fs::read_to_string(&file).expect("the channel's file is there"),
        file_of_plain_texts(&channel),
    );
    let beside: Vec<_> = std::fs::read_dir(file.parent().expect("a folder"))
        .expect("the folder is read")
        .map(|entry| return entry.expect("an entry").file_name())
        .collect();
    assert_eq!(beside, ["org.example.twice-at-once.notifyrc"]);
    assert_eq!(
        person.switches(),
        "[Services][org.example.twice-at-once]\nShowPopups=false\n"
    );
    assert_eq!(calls.lock().expect("the recorded calls lock").len(), 4);
}
