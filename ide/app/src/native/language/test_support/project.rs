//! The disposable project a test opens,
//!  the directories beside it,
//!  and the scripted server its language definition names.

/// Name of the scripted server definition,
///  which the definition written here refers to.
use super::SERVER;
/// Fixture files,
///  and the paths the definition and the server addresses are built from.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  A disposable project:
///  the directory guard,
///  the canonical root,
///  and a scratch directory beside the project for outside-project files.
/// Why:
///  Dropping the guard removes everything;
///  servers report canonical paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Project = { guard: TempDir; root: string; outside: string };
/// ```
pub(in crate::native::language) struct Project {
    /// Removes the directory when dropped.
    _guard: tempfile::TempDir,
    /// Canonical project root.
    pub(in crate::native::language) root: PathBuf,
    /// Canonical directory beside the project,
    ///  outside it.
    pub(in crate::native::language) outside: PathBuf,
}

/// Create a disposable project with `files` (relative path and text) and an outside directory.
pub(in crate::native::language) fn project(files: &[(&str, &str)]) -> Project {
    // The project lives in memory when `/dev/shm` exists (see `memory_project`): on btrfs, the first
    // read of a fresh file and the creation of files wait for filesystem transactions, which took
    // longer than the waits of these tests while the machine flushed.
    let guard = crate::native::find_tests::memory_project("ide-native-language-");
    let base = guard.path().canonicalize().expect("canonical base");
    let root = base.join("project");
    let outside = base.join("outside");
    fs::create_dir(&root).expect("project directory");
    fs::create_dir(&outside).expect("outside directory");
    for (relative, text) in files {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("fixture directories");
        fs::write(&path, text).expect("fixture file");
    }
    return Project {
        _guard: guard,
        root,
        outside,
    };
}

/// The `file` address of a canonical path,
///  as a server names it.
pub(in crate::native::language) fn address(path: &Path) -> String {
    return format!("file://{}", path.display());
}

/// A JSON location for the scripted server:
///  an address and a zero-based line and column range.
pub(in crate::native::language) fn location(
    uri: &str,
    line: u32,
    start: u32,
    end: u32,
) -> String {
    return format!(
        r#"{{"uri":"{uri}","range":{{"start":{{"line":{line},"character":{start}}},"end":{{"line":{line},"character":{end}}}}}}}"#
    );
}

/// What:
///  The built scripted server program the native window tests start.
/// Why:
///  Cargo puts the program in the package's profile folder.
///  The test binary stands under that folder in `deps`,
///  or below `build/<package>/<hash>/out` when Cargo's build folder has its own layout,
///  and with a separate `CARGO_BUILD_BUILD_DIR` it stands outside that folder altogether.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptedServerProgram(testBinary: string): string | undefined
/// ```
fn scripted_server_program(test_binary: &Path) -> Option<PathBuf> {
    let built = option_env!("CARGO_BIN_EXE_ide-scripted-lsp").map(PathBuf::from);
    if let Some(path) = built
        && path.is_file()
    {
        return Some(path);
    }
    // What: `ancestors()` yields the path itself, then each folder above it;
    //       `find` stops at the first that holds the server.
    // Why: A build whose test binary lies below the package's target folder holds the server in an ancestor.
    if let Some(above) = test_binary
        .ancestors()
        .skip(1)
        .map(|folder| return folder.join("ide-scripted-lsp"))
        .find(|candidate| return candidate.is_file())
    {
        return Some(above);
    }
    // What: `profile` is the folder of the test binary's build profile.
    // Why: With a separate build folder the test binary stands outside the package's target folder,
    //      while the server still stands in the package's target profile folder.
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let package_profile = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(profile)
        .join("ide-scripted-lsp");
    if package_profile.is_file() {
        return Some(package_profile);
    }
    return None;
}

/// What:
///  Language definitions for the scripted server with extra `IDE_SCRIPTED_*` variables.
///       `command` replaces the server program,
///  for the missing-program case.
/// Why:
///  Each test names exactly the answers it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function definitions(variables: [string, string][], command?: string): string
/// ```
pub(in crate::native::language) fn definitions(
    variables: &[(&str, &str)],
    command: Option<&str>,
) -> String {
    let test_binary = std::env::current_exe().expect("test executable");
    let program = scripted_server_program(&test_binary)
        .unwrap_or_else(|| return PathBuf::from("ide-scripted-lsp"));
    assert!(
        command.is_some() || program.is_file(),
        "build ide-scripted-lsp before the native tests: no profile folder or folder above {} holds it",
        test_binary.display()
    );
    let program_text = program.display().to_string();
    let chosen = command.unwrap_or(&program_text);
    // What: `Vec<String>` is a growable list of owned strings (sibling: a fixed array `[String; N]`);
    //       `iter().any(...)` asks whether one pair names `PUSH`; `*name` reads the borrowed name.
    // Why: The server pushes a diagnostic on every publish unless told not to. Tests that do not
    //      ask for it turn it off, and a test that names `PUSH` decides alone: an inline TOML
    //      table refuses the same key twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: string[] = variables.some(([name]) => name === 'PUSH') ? [] : ["IDE_SCRIPTED_PUSH = '0'"];
    // ```
    let mut entries: Vec<String> = Vec::new();
    let mut names_push = false;
    for (name, _value) in variables {
        if *name == "PUSH" {
            names_push = true;
            break;
        }
    }
    if !names_push {
        entries.push(String::from("IDE_SCRIPTED_PUSH = '0'"));
    }
    for (name, value) in variables {
        entries.push(format!("IDE_SCRIPTED_{name} = '{value}'"));
    }
    let environment = entries.join(", ");
    return format!(
        r#"
[language-server.{SERVER}]
command = '{chosen}'
timeout = 5
environment = {{ {environment} }}

[[language]]
name = "scripted"
scope = "source.scripted"
file-types = ["scripted"]
roots = []
language-servers = ["{SERVER}"]
"#
    );
}
