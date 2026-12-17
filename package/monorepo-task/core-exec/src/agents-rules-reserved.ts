/**
 Reads the reserved and rejected rule codes out of the forbidden-strings appendixes.
 */

import {
  ALTERNATION_PREFIX_LENGTH,
  RULE_CODE_LENGTH,
  type AppendixDocument,
  type AppendixSection,
  type ReservedCodes,
} from './agents-rules-types.ts';

/**
 The opening delimiter of one forbidden-strings appendix section.
 */
const SECTION_OPEN = '==> ';

/**
 The closing delimiter of one forbidden-strings appendix section.
 */
const SECTION_CLOSE = ' <==';

/**
 Reads the alternation tokens from one forbidden-strings section.
 
 @param section - section text

 @returns the `(?:TOKEN)` tokens it lists
 */
function alternationTokensOf({ section, }: { readonly section: string; },): readonly string[] {
  /**
   Alternation tokens found so far.
   */
  const tokens: string[] = [];
  /**
   Section text without its comment lines.
   */
  const body = section.split('\n',)
    .filter(function notComment(line,) {
      return !line.trimStart()
        .startsWith('#',);
    },)
    .join('\n',);
  /**
   Cursor over the section body.
   */
  const state = { index: 0, };
  while (state.index < body.length) {
    /**
     Position of the next alternation group.
     */
    const at = body.indexOf(
      '(?:',
      state.index,
    );
    if (at === (-1)) break;
    /**
     Index where the token after `(?:` starts.
     */
    const start = at + ALTERNATION_PREFIX_LENGTH;
    /**
     Index of the token's closing parenthesis.
     */
    const end = body.indexOf(
      ')',
      start,
    );
    if (end === (-1)) break;
    /**
     Alternation token text.
     */
    const token = body.slice(
      start,
      end,
    );
    /**
     Whether the token holds only uppercase letters and digits.
     */
    const valid = (token.length > 0)
      && token.split('',)
        .every(function isCode(character,) {
          return ((character >= 'A') && (character <= 'Z'))
            || ((character >= '0') && (character <= '9'));
        },);
    if (valid) tokens.push(token,);
    state.index = at + ALTERNATION_PREFIX_LENGTH;
  }
  return [...new Set(tokens,),];
}

/**
 Splits one forbidden-strings appendix into its `==> name <==` sections.
 
 @param text - appendix text

 @returns each section's name and text
 */
function sectionsOf({ text, }: { readonly text: string; },): readonly AppendixSection[] {
  /**
   Sections read so far and the section currently open.
   */
  const state = {
    sections: [] as AppendixSection[],
    name: '',
    body: [] as string[],
    open: false,
  };
  /**
   Closes the open section when one is open.
   */
  function flush(): void {
    if (state.open) {
      state.sections
        .push({
          name: state.name,
          text: state.body
            .join('\n',),
        },);
      state.open = false;
    }
  }
  for (const line of text.replaceAll(
    '\r\n',
    '\n',
  )
    .split('\n',)) {
    if (line.startsWith(SECTION_OPEN,) && line.endsWith(SECTION_CLOSE,)) {
      flush();
      state.name = line.slice(
        SECTION_OPEN.length,
        line.length - SECTION_CLOSE.length,
      )
        .trim();
      state.body = [];
      state.open = true;
      continue;
    }
    if (state.open) state.body
      .push(line,);
  }
  flush();
  return state.sections;
}

/**
 Reads the reserved and rejected shortcodes from the appendixes.
 
 @param appendices - forbidden-strings appendixes

 @returns shortcodes and family prefixes by the place that reserves each

 @example
 ```ts
 const reserved = reservedCodesOf({ appendices: [] });
 ```
 */
export function reservedCodesOf({ appendices, }: { readonly appendices: readonly AppendixDocument[]; },): ReservedCodes {
  /**
   Reserved three-character codes and the appendix that reserves each.
   */
  const shortcodes = new Map<string, string>();
  /**
   Reserved two-character code families and the appendix that reserves each.
   */
  const familyPrefixes = new Map<string, string>();
  for (const appendix of appendices) {
    for (const section of sectionsOf({ text: appendix.text, },)) {
      if (section.name
        .includes('shortcode',)
        && (!section.name
          .includes('families',))) {
        for (const token of alternationTokensOf({ section: section.text, },)) {
          if (token.length === RULE_CODE_LENGTH) {
            shortcodes.set(
              token,
              `${appendix.path} section ${section.name}`,
            );
          }
        }
      }
      if (section.name
        .includes('families',)) {
        for (const token of alternationTokensOf({ section: section.text, },)) {
          if (token.length === 2) {
            familyPrefixes.set(
              token,
              `${appendix.path} section ${section.name}`,
            );
          }
        }
      }
    }
  }
  return {
    shortcodes,
    familyPrefixes,
  };
}
