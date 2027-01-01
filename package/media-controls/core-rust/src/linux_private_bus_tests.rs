//! The Linux side on a `dbus-daemon` of the test's own:
//! what a panel reads and can press.

use monochromatic_waiting_in_tests::wait_for;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;

use futures_util::StreamExt;
use monochromatic_desktop_notification::linux::private_bus::PrivateBus;
use zbus::Connection;
use zbus::ObjectPath;
use zbus::OwnedVariant;
use zbus::Variant;

use super::linux_player_in_a_child_process_tests::APP_ID;
use super::linux_player_in_a_child_process_tests::APP_NAME;
use super::linux_player_in_a_child_process_tests::DURATION;
use super::linux_player_in_a_child_process_tests::Player;
use crate::Request;
use monochromatic_waiting_in_tests::A_HANG;

const PLAYER_PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// How long nothing has to happen to count as nothing.
const QUIET: Duration = Duration::from_millis(500);

/// A panel:
/// a client of the private bus.
struct Panel {
    bus: PrivateBus,
    connection: Connection,
}

impl Panel {
    fn start() -> Panel {
        let bus = PrivateBus::start();
        let connection = bus
            .connect(A_HANG)
            .expect("the panel connects to the private bus");
        return Panel {
            bus,
            connection,
        };
    }

    /// The names of the players on the bus.
    fn players(&self) -> Vec<String> {
        let reply = zbus::block_on(self.connection.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ListNames",
            &(),
        ))
        .expect("the bus lists its names");
        let names: Vec<String> = reply.body().deserialize().expect("names are text");
        return names
            .into_iter()
            .filter(|name| return name.starts_with("org.mpris.MediaPlayer2."))
            .collect();
    }

    /// The name of the player of the process `id`.
    fn name_of(
        &self,
        id: u32,
    ) -> String {
        let start = format!("org.mpris.MediaPlayer2.{APP_ID}.instance{id}_");
        return wait_for("the player is on the bus", || {
            return self
                .players()
                .into_iter()
                .find(|name| return name.starts_with(&start));
        });
    }

    fn properties(
        &self,
        name: &str,
        interface: &str,
    ) -> HashMap<String, OwnedVariant> {
        let reply = zbus::block_on(self.connection.call_method(
            Some(name),
            PLAYER_PATH,
            Some(PROPERTIES),
            "GetAll",
            &(interface,),
        ))
        .expect("the player gives its properties");
        return reply.body().deserialize().expect("properties are a map");
    }

    /// One property in its debug form,
    /// which shows type and value.
    fn property(
        &self,
        name: &str,
        interface: &str,
        property: &str,
    ) -> String {
        let value = self.properties(name, interface).remove(property);
        return format!("{:?}", value.expect("the player has the property"));
    }

    fn call<Arguments>(
        &self,
        name: &str,
        interface: &str,
        method: &str,
        arguments: &Arguments,
    ) where
        Arguments: zbus::export::serde::Serialize + zbus::DynamicType,
    {
        zbus::block_on(self.connection.call_method(
            Some(name),
            PLAYER_PATH,
            Some(interface),
            method,
            arguments,
        ))
        .expect("the player takes the call");
    }

    /// The names of the signals players send,
    /// from now on.
    fn signals(&self) -> Receiver<String> {
        let listener = self.bus.connect(A_HANG).expect("the listener connects");
        let mut stream = zbus::MessageStream::from(listener.clone());
        zbus::block_on(listener.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "AddMatch",
            &("type='signal',path='/org/mpris/MediaPlayer2'",),
        ))
        .expect("the bus takes the subscription");
        let (sender, signals) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            while let Some(Ok(message)) = zbus::block_on(stream.next()) {
                let header = message.header();
                let ours = header
                    .path()
                    .is_some_and(|path| return path.as_str() == PLAYER_PATH);
                let Some(member) = header.member() else {
                    continue;
                };
                if ours && sender.send(member.to_string()).is_err() {
                    return;
                }
            }
        });
        return signals;
    }
}

/// The signals until none came for a while.
fn settled(signals: &Receiver<String>) -> Vec<String> {
    let mut seen = Vec::new();
    while let Ok(signal) = signals.recv_timeout(QUIET) {
        seen.push(signal);
    }
    return seen;
}

/// Waits for one named signal,
/// ending the test by the hang limit if it never arrives.
fn wait_for_signal(
    signals: &Receiver<String>,
    wanted: &str,
    what: &str,
) {
    let deadline = Instant::now() + A_HANG;
    while Instant::now() < deadline {
        let member = signals
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("{what} never arrived"));
        if member == wanted {
            return;
        }
    }
    panic!("{what} never arrived");
}

fn micros(span: Duration) -> i64 {
    return i64::try_from(span.as_micros()).expect("a short span");
}

fn text(value: impl Into<Variant<'static>>) -> String {
    let variant: Variant<'static> = value.into();
    return format!(
        "{:?}",
        OwnedVariant::try_from(variant).expect("no file descriptor inside")
    );
}

#[test]
fn a_panel_reads_every_property_and_every_method_reaches_the_app() {
    let panel = Panel::start();
    let mut player = Player::start(&panel.bus.address);
    let position = Duration::from_secs(50);
    player.publish(1, "Title", position, false);
    let name = panel.name_of(player.id());
    wait_for("the track is published", || {
        return (panel.property(&name, PLAYER, "PlaybackStatus") == text("Paused")).then_some(());
    });
    for (property, value) in [
        ("Identity", text(APP_NAME)),
        ("DesktopEntry", text(APP_ID)),
        ("CanQuit", text(true)),
        ("CanRaise", text(true)),
        ("HasTrackList", text(false)),
    ] {
        assert_eq!(panel.property(&name, ROOT, property), value, "{property}");
    }
    for (property, value) in [
        ("Position", text(micros(position))),
        ("Volume", text(1.0_f64)),
        ("CanPlay", text(true)),
        ("CanPause", text(true)),
        ("CanSeek", text(true)),
        ("CanGoNext", text(true)),
        ("CanGoPrevious", text(true)),
        ("CanControl", text(true)),
    ] {
        assert_eq!(panel.property(&name, PLAYER, property), value, "{property}");
    }
    let metadata = panel.property(&name, PLAYER, "Metadata");
    let track = "/dev/monochromatic/media_controls/track/1";
    for part in [
        "xesam:title",
        "Title",
        "xesam:artist",
        "Folder",
        "mpris:length",
        "mpris:trackid",
        track,
    ] {
        assert!(metadata.contains(part), "{part} is missing from {metadata}");
    }
    assert!(
        metadata.contains(&micros(DURATION).to_string()),
        "{metadata}"
    );

    for (interface, method, request) in [
        (ROOT, "Raise", Request::Raise),
        (ROOT, "Quit", Request::Quit),
        (PLAYER, "Play", Request::Play),
        (PLAYER, "Pause", Request::Pause),
        (PLAYER, "PlayPause", Request::PlayPause),
        (PLAYER, "Stop", Request::Stop),
        (PLAYER, "Next", Request::Next),
        (PLAYER, "Previous", Request::Previous),
    ] {
        panel.call(&name, interface, method, &());
        assert_eq!(player.answer(), format!("request {request:?}"));
    }

    let asked = |request: Request| return format!("request {request:?}");
    let step = Duration::from_secs(10);
    panel.call(&name, PLAYER, "Seek", &(micros(step),));
    assert_eq!(player.answer(), asked(Request::SeekTo(position + step)));
    panel.call(&name, PLAYER, "Seek", &(-micros(DURATION),));
    assert_eq!(player.answer(), asked(Request::SeekTo(Duration::ZERO)));
    panel.call(&name, PLAYER, "Seek", &(micros(DURATION),));
    assert_eq!(player.answer(), asked(Request::Next));
    let current = ObjectPath::try_from(track).expect("a path");
    panel.call(&name, PLAYER, "SetPosition", &(&current, micros(step)));
    assert_eq!(player.answer(), asked(Request::SeekTo(step)));

    // None of these asks anything of the app; the Play after them is the next request it hears.
    let other = ObjectPath::try_from("/dev/monochromatic/media_controls/track/2").expect("a path");
    panel.call(&name, PLAYER, "SetPosition", &(&other, micros(step)));
    panel.call(
        &name,
        PLAYER,
        "SetPosition",
        &(&current, micros(DURATION + step)),
    );
    panel.call(&name, PLAYER, "OpenUri", &("file:///nothing",));
    panel.call(
        &name,
        PROPERTIES,
        "Set",
        &(PLAYER, "Volume", Variant::from(0.5_f64)),
    );
    panel.call(
        &name,
        PROPERTIES,
        "Set",
        &(PLAYER, "Shuffle", Variant::from(true)),
    );
    panel.call(
        &name,
        PROPERTIES,
        "Set",
        &(PLAYER, "LoopStatus", Variant::from("Track")),
    );
    panel.call(&name, PLAYER, "Play", &());
    assert_eq!(player.answer(), asked(Request::Play));

    // Nothing playing: the player leaves the bus, and the next track brings it back.
    player.publish_nothing();
    wait_for("the player left the bus", || {
        return panel.players().is_empty().then_some(());
    });
    player.publish(2, "Again", position, true);
    let back = panel.name_of(player.id());
    wait_for("it plays", || {
        return (panel.property(&back, PLAYER, "PlaybackStatus") == text("Playing")).then_some(());
    });
    let complaints = player.end();
    assert!(!complaints.contains("panicked"), "{complaints}");
}

#[test]
fn plain_refreshes_move_the_position_and_send_no_signal() {
    let panel = Panel::start();
    let signals = panel.signals();
    let mut player = Player::start(&panel.bus.address);
    let from = Duration::from_secs(50);
    player.publish_at(1, "Title", from, true, Duration::ZERO);
    let name = panel.name_of(player.id());
    wait_for("it plays", || {
        return (panel.property(&name, PLAYER, "PlaybackStatus") == text("Playing")).then_some(());
    });
    // Positive control: the listener hears this player.
    wait_for_signal(
        &signals,
        "PropertiesChanged",
        "the player's first PropertiesChanged",
    );
    let _ = settled(&signals);

    // Updates more often than the music player makes them, up to three refreshes,
    // at moments the test gives the child's clock.
    for step in 1..=30_u64 {
        let offset = Duration::from_millis(step * 100);
        player.publish_at(1, "Title", from + offset, true, offset);
    }
    wait_for("the position was refreshed", || {
        let stored = panel
            .properties(&name, PLAYER)
            .remove("Position")
            .expect("a position");
        let value = i64::try_from(stored).ok()?;
        return (value >= micros(from + Duration::from_secs(3))).then_some(());
    });
    assert_eq!(settled(&signals), Vec::<String>::new());

    // A jump back that leaves the position near the one told last is still announced:
    // the position is where it was told about a second ago, and playing would have brought it further.
    let told_last = from + Duration::from_secs(100);
    player.publish_at(1, "Title", told_last, true, Duration::from_secs(4));
    wait_for_signal(&signals, "Seeked", "the jump forward");
    let _ = settled(&signals);
    player.publish_at(
        1,
        "Title",
        told_last + Duration::from_secs(50),
        true,
        Duration::from_secs(5),
    );
    wait_for_signal(&signals, "Seeked", "the jump forward by fifty seconds");
    let _ = settled(&signals);
    let again = told_last + Duration::from_secs(20);
    player.publish_at(1, "Title", again, true, Duration::from_secs(6));
    wait_for_signal(&signals, "Seeked", "the jump to again");
    let _ = settled(&signals);
    player.publish_at(
        1,
        "Title",
        again - Duration::from_millis(1200),
        true,
        Duration::from_secs(7),
    );
    // One for the jump to `again`, one for the jump back.
    wait_for_signal(&signals, "Seeked", "the jump back");
    let rest = settled(&signals);
    assert!(
        !rest.iter().any(|member| return member == "Seeked"),
        "{rest:?}"
    );
    player.end();
}

#[test]
fn two_copies_are_listed_under_two_names_and_one_outlives_the_other() {
    let panel = Panel::start();
    let mut first = Player::start(&panel.bus.address);
    first.publish(1, "First", Duration::ZERO, false);
    let first_name = panel.name_of(first.id());
    let mut second = Player::start(&panel.bus.address);
    second.publish(1, "Second", Duration::ZERO, false);
    let second_name = panel.name_of(second.id());
    let mut listed = panel.players();
    listed.sort();
    let mut both = vec![first_name.clone(), second_name];
    both.sort();
    assert_eq!(listed, both);
    second.end();
    wait_for("the second left", || {
        return (panel.players() == vec![first_name.clone()]).then_some(());
    });
    panel.call(&first_name, PLAYER, "Play", &());
    assert_eq!(first.answer(), format!("request {:?}", Request::Play));
    first.end();
}

#[test]
fn without_a_bus_there_is_one_warning_and_no_panic() {
    let runtime = std::env::var("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let mut player = Player::start(&format!(
        "unix:path={runtime}/no-bus-{}",
        std::process::id()
    ));
    player.publish(1, "Title", Duration::ZERO, true);
    player.publish(2, "Other", Duration::ZERO, true);
    player.publish_nothing();
    player.publish(3, "Third", Duration::ZERO, true);
    player.wait_for_complaint("could not start");
    player.ping();
    let complaints = player.end();
    assert!(!complaints.contains("panicked"), "{complaints}");
    let warnings: Vec<&str> = complaints
        .lines()
        .filter(|line| return line.contains("WARN"))
        .collect();
    assert_eq!(warnings.len(), 1, "{complaints}");
    assert!(warnings[0].contains("could not start"), "{complaints}");
}

/// How often each thread of the process `id` gave up the processor by itself.
fn voluntary_switches(id: u32) -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for entry in std::fs::read_dir(format!("/proc/{id}/task")).expect("the process has threads") {
        let thread = entry.expect("a thread").path();
        let status = std::fs::read_to_string(thread.join("status")).expect("a thread has a status");
        let line = status
            .lines()
            .find_map(|line| return line.strip_prefix("voluntary_ctxt_switches:"))
            .expect("the status counts switches");
        let name = std::fs::read_to_string(thread.join("comm")).expect("a thread has a name");
        let key = format!("{} {}", thread.display(), name.trim());
        counts.insert(key, line.trim().parse::<u64>().expect("a count"));
    }
    return counts;
}

#[test]
fn a_paused_players_threads_do_not_wake() {
    let panel = Panel::start();
    let mut player = Player::start(&panel.bus.address);
    player.publish(1, "Title", Duration::ZERO, true);
    let name = panel.name_of(player.id());
    let before_playing = voluntary_switches(player.id());
    player.publish(1, "Title", Duration::from_secs(30), false);
    wait_for("it is paused", || {
        return (panel.property(&name, PLAYER, "PlaybackStatus") == text("Paused")).then_some(());
    });
    // Positive control: a publication does wake threads, and the count shows it.
    assert_ne!(voluntary_switches(player.id()), before_playing);
    std::thread::sleep(Duration::from_secs(1));
    let still = voluntary_switches(player.id());
    assert!(
        still
            .keys()
            .any(|key| return key.ends_with("media-controls")),
        "{still:?}"
    );
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(voluntary_switches(player.id()), still);
    player.end();
}

/// A panel question waiting for a held interface is answered while another
/// object is registered on the same bus object server.
///
/// This is the order that used to hang:
/// the question took the object tree
/// read lock and waited for the held interface,
/// while the registration waited for the tree write lock.
#[test]
fn a_question_asked_while_an_interface_is_held_is_answered() {
    use std::sync::Arc;
    use std::sync::Mutex;
    use zbus::connection::Builder;
    use zbus::interface;

    struct Held {
        name: Arc<Mutex<String>>,
    }

    // The allow covers only this block.
    #[allow(
        clippy::disallowed_methods,
        reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
    )]
    const _: () = {
        #[interface(name = "test.Held")]
        impl Held {
            #[zbus(property)]
            fn name(&self) -> String {
                return self
                    .name
                    .lock()
                    .expect("the name lock is not poisoned")
                    .clone();
            }
        }
    };

    struct Other;

    // The allow covers only this block.
    #[allow(
        clippy::disallowed_methods,
        reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
    )]
    const _: () = {
        #[interface(name = "test.Other")]
        impl Other {}
    };

    let bus = PrivateBus::start();
    let panel = bus
        .connect(Duration::from_secs(10))
        .expect("the panel connects");
    let name: Arc<Mutex<String>> = Arc::new(Mutex::new("first".to_string()));
    let service = zbus::block_on(
        Builder::address(bus.address.as_str())
            .serve_at(
                "/test",
                Held {
                    name: name.clone(),
                },
            )
            .name("test.Held")
            .build(),
    )
    .expect("the service connects");
    let held = zbus::block_on(service.object_server().interface::<_, Held>("/test"))
        .expect("the held interface exists");
    let guard = zbus::block_on(held.get_mut());
    name.lock().expect("the name lock is not poisoned").clear();
    name.lock()
        .expect("the name lock is not poisoned")
        .push_str("second");
    let caller = panel.clone();
    let asker = std::thread::spawn(move || {
        return zbus::block_on(caller.call_method(
            Some("test.Held"),
            "/test",
            Some("org.freedesktop.DBus.Properties"),
            "GetAll",
            &("test.Held",),
        ))
        .expect("the service answers the question");
    });
    std::thread::sleep(Duration::from_millis(200));
    let (registered, answer) = mpsc::channel();
    let adder = std::thread::spawn(move || {
        zbus::block_on(service.object_server().at::<_, Other>("/other", Other))
            .expect("the other object is registered");
        if registered.send(service).is_err() {
            return;
        }
    });
    let answered_service = answer
        .recv_timeout(Duration::from_secs(5))
        .expect("the other object was not registered while the question waited");
    drop(guard);
    let reply = asker.join().expect("the asker thread finishes");
    let properties: HashMap<String, OwnedVariant> =
        reply.body().deserialize().expect("properties are a map");
    assert_eq!(
        format!("{:?}", properties.get("Name").expect("the name property")),
        text("second")
    );
    adder.join().expect("the adder thread finishes");
    drop(answered_service);
}
