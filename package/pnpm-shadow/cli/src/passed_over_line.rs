//! What:
//! The words the shadow prints for each entry the `PATH` lookup passed over,
//! in the one line a person reads when no real `pnpm` was found.
//! Why:
//! A reason is for the code;
//! a person needs to know what stands at the entry,
//! whether a real `pnpm` could stand there,
//! and which command removes or repairs it.
//! Every sentence is built here,
//! so the line has one home and a test can read it whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passed-over-line.ts
//! export function passedOverLine(entries: PassedOver[], name: string): string { ... }
//! ```

/// Imports the skip reason and the one entry the lookup passed over.
use crate::lookup_skip::{
    PassedOver,
    SkipReason,
};
/// Imports the rule this crate writes a path with when the path is part of a line.
use crate::shadow_identity::path_text;

/// What:
/// `fn symbol_for_a_count(count: usize) -> &'static str` answers `entry` for one and `entries` for any other count.
/// Why:
/// The opening line names how many entries it is about,
/// and "1 entries" reads as a mistake in a line a person is already puzzled by.
/// `usize` and not `u32` because a count of list entries is what `Vec::len` answers (the sibling `u8` would not hold
/// a long `PATH`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const symbolForACount = (count: number): string => (count === 1 ? 'entry' : 'entries');
/// ```
fn symbol_for_a_count(count: usize) -> &'static str {
    if count == 1 {
        // What:     A `&'static str` is borrowed text that lives as long as the program: this literal is inside the
        // binary, so nothing has to own or free it.
        // Why:      One entry takes the singular word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'entry';
        // ```
        return "entry";
    }
    // What:     The other literal is the plural word, borrowed the same way.
    // Why:      Two or more entries take it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'entries';
    // ```
    return "entries";
}

/// What:
/// `fn reason_words(reason: &SkipReason, name: &str) -> String` is the sentence for one reason:
/// what stands at the entry,
/// and what removes or repairs it.
/// `&SkipReason` lends the reason without taking it,
/// and `name` is the tool's name,
/// so the words follow the constant the lookup searched with.
/// Why:
/// The reason is all a person needs to act,
/// and the same sentence has to appear wherever the reason does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasonWords = (reason: SkipReason, name: string): string => { switch (reason.kind) { ... } };
/// ```
fn reason_words(
    reason: &SkipReason,
    name: &str,
) -> String {
    // What:     `match reason { ... }` takes the reason apart by its case, and every arm answers the sentence for one
    // case; the compiler refuses a case nobody wrote a sentence for.
    // Why:      A reason that reached the line without words would print an empty line, which is the defect this
    // module exists to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (reason.kind) { case 'empty-entry': return '...'; /* ... */ }
    // ```
    return match reason {
        // What:     `SkipReason::EmptyEntry` is the case of a `PATH` entry that held no bytes.
        // Why:      The person has to be told that the entry exists and was never searched, and that naming the folder
        // in full is what searches it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'empty-entry': return `an entry that is empty is never searched, because a shell reads it as the folder the command stands in: write that folder out in full in PATH if the ${name} you want stands there`;
        // ```
        SkipReason::EmptyEntry => format!(
            "an entry that is empty is never searched, because a shell reads it as the folder the command stands in: write that folder out in full in PATH if the {name} you want stands there"
        ),
        // What:     `SkipReason::DanglingLink` is the case of a symbolic link that leads to no file.
        // Why:      It is the state an upgrade in progress leaves behind, and repairing the link or reinstalling is
        // what ends it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'dangling-link': return `is a symbolic link that leads to no file, which an upgrade in progress leaves behind: point it at the real ${name}, or remove it and install ${name} again`;
        // ```
        SkipReason::DanglingLink => format!(
            "is a symbolic link that leads to no file, which an upgrade in progress leaves behind: point it at the real {name}, or remove it and install {name} again"
        ),
        // What:     `SkipReason::Folder` is the case of a folder where the program should stand.
        // Why:      A folder is removed or renamed, and a person who meant to hold `pnpm` somewhere gets that choice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'folder': return `is a folder, not a program: remove it, or rename it if it was meant to hold something`;
        // ```
        SkipReason::Folder => String::from(
            "is a folder, not a program: remove it, or rename it if it was meant to hold something",
        ),
        // What:     `SkipReason::NoExecuteBit` is the case of a file no user may run.
        // Why:      The missing bit is named together with the one command that gives it, which is the whole repair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'no-execute-bit': return `is a file with no execute bit, so no shell can run it: run \`chmod +x\` on it, or remove it`;
        // ```
        SkipReason::NoExecuteBit => String::from(
            "is a file with no execute bit, so no shell can run it: run `chmod +x` on it, or remove it",
        ),
        // What:     `SkipReason::NotExecutableByThisAccount` is the case of a file whose mode holds an execute bit that
        // this account may not use.
        // Why:      The repair is not the `chmod` a missing bit needs,
        // and a person told to add a bit that is already there is sent to a command that changes nothing for them;
        // so the sentence says the bit is there, names the `chmod` that helps an owner,
        // and names the move that helps when the `chmod` changes nothing,
        // which is the state of a file on a folder whose file system records no execution.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-executable-by-this-account': return `is a file this account may not execute, although its mode holds an execute bit: run \`chmod +x\` on it if this account owns the file, and if that changes nothing put the real ${name} behind it on PATH`;
        // ```
        SkipReason::NotExecutableByThisAccount => format!(
            "is a file this account may not execute, although its mode holds an execute bit: run `chmod +x` on it if this account owns the file, and if that changes nothing put the real {name} behind it on PATH"
        ),
        // What:     `SkipReason::NotARegularFile` is the case of a socket, a pipe or a device.
        // Why:      Nothing can be done with it but remove it, and the sentence says so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'not-a-regular-file': return `is not a regular file (a socket, a pipe or a device), so no shell can run it: remove it`;
        // ```
        SkipReason::NotARegularFile => String::from(
            "is not a regular file (a socket, a pipe or a device), so no shell can run it: remove it",
        ),
        // What:     `SkipReason::Undescribed { kind, system_text }` is the case the system itself refused to describe,
        // and `{:?}` on `kind` writes the family of failure the way the standard library names it.
        // Why:      The person needs the system's own sentence to know whether the folder denies the way or the link
        // leads back to itself.
        // Gotcha:   `system_text` comes from the system, so it is escaped by `path_text` before it reaches the line:
        // a message is text this program did not write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'undescribed': return `cannot be looked at (${reason.errorKind}: ${escapeForTheLine(reason.systemText)}): check the rights on the folders that lead to it, and whether it is a link that leads back to itself`;
        // ```
        SkipReason::Undescribed {
            kind,
            system_text,
        } => format!(
            "cannot be looked at ({kind:?}: {}): check the rights on the folders that lead to it, and whether it is a link that leads back to itself",
            without_its_quotes(system_text)
        ),
        // What:     `SkipReason::IsThisShadow` is the case of a path that resolves to this shadow's own program.
        // Why:      The entry is how the shadow runs at all, so the person has to be told to keep it and where the
        // real `pnpm` goes instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'is-this-shadow': return `is this shadow's own program, which stands on PATH so that the shadow runs at all, and it is not the real ${name}: keep it, and put the folder that holds the real ${name} on PATH behind it`;
        // ```
        SkipReason::IsThisShadow => format!(
            "is this shadow's own program, which stands on PATH so that the shadow runs at all, and it is not the real {name}: keep it, and put the folder that holds the real {name} on PATH behind it"
        ),
        // What:     `SkipReason::PassedOverByAnEarlierStart` is the case of a path an earlier start of this shadow in
        // the same chain already picked, which came back to the shadow.
        // Why:      The repair is to remove that entry or to put the real `pnpm` before it, because running it leads
        // back to the shadow again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'passed-over-by-an-earlier-start': return `was already tried by an earlier start of this shadow, which came back to this one: remove it, or put the real ${name} before it on PATH`;
        // ```
        SkipReason::PassedOverByAnEarlierStart => format!(
            "was already tried by an earlier start of this shadow, which came back to this one: remove it, or put the real {name} before it on PATH"
        ),
        // What:     `SkipReason::Shadow { identity }` is the case of a program that is a shadow or leads to one, and
        // `identity` is what the check found: the identity text a shadow carries, or the sentence about a chain of
        // launcher records that never reaches a program.
        // Why:      The check reads a candidate's own bytes and follows the record beside a launcher, so the file the
        // line names is not always the shadow itself; saying both reads true for both.
        // The entry has to go or the real `pnpm` has to come first, and the identity tells the person which shadow of
        // the family is behind it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'shadow': return `is or leads to a shadow of ${name} (${escapeForTheLine(reason.identity)}), which this shadow never starts: remove it, or put the real ${name} before it on PATH`;
        // ```
        SkipReason::Shadow {
            identity,
        } => format!(
            "is or leads to a shadow of {name} ({}), which this shadow never starts: remove it, or put the real {name} before it on PATH",
            without_its_quotes(identity)
        ),
    };
}

/// What:
/// `fn without_its_quotes(text: &str) -> String` is the given text escaped by the crate's one rule for a path,
/// with the pair of quote characters that rule puts around a path removed.
/// Why:
/// The identity text and the system's sentence are not paths,
/// so the quotes would read as part of them,
/// while the escaping is what stops a newline or a control character in either from ending the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutItsQuotes = (text: string): string => JSON.stringify(text).slice(1, -1);
/// ```
fn without_its_quotes(text: &str) -> String {
    // What:     `path_text(Path::new(text))` renders the text by the crate's one rule, quoted.
    // Why:      The rule is written once, so a path and a text beside it cannot be escaped two different ways.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted: string = pathText(text);
    // ```
    let quoted: String = path_text(std::path::Path::new(text));
    // What:     `&quoted[1..quoted.len() - 1]` takes the bytes between the first and the last character, which are the
    // two quotes; the brackets take a byte range of a text (a slice, in TS).
    // Why:      A quote inside the text is escaped as `\"`, so the only unescaped quotes are the two ends.
    // Gotcha:   A text of exactly one byte would give an empty range, and the quoted form of any text is at least two
    // bytes long, so the range is always valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner: string = quoted.slice(1, -1);
    // ```
    let inner: &str = &quoted[1..quoted.len() - 1];
    // What:     `.to_string()` copies the borrowed piece into owned text (the owned sibling of `&str`).
    // Why:      `inner` borrows `quoted`, which is dropped when this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return inner;
    // ```
    return inner.to_string();
}

/// What:
/// `pub fn passed_over_line(entries: &[PassedOver], name: &str) -> String` is the whole block the shadow adds to
/// "no real pnpm found on PATH":
/// one opening line with the count,
/// one line per entry,
/// and one closing line that says which state the list leaves out;
/// every line ends in a newline,
/// and the answer is empty when there is nothing to say.
/// `&[PassedOver]` is a borrowed view of a list of entries (the owned sibling is `Vec<PassedOver>`).
/// Why:
/// The lookup answered nothing at all before,
/// so a person could not tell a dangling link from a folder or a file without an execute bit;
/// this block names each of them with the command that ends it.
/// An empty string for an empty list keeps the one line the crate printed before,
/// which a caller can print without asking whether there is anything to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function passedOverLine(entries: PassedOver[], name: string): string {
///   if (entries.length === 0) return '';
///   const lines = [`the search passed over ${entries.length} ${symbol} on PATH:`];
///   for (const entry of entries) lines.push(`${pathText(entry.path)} ${reasonWords(entry.reason, name)}`);
///   lines.push(LEFT_OUT);
///   return lines.map((line) => `${PREFIX} ${line}\n`).join('');
/// }
/// ```
pub fn passed_over_line(
    entries: &[PassedOver],
    name: &str,
) -> String {
    if entries.is_empty() {
        // What:     `String::new()` makes an empty owned text (the sibling `&str` would borrow one that has to exist).
        // Why:      A lookup that passed nothing over says nothing, which is the line the crate printed before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return String::new();
    }
    // What:     `format!` builds the opening line with the count and the singular or plural word, and `String::from`
    // would not carry the count; the text is owned because the block below appends to it.
    // Why:      The person sees how many entries the rest of the block will name, and can compare that with the `PATH`
    // they wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let block = `${PREFIX} the search passed over ${entries.length} ${symbolForACount(entries.length)} on PATH:\n`;
    // ```
    let mut block: String = format!(
        "{PREFIX} the search passed over {} {} on PATH:\n",
        entries.len(),
        symbol_for_a_count(entries.len())
    );
    for entry in entries {
        // What:     `format!` appends one line: the path as the crate shows a path, a space, and the sentence for the
        // reason; `path_text` is what keeps a name holding a newline from ending the line.
        // Why:      This is the line a person acts on, so it has to name the file and say what to do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // block += `${PREFIX} ${pathText(entry.path)} ${reasonWords(entry.reason, name)}\n`;
        // ```
        block.push_str(&format!(
            "{PREFIX} {} {}\n",
            path_text(&entry.path),
            reason_words(&entry.reason, name)
        ));
    }
    // What:     `block.push_str(&format!("{PREFIX} {LEFT_OUT}\n"))` appends the closing line: the two states this
    // list never names, so a reader is not left wondering what else the search walked past.
    // Why:      The list is short on purpose, and a line that says what it leaves out is the difference between a
    // short list and a list that looks incomplete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // block += `${PREFIX} ${LEFT_OUT}\n`;
    // ```
    block.push_str(&format!("{PREFIX} {LEFT_OUT}\n"));
    // What:     The tail expression hands the whole block back as owned text.
    // Why:      The caller prints it in one write, so the block cannot be interleaved with another writer's lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return block;
    // ```
    return block;
}

/// What:
/// `const LEFT_OUT: &str = "..."` is the closing line of the block:
/// the one state a passed-over candidate can be in that the list never names.
/// Why:
/// A `PATH` folder with no `pnpm` in it is passed over on every run,
/// and a person who knows the search walked past it has to be told why it is not on the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_OUT = 'a folder that holds no `pnpm` at all is left out of this list: it holds nothing named `pnpm`';
/// ```
const LEFT_OUT: &str =
    "a folder that holds no `pnpm` at all is left out of this list: it holds nothing named `pnpm`";

/// What:
/// `const PREFIX: &str = "pnpm-shadow:";` is the words every line of this crate's own messages starts with.
/// Why:
/// The block goes to a standard error shared with pnpm and with whatever ran the command,
/// so each line has to say who wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX = 'pnpm-shadow:';
/// ```
const PREFIX: &str = "pnpm-shadow:";
