/**
 Stage one's pattern rewriting: the resharp-only meta escape walker plus the
 PCRE-to-resharp passes.

 Reads one upstream rule body and returns the body the scanner compiles.
 The TOML walker in `port-betterleaks-parse.ts` stores the body and the
 section renderer in `port-betterleaks.ts` converts it through
 {@link pcreToResharp}.
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

/** Escape resharp-only meta characters that PCRE treats as literal: `~`,
  `_`, `&`. `~` is the resharp complement operator, `_` is the universal
  wildcard, `&` is intersection. Outside a character class these need
  backslash escapes; inside `[...]` they're already literal (resharp's
  class-level operators are doubled, e.g. `[A&&B]`).
 
  The walker tracks whether the cursor is inside `[...]`, skips `\X`
  escape sequences verbatim (so existing escapes are preserved), and
  treats `]` as a class terminator unless it appears in the
  literal-`]` position immediately after `[` or `[^`.
 
  @param pattern - one upstream rule body, still in the PCRE-leaning dialect
 
  @returns the body with every resharp-only meta character escaped
 */
function escapeResharpOnlyMeta({ pattern, }: { readonly pattern: string; },): string {
  /**
   Accumulator for the rewritten pattern, built char-by-char.
   */
  let out = '';
  /**
   Cursor into `pattern`; advanced by one or two chars per iteration.
   */
  let i = 0;
  /**
   Tracks whether the cursor currently sits inside a `[...]` character class.
   */
  let inClass = false;
  /**
   Index where the current class body begins (right after `[` or `[^`).
   
   Used to recognise the literal-`]` position: a `]` at `classBodyStart` is
   a literal character, not the class terminator.
   */
  let classBodyStart = -1;
  /**
   Resharp-only meta characters that need backslash-escaping outside `[...]`.
   */
  const META: ReadonlySet<string> = new Set([
    '~',
    '_',
    '&',
  ],);
  while (i < pattern
    .length) {
    /**
     Current character under the cursor; shorthand to avoid repeating `pattern[i]`.
     */
    const c = nonNullishOrThrow(pattern[i],);
    // Pass an escape sequence through unmodified (consumes two chars).
    if ((c === '\\') && ((i + 1) < pattern
      .length)) {
      out += pattern.slice(
        i,
        i + 2,
      );
      i += 2;
      continue;
    }
    if (!inClass) {
      if (c === '[') {
        inClass = true;
        out += c;
        i += 1;
        // After `[`, an optional `^` belongs to the class header.
        if (pattern[i]
          === '^') {
          out += pattern[i];
          i += 1;
        }
        classBodyStart = i;
        continue;
      }
      if (META.has(c,)) {
        out += `\\${c}`;
        i += 1;
        continue;
      }
      out += c;
      i += 1;
      continue;
    }
    // Inside class.
    if ((c === ']') && (i !== classBodyStart)) {
      inClass = false;
      out += c;
      i += 1;
      continue;
    }
    out += c;
    i += 1;
  }
  return out;
}

/**
 Convert a betterleaks-style PCRE regex to resharp-compatible form, finishing
 with {@link escapeResharpOnlyMeta} for the resharp-only meta characters.
 
 @param pattern - one upstream rule body, still in the PCRE-leaning dialect
 
 @returns the same body in the resharp dialect the scanner compiles
 
 @example
 ```ts
 pcreToResharp({ pattern: '(?i)\\b(ghp_[A-Za-z0-9]{36})' });
 ```
 */
export function pcreToResharp({ pattern, }: { readonly pattern: string; },): string {
  /**
   Opening marker of a named capture group in the upstream dialect.
   */
  const NAMED_GROUP_OPEN = '(?P<';
  /**
   Non-capturing group opener that replaces the named form.
   */
  const NON_CAPTURING_OPEN = '(?:';
  /**
   Rewritten spans, kept as slices and joined once so no growing string is recopied per match.
   */
  const parts: string[] = [];
  /**
   Start of the unchanged run that follows the previous rewritten span.
   */
  let unchangedStart = 0;
  /**
   Cursor into `pattern`, advanced past each rewritten span or by one character.
   */
  let cursor = 0;
  while (cursor < pattern.length) {
    /**
     Character under the cursor; shorthand to avoid repeating `pattern.charAt(cursor)`.
     */
    const character = pattern.charAt(cursor,);
    // Drop named-capture syntax: `(?P<name>...)` -> `(?:...)`. Resharp
    // parses the named form but has no captures; making them non-capturing
    // is the cleanest signal of intent.
    /**
     Whether a named capture group starts at the cursor.
     */
    const opensNamedGroup = (character === '(')
      && pattern.startsWith(
        NAMED_GROUP_OPEN,
        cursor,
      );
    if (opensNamedGroup) {
      /**
       End of the identifier, advanced over its ASCII word characters.
       */
      let nameEnd = cursor + NAMED_GROUP_OPEN.length;
      /**
       First character of the name; it must be a letter or underscore.
       */
      const first = pattern.charAt(nameEnd,);
      if (((first >= 'A') && (first <= 'Z'))
        || ((first >= 'a') && (first <= 'z'))
        || (first === '_')) {
        nameEnd += 1;
        while (nameEnd < pattern.length) {
          /**
           Character the name continues with, when it is still a word character.
           */
          const next = pattern.charAt(nameEnd,);
          if (!(((next >= 'A') && (next <= 'Z'))
            || ((next >= 'a') && (next <= 'z'))
            || ((next >= '0') && (next <= '9'))
            || (next === '_'))) break;
          nameEnd += 1;
        }
        if (pattern.charAt(nameEnd,) === '>') {
          parts.push(
            pattern.slice(
              unchangedStart,
              cursor,
            ),
            NON_CAPTURING_OPEN,
          );
          cursor = nameEnd + 1;
          unchangedStart = cursor;
          continue;
        }
      }
    }
    // Strip the trailing `?` in lazy quantifier suffixes: `*?` `+?` `??`
    // and `}?` (the latter closes `{n}?`/`{n,m}?`/`{n,}?`). Resharp uses
    // leftmost-longest semantics and errors on explicit lazy markers; the
    // greedy form is the closest available behavior. Group-prefix forms
    // `(?:`, `(?=`, `(?!`, `(?<=`, `(?<!` are not matched: their `?` sits
    // directly after `(`, never after `* + ? }`.
    /**
     Whether a following `?` makes this character a lazy quantifier marker.
     */
    const isQuantifierCharacter = (character === '*')
      || (character === '+')
      || (character === '?')
      || (character === '}');
    if (isQuantifierCharacter && (pattern.charAt(cursor + 1,) === '?')) {
      parts.push(
        pattern.slice(
          unchangedStart,
          cursor,
        ),
        character,
      );
      cursor += 2;
      unchangedStart = cursor;
      continue;
    }
    cursor += 1;
  }
  parts.push(pattern.slice(unchangedStart,),);
  /**
   Body after both rewrites, before resharp-only meta escaping.
   */
  const rewritten = parts.join('',);
  // Escape resharp-only meta characters (`~`, `_`, `&`) that PCRE treats
  // as literal.
  /**
   Body with its resharp-only meta characters escaped, ready for the scanner.
   */
  const result = escapeResharpOnlyMeta({ pattern: rewritten, },);
  return result;
}
