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
///     The compositor's sockets live there.
///     A Unix socket's path holds 107 bytes at most,
///     which a folder under the build folder exceeds.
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
    // What:     `SystemTime::now().duration_since(UNIX_EPOCH)` is the time since 1970, an error only if the clock
    //           is set before then. `.subsec_nanos()` is its part below one second, as a `u32`, an unsigned
    //           whole number of 32 bits (not `u64`: it stays below a thousand million).
    // Why:      Two tests running at once must not share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = Number(process.hrtime.bigint() % 1_000_000_000n);
    // ```
    let nanoseconds: u32 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is past 1970")
        .subsec_nanos();
    // `{nanoseconds}` in the template is the variable of that name.
    let folder: PathBuf = parent.join(format!("nws-{}-{nanoseconds}", std::process::id()));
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
