//! What:
//!  Controls of the compiler query the semantic engine makes before it reads a project.
//! Why:
//!  The query starts a program through rustup's proxy,
//!  so whether the engine can install a toolchain is decided by the one variable that reaches that child,
//!  and a stand-in compiler is the only way to read it without starting a real rustup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the query tells rustup not to install', () => {
//!   discoverToolchainWith(stub, project);
//!   expect(stub.calls()).toEqual(['sysroot|--print sysroot| RUSTUP_AUTO_INSTALL=0']);
//! });
//! ```

/// Import the discovery that names the compiler program.
use super::discover_toolchain_with;
/// Import the stand-in compiler and its call log.
use crate::closure::closure_stub_support::{
    Scenario,
    scenario,
};
/// Import the disposable project directory.
use crate::test_fs::Fixture;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A project folder whose compiler reports a sysroot that holds the standard-library source.
/// Why:
///  Discovery refuses a sysroot without `core/src/lib.rs`,
///  so the control must provide the one file the engine then reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectWithLibrarySource(): [Fixture, Path];
/// ```
fn project_with_library_source() -> (Fixture, PathBuf) {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    let library: PathBuf = sysroot.join("lib/rustlib/src/rust/library");
    let core: PathBuf = library.join("core/src/lib.rs");
    std::fs::create_dir_all(core.parent().expect("the core source has a folder"))
        .expect("library source folders");
    std::fs::write(&core, "").expect("the core source file");
    return (fixture, sysroot);
}

/// The compiler query tells `rustup` not to install a toolchain.
/// Without that line the stand-in refuses the call,
/// because a proxy that is not told installs the toolchain the directory's file names,
/// and a lint of a project whose toolchain file names an absent toolchain would download it.
#[test]
fn the_semantic_engine_tells_rustup_not_to_install() {
    let (fixture, sysroot) = project_with_library_source();
    let stub: Scenario = scenario(&[(
        "sysroot.stdout",
        format!("{}\n", sysroot.display()).as_str(),
    )]);
    let toolchain = discover_toolchain_with(&stub.cargo, &fixture.path).expect("the toolchain");
    assert!(
        toolchain
            .library
            .as_str()
            .ends_with("lib/rustlib/src/rust/library"),
        "{}",
        toolchain.library.as_str()
    );
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0], "sysroot|--print sysroot| RUSTUP_AUTO_INSTALL=0");
}

/// A compiler that fails keeps its own words in the error,
/// and a stand-in that was not told not to install is refused rather than answered.
#[test]
fn a_compiler_that_fails_says_so_with_its_own_words() {
    let (fixture, _sysroot) = project_with_library_source();
    let stub: Scenario = scenario(&[
        ("sysroot.status", "1"),
        ("sysroot.stderr", "error: the sysroot cannot be read\n"),
    ]);
    // What: the result of the failed query, read as an error with its words.
    // Why: `expect_err` would need the success value to be printable, and the toolchain type carries no such form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = tryDiscover(); // throws
    // ```
    let error = match discover_toolchain_with(&stub.cargo, &fixture.path) {
        Ok(_) => panic!("a failing compiler must be an error"),
        Err(failure) => failure,
    };
    assert!(
        error.message.contains("the sysroot cannot be read"),
        "{}",
        error.message
    );
    let unstartable = match discover_toolchain_with(Path::new("/nonexistent/rustc"), &fixture.path)
    {
        Ok(_) => panic!("a compiler that is not there must be an error"),
        Err(failure) => failure,
    };
    assert!(
        unstartable.message.contains("Cannot run"),
        "{}",
        unstartable.message
    );
}
