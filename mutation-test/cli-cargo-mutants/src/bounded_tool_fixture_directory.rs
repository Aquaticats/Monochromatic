//! What:
//!  The disposable directory layout and environment of one fixture program run.
//!  It holds the fixture directory,
//!  its working directory and the environment the program receives.
//! Why:
//!  The TypeScript `createFakePodman` fixture gives a program a clean working directory,
//!  a fixture directory for recorded calls and images,
//!  and a private home and program path.
//!  The Rust port keeps that layout and creates it under the package build directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fake = await createFakePodman();
//! ```

/// Import ordered environment entries.
use std::collections::BTreeMap;
/// Import filesystem and path types for the fixture folders.
use std::fs;
/// Import borrowed and owned path types for the fixture folders.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder that removes the tree on drop.
use tempfile::TempDir;

/// What:
///  One fixture's directories and complete environment.
///  `_owner` owns the disposable directory while it lives (sibling `None` for a directory a caller owns).
/// Why:
///  Tests read recorded calls from the fixture directory,
///  evidence from the working directory,
///  and the program sees only the fixture environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FakePodman = { directory: string; workingDirectory: string; environment: Record<string,string> };
/// ```
pub struct BoundedToolFixture {
    /// Fixture directory that holds recorded calls and copied containerfiles.
    pub directory: PathBuf,
    /// Clean working directory the program runs in.
    pub working_directory: PathBuf,
    /// Complete environment handed to the program.
    pub environment: BTreeMap<String, String>,
    /// Disposable directory owner when this fixture created its directory.
    _owner: Option<TempDir>,
}

/// What:
///  Builds the directory layout and environment for one fixture path.
/// Why:
///  Both a new disposable fixture and an owner process handed an existing path
///  see the same folders and environment names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: `${programs}:${process.env.PATH ?? ''}`, FAKE_DIR: directory, CARGO_HOME: cargoHome, HOME: directory };
/// ```
impl BoundedToolFixture {
    /// What:
    ///  Prepares an existing fixture directory with the work,
    ///  cargo and stand-in program folders.
    /// Why:
    ///  A caller that owns the directory keeps its cleanup while another process runs a fixture program in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mkdir(join(directory, 'work')); mkdir(join(directory, 'cargo', 'bin')); mkdir(join(directory, 'path'));
    /// ```
    pub fn from_directory(directory: PathBuf) -> std::io::Result<Self> {
        let working_directory: PathBuf = directory.join("work");
        let cargo_home: PathBuf = directory.join("cargo");
        let programs: PathBuf = directory.join("path");
        fs::create_dir_all(cargo_home.join("bin"))?;
        fs::create_dir_all(&working_directory)?;
        fs::create_dir_all(&programs)?;
        let inherited_path: String = std::env::var("PATH").unwrap_or_default();
        let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
        let _inserted_path: Option<String> = environment.insert(
            String::from("PATH"),
            format!("{}:{inherited_path}", programs.display()),
        );
        let _inserted_fixture: Option<String> = environment.insert(
            String::from("FAKE_DIR"),
            directory.to_string_lossy().into_owned(),
        );
        let _inserted_cargo: Option<String> = environment.insert(
            String::from("CARGO_HOME"),
            cargo_home.to_string_lossy().into_owned(),
        );
        let _inserted_home: Option<String> = environment.insert(
            String::from("HOME"),
            directory.to_string_lossy().into_owned(),
        );
        return Ok(Self {
            directory,
            working_directory,
            environment,
            _owner: None,
        });
    }

    /// What:
    ///  Creates a fresh disposable fixture under the package build directory.
    /// Why:
    ///  Tests never use the system temporary directory,
    ///  whose backing device is unknown,
    ///  and drop removes everything the fixture made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await mkdtemp(join(homedir(), 'temp', 'agent', 'cargo-mutants-podman-'));
    /// ```
    pub fn create() -> std::io::Result<Self> {
        let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-fixtures");
        fs::create_dir_all(base.as_path())?;
        let owner: TempDir = tempfile::Builder::new()
            .prefix("bounded-tool-fixture-")
            .tempdir_in(base.as_path())?;
        let mut fixture: Self = Self::from_directory(owner.path().to_path_buf())?;
        fixture._owner = Some(owner);
        return Ok(fixture);
    }
}
