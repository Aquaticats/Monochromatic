//! Splits the text of the license notices asset into the blocks the Licenses page lists.
//!
//! What:
//! the notice file is about 2 MB and 40,000 lines,
//! so the page cannot hold it in one text node:
//! each block is one list item of bounded size,
//! and the splitter makes one linear pass over the source lines.
//! Why:
//! the format is written by `package/third-party-notices/core/src/format.ts`:
//! a title between two rules of 40 equal signs opens a section,
//! a title above a rule of 40 hyphens opens a subsection,
//! and blank lines end paragraphs.

/// What:
/// `pub const LICENSE_BLOCK_MAX_LINES: usize = 40` is the most source lines one block holds.
/// Why:
/// a license text without blank lines (a list of 121 library coordinates,
/// or a pasted legal block) must still
/// become several list items,
/// so no item grows large enough to make a frame slow.
/// `usize` is the whole-number type for counts (siblings `u32`,
/// `u64` and `i32`);
/// line counts index slices here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LICENSE_BLOCK_MAX_LINES = 40;
/// ```
pub const LICENSE_BLOCK_MAX_LINES: usize = 40;

/// What:
/// `const RULE_LENGTH: usize = 40` is the width of every rule line in the notice file.
/// Why:
/// the file draws each rule at exactly 40 characters;
/// matching the width keeps a license text that happens to contain a shorter line of equal signs or hyphens
/// from being read as a heading.
/// `usize` matches the length in characters (siblings `u32`,
/// `u64` and `i32`),
/// which string slicing compares it with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RULE_LENGTH = 40;
/// ```
const RULE_LENGTH: usize = 40;

/// What:
/// `const WRAPPED_LINE_MIN: usize = 45` is the shortest length of a line cut to fit a column.
/// Why:
/// prose in the file is hard-wrapped at 70 to 120 characters,
/// so every line of a wrapped paragraph except the last is long.
/// Lists and centered titles are shorter,
/// and joining them would destroy their shape.
/// `usize` counts characters (siblings `u32`,
/// `u64` and `i32`),
/// the same unit as the trimmed length it bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPED_LINE_MIN = 45;
/// ```
const WRAPPED_LINE_MIN: usize = 45;

/// What:
/// `const WIDEST_TEXT_COLUMN: usize = 80` is the widest column a plain text file is usually cut to.
/// Why:
/// a paragraph that is one line longer than that was never cut,
/// such as the introduction this repository writes itself,
/// and reads as prose;
/// a list entry or a centered title stays below it.
/// In the notices of 2027-01-01 no single line above it is anything else.
/// `usize` counts characters (siblings `u32`,
/// `u64` and `i32`),
/// the same unit as the trimmed length it bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDEST_TEXT_COLUMN = 80;
/// ```
const WIDEST_TEXT_COLUMN: usize = 80;

/// What:
/// `const SECTION_HEADING_LINES: usize = 3` is how many lines a section heading takes.
/// Why:
/// a section heading is a rule,
/// the title and a rule,
/// so the reader skips all three together.
/// `usize` is the index step the loop adds (siblings `u32`,
/// `u64` and `i32`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECTION_HEADING_LINES = 3;
/// ```
const SECTION_HEADING_LINES: usize = 3;

/// What:
/// `pub enum LicenseBlockKind { Section, Subsection, Prose, Lines }` names the four looks of a notice block.
/// Why:
/// the page draws a section title,
/// a subsection title,
/// wrapped prose and preformatted lines differently,
/// and the list needs one content type per look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LicenseBlockKind = "section" | "subsection" | "prose" | "lines";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum LicenseBlockKind {
    /// A title framed by two rules of equal signs,
    /// such as `Android libraries (121 artifacts)`.
    Section,
    /// A title above one rule of hyphens,
    /// such as `Under Apache-2.0: 121 artifacts`.
    Subsection,
    /// Hard-wrapped prose whose lines were joined into one paragraph that wraps to the screen.
    Prose,
    /// Lines kept as written,
    /// such as a list of libraries or a centered title.
    Lines,
}

/// What:
/// `pub struct LicenseBlock { kind, text }` is one list item of the Licenses page.
/// Why:
/// the list needs only the kind,
/// which picks the look,
/// and the text,
/// which is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LicenseBlock = { kind: LicenseBlockKind; text: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct LicenseBlock {
    /// Picks how the item is drawn.
    pub kind: LicenseBlockKind,
    /// The text of the item;
    /// lines of a `Lines` block are separated by a newline.
    pub text: String,
}

/// What:
/// `fn is_rule(line: &str, mark: u8) -> bool` tells whether a line is one full-width rule.
/// Why:
/// headings are recognized only by their rules,
/// and the rule must be exactly the width the file writes.
/// `&str` is a borrowed view of the notice text (sibling `String`,
/// which owns its bytes);
/// `u8` is one byte (siblings `char` and `i32`),
/// since both rule marks are ASCII.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRule = (line: string, mark: string): boolean =>
///   line.length === RULE_LENGTH && [...line].every((c) => c === mark);
/// ```
fn is_rule(
    line: &str,
    mark: u8,
) -> bool {
    // A byte length other than the rule width cannot be a rule.
    if line.len() != RULE_LENGTH {
        return false;
    }
    // Every byte must be the rule's ASCII mark.
    return line.bytes().all(|byte| return byte == mark);
}

/// What:
/// `fn block_of(lines: &[&str]) -> LicenseBlock` turns the lines of one paragraph into a block.
/// Why:
/// hard-wrapped prose reads badly when each source line breaks again at the screen width,
/// so it is joined;
/// a paragraph written as one long line is prose as well;
/// anything shorter keeps its line breaks with the indentation all its lines share removed.
/// `&[&str]` is a borrowed slice of borrowed lines (siblings `Vec<&str>` and `Vec<String>`),
/// so the paragraph needs no copy while it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockOf(lines: string[]): LicenseBlock {
///   const wrapped = lines.length >= 2 && lines.slice(0, -1).every((l) => l.trim().length >= WRAPPED_LINE_MIN);
///   const neverCut = lines.length === 1 && lines[0].trim().length > WIDEST_TEXT_COLUMN && /\s/.test(lines[0].trim());
///   return wrapped || neverCut
///     ? { kind: "prose", text: lines.map((l) => l.trim()).join(" ") }
///     : { kind: "lines", text: lines.join("\n") };
/// }
/// ```
fn block_of(lines: &[&str]) -> LicenseBlock {
    // Whether the paragraph has two or more lines and each line before the last was cut to fit a column.
    let wrapped: bool = lines.len() >= 2
        && lines[..lines.len() - 1]
            .iter()
            .all(|line| return line.trim().chars().count() >= WRAPPED_LINE_MIN);
    // Whether the paragraph is one line of several words that no column would hold; a long line without a space is no prose.
    let never_cut: bool = lines.len() == 1
        && lines[0].trim().chars().count() > WIDEST_TEXT_COLUMN
        && lines[0].trim().contains(char::is_whitespace);
    if wrapped || never_cut {
        // Trimmed lines joined with one space make one paragraph that wraps to the screen.
        let joined: String = lines
            .iter()
            .map(|line| return line.trim())
            .collect::<Vec<&str>>()
            .join(" ");
        // The joined paragraph is a prose block.
        return LicenseBlock {
            kind: LicenseBlockKind::Prose,
            text: joined,
        };
    }
    // Spaces that every non-blank line starts with, which a centered title carries and a narrow screen cannot use.
    let common_indent: usize = lines
        .iter()
        .filter(|line| return !line.trim().is_empty())
        .map(|line| return line.chars().count() - line.trim_start().chars().count())
        .min()
        .unwrap_or(0);
    // Every line loses the shared indentation and its trailing whitespace, keeping its own line breaks.
    let text: String = lines
        .iter()
        .map(|line| {
            return line
                .chars()
                .skip(common_indent)
                .collect::<String>()
                .trim_end()
                .to_string();
        })
        .collect::<Vec<String>>()
        .join("\n");
    // The lines block keeps its breaks.
    return LicenseBlock {
        kind: LicenseBlockKind::Lines,
        text,
    };
}

/// What:
/// `fn close_paragraph` turns the paragraph lines read so far into one block and empties the working list.
/// Why:
/// a paragraph ends at a blank line,
/// a heading or the line limit,
/// and one function closes it at each of those places.
/// `&mut Vec<LicenseBlock>` lends the output list read-write (siblings `&Vec<T>` and `Vec<T>`);
/// `&mut Vec<&str>` lends the working lines read-write,
/// so their slices stay borrowed from the notice text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeParagraph(blocks: LicenseBlock[], paragraph: string[]): void {
///   if (paragraph.length > 0) { blocks.push(blockOf(paragraph)); paragraph.length = 0; }
/// }
/// ```
fn close_paragraph(
    blocks: &mut Vec<LicenseBlock>,
    paragraph: &mut Vec<&str>,
) {
    // An empty paragraph adds no block.
    if paragraph.is_empty() {
        return;
    }
    // Turn the borrowed lines into one prose or preformatted block.
    blocks.push(block_of(paragraph.as_slice()));
    // Clear the working lines for the next paragraph.
    paragraph.clear();
}

/// What:
/// `pub fn split_license_notices(notices: &str) -> Vec<LicenseBlock>` cuts the whole notice text into blocks.
/// Why:
/// the Licenses page shows the 2 MB file as a lazy list;
/// one pass over the lines yields the items,
/// with a bound on the size of each.
/// `&str` borrows the text (sibling `String`);
/// `Vec<LicenseBlock>` is the growable array of blocks (sibling `[LicenseBlock]`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitLicenseNotices(notices: string): LicenseBlock[] {
///   const lines = notices.split('\n').map((line) => line.replace(/\r+$/, ''));
///   const blocks = [];
///   const paragraph = [];
///   for (let index = 0; index < lines.length;) { /* one pass over the lines */ }
///   return blocks;
/// }
/// ```
pub fn split_license_notices(notices: &str) -> Vec<LicenseBlock> {
    // Source lines without a carriage return, so a file with Windows line ends splits the same way.
    let lines: Vec<&str> = notices
        .split('\n')
        .map(|line| return line.trim_end_matches('\r'))
        .collect();
    // Blocks found so far, in file order.
    let mut blocks: Vec<LicenseBlock> = Vec::new();
    // Lines of the paragraph being read, borrowed from the source text.
    let mut paragraph: Vec<&str> = Vec::new();
    // Position of the line being read.
    let mut index: usize = 0;
    while index < lines.len() {
        // The line being read.
        let line: &str = lines[index];
        // The line after it, or an empty text at the end of the file.
        let next: &str = lines.get(index + 1).copied().unwrap_or("");
        // The line two after it, or an empty text at the end of the file.
        let after_next: &str = lines.get(index + 2).copied().unwrap_or("");
        if is_rule(line, b'=')
            && !next.trim().is_empty()
            && !is_rule(next, b'=')
            && is_rule(after_next, b'=')
        {
            // A title between two equal-sign rules opens a section and skips its three lines.
            close_paragraph(&mut blocks, &mut paragraph);
            blocks.push(LicenseBlock {
                kind: LicenseBlockKind::Section,
                text: next.trim().to_string(),
            });
            index += SECTION_HEADING_LINES;
        } else if !line.trim().is_empty()
            && !is_rule(line, b'-')
            && !is_rule(line, b'=')
            && is_rule(next, b'-')
        {
            // A title above a hyphen rule opens a subsection and skips its two lines.
            close_paragraph(&mut blocks, &mut paragraph);
            blocks.push(LicenseBlock {
                kind: LicenseBlockKind::Subsection,
                text: line.trim().to_string(),
            });
            index += 2;
        } else if line.trim().is_empty() || is_rule(line, b'=') || is_rule(line, b'-') {
            // A blank line or a stray rule ends the paragraph without becoming a block.
            close_paragraph(&mut blocks, &mut paragraph);
            index += 1;
        } else {
            // An ordinary line joins the paragraph being read.
            paragraph.push(line);
            if paragraph.len() >= LICENSE_BLOCK_MAX_LINES {
                // The line limit closes a paragraph without a blank line between its parts.
                close_paragraph(&mut blocks, &mut paragraph);
            }
            index += 1;
        }
    }
    // The last paragraph ends at the end of the file.
    close_paragraph(&mut blocks, &mut paragraph);
    // Return every block in file order.
    return blocks;
}
