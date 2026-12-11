/**
 An index's file list, the dependency order it must hold, and the entries an index writes beside it.
 */

import {
  lineOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import type {
  TargetBlock,
} from './native-source-folder-move-types.ts';

//region The doc's own tokens

/**
 The marker every line of an index's top doc opens with.
 */
const DOC_MARKER = '//!';

/**
 The fewest spaces that stand between a list entry and an indented line under it.
 */
const INDENTED_DOC_SPACES = 3;

/**
 The characters a sentence's trailing punctuation and spaces are taken from.
 */
const PUNCTUATION_AND_SPACES = ' \t\n\r\f\v.,;:';

//endregion The doc's own tokens

/**
 The file names one index's top doc lists, in the order it lists them.

 @param text - the index's text

 @returns each listed file name, in the doc's order

 @example
 ```ts
 indexListOf({ text }); // ['underlay_entry_read.rs', 'underlay_entry_verdict.rs']
 ```
 */
export function indexListOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The names, each read from a `//! - \`name\`` line of the top doc, which is the run of `//!` lines the file opens
   with. Every other line of the file ends the doc, and no line of a doc but a list entry names a file in backticks
   after a dash.
   */
  const names: string[] = [];
  for (const line of text.split('\n',)) {
    if (!line.startsWith('//!',)) break;
    /**
     The file name the line's entry writes, and nothing for a line of the doc that lists no file.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a list entry is the doc's marker, a dash and one backticked name, which a scan would restate as three index checks; input: one line of a file's top doc; backtracking: one backtick-bounded class between fixed tokens, so no repetition can nest
    const name = /^\/\/! - `(?<name>[^`]+)`/u
      .exec(line.trim(),)
      ?.groups
      ?.name;
    if (name !== undefined) names.push(name,);
  }
  return names;
}

/**
 The files of one folder in the order the top-doc rule reads: each file after the files it uses.

 @param files - each file's name, module and rewritten text

 @returns the names, ordered so a file comes after every file of the folder it uses

 @example
 ```ts
 dependencyOrder({ files }); // ['underlay_entry_read.rs', 'underlay_entry_verdict.rs']
 ```
 */
export function dependencyOrder({ files, }: {
  readonly files: readonly {
    readonly name: string;
    readonly module: string;
    readonly text: string
  }[];
},): readonly string[] {
  /**
   The modules each file uses of the folder.
   */
  const uses: ReadonlyMap<string, ReadonlySet<string>> = new Map(files.map(function usedModules(file): [
    string,
    ReadonlySet<string>
  ] {
    /**
     The modules a module of this folder names in its text, through `crate::<folder>::` or `super::`.
     */
    const named = new Set<string>();
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a use is a `super::` name or a `crate::` chain, which a scan would restate as four index checks; input: one file's text; backtracking: one name class repeated over colon-joined segments, where every step consumes a character, so no repetition can nest
    for (const found of file.text
      .matchAll(/(?<![A-Za-z0-9_])(?:super::(?<sibling>[a-z_][a-z0-9_]*)|crate(?<chain>(?:::[a-z0-9_]+)+))/gu,)) {
      /**
       The sibling a `super::` path names, which is always a module of the file's own folder.
       */
      const sibling = found.groups
        ?.sibling;
      if (sibling !== undefined) named.add(sibling,);
      /**
       Every segment of a `crate::` path: the folder's own module is the segment that names a file of the folder, and a
       path under a shelf spells it `crate::<shelf>::<folder>::<sibling>::<item>`, so the name of the sibling is not the
       path's last segment. A segment that names no module of the folder decides nothing.
       */
      for (const segment of (found.groups
        ?.chain
        ?? '').split('::',)) if (segment !== '') named.add(segment,);
    }
    named.delete(file.module,);
    return [
      file.module,
      named,
    ];
  },),);
  /**
   The files whose uses are already listed, which are written first.
   */
  const written: string[] = [];
  /**
   The modules still to write, in code unit order so two runs write one order.
   */
  const left: readonly string[] = files.map(function moduleOf(file): string {
    return file.module;
  },)
    .toSorted();
  while (left.some(function remains(module): boolean {
    return !written.includes(module,);
  },)) {
    /**
     The first module whose own uses are all written, and nothing when every remaining module uses another's.
     */
    const ready = left.find(function usesOnlyWritten(module): boolean {
      if (written.includes(module,)) return false;
      /**
       The modules this one uses of the folder.
       */
      const used: ReadonlySet<string> = uses.get(module,) ?? new Set();
      return [...used,].every(function already(usedModule): boolean {
        return written.includes(usedModule,)
          || (!uses.has(usedModule,));
      },);
    },);
    if (ready === undefined) {
      written.push(...left.filter(function remains(module): boolean {
        return !written.includes(module,);
      },),);
      break;
    }
    written.push(ready,);
  }
  return written.map(function nameOf(module): string {
    return files.find(function isModule(file): boolean {
      return file.module === module;
    },)
      ?.name
      ?? '';
  },)
    .filter(function named(name): boolean {
      return name !== '';
    },);
}

/**
 One sentence the block cut short, made a sentence of: its trailing cut and its punctuation replaced by one period.

 @param text - the sentence as the target tree's block carries it, which stops at about a hundred characters

 @returns the sentence with one period at its end, or nothing when the block carried none

 @example
 ```ts
 sentenceOf({ text: 'The first module of the fixture.' }); // 'The first module of the fixture.'
 ```
 */
function sentenceOf({ text, }: {
  readonly text: string;
},): string {
  /**
   The sentence's own characters, which its trailing punctuation is taken off.
   */
  const characters: readonly string[] = text.trim()
    .split('',);
  /**
   The sentence without the punctuation and spaces it ends with.
   */
  /**
   The position after the sentence's last word.
   */
  const end: number = afterTheLastWord({ characters, },);
  /**
   The sentence without the punctuation and spaces it ends with.
   */
  const trimmed: string = characters
    .slice(
    0,
    end,
    )
    .join('',);
  return trimmed === '' ? '' : `${trimmed}.`;
}

/**
 The position after one sentence's last character that is neither punctuation nor a space.

 @param characters - the sentence's own characters

 @returns the position after its last word, and zero when every character is punctuation or a space

 @example
 ```ts
 afterTheLastWord({ characters: ['a', '.'] }); // 1
 ```
 */
function afterTheLastWord({ characters, }: {
  readonly characters: readonly string[];
},): number {
  /**
   The position after the sentence's last word, which every trailing punctuation and space moves back.
   */
  let end: number = characters.length;
  while ((end > 0) && PUNCTUATION_AND_SPACES.includes(characters[end - 1] ?? '',)) end -= 1;
  return end;
}

/**
 One index's text with its file list replaced by the order the move wrote.

 @param text - the index's own text

 @param order - the order the move wrote

 @param block - the block that carries each file's sentence

 @returns the text with the list rewritten

 @example
 ```ts
 const text = indexWithList({ text, order, block });
 ```
 */
export function indexWithList({
  text,
  order,
  block,
}: {
  readonly text: string;
  readonly order: readonly string[];
  readonly block: TargetBlock | undefined;
},): string {
  return indexWithEntries({
    text,
    entries: order.map(function entry(name): readonly string[] {
      return [entryLine({
        name,
        sentence: block?.files
          .find(function named(row): boolean {
            return row.name === name;
          },)
          ?.sentence
          ?? '',
      },),];
    },),
  },);
}

/**
 One list entry's line, with the sentence the target tree's block gives its file and none where the block gives none.

 @param name - the file's own name

 @param sentence - the sentence the target tree's block gives its file

 @returns the entry's line

 @example
 ```ts
 entryLine({ name: 'alpha.rs', sentence: 'The alpha module.' }); // '//! - `alpha.rs`: The alpha module.'
 ```
 */
export function entryLine({
  name,
  sentence,
}: {
  readonly name: string;
  readonly sentence: string;
},): string {
  return `//! - \`${name}\`${sentence === '' ? '' : `: ${sentenceOf({ text: sentence, },)}`}`;
}

/**
 One index's doc list, with each entry's own lines kept and its name beside them.

 An entry is one `//! - \`name\`` line and every indented `//!` line under it, which is what a standing index's own list
 holds and what a split's new index carries.

 @param text - the index's own text

 @returns each entry's lines, keyed by the file name between its backticks

 @example
 ```ts
 docEntriesOf({ text }); // Map { 'alpha.rs' => ['//! - `alpha.rs`: the alpha module.'] }
 ```
 */
export function docEntriesOf({ text, }: {
  readonly text: string;
},): ReadonlyMap<string, readonly string[]> {
  /**
   Each entry's own lines, keyed by the file it names.
   */
  const entries = new Map<string, readonly string[]>();
  /**
   The lines of the entry being read, and the name it gives.
   */
  let current: string[] = [];
  /**
   The name the entry being read gives, and the empty text while no entry stands open.
   */
  let name = '';
  for (const line of text.split('\n',)) {
    /**
     The file name this line gives as a list entry, and empty when the line is no entry.
     */
    const head: string = entryNameIn({ line, },);
    if (head !== '') {
      if (name !== '') entries.set(
        name,
        current,
      );
      current = [line,];
      name = head;
      continue;
    }
    if (!line.startsWith('//!',)) break;
    if (name === '') continue;
    if (isAnIndentedDocLine({ line, },)) current.push(line,);
  }
  if (name !== '') entries.set(
    name,
    current,
  );
  return entries;
}

/**
 The file name one line gives as a list entry of an index's top doc, and empty when the line is no entry.

 A list entry is `//! - \`<name>\``, which is what the top-doc rule reads.

 @param line - one line of an index

 @returns the name between the line's backticks, and empty when the line is no entry

 @example
 ```ts
 entryNameIn({ line: '//! - `alpha.rs`: the alpha module.' }); // 'alpha.rs'
 ```
 */
function entryNameIn({ line, }: {
  readonly line: string;
},): string {
  /**
   The line's own text, without the spaces around it.
   */
  const trimmed: string = line.trim();
  /**
   The words a list entry opens with.
   */
  const opening = '//! - `';
  if (!trimmed.startsWith(opening,)) return '';
  /**
   The position the entry's name starts at.
   */
  const start: number = opening.length;
  /**
   The position of the backtick that closes the name, and -1 when the line holds none.
   */
  const close: number = trimmed.indexOf(
    '`',
    start,
  );
  if (close === (-1)) return '';
  return trimmed.slice(
    start,
    close,
  );
}

/**
 Whether one line of a top doc belongs to the entry above it, which is a `//!` line indented under it.

 @param line - one line of an index

 @returns whether the line is indented under the entry above it

 @example
 ```ts
 isAnIndentedDocLine({ line: '//!   the alpha module.' }); // true
 ```
 */
function isAnIndentedDocLine({ line, }: {
  readonly line: string;
},): boolean {
  if (!line.startsWith(DOC_MARKER,)) return false;
  /**
   The line's own text after the doc's marker.
   */
  const rest: string = line.slice(DOC_MARKER.length,);
  /**
   The count of spaces the marker is followed by.
   */
  const spaces: number = rest.length
    - rest.trimStart()
      .length;
  return (spaces >= INDENTED_DOC_SPACES) && (spaces < rest.length);
}

/**
 The last line of the block that opens one index's list, which the list's own entries follow.

 @param lines - the index's own lines

 @param marker - the position of the line that opens the list

 @returns the position of the block's own last line

 @example
 ```ts
 endOfTheMarkersBlock({ lines, marker: 3 }); // 5
 ```
 */
function endOfTheMarkersBlock({
  lines,
  marker,
}: {
  readonly lines: readonly string[];
  readonly marker: number;
},): number {
  /**
   The position being read, which every line of the block moves forward.
   */
  let end: number = marker;
  while (((end + 1) < lines.length)
    && (!lineOf({
      lines,
      position: end,
    },)
      .includes('each using only files listed before it:',))
    && lineOf({
      lines,
      position: end + 1,
    },)
      .trim()
      .startsWith(DOC_MARKER,)) end += 1;
  return end;
}

/**
 The first line after one index's own list of files.

 @param lines - the index's own lines

 @param end - the position of the block's last line, which the list follows

 @returns the position of the first line the list does not hold

 @example
 ```ts
 afterTheListsEntries({ lines, end: 5 }); // 9
 ```
 */
function afterTheListsEntries({
  lines,
  end,
}: {
  readonly lines: readonly string[];
  readonly end: number;
},): number {
  /**
   The position being read, which every line of the list moves forward.
   */
  let after: number = end + 1;
  while ((after < lines.length) && ((lineOf({
    lines,
    position: after,
  },)
    .trim()
    === '//!') || (lineOf({
      lines,
      position: after,
    },)
      .trim()
      === '//'))) after += 1;
  while ((after < lines.length)
    && lineOf({
      lines,
      position: after,
    },)
      .trim()
      .startsWith('//! - `')) {
    after += 1;
    while ((after < lines.length) && isAnIndentedDocLine({
      line: lineOf({
        lines,
        position: after,
      },),
    },)) after += 1;
  }
  return after;
}

/**
 One index's text with its file list replaced by the entries the move wrote.

 @param text - the index's own text

 @param entries - each entry's own lines, in the order the list is read

 @returns the text with the list rewritten

 @example
 ```ts
 const text = indexWithEntries({ text, entries: [['//! - `alpha.rs`: the alpha module.']] });
 ```
 */
export function indexWithEntries({
  text,
  entries,
}: {
  readonly text: string;
  readonly entries: readonly (readonly string[])[];
},): string {
  /**
   The index's own lines.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   The position of the line that opens the list, and -1 when the index holds none.
   */
  const marker: number = lines.findIndex(function isMarker(line): boolean {
    return line.includes('Files in this folder,',);
  },);
  if (marker === (-1)) {
    return [
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      ...entries.flatMap(function linesOfEntry(entry): readonly string[] {
        return entry;
      },),
      '',
      ...lines,
    ].join('\n',);
  }
  /**
   The marker's own last line, which the list follows.
   */
  const end: number = endOfTheMarkersBlock({
    lines,
    marker,
  },);
  /**
   The first line after the index's own list, which the move's entries stand in front of.
   */
  const after: number = afterTheListsEntries({
    lines,
    end,
  },);
  return [
    ...lines.slice(
      0,
      end + 1,
    ),
    '//!',
    ...entries.flatMap(function linesOfEntry(entry): readonly string[] {
      return entry;
    },),
    ...lines.slice(after,),
  ].join('\n',);
}
