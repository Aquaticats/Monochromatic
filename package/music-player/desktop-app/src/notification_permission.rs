//! Whether the person lets the player notify them,
//! watched on a thread of its own (D152).
//!
//! macOS answers only after a wait,
//! and the Windows notification settings are another program,
//! so neither the window's thread nor a timer reads the permission:
//! the app asks for a read when it starts,
//! when its window comes to the front and when the page opens.
//! A read that differs from the one before is reported as a change.
//! `ask_permission` is called in one place in the whole player:
//! here,
//! for a press on macOS (D151) and once in the life of the app at the first measuring (D170).
//! While that question waits for an answer the window says what the permission is for,
//! so the watch tells the app when a question starts and ends.
//! The system takes an answer from the notification center later than any call waits,
//! so a waiting question is read again every second for a while.

/// Imports the file that remembers that the person was asked.
use std::path::PathBuf;
/// Imports the shared pointer through which every clone of the watch reaches one thread.
use std::sync::Arc;
/// Imports how a wait on the queue ends without an input:
/// the time passed,
/// or the queue closed.
use std::sync::mpsc::RecvTimeoutError;
/// Imports a length of time.
use std::time::Duration;

/// Imports the crate's way to read and ask.
use monochromatic_desktop_notification::Poster;
/// Imports what the system says about the permission and how the app names itself.
use monochromatic_desktop_notification::notice::{
    AppIdentity,
    Permission,
};
/// Imports the thread and queue a notifier runs on.
use monochromatic_desktop_notification::notifier_thread::NotifierThread;

/// What the window says while the system's question about notifications waits (D170):
/// the player posts about measuring and about problems,
/// such as files that can't be played and folders it can't write to.
/// The words are the Permissions page's,
/// shortened by its mention of a missing folder;
/// the Android app says the same sentence.
/// `&str` is a borrowed text,
/// here one built into the program.
pub const NOTIFICATION_REASON: &str = concat!(
    "Notifications tell you about measuring and about problems, ",
    "such as a file that can't be played.",
);

/// How often a question that waits for an answer is read again.
const WAITING_READ_EVERY: Duration = Duration::from_secs(1);

/// How many of those reads there are;
/// after them the reads at the window's coming to the front find a late answer.
const WAITING_READS: u32 = 60;

/// The file in the player's configuration folder that says the person was asked.
const ASKED_MARK: &str = "notification-question-asked";

/// What:
/// `PermissionSystem` is a system whose Permissions page has a notification row;
/// an `enum` is TypeScript's union of names.
/// Why:
/// the press differs between them,
/// and a test on Linux plays either.
/// Linux itself has no such permission,
/// so it has no name here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionSystem {
    /// macOS asks the person once,
    /// and only its System Settings change the answer.
    MacOs,
    /// Windows asks nobody;
    /// its Settings switch the app's notifications off and on.
    Windows,
}

/// Methods of `PermissionSystem`.
impl PermissionSystem {
    /// The system this program was built for;
    /// `None` where the page shows no row.
    pub fn of_this_build() -> Option<PermissionSystem> {
        // `cfg!(...)` is true in a build for that system.
        if cfg!(target_os = "macos") {
            return Some(PermissionSystem::MacOs);
        }
        if cfg!(windows) {
            return Some(PermissionSystem::Windows);
        }
        return None;
    }
}

/// What:
/// `SystemSettings` is what the watch needs of the system;
/// a `trait` is TypeScript's interface.
/// Why:
/// a test plays the system.
pub trait SystemSettings {
    /// What the system says now;
    /// asks the person nothing.
    fn permission(&mut self) -> Permission;
    /// Whether this player asked the person before,
    /// in this run or an earlier one.
    fn asked_before(&mut self) -> bool;
    /// Remember that the person was asked.
    fn remember_asked(&mut self);
    /// Ask the person,
    /// once;
    /// called only on macOS while they were not asked.
    fn ask_permission(&mut self) -> Permission;
    /// Open the place in the system's settings where the answer is changed.
    fn open_settings(&mut self);
}

/// The program and the address that open the notification settings of a system.
/// macOS is given the pane without an app named in it,
/// because the link that names one fails for an app
/// that has not asked yet;
/// Windows has no documented link to one app's page from outside a package.
pub fn settings_opener(system: PermissionSystem) -> (&'static str, &'static str) {
    return match system {
        PermissionSystem::MacOs => (
            "open",
            "x-apple.systempreferences:com.apple.Notifications-Settings.extension",
        ),
        // `explorer.exe` hands the address to Windows without opening a console window.
        PermissionSystem::Windows => ("explorer.exe", "ms-settings:notifications"),
    };
}

/// The system this program runs on.
pub struct DesktopSettings {
    /// The notification crate's way to read and ask.
    poster: Poster,
    /// The file that says the person was asked;
    /// `None` without a configuration folder.
    /// `Option<PathBuf>` is "a path or nothing".
    asked_mark: Option<PathBuf>,
}

/// The mark's path inside the player's configuration folder;
/// `join` adds a file name to a path.
fn asked_mark_in(folder: PathBuf) -> PathBuf {
    return folder.join(ASKED_MARK);
}

/// Methods of `DesktopSettings`.
impl DesktopSettings {
    /// Build it for the app named by `identity`;
    /// nothing is asked of the system.
    pub fn new(identity: AppIdentity) -> DesktopSettings {
        // `.map(..)` changes the folder if there is one.
        let asked_mark = crate::identity::config_dir().map(asked_mark_in);
        return DesktopSettings {
            poster: Poster::session(identity),
            asked_mark,
        };
    }
}

/// Creates the folder if needed and the mark in it.
/// `&std::path::Path` lends a path;
/// `std::io::Result<()>` is success or a file error.
fn write_mark(mark: &std::path::Path) -> std::io::Result<()> {
    // `if let Some` runs for a path that has a folder; `?` passes a failure to the caller.
    if let Some(folder) = mark.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // `b""` is no bytes. No `fsync`: a power cut costs one more question, nothing else.
    return std::fs::write(mark, b"");
}

/// The real answers.
impl SystemSettings for DesktopSettings {
    /// Read by the poster,
    /// which asks nothing.
    fn permission(&mut self) -> Permission {
        return self.poster.permission();
    }

    /// The mark's presence is the answer.
    /// Without a folder to keep it in,
    /// the person counts as asked,
    /// so the app never asks by itself again and again.
    fn asked_before(&mut self) -> bool {
        // `let Some(..) = .. else` returns early when there is no path; `&` only lends the path.
        let Some(mark) = &self.asked_mark else {
            return true;
        };
        return mark.exists();
    }

    /// Writes the empty mark.
    fn remember_asked(&mut self) {
        let Some(mark) = &self.asked_mark else {
            return;
        };
        if let Err(error) = write_mark(mark) {
            // `%error` puts the error's text into the log line.
            tracing::warn!(%error, "the question about notifications could not be remembered; it may come again");
        }
    }

    /// The one call in the player that asks the person.
    fn ask_permission(&mut self) -> Permission {
        return self.poster.ask_permission();
    }

    /// Runs the system's own opener on the address of its notification settings.
    fn open_settings(&mut self) {
        // `let ... else` returns early on a system without a row.
        let Some(system) = PermissionSystem::of_this_build() else {
            return;
        };
        // `status` runs the program and waits for it to end; the watch has its own thread, so nobody waits on it.
        // Its exit code says nothing here: Explorer ends with 1 also when it opened the page.
        open_settings_with(system, run_and_wait);
    }
}

/// Run the opener and wait for it to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAndWait(command: Command): void { execFileSync(command.program, command.args); }
/// ```
fn run_and_wait(mut command: std::process::Command) -> std::io::Result<()> {
    // `.map(drop)` throws the exit code away and keeps the error.
    return command.status().map(drop);
}

/// Start the settings' opener of `system` through `start`,
/// which a test replaces so that nothing opens on the computer it runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openSettingsWith(system: PermissionSystem, start: (command: Command) => void): void
/// ```
fn open_settings_with(
    system: PermissionSystem,
    start: impl FnOnce(std::process::Command) -> std::io::Result<()>,
) {
    let (program, address) = settings_opener(system);
    // `Command::new` only describes the program to run; nothing starts until `start` runs it.
    let mut command: std::process::Command = std::process::Command::new(program);
    command.arg(address);
    if let Err(error) = start(command) {
        tracing::warn!(%error, program, "the notification settings could not be opened");
    }
}

/// What the watch's thread is told.
enum Input {
    /// Read the permission again.
    Read,
    /// The person pressed the row.
    Press,
    /// The first measuring of this run began.
    Measuring,
    /// End the thread.
    Stop,
}

/// What:
/// `Listener` is what the watch tells the app.
/// `Box<dyn Fn(...) + Send>` is "some function that may move to the watch's thread".
/// Why:
/// the page shows each read,
/// and the analysis indicator tries again after a change.
pub struct Listener {
    /// Given every read.
    pub read: Box<dyn Fn(Permission) + Send + 'static>,
    /// Called when a read differs from the one before it.
    pub changed: Box<dyn Fn() + Send + 'static>,
    /// Given `true` as the system is asked and `false` once the person answered.
    pub asking: Box<dyn Fn(bool) + Send + 'static>,
}

/// What a listener does about a question until `with_question` gives it something to do:
/// nothing.
fn nobody_hears_the_question(_waiting: bool) {}

/// Methods of `Listener`.
impl Listener {
    /// What the watch calls with every read,
    /// and after a change.
    pub fn new(
        read: impl Fn(Permission) + Send + 'static,
        changed: impl Fn() + Send + 'static,
    ) -> Listener {
        return Listener {
            // `Box::new` puts a function on the heap, so that any function fits the field.
            read: Box::new(read),
            changed: Box::new(changed),
            asking: Box::new(nobody_hears_the_question),
        };
    }

    /// Also tell `asking` when a question starts and ends.
    /// `mut self` takes the listener to change it and hands it back.
    pub fn with_question(
        mut self,
        asking: impl Fn(bool) + Send + 'static,
    ) -> Listener {
        self.asking = Box::new(asking);
        return self;
    }
}

/// The cloneable handle of the watch.
#[derive(Clone)]
pub struct PermissionWatch {
    /// The thread that talks to the system.
    thread: Arc<NotifierThread<Input>>,
}

/// Methods of `PermissionWatch`.
impl PermissionWatch {
    /// Start the watch and read once,
    /// so a later change has something to differ from.
    /// `settings` is built on the watch's own thread;
    /// `impl FnOnce() -> Settings` is "a function called once that gives the settings".
    pub fn spawn<Settings: SystemSettings>(
        system: PermissionSystem,
        make_settings: impl FnOnce() -> Settings + Send + 'static,
        listener: Listener,
    ) -> PermissionWatch {
        // `move` gives the closure what it uses; it runs on the new thread.
        let thread = NotifierThread::spawn("notification-permission", move |receiver| {
            let mut settings = make_settings();
            // `Option` is "a value or nothing": nothing before the first read.
            let mut known: Option<Permission> = None;
            // How many more times a waiting question is read by itself.
            let mut waiting_reads: u32 = 0;
            // Whether a question is waiting for its answer.
            let mut waiting = false;
            // `loop` runs until a `return`.
            loop {
                // Sleep until an input comes; while a question waits, no longer than a second.
                let input = if waiting && waiting_reads > 0 {
                    // `match` handles the three ways a timed wait ends.
                    match receiver.recv_timeout(WAITING_READ_EVERY) {
                        Ok(input) => input,
                        Err(RecvTimeoutError::Timeout) => {
                            waiting_reads -= 1;
                            Input::Read
                        }
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    // `let Ok(..) else` leaves when the queue closed.
                    let Ok(input) = receiver.recv() else {
                        return;
                    };
                    input
                };
                // Set by the asking arms; `&mut` lends it to be changed.
                let mut asked = false;
                let now = match input {
                    Input::Read => settings.permission(),
                    Input::Press => pressed(system, &mut settings, &listener, &mut asked),
                    Input::Measuring => measuring(system, &mut settings, &listener, &mut asked),
                    Input::Stop => return,
                };
                // A question was put and the person has not answered it within the call's own wait.
                if asked {
                    waiting = true;
                    waiting_reads = WAITING_READS;
                }
                // Any read that is no longer "not asked" means the question is over.
                if waiting && now != Permission::NotAsked {
                    waiting = false;
                    (listener.asking)(false);
                }
                tracing::debug!(?now, "the notification permission was read");
                (listener.read)(now);
                // There was a read before this one, and it differs.
                if known.is_some() && known != Some(now) {
                    tracing::info!(?now, "the notification permission changed");
                    (listener.changed)();
                }
                known = Some(now);
            }
        });
        let watch = PermissionWatch {
            // `Arc::new` lets several owners share the thread's handle.
            thread: Arc::new(thread),
        };
        watch.read_again();
        return watch;
    }

    /// Read the permission again,
    /// as when the window comes to the front.
    pub fn read_again(&self) {
        self.thread.send(Input::Read);
    }

    /// The person pressed the row.
    pub fn press(&self) {
        self.thread.send(Input::Press);
    }

    /// The first measuring of this run began:
    /// on macOS a person never asked is asked now (D170).
    pub fn measuring(&self) {
        self.thread.send(Input::Measuring);
    }

    /// End the thread,
    /// waiting a short time for it.
    pub fn shutdown(&self) {
        self.thread.shutdown(Input::Stop);
    }
}

/// What a press does:
/// on macOS a person not asked yet is asked,
/// and every other press opens the settings.
/// `&mut impl SystemSettings` lends the settings for changing.
fn pressed(
    system: PermissionSystem,
    settings: &mut impl SystemSettings,
    listener: &Listener,
    asked: &mut bool,
) -> Permission {
    let now = settings.permission();
    if system == PermissionSystem::MacOs && now == Permission::NotAsked {
        return ask(settings, listener, asked);
    }
    settings.open_settings();
    return now;
}

/// What the first measuring does (D170):
/// on macOS a person never asked,
/// by this program or by a press,
/// is asked;
/// otherwise nothing happens.
fn measuring(
    system: PermissionSystem,
    settings: &mut impl SystemSettings,
    listener: &Listener,
    asked: &mut bool,
) -> Permission {
    let now = settings.permission();
    if system != PermissionSystem::MacOs || now != Permission::NotAsked || settings.asked_before() {
        return now;
    }
    tracing::info!("asking for the notification permission at the first measuring");
    return ask(settings, listener, asked);
}

/// Put the question:
/// remember it first,
/// so that an end of the program never asks twice,
/// then let the window say what it is for,
/// then ask.
/// `*asked = true` writes through the lent flag.
fn ask(
    settings: &mut impl SystemSettings,
    listener: &Listener,
    asked: &mut bool,
) -> Permission {
    settings.remember_asked();
    (listener.asking)(true);
    *asked = true;
    return settings.ask_permission();
}

/// Tests of the watch with a played system.
#[cfg(test)]
#[path = "notification_permission_tests.rs"]
mod tests;
