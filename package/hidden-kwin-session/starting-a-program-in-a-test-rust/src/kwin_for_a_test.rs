//! A KWin with no screen,
//! no hardware and nothing of this user's:
//! its own home,
//! settings,
//! caches,
//! runtime folder,
//! display and session bus.
//!
//! `kwin_wayland` is the compositor of KDE Plasma.
//! It runs with `--virtual`,
//! which draws one screen of 1280 by 800 at 60 frames a second into memory.
//! Programs under test are started with [`HiddenKwin::command`],
//! which gives them this session's folders and display and nothing else of the caller's environment but `PATH`.

/// Ask the compositor for a permission to take the focus.
/// What:
///     `ask_for_a_token` of this crate.
/// Why:
///     The same asking tells that KWin is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askForAToken } from './activation-token.ts';
/// ```
use crate::activation_token::ask_for_a_token;
/// Keys through KWin's fake input protocol.
/// What:
///     `send_keysyms` of this crate.
/// Why:
///     A test types through the compositor without a real keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendKeysyms } from './kwin-fake-input.ts';
/// ```
use crate::kwin_fake_input::send_keysyms;
/// A session bus of the test's own.
/// What:
///     `PrivateSessionBus` of this crate.
/// Why:
///     KWin and the programs find no service of this user's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivateSessionBus } from './private-session-bus.ts';
/// ```
use crate::private_session_bus::PrivateSessionBus;
/// The folders of one test.
/// What:
///     `TestFolder` of the crate that starts a program in the nested compositor for a test:
///     a folder with a `home` in it and a short folder for sockets,
///     both removed with the record.
/// Why:
///     The same folders serve here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestFolder } from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::TestFolder;
/// A piece of the operating system's text,
/// borrowed.
/// What:
///     `OsStr` is text that need not be valid Unicode,
///     and `AsRef<OsStr>` is "anything that can be read as one".
/// Why:
///     A program is named by a path or by a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of `PathBuf`.
/// Why:
///     Folders are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns.
/// Why:
///     Paths made from parts are handed out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A started process.
/// What:
///     `Child` is a handle of a program this test started.
/// Why:
///     KWin runs as long as the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Describe a program to run.
/// What:
///     `Command` collects the program,
///     its arguments,
///     its environment and its streams.
/// Why:
///     Every program of the session is described with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// How a child ended.
/// What:
///     `ExitStatus` holds the exit number or the signal.
/// Why:
///     A wait answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the arguments of the `exit` event.
/// ```
use std::process::ExitStatus;
/// How a child's stream is connected.
/// What:
///     `Stdio` says whether a stream is read,
///     dropped or written to a file.
/// Why:
///     Programs read nothing and KWin writes into a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `stdio` option of `spawn`.
/// ```
use std::process::Stdio;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Every wait has a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
/// Why:
///     A wait counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// How long any one step of a session may take.
/// A whole session takes a minute on a loaded workstation;
/// one step that takes as long is stuck.
pub const STEP_LIMIT: Duration = Duration::from_secs(60);

/// What:
///     How long KWin has to have drawn nothing before it draws the next change at once:
///     100 refresh periods of its virtual screen's 60 a second.
///     Sooner than that it waits until shortly before the next refresh
///     (`RenderLoopPrivate::scheduleRepaint` in `src/core/renderloop.cpp` of KWin 6.8.4,
///     the branch for more than 100 refreshes since the last frame).
/// Why:
///     A test that times a program leaves this long between its windows,
///     so that the wait for a refresh,
///     which has nothing to do with the program,
///     is not in the times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KWIN_DRAWS_AT_ONCE_AFTER = (100 * 1000) / 60;
/// ```
pub const KWIN_DRAWS_AT_ONCE_AFTER: Duration = Duration::from_micros(100 * 1_000_000 / 60);

/// The name of the session's display.
const DISPLAY: &str = "wayland-hidden-kwin";

/// The width of the session's virtual screen,
/// in physical pixels.
const SCREEN_WIDTH: u32 = 1280;

/// The height of the session's virtual screen,
/// in physical pixels.
const SCREEN_HEIGHT: u32 = 800;

/// The refresh rate of the session's virtual screen,
/// in millihertz.
const SCREEN_REFRESH_RATE_MILLIHERTZ: u32 = 60_000;

/// What:
///     KWin's output configuration for one virtual screen at a chosen scale,
///     with placeholders for the screen's numbers and scale.
/// Why:
///     KWin 6's virtual backend reads the screen's scale from `kwinoutputconfig.json`;
///     its `--scale` option only multiplies the pixel size and leaves the scale at 1.
///     KWin 5 applies `--scale` directly and ignores this file,
///     so the started compositor gets both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTPUT_CONFIGURATION_TEMPLATE = '[{"data":[{"connectorName":"Virtual-0", ... }]}]';
/// ```
const OUTPUT_CONFIGURATION_TEMPLATE: &str = r#"[
  {
    "data": [
      {
        "abmLevel": 0,
        "allowDdcCi": true,
        "allowSdrSoftwareBrightness": true,
        "autoBrightnessCurve": [[0, 1]],
        "autoRotation": "InTabletMode",
        "automaticBrightness": false,
        "brightness": 1,
        "colorPowerTradeoff": "PreferEfficiency",
        "colorProfileSource": "sRGB",
        "connectorName": "Virtual-0",
        "detectedDdcCi": false,
        "edrPolicy": "always",
        "hdrColorProfileSource": "EDID",
        "hdrIccProfilePath": "",
        "highDynamicRange": false,
        "iccProfilePath": "",
        "maxBitsPerColor": 0,
        "mode": {
          "basic": {
            "height": __HEIGHT__,
            "refreshRate": __REFRESH__,
            "width": __WIDTH__
          },
          "flags": 1
        },
        "overscan": 0,
        "rgbRange": "Automatic",
        "scale": __SCALE__,
        "sdrBrightness": 200,
        "sdrGamutWideness": 0,
        "sharpness": 0,
        "transform": "Normal",
        "vrrPolicy": "Automatic",
        "wideColorGamut": false
      }
    ],
    "name": "outputs"
  },
  {
    "data": [
      {
        "lidClosed": false,
        "outputs": [
          {
            "enabled": true,
            "outputIndex": 0,
            "position": {"x": 0, "y": 0},
            "priority": 0,
            "replicationSource": ""
          }
        ]
      }
    ],
    "name": "setups"
  }
]
"#;

/// What:
///     The text with every `placeholder` replaced by `value`.
/// Why:
///     KWin's output configuration is JSON with braces,
///     which a format string would need escaped on every line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fill = (text, placeholder, value) => text.replaceAll(placeholder, value);
/// ```
fn filled(
    text: &str,
    placeholder: &str,
    value: &str,
) -> String {
    return text.replace(placeholder, value);
}

/// What:
///     Which desktop file KWin starts as its input method.
/// Why:
///     Plasma recommends `Fcitx 5`,
///     and the newest way is the experimental Wayland launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FcitxStart = 'fcitx5' | 'waylandLauncher';
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FcitxStart {
    /// Start `fcitx5` itself,
    /// the `org.fcitx.Fcitx5.desktop` entry.
    #[default]
    Fcitx5,
    /// Start `fcitx5-wayland-launcher.desktop`,
    /// which hands a second Wayland connection to the running fcitx.
    WaylandLauncher,
}

/// What:
///     What a test asks a hidden KWin with fcitx to be.
///     The fields default to an empty `kwinrc`,
///     `Fcitx 5`,
///     `pinyin` and scale 1.
/// Why:
///     A test names only what differs from the desktop's usual choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FcitxOptions = { kwinConfiguration?: string; start?: FcitxStart; inputMethod?: string; scale?: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct FcitxOptions<'a> {
    /// Extra KWin settings written to `kwinrc`.
    pub kwin_configuration: &'a str,
    /// Which fcitx desktop file KWin runs.
    pub start: FcitxStart,
    /// The input method named as the default in the session's fcitx profile,
    /// `pinyin` or `shuangpin`.
    pub input_method: &'a str,
    /// The output scale,
    /// 1,
    /// 1.5 or 2.
    pub scale: f64,
}

/// What:
///     The usual fcitx session:
///     `Fcitx 5`,
///     Pinyin and scale 1.
/// Why:
///     A test that names no choices gets the desktop's recommended input method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaults: FcitxOptions = { kwinConfiguration: '', start: FcitxStart.Fcitx5, inputMethod: 'pinyin', scale: 1 };
/// ```
impl Default for FcitxOptions<'_> {
    /// The defaults above.
    fn default() -> Self {
        return Self {
            kwin_configuration: "",
            start: FcitxStart::Fcitx5,
            input_method: "pinyin",
            scale: 1.0,
        };
    }
}

/// What:
///     Which of `names` is no file in any folder of `PATH`.
///     `&[&str]` is a lent list of lent texts.
/// Why:
///     A machine without one of them has to be told so,
///     and a test must not pass there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingPrograms(names: readonly string[]): string[];
/// ```
pub fn missing_programs(names: &[&str]) -> Vec<String> {
    // What:     `std::env::var_os("PATH")` is the search list, or nothing; `.unwrap_or_default()` gives an
    //           empty text then. `std::env::split_paths(&path)` cuts it into folders, `.collect()` gathers them
    //           and `Vec<PathBuf>` names the kind of list.
    // Why:      A program is found where the shell would find it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = (process.env.PATH ?? '').split(':');
    // ```
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders: Vec<PathBuf> = std::env::split_paths(&path).collect();
    // What:     `Vec::new()` is an empty list; `for name in names` walks the lent names, `!` is "not" and
    //           `(*name).to_owned()` copies the text behind the reference into owned text.
    // Why:      The caller names every missing one at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) if (!isInAny(folders, name)) missing.push(name);
    // ```
    let mut missing = Vec::new();
    for name in names {
        if !is_in_one_of(&folders, name) {
            missing.push((*name).to_owned());
        }
    }
    return missing;
}

/// Whether one of the folders holds a file of this name.
/// `&[PathBuf]` lends the list;
/// `true` leaves the function at the first folder that has it.
fn is_in_one_of(
    folders: &[PathBuf],
    name: &str,
) -> bool {
    for folder in folders {
        if folder.join(name).is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///     Stops the test when a program it needs is not there,
///     naming each one.
/// Why:
///     A session must not be skipped in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requirePrograms(names: readonly string[]): void;
/// ```
pub fn require_programs(names: &[&str]) {
    let missing = missing_programs(names);
    // What:     `assert!(condition, message)` stops the test with the message when the condition is false;
    //           `{}` in it takes the next argument and `.join(", ")` writes the list with commas.
    // Why:      The message says what to install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(missing.length === 0, `... ${missing.join(', ')} ...`);
    // ```
    assert!(
        missing.is_empty(),
        "a hidden KWin session cannot run here: not found in PATH: {}. Install KWin (the package kwin-wayland on \
         Ubuntu, kwin on Arch), dbus-daemon (dbus) and fontconfig (fc-cache).",
        missing.join(", ")
    );
}

/// What:
///     Waits for a child to end,
///     and ends it and stops the test when it has not within [`STEP_LIMIT`].
///     `what` names it in the message.
/// Why:
///     A program that never ends must fail the test and not hang it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endedInTime(child: ChildProcess, what: string): ExitStatus;
/// ```
pub fn ended_in_time(
    mut child: Child,
    what: &str,
) -> ExitStatus {
    let began = Instant::now();
    // What:     `loop` repeats until something inside leaves it. `try_wait` answers `Some(status)` once the
    //           child ended, `None` before.
    // Why:      `wait` alone would wait without a limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { if (child.exitCode !== null) return child.exitCode; ...; await sleep(5); }
    // ```
    loop {
        if let Some(status) = child
            .try_wait()
            .expect("ask whether a started program ended")
        {
            return status;
        }
        if began.elapsed() > STEP_LIMIT {
            // `let _ =` discards the answers; the failure below is what counts.
            let _ = child.kill();
            let _ = child.wait();
            // `panic!` stops the test with the message.
            panic!("{what} did not end within {STEP_LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///     A running KWin with its session's folders and bus.
///     Its fields are dropped in the order written:
///     the bus before the folders it listens in.
/// Why:
///     Dropping it ends everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HiddenKwin = { [Symbol.dispose](): void; command(program: string): Command; /* ... */ };
/// ```
pub struct HiddenKwin {
    /// The compositor's process.
    kwin: Child,
    /// The session's bus,
    /// ended when the record is dropped.
    bus: PrivateSessionBus,
    /// The session's folders,
    /// removed when the record is dropped.
    folder: TestFolder,
}

/// Starting a session and using it.
impl HiddenKwin {
    /// What:
    ///     Starts a session whose folders are under `parent`,
    ///     named `name`,
    ///     with `kwin_configuration` as KWin's settings file `kwinrc`,
    ///     and waits until KWin grants a permission to take the focus.
    ///     The font cache of the session's home is filled first,
    ///     so that no program's first start pays for it.
    /// Why:
    ///     Each test has its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(parent: string, name: string, kwinConfiguration: string): HiddenKwin
    /// ```
    pub fn start(
        parent: &str,
        name: &str,
        kwin_configuration: &str,
    ) -> Self {
        return Self::start_with(parent, name, kwin_configuration, None, None);
    }

    /// What:
    ///     Starts a session whose virtual screen has `output_scale` as its scale factor,
    ///     writing KWin's output configuration before KWin starts.
    ///     The screen's 1280 by 800 pixels then take `1280 / output_scale` by `800 / output_scale` surface units.
    /// Why:
    ///     A test of a window at a fractional display scale needs the compositor to send that scale
    ///     the way a real screen does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const session = HiddenKwin.startAtOutputScale(parent, name, kwinConfiguration, 1.5);
    /// ```
    pub fn start_at_output_scale(
        parent: &str,
        name: &str,
        kwin_configuration: &str,
        output_scale: f64,
    ) -> Self {
        return Self::start_with(parent, name, kwin_configuration, None, Some(output_scale));
    }

    /// What:
    ///     Starts a session with fcitx as its input method,
    ///     with a profile naming `options.input_method`,
    ///     KWin starting the desktop file `options.start` names,
    ///     at `options.scale`.
    /// Why:
    ///     A test types Pinyin or Shuangpin into a program through KWin's input method protocols.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startWithFcitx(parent: string, name: string, options: FcitxOptions): HiddenKwin
    /// ```
    pub fn start_with_fcitx(
        parent: &str,
        name: &str,
        options: FcitxOptions<'_>,
    ) -> Self {
        let missing = missing_programs(&["fcitx5"]);
        assert!(
            missing.is_empty(),
            "a fcitx hidden-KWin session cannot run here: not found in PATH: {}. Install fcitx5 (package fcitx5) \
             and its Chinese input methods (package fcitx5-chinese-addons).",
            missing.join(", ")
        );
        let desktop_file = match options.start {
            FcitxStart::Fcitx5 => "/usr/share/applications/org.fcitx.Fcitx5.desktop",
            FcitxStart::WaylandLauncher => {
                "/usr/share/applications/fcitx5-wayland-launcher.desktop"
            }
        };
        assert!(
            Path::new(desktop_file).is_file(),
            "a fcitx hidden-KWin session names the desktop file {desktop_file}, which is not there; install \
             fcitx5 and fcitx5-chinese-addons"
        );
        let input_method_file = format!(
            "/usr/share/fcitx5/inputmethod/{}.conf",
            options.input_method
        );
        assert!(
            Path::new(&input_method_file).is_file(),
            "the session's fcitx profile names {} but {input_method_file} is not there; install \
             fcitx5-chinese-addons",
            options.input_method
        );
        let mut kwin_rc = String::from(options.kwin_configuration);
        if !kwin_rc.is_empty() && !kwin_rc.ends_with('\n') {
            kwin_rc.push('\n');
        }
        kwin_rc.push_str(&format!("[Wayland]\nInputMethod={desktop_file}\n"));
        return Self::start_with(
            parent,
            name,
            &kwin_rc,
            Some((options.input_method, options.start)),
            Some(options.scale),
        );
    }

    /// What:
    ///     Starts the session,
    ///     with the session's fcitx profile when `fcitx` names an input method,
    ///     and with KWin's output configuration when `output_scale` is set.
    /// Why:
    ///     The three public starting functions share the folders,
    ///     bus,
    ///     caches and KWin start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private static startWith(parent, name, kwinConfiguration, fcitx?, outputScale?): HiddenKwin
    /// ```
    fn start_with(
        parent: &str,
        name: &str,
        kwin_configuration: &str,
        fcitx: Option<(&str, FcitxStart)>,
        output_scale: Option<f64>,
    ) -> Self {
        require_programs(&["kwin_wayland", "dbus-daemon", "fc-cache"]);
        let folder = TestFolder::new(parent, name);
        // What:     `.join` appends a name; `std::fs::create_dir_all` makes a folder and its parents and
        //           `std::fs::write` a file; `.expect(text)` stops the test with the text on a failure.
        //           `&` lends a path or text.
        // Why:      KWin reads `kwinrc` from the settings folder, and the bus needs a folder of its own beside the
        //           compositor's sockets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(home, '.config'), { recursive: true }); writeFileSync(..., kwinConfiguration);
        // ```
        let settings = folder.home().join(".config");
        std::fs::create_dir_all(&settings).expect("make the session's settings folder");
        std::fs::write(settings.join("kwinrc"), kwin_configuration).expect("write KWin's settings");
        if let Some(scale) = output_scale {
            assert!(
                scale.is_finite() && scale > 0.0,
                "the output scale must be a positive number, got {scale}"
            );
            let with_width = filled(
                OUTPUT_CONFIGURATION_TEMPLATE,
                "__WIDTH__",
                &SCREEN_WIDTH.to_string(),
            );
            let with_height = filled(&with_width, "__HEIGHT__", &SCREEN_HEIGHT.to_string());
            let with_refresh = filled(
                &with_height,
                "__REFRESH__",
                &SCREEN_REFRESH_RATE_MILLIHERTZ.to_string(),
            );
            let configuration = filled(&with_refresh, "__SCALE__", &scale.to_string());
            std::fs::write(settings.join("kwinoutputconfig.json"), configuration)
                .expect("write KWin's output configuration");
        }
        if let Some((input_method, _)) = fcitx {
            let fcitx_settings = settings.join("fcitx5");
            std::fs::create_dir_all(&fcitx_settings)
                .expect("make the session's fcitx settings folder");
            // What:     The profile names `keyboard-us` and the chosen Chinese input method, with it first.
            // Why:      Fcitx reads its default input method from this profile by the value `DefaultIM`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(join(fcitxSettings, 'profile'), `[Groups/0]...DefaultIM=${inputMethod}...`);
            // ```
            let profile = format!(
                "[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM={input_method}\n\n\
                 [Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\n\
                 [Groups/0/Items/1]\nName={input_method}\nLayout=\n\n\
                 [GroupOrder]\n0=Default\n"
            );
            std::fs::write(fcitx_settings.join("profile"), profile)
                .expect("write the session's fcitx profile");
            // What:     The session's fcitx starts with its named input method active.
            // Why:      Without `ActiveByDefault` fcitx passes the first keys to the layout's
            //           keyboard-us until a trigger key switches to Pinyin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(join(fcitxSettings, 'config'), '[Behavior]\nActiveByDefault=True\n');
            // ```
            std::fs::write(
                fcitx_settings.join("config"),
                "[Behavior]\nActiveByDefault=True\n",
            )
            .expect("write the session's fcitx config");
        }
        let bus_folder = folder.runtime().join("bus-only");
        std::fs::create_dir_all(&bus_folder).expect("make the folder of the session's bus");
        let bus = PrivateSessionBus::start(&bus_folder, &folder.home(), DISPLAY);
        fill_the_caches(&folder, &bus);
        // What:     `File::create` makes the log; `.try_clone()` is a second handle on it for the second stream.
        // Why:      What KWin says is read when something fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const log = openSync(join(folder, 'kwin.log'), 'w');
        // ```
        let log = std::fs::File::create(folder.path.join("kwin.log")).expect("make KWin's log");
        let second = log.try_clone().expect("a second handle on KWin's log");
        // What:     `session_command` describes a program in this session; `.env_remove` takes the display out,
        //           because KWin makes it; `.args([...])` adds arguments; `.stdout` and `.stderr` write into the
        //           log; `.spawn()` starts it.
        // Why:      KWin draws into memory, asks for no screen lock and grabs no keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kwin = spawn('kwin_wayland', ['--virtual', ...], { env, stdio: ['ignore', log, log] });
        // ```
        // What:     KWin's virtual backend treats `--width` and `--height` as logical pixels and multiplies them by
        //           `--scale`; the stored output configuration keeps the requested physical mode and scale.
        // Why:      KWin 5 applies `--scale` directly and ignores `kwinoutputconfig.json`;
        //           KWin 6 multiplies the size but keeps the scale from the configuration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = Math.round(SCREEN_WIDTH / outputScale);
        // const height = Math.round(SCREEN_HEIGHT / outputScale);
        // kwin.args(['--width', width, '--height', height, '--scale', outputScale]);
        // ```
        let output_scale_value = output_scale.unwrap_or(1.0);
        let width_pixels = (f64::from(SCREEN_WIDTH) / output_scale_value).round() as u32;
        let height_pixels = (f64::from(SCREEN_HEIGHT) / output_scale_value).round() as u32;
        let width_argument = width_pixels.to_string();
        let height_argument = height_pixels.to_string();
        let scale_argument = output_scale_value.to_string();
        let kwin = session_command(&folder, &bus, "kwin_wayland")
            .env_remove("WAYLAND_DISPLAY")
            .env("QT_FORCE_STDERR_LOGGING", "1")
            .env("QT_LOGGING_RULES", "default.debug=true")
            .args([
                "--virtual",
                "--no-lockscreen",
                "--no-global-shortcuts",
                "--socket",
                DISPLAY,
            ])
            .args([
                "--width",
                width_argument.as_str(),
                "--height",
                height_argument.as_str(),
                "--scale",
                scale_argument.as_str(),
            ])
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(second))
            .spawn()
            .expect("start kwin_wayland");
        // What:     `Self { kwin, bus, folder }` builds the record; `let mut` because waiting asks the child.
        // Why:      From here a failure drops the record, which ends KWin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session = { kwin, bus, folder };
        // ```
        let mut session = Self {
            kwin,
            bus,
            folder,
        };
        session.wait_until_it_answers();
        return session;
    }

    /// What:
    ///     Waits until KWin grants a permission to take the focus,
    ///     which it does once it can manage windows.
    ///     `&mut self` lends the record to be changed.
    /// Why:
    ///     A program started earlier finds no compositor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntilItAnswers(): void
    /// ```
    fn wait_until_it_answers(&mut self) {
        let began = Instant::now();
        let socket = self.runtime().join(DISPLAY);
        loop {
            // What:     `matches!(&answered, Ok(token) if ...)` asks whether the answer is a success whose permission
            //           passes the test; a permission of KWin's own shape means ready.
            // Why:      KWin answers `not-granted-666` when it refuses one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (tryAsk(socket)?.startsWith('kwin-')) return;
            // ```
            let answered = ask_for_a_token(&socket);
            if matches!(&answered, Ok(token) if token.starts_with("kwin-")) {
                return;
            }
            let ended = self.kwin.try_wait().expect("ask whether KWin ended");
            assert!(
                ended.is_none(),
                "KWin ended while starting ({ended:?}); it wrote:\n{}",
                self.log()
            );
            assert!(
                began.elapsed() < STEP_LIMIT,
                "KWin was not ready within {STEP_LIMIT:?}; the last asking answered {answered:?}; it wrote:\n{}",
                self.log()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// What:
    ///     A description of `program` with the environment this session's desktop gives a program:
    ///     its own home,
    ///     runtime,
    ///     settings,
    ///     cache and data folders,
    ///     the display,
    ///     the bus,
    ///     `PATH`,
    ///     `LANG=C.UTF-8` and `NO_COLOR=1`,
    ///     and no other variable.
    ///     The program's current folder is the home,
    ///     and it reads nothing from its input.
    /// Why:
    ///     No program under test may reach this user's files or bus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(program: string): Command
    /// ```
    pub fn command(
        &self,
        program: impl AsRef<OsStr>,
    ) -> Command {
        return session_command(&self.folder, &self.bus, program);
    }

    /// The `HOME` of the session's programs.
    pub fn home(&self) -> PathBuf {
        return self.folder.home();
    }

    /// The folder of the test,
    /// for its own files.
    pub fn test_folder(&self) -> &Path {
        return &self.folder.path;
    }

    /// The `XDG_RUNTIME_DIR` of the session.
    pub fn runtime(&self) -> &Path {
        return self.folder.runtime();
    }

    /// The number of KWin's process,
    /// which is also the number of its main thread.
    pub fn process(&self) -> u32 {
        return self.kwin.id();
    }

    /// What:
    ///     Types ASCII `text` through KWin's fake input protocol into the focused program.
    /// Why:
    ///     A test types Pinyin into a text field without a keyboard or a screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeText(text: string): void
    /// ```
    pub fn type_text(
        &self,
        text: &str,
    ) {
        let keysyms: Vec<u32> = text
            .chars()
            .map(|character| return character as u32)
            .collect();
        send_keysyms(&self.runtime().join(DISPLAY), &keysyms);
    }

    /// What:
    ///     Presses and releases one X11 keysym in the session,
    ///     such as `0x20` for space.
    /// Why:
    ///     A test commits a candidate or sends a key that is not text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pressKeysym(keysym: number): void
    /// ```
    pub fn press_keysym(
        &self,
        keysym: u32,
    ) {
        send_keysyms(&self.runtime().join(DISPLAY), &[keysym]);
    }

    /// What:
    ///     A permission from KWin to take the focus,
    ///     as the program that opens a link gets for the program it starts.
    /// Why:
    ///     A window of a program given one takes the keyboard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// activationToken(): string
    /// ```
    pub fn activation_token(&self) -> String {
        let socket = self.runtime().join(DISPLAY);
        // What:     `std::thread::spawn(move || ...)` runs the closure on another thread, which `move` hands
        //           the path to. `is_finished` asks without waiting.
        // Why:      The asking waits for KWin without a limit, and nothing here may wait without one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asking = askOnAWorker(socket);
        // ```
        let asking = std::thread::spawn(move || return ask_for_a_token(&socket));
        let began = Instant::now();
        while !asking.is_finished() {
            assert!(
                began.elapsed() < STEP_LIMIT,
                "KWin granted no permission within {STEP_LIMIT:?}; it wrote:\n{}",
                self.log()
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        // What:     `join()` takes the thread's answer; the first `.expect` is for a thread that panicked, the
        //           second for an asking that failed.
        // Why:      The test cannot go on without the permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await asking;
        // ```
        return asking
            .join()
            .expect("the asking thread ended with a panic")
            .expect("ask KWin for a permission to take the focus");
    }

    /// What KWin has written so far.
    pub fn log(&self) -> String {
        return std::fs::read_to_string(self.folder.path.join("kwin.log")).unwrap_or_default();
    }
}

/// What:
///     `impl Drop` says what happens when the record goes out of scope,
///     also when a failed assertion unwinds the test.
/// Why:
///     No compositor outlives its test;
///     the programs on its display lose it and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for HiddenKwin {
    /// Ends KWin;
    /// both calls fail only when it has ended already.
    fn drop(&mut self) {
        let _ = self.kwin.kill();
        let _ = self.kwin.wait();
    }
}

/// What:
///     The description of a program in the session of these folders and this bus.
/// Why:
///     KWin is started before there is a session record,
///     with the same environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionCommand(folder: TestFolder, bus: PrivateSessionBus, program: string): Command;
/// ```
fn session_command(
    folder: &TestFolder,
    bus: &PrivateSessionBus,
    program: impl AsRef<OsStr>,
) -> Command {
    let home = folder.home();
    // What:     `Command::new(program)` with `.env_clear()` starts from an empty environment and each `.env`
    //           adds one variable. `std::env::var_os("PATH").expect(...)` is the caller's search list.
    // Why:      See `HiddenKwin::command`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(program, [], { env: { PATH, HOME, ... }, cwd: home });
    // ```
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("LANG", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_RUNTIME_DIR", folder.runtime())
        .env("XDG_CURRENT_DESKTOP", "KDE")
        .env("XDG_SESSION_TYPE", "wayland")
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .env("WAYLAND_DISPLAY", DISPLAY)
        .current_dir(&home)
        .stdin(Stdio::null());
    return command;
}

/// What:
///     Fills the font cache of the session's home,
///     and KDE's database of applications where its builder is installed.
/// Why:
///     A first start would pay for them,
///     and they are made once per login on a desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillTheCaches(folder: TestFolder, bus: PrivateSessionBus): void;
/// ```
fn fill_the_caches(
    folder: &TestFolder,
    bus: &PrivateSessionBus,
) {
    // `Stdio::null()` drops what the two programs print.
    let fonts = session_command(folder, bus, "fc-cache")
        .stdout(Stdio::null())
        .spawn()
        .expect("start fc-cache");
    let status = ended_in_time(fonts, "fc-cache");
    assert!(status.success(), "fc-cache ended with {status}");
    // `.is_empty()` on the list of missing programs: the builder is there.
    if missing_programs(&["kbuildsycoca6"]).is_empty() {
        let applications = session_command(folder, bus, "kbuildsycoca6")
            .env_remove("WAYLAND_DISPLAY")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start kbuildsycoca6");
        // Its status is not judged: KWin builds the database itself when this failed.
        ended_in_time(applications, "kbuildsycoca6");
    }
}
