//! A folder of a test's own,
//! made in the build folder and removed at its end.

/// Import the borrowed and the owned path type.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     The test program's own path is walked up,
///     and the folder is handed to the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `Scratch` holds the folder it made,
///     and removes it when it goes out of scope (`Drop`),
///     also when a test fails.
/// Why:
///     A test leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scratch implements Disposable { root: string }
/// ```
pub(crate) struct Scratch {
    /// The folder of this test.
    pub(crate) root: PathBuf,
}

/// Making the folder and naming things in it.
impl Scratch {
    /// What:
    ///     `new` makes `test-scratch/<tag>-<process>` three levels above the running test program,
    ///     which is the build folder,
    ///     or in `target` of this package.
    /// Why:
    ///     The system's temporary folder is shared memory with a quota.
    ///     The tag is one per test and the process number one per run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(tag: string)
    /// ```
    pub(crate) fn new(tag: &str) -> Scratch {
        // `ancestors().nth(3)` is the third folder above; `and_then` asks a second question only of an answer.
        let build: Option<PathBuf> = std::env::current_exe().ok().and_then(|program| {
            return program.ancestors().nth(3).map(Path::to_path_buf);
        });
        let root: PathBuf = build
            .unwrap_or_else(|| {
                return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
            })
            .join("test-scratch")
            .join(format!("{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("make the scratch folder");
        return Scratch {
            root,
        };
    }

    /// The path of `relative` in the folder.
    pub(crate) fn path(
        &self,
        relative: &str,
    ) -> PathBuf {
        return self.root.join(relative);
    }

    /// Writes a file in the folder,
    /// making the folders it lies in.
    pub(crate) fn write(
        &self,
        relative: &str,
    ) {
        let path: PathBuf = self.path(relative);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).expect("make the folder");
        }
        std::fs::write(path, b"x").expect("write the file");
    }
}

/// Removes the folder.
impl Drop for Scratch {
    /// Removes the folder and all in it.
    fn drop(&mut self) {
        // `let _ =` throws the result away: a folder that is already gone needs no removing.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
