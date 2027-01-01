//! A D-Bus session bus of a test's own,
//! with no services that start on demand:
//! a program under test finds a bus and nothing on it.
//!
//! The bus listens in a folder beside the compositor's sockets and not among them:
//! a program that finds its bus in its runtime folder takes the session for a user's own,
//! with a service manager to ask.

/// Read a child's output line by line.
/// What:
///     `BufRead` is the trait that gives a buffered reader its `read_line`.
/// Why:
///     The bus writes its address on one line of its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufRead;
/// A buffered reader.
/// What:
///     `BufReader` collects the bytes of a stream so that they can be read by lines.
/// Why:
///     A child's output arrives as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufReader;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A started process.
/// What:
///     `Child` is a handle of a program this test started,
///     and `Command` describes one before it starts.
/// Why:
///     The bus runs as long as the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Describe a program to run.
/// What:
///     `Command` collects the program,
///     its arguments and its streams.
/// Why:
///     The bus is started with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// How a child's stream is connected.
/// What:
///     `Stdio` says whether a stream is read,
///     dropped or passed on.
/// Why:
///     The address is read from the bus's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `stdio` option of `spawn`.
/// ```
use std::process::Stdio;

/// What:
///     A running bus and its address.
/// Why:
///     Dropping the record ends the bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrivateSessionBus = { address: string; [Symbol.dispose](): void };
/// ```
pub struct PrivateSessionBus {
    /// The bus's process.
    daemon: Child,
    /// What `DBUS_SESSION_BUS_ADDRESS` has to hold for a program to find it.
    pub address: String,
}

/// Starting a bus.
impl PrivateSessionBus {
    /// What:
    ///     Starts a bus whose configuration and socket are in `folder`,
    ///     which must exist and have a short path,
    ///     because a socket's path has a limit.
    ///     The bus runs in the session's `home` and on its `wayland_display`,
    ///     and starts only fcitx on demand when its service file is installed.
    /// Why:
    ///     Every test has its own bus,
    ///     and KWin's Wayland input method launcher asks the bus to start fcitx
    ///     (`org.fcitx.Fcitx5.service`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(folder: string, home: string, waylandDisplay: string): PrivateSessionBus
    /// ```
    pub fn start(
        folder: &Path,
        home: &Path,
        wayland_display: &str,
    ) -> Self {
        // What:     `std::fs::create_dir_all` makes the service folder, and `std::fs::copy` copies the
        //           installed fcitx service file into it when this host has one.
        // Why:      Only fcitx may start on demand; the bus starts no other service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(folder, 'services'), { recursive: true });
        // if (existsSync('/usr/share/dbus-1/services/org.fcitx.Fcitx5.service')) copyFileSync(...);
        // ```
        let services = folder.join("services");
        std::fs::create_dir_all(&services).expect("make the session's service folder");
        let fcitx_service = Path::new("/usr/share/dbus-1/services/org.fcitx.Fcitx5.service");
        if fcitx_service.is_file() {
            std::fs::copy(fcitx_service, services.join("org.fcitx.Fcitx5.service"))
                .expect("copy fcitx's bus service file into the session");
        }
        // What:     `format!` builds text from a template; the `!` marks a macro, code that writes code, and
        //           `{}` takes the next argument. `.display()` is a path in printable form. `concat!` joins
        //           literals at compile time.
        // Why:      The service folder lets the launcher start fcitx, and the bus allows every program of this
        //           session to talk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const configuration = `<busconfig>...<listen>unix:path=${folder}/bus</listen><servicedir>${folder}/services</servicedir>...`;
        // ```
        let configuration = format!(
            concat!(
                "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" ",
                "\"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n",
                "<busconfig><type>session</type><keep_umask/><listen>unix:path={}</listen>",
                "<servicedir>{}</servicedir>",
                "<auth>EXTERNAL</auth><policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>",
                "<allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>\n"
            ),
            folder.join("bus").display(),
            services.display()
        );
        // What:     `folder.join("name")` appends a name. `std::fs::write` creates the file with the text;
        //           `.expect(text)` takes the success value of the `Result` or stops the test with the text.
        // Why:      The bus reads its configuration from a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(folder, 'bus.conf'), configuration);
        // ```
        let file = folder.join("bus.conf");
        std::fs::write(&file, configuration).expect("write the bus's configuration");
        // What:     `Command::new(...)` names the program; `.arg(...)` adds one argument, `.stdout(Stdio::piped())`
        //           keeps its output for reading, and `.spawn()` starts it.
        // Why:      `--print-address` writes the address once the bus listens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const daemon = spawn('dbus-daemon', [...], { stdio: ['ignore', 'pipe', 'inherit'] });
        // ```
        // What:     The daemon starts from an empty environment and gets the session's folders, display and
        //           desktop names, so a service it starts reads no owner file.
        // Why:      An activated fcitx would otherwise inherit the user's home and config.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn('dbus-daemon', args, { env: { PATH, HOME: home, XDG_CONFIG_HOME, ... WAYLAND_DISPLAY: waylandDisplay } });
        // ```
        let runtime = folder
            .parent()
            .expect("the bus folder sits in the session runtime folder");
        let mut daemon = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", file.display()))
            .arg("--nofork")
            .arg("--print-address=1")
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
            .env("HOME", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_RUNTIME_DIR", runtime)
            .env("LANG", "C.UTF-8")
            .env("NO_COLOR", "1")
            .env("XDG_CURRENT_DESKTOP", "KDE")
            .env("XDG_SESSION_TYPE", "wayland")
            .env("WAYLAND_DISPLAY", wayland_display)
            .current_dir(home)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start dbus-daemon");
        // What:     `.take()` hands out the output stream and leaves none; `.expect` fails when there was none.
        //           `BufReader::new(...).read_line(&mut address)` reads up to the line's end into the text,
        //           which `&mut` lends to be changed.
        // Why:      The line is the address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = (await once(createInterface(daemon.stdout), 'line'))[0];
        // ```
        let output = daemon.stdout.take().expect("the bus's output is piped");
        let mut address = String::new();
        BufReader::new(output)
            .read_line(&mut address)
            .expect("read the bus's address");
        // What:     `assert!(condition, message)` stops the test when the condition is false.
        // Why:      A bus that could not listen ends without a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(address.startsWith('unix:'), '...');
        // ```
        assert!(
            address.starts_with("unix:"),
            "dbus-daemon gave no address for a bus in {}; it wrote {address:?}",
            folder.display()
        );
        // What:     `return Self { daemon, address: ... }` builds the record; `.trim().to_owned()` cuts the line
        //           end off and copies the text.
        // Why:      The caller holds the bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { daemon, address: address.trim() };
        // ```
        return Self {
            daemon,
            address: address.trim().to_owned(),
        };
    }
}

/// What:
///     `impl Drop` says what happens when the record goes out of scope.
/// Why:
///     No bus outlives its test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for PrivateSessionBus {
    /// Ends the bus;
    /// both calls fail only when it has ended already.
    fn drop(&mut self) {
        // `let _ =` discards the answers.
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}
