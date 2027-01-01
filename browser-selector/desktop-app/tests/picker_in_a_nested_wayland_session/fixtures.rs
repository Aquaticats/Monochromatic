//! A disposable home with two fixture browsers,
//! so no test sees a browser or a profile of this machine.

/// Make a file executable.
/// What:
///     `PermissionsExt` is the Unix addition to file permissions that builds them from mode bits.
/// Why:
///     A fixture browser is a script,
///     which has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The home folder is only read.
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
///     The fixtures' paths are handed back to the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     A script that writes its arguments,
///     each ended by a zero byte,
///     into the file beside itself whose name ends in `.arguments`.
///     `&str` is borrowed text built into the test.
/// Why:
///     A test reads what a profile's browser was started with.
///     The file is moved into place,
///     so it is never read half written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDING_BROWSER = '#!/bin/sh ...';
/// ```
const RECORDING_BROWSER: &str = "#!/bin/sh\n\
printf '%s\\0' \"$@\" > \"$0.writing\" && mv \"$0.writing\" \"$0.arguments\"\n";

/// What:
///     The fixtures of one test.
///     `pub` offers the record and its fields to the other files of the test.
/// Why:
///     The tests compare what a browser got with these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixtures = { plainBrowser: string; heliumWrapper: string; heliumProfiles: string };
/// ```
pub struct Fixtures {
    /// Where the browser without profiles,
    /// "Alpha Browser",
    /// records the address it was opened with:
    /// a symbolic link whose target is that address.
    pub plain_record: PathBuf,
    /// The program of the wrapper "Helium" starts through.
    pub helium_wrapper: PathBuf,
    /// The folder of Helium's profiles.
    pub helium_data: PathBuf,
}

/// What:
///     Writes a script and makes it executable.
///     `&Path` and `&str` are lent.
/// Why:
///     Each fixture program is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProgram(path: string, script: string): void;
/// ```
pub fn write_program(
    path: &Path,
    script: &str,
) {
    // What:     `std::fs::write` creates the file with the text; `.expect(...)` stops the test on a failure.
    //           `set_permissions` sets the mode bits `0o755`, where `0o` starts an octal number.
    // Why:      The test cannot go on without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, script); chmodSync(path, 0o755);
    // ```
    std::fs::write(path, script).expect("write a fixture program");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .expect("make a fixture program executable");
}

/// What:
///     Writes a desktop entry that registers a command for web links,
///     and adds it to the home's `mimeapps.list`,
///     the file in which a user's own associations stand.
///     `command` is the whole `Exec` line,
///     with its field for the address.
///     `&Path` and `&str` are lent.
/// Why:
///     The picker lists what the desktop has registered.
///     A desktop finds an entry's link types in a cache that `update-desktop-database` writes,
///     or in this file,
///     which a test can write itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(home: string, fileName: string, name: string, command: string): void;
/// ```
pub fn register(
    home: &Path,
    file_name: &str,
    name: &str,
    command: &str,
) {
    // What:     `.join` appends a part to a path; `create_dir_all` makes the folder and its parents.
    // Why:      This is where a user's own desktop entries stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(home, '.local/share/applications'), { recursive: true });
    // ```
    let applications = home.join(".local/share/applications");
    std::fs::create_dir_all(&applications).expect("make the applications folder");
    // `format!` builds the entry's text; the `!` marks a macro, code that writes code.
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={command}\n\
         MimeType=x-scheme-handler/http;x-scheme-handler/https;\n"
    );
    std::fs::write(applications.join(file_name), entry).expect("write a desktop entry");
    // What:     `read_dir` walks the folder's entries; `.filter_map(...)` keeps the names that end in `.desktop`,
    //           each with a `;` after it, and `.collect()` joins them into one text. `|found| ...` is an arrow
    //           function.
    // Why:      The list names every registered entry, also those written before this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = readdirSync(applications).filter((name) => name.endsWith('.desktop')).map((name) => `${name};`).join('');
    // ```
    let names: String = std::fs::read_dir(&applications)
        .expect("list the applications folder")
        .filter_map(|found| {
            let entry_name = found.expect("read an entry").file_name();
            let name_text = entry_name.to_str().expect("a UTF-8 file name");
            return name_text
                .ends_with(".desktop")
                .then(|| return format!("{name_text};"));
        })
        .collect();
    let configuration = home.join(".config");
    std::fs::create_dir_all(&configuration).expect("make the configuration folder");
    std::fs::write(
        configuration.join("mimeapps.list"),
        format!(
            "[Added Associations]\nx-scheme-handler/http={names}\nx-scheme-handler/https={names}\n"
        ),
    )
    .expect("write the associations");
}

/// What:
///     Writes "Alpha Browser" and a "Helium" with a fixed argument and one profile named "Work".
///     The rows are then "Alpha Browser",
///     "Helium" and "Helium · Work".
/// Why:
///     One row for each way of starting a browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFixtures(home: string): Fixtures;
/// ```
pub fn make(home: &Path) -> Fixtures {
    let plain_record = home.join("alpha-browser.opened");
    // What:     "Alpha Browser" is the installed program `ln`, told to make a symbolic link whose target is the
    //           address (`%u`, the desktop entry's field for one address). `.display()` is the path in printable
    //           form; the quotes are the desktop entry's own quoting.
    // Why:      A desktop starts browsers through a helper that, on this machine, runs installed programs and no
    //           script from a test's folder; a link's target keeps any address byte for byte, with no shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // register(home, 'alpha-browser.desktop', 'Alpha Browser', `/usr/bin/ln ... -- %u "${plainRecord}"`);
    // ```
    register(
        home,
        "alpha-browser.desktop",
        "Alpha Browser",
        &format!(
            "/usr/bin/ln --symbolic --force --no-dereference -- %u \"{}\"",
            plain_record.display()
        ),
    );
    let helium_wrapper = home.join("helium-wrapper");
    write_program(&helium_wrapper, RECORDING_BROWSER);
    register(
        home,
        "helium.desktop",
        "Helium",
        &format!("\"{}\" \"fixed argument\" %U", helium_wrapper.display()),
    );
    // Helium's own list of profiles, with the folder of the one it names.
    let helium_data = home.join(".config/net.imput.helium");
    std::fs::create_dir_all(helium_data.join("Profile 7")).expect("make a profile folder");
    // `r#"..."#` is text in which quotes and backslashes stand for themselves.
    std::fs::write(
        helium_data.join("Local State"),
        r#"{"profile":{"info_cache":{"Profile 7":{"name":"Work"}}}}"#,
    )
    .expect("write the profile list");
    // `Fixtures { ... }` builds the record; a field named alone is short for `field: field`.
    return Fixtures {
        plain_record,
        helium_wrapper,
        helium_data,
    };
}

/// What:
///     The name a client or a server gives its desktop session,
///     when it draws on the Wayland socket `socket` and has `home` as its home and no other folder variables.
/// Why:
///     A test that sends a request itself has to name the server's session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const desktopSession = (socket: string, home: string) =>
///   desktopSessionNamedBy((name) => ({ WAYLAND_DISPLAY: socket, HOME: home })[name]);
/// ```
pub fn desktop_session(
    socket: &Path,
    home: &Path,
) -> std::ffi::OsString {
    // What:     `match name { ... }` picks by the variable's name; `_` is every other one, and `None` is "not
    //           set". `.into()` converts the path to the text of a variable.
    // Why:      The session's rules read the variables they know by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return desktopSessionNamedBy((name) => ...);
    // ```
    return browser_selector_shared_by_client_and_server::desktop_session::desktop_session_named_by(
        |name| {
            return match name {
                "WAYLAND_DISPLAY" => Some(socket.into()),
                "HOME" => Some(home.into()),
                _ => None,
            };
        },
    );
}
