//! What:
//!  A stand-in for `cargo` that the tests of the closure check point `MONOCHROMATIC_LINT_CARGO` at.
//! Why:
//!  The linter's own tests run in a container without network,
//! the nightly toolchain or `cargo-dylint`,
//!  so the orchestration is tested against canned answers.
//!  The program is compiled by the tests (`closure_stub_support.rs`) and never part of the linter.
//!  The scenario directory is the directory that holds the program itself,
//! a link per test.
//!  For the subcommands `metadata` and `dylint` and `dylint-version` and `ndk-env` and `sysroot`,
//!  the answer files are named for the subcommand and the part:
//!  `stdout`,
//! `stderr`,
//!  or `status`.
//!  A file whose name also holds a package answers that package,
//!  which the manifest path of the call names,
//!  and a file named for the subcommand alone answers every other package.
//!  `dylint-version` is the name of a `cargo dylint --version` call,
//!  and `sysroot` of a `rustc --print sysroot` call.
//!  Every call appends one line to `calls.log` beside the program it was started through,
//!  so a program linked into a subdirectory of its scenario keeps a record of its own there
//!  (`closure_stub_support.rs`,
//! `calls_beside`).
//!  The same program answers `rustup show active-toolchain` in the controls of the driver check,
//!  and it answers any call the linter starts through `rustup`,
//!  `cargo` or `rustc`,
//!  only when `RUSTUP_AUTO_INSTALL` is `0`:
//!  rustup 1.28.1 and later install the toolchain a directory's file names when that variable is not `0`,
//!  so a probe that could start an install fails this stand-in loudly instead of a control passing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fake-cargo <subcommand> ...: print the scenario's stdout and stderr files and exit with its status file.
//! ```

/// Import the environment,
/// files and process exit.
use std::{
    fs::{
        OpenOptions,
        create_dir_all,
        read_to_string,
        write,
    },
    io::Write,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  The text of a scenario file for a subcommand and package,
///  falling back to the file that is not specific to a package.
/// Why:
///  A scenario that needs different answers per package names them;
/// the rest share one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(directory: Path, subcommand: string, package: string, part: string): string | undefined;
/// ```
fn answer(
    directory: &Path,
    subcommand: &str,
    package: &str,
    part: &str,
) -> Option<String> {
    let specific: PathBuf = directory.join(format!("{subcommand}.{package}.{part}"));
    if let Ok(text) = read_to_string(&specific) {
        return Some(text);
    }
    return read_to_string(directory.join(format!("{subcommand}.{part}"))).ok();
}

/// What:
///  The directory name of the package named by `--manifest-path`.
/// Why:
///  It selects the package-specific scenario files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageName(args: string[]): string;
/// ```
fn package_name(arguments: &[String]) -> String {
    let mut found: String = String::new();
    for (index, argument) in arguments.iter().enumerate() {
        if argument == "--manifest-path"
            && let Some(manifest) = arguments.get(index + 1)
            && let Some(name) = Path::new(manifest).parent().and_then(Path::file_name)
        {
            found = name.to_string_lossy().into_owned();
        }
    }
    return found;
}

/// What:
///  The name this stub logs and answers one call under.
/// Why:
///  Most calls are answered by their first argument,
///  but `cargo dylint --version` and `rustc --print sysroot` are two calls whose first argument alone would
///  name no answer,
///  so each gets the one word its scenario files are named with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subcommandOf(args: string[]): string;
/// ```
fn subcommand_of(arguments: &[String]) -> String {
    let first: Option<&String> = arguments.first();
    let second: Option<&String> = arguments.get(1);
    if let (Some(name), Some(word)) = (first, second)
        && name == "dylint"
        && word == "--version"
    {
        return String::from("dylint-version");
    }
    if let (Some(name), Some(word)) = (first, second)
        && name == "--print"
        && word == "sysroot"
    {
        return String::from("sysroot");
    }
    return match first {
        Some(name) => name.clone(),
        None => String::new(),
    };
}

/// What:
///  Whether this call is one the closure check and the semantic engine start through `rustup`,
///  `cargo` or `rustc`.
/// Why:
///  Every one of those programs must be told not to install a toolchain,
///  so the stand-in refuses such a call that was not told,
///  and a control that loses its line fails loudly instead of answering as a machine where nothing happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProxyCall(subcommand: string): boolean;
/// ```
fn is_proxy_call(subcommand: &str) -> bool {
    return subcommand == "show"
        || subcommand == "sysroot"
        || subcommand == "dylint"
        || subcommand == "dylint-version"
        || subcommand == "metadata"
        || subcommand == "ndk-env";
}

/// Answer one cargo invocation from the scenario directory.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect::<Vec<String>>();
    let program: PathBuf = std::env::current_exe().expect("the program path is known");
    let directory: PathBuf = program
        .parent()
        .expect("the program has a directory")
        .to_path_buf();
    let subcommand: String = subcommand_of(arguments.as_slice());
    let package: String = package_name(arguments.as_slice());
    let mut environment: String = String::new();
    // Only the real run is asked for its whole environment: a probe inherits the test runner's variables (the gate
    // container exports CARGO_NET_OFFLINE for every process), which says nothing about the code under test.
    // Every call the check starts through rustup's proxies is asked for the one variable that keeps rustup from
    // installing a toolchain, so a control can hold each of those processes.
    let observed: &[&str] = if subcommand == "dylint" {
        &[
            "DYLINT_RUSTFLAGS",
            "CARGO_NET_OFFLINE",
            "RUSTUP_AUTO_INSTALL",
            "CARGO_TARGET_DIR",
            "CARGO_BUILD_BUILD_DIR",
            "QMAKE",
            "STUB_MARKER",
            "PATH",
        ]
    } else if subcommand == "build" {
        &[
            "CARGO_NET_OFFLINE",
            "RUSTUP_AUTO_INSTALL",
            "CARGO_TARGET_DIR",
            "CARGO_BUILD_BUILD_DIR",
        ]
    } else if is_proxy_call(subcommand.as_str()) {
        &["RUSTUP_AUTO_INSTALL"]
    } else {
        &[]
    };
    for name in observed {
        if let Ok(value) = std::env::var(name) {
            environment.push_str(format!(" {name}={value}").as_str());
        }
    }
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join("calls.log"))
        .expect("the call log opens");
    writeln!(log, "{subcommand}|{}|{environment}", arguments.join(" "))
        .expect("the call log is written");
    // What: answer a call the check starts through rustup's proxies only when it told `rustup` not to install.
    // Why: rustup 1.28.1 and later install the toolchain the directory's file names in that case
    // (`src/config.rs`,
    // `should_auto_install`),
    // so this stand-in reports the install the probe would have started
    // rather than answering as a machine where one already happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (subcommand === 'show' && (process.env.RUSTUP_AUTO_INSTALL ?? '1') !== '0') {
    //   console.error('stub rustup: the probe would start an install');
    //   process.exit(3);
    // }
    // ```
    if is_proxy_call(subcommand.as_str()) {
        let allowed: bool = match std::env::var("RUSTUP_AUTO_INSTALL") {
            Ok(value) => value != "0",
            Err(_) => true,
        };
        if allowed {
            eprintln!(
                "stub: the stand-in refuses a `{}` call that could start an install, because RUSTUP_AUTO_INSTALL is not 0",
                arguments.join(" ")
            );
            std::process::exit(3);
        }
    }
    if subcommand == "dylint"
        && arguments.iter().any(|argument| argument == "--help")
        && let Ok(driver_text) = read_to_string(directory.join("warm-driver.path"))
    {
        let driver: PathBuf = PathBuf::from(driver_text.trim());
        if let Some(parent) = driver.parent() {
            create_dir_all(parent).expect("the stub driver folder");
            if !driver.exists() {
                std::fs::hard_link(&program, &driver).expect("the stub driver link");
            }
            let version: String = read_to_string(directory.join("warm-driver.version"))
                .unwrap_or_else(|_| String::from("dylint-driver 6.3.0\n"));
            write(parent.join("-V.stdout"), version).expect("the stub driver version");
        }
    }
    let mut default_stdout: String = String::from(if subcommand == "metadata" { "{}" } else { "" });
    let answered_stdout: Option<String> = answer(&directory, &subcommand, &package, "stdout");
    if answered_stdout.is_none() && subcommand == "build" {
        let mut target_directory: Option<String> = None;
        for (index, argument) in arguments.iter().enumerate() {
            if argument == "--target-dir" {
                target_directory = arguments.get(index + 1).cloned();
            }
        }
        if let Some(target_directory) = target_directory {
            let release: PathBuf = PathBuf::from(target_directory).join("release");
            create_dir_all(&release).expect("the stub build release folder");
            let artifact: PathBuf = release.join(format!(
                "{}monochromatic_lint_closure{}",
                std::env::consts::DLL_PREFIX,
                std::env::consts::DLL_SUFFIX
            ));
            write(&artifact, "stub library").expect("the stub library artifact");
            let artifact_text: String = artifact.to_string_lossy().into_owned();
            let escaped: String = artifact_text.replace('\\', "\\\\").replace('"', "\\\"");
            default_stdout = format!(
                "{{\"reason\":\"compiler-artifact\",\"target\":{{\"kind\":[\"cdylib\"]}},\"filenames\":[\"{escaped}\"]}}\n"
            );
        }
    }
    let stdout: String = answered_stdout.unwrap_or(default_stdout);
    let stderr: String = answer(&directory, &subcommand, &package, "stderr").unwrap_or_default();
    let status: i32 = match answer(&directory, &subcommand, &package, "status") {
        Some(text) => text
            .trim()
            .parse::<i32>()
            .expect("the status file holds a number"),
        None => 0,
    };
    print!("{stdout}");
    eprint!("{stderr}");
    std::process::exit(status);
}
