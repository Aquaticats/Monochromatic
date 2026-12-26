//! What makes a recording service stand for a desktop's notification server:
//! it says who it is,
//! hears KConfig's signal that a configuration file changed
//! and keeps,
//! in order,
//! what arrived,
//! for tests only.

/// Imports the map type a signal's changes arrive in,
/// and the sorted one that a test compares them with.
use std::collections::{
    BTreeMap,
    HashMap,
};
/// Imports the path of the file a stand-in looks for.
use std::path::PathBuf;
/// Imports the shared ownership and lock types of what arrived.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the connection and message types of the D-Bus client.
use zbus::{
    Connection,
    Message,
};

/// What arrived at a service that stands for a desktop,
/// in the order it arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrived {
    /// `GetServerInformation`,
    /// by which a caller asks who serves notifications.
    ServerInformationAsked,
    /// KConfig's signal that a configuration file changed.
    ConfigChanged {
        /// The object path,
        /// which names the file.
        path: String,
        /// Each changed group with its changed keys;
        /// the byte `0x1d` separates a group from the groups inside it.
        changes: BTreeMap<String, Vec<String>>,
    },
    /// A `Notify` call.
    Notify {
        /// Whether the watched file existed as the call arrived.
        watched_file_was_there: bool,
    },
}

/// What a service that stands for a desktop has seen,
/// shared with the test.
pub type Arrivals = Arc<Mutex<Vec<Arrived>>>;

/// What a service that stands for a desktop keeps.
#[derive(Clone)]
pub(super) struct Desktop {
    /// Whether it says it is Plasma.
    plasma: bool,
    /// The file looked for as each notification arrives.
    watched: PathBuf,
    /// What arrived.
    arrivals: Arrivals,
}

/// Methods of `Desktop`.
impl Desktop {
    /// A desktop that says it is Plasma or not,
    /// looking for `watched` at each notification,
    /// and where it keeps what arrives.
    pub(super) fn new(
        plasma: bool,
        watched: PathBuf,
    ) -> (Desktop, Arrivals) {
        let arrivals: Arrivals = Arc::new(Mutex::new(Vec::new()));
        let desktop = Desktop {
            plasma,
            watched,
            arrivals: Arc::clone(&arrivals),
        };
        return (desktop, arrivals);
    }

    /// Keeps one thing that arrived.
    fn saw(
        &self,
        arrived: Arrived,
    ) {
        self.arrivals
            .lock()
            .expect("the arrivals lock is not poisoned")
            .push(arrived);
    }

    /// Keeps a notification,
    /// with whether the watched file existed as it arrived.
    pub(super) fn notified(&self) {
        self.saw(Arrived::Notify {
            watched_file_was_there: self.watched.exists(),
        });
    }
}

/// What a service says of itself to `GetServerInformation`:
/// name,
/// vendor,
/// version and specification version.
/// Plasma's name,
/// vendor and specification version are those of its source,
/// `libnotificationmanager/server_p.cpp` of Plasma 6.8.4.
pub(super) fn server_information(
    plasma: bool
) -> (&'static str, &'static str, &'static str, &'static str) {
    if plasma {
        return ("Plasma", "KDE", "6.8.4", "1.2");
    }
    return ("recording notification service", "tests", "0", "1.2");
}

/// The changed groups and keys of KConfig's signal,
/// as a test compares them.
fn changed_configuration(changes: HashMap<String, Vec<Vec<u8>>>) -> BTreeMap<String, Vec<String>> {
    return changes
        .into_iter()
        .map(|(group, keys)| return (group, keys.into_iter().map(as_text).collect()))
        .collect();
}

/// A key's name,
/// which the signal carries as bytes.
fn as_text(key: Vec<u8>) -> String {
    return String::from_utf8_lossy(&key).into_owned();
}

/// Asks the bus to hand `connection` every `ConfigChanged` signal of KConfig,
/// as a running Plasma does.
pub(super) fn listen_for_changed_configuration(connection: &Connection) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.kde.kconfig.notify")
        .build()
        .expect("a valid match rule");
    zbus::block_on(async {
        zbus::fdo::DBusProxy::new(connection)
            .await
            .expect("the bus daemon answers")
            .add_match_rule(rule)
            .await
            .expect("the bus daemon takes the match rule");
    });
}

/// Answers `message` when it is one that concerns who the server is or what a configuration file holds,
/// and gives nothing for any other.
/// Every recording service says who it is;
/// only a stand-in for a desktop keeps what it saw,
/// and only one listens for the signal.
pub(super) async fn answered_about_the_desktop(
    connection: &Connection,
    message: &Message,
    desktop: Option<&Desktop>,
) -> Option<zbus::Result<()>> {
    let header = message.header();
    let member: &str = header.member()?.as_str();
    if member == "GetServerInformation" {
        if let Some(stand_in) = desktop {
            stand_in.saw(Arrived::ServerInformationAsked);
        }
        let plasma = matches!(
            desktop,
            Some(Desktop {
                plasma: true,
                ..
            })
        );
        return Some(connection.reply(&header, &server_information(plasma)).await);
    }
    if member != "ConfigChanged" {
        return None;
    }
    if let Some(stand_in) = desktop
        && let Some(path) = header.path()
        && let Ok(changes) = message
            .body()
            .deserialize::<HashMap<String, Vec<Vec<u8>>>>()
    {
        stand_in.saw(Arrived::ConfigChanged {
            path: path.to_string(),
            changes: changed_configuration(changes),
        });
    }
    return Some(Ok(()));
}
