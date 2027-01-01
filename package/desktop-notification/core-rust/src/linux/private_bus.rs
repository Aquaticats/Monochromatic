//! A `dbus-daemon` of its own on a private socket,
//! for tests only:
//! no test ever reaches the user's session bus.

/// Imports the line reader that reads the daemon's address.
use std::io::{
    BufRead,
    BufReader,
};
/// Imports the path types of the daemon's socket folder.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process types that start the daemon.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Imports the counter that tells the folders of one test process apart.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the channel that carries the daemon's address from its reader thread.
use std::sync::mpsc;
/// Imports the duration type of a client's reply wait.
use std::time::Duration;

/// Imports the connection type of the D-Bus client.
use zbus::Connection;

/// A `dbus-daemon` on a private socket,
/// killed and cleaned up on drop.
pub struct PrivateBus {
    /// The daemon process,
    /// killed on drop.
    child: Child,
    /// The private folder that holds the daemon's socket,
    /// removed on drop.
    folder: PathBuf,
    /// The bus address that clients connect to.
    pub address: String,
}

/// How many buses this process has started.
static STARTED: AtomicU32 = AtomicU32::new(0);

/// How long a started daemon may take to print its address.
const PRIVATE_BUS_ADDRESS_WAIT: Duration = Duration::from_secs(60);

/// The folder of one bus under `runtime`.
/// Its name is short on purpose:
/// the daemon creates its socket inside it,
/// and a Unix socket's path holds at most 107 bytes.
fn socket_folder(
    runtime: &Path,
    process: u32,
    number: u32,
) -> PathBuf {
    return runtime.join(format!("bus-{process}-{number}"));
}

/// Methods of `PrivateBus` that start the daemon and connect to it.
impl PrivateBus {
    /// Starts the daemon and reads its address.
    ///
    /// # Panics
    /// When `dbus-daemon` is not installed or does not print an address within
    /// `PRIVATE_BUS_ADDRESS_WAIT`,
    /// with what the daemon said;
    /// the tests need it and say so.
    pub fn start() -> PrivateBus {
        // The folder lives in the per-user runtime directory, because the build directory's path is already longer than
        // a socket's path may be.
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .expect("XDG_RUNTIME_DIR holds the short socket directory");
        return PrivateBus::start_in(Path::new(&runtime));
    }

    /// Starts the daemon with its socket folder under `runtime`.
    fn start_in(runtime: &Path) -> PrivateBus {
        let number = STARTED.fetch_add(1, Ordering::SeqCst);
        let folder = socket_folder(runtime, std::process::id(), number);
        std::fs::create_dir_all(&folder).expect("the scratch folder is made");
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
        let mut daemon = Command::new("dbus-daemon");
        daemon
            .arg("--nofork")
            .arg("--print-address=1")
            .arg(format!("--config-file={}", config.display()));
        return PrivateBus::start_spawned_in(folder, daemon, PRIVATE_BUS_ADDRESS_WAIT);
    }

    /// Spawns the daemon command in `folder` and reads the address it prints.
    fn start_spawned_in(
        folder: PathBuf,
        mut daemon: Command,
        address_wait: Duration,
    ) -> PrivateBus {
        let complaints = folder.join("stderr");
        let mut child = daemon
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(&complaints).expect("the daemon's stderr file is made"))
            .spawn()
            .expect("dbus-daemon must be installed to run the notification bus tests");
        let stdout = child.stdout.take().expect("the daemon's stdout is piped");
        let (sender, receiver) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            let mut printed = String::new();
            let read = BufReader::new(stdout).read_line(&mut printed);
            let _ = sender.send(read.map(|_| return printed));
        });
        let printed = match receiver.recv_timeout(address_wait) {
            Ok(Ok(printed)) => printed,
            Ok(Err(error)) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                let _ = std::fs::remove_dir_all(&folder);
                panic!("dbus-daemon's address could not be read: {error}");
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                let _ = std::fs::remove_dir_all(&folder);
                panic!("dbus-daemon printed no address within {address_wait:?}: {error}");
            }
        };
        let _ = reader.join();
        let address = printed.trim().to_string();
        if !address.starts_with("unix:") {
            let said = std::fs::read_to_string(&complaints).unwrap_or_default();
            // The daemon has ended or is of no use; a failure to stop it changes nothing about what is reported.
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&folder);
            panic!(
                "dbus-daemon gave no address (it printed {address:?}) and said: {}",
                said.trim()
            );
        }
        return PrivateBus {
            child,
            folder,
            address,
        };
    }

    /// Connects a client to this bus with a bounded reply wait.
    pub fn connect(
        &self,
        timeout: Duration,
    ) -> zbus::Result<Connection> {
        return crate::linux::dbus_step_bound::connect(
            zbus::connection::Builder::address(self.address.as_str()),
            timeout,
        );
    }
}

/// Kills the daemon and removes its socket folder,
/// so that no test leaves a process behind.
impl Drop for PrivateBus {
    /// What:
    /// Kills the daemon and removes its socket folder.
    /// Why:
    /// A test that panics must still leave no process or folder behind.
    fn drop(&mut self) {
        if let Err(error) = self.child.kill() {
            tracing::debug!(error = %error, "the private bus daemon was already gone");
        }
        if let Err(error) = self.child.wait() {
            tracing::debug!(error = %error, "the private bus daemon could not be waited for");
        }
        if let Err(error) = std::fs::remove_dir_all(&self.folder) {
            tracing::debug!(error = %error, "the private bus folder could not be removed");
        }
    }
}

/// Tests of the daemon's start.
#[cfg(test)]
#[path = "private_bus_tests.rs"]
mod tests;
