//! What:
//!  One disposable folder per control with its own home,
//!  Cargo home and temporary directory,
//!  plus the explicit environment handed to every real Cargo child.
//! Why:
//!  Cargo must never read the account's own cache or write there,
//!  and no control changes this test process's environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function cargoEnvironment() { const env = { ...process.env }; delete env.CARGO_TARGET_DIR; return env; }
//! ```

/// Import `BTreeMap` for the explicit child environment.
///
/// What:
///     `BTreeMap` owns a sorted string-to-string environment;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the child environment is passed whole and never depends on iteration order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const environment: Record<string, string> = { ... };
/// ```
use std::collections::BTreeMap;

/// Import file system calls for the scratch folders.
///
/// What:
///     `fs::create_dir_all` makes the home,
///     Cargo home and temporary folders;
///     its sibling `fs::write` writes files.
/// Why:
///     Cargo expects its home and temporary folders to exist before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await mkdir(join(root, 'home'), { recursive: true });
/// ```
use std::fs;

/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows a file system path and `PathBuf` owns one;
///     their sibling `String` would lose path joining.
/// Why:
///     the scratch root and generated child paths are joined and compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const home = join(root, 'home');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `TempDir` as the owner that removes the scratch folder when the control ends.
///
/// What:
///     `TempDir` removes its folder on drop;
///     its siblings `NamedTempFile` and `tempfile` create files instead.
/// Why:
///     every control keeps its scratch tree only for its own run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await using scratch = await mkdtemp(...);
/// ```
use tempfile::TempDir;

/// What:
///  `CARGO_PROGRAM_NAME` is the plain Cargo program name every control starts.
/// Why:
///  tests resolve Cargo through the process's search path as the Rust step does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoProgram = 'cargo';
/// ```
pub const CARGO_PROGRAM_NAME: &str = "cargo";

/// What:
///  `CargoScratch` owns one disposable tree and the folders its Cargo children write.
///  `TempDir` owns removal,
///  `PathBuf` owns each path,
///  and `_temp` keeps the owner alive.
/// Why:
///  each control needs a clean Cargo home and temporary folder under the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoScratch = { root: string; home: string; cargoHome: string; temporary: string };
/// ```
pub struct CargoScratch {
    /// The owner that removes the whole scratch tree on drop.
    pub _temp: TempDir,
    /// The canonical scratch root every fixture path is built under.
    pub root: PathBuf,
    /// The disposable `HOME` handed to Cargo children.
    pub home: PathBuf,
    /// The disposable `CARGO_HOME` handed to Cargo children.
    pub cargo_home: PathBuf,
    /// The disposable `TMPDIR` handed to Cargo children.
    pub temporary: PathBuf,
}

/// What:
///  `cargo_scratch` creates one canonical scratch folder with its `home`,
///  `cargo-home` and `tmp` children.
/// Why:
///  every case must isolate Cargo state and stay under the build directory rather than `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoScratch(prefix: string): CargoScratch {
///   const root = await mkdtemp(join(targetTmpDir, prefix));
///   await mkdir(join(root, 'home')); await mkdir(join(root, 'cargo-home')); await mkdir(join(root, 'tmp'));
///   return { root, home: join(root, 'home'), cargoHome: join(root, 'cargo-home'), temporary: join(root, 'tmp') };
/// }
/// ```
pub fn cargo_scratch(prefix: &str) -> CargoScratch {
    // `base` is the build directory CARGO_TARGET_TMPDIR names for this integration test target.
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base.as_path()).expect("integration test scratch base exists");
    // `temp` is the owned folder prefix under the build directory.
    let temp: TempDir = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("integration test scratch folder is made");
    // `root` is the canonical path Cargo reports back in metadata answers.
    let root: PathBuf =
        fs::canonicalize(temp.path()).expect("integration test scratch root canonicalizes");
    // The three child folders are created before any child starts.
    let home: PathBuf = root.join("home");
    let cargo_home: PathBuf = root.join("cargo-home");
    let temporary: PathBuf = root.join("tmp");
    fs::create_dir_all(home.as_path()).expect("scratch home folder exists");
    fs::create_dir_all(cargo_home.as_path()).expect("scratch Cargo home folder exists");
    fs::create_dir_all(temporary.as_path()).expect("scratch temporary folder exists");
    return CargoScratch {
        _temp: temp,
        root,
        home,
        cargo_home,
        temporary,
    };
}

/// What:
///  `cargo_environment` builds the complete environment handed to real Cargo children:
///  PATH,
///  disposable HOME,
///  CARGO_HOME and TMPDIR,
///  offline mode,
///  and RUSTUP_HOME when set.
///  `BTreeMap` owns the map and `String` owns each value.
/// Why:
///  children read no host Cargo cache,
///  target directory override,
///  network or `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoEnvironment(scratch): Record<string, string> {
///   return { PATH: process.env.PATH, HOME: scratch.home, CARGO_HOME: scratch.cargoHome, TMPDIR: scratch.temporary, CARGO_NET_OFFLINE: 'true' };
/// }
/// ```
pub fn cargo_environment(scratch: &CargoScratch) -> BTreeMap<String, String> {
    // `environment` starts empty and receives only the variables Cargo needs.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    // `PATH` finds the cargo and rustc launchers this test process itself was given.
    if let Ok(path_value) = std::env::var("PATH") {
        environment.insert(String::from("PATH"), path_value);
    }
    // `RUSTUP_HOME` is forwarded only when this process has one.
    if let Ok(rustup_value) = std::env::var("RUSTUP_HOME") {
        environment.insert(String::from("RUSTUP_HOME"), rustup_value);
    }
    // The disposable folders keep Cargo state and temporary files inside the scratch tree.
    environment.insert(
        String::from("HOME"),
        scratch.home.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("CARGO_HOME"),
        scratch.cargo_home.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("TMPDIR"),
        scratch.temporary.to_string_lossy().into_owned(),
    );
    // `CARGO_NET_OFFLINE` makes every Cargo child refuse network access even before its flags.
    environment.insert(String::from("CARGO_NET_OFFLINE"), String::from("true"));
    return environment;
}

/// What:
///  `path_as_text` renders one borrowed path as owned UTF-8 text.
/// Why:
///  Cargo arguments and assertions compare the same path spelling as an owned string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathAsText(path: Path): string { return path.toString(); }
/// ```
pub fn path_as_text(path: &Path) -> String {
    // `to_string_lossy` borrows the path's text and `into_owned` copies it into a `String`.
    return path.to_string_lossy().into_owned();
}
