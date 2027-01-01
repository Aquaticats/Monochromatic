//! The command line of the Compose generator:
//! a `.slint` window in,
//! Kotlin files out.
//!
//! What:
//! `main` reads the options with `clap`,
//! calls [`compose_from_slint::window_to_kotlin`] and writes
//! the returned files under the output folder.
//! A refusal prints to standard error and ends with status 1.
//! Why:
//! every option is a command line flag and no environment variable steers the generator,
//! as the plan
//! asks;
//! the library holds the behaviour and tests call it directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const options = parseArgs(process.argv);
//! const files = windowToKotlin(options); // throws refusal text
//! writeFiles(options.outputFolder, files);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// `use clap::Parser` imports the derive macro that builds the option parser from a struct.
/// Why:
/// the plan says options are read with `clap` as the repository's other Rust programs do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// What:
/// `use compose_from_slint::{GeneratorOptions, window_to_kotlin}` imports the library entry point
/// and the option record it takes.
/// Why:
/// the binary only parses the command line and saves files;
/// all behaviour lives in the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowToKotlin } from './lib';
/// ```
use compose_from_slint::{
    GeneratorOptions,
    list_what_is_missing,
    window_to_kotlin,
};

/// What:
/// `struct Cli` is the command line:
/// one field per option,
/// each with a long flag and help text.
/// Why:
/// `#[derive(Parser)]` generates `--help`,
/// errors for mistyped flags and the parsing code from these
/// fields,
/// so the help text and the checks cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Cli {
///   slintFile: string; components: string[]; kotlinPackage: string; outputFolder: string;
///   styleFolder?: string; appDrawnComponents: string[];
/// }
/// ```
#[derive(Debug, Parser)]
// What: `#[command(...)]` sets the program name and description printed by `--help`.
// Why: a person running the command sees what it does without opening the README.
//
// In TS you'd write (pseudocode):
// ```ts
// cli.name('compose-from-slint').description('Writes Jetpack Compose Kotlin from a .slint window');
// ```
#[command(
    name = "compose-from-slint",
    about = "Writes Jetpack Compose Kotlin from a .slint window, refusing whatever it cannot write."
)]
struct Cli {
    /// What:
    /// `#[arg(long)]` makes `--slint-file` the flag;
    /// `PathBuf` reads it as a path.
    /// Why:
    /// the plan's first input is the `.slint` file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// slintFile: string; // --slint-file
    /// ```
    #[arg(long)]
    slint_file: std::path::PathBuf,
    /// What:
    /// `--component` names one window inside the file;
    /// repeat it for more,
    /// and `*` adds every exported component.
    /// Why:
    /// several screens of one window share components and globals,
    /// so one run writes each of their files once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// components: string[]; // --component, repeated
    /// ```
    #[arg(long = "component", value_name = "COMPONENT")]
    component: Vec<String>,
    /// What:
    /// `--kotlin-package` is the Kotlin `package` of the generated window file.
    /// Why:
    /// the plan's third input is the Kotlin package;
    /// the support files use it plus `.support`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kotlinPackage: string; // --kotlin-package
    /// ```
    #[arg(long)]
    kotlin_package: String,
    /// What:
    /// `--output-folder` is the folder that receives the window file and `support/`.
    /// Why:
    /// the plan's fourth input is an output folder the program creates when missing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outputFolder: string; // --output-folder
    /// ```
    #[arg(long)]
    output_folder: std::path::PathBuf,
    /// What:
    /// `--style-folder` is the folder holding the Material 3 `.slint` parts the app supplies.
    /// Why:
    /// the plan's fifth input;
    /// without it Slint's own fluent style is used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// styleFolder?: string; // --style-folder
    /// ```
    #[arg(long)]
    style_folder: Option<std::path::PathBuf>,
    /// What:
    /// `--app-drawn` names a component the app draws with its own Compose part;
    /// repeat the flag for
    /// more than one.
    /// Why:
    /// the plan's sixth input;
    /// a named component gets an interface and the app's composable is called.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appDrawnComponents: string[]; // --app-drawn Name
    /// ```
    #[arg(long = "app-drawn", value_name = "COMPONENT")]
    app_drawn: Vec<String>,
    /// What:
    /// `--heading` names the component whose elements are headings for assistive technology.
    /// Why:
    /// Slint has no heading role,
    /// so the app's `.slint` files mark their titles with one component and this option tells the generator to write
    /// them with Compose's `heading()` semantics.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// headingComponent?: string; // --heading Component
    /// ```
    #[arg(long, value_name = "COMPONENT")]
    heading: Option<String>,
    /// What:
    /// `--list-what-is-missing` is a switch that prints every refusal and writes no file.
    /// Why:
    /// a count of what each screen still needs asks the generator for all its gaps without an output folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listWhatIsMissing: boolean; // --list-what-is-missing
    /// ```
    #[arg(long)]
    list_what_is_missing: bool,
}

/// What:
/// `fn main()` parses the command line,
/// generates the files and writes them,
/// or prints a refusal.
/// Why:
/// the program's whole job is one call into the library plus saving what it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const cli = Cli.parse();
///   try {
///     const files = windowToKotlin(toOptions(cli));
///     for (const [path, text] of files) writeFileSync(join(cli.outputFolder, path), text);
///   } catch (e) { console.error(e.message); process.exitCode = 1; }
/// }
/// ```
fn main() {
    // What: `Cli::parse()` reads `std::env::args`, prints help or a usage error and exits when needed.
    // Why: `clap` handles `--help`, `--version` and bad flags before any work starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cli = parseCli(process.argv);
    // ```
    let cli = Cli::parse();
    // What: `options = GeneratorOptions { ... }` copies the parsed values into the library record.
    // Why: the library knows nothing of `clap`; tests build the same record directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { slintFile: cli.slintFile, component: cli.component, ... };
    // ```
    let options = GeneratorOptions {
        slint_file: cli.slint_file.clone(),
        components: cli.component.clone(),
        kotlin_package: cli.kotlin_package.clone(),
        output_folder: cli.output_folder.clone(),
        style_folder: cli.style_folder.clone(),
        app_drawn_components: cli.app_drawn.clone(),
        heading_component: cli.heading.clone(),
    };
    // What: `if cli.list_what_is_missing` runs the listing branch instead of writing output files.
    // Why: the listing mode prints every refusal to standard output and creates no output folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.listWhatIsMissing) {
    //   for (const line of listWhatIsMissing(options)) console.log(line);
    //   return;
    // }
    // ```
    if cli.list_what_is_missing {
        // What: `match list_what_is_missing(&options)` collects every refusal or a reading error.
        // Why: a listing that ran prints its lines and ends successfully; a file or component error ends nonzero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lines;
        // try { lines = listWhatIsMissing(options); } catch (e) { console.error(e); process.exitCode = 1; return; }
        // for (const line of lines) console.log(line);
        // ```
        match list_what_is_missing(&options) {
            // `Ok(refusals)` carries one line per unique missing place.
            Ok(refusals) => {
                // What: `for refusal in refusals` prints each line on standard output.
                // Why: a script reads the list without error text mixed in.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const line of refusals) console.log(line);
                // ```
                for refusal in refusals {
                    println!("{refusal}");
                }
                // What: `return` leaves `main` without creating the output folder.
                // Why: the listing mode writes nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return;
                // ```
                return;
            }
            // `Err(error)` carries a reading, selection or compiler error rather than a missing piece.
            Err(error) => {
                // What: `eprintln!("{error}")` writes the error to standard error.
                // Why: the failure is not a missing-piece line and must not be mixed into the list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(error);
                // ```
                eprintln!("{error}");
                // What: `std::process::exit(1)` ends the program with the standard failure status.
                // Why: the list could not be produced.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.exitCode = 1; return;
                // ```
                std::process::exit(1);
            }
        }
    }
    // What: `match window_to_kotlin(&options)` runs the generator and branches on success or refusal.
    // Why: a refusal prints once to standard error with status 1, and nothing is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let files;
    // try { files = windowToKotlin(options); } catch (e) { console.error(e); process.exitCode = 1; return; }
    // ```
    let files = match window_to_kotlin(&options) {
        // `Ok(files)` carries the output file pairs.
        Ok(files) => files,
        // `Err(refusal)` carries the joined refusal lines, each naming file and line.
        Err(refusal) => {
            // What: `eprintln!("{refusal}")` writes the refusal block to standard error in one call.
            // Why: a person sees every place the file stops, and stdout stays clean for scripts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(refusal);
            // ```
            eprintln!("{refusal}");
            // What: `std::process::exit(1)` ends the program with the conventional failure status.
            // Why: the command reports failure without writing a partial output folder (`PP6` allows
            // `process.exitCode` only for non-standard codes; status 1 is the standard failure).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = 1; return;
            // ```
            // `return` leaves `main`; `std::process::exit` is used so no later line runs after the refusal.
            std::process::exit(1);
        }
    };
    // What: `let mut failure: Option<String> = None` collects the first write error while other files save.
    // Why: a full disk must be reported plainly with the file that failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failure: string | undefined;
    // ```
    let mut failure: Option<String> = None;
    // `for (path, text) in &files` walks each output file pair.
    for (path, text) in &files {
        // What: `std::path::Path::new(&options.output_folder).join(path)` builds the full output path.
        // Why: the returned paths are relative to the output folder (`Song.kt`, `support/Props.kt`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = join(options.outputFolder, path);
        // ```
        let target = options.output_folder.join(path);
        // What: `if let Some(parent) = target.parent()` reaches the folder that must exist first.
        // Why: `support/Props.kt` needs `support/` created before the file is written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(target);
        // ```
        if let Some(parent) = target.parent() {
            // What: `if let Err(error) = std::fs::create_dir_all(parent)` creates the folder and notes failure.
            // Why: a folder that cannot be created means its files cannot be saved either.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { mkdirSync(parent, { recursive: true }); } catch (e) { failure = `${parent}: ${e}`; continue; }
            // ```
            if let Err(error) = std::fs::create_dir_all(parent) {
                // Record the failed folder and its operating system message.
                failure = Some(format!("{}: {error}", parent.display()));
                // Stop saving further files: the folder is missing.
                break;
            }
        }
        // What: `if let Err(error) = std::fs::write(&target, text)` saves one output file.
        // Why: each pair is one file the app compiles; a write error must be told plainly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeFileSync(target, text); } catch (e) { failure = `${target}: ${e}`; break; }
        // ```
        if let Err(error) = std::fs::write(&target, text) {
            // Record the failed file and its operating system message.
            failure = Some(format!("{}: {error}", target.display()));
            // Stop saving further files: the disk or folder refused the write.
            break;
        }
    }
    // What: `if let Some(message) = failure` reports a write error and ends nonzero.
    // Why: the user learns which file could not be saved instead of seeing a silent short output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failure) { console.error(failure); process.exitCode = 1; }
    // ```
    if let Some(message) = failure {
        // Print the failed path and the operating system's answer.
        eprintln!("{message}");
        // End with the standard failure status.
        std::process::exit(1);
    }
}
