//! What:
//!  The scan that reads one source file of this crate for a child start or a child wait
//!  that names no bound of its own.
//! Why:
//!  The owner's rule for every wait is "nothing should ever wait forever or indefinitely",
//!  and it holds a control as much as the program it proves:
//!  a control file that ran `git --version` with no bound gave no verdict until a review's own deadline ended it,
//!  and a hung control file held a Pi run for six hours
//!  (issue 6436).
//!  The scans beside this one read the release files,
//!  which are the files no `cfg(test)` gates,
//!  so a control's own start is outside their scope;
//!  this one reads the files the build compiles for tests only.
//!  It answers only which line and which call;
//!  the guard beside it says what the repair is and which sites the tree still holds.
//! Gotcha:
//!  The scan is textual and reads one line with a window beside it.
//!  A bound a macro expands to,
//!  a bound a glob import hides behind another name,
//!  and a bound more than two lines below its wait are not seen,
//!  so each of those reads as an unbounded wait here.
//!  A `.spawn()` is not a site at all:
//!  the wait it leads to is reported where it is written,
//!  and a child no helper owns is `test_children_owned_tests.rs`'s subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function unboundedStarts(text: string): Site[]   // throws when the file cannot be read
//! ```

use super::blocking_code_off_the_runtime_tests::read_the_code_of;

/// The calls that hold a control on a child process until the child ends:
/// the wait for its output,
/// the wait for its status,
/// the wait for its ending,
/// and the wait for its ending beside its two pipes.
/// Why `.spawn()` is absent:
///  a start is not a wait;
/// the wait a start leads to is reported on the line that makes it,
///  and a child that no helper owns is refused by `test_children_owned_tests.rs`.
const WAIT_CALLS: &[&str] = &[".output(", ".status(", ".wait(", ".wait_with_output("];

/// The helpers of this crate that end their own wait with a bound,
/// named as the call that reaches one.
/// A line that hands its work to one of them holds no unbounded wait,
/// because the bound is the helper's and this scan cannot see inside it.
/// Why the ownership helpers are absent:
///  `spawn_owned` and `own_group` hand the child's *ending* to the test thread's fixtures and bound no wait,
///  so the wait a control makes on such a child is a site like any other.
const BOUNDED_HELPERS: &[&str] = &[
    // A query of real Git, given a `Duration` by its caller.
    "real_git_within(",
    // A command whose wait carries a ceiling, given a `Duration` by its caller.
    "output_of_within_bound(",
    // A child waited for within a ceiling.
    "wait_within(",
    // Work run on a thread under a deadline.
    "finished_within(",
    "finished_within_at(",
    // A wait that ends when the run stops moving or the test runner ends the test.
    "wait_until(",
    "wait_until_for(",
    // A pipe asked whether it has ended by a moment.
    "has_ended_within(",
    // A control of this test binary started, waited for and killed at a deadline.
    "finished(",
    "passed(",
];

/// The words a bound is written with,
/// so a wait whose line or whose two following lines state one of them is bounded here.
/// Why these words and not every name:
///  a bound this crate writes is a `Duration` or a constant named for it,
/// and a longer list would excuse a wait by coincidence.
/// Gotcha:
///  the word alone is what is read,
/// so a `Duration` written beside a wait that never applies it excuses that wait.
const BOUND_WORDS: &[&str] = &[
    "Duration", "BOUND", "CEILING", "DEADLINE", "PATIENCE", "TIMEOUT",
];

/// How many lines below a wait its bound may stand,
/// because a bound this crate writes is passed on the line the wait continues to.
const BOUND_WINDOW_BELOW: usize = 2;

/// How many lines above a wait its bound may stand,
/// which reaches a `let bound: Duration = ...` written on the line before.
const BOUND_WINDOW_ABOVE: usize = 1;

/// What:
///  `struct Site { ... }` is one unbounded child wait of a source file:
///  the line it is written on,
///  the call that makes it,
///  and the function it stands in.
///  `&'static str` is a borrowed text that lives as long as the program (siblings:
///  `String`,
///  an owned buffer;
///  `&str`,
///  a borrow of some other text).
/// Why:
///  A finding names a line a person can open and the call to look for there,
///  and the call is one of a fixed list of spellings,
///  so it is borrowed from that list rather than copied.
///  The function is what an excuse names the site by,
///  because a line number moves with every line an edit writes above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Site = { line: number; call: string; item: string };
/// ```
#[derive(Debug, Clone)]
pub(super) struct Site {
    /// The one-based number of the line the wait is written on.
    pub(super) line: usize,
    /// The call that makes the wait,
    /// as one of `WAIT_CALLS` spells it.
    pub(super) call: &'static str,
    /// The function the wait stands in,
    /// by the name its `fn` declaration gives it,
    /// and empty where no declaration encloses it.
    pub(super) item: String,
}

/// The words a `fn` declaration writes before its own keyword,
/// as one word each:
/// the bare `pub`,
/// the `const` and `async` qualifiers,
/// and `unsafe` or `extern` before the `fn`.
/// Why a list at all:
///  a declaration is read by finding the word `fn`,
/// and a line that opens with one of these words is no declaration when no `fn` follows it.
///  A visibility that carries a bracket of its own,
///  `pub(crate)` or `pub(in path)`,
/// is read by the reader itself rather than by this list.
const DECLARATION_WORDS: &[&str] = &["pub", "const", "async", "unsafe", "extern"];

/// What:
///  `pub(super) fn item_a_line_declares(line: &str) -> Option<String>` is the name of the function a line declares,
///  or nothing where the line declares none.
///  The line is the text `read_the_code_of` masks,
///  whose comments and whose literals' bytes are spaces.
///  `Option<String>` is "a name or nothing" (sibling:
///  `Result<String, String>`,
///  which would have to say what is wrong with a line that is simply no declaration).
/// Why:
///  A site names the function it stands in,
///  so a doc line written above the wait leaves its excuse standing,
///  while a wait that moved into another function is a finding.
///  `String` and not `&str` because the name is kept beside the site,
///  past the line it was read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemALineDeclares(line: string): string | undefined
/// ```
pub(super) fn item_a_line_declares(line: &str) -> Option<String> {
    // What: `split_whitespace` cuts the line at every run of spaces, and it skips the indentation before the first word.
    // Why:  a method's declaration is indented, and a declaration's name is the word after `fn`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = line.trimStart().split(/\s+/);
    // ```
    let mut words: std::str::SplitWhitespace<'_> = line.split_whitespace();
    // What: `inside_a_visibility` says whether the words being read are the path of a `pub(in ...)` visibility.
    // Why:  that path may hold a space or a `::`, so its words are none of the declaration's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let insideAVisibility = false;
    // ```
    let mut inside_a_visibility: bool = false;
    // What: `?` hands the caller nothing when the line holds no word at all.
    // Why:  a line that opens with no word declares no function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = words.next(); if (first === undefined) return undefined;
    // ```
    let mut current: &str = words.next()?;
    loop {
        if inside_a_visibility {
            // What: `ends_with(')')` is the word that closes the visibility's bracket.
            // Why:  the declaration's own words start after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current.endsWith(')')) { insideAVisibility = false; }
            // ```
            if current.ends_with(')') {
                inside_a_visibility = false;
            }
            current = words.next()?;
            continue;
        }
        // What: a word that opens a `pub(` bracket starts a visibility, and `ends_with(')')` says whether the bracket
        //       closes in that same word.
        // Why:  `pub(crate)` closes at once, where `pub(in crate::a)` spans three words, and neither is the `fn`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current.startsWith('pub(')) { insideAVisibility = !current.endsWith(')'); current = words.next(); continue; }
        // ```
        if current.starts_with("pub(") {
            inside_a_visibility = !current.ends_with(')');
            current = words.next()?;
            continue;
        }
        // What: `any` answers whether the word is one of `DECLARATION_WORDS`.
        // Why:  a qualifier before `fn` is stepped over, and the `fn` after it is what is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (DECLARATION_WORDS.includes(current)) { current = words.next(); continue; }
        // ```
        if DECLARATION_WORDS.iter().any(|allowed| {
            return *allowed == current;
        }) {
            current = words.next()?;
            continue;
        }
        break;
    }
    if current != "fn" {
        return None;
    }
    // What: `?` hands the caller nothing when the `fn` keyword ends the line with no name after it.
    // Why:  nothing is declared by a line that names no function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = words.next(); if (declared === undefined) return undefined;
    // ```
    let declared: &str = words.next()?;
    // What: `find` answers the first character that is neither a letter or digit nor `_`, and `unwrap_or` reads the
    //       whole word's length when every character belongs to a name.
    // Why:  `executable(` and `git_with<T>(` carry the parameter list or the type parameters, which are no part of the
    //       name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = declared.search(/[^A-Za-z0-9_]/); const end = cut === -1 ? declared.length : cut;
    // ```
    let cut: usize = declared
        .find(|character: char| {
            return !(character.is_alphanumeric() || character == '_');
        })
        .unwrap_or(declared.len());
    if cut == 0 {
        return None;
    }
    // What: `String::from` copies the name into an owned buffer, and `&declared[..cut]` borrows the part before the cut.
    // Why:  the name outlives the line's own text, so the copy is the site's to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return declared.slice(0, cut);
    // ```
    return Some(String::from(&declared[..cut]));
}

/// What:
///  `fn bounded_near(lines: &[String], index: usize) -> bool` says whether the wait on line
///  `index` has a bound this scan can see:
///  a bounded helper,
///  or a word a bound is written with,
///  on its own line or within the window beside it.
///  `&[String]` is a borrowed list of owned texts (siblings:
///  `Vec<String>`,
///  the list this borrows from;
///  `&[&str]`,
///  a list of borrows).
/// Why:
///  The fix the guard names is a helper call,
///  and a `Duration` the scan can see is the other way this crate bounds a wait,
///  so both have to count or the guard reports lines that are already bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundedNear(lines: string[], index: number): boolean {
///   const window = lines.slice(Math.max(0, index - 1), index + 3).join('\n');
///   return BOUNDED_HELPERS_CONCAT.some((h) => window.includes(h)) || BOUND_WORDS.some((w) => window.includes(w));
/// }
/// ```
fn bounded_near(
    lines: &[String],
    index: usize,
) -> bool {
    let from: usize = index.saturating_sub(BOUND_WINDOW_ABOVE);
    let to: usize = (index + BOUND_WINDOW_BELOW + 1).min(lines.len());
    // What: `join` puts one newline between the lines it kept, so a needle that spans two lines of code still reads.
    // Why: a wait and its `arguments` may be written on separate lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = lines.slice(from, to).join('\n');
    // ```
    let window: String = lines[from..to].join("\n");
    let named_helper: bool = BOUNDED_HELPERS.iter().any(|helper| {
        return window.contains(helper);
    });
    if named_helper {
        return true;
    }
    // What: `any` stops at the first word the window holds.
    // Why:  one bound is enough to make the wait bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return BOUND_WORDS.some((word) => window.includes(word));
    // ```
    return BOUND_WORDS.iter().any(|word| {
        return window.contains(word);
    });
}

/// What:
///  `pub(super) fn unbounded_starts(text: &str) -> Result<Vec<Site>, String>` lists every child wait of one source file
///  that names no bound,
///  as the line it is on and the call that makes it.
///  `Result<Vec<Site>, String>` is "the sites or one text saying what is wrong" (sibling:
///  `Option<Vec<Site>>`,
///  which cannot say why).
/// Why:
///  The guard fails on a site,
///  and a file it cannot read is an error rather than a file with no sites,
///  so no control escapes the ban by an unreadable literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unboundedStarts(text: string): Site[]  // throws Error
/// ```
pub(super) fn unbounded_starts(text: &str) -> Result<Vec<Site>, String> {
    // What: `masked` is every line with comments and the inside of every literal replaced by spaces.
    // Why:  a planted text or a doc line that names a call is not a call,
    // and this folder's own files quote the calls they look for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const masked = readTheCodeOf(text);   // throws when a literal never closes
    // ```
    let masked: Vec<String> = read_the_code_of(text)?.masked;
    let mut found: Vec<Site> = Vec::new();
    // What: the function every wait below it stands in, until a line declares another.
    // Why:  a site names the function it stands in, and a wait outside every function names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let item = '';
    // ```
    let mut item: String = String::new();
    for (index, line) in masked.iter().enumerate() {
        // What: `item_a_line_declares` reads the name a line declares, or nothing.
        // Why:  the waits after this line stand in that function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const declared = itemALineDeclares(line); if (declared !== undefined) item = declared;
        // ```
        if let Some(declared) = item_a_line_declares(line.as_str()) {
            item = declared;
        }
        // What: `find` answers the first call of the list the line holds, or nothing.
        // Why:  one line is one site, so a line that waits twice is named once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = WAIT_CALLS.find((each) => line.includes(each));
        // ```
        let Some(call) = WAIT_CALLS.iter().find(|each| {
            return line.contains(**each);
        }) else {
            continue;
        };
        if bounded_near(masked.as_slice(), index) {
            continue;
        }
        found.push(Site {
            line: index + 1,
            call: *call,
            // What: `clone` copies the function's name into the site's own buffer.
            // Why:  the site is kept past this loop, and the name is read again by the guard.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push({ line: index + 1, call, item: item });
            // ```
            item: item.clone(),
        });
    }
    return Ok(found);
}
