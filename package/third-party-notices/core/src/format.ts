/**
 Text helpers shared by every section of a notice file.
 
 @module
 */

import { readFile, } from 'node:fs/promises';

/**
 Line separator the notice file uses everywhere.
 */
export const newline: string = String.fromCodePoint(10,);

// A licence notice's rule must fit the narrowest Licenses pane: a 360 px window less the 24 px text inset and
// 16 px scrollbar room, where 40 equals signs of Inter at 12 px measure 317.6 px. A test holds this against the UI
// sources of the player that first used it.
/**
 Character count of every notice rule.
 */
const RULE_LENGTH = 40;

/**
 Repeats a character across the width of a notice rule.
 
 @param character - the one character to repeat
 
 @returns the rule line
 
 @example
 ```ts
 const divider = rule('=');
 ```
 */
export function rule(character: string,): string {
  return character.repeat(RULE_LENGTH,);
}

/**
 Wraps a section title between two equals-sign rules.
 
 @param title - section title
 
 @returns the title lines, including the trailing blank line
 
 @example
 ```ts
 const titleLines = heading('The Rust standard library');
 ```
 */
export function heading(title: string,): string {
  return [
    rule('=',),
    title,
    rule('=',),
    '',
  ].join(newline,);
}

/**
 Wraps a subsection title above a dashed rule.
 
 @param title - subsection title
 
 @returns the subsection title lines, including the trailing blank line
 
 @example
 ```ts
 const sub = subheading('Text of LicenseRef-Slint-Royalty-free-2.0');
 ```
 */
export function subheading(title: string,): string {
  return [
    title,
    rule('-',),
    '',
  ].join(newline,);
}

/**
 Normalizes line endings and trims trailing whitespace from a license text.
 
 @param text - raw file text
 
 @returns text with LF newlines and no trailing blank lines
 
 @example
 ```ts
 const text = readText('MIT\\r\\n');
 ```
 */
export function readText(text: string,): string {
  return text.replaceAll(
    '\r\n',
    newline,
  )
    .trimEnd();
}

/**
 Reads a license text file and normalizes its line endings.
 
 @param path - path of the file to read
 
 @returns normalized file text
 
 @example
 ```ts
 const license = await readTextFile({ path: 'LICENSE' });
 ```
 */
export async function readTextFile({
  path,
}: {
  readonly path: string;
}): Promise<string> {
  return readText(await readFile(
    path,
    'utf8',
  ),);
}

/**
 Converts the Rust toolchain's HTML standard-library notice to plain text.
 
 @param html - contents of `COPYRIGHT-library.html`
 
 @returns plain text with the entities and paragraph boundaries decoded
 
 @example
 ```ts
 const notice = htmlToText('<p>Rust standard library notice.</p>');
 ```
 */
export function htmlToText(html: string,): string {
  /* oxlint-disable no-restricted-syntax/no-regex -- The Rust toolchain's fixed HTML notice is one bounded local file; these tag and entity patterns are its whole known vocabulary, each a single pass without nested quantifiers. */
  return html
    .replaceAll(
    /<(?<hidden>head|script|style)[\s\S]*?<\/\k<hidden>>/gu,
    '',
    )
    .replaceAll(
    /<br\s*\/?>/gu,
    newline,
    )
    .replaceAll(
    /<\/(?<boundary>p|h[1-6]|li|pre|div|tr)>/gu,
    newline,
    )
    .replaceAll(
    /<[^>]+>/gu,
    '',
    )
    .replaceAll(
    /&#(?<code>\d+);/gu,
    function decodeCodePoint(
      _: string,
      code: string,
    ): string {
      return String.fromCodePoint(Number(code,),);
    },
    )
    .replaceAll(
    '&lt;',
    '<',
    )
    .replaceAll(
    '&gt;',
    '>',
    )
    .replaceAll(
    '&quot;',
    '"',
    )
    .replaceAll(
    '&#39;',
    "'",
    )
    .replaceAll(
    '&amp;',
    '&',
    )
    .split(newline,)
    .map(function trimLine(line: string,): string {
      return line.trimEnd();
    },)
    .join(newline,)
    .replaceAll(
    /\n{3,}/gu,
    `${newline}${newline}`,
    )
    .trim();
  /* oxlint-enable no-restricted-syntax/no-regex */
}
