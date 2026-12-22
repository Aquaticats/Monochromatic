//! What:
//!  Materializes the committed layered fixture crate,
//!  lets real Cargo generate its lock,
//!  writes the Rust port's dependency stand-ins and runs real
//!  `cargo check --offline --locked --lib --bins` on that stand-in tree.
//! Why:
//!  the captured layered cases use fake Cargo metadata,
//!  so this control proves the generated manifest,
//!  lock and target stand-ins satisfy a real Cargo check without real sources.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await writeDependencyStubs({ treeRoot, crates: ['fixture/crate'] });
//! // await runCommand({ command: 'cargo', args: ['check', '--offline', '--locked', '--lib', '--bins'], cwd: stub });
//! ```

/// Import the scratch owner and environment builder.
///
/// What:
///     `CargoScratch` owns the disposable tree and `cargo_environment` builds the child environment;
///     their siblings in the probe module write a crate.
/// Why:
///     the layered control needs an isolated Cargo home and temporary directory too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const environment = cargoEnvironment();
/// ```
use super::cargo_scratch::{
    cargo_environment,
    CargoScratch,
    CARGO_PROGRAM_NAME,
};

/// Import file system calls for materializing fixture files and reading stand-ins.
///
/// What:
///     `fs::copy` copies fixture bytes and `fs::read_to_string` reads generated stand-ins;
///     its sibling `fs::write` writes fixture inputs.
/// Why:
///     the committed `.fixture` files must land at the names Cargo reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await copyFile(join(fixture, 'Cargo.toml.fixture'), join(crate, 'Cargo.toml'));
/// ```
use std::fs;

/// Import path types.
///
/// What:
///     `Path` borrows the fixture and tree roots and `PathBuf` owns joined paths;
///     their sibling `String` would lose path joining.
/// Why:
///     fixture files,
///     crate and stand-in folder are joined relative to the scratch root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const crate = join(treeRoot, 'package', 'fixture', 'crate');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared bounded command runner with an explicit environment.
///
/// What:
///     `run_command_in_environment` captures real Cargo's lock and check output under a bound;
///     its sibling `Command::output` has no bound.
/// Why:
///     lock generation and the final check run with the isolated Cargo home and offline mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runCommand({ command: 'cargo', args: ['check', '--offline', '--locked', '--lib', '--bins'], cwd: stub, env: environment });
/// ```
use git_policy_cli_container_tests::source_snapshot_command::run_command_in_environment;

/// Import the ported layered stand-in writer with its environment parameter.
///
/// What:
///     `write_dependency_stubs_with_program_and_environment` asks real Cargo metadata for target paths
///     and writes empty crate roots plus main stand-ins below `image-root`;
///     its sibling `write_dependency_stubs` inherits the process environment.
/// Why:
///     the control must hand it the same isolated Cargo environment as the final check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { writeDependencyStubs } from './native-layered-build.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_layered::write_dependency_stubs_with_program_and_environment;

/// What:
///  `LAYERED_FIXTURE_FILES` maps each committed fixture file to the name Cargo reads.
/// Why:
///  `.fixture` keeps the manifest and sources out of this repository's packages while the test
///  materializes them unchanged in the disposable crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = [['Cargo.toml.fixture', 'Cargo.toml'], ['src/lib.rs.fixture', 'src/lib.rs'], ['src/main.rs.fixture', 'src/main.rs']];
/// ```
const LAYERED_FIXTURE_FILES: &[(&str, &str)] = &[
    ("Cargo.toml.fixture", "Cargo.toml"),
    ("src/lib.rs.fixture", "src/lib.rs"),
    ("src/main.rs.fixture", "src/main.rs"),
];

/// What:
///  `fixture_root` names the committed folder this control's fixture crate lives in.
/// Why:
///  Cargo runs tests from another directory,
///  so the fixture path is crate-relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, '..', 'fixtures', 'assert-fresh-source-and-layered-builds')
/// ```
fn fixture_root() -> PathBuf {
    // `path` joins the crate manifest directory with the fixture folder name.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("assert-fresh-source-and-layered-builds");
    return path;
}

/// What:
///  `materialize_layered_crate` copies the fixture's manifest and library and binary sources
///  into `tree_root/package/fixture/crate`.
/// Why:
///  real Cargo metadata must be asked about a real crate manifest before stand-ins can be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materialize() { for (const [from, to] of files) await copyFile(join(fixture, from), join(crate, to)); }
/// ```
fn materialize_layered_crate(tree_root: &Path) {
    // `fixture_directory` is the committed fixture crate folder.
    let fixture_directory: PathBuf = fixture_root().join("layered-crate");
    // `crate_directory` is the disposable crate below the tree's package folder.
    let crate_directory: PathBuf = tree_root.join("package/fixture/crate");
    for (source_name, target_name) in LAYERED_FIXTURE_FILES {
        // `source_path` and `target_path` are one fixture file and its materialized path.
        let source_path: PathBuf = fixture_directory.join(source_name);
        let target_path: PathBuf = crate_directory.join(target_name);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).expect("layered fixture parent folder exists");
        }
        fs::copy(source_path.as_path(), target_path.as_path())
            .expect("layered fixture file is copied");
    }
}

/// What:
///  `assert_layered_stubs_pass_real_cargo_check` generates a lock,
///  writes the dependency-layer stand-ins from real Cargo metadata and runs real Cargo check on them.
/// Why:
///  proves the generated stub tree is a valid locked library and binary build without real sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'cargo', args: ['generate-lockfile', '--offline'], cwd: crate, env: environment });
/// await writeDependencyStubs({ treeRoot, crates: ['fixture/crate'] });
/// await runCommand({ command: 'cargo', args: ['check', '--offline', '--locked', '--lib', '--bins'], cwd: stub, env: environment });
/// ```
pub fn assert_layered_stubs_pass_real_cargo_check(scratch: &CargoScratch) {
    // `environment` isolates Cargo home, home and temporary folder.
    let environment = cargo_environment(scratch);
    // `tree_root` holds the real fixture crate and receives the image-root stand-in tree.
    let tree_root: PathBuf = scratch.root.join("layered-tree");
    // `crate_directory` is the materialized real crate.
    let crate_directory: PathBuf = tree_root.join("package/fixture/crate");
    materialize_layered_crate(tree_root.as_path());
    // `lock_arguments` asks real Cargo to write the lock offline.
    let lock_arguments: [String; 2] =
        [String::from("generate-lockfile"), String::from("--offline")];
    let _lock = run_command_in_environment(
        Path::new(CARGO_PROGRAM_NAME),
        CARGO_PROGRAM_NAME,
        lock_arguments.as_slice(),
        crate_directory.as_path(),
        Some(&environment),
    )
    .expect("layered fixture lock is generated offline");
    // `crates` names the one crate whose stand-ins are written.
    let crates: [String; 1] = [String::from("fixture/crate")];
    write_dependency_stubs_with_program_and_environment(
        tree_root.as_path(),
        crates.as_slice(),
        tree_root.as_path(),
        Path::new(CARGO_PROGRAM_NAME),
        Some(&environment),
    )
    .expect("dependency stand-ins are written from real Cargo metadata");
    // `stub_directory` is where the dependency layer placed the copied manifest and stand-ins.
    let stub_directory: PathBuf = tree_root.join("image-root/package/fixture/crate");
    // The library target is an empty crate root and the binary target has an empty main.
    let library_stub: String = fs::read_to_string(stub_directory.join("src/lib.rs"))
        .expect("stand-in library source is readable");
    let binary_stub: String = fs::read_to_string(stub_directory.join("src/main.rs"))
        .expect("stand-in binary source is readable");
    assert_eq!(library_stub, "");
    assert_eq!(binary_stub, "fn main() {}\n");
    // `check_arguments` compiles both stand-in targets with the copied locked manifest.
    let check_arguments: [String; 5] = [
        String::from("check"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--lib"),
        String::from("--bins"),
    ];
    let _checked = run_command_in_environment(
        Path::new(CARGO_PROGRAM_NAME),
        CARGO_PROGRAM_NAME,
        check_arguments.as_slice(),
        stub_directory.as_path(),
        Some(&environment),
    )
    .expect("real cargo check accepts the generated stand-in tree");
    // Planted defect proof: removing the library stand-in must make the same real check fail,
    // so the green check above is not a command that can never return an error.
    fs::remove_file(stub_directory.join("src/lib.rs"))
        .expect("stand-in library source is removed for the negative control");
    let refused = run_command_in_environment(
        Path::new(CARGO_PROGRAM_NAME),
        CARGO_PROGRAM_NAME,
        check_arguments.as_slice(),
        stub_directory.as_path(),
        Some(&environment),
    );
    assert!(
        refused.is_err(),
        "real cargo check must refuse the stand-in tree once its library stand-in is removed"
    );
}
