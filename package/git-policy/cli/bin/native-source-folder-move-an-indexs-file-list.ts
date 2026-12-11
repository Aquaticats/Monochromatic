/**
 An index's file list, the dependency order it must hold, and the entries an index writes beside it.
 */

import {
  lineOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import type {
  TargetBlock,
} from './native-source-folder-move-types.ts';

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
    const name: string | undefined = /^\/\/! - `([^`]+)`/u.exec(line.trim(),)?.[1];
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
    for (const found of file.text
      .matchAll(/(?<![A-Za-z0-9_])(?:super::([a-z_][a-z0-9_]*)|crate((?:::[a-z0-9_]+)+))/gu,)) {
      /**
       The sibling a `super::` path names, which is always a module of the file's own folder.
       */
      const sibling: string | undefined = found[1];
      if (sibling !== undefined) named.add(sibling,);
      /**
       Every segment of a `crate::` path: the folder's own module is the segment that names a file of the folder, and a
       path under a shelf spells it `crate::<shelf>::<folder>::<sibling>::<item>`, so the name of the sibling is not the
       path's last segment. A segment that names no module of the folder decides nothing.
       */
      for (const segment of (found[2] ?? '').split('::',)) if (segment !== '') named.add(segment,);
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
    const ready: string | undefined = left.find(function usesOnlyWritten(module): boolean {
      if (written.includes(module,)) return false;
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
  const trimmed: string = text.trim()
    .replace(
    /[.\s,;:]+$/u,
    '',
    );
  return trimmed === '' ? '' : `${trimmed}.`;
}

/**
 One index's text with its file list replaced by the order the move wrote.

 @param options - the index's text, the order it wrote and the block that carries each file's sentence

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

 @param options - the file's name and the block's sentence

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

 @param options - the index's whole text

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
  /**
   The position of the first character that is neither a space nor the doc's `//!`.
   */
  let at: number = 4;
  while ((at < line.length) && (line[at] === ' ')) at += 1;
  return (at < line.length) && (at >= 6);
}

/**
 One index's text with its file list replaced by the entries the move wrote.

 @param options - the index's text and each entry's own lines, in the order the list is read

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
  const lines: readonly string[] = text.split('\n',);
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
      .startsWith('//!',)) end += 1;
  /**
   The first list entry after the marker, and the first line after the list.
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
    while ((after < lines.length) && /^\/\/! {3,}\S/u.test(lineOf({
      lines,
      position: after,
    },),)) after += 1;
  }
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
