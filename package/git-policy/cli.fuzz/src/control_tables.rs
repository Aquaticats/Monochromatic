//! What:
//!  The token tables the control generators draw from.
//! Why:
//!  Keeping the spellings apart from the logic lets each list be reviewed on its own.
//!  The fixed spellings are restated here instead of imported,
//!  so a spelling dropped from the subject's table shows up as a control that is no longer removed,
//!  and each policy's generic `--no-enforce-<policy name>` escape is derived from the shipped registry,
//!  so a new policy carries its escape hatch into the generator without editing this table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export const controlTokens = () => [...fixedTokens, ...POLICY_REGISTRY.map(p => `--no-enforce-${p.name}`)];
//! ```

use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::POLICY_REGISTRY;

/// What:
///  The wrapper controls and hatches that are not one shipped policy's generic escape.
///       `&[&[u8]]` is a borrowed list of byte strings baked into the program.
/// Why:
///   These fixed spellings are restated so a spelling dropped from the subject shows up;
///  each shipped policy's `--no-enforce-<name>` is derived from the policy registry instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXED_WRAPPER_SPELLINGS = ['--cli-git-keep-going', '--no-enforce-worktree', ...];
/// ```
#[cfg(test)]
pub(crate) const FIXED_WRAPPER_SPELLINGS: &[&[u8]] = &[
    b"--cli-git-keep-going",
    b"--no-enforce-worktree",
    b"--no-enforce-worktree-branch",
    b"--no-enforce-bulk-add",
    b"--no-worktree-copy",
    b"--no-enforce-only",
];

/// What:
///  Every wrapper control and hatch the generator draws from:
///  the fixed spellings and each shipped policy's generic escape.
/// Why:
///  The generator controls compare this list with what the subject recognizes,
///  and the generator table draws from the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperSpellings = () => [...FIXED_WRAPPER_SPELLINGS, ...POLICY_REGISTRY.map(p => `--no-enforce-${p.name}`)];
/// ```
#[cfg(test)]
pub(crate) fn wrapper_spellings() -> &'static [Vec<u8>] {
    static SPELLINGS: std::sync::OnceLock<Vec<Vec<u8>>> = std::sync::OnceLock::new();
    return SPELLINGS.get_or_init(|| {
        let mut spellings: Vec<Vec<u8>> = FIXED_WRAPPER_SPELLINGS
            .iter()
            .map(|spelling| return spelling.to_vec())
            .collect();
        for descriptor in POLICY_REGISTRY {
            spellings.push(format!("--no-enforce-{}", descriptor.name).into_bytes());
        }
        return spellings;
    });
}

/// What:
///  The static part of the generator token table:
///  commands,
///  Git options,
///  separators,
///  values,
///  the fixed wrapper spellings,
///  near-misses of the spellings and bytes that are not UTF-8,
///  the forms that end the operation a conflict stopped,
///  and the writes of the settings every worktree shares,
///  before each shipped policy's generic escape is appended.
/// Why:
///   One byte of fuzz input selects one token,
///  so short inputs already place a control before a command,
///  after a value option,
///  or behind a separator;
///  the fixed tokens stay reviewed here,
///  and `control_tokens` adds one escape per registry policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASE_CONTROL_TOKENS = ['commit', 'add', ...];
/// ```
const BASE_CONTROL_TOKENS: &[&[u8]] = &[
    // Commands with a ported option table, without one, and words that are not commands.
    b"commit",
    b"add",
    b"reset",
    b"clean",
    b"stash",
    b"push",
    b"status",
    b"config",
    b"branch",
    b"checkout",
    b"switch",
    b"worktree",
    b"fetch",
    b"log",
    b"st",
    b"wta",
    b"cli-git",
    b"monochromatic-git-policy-cli",
    // Git's own global options and their values.
    b"-C",
    b"dir",
    b"-c",
    b"a=b",
    b"--no-pager",
    b"--version",
    b"--git-dir=x",
    // The wrapper's controls and hatches.
    b"--cli-git-keep-going",
    b"--no-enforce-worktree",
    b"--no-enforce-worktree-branch",
    b"--no-enforce-bulk-add",
    b"--no-worktree-copy",
    b"--no-enforce-only",
    // Near-misses that must stay where they are.
    b"--cli-git-keep-goin",
    b"--cli-git-keep-going=1",
    b"--no-enforce-",
    b"--no-enforce-worktree=1",
    b"--NO-ENFORCE-WORKTREE",
    b"--no-enforce-only\xff",
    // Separators.
    b"--",
    b"--end-of-options",
    // Options that take the next token as their value.
    b"-m",
    b"--message",
    b"-F",
    b"-b",
    b"-B",
    b"-c",
    b"-u",
    b"--pathspec-from-file",
    b"--author",
    b"-o",
    b"--push-option",
    // Options without a value, and one Git refuses.
    b"-a",
    b"--all",
    b"-A",
    b"--hard",
    b"--soft",
    b"-n",
    b"--dry-run",
    b"--no-dry-run",
    b"--dry",
    b"-f",
    b"-q",
    b"--amend",
    b"--atomic",
    b"--short",
    b"--list",
    b"--no-such-option",
    b"-nq",
    b"--message=--no-enforce-only",
    // The words of the forms that end the operation a conflict stopped, and the tokens that make one:
    //  without them the generator spells no abort and no skip, so the answers those forms read are never asked.
    b"merge",
    b"rebase",
    b"cherry-pick",
    b"revert",
    b"am",
    b"--abort",
    b"--skip",
    // The two writes of the settings every worktree shares, one per command word that makes one:
    //  `git remote set-url` and a key under `remote.` in `git config`.
    b"remote",
    b"set-url",
    b"remote.origin.url",
    // Positional words, including the worktree and stash subcommands.
    b".",
    b"file",
    b"HEAD",
    b"origin",
    b"topic",
    b"move",
    b"list",
    b"pop",
    b"",
    b"\xff\xfe",
    b"-\xff",
];

/// What:
///  Every token the control generator draws from:
///  the fixed table and each shipped policy's generic escape.
/// Why:
///  A policy added to the registry carries its escape hatch into the generator,
///  and every policy's escape remains reachable in one byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlTokens = () => [...BASE_CONTROL_TOKENS, ...POLICY_REGISTRY.map(p => `--no-enforce-${p.name}`)];
/// ```
pub(crate) fn control_tokens() -> &'static [Vec<u8>] {
    static TOKENS: std::sync::OnceLock<Vec<Vec<u8>>> = std::sync::OnceLock::new();
    return TOKENS.get_or_init(|| {
        let mut tokens: Vec<Vec<u8>> = BASE_CONTROL_TOKENS
            .iter()
            .map(|token| return token.to_vec())
            .collect();
        for descriptor in POLICY_REGISTRY {
            tokens.push(format!("--no-enforce-{}", descriptor.name).into_bytes());
        }
        return tokens;
    });
}

/// What:
///  The commands whose options the subject reads with Git's own table.
/// Why:
///   The separated generator starts every list with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLE_COMMANDS = ['commit', 'add', 'reset', ...];
/// ```
pub(crate) const TABLE_COMMANDS: &[&[u8]] = &[
    b"commit",
    b"add",
    b"reset",
    b"clean",
    b"stash",
    b"push",
    b"status",
    b"branch",
    b"checkout",
    b"switch",
];

/// What:
///  Tokens that never take the following token as their value in any table command:
///       wrapper controls,
///  a few flags,
///  and options Git refuses.
/// Why:
///   With only these before it,
///  a `--` is certainly Git's separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUELESS_TOKENS = ['--cli-git-keep-going', '--no-enforce-worktree', '-q', ...];
/// ```
pub(crate) const VALUELESS_TOKENS: &[&[u8]] = &[
    b"--cli-git-keep-going",
    b"--no-enforce-require-root",
    b"--no-enforce-final-newline",
    b"--no-enforce-worktree",
    b"--no-enforce-worktree-branch",
    b"--no-enforce-bulk-add",
    b"--no-worktree-copy",
    b"--no-enforce-only",
    b"-q",
    b"--quiet",
    b"-f",
    b"--force",
    b"--dry-run",
    b"--no-such-option",
];
