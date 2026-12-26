//! What the tests of a channel's creation share:
//! a person with folders of their own,
//! a notification sent on a private bus,
//! and the person's own hand on the switches.
//! Nothing here reaches the files,
//! the bus or the screen of whoever runs the tests.

use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
use std::time::Duration;

use crate::linux::Poster;
use crate::linux::channel_folders::ChannelFolders;
use crate::linux::dbus_step_bound::{
    DBUS_STEP_BOUND,
    connect,
};
use crate::linux::recording_server::PrivateBus;
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Channel,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};

/// Longer than any wait of a test that is not about the wait,
/// so that a busy computer does not fail a test about what is written.
pub(super) const PATIENT: Duration = Duration::from_secs(60);

/// How many persons this test process has made.
static MADE: AtomicU32 = AtomicU32::new(0);

/// A person with a home,
/// a data and a config folder of their own,
/// removed on drop.
pub(crate) struct APerson {
    /// The folder that holds the three.
    folder: PathBuf,
}

impl APerson {
    /// A person whose data and config folders do not exist yet.
    pub(crate) fn new() -> APerson {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .expect("XDG_RUNTIME_DIR holds the folders of a test");
        let number = MADE.fetch_add(1, Ordering::SeqCst);
        let folder = Path::new(&runtime).join(format!("channel-{}-{number}", std::process::id()));
        std::fs::create_dir_all(folder.join("home")).expect("the home of the test is made");
        return APerson {
            folder,
        };
    }

    /// The folder that holds everything of this person.
    pub(super) fn folder(&self) -> &Path {
        return &self.folder;
    }

    /// Where the crate is to create this person's channels.
    pub(crate) fn folders(&self) -> ChannelFolders {
        return ChannelFolders {
            data: self.folder.join("data"),
            config: self.folder.join("config"),
            system_configs: vec![self.folder.join("system")],
            longest_wait: PATIENT,
        };
    }

    /// The file of the channel `name`.
    pub(super) fn channel_file(
        &self,
        name: &str,
    ) -> PathBuf {
        return self
            .folder
            .join("data/knotifications6")
            .join(format!("{name}.notifyrc"));
    }

    /// What `plasmanotifyrc` holds,
    /// empty when there is none.
    pub(super) fn switches(&self) -> String {
        return std::fs::read_to_string(self.folder.join("config/plasmanotifyrc"))
            .unwrap_or_default();
    }

    /// Whether neither the data nor the config folder was made.
    pub(super) fn has_nothing(&self) -> bool {
        return !self.folder.join("data").exists() && !self.folder.join("config").exists();
    }

    /// Writes the person's `plasmanotifyrc` as it stands before a test.
    pub(super) fn had_switches(
        &self,
        text: &str,
    ) {
        std::fs::create_dir_all(self.folder.join("config")).expect("the config folder is made");
        std::fs::write(self.folder.join("config/plasmanotifyrc"), text)
            .expect("the switches are written");
    }

    /// A program of KDE run for this person alone,
    /// with no bus of anybody's.
    pub(super) fn program(
        &self,
        program: &str,
    ) -> Command {
        let folders = self.folders();
        let mut command = Command::new(program);
        command
            .env("HOME", self.folder.join("home"))
            .env("XDG_DATA_HOME", &folders.data)
            .env("XDG_CONFIG_HOME", &folders.config)
            .env("XDG_CONFIG_DIRS", self.folder.join("system"))
            .env("LANG", "C.UTF-8")
            .env("LC_ALL", "C.UTF-8")
            .env("DBUS_SESSION_BUS_ADDRESS", "disabled:");
        return command;
    }

    /// The person's own hand on the switch of pop-ups of the channel `name`:
    /// `--delete` is what System Settings does when pop-ups are switched on again,
    /// and `true` what it writes over a default of the system.
    /// KDE's own writer does it,
    /// which also shows that it reads what the crate wrote.
    pub(super) fn sets_pop_up_switch(
        &self,
        name: &str,
        last_words: &[&str],
    ) {
        let status = self
            .program("kwriteconfig6")
            .args([
                "--file",
                "plasmanotifyrc",
                "--group",
                "Services",
                "--group",
                name,
            ])
            .args(["--key", "ShowPopups"])
            .args(last_words)
            .status()
            .expect("kwriteconfig6 is installed for the channel tests");
        assert!(status.success(), "kwriteconfig6 ended with {status}");
    }

    /// What KDE's own reader gives for one entry of the switches,
    /// empty when there is none.
    pub(super) fn switch_kde_reads(
        &self,
        name: &str,
        key: &str,
    ) -> String {
        let output = self
            .program("kreadconfig6")
            .args([
                "--file",
                "plasmanotifyrc",
                "--group",
                "Services",
                "--group",
                name,
            ])
            .args(["--key", key])
            .output()
            .expect("kreadconfig6 is installed for the channel tests");
        return String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string();
    }
}

impl Drop for APerson {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.folder) {
            tracing::debug!(%error, "the folder of a test's person could not be removed");
        }
    }
}

/// A poster on `bus` that creates its channels in `folders`.
pub(super) fn poster(
    bus: &PrivateBus,
    folders: ChannelFolders,
) -> Poster {
    let address = bus.address.clone();
    let identity = AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: String::new(),
        windows_app_user_model_id: String::new(),
        icon_file: None,
        desktop_entry: String::new(),
        app_name: "Example".to_string(),
        app_icon: String::new(),
    };
    return Poster::on_bus(
        identity,
        Box::new(move || {
            return connect(
                zbus::connection::Builder::address(address.as_str()),
                DBUS_STEP_BOUND,
            );
        }),
    )
    .with_channel_folders(folders);
}

/// Posts one notification of `channel` with a poster of its own,
/// as a new program would.
pub(super) fn post(
    bus: &PrivateBus,
    folders: ChannelFolders,
    channel: &Channel,
) {
    poster(bus, folders)
        .post(&notice(Some(channel.clone())), None)
        .expect("the notification is posted");
}

/// A notification of `channel`.
pub(super) fn notice(channel: Option<Channel>) -> Notice {
    return Notice {
        title: "A title".to_string(),
        body: "A text.".to_string(),
        urgency: Urgency::Normal,
        channel,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

/// A channel called `name` that starts without a pop-up.
pub(crate) fn quiet(name: &str) -> Channel {
    return Channel {
        name: name.to_string(),
        title: "Crashes".to_string(),
        description: "A program ended by itself".to_string(),
        icon: "tools-report-bug".to_string(),
        starts_without_pop_up: true,
    };
}

/// The file of a channel as the crate writes it,
/// for a channel whose texts need no escaping.
pub(super) fn file_of_plain_texts(channel: &Channel) -> String {
    let Channel {
        title,
        description,
        icon,
        ..
    } = channel;
    return format!(
        "[Global]\nName={title}\nComment={description}\nIconName={icon}\n\n\
         [Event/notification]\nName={title}\nComment={description}\nAction=Popup\n"
    );
}
