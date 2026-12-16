/**
 One old index read into the parts a target folder's index is written from: the top doc's paragraph, its list entries,
 its fence, and the body's `mod` lines and `use` items with every comment line above them.

 The reading carries the four kinds of line the linter allows and refuses every other line with one of three reasons
 (`package/linter/monochromatic-lint/README.md`, section "Index files hold only the index"). It writes nothing and reads
 no file: the old index's text is all it is given.
 */
import {
  MARKER_WORDS,
  NO_PARAGRAPH,
  type LineFinding,
  type OldEntry,
  type OldItem,
  type Paragraph,
  type ParsedOldIndex,
} from './native-one-index-per-target-folder-parts.ts';
import { readBody, } from './native-one-index-per-target-folder-reading-the-body.ts';
import {
  backtickedName,
  isBlankDocLine,
  isContinuationLine,
  isEntryLine,
  isFenceOpening,
  modDeclarationOf,
  paragraphWords,
  readUseItem,
  useLineOf,
  useModuleOf,
} from './native-one-index-per-target-folder-reading-the-lines.ts';

//region The characters one line is walked by

/**
 The two characters every top-doc line opens with.
 */
const DOC_PREFIX = '//!';

/**
 The text a list entry writes before its file name.
 */
const ENTRY_PREFIX = '//! - ';

/**
 The two characters a comment line opens with.
 */
const COMMENT_PREFIX = '//';

/**
 The two characters an attribute line opens with.
 */
const ATTRIBUTE_PREFIX = '#[';

/**
 The three characters an inner attribute line opens with.
 */
const INNER_ATTRIBUTE_PREFIX = '#![';

/**
 The position no line stands at, which a scan that found nothing and an unopened comment block both answer.
 */
const NOT_FOUND = -1;

//endregion

//region Reading one text's lines

/**
 The lines of one text, with the empty last line a final newline leaves out.

 @param text - the text to split

 @returns the text's lines, with no trailing empty line

 @example
 ```ts
 linesOf({ text: 'a\nb\n' }); // ['a', 'b']
 ```
 */
export function linesOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The text's lines, as `split` gives them.
   */
  const lines = text.split('\n',);
  /**
   The text's last line, which a final newline leaves empty.
   */
  const last = lines.at(-1,);
  if (last === '') {
    return lines.slice(
      0,
      -1,
    );
  }
  return lines;
}

/**
 Every paragraph of one run of top-doc lines, split at every blank `//!` line.

 @param lines - the old index's lines

 @param from - the first line to read

 @param to - the line after the last one to read

 @returns each paragraph's start and end, in line order

 @example
 ```ts
 paragraphsOf({ lines, from: 0, to: 12 });
 ```
 */
export function paragraphsOf({
  lines,
  from,
  to,
}: {
  readonly lines: readonly string[];
  readonly from: number;
  readonly to: number;
},): readonly Paragraph[] {
  /**
   The paragraphs found so far.
   */
  const paragraphs: Paragraph[] = [];
  /**
   The first line of the paragraph being read, or {@link NOT_FOUND} when no paragraph is open.
   */
  const open = {
    start: NOT_FOUND,
  };
  for (let position = from; position <= to; position += 1) {
    /**
     The line this position holds, which the end of the run leaves empty.
     */
    const line = lines[position] ?? '';
    /**
     Whether a paragraph ends at this position, which a blank doc line and the run's end do.
     */
    const ends = (position === to) || isBlankDocLine({ line, },);
    if (!ends) {
      if (open.start === NOT_FOUND) open.start = position;
      continue;
    }
    if (open.start !== NOT_FOUND) {
      paragraphs.push({
        start: open.start,
        end: position,
      },);
      open.start = NOT_FOUND;
    }
  }
  return paragraphs;
}

/**
 Every list entry between two lines, with the line after the list.

 @param lines - the old index's lines

 @param from - the first line after the marker's paragraph

 @param to - the line after the run the list may take

 @returns the entries and the first line after the list

 @example
 ```ts
 readEntries({ lines, from: 12, to: 40 });
 ```
 */
function readEntries({
  lines,
  from,
  to,
}: {
  readonly lines: readonly string[];
  readonly from: number;
  readonly to: number;
},): {
  readonly entries: readonly OldEntry[];
  readonly end: number;
} {
  /**
   The entries read so far.
   */
  const entries: OldEntry[] = [];
  /**
   The position of the next line to read.
   */
  const cursor = {
    position: from,
  };
  while (cursor.position < to) {
    /**
     The line this position holds.
     */
    const line = lines[cursor.position] ?? '';
    if (isBlankDocLine({ line, },)) {
      cursor.position += 1;
      continue;
    }
    if (!isEntryLine({ line, },)) break;
    /**
     The entry's own lines, its first included.
     */
    const body: string[] = [line,];
    /**
     The position after the entry's last continuation line.
     */
    let after = cursor.position + 1;
    while ((after < to) && isContinuationLine({ line: lines[after] ?? '', },)) {
      body.push(lines[after] ?? '',);
      after += 1;
    }
    /**
     The entry's line number, counting the file's first line as 1.
     */
    const number = cursor.position + 1;
    /**
     The file name the entry writes, and empty when it writes none.
     */
    const file = backtickedName({
      text: line
        .slice(ENTRY_PREFIX.length,)
        .trim(),
    },);
    if (file === '') entries.push({
      line: number,
      lines: body,
    },);
    else entries.push({
      line: number,
      lines: body,
      file,
    },);
    cursor.position = after;
  }
  return {
    entries,
    end: cursor.position,
  };
}

//endregion

//region Reading one old index

/**
 Reads one old index's whole text into the parts a new index is built from.

 The top doc's paragraph is given back, its marker and list entries are carried, its fence is carried, and its body's
 `mod` lines and `use` items are carried; every other line is one finding.

 @param text - the old index's whole text

 @returns the top doc's parts, the body's carried items and every line this reading refuses

 @example
 ```ts
 const parsed = parseOldIndex({ text });
 ```
 */
export function parseOldIndex({ text, }: {
  readonly text: string;
},): ParsedOldIndex {
  /**
   The old index's lines, with no trailing empty line.
   */
  const lines = linesOf({ text, },);
  /**
   The first line that does not start with `//!`, or the line after the file when every line belongs to the top doc.
   */
  const firstBodyLine = lines.findIndex(function isBody(line): boolean {
    return !line.startsWith(DOC_PREFIX,);
  },);
  /**
   The first line of the body.
   */
  const bodyStart = firstBodyLine === NOT_FOUND ? lines.length : firstBodyLine;
  /**
   The body's carried items and findings.
   */
  const body = readBody({
    lines,
    from: bodyStart,
  },);
  /**
   Every paragraph of the top doc.
   */
  const paragraphs = paragraphsOf({
    lines,
    from: 0,
    to: bodyStart,
  },);
  /**
   The fence's paragraph, or {@link NO_PARAGRAPH} when the top doc ends with no fence.
   */
  const fenceParagraph = paragraphs.find(function isFence(candidate): boolean {
    return isFenceOpening({ line: lines[candidate.start] ?? '', },);
  },) ?? NO_PARAGRAPH;
  /**
   The fence's own lines.
   */
  const fence = fenceParagraph.start === NO_PARAGRAPH.start
    ? []
    : lines.slice(
      fenceParagraph.start,
      fenceParagraph.end,
    );
  /**
   The marker's paragraph, or {@link NO_PARAGRAPH} when the top doc writes none.
   */
  const marker = paragraphs.find(function isMarker(candidate): boolean {
    return paragraphWords({
      lines: lines.slice(
        candidate.start,
        candidate.end,
      ),
    },) === MARKER_WORDS;
  },) ?? NO_PARAGRAPH;
  if (marker.start === NO_PARAGRAPH.start) {
    return {
      paragraph: trimmedEnds({
        lines: lines.slice(
          0,
          fenceParagraph.start === NO_PARAGRAPH.start ? bodyStart : fenceParagraph.start,
        ),
      },),
      noteAfterTheList: [],
      fence,
      entries: [],
      items: body.items,
      findings: [
        ...body.findings,
        ...entriesUnderNoMarker({
          lines,
          to: bodyStart,
        },),
      ],
    };
  }
  /**
   The list's entries and the first line after them.
   */
  const list = readEntries({
    lines,
    from: marker.end,
    to: fenceParagraph.start === NO_PARAGRAPH.start ? bodyStart : fenceParagraph.start,
  },);
  /**
   The top-doc lines between the list and the fence, and after the fence.
   */
  const noteLines = [
    ...lines.slice(
      list.end,
      fenceParagraph.start === NO_PARAGRAPH.start ? bodyStart : fenceParagraph.start,
    ),
    ...lines.slice(
      fenceParagraph.start === NO_PARAGRAPH.start ? bodyStart : fenceParagraph.end,
      bodyStart,
    ),
  ];
  return {
    paragraph: trimmedEnds({ lines: lines.slice(
      0,
      marker.start,
    ), },),
    noteAfterTheList: trimmedEnds({ lines: noteLines, },),
    fence,
    entries: list.entries,
    items: body.items,
    findings: body.findings,
  };
}

/**
 Every list entry the top doc writes with no marker above it, which this reading cannot place.

 @param lines - the old index's lines

 @param to - the line after the top doc

 @returns one finding for each such line, in line order

 @example
 ```ts
 entriesUnderNoMarker({ lines, to: 20 });
 ```
 */
function entriesUnderNoMarker({
  lines,
  to,
}: {
  readonly lines: readonly string[];
  readonly to: number;
},): readonly LineFinding[] {
  /**
   The findings read so far.
   */
  const findings: LineFinding[] = [];
  for (let position = 0; position < to; position += 1) {
    /**
     The line this position holds.
     */
    const line = lines[position] ?? '';
    if (!isEntryLine({ line, },)) continue;
    /**
     An entry whose own line names a folder, which a folder's child list writes with a trailing slash and no sentence: no
     file of the folder is that entry, and its own index lists its files.
     */
    if (backtickedName({
      text: line.slice(ENTRY_PREFIX.length,),
    },)
      .endsWith('/',)) continue;
    findings.push({
      line: position + 1,
      text: line,
      block: [],
      reason: 'cannot be read',
    },);
  }
  return findings;
}

/**
 The lines of one run with every blank `//!` line cut from both ends.

 @param lines - the run's lines

 @returns the run's lines, starting and ending with one that is no blank doc line

 @example
 ```ts
 trimmedEnds({ lines: ['//!', '//! What:', '//!'] }); // ['//! What:']
 ```
 */
function trimmedEnds({ lines, }: {
  readonly lines: readonly string[];
},): readonly string[] {
  /**
   The position of the first line kept.
   */
  const from = {
    at: 0,
  };
  while ((from.at < lines.length) && isBlankDocLine({ line: lines[from.at] ?? '', },)) from.at += 1;
  /**
   The line after the last line kept.
   */
  const to = {
    at: lines.length,
  };
  while ((to.at > from.at) && isBlankDocLine({ line: lines[to.at - 1] ?? '', },)) to.at -= 1;
  return lines.slice(
    from.at,
    to.at,
  );
}
//endregion

//region The top doc an index a move retires leaves behind

/**
 One old index's top doc without the list of files the folder it names held, every other line whole and unchanged.

 An index a move retires carried no line into any target folder, so no new index holds its top doc: the parts of that top
 doc no index carries are the paragraph that says what the folder does, the note some folders write after their list, and
 the pseudocode fence that describes the folder's own index. The list itself is left out, because it names files of a
 folder that is no longer that index's own, and the page of replaced top docs keeps sentences rather than file names
 (`doc/planning/cli-git-source-layout-target-tree.md`, "No sentence of an old index is lost").

 @param text - the old index's whole text

 @returns its paragraph, note and fence, each whole, one blank line between any two, and empty when it holds none

 @example
 ```ts
 theTopDocWithoutTheList({ text }); // '//! What:\n//!  A folder of the crate.\n\n//! In TS you\'d write (pseudocode):\n//! ```ts\n//! ```'
 ```
 */
export function theTopDocWithoutTheList({ text, }: {
  readonly text: string;
},): string {
  /**
   The index read into its top doc's parts, of which the list's entries are no part of this answer.
   */
  const parsed = parseOldIndex({ text, },);
  return [
    parsed.paragraph,
    parsed.noteAfterTheList,
    parsed.fence,
  ]
    .map(function partOf(lines): string {
      return lines.join('\n',);
    },)
    .filter(function holdsASentence(part): boolean {
      return part.trim() !== '';
    },)
    .join('\n\n',);
}

//endregion
