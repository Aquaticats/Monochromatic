//! The browser list a waiting server holds in memory:
//! each source changed while the server waits shows in the next window,
//! and the server reads the list again only after such a change.

/// The server harness.
/// What:
///     `running_server` starts a server in the test compositor and finds its log and windows.
/// Why:
///     Every test here changes the fixtures while the server runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
/// Starting a server with its own home and runtime folder.
/// What:
///     `RunningServer` is the started compositor and server.
/// Why:
///     Each test waits on its windows and its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunningServer } from './running_server.ts';
/// ```
use crate::running_server::RunningServer;
/// Reading an answer.
/// What:
///     `answer` reads one answer from a connection.
/// Why:
///     A closed window answers "done".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './running_server.ts';
/// ```
use crate::running_server::answer;
/// The fixture helpers.
/// What:
///     `fixtures` writes desktop entries and programs in a test's home.
/// Why:
///     A browser is installed or changed through a desktop entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from './fixtures.ts';
/// ```
use crate::fixtures;
/// The answer of a closed window.
/// What:
///     `Answer` is the shared crate's union of answers;
/// `Done` ends a cancelled window.
/// Why:
///     Closing each window keeps the next one alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Fixture files are made under the test's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span with its unit in the type.
/// Why:
///     The idle count watches a few seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `setTimeout` takes milliseconds.
/// ```
use std::time::Duration;

/// How many times the server's log says it read the list again after a change.
fn reads_again(server: &RunningServer) -> usize {
    return server
        .server_log()
        .matches("browser list read again")
        .count();
}

/// Waits until the server's log holds more readings than `more_than`,
/// and answers the log.
fn wait_for_a_reading(
    server: &mut RunningServer,
    more_than: usize,
) -> String {
    let log_path = server.folder.path.join("program.log");
    server.session.wait_until("the browser list read again", |_| {
        return std::fs::read_to_string(&log_path)
            .unwrap_or_default()
            .matches("browser list read again")
            .count()
            > more_than;
    });
    return server.server_log();
}

/// How many times the server's log says a change could not alter the browser list.
/// The words are the server's `CHANGE_IGNORED` constant
/// (`package/browser-selector/desktop-app/src/browser_list_kept_in_memory_on_linux.rs`).
fn ignored_changes(server: &RunningServer) -> usize {
    return server
        .server_log()
        .matches("browser list change ignored")
        .count();
}

/// Waits until the server's log has either more readings than `readings_more_than`
/// or more ignored changes than `ignored_more_than`,
/// and answers the log.
fn wait_for_a_reading_or_an_ignored_change(
    server: &mut RunningServer,
    readings_more_than: usize,
    ignored_more_than: usize,
) -> String {
    let log_path = server.folder.path.join("program.log");
    server.session.wait_until("a reading or an ignored change", |_| {
        let log = std::fs::read_to_string(&log_path).unwrap_or_default();
        return log.matches("browser list read again").count() > readings_more_than
            || log.matches("browser list change ignored").count() > ignored_more_than;
    });
    return server.server_log();
}

/// Makes one burst of changes and requires exactly one reading,
/// then makes a quiet change in the home folder and requires that it reads nothing.
fn one_reading_for_a_burst(
    server: &mut RunningServer,
    change: impl FnOnce(),
) {
    let before = reads_again(server);
    let ignored_before = ignored_changes(server);
    change();
    wait_for_a_reading_or_an_ignored_change(server, before, ignored_before);
    assert_eq!(
        reads_again(server),
        before + 1,
        "the burst did not cause exactly one reading:\n{}",
        server.server_log()
    );
    let after_reading = reads_again(server);
    let ignored_before_marker = ignored_changes(server);
    let marker = server.folder.home().join("ignored-change-marker");
    std::fs::write(&marker, "marker").expect("make a quiet marker in the home folder");
    wait_for_a_reading_or_an_ignored_change(server, after_reading, ignored_before_marker);
    assert_eq!(
        reads_again(server),
        after_reading,
        "a quiet change beside the burst read the list again:\n{}",
        server.server_log()
    );
}

/// Makes `change` and waits until the server has read the list again.
fn after_a_change(
    server: &mut RunningServer,
    change: impl FnOnce(),
) {
    let before = reads_again(server);
    change();
    wait_for_a_reading(server, before);
}

/// Shows one link and checks the window shows `expected`,
/// then closes the window.
fn show_and_close(
    server: &mut RunningServer,
    link: &str,
    expected: &str,
    absent: &[&str],
) {
    let mut connection = server.send_link(link);
    server.wait_for_windows(1);
    server.wait_for_text(expected);
    let shown = server.texts();
    for text in absent {
        let row = format!("name={text} states=");
        assert!(!shown.contains(&row), "the window still shows {text:?}:\n{shown}");
    }
    server.key("esc");
    assert_eq!(answer(&mut connection), Some(Answer::Done));
    server.wait_for_windows(0);
}

/// What:
///     `folder` with one `profiles.ini` profile whose folder has a `compatibility.ini`
///     naming `installation`.
/// Why:
///     Firefox profiles are read from `profiles.ini` and their platform from `compatibility.ini`.
fn write_a_profile(
    root: &Path,
    folder_name: &str,
    shown_name: &str,
    installation: &Path,
    section: &str,
    extra: &str,
) {
    let folder = root.join(folder_name);
    std::fs::create_dir_all(&folder).expect("make a Firefox profile folder");
    std::fs::write(
        folder.join("compatibility.ini"),
        format!("[Compatibility]\nLastPlatformDir={}\n", installation.display()),
    )
    .expect("write a compatibility record");
    let profiles_ini = root.join("profiles.ini");
    let mut existing = std::fs::read_to_string(&profiles_ini).unwrap_or_default();
    existing.push_str(&format!(
        "[{section}]\nName={shown_name}\nIsRelative=1\nPath={folder_name}\n{extra}"
    ));
    std::fs::write(profiles_ini, existing).expect("write profiles.ini");
}

/// What:
///     A home with Firefox in `~/.mozilla/firefox`,
///     one profile in `profiles.ini` and one in a group database.
/// Why:
///     The tests change each Firefox source while the server waits.
fn make_firefox(home: &Path) {
    let program = std::fs::canonicalize("/usr/bin/true").expect("find the fixture Firefox's program");
    let installation = program.parent().expect("a program stands in a folder").to_owned();
    fixtures::register(home, "firefox.desktop", "Firefox", "/usr/bin/true %u");
    let root = home.join(".mozilla/firefox");
    std::fs::create_dir_all(&root).expect("make Firefox's folder");
    write_a_profile(&root, "personal", "Personal", &installation, "Profile0", "");
    write_a_profile(
        &root,
        "anchor",
        "Anchor",
        &installation,
        "Profile1",
        "StoreID=fixture\n",
    );
    let work = root.join("work");
    std::fs::create_dir_all(&work).expect("make the group's profile folder");
    std::fs::write(
        work.join("compatibility.ini"),
        format!("[Compatibility]\nLastPlatformDir={}\n", installation.display()),
    )
    .expect("write the group member's compatibility record");
    let groups = root.join("Profile Groups");
    std::fs::create_dir_all(&groups).expect("make the profile groups folder");
    let database = rusqlite::Connection::open(groups.join("fixture.sqlite"))
        .expect("make the profile database");
    database
        .execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE Profiles (name TEXT, path TEXT);\
             INSERT INTO Profiles VALUES ('Work', 'work');",
        )
        .expect("fill the profile database");
}

/// What:
///     A second Firefox channel whose program stands in its own folder,
///     so a profile's last platform tells the two apart.
/// Why:
///     `compatibility.ini` names the installation folder.
fn add_a_second_firefox(home: &Path) -> std::path::PathBuf {
    let folder = home.join("firefox-esr");
    std::fs::create_dir_all(&folder).expect("make the second Firefox's folder");
    let program = folder.join("true");
    fixtures::write_program(&program, "#!/bin/sh\nexit 0\n");
    fixtures::register(
        home,
        "firefox-esr.desktop",
        "Firefox ESR",
        &format!("{} %u", program.display()),
    );
    return std::fs::canonicalize(&folder).expect("the second installation folder");
}

/// What:
///     A browser installed,
///     changed and removed in the user's applications folder,
///     and a browser in an applications folder of `XDG_DATA_DIRS`,
///     each shows in the next window the server opens,
///     and `mimeapps.list` removes one again.
/// Why:
///     Every one of these is a source of the browser list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a browser change reaches the next window', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_browser_install_change_removal_and_mimeapps_change_reach_the_next_window() {
    let mut server = running_server::start("browser-list-browsers", 300);
    show_and_close(&mut server, "https://example.test/start", "Alpha Browser", &[]);
    let home = server.folder.home();
    let applications = home.join(".local/share/applications");
    let associations = home.join(".config/mimeapps.list");
    let system_data = server.folder.path.join("no-system-data/applications");

    after_a_change(&mut server, || {
        fixtures::register(&home, "beta-browser.desktop", "Beta Browser", "/usr/bin/true %U");
    });
    show_and_close(&mut server, "https://example.test/installed", "Beta Browser", &[]);

    after_a_change(&mut server, || {
        fixtures::register(&home, "beta-browser.desktop", "Beta Renamed", "/usr/bin/true %U");
    });
    show_and_close(&mut server, "https://example.test/changed", "Beta Renamed", &["Beta Browser"]);

    after_a_change(&mut server, || {
        std::fs::remove_file(applications.join("beta-browser.desktop")).expect("remove the desktop entry");
    });
    show_and_close(&mut server, "https://example.test/removed", "Alpha Browser", &["Beta Renamed"]);

    after_a_change(&mut server, || {
        std::fs::create_dir_all(&system_data).expect("make the system applications folder");
        fixtures::write_program(&home.join("gamma-browser"), "#!/bin/sh\nexit 0\n");
        std::fs::write(
            system_data.join("gamma-browser.desktop"),
            format!(
                "[Desktop Entry]\nType=Application\nName=Gamma Browser\nExec={} %u\n\
                 MimeType=x-scheme-handler/http;x-scheme-handler/https;\n",
                home.join("gamma-browser").display()
            ),
        )
        .expect("write a system desktop entry");
        let mut text = std::fs::read_to_string(&associations).expect("read associations");
        text.push_str("x-scheme-handler/http=gamma-browser.desktop;\nx-scheme-handler/https=gamma-browser.desktop;\n");
        std::fs::write(&associations, text).expect("add the system browser to the associations");
    });
    show_and_close(&mut server, "https://example.test/system", "Gamma Browser", &[]);

    after_a_change(&mut server, || {
        let mut text = std::fs::read_to_string(&associations).expect("read associations");
        text = text.replace("x-scheme-handler/http=gamma-browser.desktop;\n", "");
        text = text.replace("x-scheme-handler/https=gamma-browser.desktop;\n", "");
        std::fs::write(&associations, text).expect("remove the system browser from the associations");
    });
    show_and_close(
        &mut server,
        "https://example.test/without-association",
        "Alpha Browser",
        &["Gamma Browser"],
    );
}

/// What:
///     Firefox profiles added,
///     renamed and removed in both Firefox folders and in a profile group,
///     and a profile's last Firefox changed in `compatibility.ini`,
///     each shows in the next window.
/// Why:
///     All of these are sources of Firefox profile rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a Firefox change reaches the next window', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn firefox_profile_changes_in_both_folders_and_a_group_reach_the_next_window() {
    let mut server = running_server::start_with_prepared_home("browser-list-firefox", 300, make_firefox);
    let home = server.folder.home();
    let installation = std::fs::canonicalize("/usr/bin/true")
        .expect("find the fixture Firefox's program")
        .parent()
        .expect("a program stands in a folder")
        .to_owned();
    let config_root = home.join(".config/mozilla/firefox");
    let root = home.join(".mozilla/firefox");
    let profiles_ini = root.join("profiles.ini");
    let database_path = root.join("Profile Groups/fixture.sqlite");
    show_and_close(&mut server, "https://example.test/firefox-start", "Firefox · Personal", &[]);

    after_a_change(&mut server, || {
        write_a_profile(&config_root, "config-profile", "Config Profile", &installation, "Profile0", "");
    });
    show_and_close(&mut server, "https://example.test/firefox-config-added", "Firefox · Config Profile", &[]);

    after_a_change(&mut server, || {
        std::fs::write(
            config_root.join("profiles.ini"),
            "[Profile0]\nName=Config Renamed\nIsRelative=1\nPath=config-profile\n",
        )
        .expect("rename the config profile");
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-config-renamed",
        "Firefox · Config Renamed",
        &["Firefox · Config Profile"],
    );

    after_a_change(&mut server, || {
        std::fs::write(config_root.join("profiles.ini"), "").expect("remove the config profile");
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-config-removed",
        "Firefox · Personal",
        &["Firefox · Config Renamed"],
    );

    after_a_change(&mut server, || {
        write_a_profile(&root, "extra", "Extra", &installation, "Profile2", "");
    });
    show_and_close(&mut server, "https://example.test/firefox-added", "Firefox · Extra", &[]);

    after_a_change(&mut server, || {
        let text = std::fs::read_to_string(&profiles_ini).expect("read profiles.ini");
        std::fs::write(&profiles_ini, text.replace("Name=Extra", "Name=Extra Renamed"))
            .expect("rename the folder profile");
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-renamed",
        "Firefox · Extra Renamed",
        &["Firefox · Extra"],
    );

    after_a_change(&mut server, || {
        std::fs::write(
            &profiles_ini,
            "[Profile0]\nName=Personal\nIsRelative=1\nPath=personal\n\
             [Profile1]\nName=Anchor\nIsRelative=1\nPath=anchor\nStoreID=fixture\n",
        )
        .expect("remove the folder profile");
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-removed",
        "Firefox · Personal",
        &["Firefox · Extra Renamed"],
    );

    let group_member = root.join("group-new");
    after_a_change(&mut server, || {
        std::fs::create_dir_all(&group_member).expect("make the group member's folder");
        std::fs::write(
            group_member.join("compatibility.ini"),
            format!("[Compatibility]\nLastPlatformDir={}\n", installation.display()),
        )
        .expect("write the group member's compatibility record");
        let database = rusqlite::Connection::open(&database_path).expect("open the profile database");
        database
            .execute("INSERT INTO Profiles VALUES ('Group New', 'group-new')", [])
            .expect("add a group member");
        drop(database);
    });
    show_and_close(&mut server, "https://example.test/firefox-group-added", "Firefox · Group New", &[]);

    after_a_change(&mut server, || {
        let database = rusqlite::Connection::open(&database_path).expect("open the profile database");
        database
            .execute("UPDATE Profiles SET name = 'Group Renamed' WHERE name = 'Group New'", [])
            .expect("rename the group member");
        drop(database);
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-group-renamed",
        "Firefox · Group Renamed",
        &["Firefox · Group New"],
    );

    after_a_change(&mut server, || {
        let database = rusqlite::Connection::open(&database_path).expect("open the profile database");
        database
            .execute("DELETE FROM Profiles WHERE name = 'Group Renamed'", [])
            .expect("remove the group member");
        drop(database);
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-group-removed",
        "Firefox · Personal",
        &["Firefox · Group Renamed"],
    );

    let second_installation = add_a_second_firefox(&home);
    after_a_change(&mut server, || {
        std::fs::write(
            root.join("personal/compatibility.ini"),
            format!(
                "[Compatibility]\nLastPlatformDir={}\n",
                second_installation.display()
            ),
        )
        .expect("change the profile's last Firefox");
    });
    show_and_close(
        &mut server,
        "https://example.test/firefox-last-used",
        "Firefox ESR · Personal",
        &["Firefox · Personal"],
    );
}

/// What:
///     A Helium profile added,
///     renamed and removed in `Local State`
///     shows in the next window.
/// Why:
///     Helium's profile list is one source of the picker's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a Helium change reaches the next window', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn helium_profile_changes_reach_the_next_window() {
    let mut server = running_server::start("browser-list-helium", 300);
    let home = server.folder.home();
    let helium = home.join(".config/net.imput.helium");
    show_and_close(&mut server, "https://example.test/helium-start", "Helium · Work", &[]);

    after_a_change(&mut server, || {
        std::fs::create_dir_all(helium.join("Profile 8")).expect("make the new profile folder");
        std::fs::write(
            helium.join("Local State"),
            r#"{"profile":{"info_cache":{"Profile 7":{"name":"Work"},"Profile 8":{"name":"Play"}}}}"#,
        )
        .expect("write the profile list with a new profile");
    });
    show_and_close(&mut server, "https://example.test/helium-added", "Helium · Play", &[]);

    after_a_change(&mut server, || {
        std::fs::write(
            helium.join("Local State"),
            r#"{"profile":{"info_cache":{"Profile 7":{"name":"Work"},"Profile 8":{"name":"Fun"}}}}"#,
        )
        .expect("rename the profile in the list");
    });
    show_and_close(&mut server, "https://example.test/helium-renamed", "Helium · Fun", &["Helium · Play"]);

    after_a_change(&mut server, || {
        std::fs::write(
            helium.join("Local State"),
            r#"{"profile":{"info_cache":{"Profile 7":{"name":"Work"}}}}"#,
        )
        .expect("remove the profile from the list");
    });
    show_and_close(&mut server, "https://example.test/helium-removed", "Helium · Work", &["Helium · Fun"]);
}

/// What:
///     Firefox's own database files and files made and renamed in the home and configuration folders
///     cause no reading,
///     and a change to `compatibility.ini` after them does.
/// Why:
///     A running Firefox writes its databases all day and a desktop writes its configuration folder;
///     only the named sources of the list may read it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('quiet files cause no reading', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn running_firefox_and_desktop_files_cause_no_reading() {
    let mut server = running_server::start_with_prepared_home("browser-list-quiet", 300, make_firefox);
    let home = server.folder.home();
    let root = home.join(".mozilla/firefox");
    let profile = root.join("personal");
    let configuration = home.join(".config");
    show_and_close(&mut server, "https://example.test/quiet-start", "Firefox · Personal", &[]);

    let before = reads_again(&server);
    let ignored_before_profile = ignored_changes(&server);
    let places_wal = profile.join("places.sqlite-wal");
    std::fs::write(&places_wal, "wal").expect("write places.sqlite-wal");
    std::fs::remove_file(&places_wal).expect("remove places.sqlite-wal");
    std::fs::write(&places_wal, "wal again").expect("write places.sqlite-wal again");
    let cookies = profile.join("cookies.sqlite");
    std::fs::write(&cookies, "cookie database").expect("make cookies.sqlite");
    std::fs::remove_file(&cookies).expect("remove cookies.sqlite");
    std::fs::write(&cookies, "cookie database again").expect("write cookies.sqlite again");
    wait_for_a_reading_or_an_ignored_change(&mut server, before, ignored_before_profile);
    assert_eq!(
        reads_again(&server),
        before,
        "profile database files read the list again:\n{}",
        server.server_log()
    );

    let ignored_before_home = ignored_changes(&server);
    let home_temporary = home.join("desktop-file-coming");
    std::fs::write(&home_temporary, "temporary").expect("make a file in the home folder");
    std::fs::rename(&home_temporary, home.join("desktop-file-renamed"))
        .expect("rename the home file");
    wait_for_a_reading_or_an_ignored_change(&mut server, before, ignored_before_home);
    assert_eq!(
        reads_again(&server),
        before,
        "files made and renamed in the home folder read the list again:\n{}",
        server.server_log()
    );

    let ignored_before_configuration = ignored_changes(&server);
    let configuration_temporary = configuration.join("desktop-file-coming");
    std::fs::write(&configuration_temporary, "temporary").expect("make a file in the configuration folder");
    std::fs::rename(
        &configuration_temporary,
        configuration.join("desktop-file-renamed"),
    )
    .expect("rename the configuration file");
    wait_for_a_reading_or_an_ignored_change(&mut server, before, ignored_before_configuration);
    assert_eq!(
        reads_again(&server),
        before,
        "files made and renamed in the configuration folder read the list again:\n{}",
        server.server_log()
    );

    let compatibility = profile.join("compatibility.ini");
    let compatibility_text = std::fs::read_to_string(&compatibility).expect("read compatibility.ini");
    let before_counting_change = reads_again(&server);
    std::fs::write(&compatibility, format!("{compatibility_text}\n"))
        .expect("change compatibility.ini");
    wait_for_a_reading(&mut server, before_counting_change);
    assert_eq!(
        reads_again(&server),
        before_counting_change + 1,
        "the counting change did not read the list exactly once:\n{}",
        server.server_log()
    );
}

/// What:
///     A burst of changes to `compatibility.ini`,
///     to a profile group's database,
///     to `profiles.ini` and to Helium's `Local State`
///     each causes exactly one reading.
/// Why:
///     Every named source must still be recognized after the path filter was narrowed to exact names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('each source burst reads once', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn each_source_burst_reads_once() {
    let mut server = running_server::start_with_prepared_home("browser-list-bursts", 300, make_firefox);
    let home = server.folder.home();
    let installation = std::fs::canonicalize("/usr/bin/true")
        .expect("find the fixture Firefox's program")
        .parent()
        .expect("a program stands in a folder")
        .to_owned();
    let root = home.join(".mozilla/firefox");
    let compatibility = root.join("personal/compatibility.ini");
    let database_path = root.join("Profile Groups/fixture.sqlite");
    let profiles_ini = root.join("profiles.ini");
    let local_state = home.join(".config/net.imput.helium/Local State");
    show_and_close(&mut server, "https://example.test/burst-start", "Firefox · Personal", &[]);

    one_reading_for_a_burst(&mut server, || {
        let text = format!("[Compatibility]\nLastPlatformDir={}\n", installation.display());
        for _ in 0..3 {
            std::fs::write(&compatibility, &text).expect("write compatibility.ini");
        }
    });
    one_reading_for_a_burst(&mut server, || {
        let database = rusqlite::Connection::open(&database_path).expect("open the profile database");
        for name in ["Group Burst", "Group Burst Two", "Work"] {
            database
                .execute("UPDATE Profiles SET name = ?1 WHERE path = 'work'", [name])
                .expect("update the group member");
        }
    });
    one_reading_for_a_burst(&mut server, || {
        let text = std::fs::read_to_string(&profiles_ini).expect("read profiles.ini");
        for _ in 0..3 {
            std::fs::write(&profiles_ini, &text).expect("write profiles.ini");
        }
    });
    one_reading_for_a_burst(&mut server, || {
        let text = std::fs::read_to_string(&local_state).expect("read Local State");
        for _ in 0..3 {
            std::fs::write(&local_state, &text).expect("write Local State");
        }
    });
}

/// What:
///     Over idle seconds after a change,
///     the server reads the list once and not again on its own.
/// Why:
///     Waiting must cost next to nothing;
///     a reading loop would cost the disk and a processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('the list is not read again on its own', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_browser_list_is_not_read_again_without_a_change() {
    let mut server = running_server::start("browser-list-idle", 300);
    let home = server.folder.home();
    show_and_close(&mut server, "https://example.test/idle-start", "Alpha Browser", &[]);
    let before = reads_again(&server);
    fixtures::register(&home, "beta-browser.desktop", "Beta Browser", "/usr/bin/true %U");
    wait_for_a_reading(&mut server, before);
    let after_the_change = reads_again(&server);
    show_and_close(&mut server, "https://example.test/idle-after", "Beta Browser", &[]);
    std::thread::sleep(Duration::from_secs(3));
    let after_idle = reads_again(&server);
    assert_eq!(
        after_idle, after_the_change,
        "the list was read again while nothing changed: {after_the_change} readings after the change, {after_idle} after idle seconds"
    );
    println!(
        "browser list readings: {before} before the change, {after_the_change} after it, {after_idle} after 3 idle seconds"
    );
    for line in server.server_log().lines() {
        if line.contains("browser list read again") || line.contains("cannot be followed") {
            println!("{line}");
        }
    }
}
