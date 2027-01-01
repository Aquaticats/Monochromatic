/**
 Text checks and HTML attribute escaping for the README snippet.
 
 @module
 */

import {
  ReadmeImagesError,
} from './errors.ts';

/**
 First printable ASCII code point, U+0020.
 */
const FIRST_PRINTABLE_CODE_POINT = 0x20;

/**
 First C1 control code point, U+007F.
 */
const FIRST_C1_CONTROL_CODE_POINT = 0x7F;

/**
 Last C1 control code point, U+009F.
 */
const LAST_C1_CONTROL_CODE_POINT = 0x9F;

/**
 Replacement for a control character in alternative text.
 */
const SPACE = ' ';

/**
 Normalizes a short description into one line of alternative text.
 
 Control characters, including newlines and tabs, become spaces and the
 result is trimmed. The returned text is not HTML-escaped; escape it with
 {@link escapeHtmlAttribute} at the attribute boundary.
 
 @param description - reader-facing description
 
 @returns non-empty single-line alternative text
 
 @throws ReadmeImagesError when the description is blank
 
 @example
 ```ts
 normalizeDescription('  a  b  '); // 'a  b'
 ```
 */
export function normalizeDescription(description: string,): string {
  /**
   Normalized characters in input order.
   */
  const characters: string[] = [];
  for (const character of description) {
    /**
     Code point of this character.
     */
    const codePoint = character.codePointAt(0,) ?? 0;
    /**
     Whether this character is an ASCII or C1 control character.
     */
    const isControl = (codePoint < FIRST_PRINTABLE_CODE_POINT)
      || ((codePoint >= FIRST_C1_CONTROL_CODE_POINT) && (codePoint <= LAST_C1_CONTROL_CODE_POINT));
    characters.push(isControl ? SPACE : character,);
  }
  /**
   Normalized description with outer whitespace removed.
   */
  const normalized = characters
    .join('',)
    .trim();
  if (normalized.length === 0) {
    throw new ReadmeImagesError({
      detail: 'the description is empty; give a short text saying what the recording shows',
    },);
  }
  return normalized;
}

/**
 Escapes one value for a double-quoted HTML attribute.
 
 Ampersand, less-than, greater-than, double quote and apostrophe all become
 character references, so hostile markup cannot leave the attribute value
 or open a tag.
 
 @param value - text to place inside `attr="..."` or `attr='...'`
 
 @returns escaped attribute value
 
 @example
 ```ts
 escapeHtmlAttribute('a "b" <c>'); // 'a &quot;b&quot; &lt;c&gt;'
 ```
 */
export function escapeHtmlAttribute(value: string,): string {
  /**
   Escaped pieces in input order.
   */
  const pieces: string[] = [];
  for (const character of value) {
    if (character === '&') {
      pieces.push('&amp;',);
      continue;
    }
    if (character === '<') {
      pieces.push('&lt;',);
      continue;
    }
    if (character === '>') {
      pieces.push('&gt;',);
      continue;
    }
    if (character === '"') {
      pieces.push('&quot;',);
      continue;
    }
    if (character === '\'') {
      pieces.push('&#39;',);
      continue;
    }
    pieces.push(character,);
  }
  return pieces.join('',);
}

/**
 Character of each reference {@link escapeHtmlAttribute} writes, with the
 ampersand last so that an escaped reference is not read twice.
 */
const REFERENCES = [
  [
    '&lt;',
    '<',
  ],
  [
    '&gt;',
    '>',
  ],
  [
    '&quot;',
    '"',
  ],
  [
    '&#39;',
    '\'',
  ],
  [
    '&amp;',
    '&',
  ],
] as const;

/**
 Reads a value {@link escapeHtmlAttribute} wrote.
 
 @param value - escaped attribute value
 
 @returns the text itself
 
 @example
 ```ts
 unescapeHtmlAttribute('a &quot;b&quot;'); // 'a "b"'
 ```
 */
export function unescapeHtmlAttribute(value: string,): string {
  return REFERENCES.reduce(
    function readReference(
      text,
      [reference, character,],
    ): string {
      return text.replaceAll(
        reference,
        character,
      );
    },
    value,
  );
}
