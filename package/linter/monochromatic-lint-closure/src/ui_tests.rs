//! What:
//!  Run the UI fixtures in `tests/ui/` through Dylint's test driver.
//! Why:
//!  Each fixture is compiled with this lint loaded and its compiler output is compared with the `.stderr` file beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('ui', () => runFixtures(stagedCopyOf('tests/ui'), libraryName));
//! ```

/// Import the builder that lets the test pass compiler flags.
use dylint_testing::ui::Test;
/// Import file system operations used to stage the fixtures.
use std::fs;
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Copy a fixture directory,
///  giving every `.stderr` file that ends in a warning summary the trailing blank line that rustc prints after it.
/// Why:
///  The repository's commit policy trims a text file to exactly one final newline,
///  while the output that the UI harness compares against ends a warning summary with an empty line;
///  staging restores that line in a scratch copy and leaves the committed files in the canonical form.
///  Output that ends in an error summary has no such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stage(source: string, target: string): void {
///   mkdirSync(target, { recursive: true });
///   for (const entry of readdirSync(source)) { /* copy, padding .stderr files; recurse into directories */ }
/// }
/// ```
fn stage(
    source: &Path,
    target: &Path,
) {
    fs::create_dir_all(target).expect("staging directory is created");
    for entry in fs::read_dir(source).expect("fixture directory reads") {
        let path: PathBuf = entry.expect("a directory entry reads").path();
        let destination: PathBuf = target.join(path.file_name().expect("entries have names"));
        if path.is_dir() {
            stage(&path, &destination);
            continue;
        }
        if path.extension().and_then(std::ffi::OsStr::to_str) == Some("stderr") {
            let text: String = fs::read_to_string(&path).expect("golden output reads");
            let trimmed: &str = text.trim_end();
            let summary: &str = trimmed.lines().last().unwrap_or("");
            let padded: String =
                if summary.starts_with("warning: ") && summary.ends_with(" emitted") {
                    format!("{trimmed}\n\n")
                } else if trimmed.is_empty() {
                    String::new()
                } else {
                    format!("{trimmed}\n")
                };
            fs::write(&destination, padded).expect("staged golden output is written");
            continue;
        }
        fs::copy(&path, &destination).expect("fixture copies");
    }
}

/// What:
///  The staging directory one UI run copies fixtures into.
/// Why:
///  A guard removes the directory when it goes out of scope,
///  including when `Test::run` panics on a fixture mismatch,
///  so a failed run cannot leave a per-process directory no later run matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StagingDirectory {
///   readonly path: string;
///   // new removes any stale directory and returns the guard
///   // Symbol.dispose removes the directory at the end of the scope
/// }
/// ```
struct StagingDirectory {
    /// What:
    ///  the absolute path of the staged fixture tree.
    /// Why:
    ///  staging and `Test::src_base` copy and run the files under this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly path: string;
    /// ```
    root: PathBuf,
}

impl StagingDirectory {
    /// What:
    ///  Removes a stale staging directory at `name` below the scratch root and returns its guard.
    /// Why:
    ///  A process id reused by a run after an aborted one can find a stale directory,
    ///  and staging needs an empty target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(name: string): StagingDirectory {
    ///   const root = join(scratchRoot(), name);
    ///   if (existsSync(root)) rmSync(root, { recursive: true, force: true });
    ///   return new StagingDirectory(root);
    /// }
    /// ```
    fn new(name: &str) -> Self {
        let root: PathBuf = crate::test_scratch::scratch_root().join(name);
        if root.exists() {
            fs::remove_dir_all(&root).expect("a stale staging directory is removed");
        }
        // What:  the `Self { root }` return constructs the guard with the directory path.
        // Why:   every later method reads the same path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new StagingDirectory(root);
        // ```
        return Self {
            root,
        };
    }

    /// What:
    ///  Returns the staged directory's path.
    /// Why:
    ///  Staging and the compiler environment read one path from the guard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.root; }
    /// ```
    fn path(&self) -> &Path {
        // What:  `&self.root` borrows the directory path for the caller.
        // Why:   callers only read the path; the guard keeps ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.root;
        // ```
        return &self.root;
    }
}

impl Drop for StagingDirectory {
    /// What:
    ///  Removes the staged directory when the guard leaves scope.
    /// Why:
    ///  A panicking fixture run unwinds through this drop,
    ///  so a failed UI run leaves no full staged copy behind.
    /// Gotcha:
    ///  A drop during unwinding must not panic again,
    ///  so a removal failure there is tolerated instead of aborting the process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() {
    ///   if (!existsSync(this.root)) return;
    ///   try { rmSync(this.root, { recursive: true, force: true }); }
    ///   catch (error) { if (!unwinding) throw error; }
    /// }
    /// ```
    fn drop(&mut self) {
        if !self.root.exists() {
            return;
        }
        if std::thread::panicking() {
            // What:  `let _ = ...` discards the removal error while the thread unwinds.
            // Why:   panicking inside a drop during another panic aborts the test process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { rmSync(this.root, { recursive: true, force: true }); } catch {}
            // ```
            let _ = fs::remove_dir_all(&self.root);
            return;
        }
        fs::remove_dir_all(&self.root).expect("the staging directory is removed");
    }
}

/// What:
///  Run every fixture with this library loaded and the `dylint_lib` cfg declared,
///  as the files of a package whose directory is `inside` and whose build script writes below `inside/auxiliary`.
/// Why:
///  Each fixture names its own edition in a header comment;
///  `--check-cfg` stops rustc from warning about the `dylint_lib` cfg that the suppression attribute tests.
///  The lint skips files that are generated or lie outside the package directory,
///  and it learns both directories from the `CARGO_MANIFEST_DIR` and `OUT_DIR` variables that cargo exports,
///  so the test exports them for the compiler processes it starts:
///  `tests/outside` holds a file beside,
/// not below,
/// the package directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ui', () => {
///   stage('tests/ui', root + '/inside'); stage('tests/outside', root + '/outside');
///   env.CARGO_MANIFEST_DIR = root + '/inside'; env.OUT_DIR = root + '/inside/auxiliary';
///   runFixtures(root + '/inside', 'monochromatic_lint_closure');
/// });
/// ```
#[test]
fn ui() {
    let staging: StagingDirectory = StagingDirectory::new(&format!(
        "monochromatic-lint-closure-ui-{}",
        std::process::id()
    ));
    let inside: PathBuf = staging.path().join("inside");
    stage(Path::new("tests/ui"), &inside);
    stage(Path::new("tests/outside"), &staging.path().join("outside"));
    // SAFETY: this test starts no thread of its own before the compiler processes read the variables,
    // and nextest runs every test in a process of its own.
    unsafe {
        std::env::set_var("CARGO_MANIFEST_DIR", &inside);
        std::env::set_var("OUT_DIR", inside.join("auxiliary"));
    }
    Test::src_base("monochromatic_lint_closure", &inside)
        .rustc_flags(["--check-cfg=cfg(dylint_lib,values(any()))"])
        .run();
}

/// What:
///  Shows a panicking UI run removes the staging directory it created.
/// Why:
///  The per-process directory name cannot match a later run,
///  so a failed run that skipped removal used to leak a full staged copy forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('removes its staging directory when a fixture mismatch panics', () => {
///   const root = join(scratchRoot(), name);
///   expect(() => { using staging = createStaging(name); panic(); }).toThrow();
///   expect(existsSync(root)).toBe(false);
/// });
/// ```
#[test]
fn a_failed_run_removes_its_staging_directory() {
    let name: String = format!(
        "monochromatic-lint-closure-ui-failed-{}",
        std::process::id()
    );
    let root: PathBuf = crate::test_scratch::scratch_root().join(&name);
    // What:  `catch_unwind` catches the panic so the test can inspect what the guard left.
    // Why:   the cleanup path under test is the drop that runs while the panic unwinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = catchPanic(() => { ... });
    // ```
    let outcome = std::panic::catch_unwind(|| {
        let staging: StagingDirectory = StagingDirectory::new(&name);
        let staged: PathBuf = staging.path().join("inside").join("staged.rs");
        fs::create_dir_all(staging.path().join("inside"))
            .expect("the nested staging directory is created");
        fs::write(&staged, "fn main() {}").expect("a staged fixture is written");
        // What:  `panic!` ends the closure the way `Test::run` ends on a fixture mismatch.
        // Why:   only the unwinding path reaches the guard's drop instead of the final removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('a fixture mismatch ends the UI run here');
        // ```
        panic!("a fixture mismatch ends the UI run here");
    });
    assert!(outcome.is_err(), "the test body must unwind");
    assert!(
        !root.exists(),
        "a failed UI run left its staging directory at {}",
        root.display()
    );
}
