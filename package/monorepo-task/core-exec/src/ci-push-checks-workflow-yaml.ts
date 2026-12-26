/**
 A small YAML reader for the push-checks workflow, with no dependency installed in the plan job.

 The plan runs on the runner's own Node with no workspace package installed, so it cannot import the `yaml` package the
 workflow permission lint reads. This reader covers the block mappings, block sequences, flow collections, quoted and
 plain scalars, block scalars and anchors that GitHub workflow files use, and answers nothing for a document it cannot
 follow so a caller counts it as a change.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  type ReadLine,
  type Reader,
  type YamlValue,
  flowValueOf,
  indentOf,
  isSequenceStart,
  peekLine,
  plainScalarOf,
  quotedAt,
  splitEntry,
  WorkflowYamlReadError,
  withoutComment,
} from './ci-push-checks-workflow-yaml-syntax.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

export type { YamlValue, } from './ci-push-checks-workflow-yaml-syntax.ts';

//region Reading one document

//region Reading one document

/**
 The value of one entry whose key text has been consumed, reading any nested block it opens.

 @param reader - the reader

 @param rest - the text after the colon

 @param indent - the key's indentation

 @returns the value

 @throws {@link WorkflowYamlReadError} when the block or anchor syntax cannot be followed

 @example
 ```ts
 const reader = { lines: ['    a: 1'], at: 0, anchors: new Map() };
 entryValueOf(reader, '1', 4);
 ```
 */
function entryValueOf(reader: Reader, rest: string, indent: number,): YamlValue {
  /**
   The text without its trailing comment.
   */
  const text = withoutComment(rest,)
    .trim();
  /**
   The anchor this value defines, when it starts with one.
   */
  const anchor = /^&(\S+)(?:\s+(.*))?$/u.exec(text,);
  if (anchor !== null) {
    /**
     The anchor's name.
     */
    const name = anchor[1] ?? '';
    /**
     The value after the anchor.
     */
    const remaining = (anchor[2] ?? '').trim();
    /**
     The anchored value.
     */
    const value = remaining === '' ? emptyOrNestedValueOf(
      reader,
      indent,
    ) : entryValueOf(
      reader,
      remaining,
      indent,
    );
    reader.anchors.set(
      name,
      value,
    );
    return value;
  }
  if (text.startsWith('*',)) {
    /**
     The alias name.
     */
    const name = text.slice(1,);
    /**
     The anchored value.
     */
    const value = reader.anchors.get(name,);
    if (value === undefined) throw new WorkflowYamlReadError(`the alias *${name} names no anchor`,);
    return value;
  }
  if ((text === '|') || (text === '>') || /^[|>][+-]?[1-9]?[+-]?$/u.test(text,)) {
    return blockScalarOf(
      reader,
      indent,
      text,
    );
  }
  if (text === '') return emptyOrNestedValueOf(
    reader,
    indent,
  );
  if ((text.startsWith('[',)) || (text.startsWith('{',))) return flowValueOf(
    text,
    reader.anchors,
  );
  /**
   Where a quoted scalar ends.
   */
  const walk = { at: 0, };
  if ((text.startsWith('\'',)) || (text.startsWith('"',))) {
    /**
     The quoted value.
     */
    const value = quotedAt(
      text,
      walk,
    );
    if (text.slice(walk.at,)
      .trim() !== '') throw new WorkflowYamlReadError('text follows a quoted scalar',);
    return value;
  }
  return plainScalarOf(text,);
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
 blockScalarOf({ lines: ['    |', '    a', '    b', ''], at: 3, anchors: new Map() }, 4, '|');
 ```
 */
function blockScalarOf(reader: Reader, parentIndent: number, header: string,): string {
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
  const digit = /[1-9]/u.exec(header,)?.[0];
  /**
   Where the content starts.
   */
  let contentIndent = digit === undefined ? -1 : parentIndent + Number(digit,);
  /**
   The lines of the block.
   */
  const block: string[] = [];
  /**
   The first non-blank line's indent, when no digit named it.
   */
  let found = contentIndent !== (-1);
  while (reader.at < reader.lines.length) {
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
    if (!found) {
      if (indent <= parentIndent) break;
      contentIndent = indent;
      found = true;
    }
    if (indent < contentIndent) {
      if (indent > parentIndent) throw new WorkflowYamlReadError('a block scalar line is indented less than its content',);
      break;
    }
    block.push(raw.slice(contentIndent,),);
    reader.at += 1;
  }
  while ((block.length > 0) && (block[block.length - 1] === '')) block.pop();
  /**
   The block's text before the trailing newline its chomping decides.
   */
  let text = '';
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
      if (folded && (previous !== '') && (line !== '') && (!previous.startsWith(' ',)) && (!line.startsWith(' ',))) text += ' ';
      else text += '\n';
    }
    text += line;
  }
  if (chomp === 'strip') return text;
  if (chomp === 'keep') return `${text}\n`;
  return text === '' ? '' : `${text}\n`;
}

/**
 The value of an entry whose value is on following lines, or nothing.

 @param reader - the reader

 @param indent - the key's indentation

 @returns the nested block's value, or null

 @example
 ```ts
 emptyOrNestedValueOf({ lines: ['    a: 1'], at: 0, anchors: new Map() }, 2);
 ```
 */
function emptyOrNestedValueOf(reader: Reader, indent: number,): YamlValue {
  /**
   The next line of structure.
   */
  const next = peekLine(reader,);
  if ((next === undefined) || ((next.indent <= indent) && (!((next.indent === indent) && isSequenceStart(next.body,))))) return null;
  return blockOf(reader, next,);
}

/**
 The mapping or sequence that starts at the line the reader peeks.

 @param reader - the reader

 @param line - the line that starts it

 @returns its value

 @throws {@link WorkflowYamlReadError} when its indentation does not fit

 @example
 ```ts
 const reader = { lines: ['  a: 1'], at: 0, anchors: new Map() };
 blockOf(reader, peekLine(reader));
 ```
 */
function blockOf(reader: Reader, line: ReadLine,): YamlValue {
  return isSequenceStart(line.body,) ? sequenceOf(
    reader,
    line.indent,
  ) : mappingOf(
    reader,
    line.indent,
  );
}

/**
 One block sequence at an indentation.

 @param reader - the reader

 @param indent - the dash column

 @returns the items

 @throws {@link WorkflowYamlReadError} when a line under it cannot be followed

 @example
 ```ts
 sequenceOf({ lines: ['  - a'], at: 0, anchors: new Map() }, 2);
 ```
 */
function sequenceOf(reader: Reader, indent: number,): YamlValue[] {
  /**
   The items read so far.
   */
  const items: YamlValue[] = [];
  while (true) {
    /**
     The next line of structure.
     */
    const line = peekLine(reader,);
    if ((line === undefined) || (line.indent < indent)) break;
    if (line.indent > indent) throw new WorkflowYamlReadError('a sequence item is indented under the one before it',);
    if (!isSequenceStart(line.body,)) break;
    reader.at = line.index + 1;
    /**
     The text after the dash.
     */
    const afterDash = line.body.slice(1,);
    /**
     How many spaces follow the dash.
     */
    const spaces = afterDash.length - afterDash.trimStart()
      .length;
    /**
     The item's text.
     */
    const content = afterDash.trimStart();
    /**
     The column its own keys start at.
     */
    const contentIndent = indent + 1 + spaces;
    if ((content === '') || content.startsWith('#',)) {
      items.push(emptyOrNestedValueOf(
        reader,
        indent,
      ),);
      continue;
    }
    /**
     Whether the content is a mapping entry.
     */
    const mappingEntry = (() => {
      try {
        splitEntry(content,);
        return true;
      }
      catch (error) {
        if (error instanceof WorkflowYamlReadError) return false;
        throw error;
      }
    })();
    if (mappingEntry) {
      items.push(mappingOf(
        reader,
        contentIndent,
        content,
      ),);
      continue;
    }
    items.push(entryValueOf(
      reader,
      content,
      indent,
    ),);
  }
  return items;
}

/**
 One block mapping at an indentation, optionally opening with an entry on the line before.

 @param reader - the reader

 @param indent - the keys' column

 @param firstEntry - the opening entry's text, when the first key stood on a sequence dash line

 @returns the mapping

 @throws {@link WorkflowYamlReadError} when a key repeats or a line cannot be followed

 @example
 ```ts
 mappingOf({ lines: ['a: 1'], at: 0, anchors: new Map() }, 0);
 ```
 */
function mappingOf(reader: Reader, indent: number, firstEntry?: string,): Map<string, YamlValue> {
  /**
   The entries read so far.
   */
  const entries = new Map<string, YamlValue>();
  /**
   The opening text still to read.
   */
  let pending = firstEntry;
  while (true) {
    /**
     The entry's own text.
     */
    let text: string;
    if (pending !== undefined) {
      text = pending;
      pending = undefined;
    }
    else {
      /**
       The next line of structure.
       */
      const line = peekLine(reader,);
      if ((line === undefined) || (line.indent < indent)) break;
      if (line.indent > indent) throw new WorkflowYamlReadError('a mapping entry is indented under the one before it',);
      if (isSequenceStart(line.body,)) throw new WorkflowYamlReadError('a sequence item stands where a mapping key belongs',);
      reader.at = line.index + 1;
      text = line.body;
    }
    /**
     The key and value text of this entry.
     */
    const entry = splitEntry(text,);
    if (entries.has(entry.key,)) throw new WorkflowYamlReadError(`the key ${entry.key} stands twice`,);
    entries.set(
      entry.key,
      entryValueOf(
        reader,
        entry.rest,
        indent,
      ),
    );
  }
  return entries;
}

/**
 One workflow document read into maps, sequences and scalars.

 @param text - the file's whole text

 @returns the document, or nothing when it cannot be followed

 @example
 ```ts
 workflowDocumentOf({ text: 'name: push-checks\n' });
 ```
 */
export function workflowDocumentOf({ text, }: { readonly text: string; },): Absence<YamlValue> {
  try {
    /**
     The lines, with Windows line endings taken off.
     */
    const lines = text.split('\n',)
      .map(function withoutCarriageReturn(line: string,): string {
        return line.endsWith('\r',) ? line.slice(
          0,
          -1,
        ) : line;
      },);
    /**
     The reader over them.
     */
    const reader: Reader = {
      lines,
      at: 0,
      anchors: new Map(),
    };
    /**
     The first line of structure.
     */
    let first = peekLine(reader,);
    if (first === undefined) return present(null,);
    if ((first.body === '---') || first.body.startsWith('--- ',)) {
      reader.at = first.index + 1;
      first = peekLine(reader,);
      if (first === undefined) return present(null,);
    }
    if (first.indent !== 0) throw new WorkflowYamlReadError('a top-level key is indented',);
    /**
     The document's value.
     */
    const value = blockOf(
      reader,
      first,
    );
    /**
     What stands after it.
     */
    const tail = peekLine(reader,);
    if ((tail !== undefined) && (tail.body !== '...')) throw new WorkflowYamlReadError('text follows the document',);
    return present(value,);
  }
  catch (error) {
    if (error instanceof WorkflowYamlReadError) return NOTHING_FOUND;
    throw error;
  }
}

/**
 The canonical text of one YAML value: mapping keys sorted, comments and block styles already resolved.

 @param value - the value

 @returns text equal for two values with the same parsed content

 @example
 ```ts
 canonicalYamlOf(new Map([['a', 1]])); // '{"a":1}'
 ```
 */
export function canonicalYamlOf(value: YamlValue,): string {
  if (value === null) return 'null';
  if (Array.isArray(value,)) return `[${value.map(canonicalYamlOf,)
    .join(',',)}]`;
  if (value instanceof Map) {
    return `{${[...value.entries(),].toSorted(function byKey(left: readonly [string, YamlValue], right: readonly [string, YamlValue],): number {
      return left[0].localeCompare(right[0],);
    },)
      .map(function entryOf([key, item,]: readonly [string, YamlValue],): string {
        return `${JSON.stringify(key,)}:${canonicalYamlOf(item,)}`;
      },)
      .join(',',)}}`;
  }
  return JSON.stringify(value,);
}

//endregion Reading one document
