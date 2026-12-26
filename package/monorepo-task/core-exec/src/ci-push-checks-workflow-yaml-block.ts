/**
 Block scalars for the small YAML reader of the push-checks workflow: the literal `|` and folded `>` styles with their
 chomping and indent indicators.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  WorkflowYamlReadError,
  indentDigitOf,
} from './ci-push-checks-workflow-yaml-text.ts';
import {
  indentOf,
  type Reader,
} from './ci-push-checks-workflow-yaml-syntax.ts';

//region Block scalars

/**
 The text of a block scalar's lines with their trailing newline removed.

 @param block - the content lines, without trailing blank lines

 @param folded - whether the block is folded with `>` rather than literal with `|`

 @returns the block's text before its final newline

 @example
 ```ts
 blockTextOf({ block: ['a', 'b'], folded: true }); // 'a b'
 ```
 */
function blockTextOf({
  block,
  folded,
}: {
  readonly block: readonly string[];
  readonly folded: boolean;
},): string {
  /**
   The text read so far.
   */
  const state = { text: '', };
  for (let at = 0; at < block.length; at += 1) {
    /**
     The line read now.
     */
    const line = block[at] ?? '';
    if (at > 0) {
      /**
       The line before it.
       */
      const previous = block[at - 1] ?? '';
      state.text += folded && (previous !== '')
        && (line !== '')
        && (!previous.startsWith(' ',))
        && (!line.startsWith(' ',)) ? ' ' : '\n';
    }
    state.text += line;
  }
  return state.text;
}

/**
 One block scalar from the lines after its header.

 @param reader - the reader

 @param parentIndent - the indentation of the key or dash that opened it

 @param header - the `|` or `>` header's modifier characters

 @returns the scalar's value

 @throws {@link WorkflowYamlReadError} when the block is indented less than its first content line expects

 @example
 ```ts
 blockScalarOf({ reader: { lines: ['    |', '    a', '    b', ''], at: 3, anchors: new Map() }, parentIndent: 4, header: '|' });
 ```
 */
export function blockScalarOf({
  reader,
  parentIndent,
  header,
}: {
  readonly reader: Reader;
  readonly parentIndent: number;
  readonly header: string;
},): string {
  /**
   The block's style: literal or folded.
   */
  const folded = header.startsWith('>',);
  /**
   The chomping: clip, strip or keep.
   */
  const chomp = header.includes('-',) ? 'strip' : header.includes('+',) ? 'keep' : 'clip';
  /**
   The indent indicator's digit, when one was written.
   */
  const digit = indentDigitOf(header,);
  /**
   Where the content starts and whether a content line was found.
   */
  const state = {
    contentIndent: digit === '' ? -1 : parentIndent + Number(digit,),
    found: digit !== '',
  };
  /**
   The lines of the block.
   */
  const block: string[] = [];
  while (reader.at
    < reader.lines
      .length) {
    /**
     The raw line read now.
     */
    const raw = reader.lines[reader.at] ?? '';
    /**
     Whether it holds only spaces.
     */
    const blank = raw.trim() === '';
    /**
     Its own indentation.
     */
    const indent = blank ? raw.length : indentOf(raw,);
    if (blank) {
      block.push('',);
      reader.at += 1;
      continue;
    }
    if (!state.found) {
      if (indent <= parentIndent) break;
      state.contentIndent = indent;
      state.found = true;
    }
    if (indent < state.contentIndent) {
      if (indent > parentIndent) {
        throw new WorkflowYamlReadError('a block scalar line is indented less than its content',);
      }
      break;
    }
    block.push(raw.slice(state.contentIndent,),);
    reader.at += 1;
  }
  while ((block.length > 0) && (block.at(-1) === '')) block.pop();
  /**
   The block's text before the trailing newline its chomping decides.
   */
  const text = blockTextOf({
    block,
    folded,
  },);
  if (chomp === 'strip') return text;
  if (chomp === 'keep') return `${text}\n`;
  return text === '' ? '' : `${text}\n`;
}

//endregion Block scalars
