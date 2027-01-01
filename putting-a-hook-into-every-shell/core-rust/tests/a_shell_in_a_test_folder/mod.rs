//! What:
//! A folder of one test,
//! a fake tool on its search path,
//! and the real shells started in it.
//! Why:
//! Every test runs a real shell with a start file of its own,
//! and no start file of this computer is touched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aShellInATestFolder.ts: fixture, fakeProgram, pwshProgram, runShell.
//! ```

/// What:
/// The standard library's files.
/// Why:
/// The fake program and its folder are written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, chmodSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The `Deref` trait.
/// Why:
/// A test uses its folder as a plain path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class can act as a string through `toString`.
/// ```
use std::ops::Deref;

/// What:
/// The path types.
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// The folder and the fake program are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Who may start a file on Unix.
/// Why:
/// A fake program and PowerShell have to be startable on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The processes that run the real shells.
/// `Command` prepares a program and its streams,
/// and `Stdio` says where one stream comes from.
/// Why:
/// Every test asks a real shell what it loaded from its start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// The builder and the auto-deleting folder of the `tempfile` crate.
/// Why:
/// The repository already uses `tempfile` for test folders that work on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
/// One folder of a test.
/// Why:
/// The folder is deleted when this value is dropped at the end of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestFolder { readonly path: string; [Symbol.dispose](): void; }
/// ```
pub struct TestFolder {
    /// What:
    /// The folder that deletes itself when this value is dropped.
    /// Why:
    /// A failed test leaves no folder behind.
    folder: TempDir,
}

/// What:
/// Lets a test use this value as a borrowed path.
/// Why:
/// The functions under test take a plain `&Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: pass the folder's path string where a string is expected.
/// ```
impl Deref for TestFolder {
    /// What:
    /// The borrowed path type that dereferencing gives.
    /// Why:
    /// Every function under test takes a path.
    type Target = Path;

    /// What:
    /// Borrows the path of the folder.
    /// Why:
    /// The caller only looks at it,
    /// so it needs no copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.folderPath; }
    /// ```
    fn deref(&self) -> &Path {
        return self.folder.path();
    }
}

/// What:
/// Makes a folder for one test under the package's build output.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp`,
/// and the folder is removed when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(name: string): TestFolder
/// ```
pub fn fixture(name: &str) -> TestFolder {
    // What:
    // `env!` reads the package folder while the test is built.
    // Why:
    // The folder lives in the package's own build output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(packageDir, 'target', 'test-fixtures');
    // ```
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(&root).expect("makes the fixture root");
    // What:
    // `tempdir_in` makes a fresh folder inside the root and deletes it on drop.
    // Why:
    // Two tests of one run never share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempSync(join(root, name + '-'));
    // ```
    let folder: TempDir = Builder::new()
        .prefix(name)
        .tempdir_in(&root)
        .expect("makes a folder for this test");
    return TestFolder {
        folder,
    };
}

/// What:
/// Writes the fake program that prints a hook for the shell it is asked for.
/// Why:
/// The written line runs it only when the program is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeProgram(home: string): string {
///   writeFileSync(join(home, 'bin', 'sample-tool'), '#!/bin/sh ...');
///   return join(home, 'bin');
/// }
/// ```
pub fn fake_program(home: &Path) -> PathBuf {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    // What:
    // Windows finds a program by a `PATHEXT` ending,
    // and a batch file is started there.
    // Why:
    // PowerShell starts `.cmd` files on Windows,
    // while Unix starts a file with the shell's first line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = process.platform === 'win32' ? 'sample-tool.cmd' : 'sample-tool';
    // ```
    let name: &str = if cfg!(windows) {
        "sample-tool.cmd"
    } else {
        "sample-tool"
    };
    let program: PathBuf = bin.join(name);
    let text: &str = if cfg!(windows) {
        "@echo off\r\necho $global:SAMPLE_TOOL_LOADED = \"pwsh\"\r\n"
    } else {
        "#!/bin/sh\n\
case \"$2\" in\n\
fish) printf 'set --global SAMPLE_TOOL_LOADED fish\\n' ;;\n\
bash) printf 'SAMPLE_TOOL_LOADED=bash; export SAMPLE_TOOL_LOADED\\n' ;;\n\
zsh) printf 'SAMPLE_TOOL_LOADED=zsh; export SAMPLE_TOOL_LOADED\\n' ;;\n\
pwsh) printf '$global:SAMPLE_TOOL_LOADED = \"pwsh\"\\n' ;;\n\
esac\n"
    };
    fs::write(&program, text).expect("writes the fake program");
    #[cfg(unix)]
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("makes it runnable");
    return bin;
}

/// What:
/// Finds `pwsh` on `PATH` first,
/// then in this checkout's `.cache/chromapm-bin`,
/// on Unix.
/// Why:
/// The tests need real PowerShell 7,
/// and the repository installs it into its cache folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshProgram(): string
/// ```
#[cfg(unix)]
pub fn pwsh_program() -> PathBuf {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(paths) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&paths));
    }
    if let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        folders.push(root.join(".cache").join("chromapm-bin"));
    }
    for folder in folders {
        let candidate: PathBuf = folder.join("pwsh");
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && metadata.permissions().mode() & 0o111 != 0
        {
            return candidate;
        }
    }
    panic!("pwsh is not installed; install it with pants run //:chromapm.install");
}

/// What:
/// The name that starts PowerShell 7 on Windows.
/// Why:
/// Windows takes the program from `PATH`,
/// where its name carries the `.exe` ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshProgram(): string { return 'pwsh'; }
/// ```
#[cfg(windows)]
pub fn pwsh_program() -> PathBuf {
    return PathBuf::from("pwsh");
}

/// What:
/// Runs one Unix shell with a home folder of its own.
/// Why:
/// A start file in a disposable home is loaded by the real shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShell(shell: Shell, home: string, bin: string): string
/// ```
#[cfg(unix)]
pub fn run_shell(
    shell: &str,
    home: &Path,
    bin: &Path,
) -> String {
    let path_value: std::ffi::OsString = std::env::join_paths([
        bin.to_path_buf(),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .expect("joins the search path");
    let mut command: Command = match shell {
        "fish" => {
            let mut command = Command::new("fish");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s $SAMPLE_TOOL_LOADED");
            command
        }
        "bash" => {
            let mut command = Command::new("bash");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s \"$SAMPLE_TOOL_LOADED\"");
            command
        }
        "zsh" => {
            let mut command = Command::new("zsh");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s \"$SAMPLE_TOOL_LOADED\"");
            command
        }
        _ => {
            let mut command = Command::new(pwsh_program());
            command
                .arg("-NoLogo")
                .arg("-NonInteractive")
                .arg("-Command")
                .arg("if ($global:SAMPLE_TOOL_LOADED) { $global:SAMPLE_TOOL_LOADED }");
            command
        }
    };
    command
        .env_clear()
        .env("HOME", home)
        .env("PATH", &path_value)
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = command.output().expect("the shell starts");
    assert!(
        output.status.success(),
        "{shell}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// What:
/// Reads the start file in a Unix shell in which nobody types,
/// as the program of an agent does,
/// and answers what the sample tool left there.
/// Why:
/// fish reads its file by itself in every shell,
/// and bash and zsh only when they are told to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const loadedWithoutAPrompt = (shell: Shell, home: string, bin: string): string => run(shell, ['-c', readsTheFileAndPrints]);
/// ```
#[cfg(unix)]
pub fn loaded_without_a_prompt(
    shell: &str,
    home: &Path,
    bin: &Path,
) -> String {
    let words: &str = match shell {
        "fish" => "printf %s \"$SAMPLE_TOOL_LOADED\"",
        "bash" => ". \"$HOME/.bashrc\"; printf %s \"$SAMPLE_TOOL_LOADED\"",
        "zsh" => ". \"$HOME/.zshrc\"; printf %s \"$SAMPLE_TOOL_LOADED\"",
        _ => panic!("PowerShell reads its profile in the same way for both"),
    };
    let output = Command::new(shell)
        .args(["-c", words])
        .env_clear()
        .env("HOME", home)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .output()
        .expect("the shell starts");
    assert!(
        output.status.success(),
        "{shell}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// What:
/// The profile path that the real PowerShell 7 prints for `$PROFILE`.
/// Why:
/// PowerShell itself decides where its profile lies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileThatPwshNames(home: string): string {
///   return execFileSync(pwshProgram(), ['-NoProfile', '-Command', '$PROFILE']).trim();
/// }
/// ```
#[cfg(unix)]
pub fn profile_that_pwsh_names(home: &Path) -> String {
    let mut command = Command::new(pwsh_program());
    command
        .args([
            "-NoProfile",
            "-NoLogo",
            "-NonInteractive",
            "-Command",
            "$PROFILE",
        ])
        .stdin(Stdio::null());
    // What:
    // On Unix the home folder of the test is the only home the shell sees.
    // Why:
    // PowerShell on Unix reads its profile below `$HOME`,
    // while Windows asks the system for the Documents folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env({ HOME: home, PATH: '/usr/bin:/bin' });
    // ```
    command
        .env_clear()
        .env("HOME", home)
        .env("PATH", "/usr/bin:/bin");
    let output = command.output().expect("pwsh starts");
    assert!(
        output.status.success(),
        "pwsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// What:
/// The profile path that the real PowerShell 7 prints for `$PROFILE` on Windows.
/// Why:
/// PowerShell itself decides where its profile lies,
/// and on Windows that folder is one the system names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileThatPwshNames(home: string): string {
///   return execFileSync(pwshProgram(), ['-NoProfile', '-Command', '[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $PROFILE']).trim();
/// }
/// ```
#[cfg(windows)]
pub fn profile_that_pwsh_names(_home: &Path) -> String {
    // What:
    // PowerShell on Windows writes its answer in the console encoding,
    // so the command sets UTF-8 on that stream.
    // Why:
    // The path is compared as text with the path this package computes,
    // and a console code page would garble a folder name outside ASCII.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = '[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $PROFILE';
    // ```
    let script: &str = "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $PROFILE";
    let output = Command::new(pwsh_program())
        .args([
            "-NoProfile",
            "-NoLogo",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .stdin(Stdio::null())
        .output()
        .expect("pwsh starts");
    assert!(
        output.status.success(),
        "pwsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// What:
/// Starts the real PowerShell 7 on Windows with a profile of a test folder.
/// `profile` is read with a dot,
/// which is what PowerShell does with its own profile at start.
/// Why:
/// The real profile of the account must not be read or changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPwshLoading(profile: string, bin: string): string
/// ```
#[cfg(windows)]
pub fn run_pwsh_loading(
    profile: &Path,
    bin: &Path,
) -> String {
    let root: PathBuf =
        PathBuf::from(std::env::var_os("SystemRoot").expect("SystemRoot names the Windows folder"));
    let path_value: std::ffi::OsString =
        std::env::join_paths([bin.to_path_buf(), root.join("System32"), root])
            .expect("joins the search path");
    let script: String = format!(
        ". '{}'; if ($global:SAMPLE_TOOL_LOADED) {{ $global:SAMPLE_TOOL_LOADED }}",
        profile.display()
    );
    let output = Command::new(pwsh_program())
        .args([
            "-NoProfile",
            "-NoLogo",
            "-NonInteractive",
            "-Command",
            &script,
        ])
        .env("PATH", &path_value)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("pwsh starts");
    assert!(
        output.status.success(),
        "pwsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}
