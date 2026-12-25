// End-user boundary test: drives the browser selector inside this repo's nested Wayland
// compositor (package/nested-wayland-session/cli), with a private session bus whose settings
// portal answers the color-scheme read late and dark, and asserts that the first shown frame
// already carries the dark ground instead of a white default flash. Exempt from
// require-rustdoc/max-lines because it lives under tests/. Run via the package's `test.wayland`
// Pants target; `#[ignore]` keeps it out of plain unit-test runs since it needs the compositor
// release binary.

use std::{
    cell::Cell,
    fs,
    io::{
        BufRead,
        BufReader,
        Read,
        Write,
    },
    os::unix::{
        fs::PermissionsExt,
        net::UnixStream,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    rc::Rc,
    sync::{
        Arc,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

// The picture a failed test keeps (`package/nested-wayland-session/starting-a-program-in-a-test-rust`).
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::PictureWhenItsTestFails;

use gio::glib::{
    self,
    prelude::ToVariant,
};

const PORTAL_SERVICE: &str = "org.freedesktop.portal.Desktop";
const PORTAL_OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
const SETTINGS_INTERFACE: &str = "org.freedesktop.portal.Settings";
const APPEARANCE_NAMESPACE: &str = "org.freedesktop.appearance";
const COLOR_SCHEME_KEY: &str = "color-scheme";
const DARK_SCHEME_VALUE: u32 = 1;
const PORTAL_REPLY_DELAY: Duration = Duration::from_millis(1500);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const DEADLINE: Duration = Duration::from_secs(15);
const WINDOW_SIZE: &str = "400x300";
const RECORD_FPS: &str = "60";
const TARGET_URL: &str = "https://example.test/page";
const CORNER_INSET: u32 = 5;
const TAIL_FRAME_COUNT: usize = 10;
const PRIMARY_OWNER_REPLY: u32 = 1;
const DEFAULT_DBUS_TIMEOUT_MSEC: i32 = -1;
const PORTAL_XML: &str = r#"<node>
<interface name="org.freedesktop.portal.Settings">
<method name="ReadOne"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<method name="Read"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<signal name="SettingChanged"><arg type="s"/><arg type="s"/><arg type="v"/></signal>
</interface>
</node>"#;

fn manifest_dir() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

fn compositor_binary() -> PathBuf {
    return manifest_dir().join(
        "../../nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session",
    );
}

fn app_binary() -> PathBuf {
    return manifest_dir().join("target/release/monochromatic-browser-selector");
}

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn short_socket_directory() -> tempfile::TempDir {
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        let runtime_path = PathBuf::from(runtime);
        if runtime_path.is_dir() {
            return tempfile::tempdir_in(&runtime_path).expect("create socket directory in runtime dir");
        }
    }
    let home = std::env::var_os("HOME").expect("HOME must be set for a short socket directory");
    let base = PathBuf::from(home).join("temp/agent");
    fs::create_dir_all(&base).expect("create agent scratch directory");
    fs::set_permissions(&base, fs::Permissions::from_mode(0o700))
        .expect("restrict agent scratch directory");
    return tempfile::tempdir_in(&base).expect("create socket directory in agent scratch");
}

fn run_directory() -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock before unix epoch")
        .as_nanos();
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "browser-selector-boundary-{}-{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).expect("create run directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))
        .expect("restrict run directory");
    return directory;
}

struct PrivateBus {
    _child: KillOnDrop,
    address: String,
}

fn start_private_bus(socket_directory: &Path) -> PrivateBus {
    let socket = socket_directory.join("bus.sock");
    let config = socket_directory.join("bus.conf");
    let body = format!(
        "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
         \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\"><busconfig>\
         <type>session</type><keep_umask/><listen>unix:path=/dev/null/x</listen>\
         <auth>EXTERNAL</auth><policy context=\"default\">\
         <allow send_destination=\"*\" eavesdrop=\"true\"/><allow eavesdrop=\"true\"/>\
         <allow own=\"*\"/></policy></busconfig>"
    );
    fs::write(&config, body).expect("write private bus configuration");
    let mut child = Command::new("dbus-daemon")
        .arg("--config-file")
        .arg(&config)
        .arg("--address")
        .arg(format!("unix:path={}", socket.display()))
        .arg("--nofork")
        .arg("--print-address=1")
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn dbus-daemon");
    let stdout = child.stdout.take().expect("dbus-daemon address pipe");
    let mut reader = BufReader::new(stdout);
    let mut raw_address = String::new();
    reader.read_line(&mut raw_address).expect("read private bus address");
    let address = raw_address.trim().to_owned();
    assert!(!address.is_empty(), "dbus-daemon printed an empty address");
    return PrivateBus {
        _child: KillOnDrop(child),
        address,
    };
}

fn reply_tuple(
    method: &str,
    value: u32,
) -> glib::Variant {
    let payload = glib::Variant::from(value);
    let outer = if method == "Read" {
        glib::Variant::from_variant(&glib::Variant::from_variant(&payload))
    } else {
        glib::Variant::from_variant(&payload)
    };
    return glib::Variant::tuple_from_iter([outer]);
}

fn install_delayed_portal(
    address: &str,
    delayed_done: Arc<AtomicBool>,
) -> (gio::DBusConnection, gio::DBusNodeInfo) {
    let connection = gio::DBusConnection::for_address_sync(
        address,
        gio::DBusConnectionFlags::AUTHENTICATION_CLIENT
            | gio::DBusConnectionFlags::MESSAGE_BUS_CONNECTION,
        None,
        None::<&gio::Cancellable>,
    )
    .expect("connect to private session bus");
    let request = connection
        .call_sync(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "RequestName",
            Some(&(PORTAL_SERVICE, 0u32).to_variant()),
            Some(glib::VariantTy::new("(u)").expect("valid reply type")),
            gio::DBusCallFlags::NONE,
            DEFAULT_DBUS_TIMEOUT_MSEC,
            None::<&gio::Cancellable>,
        )
        .expect("request portal bus name");
    let reply: u32 = request
        .child_value(0)
        .get()
        .expect("RequestName returns a uint32");
    assert_eq!(
        reply, PRIMARY_OWNER_REPLY,
        "private bus did not grant the portal name"
    );

    let node = gio::DBusNodeInfo::for_xml(PORTAL_XML).expect("parse portal interface XML");
    let interface = node
        .lookup_interface(SETTINGS_INTERFACE)
        .expect("portal interface present");
    let already_delayed = Rc::new(Cell::new(false));
    connection
        .register_object(PORTAL_OBJECT_PATH, &interface)
        .method_call(move |_connection, _sender, _path, _interface, method, params, invocation| {
            if method != "ReadOne" && method != "Read" {
                invocation.return_dbus_error(
                    "org.freedesktop.DBus.Error.UnknownMethod",
                    "method unavailable in boundary fixture",
                );
                return;
            }
            let Some((namespace, key)) = params.get::<(String, String)>() else {
                invocation.return_dbus_error(
                    "org.freedesktop.DBus.Error.InvalidArgs",
                    "expected two strings",
                );
                return;
            };
            if namespace != APPEARANCE_NAMESPACE || key != COLOR_SCHEME_KEY {
                invocation.return_dbus_error(
                    "org.freedesktop.portal.Error.NotFound",
                    "setting unavailable in boundary fixture",
                );
                return;
            }
            if method == "ReadOne" && !already_delayed.replace(true) {
                std::thread::sleep(PORTAL_REPLY_DELAY);
            }
            let portal_reply = reply_tuple(method, DARK_SCHEME_VALUE);
            invocation.return_value(Some(&portal_reply));
            if method == "ReadOne" {
                delayed_done.store(true, Ordering::SeqCst);
            }
        })
        .build()
        .expect("register portal settings object");
    return (connection, node);
}

struct ControlSocket {
    reader: BufReader<UnixStream>,
}

impl ControlSocket {
    fn connect(path: &Path) -> Self {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Ok(stream) = UnixStream::connect(path) {
                return Self {
                    reader: BufReader::new(stream),
                };
            }
            assert!(
                Instant::now() < deadline,
                "control socket never appeared at {path:?}"
            );
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    fn expect_ok(
        &mut self,
        command: &str,
    ) {
        self.reader
            .get_mut()
            .write_all(format!("{command}\n").as_bytes())
            .expect("write control command");
        let mut response = String::new();
        self.reader
            .read_line(&mut response)
            .expect("read control response");
        assert!(
            response.starts_with("ok"),
            "command {command:?} answered {response:?}"
        );
    }
}

fn pump_main_context() {
    let context = glib::MainContext::default();
    while context.pending() {
        context.iteration(false);
    }
}

fn wait_until(
    label: &str,
    condition: impl Fn() -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    while Instant::now() < deadline {
        pump_main_context();
        if condition() {
            return;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    panic!("timed out waiting for {label}");
}

struct BmpFrame {
    width: u32,
    height: u32,
    bytes_per_pixel: u32,
    row_stride: u32,
    bottom_up: bool,
    pixels: Vec<u8>,
}

fn try_read_bmp(path: &Path) -> Option<BmpFrame> {
    let mut bytes = Vec::new();
    let mut file = fs::File::open(path).ok()?;
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() < 30 || &bytes[0..2] != b"BM" {
        return None;
    }
    let pixel_offset = u32::from_le_bytes(bytes[10..14].try_into().ok()?);
    let width = i32::from_le_bytes(bytes[18..22].try_into().ok()?);
    let raw_height = i32::from_le_bytes(bytes[22..26].try_into().ok()?);
    let bits_per_pixel = u16::from_le_bytes(bytes[28..30].try_into().ok()?);
    if width <= 0 || raw_height == 0 || (bits_per_pixel != 24 && bits_per_pixel != 32) {
        return None;
    }
    let height = raw_height.unsigned_abs();
    let bytes_per_pixel = u32::from(bits_per_pixel) / 8;
    let row_stride = ((width as u32 * bytes_per_pixel) + 3) / 4 * 4;
    let expected_size = pixel_offset as usize + (row_stride * height) as usize;
    if bytes.len() < expected_size {
        return None;
    }
    let pixels = bytes[pixel_offset as usize..expected_size].to_vec();
    return Some(BmpFrame {
        width: width as u32,
        height,
        bytes_per_pixel,
        row_stride,
        bottom_up: raw_height > 0,
        pixels,
    });
}

fn read_bmp(path: &Path) -> BmpFrame {
    return try_read_bmp(path).expect("complete BMP frame");
}

impl BmpFrame {
    fn sample(
        &self,
        x: u32,
        y: u32,
    ) -> [u8; 3] {
        let row = if self.bottom_up {
            self.height - 1 - y
        } else {
            y
        };
        let start = (row * self.row_stride + x * self.bytes_per_pixel) as usize;
        let pixel = &self.pixels[start..start + self.bytes_per_pixel as usize];
        return [pixel[0], pixel[1], pixel[2]];
    }

    fn corner(&self) -> [u8; 3] {
        return self.sample(CORNER_INSET, CORNER_INSET);
    }
}

fn frame_files(frames_dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(frames_dir)
        .expect("list captured frames")
        .filter_map(|directory_entry| {
            return directory_entry
                .ok()
                .map(|frame_entry| return frame_entry.path());
        })
        .filter(|path| return path.extension().is_some_and(|extension| return extension == "bmp"))
        .collect();
    files.sort();
    return files;
}

#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn first_shown_frame_keeps_the_dark_ground_when_the_portal_answers_late() {
    assert!(
        compositor_binary().exists(),
        "build nested-wayland-session first"
    );
    assert!(app_binary().exists(), "build this package (release) first");

    let socket_dir = short_socket_directory();
    let run_dir = run_directory();
    let frames_dir = run_dir.join("frames");
    fs::create_dir_all(&frames_dir).expect("create frames directory");
    let portal = start_private_bus(socket_dir.path());
    let delayed_done = Arc::new(AtomicBool::new(false));
    let (_portal_connection, _portal_node) =
        install_delayed_portal(&portal.address, Arc::clone(&delayed_done));

    let control_socket = socket_dir.path().join("control.sock");
    let spawned = Command::new(compositor_binary())
        .arg("--headless")
        .arg("--size")
        .arg(WINDOW_SIZE)
        .arg("--socket")
        .arg(&control_socket)
        .arg("--")
        .arg(app_binary())
        .arg(TARGET_URL)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env("DBUS_SESSION_BUS_ADDRESS", &portal.address)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn nested compositor hosting the browser selector");
    let compositor = KillOnDrop(spawned);
    // Declared after the compositor's guard, so a failure takes its picture while the compositor still runs.
    let _picture = PictureWhenItsTestFails::new("browser-selector-first-frame", &control_socket);

    let mut control = ControlSocket::connect(&control_socket);
    control.expect_ok("ping");
    control.expect_ok(&format!(
        "record {} {RECORD_FPS} bmp",
        frames_dir.display()
    ));

    wait_until("first recorded frame", || {
        let files = frame_files(&frames_dir);
        return files.first().is_some_and(|path| return try_read_bmp(path).is_some());
    });
    let clear_corner = read_bmp(&frame_files(&frames_dir)[0]).corner();
    wait_until("delayed portal answer", || {
        return delayed_done.load(Ordering::SeqCst);
    });
    wait_until("first non-clear frame", || {
        let files = frame_files(&frames_dir);
        let Some(last) = files.last() else {
            return false;
        };
        return try_read_bmp(last)
            .is_some_and(|frame| return frame.corner() != clear_corner);
    });
    let shown_count = frame_files(&frames_dir).len();
    wait_until("tail frames after the window appears", || {
        return frame_files(&frames_dir).len() >= shown_count + TAIL_FRAME_COUNT;
    });
    control.expect_ok("record stop");
    control.expect_ok("quit");
    drop(compositor);

    let files = frame_files(&frames_dir);
    assert!(!files.is_empty(), "the recorder captured no frames");
    let clear_frame = read_bmp(&files[0]);
    let clear_gray = clear_frame.corner();
    assert_eq!(
        clear_frame.sample(clear_frame.width / 2, clear_frame.height / 2),
        clear_gray,
        "the first frame was not the compositor's uniform clear frame"
    );
    let mut first_shown: Option<(PathBuf, [u8; 3])> = None;
    let mut light_frame_count: usize = 0;
    for path in &files {
        let corner = read_bmp(path).corner();
        if corner == clear_gray {
            continue;
        }
        if first_shown.is_none() {
            first_shown = Some((path.clone(), corner));
        }
        if corner.iter().all(|channel| return *channel > u8::MAX / 2) {
            light_frame_count += 1;
        }
    }
    let (first_path, first_corner) =
        first_shown.expect("the browser selector window was never shown");
    assert!(
        first_corner.iter().all(|channel| return *channel < u8::MAX / 2),
        "the first shown frame in {first_path:?} carried a light ground {first_corner:?}"
    );
    assert_eq!(
        light_frame_count, 0,
        "white frames appeared after the window was shown"
    );
}
