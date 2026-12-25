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
///     A test reads what a browser was started with.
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
    /// The program of the browser without profiles,
    /// "Alpha Browser".
    pub plain_browser: PathBuf,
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
///     Writes a desktop entry that registers `program` for web links.
///     `&Path` and `&str` are lent.
/// Why:
///     The picker lists what the desktop has registered.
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
        "[Desktop Entry]\nType=Application\nName={name}\nExec={command} %U\n\
         MimeType=x-scheme-handler/http;x-scheme-handler/https;\n"
    );
    std::fs::write(applications.join(file_name), entry).expect("write a desktop entry");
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
    let plain_browser = home.join("alpha-browser");
    write_program(&plain_browser, RECORDING_BROWSER);
    // What:     `.display()` is the path in printable form; the quotes are the desktop entry's own quoting.
    // Why:      A desktop entry names the program by its full path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // register(home, 'alpha-browser.desktop', 'Alpha Browser', `"${plainBrowser}"`);
    // ```
    register(
        home,
        "alpha-browser.desktop",
        "Alpha Browser",
        &format!("\"{}\"", plain_browser.display()),
    );
    let helium_wrapper = home.join("helium-wrapper");
    write_program(&helium_wrapper, RECORDING_BROWSER);
    register(
        home,
        "helium.desktop",
        "Helium",
        &format!("\"{}\" \"fixed argument\"", helium_wrapper.display()),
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
        plain_browser,
        helium_wrapper,
        helium_data,
    };
}
