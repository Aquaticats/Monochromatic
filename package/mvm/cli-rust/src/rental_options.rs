//! What:
//!     Reads the `--no-spot` and `--rental` words a parsed command asked for,
//!     and refuses the two words that ask for opposite kinds.
//! Why:
//!     `create`,
//!     `run`,
//!     `run-commit` and `sizes` share one reading of the flag,
//!     and a call naming both kinds keeps the refusal in one sentence.

/// Import the words clap parsed for one command line.
/// What:
///     `clap::ArgMatches` holds the words clap parsed for one command line.
/// Why:
///     The rental words are read from the matches clap produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ArgMatches } from 'clap';
/// ```
use clap::ArgMatches;

/// What:
///     `fn rental_of_options(matches: &ArgMatches) -> Option<String>` reads the
///     rental kind a parsed command asked for,
///     with `--no-spot` read as `on-demand`.
/// Why:
///     `beam sizes` and `gcloud sizes` answer a rental without starting Node,
///     so they need the same reading the TypeScript parser gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rentalOfOptions(matches: ArgMatches): string | undefined {
///   if (matches.getFlag('no-spot')) return 'on-demand';
///   return matches.getOne('rental');
/// }
/// ```
pub(crate) fn rental_of_options(matches: &ArgMatches) -> Option<String> {
    // What: `try_get_one` asks for one option's value and returns `None` rather than panicking when the command has no such option.
    // Why:  commands parse different option sets, so not every command declares the flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noSpot = Boolean(matches.tryGetOne('no-spot'));
    // ```
    let no_spot: bool = matches
        .try_get_one::<bool>("no-spot")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false);
    if no_spot {
        // What: `Some(String::from("on-demand"))` returns an owned rental word.
        // Why:  `--no-spot` asks for the same kept machine as `--rental on-demand`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'on-demand';
        // ```
        return Some(String::from("on-demand"));
    }
    // What: the value of `--rental` as owned text, or `None` when the option was absent.
    // Why:  callers treat a missing rental as today's default order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return matches.tryGetOne('rental')?.clone();
    // ```
    return matches
        .try_get_one::<String>("rental")
        .ok()
        .flatten()
        .cloned();
}

/// What:
///     `fn rental_conflict_sentence(matches: &ArgMatches) -> Option<String>` answers
///     the refusal sentence when one command asked for `--no-spot` and `--rental spot`.
/// Why:
///     The parser accepts both flags on each of the four commands and refuses the conflict
///     before any backend or Node starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rentalConflictSentence(matches: ArgMatches): string | undefined { ... }
/// ```
pub(crate) fn rental_conflict_sentence(matches: &ArgMatches) -> Option<String> {
    // What: `subcommand()` returns the chosen subcommand and its own matches, or `None`.
    // Why:  the flags belong to the subcommand's matches rather than the top-level ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subcommand = matches.subcommand();
    // if (!subcommand) return;
    // ```
    let (_, subcommand) = matches.subcommand()?;
    // What: `try_get_one` asks whether this subcommand requested `--no-spot`.
    // Why:  without that flag the two words cannot conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noSpot = Boolean(subcommand.tryGetOne('no-spot'));
    // ```
    let no_spot: bool = subcommand
        .try_get_one::<bool>("no-spot")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false);
    if !no_spot {
        return None;
    }
    // What: the `--rental` word as borrowed text, or `None` when it was absent.
    // Why:  `--no-spot` beside `--rental on-demand` stays allowed, while `spot` conflicts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rental = subcommand.tryGetOne('rental')?.asStr();
    // ```
    let rental: Option<&str> = subcommand
        .try_get_one::<String>("rental")
        .ok()
        .flatten()
        .map(String::as_str);
    if rental != Some("spot") {
        return None;
    }
    // What: `Some(String::from(...))` returns the one-sentence refusal naming both words.
    // Why:  `main` prints it on standard error and exits one without starting Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '--no-spot asks ...';
    // ```
    return Some(String::from(
        "--no-spot asks for a machine the provider keeps and --rental spot asks for spare capacity it may take back, so the two cannot be asked together",
    ));
}
