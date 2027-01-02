//! What:
//!     The shell lines of `--as-normal-user` and the refusal for a provider that cannot run it.
//! Why:
//!     The command runs as an ordinary account with passwordless sudo,
//!     while a port whose command is not a root command refuses before any machine is made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normal-user.ts
//! ```

/// What:
///     Import the normal account's name and home.
/// Why:
///     Every line below names the one account the command runs as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_NORMAL_ACCOUNT, RUN_COMMIT_NORMAL_HOME } from './normal-user.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_COMMIT_NORMAL_ACCOUNT,
    RUN_COMMIT_NORMAL_HOME,
};

/// What:
///     Import the root of the development tools installed in the guest.
/// Why:
///     The ownership line names this folder for the normal account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_ROOT } from './dev-tools-recipe-paths.ts';
/// ```
use crate::lines_that_install_the_dev_tools::DEV_TOOLS_ROOT;

/// What:
///     Import the POSIX quoting rule.
/// Why:
///     Every path a line names is quoted so the guest shell reads it back as that word alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoted(word: string): string { return `'${word.replaceAll("'", `'\\''`)}'`; }
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     The reason a port that does not say its command runs as root gives as its own.
/// Why:
///     The refusal sentence needs this reason when the port names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_NORMAL_USER_REFUSAL = 'the command is not run as root there today';
/// ```
const DEFAULT_NORMAL_USER_REFUSAL: &str = "the command is not run as root there today";

/// What:
///     Lines that keep an existing normal account or make one,
///     and give it passwordless sudo.
/// Why:
///     The command needs an account to run as before anything else happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalUserAccountLinesOf(): string[] {
///   return [
///     'if ! id ubuntu >/dev/null 2>&1; then',
///     '  useradd --create-home --shell /bin/bash ubuntu',
///     'fi',
///     'mkdir --parents /etc/sudoers.d',
///     `printf '%s\\n' 'ubuntu ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/mvm-normal-user`,
///     'chmod 0440 /etc/sudoers.d/mvm-normal-user',
///   ];
/// }
/// ```
pub(crate) fn normal_user_account_lines_of() -> Vec<String> {
    return vec![
        format!(
            "if ! id {} >/dev/null 2>&1; then",
            RUN_COMMIT_NORMAL_ACCOUNT
        ),
        format!(
            "  useradd --create-home --shell /bin/bash {}",
            RUN_COMMIT_NORMAL_ACCOUNT
        ),
        String::from("fi"),
        String::from("mkdir --parents /etc/sudoers.d"),
        format!(
            "printf '%s\\n' '{} ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/mvm-normal-user",
            RUN_COMMIT_NORMAL_ACCOUNT
        ),
        String::from("chmod 0440 /etc/sudoers.d/mvm-normal-user"),
    ];
}

/// What:
///     Lines that enable lingering for the normal account and start its systemd user manager,
///     or say in one line that this machine answers none.
/// Why:
///     `systemctl --user` and `systemd-run --user` need a user manager that answers inside the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalUserManagerLinesOf(): string[] {
///   return [
///     'if [ ! -d /run/systemd/system ] || ! loginctl --no-ask-password enable-linger ubuntu || ! systemctl --no-ask-password start "user@$(id --user ubuntu).service"; then',
///     `  printf '%s\\n' 'mvm run-commit --as-normal-user: no systemd user manager answers on this machine, so systemctl --user and systemd-run --user fail inside the command' >&2`,
///     'fi',
///   ];
/// }
/// ```
pub(crate) fn normal_user_manager_lines_of() -> Vec<String> {
    return vec![
        format!(
            "if [ ! -d /run/systemd/system ] || ! loginctl --no-ask-password enable-linger {} || ! systemctl --no-ask-password start \"user@$(id --user {}).service\"; then",
            RUN_COMMIT_NORMAL_ACCOUNT, RUN_COMMIT_NORMAL_ACCOUNT
        ),
        String::from(
            "  printf '%s\\n' 'mvm run-commit --as-normal-user: no systemd user manager answers on this machine, so systemctl --user and systemd-run --user fail inside the command' >&2",
        ),
        String::from("fi"),
    ];
}

/// What:
///     Lines that give the checkout,
///     the account's home,
///     Cargo's folder,
///     the run's Git configuration and the temporary folders to the normal account.
/// Why:
///     The command must write builds,
///     the pnpm store and the tools folder it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalUserOwnershipLinesOf({ checkoutDirectory, gitConfigPath, markerDirectory, rootHome, temporaryFolders }) {
///   return [
///     'chmod a+rx ...',
///     'mkdir --parents ...',
///     'chown --recursive ...',
///     '...',
///   ];
/// }
/// ```
pub(crate) fn normal_user_ownership_lines_of(
    checkout_directory: &str,
    git_config_path: &str,
    marker_directory: &str,
    root_home: &str,
    temporary_folders: &[&str],
) -> Vec<String> {
    let mut temporary_lines: Vec<String> = Vec::new();
    for folder in temporary_folders {
        temporary_lines.push(format!(
            "if [ -d {} ]; then chown {}:{} {}; chmod 1777 {}; fi",
            posix_quoted_word(folder),
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(folder),
            posix_quoted_word(folder)
        ));
    }
    let mut lines: Vec<String> = vec![
        format!("chmod a+rx {}", posix_quoted_word(root_home)),
        format!(
            "mkdir --parents {} {}",
            posix_quoted_word(RUN_COMMIT_NORMAL_HOME),
            posix_quoted_word(format!("{root_home}/.cargo").as_str())
        ),
        format!(
            "chown --recursive {}:{} {} {}",
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(checkout_directory),
            posix_quoted_word(RUN_COMMIT_NORMAL_HOME)
        ),
        format!(
            "chown --recursive {}:{} {}",
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(format!("{root_home}/.cargo").as_str())
        ),
        format!(
            "chown {}:{} {} 2>/dev/null || true",
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(marker_directory)
        ),
        format!(
            "chown {}:{} {} 2>/dev/null || true",
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(git_config_path)
        ),
        format!(
            "if [ -f {} ] && command -v pnpm >/dev/null 2>&1; then",
            posix_quoted_word(format!("{checkout_directory}/pnpm-lock.yaml").as_str())
        ),
        format!(
            "  mvm_pnpm_store=\"$(cd {} && pnpm store path 2>/dev/null || true)\"",
            posix_quoted_word(checkout_directory)
        ),
        format!(
            "  if [ -n \"$mvm_pnpm_store\" ] && [ -d \"$mvm_pnpm_store\" ]; then chown --recursive {}:{} \"$mvm_pnpm_store\"; fi",
            RUN_COMMIT_NORMAL_ACCOUNT, RUN_COMMIT_NORMAL_ACCOUNT
        ),
        String::from("fi"),
        format!(
            "if [ -d {} ]; then chown --recursive {}:{} {}; fi",
            posix_quoted_word(DEV_TOOLS_ROOT),
            RUN_COMMIT_NORMAL_ACCOUNT,
            RUN_COMMIT_NORMAL_ACCOUNT,
            posix_quoted_word(DEV_TOOLS_ROOT)
        ),
    ];
    lines.extend(temporary_lines);
    return lines;
}

/// What:
///     The shell command line that runs one command line as the normal account.
/// Why:
///     runuser keeps its shell and sets home,
///     user and logname while every other exported value stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalUserCommandLineOf(commandLine: string): string {
///   return `runuser --user ubuntu -- env HOME=/home/ubuntu ... sh -c ${quoted(commandLine)}`;
/// }
/// ```
pub(crate) fn normal_user_command_line_of(command_line: &str) -> String {
    return format!(
        "runuser --user {} -- env HOME={} USER={} LOGNAME={} PATH=\"$PATH\" XDG_RUNTIME_DIR=\"/run/user/$(id --user {} 2>/dev/null)\" DBUS_SESSION_BUS_ADDRESS=\"unix:path=/run/user/$(id --user {} 2>/dev/null)/bus\" CARGO_HOME=\"$CARGO_HOME\" RUSTUP_HOME=\"$RUSTUP_HOME\" GIT_CONFIG_GLOBAL=\"$GIT_CONFIG_GLOBAL\" GIT_CONFIG_NOSYSTEM=\"$GIT_CONFIG_NOSYSTEM\" GIT_TERMINAL_PROMPT=\"$GIT_TERMINAL_PROMPT\" GIT_LFS_SKIP_SMUDGE=\"$GIT_LFS_SKIP_SMUDGE\" sh -c {}",
        RUN_COMMIT_NORMAL_ACCOUNT,
        RUN_COMMIT_NORMAL_HOME,
        RUN_COMMIT_NORMAL_ACCOUNT,
        RUN_COMMIT_NORMAL_ACCOUNT,
        RUN_COMMIT_NORMAL_ACCOUNT,
        RUN_COMMIT_NORMAL_ACCOUNT,
        posix_quoted_word(command_line)
    );
}

/// What:
///     One sentence saying why `--as-normal-user` cannot work on one provider.
/// Why:
///     A port that cannot run the command as the account is passed over with this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalUserRefusalSentence({ provider, reason }) {
///   return `mvm run-commit --as-normal-user cannot run the command as a normal user on the ${provider} backend: ${reason ?? DEFAULT_NORMAL_USER_REFUSAL}`;
/// }
/// ```
fn normal_user_refusal_sentence(
    provider: &str,
    reason: Option<&str>,
) -> String {
    let why: &str = match reason {
        Some(value) => value,
        None => DEFAULT_NORMAL_USER_REFUSAL,
    };
    return format!(
        "mvm run-commit --as-normal-user cannot run the command as a normal user on the {provider} backend: {why}"
    );
}

/// What:
///     One offer this run may try,
///     seen only as its provider word and root-command facts.
/// Why:
///     Today's port object carries both facts,
///     so the filter reads them without naming its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NormalUserOffer = {
///   readonly provider: string;
///   readonly runsCommandsAsRoot?: boolean;
///   readonly normalUserRefusal?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct NormalUserOffer<'a> {
    /// What:
    ///     Provider word the offer names.
    /// Why:
    ///     The refusal sentence and the passover note name this word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly provider: string;
    /// ```
    pub provider: &'a str,
    /// What:
    ///     Whether the offer's port runs its command as root.
    /// Why:
    ///     Only such an offer may run the command as the normal account.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly runsCommandsAsRoot?: boolean;
    /// ```
    pub runs_commands_as_root: bool,
    /// What:
    ///     Why the offer cannot run the command as the normal account.
    /// Why:
    ///     The refusal sentence prefers this reason over the default one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly normalUserRefusal?: string;
    /// ```
    pub normal_user_refusal: Option<&'a str>,
}

/// What:
///     The offers a normal-user run keeps and the lines each passed-over offer earns.
/// Why:
///     Today the filter logs each sentence and notes each passover,
///     so the caller hands both lists on without logging here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NormalUserVerdict = {
///   readonly kept: readonly number[];
///   readonly logged: readonly string[];
///   readonly passovers: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalUserVerdict {
    /// What:
    ///     Indexes of the offers that may run the run.
    /// Why:
    ///     The caller tries the kept offers in their order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly kept: readonly number[];
    /// ```
    pub kept: Vec<usize>,
    /// What:
    ///     One refusal sentence per passed-over offer.
    /// Why:
    ///     The caller logs each sentence as today.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly logged: readonly string[];
    /// ```
    pub logged: Vec<String>,
    /// What:
    ///     One passover note per passed-over offer.
    /// Why:
    ///     The caller records why the offer was passed over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly passovers: readonly string[];
    /// ```
    pub passovers: Vec<String>,
}

/// What:
///     Keeps the root-command offers when the caller asked for the normal account.
/// Why:
///     A run that cannot keep one offer fails with the first passed offer's sentence before logging anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attemptsThatCanRunAsNormalUser({ asNormalUser, attempts, notePassover, rl }) {
///   if (!asNormalUser) return attempts;
///   const kept = [];
///   const passed = [];
///   for (const attempt of attempts) {
///     if (attempt.port.runsCommandsAsRoot) { kept.push(attempt); continue; }
///     passed.push({ provider: attempt.provider, reason, sentence: normalUserRefusalSentence({ provider: attempt.provider, reason }) });
///   }
///   const [firstPassed] = passed;
///   if (kept.length === 0 && firstPassed !== undefined) throw new Error(firstPassed.sentence);
///   for (const entry of passed) { rl.info(entry.sentence); notePassover(`the ${entry.provider} provider: ${entry.reason}`); }
///   return kept;
/// }
/// ```
pub fn attempts_that_can_run_as_normal_user(
    as_normal_user: bool,
    attempts: &[NormalUserOffer],
) -> Result<NormalUserVerdict, String> {
    if !as_normal_user {
        return Ok(NormalUserVerdict {
            kept: (0..attempts.len()).collect(),
            logged: Vec::new(),
            passovers: Vec::new(),
        });
    }
    let mut kept: Vec<usize> = Vec::new();
    let mut logged: Vec<String> = Vec::new();
    let mut passovers: Vec<String> = Vec::new();
    let mut first_sentence: Option<String> = None;
    for (index, offer) in attempts.iter().enumerate() {
        if offer.runs_commands_as_root {
            kept.push(index);
            continue;
        }
        let reason: &str = match offer.normal_user_refusal {
            Some(value) => value,
            None => DEFAULT_NORMAL_USER_REFUSAL,
        };
        let sentence: String = normal_user_refusal_sentence(offer.provider, Some(reason));
        if first_sentence.is_none() {
            first_sentence = Some(sentence.clone());
        }
        logged.push(sentence);
        passovers.push(format!("the {} provider: {}", offer.provider, reason));
    }
    let refused_sentence: Option<String> = if kept.is_empty() {
        first_sentence
    } else {
        None
    };
    if let Some(sentence) = refused_sentence {
        return Err(sentence);
    }
    return Ok(NormalUserVerdict {
        kept,
        logged,
        passovers,
    });
}
