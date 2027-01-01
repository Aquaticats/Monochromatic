/**
 The literal-line writers one generated facts file is rendered through:
 scalars, arrays, objects, key quoting, and exported declarations, each written
 the way a person would write them. @module
 */

//region Scalars

/**
 Whether one text can stand as a bare object key: a leading letter, `_` or `$`,
 then letters, digits, `_` or `$`.

 @param text - candidate key

 @returns `true` when the key needs no quotes

 @example
 ```ts
 isBareKey('maxWidth'); // true
 isBareKey('max-width'); // false
 ```
 */
function isBareKey(text: string,): boolean {
  if (text.length === 0) {
    return false;
  }
  for (let index = 0; index < text.length; index += 1) {
    /**
     The UTF-16 unit at this position: every character a bare key may hold is
     ASCII, so scanning by code unit and refusing anything else is exact.
     */
    const character = text.charAt(index,);
    /**
     Whether this character may start a key, which only the first one decides.
     */
    const starts = (character === '_') || (character === '$')
      || ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'));
    /**
     Whether this character may continue a key, digits included.
     */
    const continues = starts || ((character >= '0') && (character <= '9'));
    if (index === 0 ? !starts : !continues) {
      return false;
    }
  }
  return true;
}

/**
 One string as a TypeScript single-quoted literal, escaped so a name Pi states
 with a quote, a backslash or a line break still reads as the same text.

 @param value - text to write as a literal

 @returns the literal, single quotes included

 @example
 ```ts
 quoteText('it\'s'); // "'it\\'s'"
 ```
 */
export function quoteText(value: string,): string {
  /**
   Escaped body, built one character at a time in the order the escapes must
   apply.
   */
  const escaped = value
    .replaceAll(
    '\\',
    String.raw`\\`,
    )
    .replaceAll(
    '\'',
    String.raw`\'`,
    )
    .replaceAll(
    '\n',
    String.raw`\n`,
    )
    .replaceAll(
    '\r',
    String.raw`\r`,
    )
    .replaceAll(
    '\u2028',
    String.raw`\u2028`,
    )
    .replaceAll(
    '\u2029',
    String.raw`\u2029`,
    );
  return `'${escaped}'`;
}

/**
 One whole number as the repository writes literals: digits grouped in threes
 once there are more than three, which is how the table wrote these numbers
 before the build step read them.

 @param value - whole number to write

 @returns the literal text

 @example
 ```ts
 numberText(1_000_000); // '1_000_000'
 ```
 */
function numberText(value: number,): string {
  /**
   Digits without a sign, read from the right in threes.
   */
  const digits = String(Math.abs(value,),);
  if (digits.length <= DIGITS_PER_GROUP) {
    return String(value,);
  }
  /**
   Grouped digits collected from the right, then reversed into reading order.
   */
  const groups: string[] = [];
  for (let end = digits.length; end > 0; end -= DIGITS_PER_GROUP) {
    groups.push(digits.slice(
      Math.max(
        0,
        end - DIGITS_PER_GROUP,
      ),
      end,
    ),);
  }
  /**
   The grouped number as it reads.
   */
  const grouped = groups.toReversed()
    .join('_',);
  return value < 0 ? `-${grouped}` : grouped;
}

//endregion Scalars

//region Literals

/**
 Indentation of one depth.
 */
const INDENT = '  ';

/**
 Digits per group in a written number, which is how the repository groups them.
 */
const DIGITS_PER_GROUP = 3;

/**
 One value's literal lines at the given depth: a scalar is one line, an array or
 an object opens, lists each member comma-terminated, and closes.

 Members are always comma-terminated, the last included, which is how the rest of
 this package writes an object's properties.

 @param value - value to write

 @param depth - indentation depth of the value's own first line

 @returns the literal's lines, already indented

 @example
 ```ts
 literalLines(['text'], 1); // ['[', "    'text',", '  ]']
 ```
 */
export function literalLines({
  value,
  depth,
}: {
  readonly value: unknown;
  readonly depth: number;
}): readonly string[] {
  /**
   Indentation of this value's own lines.
   */
  const indent = INDENT.repeat(depth,);
  if ((typeof value) === 'string') {
    return [quoteText(value,),];
  }
  if ((typeof value) === 'number') {
    return [numberText(value,),];
  }
  if ((typeof value) === 'boolean') {
    return [String(value,),];
  }
  if (Array.isArray(value,)) {
    /**
     The array's own elements, each a member of this literal.
     */
    const elements = value as readonly unknown[];
    return [
      '[',
      ...elements.flatMap(function elementLines(element,) {
        return commaTerminated({
          lines: literalLines({
            value: element,
            depth: depth + 1,
          },),
          depth: depth + 1,
        },);
      },),
      `${indent}]`,
    ];
  }
  if (((typeof value) === 'object') && (value !== null)) {
    return [
      '{',
      ...Object.entries(value,)
        .flatMap(function propertyLines(entry,) {
          return commaTerminated({
            lines: joiningKey({
              key: keyText(entry[0],),
              lines: literalLines({
                value: entry[1],
                depth: depth + 1,
              },),
            },),
            depth: depth + 1,
          },);
        },),
      `${indent}}`,
    ];
  }
  throw new TypeError(`a generated facts literal cannot hold ${typeof value}`,);
}

/**
 One key as a property name: bare where it can be, quoted otherwise.

 @param key - the key's text

 @returns the key's literal

 @example
 ```ts
 keyText('maxWidth'); // 'maxWidth'
 keyText('max-width'); // "'max-width'"
 ```
 */
export function keyText(key: string,): string {
  return isBareKey(key,) ? key : quoteText(key,);
}

/**
 One child's lines, indented one level in and terminated by a comma on the last.

 @param lines - the child literal's own lines

 @param depth - depth of the child's first line

 @returns the child's lines as a member of its parent

 @example
 ```ts
 commaTerminated({ lines: ['true'], depth: 2 }); // ['    true,']
 ```
 */
export function commaTerminated({
  lines,
  depth,
}: {
  readonly lines: readonly string[];
  readonly depth: number;
}): readonly string[] {
  /**
   Indentation of the child's first line.
   */
  const indent = INDENT.repeat(depth,);
  return lines.map(function indented(
    line,
    index,
  ) {
    /**
     Whether this is the member's last line, which takes the comma.
     */
    const isLast = index === (lines.length - 1);
    /**
     The line, comma-terminated on the member's last line and indented on its
     first.
     */
    const terminated = isLast ? `${line},` : line;
    return index === 0 ? `${indent}${terminated}` : terminated;
  },);
}

/**
 A property's lines: its key and the value's first line on one line, the value's
 remaining lines after it.

 @param key - the key as a literal

 @param lines - the value's literal lines

 @returns the property's lines, not yet indented or terminated

 @example
 ```ts
 joiningKey({ key: 'input', lines: ['[', "  'text',", ']'] });
 ```
 */
export function joiningKey({
  key,
  lines,
}: {
  readonly key: string;
  readonly lines: readonly string[];
}): readonly string[] {
  /**
   The value's first line, which shares the property's own line.
   */
  const first = lines[0] ?? '';
  return [
    `${key}: ${first}`,
    ...lines.slice(1,),
  ];
}

//endregion Literals

//region Declarations

/**
 One exported declaration's lines: its TSDoc, then the declaration itself.

 @param doc - the doc's text lines

 @param declaration - the declaration written before the value

 @param value - the literal the declaration binds

 @returns the declaration's lines

 @example
 ```ts
 exportedLines({ doc: ['A count.'], declaration: 'export const N: number =', value: 1 });
 ```
 */
export function exportedLines({
  doc,
  declaration,
  value,
}: {
  readonly doc: readonly string[];
  readonly declaration: string;
  readonly value: unknown;
}): readonly string[] {
  /**
   The declaration's TSDoc, in the same no-star style the package's own
   declarations use.
   */
  const docBlock = [
    '/**',
    ...doc.map(function docLine(line,) {
      return line.length === 0 ? ' ' : ` ${line}`;
    },),
    ' */',
  ];
  /**
   The value's own literal lines, the first of which the declaration opens.
   */
  const lines = literalLines({
    value,
    depth: 0,
  },);
  if (lines.length === 1) {
    return [
      ...docBlock,
      `${declaration} ${lines[0] ?? ''};`,
    ];
  }
  return [
    ...docBlock,
    `${declaration} ${lines[0] ?? ''}`,
    ...lines.slice(
      1,
      -1,
    ),
    `${lines.at(-1,) ?? ''};`,
  ];
}

//endregion Declarations
