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
    Command,
};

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
        );
}

/// What:
/// The `catalog-specifiers` verb:
/// judges manifest bytes from standard input against the workspace bytes the caller sends,
/// and prints one JSON finding per line.
/// Why:
/// The Git wrapper judges a commit snapshot rather than the folder's files,
/// so the folder is named here and all content comes on standard input;
/// chromapm reads pnpm-workspace.yaml and its catalog,
/// and the wrapper keeps none of that format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogSpecifiersCommand(): Command {
///   return new Command('catalog-specifiers').requiredOption('--folder <FOLDER>').argument('[MANIFEST...]');
/// }
/// ```
pub(super) fn catalog_specifiers_command() -> Command {
    return Command::new("catalog-specifiers")
        .about("Check package.json dependency specifiers against the workspace catalog from bytes on standard input (read-only, offline)")
        .arg(
            Arg::new("folder")
                .long("folder")
                .required(true)
                .value_name("FOLDER")
                .help("The workspace root the manifest paths are relative to; none of its files are read"),
        )
        .arg(
            Arg::new("manifest")
                .value_name("MANIFEST")
                .num_args(0..)
                .value_parser(clap::builder::ValueParser::os_string())
                .help("A candidate path to judge, in the order standard input gives its bytes: one workspace presence byte (0 absent, 1 followed by a big-endian u64 length and bytes), then for each manifest a big-endian u64 length and its bytes. Each finding prints as one JSON line with kind, path, pathBytes, section, name, specifier, detail, catalog, overridden and message"),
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
