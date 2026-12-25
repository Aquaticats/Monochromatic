//! The folders of one test:
//! its own folder with the program's `HOME`,
//! and a short folder for the compositor's sockets.
//! Both are removed when the record that holds them goes out of scope.

/// Make a folder only this user can open.
/// What:
///     `DirBuilderExt` is the Unix addition to the standard folder builder that adds `.mode(bits)`.
/// Why:
///     The compositor's control socket accepts any command from whoever can reach it,
///     so its folder is made with no access for others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises'; // mkdir(path, { mode: 0o700 })
/// ```
use std::os::unix::fs::DirBuilderExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of `PathBuf`.
/// Why:
///     The socket folder is handed out to be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns and may extend,
///     the sibling of the borrowed `Path`.
/// Why:
///     A test keeps the paths of its folders until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let socket: string`.
/// ```
use std::path::PathBuf;
/// Count safely from several threads.
/// What:
///     `AtomicU32` is the standard library's 32 bit counter that several threads can change at once.
///     Its sibling `std::sync::Mutex<u32>` locks around a plain number.
/// Why:
///     The folders of one process are numbered,
///     and one atomic addition needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let made = 0; made++`.
/// ```
use std::sync::atomic::AtomicU32;
/// The guarantee an atomic addition asks for.
/// What:
///     `Ordering` says what else must be seen by other threads together with the change;
///     `Relaxed` asks for nothing but the number itself.
/// Why:
///     Only the number has to differ between callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::atomic::Ordering;

/// What:
///     A counter shared by the whole process,
///     which is what `static` means;
///     `AtomicU32` is a whole number of 32 bits that threads can change safely,
///     the sibling of a plain `u32`.
///     `new(0)` starts it at zero.
/// Why:
///     It numbers the socket folders of one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let foldersMade = 0;
/// ```
static FOLDERS_MADE: AtomicU32 = AtomicU32::new(0);

/// What:
///     A record of the two folders of one test.
///     `pub` lets the tests that use this crate name it and its fields.
/// Why:
///     Both are removed when the record goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestFolder = { path: string; runtime: string; [Symbol.dispose](): void };
/// ```
pub struct TestFolder {
    /// The test's own folder,
    /// under the folder the test names for it.
    pub path: PathBuf,
    /// The program's `XDG_RUNTIME_DIR`,
    /// short enough for a Unix socket's path.
    /// `pub(crate)` lets the other files of this crate read it and no test.
    pub(crate) runtime: PathBuf,
}

/// What:
///     `impl TestFolder { ... }` adds functions to the record,
///     as the body of a TS `class` does.
///     `Self` is the record's own type.
/// Why:
///     Making the folders and naming the home in them belong to the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestFolder { /* methods */ }
/// ```
impl TestFolder {
    /// What:
    ///     Makes the two folders of the test called `name`,
    ///     the first under `parent` with a `home` in it.
    ///     `&str` is text lent to read,
    ///     the sibling of the owned `String`,
    ///     and `->` names the type of the answer.
    /// Why:
    ///     The test writes its fixtures there before it starts the program.
    ///     `parent` is the folder Cargo gives a test for its files,
    ///     which only the test itself is told.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(parent: string, name: string): TestFolder
    /// ```
    pub fn new(
        parent: &str,
        name: &str,
    ) -> Self {
        // What:     `PathBuf::from` turns text into an owned path, `.join` appends a name and `format!` builds
        //           text from a template; the `!` marks a macro, code that writes code, and `{name}` is the
        //           variable of that name. `::` walks a path of modules, as `.` walks an object.
        // Why:      The name and the process number keep two runs apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(parent, `${name}-${process.pid}`);
        // ```
        let path: PathBuf = PathBuf::from(parent).join(format!("{name}-{}", std::process::id()));
        // What:     `let _ = ...` discards the answer, a `Result` ("success or error"). `&path` lends the path.
        // Why:      A killed run may have left a folder of the same name; no folder is the usual case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmSync(path, { recursive: true, force: true });
        // ```
        let _ = std::fs::remove_dir_all(&path);
        // What:     `.expect(text)` takes the success value of a `Result` or stops the test with that text.
        // Why:      The program's `HOME` has to exist before it starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(path, 'home'), { recursive: true }); // throws on failure
        // ```
        std::fs::create_dir_all(path.join("home")).expect("make the program's home folder");
        // What:     `return Self { path, runtime: ... }` builds the record; `path` alone is short for `path: path`.
        // Why:      The caller holds it as long as the folders are needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, runtime: shortPrivateFolder() };
        // ```
        return Self {
            path,
            runtime: short_private_folder(),
        };
    }

    /// What:
    ///     The `HOME` the program gets.
    ///     `&self` is `this`,
    ///     lent to read.
    /// Why:
    ///     The test and this crate have to agree on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// home(): string
    /// ```
    pub fn home(&self) -> PathBuf {
        return self.path.join("home");
    }

    /// What:
    ///     The folder for the sockets of the test's session,
    ///     which is the programs' `XDG_RUNTIME_DIR`.
    ///     `&Path` lends the path,
    ///     the sibling of the owned `PathBuf`.
    /// Why:
    ///     A crate that runs a program in another compositor than the nested one
    ///     (`package/hidden-kwin-session`) puts that compositor's sockets there too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runtime(): string
    /// ```
    pub fn runtime(&self) -> &Path {
        return &self.runtime;
    }
}

/// What:
///     `impl Drop for TestFolder` says what happens when the record goes out of scope,
///     also when a failed assertion unwinds the test.
///     `&mut self` is `this`,
///     lent to change.
/// Why:
///     A test leaves no folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for TestFolder {
    /// Removes both folders;
    /// a folder that cannot be removed stays,
    /// and the next run of this test with this process number removes it.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.runtime);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// What:
///     Makes a folder with a short path that only this user can open,
///     under the desktop's `XDG_RUNTIME_DIR` when there is one and under `~/temp/agent` otherwise.
/// Why:
///     The compositor's sockets live there,
///     and D-Bus refuses a long socket path
///     (`doc/troubleshooting/nested-wayland-gui-test-footguns.md`),
///     which a folder under the build folder would give.
///     Under `~/temp/agent` the length grows with the account's name;
///     a start that fails for it says so and names `XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortPrivateFolder(): string
/// ```
fn short_private_folder() -> PathBuf {
    // What:     `match value { Some(x) => ..., None => ... }` branches on an `Option`,
    //           Rust's "a value or nothing". `std::env::var_os` answers `Some` when the variable is set.
    // Why:      A runner without a login session has no `XDG_RUNTIME_DIR`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = process.env.XDG_RUNTIME_DIR ?? join(process.env.HOME!, 'temp/agent');
    // ```
    let parent: PathBuf = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(runtime) => PathBuf::from(runtime),
        None => PathBuf::from(std::env::var_os("HOME").expect("HOME is set")).join("temp/agent"),
    };
    // What:     `fetch_add(1, Ordering::Relaxed)` adds one to the counter and answers what it was before, safely
    //           from several threads. `::` walks a path of names, as `.` walks an object. `format!` builds text
    //           from a template; the `!` marks a macro, code that writes code, `{}` takes the next argument and
    //           `{made}` the variable of that name.
    // Why:      Two folders of one process must not be the same one, and the name stays short: D-Bus refuses a
    //           socket path over its limit, and every byte here is taken from that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(parent, `nws-${process.pid}-${made++}`);
    // ```
    let made: u32 = FOLDERS_MADE.fetch_add(1, Ordering::Relaxed);
    let folder: PathBuf = parent.join(format!("nws-{}-{made}", std::process::id()));
    // A killed run of the same process number may have left the folder; it is usually not there.
    let _ = std::fs::remove_dir_all(&folder);
    // What:     `DirBuilder::new()` is a folder-making request that is set up and then run.
    //           `.recursive(true)` also makes missing parents and `.mode(0o700)` gives the owner all
    //           access and others none; `0o` starts an octal number.
    // Why:      See the import of `DirBuilderExt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder, { recursive: true, mode: 0o700 });
    // ```
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("make the folder of the compositor's sockets");
    return folder;
}
