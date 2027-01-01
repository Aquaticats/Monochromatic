//! What:
//! The verbs that answer a question another program asks,
//! such as the Git wrapper before it copies a checkout or commits a manifest,
//! and `forget`,
//! with which the same program says that a folder is gone.
//! Why:
//! They print for a program and not for a person,
//! they open no connection and only `forget` writes,
//! and the grammar of the verbs a person types stays in `verb_grammar.rs` within its line limit.

/// The parser and its arguments.
use clap::{
    Arg,
    ArgAction,
    Command,
};

/// Imports the `--global` flag from the sibling grammar module.
use super::verb_grammar::global_flag;

/// What:
/// The `leaves-out` verb:
/// the NUL-terminated relative paths of package and build state a copy may leave out.
/// Why:
/// The Git wrapper calls it before copying a checkout,
/// and both arguments are required because chromapm asks Git for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leavesOutCommand(): Command {
///   return new Command('leaves-out').about('...').requiredOption('--folder <FOLDER>').requiredOption('--tracked-paths <FILE>')
/// }
/// ```
pub(super) fn leaves_out_command() -> Command {
    return Command::new("leaves-out")
        .about("Print the NUL-terminated relative paths of package and build state a copy may leave out (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The checkout folder whose state is judged"),
        )
        .arg(
            Arg::new("tracked-paths")
                .long("tracked-paths")
                .required(true)
                .value_name("FILE")
                .help("A file holding the tracked paths, one NUL-terminated path each (the output of `git ls-files -z --full-name`)"),
        )
        .arg(
            Arg::new("whole-build-folders")
                .long("whole-build-folders")
                .action(ArgAction::SetTrue)
                .help("Name each Cargo build folder itself instead of the parts inside it, never one holding a tracked file"),
        );
}

/// What:
/// The `package-links` verb:
/// copies the package links of one folder into another.
/// Why:
/// The Git program's merge build folder calls it instead of knowing `node_modules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageLinksCommand(): Command {
///   return new Command('package-links').requiredOption('--folder <DESTINATION>').requiredOption('--from <SOURCE>').option('--leave-out <RELATIVE>')
/// }
/// ```
pub(super) fn package_links_command() -> Command {
    return Command::new("package-links")
        .about("Copy the package links another folder's packages hold into a destination folder.\nIt writes only below the destination, starts no program and leaves nothing in the account.")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("DESTINATION")
                .help("The destination folder the links are written into; it must not lie in the source or hold node_modules"),
        )
        .arg(
            Arg::new("from")
                .long("from")
                .required(true)
                .value_name("SOURCE")
                .help("The source folder whose node_modules and workspace packages' node_modules are copied"),
        )
        .arg(
            Arg::new("leave-out")
                .long("leave-out")
                .action(ArgAction::Append)
                .value_name("RELATIVE")
                .help("A source-relative path to leave out (repeatable)"),
        );
}

/// What:
/// The `catalog-specifiers` verb:
/// `--which` names the paths whose snapshot bytes the check wants,
/// and the plain call judges those framed bytes and prints one JSON finding per line.
/// Why:
/// The Git wrapper judges a commit snapshot rather than the folder's files,
/// so the folder is named here and all paths and content come on standard input;
/// chromapm reads pnpm-workspace.yaml and its catalog,
/// and the wrapper keeps none of that format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogSpecifiersCommand(): Command {
///   return new Command('catalog-specifiers').requiredOption('--folder <FOLDER>').option('--which').option('--unfinished').option('--all-tracked <FILE>');
/// }
/// ```
pub(super) fn catalog_specifiers_command() -> Command {
    return Command::new("catalog-specifiers")
        .about("Name the files the catalog-specifier check wants, or check package.json dependency specifiers from frames on standard input (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The workspace root the relative paths are named from; none of its files are read"),
        )
        .arg(
            Arg::new("which")
                .long("which")
                .action(ArgAction::SetTrue)
                .help("Read NUL-ended changed paths on standard input and print the NUL-ended paths whose content the check wants"),
        )
        .arg(
            Arg::new("unfinished")
                .long("unfinished")
                .action(ArgAction::SetTrue)
                .requires("which")
                .help("The changed paths are one step of a commit that is not whole: judge spelling only and want no workspace file"),
        )
        .arg(
            Arg::new("all-tracked")
                .long("all-tracked")
                .value_name("FILE")
                .requires("which")
                .help("A file of NUL-ended tracked paths, given on the second call when the workspace file changed"),
        );
}

/// What:
/// The `cache-folders` verb:
/// the cache,
/// store and build folders of uv,
/// Cargo and pnpm.
/// Why:
/// The Git wrapper's guard and the doctor read them as a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheFoldersCommand(): Command {
///   return new Command('cache-folders').about('...').option('--folder <FOLDER>')
/// }
/// ```
pub(super) fn cache_folders_command() -> Command {
    return Command::new("cache-folders")
        .about("Print each package manager cache, store and build folder for this environment (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .value_name("FOLDER")
                .value_parser(clap::value_parser!(std::path::PathBuf))
                .help("The folder whose pnpm workspace and relative paths are read (default: the current folder)"),
        );
}

/// What:
/// The `forget` verb:
/// drops a folder from the record of folders chromapm installed for.
/// Why:
/// The wrapper calls it when it removes a worktree,
/// so the record needs no evidence of a folder a person has just taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetCommand(): Command { return new Command('forget').about('...').argument('<folder>') }
/// ```
pub(super) fn forget_command() -> Command {
    return Command::new("forget")
        .about("Drop a folder from the record of folders chromapm installed for")
        .arg(
            Arg::new("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The folder to forget in the record"),
        );
}

/// What:
/// The `fetch` verb:
/// `status [--folder <folder>]` reads a fetch record,
/// and the hidden `worker --record <file>` runs the background worker.
/// Why:
/// The synchronous face of `install --background` prints the path to this verb's status,
/// and only the worker process opens a connection for a missing tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fetchCommand(): Command
/// ```
pub(super) fn fetch_command() -> Command {
    return Command::new("fetch")
        .about("Inspect or run background downloads")
        .subcommand_required(true)
        .subcommand(
            Command::new("status")
                .about("Report each tool a background install is fetching (read-only, offline)")
                .arg(Arg::new("folder").long("folder").value_name("FOLDER").help(
                    "The checkout folder whose fetch record is read (default: the current scope)",
                ))
                .arg(global_flag()),
        )
        .subcommand(
            Command::new("worker")
                .hide(true)
                .about("Run the background fetch worker for one record")
                .arg(
                    Arg::new("record")
                        .long("record")
                        .required(true)
                        .value_name("FILE")
                        .help("The fetch record file"),
                ),
        );
}

/// The `bin` verb:
/// the exposure directory,
/// or the JSON document for the IDE launcher.
pub(super) fn bin_command() -> Command {
    return Command::new("bin")
        .about("Print the directory the toolchain's executables are linked into (read-only, offline)")
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help("Print the program directories and exposed binaries as JSON instead (for the IDE launcher)"),
        )
        .arg(global_flag());
}
