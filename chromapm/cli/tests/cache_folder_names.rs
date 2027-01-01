//! What:
//! The folder names an install writes under a checkout's `.cache`:
//! only `chromapm-bin` and `chromapm-launchers`.
//! Why:
//! Step two of the owner's decision retires the older names,
//! so a fresh checkout gets neither link and nothing in an install names them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runChromapm(['install'])
//! expect(readdirSync('.cache').sort()).toEqual(['chromapm-bin', 'chromapm-launchers'])
//! ```

use monochromatic_empty_home as _;

/// Imports file operations for fixtures and assertions.
use std::fs;
/// Imports `PathBuf` for fixture paths.
use std::path::PathBuf;
/// Imports `Command` for starting the built binary.
use std::process::Command;

use chromapm::toolchain::the_folder_names::{
    EXPOSURE_DIRECTORY_NAME,
    LAUNCHER_DIRECTORY_NAME,
};

/// The environment variable a test binary built with the crate's `test-seams` feature reads as the process table.
const PROCESS_TABLE_VARIABLE: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The name of the folder inside a fixture the built binary reads as the account's empty process table.
const EMPTY_TABLE_NAME: &str = "empty-process-table";

/// A disposable checkout and home for one control.
struct Fixture {
    /// The root of the fixture,
    /// which holds `home`,
    /// `work` and the empty process table.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// Makes the empty home,
    /// worktree,
    /// empty plan and empty process-table folder.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
        fs::create_dir_all(directory.path().join("home")).expect("make home");
        fs::create_dir_all(directory.path().join("work").join(".cache")).expect("make worktree");
        fs::create_dir_all(directory.path().join(EMPTY_TABLE_NAME)).expect("make table");
        fs::write(
            directory.path().join("work").join("chromapm.plan.jsonc"),
            "{\"schemaVersion\":1,\"tools\":{}}\n",
        )
        .expect("write plan");
        return Fixture {
            directory,
        };
    }

    /// The fixture worktree root.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// Runs the built binary in the fixture worktree with the fixture home and empty process table.
    fn install(&self) {
        let output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(["install"])
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .env(
                PROCESS_TABLE_VARIABLE,
                self.directory.path().join(EMPTY_TABLE_NAME),
            )
            .output()
            .expect("run chromapm");
        assert!(
            output.status.success(),
            "install failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// What:
/// A fresh checkout's install writes the two new folders under `.cache` and no symbolic link there.
/// Why:
/// Step two stops writing the older names as links,
/// so a checkout that never saw them gets only the new folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run(['install'])
/// expect(readdirSync('.cache').some((name) => lstatSync(name).isSymbolicLink())).toBe(false)
/// ```
#[test]
fn a_fresh_checkout_gets_no_compatibility_links() {
    let fixture: Fixture = Fixture::new();
    fixture.install();
    let cache: PathBuf = fixture.work().join(".cache");
    assert!(cache.join(EXPOSURE_DIRECTORY_NAME).is_dir());
    assert!(cache.join(LAUNCHER_DIRECTORY_NAME).is_dir());
    let links: Vec<String> = fs::read_dir(&cache)
        .expect("read .cache")
        .flatten()
        .filter(|entry| {
            return entry.file_type().is_ok_and(|kind| return kind.is_symlink());
        })
        .map(|entry| {
            return entry.file_name().to_string_lossy().to_string();
        })
        .collect();
    assert!(
        links.is_empty(),
        "an install must write no compatibility link: {links:?}"
    );
}
