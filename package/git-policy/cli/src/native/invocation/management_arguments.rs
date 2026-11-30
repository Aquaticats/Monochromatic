//! What:
//!  The grammar of `git monochromatic-git-policy-cli <command>`,
//!  the wrapper's own management namespace.
//! Why:
//!  `check` and `fix` run policies over an explicit scope;
//!  `doctor` lists the traditional hooks a repository holds;
//!  `kept-references` lists the references the wrapper keeps commits on,
//!  with what the next pruning would take,
//!  and runs one pruning with `--prune`;
//!  `cancel-worktree-removal` and `settle-worktree-clone-record` are the ZFS
//!  route's two words,
//!  each reading its own operands;
//!  `trust`,
//!  `untrust` and
//!      `status` are retired with executable configuration and only explain that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseManagementArgs(['check', '--all']) => { command: 'check', all: true, policies: [], pathspecs: [] }
//! ```

/// The grammar of the subvolume migration command,
/// parsed apart.
use crate::subvolume_arguments::{
    MigrateArguments,
    parse_migrate_arguments,
};
/// The word the grammar reads for the settling command.
use crate::worktree_clone_cancel_and_settle_commands::the_settling_commands_word::SETTLE_COMMAND_WORD;
use crate::worktree_clone_record_settling::settling_refusal::SettlingStop;
/// The grammar of `git monochromatic-git-policy-cli settle-worktree-clone-record`,
/// which settles a slot whose recorded clone is gone.
use crate::worktree_clone_record_settling::settling_request::{
    SettlingRequest,
    parse_settling_arguments,
};
/// What:
///  The grammar of `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`,
///  which plan step 17 builds the removal's way back with.
use crate::worktree_clone_removal_cancel::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    CancelInvocation,
    CancelMistake,
    parse_cancel_arguments,
};
use crate::worktree_convert_arguments::{
    ConvertArguments,
    parse_convert_arguments,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String`
///       must be UTF-8).
/// Why:
///   Pathspecs are file names and are kept as the exact bytes the caller gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] argv, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The complete grammar shown when an invocation is refused.
///       `&str` is borrowed text compiled into the executable.
/// Why:
///   The text states the enforced rule:
///  exactly one scope per direct command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGEMENT_USAGE = 'Usage: git monochromatic-git-policy-cli check ...';
/// ```
pub const MANAGEMENT_USAGE: &str = "\
Usage: git monochromatic-git-policy-cli check (--all | -- <pathspec>...) [--policy <id>]...
       git monochromatic-git-policy-cli fix (--all | -- <pathspec>...) [--policy <id>]...
       git monochromatic-git-policy-cli doctor
       git monochromatic-git-policy-cli service (status | settle-earlier-batches | stop-units-of-removed-worktrees)
       git monochromatic-git-policy-cli kept-references [--prune]
       git monochromatic-git-policy-cli migrate-to-subvolume [--dry-run | --rollback | --remove-old]
       git monochromatic-git-policy-cli convert-worktree-to-subvolume [--dry-run | --abandon] (--all | <worktree>...)
       git monochromatic-git-policy-cli zfs-root <mode>   (run as root; --help lists the modes)
       git monochromatic-git-policy-cli cancel-worktree-removal <slot>
       git monochromatic-git-policy-cli settle-worktree-clone-record <slot> --confirm-removal-of <slot> --confirm-clone-guid <digits>
       git monochromatic-git-policy-cli --help
";

/// Successful namespace help,
///  shown without touching any repository.
pub const MANAGEMENT_HELP: &str = "\
Usage: git monochromatic-git-policy-cli <command> [options]

Run repository policies directly.

Commands:
  check    Check policies over an explicit scope.
  fix      Apply policy fixes over an explicit scope.
  service  status: whether the commit service answers (it sets itself up when a commit needs it).
           settle-earlier-batches: finish the batches an earlier release's commit service left open for this worktree (doctor
           says how many). Run it only when no wrapper of the earlier release is in use in this worktree at that moment; it
           refuses while an earlier socket listens or an earlier helper runs, and says what to do.
           stop-units-of-removed-worktrees: stop the commit service units of worktrees that no longer exist (doctor says how
           many; the wrapper stops them itself when it removes a worktree, and this covers the rest).
  doctor   List traditional hooks (unsupported). Exit 0 when none or only git-lfs shims are found,
           1 when any other hook is found, 2 outside a repository.
  kept-references
           List the references the wrapper keeps built commits on (refs/cli-git/kept/), with the
           commit, the age, the worktree and batch each came from, and what the next pruning of them
           would take. The wrapper prunes them by itself after a landed commit, by age and by size;
           --prune runs one pruning now.
  migrate-to-subvolume
           Convert the main checkout into a btrfs subvolume (see `git monochromatic-git-policy-cli migrate-to-subvolume --help`).
  convert-worktree-to-subvolume
           Convert linked worktrees that are ordinary directories into subvolumes (see its `--help`).
  zfs-root List the ZFS route's root modes: the root-owned file the ZED event and the boot and
           shutdown units start, and the words every root mode is reached through, as
           `monochromatic-git-policy-cli zfs-root <mode>`. The modes run as root and read the
           checkout record root wrote; a read-only question needs no root.
  cancel-worktree-removal
           Undo one removal of a worktree clone that did not finish, and report what it destroyed.
  settle-worktree-clone-record
           Remove the records of a slot whose clone is gone, once you confirm the record.

Scope (exactly one):
  --all             The whole repository.
  -- <pathspec>...  The named pathspecs.

Options:
  --policy <id>  Run only this policy; may be repeated.
  --help         Show this help.

Policies are configured as data in monochromatic-git-policy-cli.config.jsonc at the repository top level.
The trust, untrust and status commands are retired: configuration is no longer code,
so there is nothing to approve.
";

/// What:
///  The three commands that existed only to approve executable configuration.
///       `#[derive(...)]` generates copying,
///  debug printing and `==`.
/// Why:
///   Each still parses,
///  so old instructions get an explanation instead of a usage error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetiredCommand = 'trust' | 'untrust' | 'status';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetiredCommand {
    /// `git monochromatic-git-policy-cli trust [--yes]`.
    Trust,
    /// `git monochromatic-git-policy-cli untrust`.
    Untrust,
    /// `git monochromatic-git-policy-cli status`.
    Status,
}

/// What:
///  One understood management invocation.
///       `Vec<String>` is an owned list of owned UTF-8 text;
///  `Vec<OsString>` keeps raw bytes.
/// Why:
///   The runner acts on a typed value;
///  nothing downstream re-reads raw arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagementAction = { command: 'help' } | { command: 'retired'; ... } | { command: 'check' | 'fix'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManagementAction {
    /// `--help` or `-h`:
    ///  print the namespace help.
    Help,
    /// A retired trust command;
    ///  `help` is true for `trust --help`.
    Retired {
        /// Which retired command was named.
        command: RetiredCommand,
        /// Whether help was requested,
        ///  which selects standard output.
        help: bool,
    },
    /// `doctor`:
    ///  list the traditional hooks the repository holds.
    Doctor,
    /// `migrate-to-subvolume`:
    /// the parsed options,
    /// or the reason they were refused.
    MigrateToSubvolume(Result<MigrateArguments, String>),
    /// `convert-worktree-to-subvolume`:
    /// the parsed options,
    /// or the reason they were refused.
    ConvertWorktree(Result<ConvertArguments, String>),
    /// `service status`:
    /// whether the commit service answers (a diagnostic;
    /// the wrapper sets the service up itself).
    ServiceStatus,
    /// `service settle-earlier-batches`:
    /// finish the batches an earlier release's commit service left open,
    /// when no earlier
    ///  helper runs or can start.
    SettleEarlierBatches,
    /// `service stop-units-of-removed-worktrees`:
    /// stop the commit service units of worktrees that no longer exist.
    StopUnitsOfRemovedWorktrees,
    /// `kept-references`:
    /// list what is kept and what the next pruning would take,
    /// and with `prune`,
    /// run one pruning now.
    KeptReferences {
        /// Whether `--prune` asked for the pruning itself.
        prune: bool,
    },
    /// `cancel-worktree-removal`:
    /// the cancellation's own usage or one request,
    /// or the reason the words are not its grammar.
    CancelWorktreeRemoval(Result<CancelInvocation, CancelMistake>),
    /// `settle-worktree-clone-record`:
    /// the three values a person confirmed,
    /// or the stop that reads them as wrong.
    SettleWorktreeCloneRecord(Result<SettlingRequest, SettlingStop>),
    /// `check` or `fix` over exactly one scope.
    Direct {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
        /// Whether the whole repository was selected with `--all`.
        all: bool,
        /// Selected policy IDs,
        ///  first occurrence order,
        ///  without repeats;
        ///  not yet validated.
        policies: Vec<String>,
        /// Pathspecs after `--`,
        ///  in order,
        ///  as raw bytes.
        pathspecs: Vec<OsString>,
    },
}

/// What:
///  Why a management invocation was refused.
/// Why:
///   Each refusal has its own remedy,
///  so each has its own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagementRefusal = 'usage' | 'pathspecs-before-separator' | 'scope-required';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ManagementRefusal {
    /// Unknown command,
    ///  unknown option,
    ///  missing option value or stray argument.
    Usage,
    /// A pathspec appeared before `--`;
    ///  `fix` tells which direct command.
    PathspecsBeforeSeparator {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
    },
    /// Neither or both of `--all` and pathspecs were given.
    ScopeRequired {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
    },
}

/// What:
///  Report whether a token starts an option rather than naming a path.
/// Why:
///   As in Git,
///  a lone `-` is a positional,
///  and anything else dash-led is an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOptionToken(token: string): boolean { return token.startsWith('-') && token !== '-'; }
/// ```
fn is_option_token(token: &OsString) -> bool {
    // `&[u8]` borrows the token's raw bytes (`u8` is one byte).
    let bytes: &[u8] = token.as_encoded_bytes();
    return bytes.starts_with(b"-") && bytes != b"-";
}

/// What:
///  Parse a retired command's remaining arguments.
///       `&[OsString]` borrows the arguments after the command name.
///       `Result<T, E>` is "value or error":
///  `Ok(...)` or `Err(...)`.
/// Why:
///   The accepted forms are the ones the commands had:
///  `trust` takes `--yes` and
///       `--help`/`-h`;
///  `untrust` and `status` take nothing.
///  A lone `--` ends options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRetired(command: RetiredCommand, rest: string[]): ManagementAction;
/// ```
fn parse_retired(
    command: RetiredCommand,
    rest: &[OsString],
) -> Result<ManagementAction, ManagementRefusal> {
    // `mut` allows the flags to be set while scanning.
    let mut help: bool = false;
    let mut terminated: bool = false;
    // `for token in rest` borrows each argument in order.
    for token in rest {
        if terminated {
            // What: `Err(...)` is the failure variant; `return` leaves early.
            // Why:  These commands never took positional arguments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return MANAGEMENT_REFUSED;
            // ```
            return Err(ManagementRefusal::Usage);
        }
        if token == "--" {
            terminated = true;
        } else if command == RetiredCommand::Trust && (token == "--help" || token == "-h") {
            help = true;
        } else if command == RetiredCommand::Trust && token == "--yes" {
            // Noninteractive consent has nothing left to consent to; it is accepted and ignored.
            continue;
        } else {
            return Err(ManagementRefusal::Usage);
        }
    }
    // `Ok(...)` is the success variant carrying the understood action.
    return Ok(ManagementAction::Retired {
        command,
        help,
    });
}

/// What:
///  Add one selected policy ID to the list,
///  once.
///  `&mut Vec<String>` lends the list
///       for writing;
///  `&[u8]` borrows the value's raw bytes;
///  `Result<(), ManagementRefusal>`
///       is "nothing,
///  or a refusal".
/// Why:
///   A separated value and an attached value are recorded the same way:
///  policy IDs are
///       ASCII names,
///  so other bytes can never name a policy,
///  and a repeated ID counts once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordPolicy(policies: string[], value: Uint8Array): void { const id = decodeUtf8OrRefuse(value); if (!policies.includes(id)) policies.push(id); }
/// ```
fn record_policy(
    policies: &mut Vec<String>,
    value: &[u8],
) -> Result<(), ManagementRefusal> {
    // What: `let Ok(text) = ... else { ... };` keeps valid UTF-8 or exits.
    // Why:  Bytes that are not text cannot be a policy ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = decodeUtf8OrRefuse(value);
    // ```
    let Ok(id) = std::str::from_utf8(value) else {
        return Err(ManagementRefusal::Usage);
    };
    let owned: String = String::from(id);
    // `.contains(&owned)` borrows the new ID to keep only its first occurrence.
    if !policies.contains(&owned) {
        policies.push(owned);
    }
    // `Ok(())` is success carrying nothing.
    return Ok(());
}

/// What:
///  Parse `check` or `fix` arguments in one forward pass.
///       `&[OsString]` borrows the arguments after the command word.
/// Why:
///   `--policy` takes its next argument (or an attached `=value`) even when that
///       value starts with a dash;
///  everything after `--` is a pathspec.
///  A pathspec
///       before `--` is refused so a mistyped option can never become a path,
///  and the
///       two scopes are mutually exclusive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDirect(fix: boolean, rest: string[]): ManagementAction;
/// ```
fn parse_direct(
    fix: bool,
    rest: &[OsString],
) -> Result<ManagementAction, ManagementRefusal> {
    let mut all: bool = false;
    // `Vec::<String>::new()` is an empty owned list; `mut` allows pushing.
    let mut policies: Vec<String> = Vec::<String>::new();
    let mut pathspecs: Vec<OsString> = Vec::<OsString>::new();
    let mut terminated: bool = false;
    let mut pathspec_before_separator: bool = false;
    // True while the token being visited is the value of the `--policy` before it.
    let mut is_policy_value: bool = false;
    // `for token in rest` borrows each argument once, in order, so the scan always ends.
    for token in rest {
        if is_policy_value {
            is_policy_value = false;
            // A trailing `?` returns the refusal to our caller, or continues.
            record_policy(&mut policies, token.as_encoded_bytes())?;
            continue;
        }
        if terminated {
            // `.clone()` copies the pathspec bytes into the owned result.
            pathspecs.push(token.clone());
            continue;
        }
        if token == "--" {
            terminated = true;
            continue;
        }
        if !is_option_token(token) {
            pathspec_before_separator = true;
            continue;
        }
        if token == "--all" {
            all = true;
            continue;
        }
        // The policy value is the next argument, or attached after `--policy=`.
        if token == "--policy" {
            is_policy_value = true;
            continue;
        }
        // `let Some(x) = ... else { ... };` unwraps the attached value or refuses the option.
        let Some(attached) = token.as_encoded_bytes().strip_prefix(b"--policy=") else {
            return Err(ManagementRefusal::Usage);
        };
        record_policy(&mut policies, attached)?;
    }
    // `--policy` was the last argument: its value is missing.
    if is_policy_value {
        return Err(ManagementRefusal::Usage);
    }
    if pathspec_before_separator {
        return Err(ManagementRefusal::PathspecsBeforeSeparator {
            fix,
        });
    }
    if all == !pathspecs.is_empty() {
        return Err(ManagementRefusal::ScopeRequired {
            fix,
        });
    }
    return Ok(ManagementAction::Direct {
        fix,
        all,
        policies,
        pathspecs,
    });
}

/// What:
///  Parse the arguments after `git monochromatic-git-policy-cli` into one action or refusal.
/// Why:
///   The leading command name selects one grammar,
///  so an invocation naming two
///       commands is refused for its stray argument rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseManagementArguments(args: string[]): ManagementAction;
/// ```
pub fn parse_management_arguments(
    arguments: &[OsString]
) -> Result<ManagementAction, ManagementRefusal> {
    // What: `let Some(name) = arguments.first() else { ... };` unwraps the command name.
    // Why:  A bare `git monochromatic-git-policy-cli` names no command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [name, ...rest] = args; if (name === undefined) return MANAGEMENT_REFUSED;
    // ```
    let Some(name) = arguments.first() else {
        return Err(ManagementRefusal::Usage);
    };
    // `&arguments[1..]` borrows every argument after the first.
    let rest: &[OsString] = &arguments[1..];
    if name == "--help" || name == "-h" {
        if !rest.is_empty() {
            return Err(ManagementRefusal::Usage);
        }
        return Ok(ManagementAction::Help);
    }
    if name == "trust" {
        return parse_retired(RetiredCommand::Trust, rest);
    }
    if name == "untrust" {
        return parse_retired(RetiredCommand::Untrust, rest);
    }
    if name == "status" {
        return parse_retired(RetiredCommand::Status, rest);
    }
    // `doctor` takes no options or scope, so any stray argument is a usage error.
    if name == "doctor" {
        if !rest.is_empty() {
            return Err(ManagementRefusal::Usage);
        }
        return Ok(ManagementAction::Doctor);
    }
    if name == "migrate-to-subvolume" {
        return Ok(ManagementAction::MigrateToSubvolume(
            parse_migrate_arguments(rest),
        ));
    }
    if name == "convert-worktree-to-subvolume" {
        return Ok(ManagementAction::ConvertWorktree(parse_convert_arguments(
            rest,
        )));
    }
    if name == "service" {
        return match rest {
            [word] if word == "status" => Ok(ManagementAction::ServiceStatus),
            [word] if word == "settle-earlier-batches" => {
                Ok(ManagementAction::SettleEarlierBatches)
            }
            [word] if word == "stop-units-of-removed-worktrees" => {
                Ok(ManagementAction::StopUnitsOfRemovedWorktrees)
            }
            _ => Err(ManagementRefusal::Usage),
        };
    }
    if name == "kept-references" {
        return match rest {
            [] => Ok(ManagementAction::KeptReferences {
                prune: false,
            }),
            [option] if option == "--prune" => Ok(ManagementAction::KeptReferences {
                prune: true,
            }),
            _ => Err(ManagementRefusal::Usage),
        };
    }
    // The two ZFS route words read their own operands, so a wrong word inside them answers the
    // condition's own sentence and status rather than the namespace's usage.
    if name == CANCEL_COMMAND_WORD {
        return Ok(ManagementAction::CancelWorktreeRemoval(
            parse_cancel_arguments(rest),
        ));
    }
    if name == SETTLE_COMMAND_WORD {
        return Ok(ManagementAction::SettleWorktreeCloneRecord(
            parse_settling_arguments(rest),
        ));
    }
    if name == "check" {
        return parse_direct(false, rest);
    }
    if name == "fix" {
        return parse_direct(true, rest);
    }
    return Err(ManagementRefusal::Usage);
}

/// Where Git's own global options leave the subcommand, which is where a namespace word sits.
use crate::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
/// The wrapper-only control tokens before the subcommand, which this reader takes out before it reads a namespace word.
use crate::wrapper_controls::{
    Controls,
    no_controls,
    strip_global_controls,
};
/// Both spellings of the namespace word: `current` is `monochromatic-git-policy-cli` and `earlier` is the retired `cli-git`.
use crate::wrapper_names_old_and_new::COMMAND_WORD;
/// Grammar controls stay out of the release executable.
/// What:
///  `fn asks_for_the_namespace_help(arguments: &[OsString]) -> bool` answers whether these words, which are the arguments
///  after the program's own name, are the namespace word followed by the namespace's own help request,
///  whose whole answer is a constant compiled into the program.
///  `&[OsString]` is a borrowed list this function neither owns nor changes; the sibling `Vec<OsString>` is owned, and
///  borrowing is what lets the caller keep its arguments after the call.
///  `bool` is `true` or `false`; the sibling `Option<()>` would carry no more.
/// Why:
///  The wrapper's start makes its pass over the repository's lock files before it plans an invocation, and that pass walks
///  every folder of the Git directory tree:
///  measured 2026-11-29 on this machine, one `git monochromatic-git-policy-cli --help` cost 1163.3 ms inside this checkout
///  and 5.1 ms in a folder outside any repository, with 5,093 directory reads against 3
///  (`doc/troubleshooting/pi-run-starts-that-ended-without-a-run-2026-11-26.md`,
///  "A start refused because the wrapper answered slowly").
///  So the one question whose answer is a constant skips that pass,
///  and this answer is what tells it apart from every command that reads the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asksForTheNamespaceHelp(arguments: OsString[]): boolean {
///   const { clean } = stripGlobalControls(arguments);
///   const layout = globalLayout(clean);
///   if (layout.outcome !== 'command') return false;
///   const words = clean.slice(layout.prefixLen);
///   const isNamespace = words[0] === COMMAND_WORD.current || words[0] === COMMAND_WORD.earlier;
///   if (!isNamespace) return false;
///   return parseManagementArguments(words.slice(1)).kind === 'help';
/// }
/// ```
pub(crate) fn asks_for_the_namespace_help(arguments: &[OsString]) -> bool {
    // What: `no_controls()` is the record of the wrapper-only tokens with nothing asked for yet, and `mut` is what lets the
    //  reader below fill it. A record rather than a list because each token means something to a later policy.
    // Why:  The reader needs a record to write into, and this call has nothing else to say about the tokens it removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let controls: Controls = noControls();
    // ```
    let mut controls: Controls = no_controls();
    // What: `strip_global_controls` borrows the arguments read-only and answers the words with those tokens removed, as a
    //  `Vec<OsString>` this function owns.
    // Why:  Git's own reading stops at those tokens, so the namespace word has to be looked for behind them or it is hidden
    //  from this answer and the pass runs where it need not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clean: OsString[] = stripGlobalControls(arguments, controls);
    // ```
    let clean: Vec<OsString> = strip_global_controls(arguments, &mut controls);
    // What: `global_layout` borrows the cleaned words and answers where the subcommand starts.
    // Why:  The namespace word is a subcommand, so its position is whatever Git's own global options leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout: GlobalLayout = globalLayout(clean);
    // ```
    let layout: GlobalLayout = global_layout(clean.as_slice());
    // What: `GlobalOutcome::Command` is the variant that says the words name a subcommand, and `!=` compares the two
    //  variants because the enum derives `PartialEq`.
    // Why:  A `--version` or a bare `-C` without a command reaches no namespace word, so answering `true` would skip the
    //  pass for an invocation that is about to run Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout.outcome !== 'command') return false;
    // ```
    if layout.outcome != GlobalOutcome::Command {
        return false;
    }
    // What: `clean.get(a..)` borrows the words from the subcommand on as an `Option<&[OsString]>`, and
    //  `unwrap_or_default()` answers an empty borrowed slice where the range runs past the end.
    // Why:  The words this answer is about start at the subcommand, so the borrowing keeps the list and its positions
    //  together instead of counting again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: OsString[] = clean.slice(layout.prefixLen) ?? [];
    // ```
    let words: &[OsString] = clean.get(layout.prefix_len..).unwrap_or_default();
    // What: `.first()` borrows the list's first word as an `Option<&OsString>`, and `let ... else` runs the block after the
    //  `else` where that answer is `None`.
    // Why:  A subcommand the layout found is at least one word, and a list with none cannot be the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = words[0];
    // if (namespace === undefined) return false;
    // ```
    let Some(namespace) = words.first() else {
        return false;
    };
    // What: `*namespace == COMMAND_WORD.current` compares the operating-system text with the plain text whatever bytes the
    //  argument holds (`*` reads the borrowed word's own value), and `||` is "either spelling".
    // Why:  Any other subcommand reaches Git or a policy, which reads the repository, so the pass must run for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isNamespace: boolean = namespace === COMMAND_WORD.current || namespace === COMMAND_WORD.earlier;
    // if (!isNamespace) return false;
    // ```
    let is_namespace: bool =
        (*namespace == COMMAND_WORD.current) || (*namespace == COMMAND_WORD.earlier);
    if !is_namespace {
        return false;
    }
    // What: `words.get(1..)` borrows every word after the namespace word, which is what this file's grammar reads.
    // Why:  The grammar is the crate's one list of help spellings, so the words it reads are the words after the namespace
    //  word and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest: OsString[] = words.slice(1);
    // ```
    let rest: &[OsString] = words.get(1..).unwrap_or_default();
    // What: `if let Ok(ManagementAction::Help) = ...` runs the block only when the grammar answers help; every other answer,
    //  a refusal included, falls to the `return false` after it.
    // Why:  A word after the help flag is refused by this same grammar without touching a repository, and a command word such
    //  as `check` reads one, so both must keep the pass rather than be guessed at here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parseManagementArguments(rest).kind === 'help') return true;
    // return false;
    // ```
    if let Ok(ManagementAction::Help) = parse_management_arguments(rest) {
        return true;
    }
    return false;
}

/// Grammar controls stay out of the release executable.
#[cfg(test)]
#[path = "management_arguments_tests.rs"]
mod tests;
