/**
 The lines, comments and flow structure of the small YAML reader for the push-checks workflow.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  type TextWalk,
  type YamlValue,
  WorkflowYamlReadError,
  isFlowNameStop,
  isFlowScalarStop,
  isYamlSpace,
  plainScalarOf,
  quotedAt,
} from './ci-push-checks-workflow-yaml-text.ts';

export type { YamlValue, } from './ci-push-checks-workflow-yaml-text.ts';

/**
 Whether a mapping entry text can be split at its colon.

 @param content - one entry's text without its indentation

 @returns whether it holds a mapping key

 @example
 ```ts
 isMappingEntry('name: a'); // true
 ```
 */
export function isMappingEntry(content: string,): boolean {
  try {
    splitEntry({ text: content, },);
    return true;
  }
  catch (error) {
    if (error instanceof WorkflowYamlReadError) return false;
    throw error;
  }
}

//region Lines and comments

/**
 One line of the document that holds structure: its place, indentation and text without the indentation.
 */
export type ReadLine = {
  readonly index: number;
  readonly indent: number;
  readonly raw: string;
  readonly body: string;
};

/**
 Where the reader stands and the anchors it has seen.
 */
export type Reader = {
  readonly lines: readonly string[];
  at: number;
  readonly anchors: Map<string, YamlValue>;
};

/**
 How many spaces start one line, refusing a tab in the indentation.

 @param raw - one line

 @returns the count of leading spaces

 @throws {@link WorkflowYamlReadError} when a tab starts the indentation

 @example
 ```ts
 indentOf('  a: 1'); // 2
 ```
 */
export function indentOf(raw: string,): number {
  /**
   How many spaces start it.
   */
  const state = { at: 0, };
  while (raw.charAt(state.at,) === ' ') state.at += 1;
  if (raw.charAt(state.at,) === '\t') throw new WorkflowYamlReadError('a tab starts the indentation',);
  return state.at;
}

/**
 Whether one line holds nothing the workflow structure uses: a blank line or a comment.

 @param raw - one line

 @returns whether the line is blank or a comment

 @example
 ```ts
 isIgnorable('  # comment'); // true
 ```
 */
function isIgnorable(raw: string,): boolean {
  /**
   The line without its leading spaces.
   */
  const trimmed = raw.trimStart();
  return (trimmed === '') || trimmed.startsWith('#',);
}

/**
 The next line that holds structure, without moving the reader.

 @param reader - the reader

 @returns that line, or nothing after the document ends

 @example
 ```ts
 peekLine(reader);
 ```
 */
export function peekLine(reader: Reader,): Absence<ReadLine> {
  while ((reader.at
    < reader.lines
      .length) && isIgnorable(reader.lines[reader.at] ?? '',)) {
    reader.at += 1;
  }
  if (reader.at
    >= reader.lines
      .length) return NOTHING_FOUND;
  /**
   The line at the reader's place.
   */
  const raw = reader.lines[reader.at] ?? '';
  /**
   Its own indentation.
   */
  const indent = indentOf(raw,);
  return present({
    index: reader.at,
    indent,
    raw,
    body: raw.slice(indent,),
  },);
}

//endregion Lines and comments

//region Block and flow structure

/**
 Whether a text begins a block sequence item.

 @param body - one line without its indentation

 @returns whether it is a `-` whose value follows or is empty

 @example
 ```ts
 isSequenceStart('- a'); // true
 isSequenceStart('-1'); // false
 ```
 */
export function isSequenceStart(body: string,): boolean {
  return (body === '-') || body.startsWith('- ',);
}

/**
 The unquoted value of a mapping key that may be quoted.

 @param keyText - the key's text before its colon

 @returns the key

 @throws {@link WorkflowYamlReadError} when text follows a quoted key

 @example
 ```ts
 keyOf("'a'"); // 'a'
 ```
 */
function keyOf(keyText: string,): string {
  if ((!keyText.startsWith('\'',)) && (!keyText.startsWith('"',))) return keyText;
  /**
   Where the quoted key ends.
   */
  const walk: TextWalk = { at: 0, };
  /**
   The key itself.
   */
  const read = quotedAt({
    text: keyText,
    walk,
  },);
  if (keyText.slice(walk.at,)
    .trim()
    !== '') throw new WorkflowYamlReadError('text follows a quoted key',);
  return read;
}

/**
 The key and value text of one mapping entry.

 @param text - one entry's text without indentation

 @returns the key and the text after its colon

 @throws {@link WorkflowYamlReadError} when no colon separates a key

 @example
 ```ts
 splitEntry("name: 'a'"); // { key: 'name', rest: "'a'" }
 ```
 */
export function splitEntry({ text, }: { readonly text: string; },): {
  readonly key: string;
  readonly rest: string;
} {
  /**
   The quote state while looking for the colon.
   */
  const state = { quote: '', };
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character read now.
     */
    const character = text.charAt(at,);
    if (state.quote === '') {
      if ((character === '\'') || (character === '"')) {
        state.quote = character;
        continue;
      }
      if ((character === ':') && ((at === (text.length
        - 1)) || isYamlSpace(text.charAt(at + 1,),))) {
        /**
         The key text, unquoted.
         */
        const keyText = text.slice(
          0,
          at,
        )
          .trim();
        /**
         The key's value.
         */
        const key = keyOf(keyText,);
        if (key === '') throw new WorkflowYamlReadError('a mapping entry has no key',);
        if (key === '<<') throw new WorkflowYamlReadError('a YAML merge key is not supported by GitHub Actions',);
        return {
          key,
          rest: text.slice(at + 1,)
            .trimStart(),
        };
      }
      continue;
    }
    if ((state.quote === '"') && (character === '\\')) at += 1;
    else if (character === state.quote) state.quote = '';
  }
  throw new WorkflowYamlReadError('a mapping entry has no colon',);
}

/**
 Move a flow walk past whitespace.

 @param text - the collection's text

 @param walk - the walk to move

 @example
 ```ts
 const walk = { at: 0 };
 skipFlowSpace({ text: ' [', walk }); // walk.at is 1
 ```
 */
function skipFlowSpace({
  text,
  walk,
}: {
  readonly text: string;
  readonly walk: TextWalk;
},): void {
  while (isYamlSpace(text.charAt(walk.at,),)) walk.at += 1;
}

/**
 One node of a flow collection, advancing the walk past it.

 @param text - the collection's text

 @param walk - where it starts

 @param anchors - the anchors already read

 @returns the value

 @throws {@link WorkflowYamlReadError} when the flow syntax cannot be followed

 @example
 ```ts
 const walk = { at: 1 };
 flowNodeOf({ text: "['main']", walk, anchors: new Map() }); // 'main'
 ```
 */
export function flowNodeOf({
  text,
  walk,
  anchors,
}: {
  readonly text: string;
  readonly walk: TextWalk;
  readonly anchors: ReadonlyMap<string, YamlValue>;
},): YamlValue {
  skipFlowSpace({
    text,
    walk,
  },);
  /**
   The character that opens the node.
   */
  const character = text.charAt(walk.at,);
  if ((character === '\'') || (character === '"')) return quotedAt({
    text,
    walk,
  },);
  if (character === '[') {
    walk.at += 1;
    /**
     The items read so far.
     */
    const items: YamlValue[] = [];
    for (;;) {
      skipFlowSpace({
        text,
        walk,
      },);
      if (text.charAt(walk.at,) === ']') {
        walk.at += 1;
        return items;
      }
      items.push(flowNodeOf({
        text,
        walk,
        anchors,
      },),);
      skipFlowSpace({
        text,
        walk,
      },);
      /**
       The separator after the item.
       */
      const separator = text.charAt(walk.at,);
      if (separator === ',') {
        walk.at += 1;
        continue;
      }
      if (separator === ']') {
        walk.at += 1;
        return items;
      }
      throw new WorkflowYamlReadError('a flow sequence ends without a comma or bracket',);
    }
  }
  if (character === '{') {
    walk.at += 1;
    /**
     The entries read so far.
     */
    const entries = new Map<string, YamlValue>();
    for (;;) {
      skipFlowSpace({
        text,
        walk,
      },);
      if (text.charAt(walk.at,) === '}') {
        walk.at += 1;
        return entries;
      }
      /**
       The key node.
       */
      const keyValue = flowNodeOf({
        text,
        walk,
        anchors,
      },);
      if ((typeof keyValue) !== 'string') throw new WorkflowYamlReadError('a flow mapping key is not text',);
      skipFlowSpace({
        text,
        walk,
      },);
      if (text.charAt(walk.at,) !== ':') throw new WorkflowYamlReadError('a flow mapping entry has no colon',);
      walk.at += 1;
      entries.set(
        keyValue,
        flowNodeOf({
          text,
          walk,
          anchors,
        },),
      );
      skipFlowSpace({
        text,
        walk,
      },);
      /**
       The separator after the entry.
       */
      const separator = text.charAt(walk.at,);
      if (separator === ',') {
        walk.at += 1;
        continue;
      }
      if (separator === '}') {
        walk.at += 1;
        return entries;
      }
      throw new WorkflowYamlReadError('a flow mapping ends without a comma or brace',);
    }
  }
  if (character === '*') {
    walk.at += 1;
    /**
     Where the alias name starts.
     */
    const start = walk.at;
    while ((walk.at < text.length) && (!isFlowNameStop(text.charAt(walk.at,),))) walk.at += 1;
    /**
     The name it holds.
     */
    const name = text.slice(
      start,
      walk.at,
    );
    /**
     The anchored value.
     */
    const value = anchors.get(name,);
    if (value === undefined) throw new WorkflowYamlReadError(`the alias *${name} names no anchor`,);
    return value;
  }
  /**
   Where a plain node starts.
   */
  const start = walk.at;
  while ((walk.at < text.length) && (!isFlowScalarStop(text.charAt(walk.at,),))) walk.at += 1;
  return plainScalarOf(text.slice(
    start,
    walk.at,
  ),);
}

/**
 A whole flow collection, refusing text left over after it.

 @param text - the value's text

 @param anchors - the anchors already read

 @returns the value

 @throws {@link WorkflowYamlReadError} when text follows the collection

 @example
 ```ts
 flowValueOf({ text: "['main']", anchors: new Map() }); // ['main']
 ```
 */
export function flowValueOf({
  text,
  anchors,
}: {
  readonly text: string;
  readonly anchors: ReadonlyMap<string, YamlValue>;
},): YamlValue {
  /**
   Where the flow walk stands.
   */
  const walk: TextWalk = { at: 0, };
  /**
   The value it read.
   */
  const value = flowNodeOf({
    text,
    walk,
    anchors,
  },);
  if (text.slice(walk.at,)
    .trim()
    !== '') throw new WorkflowYamlReadError('text follows a flow collection',);
  return value;
}

//endregion Block and flow structure
