//! What:
//!     Reads the words of `mvm scan-a-branch` and prints its usage.
//! Why:
//!     A handed listing answers without Node,
//!     and a wrong word is refused with the parser's own words and status two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-main.ts: parseBranchScanArguments and USAGE
//! ```

/// What the command prints when it is asked how it is used.
/// What:
///     This is today's `USAGE` text from `package/mvm/cli/src/branch-scan-main.ts`.
///     Its sibling is the one-line help each other command prints.
/// Why:
///     `mvm scan-a-branch --help` prints these exact words on standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE = `mvm scan-a-branch: scan what a branch adds for traces a branch may not publish ...`;
/// ```
pub(crate) const USAGE: &str =
    "mvm scan-a-branch: scan what a branch adds for traces a branch may not publish

Usage: mvm scan-a-branch [--base <ref>] [--head <ref>] [--live-listing <file>] [--backend <kind>]

  --base <ref>         what the branch is read against, origin/main when omitted
  --head <ref>         the side the scan reads, HEAD when omitted
  --live-listing <file>
                       a file of live machine names, one per line; the scan calls
                       no provider when it is given, and prints no name from it
  --backend <kind>     the backend a listing is made through when no file is
                       given, also MVM_BACKEND

Exits 0 when nothing of a refusing class is found, its own status 1 when
something is, and its refusal status 2 when the branch could not be read.
Each finding prints its place and its class, never the text it matched.";

/// The base a branch is read against when the caller names none.
/// What:
///     This is today's `DEFAULT_BASE_REF` from `package/mvm/cli/src/branch-scan-what-a-branch-adds.ts`.
///     Its sibling is {@link DEFAULT_HEAD_REF}.
/// Why:
///     A branch is published as what it adds to the remote's main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_BASE_REF = 'origin/main';
/// ```
const DEFAULT_BASE_REF: &str = "origin/main";

/// The side of the range a scan reads when the caller names none.
/// What:
///     This is today's `DEFAULT_HEAD_REF` from `package/mvm/cli/src/branch-scan-what-a-branch-adds.ts`.
///     Its sibling is {@link DEFAULT_BASE_REF}.
/// Why:
///     A round's work stands at `HEAD` unless it names another side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_HEAD_REF = 'HEAD';
/// ```
const DEFAULT_HEAD_REF: &str = "HEAD";

/// The words one scan call named,
/// with today's defaults filled in.
/// What:
///     `ScanOptions` holds the two sides of the range,
/// whether help was asked,
/// and the listing file when one was handed.
///     Its sibling is the default listing a provider makes,
/// which this module never reads.
/// Why:
///     The parser fills these once and the run reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchScanArguments = { base: string; head: string; help: boolean; liveListingPath?: string };
/// ```
pub(crate) struct ScanOptions {
    /// What:
    /// what the branch is read against.
    /// Why:
    /// the Git reads name it.
    pub(crate) base: String,
    /// What:
    /// the side the scan reads.
    /// Why:
    /// the Git reads and the tree read name it.
    pub(crate) head: String,
    /// What:
    /// whether the caller asked how the command is used.
    /// Why:
    /// help prints the usage and stops.
    pub(crate) help: bool,
    /// What:
    /// the listing file the caller handed,
    /// or nothing.
    /// Why:
    /// no file means a provider must list the machines.
    pub(crate) live_listing: Option<String>,
}

/// What:
///     `fn parse(words: &[String]) -> Result<ScanOptions, String>` reads the scan's own words.
/// Why:
///     A word the caller may not give is refused with Node's parser's own words and the scan's status two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBranchScanArguments({ argv }): BranchScanArguments
/// ```
pub(crate) fn parse(words: &[String]) -> Result<ScanOptions, String> {
    let mut base: String = String::from(DEFAULT_BASE_REF);
    let mut head: String = String::from(DEFAULT_HEAD_REF);
    let mut help: bool = false;
    let mut live_listing: Option<String> = None;
    let mut index: usize = 0;
    while index < words.len() {
        // What: the current word, borrowed from the list, before the index moves past it.
        // Why:  an option's value may be the next word.
        let word: &str = words[index].as_str();
        index += 1;
        if word == "--" {
            if let Some(unexpected) = words.get(index) {
                return Err(unexpected_argument(unexpected.as_str()));
            }
            break;
        }
        if !word.starts_with('-') || word == "-" {
            return Err(unexpected_argument(word));
        }
        // What: `find('=')` splits `--base=HEAD~1` into its name and its inline value.
        // Why:  node's parser accepts an option value written with an equals sign.
        let at: Option<usize> = word.find('=');
        let name: &str = match at {
            Some(position) => &word[..position],
            None => word,
        };
        let inline_value: Option<&str> = match at {
            Some(position) => Some(&word[position + 1..]),
            None => None,
        };
        if name == "--help" {
            if inline_value.is_some() {
                return Err(String::from("Option '--help' does not take an argument"));
            }
            help = true;
            continue;
        }
        let known: bool =
            name == "--base" || name == "--head" || name == "--live-listing" || name == "--backend";
        if !known {
            return Err(format!("Unknown option '{name}'"));
        }
        let value: String = match inline_value {
            Some(inline) => String::from(inline),
            None => match words.get(index) {
                None => return Err(format!("Option '{name} <value>' argument missing")),
                Some(next) => {
                    let next_word: &str = next.as_str();
                    if next_word.starts_with('-') && next_word != "-" {
                        return Err(format!(
                            "Option '{name}' argument is ambiguous.\nDid you forget to specify the option argument for '{name}'?\nTo specify an option argument starting with a dash use '{name}=-XYZ'."
                        ));
                    }
                    index += 1;
                    String::from(next_word)
                }
            },
        };
        if name == "--base" {
            base = value;
            continue;
        }
        if name == "--head" {
            head = value;
            continue;
        }
        if name == "--live-listing" {
            live_listing = Some(value);
            continue;
        }
    }
    return Ok(ScanOptions {
        base,
        head,
        help,
        live_listing,
    });
}

/// What:
///     `fn unexpected_argument(word: &str) -> String` builds Node's refusal for a word that belongs to no option.
/// Why:
///     Today's parser takes no positional word and names it in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unexpectedArgument(word: string): string { return `Unexpected argument '${word}'. This command does not take positional arguments`; }
/// ```
fn unexpected_argument(word: &str) -> String {
    return format!(
        "Unexpected argument '{word}'. This command does not take positional arguments"
    );
}
