//! What:
//!  The command line every guest driver reads:
//!  one step word and the flags
//!  that follow it,
//!  including the four shared driver options.
//! Why:
//!  The TypeScript module `mvm-guest-options.ts` answers the first occurrence
//!  of a flag,
//!  a last-word flag with no value,
//!  and a bare set of every word
//!  after the step.
//!  The same typed scan gives the eventual Rust runner those
//!  answers without reading process state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RunArguments = { readonly step: string; readonly values: ReadonlyMap<string, string>; readonly flags: ReadonlySet<string> };
//! type GuestDriverOptions = { readonly step: string; readonly name: string; readonly logDir: string; readonly keepGuest: boolean };
//! ```

/// Import `BTreeMap` for flag values keyed by flag word in sorted order.
/// What:
///     `BTreeMap` is the standard ordered map (siblings `HashMap` is
///     unordered and `Vec` would need linear lookup and duplicate handling).
/// Why:
///     Flag values are stored once per flag and an ordered map gives tests and
///     logs a deterministic order without extra sorting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const values = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import `BTreeSet` for the bare flags after the step.
/// What:
///     `BTreeSet` is the standard ordered set (siblings `HashSet` is
///     unordered and `BTreeMap` with empty values would carry unused data).
/// Why:
///     A flag is a membership question,
/// and sorted words make comparisons
///     deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const flags = new Set(afterStep);
/// ```
use std::collections::BTreeSet;

/// What:
///  The prefix that makes a word a flag rather than a value.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation for one constant).
/// Why:
///  Every flag-shaped word starts with these two hyphens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAG_PREFIX = '--';
/// ```
const FLAG_PREFIX: &str = "--";

/// What:
///  One command line split the way every guest driver reads it:
///  the step word,
///  the first value of each flag and every word after the step.
///  `String` owns the step and words because the result outlives the argv
///  slice (sibling `&str` would borrow);
///  `BTreeMap` and `BTreeSet` own the
///  flag collections.
/// Why:
///  Drivers with extra flags read their own values through the same scan and
///  the same first-occurrence rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunArguments = {
///   readonly step: string;
///   readonly values: ReadonlyMap<string, string>;
///   readonly flags: ReadonlySet<string>;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunArguments {
    /// What:
    ///  The step the command names,
    ///  which is the first word and is empty
    ///  text when the command gives none;
    ///  `String` owns it (sibling `&str`
    ///  would borrow from argv).
    /// Why:
    ///  A driver dispatches on this word before reading any flags.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: string;
    /// ```
    pub step: String,
    /// What:
    ///  The word that follows each flag-shaped word,
    ///  with the first
    ///  occurrence of a flag winning;
    ///  `BTreeMap` owns key and value Strings
    ///  (sibling `HashMap` is unordered).
    /// Why:
    ///  Drivers look up shared flags and their own flags by exact spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly values: ReadonlyMap<string, string>;
    /// ```
    pub values: BTreeMap<String, String>,
    /// What:
    ///  Every word after the step,
    ///  so a bare flag is one lookup and no order
    ///  matters;
    ///  `BTreeSet` owns the copied words (sibling `HashSet` is
    ///  unordered).
    /// Why:
    ///  `--keep-guest` has no value and is still recognized wherever it
    ///  stands after the step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly flags: ReadonlySet<string>;
    /// ```
    pub flags: BTreeSet<String>,
}

/// What:
///  The step and the four flags every guest driver shares:
///  the guest name,
///  the log folder and whether to keep the guest for inspection.
///  All text fields own their parsed values because the record outlives the
///  argv slice (sibling `&str` would borrow);
///  `keep_guest` is a plain `bool`
///  because presence of `--keep-guest` is its whole answer.
/// Why:
///  Every guest driver reads the same four options from the same command
///  line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = {
///   readonly step: string;
///   readonly name: string;
///   readonly logDir: string;
///   readonly keepGuest: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestDriverOptions {
    /// What:
    ///  The step the run performs,
    ///  empty when the command line named no
    ///  step;
    ///  `String` owns the first word (sibling `&str` would borrow).
    /// Why:
    ///  The driver dispatches on this word before running any step command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: string;
    /// ```
    pub step: String,
    /// What:
    ///  The guest this run creates,
    ///  prepares or runs a script in;
    ///  `String` owns the parsed or default name (sibling `&str` would borrow).
    /// Why:
    ///  Every `mvm` call names the guest so a run never reaches another
    ///  run's guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly name: string;
    /// ```
    pub name: String,
    /// What:
    ///  The folder every log of this run is written to;
    ///  `String` owns the
    ///  parsed or default folder (sibling `&str` would borrow).
    /// Why:
    ///  Host commands keep their output logs inside this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly logDir: string;
    /// ```
    pub log_dir: String,
    /// What:
    ///  Whether a run that made the guest keeps it for inspection instead of
    ///  destroying it;
    ///  `bool` is the presence answer (sibling `Option<bool>`
    ///  would add an unused absent state).
    /// Why:
    ///  `--keep-guest` is requested by presence alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly keepGuest: boolean;
    /// ```
    pub keep_guest: bool,
}

/// What:
///  Read one command line into the step,
///  the flag values and the bare flags.
///  `argv: &[String]` borrows the caller's words for this scan only (sibling
///  `Vec<String>` would consume the command line);
///  the result owns copies
///  because it outlives the scan.
/// Why:
///  Every guest driver and every captured fixture case passes one argument
///  array through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runArguments({ argv }: { argv: readonly string[] }): RunArguments
/// ```
pub fn run_arguments(argv: &[String]) -> RunArguments {
    // What: `argv.first()` returns the optional first word; `match` extracts
    // its copy or builds an empty String when the command line is empty.
    // Why: The first word is the step, and no words means an empty step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [step = '', ...afterStep] = argv;
    // ```
    let step: String = match argv.first() {
        Some(first_word) => first_word.clone(),
        None => String::new(),
    };
    // What: Slice `argv[1..]` when there is a second word, otherwise an empty
    // slice (a slice is a borrowed view, `&[String]`).
    // Why: Flags are scanned only after the step, and an empty slice avoids
    // a panic on a one-word or empty command line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterStep = argv.slice(1);
    // ```
    let after_step: &[String] = if argv.len() > 1 {
        &argv[1..]
    } else {
        &[]
    };
    // What: `BTreeMap::new()` makes an empty ordered map of flag values.
    // Why: First occurrence of each flag is inserted and kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = new Map<string, string>();
    // ```
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    // What: `after_step.iter().enumerate()` walks each word with its index.
    // Why: Each word needs the following word as its possible value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [at, word] of afterStep.entries()) { ... }
    // ```
    for (at, word) in after_step.iter().enumerate() {
        // What: `after_step.get(at + 1)` borrows the optional following word.
        // Why: A flag that is the last word has no value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = afterStep[at + 1];
        // ```
        let next_word: Option<&String> = after_step.get(at + 1);
        // What: `word.starts_with(FLAG_PREFIX)` tests whether the word starts
        // with two hyphens.
        // Why: Only flag-shaped words take a value entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isFlag = word.startsWith('--');
        // ```
        let is_flag: bool = word.starts_with(FLAG_PREFIX);
        // What: `next_word.is_some()` reports whether a following word exists.
        // Why: A last-word flag gets no entry so the caller's default stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasValue = value !== undefined;
        // ```
        let has_value: bool = next_word.is_some();
        // What: `!values.contains_key(word)` tests whether this flag has not
        // been recorded yet.
        // Why: The first occurrence of a flag wins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isFirst = !values.has(word);
        // ```
        let is_first: bool = !values.contains_key(word);
        // What: `if` requires a flag, a following word and first appearance.
        // Why: Only then does the scan record a flag value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isFlag && hasValue && isFirst) values.set(word, value);
        // ```
        if is_flag && has_value && is_first {
            // What: `if let Some(value_word) = next_word` binds the following
            // word when present (the Option unwrap branch).
            // Why: The type checker cannot know `has_value` proved it present.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const valueWord = value!;
            // ```
            if let Some(value_word) = next_word {
                // What: `values.insert` stores copies of the flag and its
                // value (the `.clone()` ownership copies).
                // Why: The map owns its keys and values after the scan.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // values.set(word, valueWord);
                // ```
                values.insert(word.clone(), value_word.clone());
            }
        }
    }
    // What: `.iter().cloned().collect()` copies every word after the step into
    // an ordered set (`BTreeSet` owns copies).
    // Why: A bare flag lookup needs membership for every word after the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = new Set(afterStep);
    // ```
    let flags: BTreeSet<String> = after_step.iter().cloned().collect();
    // What: Return the typed `RunArguments` with step, values and flags.
    // Why: Every caller receives the three parts of the scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step, values, flags };
    // ```
    return RunArguments {
        step,
        values,
        flags,
    };
}

/// What:
///  The word one flag was given,
///  or the fallback when the line gave it none.
///  `read: &RunArguments` borrows the scan (sibling owned value would copy
///  both maps);
///  `flag` and `fallback` are borrowed `&str` texts and the
///  result is an owned `String` because the caller keeps it.
/// Why:
///  A driver with flags of its own reads each of them through the same rule
///  as the four shared flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flagWord({ read, flag, fallback }: { read: RunArguments; flag: string; fallback: string }): string {
///   return read.values.get(flag) ?? fallback;
/// }
/// ```
pub fn flag_word(read: &RunArguments, flag: &str, fallback: &str) -> String {
    // What: `read.values.get(flag)` borrows the optional stored value; match
    // copies the present value or copies the fallback.
    // Why: A missing flag leaves the caller's default standing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read.values.get(flag) ?? fallback;
    // ```
    match read.values.get(flag) {
        // What: `Some(stored_word)` binds a present flag value.
        // Why: A present flag wins over the fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return storedWord;
        // ```
        Some(stored_word) => return stored_word.clone(),
        // What: `None` is the absent flag value branch.
        // Why: The caller's fallback is used when the line holds the flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fallback;
        // ```
        None => return fallback.to_owned(),
    }
}

/// What:
///  Read the step and the four flags every guest driver shares.
///  `argv: &[String]` borrows the line;
///  default strings are borrowed `&str`
///  and the returned `GuestDriverOptions` owns copies of every answer.
/// Why:
///  Every guest driver reads `--name`,
///  `--log-dir` and `--keep-guest` here
///  while flags of its own come from the same `runArguments` scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestDriverOptions({ argv, defaultName, defaultLogDir }: { ... }): GuestDriverOptions
/// ```
pub fn guest_driver_options(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    // What: `run_arguments(argv)` creates the scan of step, values and flags.
    // Why: The shared flags use the same first-occurrence rule as any flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = runArguments({ argv });
    // ```
    let read: RunArguments = run_arguments(argv);
    // What: `.clone()` copies the step out of the scan (ownership copy).
    // Why: The result owns the step after the scan is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = read.step;
    // ```
    let step: String = read.step.clone();
    // What: `flag_word` reads `--name` with the caller's default.
    // Why: A line that names no guest keeps the driver's default name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = flagWord({ read, flag: '--name', fallback: defaultName });
    // ```
    let name: String = flag_word(&read, "--name", default_name);
    // What: `flag_word` reads `--log-dir` with the caller's default.
    // Why: A line that names no log folder keeps the driver's default folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = flagWord({ read, flag: '--log-dir', fallback: defaultLogDir });
    // ```
    let log_dir: String = flag_word(&read, "--log-dir", default_log_dir);
    // What: `read.flags.contains("--keep-guest")` reports whether the bare
    // flag appeared anywhere after the step.
    // Why: Keeping a guest is requested by presence alone, with no value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keepGuest = read.flags.has('--keep-guest');
    // ```
    let keep_guest: bool = read.flags.contains("--keep-guest");
    // What: Return the typed driver options record.
    // Why: The caller dispatches on the step and uses the three parsed flags.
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
