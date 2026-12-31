//! End-to-end test of `--screen-reader orca` with a small Electron application.
//!
//! The session hosts an Electron window loading a local `data:` page with a throwaway user data directory.
//! The test asserts that Orca speaks the page title and the focused button.

use monochromatic_empty_home as _;

/// Imports the shared browser session harness.
mod orca_browser_support;

/// Imports the error result type.
use anyhow::{
    Context,
    Result,
};

/// Imports the shared helpers.
use orca_browser_support::{
    CreatedDirectory,
    FOCUSED_CONTROL_SPOKEN,
    PAGE_DATA_URL,
    PAGE_TITLE,
    PAGE_TITLE_SPOKEN,
    blocked_proxy_url,
    find_program,
    read_speech_until,
    start_session,
    stop_session,
    test_directory,
    wait_for_ping,
    wait_for_window_title,
};

/// The Electron program names looked up in order.
const ELECTRON_PROGRAMS: [&str; 2] = ["electron44", "electron"];

/// The small Electron main script written into the test directory.
const ELECTRON_MAIN_SCRIPT: &str = r#"const { app, BrowserWindow } = require('electron');

app.commandLine.appendSwitch('proxy-server', '__PROXY_URL__');
app.commandLine.appendSwitch('disable-background-networking');
app.commandLine.appendSwitch('disable-component-update');
app.commandLine.appendSwitch('disable-sync');
app.commandLine.appendSwitch('disable-dev-shm-usage');
app.commandLine.appendSwitch('no-first-run');
app.setPath('userData', process.env.ORCA_ELECTRON_PROFILE);

app.whenReady().then(() => {
  const window = new BrowserWindow({
    width: 480,
    height: 320,
    title: '__PAGE_TITLE__',
    webPreferences: { sandbox: false },
  });
  window.loadURL('__PAGE_URL__');
});
"#;

/// A real Orca speaks a local Electron window's title and focused button.
#[test]
fn a_real_orca_speaks_an_electron_window() -> Result<()> {
    // A missing browser fails the test: a skip would count as a pass for a run that checked nothing.
    let electron = find_program(&ELECTRON_PROGRAMS)
        .context("the Electron test needs its program: no Electron program is installed")?;
    // The main script, log and throwaway profile live in the build output directory.
    let directory = CreatedDirectory::create(test_directory("electron"), None)?;
    // Electron must never use a real browser profile.
    let profile = CreatedDirectory::create(directory.path().join("profile"), None)?;
    let home = directory.path().join("home");
    std::fs::create_dir_all(&home).expect("creating the temporary home");
    let home_text = home.display().to_string();
    // `.cjs`, because this folder can lie under a package whose manifest says `"type": "module"`, as it does in the test
    // container, and Electron would then read a `.js` script as an ES module, which has no `require`.
    let script = directory.path().join("electron-main.cjs");
    let script_text = ELECTRON_MAIN_SCRIPT
        .replace("__PROXY_URL__", &blocked_proxy_url())
        .replace("__PAGE_TITLE__", PAGE_TITLE)
        .replace("__PAGE_URL__", PAGE_DATA_URL);
    std::fs::write(&script, script_text).expect("writing the Electron main script");
    let profile_text = profile.path().display().to_string();
    let environment = [
        ("HOME", home_text.as_str()),
        ("ORCA_ELECTRON_PROFILE", profile_text.as_str()),
    ];
    let arguments: Vec<String> = vec![
        electron.display().to_string(),
        "--no-sandbox".to_string(),
        "--ozone-platform=wayland".to_string(),
        "--disable-gpu".to_string(),
        script.display().to_string(),
    ];
    let (socket, mut session) =
        start_session("electron", directory.path(), &arguments, &environment)?;
    let outcome = (|| -> Result<()> {
        wait_for_ping(&socket, &mut session)?;
        wait_for_window_title(&socket, &mut session, PAGE_TITLE_SPOKEN)?;
        let transcript = read_speech_until(
            &socket,
            &session,
            &[PAGE_TITLE_SPOKEN, FOCUSED_CONTROL_SPOKEN],
        )?;
        assert!(
            transcript.contains(PAGE_TITLE_SPOKEN),
            "the Electron page title was not spoken: {transcript}"
        );
        assert!(
            transcript.contains(FOCUSED_CONTROL_SPOKEN),
            "the focused Electron button was not spoken: {transcript}"
        );
        return Ok(());
    })();
    stop_session(&socket, &mut session);
    outcome?;
    return Ok(());
}
