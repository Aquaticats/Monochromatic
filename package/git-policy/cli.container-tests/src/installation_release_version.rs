//! What:
//!  The release metadata,
//!  version text and release precedence of one installation.
//! Why:
//!  An install names the wrapper tool and lock file,
//!  checks the release text printed by the installed wrapper and its root modes,
//!  and orders releases the way a rollback moves.
//!  Captured from `package/git-policy/cli/bin/native-install-steps-the-release-version.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { wrapperToolName, rootModesFirstRelease, compareReleases, ... } from './native-install-steps-the-release-version.ts';
//! ```

/// Import the shared refusal type the captured TypeScript throws for a malformed release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import `Ordering` so release comparisons return a typed less,
/// equal or greater answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // compareReleases returns a number whose sign is the ordering.
/// ```
use std::cmp::Ordering;

/// What:
///  `WRAPPER_TOOL_NAME` is the tool id the repository toolchain lock records the wrapper as.
/// Why:
///  The update step and machine-global lock reader name the same row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const wrapperToolName = 'cargo:monochromatic-git-policy-cli';
/// ```
pub const WRAPPER_TOOL_NAME: &str = "cargo:monochromatic-git-policy-cli";

/// What:
///  `LOCK_FILE_NAME` is the checkout lockfile an install writes.
/// Why:
///  The commit step names this path relative to the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const lockFileName = 'chromapm.lock.json';
/// ```
pub const LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// What:
///  `COMMIT_TIMING_FILE_NAME` is the wrapper's per-commit timing record beside the common Git directory.
/// Why:
///  The install report and its empty-record sentence both name this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const commitTimingFileName = 'monochromatic-git-policy-cli-commit-timing.jsonl';
/// ```
pub const COMMIT_TIMING_FILE_NAME: &str = "monochromatic-git-policy-cli-commit-timing.jsonl";

/// What:
///  `JOURNAL_IDENTIFIERS` are the service names one sample commit is read back from.
/// Why:
///  This release and an earlier service name both identify the same service entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const journalIdentifiers: readonly string[] = ['monochromatic-git-policy-cli', 'cli-git-service'];
/// ```
pub const JOURNAL_IDENTIFIERS: [&str; 2] = ["monochromatic-git-policy-cli", "cli-git-service"];

/// What:
///  `SUMMARY_LINE_LIMIT` is how many summary lines one step's report keeps.
/// Why:
///  The captured TypeScript cuts a long download log to one screenful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const summaryLineLimit = 40;
/// ```
pub const SUMMARY_LINE_LIMIT: usize = 40;

/// What:
///  `ROOT_MODE_WORDS` are the two words selecting the wrapper's root modes.
/// Why:
///  The root modes' version line joins these words before the release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const rootModeWords = ['monochromatic-git-policy-cli', 'zfs-root'] as const;
/// ```
pub const ROOT_MODE_WORDS: [&str; 2] = ["monochromatic-git-policy-cli", "zfs-root"];

/// What:
///  `ROOT_MODES_FIRST_RELEASE` is the first release whose build answers the root modes' words.
/// Why:
///  Releases before it skip the words check,
///  and releases from it must answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const rootModesFirstRelease = '0.6.1-alpha.46';
/// ```
pub const ROOT_MODES_FIRST_RELEASE: &str = "0.6.1-alpha.46";

/// What:
///  `ROOT_MODES_RELEASES` lists releases whose builds answer the root modes' words,
///  oldest first.
/// Why:
///  The floor is kept in step with this release list by the captured controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const rootModesReleases: readonly string[] = ['0.6.1-alpha.46', '0.6.1-alpha.47'];
/// ```
pub const ROOT_MODES_RELEASES: [&str; 2] = ["0.6.1-alpha.46", "0.6.1-alpha.47"];

/// What:
///  `RELEASE_CORE_LENGTH` is how many numeric components a release core has.
/// Why:
///  Parsing accepts exactly three dot-separated components before any prerelease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseCoreLength = 3;
/// ```
const RELEASE_CORE_LENGTH: usize = 3;

/// What:
///  `ParsedRelease` holds the three numeric core components and the prerelease identifiers.
///       `core` is `[f64; 3]` (siblings `[u64; 3]` and `Vec<f64>`) because JavaScript's
///  `Number` parses digit runs as floating-point values,
///  and `prerelease` is an owned `Vec<String>` (sibling `Vec<&str>`) because the parsed text
///  outlives the input slice used while splitting.
/// Why:
///  Ordering reads both parts without reparsing the release text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedRelease = { readonly core: readonly [number, number, number]; readonly prerelease: readonly string[] };
/// ```
struct ParsedRelease {
    /// What:
    /// `core` holds major,
    /// minor and patch in that order as floating-point values.
    /// Why:
    ///  JavaScript `Number` turns digit runs into numbers before they are compared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly core: readonly [number, number, number];
    /// ```
    core: [f64; RELEASE_CORE_LENGTH],
    /// What:
    /// `prerelease` holds the dot-separated identifiers after the first hyphen.
    /// Why:
    ///  Semantic precedence compares these identifier by identifier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly prerelease: readonly string[];
    /// ```
    prerelease: Vec<String>,
}

/// What:
///  `wrapper_version_line` builds the text an installed wrapper prints for one release.
/// Why:
///  An install refuses unless `git --version` contains this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperVersionLine({ version }: { version: string }): string {
///   return `monochromatic-git-policy-cli ${version},`;
/// }
/// ```
pub fn wrapper_version_line(version: &str) -> String {
    // What:
    //  `format!` builds an owned `String` (sibling `&str` would need a temporary buffer)
    //  from the captured sentence with the version inserted.
    // Why:
    //  The install compares the installed version line against this exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `monochromatic-git-policy-cli ${version},`;
    // ```
    return format!("monochromatic-git-policy-cli {version},");
}

/// What:
///  `root_modes_version_line` builds the text the installed build's root modes print.
/// Why:
///  An install compares `--version` output of the root modes against this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootModesVersionLine({ version }: { version: string }): string {
///   return `${rootModeWords.join(' ')} ${version}`;
/// }
/// ```
pub fn root_modes_version_line(version: &str) -> String {
    // What:
    //  `format!` joins the two root-mode words with a space and appends the version.
    // Why:
    //  The captured line has no comma after the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${rootModeWords.join(' ')} ${version}`;
    // ```
    return format!("{} {} {version}", ROOT_MODE_WORDS[0], ROOT_MODE_WORDS[1]);
}

/// What:
///  `is_count` tells whether one release part is one or more ASCII digits.
/// Why:
///  Only a digit run compares as a number;
///  Unicode digits and empty text refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCount(part: string): boolean {
///   if (part === '') return false;
///   for (let index = 0; index < part.length; index += 1) {
///     const character = part.charAt(index);
///     if (character < '0' || character > '9') return false;
///   }
///   return true;
/// }
/// ```
fn is_count(part: &str) -> bool {
    // What: An empty part has no digit to read, so it is not a count.
    // Why:
    //  The captured TypeScript rejects an empty component and an empty prerelease identifier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (part === '') return false;
    // ```
    if part.is_empty() {
        // What: `false` reports that empty text is not a digit run.
        // Why:
        //  Callers turn this answer into the captured refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What:
    //  `for` iterates Unicode scalars of the part.
    // Why:
    //  Every scalar must be an ASCII digit for the part to compare as a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of part) { ... }
    // ```
    for character in part.chars() {
        // What:
        //  `!character.is_ascii_digit()` tests the scalar outside `0` through `9`.
        // Why:
        //  JavaScript's comparison rejects Arabic-Indic digits and every non-digit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (character < '0' || character > '9') return false;
        // ```
        if !character.is_ascii_digit() {
            // What: `false` reports that this scalar ends the digit run.
            // Why:
            //  One non-digit refuses the whole release part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
    }
    // What: `true` reports that every scalar was an ASCII digit.
    // Why:
    //  A nonempty all-digit part compares as a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///  `not_a_release` builds the refusal sentence for a version this install cannot order.
/// Why:
///  Every malformed release branch prints the typed text and the accepted release shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notARelease({ version }: { version: string }): string {
///   return `${JSON.stringify(version)} is not a release this install can order: ...`;
/// }
/// ```
fn not_a_release(version: &str) -> String {
    // What:
    //  `serde_json::Value::from(version)` wraps the borrowed text as a JSON string value,
    //  and `.to_string()` writes the quoted, escaped text like `JSON.stringify`.
    // Why:
    //  Captured refusals quote the input with JSON escapes for quotes, newlines and backslashes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = JSON.stringify(version);
    // ```
    let quoted: String = serde_json::Value::from(version).to_string();
    // What:
    //  `format!` joins the quoted input and the captured refusal suffix.
    // Why:
    //  The message names what was typed and the shape a release has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${quoted} is not a release this install can order: ...`;
    // ```
    return format!(
        "{quoted} is not a release this install can order: give the release as major.minor.patch, such as 0.6.1 or 0.6.1-alpha.46, so an install can tell one release from another."
    );
}

/// What:
///  `parse_release` splits one release into its core and prerelease identifiers.
/// Why:
///  Ordering and root-mode answers refuse malformed text before comparing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRelease({ version }: { version: string }): ParsedRelease { ... }
/// ```
fn parse_release(version: &str) -> Result<ParsedRelease, InstallationGateError> {
    // What:
    //  `split_once('+')` finds the first build marker and the borrowed text before it.
    // Why:
    //  Build metadata never takes part in precedence, matching the captured `split('+')[0]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutBuild = version.split('+')[0] ?? '';
    // ```
    let without_build: &str = match version.split_once('+') {
        Some((before_build, _build)) => before_build,
        None => version,
    };
    // What:
    //  `find('-')` returns the byte index of the first hyphen, or `None` when absent.
    // Why:
    //  The first hyphen starts the prerelease part when present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hyphenAt = withoutBuild.indexOf('-');
    // ```
    let hyphen_at: Option<usize> = without_build.find('-');
    // What:
    //  `core_text` is the release text before the prerelease.
    // Why:
    //  Only the core is split into three numeric components.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const coreText = hyphenAt === -1 ? withoutBuild : withoutBuild.slice(0, hyphenAt);
    // ```
    let core_text: &str = match hyphen_at {
        Some(index) => &without_build[..index],
        None => without_build,
    };
    // What:
    //  `parts` collects the dot-separated core components as borrowed slices in a `Vec<&str>`
    //  (sibling `[&str; 3]` cannot be collected before the length is checked).
    // Why:
    //  The length and digit checks need to inspect each component before building the core numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = coreText.split('.');
    // ```
    let parts: Vec<&str> = core_text.split('.').collect();
    // What:
    //  A core whose component count is not three is refused.
    // Why:
    //  `0.6` and `0.6.1.2` are captured malformed releases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length !== releaseCoreLength) throw new NativeGateError(notARelease({ version }));
    // ```
    if parts.len() != RELEASE_CORE_LENGTH {
        // What: Wrap the refusal sentence in the error variant with `Err(...)`.
        // Why:  The caller propagates or records the refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(notARelease({ version }));
        // ```
        return Err(InstallationGateError::new(not_a_release(version)));
    }
    // What:
    //  `for` visits each core component by index.
    // Why:
    //  Each part must be an ASCII digit run before parsing it as a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!parts.every(isCount)) throw new NativeGateError(notARelease({ version }));
    // ```
    for part in parts.iter().copied() {
        // What: A non-count component refuses the release.
        // Why:  `0.6.x.1` and empty components are captured bad releases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isCount(part)) throw new NativeGateError(notARelease({ version }));
        // ```
        if !is_count(part) {
            // What: `Err` carries the refusal with the original version text.
            // Why:
            //  The error names what was typed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(notARelease({ version }));
            // ```
            return Err(InstallationGateError::new(not_a_release(version)));
        }
    }
    // What:
    //  `core` is the fixed-size array of three parsed floating-point numbers
    //  (sibling `Vec<f64>` is unnecessary once the length is known).
    // Why:
    //  Comparison walks exactly three components.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = parts.map(Number);
    // ```
    let mut core: [f64; RELEASE_CORE_LENGTH] = [0.0; RELEASE_CORE_LENGTH];
    // What:
    //  `for` fills each core slot from its digit run.
    // Why:
    //  The parsed numbers decide core precedence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [major, minor, patch] = numbers;
    // ```
    for index in 0..RELEASE_CORE_LENGTH {
        // What: `parts[index]` is one validated digit run.
        // Why:  Parsing it turns the text into a number for comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const part = parts[index];
        // ```
        let part: &str = parts[index];
        // What:
        //  `.parse::<f64>()` returns `Result<f64, ParseFloatError>` (sibling `parse::<u64>()` would wrap on long runs).
        // Why:
        //  JavaScript's `Number` uses floating-point parsing for digit runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = Number(part);
        // ```
        let value: f64 = match part.parse::<f64>() {
            Ok(number) => number,
            Err(_error) => return Err(InstallationGateError::new(not_a_release(version))),
        };
        // What: Store the parsed number at its core position.
        // Why:  Comparison reads the core in major, minor, patch order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // core[index] = value;
        // ```
        core[index] = value;
    }
    // What:
    //  `prerelease` is an owned `Vec<String>` of identifiers (sibling `Vec<&str>` would borrow from `without_build`).
    // Why:
    //  The parsed release must be returnable independent of the local slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prerelease: string[] = [];
    // ```
    let mut prerelease: Vec<String> = Vec::new();
    // What:
    //  A present hyphen makes the rest of the text the prerelease.
    // Why:
    //  A release without a hyphen has no prerelease identifiers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prerelease = hyphenAt === -1 ? [] : withoutBuild.slice(hyphenAt + 1).split('.');
    // ```
    if let Some(index) = hyphen_at {
        // What:
        //  `&without_build[index + 1..]` borrows the text after the first hyphen.
        // Why:
        //  Each dot-separated piece becomes one prerelease identifier.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prereleaseText = withoutBuild.slice(hyphenAt + 1);
        // ```
        let prerelease_text: &str = &without_build[index + 1..];
        // What:
        //  `split('.')` yields the identifier slices.
        // Why:
        //  An empty identifier between dots or at the end is a malformed release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const identifier of prereleaseText.split('.')) { ... }
        // ```
        for identifier in prerelease_text.split('.') {
            // What: An empty identifier refuses the release.
            // Why:
            //  `0.6.1-alpha..2`, `0.6.1-` and `0.6.1-alpha.+2` are captured malformed releases.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (identifier === '') throw new NativeGateError(notARelease({ version }));
            // ```
            if identifier.is_empty() {
                // What: `Err` wraps the malformed-version refusal.
                // Why:
                //  The caller receives the named release text in the sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new NativeGateError(notARelease({ version }));
                // ```
                return Err(InstallationGateError::new(not_a_release(version)));
            }
            // What:
            //  `String::from(identifier)` copies the borrowed identifier into an owned `String`
            //  (sibling `.to_owned()` does the same).
            // Why:
            //  The parsed release owns its identifiers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // prerelease.push(identifier);
            // ```
            prerelease.push(String::from(identifier));
        }
    }
    // What:
    //  `Ok(ParsedRelease { core, prerelease })` returns the success variant with the parsed parts.
    // Why:
    //  Comparison can now read both core and prerelease without parsing text again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { core, prerelease };
    // ```
    return Ok(ParsedRelease {
        core,
        prerelease,
    });
}

/// What:
///  `compare_utf16_text` orders two prerelease identifiers by JavaScript string comparison.
/// Why:
///  JavaScript compares strings by UTF-16 code unit order,
///  which can differ from Rust's UTF-8 code point order for supplementary characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareUtf16Text(left: string, right: string): number {
///   return left === right ? 0 : left < right ? -1 : 1;
/// }
/// ```
fn compare_utf16_text(
    left_text: &str,
    right_text: &str,
) -> Ordering {
    // What:
    //  `.encode_utf16()` yields an iterator of UTF-16 code units (siblings `.chars()` and `.bytes()`).
    // Why:
    //  JavaScript string comparison reads UTF-16 code units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftUnits = [...left].map(c => c.charCodeAt(0));
    // ```
    let mut left_units = left_text.encode_utf16();
    // What: `right_units` walks the other identifier's UTF-16 code units.
    // Why:  Each unit pair decides the lexical order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightUnits = [...right].map(c => c.charCodeAt(0));
    // ```
    let mut right_units = right_text.encode_utf16();
    // What:
    //  `loop` compares one unit from each side until one ends or they differ.
    // Why:
    //  This is the captured ternary `left < right ? -1 : 1` after equality.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:
        //  The tuple pattern inspects `.next()` on both unit iterators at once.
        // Why:
        //  A missing unit on one side decides the shorter order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = leftUnits.shift(); const b = rightUnits.shift();
        // ```
        match (left_units.next(), right_units.next()) {
            (None, None) => {
                // What: Both identifiers ended together, so they are equal.
                // Why:
                //  This is the captured `left === right ? 0` branch.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 0;
                // ```
                return Ordering::Equal;
            }
            (None, Some(_right_unit)) => {
                // What: The left identifier ended first, so it sorts lower.
                // Why:
                //  A shorter prefix is below the longer text under JavaScript comparison.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return -1;
                // ```
                return Ordering::Less;
            }
            (Some(_left_unit), None) => {
                // What: The right identifier ended first, so the left sorts higher.
                // Why:
                //  The captured `left < right` is false, so the answer is positive.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 1;
                // ```
                return Ordering::Greater;
            }
            (Some(left_unit), Some(right_unit)) => {
                // What: Compare the two current UTF-16 code units.
                // Why:  The first differing unit decides the answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (a < b) return -1; if (a > b) return 1;
                // ```
                if left_unit < right_unit {
                    // What: A smaller left unit sorts the left identifier lower.
                    // Why:
                    //  Lexical order is decided at the first differing unit.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return -1;
                    // ```
                    return Ordering::Less;
                }
                if left_unit > right_unit {
                    // What: A larger left unit sorts the left identifier higher.
                    // Why:
                    //  The captured TypeScript returns positive for the same comparison.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return 1;
                    // ```
                    return Ordering::Greater;
                }
            }
        }
    }
}

/// What:
///  `compare_identifiers` orders two prerelease identifiers by semantic version rules.
/// Why:
///  Numeric identifiers compare as numbers and below alphanumeric ones,
///  while alphanumeric identifiers compare lexically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareIdentifiers({ left, right }): number { ... }
/// ```
fn compare_identifiers(
    left_identifier: &str,
    right_identifier: &str,
) -> Ordering {
    // What:
    //  `left_is_count` reports whether the left identifier is an ASCII digit run.
    // Why:
    //  Numeric identifiers are compared numerically and sort below words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftIsCount = isCount(left);
    // ```
    let left_is_count: bool = is_count(left_identifier);
    // What: `right_is_count` reports the same for the right identifier.
    // Why:  The pair of answers selects the comparison rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightIsCount = isCount(right);
    // ```
    let right_is_count: bool = is_count(right_identifier);
    // What: Two numeric identifiers compare as numbers.
    // Why:
    //  `alpha.9` sorts before `alpha.10`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leftIsCount && rightIsCount) return Number(left) - Number(right);
    // ```
    if left_is_count && right_is_count {
        // What:
        //  `parse::<f64>()` reads the left digit run as a JavaScript-style number.
        // Why:
        //  Its difference decides the order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const leftNumber = Number(left);
        // ```
        let left_number: f64 = match left_identifier.parse::<f64>() {
            Ok(number) => number,
            Err(_error) => 0.0,
        };
        // What: `right_number` reads the right digit run as a number.
        // Why:  Numeric comparison subtracts the two values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rightNumber = Number(right);
        // ```
        let right_number: f64 = match right_identifier.parse::<f64>() {
            Ok(number) => number,
            Err(_error) => 0.0,
        };
        // What:
        //  `left_number - right_number` is the captured numeric difference
        //  (sibling a direct `partial_cmp` would not handle infinity subtraction the same way).
        // Why:
        //  Only the sign decides the ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const difference = leftNumber - rightNumber;
        // ```
        let difference: f64 = left_number - right_number;
        // What: A negative difference means the left identifier is lower.
        // Why:  The captured comparator returns it directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (difference < 0) return -1;
        // ```
        if difference < 0.0 {
            // What: `Ordering::Less` is the typed negative comparison answer.
            // Why:
            //  Callers compare the ordering without interpreting a number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -1;
            // ```
            return Ordering::Less;
        }
        // What: A positive difference means the left identifier is higher.
        // Why:  The captured comparator returns a positive number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (difference > 0) return 1;
        // ```
        if difference > 0.0 {
            // What: `Ordering::Greater` is the typed positive comparison answer.
            // Why:
            //  The two numeric identifiers are no longer equal in value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 1;
            // ```
            return Ordering::Greater;
        }
        // What: Zero difference means the numeric identifiers are equal.
        // Why:
        //  Leading zeros compare as the same number, as the captured `01` versus `1` case shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ordering::Equal;
    }
    // What: A numeric left identifier sorts below an alphanumeric right identifier.
    // Why:  The captured `1` versus `alpha` pair is ordered this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leftIsCount) return -1;
    // ```
    if left_is_count {
        // What: `Ordering::Less` reports the numeric identifier first.
        // Why:
        //  Semantic precedence puts numerals below words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return -1;
        // ```
        return Ordering::Less;
    }
    // What: A numeric right identifier sorts below an alphanumeric left identifier.
    // Why:  The captured `alpha` versus `1` pair is order the other way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rightIsCount) return 1;
    // ```
    if right_is_count {
        // What: `Ordering::Greater` reports the numeric right identifier first.
        // Why:
        //  The left alphanumeric identifier sorts above it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return Ordering::Greater;
    }
    // What:
    //  Fall through to lexical comparison of two alphanumeric identifiers.
    // Why:
    //  `alpha` sorts before `beta`, and hyphens stay part of the identifier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left === right) return 0; return left < right ? -1 : 1;
    // ```
    return compare_utf16_text(left_identifier, right_identifier);
}

/// What:
///  `compare_releases` compares two releases by semantic version precedence.
/// Why:
///  A rollback moves by this order,
///  and the root-mode floor is decided by comparing a release with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compareReleases({ left, right }): number { ... }
/// ```
pub fn compare_releases(
    left: &str,
    right: &str,
) -> Result<Ordering, InstallationGateError> {
    // What:
    //  `one` is the parsed left release.
    // Why:
    //  Parsing left first matches the captured refusal when both texts are malformed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = parseRelease({ version: left });
    // ```
    let one: ParsedRelease = parse_release(left)?;
    // What: `other` is the parsed right release.
    // Why:  Both sides are parsed before any comparison starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const other = parseRelease({ version: right });
    // ```
    let other: ParsedRelease = parse_release(right)?;
    // What:
    //  `for` walks major, minor and patch in order.
    // Why:
    //  The first differing core component decides the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < releaseCoreLength; index += 1) { ... }
    // ```
    for index in 0..RELEASE_CORE_LENGTH {
        // What: `one_part` reads the left component at this position.
        // Why:  Components compare only at the same position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const onePart = one.core[index];
        // ```
        let one_part: f64 = one.core[index];
        // What: `other_part` reads the right component at this position.
        // Why:  The pair decides whether the core differs here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const otherPart = other.core[index];
        // ```
        let other_part: f64 = other.core[index];
        // What: A smaller left component returns lower.
        // Why:
        //  Core precedence is numeric.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (onePart < otherPart) return -1;
        // ```
        if one_part < other_part {
            // What: `Ordering::Less` reports the left release lower.
            // Why:
            //  A smaller major, minor or patch wins before prerelease checks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return difference;
            // ```
            return Ok(Ordering::Less);
        }
        // What: A larger left component returns higher.
        // Why:  The first nonzero difference decides the order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (onePart > otherPart) return 1;
        // ```
        if one_part > other_part {
            // What: `Ordering::Greater` reports the left release higher.
            // Why:
            //  The core has already decided the comparison.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return difference;
            // ```
            return Ok(Ordering::Greater);
        }
    }
    // What:
    //  `one_identifiers` borrows the left prerelease identifier list.
    // Why:
    //  Only equal cores reach the prerelease comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneIdentifiers = one.prerelease;
    // ```
    let one_identifiers: &[String] = one.prerelease.as_slice();
    // What: `other_identifiers` borrows the right prerelease identifier list.
    // Why:  Both lists are compared pairwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherIdentifiers = other.prerelease;
    // ```
    let other_identifiers: &[String] = other.prerelease.as_slice();
    // What:
    //  A release without a prerelease sorts above every prerelease of the same core.
    // Why:
    //  The captured `0.6.1` is above `0.6.1-alpha`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (oneIdentifiers.length === 0) return otherIdentifiers.length === 0 ? 0 : 1;
    // ```
    if one_identifiers.is_empty() {
        // What: Both without prerelease means the same release.
        // Why:  Equal cores and empty prerelease lists compare equal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (otherIdentifiers.length === 0) return Ok(Ordering::Equal);
        // ```
        if other_identifiers.is_empty() {
            // What: `Ok(Ordering::Equal)` reports the two releases equal.
            // Why:  No parsed component differs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 0;
            // ```
            return Ok(Ordering::Equal);
        }
        // What: Left has no prerelease while right does, so left is higher.
        // Why:  This is the captured release-above-prerelease rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return Ok(Ordering::Greater);
    }
    // What: Left has a prerelease while right does not, so left is lower.
    // Why:  The same rule orders a prerelease below its release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (otherIdentifiers.length === 0) return -1;
    // ```
    if other_identifiers.is_empty() {
        // What: `Ok(Ordering::Less)` reports the prerelease first.
        // Why:
        //  A release with a prerelease sits below the bare release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return -1;
        // ```
        return Ok(Ordering::Less);
    }
    // What:
    //  `shared` is the smaller identifier count, the range compared pairwise.
    // Why:
    //  Identifiers only compare where both releases have one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = Math.min(oneIdentifiers.length, otherIdentifiers.length);
    // ```
    let shared: usize = if one_identifiers.len() < other_identifiers.len() {
        one_identifiers.len()
    } else {
        other_identifiers.len()
    };
    // What:
    //  `for` walks the shared identifier positions.
    // Why:
    //  The first differing pair decides the release order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < shared; index += 1) { ... }
    // ```
    for index in 0..shared {
        // What: `one_identifier` borrows the left identifier at this position.
        // Why:  Identifier comparison reads both sides at one position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = oneIdentifiers[index];
        // ```
        let one_identifier: &str = one_identifiers[index].as_str();
        // What: `other_identifier` borrows the right identifier at this position.
        // Why:  The pair decides whether ordering is settled here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const right = otherIdentifiers[index];
        // ```
        let other_identifier: &str = other_identifiers[index].as_str();
        // What:
        //  `order` is the typed comparison of these two identifiers.
        // Why:
        //  A non-equal answer decides the release comparison at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const difference = compareIdentifiers({ left, right });
        // ```
        let order: Ordering = compare_identifiers(one_identifier, other_identifier);
        // What: A non-equal identifier pair returns its ordering.
        // Why:
        //  Later identifiers never override the first differing pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (difference !== 0) return difference;
        // ```
        if order != Ordering::Equal {
            // What: `Ok(order)` returns the deciding comparison answer.
            // Why:
            //  The release order follows this identifier pair.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return difference;
            // ```
            return Ok(order);
        }
    }
    // What:
    //  The identifier lists agreed through the shorter one,
    //  so the longer list is higher.
    // Why:
    //  The captured `alpha.1` is above `alpha`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return oneIdentifiers.length - otherIdentifiers.length;
    // ```
    return Ok(one_identifiers.len().cmp(&other_identifiers.len()));
}

/// What:
///  `release_answers_the_root_modes` tells whether one release's build answers the root modes' words.
/// Why:
///  An install asks this before its first step,
///  refusing malformed releases and skipping the words check only before the floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function releaseAnswersTheRootModes({ version }: { version: string }): boolean {
///   return compareReleases({ left: version, right: rootModesFirstRelease }) >= 0;
/// }
/// ```
pub fn release_answers_the_root_modes(version: &str) -> Result<bool, InstallationGateError> {
    // What:
    //  `order` compares the asked release with the floor release.
    // Why:
    //  The captured rule is one comparison at or above the floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = compareReleases({ left: version, right: rootModesFirstRelease });
    // ```
    let order: Ordering = compare_releases(version, ROOT_MODES_FIRST_RELEASE)?;
    // What:
    //  `order != Ordering::Less` includes equal and greater releases.
    // Why:
    //  The floor release itself answers the words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return order >= 0;
    // ```
    return Ok(order != Ordering::Less);
}
