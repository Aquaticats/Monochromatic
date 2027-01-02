//! What:
//!     The shared option builders and the options several commands take,
//!     each declared once.
//! Why:
//!     `create`,
//!     `run`,
//!     `sizes` and `run-commit` share options,
//!     and one declaration keeps their value names and sentences from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-parsers-cmds.ts: option parsers shared by the subcommands.
//! ```

/// Import `Arg` (one option or positional),
/// `Command` (one command line),
/// and the actions the declarations use.
/// What:
///     `ArgAction::Append` takes a value more than once,
///     `ArgAction::Help` prints the enclosing command's help,
///     and `ArgAction::SetTrue` marks a flag that takes no value.
///     Their sibling `ArgAction::Set` is clap's default for a one-value option.
/// Why:
///     Every option of every command is one of these shapes,
///     and `Help` lets clap stop on `--help` before its required checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { argument, command, flag, option } from '@optique/core/primitives';
/// ```
use clap::ArgAction::{
    Append,
    Help,
    SetTrue,
};
/// Import `Arg` and `Command`,
/// the two clap builder types used here.
/// What:
///     `Arg` describes one option or positional and `Command` describes a command line.
///     Their sibling `ArgMatches` holds parsed values,
/// which this program never reads.
/// Why:
///     These declarations are all the program builds,
/// since every call but help is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { argument, command, flag, option } from '@optique/core/primitives';
/// ```
use clap::{
    Arg,
    Command,
};

/// What:
///     The options that stand before every command,
///     repeated after each command's own help.
/// Why:
///     The footer names every backend and the two flags that are stripped before parsing,
///     and it is the same sentence in both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HELP_FOOTER = `Pass --verbose ...`;
/// ```
pub(crate) const HELP_FOOTER: &str = "Pass --verbose before the subcommand to enable debug logging. Pass --backend <auto|aws|beam|beam-container|gcloud|gcloud-run|hetzner|hyper-v|libvirt|ovh|podman|utm|windows-sandbox> (or set MVM_BACKEND) to name the backend. There is no default. A branch scan with --live-listing and spot-providers need no backend.";

/// The least `--vcpus` and `--memory` values today's parser accepts.
/// What:
///     `MINIMUM_COUNT` is `1`,
///     copied from `MINIMUM_VCPUS` and `MINIMUM_MEMORY_GIB` in `package/mvm/cli/src/backend/size-request.ts`.
///     Its sibling `MINIMUM_QUOTA_WAIT_SECONDS` is zero.
/// Why:
///     Clap checks the same lower bound today's parser does before a call starts Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_COUNT = 1;
/// ```
pub(crate) const MINIMUM_COUNT: u64 = 1;

/// The least `--quota-wait-seconds` value today's parser accepts.
/// What:
///     `MINIMUM_QUOTA_WAIT_SECONDS` is `0`,
///     the bound today's parser states.
/// Why:
///     Clap checks the same lower bound today's parser does before a call starts Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_QUOTA_WAIT_SECONDS = 0;
/// ```
pub(crate) const MINIMUM_QUOTA_WAIT_SECONDS: u64 = 0;

/// The largest whole number today's parser accepts as an integer option.
/// What:
///     `MAX_SAFE_INTEGER` is `2^53 - 1`,
///     the largest integer JavaScript's `Number` holds exactly,
///     which today's integer parser requires.
///     Its sibling `i64::MAX` is wider and would accept a number today's parser refuses.
/// Why:
///     Clap's range parser must refuse a number above JavaScript's safe range too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SAFE_INTEGER = 2 ** 53 - 1;
/// ```
const MAX_SAFE_INTEGER: u64 = (1_u64 << 53) - 1;

/// The words `--rental` accepts,
/// copied from `RENTAL_KINDS` in `package/mvm/cli/src/backend/rental-kind.ts`.
/// What:
///     `RENTAL_KINDS` is the slice of the two rental words,
///     `spot` and `on-demand`,
///     in the order today's parser lists them.
///     Its sibling `&str` would hold only the first word.
/// Why:
///     Clap offers exactly the words today's value parser accepts,
///     in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTAL_KINDS = ['spot', 'on-demand'] as const;
/// ```
pub(crate) const RENTAL_KINDS: &[&str] = &["spot", "on-demand"];

/// What:
///     `fn rental_option() -> Arg` builds the `--rental KIND` option shared by `create`,
///     `run`,
///     `run-commit` and `sizes`.
/// Why:
///     One declaration keeps the help sentence,
///     value name and allowed words of the four commands the same as today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rental = option('--rental', choice(RENTAL_KINDS, { metavar: 'KIND' }), { description: message`...` });
/// ```
pub(crate) fn rental_option() -> Arg {
    // What: `choice_option` builds the long option with its value name, allowed words and sentence.
    // Why:  the four commands share one declaration, so their help cannot drift apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return choice_option('rental', 'KIND', RENTAL_KINDS, 'Rent only a machine billed this way: ...');
    // ```
    return choice_option(
        "rental",
        "KIND",
        RENTAL_KINDS,
        "Rent only a machine billed this way: spot is spare capacity the provider may take back, on-demand is a machine it keeps; omitted keeps today's order at every place; a place with no such machine free refuses as it does for lack of room and --backend auto moves on, while a backend that rents nothing refuses when named alone",
    );
}

/// What:
///     `fn no_spot_option() -> Arg` builds the `--no-spot` flag shared by `create`,
///     `run`,
///     `run-commit` and `sizes`.
/// Why:
///     One declaration keeps the help sentence of the four commands the same as today's parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noSpot = flag('--no-spot', { description: message`...` });
/// ```
pub(crate) fn no_spot_option() -> Arg {
    // What: `flag_option` builds the long flag with its sentence.
    // Why:  the four commands share one declaration, so their help cannot drift apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flagOption("no-spot", "Rent a machine the provider keeps ...");
    // ```
    return flag_option(
        "no-spot",
        "Rent a machine the provider keeps and does not take back, the same as --rental on-demand; refused beside --rental spot, which asks for spare capacity the provider may take back",
    );
}

/// What:
///     `fn value_option(name: &'static str, value_name: &'static str, help: &'static str) -> Arg` builds a long option that takes one value.
/// Why:
///     Every option without choices,
///     a default or a repeat has this shape.
///     The `&'static str` type is borrowed text that lives for the whole program;
///     its sibling `String` would own memory clap's builder does not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueOption = (name: string, valueName: string, help: string) => option(`--${name}`, string({ metavar: valueName }), { description: message`${help}` });
/// ```
pub(crate) fn value_option(
    name: &'static str,
    value_name: &'static str,
    help: &'static str,
) -> Arg {
    // What: `Arg::new(name)` starts an argument whose id is the option word without dashes.
    // Why:  `.long` adds the dashes and `.value_name` and `.help` carry the two texts,
    //       and `.allow_hyphen_values(true)` keeps a value that starts with a dash,
    //       as today's parser does for every option value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return option(`--${name}`, string({ metavar: valueName }), { description: help });
    // ```
    return Arg::new(name)
        .long(name)
        .value_name(value_name)
        .allow_hyphen_values(true)
        .help(help);
}

/// Build a long option whose value is a whole number at or above `minimum` and within JavaScript's safe range.
/// What:
///     `fn ranged_integer_option` uses clap's own range parser instead of a hand-written check.
/// Why:
///     Clap then refuses a missing number,
///     an out-of-range number and a non-number with its own message naming the option,
///     value and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rangedIntegerOption = (name, valueName, help, minimum) => valueOption(name, valueName, help).valueParser(clap.integer({ min: minimum, max: MAX_SAFE_INTEGER }));
/// ```
pub(crate) fn ranged_integer_option(
    name: &'static str,
    value_name: &'static str,
    help: &'static str,
    minimum: u64,
) -> Arg {
    // What: `.value_parser(...)` swaps the plain string parser for clap's ranged unsigned-integer parser.
    // Why:  clap checks the range while parsing and names the bad value in its own error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return valueOption(name, valueName, help).valueParser(clap.integer({ min: minimum, max: MAX_SAFE_INTEGER }));
    // ```
    return value_option(name, value_name, help)
        .value_parser(clap::value_parser!(u64).range(minimum..=MAX_SAFE_INTEGER));
}

/// What:
///     `fn flag_option(name: &'static str, help: &'static str) -> Arg` builds a long boolean flag.
/// Why:
///     Flags such as `--stdin` and `--only-what-changed` must not look for a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const flagOption = (name: string, help: string) => flag(`--${name}`, { description: message`${help}` });
/// ```
pub(crate) fn flag_option(
    name: &'static str,
    help: &'static str,
) -> Arg {
    // What: `.action(SetTrue)` makes the option take no value and default to false.
    // Why:  a flag never consumes the next word, even when that word is `--help`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flag(`--${name}`, { description: help });
    // ```
    return Arg::new(name).long(name).action(SetTrue).help(help);
}

/// What:
///     `fn choice_option(name: &'static str, value_name: &'static str, choices: &'static [&'static str], help: &'static str) -> Arg` builds a long option whose allowed values are the slice of words.
/// Why:
///     `--network`,
///     `--screen`,
///     `--needs-vm`,
///     `--by` and `--system` each accept named words.
///     The slice is borrowed text;
///     its sibling `Vec` would own copies of words fixed at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const choiceOption = (name, valueName, choices, help) => option(`--${name}`, choice(choices, { metavar: valueName }), { description: message`${help}` });
/// ```
pub(crate) fn choice_option(
    name: &'static str,
    value_name: &'static str,
    choices: &'static [&'static str],
    help: &'static str,
) -> Arg {
    // What: `choices.to_vec()` copies the borrowed slice into an owned `Vec` so clap can turn it into a value parser.
    // Why:  clap's `ValueParser` conversion takes an array or a `Vec`, not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return option(`--${name}`, choice([...choices], { metavar: valueName }), { description: help });
    // ```
    // What: `.allow_hyphen_values(true)` keeps a word starting with a dash as this option's value,
    // as today's parser does for every option value.
    // Why:  a value such as `--bogus` after `--prefix` is a value, not another option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return option(`--${name}`, choice([...choices], { metavar: valueName }), { description: help });
    // ```
    return Arg::new(name)
        .long(name)
        .value_name(value_name)
        .allow_hyphen_values(true)
        .value_parser(choices.to_vec())
        .help(help);
}

/// What:
///     `fn required_argument(id: &'static str, value_name: &'static str) -> Arg` builds a positional word every call must write.
/// Why:
///     A command such as `shell NAME` cannot run without that word.
///     `id` names it inside clap;
///     its sibling `value_name` is the word help shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requiredArgument = (id: string, valueName: string) => argument(string({ metavar: valueName }));
/// ```
pub(crate) fn required_argument(
    id: &'static str,
    value_name: &'static str,
) -> Arg {
    // What: `.value_name(value_name)` shows the placeholder and `.required(true)` marks the word mandatory.
    // Why:  clap's help shows the angle-bracketed name and its usage line lists what a call must give.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return argument(string({ metavar: valueName }));
    // ```
    return Arg::new(id).value_name(value_name).required(true);
}

/// What:
///     `fn optional_argument(id: &'static str, value_name: &'static str) -> Arg` builds a positional word a call may leave out.
/// Why:
///     `destroy NAME` and `destroy --all` are two forms of one command,
///     so the word stays optional.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const optionalArgument = (id: string, valueName: string) => argument(string({ metavar: valueName }));
/// ```
pub(crate) fn optional_argument(
    id: &'static str,
    value_name: &'static str,
) -> Arg {
    // What: `.required(false)` lets a call omit the word.
    // Why:  either `--all` or a word names the machines a destroy ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return argument(string({ metavar: valueName }));
    // ```
    return Arg::new(id).value_name(value_name).required(false);
}

/// What:
///     `fn repeated_argument(id: &'static str, value_name: &'static str) -> Arg` builds a positional word that may stand zero or more times.
/// Why:
///     `exec`,
///     `run` and `run-commit` take the guest's words after `--`,
///     one word or several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repeatedArgument = (id: string, valueName: string) => multiple(argument(string({ metavar: valueName })));
/// ```
pub(crate) fn repeated_argument(
    id: &'static str,
    value_name: &'static str,
) -> Arg {
    // What: `.action(Append)` collects repeated words and `.num_args(0..)` allows none.
    // Why:  a `run` call may give no words, and `exec` may give one word or several.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return multiple(argument(string({ metavar: valueName })));
    // ```
    return Arg::new(id)
        .value_name(value_name)
        .action(Append)
        .num_args(0..);
}

/// What:
///     `fn subcommand(name: &'static str) -> Command` starts a subcommand with clap's generated help and version flags turned off and one hidden `--help` flag added.
/// Why:
///     Today's program prints help for `--help` alone and refuses `-h`,
///     `help` and `--version`,
///     so the Rust program must hand those over instead of answering them.
///     Its sibling `Command::new` alone would also accept `-h`,
///     `--version` and a `help` subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subcommand = (name: string) => new Command(name).disableHelpFlag().addHelpOption({ long: '--help', hidden: true });
/// ```
pub(crate) fn subcommand(name: &'static str) -> Command {
    // What: `.disable_help_flag(true)` and `.disable_version_flag(true)` remove clap's generated options.
    // Why:  clap would otherwise answer `-h` and `--version` itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.disableHelpFlag = true; command.disableVersionFlag = true;
    // ```
    return Command::new(name)
        .disable_help_flag(true)
        .disable_version_flag(true)
        // What: `Arg::new("help")` adds the long help word with the Help action and hides it from the list.
        // Why:  today's subcommand help lists no `--help` entry, yet `mvm <command> --help` answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.arg(flag('--help', { hidden: true }));
        // ```
        .arg(Arg::new("help").long("help").action(Help).hide(true));
}

/// What:
///     `fn all_option() -> Arg` builds `--all` with its value name and sentence once,
///     shared by `destroy`,
///     `rm`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const all_option = () => option('--all', string({ metavar: '' }), { description: message`...` });
/// ```
pub(crate) fn all_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flag_option("all", "Destroy the machines of one round; write --prefix to name that round, or --no-enforce-one-round to end every managed VM");
    // ```
    return flag_option(
        "all",
        "Destroy the machines of one round; write --prefix to name that round, or --no-enforce-one-round to end every managed VM",
    );
}

/// What:
///     `fn destroy_prefix_option() -> Arg` builds `--prefix` for `destroy` and `rm`,
///     naming the round an `--all` sweep ends.
/// Why:
///     The value name and sentence stay in one function shared by both commands,
///     and the sentence differs from `list`'s `--prefix` because this one ends machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destroy_prefix_option = () => option('--prefix', string({ metavar: 'PREFIX' }), { description: message`...` });
/// ```
pub(crate) fn destroy_prefix_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("prefix", "PREFIX", "With --all, end only the machines whose name begins this round's own prefix, as yd-, with or without mvm- in front");
    // ```
    return value_option(
        "prefix",
        "PREFIX",
        "With --all, end only the machines whose name begins this round's own prefix, as yd-, with or without mvm- in front",
    );
}

/// What:
///     `fn no_enforce_one_round_option() -> Arg` builds `--no-enforce-one-round`
///     shared by `destroy` and `rm`.
/// Why:
///     The flag lets an `--all` sweep end every machine on purpose,
///     and one function keeps its sentence the same on both commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const no_enforce_one_round_option = () => flag('--no-enforce-one-round', { description: message`...` });
/// ```
pub(crate) fn no_enforce_one_round_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence stays in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flag_option("no-enforce-one-round", "With --all, end every managed VM even though no prefix names one round");
    // ```
    return flag_option(
        "no-enforce-one-round",
        "With --all, end every managed VM even though no prefix names one round",
    );
}

/// What:
///     `fn by_option() -> Arg` builds `--by` with its value name and sentence once,
///     shared by `destroy`,
///     `rm`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const by_option = () => option('--by', string({ metavar: 'READING' }), { description: message`...` });
/// ```
pub(crate) fn by_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return choice_option("by", "READING", &["id", "name", "run-name"], "Which reading the one word of a destroy takes: id, the machine's provider identifier, which only the OVHcloud backend reads; name, every machine the project's listing holds under that name on OVHcloud and the one machine of that name on every other backend; or run-name, every Google Cloud machine a run-commit of that name made, which only the Google Cloud backend reads. With no --by, a word that fits one reading is read that way, and a word that is both a machine's name and another machine's identifier is refused with the two commands that settle it");
    // ```
    return choice_option(
        "by",
        "READING",
        &["id", "name", "run-name"],
        "Which reading the one word of a destroy takes: id, the machine's provider identifier, which only the OVHcloud backend reads; name, every machine the project's listing holds under that name on OVHcloud and the one machine of that name on every other backend; or run-name, every Google Cloud machine a run-commit of that name made, which only the Google Cloud backend reads. With no --by, a word that fits one reading is read that way, and a word that is both a machine's name and another machine's identifier is refused with the two commands that settle it",
    );
}

/// What:
///     `fn from_option() -> Arg` builds `--from` with its value name and sentence once,
///     shared by `create`,
///     `run`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const from_option = () => option('--from', string({ metavar: 'SOURCE' }), { description: message`...` });
/// ```
pub(crate) fn from_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("from", "SOURCE", "Clone from an existing VM instead of creating fresh; a clone keeps the source's size, so --vcpus and --memory are refused beside it");
    // ```
    return value_option(
        "from",
        "SOURCE",
        "Clone from an existing VM instead of creating fresh; a clone keeps the source's size, so --vcpus and --memory are refused beside it",
    );
}

/// What:
///     `fn image_option() -> Arg` builds `--image` with its value name and sentence once,
///     shared by `create`,
///     `run`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const image_option = () => option('--image', string({ metavar: 'IMAGE' }), { description: message`...` });
/// ```
pub(crate) fn image_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("image", "IMAGE", "Image to use: ubuntu (default), fedora, alpine, windows, windows-desktop, windows-plain, windows-desktop-plain, reactos, or a custom template name; windows and windows-desktop carry the repository's dev tools, windows-plain and windows-desktop-plain are the plain Windows templates without them, windows-desktop is Windows Server 2025 Standard Evaluation with Desktop Experience, and reactos is the newest 64-bit nightly build of ReactOS's master branch, installed the first time a create finds it");
    // ```
    return value_option(
        "image",
        "IMAGE",
        "Image to use: ubuntu (default), fedora, alpine, windows, windows-desktop, windows-plain, windows-desktop-plain, reactos, or a custom template name; windows and windows-desktop carry the repository's dev tools, windows-plain and windows-desktop-plain are the plain Windows templates without them, windows-desktop is Windows Server 2025 Standard Evaluation with Desktop Experience, and reactos is the newest 64-bit nightly build of ReactOS's master branch, installed the first time a create finds it",
    );
}

/// What:
///     `fn location_option() -> Arg` builds `--location` with its value name and sentence once,
///     shared by `create`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const location_option = () => option('--location', string({ metavar: 'LOCATION' }), { description: message`...` });
/// ```
pub(crate) fn location_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("location", "LOCATION", "Use Hetzner locations (fsn1,nbg1), exact OVHcloud project region names (BHS5,GRA11), or Google Cloud zones or regions in order. Defaults to the Hetzner EU locations or the project’s available OVHcloud regions. The libvirt backend ignores this option.");
    // ```
    return value_option(
        "location",
        "LOCATION",
        "Use Hetzner locations (fsn1,nbg1), exact OVHcloud project region names (BHS5,GRA11), or Google Cloud zones or regions in order. Defaults to the Hetzner EU locations or the project’s available OVHcloud regions. The libvirt backend ignores this option.",
    );
}

/// What:
///     `fn disk_option() -> Arg` builds `--disk-gib` with its value name and sentence once,
///     shared by `create` and `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const diskOption = () => option('--disk-gib', string({ metavar: 'GIB' }), { description: message`...` });
/// ```
pub(crate) fn disk_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ranged_integer_option("disk-gib", "GIB", "Least disk the machine may have, in gibibytes; machines on this computer, the Windows computer and the Mac, at Google Cloud and at Amazon get at least this much, and every other backend refuses it because it cannot choose a disk size", MINIMUM_COUNT);
    // ```
    return ranged_integer_option(
        "disk-gib",
        "GIB",
        "Least disk the machine may have, in gibibytes; machines on this computer, the Windows computer and the Mac, at Google Cloud and at Amazon get at least this much, and every other backend refuses it because it cannot choose a disk size",
        MINIMUM_COUNT,
    );
}

/// What:
///     `fn memory_option() -> Arg` builds `--memory` with its value name and sentence once,
///     shared by `create`,
///     `run`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memory_option = () => option('--memory', string({ metavar: 'GIB' }), { description: message`...` });
/// ```
pub(crate) fn memory_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("memory", "GIB", "Least memory the machine may have, in gibibytes; a libvirt guest gets exactly this much, the Hetzner backend takes the smallest server type with at least this much, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. On OVHcloud the number is compared with the number the catalogue lists for a size, and a size listed with 8 holds 8000 MiB (7.81 GiB), so ask for 9 for a full 8 GiB. Omit both this and --vcpus to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone leaves the vCPU floor unset");
    // ```
    return ranged_integer_option(
        "memory",
        "GIB",
        "Least memory the machine may have, in gibibytes; a libvirt guest gets exactly this much, the Hetzner backend takes the smallest server type with at least this much, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. On OVHcloud the number is compared with the number the catalogue lists for a size, and a size listed with 8 holds 8000 MiB (7.81 GiB), so ask for 9 for a full 8 GiB. Omit both this and --vcpus to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone leaves the vCPU floor unset",
        MINIMUM_COUNT,
    );
}

/// What:
///     `fn needs_vm_option() -> Arg` builds `--needs-vm` with its value name and sentence once,
///     shared by `create`,
///     `run`,
///     `run-commit`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needs_vm_option = () => option('--needs-vm', string({ metavar: 'NEED' }), { description: message`...` });
/// ```
pub(crate) fn needs_vm_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return choice_option("needs-vm", "NEED", &["own-kernel", "kernel-modules", "kvm", "graphics-card", "nested-podman", "container-kernel-missing-system-call"], "A need only a virtual machine meets, keeping the job on virtual machines instead of containers: own-kernel, kernel-modules, kvm, graphics-card, nested-podman or container-kernel-missing-system-call; repeat for more needs, and omit it to run in a container where a host offers one").action(Append);
    // ```
    return choice_option("needs-vm", "NEED", &["own-kernel", "kernel-modules", "kvm", "graphics-card", "nested-podman", "container-kernel-missing-system-call"], "A need only a virtual machine meets, keeping the job on virtual machines instead of containers: own-kernel, kernel-modules, kvm, graphics-card, nested-podman or container-kernel-missing-system-call; repeat for more needs, and omit it to run in a container where a host offers one").action(Append);
}

/// What:
///     `fn network_option() -> Arg` builds `--network` with its value name and sentence once,
///     shared by `create`,
///     `run`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const network_option = () => option('--network', string({ metavar: 'MODE' }), { description: message`...` });
/// ```
pub(crate) fn network_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return choice_option("network", "MODE", &["user", "none"], "Whether the guest gets a network device: user (the default) gives it QEMU user-mode networking (SLIRP) for outbound internet access, and none gives it no network device at all, so nothing inside it can reach a network while the guest agent, the serial console and the virtiofs share keep working; libvirt only, because a rented machine always has an interface the provider starts it with");
    // ```
    return choice_option(
        "network",
        "MODE",
        &["user", "none"],
        "Whether the guest gets a network device: user (the default) gives it QEMU user-mode networking (SLIRP) for outbound internet access, and none gives it no network device at all, so nothing inside it can reach a network while the guest agent, the serial console and the virtiofs share keep working; libvirt only, because a rented machine always has an interface the provider starts it with",
    );
}

/// What:
///     `fn keep_no_disk_option() -> Arg` builds `--keep-no-disk` with its sentence once,
///     shared by nothing else today.
/// Why:
///     The sentence lives here beside the other `run-commit` options,
///     so help and today's parser cannot drift apart;
///     its sibling would repeat the same declaration in the command builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keep_no_disk_option = () => flag('--keep-no-disk', { description: message`...` });
/// ```
pub(crate) fn keep_no_disk_option() -> Arg {
    // What: The command builder returns the flag this command's `.arg(...)` adds.
    // Why:  the sentence stays in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flag_option("keep-no-disk", "Leave no disk, snapshot or template of this run behind when it ends, including a machine taken away or a run ended early: the machine starts from a fresh disk of the day's image, and a provider that keeps nothing anyway accepts the option unchanged");
    // ```
    return flag_option(
        "keep-no-disk",
        "Leave no disk, snapshot or template of this run behind when it ends, including a machine taken away or a run ended early: the machine starts from a fresh disk of the day's image, and a provider that keeps nothing anyway accepts the option unchanged",
    );
}

/// What:
///     `fn no_run_report_option() -> Arg` builds `--no-run-report` with its value name and sentence once,
///     shared by `run`,
///     `run-commit`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const no_run_report_option = () => option('--no-run-report', string({ metavar: '' }), { description: message`...` });
/// ```
pub(crate) fn no_run_report_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flag_option("no-run-report", "Leave the run report lines off standard error and skip the guest measuring and record, for a caller that parses standard error or wants no measuring cost");
    // ```
    return flag_option(
        "no-run-report",
        "Leave the run report lines off standard error and skip the guest measuring and record, for a caller that parses standard error or wants no measuring cost",
    );
}

/// What:
///     `fn prefix_option() -> Arg` builds `--prefix` with its value name and sentence once,
///     shared by `list`,
///     `ls`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix_option = () => option('--prefix', string({ metavar: 'PREFIX' }), { description: message`...` });
/// ```
pub(crate) fn prefix_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("prefix", "PREFIX", "Show only the machines whose name begins this round's own prefix, as yd-, and count the machines of other rounds without naming them; a listing printed whole names machines other rounds rented");
    // ```
    return value_option(
        "prefix",
        "PREFIX",
        "Show only the machines whose name begins this round's own prefix, as yd-, and count the machines of other rounds without naming them; a listing printed whole names machines other rounds rented",
    );
}

/// What:
///     `fn quota_wait_seconds_option() -> Arg` builds `--quota-wait-seconds` with its value name and sentence once,
///     shared by `create`,
///     `run`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quota_wait_seconds_option = () => option('--quota-wait-seconds', string({ metavar: 'SECONDS' }), { description: message`...` });
/// ```
pub(crate) fn quota_wait_seconds_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("quota-wait-seconds", "SECONDS", "Longest a Beam or Google Cloud create refused by the account's quota waits for room before failing, in seconds; omitted waits until the provider accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal; ignored by other backends");
    // ```
    return ranged_integer_option(
        "quota-wait-seconds",
        "SECONDS",
        "Longest a Beam or Google Cloud create refused by the account's quota waits for room before failing, in seconds; omitted waits until the provider accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal; ignored by other backends",
        MINIMUM_QUOTA_WAIT_SECONDS,
    );
}

/// What:
///     `fn screen_option() -> Arg` builds `--screen` with its value name and sentence once,
///     shared by `create`,
///     `run`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const screen_option = () => option('--screen', string({ metavar: 'MODE' }), { description: message`...` });
/// ```
pub(crate) fn screen_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return choice_option("screen", "MODE", &["on", "off"], "Whether the guest gets a video card whose picture mvm screenshot saves: on by default for windows and reactos guests, off for Linux guests; libvirt only, and refused beside --from, because a clone keeps its source's setting");
    // ```
    return choice_option(
        "screen",
        "MODE",
        &["on", "off"],
        "Whether the guest gets a video card whose picture mvm screenshot saves: on by default for windows and reactos guests, off for Linux guests; libvirt only, and refused beside --from, because a clone keeps its source's setting",
    );
}

/// What:
///     `fn server_type_option() -> Arg` builds `--server-type` with its value name and sentence once,
///     shared by `create`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server_type_option = () => option('--server-type', string({ metavar: 'TYPE' }), { description: message`...` });
/// ```
pub(crate) fn server_type_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("server-type", "TYPE", "Server type: the Hetzner server type (e.g. cx23), the OVHcloud flavor name or id (e.g. b3-8), or the Google Cloud machine type (e.g. n4-highcpu-4); a size named here is made exactly as named, and no floor applies to it, so it cannot be combined with --vcpus or --memory; refused beside --from, where a clone's size is named by MVM_OVH_FLAVOR or MVM_HCLOUD_SERVER_TYPE; ignored by the libvirt backend");
    // ```
    return value_option(
        "server-type",
        "TYPE",
        "Server type: the Hetzner server type (e.g. cx23), the OVHcloud flavor name or id (e.g. b3-8), or the Google Cloud machine type (e.g. n4-highcpu-4); a size named here is made exactly as named, and no floor applies to it, so it cannot be combined with --vcpus or --memory; refused beside --from, where a clone's size is named by MVM_OVH_FLAVOR or MVM_HCLOUD_SERVER_TYPE; ignored by the libvirt backend",
    );
}

/// What:
///     `fn vcpus_option() -> Arg` builds `--vcpus` with its value name and sentence once,
///     shared by `create`,
///     `run`,
///     `sizes`.
/// Why:
///     One declaration keeps the commands' words and value name from drifting apart;
///     its sibling would repeat the same declaration in each command that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const vcpus_option = () => option('--vcpus', string({ metavar: 'COUNT' }), { description: message`...` });
/// ```
pub(crate) fn vcpus_option() -> Arg {
    // What: The command builder returns the option this command's `.arg(...)` adds.
    // Why:  the sentence and value name stay in this one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value_option("vcpus", "COUNT", "Fewest virtual CPUs the machine may have; a libvirt guest gets exactly this many, the Hetzner backend takes the smallest server type with at least this many, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. Omit both this and --memory to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone asks a rented machine for 2 GiB of memory for each vCPU, while libvirt and podman keep their own default memory");
    // ```
    return ranged_integer_option(
        "vcpus",
        "COUNT",
        "Fewest virtual CPUs the machine may have; a libvirt guest gets exactly this many, the Hetzner backend takes the smallest server type with at least this many, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. Omit both this and --memory to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone asks a rented machine for 2 GiB of memory for each vCPU, while libvirt and podman keep their own default memory",
        MINIMUM_COUNT,
    );
}
