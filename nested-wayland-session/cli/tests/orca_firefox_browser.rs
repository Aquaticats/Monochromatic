//! End-to-end test of `--screen-reader orca` with the Firefox browser.
//!
//! The session hosts Firefox on a local `data:` page with a throwaway profile and a blocking proxy.
//! The test asserts that Orca speaks the page title and the focused button.

use monochromatic_empty_home as _;

/// Imports the shared browser session harness.
mod orca_browser_support;

/// Imports the error result type.
use anyhow::{
    Context,
    Result,
};

/// Imports the shared helpers and constants.
use orca_browser_support::{
    BLOCKED_PROXY_HOST,
    BLOCKED_PROXY_PORT,
    CreatedDirectory,
    FOCUSED_CONTROL_SPOKEN,
    PAGE_DATA_URL,
    PAGE_TITLE_SPOKEN,
    find_program,
    read_speech_until,
    real_home_directory,
    start_session,
    stop_session,
    test_directory,
    wait_for_ping,
    wait_for_window_title,
};

/// The Firefox program names looked up in order.
const FIREFOX_PROGRAMS: [&str; 1] = ["firefox"];

/// The directory below the real home where the host AppArmor profile allows Firefox to write.
const ARMOR_ALLOWED_CONFIG_PARENT: [&str; 2] = [".config", "mozilla"];

/// Preferences written into the throwaway Firefox profile to keep it off the network.
///
/// `termsofuse.bypassNotification` turns off the Terms of Use modal that official Firefox builds show on a fresh
/// profile (`browser/app/profile/firefox.js` in mozilla-firefox/firefox,
/// read 2026-12-26);
/// non-official builds set it true by default.
/// Without it the modal takes focus and Orca speaks `Welcome to Firefox` instead of the page.
const FIREFOX_USER_PREFS: &str = r#"user_pref("termsofuse.bypassNotification", true);
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("browser.startup.homepage_override.mstone", "ignore");
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("toolkit.telemetry.enabled", false);
user_pref("network.proxy.type", 1);
user_pref("network.proxy.http", "__PROXY_HOST__");
user_pref("network.proxy.http_port", __PROXY_PORT__);
user_pref("network.proxy.ssl", "__PROXY_HOST__");
user_pref("network.proxy.ssl_port", __PROXY_PORT__);
user_pref("network.proxy.share_proxy_settings", true);
user_pref("network.proxy.no_proxies_on", "");
user_pref("network.captive-portal-service.enabled", false);
user_pref("network.connectivity-service.enabled", false);
user_pref("app.update.enabled", false);
user_pref("browser.search.update", false);
user_pref("extensions.update.enabled", false);
user_pref("browser.sessionstore.resume_from_crash", false);
user_pref("browser.tabs.warnOnClose", false);
user_pref("browser.newtabpage.enabled", false);
"#;

/// A real Orca speaks a local Firefox page's title and focused button.
#[test]
fn a_real_orca_speaks_a_firefox_page() -> Result<()> {
    // The AppArmor profile lets Firefox use the real runtime folder and no stand-in below /tmp, where it finds no display.
    // `start_session` takes the session bus away again, so nothing here speaks to the person's own session.
    monochromatic_empty_home::reach_the_real_session();
    // A missing browser fails the test: a skip would count as a pass for a run that checked nothing.
    let firefox = find_program(&FIREFOX_PROGRAMS)
        .context("the Firefox test needs its program: no Firefox program is installed")?;
    // The session log and temporary home live in the build output directory.
    let directory = CreatedDirectory::create(test_directory("firefox"), None)?;
    // The host AppArmor profile lets Firefox write only below ~/.mozilla or ~/.config/mozilla.
    // This unique directory is not a real profile and is removed when the test ends.
    let mut parent = real_home_directory();
    for part in ARMOR_ALLOWED_CONFIG_PARENT {
        parent.push(part);
    }
    let parent_existed = parent.exists();
    let profile_path = parent.join(format!("nws-orca-firefox-{}", std::process::id()));
    let profile = CreatedDirectory::create(
        profile_path,
        if parent_existed { None } else { Some(parent) },
    )?;
    let prefs = FIREFOX_USER_PREFS
        .replace("__PROXY_HOST__", BLOCKED_PROXY_HOST)
        .replace("__PROXY_PORT__", &BLOCKED_PROXY_PORT.to_string());
    std::fs::write(profile.path().join("user.js"), prefs)
        .expect("writing the throwaway Firefox preferences");
    let home = directory.path().join("home");
    let config_home = profile.path().join("config");
    let cache_home = profile.path().join("cache");
    std::fs::create_dir_all(&home).expect("creating the temporary home");
    std::fs::create_dir_all(&config_home).expect("creating the temporary config home");
    std::fs::create_dir_all(&cache_home).expect("creating the temporary cache home");
    let home_text = home.display().to_string();
    let config_text = config_home.display().to_string();
    let cache_text = cache_home.display().to_string();
    let environment = [
        ("HOME", home_text.as_str()),
        ("XDG_CONFIG_HOME", config_text.as_str()),
        ("XDG_CACHE_HOME", cache_text.as_str()),
        ("MOZ_CRASHREPORTER_DISABLE", "1"),
        ("MOZ_DISABLE_CONTENT_SANDBOX", "1"),
    ];
    let arguments: Vec<String> = vec![
        firefox.display().to_string(),
        "--profile".to_string(),
        profile.path().display().to_string(),
        "--new-instance".to_string(),
        "--data".to_string(),
        PAGE_DATA_URL.to_string(),
    ];
    let (socket, mut session) =
        start_session("firefox", directory.path(), &arguments, &environment)?;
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
            "the Firefox page title was not spoken: {transcript}"
        );
        assert!(
            transcript.contains(FOCUSED_CONTROL_SPOKEN),
            "the focused Firefox button was not spoken: {transcript}"
        );
        return Ok(());
    })();
    stop_session(&socket, &mut session);
    outcome?;
    return Ok(());
}
