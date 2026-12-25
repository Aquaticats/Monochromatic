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
//! for a press on macOS (D151).

/// Imports the shared pointer through which every clone of the watch reaches one thread.
use std::sync::Arc;

/// Imports the crate's way to read and ask.
use monochromatic_desktop_notification::Poster;
/// Imports what the system says about the permission and how the app names itself.
use monochromatic_desktop_notification::notice::{
    AppIdentity,
    Permission,
};
/// Imports the thread and queue a notifier runs on.
use monochromatic_desktop_notification::notifier_thread::NotifierThread;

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
}

/// Methods of `DesktopSettings`.
impl DesktopSettings {
    /// Build it for the app named by `identity`;
    /// nothing is asked of the system.
    pub fn new(identity: AppIdentity) -> DesktopSettings {
        return DesktopSettings {
            poster: Poster::session(identity),
        };
    }
}

/// The real answers.
impl SystemSettings for DesktopSettings {
    /// Read by the poster,
    /// which asks nothing.
    fn permission(&mut self) -> Permission {
        return self.poster.permission();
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
}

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
        };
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
            // `while let Ok(input)` runs until the queue closes.
            while let Ok(input) = receiver.recv() {
                let now = match input {
                    Input::Read => settings.permission(),
                    Input::Press => pressed(system, &mut settings),
                    Input::Stop => return,
                };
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
) -> Permission {
    let now = settings.permission();
    if system == PermissionSystem::MacOs && now == Permission::NotAsked {
        return settings.ask_permission();
    }
    settings.open_settings();
    return now;
}

/// Tests of the watch with a played system.
#[cfg(test)]
#[path = "notification_permission_tests.rs"]
mod tests;
