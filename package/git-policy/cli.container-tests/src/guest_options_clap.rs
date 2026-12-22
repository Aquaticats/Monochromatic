//! What:
//!  The typed command line the eventual Rust guest runner parses with
//!  `clap`:
//!  one step word and the shared driver flags `--name`,
//!  `--log-dir`,
//!  `--keep-guest` and `--backend`.
//! Why:
//!  The ported TypeScript helpers read a command line by hand because the
//!  old drivers shared that behavior.
//!  The new Rust runner uses `clap` so a
//!  mistyped flag gets a help text and the typed options cannot drift from
//!  the parser.
//!  The legacy scan stays in `guest_options_options` for the
//!  captured TypeScript fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { Command } from 'commander';
//! const program = new Command().name('guest-driver').option('--name <guest>').option('--log-dir <folder>').option('--keep-guest').option('--backend <kind>');
//! ```

/// Import `Parser`,
/// the clap derive trait that generates the command
/// parser and `try_parse_from`.
/// What:
///     `clap` is the standard Rust command-line parser;
/// its `Parser` trait
///     turns a struct whose fields are annotated with `#[arg(...)]` into an
///     argument grammar.
/// Another way is building a `Command` by method calls,
///     which suits programs that only learn their flags while running.
/// Why:
///     The eventual runner's flags are known now,
/// so the struct and its
///     `try_parse_from` give typed options and clap's own diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;

/// Import `ValueEnum`,
/// the clap derive trait that limits a field to a
/// fixed list of words and names them in help and refusals.
/// What:
///     `ValueEnum` turns an enum into allowed values for one option
///     (sibling `FromStr` would need hand-written parsing and error text).
/// Why:
///     `--backend` accepts only the five backend kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backendChoices = ['beam', 'gcloud', 'libvirt', 'local-beam-gcloud', 'ovh'] as const;
/// ```
use clap::ValueEnum;

/// Import the closed backend kind and its word helper from the backend
/// module.
/// What:
///     `GuestBackendKind` is the five-kind enum and `kind_word` gives its
///     command-line spelling (siblings are the backend record builder and
///     resolution helpers).
/// Why:
///     A parsed `--backend` choice converts into the same backend kind every
///     guest step uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackendKind } from './mvm-guest-backend.ts';
/// ```
use crate::guest_options_backend::{
    GuestBackendKind,
    kind_word,
};

/// Import the shared driver options result from the options module.
/// What:
///     `GuestDriverOptions` is the step plus name,
/// log folder and keep flag
///     (sibling types are the raw run arguments and guest facts).
/// Why:
///     A parsed clap command converts into the same typed options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use crate::guest_options_options::GuestDriverOptions;

/// What:
///  The five backend words `clap` accepts for `--backend`;
///  the enum keeps
///  unknown words out of the runner.
///  The enum is `Copy` because each variant is a small tag (sibling `String`
///  would allocate and could hold an unsupported word).
/// Why:
///  `clap` reports a mistyped backend with its allowed words,
///  and the eventual runner receives a typed kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BackendChoice = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum GuestBackendChoice {
    /// What:
    ///  The Beam backend word;
    ///  `#[value(name = "beam")]` sets its spelling.
    /// Why:
    ///  A runner passes `--backend beam`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'beam'
    /// ```
    #[value(name = "beam")]
    Beam,
    /// What:
    ///  The Google Compute Engine backend word;
    ///  its flag spelling is
    ///  `gcloud`.
    /// Why:
    ///  A runner passes `--backend gcloud`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'gcloud'
    /// ```
    #[value(name = "gcloud")]
    Gcloud,
    /// What:
    ///  The local libvirt backend word;
    ///  its flag spelling is `libvirt`.
    /// Why:
    ///  A runner passes `--backend libvirt`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'libvirt'
    /// ```
    #[value(name = "libvirt")]
    Libvirt,
    /// What:
    ///  The virtual provider word;
    ///  its flag spelling is
    ///  `local-beam-gcloud`.
    /// Why:
    ///  A runner passes `--backend local-beam-gcloud`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'local-beam-gcloud'
    /// ```
    #[value(name = "local-beam-gcloud")]
    LocalBeamGcloud,
    /// What:
    ///  The OVHcloud backend word;
    ///  its flag spelling is `ovh`.
    /// Why:
    ///  A runner passes `--backend ovh`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'ovh'
    /// ```
    #[value(name = "ovh")]
    Ovh,
}

/// What:
///  Convert the clap backend choice into the closed backend kind every guest
///  step reads.
///  `self` is a small `Copy` enum (sibling `&self` would borrow for one line
///  only);
///  the result is the owned kind value.
/// Why:
///  Clap's grammar stays in this module while backend behavior reads one
///  enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendKind(choice: BackendChoice): GuestBackendKind { return choice; }
/// ```
impl GuestBackendChoice {
    /// What:
    ///  The backend kind this choice names;
    ///  `GuestBackendKind` is returned
    ///  by value because it is a small `Copy` enum.
    /// Why:
    ///  The runner passes the kind into backend methods and argument
    ///  builders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// choice as GuestBackendKind;
    /// ```
    pub fn kind(self) -> GuestBackendKind {
        // What: `match self` maps each clap variant to the backend enum.
        // Why: The two enums stay in step by one explicit match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        match self {
            // What: `GuestBackendChoice::Beam` is the Beam choice.
            // Why: It names the Beam backend kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'beam': return 'beam';
            // ```
            GuestBackendChoice::Beam => return GuestBackendKind::Beam,
            // What: `GuestBackendChoice::Gcloud` is the Google Cloud choice.
            // Why: It names the Google Cloud backend kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'gcloud': return 'gcloud';
            // ```
            GuestBackendChoice::Gcloud => return GuestBackendKind::Gcloud,
            // What: `GuestBackendChoice::Libvirt` is the local choice.
            // Why: It names the libvirt backend kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'libvirt': return 'libvirt';
            // ```
            GuestBackendChoice::Libvirt => return GuestBackendKind::Libvirt,
            // What: `GuestBackendChoice::LocalBeamGcloud` is the virtual
            // provider choice.
            // Why: It names the virtual provider backend kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'local-beam-gcloud': return 'local-beam-gcloud';
            // ```
            GuestBackendChoice::LocalBeamGcloud => {
                return GuestBackendKind::LocalBeamGcloud;
            }
            // What: `GuestBackendChoice::Ovh` is the OVHcloud choice.
            // Why: It names the OVHcloud backend kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ovh': return 'ovh';
            // ```
            GuestBackendChoice::Ovh => return GuestBackendKind::Ovh,
        }
    }
}

/// What:
///  One runner command line:
///  a step word and the shared driver flags.
///  `String` fields own the parsed words because the command outlives the
///  argv slice (sibling `&str` would borrow);
///  `keep_guest` is a plain `bool`
///  and `backend` is an optional typed choice (sibling `String` could hold
///  an unsupported word).
/// Why:
///  The eventual Rust guest runner can parse its flags into this record
///  rather than rescanning argv.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverCommand = {
///   step?: string;
///   name?: string;
///   logDir?: string;
///   keepGuest: boolean;
///   backend?: GuestBackendChoice;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "guest-driver",
    about = "Runs one guest driver step with the shared guest flags.",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct GuestDriverCommand {
    /// What:
    ///  The step word;
    ///  `Option<String>` allows no step word at all (sibling
    ///  `String` would force a required positional).
    /// Why:
    ///  The runner dispatches on this word before running a step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step?: string;
    /// ```
    #[arg(value_name = "STEP", allow_hyphen_values = true)]
    pub step: Option<String>,
    /// What:
    ///  The guest name from `--name`;
    ///  `Option<String>` keeps absence
    ///  distinct so the caller's default can apply (sibling `String` would
    ///  require a default in the parser).
    /// Why:
    ///  A line that names no guest uses the driver's default name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name?: string;
    /// ```
    #[arg(long = "name", value_name = "GUEST")]
    pub name: Option<String>,
    /// What:
    ///  The log folder from `--log-dir`;
    ///  `Option<String>` keeps absence
    ///  distinct for the caller's default (sibling `String` would require a
    ///  parser default).
    /// Why:
    ///  A line that names no folder uses the driver's default folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logDir?: string;
    /// ```
    #[arg(long = "log-dir", value_name = "FOLDER")]
    pub log_dir: Option<String>,
    /// What:
    ///  Whether `--keep-guest` was given;
    ///  `bool` is the flag's whole
    ///  presence answer (sibling `Option<bool>` would add an absent state).
    /// Why:
    ///  Keeping a guest is requested by presence alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepGuest: boolean;
    /// ```
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// What:
    ///  The backend word from `--backend`;
    ///  `Option<GuestBackendChoice>` keeps absence distinct and restricts the word to the five known
    ///  kinds (sibling `String` would allow any text).
    /// Why:
    ///  `mvm` refuses a run with no backend named,
    ///  and a mistyped word
    ///  should fail at the parser.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// backend?: GuestBackendChoice;
    /// ```
    #[arg(long = "backend", value_name = "BACKEND")]
    pub backend: Option<GuestBackendChoice>,
}

/// What:
///  Parse the argument words after the program name into
///  `GuestDriverCommand`.
///  `argv: &[String]` borrows the caller's command-line words (sibling
///  `Vec<String>` would consume them);
///  the result is clap's typed command or
///  its own error with help text.
/// Why:
///  The eventual runner passes its `std::env::args().skip(1)` words here and
///  gets clap's diagnostics for unknown flags or missing values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGuestDriverCommand(argv: readonly string[]): GuestDriverCommand
/// ```
pub fn parse_guest_driver_command(
    argv: &[String],
) -> Result<GuestDriverCommand, clap::Error> {
    // What: `Vec::with_capacity(argv.len() + 1)` reserves room for the
    // program word plus every argument word.
    // Why: `try_parse_from` expects the first item to be the program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [...argv];
    // ```
    let mut words: Vec<String> = Vec::with_capacity(argv.len() + 1);
    // What: `String::from("guest-driver")` creates the program-name word.
    // Why: Clap's usage text names the command by this word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = 'guest-driver';
    // ```
    let program: String = String::from("guest-driver");
    // What: `.push(program)` moves the program word into the argument list.
    // Why: Clap expects it at index zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.unshift(program);
    // ```
    words.push(program);
    // What: `.iter().cloned().extend` copies every argument word after the
    // program word.
    // Why: Clap parses a complete `argv` array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...argv);
    // ```
    words.extend(argv.iter().cloned());
    // What: `GuestDriverCommand::try_parse_from(words)` parses the owned
    // words and returns a `Result` without exiting the process.
    // Why: A test and a runner can both read clap's error instead of
    // terminating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return program.parse(words, { from: 'user' });
    // ```
    return GuestDriverCommand::try_parse_from(words);
}

/// What:
///  Convert a parsed clap command into the shared typed driver options,
///  applying defaults when a flag is absent.
///  `command: &GuestDriverCommand` borrows the parsed record (sibling owned
///  would consume it),
///  default texts are borrowed `&str`,
///  and the returned
///  `GuestDriverOptions` owns every chosen value.
/// Why:
///  The runner and the legacy scan share one result shape for its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestDriverOptionsFromCommand(command: GuestDriverCommand, defaultName: string, defaultLogDir: string): GuestDriverOptions
/// ```
pub fn guest_driver_options_from_command(
    command: &GuestDriverCommand,
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    // What: `command.step.clone().unwrap_or_default()` copies the optional
    // step, substituting empty text when absent.
    // Why: The result owns an empty step for a command with no step word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = command.step ?? '';
    // ```
    let step: String = command.step.clone().unwrap_or_default();
    // What: `match &command.name` copies the parsed name or the default.
    // Why: A missing flag uses the driver's default guest name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = command.name ?? defaultName;
    // ```
    let name: String = match &command.name {
        // What: `Some(parsed)` binds a present `--name` text.
        // Why: The line named a guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parsed;
        // ```
        Some(parsed) => parsed.clone(),
        // What: `None` is the absent-name branch.
        // Why: The caller's default stands when the flag is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return defaultName;
        // ```
        None => default_name.to_owned(),
    };
    // What: `match &command.log_dir` copies the parsed folder or the default.
    // Why: A missing flag uses the driver's default log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = command.logDir ?? defaultLogDir;
    // ```
    let log_dir: String = match &command.log_dir {
        // What: `Some(parsed)` binds a present `--log-dir` folder.
        // Why: The line named a log folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parsed;
        // ```
        Some(parsed) => parsed.clone(),
        // What: `None` is the absent-folder branch.
        // Why: The caller's default stands when the flag is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return defaultLogDir;
        // ```
        None => default_log_dir.to_owned(),
    };
    // What: `command.keep_guest` copies the boolean presence flag.
    // Why: Keeping a guest is requested by presence alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keepGuest = command.keepGuest;
    // ```
    let keep_guest: bool = command.keep_guest;
    // What: Return the shared typed driver options.
    // Why: The caller dispatches on step and uses name, folder and keep flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step, name, logDir, keepGuest };
    // ```
    return GuestDriverOptions {
        step,
        name,
        log_dir,
        keep_guest,
    };
}

/// What:
///  The backend kind a parsed command names,
///  or `None` when `--backend` was
///  absent;
///  `self` is borrowed because the command owns its other fields
///  (sibling owned would consume the command).
/// Why:
///  The eventual runner resolves the backend from the clap command or its
///  environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.backend ? backendKind(command.backend) : undefined;
/// ```
impl GuestDriverCommand {
    /// What:
    ///  The optional typed backend kind;
    ///  `Option<GuestBackendKind>` carries absence without a sentinel word (sibling `GuestBackendKind` would
    ///  require picking a default).
    /// Why:
    ///  A run that names no backend can fall through to `MVM_BACKEND`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command.backend?.kind();
    /// ```
    pub fn backend_kind(&self) -> Option<GuestBackendKind> {
        // What: `self.backend.as_ref()?` borrows the optional choice and
        // returns `None` from this function when it is absent (the `?`
        // propagation operator on Option).
        // Why: Clap's `ValueEnum` stays inside the parser boundary and an
        // absent backend stays absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const choice = this.backend;
        // if (choice === undefined) return undefined;
        // ```
        let choice: &GuestBackendChoice = self.backend.as_ref()?;
        // What: `Some(choice.kind())` converts the present choice into the
        // closed backend kind.
        // Why: A present word decides the backend kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return choice.kind();
        // ```
        return Some(choice.kind());
    }

    /// What:
    ///  The `--backend` word's spelling for a present choice,
    ///  or `None`.
    ///  The result borrows the static kind word as an owned `String` because
    ///  a caller joins it into arguments.
    /// Why:
    ///  A runner that prints or forwards the backend word uses the same
    ///  spelling the parser accepts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command.backend ? kindWord(backendKind(command.backend)) : undefined;
    /// ```
    pub fn backend_word(&self) -> Option<String> {
        // What: `self.backend.as_ref()?` borrows the optional choice and
        // returns `None` when it is absent (the `?` propagation operator on
        // Option).
        // Why: No `--backend` word was given when the field is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const choice = this.backend;
        // if (choice === undefined) return undefined;
        // ```
        let choice: &GuestBackendChoice = self.backend.as_ref()?;
        // What: `kind_word(choice.kind()).to_owned()` copies the static word
        // into an owned String.
        // Why: The caller keeps the word after this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kindWord(choice.kind());
        // ```
        return Some(kind_word(choice.kind()).to_owned());
    }
}
