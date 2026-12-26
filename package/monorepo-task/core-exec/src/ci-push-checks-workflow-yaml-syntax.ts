/**
 The tokens and scalar syntax of the small YAML reader for the push-checks workflow: its values, lines, comments,
 quoted and plain scalars, mapping entries and flow collections.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

//region The values a workflow document holds

/**
 One value a workflow YAML document holds.
 */
export type YamlValue =
  | string
  | number
  | boolean
  | null
  | YamlValue[]
  | Map<string, YamlValue>;

/**
 A document the reader could not follow.
 */
export class WorkflowYamlReadError extends Error {}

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

//endregion The values a workflow document holds

//region Reading the lines and scalars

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
  let at = 0;
  while (raw.charAt(at,) === ' ') at += 1;
  if (raw.charAt(at,) === '\t') throw new WorkflowYamlReadError('a tab starts the indentation',);
  return at;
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
export function peekLine(reader: Reader,): ReadLine | undefined {
  while ((reader.at < reader.lines.length) && isIgnorable(reader.lines[reader.at] ?? '',)) reader.at += 1;
  if (reader.at >= reader.lines.length) return undefined;
  /**
   The line at the reader's place.
   */
  const raw = reader.lines[reader.at] ?? '';
  /**
   Its own indentation.
   */
  const indent = indentOf(raw,);
  return {
    index: reader.at,
    indent,
    raw,
    body: raw.slice(indent,),
  };
}

/**
 The text before an unquoted comment: a `#` at the start or after a blank.

 @param text - one line's value text

 @returns the text without its comment

 @example
 ```ts
 withoutComment('a # b'); // 'a'
 ```
 */
export function withoutComment(text: string,): string {
  /**
   The quote state: none, single or double.
   */
  const state = { quote: '', };
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character read now.
     */
    const character = text.charAt(at,);
    if (state.quote === '') {
      if ((character === '#') && ((at === 0) || (/\s/u).test(text.charAt(at - 1,),))) return text.slice(
        0,
        at,
      )
        .trimEnd();
      if ((character === '\'') || (character === '"')) state.quote = character;
      continue;
    }
    if (state.quote === '"') {
      if (character === '\\') at += 1;
      else if (character === '"') state.quote = '';
      continue;
    }
    if (character === '\'') {
      if (text.charAt(at + 1,) === '\'') at += 1;
      else state.quote = '';
    }
  }
  return text;
}

/**
 One quoted scalar from a place in a text, advancing the walk past its closing quote.

 @param text - the text

 @param walk - its place

 @returns the scalar's value

 @throws {@link WorkflowYamlReadError} when the quote never closes or holds an escape this reader does not know

 @example
 ```ts
 const walk = { at: 0 }; quotedAt("'a''b'", walk); // "a'b"
 ```
 */
export function quotedAt(text: string, walk: { at: number; },): string {
  /**
   The quote that opened it.
   */
  const quote = text.charAt(walk.at,);
  walk.at += 1;
  /**
   The value read so far.
   */
  let value = '';
  while (walk.at < text.length) {
    /**
     The character read now.
     */
    const character = text.charAt(walk.at,);
    if (quote === '\'') {
      if (character === '\'') {
        if (text.charAt(walk.at + 1,) === '\'') {
          value += '\'';
          walk.at += 2;
          continue;
        }
        walk.at += 1;
        return value;
      }
      value += character;
      walk.at += 1;
      continue;
    }
    if (character === '"') {
      walk.at += 1;
      return value;
    }
    if (character === '\\') {
      /**
       The escaped character.
       */
      const escaped = text.charAt(walk.at + 1,);
      if ((escaped === 'n') || (escaped === 'r') || (escaped === 't') || (escaped === '"') || (escaped === '\\') || (escaped === '/')) {
        value += escaped === 'n' ? '\n' : escaped === 'r' ? '\r' : escaped === 't' ? '\t' : escaped;
      }
      else if (escaped === 'u') {
        /**
         The four digits of the code point.
         */
        const digits = text.slice(walk.at + 2, walk.at + 6,);
        if (!/^[0-9a-fA-F]{4}$/u.test(digits,)) throw new WorkflowYamlReadError('a \\u escape holds no four hex digits',);
        value += String.fromCharCode(Number.parseInt(digits, 16,),);
        walk.at += 4;
      }
      else throw new WorkflowYamlReadError(`the escape \\${escaped} is not read`,);
      walk.at += 2;
      continue;
    }
    value += character;
    walk.at += 1;
  }
  throw new WorkflowYamlReadError('a quoted scalar never closes',);
}

/**
 A plain scalar as YAML 1.2 core schema reads it.

 @param text - the scalar's text

 @returns its value

 @example
 ```ts
 plainScalarOf('30'); // 30
 ```
 */
export function plainScalarOf(text: string,): YamlValue {
  /**
   The trimmed scalar text.
   */
  const trimmed = text.trim();
  if ((trimmed === '') || (trimmed === '~') || (trimmed === 'null') || (trimmed === 'Null') || (trimmed === 'NULL')) return null;
  if ((trimmed === 'true') || (trimmed === 'True') || (trimmed === 'TRUE')) return true;
  if ((trimmed === 'false') || (trimmed === 'False') || (trimmed === 'FALSE')) return false;
  if (/^[+-]?(?:0|[1-9][0-9]*)$/u.test(trimmed,)) return Number(trimmed,);
  if (/^[+-]?(?:(?:[0-9]+\.[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?|[0-9]+[eE][+-]?[0-9]+)$/u.test(trimmed,)) return Number(trimmed,);
  return trimmed;
}

//endregion Reading the lines and scalars

//region Reading block and flow structure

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
 The key and value text of one mapping entry.

 @param text - one entry's text without indentation

 @returns the key and the text after its colon

 @throws {@link WorkflowYamlReadError} when no colon separates a key

 @example
 ```ts
 splitEntry("name: 'a'"); // { key: 'name', rest: "'a'" }
 ```
 */
export function splitEntry(text: string,): { readonly key: string; readonly rest: string; } {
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
      if ((character === ':') && ((at === text.length - 1) || (/\s/u).test(text.charAt(at + 1,),))) {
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
        const key = ((keyText.startsWith('\'',)) || (keyText.startsWith('"',)))
          ? (() => {
            /**
             Where the quoted key ends.
             */
            const walk = { at: 0, };
            /**
             The key itself.
             */
            const read = quotedAt(
              keyText,
              walk,
            );
            if (keyText.slice(walk.at,)
              .trim() !== '') throw new WorkflowYamlReadError('text follows a quoted key',);
            return read;
          })()
          : keyText;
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
 One node of a flow collection, advancing the walk past it.

 @param text - the collection's text

 @param walk - where it starts

 @param anchors - the anchors already read

 @returns the value

 @throws {@link WorkflowYamlReadError} when the flow syntax cannot be followed

 @example
 ```ts
 const walk = { at: 1 }; flowNodeOf("['main']", walk, new Map()); // 'main'
 ```
 */
export function flowNodeOf(text: string, walk: { at: number; }, anchors: ReadonlyMap<string, YamlValue>,): YamlValue {
  while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
  /**
   The character that opens the node.
   */
  const character = text.charAt(walk.at,);
  if ((character === '\'') || (character === '"')) return quotedAt(text, walk,);
  if (character === '[') {
    walk.at += 1;
    /**
     The items read so far.
     */
    const items: YamlValue[] = [];
    while (true) {
      while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
      if (text.charAt(walk.at,) === ']') {
        walk.at += 1;
        return items;
      }
      items.push(flowNodeOf(
        text,
        walk,
        anchors,
      ),);
      while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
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
    while (true) {
      while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
      if (text.charAt(walk.at,) === '}') {
        walk.at += 1;
        return entries;
      }
      /**
       The key node.
       */
      const keyValue = flowNodeOf(
        text,
        walk,
        anchors,
      );
      if ((typeof keyValue) !== 'string') throw new WorkflowYamlReadError('a flow mapping key is not text',);
      while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
      if (text.charAt(walk.at,) !== ':') throw new WorkflowYamlReadError('a flow mapping entry has no colon',);
      walk.at += 1;
      entries.set(
        keyValue,
        flowNodeOf(
          text,
          walk,
          anchors,
        ),
      );
      while (/\s/u.test(text.charAt(walk.at,),)) walk.at += 1;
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
    while ((walk.at < text.length) && (!/[\s,\]}]/u.test(text.charAt(walk.at,),))) walk.at += 1;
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
  while ((walk.at < text.length) && (!/[,\]}]/u.test(text.charAt(walk.at,),))) walk.at += 1;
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
 flowValueOf("['main']", new Map()); // ['main']
 ```
 */
export function flowValueOf(text: string, anchors: ReadonlyMap<string, YamlValue>,): YamlValue {
  /**
   Where the flow walk stands.
   */
  const walk = { at: 0, };
  /**
   The value it read.
   */
  const value = flowNodeOf(
    text,
    walk,
    anchors,
  );
  if (text.slice(walk.at,)
    .trim() !== '') throw new WorkflowYamlReadError('text follows a flow collection',);
  return value;
}

//endregion Reading block and flow structure
