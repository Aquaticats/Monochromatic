//! End-to-end test of `--screen-reader orca` with the Chromium browser.
//!
//! The session hosts Chromium on a local `data:` page with a throwaway profile and a blocking proxy.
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

/// The Chromium program names looked up in order.
const CHROMIUM_PROGRAMS: [&str; 4] = [
    "chromium",
    "chromium-browser",
    "google-chrome",
    "google-chrome-stable",
];

/// A real Orca speaks a local Chromium page's title and focused button.
///
/// Ignored on a plain test run,
/// so a host without Chromium reports it as skipped instead of passed;
///  `verify.container` installs Chromium and runs ignored tests too.
#[test]
#[ignore = "needs chromium, which verify.container installs"]
fn a_real_orca_speaks_a_chromium_page() -> Result<()> {
    // A missing browser fails the test: a skip would count as a pass for a run that checked nothing.
    let chromium = find_program(&CHROMIUM_PROGRAMS)
        .context("the Chromium test needs its program: no Chromium program is installed")?;
    // The log directory belongs to this test process and is removed when the test ends.
    let directory = CreatedDirectory::create(test_directory("chromium"), None)?;
    // Chromium must never read or write a real browser profile.
    let profile = CreatedDirectory::create(directory.path().join("profile"), None)?;
    let home = directory.path().join("home");
    std::fs::create_dir_all(&home).expect("creating the temporary home");
    let home_text = home.display().to_string();
    let environment = [("HOME", home_text.as_str())];
    let arguments: Vec<String> = vec![
        chromium.display().to_string(),
        "--ozone-platform=wayland".to_string(),
        format!("--user-data-dir={}", profile.path().display()),
        // Chromium maps its window before the data page title reaches the accessibility tree;
        // Orca speaks the window title once on activation, so the window opens with the page title.
        format!("--window-name={PAGE_TITLE}"),
        "--no-sandbox".to_string(),
        "--disable-gpu".to_string(),
        "--no-first-run".to_string(),
        "--disable-background-networking".to_string(),
        "--disable-component-update".to_string(),
        "--disable-sync".to_string(),
        "--disable-default-apps".to_string(),
        "--disable-dev-shm-usage".to_string(),
        "--password-store=basic".to_string(),
        format!("--proxy-server={}", blocked_proxy_url()),
        PAGE_DATA_URL.to_string(),
    ];
    let (socket, mut session) =
        start_session("chromium", directory.path(), &arguments, &environment)?;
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
            "the Chromium page title was not spoken: {transcript}"
        );
        assert!(
            transcript.contains(FOCUSED_CONTROL_SPOKEN),
            "the focused Chromium button was not spoken: {transcript}"
        );
        // A local `data:` page with a blocking proxy must not need the network.
        return Ok(());
    })();
    stop_session(&socket, &mut session);
    outcome?;
    return Ok(());
}
