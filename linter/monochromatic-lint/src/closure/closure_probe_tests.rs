//! What:
//!  Controls of the machine prerequisite checks.
//! Why:
//!  A missing prerequisite must skip with an explanation,
//! a present one must pass,
//! and no check may run anything the manifest chose.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a missing program skips', () => expect(prepare([executables(['x'])], dir, cargo, search)).toEqual(skipped(...)));
//! ```

use super::{
    PackageSetup,
    Readiness,
    check_executables,
    find_executable,
    prepare,
    qmake_setup,
    rust_target_setup,
};
use crate::{
    closure::closure_manifest::Prerequisite,
    closure::closure_stub_support::scenario,
    test_fs::Fixture,
};
use std::{
    ffi::OsString,
    path::{
        Path,
        PathBuf,
    },
};

/// Write an empty file,
/// executable on Unix.
fn write_program(
    directory: &Path,
    name: &str,
    executable: bool,
) -> PathBuf {
    std::fs::create_dir_all(directory).expect("directory");
    let path: PathBuf = directory.join(name);
    std::fs::write(&path, "").expect("program file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode: u32 = if executable { 0o755 } else { 0o644 };
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("mode");
    }
    #[cfg(not(unix))]
    let _unused: bool = executable;
    return path;
}

/// A search list of the given directories.
fn search_of(directories: &[&Path]) -> OsString {
    return std::env::join_paths(directories).expect("joinable directories");
}

/// A program in a directory with a space is found;
/// a name that exists only as a directory is not.
#[test]
fn finds_a_program_in_a_directory_with_a_space() {
    let fixture: Fixture = Fixture::new();
    let bin: PathBuf = fixture.path.join("my tools");
    let program: PathBuf = write_program(&bin, "zig", true);
    std::fs::create_dir(bin.join("folder")).expect("folder");
    assert_eq!(find_executable("zig", &search_of(&[&bin])), Some(program));
    assert_eq!(find_executable("folder", &search_of(&[&bin])), None);
    assert_eq!(find_executable("absent", &search_of(&[&bin])), None);
}

/// A file without the execute bit is not a program (Unix).
#[cfg(unix)]
#[test]
fn a_file_without_the_execute_bit_is_not_found() {
    let fixture: Fixture = Fixture::new();
    write_program(&fixture.path, "plain", false);
    assert_eq!(find_executable("plain", &search_of(&[&fixture.path])), None);
}

/// The first directory of the search list wins.
#[test]
fn the_first_directory_wins() {
    let fixture: Fixture = Fixture::new();
    let first: PathBuf = fixture.path.join("first");
    let second: PathBuf = fixture.path.join("second");
    let expected: PathBuf = write_program(&first, "tool", true);
    write_program(&second, "tool", true);
    assert_eq!(
        find_executable("tool", &search_of(&[&first, &second])),
        Some(expected)
    );
}

/// An empty search list finds nothing.
#[test]
fn an_empty_search_finds_nothing() {
    assert_eq!(find_executable("tool", &OsString::new()), None);
}

/// Missing programs are named in the reason.
#[test]
fn check_executables_names_the_first_missing_program() {
    let fixture: Fixture = Fixture::new();
    write_program(&fixture.path, "present", true);
    let names: Vec<String> = vec![String::from("present"), String::from("absent-tool")];
    let reason: String =
        check_executables(names.as_slice(), &search_of(&[&fixture.path])).expect("a skip");
    assert!(reason.contains("absent-tool"), "{reason}");
    assert_eq!(
        check_executables(&names[..1], &search_of(&[&fixture.path])),
        None
    );
}

/// `qmake6` is preferred over `qmake`,
/// and an existing `QMAKE` file is kept.
#[test]
fn qmake_prefers_qmake6_and_keeps_an_existing_variable() {
    let fixture: Fixture = Fixture::new();
    let six: PathBuf = write_program(&fixture.path, "qmake6", true);
    write_program(&fixture.path, "qmake", true);
    let search: OsString = search_of(&[&fixture.path]);
    assert_eq!(
        qmake_setup(&search, None),
        Ok(vec![(
            String::from("QMAKE"),
            six.to_string_lossy().into_owned()
        )])
    );
    let owned: PathBuf = write_program(&fixture.path.join("owned"), "qmake-custom", true);
    assert_eq!(
        qmake_setup(&search, Some(owned.into_os_string())),
        Ok(Vec::new())
    );
    assert!(qmake_setup(&search, Some(OsString::from("/nonexistent/qmake"))).is_ok());
}

/// Without any qmake the package is skipped with a reason.
#[test]
fn qmake_without_a_program_is_skipped() {
    let fixture: Fixture = Fixture::new();
    assert!(qmake_setup(&search_of(&[&fixture.path]), None).is_err());
}

/// A module that no machine has is a skip,
/// whether pkg-config is installed (it fails) or not (it does not run).
#[test]
fn a_missing_system_library_skips() {
    let fixture: Fixture = Fixture::new();
    let prerequisites: Vec<Prerequisite> = vec![Prerequisite::PkgConfig(vec![String::from(
        "monochromatic-lint-no-such-module-0",
    )])];
    let readiness: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        Path::new("cargo"),
        &OsString::new(),
    );
    match readiness {
        Readiness::Skipped(reason) => assert!(
            reason.contains("monochromatic-lint-no-such-module-0"),
            "{reason}"
        ),
        Readiness::Ready(_) => panic!("a module that does not exist was accepted"),
    }
}

/// No prerequisite is ready with an empty setup.
#[test]
fn no_prerequisites_is_ready_and_empty() {
    let fixture: Fixture = Fixture::new();
    assert_eq!(
        prepare(&[], &fixture.path, Path::new("cargo"), &OsString::new()),
        Readiness::Ready(PackageSetup::default())
    );
}

/// The first missing prerequisite decides,
/// and the programs of earlier ones do not mask it.
#[test]
fn the_first_missing_prerequisite_decides_the_skip() {
    let fixture: Fixture = Fixture::new();
    write_program(&fixture.path, "present", true);
    let prerequisites: Vec<Prerequisite> = vec![
        Prerequisite::Executables(vec![String::from("present")]),
        Prerequisite::Executables(vec![String::from("gone-one")]),
        Prerequisite::Executables(vec![String::from("gone-two")]),
    ];
    let readiness: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        Path::new("cargo"),
        &search_of(&[&fixture.path]),
    );
    match readiness {
        Readiness::Skipped(reason) => {
            assert!(
                reason.contains("gone-one") && !reason.contains("gone-two"),
                "{reason}"
            );
        }
        Readiness::Ready(_) => panic!("missing programs were accepted"),
    }
}

/// Qmake and executables together produce the variable once everything is present.
#[test]
fn a_ready_package_carries_the_qmake_variable() {
    let fixture: Fixture = Fixture::new();
    let qmake: PathBuf = write_program(&fixture.path, "qmake6", true);
    write_program(&fixture.path, "cmake", true);
    let prerequisites: Vec<Prerequisite> = vec![
        Prerequisite::Executables(vec![String::from("cmake")]),
        Prerequisite::Qmake,
    ];
    let readiness: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        Path::new("cargo"),
        &search_of(&[&fixture.path]),
    );
    // A QMAKE the test environment already owns would be kept instead, which is the same outcome for the package.
    match readiness {
        Readiness::Ready(setup) => {
            let owned: bool = std::env::var_os("QMAKE").is_some_and(file_exists);
            assert!(
                owned
                    || setup.environment
                        == vec![(String::from("QMAKE"), qmake.to_string_lossy().into_owned())],
                "{setup:?}"
            );
        }
        Readiness::Skipped(reason) => panic!("{reason}"),
    }
}

/// Whether a path variable names an existing file.
fn file_exists(value: OsString) -> bool {
    return Path::new(&value).is_file();
}

/// A Rust target passes when its standard library directory and its C compiler exist,
///  carrying the target argument and telling rustup not to install.
#[test]
fn a_rust_target_is_ready_when_its_standard_library_and_c_compiler_exist() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    let library: PathBuf = sysroot
        .join("lib")
        .join("rustlib")
        .join("x86_64-pc-windows-gnu")
        .join("lib");
    std::fs::create_dir_all(&library).expect("target library directory");
    let answer: String = format!("{}\n", sysroot.display());
    let stub = scenario(&[("sysroot.stdout", answer.as_str())]);
    let tools: PathBuf = fixture.path.join("tools");
    write_program(&tools, "x86_64-w64-mingw32-gcc", true);
    let setup: PackageSetup =
        rust_target_setup("x86_64-pc-windows-gnu", &stub.cargo, &search_of(&[&tools]))
            .expect("prepared");
    assert_eq!(
        setup.arguments,
        vec![
            String::from("--target"),
            String::from("x86_64-pc-windows-gnu")
        ]
    );
    assert!(setup.environment.is_empty());
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].starts_with("sysroot|--print sysroot|"),
        "{calls:?}"
    );
    assert!(
        calls[0].ends_with(" RUSTUP_AUTO_INSTALL=0"),
        "the probe tells rustup not to install a target: {}",
        calls[0]
    );
}

/// Zig on PATH is accepted as the Windows GNU target's C compiler.
#[test]
fn zig_is_accepted_as_the_windows_target_c_compiler() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    std::fs::create_dir_all(
        sysroot
            .join("lib")
            .join("rustlib")
            .join("x86_64-pc-windows-gnu")
            .join("lib"),
    )
    .expect("target library directory");
    let answer: String = format!("{}\n", sysroot.display());
    let stub = scenario(&[("sysroot.stdout", answer.as_str())]);
    let tools: PathBuf = fixture.path.join("tools");
    write_program(&tools, "zig", true);
    rust_target_setup("x86_64-pc-windows-gnu", &stub.cargo, &search_of(&[&tools]))
        .expect("prepared");
}

/// A missing target names the target and the command that adds it,
///  and a missing C compiler names the compiler and how to install it.
#[test]
fn a_missing_target_or_c_compiler_is_skipped_with_its_remedy() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    std::fs::create_dir_all(sysroot.join("lib").join("rustlib"))
        .expect("sysroot rustlib directory");
    let answer: String = format!("{}\n", sysroot.display());
    let stub = scenario(&[("sysroot.stdout", answer.as_str())]);
    let tools: PathBuf = fixture.path.join("tools");
    write_program(&tools, "x86_64-w64-mingw32-gcc", true);
    let missing_target =
        rust_target_setup("x86_64-pc-windows-gnu", &stub.cargo, &search_of(&[&tools]))
            .expect_err("target missing");
    assert!(
        missing_target.contains("x86_64-pc-windows-gnu"),
        "{missing_target}"
    );
    assert!(
        missing_target.contains("rustup target add"),
        "{missing_target}"
    );
    std::fs::create_dir_all(
        sysroot
            .join("lib")
            .join("rustlib")
            .join("x86_64-pc-windows-gnu")
            .join("lib"),
    )
    .expect("target library directory");
    let empty: PathBuf = fixture.path.join("empty tools");
    std::fs::create_dir_all(&empty).expect("empty tools directory");
    let missing_compiler =
        rust_target_setup("x86_64-pc-windows-gnu", &stub.cargo, &search_of(&[&empty]))
            .expect_err("compiler missing");
    assert!(
        missing_compiler.contains("x86_64-w64-mingw32-gcc"),
        "{missing_compiler}"
    );
    assert!(
        missing_compiler.contains("mingw-w64-gcc"),
        "{missing_compiler}"
    );
    assert!(
        missing_compiler.contains("chromapm.install"),
        "{missing_compiler}"
    );
}

/// A missing compiler program is skipped with the install command.
#[test]
fn a_missing_rust_compiler_skips_a_rust_target() {
    let reason: String = rust_target_setup(
        "x86_64-pc-windows-gnu",
        Path::new("/nonexistent/monochromatic-lint/cargo"),
        &OsString::new(),
    )
    .expect_err("compiler missing");
    assert!(reason.contains("chromapm.install"), "{reason}");
}

/// The Rust target prerequisite is checked through `prepare` and contributes the target argument.
#[test]
fn prepare_checks_a_rust_target_prerequisite() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    std::fs::create_dir_all(
        sysroot
            .join("lib")
            .join("rustlib")
            .join("x86_64-pc-windows-gnu")
            .join("lib"),
    )
    .expect("target library directory");
    let answer: String = format!("{}\n", sysroot.display());
    let stub = scenario(&[("sysroot.stdout", answer.as_str())]);
    let tools: PathBuf = fixture.path.join("tools");
    write_program(&tools, "x86_64-w64-mingw32-gcc", true);
    let prerequisites: Vec<Prerequisite> = vec![Prerequisite::RustTarget(String::from(
        "x86_64-pc-windows-gnu",
    ))];
    let readiness: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        &stub.cargo,
        &search_of(&[&tools]),
    );
    match readiness {
        Readiness::Ready(setup) => assert_eq!(
            setup.arguments,
            vec![
                String::from("--target"),
                String::from("x86_64-pc-windows-gnu")
            ]
        ),
        Readiness::Skipped(reason) => panic!("{reason}"),
    }
}

/// The libghostty offline inputs decide readiness through `prepare`:
/// absent they skip the package and name the fetch task,
/// complete they add the two variables the crate reads.
#[test]
fn the_libghostty_offline_inputs_decide_readiness() {
    let fixture: Fixture = Fixture::new();
    let prerequisites: Vec<Prerequisite> = vec![Prerequisite::LibghosttyOfflineInputs];
    let absent: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        Path::new("cargo"),
        &search_of(&[&fixture.path]),
    );
    match absent {
        Readiness::Skipped(reason) => {
            assert!(reason.contains("fetch.ghostty-offline-inputs"), "{reason}")
        }
        Readiness::Ready(_) => panic!("absent inputs were accepted"),
    }
    let root: PathBuf = fixture.path.join("target").join("ghostty-offline");
    std::fs::create_dir_all(root.join("source")).expect("source directory");
    std::fs::write(root.join("source").join("build.zig"), "").expect("build.zig");
    std::fs::create_dir_all(root.join("packages")).expect("packages directory");
    std::fs::write(root.join("ready"), "").expect("ready marker");
    let present: Readiness = prepare(
        prerequisites.as_slice(),
        &fixture.path,
        Path::new("cargo"),
        &search_of(&[&fixture.path]),
    );
    match present {
        Readiness::Ready(setup) => {
            let names: Vec<&str> = setup
                .environment
                .iter()
                .map(|(name, _)| return name.as_str())
                .collect();
            assert_eq!(names, vec!["GHOSTTY_SOURCE_DIR", "GHOSTTY_ZIG_SYSTEM_DIR"]);
        }
        Readiness::Skipped(reason) => panic!("{reason}"),
    }
}
