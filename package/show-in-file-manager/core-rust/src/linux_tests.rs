//! Tests of Linux selection,
//! the portal,
//! the folder fallback and the free caller thread.
//!
//! Every bus is a private `dbus-daemon`;
//! no test reaches the person's session bus or starts a real file manager.

use super::*;
use monochromatic_waiting_in_tests::{
    A_HANG,
    returns_while_held,
};
use std::io::{
    BufRead,
    BufReader,
};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::{
    Mutex,
    mpsc,
};

/// A `dbus-daemon` of the test's own on a private socket,
/// killed and its socket folder removed on drop.
struct PrivateBus {
    child: Child,
    folder: PathBuf,
    address: String,
}

impl PrivateBus {
    fn start() -> Self {
        static BUSES: AtomicU32 = AtomicU32::new(0);
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .expect("XDG_RUNTIME_DIR holds the short socket folder");
        let folder = PathBuf::from(runtime).join(format!(
            "sbus-{}-{}",
            std::process::id(),
            BUSES.fetch_add(1, AtomicOrdering::SeqCst)
        ));
        std::fs::create_dir_all(&folder).expect("the bus folder is made");
        let config = folder.join("bus.conf");
        let text = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
             \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n\
             <busconfig><type>session</type><listen>unix:dir={}</listen><auth>EXTERNAL</auth>\
             <policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>\
             <allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>\n",
            folder.display()
        );
        std::fs::write(&config, text).expect("the bus config is written");
        let complaints = folder.join("stderr");
        let mut child = Command::new("dbus-daemon")
            .arg("--nofork")
            .arg("--print-address=1")
            .arg(format!("--config-file={}", config.display()))
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(&complaints).expect("the daemon's stderr file is made"))
            .spawn()
            .expect("dbus-daemon must be installed to run the bus tests");
        let stdout = child.stdout.take().expect("the daemon's stdout is piped");
        let mut printed = String::new();
        BufReader::new(stdout)
            .read_line(&mut printed)
            .expect("the daemon prints its address");
        let address = printed.trim().to_string();
        assert!(address.starts_with("unix:"), "dbus-daemon gave {address:?}");
        return Self {
            child,
            folder,
            address,
        };
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}
use std::sync::atomic::{
    AtomicU32,
    Ordering as AtomicOrdering,
};

/// How the played FileManager1 answers a call.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FileManagerBehaviour {
    /// Records the call and answers success.
    Answers,
    /// Answers a D-Bus error.
    Refuses,
    /// Takes the call and never answers.
    Silent,
    /// Waits for the release channel before answering success.
    Held,
}

/// The played `org.freedesktop.FileManager1`.
struct PlayedFileManager {
    behaviour: FileManagerBehaviour,
    calls: Arc<Mutex<Vec<(Vec<String>, String)>>>,
    release: Arc<Mutex<Option<std::sync::mpsc::Receiver<()>>>>,
}

/// How the played portal answers a call.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PortalBehaviour {
    /// Answers success and emits Response 0.
    Answers,
    /// Refuses the method call with a D-Bus error.
    Refuses,
    /// Answers the handle and never emits Response.
    Silent,
    /// Disconnects before answering the method call.
    Hangs,
}

/// One recorded `OpenDirectory` call.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PortalCall {
    fd_path: String,
    parent_window: String,
    activation_token: Option<String>,
    handle_token: Option<String>,
}

/// The played `org.freedesktop.portal.OpenURI`.
struct PlayedPortal {
    behaviour: PortalBehaviour,
    calls: Arc<Mutex<Vec<PortalCall>>>,
}

/// The served interfaces,
/// in a module of its own so the allowance covers the macro's code and nothing else.
mod served {
    #![allow(
        clippy::disallowed_methods,
        reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
    )]

    use super::*;

    /// The freedesktop file manager interface.
    #[zbus::interface(name = "org.freedesktop.FileManager1")]
    impl PlayedFileManager {
        /// `ShowItems(as uri_list, s startup_id)`.
        async fn show_items(
            &self,
            uri_list: Vec<String>,
            startup_id: String,
        ) -> zbus::fdo::Result<()> {
            match self.behaviour {
                FileManagerBehaviour::Silent => {
                    std::future::pending::<()>().await;
                }
                FileManagerBehaviour::Held => {
                    let receiver = self
                        .release
                        .lock()
                        .expect("the release lock is not poisoned")
                        .take();
                    if let Some(held) = receiver {
                        let _ = held.recv_timeout(A_HANG);
                    }
                }
                FileManagerBehaviour::Answers | FileManagerBehaviour::Refuses => {}
            }
            self.calls
                .lock()
                .expect("the call lock is not poisoned")
                .push((uri_list, startup_id));
            if self.behaviour == FileManagerBehaviour::Refuses {
                return Err(zbus::fdo::Error::Failed("refused on purpose".to_string()));
            }
            return Ok(());
        }
    }

    /// The portal's OpenURI interface.
    #[zbus::interface(name = "org.freedesktop.portal.OpenURI")]
    impl PlayedPortal {
        /// `OpenDirectory(s parent_window, h fd, a{sv} options) -> o handle`.
        async fn open_directory(
            &self,
            parent_window: String,
            fd: zbus::OwnedFd,
            options: HashMap<String, OwnedVariant>,
            #[zbus(header)] header: zbus::message::Header<'_>,
            #[zbus(connection)] connection: &zbus::Connection,
        ) -> zbus::fdo::Result<zbus::OwnedObjectPath> {
            if self.behaviour == PortalBehaviour::Hangs {
                std::future::pending::<()>().await;
            }
            if self.behaviour == PortalBehaviour::Refuses {
                return Err(zbus::fdo::Error::Failed("refused on purpose".to_string()));
            }
            let number = fd.as_raw_fd();
            let fd_path = std::fs::read_link(format!("/proc/self/fd/{number}"))
                .expect("the descriptor names a file")
                .to_string_lossy()
                .into_owned();
            let activation_token = options
                .get("activation_token")
                .and_then(|value| return String::try_from(value.clone()).ok());
            let handle_token = options
                .get("handle_token")
                .and_then(|value| return String::try_from(value.clone()).ok());
            self.calls
                .lock()
                .expect("the call lock is not poisoned")
                .push(PortalCall {
                    fd_path,
                    parent_window,
                    activation_token,
                    handle_token: handle_token.clone(),
                });
            let sender = header
                .sender()
                .map(|name| return name.to_string())
                .unwrap_or_default();
            let sender_part = sender
                .strip_prefix(':')
                .unwrap_or(&sender)
                .replace('.', "_");
            let token = handle_token.unwrap_or_else(|| return "t".to_string());
            let handle = zbus::OwnedObjectPath::try_from(format!(
                "/org/freedesktop/portal/desktop/request/{sender_part}/{token}"
            ))?;
            if self.behaviour == PortalBehaviour::Answers {
                let results: HashMap<String, OwnedVariant> = HashMap::new();
                connection
                    .emit_signal(
                        Some(sender.as_str()),
                        handle.as_str(),
                        "org.freedesktop.portal.Request",
                        "Response",
                        &(0_u32, results),
                    )
                    .await?;
            }
            return Ok(handle);
        }
    }
}

/// A folder and song of one test,
/// with a private bus and a recording folder opener;
/// removed when the test ends.
struct Stage {
    root: PathBuf,
    song: PathBuf,
    opened: Arc<Mutex<Vec<PathBuf>>>,
    bus: PrivateBus,
}

impl Stage {
    /// Builds a stage whose song has `name`.
    fn new(name: &str) -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let root = std::env::current_exe()
            .expect("the test program has a path")
            .with_file_name(format!(
                "show-in-file-manager-{}-{}",
                std::process::id(),
                MADE.fetch_add(1, AtomicOrdering::SeqCst)
            ));
        std::fs::create_dir_all(root.join("Music")).expect("the music folder is made");
        let song = root.join("Music").join(name);
        std::fs::write(&song, b"the sound").expect("the song is written");
        return Self {
            root,
            song,
            opened: Arc::new(Mutex::new(Vec::new())),
            bus: PrivateBus::start(),
        };
    }

    /// The surroundings of one call;
    /// the folder opener records what it was asked to open.
    fn surroundings(
        &self,
        in_flatpak: bool,
        bound: Duration,
    ) -> Surroundings {
        let opened = Arc::clone(&self.opened);
        return Surroundings {
            bus: Some(self.bus.address.clone()),
            in_flatpak,
            open_folder: Arc::new(move |folder| {
                opened
                    .lock()
                    .expect("the opened lock is not poisoned")
                    .push(folder.to_path_buf());
                return Ok(());
            }),
            bound,
        };
    }

    /// Opens asked of the folder fallback.
    fn opened_folders(&self) -> Vec<PathBuf> {
        return self
            .opened
            .lock()
            .expect("the opened lock is not poisoned")
            .clone();
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Starts a played FileManager1 on this stage's bus.
fn serve_file_manager(
    stage: &Stage,
    behaviour: FileManagerBehaviour,
) -> (
    zbus::Connection,
    Arc<Mutex<Vec<(Vec<String>, String)>>>,
    Arc<Mutex<Option<std::sync::mpsc::Receiver<()>>>>,
) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let release = Arc::new(Mutex::new(None));
    let played = PlayedFileManager {
        behaviour,
        calls: Arc::clone(&calls),
        release: Arc::clone(&release),
    };
    let connection = zbus::block_on(async {
        return zbus::connection::Builder::address(stage.bus.address.as_str())
            .name("org.freedesktop.FileManager1")
            .serve_at("/org/freedesktop/FileManager1", played)
            .build()
            .await;
    })
    .expect("the played file manager starts");
    return (connection, calls, release);
}

/// Starts a played portal on this stage's bus.
fn serve_portal(
    stage: &Stage,
    behaviour: PortalBehaviour,
) -> (zbus::Connection, Arc<Mutex<Vec<PortalCall>>>) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let played = PlayedPortal {
        behaviour,
        calls: Arc::clone(&calls),
    };
    let connection = zbus::block_on(async {
        return zbus::connection::Builder::address(stage.bus.address.as_str())
            .name("org.freedesktop.portal.Desktop")
            .serve_at("/org/freedesktop/portal/desktop", played)
            .build()
            .await;
    })
    .expect("the played portal starts");
    return (connection, calls);
}

#[test]
fn the_file_manager_gets_the_exact_address_and_the_token() {
    let stage = Stage::new("song, name #1 100% 'quoted' \"double\" 日本語.flac");
    let _service = serve_file_manager(&stage, FileManagerBehaviour::Answers);
    let surroundings = stage.surroundings(false, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, Some("activation-token-1"), &surroundings);
    assert_eq!(answer, Ok(Shown::Selected));
    let calls = _service
        .1
        .lock()
        .expect("the call lock is not poisoned")
        .clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1, "activation-token-1");
    assert_eq!(
        calls[0].0,
        vec![format!(
            "file://{}/Music/song%2C%20name%20%231%20100%25%20%27quoted%27%20%22double%22%20%E6%97%A5%E6%9C%AC%E8%AA%9E.flac",
            stage.root.display()
        )]
    );
    assert!(
        stage.opened_folders().is_empty(),
        "no folder-only fallback ran"
    );
}

#[test]
fn a_missing_file_manager_opens_the_folder() {
    let stage = Stage::new("missing.flac");
    let surroundings = stage.surroundings(false, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(
        stage.opened_folders(),
        vec![stage.song.parent().expect("a parent").to_path_buf()]
    );
}

#[test]
fn a_file_manager_error_opens_the_folder() {
    let stage = Stage::new("refused.flac");
    let _service = serve_file_manager(&stage, FileManagerBehaviour::Refuses);
    let surroundings = stage.surroundings(false, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn a_file_manager_that_never_answers_opens_the_folder() {
    let stage = Stage::new("silent.flac");
    let _service = serve_file_manager(&stage, FileManagerBehaviour::Silent);
    let surroundings = stage.surroundings(false, Duration::from_millis(200));
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn the_portal_gets_the_file_descriptor_and_the_token() {
    let stage = Stage::new("lent song, #2 100% 日本語.flac");
    let _service = serve_portal(&stage, PortalBehaviour::Answers);
    let surroundings = stage.surroundings(true, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, Some("portal-token"), &surroundings);
    assert_eq!(answer, Ok(Shown::Selected));
    let calls = _service
        .1
        .lock()
        .expect("the call lock is not poisoned")
        .clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].fd_path, stage.song.to_string_lossy());
    assert_eq!(calls[0].parent_window, "");
    assert_eq!(calls[0].activation_token.as_deref(), Some("portal-token"));
    assert!(
        calls[0].handle_token.is_some(),
        "the portal receives a handle token"
    );
    assert!(stage.opened_folders().is_empty());
}

#[test]
fn a_missing_portal_opens_the_folder() {
    let stage = Stage::new("no-portal.flac");
    let surroundings = stage.surroundings(true, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn a_portal_error_opens_the_folder() {
    let stage = Stage::new("portal-refused.flac");
    let _service = serve_portal(&stage, PortalBehaviour::Refuses);
    let surroundings = stage.surroundings(true, STEP_BOUND);
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn a_portal_that_never_answers_opens_the_folder() {
    let stage = Stage::new("portal-silent.flac");
    let _service = serve_portal(&stage, PortalBehaviour::Silent);
    let surroundings = stage.surroundings(true, Duration::from_millis(200));
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn a_portal_call_that_never_answers_opens_the_folder() {
    let stage = Stage::new("portal-hangs.flac");
    let _service = serve_portal(&stage, PortalBehaviour::Hangs);
    let surroundings = stage.surroundings(true, Duration::from_millis(200));
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(answer, Ok(Shown::FolderOpened));
    assert_eq!(stage.opened_folders().len(), 1);
}

#[test]
fn the_caller_thread_is_free_while_the_file_manager_holds_the_call() {
    let stage = Stage::new("held.flac");
    let (_service, _calls, release) = serve_file_manager(&stage, FileManagerBehaviour::Held);
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    *release.lock().expect("the release lock is not poisoned") = Some(release_rx);
    let surroundings = stage.surroundings(false, STEP_BOUND);
    let (answer_tx, answer_rx) = mpsc::channel::<Answer>();
    let guard_release = release_tx.clone();
    let started = returns_while_held(
        "show_in_file_manager held the caller thread until the file manager answered",
        move || {
            let _ = guard_release.send(());
        },
        || {
            let path = stage.song.clone();
            return crate::in_background(
                &path,
                None,
                move |answer| {
                    let _ = answer_tx.send(answer);
                },
                move |copied_path, token| {
                    return show_in_surroundings(&copied_path, token.as_deref(), &surroundings);
                },
            );
        },
    );
    assert!(started.is_ok(), "the worker started");
    assert!(
        answer_rx.try_recv().is_err(),
        "the answer waits for the held service"
    );
    release_tx.send(()).expect("the service is released");
    let answer = answer_rx.recv_timeout(A_HANG).expect("the answer arrives");
    assert_eq!(answer, Ok(Shown::Selected));
}

#[test]
fn the_folder_opener_failure_is_reported() {
    let stage = Stage::new("opener-fails.flac");
    let surroundings = Surroundings {
        bus: Some(stage.bus.address.clone()),
        in_flatpak: false,
        open_folder: Arc::new(|_folder| return Err("xdg-open: not found".to_string())),
        bound: Duration::from_millis(200),
    };
    let answer = show_in_surroundings(&stage.song, None, &surroundings);
    assert_eq!(
        answer,
        Err(ShowError::CouldNotStart("xdg-open: not found".to_string()))
    );
}

#[test]
fn a_root_path_has_no_folder() {
    let answer = show_in_surroundings(
        Path::new("/"),
        None,
        &Surroundings {
            bus: None,
            in_flatpak: false,
            open_folder: Arc::new(|_folder| return Ok(())),
            bound: Duration::from_millis(10),
        },
    );
    assert_eq!(answer, Err(ShowError::NoFolder(PathBuf::from("/"))));
}

#[test]
fn the_file_address_writer_grows_linearly_with_escaped_names() {
    monochromatic_time_growth_with_input_size::assert_time_grows_linearly(
        "a file address whose name is percent escapes",
        1_000,
        |escapes: usize| return format!("/music/{}", "%C3%BC".repeat(escapes)),
        |path: &mut String| {
            let address: String = file_address_of(Path::new(path.as_str()));
            std::hint::black_box(address);
        },
    );
}
