//! Tests URL encoding and routing with disposable browser profile data.

/// Imports the path and file functions used to create disposable fixtures.
use std::{
    ffi::OsStr,
    fs,
    path::Path,
};

/// Imports the GIO methods used to check file URI decoding.
use gio::prelude::FileExt;

/// Imports the app entry points exercised by these tests.
use crate::{
    helium_profiles,
    profiles,
    target,
};

/// What:
/// Creates an automatically removed scratch directory inside the build directory.
/// Why:
/// Each test mutates its own fixture on the package's filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(): TemporaryDirectory;
/// ```
fn fixture() -> anyhow::Result<tempfile::TempDir> {
    let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&build)?;
    return Ok(tempfile::tempdir_in(build)?);
}

/// What:
/// A current folder for inputs that do not depend on one.
/// Why:
/// Web links and full paths are read the same from every folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureFreeFolder = () => '/';
/// ```
fn fixture_free_folder() -> &'static Path {
    // `&'static` is a borrow that lives as long as the program: the text is built into it.
    return Path::new("/");
}

/// What:
/// Checks that a web URL keeps its query and fragment byte for byte.
/// Why:
/// The picker must forward the supplied address unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(parse(url).uri, url);
/// ```
#[test]
fn web_url_keeps_escaping_and_fragment() -> anyhow::Result<()> {
    let address = "https://example.test/path?q=%23%25%26&name=work#tab";
    let parsed = target::parse(OsStr::new(address), fixture_free_folder())?;
    assert_eq!(parsed.uri, address);
    assert_eq!(parsed.display, address);
    return Ok(());
}

/// What:
/// Checks both desktop file URI syntax and raw paths containing reserved characters.
/// Why:
/// A raw `#` would otherwise become a fragment and a literal percent may look like an escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(fileURLToPath(parse(filename).uri), filename);
/// ```
#[test]
fn file_path_round_trips_through_desktop_uri() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let path = fixture.path().join("a # b% 雪.htm");
    fs::write(&path, "<title>Fixture</title>")?;
    let parsed = target::parse(path.as_os_str(), fixture_free_folder())?;
    let recovered = gio::File::for_uri(&parsed.uri).path();
    assert_eq!(recovered.as_deref(), Some(path.as_path()));
    let from_uri = target::parse(OsStr::new(&parsed.uri), fixture_free_folder())?;
    assert_eq!(from_uri.uri, parsed.uri);
    // The same file named relative to the folder it is opened from.
    let relative = target::parse(OsStr::new("a # b% 雪.htm"), fixture.path())?;
    assert_eq!(relative.uri, parsed.uri);
    assert!(target::parse(OsStr::new("ftp://example.test/path"), fixture_free_folder()).is_err());
    assert!(target::parse(fixture.path().as_os_str(), fixture_free_folder()).is_err());
    return Ok(());
}

/// What:
/// Presents one SQLite group next to one legacy profile belonging to a different channel.
/// Why:
/// The chooser must avoid duplicate aliases and route each name only to its own installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(profilesForFirefox(catalog, release), [work, personal]);
/// assert.deepEqual(profilesForFirefox(catalog, esr), [legacy]);
/// ```
#[test]
fn firefox_sqlite_and_legacy_profiles_keep_channel_identity() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let root = fixture.path();
    for directory in [
        "release",
        "esr",
        "work",
        "personal",
        "legacy",
        "Profile Groups",
    ] {
        fs::create_dir(root.join(directory))?;
    }
    let release = root.join("release");
    let esr = root.join("esr");
    let executable = "firefox";
    fs::write(release.join(executable), "")?;
    fs::write(esr.join(executable), "")?;
    for (name, platform) in [("work", &release), ("legacy", &esr)] {
        fs::write(
            root.join(name).join("compatibility.ini"),
            format!("[Compatibility]\nLastPlatformDir={}\n", platform.display()),
        )?;
    }
    fs::write(
        root.join("profiles.ini"),
        "[Profile0]\nName=Group anchor\nIsRelative=1\nPath=work\n\
         [Profile1]\nName=Legacy\nIsRelative=1\nPath=legacy\n",
    )?;
    let database = rusqlite::Connection::open(root.join("Profile Groups/fixture.sqlite"))?;
    database.execute_batch(
        "PRAGMA journal_mode=WAL; CREATE TABLE Profiles (name TEXT, path TEXT);\
         INSERT INTO Profiles VALUES ('Work', 'work'), ('Personal', 'personal'), ('Stale', 'missing');",
    )?;

    let found = profiles::firefox_profiles_at_following(
        root,
        &mut |_: &Path, _: profiles::SourceFolder| {},
    );
    let release_profiles = profiles::profiles_for_firefox(&found, &release.join(executable), false);
    let esr_profiles = profiles::profiles_for_firefox(&found, &esr.join(executable), false);
    let release_names: Vec<&str> = release_profiles
        .iter()
        .map(|profile| return profile.name.as_str())
        .collect();
    assert_eq!(release_names, ["Personal", "Work"]);
    let esr_names: Vec<&str> = esr_profiles
        .iter()
        .map(|profile| return profile.name.as_str())
        .collect();
    assert_eq!(esr_names, ["Legacy"]);
    assert_eq!(
        esr_profiles[0].arguments,
        [
            OsStr::new("--profile"),
            root.join("legacy").as_os_str(),
            OsStr::new("--new-tab")
        ]
    );
    return Ok(());
}

/// What:
/// Creates one normal profile,
/// one omitted profile,
/// and an absent profile in Helium metadata.
/// Why:
/// The launch command needs the directory key while the picker shows the human-readable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(heliumProfiles(root), [{ name: "Work", args: [rootArg, profileArg] }]);
/// ```
#[test]
fn helium_uses_the_directory_key_and_ignores_stale_rows() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let root = fixture.path();
    for directory in ["Profile 7", "Omitted"] {
        fs::create_dir(root.join(directory))?;
    }
    fs::write(
        root.join("Local State"),
        r#"{"profile":{"info_cache":{
        "Profile 7":{"name":"Work"},
        "Omitted":{"name":"Hidden","is_omitted":true},
        "Deleted":{"name":"Gone"},
        "../..":{"name":"Outside"}
    }}}"#,
    )?;
    let found = helium_profiles::helium_profiles_following(
        root,
        &mut |_: &Path, _: profiles::SourceFolder| {},
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Work");
    assert_eq!(found[0].arguments[1], "--profile-directory=Profile 7");
    return Ok(());
}

/// What:
/// Puts a link in a Firefox profile's place,
/// as a program that keeps profiles in memory does,
/// and adds the second record Firefox makes when it was once started with the folder behind the link.
/// Why:
/// Firefox writes the name it is started with into `profiles.ini`,
/// and the folder behind the link is gone after the next restart of the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(profilesForFirefox(catalog, release)[0].arguments[1], join(root, 'work'));
/// ```
#[test]
fn firefox_starts_with_the_recorded_name_of_a_linked_profile() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let root = fixture.path().join("firefox");
    let in_memory = fixture.path().join("memory/user-firefox-work");
    let release = fixture.path().join("release");
    for directory in [&root.join("Profile Groups"), &in_memory, &release] {
        fs::create_dir_all(directory)?;
    }
    let executable = release.join("firefox");
    fs::write(&executable, "")?;
    fs::write(
        in_memory.join("compatibility.ini"),
        format!("[Compatibility]\nLastPlatformDir={}\n", release.display()),
    )?;
    std::os::unix::fs::symlink(&in_memory, root.join("work"))?;
    fs::write(
        root.join("profiles.ini"),
        "[Profile0]\nName=Anchor\nIsRelative=1\nPath=work\nStoreID=fixture\n",
    )?;
    let database = rusqlite::Connection::open(root.join("Profile Groups/fixture.sqlite"))?;
    database.execute_batch(
        "CREATE TABLE Profiles (name TEXT, path TEXT);\
         INSERT INTO Profiles VALUES ('Original profile', 'work'),\
         ('Profile 1', '../memory/user-firefox-work');",
    )?;

    let found = profiles::firefox_profiles_at_following(
        &root,
        &mut |_: &Path, _: profiles::SourceFolder| {},
    );
    let offered = profiles::profiles_for_firefox(&found, &executable, false);
    let names: Vec<&str> = offered
        .iter()
        .map(|profile| return profile.name.as_str())
        .collect();
    assert_eq!(names, ["Original profile"]);
    let recorded = root.join("work");
    assert_eq!(offered[0].arguments[1], recorded.as_os_str());
    assert_eq!(offered[0].directory, recorded);
    return Ok(());
}

/// What:
/// Records a Firefox profile outside Firefox's own folder and nowhere else.
/// Why:
/// People keep profiles on other drives,
/// and such a record is the only way to that profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(profilesForFirefox(catalog, release)[0].arguments[1], elsewhere);
/// ```
#[test]
fn firefox_profile_outside_the_root_stays_offered() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let root = fixture.path().join("firefox");
    let elsewhere = fixture.path().join("other drive/work");
    fs::create_dir_all(&root)?;
    fs::create_dir_all(&elsewhere)?;
    fs::write(
        root.join("profiles.ini"),
        format!(
            "[Profile0]\nName=Work\nIsRelative=0\nPath={}\n",
            elsewhere.display()
        ),
    )?;
    let found = profiles::firefox_profiles_at_following(
        &root,
        &mut |_: &Path, _: profiles::SourceFolder| {},
    );
    let offered = profiles::profiles_for_firefox(&found, Path::new("firefox"), true);
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].arguments[1], elsewhere.as_os_str());
    return Ok(());
}

/// What:
/// Puts a link in the place of Helium's folder.
/// Why:
/// The list of browsers stays in memory while the folder behind a link can move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(heliumProfiles(root)[0].arguments[0], `--user-data-dir=${root}`);
/// ```
#[test]
fn helium_starts_with_the_name_of_a_linked_folder() -> anyhow::Result<()> {
    let fixture = fixture()?;
    let in_memory = fixture.path().join("memory/user-helium");
    fs::create_dir_all(in_memory.join("Profile 7"))?;
    fs::write(
        in_memory.join("Local State"),
        r#"{"profile":{"info_cache":{"Profile 7":{"name":"Work"}}}}"#,
    )?;
    let root = fixture.path().join("helium");
    std::os::unix::fs::symlink(&in_memory, &root)?;
    let found = helium_profiles::helium_profiles_following(
        &root,
        &mut |_: &Path, _: profiles::SourceFolder| {},
    );
    assert_eq!(found.len(), 1);
    let mut data_argument = std::ffi::OsString::from("--user-data-dir=");
    data_argument.push(&root);
    assert_eq!(found[0].arguments[0], data_argument);
    assert_eq!(found[0].directory, root.join("Profile 7"));
    return Ok(());
}
