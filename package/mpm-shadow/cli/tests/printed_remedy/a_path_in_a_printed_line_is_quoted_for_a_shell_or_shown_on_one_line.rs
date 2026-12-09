//! What:
//! The control that a path this tool prints cannot add a line to what it printed,
//! and that a path it prints inside a command reaches a shell as one word.
//! Why:
//! A person's folder,
//! their data folder and the worktrees of their repository may hold a space,
//! a quote,
//! a line break or a terminal escape character,
//! and every one of them reaches a sentence or a command this tool prints.
//! Measured before this round,
//! in an account whose home folder held a line break,
//! the one sentence a record that cannot be read prints came out as five lines,
//! the second of which read as `mpm-shadow install --global/...`:
//! the path had written a line of the tool's own words.
//! And the remedy for a locked worktree whose directory is gone printed a command,
//! `git worktree unlock <the path>`,
//! which a shell read as five or seven words rather than one,
//! so the command named files that are not there.
//! Both are held here against what a shell's own parser makes of the text,
//! and against the escape a printed path carries,
//! in an account of this test's own:
//! nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//! What this control does not read:
//! a path holding a backtick,
//! which would end the backticked span the command is printed in and which no quotation can mend for
//! a reader (the report of this round says so).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const value of HOSTILE_VALUES) {
//!   const printed = installWithAnUnreadableRecordIn(`home${value}`);
//!   expect(printed.split('\n')).toHaveLength(2);           // one line and its end
//!   expect(printed).not.toMatch(/[\u0000-\u001f\u007f-\u009f]/); // no control character inside it
//!   const command = commandOf(pruneInAWorktreeWhoseDirectoryIsGone(`tree${value}`), 'git worktree unlock');
//!   expect(theWords(command)).toEqual([Buffer.from('unlock'), Buffer.from(`tree${value}`)]);
//! }
//! ```

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use crate::a_machine_with_both_scopes_installed::{
    A_TABLE_A_CONTROL_NAMES,
    A_TABLE_THAT_NAMES_NO_PROCESS,
};
use crate::the_words_a_shell_makes_of_a_printed_command::{
    HOSTILE_VALUES,
    command_of,
    commands_a_line_prints,
    the_words,
    the_words_from_bash,
};

/// What the run of this crate's binary is called in an account of this test's own.
/// Why:
/// The command a sentence prints names the program a machine-wide install links,
/// so the fixture's `PATH` has to hold the built binary under that name.
const PROGRAM_NAME: &str = "mpm-shadow";

/// The programs every command of this test runs,
/// which are the system's own and none of this machine's wrappers.
/// Why:
/// A repository's `git` on this machine's `PATH` is a wrapper with rules of its own,
/// and the state this control builds is git's own worktree list.
const SYSTEM_PATH: &str = "/usr/bin:/bin";

/// What:
/// One throwaway account whose home folder's name holds one awkward value.
/// Why:
/// Every path this tool prints about that account is under its home:
/// the machine-wide plan and lock,
/// the record of locks it has read or written,
/// and a checkout and its worktrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Account { home: string; pathOnPath: string; }
/// ```
struct Account {
    /// What:
    /// the folder this test's temporary files live in,
    /// which it removes when it ends.
    /// Why:
    /// a folder dropped when the account is no longer read keeps a failing run's state away from the next one.
    root: tempfile::TempDir,
    /// What:
    /// the value this account's home folder's name holds.
    /// Why:
    /// the control compares the printed text with the path it built from this value.
    value: &'static str,
}

impl Account {
    /// What:
    /// An account in a folder of its own whose home folder's name ends with `value`.
    /// Why:
    /// The home folder's name is the one path this tool derives everything else from,
    /// so a value inside it reaches every sentence this control reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const account = Account.new("a space");
    /// ```
    fn new(value: &'static str) -> Account {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let account = Account {
            root,
            value,
        };
        fs::create_dir_all(account.config()).expect("make the account's config folder");
        fs::create_dir_all(account.the_table_it_reads())
            .expect("make the process table the account owns");
        fs::write(
            account.plan(),
            "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n",
        )
        .expect("write the account's machine-wide plan");
        return account;
    }

    /// What:
    /// the account's home folder,
    /// whose name ends with the awkward value.
    /// Why:
    /// this is the one folder the binary is told is its account's own.
    fn home(&self) -> PathBuf {
        return self.root.path().join(format!("home{}", self.value));
    }

    /// What:
    /// The process table every command this account runs a shell for reads.
    /// Why:
    /// The prune keeps every copy a process that hides what it runs may have opened,
    /// so a shell here hands it a folder of the account's own;
    /// the folder holds no process,
    /// so the verdict is the code's and not this account's.
    fn the_table_it_reads(&self) -> PathBuf {
        return self.root.path().join(A_TABLE_THAT_NAMES_NO_PROCESS);
    }

    /// What:
    /// the machine-wide plan's folder.
    /// Why:
    /// the lock step reads the plan before it records the lock,
    /// so a plan has to be there.
    fn config(&self) -> PathBuf {
        return self
            .home()
            .join(".config")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// What:
    /// the machine-wide plan this account's runs read.
    /// Why:
    /// a plan that declares no tool keeps the run at the lock and record steps,
    /// which is where the sentence is printed.
    fn plan(&self) -> PathBuf {
        return self.config().join("toolchain.plan.jsonc");
    }

    /// What:
    /// the machine-wide lock the record is written about.
    /// Why:
    /// the sentence that cannot read the record names this file,
    /// and its name holds the awkward value too.
    fn lock(&self) -> PathBuf {
        return self.config().join("toolchain.lock.json");
    }

    /// What:
    /// The record of the locks this tool has read or written.
    /// Why:
    /// A record this account may not read is the state whose sentence this control reads.
    fn record(&self) -> PathBuf {
        return self
            .home()
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("mpm-shadow")
            .join("read-locks");
    }

    /// What:
    /// Runs one command line through `/bin/sh` in an account of this test's own,
    /// with the working folder and the `PATH` the caller names.
    /// Why:
    /// The binary is a program a person runs from a shell,
    /// and its own standard streams are what a person reads;
    /// the environment is cleared so nothing of this session reaches it,
    /// and the process table it reads is the account's own empty one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const printed = account.shell('mpm-shadow install --global --lockfile-only', account.home(), account.path());
    /// ```
    fn shell(
        &self,
        line: &str,
        working: &Path,
        path: &OsStr,
    ) -> Output {
        return Command::new("/bin/sh")
            .arg("-c")
            .arg(line)
            .current_dir(working)
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", path)
            .env(A_TABLE_A_CONTROL_NAMES, self.the_table_it_reads())
            .output()
            .expect("run the command");
    }

    /// What:
    /// The `PATH` a shell in this account has:
    /// a folder of this test's own holding this crate's built binary under the name a sentence prints,
    /// and then the system's own programs.
    /// Why:
    /// A sentence names `mpm-shadow` when it is printed by a machine-wide run,
    /// and this crate's binary is not installed on this machine:
    /// the folder is the account's own,
    /// so nothing here needs an install.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const path = `${account.binFolder()}:${SYSTEM_PATH}`;
    /// ```
    fn path_text(&self) -> String {
        let folder: PathBuf = self.root.path().join("bin");
        fs::create_dir_all(&folder).expect("make the folder the program is linked in");
        let program: PathBuf = folder.join(PROGRAM_NAME);
        if !program.is_file() {
            crate::through_a_child_process::copy_program(
                Path::new(env!("CARGO_BIN_EXE_mpm-shadow")),
                &program,
            );
        }
        return format!("{}:{SYSTEM_PATH}", folder.display());
    }

    /// What:
    /// The bytes of the file the account's record is,
    /// made unreadable to this account.
    /// Why:
    /// The sentence is printed only when the record cannot be read,
    /// and a record planted here names another lock so the write happens at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// account.plantAnUnreadableRecord();
    /// ```
    fn plant_an_unreadable_record(&self) {
        fs::create_dir_all(self.record().parent().expect("the record's folder"))
            .expect("make the record's folder");
        fs::write(
            self.record(),
            "# the lock files a run of mpm-shadow has read or written, one to a line; delete a line when no lock will be at that path again\nlock /a/folder/other.lock.json\n",
        )
        .expect("plant a record that names another lock");
        fs::set_permissions(self.record(), fs::Permissions::from_mode(0o000))
            .expect("make the record unreadable");
    }

    /// What:
    /// A checkout in this account,
    /// whose plan declares no tool,
    /// whose lock this tool wrote,
    /// and whose `git` knows a locked worktree in a folder whose name ends with the account's value.
    /// Why:
    /// The remedy for a locked worktree whose directory is gone names two commands with that worktree's path,
    /// which is the command case of this control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const checkout = account.makeACheckoutWithALockedWorktreeWhoseDirectoryIsGone();
    /// ```
    fn make_a_checkout_with_a_locked_worktree_whose_directory_is_gone(&self) -> (PathBuf, PathBuf) {
        let checkout: PathBuf = self.home().join("checkout");
        fs::create_dir_all(&checkout).expect("make the checkout");
        run_git(&checkout, &["init", "--quiet", "."]);
        fs::write(checkout.join("tracked"), "x\n").expect("write a tracked file");
        run_git(&checkout, &["add", "tracked"]);
        run_git(
            &checkout,
            &[
                "-c",
                "user.email=a@b.c",
                "-c",
                "user.name=a",
                "commit",
                "--quiet",
                "--message",
                "one",
                "--",
                "tracked",
            ],
        );
        fs::write(
            checkout.join("toolchain.plan.jsonc"),
            "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n",
        )
        .expect("write the checkout's plan");
        let install = self.shell(
            &format!("{PROGRAM_NAME} install --lockfile-only"),
            &checkout,
            OsStr::new(&self.path_text()),
        );
        assert!(
            install.status.success(),
            "the checkout's lock is written: {}",
            both_streams(&install)
        );
        let tree: PathBuf = self.home().join(format!("tree{}", self.value));
        let tree_text: String = tree.to_string_lossy().to_string();
        run_git(
            &checkout,
            &["worktree", "add", "--quiet", "--detach", tree_text.as_str()],
        );
        run_git(&checkout, &["worktree", "lock", tree_text.as_str()]);
        // What: the worktree's folder, moved out of the path git knows it by.
        // Why: a locked registration whose directory is gone is the state whose remedy names the two commands,
        //  and moving the folder leaves git's own list untouched.
        let moved_aside: PathBuf = self.root.path().join("moved-aside");
        fs::rename(&tree, &moved_aside).expect("move the worktree's folder aside");
        return (checkout, tree);
    }
}

/// What:
/// Runs one `git` command with `-C folder` and this test's own `PATH`,
/// and fails the control on a refusal.
/// Why:
/// The worktree list this control's state rests on is git's own,
/// so a fixture git refused would build a state a person never sees,
/// and the wrapper this machine has for `git` carries rules of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runGit = (folder: string, args: string[]): void => { execFileSync('git', ['-C', folder, ...args], { env: { PATH: SYSTEM_PATH } }); };
/// ```
fn run_git(
    folder: &Path,
    arguments: &[&str],
) {
    // What: the folder's path as one word, which is what `-C` is given.
    // Why: the arguments are a list of borrowed texts, so the folder has to outlive the list.
    let folder_text: String = folder.to_string_lossy().to_string();
    let mut all: Vec<&str> = vec!["-C", folder_text.as_str()];
    all.extend_from_slice(arguments);
    let ran: Output = Command::new("git")
        .args(all)
        .env_clear()
        .env("PATH", SYSTEM_PATH)
        .output()
        .expect("git runs");
    assert!(
        ran.status.success(),
        "git -C {folder_text} {arguments:?} failed: {}",
        both_streams(&ran)
    );
}

/// What:
/// What one run printed on both streams.
/// Why:
/// A failure's sentence goes to standard error and a report to standard output,
/// and a control that read one of them would miss the other's sentence.
fn both_streams(run: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(run.stdout.as_slice()),
        String::from_utf8_lossy(run.stderr.as_slice())
    );
}

/// What:
/// The characters of a text that are a control character,
/// which are the ones that can end a line or drive a terminal.
/// Why:
/// The rule this control holds is that no path adds such a character to a printed line,
/// and a search over bytes would take a byte of a multi-byte character for one of its own.
fn control_characters(text: &str) -> String {
    let mut found: String = String::new();
    for character in text.chars() {
        if character.is_control() {
            found.push(character);
        }
    }
    return found;
}

#[test]
fn a_path_in_a_printed_sentence_cannot_end_the_line() {
    for value in HOSTILE_VALUES {
        let account: Account = Account::new(value);
        account.plant_an_unreadable_record();
        let path_text: String = account.path_text();
        let refused: Output = account.shell(
            &format!("{PROGRAM_NAME} install --global --lockfile-only"),
            &account.home(),
            OsStr::new(&path_text),
        );
        let printed: String = both_streams(&refused);
        assert_ne!(
            refused.status.code(),
            Some(0),
            "a record this account may not read stops the run: {printed}"
        );
        // What: the line ends the text has, against the one line end a one-sentence repair is.
        // Why: a path holding a line break made this sentence five lines, and the second read as a line of the tool's own.
        assert_eq!(
            printed.matches('\n').count(),
            1,
            "the sentence is one line for a home folder named {value:?}: {printed:?}"
        );
        assert!(
            printed.ends_with('\n'),
            "the sentence's one line ends where the tool ended it: {printed:?}"
        );
        // What: every control byte the text holds, which must be none but that final line end.
        // Why: a carriage return, an escape character or a DEL changes what a terminal shows or makes a reader see a
        //  second line, and a path may hold any of them.
        let controls: String = control_characters(&printed[..printed.len() - 1]);
        assert!(
            controls.is_empty(),
            "no control character stands inside the sentence for a home folder named {value:?}: {controls:?} in {printed:?}"
        );
        // What: the value as the sentence has to spell it: its line break as a backslash and an `n`, and its escape
        //  character as `\u{1b}`.
        // Why: those are the two characters of these values a reader cannot see, and a sentence that dropped either
        //  would pass the check above by saying nothing about the path at all.
        let shown_value: String = value.replace('\n', "\\n").replace('\u{1b}', "\\u{1b}");
        assert!(
            printed.contains(&format!("home{shown_value}")),
            "the sentence carries the home folder's name shown, for a value {value:?}: {printed:?}"
        );
        // What: the machine-wide lock the same sentence names, which the run could not record.
        // Why: the sentence is about two files under this account's home, and both of them carry the value.
        let lock: PathBuf = account.lock();
        assert!(
            lock.starts_with(account.home()) && printed.contains("toolchain.lock.json"),
            "the sentence names the machine-wide lock this account's home holds: {lock:?} in {printed:?}"
        );
        // What: the value's own unseeable characters, which must not stand in the sentence raw.
        // Why: a raw line break is what made five lines, and a raw escape is what repaints the terminal, so the shown
        //  form is the only form of them a sentence may hold.
        let raw: bool = value.chars().any(|character| return character.is_control());
        assert!(
            !raw || !printed.contains(&format!("home{value}")),
            "the home folder's name stands shown and not raw, for a value {value:?}: {printed:?}"
        );
    }
}

/// What:
/// The values git's own worktree list can name,
/// which are the awkward values but the line break.
/// Why:
/// `git worktree list --porcelain` writes a worktree's path as it is,
/// so a path holding a line break arrives as two lines and git reports the part before it
/// (measured 2026-12-01:
/// a worktree named with a line break answered `worktree <the part before the break>`),
/// and a state a person never reaches cannot be the state a control prints.
/// The line break is held where the crate builds the command itself,
/// in `a_lock_the_remedy_names_reaches_a_shell_as_one_word`.
const VALUES_GIT_CAN_REPORT: [&str; 6] = [
    "a space",
    "it's",
    "a \"double\" quote",
    "an\u{1b}[31mescape",
    "a $dollar $(id) sign",
    "a soft\u{00ad}hyphen",
];

/// What:
/// The words a shell makes of the command a printed line presents between the words it opens with and the backtick
/// that closes it.
/// Why:
/// One reader for both command controls:
/// the command is taken from the line the tool printed,
/// never from one this control composed,
/// and the words are the shell's own answer about the text a person pastes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWordsOfTheCommand = (printed: string, opening: string, program: string): Buffer[] => theWords(commandOf(printed, opening).slice(program.length));
/// ```
fn words_of_the_printed_command(
    printed: &str,
    opening: &str,
    program: &str,
) -> Vec<Vec<u8>> {
    // What: the command the line presents, from the words it opens with to the backtick that closes it.
    // Why: a control that judged its own command would pass for a printer that printed something else.
    let command: String = command_of(printed, opening);
    // What: the same text as a shell is given it, which is everything after the program's own name.
    // Why: the words are the shell's answer about the arguments, and the program is the word the fixture's `PATH`
    //  finds.
    let after_the_program: String = String::from(&command[program.len()..]);
    return match the_words(&after_the_program) {
        Ok(words) => words,
        Err(why) => panic!("the printed command `{command}` is not one a shell reads: {why}"),
    };
}

#[test]
fn a_path_in_a_printed_command_reaches_a_shell_as_one_word() {
    for value in VALUES_GIT_CAN_REPORT {
        let account: Account = Account::new(value);
        let (checkout, tree) =
            account.make_a_checkout_with_a_locked_worktree_whose_directory_is_gone();
        let path_text: String = account.path_text();
        let pruned: Output = account.shell(
            &format!("{PROGRAM_NAME} prune --toolchain"),
            &checkout,
            OsStr::new(&path_text),
        );
        let printed: String = both_streams(&pruned);
        assert!(
            printed.contains("whose directory is missing"),
            "the prune prints the remedy for the locked worktree whose directory is gone, for a worktree named {value:?}: {printed}"
        );
        // What: every command the remedy presents, which are the two that clear the entry.
        // Why: a sentence that presented one command and dropped the other would pass a control that read one.
        let commands: Vec<String> = commands_a_line_prints(&printed);
        assert_eq!(
            commands.len(),
            2,
            "the remedy presents two commands, to unlock the entry and to remove it, for a worktree named {value:?}: {printed}"
        );
        // What: the words each command's arguments make, which must be the verb and the worktree's own path.
        // Why: a folder named with a space made five words, so the pasted command named files that are not there.
        let expected: Vec<Vec<u8>> = vec![
            b"worktree".to_vec(),
            b"unlock".to_vec(),
            tree.as_os_str().as_bytes().to_vec(),
        ];
        let words: Vec<Vec<u8>> =
            words_of_the_printed_command(&printed, "git worktree unlock ", "git ");
        assert_eq!(
            words, expected,
            "the unlock command reads as {words:?} and the worktree is {tree:?}"
        );
        let expected_removal: Vec<Vec<u8>> = vec![
            b"worktree".to_vec(),
            b"remove".to_vec(),
            tree.as_os_str().as_bytes().to_vec(),
        ];
        let removal: Vec<Vec<u8>> =
            words_of_the_printed_command(&printed, "git worktree remove ", "git ");
        assert_eq!(
            removal, expected_removal,
            "the removal command reads as {removal:?} and the worktree is {tree:?}"
        );
        // What: the same text read by a real shell's own parser.
        // Why: the parser above is only as good as its agreement with the shell a person pastes into.
        assert_eq!(
            the_words_from_bash(&String::from(
                &command_of(&printed, "git worktree unlock ")[4..]
            )),
            expected,
            "bash reads the printed unlock command as the same two words"
        );
    }
}

/// What:
/// The two commands a lock whose text is not a lock is repaired with,
/// for a lock path this control builds itself,
/// which is the one shape a repository cannot make git report.
/// Why:
/// `the_remedy_for_a_lock_that_is_not_a_lock` is the crate's one printed command with a second path in it,
/// and the lock's path is the account's own:
/// this control hands it every awkward value,
/// the line break and a byte that is no text included,
/// and reads the words a shell makes of the command the sentence prints.
#[test]
fn a_lock_the_remedy_names_reaches_a_shell_as_one_word() {
    for value in HOSTILE_VALUES {
        let lock: PathBuf = Path::new("/a folder").join(format!("lock{value}.json"));
        // What: the sentence the crate prints for a lock whose text is not a lock.
        // Why: the command has to be read from the sentence, because the sentence is what a person copies from.
        let sentence: String =
            mpm_shadow::toolchain::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(
                &lock,
            );
        let expected: Vec<Vec<u8>> = vec![
            b"checkout".to_vec(),
            b"HEAD".to_vec(),
            b"--".to_vec(),
            lock.as_os_str().as_bytes().to_vec(),
        ];
        let words: Vec<Vec<u8>> =
            words_of_the_printed_command(&sentence, "git checkout HEAD -- ", "git ");
        assert_eq!(
            words, expected,
            "the checkout command reads as {words:?} and the lock is {lock:?}"
        );
        // What: the sentence's own line ends, which a path holding a line break would have added to.
        // Why: a command split over two lines is a command a person pastes as two.
        assert!(
            !sentence.contains('\n'),
            "the sentence for {lock:?} stands on one line: {sentence:?}"
        );
        assert_eq!(
            the_words_from_bash(&String::from(
                &command_of(&sentence, "git checkout HEAD -- ")[4..]
            )),
            expected,
            "bash reads the printed checkout command as the same four words"
        );
    }
}
