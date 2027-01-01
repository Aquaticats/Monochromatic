#![allow(dead_code)]
//! What:
//! A disposable home,
//! profile,
//! stand-in command and working folders for one pwsh hook test.
//! Why:
//! Every test needs its own home and its own stand-in for the installed command,
//! so nothing touches the account's files or the installed service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/fixture.ts
//! export class Fixture { installHook(script: string): void;
//! start(...): PwshTerminal }
//! ```

/// Import the file functions.
/// What:
/// `fs` writes the profile,
/// the hook,
/// the stand-in command and the answer it gives.
/// Why:
/// All of them belong to the fixture and to no other test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync,
/// writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` sets the runtime folder private and the stand-in command executable.
/// Why:
/// The fixture stands in for the installed command and for `$XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the path types.
/// What:
/// `PathBuf` owns a path and `Path` lends one.
/// Why:
/// The fixture keeps owned paths for its files and returns borrowed ones to helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the disposable fixture folder maker.
/// What:
/// `fixture` makes a folder under the package's build directory that is removed when the test ends.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp` and no test may touch the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// Import the pseudo-terminal session.
/// What:
/// `PwshTerminal` starts a real interactive pwsh and reads and writes its terminal.
/// Why:
/// The hook is typed into a real pwsh,
/// not only called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PwshTerminal } from './a_pwsh_terminal_for_a_test.ts';
/// ```
use super::a_pwsh_terminal_for_a_test::PwshTerminal;

/// Import the mode for an executable script.
/// What:
/// `EXECUTABLE` is the usual mode for a program that everyone may run.
/// Why:
/// The stand-in command has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXECUTABLE } from './a_pwsh_terminal_for_a_test.ts';
/// ```
use super::a_pwsh_terminal_for_a_test::EXECUTABLE;

/// What:
/// The prompt every fixture prints unless a test names its own.
/// Why:
/// A test knows that a command finished when this text appears again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_PROMPT = 'P> ';
/// ```
pub const TEST_PROMPT: &str = "P> ";

/// What:
/// The prompt function of the fixture.
/// Why:
/// It is short and contains no byte that a command or path could print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_LINE = "function prompt { 'P> ' }";
/// ```
pub const PROMPT_LINE: &str = "function prompt { 'P> ' }";

/// What:
/// The installed command's path as the hook script prints it.
/// Why:
/// Tests replace it with the fixture's own stand-in so the installed command and its service are never touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALLED_COMMAND = '/usr/local/bin/secret';
/// ```
const INSTALLED_COMMAND: &str = "/usr/local/bin/secret";

/// What:
/// The private mode of the runtime folder.
/// Why:
/// It stands in for `$XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE = 0o700;
/// ```
const PRIVATE: u32 = 0o700;

/// What:
/// Quotes a path for a PowerShell command line.
/// Why:
/// A profile line has to dot-source a file whose path may hold signs PowerShell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteForPwsh(text: string): string { return `'${text.replaceAll("'", "''")}'`;
/// }
/// ```
pub fn quote_for_pwsh(text: &str) -> String {
    return format!("'{}'", text.replace('\'', "''"));
}

/// What:
/// One fixture's folders and files.
/// Why:
/// Every test starts from the same private home and stand-in command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { home: string;
/// work: string;
/// project: string;
/// command: string;
/// log: string;
/// ...
/// };
/// ```
pub struct Fixture {
    /// The folder that holds all the others.
    pub root: PathBuf,
    /// The home folder handed to pwsh.
    pub home: PathBuf,
    /// The folder pwsh starts in.
    pub work: PathBuf,
    /// A subfolder used for the rule that names folders.
    pub project: PathBuf,
    /// The rules file whose time the hook watches.
    pub rules: PathBuf,
    /// The hook file the profile dot-sources.
    pub hook: PathBuf,
    /// The PowerShell profile that a new pwsh reads.
    pub profile: PathBuf,
    /// The fixture's stand-in for `/usr/local/bin/secret`.
    pub command: PathBuf,
    /// Where the stand-in writes each call it got.
    pub log: PathBuf,
    /// The file whose text the stand-in answers to `init`.
    pub response: PathBuf,
    /// The program that writes the answer to `init`,
    /// so tests can change it by folder.
    pub responder: PathBuf,
}

/// What:
/// The methods of one fixture.
/// Why:
/// Each makes or changes one file of the test's private home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { /* ... */ }
/// ```
impl Fixture {
    /// What:
    /// Makes one fixture with its home,
    /// its stand-in command and an empty response.
    /// Why:
    /// Each test gets fresh folders under the package's build directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFixture(name: string): Fixture { ...
    /// }
    /// ```
    pub fn new(name: &str) -> Fixture {
        let root: PathBuf = fixture(name);
        let home: PathBuf = root.join("home");
        let work: PathBuf = root.join("work");
        let project: PathBuf = root.join("project");
        let config: PathBuf = home.join(".config");
        let runtime: PathBuf = home.join("runtime");
        let state: PathBuf = home.join(".local").join("state");
        for folder in [
            &home,
            &work,
            &project,
            &config.join("powershell"),
            &config.join("secret"),
            &runtime,
            &state,
        ] {
            fs::create_dir_all(folder).expect("make fixture folder");
        }
        fs::set_permissions(&runtime, fs::Permissions::from_mode(PRIVATE))
            .expect("keep fixture runtime folder private");
        let rules: PathBuf = config.join("secret").join("rules.jsonc");
        fs::write(&rules, "{}").expect("write fixture rules");
        let hook: PathBuf = root.join("secret-hook.ps1");
        let profile: PathBuf = config
            .join("powershell")
            .join("Microsoft.PowerShell_profile.ps1");
        let command: PathBuf = root.join("secret-stand-in");
        let log: PathBuf = root.join("calls.log");
        let response: PathBuf = root.join("response.txt");
        let responder: PathBuf = root.join("responder.sh");
        fs::write(&response, "").expect("write empty response");
        fs::write(
            &responder,
            format!(
                "#!/bin/sh\ncat {}\n",
                quote_for_shell(&response.to_string_lossy())
            ),
        )
        .expect("write responder");
        fs::set_permissions(&responder, fs::Permissions::from_mode(EXECUTABLE))
            .expect("make responder executable");
        let command_text: String = format!(
            "#!/bin/sh\nprintf '%s|%s\\n' \"$*\" \"$PWD\" >> {}\ncase \"$1\" in\n  init) {} ;;\n  status) ;;\n  list) cat {} 2>/dev/null ;;\n  run) shift; printf 'RUN %s\\n' \"$*\" ;;\nesac\n",
            quote_for_shell(&log.to_string_lossy()),
            quote_for_shell(&responder.to_string_lossy()),
            quote_for_shell(&response.to_string_lossy())
        );
        fs::write(&command, command_text).expect("write stand-in command");
        fs::set_permissions(&command, fs::Permissions::from_mode(EXECUTABLE))
            .expect("make stand-in command executable");
        return Fixture {
            root,
            home,
            work,
            project,
            rules,
            hook,
            profile,
            command,
            log,
            response,
            responder,
        };
    }

    /// What:
    /// Writes the hook script with the fixture's stand-in in place of the installed command.
    /// Why:
    /// The real script names `/usr/local/bin/secret`,
    /// which a test must not start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function installHook(script: string): void { writeFileSync(this.hook,
    /// script.replaceAll(INSTALLED_COMMAND,
    /// this.command));
    /// }
    /// ```
    pub fn install_hook(
        &self,
        script: &str,
    ) {
        let path: String = self
            .command
            .to_str()
            .expect("fixture path is text")
            .to_owned();
        let replaced: String = script.replace(INSTALLED_COMMAND, &path);
        fs::write(&self.hook, replaced).expect("write hook script");
    }

    /// What:
    /// Writes the profile that a new pwsh reads.
    /// Why:
    /// Tests choose the order of the prompt function,
    /// key handlers and the hook.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeProfile(lines: string[]): void { writeFileSync(this.profile,
    /// lines.join('\n') + '\n');
    /// }
    /// ```
    pub fn write_profile(
        &self,
        lines: &[String],
    ) {
        fs::write(&self.profile, format!("{}\n", lines.join("\n"))).expect("write profile");
    }

    /// What:
    /// The line that loads this fixture's hook.
    /// Why:
    /// Every profile loads it in a chosen place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hookLine(): string { return `. ${quoteForPwsh(this.hook)}`;
    /// }
    /// ```
    pub fn hook_line(&self) -> String {
        return format!(". {}", quote_for_pwsh(&self.hook.to_string_lossy()));
    }

    /// What:
    /// The default profile with the test prompt and the hook.
    /// Why:
    /// Most tests need no special load order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultProfile(): string[] { return [PROMPT_LINE,
    /// this.hookLine()];
    /// }
    /// ```
    pub fn default_profile(&self) -> Vec<String> {
        return vec![String::from(PROMPT_LINE), self.hook_line()];
    }

    /// What:
    /// Replaces the text that the stand-in answers to `init`.
    /// Why:
    /// A test changes which variables and programs the service would give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function setResponse(text: string): void { writeFileSync(this.response,
    /// text);
    /// this.touchRules();
    /// }
    /// ```
    pub fn set_response(
        &self,
        text: &str,
    ) {
        fs::write(&self.response, text).expect("write response");
        self.touch_rules();
    }

    /// What:
    /// Changes the rules file's time so the hook asks again.
    /// Why:
    /// The hook watches that time and starts no program while it stays the same.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function touchRules(): void { appendFileSync(this.rules,
    /// '\n');
    /// }
    /// ```
    pub fn touch_rules(&self) {
        let before: String = fs::read_to_string(&self.rules).expect("read rules");
        fs::write(&self.rules, format!("{before}\n")).expect("write rules again");
    }

    /// What:
    /// Every call the stand-in command got,
    /// read in one piece.
    /// Why:
    /// Tests check which calls came before a command and which did not come at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function calls(): string[] { return existsSync(this.log) ? readFileSync(this.log,
    /// 'utf8').split('\n') : [];
    /// }
    /// ```
    pub fn calls(&self) -> Vec<String> {
        // What: `.unwrap_or_default()` reads the log when it exists and substitutes an empty text otherwise (siblings: `.unwrap()` panics, `.ok()` drops the error but keeps an Option).
        // Why: a test may check the calls before the stand-in command was ever started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = existsSync(this.log) ? readFileSync(this.log, 'utf8') : '';
        // ```
        let text: String = fs::read_to_string(&self.log).unwrap_or_default();
        return text.lines().map(|line| return line.to_owned()).collect();
    }

    /// What:
    /// The calls that asked the service for this shell's stand-ins.
    /// Why:
    /// The background status call is not a question for stand-ins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function initCalls(): string[] { return this.calls().filter((line) => line.startsWith('init '));
    /// }
    /// ```
    pub fn init_calls(&self) -> Vec<String> {
        return self
            .calls()
            .into_iter()
            .filter(|line| return line.starts_with("init "))
            .collect();
    }

    /// What:
    /// Starts a real pwsh in this fixture with the given profile.
    /// Why:
    /// Every hook test types into a terminal of its own with fresh state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function start(profile: string[],
    /// variables: [string,
    /// string][]): PwshTerminal { ...
    /// }
    /// ```
    pub fn start(
        &self,
        profile: &[String],
        variables: &[(&str, &str)],
    ) -> PwshTerminal {
        self.write_profile(profile);
        return PwshTerminal::start(&self.home, &self.work, variables);
    }

    /// What:
    /// The folder where the fixture's temporary files and its answer can be changed.
    /// Why:
    /// Tests join names to the fixture's folder rather than to a hard-coded path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function folder(): string { return this.root;
    /// }
    /// ```
    pub fn folder(&self) -> &Path {
        return &self.root;
    }
}

/// What:
/// Quotes a path for a POSIX shell script.
/// Why:
/// The fixture writes a small shell stand-in whose paths must stay whole words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteForShell(text: string): string { return `'${text.replaceAll("'", "'\\''")}'`;
/// }
/// ```
fn quote_for_shell(text: &str) -> String {
    return format!("'{}'", text.replace('\'', "'\\''"));
}
