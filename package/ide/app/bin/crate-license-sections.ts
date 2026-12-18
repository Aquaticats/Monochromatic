// The crate license sections `--licenses` prints, read with a cursor scan instead of a multiline pattern.
// What: every `Rust crates under <name> (<id>): <count> crate(s)` section of the printed license list, with its
// `Used by:` crate list and the whole matched text through the rule line and blank line that closes the text line.
// Why: the `crate-licenses` bundle check compares each printed section with the crate list the build embedded and
// requires the license text in full under its heading, so the section's fields and its whole text are read exactly as
// the pattern read them.
// Tested in crate-license-sections.test.ts.
import {
  isAsciiDigit,
  isLineTerminator
} from './scan-characters.ts';

/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;

/**
 The words that open a crate license section.
 */
const SECTION_PREFIX = 'Rust crates under ';

/**
 The words that open a crate list, followed by the first crate entry.
 */
const USED_BY_PREFIX = 'Used by: ';

/**
 The nine spaces that indent a continuation line of a crate list, and the length of both line openers.
 */
const CONTINUATION_INDENT = '         ';

/**
 The text line prefix of a license text the executable embeds from a crate's file.
 */
const TEXT_FROM_FILE_PREFIX = 'Text from the crate file ';

/**
 The text line of a license whose standard text is printed instead of a crate file.
 */
const STANDARD_TEXT_LINE = 'Text: the standard text of this license (no crate file was recognized)';

/**
 The count of `=` characters the rule line after a section's text line holds.
 */
const SECTION_RULE_LENGTH = 78;

/**
 The rule line that closes a section's text line.
 */
const SECTION_RULE = '='.repeat(SECTION_RULE_LENGTH);

/**
 One printed crate license section as the check reads its fields.
 */
export type CrateLicenseSection = {
  /**
   The whole matched text, from the header line through the rule line and the blank line after it.
   */
  readonly whole: string;
  /**
   The license name between `Rust crates under ` and the last ` (` that starts a valid id.
   */
  readonly name: string;
  /**
   The license identifier inside the parentheses before `): `.
   */
  readonly id: string;
  /**
   The printed count of crates, as digits.
   */
  readonly count: string;
  /**
   The crate list block, its first line and continuation lines, with their line breaks.
   */
  readonly usedBy: string;
};

/**
 One parsed section's header and the cursor after its header line.
 */
type HeaderRead = {
  readonly name: string;
  readonly id: string;
  readonly count: string;
  readonly next: number;
};

/**
 The end of the first line at or below `from`, which is the index of the line terminator or the text's end.

 @param text - text to read
 
 @param from - first index of the line
 
 @returns the index of the line's terminator, or `text.length`
 */
function lineTerminatorAt({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): number {
  /**
   The at value.
   */
  let at = from;
  while ((at < text.length) && (!isLineTerminator(text[at] ?? ''))) at += 1;
  return at;
}

/**
 Sentinel returned when the text lacks the dotted-star line ending.
 */
const NO_DOT_STAR_NEWLINE: unique symbol = Symbol('text lacks the dotted-star line ending');
/**
 Sentinel returned when the text lacks a crate section header.
 */
const NO_HEADER: unique symbol = Symbol('text lacks a crate section header');
/**
 Sentinel returned when the text lacks the used-by block.
 */
const NO_USED_BY: unique symbol = Symbol('text lacks a used-by block');
/**
 Sentinel returned when the text lacks a text line.
 */
const NO_TEXT_LINE: unique symbol = Symbol('ide-app.crate-license.no-text-line');
/**
 Sentinel returned when the text lacks a crate license section.
 */
const NO_SECTION: unique symbol = Symbol('text lacks a crate license section');
/**
 The index just after a `.*\n` line that opens at `from`, or NO_DOT_STAR_NEWLINE when the line does not end with a line feed.

 What: every character before the first line terminator is accepted, then the terminator itself must be `\n`.

 @param text - text to read
 
 @param from - first index after the line's nine-character opener
 
 @returns the index after the line feed, or undefined
 */
function endOfDotStarNewline({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): number | typeof NO_DOT_STAR_NEWLINE {
  /**
   The line terminator value.
   */
  const lineTerminator = lineTerminatorAt({
    text,
    from
  });
  return text[lineTerminator] === '\n' ? lineTerminator + 1 : NO_DOT_STAR_NEWLINE;
}

/**
 The header of a section starting at its prefix, or undefined when the text there is not one.

 What: the greedy name is tried from its longest split down to one character, then the id reads every character except
 `(`, `)` and line feed, then the digits, ` crate`, optional `s` and a line feed; the answer the header part of the
 removed pattern gave at the same start.

 @param text - text to read
 
 @param from - first index of the section's name, after `Rust crates under `
 
 @returns the header's fields and the index after its line feed, or undefined
 */
function readHeader({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): HeaderRead | typeof NO_HEADER {
  /**
   The name line end value.
   */
  const nameLineEnd = lineTerminatorAt({
    text,
    from
  });
  for (let split = nameLineEnd; split >= (from
    + 1); split -= 1) {
    if (!text.startsWith(
      ' (',
      split
    )) continue;
    /**
     The id end value.
     */
    let idEnd = split + 2;
    while ((idEnd < text.length) && (text[idEnd] !== '(')
      && (text[idEnd] !== ')')
      && (text[idEnd] !== '\n')) idEnd += 1;
    if (idEnd === (split
      + 2)) continue;
    if (!text.startsWith(
      '): ',
      idEnd
    )) continue;
    /**
     The count start value.
     */
    const countStart = idEnd + VALUE_3;
    /**
     The count end value.
     */
    let countEnd = countStart;
    while ((countEnd < text.length) && isAsciiDigit(text[countEnd] ?? '')) countEnd += 1;
    if ((countEnd === countStart) || (!text.startsWith(
      ' crate',
      countEnd
    ))) continue;
    /**
     The after value.
     */
    let after = countEnd + ' crate'.length;
    if (text[after] === 's') after += 1;
    if (text[after] !== '\n') continue;
    return {
      name: text.slice(
        from,
        split
      ),
      id: text.slice(
        split + 2,
        idEnd
      ),
      count: text.slice(
        countStart,
        countEnd
      ),
      next: after + 1,
    };
  }
  return NO_HEADER;
}

/**
 The crate list that opens a section's fields, or undefined when the text there is not one.

 What: the first line starts with `Used by: ` or nine spaces and ends with a line feed, and each following line that
 starts with nine spaces also ends with a line feed; the answer the used-by group of the removed pattern gave.

 @param text - text to read
 
 @param from - first index of the used-by block
 
 @returns the block's text and the index after its last line feed, or undefined
 */
function readUsedBy({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): {
  readonly block: string;
  readonly next: number
} | typeof NO_USED_BY {
  /**
   The cursor value.
   */
  const cursor = text.startsWith(
    USED_BY_PREFIX,
    from
  ) ? from + USED_BY_PREFIX.length : text.startsWith(
    CONTINUATION_INDENT,
    from
  ) ? from + CONTINUATION_INDENT.length : NO_USED_BY;
  if (cursor === NO_USED_BY) return NO_USED_BY;
  /**
   The first end value.
   */
  const firstEnd = endOfDotStarNewline({
    text,
    from: cursor
  });
  if (firstEnd === NO_DOT_STAR_NEWLINE) return NO_USED_BY;
  /**
   The scan value.
   */
  const scan = { cursor: firstEnd };
  while (text.startsWith(
    CONTINUATION_INDENT,
    scan.cursor
  )) {
    /**
     The next end value.
     */
    const nextEnd = endOfDotStarNewline({
      text,
      from: scan.cursor + CONTINUATION_INDENT.length
    });
    if (nextEnd === NO_DOT_STAR_NEWLINE) return NO_USED_BY;
    scan.cursor = nextEnd;
  }
  return {
    block: text.slice(
      from,
      scan.cursor
    ),
    next: scan.cursor
  };
}

/**
 The end of a section's text line and its line feed, or undefined when the text there is neither text line shape.

 What: `Text from the crate file ` followed by one or more characters that are no line terminator and then a line feed,
 or the exact standard-text line and a line feed; the answer the text-line group of the removed pattern gave.

 @param text - text to read
 
 @param from - first index of the text line
 
 @returns the index after the line feed, or undefined
 */
function readTextLine({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): number | typeof NO_TEXT_LINE {
  if (text.startsWith(
    TEXT_FROM_FILE_PREFIX,
    from
  )) {
    /**
     The content start value.
     */
    const contentStart = from + TEXT_FROM_FILE_PREFIX.length;
    /**
     The line end value.
     */
    const lineEnd = lineTerminatorAt({
      text,
      from: contentStart
    });
    if ((lineEnd === contentStart) || (text[lineEnd] !== '\n')) return NO_TEXT_LINE;
    return lineEnd + 1;
  }
  if (text.startsWith(
    STANDARD_TEXT_LINE,
    from
  )) {
    /**
     The after value.
     */
    const after = from + STANDARD_TEXT_LINE.length;
    return text[after] === '\n' ? after + 1 : NO_TEXT_LINE;
  }
  return NO_TEXT_LINE;
}

/**
 One section starting at a line start, or undefined when the text there is not a full section.

 @param printed - the whole printed license list
 
 @param at - first index of the section, which starts a line
 
 @returns the section, or undefined
 */
function readSection({
  printed,
  at
}: {
  readonly printed: string;
  readonly at: number
}): (CrateLicenseSection & { readonly end: number }) | typeof NO_SECTION {
  if (!printed.startsWith(
    SECTION_PREFIX,
    at
  )) return NO_SECTION;
  /**
   The header value.
   */
  const header = readHeader({
    text: printed,
    from: at + SECTION_PREFIX.length
  });
  if (header === NO_HEADER) return NO_SECTION;
  /**
   The used by value.
   */
  const usedBy = readUsedBy({
    text: printed,
    from: header.next
  });
  if (usedBy === NO_USED_BY) return NO_SECTION;
  /**
   The after text line value.
   */
  const afterTextLine = readTextLine({
    text: printed,
    from: usedBy.next
  });
  if (afterTextLine === NO_TEXT_LINE) return NO_SECTION;
  if (!printed.startsWith(
    `${SECTION_RULE  }\n\n`,
    afterTextLine
  )) return NO_SECTION;
  /**
   The end value.
   */
  const end = afterTextLine + SECTION_RULE_LENGTH
    + 2;
  return {
    whole: printed.slice(
      at,
      end
    ),
    name: header.name,
    id: header.id,
    count: header.count,
    usedBy: usedBy.block,
    end,
  };
}

/**
 Every crate license section the printed list holds, in the order they appear.

 What: one moving cursor over the printed text: each section starts at a line start, and a match resumes after the
 blank line that closes it, which is the order a global multiline match of the removed pattern returned its sections.

 Why: the `crate-licenses` check reads each printed section's fields and requires its text in full, so the same
 sections must come out in the same order.

 
 @returns the printed sections, each with its whole matched text and fields
 
 @param printed - the standard output of the executable's `--licenses` flag
 
 @internal
 */
export function crateLicenseSections(printed: string): CrateLicenseSection[] {
  /**
   The sections value.
   */
  const sections: CrateLicenseSection[] = [];
  /**
   The search value.
   */
  let search = 0;
  while (search < printed.length) {
    /**
     The at value.
     */
    const at = printed.indexOf(
      SECTION_PREFIX,
      search
    );
    if (at === (-1)) break;
    if ((at > 0) && (!isLineTerminator(printed[at - 1] ?? ''))) {
      search = at + 1;
      continue;
    }
    /**
     The section value.
     */
    const section = readSection({
      printed,
      at
    });
    if (section === NO_SECTION) {
      search = at + 1;
      continue;
    }
    sections.push({
      whole: section.whole,
      name: section.name,
      id: section.id,
      count: section.count,
      usedBy: section.usedBy,
    });
    search = section.end;
  }
  return sections;
}
