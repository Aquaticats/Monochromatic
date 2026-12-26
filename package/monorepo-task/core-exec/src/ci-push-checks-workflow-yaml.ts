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
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  anchorHeadOf,
  isBlockScalarHeader,
  plainScalarOf,
  quotedAt,
  withoutComment,
  YAML_NULL,
  type TextWalk,
  type YamlValue,
  WorkflowYamlReadError,
} from './ci-push-checks-workflow-yaml-text.ts';
import { blockScalarOf, } from './ci-push-checks-workflow-yaml-block.ts';
import {
  flowValueOf,
  isSequenceStart,
  peekLine,
  splitEntry,
  type ReadLine,
  type Reader,
} from './ci-push-checks-workflow-yaml-syntax.ts';

export type { YamlValue, } from './ci-push-checks-workflow-yaml-text.ts';
export {
  canonicalYamlOf,
  YAML_NULL,
} from './ci-push-checks-workflow-yaml-text.ts';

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
 entryValueOf({ reader, rest: '1', indent: 4 });
 ```
 */
function entryValueOf({
  reader,
  rest,
  indent,
}: {
  readonly reader: Reader;
  readonly rest: string;
  readonly indent: number;
},): YamlValue {
  /**
   The text without its trailing comment.
   */
  const text = withoutComment(rest,)
    .trim();
  /**
   The anchor this value defines, when it starts with one.
   */
  const anchor = anchorHeadOf(text,);
  if (anchor.present) {
    /**
     The anchored value.
     */
    const value = anchor.value.rest === ''
      ? emptyOrNestedValueOf({
        reader,
        indent,
      },)
      : entryValueOf({
        reader,
        rest: anchor.value.rest,
        indent,
      },);
    reader.anchors.set(
      anchor.value.name,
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
  if (isBlockScalarHeader(text,)) {
    return blockScalarOf({
      reader,
      parentIndent: indent,
      header: text,
    },);
  }
  if (text === '') {
    return emptyOrNestedValueOf({
      reader,
      indent,
    },);
  }
  if ((text.startsWith('[',)) || (text.startsWith('{',))) {
    return flowValueOf({
      text,
      anchors: reader.anchors,
    },);
  }
  if ((text.startsWith('\'',)) || (text.startsWith('"',))) {
    /**
     Where a quoted scalar ends.
     */
    const walk: TextWalk = { at: 0, };
    /**
     The quoted value.
     */
    const value = quotedAt({
      text,
      walk,
    },);
    if (text.slice(walk.at,)
      .trim() !== '') throw new WorkflowYamlReadError('text follows a quoted scalar',);
    return value;
  }
  return plainScalarOf(text,);
}

/**
 The value of an entry whose value is on following lines, or the YAML null value.

 @param reader - the reader

 @param indent - the key's indentation

 @returns the nested block's value, or the YAML null value

 @example
 ```ts
 emptyOrNestedValueOf({ reader: { lines: ['    a: 1'], at: 0, anchors: new Map() }, indent: 2 });
 ```
 */
function emptyOrNestedValueOf({
  reader,
  indent,
}: {
  readonly reader: Reader;
  readonly indent: number;
},): YamlValue {
  /**
   The next line of structure.
   */
  const next = peekLine(reader,);
  if (!next.present) return YAML_NULL;
  /**
   The line it holds.
   */
  const line = next.value;
  if ((line.indent <= indent) && (!((line.indent === indent) && isSequenceStart(line.body,)))) {
    return YAML_NULL;
  }
  return blockOf({
    reader,
    line,
  },);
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
 blockOf({ reader, line: peekLine(reader).value });
 ```
 */
function blockOf({
  reader,
  line,
}: {
  readonly reader: Reader;
  readonly line: ReadLine;
},): YamlValue {
  return isSequenceStart(line.body,) ? sequenceOf({
    reader,
    indent: line.indent,
  },) : mappingOf({
    reader,
    indent: line.indent,
  },);
}

/**
 Whether a sequence item's text opens a mapping entry.

 @param content - the item's text after the dash

 @returns whether it holds a mapping key

 @example
 ```ts
 isMappingEntry('name: a'); // true
 ```
 */
function isMappingEntry(content: string,): boolean {
  try {
    splitEntry({ text: content, },);
    return true;
  }
  catch (error) {
    if (error instanceof WorkflowYamlReadError) return false;
    throw error;
  }
}

/**
 One block sequence at an indentation.

 @param reader - the reader

 @param indent - the dash column

 @returns the items

 @throws {@link WorkflowYamlReadError} when a line under it cannot be followed

 @example
 ```ts
 sequenceOf({ reader: { lines: ['  - a'], at: 0, anchors: new Map() }, indent: 2 });
 ```
 */
function sequenceOf({
  reader,
  indent,
}: {
  readonly reader: Reader;
  readonly indent: number;
},): YamlValue[] {
  /**
   The items read so far.
   */
  const items: YamlValue[] = [];
  for (;;) {
    /**
     The next line of structure.
     */
    const next = peekLine(reader,);
    if (!next.present) break;
    /**
     The line it holds.
     */
    const line = next.value;
    if (line.indent < indent) break;
    if (line.indent > indent) {
      throw new WorkflowYamlReadError('a sequence item is indented under the one before it',);
    }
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
      items.push(emptyOrNestedValueOf({
        reader,
        indent,
      },),);
      continue;
    }
    if (isMappingEntry(content,)) {
      items.push(mappingOf({
        reader,
        indent: contentIndent,
        firstEntry: content,
      },),);
      continue;
    }
    items.push(entryValueOf({
      reader,
      rest: content,
      indent,
    },),);
  }
  return items;
}

/**
 The next mapping entry's text, when one stands at the mapping's indentation.

 @param reader - the reader

 @param indent - the keys' column

 @returns the entry text, or nothing when the mapping ends

 @throws {@link WorkflowYamlReadError} when a line under the mapping cannot be followed

 @example
 ```ts
 const reader = { lines: ['a: 1'], at: 0, anchors: new Map() };
 nextEntryText({ reader, indent: 0 }); // present('a: 1')
 ```
 */
function nextEntryText({
  reader,
  indent,
}: {
  readonly reader: Reader;
  readonly indent: number;
},): Absence<string> {
  /**
   The next line of structure.
   */
  const next = peekLine(reader,);
  if (!next.present) return NOTHING_FOUND;
  /**
   The line it holds.
   */
  const line = next.value;
  if (line.indent < indent) return NOTHING_FOUND;
  if (line.indent > indent) {
    throw new WorkflowYamlReadError('a mapping entry is indented under the one before it',);
  }
  if (isSequenceStart(line.body,)) {
    throw new WorkflowYamlReadError('a sequence item stands where a mapping key belongs',);
  }
  reader.at = line.index + 1;
  return present(line.body,);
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
 mappingOf({ reader: { lines: ['a: 1'], at: 0, anchors: new Map() }, indent: 0 });
 ```
 */
function mappingOf({
  reader,
  indent,
  firstEntry,
}: {
  readonly reader: Reader;
  readonly indent: number;
  readonly firstEntry?: string;
},): Map<string, YamlValue> {
  /**
   The entries read so far.
   */
  const entries = new Map<string, YamlValue>();
  /**
   The opening text still to read.
   */
  const state: { pending: Absence<string>; } = {
    pending: firstEntry === undefined ? NOTHING_FOUND : present(firstEntry,),
  };
  for (;;) {
    /**
     The previous pending text.
     */
    const pending = state.pending;
    /**
     The entry's own text.
     */
    const entryText = pending.present
      ? pending
      : nextEntryText({
        reader,
        indent,
      },);
    if (!entryText.present) break;
    state.pending = NOTHING_FOUND;
    /**
     The key and value text of this entry.
     */
    const entry = splitEntry({ text: entryText.value, },);
    if (entries.has(entry.key,)) throw new WorkflowYamlReadError(`the key ${entry.key} stands twice`,);
    entries.set(
      entry.key,
      entryValueOf({
        reader,
        rest: entry.rest,
        indent,
      },),
    );
  }
  return entries;
}

/**
 The first line of structure, skipping a leading `---` marker.

 @param reader - the reader

 @returns the first line, or nothing for an empty document

 @example
 ```ts
 firstLineOf({ lines: ['a: 1'], at: 0, anchors: new Map() });
 ```
 */
function firstLineOf(reader: Reader,): Absence<ReadLine> {
  /**
   The first line of structure.
   */
  const first = peekLine(reader,);
  if (!first.present) return NOTHING_FOUND;
  if ((first.value.body === '---') || first.value.body.startsWith('--- ',)) {
    reader.at = first.value.index + 1;
    return peekLine(reader,);
  }
  return first;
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
    const first = firstLineOf(reader,);
    if (!first.present) return present(YAML_NULL,);
    if (first.value.indent !== 0) throw new WorkflowYamlReadError('a top-level key is indented',);
    /**
     The document's value.
     */
    const value = blockOf({
      reader,
      line: first.value,
    },);
    /**
     What stands after it.
     */
    const tail = peekLine(reader,);
    if (tail.present && (tail.value.body !== '...')) {
      throw new WorkflowYamlReadError('text follows the document',);
    }
    return present(value,);
  }
  catch (error) {
    if (error instanceof WorkflowYamlReadError) return NOTHING_FOUND;
    throw error;
  }
}

//endregion Reading one document
