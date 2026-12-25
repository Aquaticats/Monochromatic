//! The files the client and the server may open for a link with a running server,
//! each with its reason.
//! Every other file is a new cost on the way of each link:
//! a look on the disk that a busy machine makes slow.

/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The session's home is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// What:
///     A file or a kind of file a program may open,
///     and why.
///     A path ends in `ending`,
///     and begins with `at`,
///     which is empty where the folder does not matter.
/// Why:
///     A list of exact paths would differ between distributions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Allowed = { at: string; ending: string; why: string };
/// ```
#[derive(Clone, Debug)]
pub struct Allowed {
    /// The beginning of the path,
    /// or empty for any.
    pub at: String,
    /// The end of the path.
    pub ending: &'static str,
    /// Why it is opened.
    pub why: &'static str,
}

/// What:
///     The reason of the first entry of `list` that covers `path`,
///     or nothing when none does.
///     `Option<&'static str>` is "a reason built into the program,
///     or nothing".
/// Why:
///     A printed list of opened files says why each is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasonFor = (list: Allowed[], path: string) => list.find((entry) => covers(entry, path))?.why;
/// ```
pub fn reason_for(
    list: &[Allowed],
    path: &str,
) -> Option<&'static str> {
    // `for entry in list` walks the lent list; `Some` leaves with the first entry that covers the path.
    for entry in list {
        if entry.covers(path) {
            return Some(entry.why);
        }
    }
    return None;
}

/// Saying whether a path is one of these.
impl Allowed {
    /// Whether `path` is this file.
    pub fn covers(
        &self,
        path: &str,
    ) -> bool {
        // `&self.at` lends the text; `&&` is "and".
        return path.starts_with(&self.at) && path.ends_with(self.ending);
    }
}

/// What:
///     A record for a file anywhere with this ending.
///     `&'static str` is text built into the program.
/// Why:
///     System libraries stand in different folders on different systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anywhere = (ending: string, why: string): Allowed => ({ at: '', ending, why });
/// ```
fn anywhere(
    ending: &'static str,
    why: &'static str,
) -> Allowed {
    // `String::new()` is an empty text.
    return Allowed {
        at: String::new(),
        ending,
        why,
    };
}

/// A record for a file below a folder.
fn in_folder(
    folder: &Path,
    ending: &'static str,
    why: &'static str,
) -> Allowed {
    // `.display().to_string()` is the path as text.
    return Allowed {
        at: folder.display().to_string(),
        ending,
        why,
    };
}

/// What:
///     What the client may open:
///     what the loader and the Rust start-up need before its own first line.
/// Why:
///     The client only sends its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedForTheClient(): Allowed[];
/// ```
pub fn allowed_for_the_client() -> Vec<Allowed> {
    // `vec![...]` is a list written in place.
    return vec![
        anywhere("/etc/ld.so.cache", "the loader looks up the C library in it"),
        anywhere("/libc.so.6", "the C library"),
        anywhere("/libgcc_s.so.1", "the compiler's support library, which every Rust program loads"),
        anywhere("/proc/self/maps", "Rust's start-up finds the main thread's stack in it"),
    ];
}

/// What:
///     What the server may open for a link.
/// Why:
///     The server reads the browsers and profiles anew for each link,
///     so that a change shows at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedForTheServer(home: string): Allowed[];
/// ```
pub fn allowed_for_the_server(home: &Path) -> Vec<Allowed> {
    // What:     `.join` appends a name to a path, `.display().to_string()` writes it as text.
    // Why:      Each entry says where a file stands and how its name ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firefox = join(home, '.mozilla/firefox');
    // ```
    let applications = home.join(".local/share/applications");
    let firefox = home.join(".mozilla/firefox");
    let groups = firefox.join("Profile Groups");
    return vec![
        in_folder(&applications, ".desktop", "a registered browser's desktop entry, read to list the browsers"),
        in_folder(&firefox, "/.mozilla/firefox/profiles.ini", "Firefox's list of profiles"),
        in_folder(home, "/.config/mozilla/firefox/profiles.ini", "Firefox's list of profiles, its newer folder"),
        in_folder(&firefox, "/compatibility.ini", "which Firefox last used a profile"),
        in_folder(&firefox, "/Profile Groups", "Firefox's folder of profile databases"),
        in_folder(home, "/.config/mozilla/firefox/Profile Groups", "the same folder under the newer one"),
        in_folder(&groups, ".sqlite", "a database of Firefox profiles"),
        in_folder(&groups, ".sqlite-wal", "that database's log of recent writes"),
        in_folder(&groups, ".sqlite-shm", "that log's index"),
        in_folder(home, "/.config/net.imput.helium/Local State", "Helium's list of profiles"),
    ];
}
