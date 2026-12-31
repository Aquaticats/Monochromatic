//! What:
//! The verbs that answer a question another program asks,
//! such as the Git wrapper before it copies a checkout or commits a manifest.
//! Why:
//! They print for a program and not for a person,
//! they read only and open no connection,
//! and the grammar of the verbs a person types stays in `verb_grammar.rs` within its line limit.

/// The parser and its arguments.
use clap::{
    Arg,
    ArgAction,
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
